//! Hand-held street details. The actor owns each attachment. A cart, boat,
//! battle, step or script turn can reclaim the hands on any field sample.

mod geometry;
mod placement;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowReceiver;
use bevy::prelude::{
    Assets, Commands, DetectChangesMut, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Query,
    StandardMaterial, Transform, Vec3, With,
};

use self::placement::Piece;
use super::town_gesture::TownGesture;
use super::trainer_motion::{Gesture, TrainerPose};
use super::{Instance, ModeledActor};
use crate::VOXEL_RENDER_LAYER;
use crate::human_locomotion;
use crate::open_people::PersonRig;

// Grip centres use the same +Y up, +Z forward coordinates as the human
// model. Both arms use the very same beat as the face and weight transfer.
fn grip(action: TownGesture, g: &Gesture, side: usize) -> Option<Vec3> {
    let sign = if side == 0 { 1. } else { -1. };
    let lift = g.signal[side];
    let [left, right] = g.signal;
    Some(match action {
        TownGesture::Wave if side == 1 => {
            Vec3::new(-0.67 - 0.19 * lift, 1.66 + 1.06 * lift, 0.42 + 0.13 * lift)
        }
        TownGesture::Cheer => Vec3::new(sign * (0.56 + 0.21 * lift), 1.64 + 1.25 * lift, 0.45),
        TownGesture::Point if side == 1 => Vec3::new(-0.58, 1.75 + 0.08 * left, 0.48),
        TownGesture::Offer => Vec3::new(0.44 * sign, 1.67 + 0.52 * lift, 0.50 + 0.44 * lift),
        TownGesture::Lift => Vec3::new(0.48 * sign, 1.63 + 0.64 * lift, 0.72 + 0.10 * lift),
        TownGesture::Sketch if side == 0 => Vec3::new(0.32, 1.77 + 0.55 * left, 0.72),
        TownGesture::Sketch => Vec3::new(-0.37 + 0.22 * right, 1.67 + 0.66 * right, 0.55),
        TownGesture::WarmHands => Vec3::new(0.235 * sign, 1.77 + 0.81 * (left + right) * 0.5, 0.66),
        TownGesture::Tend if side == 0 => Vec3::new(0.36, 1.72 - 0.13 * g.reach[0], 0.62),
        TownGesture::Tend => Vec3::new(-0.53, 1.97 + 0.93 * right, 0.66),
        TownGesture::Reel if side == 0 => Vec3::new(0.32, 1.72 + 0.77 * left, 0.63 + 0.14 * left),
        TownGesture::Reel => Vec3::new(-0.57, 1.67 + 0.33 * right, 0.48),
        TownGesture::LookUp => {
            let up = left / 0.68;
            Vec3::new(
                0.34 * sign + 0.49 * g.look * up,
                1.84 + 1.19 * up,
                0.71 + 0.13 * up * (1. - up),
            )
        }
        _ => return None,
    })
}

// The mitt extends just past the wrist. Treat it as the last part of the
// forearm when solving the two links. Elbows fold outside the jacket.
const PALM: f32 = 0.122;

fn solve(shoulder: Vec3, target: Vec3, upper: f32, lower: f32, side: usize) -> [Vec3; 2] {
    let delta = target - shoulder;
    let axis = delta.normalize();
    let range = delta
        .length()
        .clamp((upper - lower).abs() + 0.001, upper + lower - 0.001);
    let along = (upper * upper + range * range - lower * lower) / (2. * range);
    let away = (upper * upper - along * along).max(0.).sqrt();
    let pole = Vec3::new(if side == 0 { 0.68 } else { -0.68 }, -1., -0.26);
    let arm = axis * along + pole.reject_from_normalized(axis).normalize() * away;
    [arm, axis * range - arm]
}

pub(crate) fn directions(
    trainer: Option<TrainerPose>,
    gesture: &Gesture,
    rig: &PersonRig,
    pose: &[Transform],
    [upper, lower, wrist]: [usize; 3],
    side: usize,
) -> Option<[Vec3; 2]> {
    let target = grip(trainer?.town?, gesture, side)?;
    let shoulder = human_locomotion::world(rig, pose, upper).w_axis.truncate();
    Some(solve(
        shoulder,
        target,
        pose[lower].translation.length(),
        pose[wrist].translation.length() + PALM,
        side,
    ))
}

fn hands(rig: &PersonRig, pose: &[Transform]) -> [Vec3; 2] {
    // The two named hand bones in northstar_people::BONES. Read through
    // the skin palette so the prop follows the final pose, even at low LOD.
    [7, 10].map(|slot| {
        let wrist = rig.skin_nodes[usize::from(rig.northstar_bones[slot])];
        let elbow = rig.parents[wrist].expect("standing hand requires its forearm");
        let forearm = human_locomotion::world(rig, pose, elbow);
        let axis = pose[wrist].translation;
        forearm.transform_point3(axis + axis.normalize() * PALM) - Vec3::Y * rig.floor
    })
}

#[derive(Default)]
pub(super) struct Library(HashMap<Piece, Handle<Mesh>>);

#[derive(Default)]
pub(super) struct Carried([Option<(Piece, Entity)>; 3]);

impl Library {
    pub(super) fn sync(
        &mut self,
        instance: &mut Instance,
        address: Option<(&str, u32)>,
        material: &Handle<StandardMaterial>,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        transforms: &mut Query<&mut Transform, With<ModeledActor>>,
    ) {
        let person = &instance.person;
        let action = person.trainer_pose.and_then(|pose| pose.town);
        let mut carried = instance.carried.take().unwrap_or_default();
        let parts = action.zip(address).map(|(activity, (map, slot))| {
            placement::parts(
                activity,
                map,
                slot,
                hands(&person.rig, person.sampled_pose()),
            )
        });
        for (entry, next) in carried.0.iter_mut().zip(parts.unwrap_or_default()) {
            if let Some((old, entity)) = *entry {
                if let Some((piece, transform)) = next
                    && old == piece
                    && let Ok(mut current) = transforms.get_mut(entity)
                {
                    current.set_if_neq(transform);
                    continue;
                }
                commands.entity(entity).despawn();
                *entry = None;
            }
            if let Some((piece, transform)) = next {
                let mesh = self
                    .0
                    .entry(piece)
                    .or_insert_with(|| meshes.add(geometry::build(piece).into_mesh()));
                let entity = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        transform,
                        ModeledActor,
                        NotShadowReceiver,
                        RenderLayers::layer(VOXEL_RENDER_LAYER),
                    ))
                    .id();
                commands.entity(instance.entity).add_child(entity);
                *entry = Some((piece, entity));
            }
        }
        if parts.is_some() {
            instance.carried = Some(carried);
        }
    }
}
