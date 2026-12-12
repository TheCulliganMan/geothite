//! Frame-local two-joint solver for mounted and seated actors.

use bevy::prelude::{Mat4, Quat, Transform, Vec3};

/// The torso and the end joint stay fixed in their own local spaces during
/// a solve. Keep the original matrix multiplication order, iteration limit
/// and stopping threshold. Rebuild only the links affected by each turn.
pub(super) fn solve(
    pose: &mut [Transform],
    [upper, lower, end]: [usize; 3],
    parent: Mat4,
    target: Vec3,
) {
    let parent_rotation = parent.to_scale_rotation_translation().1;
    let end_local = pose[end].to_matrix();
    let mut lower_local = pose[lower].to_matrix();
    for _ in 0..48 {
        let upper_world = parent * pose[upper].to_matrix();
        let lower_world = upper_world * lower_local;
        let endpoint = (lower_world * end_local).transform_point3(Vec3::ZERO);
        if endpoint.distance_squared(target) < 1e-10 {
            break;
        }
        let elbow = lower_world.transform_point3(Vec3::ZERO);
        turn(
            &mut pose[lower].rotation,
            upper_world.to_scale_rotation_translation().1,
            endpoint - elbow,
            target - elbow,
        );
        lower_local = pose[lower].to_matrix();
        let endpoint = (upper_world * lower_local * end_local).transform_point3(Vec3::ZERO);
        let origin = upper_world.transform_point3(Vec3::ZERO);
        turn(
            &mut pose[upper].rotation,
            parent_rotation,
            endpoint - origin,
            target - origin,
        );
    }
}

fn turn(rotation: &mut Quat, parent: Quat, from: Vec3, to: Vec3) {
    if from.length_squared() > 1e-10 && to.length_squared() > 1e-10 {
        let delta = Quat::from_rotation_arc(from.normalize(), to.normalize());
        *rotation = (parent.inverse() * delta * parent * *rotation).normalize();
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    // Full recursive reference recalculates every ancestor after every turn.
    fn world(pose: &[Transform], index: usize) -> Mat4 {
        let parent = index
            .checked_sub(1)
            .map_or(Mat4::IDENTITY, |i| world(pose, i));
        parent * pose[index].to_matrix()
    }

    fn reference(pose: &mut [Transform], target: Vec3) {
        for _ in 0..48 {
            let endpoint = world(pose, 4).transform_point3(Vec3::ZERO);
            if endpoint.distance_squared(target) < 1e-10 {
                break;
            }
            for index in [3, 2] {
                let origin = world(pose, index).transform_point3(Vec3::ZERO);
                let from = world(pose, 4).transform_point3(Vec3::ZERO) - origin;
                let to = target - origin;
                if from.length_squared() > 1e-10 && to.length_squared() > 1e-10 {
                    let delta = Quat::from_rotation_arc(from.normalize(), to.normalize());
                    let parent = world(pose, index - 1).to_scale_rotation_translation().1;
                    pose[index].rotation =
                        (parent.inverse() * delta * parent * pose[index].rotation).normalize();
                }
            }
        }
    }

    #[test]
    fn mounted_limb_matches_recursive_solver_bits_through_a_full_cycle() {
        for step in 0..64 {
            let phase = step as f32 * TAU / 64.;
            let pose = [
                Transform::from_rotation(Quat::from_rotation_y(phase * 0.2)),
                Transform::from_xyz(0.1, 0.45, -0.16)
                    .with_rotation(Quat::from_rotation_z(0.2 * phase.cos()))
                    .with_scale(Vec3::splat(1.13)),
                Transform::from_xyz(0.08, 0.07, -0.12).with_rotation(Quat::from_rotation_x(-1.1)),
                Transform::from_xyz(0., -0.35, 0.04).with_rotation(Quat::from_rotation_x(1.7)),
                Transform::from_xyz(0., -0.32, -0.03),
            ];
            let parent = world(&pose, 1);
            for target in [
                super::super::pedal_center(phase, step % 2),
                Vec3::new(0.215, 0.7365, 0.1965),
                world(&pose, 4).transform_point3(Vec3::ZERO),
                world(&pose, 3).transform_point3(Vec3::ZERO),
                Vec3::splat(3.),
            ] {
                let mut expected = pose;
                let mut actual = pose;
                reference(&mut expected, target);
                super::solve(&mut actual, [2, 3, 4], parent, target);
                for (a, b) in actual.iter().zip(expected) {
                    assert_eq!(a.translation, b.translation);
                    assert_eq!(a.scale, b.scale);
                    assert_eq!(
                        a.rotation.to_array().map(f32::to_bits),
                        b.rotation.to_array().map(f32::to_bits),
                        "step {step}, target {target:?}"
                    );
                }
            }
        }
    }
}
