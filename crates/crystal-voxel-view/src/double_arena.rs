//! Physical stations on the regional stage. World scale and animation timing
//! come from the same species measurements and retained clip as singles.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Transform, Vec2, Vec3};
use crystal_render_api::{
    VisualBattleCueKind, VisualBattleFrame, VisualBattleSourceObject, VisualDoubleBattle,
};

use super::flourish::Trail;
use super::{PARTICLES, SOURCE_PIXEL_WORLD, trainers};
use crate::battle_layout::{BattleBody, BattleSceneLayout, BattleUiBounds};

pub(super) const STATIONS: [Vec3; 4] = [
    Vec3::new(-2.18, 0.12, 2.32),
    Vec3::new(-2.18, 0.12, -2.32),
    Vec3::new(2.18, 0.12, 2.32),
    Vec3::new(2.18, 0.12, -2.32),
];

#[derive(Clone, Copy)]
pub(super) struct Formation {
    pub poses: [Transform; 4],
    origins: [Vec3; 4],
    hits: [Vec3; 4],
    scale: f32,
}

#[derive(Clone, PartialEq)]
struct FitKey {
    bodies: [BattleBody; 4],
    viewport: Vec2,
    safe_y: Vec2,
    native: bool,
    trainers: [Option<std::sync::Arc<str>>; 2],
    idle_bounds: Option<[(Vec3,Vec3);4]>,
    model_ids: [Option<std::sync::Arc<str>>;4],
}
pub(super) struct FitCache {
    key: FitKey,
    action_layout: BattleSceneLayout,
    command_layout: BattleSceneLayout,
    formation: Formation,
}
pub(super) type IdleVolumes = ((Vec3,Vec3),Vec<(Vec3,Vec3)>);

pub(super) fn cached_layout(
    cache: &mut Option<FitCache>,
    bodies: [BattleBody; 4],
    frame: &VisualBattleFrame,
    viewport: Vec2,
    bounds: &BattleUiBounds,
    native: bool,
    command: bool,
    idle: Option<[&IdleVolumes;4]>,
) -> (BattleSceneLayout, Formation) {
    let regional = frame.map_id.starts_with("Mn");
    let mut key = FitKey {
        bodies,
        viewport,
        safe_y: bounds.for_viewport(viewport),
        native,
        trainers: std::array::from_fn(|i| frame.trainers[i].as_ref()
            .filter(|_| trainers::present(frame, i)).map(|t| t.source_id.clone())),
        idle_bounds: idle.map(|volumes|volumes.map(|v|v.0)),
        model_ids: std::array::from_fn(|i|frame.actor(i).map(|b|std::sync::Arc::from(b.model_id()))),
    };
    if regional && let Some(saved) = cache.as_ref() {
        // The four physical marks stay fixed as menus and effects change.
        key.safe_y = saved.key.safe_y;
    }
    if let Some(saved) = cache.as_ref().filter(|saved| saved.key == key) {
        return (
            if command {
                saved.command_layout.clone()
            } else {
                saved.action_layout.clone()
            },
            saved.formation,
        );
    }
    key.safe_y = bounds.for_viewport(viewport);
    let (wide, formation) = layout(bodies, frame, viewport, bounds);
    let checked_action = if native {
        native_motion_points(bodies, formation, true).and_then(|points| {
            native_formation_lens(&wide, bodies, formation, viewport, true).or_else(|| {
                // A closer action view is optional; the command lens is
                // admitted only if its wider companion covers all actual
                // source clip motion too. Refit the literal wide orientation
                // if even its original source bank bounds are insufficient.
                let mut fallback = wide.clone();
                fallback.fit_native_formation(&points).then_some(fallback)
            })
        })
    } else {
        None
    };
    let command_layout = checked_action
        .as_ref()
        .and_then(|action| {
            idle.and_then(|volumes|{
                native_idle_points(bodies,formation,volumes).and_then(|points|{
                    formation_lens_from_points(action,bodies,formation,viewport,&points,true)
                })
            }).or_else(||native_formation_lens(action,bodies,formation,viewport,false))
        })
        .or_else(|| checked_action.clone())
        .unwrap_or_else(|| wide.clone());
    let action_layout = checked_action.unwrap_or(wide);
    let chosen = if command {
        command_layout.clone()
    } else {
        action_layout.clone()
    };
    *cache = Some(FitCache {
        key,
        action_layout,
        command_layout,
        formation,
    });
    (chosen, formation)
}

pub(super) fn layout(
    bodies: [BattleBody; 4],
    frame: &VisualBattleFrame,
    viewport: Vec2,
    bounds: &BattleUiBounds,
) -> (BattleSceneLayout, Formation) {
    let mut layout = BattleSceneLayout::default();
    // A high sightline separates the two rows while preserving the backs of
    // the near pair. This is also the stable reduced-motion composition.
    let view = Quat::from_rotation_x(-0.61);
    layout.camera.rotation = view;
    layout.trainer_right = *layout.camera.right();
    let mut scale = 0.65_f32;
    for body in bodies {
        let size = (body.max - body.min) * body.scale;
        scale = scale
            .max((size.x + 0.18 * size.z) / 3.6)
            .max((size.y + 0.62 * size.z) / 3.05);
    }
    layout.arena_scale = scale;
    let origins = STATIONS.map(|p| Vec3::new(p.x * scale, p.y, p.z * scale));
    let mut points = Vec::with_capacity(48);
    let mut hits = origins;
    let poses = std::array::from_fn(|slot| {
        let body = bodies[slot];
        let origin = origins[slot];
        let rotation = if body.modeled {
            let yaw = if slot % 2 == 0 { PI } else { 0. };
            let turn = if slot == 0 || slot == 3 { -0.17 } else { 0.17 };
            Quat::from_rotation_y(body.yaw_towards(yaw + turn))
        } else {
            view
        };
        let center = (body.min + body.max) * 0.5;
        let contact = Vec3::new(center.x, body.support_y, center.z);
        let pose = Transform {
            translation: origin - rotation * (contact * body.scale),
            rotation,
            scale: body.scale,
        };
        hits[slot] = pose.transform_point(center);
        points.extend(body.corners(pose));
        pose
    });
    layout.origins = [0, 1].map(|i| (origins[i] + origins[i + 2]) * 0.5);
    for side in 0..2 {
        let origin = layout.origins[side];
        layout.hit_anchors[side] = (hits[side] + hits[side + 2]) * 0.5;
        layout.body_poses[side] = Some(poses[side]);
        if trainers::present(frame, side)
            && let Some(trainer) = &frame.trainers[side]
            && let Some(mut body) = trainers::body(&trainer.source_id)
        {
            let mark = if frame.map_id.starts_with("Mn") {
                for slot in [side, side + 2] {
                    trainers::allow_partner_space(&mut layout, side, bodies[slot], poses[slot]);
                }
                body = trainers::reserve(body, &trainer.source_id);
                trainers::station(&layout, side)
            } else {
                origin
            };
            points.extend(body.corners(Transform::from_translation(mark).with_scale(body.scale)));
        }
    }
    layout.fit_formation(viewport, bounds, &points, frame.map_id.starts_with("Mn"));
    let formation = Formation {
        poses,
        origins,
        hits,
        scale,
    };
    (layout, formation)
}

/// The producer's native double clips clamp source move offsets to +/-16px X
/// and +/-18px Y, recall/send-out never expands the body, and faint rotates
/// +/-0.45 radians while shrinking with translation Y explicitly reset.
/// Reserve complete measured model motion plus these world-space envelopes
/// before fitting a single stable lens; do not resize or move any station.
fn native_motion_points(
    bodies: [BattleBody; 4],
    formation: Formation,
    action: bool,
) -> Option<Vec<Vec3>> {
    let mut points = Vec::with_capacity(32);
    for (i, mut body) in bodies.into_iter().enumerate() {
        if !body.modeled || !body.regional || body.human || body.source_bank_bounds.is_none() {
            return None;
        }
        let (lo, hi) = body.native_motion_bounds?;
        if !lo.is_finite()
            || !hi.is_finite()
            || !lo.cmple(body.min).all()
            || !hi.cmpge(body.max).all()
            || (hi - lo).min_element() <= 0.
        {
            return None;
        }
        body.visual_bounds = Some((lo, hi));
        let pose = formation.poses[i];
        let origin = formation.origins[i];
        let mut min = origin;
        let mut max = origin;
        let mut tilt_margin = 0.0_f32;
        for p in body.corners(pose) {
            min = min.min(p);
            max = max.max(p);
            // Faint's world-Z rotation acts on the scaled local corner.
            // Largest chord displacement over the full rotation interval.
            let q = p - pose.translation;
            tilt_margin =
                tilt_margin.max(Vec2::new(q.x, q.y).length() * 2. * (0.45_f32 * 0.5).sin());
        }
        let horizontal = 16. * SOURCE_PIXEL_WORLD;
        let vertical = 18. * SOURCE_PIXEL_WORLD;
        let margin = if action {
            Vec3::new(
                horizontal + tilt_margin,
                vertical.max(tilt_margin),
                horizontal,
            )
        } else {
            Vec3::ZERO
        };
        min -= margin;
        max += margin;
        for k in 0..8 {
            points.push(Vec3::new(
                if k & 1 == 0 { min.x } else { max.x },
                if k & 2 == 0 { min.y } else { max.y },
                if k & 4 == 0 { min.z } else { max.z },
            ));
        }
    }
    Some(points)
}

/// During a command there is no clip, recoil, source-card offset or scale.
/// Fit the exact authored rig's cached idle/hover boxes, as singles do,
/// rather than reserving every move's spatial envelope. The full motion
/// camera remains separately checked at the identical four stations.
fn native_idle_points(
    bodies:[BattleBody;4],formation:Formation,idle:[&IdleVolumes;4],
)->Option<Vec<Vec3>>{
    let mut points=Vec::new();
    let epsilon=Vec3::splat(0.0001);
    for i in 0..4 {
        let body=bodies[i];
        let ((lo,hi),boxes)=idle[i];
        if !body.modeled || !body.regional || body.human
            || !lo.is_finite() || !hi.is_finite()
            || !lo.cmple(body.min+epsilon).all() || !hi.cmpge(body.max-epsilon).all()
            || (hi-lo).min_element()<=0.{
            return None;
        }
        let mut native=body;
        // Also retain neutral geometry's entire authored reference box. It
        // keeps a held pose readable even when the idle rig has many parts.
        native.visual_bounds=None;
        points.extend(native.corners(formation.poses[i]));
        if boxes.is_empty(){
            native.visual_bounds=Some((*lo,*hi));
            points.extend(native.corners(formation.poses[i]));
        }else{
            for &(a,b) in boxes {
                if !a.is_finite() || !b.is_finite() || !a.cmple(b).all()
                    || !a.cmpge(*lo-epsilon).all() || !b.cmple(*hi+epsilon).all(){
                    return None;
                }
                native.visual_bounds=Some((a,b));
                points.extend(native.corners(formation.poses[i]));
            }
        }
    }
    Some(points)
}

fn neutral_rects(
    layout: &BattleSceneLayout,
    bodies: [BattleBody; 4],
    formation: Formation,
    viewport: Vec2,
) -> [(Vec2, Vec2); 4] {
    std::array::from_fn(|i| {
        let mut body = bodies[i];
        body.visual_bounds = None;
        body.corners(formation.poses[i])
            .into_iter()
            .map(|p| layout.project_point(p, viewport))
            .fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(lo, hi), p| (lo.min(p), hi.max(p)),
            )
    })
}

fn overlaps(rects: &[(Vec2, Vec2); 4]) -> bool {
    (0..4).any(|i| {
        (i + 1..4).any(|j| {
            let (a, b) = (rects[i], rects[j]);
            a.0.x < b.1.x + 0.008
                && a.1.x + 0.008 > b.0.x
                && a.0.y < b.1.y + 0.008
                && a.1.y + 0.008 > b.0.y
        })
    })
}

/// Follow the acting lane without exchanging the two columns or hiding a
/// possible target. Keep the master for incomplete teams and substitutions.
pub(super) fn direct(
    base: BattleSceneLayout,
    formation: Formation,
    bodies: [BattleBody; 4],
    frame: &VisualBattleFrame,
    viewport: Vec2,
    seconds: f32,
    steady: bool,
) -> BattleSceneLayout {
    let Some(doubles) = &frame.doubles else {
        return base;
    };
    if steady
        || frame.capture.is_some()
        || super::battle_has_rows(frame)
        || bodies.iter().enumerate().any(|(slot, body)| {
            !body.modeled || frame.actor(slot).is_none_or(|b| {
                !b.visible || !b.allow_species_model || super::uses_source_picture(frame, b)
            })
        })
    {
        return base;
    }
    let attack = doubles.poses.iter().enumerate().find_map(|(slot, pose)| {
        let cue = pose.cue.as_ref()?;
        (cue.kind == VisualBattleCueKind::Move).then_some((slot, cue.progress))
    });
    // Keep the foreground trainer outside the near-left partner's lane.
    let (yaw, pitch) = if let Some((slot, progress)) = attack {
        let side = if slot < 2 { 1. } else { -1. };
        let t = progress * progress * (3. - 2. * progress);
        (14. + side * (6. - 12. * t), 36. - 6. * t)
    } else if frame.selecting_command {
        let phase = TAU * seconds / 16.;
        (14. + 7. * phase.sin(), 34. - 5. * phase.cos())
    } else {
        return base;
    };
    let Some(points) = native_motion_points(bodies, formation, attack.is_some()) else {
        return base;
    };
    let mut view = base.clone();
    view.camera.rotation = Quat::from_rotation_y(yaw.to_radians())
        * Quat::from_rotation_x(-pitch.to_radians());
    if !view.fit_native_formation(&points) {
        return base;
    }
    let rects = neutral_rects(&view, bodies, formation, viewport);
    let centers = rects.map(|(lo, hi)| (lo + hi) * 0.5);
    if overlaps(&rects)
        || centers[0].x >= centers[2].x
        || centers[1].x >= centers[3].x
        || centers[1].y >= centers[0].y
        || centers[3].y >= centers[2].y
    {
        return base;
    }
    view
}

fn native_formation_lens(
    wide: &BattleSceneLayout,
    bodies: [BattleBody; 4],
    formation: Formation,
    viewport: Vec2,
    action: bool,
) -> Option<BattleSceneLayout> {
    let points = native_motion_points(bodies, formation, action)?;
    formation_lens_from_points(wide,bodies,formation,viewport,&points,false)
}

fn formation_lens_from_points(
    wide:&BattleSceneLayout,bodies:[BattleBody;4],formation:Formation,viewport:Vec2,
    points:&[Vec3],idle:bool,
)->Option<BattleSceneLayout>{
    let baseline = neutral_rects(wide, bodies, formation, viewport);
    let height = |r: (Vec2, Vec2)| (r.1 - r.0).y;
    let before = baseline.map(height);
    let mut best = None::<(f32, BattleSceneLayout)>;
    // Moderate eye-level perspective, rather than a top-down board.
    // Small side bias exposes backs/fronts while keeping four lanes distinct.
    // A broader perspective search during ordinary idle only can favor
    // the genuinely smaller lane (without resizing it); action shots retain
    // their proven camera sweep and all source-motion coverage.
    let yaws:&[f32]=if idle{&[-42.,-34.,-26.,-18.,-10.,0.,10.,18.,26.,34.,42.]}else{&[-22.,-14.,-7.,0.,7.,14.,22.]};
    let pitches:&[f32]=if idle{&[12.,16.,20.,24.,28.,32.,36.,40.]}else{&[16.,21.,26.,31.,36.]};
    for &yaw in yaws {
        for &pitch in pitches {
            let mut candidate = wide.clone();
            candidate.camera.rotation = Quat::from_rotation_y(yaw.to_radians())
                * Quat::from_rotation_x(-pitch.to_radians());
            if !candidate.fit_native_formation(points) {
                continue;
            }
            let rects = neutral_rects(&candidate, bodies, formation, viewport);
            let sizes = rects.map(height);
            if sizes.iter().zip(before).any(|(h, b)| *h < b * 0.98) {
                continue;
            }
            // No camera stacking two living silhouettes. Distinct screen
            // footprints are essential to address a double's target.
            if overlaps(&rects) {
                continue;
            }
            if idle {
                let centers=rects.map(|(lo,hi)|(lo+hi)*0.5);
                // Keep the same physical left/right lanes, forward enemy
                // line, and opposing contact order as the HUD and inputs.
                if centers[0].x>=centers[2].x || centers[1].x>=centers[3].x
                    || centers[1].y>=centers[0].y || centers[3].y>=centers[2].y {
                    continue;
                }
            }
            let smallest = sizes.into_iter().fold(f32::INFINITY, f32::min);
            let old_small = before.into_iter().fold(f32::INFINITY, f32::min);
            if smallest < old_small * 1.08 || candidate.distance >= wide.distance {
                continue;
            }
            let score = smallest + sizes.into_iter().sum::<f32>() * 0.18 - pitch * 0.00075;
            if best.as_ref().is_none_or(|(old, _)| score > *old + 1e-5) {
                best = Some((score, candidate));
            }
        }
    }
    best.map(|(_, layout)| layout)
}

impl Formation {
    /// Remap the authored diagonal to the actual actor and recipient, preserving
    /// the curvature relative to that axis. Project each shared release once.
    pub fn source_object<'a>(
        &self,
        doubles: &'a VisualDoubleBattle,
        slot: usize,
        camera: Quat,
    ) -> Option<(&'a VisualBattleSourceObject, Transform)> {
        let object = doubles
            .objects
            .iter()
            .find(|object| object.slot == slot % 10)?;
        let actor = doubles.poses.iter().position(|pose| {
            pose.cue
                .as_ref()
                .is_some_and(|cue| cue.kind == VisualBattleCueKind::Move)
        })?;
        let lane = slot / 10;
        let mut targets = (0..4).filter(|&i| i != actor && doubles.poses[i].target);
        let target = match targets.nth(lane) {
            Some(i) => i,
            None if lane == 0 => actor,
            None => return None,
        };
        let near = Vec2::new(40., 80.);
        let far = Vec2::new(120., 32.);
        let (start, end) = if actor % 2 == 0 {
            (near, far)
        } else {
            (far, near)
        };
        let axis = end - start;
        let delta = object.center - start;
        let t = (delta.dot(axis) / axis.length_squared()).clamp(0., 1.);
        if lane > 0 && t < 0.07 {
            return None;
        }
        let off_axis = delta - axis * t;
        let world_pixel = SOURCE_PIXEL_WORLD * self.scale.clamp(0.85, 1.6);
        let center = self.hits[actor].lerp(self.hits[target], t);
        // Place the cards just clear of the surface, ordered by source slot.
        let depth = self.scale + 0.003 * (10 - object.slot) as f32;
        let offset = Vec3::new(off_axis.x * world_pixel, -off_axis.y * world_pixel, depth);
        let pose = Transform::from_translation(center + camera * offset)
            .with_rotation(camera)
            .with_scale((object.size * world_pixel).extend(1.));
        Some((object, pose))
    }

    /// Scale at the feet. A move winds up and lunges toward the addressed
    /// position (or the centroid of the spread), including across allies.
    pub fn present(&self, doubles: &VisualDoubleBattle, slot: usize) -> Transform {
        let pose = &doubles.poses[slot];
        let mut transform = self.poses[slot];
        let mut shift = Vec3::new(pose.offset.x, -pose.offset.y, 0.) * SOURCE_PIXEL_WORLD;
        let mut scale = pose.scale;
        let ground = self.origins[slot];
        if let Some(cue) = &pose.cue {
            match cue.kind {
                VisualBattleCueKind::Move => {
                    let mut direction = Vec3::ZERO;
                    for (i, target) in doubles.poses.iter().enumerate() {
                        if target.target {
                            direction += self.origins[i] - ground;
                        }
                    }
                    let forward = direction.normalize_or_zero();
                    let sign = if forward.z.abs() > 0.001 {
                        -forward.z.signum()
                    } else {
                        forward.x.signum()
                    };
                    let distance = shift.x * sign;
                    shift = forward * distance + Vec3::Y * shift.y;
                }
                VisualBattleCueKind::Faint => {
                    // Collapse into the ground instead of sliding a card
                    // through the floor for the last frames of a faint.
                    scale *= (1. - cue.progress.powi(3)).max(0.);
                    shift.y = 0.;
                    transform.rotation = Quat::from_rotation_z(
                        0.45 * cue.progress * if slot < 2 { 1. } else { -1. },
                    ) * transform.rotation;
                }
                _ => {}
            }
        }
        transform.translation = ground + (transform.translation - ground) * scale + shift;
        // Never put a singular transform into a mesh or skin uniform.
        transform.scale *= scale.max(0.001);
        transform
    }

    pub fn effects(
        &self,
        doubles: &VisualDoubleBattle,
        frame: &VisualBattleFrame,
        reduced: bool,
    ) -> Effects {
        let mut effects = Effects::default();
        for (slot, pose) in doubles.poses.iter().enumerate() {
            if pose.highlighted && frame.actor(slot).is_some_and(|actor| actor.visible) {
                effects.push(Effect::Ring {
                    origin: self.origins[slot],
                    radius: 1.37 * self.scale,
                    color: if pose.target { 4 } else { 3 },
                });
            }
            if reduced {
                continue;
            }
            let Some(cue) = &pose.cue else { continue };
            match cue.kind {
                VisualBattleCueKind::Move if (0.04..0.96).contains(&cue.progress) => {
                    let mut targeted = false;
                    let start = self.hits[slot];
                    for (i, target) in doubles.poses.iter().enumerate() {
                        if slot == i || !target.target || frame.actor(i).is_none() {
                            continue;
                        }
                        targeted = true;
                        if let Some(trail) = Trail::between(
                            cue,
                            doubles.frame.min(u32::from(u16::MAX)) as u16,
                            start,
                            self.hits[i],
                            [self.origins[slot].y, self.origins[i].y],
                            (start.y - self.origins[slot].y).clamp(0.6, 1.55),
                            true,
                        ) {
                            effects.push(Effect::Move(trail));
                        }
                    }
                    if !targeted {
                        effects.push(Effect::Burst {
                            center: start,
                            phase: cue.progress,
                            color: super::element_index(&cue.element),
                        });
                    }
                }
                VisualBattleCueKind::SendOut | VisualBattleCueKind::Withdraw => {
                    if pose.scale > 0. && pose.scale < 1. {
                        effects.push(Effect::Burst {
                            center: self.hits[slot],
                            phase: pose.scale,
                            color: if slot % 2 == 0 { 5 } else { 4 },
                        });
                    }
                }
                VisualBattleCueKind::Impact => {
                    effects.push(Effect::Burst {
                        center: self.hits[slot],
                        phase: 1. - pose.flash,
                        color: super::element_index(&cue.element),
                    });
                }
                _ => {}
            }
        }
        effects
    }
}

enum Effect {
    Move(Trail),
    Ring {
        origin: Vec3,
        radius: f32,
        color: usize,
    },
    Burst {
        center: Vec3,
        phase: f32,
        color: usize,
    },
}

#[derive(Default)]
pub(super) struct Effects {
    effects: [Option<Effect>; 6],
    count: usize,
}

impl Effects {
    fn push(&mut self, effect: Effect) {
        if let Some(slot) = self.effects.get_mut(self.count) {
            *slot = Some(effect);
            self.count += 1;
        }
    }

    /// Interleave the existing particle pool between recipients. Preserve the
    /// full span of the authored move pattern even for a three-way split.
    pub fn sample(&self, index: usize) -> Option<(Transform, usize)> {
        if self.count == 0 {
            return None;
        }
        let lane = index % self.count;
        let sample = index / self.count;
        let length = (PARTICLES - lane).div_ceil(self.count);
        let fraction = sample as f32 / length as f32;
        let angle = fraction * TAU;
        let (sin, cos) = angle.sin_cos();
        match self.effects[lane].as_ref()? {
            Effect::Move(trail) => trail.sample(sample * PARTICLES / length),
            Effect::Ring {
                origin,
                radius,
                color,
            } => {
                let at = *origin + Vec3::new(cos, 0., sin) * *radius;
                let transform = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(-angle))
                    .with_scale(Vec3::new(0.1, 0.055, 0.065) * *radius);
                Some((transform, *color))
            }
            Effect::Burst {
                center,
                phase,
                color,
            } => {
                let weight = (PI * phase).sin().max(0.);
                let direction = Vec3::new(cos, (angle * 3.).sin() * 0.65, sin).normalize();
                let radius = 0.18 + 1.3 * phase;
                let at = *center + direction * radius + Vec3::Y * (weight * 0.44);
                let transform = Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction))
                    .with_scale(Vec3::new(0.08, 0.22, 0.08) * weight);
                Some((transform, *color))
            }
        }
    }
}

#[cfg(test)]
mod native_camera_tests {
    use super::*;
    #[test]
    fn kettlurk_double_station_gaze_targets_opposing_row_without_rotating_other_models() {
        let data=[("KETTLURK","kettlurk",2.1336),("PINIT","pinit",0.254)];
        let samples=data.map(|(id,token,meters)| {
            let rig=crate::regional_species::tests::fixture(token);
            let (min,max)=rig.neutral_bounds;
            let scale=crate::battle_layout::model_scale(id,Some(meters),min,max).unwrap();
            BattleBody::modeled(id,min,max,scale)
        });
        let viewport=Vec2::new(1024.,576.);
        let frame=VisualBattleFrame::default();
        let bounds=BattleUiBounds::default();
        for guardian in 0..4 {
            let mut bodies=[samples[1];4];
            bodies[guardian]=samples[0];
            let (_,formation)=layout(bodies,&frame,viewport,&bounds);
            for i in 0..4 {
                let body=bodies[i];
                let pose=formation.poses[i];
                let target=(formation.origins[i^1]-formation.origins[i]).normalize();
                assert!((pose.rotation*body.authored_forward()).dot(target)>0.98);
                let contact=Vec3::new((body.min.x+body.max.x)*0.5,body.support_y,(body.min.z+body.max.z)*0.5);
                assert!(pose.transform_point(contact).distance(formation.origins[i])<0.0001);
                if i!=guardian {
                    let yaw=if i%2==0 {PI} else {0.};
                    let turn=if i==0||i==3 {-0.17} else {0.17};
                    assert_eq!(pose.rotation,Quat::from_rotation_y(yaw+turn));
                }
            }
        }
    }

    #[test]
    fn witnessed_d4_cave_doubles_expand_real_idle_height_without_scaling_species() {
        // Same actual frame and four earned starters/opponents as the d4
        // 1024x576 paired native capture, not model-shaped mock boxes.
        let data=[
            ("KINDLIT","kindlit",0.3302),
            ("HUSHISS","hushiss",0.5588),
            ("NIBBIN","nibbin",0.2032),
            ("TESSLARV","tesslarv",0.1778),
        ];
        let rigs=data.map(|(_,token,_)|crate::regional_species::tests::fixture(token));
        let bodies=std::array::from_fn(|i|{
            let (id,_,meters)=data[i];
            let rig=&rigs[i];
            let (min,max)=rig.neutral_bounds;
            let factor=crate::battle_layout::model_scale(id,Some(meters),min,max).unwrap();
            let mut body=BattleBody::modeled(id,min,max,factor);
            body.visual_bounds=Some(crate::species_rig::motion::battle_bounds(rig));
            body.with_source_card_envelope(1.)
        });
        let volumes=rigs.each_ref().map(crate::species_rig::motion::battle_idle_view_boxes);
        let idle=volumes.each_ref();
        let mut frame=VisualBattleFrame::default();
        frame.trainers[1]=Some(crystal_render_api::VisualBattleTrainer{
            source_id:"schoolboy".into(),visible:false,release_progress:None,
        });
        let viewport=Vec2::new(1024.,576.);
        // Native d4 old HUD: top row physically ~12%; forced legacy margin
        // 23%; upper edge of ally gauges around y=346 with a visible gap.
        let mut old_ui=BattleUiBounds::default();
        old_ui.reserve(viewport,0.136,0.585);
        let mut old_cache=None;
        let (old,old_formation)=cached_layout(&mut old_cache,bodies,&frame,viewport,&old_ui,true,true,None);
        // The exact wide command/gauge geometry's reserved top and bottom.
        let mut ui=BattleUiBounds::default();
        ui.reserve_modeled_panels(viewport, 78. / 576., 1. - 166. / 576.);
        let safe=ui.for_viewport(viewport);
        assert!(safe.x<0.15 && safe.y>0.70 && safe.y-safe.x>0.56);
        let mut cache=None;
        let (close,formation)=cached_layout(&mut cache,bodies,&frame,viewport,&ui,true,true,Some(idle));
        let (action,again)=cached_layout(&mut cache,bodies,&frame,viewport,&ui,true,false,Some(idle));
        assert_eq!(old_formation.origins,formation.origins);
        assert_eq!(old_formation.poses,formation.poses);
        assert_eq!(formation.poses,again.poses);
        assert_eq!(formation.origins,again.origins);
        let old_rects=neutral_rects(&old,bodies,old_formation,viewport);
        let rects=neutral_rects(&close,bodies,formation,viewport);
        let min_height=|r:[(Vec2,Vec2);4]|r.into_iter().map(|(lo,hi)|(hi.y-lo.y)*viewport.y)
            .fold(f32::INFINITY,f32::min);
        assert!(min_height(rects)>=min_height(old_rects)*1.25,
            "smallest native idle body-pixel height {} vs old {}",min_height(rects),min_height(old_rects));
        assert!(min_height(rects)>=24.,
            "d4 smallest native model still only {} px",min_height(rects));
        for p in native_idle_points(bodies,formation,idle).unwrap(){
            let uv=close.project_point(p,viewport);
            assert!(uv.x>=0.0899 && uv.x<=0.9101 && uv.y>=safe.x && uv.y<=safe.y);
        }
        for p in native_motion_points(bodies,formation,true).unwrap(){
            let uv=action.project_point(p,viewport);
            assert!(uv.x>=0.0899 && uv.x<=0.9101 && uv.y>=safe.x && uv.y<=safe.y);
        }
        for (i,pose) in formation.poses.iter().enumerate(){
            assert_eq!(pose.scale,bodies[i].scale);
        }
        let centers=rects.map(|(lo,hi)|(lo+hi)*0.5);
        assert!(centers[0].x<centers[2].x && centers[1].x<centers[3].x);
        assert!(centers[1].y<centers[0].y && centers[3].y<centers[2].y);
        let (same,_)=cached_layout(&mut cache,bodies,&frame,viewport,&ui,true,true,Some(idle));
        assert_eq!(same,close);
    }

    #[test]
    fn witnessed_cave_doubles_keep_four_station_feet_and_full_native_motion_in_readable_hud() {
        // Exact d684 capture pair and original Pokédex feet/inches. The
        // dedicated source sculpts use the same test rig and motion builder
        // as production; no fabricated cube or resized creature fixture.
        let data = [
            ("KINDLIT", "kindlit", 0.3302),
            ("HUSHISS", "hushiss", 0.5588),
            ("NIBBIN", "nibbin", 0.2032),
            ("TESSLARV", "tesslarv", 0.1778),
        ];
        let bodies = data.map(|(id, token, meters)| {
            let rig = crate::regional_species::tests::fixture(token);
            let (min, max) = rig.neutral_bounds;
            let scale = crate::battle_layout::model_scale(id, Some(meters), min, max).unwrap();
            let mut body = BattleBody::modeled(id, min, max, scale);
            body.visual_bounds = Some(crate::species_rig::motion::battle_bounds(&rig));
            body.with_source_card_envelope(1.)
        });
        let mut frame = VisualBattleFrame::default();
        frame.trainers[1] = Some(crystal_render_api::VisualBattleTrainer {
            source_id: "schoolboy".into(),
            visible: false,
            release_progress: None,
        });
        let viewport = Vec2::new(1280., 800.);
        let ui = BattleUiBounds::default();
        let (wide, old) = layout(bodies, &frame, viewport, &ui);
        let mut cache = None;
        let (action, new) = cached_layout(&mut cache, bodies, &frame, viewport, &ui, true, false,None);
        let (close, _) = cached_layout(&mut cache, bodies, &frame, viewport, &ui, true, true,None);
        assert_eq!(old.origins, new.origins);
        assert_eq!(old.hits, new.hits);
        assert_eq!(old.poses, new.poses);
        assert_eq!(old.scale, new.scale);
        assert!(
            close.distance < wide.distance,
            "native full-motion four-body lens should beat the hidden-trainer picture bank"
        );
        let before = neutral_rects(&wide, bodies, old, viewport);
        let after = neutral_rects(&close, bodies, new, viewport);
        let min_height = |rects: [(Vec2, Vec2); 4]| {
            rects
                .into_iter()
                .map(|(lo, hi)| hi.y - lo.y)
                .fold(f32::INFINITY, f32::min)
        };
        assert!(min_height(after) >= min_height(before) * 1.08);
        for p in native_motion_points(bodies, new, false).unwrap() {
            let uv = close.project_point(p, viewport);
            assert!(uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.23 && uv.y <= 0.75);
        }
        for p in native_motion_points(bodies, new, true).unwrap() {
            let uv = action.project_point(p, viewport);
            assert!(uv.x >= 0.0899 && uv.x <= 0.9101 && uv.y >= 0.23 && uv.y <= 0.75);
        }
        assert!(close.distance < action.distance);
        for i in 0..4 {
            assert_eq!(new.poses[i].scale, bodies[i].scale);
            let contact = Vec3::new(
                (bodies[i].min.x + bodies[i].max.x) * 0.5,
                bodies[i].support_y,
                (bodies[i].min.z + bodies[i].max.z) * 0.5,
            );
            assert!(
                new.poses[i]
                    .transform_point(contact)
                    .distance(new.origins[i])
                    < 1e-5
            );
        }
        let mut unknown = bodies;
        unknown[1].native_motion_bounds = None;
        assert!(native_formation_lens(&wide, unknown, new, viewport, true).is_none());
        let (first, _) = cached_layout(&mut cache, bodies, &frame, viewport, &ui, true, true,None);
        let (again, _) = cached_layout(&mut cache, bodies, &frame, viewport, &ui, true, true,None);
        assert_eq!(first, again);
        let (source, _) = cached_layout(&mut cache, bodies, &frame, viewport, &ui, false, false,None);
        assert_eq!(source, wide);
    }
}
