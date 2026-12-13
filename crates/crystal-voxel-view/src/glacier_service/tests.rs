use bevy::prelude::{IVec2, Transform, UVec2, Vec2, Vec3};
use crystal_render_api::{VisualTerraceDatum, VisualWorldFrame, glacier_line};

use super::{PITCH, Railway, TRUCK, car_pose, motor_car, projection, rail};
use crate::mesh::RailHeights;

#[test]
fn trucks_follow_both_axles_and_cars_clear_the_neighboring_roofs() {
    let ground = RailHeights::default();
    let west = glacier_line::station_distance(0);
    let east = glacier_line::station_distance(4);
    for &d in glacier_line::distances() {
        if !(west..=east).contains(&d) {
            continue;
        }
        let [coach, back, front] = car_pose(&ground, d, false);
        for (truck, pivot) in [(back, -TRUCK), (front, TRUCK)] {
            for axle in [-0.36, 0.36] {
                let point = truck.transform_point(Vec3::X * axle);
                let head = rail(&ground, d + (pivot + axle) * 0.25);
                assert!(point.distance(head) < 0.01, "axle at {d}");
            }
        }
        for side in [-1., 1.] {
            let clearance = |cab: Transform| {
                let between = cab.translation - coach.translation;
                let axis = between.normalize();
                between.length() - projection(coach, axis) - projection(cab, -axis)
            };
            // Only extend the coupling where the unadjusted cars would
            // run out of clearance. Level station approaches keep their pitch.
            let [nominal, ..] = car_pose(&ground, d + side * PITCH * 0.25, side < 0.);
            let gap = clearance(nominal);
            let (pitch, [cab, ..], link) = motor_car(&ground, d, coach, side);
            if gap <= 0. {
                assert!(pitch > PITCH, "unrelieved overlap at {d} on side {side}");
            } else if gap >= 0.05 {
                assert_eq!(pitch, PITCH, "unnecessary extension at {d} on side {side}");
            }
            let axis = (cab.translation - coach.translation).normalize();
            let room = clearance(cab);
            assert!(room > 0., "clearance {room} at {d} on side {side}");
            assert!(link.scale.x.is_finite() && link.scale.x > 0.);
            assert!((cab.rotation * Vec3::X).dot(axis) > 0.85);
        }
    }
}

#[test]
fn both_trucks_stay_on_the_gauge_across_the_winona_bend() {
    let ground = RailHeights::default();
    let rail = |distance| super::rail(&ground, distance);
    let station = glacier_line::station_distance(4);
    for i in 0..=180 {
        let d = station - i as f32 * 0.07;
        let [body, back, front] = car_pose(&ground, d, false);
        for (truck, x) in [(back, -TRUCK), (front, TRUCK)] {
            let t = d + x * 0.25;
            let tangent = (rail(t + 0.05) - rail(t - 0.05)).normalize();
            let across = tangent.cross(Vec3::Y).normalize();
            for side in [-1., 1.] {
                let wheel = truck.transform_point(Vec3::Z * side);
                assert!(wheel.distance(rail(t) + across * side) < 0.025);
                let edge = body.transform_point(Vec3::new(x.signum() * 2.3, 2.28, side * 1.13));
                // Project onto the nearest rail section, allowing for the
                // roof's forward displacement on the descending grade.
                let mut nearest = t;
                for _ in 0..3 {
                    let direction = (rail(nearest + 0.05) - rail(nearest - 0.05)).normalize();
                    nearest += (edge - rail(nearest)).dot(direction) * 0.25;
                }
                let tangent = rail(nearest + 0.05) - rail(nearest - 0.05);
                let offset = (edge - rail(nearest)).dot(tangent.cross(Vec3::Y).normalize());
                assert!(offset.abs() < 1.3, "truss at {d}");
            }
        }
    }
}

#[test]
fn frame_changes_keep_the_pose_and_gaps_never_carry_a_train() {
    let mut scene = VisualWorldFrame {
        map_id: "MnR01C00R00".into(),
        grid_origin: IVec2::new(88, -32),
        grid_size: UVec2::new(40, 64),
        tile_size: Vec2::splat(8.),
        ..Default::default()
    };
    let mut railway = Railway::default();
    railway.collect(&scene, Vec2::ZERO);
    let pose = |track: &mut Railway, origin| {
        let train = track.pose(0., origin, 8.).expect("river crossing");
        train.cars[1][0]
    };
    let before = pose(&mut railway, Vec3::ZERO);
    assert_eq!(before, pose(&mut railway, Vec3::ZERO));
    scene.grid_origin.x += 2;
    railway.collect(&scene, Vec2::ZERO);
    let after = pose(&mut railway, Vec3::X * 16.);
    assert_eq!(before, after);
    assert_ne!(after, Transform::IDENTITY);
    scene.terrace_datum = Some(
        VisualTerraceDatum {
            origin: scene.grid_origin,
            size: scene.grid_size,
            levels: vec![[3.; 4]; (scene.grid_size.x * scene.grid_size.y) as usize].into(),
            water_barriers: Default::default(),
            walkable_mineral: Default::default(),
            open_water: None,
        }
        .into(),
    );
    railway.collect(&scene, Vec2::ZERO);
    let uphill = pose(&mut railway, Vec3::X * 16.);
    assert!((uphill.translation.y - after.translation.y - 18.).abs() < 0.001);
    railway.stretches.clear();
    assert!(railway.pose(0.1, Vec3::ZERO, 8.).is_none());
    scene.map_id = "MnWinona".into();
    scene.grid_origin = IVec2::ZERO;
    railway.collect(&scene, Vec2::ZERO);
    assert!(railway.stretches.is_empty(), "missing station artwork");
}
