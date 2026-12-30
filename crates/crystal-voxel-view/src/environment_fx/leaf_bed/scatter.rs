//! Loose leaves and petals on the leading edge of a drift.
//! Keep their poses in the same local coordinates as the tree plot. Mesh
//! handles and paint are shared with the fallen leaves' airborne phase.

use std::collections::HashMap;
use std::f32::consts::PI;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use crystal_render_api::{VisualActorId, VisualPlayerTraversal, VisualWorldFrame};

use super::{Ground, RenderLayers, VOXEL_RENDER_LAYER};
use crate::footing;

#[derive(Clone, Copy)]
struct Step {
    foot: Vec3,
    forward: Vec3,
    stride: f32,
    fast: bool,
    endpoint: IVec2,
}

impl Step {
    fn at(
        frame: &VisualWorldFrame,
        traversal: &VisualPlayerTraversal,
        ground: &Ground<'_>,
        offset: Vec3,
    ) -> Option<Self> {
        if traversal.map_id != frame.map_id {
            return None;
        }
        let step = traversal.step.filter(|v| !v.ledge_jump)?;
        let player = frame.actors.iter().find(|a| a.id == VisualActorId::Player)?;
        if player.source_id.starts_with("surf") || crate::new_bark_actors::is_canoe(player) {
            return None;
        }
        let delta = step.to - step.from;
        let forward = Vec3::new(delta.x, 0., -delta.y).try_normalize()?;
        let p = footing::actor_ground_point(frame, player);
        let foot = ground.meadow(Vec3::new(p.x, 0., -p.y))? - offset;
        Some(Self {
            foot,
            forward,
            stride: frame.tile_size.min_element(),
            fast: player.source_id.ends_with("_bike"),
            endpoint: (step.to - frame.center).round().as_ivec2(),
        })
    }
}

#[derive(Clone, Copy)]
struct Flight {
    target: Vec3,
    rise: f32,
    rotation: f32,
    age: f32,
    duration: f32,
}

struct Loose {
    entity: Entity,
    position: Vec3,
    yaw: f32,
    size: f32,
    flight: Option<Flight>,
    disturbed: Option<IVec2>,
    visible: bool,
}

impl Loose {
    fn lift(&self, step: Step, ground: &Ground<'_>, offset: Vec3) -> Option<Flight> {
        let gap = (self.position - step.foot) / step.stride;
        if gap.y.abs() > 0.17 || gap.xz().length_squared() > 0.91 || gap.dot(step.forward) < -0.18 {
            return None;
        }
        let side = step.forward.cross(Vec3::Y);
        let s = if side.dot(gap) < 0. { -1. } else { 1. };
        let speed = if step.fast { 1.38 } else { 1. };
        let (a, b) = (self.yaw * 4.07).sin_cos();
        let shift = (step.forward * (0.51 + 0.26 * a) + side * (s * (0.78 + 0.29 * b)))
            * step.stride * speed;
        let start = self.position + offset;
        // Keep the whole short arc on one walkable terrace. A rock, water
        // edge or stair interrupts the sweep before the leaf can cross it.
        let mut target = None;
        for fraction in [0.33, 0.67, 1.] {
            let Some(end) = ground.meadow(start + shift * fraction) else { break };
            if (end.y - start.y).abs() > 0.13 * step.stride {
                break;
            }
            target = Some(end - offset + Vec3::Y * (self.size * 0.11));
        }
        Some(Flight {
            target: target?,
            rise: step.stride * (0.43 + 0.16 * b) * speed,
            rotation: s * (1.64 + 1.11 * a),
            age: 0.,
            duration: 0.42 + 0.11 * b + 0.07 * a,
        })
    }

    fn pose(&self, offset: Vec3) -> Transform {
        let mut at = self.position;
        let mut yaw = self.yaw;
        let mut roll = 0.;
        let mut pitch = 0.;
        let mut fold = 0.32;
        if let Some(flight) = self.flight {
            let t = flight.age / flight.duration;
            let reach = t * (2. - t);
            let arc = 4. * t * (1. - t);
            at = at.lerp(flight.target, reach) + Vec3::Y * (flight.rise * arc);
            yaw += flight.rotation * reach;
            roll = (t * PI * 2.).sin() * arc * 1.52;
            pitch = (t * PI).sin() * flight.rotation.signum() * 0.86;
            fold += arc * 0.68;
        }
        Transform {
            translation: at + offset,
            rotation: Quat::from_rotation_y(yaw)
                * Quat::from_rotation_x(pitch)
                * Quat::from_rotation_z(roll),
            scale: Vec3::new(1., fold, 1.) * self.size,
        }
    }
}

/// Only the loose margin moves. The main bed stays in one static mesh.
#[derive(Default)]
pub(super) struct Scatter {
    leaves: HashMap<([u32; 3], u32), Loose>,
    offset: Vec3,
}

impl Scatter {
    pub(super) fn clear(&mut self, commands: &mut Commands) {
        for (_, leaf) in self.leaves.drain() {
            commands.entity(leaf.entity).despawn();
        }
    }

    pub(super) fn keep(
        &mut self,
        commands: &mut Commands,
        key: ([u32; 3], u32),
        position: Vec3,
        yaw: f32,
        size: f32,
        (mesh, ink): (&Handle<Mesh>, &Handle<StandardMaterial>),
    ) {
        let leaf = self.leaves.entry(key).or_insert_with(|| Loose {
            entity: commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(ink.clone()),
                RenderLayers::layer(VOXEL_RENDER_LAYER),
                NotShadowCaster,
            )).id(),
            position,
            yaw,
            size,
            flight: None,
            disturbed: None,
            visible: false,
        });
        leaf.visible = true;
        commands.entity(leaf.entity).insert(leaf.pose(self.offset));
    }

    pub(super) fn trim(&mut self, commands: &mut Commands) {
        self.leaves.retain(|_, leaf| {
            let keep = std::mem::take(&mut leaf.visible);
            if !keep {
                commands.entity(leaf.entity).despawn();
            }
            keep
        });
    }

    pub(super) fn advance(
        &mut self,
        commands: &mut Commands,
        frame: &VisualWorldFrame,
        ground: &Ground<'_>,
        offset: Vec3,
        traversal: Option<&VisualPlayerTraversal>,
        dt: f32,
    ) {
        if self.leaves.is_empty() {
            self.offset = offset;
            return;
        }
        let step = traversal.and_then(|v| Step::at(frame, v, ground, offset));
        for leaf in self.leaves.values_mut() {
            if let Some(step) = step {
                if leaf.flight.is_none() && leaf.disturbed != Some(step.endpoint) {
                    leaf.flight = leaf.lift(step, ground, offset);
                    if leaf.flight.is_some() {
                        leaf.disturbed = Some(step.endpoint);
                    }
                }
            } else {
                leaf.disturbed = None;
            }
            if let Some(mut flight) = leaf.flight {
                flight.age += dt;
                if flight.age >= flight.duration || traversal.is_none() {
                    leaf.position = flight.target;
                    leaf.yaw += flight.rotation;
                    leaf.flight = None;
                } else {
                    leaf.flight = Some(flight);
                }
            } else if self.offset == offset {
                continue;
            }
            commands.entity(leaf.entity).insert(leaf.pose(offset));
        }
        self.offset = offset;
    }
}
