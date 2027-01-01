//! GPU skin instances and render-only body poses. Source effects and combat
//! retain their own clocks; this module only samples authored joint channels.
use super::*;
use crate::species_rig::{Clip, Playback, SpeciesRig};
use bevy::camera::primitives::Aabb;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};

const BLEND_SECONDS: f32 = 0.10;

/// Keep the studio head and its attached features together through a cue.
fn joint_timing(rig: &SpeciesRig) -> Box<[f32]> {
    let mut timing = vec![0.; rig.joints.len()];
    if rig.studio.is_some() {
        for (i, joint) in rig.joints.iter().enumerate() {
            timing[i] = match joint.name.split('/').nth(1) {
                Some("head" | "face" | "neck") => 0.41,
                _ => joint.parent.map_or(0., |p| timing[p]),
            };
        }
    }
    timing.into_boxed_slice()
}

#[derive(Component)]
pub(super) struct BattleSkinJoint;

pub(super) struct SkinnedActor {
    pub rig: &'static SpeciesRig,
    joints: Vec<Entity>,
    pose: BodyPose,
    visibility_parts: Arc<[Option<(Vec3, Vec3)>]>,
    visibility_matrices: Vec<Mat4>,
}

impl SkinnedActor {
    pub(super) fn effect_matrices(&self, matrices: &mut [Mat4]) {
        self.rig
            .skin_matrices_into(&self.pose.current, matrices)
            .expect("effect anchors share the validated body pose");
    }

    pub(super) fn crop_needs_pose_guard(&self) -> bool {
        self.pose.clip != Clip::Idle || self.pose.blend_seconds < BLEND_SECONDS
    }

    pub(super) fn visible_bounds(&mut self) -> Option<(Vec3, Vec3)> {
        self.rig
            .skin_matrices_into(&self.pose.current, &mut self.visibility_matrices)
            .ok()?;
        posed_visibility_bounds(&self.visibility_parts, &self.visibility_matrices)
    }
}

// Cache influence boxes once. A weighted skin vertex lies in the convex hull
// of its transformed influences, so their union bounds it without rescanning
// vertices, altering GPU playback, or reserving all future animation poses.
fn influence_bounds(rig: &SpeciesRig) -> Vec<Option<(Vec3, Vec3)>> {
    let mut parts = vec![None; rig.joints.len()];
    for (index, point) in rig.neutral.positions.iter().enumerate() {
        let point = Vec3::from_array(*point);
        for (&joint, weight) in rig.joint_indices[index]
            .iter()
            .zip(rig.joint_weights[index])
        {
            if weight <= 0.0 {
                continue;
            }
            let bounds = &mut parts[joint as usize];
            *bounds = Some(bounds.map_or((point, point), |(min, max): (Vec3, Vec3)| {
                (min.min(point), max.max(point))
            }));
        }
    }
    parts
}

// The rig itself is immutable and process-lived. Retain only its tiny
// per-joint influence boxes, not duplicate vertex/index storage. Field
// lookahead can compute these on the same worker; revisiting a species no
// longer scans tens of thousands of weighted vertices on battle activation.
pub(super) fn cached_influence_bounds(rig: &'static SpeciesRig) -> Arc<[Option<(Vec3, Vec3)>]> {
    use std::sync::{Mutex, OnceLock};
    type Boxes = Arc<[Option<(Vec3, Vec3)>]>;
    static CACHE: OnceLock<Mutex<HashMap<usize, Boxes>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    // Pointer identity distinguishes individual immutable form/variant rigs.
    let key = rig as *const SpeciesRig as usize;
    if let Some(boxes) = cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key)
        .cloned()
    {
        return boxes;
    }
    let boxes: Boxes = influence_bounds(rig).into();
    cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(key)
        .or_insert(boxes)
        .clone()
}

fn posed_visibility_bounds(
    parts: &[Option<(Vec3, Vec3)>],
    matrices: &[Mat4],
) -> Option<(Vec3, Vec3)> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for (bounds, matrix) in parts.iter().zip(matrices) {
        let Some((lo, hi)) = bounds else {
            continue;
        };
        // An affine transform maps a box to three half-axes about its center.
        // Summing their absolute projections gives the tight world extents,
        // including reflected, sheared and non-uniformly scaled poses.
        let center = matrix.transform_point3((*lo + *hi) * 0.5);
        let half = (*hi - *lo) * 0.5;
        let extent = matrix.x_axis.truncate().abs() * half.x
            + matrix.y_axis.truncate().abs() * half.y
            + matrix.z_axis.truncate().abs() * half.z;
        min = min.min(center - extent);
        max = max.max(center + extent);
    }
    (min.is_finite() && max.is_finite()).then_some((min, max))
}

/// Only allocated at actor creation. A frame updates small local transforms,
/// never vertex buffers, hierarchy, materials, or glTF data.
struct BodyPose {
    current: Vec<Transform>,
    target: Vec<Transform>,
    from: Vec<Transform>,
    timing: Box<[f32]>,
    blend_from_idle: bool,
    clip: Clip,
    attack_id: Arc<str>,
    attack_progress: f32,
    idle_seconds: f32,
    hit_seconds: f32,
    had_hit: bool,
    hit_progress: f32,
    blend_seconds: f32,
    idle_started: bool,
}

impl BodyPose {
    fn new(rig: &SpeciesRig) -> Self {
        let bind: Vec<_> = rig.joints.iter().map(|j| j.bind).collect();
        Self {
            current: bind.clone(),
            target: bind.clone(),
            from: bind,
            timing: joint_timing(rig),
            blend_from_idle: false,
            clip: Clip::Idle,
            attack_id: Arc::from(""),
            attack_progress: 0.0,
            idle_seconds: 0.0,
            hit_seconds: rig.clip(Clip::Hit).duration,
            had_hit: false,
            hit_progress: 0.0,
            blend_seconds: BLEND_SECONDS,
            idle_started: false,
        }
    }

    #[cfg(test)]
    fn advance(
        &mut self,
        rig: &SpeciesRig,
        frame: &VisualBattleFrame,
        side: VisualBattleSide,
        shown: bool,
        delta: f32,
    ) {
        self.advance_slot(rig, frame, side.index(), shown, delta);
    }

    fn advance_slot(
        &mut self,
        rig: &SpeciesRig,
        frame: &VisualBattleFrame,
        slot: usize,
        shown: bool,
        delta: f32,
    ) {
        let regional = crate::is_regional_species(rig.species.name());
        if !frame.active {
            self.clip = Clip::Idle;
            self.had_hit = false;
            self.hit_seconds = rig.clip(Clip::Hit).duration;
            self.blend_seconds = BLEND_SECONDS;
            self.blend_from_idle = false;
            if regional {
                self.idle_seconds = 0.;
            }
            self.idle_started = false;
            return;
        }
        let had_idle = self.idle_started;
        let delta = if delta.is_finite() {
            delta.max(0.0)
        } else {
            0.0
        };
        if shown {
            let period = rig.clip(Clip::Idle).duration;
            if regional && !had_idle {
                // A mirror match or two partners should not blink in unison.
                self.idle_seconds = [0., 0.38, 0.76, 0.14][slot] * period;
                self.idle_started = true;
            }
            self.idle_seconds = (self.idle_seconds + delta).rem_euclid(period);
        }
        let side = [VisualBattleSide::Player, VisualBattleSide::Enemy][slot % 2];
        let cues = frame
            .doubles
            .as_ref()
            .map_or(frame.cues.as_slice(), |doubles| {
                doubles.poses[slot].cue.as_slice()
            });
        let attack = cues
            .iter()
            .find(|cue| cue.side == side && cue.kind == VisualBattleCueKind::Move);
        let impact = cues.iter().find(|cue| {
            cue.side == side && cue.kind == VisualBattleCueKind::Impact && cue.damaging
        });
        let hit_started =
            impact.is_some_and(|cue| !self.had_hit || cue.progress + 0.0001 < self.hit_progress);
        if hit_started {
            // The real visible HP-loss cue starts a short local recoil. Its
            // progress is not a zero-based time (one HP can start near 1.0).
            self.hit_seconds = 0.0;
        } else {
            self.hit_seconds = (self.hit_seconds + delta).min(rig.clip(Clip::Hit).duration);
        }
        self.had_hit = impact.is_some();
        if let Some(cue) = impact {
            self.hit_progress = cue.progress;
        }
        let clip = if attack.is_some() {
            Clip::Attack
        } else if self.hit_seconds < rig.clip(Clip::Hit).duration
            || (!regional && impact.is_some())
        {
            // HP can keep scrolling long after the recoil ends. Resume the
            // idle then, keeping had_hit latched until a new impact arrives.
            Clip::Hit
        } else {
            Clip::Idle
        };
        let changed_attack = attack.is_some_and(|cue| cue.move_id != self.attack_id);
        let rewound_attack = attack.is_some_and(|cue| {
            self.clip == Clip::Attack
                && cue.move_id == self.attack_id
                && cue.progress + 0.0001 < self.attack_progress
        });
        let new_hit = hit_started && (!regional || clip == Clip::Hit);
        if clip != self.clip || changed_attack || new_hit || rewound_attack {
            // Keep a visible idle moving through a cue entrance. An
            // interrupted blend starts at the pose actually on screen.
            self.blend_from_idle = regional && had_idle
                && shown
                && self.clip == Clip::Idle
                && self.blend_seconds >= BLEND_SECONDS;
            self.from.copy_from_slice(&self.current);
            self.blend_seconds = if rewound_attack { BLEND_SECONDS } else { 0.0 };
            self.clip = clip;
        }
        let seconds = match clip {
            Clip::Idle => self.idle_seconds,
            Clip::Attack => {
                let cue = attack.expect("attack poses require a move cue");
                if cue.move_id != self.attack_id {
                    self.attack_id = cue.move_id.clone();
                }
                self.attack_progress = cue.progress;
                cue.progress.clamp(0.0, 1.0) * rig.clip(Clip::Attack).duration
            }
            Clip::Hit => self.hit_seconds,
        };
        self.blend_seconds = (self.blend_seconds + delta).min(BLEND_SECONDS);
        if self.blend_from_idle && self.blend_seconds < BLEND_SECONDS {
            rig.sample_into(
                Clip::Idle,
                self.idle_seconds,
                Playback::Loop,
                &mut self.from,
            )
            .expect("finite idle clock");
            crate::species_rig::motion::battle_float(rig, &mut self.from);
        }
        rig.sample_into(
            clip,
            seconds,
            if clip == Clip::Idle {
                Playback::Loop
            } else {
                Playback::Clamp
            },
            &mut self.target,
        )
        .expect("validated finite body-pose time");
        crate::species_rig::motion::battle_float(rig, &mut self.target);
        let t = (self.blend_seconds / BLEND_SECONDS).clamp(0.0, 1.0);
        for (index, ((pose, target), from)) in self
            .current
            .iter_mut()
            .zip(&self.target)
            .zip(&self.from)
            .enumerate()
        {
            // Blend animated offsets as well as rotations. Root clearance and
            // untargeted bind pivots stay exact through every cue transition.
            *pose = *target;
            if t < 1.0 {
                // All timing offsets are below one in magnitude. The time
                // warp stays monotone and both ends have zero blend speed.
                let u = t + self.timing[index] * t * (1. - t);
                let weight = u * u * (3. - 2. * u);
                pose.rotation = from.rotation.slerp(target.rotation, weight).normalize();
                if from.scale != target.scale {
                    pose.scale = from.scale.lerp(target.scale, weight);
                }
                if index != 0 && from.translation != target.translation {
                    pose.translation = from.translation.lerp(target.translation, weight);
                }
            }
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    entity: Entity,
    inverse_binds: &mut Assets<SkinnedMeshInverseBindposes>,
    cache: &mut HashMap<&'static str, Handle<SkinnedMeshInverseBindposes>>,
    rig: &'static SpeciesRig,
) -> SkinnedActor {
    let bindposes = cache
        .entry(rig.species.name())
        .or_insert_with(|| {
            inverse_binds.add(SkinnedMeshInverseBindposes::from(
                rig.joints
                    .iter()
                    .map(|joint| joint.inverse_bind)
                    .collect::<Vec<_>>(),
            ))
        })
        .clone();
    let mut joints = Vec::with_capacity(rig.joints.len());
    for joint in &rig.joints {
        let child = commands
            .spawn(((Visibility::default(), joint.bind), BattleSkinJoint))
            .id();
        commands
            .entity(joint.parent.map_or(entity, |parent| joints[parent]))
            .add_child(child);
        joints.push(child);
    }
    commands.entity(entity).insert((
        SkinnedMesh {
            inverse_bindposes: bindposes,
            joints: joints.clone(),
        },
        {
            let (min, max) = crate::species_rig::motion::battle_bounds(rig);
            Aabb::from_min_max(min, max)
        },
    ));
    SkinnedActor {
        rig,
        joints,
        pose: BodyPose::new(rig),
        visibility_parts: cached_influence_bounds(rig),
        visibility_matrices: vec![Mat4::IDENTITY; rig.joints.len()],
    }
}

pub(super) fn sync(
    frame: Res<VisualBattleFrame>,
    status: Res<BattleViewStatus>,
    time: Res<Time>,
    reduced: Option<Res<crate::ReducedMotion>>,
    mut scene: ResMut<BattleScene>,
    mut joints: Query<&mut Transform, With<BattleSkinJoint>>,
) {
    let _trace = crate::loading_trace::span("battle.skinning", || serde_json::json!({}));
    if status.last_error.is_some() {
        return;
    }
    let reduced = reduced.is_some_and(|r| r.0);
    for slot in 0..4 {
        let Some(actor) = scene.actor_mut(slot).as_mut() else {
            continue;
        };
        let Some(skin) = &mut actor.skinned else {
            continue;
        };
        let shown = (status.active || status.prepared)
            && frame.actor(slot).is_some_and(|b| {
                b.visible && b.allow_species_model && b.model_id() == actor.key.species.as_ref()
            });
        // Observe semantic transitions even in classic view, so returning with
        // F3 cannot replay a stale hit. Reduced motion pauses only the idle.
        skin.pose
            .advance_slot(skin.rig, &frame, slot, shown && !reduced, time.delta_secs());
        if shown {
            for (&entity, pose) in skin.joints.iter().zip(&skin.pose.current) {
                if let Ok(mut transform) = joints.get_mut(entity) {
                    transform.set_if_neq(*pose);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "battle_skinning_tests.rs"]
mod tests;
