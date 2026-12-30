//! A retained North Shore stage for a water battle without a field camera.
//! Each moving layer is one immutable child mesh. The presentation clock
//! drives transforms only, independent of battle cues and source animation.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::{
    Assets, ChildOf, Commands, Component, DetectChangesMut, Entity, Handle, InheritedVisibility,
    Mesh, Mesh3d, MeshMaterial3d, Quat, Query, Res, StandardMaterial, Time, Transform, Vec3,
};

use super::{
    ArenaPalette, BATTLE_LAYER, BattleViewStatus, SurfaceMeshData, append_cone, append_cylinder,
    append_ring, triangle,
};
use crate::ReducedMotion;

#[path = "battle_shore/lake.rs"]
mod lake;
#[path = "battle_shore/sloop.rs"]
mod sloop;

const BACK: Vec3 = Vec3::new(-0.558, 0., -0.830);
const RIGHT: Vec3 = Vec3::new(0.830, 0., -0.558);

fn point(x: f32, depth: f32, height: f32) -> Vec3 {
    RIGHT * x + BACK * depth + Vec3::Y * height
}

/// Bevy multiplies the linear distance ramp by fog color alpha. The old
/// fallback lake capped it at 0.38, revealing a sharp distant water edge.
/// Keep exactly the same local fog slope and continue to full opacity well
/// before the far plane. Only the fallback water stage uses this ramp.
pub(super) fn horizon_fog_end(start: f32, end: f32, far: f32, old_alpha: f32) -> f32 {
    let local_span = (end - start).max(0.01);
    let full = start + local_span / old_alpha.clamp(0.10, 1.);
    full.min((far - 6.).max(start + 1.))
}

/// Thin compass rose set into the floor below the two contact shadows.
pub(super) fn inlay(mesh: &mut SurfaceMeshData, palette: &ArenaPalette) {
    let center = Vec3::Y * 0.075;
    for (radius, width, color) in [
        (4.76, 0.05, palette.edge),
        (4.88, 0.12, palette.accent),
        (0.80, 0.045, palette.edge),
    ] {
        append_ring(mesh, center, radius, radius + width, color);
    }
    for i in 0..8 {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let arm = RIGHT * c + BACK * s;
        let w = (BACK * c - RIGHT * s) * 0.13;
        let tip = center + arm * if i % 2 == 0 { 1.35 } else { 0.58 };
        let base = center + arm * 0.22;
        triangle(mesh, center, tip, base + w, palette.accent);
        triangle(mesh, center, base - w, tip, palette.edge);
    }
}

const LIGHTHOUSE: [f32; 3] = [-6.6, 8.75, 0.51];

fn beacon() -> Vec3 {
    let [x, d, h] = LIGHTHOUSE;
    point(x, d, h)
}

// Local seed, stable across stage recreation. Scatter never consumes game RNG.
fn sample(seed: u32) -> f32 {
    let x = seed.wrapping_mul(0x9e37_79b9);
    let y = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    (y >> 8) as f32 / 16_777_216.
}

fn ridges(mesh: &mut SurfaceMeshData, trees: super::diorama::Trees) {
    // Overlapping headlands with a low middle saddle. The shore behind the
    // channel stays quiet so the moving sail reads against darker water.
    for (d, h, color) in [
        (21.5, 2.6, [0.18, 0.43, 0.56, 1.]),
        (16.8, 1.15, [0.046, 0.218, 0.265, 1.]),
    ] {
        let ridge = |i: u32| {
            let x = (i as f32 - 23.) * 1.16;
            let z = d + (x * 0.42 + d).cos() * 0.65;
            let crest =
                h + 0.34 * (x * 0.64 + d).sin() + sample(i) * 0.34 + 0.45 * (x * 0.22).sin().abs();
            (point(x, z, -0.18), point(x, z + 2.8, crest))
        };
        for i in 0..46 {
            let (a, b) = ridge(i);
            let (c, e) = ridge(i + 1);
            triangle(mesh, a, c, b, color);
            triangle(mesh, b, c, e, color);
        }
    }
    // The distant tree fringe is a reduced collection of actual Northstar
    // crown families. Irregular gaps and sizes replace the old equidistant
    // triangular sawtooth wallpaper.
    for i in 0..39 {
        let x = (i as f32 - 19.) * 0.92 + (sample(i + 190) - 0.5) * 0.52;
        let d = 15.6 + sample(i + 22) * 0.65;
        let h = 0.68 + sample(i + 450) * 0.91;
        super::diorama::shore_tree(mesh, point(x, d, -0.04), h, i + 717, trees);
    }
}

fn pines(mut place: impl FnMut(Vec3, f32, u32)) {
    for side in [-1., 1.] {
        for i in 0..31 {
            let seed = i + if side < 0. { 90 } else { 260 };
            let x = side * (5.18 + i as f32 * 0.34 + sample(seed) * 0.42);
            let d = 10.85 - i as f32 * 0.28 + sample(seed + 80) * 1.64;
            // Leave the lantern and its waterline visible between the trees.
            if (x - LIGHTHOUSE[0]).abs() > 0.96 || d > LIGHTHOUSE[1] + 1.4 {
                place(point(x, d, 0.36), 1.23 + sample(seed + 160) * 2.04, seed);
            }
        }
    }
}

fn boughs(mesh: &mut SurfaceMeshData, base: Vec3, height: f32, seed: u32, tier: u32) {
    let t = tier as f32;
    let g = 0.095 + sample(seed + 26) * 0.066 + t * 0.021;
    // Broken layered pine sprays: alternating outer tips and recessed
    // branches, not a stack of mathematically identical pyramids. Motion
    // layers still use their existing geometry roots and presentation clock.
    let center = base + Vec3::Y * height * (0.155 + t * 0.195);
    let radius = height * (0.27 - 0.048 * t);
    let peak = center + Vec3::Y * height * 0.43;
    let hue = [g * 0.42, g * 1.18, g * 0.78, 1.];
    let outline = |i: u32| {
        let angle = i as f32 * std::f32::consts::TAU / 9. + seed as f32 * 0.14;
        let r = radius * (if i % 2 == 0 { 1. } else { 0.64 }) * (0.86 + 0.28 * sample(seed + i));
        center
            + Vec3::new(
                angle.cos() * r,
                -height * 0.02 * (i % 2) as f32,
                angle.sin() * r,
            )
    };
    for i in 0..9 {
        let a = outline(i);
        let b = outline((i + 1) % 9);
        let shade = 0.86 + sample(seed + i + 180) * 0.17;
        triangle(
            mesh,
            a,
            peak,
            b,
            [hue[0] * shade, hue[1] * shade, hue[2] * shade, 1.],
        );
    }
}

fn crowns(tier: u32) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    pines(|base, height, seed| {
        // Distant wisps retain their existing animated crowns. Closer
        // specimens are the same high-detail Northstar trees as the field.
        if base.dot(BACK) > 8.8 {
            boughs(&mut mesh, base, height, seed, tier);
        }
    });
    mesh
}

fn lighthouse(mesh: &mut SurfaceMeshData) {
    let tower = beacon();
    let iron = [0.042, 0.075, 0.086, 1.];
    let brick = [0.65, 0.115, 0.035, 1.];
    let cream = [0.91, 0.70, 0.43, 1.];
    for (height, radius, length, paint) in [
        (-0.46, 1.04, 0.46, [0.195, 0.17, 0.15, 1.]),
        (0., 0.69, 0.32, [0.32, 0.24, 0.17, 1.]),
        (0.32, 0.57, 0.96, cream),
        (1.28, 0.54, 0.38, brick),
        (1.66, 0.51, 0.59, cream),
        (2.25, 0.68, 0.14, iron),
        (2.39, 0.41, 0.47, [1., 0.54, 0.085, 1.]),
        (2.86, 0.55, 0.07, iron),
    ] {
        append_cylinder(mesh, tower + Vec3::Y * height, radius, length, 10, paint);
    }
    append_cone(mesh, tower + Vec3::Y * 2.93, 0.66, 0.46, 10, brick);
    append_cylinder(mesh, tower + Vec3::Y * 3.35, 0.032, 0.26, 5, iron);
    for i in 0..8 {
        let (x, z) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        append_cylinder(
            mesh,
            tower + point(x * 0.45, z * 0.45, 2.39),
            0.027,
            0.49,
            4,
            iron,
        );
    }
    for (x, d, h) in [(-0.17, -0.516, 0.8), (0.17, -0.456, 1.93)] {
        append_cylinder(mesh, tower + point(x, d, h), 0.087, 0.25, 5, iron);
    }
}

// A single rock shelf follows the actual crag line, rather than sixteen
// disconnected decorative cylinders. The outer granite apron slopes from the
// submerged rock to a narrow moss terrace; trees root in that same terrace.
fn headland(mesh: &mut SurfaceMeshData, side: f32) {
    const N: u32 = 31;
    let cross = |i: u32, row: usize| {
        let f = i as f32 / (N - 1) as f32;
        let x = side * (5.12 + 12.8 * f);
        let d = 11.5 - 10.7 * f;
        let scallop = (i as f32 * 0.84 + side).sin() * 0.36 + 0.22 * (i as f32 * 1.73).cos();
        let (off, dy, y) = match row {
            0 => (-1.82 + scallop, -0.86, -0.09),
            1 => (-1.38 + scallop * 0.78, -0.51, 0.11 + sample(i + 21) * 0.07),
            2 => (-0.81 + scallop * 0.41, -0.24, 0.34 + sample(i + 91) * 0.065),
            3 => (0.66, 0.27, 0.40 + 0.045 * (f * 8.).sin()),
            _ => (2.70, 1.5, 0.42),
        };
        point(x + side * off, d + dy, y)
    };
    for i in 0..N - 1 {
        for row in 0..4 {
            let [a, b, c, d] = [
                cross(i, row),
                cross(i + 1, row),
                cross(i, row + 1),
                cross(i + 1, row + 1),
            ];
            let shade = 0.87 + 0.19 * sample(i + row as u32 * 54);
            let pigment = match row {
                0 => [0.14, 0.19, 0.20, 1.],
                1 => [0.31, 0.32, 0.30, 1.],
                2 => [0.16, 0.28, 0.13, 1.],
                _ => [0.13, 0.25, 0.105, 1.],
            };
            let color = [
                pigment[0] * shade,
                pigment[1] * shade,
                pigment[2] * shade,
                1.,
            ];
            // All surfaces face out of the actual shoreline slope; do not
            // rely on double-sided material to show a rear-facing bank.
            let add = |mesh: &mut SurfaceMeshData, p: Vec3, q: Vec3, r: Vec3| {
                if (q - p).cross(r - p).y < 0. {
                    triangle(mesh, p, r, q, color);
                } else {
                    triangle(mesh, p, q, r, color);
                }
            };
            add(mesh, a, b, c);
            add(mesh, c, b, d);
        }
        if i % 3 == 0 {
            let center = cross(i, 1);
            let r = 0.22 + sample(i + 55) * 0.30;
            super::diorama::rock(mesh, center, r, 0.13 + sample(i + 42) * 0.18, i + 71, false);
        }
    }
}
pub(super) fn append(mesh: &mut SurfaceMeshData, trees: super::diorama::Trees) {
    lake::water(mesh);
    ridges(mesh, trees);
    for side in [-1., 1.] {
        headland(mesh, side);
    }
    pines(|base, h, seed| {
        if base.dot(BACK) <= 8.8 {
            super::diorama::shore_tree(mesh, base, h, seed, trees);
        } else {
            append_cylinder(
                mesh,
                base - Vec3::Y * 0.29,
                h * 0.032,
                h * 0.68 + 0.29,
                5,
                [0.13, 0.068, 0.036, 1.],
            );
            boughs(mesh, base, h, seed, 0);
        }
    });
    lighthouse(mesh);
}

#[derive(Component, Clone, Copy)]
pub(super) enum Motion {
    Ripple(u32),
    Pine(u32),
    Lantern,
    LightPath,
    Sail,
    Wake,
}

impl Motion {
    fn pose(self, t: f32) -> Transform {
        match self {
            Self::Ripple(layer) => lake::drift(layer, t),
            Self::Pine(tier) => {
                // Upper needles trail the lower branches and travel farther.
                let k = tier as f32;
                let wind = (1.45 * t - 0.23 * k).sin() * 0.026 + (2.23 * t + 0.3).sin() * 0.011;
                Transform::from_translation(point(wind * k, 0.012 * k * (1.75 * t).cos(), 0.))
            }
            Self::Lantern => {
                let heading = t * 0.76;
                Transform::from_translation(
                    beacon() + point(0.413 * heading.sin(), -0.413 * heading.cos(), 2.43),
                )
            }
            Self::LightPath => {
                // The lens is occluded by its casing as it turns out to sea.
                let strength = (0.5 + 0.5 * (t * 0.76).cos()).powi(3);
                Transform::from_translation(point(
                    LIGHTHOUSE[0] + (t * 1.37).sin() * 0.065,
                    6.04,
                    0.025,
                ))
                .with_rotation(Quat::from_rotation_y(0.592))
                .with_scale(Vec3::new(
                    0.12 + strength,
                    1.,
                    0.48 + 0.52 * strength,
                ))
            }
            Self::Sail => sloop::pose(t),
            Self::Wake => sloop::wake_pose(t),
        }
    }
}

/// Reuse the stage material and attach all animation to the same arena root.
/// Stage reuse, visibility and despawn therefore follow the original scene.
pub(super) fn populate(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    surface: &Handle<StandardMaterial>,
    stage: Entity,
) {
    let mut add = |motion: Motion, mesh: SurfaceMeshData| {
        commands.spawn((
            motion,
            Mesh3d(meshes.add(mesh.into_mesh())),
            MeshMaterial3d(surface.clone()),
            motion.pose(0.),
            ChildOf(stage),
            RenderLayers::layer(BATTLE_LAYER),
            NotShadowCaster,
        ));
    };
    for layer in 0..3 {
        add(Motion::Ripple(layer), lake::glints(layer));
    }
    for tier in 1..=2 {
        add(Motion::Pine(tier), crowns(tier));
    }
    let mut lens = SurfaceMeshData::default();
    append_cylinder(&mut lens, Vec3::ZERO, 0.089, 0.38, 7, [1., 0.974, 0.62, 1.]);
    add(Motion::Lantern, lens);
    add(Motion::LightPath, lake::beacon_path());
    add(Motion::Sail, sloop::boat());
    add(Motion::Wake, sloop::wake());
}

pub(super) fn drift(
    status: Res<BattleViewStatus>,
    reduced: Option<Res<ReducedMotion>>,
    time: Res<Time>,
    mut surfaces: Query<(&Motion, &mut Transform, Option<&InheritedVisibility>)>,
) {
    if !status.active || reduced.is_some_and(|r| r.0) {
        return;
    }
    let t = time.elapsed_secs();
    for (motion, mut transform, visible) in &mut surfaces {
        if visible.is_none_or(|v| v.get()) {
            transform.set_if_neq(motion.pose(t));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Update};
    use std::time::Duration;

    use super::*;

    #[test]
    fn north_shore_water_has_upward_faces_and_no_folded_bands() {
        let mut water = SurfaceMeshData::default();
        lake::water(&mut water);
        assert!(water.positions.len() < 1_200);
        assert_eq!(water.positions.len(), water.colors.len());
        assert_eq!(water.positions.len(), water.normals.len());
        assert_eq!(water.positions.len(), water.uvs.len());
        for &[a, b, c] in water.indices.as_chunks::<3>().0 {
            let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(water.positions[i as usize]));
            assert!((q - p).cross(r - p).y > 0.);
        }
    }

    #[test]
    fn distant_water_fills_camera_before_the_complete_horizon_fog() {
        let start = 24.0;
        let old_end = 44.0;
        let far = 100.0;
        let alpha = 0.38;
        let end = horizon_fog_end(start, old_end, far, alpha);
        assert!((end - (start + (old_end - start) / alpha)).abs() < 0.0001);
        for d in [24., 29., 34., 39., 44.] {
            let previous = ((d - start) / (old_end - start)).clamp(0., 1.) * alpha;
            let current = ((d - start) / (end - start)).clamp(0., 1.);
            assert!((previous - current).abs() < 0.0001);
        }
        assert!(end < far && horizon_fog_end(50., 70., far, alpha) < far);
        let mut water = SurfaceMeshData::default();
        lake::water(&mut water);
        // The eight original 64-sector near bands remain at their actual
        // waterline. Only three extra calm annuli cover the distant view.
        const SECTORS: usize = 64;
        for (row, radius) in [
            (0, 4.65),
            (7, 23.8),
            (8, 39.),
            (9, 76.),
            (10, lake::HORIZON_RADIUS),
        ] {
            for vertex in &water.positions[row * SECTORS..(row + 1) * SECTORS] {
                assert!((vertex[0].hypot(vertex[2]) - radius).abs() < 0.02);
                assert_eq!(vertex[1], -0.004);
            }
        }
        // Conservative frustum rays for the production FOV and compact
        // camera. The old 23.8 radius really would leave visible empty
        // water; every tested fog-visible ray now has a water surface.
        let mut missing_before = 0;
        let mut tested = 0;
        let tan = (crate::battle_layout::CAMERA_FOV * 0.5).tan();
        for horizontal in [14., 24., 34.] {
            for pitch in [0.22_f32, 0.31, 0.42] {
                let eye = -BACK * horizontal + Vec3::Y * (horizontal * pitch.tan() + 0.8);
                let forward = BACK * pitch.cos() - Vec3::Y * pitch.sin();
                let up = BACK * pitch.sin() + Vec3::Y * pitch.cos();
                for x in -10..=10 {
                    for y in -8..=8 {
                        let ray = (forward
                            + RIGHT * (x as f32 / 10. * tan * 16. / 9.)
                            + up * (y as f32 / 8. * tan))
                            .normalize();
                        if ray.y >= 0. {
                            continue;
                        }
                        let distance = (-0.004 - eye.y) / ray.y;
                        if distance > end || distance <= 0. {
                            continue;
                        }
                        let p = eye + ray * distance;
                        let r = p.x.hypot(p.z);
                        if r < 4.65 {
                            continue;
                        }
                        tested += 1;
                        missing_before += usize::from(r > 23.8);
                        assert!(r < lake::HORIZON_RADIUS);
                    }
                }
            }
        }
        assert!(tested > 100 && missing_before > 10);
    }

    #[test]
    fn north_shore_moving_scenery_keeps_the_stage_clear() {
        let layers = [
            (Motion::Ripple(0), lake::glints(0)),
            (Motion::Ripple(1), lake::glints(1)),
            (Motion::Ripple(2), lake::glints(2)),
            (Motion::Pine(1), crowns(1)),
            (Motion::Pine(2), crowns(2)),
            (Motion::LightPath, lake::beacon_path()),
            (Motion::Sail, sloop::boat()),
            (Motion::Wake, sloop::wake()),
        ];
        let mut triangles = 0;
        for (motion, mesh) in layers {
            triangles += mesh.indices.len() / 3;
            assert!(!mesh.positions.is_empty());
            for step in 0..80 {
                let transform = motion.pose(step as f32 * 0.5);
                for &vertex in &mesh.positions {
                    let p = transform.transform_point(Vec3::from_array(vertex));
                    assert!(p.is_finite() && p.x * p.x + p.z * p.z > 5.4 * 5.4);
                }
            }
        }
        assert!(triangles < 1_900);
        let displacements = [0, 1, 2]
            .map(|layer| lake::drift(layer, 0.25).translation - lake::drift(layer, 0.).translation);
        assert!(
            displacements
                .windows(2)
                .all(|pair| pair[0].distance(pair[1]) > 0.01)
        );
        for step in 0..90 {
            let t = step as f32 / 6.;
            let sail = sloop::pose(t);
            let wake = sloop::wake_pose(t);
            assert_eq!(sail.translation.x, wake.translation.x);
            assert_eq!(sail.translation.z, wake.translation.z);
            assert!(sail.translation.y.abs() < 0.03);
            assert!((wake.rotation * Vec3::Y).distance(Vec3::Y) < 0.0001);
        }
    }

    #[test]
    fn lake_glints_move_only_during_an_active_battle_without_reduced_motion() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<BattleViewStatus>()
            .init_resource::<ReducedMotion>()
            .add_systems(Update, drift);
        let id = app
            .world_mut()
            .spawn((Motion::Ripple(0), Transform::IDENTITY))
            .id();
        let sample = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(120));
            app.update();
            app.world()
                .get::<Transform>(id)
                .expect("lake surface")
                .translation
        };
        assert_eq!(sample(&mut app), Vec3::ZERO);
        app.world_mut().resource_mut::<BattleViewStatus>().active = true;
        let first = sample(&mut app);
        let second = sample(&mut app);
        assert!(first.distance(second) > 0.01);
        app.world_mut().resource_mut::<ReducedMotion>().0 = true;
        assert_eq!(sample(&mut app), second);
        let mesh = lake::glints(0);
        for p in mesh.positions {
            assert!((Vec3::from_array(p) + second).length() > 5.40);
        }
    }
}
