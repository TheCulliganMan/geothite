//! Bicycle geometry contains no baked human. Riders use the shared weighted skin.
use crate::human_locomotion::{bend_spine, rotate_world, world as joint_world};
use crate::mesh::SurfaceMeshData;
use crate::new_bark_actors::character_meshes::CharacterKind;
use bevy::prelude::*;
use std::f32::consts::TAU;
mod chassis;
mod limb;
mod mechanism;
mod paddle_stroke;
mod riding;
mod steering_arm_roll;

pub(crate) use chassis::mesh;
pub(crate) use mechanism::{BikeMeshes, Mechanism};
pub(crate) use paddle_stroke::{PaddleStroke, fit_grips};
pub(crate) use riding::Ride;

// Outer tyre radius, including its tube cross-section, rests on y=0.
const TIRE_RADIUS: f32 = 0.025;
const WHEEL_HEIGHT: f32 = 0.205 + TIRE_RADIUS;
pub(crate) const REAR_AXLE: f32 = -0.37;

pub(crate) fn tube(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, radius: f32, color: [f32; 4]) {
    let axis = (b - a).normalize();
    let u = axis
        .cross(if axis.x.abs() < 0.8 { Vec3::X } else { Vec3::Y })
        .normalize();
    let v = axis.cross(u);
    let base = mesh.positions.len() as u32;
    for point in [a, b] {
        for i in 0..16 {
            let angle = i as f32 / 16.0 * TAU;
            let n = u * angle.cos() + v * angle.sin();
            mesh.positions.push((point + n * radius).to_array());
            mesh.normals.push(n.to_array());
            mesh.uvs.push([0.0, 0.0]);
            mesh.colors.push(color);
        }
    }
    for i in 0..16u32 {
        let j = (i + 1) % 16;
        mesh.indices.extend([
            base + i,
            base + j,
            base + 16 + i,
            base + j,
            base + 16 + j,
            base + 16 + i,
        ]);
    }
    for (point, n, ring, reverse) in [(a, -axis, 0, true), (b, axis, 16, false)] {
        let center = mesh.positions.len() as u32;
        mesh.positions.push(point.to_array());
        mesh.normals.push(n.to_array());
        mesh.uvs.push([0.0, 0.0]);
        mesh.colors.push(color);
        for i in 0..16u32 {
            let j = (i + 1) % 16;
            let mut triangle = [center, base + ring + i, base + ring + j];
            if reverse {
                triangle.swap(1, 2);
            }
            mesh.indices.extend(triangle);
        }
    }
}

const FRONT_AXLE: f32 = 0.40;
const HEADSET: Vec3 = Vec3::new(0., 0.56, 0.33);
pub(crate) const BAR: Vec3 = Vec3::new(0., 0.743, 0.292);
const SADDLE: Vec3 = Vec3::new(0., 0.553, -0.12);
const CRANK: Vec3 = Vec3::new(0., 0.265, -0.015);
const THROW: f32 = 0.078;

/// The step-through frame is sized to the two 1.19 m North Star players.
/// A taller city rider needs the same reach from saddle to pedal. Keep the
/// wheels round and the handlebars in proportion even on a narrow build.
pub(crate) fn frame_scale(kind: CharacterKind) -> f32 {
    if let CharacterKind::Northstar(model) = kind {
        let rider = model.design();
        if matches!(rider.semantic_source(), "mn_city_cyclist_m" | "mn_city_cyclist_f") {
            return rider.height / 1.19;
        }
    }
    1.
}

/// A positive rotation about the axle moves the forward pedal down on
/// the power stroke. The rig and the prop use exactly the same path.
fn pedal_center(phase: f32, side: usize) -> Vec3 {
    let sign = if side == 0 { 1. } else { -1. };
    CRANK + Quat::from_rotation_x(phase) * Vec3::new(sign * 0.11, 0., sign * THROW)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the supplied external character GLBs"]
    fn mounted_world_cache_preserves_recursive_matrix_bits_and_resets_each_pose() {
        let rig = crate::open_people::get("human-male").unwrap();
        let mut transforms = rig.nodes.clone();
        let mut cache = vec![None; transforms.len()];
        for step in 0..32 {
            rig.sample(
                "Idle",
                step as f32 / 32. * rig.duration("Idle"),
                &mut transforms,
            );
            pose(
                rig,
                &mut transforms,
                Ride::at_phase(step as f32 / 32. * TAU),
                Vec3::splat(0.35),
                None,
            );
            cache.fill(None);
            for node in (0..transforms.len()).rev() {
                assert_eq!(
                    joint_world(rig, &transforms, node)
                        .to_cols_array()
                        .map(f32::to_bits),
                    cached_joint_world(rig, &transforms, node, &mut cache)
                        .to_cols_array()
                        .map(f32::to_bits)
                );
            }
        }
    }
    #[test]
    fn tread_follows_the_fork_and_stays_under_the_hubs_when_banked() {
        let mut ride = Ride::default();
        let frame = Transform::from_xyz(5., 2., 4.).with_scale(Vec3::splat(17.));
        let [back, front] = ride.tires(&frame);
        assert!(back.abs_diff_eq(frame.transform_point(Vec3::Z * REAR_AXLE), 1e-5));
        assert!(front.abs_diff_eq(frame.transform_point(Vec3::Z * FRONT_AXLE), 1e-5));
        ride.steer = 0.22;
        let [fixed, turned] = ride.tires(&frame);
        assert_eq!(back, fixed);
        assert!(turned.x > front.x && (turned.y - front.y).abs() < 1e-5);
        let banked = frame.with_rotation(Quat::from_rotation_z(-0.17));
        let [rear, _] = ride.tires(&banked);
        let hub = banked.transform_point(Vec3::new(0., WHEEL_HEIGHT, REAR_AXLE));
        assert!(rear.x < hub.x && rear.x > back.x);
        assert!((rear.y - back.y).abs() < 0.01);
        let pitch = Quat::from_rotation_x(-0.34);
        let incline = banked.with_rotation(pitch * banked.rotation);
        for (flat, tilted) in ride.tires(&banked).into_iter().zip(ride.tires(&incline)) {
            let expected = pitch * (flat - frame.translation) + frame.translation;
            assert!(tilted.abs_diff_eq(expected, 0.0001));
        }
    }

    #[test]
    fn mounted_pedals_follow_crank_without_tilting_or_syncing_other_riders() {
        use bevy::ecs::world::CommandQueue;
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        let mut meshes = Assets::<Mesh>::default();
        let mut commands = Commands::new(&mut queue, &world);
        let root_a = commands.spawn(Transform::default()).id();
        let root_b = commands.spawn(Transform::default()).id();
        let parts = BikeMeshes::new(&mut meshes);
        let mut a = parts.spawn(&mut commands, Handle::default(), root_a, Ride::default());
        let b = parts.spawn(&mut commands, Handle::default(), root_b, Ride::at_phase(0.73));
        queue.apply(&mut world);
        a.apply(&mut Commands::new(&mut queue, &world), Ride::default());
        assert!(
            queue.is_empty(),
            "a stationary bicycle retains the pedal transforms"
        );
        let other = *world.get::<Transform>(b.crank).unwrap();
        for step in 0..32 {
            let mut commands = Commands::new(&mut queue, &world);
            a.apply(&mut commands, Ride::at_phase(step as f32 / 32. * TAU));
            queue.apply(&mut world);
            assert_eq!(*world.get::<Transform>(b.crank).unwrap(), other);
            let crank = world.get::<Transform>(a.crank).unwrap();
            let crank_mesh = meshes
                .get(&world.get::<Mesh3d>(a.crank).unwrap().0)
                .unwrap();
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) =
                crank_mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("crank positions");
            };
            for platform in a.platforms {
                let pad = world.get::<Transform>(platform).unwrap();
                assert_eq!(
                    pad.rotation,
                    Quat::IDENTITY,
                    "shoe platform must stay level"
                );
                assert!(
                    pad.translation.y - 0.016 > 0.,
                    "pedal must clear the ground"
                );
                let gap = vertices
                    .iter()
                    .map(|p| {
                        crank
                            .to_matrix()
                            .transform_point3(Vec3::from_array(*p))
                            .distance(pad.translation)
                    })
                    .fold(f32::INFINITY, f32::min);
                assert!(gap < 1e-6, "actual crank mesh misses its platform: {gap}");
                assert_eq!(world.get::<ChildOf>(platform).unwrap().parent(), root_a);
            }
        }
    }

    #[test]
    fn bicycle_surfaces_have_finite_unit_normals_and_outward_triangles() {
        let wheel = chassis::wheel();
        let bottom = wheel.positions.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!((bottom + WHEEL_HEIGHT).abs() < 1e-6, "tyres must rest on the floor");
        for m in [mesh(false), mesh(true), wheel, chassis::fork(), chassis::crank(), chassis::pedal()] {
            assert_eq!(m.positions.len(), m.normals.len());
            assert_eq!(m.positions.len(), m.colors.len());
            for n in &m.normals {
                let n = Vec3::from_array(*n);
                assert!(n.is_finite() && (n.length() - 1.0).abs() < 1e-5);
            }
            for face in m.indices.chunks_exact(3) {
                let a = Vec3::from_array(m.positions[face[0] as usize]);
                let b = Vec3::from_array(m.positions[face[1] as usize]);
                let c = Vec3::from_array(m.positions[face[2] as usize]);
                let normal = face
                    .iter()
                    .map(|&i| Vec3::from_array(m.normals[i as usize]))
                    .sum::<Vec3>();
                assert!(
                    (b - a).cross(c - a).dot(normal) > 0.0,
                    "inward bicycle triangle"
                );
            }
        }
    }
}

fn cached_joint_world(
    rig: &crate::open_people::PersonRig,
    pose: &[Transform],
    node: usize,
    cache: &mut [Option<Mat4>],
) -> Mat4 {
    if let Some(matrix) = cache[node] {
        return matrix;
    }
    let parent = rig.parents[node]
        .map(|parent| cached_joint_world(rig, pose, parent, cache))
        .unwrap_or(Mat4::IDENTITY);
    let matrix = parent * pose[node].to_matrix();
    cache[node] = Some(matrix);
    matrix
}

/// Include the final painted body in the mounted culling envelope. A weighted
/// vertex lies inside the union of its contributing joint boxes, so this avoids
/// reskinning every vertex for every sample during asset construction.
pub(crate) fn body_bounds(
    rig: &crate::open_people::PersonRig,
    positions: &[[f32; 3]],
    ids: &[[u16; 4]],
    weights: &[[f32; 4]],
    scale: Vec3,
    head_scale: f32,
    hand_scale: f32,
) -> (Vec3, Vec3) {
    let _trace = crate::loading_trace::span(
        "actor.mounted_envelope",
        || serde_json::json!({"vertices":positions.len()}),
    );
    let mut boxes =
        vec![(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); rig.skin_nodes.len()];
    for ((p, ids), weights) in positions.iter().zip(ids).zip(weights) {
        let p = Vec3::from_array(*p);
        for i in 0..4 {
            if weights[i] > 0. {
                let bounds = &mut boxes[ids[i] as usize];
                bounds.0 = bounds.0.min(p);
                bounds.1 = bounds.1.max(p);
            }
        }
    }
    let mut bounds = rig.bounds;
    let mut transforms = rig.nodes.clone();
    let mut world = vec![None; transforms.len()];
    for idle in 0..8 {
        for step in 0..73 {
            rig.sample(
                "Idle",
                idle as f32 / 8. * rig.duration("Idle"),
                &mut transforms,
            );
            if step < 64 {
                let ride = Ride::at_phase(step as f32 / 64. * TAU);
                pose(rig, &mut transforms, ride, scale, None);
            } else if step < 68 {
                // Seated soles extend below the cushion-centered actor root.
                // Include them in the same production skin culling envelope.
                seat_pose(rig, &mut transforms, scale, 0.15 * (step - 63) as f32);
            } else {
                surf_pose(
                    rig,
                    &mut transforms,
                    scale,
                    0.15 + (step - 68) as f32 * 0.08,
                );
            }
            transforms[rig.skin_nodes[rig.head_joint]].scale *= head_scale;
            for hand in &rig.hand_joints {
                for &joint in hand {
                    let node = rig.skin_nodes[joint];
                    let mut parent = rig.parents[node];
                    let mut descendant = false;
                    while let Some(ancestor) = parent {
                        if hand.iter().any(|&j| rig.skin_nodes[j] == ancestor) {
                            descendant = true;
                            break;
                        }
                        parent = rig.parents[ancestor];
                    }
                    if !descendant {
                        transforms[node].scale *= hand_scale;
                    }
                }
            }
            // The pose is final here. All joint boxes share ancestor matrices;
            // retain the recursive multiplication order and reset each pose.
            world.fill(None);
            let inverse = cached_joint_world(rig, &transforms, rig.mesh_node, &mut world).inverse();
            for (joint, &(min, max)) in boxes.iter().enumerate() {
                if !min.is_finite() {
                    continue;
                }
                let matrix = inverse
                    * cached_joint_world(rig, &transforms, rig.skin_nodes[joint], &mut world)
                    * rig.inverse_binds[joint];
                for x in [min.x, max.x] {
                    for y in [min.y, max.y] {
                        for z in [min.z, max.z] {
                            let p = matrix.transform_point3(Vec3::new(x, y, z));
                            assert!(p.is_finite(), "invalid mounted body envelope");
                            bounds.0 = bounds.0.min(p);
                            bounds.1 = bounds.1.max(p);
                        }
                    }
                }
            }
        }
    }
    // Allow for moving wrists, the head leading a turn and the load
    // transfer over the saddle that a straight-ahead pedal sample omits.
    let margin = Vec3::new(0.10, 0.036, 0.085) / scale;
    (bounds.0 - margin, bounds.1 + margin)
}

fn wrist_node(rig: &crate::open_people::PersonRig, side: usize) -> usize {
    let hand = &rig.hand_joints[side];
    let joint = hand
        .iter()
        .find(|&&joint| {
            rig.parents[rig.skin_nodes[joint]]
                .is_none_or(|parent| !hand.iter().any(|&other| rig.skin_nodes[other] == parent))
        })
        .expect("mounted supplied rig requires a wrist");
    rig.skin_nodes[*joint]
}

fn foot_node(rig: &crate::open_people::PersonRig, side: usize) -> usize {
    let shin = rig.skin_nodes[rig.leg_joints[side][1]];
    *rig.skin_nodes
        .iter()
        .find(|&&node| rig.parents[node] == Some(shin))
        .expect("mounted supplied rig requires a foot")
}

// Two-joint CCD retains the seeded bend direction and bone lengths. Targets
// are in the supplied hierarchy's world coordinates, before the actor root.
fn solve_limb(
    rig: &crate::open_people::PersonRig,
    pose: &mut [Transform],
    upper: usize,
    lower: usize,
    end: usize,
    target: Vec3,
) {
    if rig.parents[lower] == Some(upper) && rig.parents[end] == Some(lower) {
        let parent = rig.parents[upper]
            .map(|node| joint_world(rig, pose, node))
            .unwrap_or(Mat4::IDENTITY);
        limb::solve(pose, [upper, lower, end], parent, target);
        return;
    }
    // Retain the complete hierarchy for imported limbs with helper nodes.
    for _ in 0..48 {
        let endpoint = joint_world(rig, pose, end).transform_point3(Vec3::ZERO);
        if endpoint.distance_squared(target) < 1e-10 {
            break;
        }
        for node in [lower, upper] {
            let origin = joint_world(rig, pose, node).transform_point3(Vec3::ZERO);
            let from = joint_world(rig, pose, end).transform_point3(Vec3::ZERO) - origin;
            let to = target - origin;
            if from.length_squared() > 1e-10 && to.length_squared() > 1e-10 {
                rotate_world(
                    rig,
                    pose,
                    node,
                    Quat::from_rotation_arc(from.normalize(), to.normalize()),
                );
            }
        }
    }
}

/// Pose the actual weighted rider against bike-local contact targets. Scale
/// is the production person root scale, including the player's width.
///
/// # Panics
///
/// Expects the supplied rider hierarchy, including both arms, hands and legs.
pub(crate) fn pose(
    rig: &crate::open_people::PersonRig,
    transforms: &mut [Transform],
    ride: Ride,
    scale: Vec3,
    fitted: Option<&crate::human_locomotion::HumanLocomotion>,
) {
    let strength = 1.;
    #[cfg(all(feature = "people-review", not(target_arch = "wasm32")))]
    let strength = std::env::var("CRYSTAL_PEOPLE_REVIEW_BICYCLE_ARM_UNTWIST")
        .map(|value| value.parse().expect("bicycle arm untwist must be a number"))
        .unwrap_or(strength);
    pose_with_arm_roll(rig, transforms, ride, scale, fitted, strength);
}

fn pose_with_arm_roll(
    rig: &crate::open_people::PersonRig,
    transforms: &mut [Transform],
    ride: Ride,
    scale: Vec3,
    fitted: Option<&crate::human_locomotion::HumanLocomotion>,
    strength: f32,
) {
    let target = |p: Vec3| p / scale + Vec3::Y * rig.floor;
    let hips = rig.skin_nodes[rig.hips_joint];
    let desired_hips = target(ride.hips());
    let parent = rig.parents[hips]
        .map(|p| joint_world(rig, transforms, p))
        .unwrap_or(Mat4::IDENTITY);
    transforms[hips].translation = parent.inverse().transform_point3(desired_hips);
    let (chest, head) = ride.upper_body();
    bend_spine(rig, transforms, chest, if fitted.is_some() { 0.31 } else { 0. });
    rotate_world(rig, transforms, rig.skin_nodes[rig.head_joint], head);
    let arms = rig.arm_chains();
    let steer = ride.handlebar();
    crate::human_idle::arm_reach::shoulders(
        rig,
        transforms,
        arms,
        [-0.105 + 0.32 * ride.steer, 0.105 + 0.32 * ride.steer],
    );
    for (side, chain) in arms.into_iter().enumerate() {
        let sign = if side == 0 { 1. } else { -1. };
        let pedal = ride.platform(side);
        let thigh = rig.skin_nodes[rig.leg_joints[side][0]];
        let shin = rig.skin_nodes[rig.leg_joints[side][1]];
        let foot = foot_node(rig, side);
        // Rotate the bind shoe and its ankle around the platform together.
        // Idle ankle motion would move the sole through the pedal.
        let foot_rest = joint_world(rig, &rig.nodes, foot);
        let foot_rotation = foot_rest.to_scale_rotation_translation().1;
        rotate_world(rig, transforms, thigh, Quat::from_rotation_x(-1.1));
        rotate_world(rig, transforms, shin, Quat::from_rotation_x(1.7));
        // Preserve the fitted player sole clearance, then account for the
        // taller NPC's floor-to-ankle distance without stretching its bones.
        let ankle_clearance = 0.0775
            + (foot_rest.transform_point3(Vec3::ZERO).y - rig.floor)
                * (scale.y - 1.20 / rig.height);
        let mut ankle = pedal.transform_point(Vec3::new(0., ankle_clearance, -0.035));
        let mut sole = pedal.rotation * foot_rotation;
        let brace = ride.brace(side);
        if brace > 0. {
            let tilt = Quat::from_rotation_y(sign * 0.18) * Quat::from_rotation_x(0.63);
            let reach = fitted.map_or(0.131, |gait| gait.sole_depth(side, tilt) * scale.y);
            let road = Vec3::new(sign * 0.183, reach, 0.046);
            let arc = 4. * brace * (1. - brace);
            ankle = ankle.lerp(road, brace) + Vec3::new(sign * 0.042, 0.037, 0.022) * arc;
            sole = pedal.rotation.slerp(tilt, brace) * foot_rotation;
        }
        solve_limb(rig, transforms, thigh, shin, foot, target(ankle));
        let current = joint_world(rig, transforms, foot)
            .to_scale_rotation_translation()
            .1;
        rotate_world(rig, transforms, foot, sole * current.inverse());
        let wrist = chain[2];
        let (grip, hand) = if fitted.is_some() {
            // North Star digits run out along the bind arm. Place the heel
            // of the palm behind the rubber and turn the thumb inwards.
            let bind = joint_world(rig, &rig.nodes, wrist).to_scale_rotation_translation().1;
            let hand = Quat::from_rotation_x(0.10)
                * Quat::from_rotation_y(-sign * std::f32::consts::FRAC_PI_2)
                * bind;
            (BAR + Vec3::new(sign * 0.224, 0.039, -0.019), hand)
        } else {
            let clearance = if side == 1 {
                (scale.y * rig.height - 1.20).max(0.) * 0.01
            } else {
                0.
            };
            let grip = BAR + Vec3::new(sign * 0.215, 0.0165 + clearance, -0.0535 - clearance);
            let hand = Quat::from_rotation_x(1.05)
                * if side == 0 {
                    Quat::IDENTITY
                } else {
                    Quat::from_rotation_y(std::f32::consts::PI)
                };
            (grip, hand)
        };
        let contact = HEADSET + steer * (grip - HEADSET);
        crate::human_idle::arm_reach::place_wrist(
            rig,
            transforms,
            chain,
            target(contact),
            Vec3::new(sign * 0.51, -0.83, -1.),
        );
        let desired = steer * hand;
        let current = joint_world(rig, transforms, wrist)
            .to_scale_rotation_translation()
            .1;
        rotate_world(rig, transforms, wrist, desired * current.inverse());
    }
    // Short North Star fingers close around the bar with the same
    // knuckle calibration used for the paddle in HumanIdle.
    if fitted.is_none() {
        for &finger in &rig.finger_nodes {
            transforms[finger].rotation = rig.nodes[finger]
                .rotation
                .slerp(transforms[finger].rotation, 0.55)
                .normalize();
        }
        let thumb = rig.thumb_nodes[1].expect("mounted supplied rig requires a right thumb base");
        let bend = steer * Quat::from_rotation_x(-0.27) * steer.inverse();
        rotate_world(rig, transforms, thumb, bend);
    }
    // IK fixes the elbow and wrist positions, but retains axial roll from
    // the imported combat Idle. Use the bind arm's swing while retaining the
    // complete forearm/hand frame and its fitted contact with the grip.
    steering_arm_roll::align(rig, transforms, strength);
}

/// Fit the rider's legs around a narrow back or fold them onto a broad back.
/// The Pokémon keeps its physical size and the supplied bones keep their lengths.
pub(crate) fn surf_pose(
    rig: &crate::open_people::PersonRig,
    transforms: &mut [Transform],
    scale: Vec3,
    half_width: f32,
) {
    let target = |point: Vec3| point / scale + Vec3::Y * rig.floor;
    let hips = rig.skin_nodes[rig.hips_joint];
    let parent = rig.parents[hips]
        .map(|p| joint_world(rig, transforms, p))
        .unwrap_or(Mat4::IDENTITY);
    transforms[hips].translation = parent
        .inverse()
        .transform_point3(target(Vec3::new(0., 0.09, 0.)));
    for side in 0..2 {
        let sign = if side == 0 { 1. } else { -1. };
        let thigh = rig.skin_nodes[rig.leg_joints[side][0]];
        let shin = rig.skin_nodes[rig.leg_joints[side][1]];
        let foot = foot_node(rig, side);
        rotate_world(rig, transforms, thigh, Quat::from_rotation_x(-1.1));
        rotate_world(rig, transforms, shin, Quat::from_rotation_x(1.7));
        // A shell wider than the rider's legs must support their feet on top;
        // forcing the small-mount straddle would put both shins inside it.
        let folded = ((half_width - 0.24) / 0.18).clamp(0., 1.);
        solve_limb(
            rig,
            transforms,
            thigh,
            shin,
            foot,
            target(Vec3::new(
                sign * (half_width + 0.07).clamp(0.22, 0.38),
                -0.26 + 0.42 * folded,
                0.06 + 0.20 * folded,
            )),
        );
        let level = joint_world(rig, &rig.nodes, foot)
            .to_scale_rotation_translation()
            .1;
        let current = joint_world(rig, transforms, foot)
            .to_scale_rotation_translation()
            .1;
        rotate_world(rig, transforms, foot, level * current.inverse());
        let wrist = wrist_node(rig, side);
        let lower = rig.parents[wrist].unwrap();
        let upper = rig.parents[lower].unwrap();
        solve_limb(
            rig,
            transforms,
            upper,
            lower,
            wrist,
            target(Vec3::new(sign * 0.18, 0.16, 0.26)),
        );
    }
    crate::hand_pose::relax(rig, transforms);
}

#[cfg(test)]
mod mounted_tests {
    use super::*;
    #[test]
    #[ignore = "requires supplied rider rigs in CRYSTAL_OPEN_MODEL_ROOT"]
    fn surf_pose_folds_feet_above_broad_backs_without_stretching_bones() {
        let root = std::path::PathBuf::from(std::env::var_os("CRYSTAL_OPEN_MODEL_ROOT").unwrap());
        for name in ["human-male", "human-female"] {
            let rig = crate::open_people::PersonRig::parse(
                &std::fs::read(root.join(format!("people/kenney/{name}.glb"))).unwrap(),
            )
            .unwrap();
            let scale = Vec3::splat(1.20 / rig.height);
            for half_width in [0.12, 0.30, 0.50, 0.80] {
                let mut transforms = rig.nodes.clone();
                rig.sample("Idle", 0., &mut transforms);
                let before = transforms.clone();
                surf_pose(&rig, &mut transforms, scale, half_width);
                for (node, transform) in transforms.iter().enumerate() {
                    assert_eq!(
                        transform.scale, before[node].scale,
                        "the rider never stretches to fit"
                    );
                    if node != rig.skin_nodes[rig.hips_joint] {
                        assert_eq!(transform.translation, before[node].translation);
                    }
                }
                for side in 0..2 {
                    let ankle = (joint_world(&rig, &transforms, foot_node(&rig, side))
                        .transform_point3(Vec3::ZERO)
                        - Vec3::Y * rig.floor)
                        * scale;
                    if half_width >= 0.50 {
                        assert!(
                            ankle.y > 0.12,
                            "broad backs support both feet above the seat: {ankle:?}"
                        );
                    } else if half_width == 0.12 {
                        assert!(ankle.y < -0.20, "narrow mounts retain a hanging straddle");
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "requires supplied rider rigs in CRYSTAL_OPEN_MODEL_ROOT"]
    fn supplied_mounted_riders_reach_saddle_grips_and_pedal_circle() {
        let root = std::path::PathBuf::from(std::env::var_os("CRYSTAL_OPEN_MODEL_ROOT").unwrap());
        for (name, width) in [("human-male", 1.0), ("human-female", 0.94)] {
            let rig = crate::open_people::PersonRig::parse(
                &std::fs::read(root.join(format!("people/kenney/{name}.glb"))).unwrap(),
            )
            .unwrap();
            let unit = 1.20 / rig.height;
            let scale = Vec3::new(unit * width, unit, unit);
            for step in 0..32 {
                let phase = step as f32 / 32. * std::f32::consts::TAU;
                let mut transforms = rig.nodes.clone();
                rig.sample("Idle", 0., &mut transforms);
                let before = transforms.clone();
                pose(&rig, &mut transforms, Ride::at_phase(phase), scale, None);
                let position = |node| {
                    (joint_world(&rig, &transforms, node).transform_point3(Vec3::ZERO)
                        - Vec3::Y * rig.floor)
                        * scale
                };
                assert!(
                    position(rig.skin_nodes[rig.hips_joint]).distance(SADDLE + Vec3::Y * 0.038)
                        < 0.0001
                );
                for side in 0..2 {
                    let sign = if side == 0 { 1. } else { -1. };
                    let angle = phase + if side == 0 { 0. } else { std::f32::consts::PI };
                    let grip = BAR + Vec3::new(sign * 0.215, 0.015, -0.055);
                    let grip_error = position(wrist_node(&rig, side)).distance(grip);
                    let ankle_error = position(foot_node(&rig, side)).distance(Vec3::new(
                        sign * 0.11,
                        0.3425 - 0.078 * angle.sin(),
                        -0.050 + 0.078 * angle.cos(),
                    ));
                    assert!(
                        grip_error < 0.006,
                        "{name} step{step} side{side} grip error {grip_error}"
                    );
                    assert!(
                        ankle_error < 0.006,
                        "{name} step{step} side{side} ankle error {ankle_error}"
                    );
                }
                for (i, t) in transforms.iter().enumerate() {
                    assert!(t.rotation.is_finite() && (t.rotation.length() - 1.).abs() < 1e-5);
                    assert_eq!(t.scale, before[i].scale);
                    if i != rig.skin_nodes[rig.hips_joint] {
                        assert_eq!(t.translation, before[i].translation);
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "requires supplied rider rigs in CRYSTAL_OPEN_MODEL_ROOT"]
    fn supplied_steering_untwist_preserves_elbows_and_complete_hand_frames() {
        let root = std::path::PathBuf::from(std::env::var_os("CRYSTAL_OPEN_MODEL_ROOT").unwrap());
        for (name, height, width) in [
            ("human-male", 1.20, 1.0),
            ("human-female", 1.20, 0.94),
            ("human-male", 1.38, 1.22),
        ] {
            let rig = crate::open_people::PersonRig::parse(
                &std::fs::read(root.join(format!("people/kenney/{name}.glb"))).unwrap(),
            )
            .unwrap();
            let unit = height / rig.height;
            let scale = Vec3::new(unit * width, unit, unit);
            let mut changes = 0;
            for step in 0..32 {
                let mut before = rig.nodes.clone();
                rig.sample("Idle", step as f32 * 0.17, &mut before);
                let mut after = before.clone();
                let phase = step as f32 / 32. * TAU;
                let ride = Ride::at_phase(phase);
                pose_with_arm_roll(&rig, &mut before, ride, scale, None, 0.);
                pose_with_arm_roll(&rig, &mut after, ride, scale, None, 1.);
                for side in 0..2 {
                    let wrist = wrist_node(&rig, side);
                    let lower = rig.parents[wrist].unwrap();
                    let upper = rig.parents[lower].unwrap();
                    changes += usize::from(
                        before[upper].rotation.dot(after[upper].rotation).abs() < 0.99999,
                    );
                    // The whole elbow/hand frame, including grip orientation
                    // and posed fingertips, survives the upper-arm correction.
                    for node in std::iter::once(lower)
                        .chain(rig.hand_joints[side].iter().map(|&j| rig.skin_nodes[j]))
                    {
                        let a = joint_world(&rig, &before, node).to_cols_array();
                        let b = joint_world(&rig, &after, node).to_cols_array();
                        assert!(
                            a.iter().zip(b).all(|(a, b)| (*a - b).abs() < 0.00002),
                            "{name} step{step} steering contact frame moved at node {node}"
                        );
                    }
                }
                for (a, b) in before.iter().zip(&after) {
                    assert_eq!(a.translation, b.translation);
                    assert_eq!(a.scale, b.scale);
                }
            }
            assert!(changes > 32, "{name} retained the imported upper-arm roll");
        }
    }
}

/// Upright seated rest with knees forward, soles below the cushion and hands
/// resting on the lap. Bone lengths remain those of the supplied character rig.
pub(crate) fn seat_pose(
    rig: &crate::open_people::PersonRig,
    transforms: &mut [Transform],
    scale: Vec3,
    height: f32,
) {
    let lap = seat_legs(rig, transforms, scale, height, [0.; 2]);
    for (side, rest) in lap.into_iter().enumerate() {
        let wrist = wrist_node(rig, side);
        let lower = rig.parents[wrist].expect("seated wrist requires a forearm");
        let upper = rig.parents[lower].expect("seated forearm requires an upper arm");
        solve_limb(rig, transforms, upper, lower, wrist, rest);
    }
    crate::hand_pose::relax(rig, transforms);
}

// The bench and footwell define the ankle targets. Return lap targets
// separately so a paddler can reach for the shaft with both arms.
fn seat_legs(
    rig: &crate::open_people::PersonRig,
    transforms: &mut [Transform],
    scale: Vec3,
    height: f32,
    brace: [f32; 2],
) -> [Vec3; 2] {
    let target = |point: Vec3| point / scale + Vec3::Y * rig.floor;
    let hips = rig.skin_nodes[rig.hips_joint];
    let parent = rig.parents[hips]
        .map(|p| joint_world(rig, transforms, p))
        .unwrap_or(Mat4::IDENTITY);
    transforms[hips].translation = parent
        .inverse()
        .transform_point3(target(Vec3::new(0., 0.08, 0.)));
    std::array::from_fn(|side| {
        let thigh = rig.skin_nodes[rig.leg_joints[side][0]];
        let shin = rig.skin_nodes[rig.leg_joints[side][1]];
        let foot = foot_node(rig, side);
        let point = |node| {
            (joint_world(rig, transforms, node).transform_point3(Vec3::ZERO) - Vec3::Y * rig.floor)
                * scale
        };
        let thigh_position = point(thigh);
        let knee_position = point(shin);
        let ankle_position = point(foot);
        let upper_length = thigh_position.distance(knee_position);
        let lower_length = knee_position.distance(ankle_position);
        // Real bone lengths keep thighs horizontal and shins down. High seats
        // leave short characters' feet hanging rather than stretching legs.
        let ankle_height = (-height + 0.0775).max(thigh_position.y - lower_length);
        rotate_world(rig, transforms, thigh, Quat::from_rotation_x(-1.4));
        rotate_world(rig, transforms, shin, Quat::from_rotation_x(1.5));
        solve_limb(
            rig,
            transforms,
            thigh,
            shin,
            foot,
            target(Vec3::new(
                thigh_position.x,
                ankle_height,
                thigh_position.z + upper_length + brace[side],
            )),
        );
        let level = joint_world(rig, &rig.nodes, foot)
            .to_scale_rotation_translation()
            .1;
        let current = joint_world(rig, transforms, foot)
            .to_scale_rotation_translation()
            .1;
        rotate_world(rig, transforms, foot, level * current.inverse());
        target(Vec3::new(
            thigh_position.x,
            thigh_position.y + 0.10,
            thigh_position.z + upper_length * 0.7,
        ))
    })
}

#[cfg(test)]
mod seating_tests {
    use super::*;
    #[test]
    #[ignore = "requires supplied character rigs"]
    fn seated_actor_feet_land_on_the_same_world_floor_for_different_body_heights() {
        for name in ["human-male", "human-female"] {
            let rig = crate::open_people::get(name).expect("supplied character rig");
            for body_height in [1.10, 1.20, 1.35] {
                let pixel_scale = 16.;
                let model_scale = Vec3::splat(body_height / rig.height);
                let mut sitting = crate::seating::Sitting::default();
                for _ in 0..16 {
                    // A low seat lets every tested rig plant both feet.
                    sitting.advance(
                        Some((Vec3::new(0., 1., -8.), 1., None)),
                        true,
                        1. / 60.,
                        pixel_scale,
                    );
                }
                let mut transforms = rig.nodes.clone();
                rig.sample("Idle", 0., &mut transforms);
                seat_pose(rig, &mut transforms, model_scale, sitting.height);
                for side in 0..2 {
                    let ankle = joint_world(rig, &transforms, foot_node(rig, side))
                        .transform_point3(Vec3::ZERO);
                    let world_y =
                        sitting.offset.y + (ankle.y - rig.floor) * model_scale.y * pixel_scale;
                    assert!(
                        (world_y - 0.0775 * pixel_scale).abs() < 0.05,
                        "{name} height {body_height}: ankle {world_y} misses floor-level shoe padding"
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "requires supplied character rigs"]
    fn supplied_seated_people_keep_hips_at_cushion_and_feet_above_ground() {
        for name in ["human-male", "human-female", "skater-male", "skater-female"] {
            let rig = crate::open_people::get(name).expect("supplied character rig");
            let scale = Vec3::splat(1.20 / rig.height);
            for height in [0.30, 0.40, 0.50] {
                let mut transforms = rig.nodes.clone();
                rig.sample("Idle", 0., &mut transforms);
                seat_pose(rig, &mut transforms, scale, height);
                let position = |node| {
                    (joint_world(rig, &transforms, node).transform_point3(Vec3::ZERO)
                        - Vec3::Y * rig.floor)
                        * scale
                };
                assert!(
                    position(rig.skin_nodes[rig.hips_joint]).distance(Vec3::new(0., 0.08, 0.))
                        < 1e-5
                );
                for side in 0..2 {
                    let foot = position(foot_node(rig, side));
                    assert!(foot.y + height > 0., "{name} foot below floor: {foot:?}");
                    assert!(foot.z > 0.05, "{name} knee must bend forward");
                }
                assert!(
                    transforms
                        .iter()
                        .all(|t| t.translation.is_finite() && t.rotation.is_finite())
                );
            }
        }
    }
}
