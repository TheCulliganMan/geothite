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

pub(super) fn layout(
    bodies: [BattleBody; 4],
    frame: &VisualBattleFrame,
    viewport: Vec2,
    bounds: &BattleUiBounds,
) -> (BattleSceneLayout, Formation) {
    let mut layout = BattleSceneLayout::default();
    // A high sightline separates the two rows while preserving the backs of
    // the near pair. No attack, recoil or send-out changes the fitted camera.
    let view = Quat::from_rotation_x(-0.61);
    layout.camera.rotation = view;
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
            Quat::from_rotation_y(yaw + turn)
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
    for side in 0..2 {
        let origin = (origins[side] + origins[side + 2]) * 0.5;
        layout.origins[side] = origin;
        layout.hit_anchors[side] = (hits[side] + hits[side + 2]) * 0.5;
        layout.body_poses[side] = Some(poses[side]);
        if let Some(body) = frame.trainers[side]
            .as_ref()
            .and_then(|t| trainers::body(&t.source_id))
        {
            points.extend(body.corners(Transform::from_translation(origin).with_scale(body.scale)));
        }
    }
    layout.fit_formation(viewport, bounds, &points);
    (
        layout,
        Formation {
            poses,
            origins,
            hits,
            scale,
        },
    )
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
