//! Devil's Kettle native encounter stage. The exact map chooses this
//! original volcanic gorge, not the generic Lake Superior lighthouse.
//! Coordinates use the same existing camera-relative battle basis, with
//! the safe battler datum unchanged and all falls behind the fight zone.
use super::{BATTLE_LAYER, BattleViewStatus, SurfaceMeshData, triangle};
use crate::ReducedMotion;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

const RIGHT: Vec3 = Vec3::new(0.830, 0., -0.558);
const BACK: Vec3 = Vec3::new(-0.558, 0., -0.830);
const WATER: [f32; 4] = [0.047, 0.37, 0.43, 1.];
const CLIFF: [f32; 4] = [0.24, 0.31, 0.34, 1.];
const FALLS: [(f32, f32, f32); 2] = [(-3.2, 1.65, 3.7), (2.25, 2.30, 4.45)];
fn p(x: f32, d: f32, y: f32) -> Vec3 {
    RIGHT * x + BACK * d + Vec3::Y * y
}
fn hash(i: u32) -> f32 {
    let a = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((a ^ (a >> 13)).wrapping_mul(2_249_682_519) >> 8) as f32 / 16_777_216.
}
fn quad(m: &mut SurfaceMeshData, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: [f32; 4]) {
    triangle(m, a, b, c, col);
    triangle(m, a, c, d, col);
}
fn tint(base: [f32; 4], f: f32) -> [f32; 4] {
    [base[0] * f, base[1] * f, base[2] * f, base[3]]
}
fn ground_tri(m: &mut SurfaceMeshData, a: Vec3, b: Vec3, c: Vec3, col: [f32; 4]) {
    let start = m.uvs.len();
    triangle(m, a, b, c, col);
    for (uv, xyz) in m.uvs[start..].iter_mut().zip([a, b, c]) {
        *uv = [xyz.dot(RIGHT) * 0.23, xyz.dot(BACK) * 0.23];
    }
}
fn shore(x: f32) -> f32 {
    3.15 + 0.32 * (x * 0.83).sin() + 0.27 * (x * 1.71 + 0.4).cos()
}
fn shelf(ground: &mut SurfaceMeshData, m: &mut SurfaceMeshData) {
    // Unbroken rock forebank, not a separate island. Stone datum agrees
    // with native actor contact shadows and keeps the battle floor flat.
    for i in 0..32 {
        let x = -12. + i as f32 * 0.75;
        let xx = x + 0.75;
        for j in 0..22 {
            let t = j as f32 / 22.;
            let q = (j + 1) as f32 / 22.;
            let d = -13. + (shore(x) + 13.) * t;
            let dd = -13. + (shore(x) + 13.) * q;
            let e = -13. + (shore(xx) + 13.) * t;
            let ee = -13. + (shore(xx) + 13.) * q;
            let color = tint([0.47, 0.43, 0.37, 1.], 0.84 + 0.22 * hash(i * 29 + j));
            ground_tri(
                ground,
                p(x, d, 0.07),
                p(xx, e, 0.07),
                p(xx, ee, 0.07),
                color,
            );
            ground_tri(
                ground,
                p(x, d, 0.07),
                p(xx, ee, 0.07),
                p(x, dd, 0.07),
                color,
            );
        }
        // Low dark wet rim, natural rock not a raised battler platform.
        quad(
            m,
            p(x, shore(x), -0.40),
            p(xx, shore(xx), -0.40),
            p(xx, shore(xx), 0.07),
            p(x, shore(x), 0.07),
            CLIFF,
        );
    }
}
fn basin(m: &mut SurfaceMeshData) {
    // Plunge pool between the shelf and the gorge. No sea horizon,
    // sailboat, lighthouse or green sand. A current leads out of view.
    for i in 0..32 {
        let x = -12. + i as f32 * 0.75;
        let xx = x + 0.75;
        for j in 0..18 {
            let a = j as f32 / 18.;
            let b = (j + 1) as f32 / 18.;
            let z = shore(x) + (18. - shore(x)) * a;
            let zz = shore(x) + (18. - shore(x)) * b;
            let w = shore(xx) + (18. - shore(xx)) * a;
            let ww = shore(xx) + (18. - shore(xx)) * b;
            let shade = 0.87 + 0.16 * hash(i * 31 + j) + 0.12 * (a * 5.).sin();
            quad(
                m,
                p(x, z, -0.10),
                p(xx, w, -0.10),
                p(xx, ww, -0.10),
                p(x, zz, -0.10),
                tint(WATER, shade),
            );
        }
    }
    // Narrow current highlights downstream from both separate falls.
    for i in 0..90 {
        let x = (hash(i * 9 + 3) - 0.5) * 18.;
        let d = 4.0 + hash(i * 7 + 7) * 5.1;
        let l = 0.23 + hash(i * 13 + 19) * 0.72;
        quad(
            m,
            p(x, d, -0.085),
            p(x + l, d + 0.045, -0.085),
            p(x + l, d + 0.09, -0.085),
            p(x, d + 0.035, -0.085),
            [0.14, 0.49, 0.51, 1.],
        );
    }
}
fn wall(m: &mut SurfaceMeshData) {
    // Geological layered basalt: long varying-height strata, chipped
    // connected vertical joints, ledges, upper watercourse and wooded rim.
    // All wall geometry lies behind the basin and actor plane.
    for row in 0..5 {
        let y = row as f32 * 0.90 - 0.18;
        for i in 0..24 {
            let x = -13.5 + i as f32 * 1.125;
            let xx = x + 1.125;
            let f = hash(i * 7 + row * 67);
            let mid = 9.2 + 0.17 * (i as f32 * 1.31 + row as f32).sin() + row as f32 * 0.12;
            let next = 9.2 + 0.17 * ((i + 1) as f32 * 1.31 + row as f32).sin() + row as f32 * 0.12;
            let a = p(x, mid, y);
            let b = p(xx, next, y);
            let c = p(xx, next + 0.18, y + 0.82);
            let d = p(x, mid + 0.18, y + 0.89);
            quad(m, a, b, c, d, tint(CLIFF, 0.76 + 0.38 * f));
            // Thin differential erosion sill actually protrudes from rock.
            quad(
                m,
                d,
                c,
                c - BACK * 0.24,
                d - BACK * 0.24,
                tint(CLIFF, 1.12 + 0.18 * f),
            );
            quad(
                m,
                d - BACK * 0.24,
                c - BACK * 0.24,
                c - BACK * 0.17 - Vec3::Y * 0.12,
                d - BACK * 0.17 - Vec3::Y * 0.12,
                tint(CLIFF, 0.61 + 0.15 * f),
            );
        }
    }
    // Rocky upper terrace and twin flowing upland channels.
    quad(
        m,
        p(-13.5, 9.75, 4.44),
        p(13.5, 9.75, 4.44),
        p(13.5, 15., 4.44),
        p(-13.5, 15., 4.44),
        [0.32, 0.37, 0.35, 1.],
    );
    for &(x, w, h) in &FALLS {
        quad(
            m,
            p(x - w * 0.5, 9.37, h),
            p(x + w * 0.5, 9.37, h),
            p(x + w * 0.57, 14.5, h),
            p(x - w * 0.57, 14.5, h),
            [0.095, 0.44, 0.47, 1.],
        );
    }
    for i in 0..27 {
        let x = -13. + i as f32;
        if FALLS
            .iter()
            .any(|&(c, w, _)| (x - c).abs() < w * 0.68 + 0.2)
        {
            continue;
        }
        let d = 10.6 + hash(i + 40) * 2.4;
        super::diorama::shore_tree(m, p(x, d, 4.44), 0.95 + hash(i + 17) * 1.35, i + 941);
    }
    // Dark geological side shoulders/rock noses make the enclosed gorge
    // distinct from a wall behind an open lake.
    for s in [-1., 1.] {
        for i in 0..7 {
            let d = 4.3 + i as f32 * 0.68;
            let x = s * (7.9 + hash(i + 203) * 1.0);
            let h = 0.58 + i as f32 * 0.25;
            let a = p(x - s * 0.72, d, -0.15);
            let b = p(x + s * 2.3, d + 0.12, -0.15);
            let c = p(x + s * 2.3, d + 0.75, -0.15);
            let e = p(x - s * 0.68, d + 0.75, -0.15);
            let top = p(x, d + 0.42, h);
            let col = tint(CLIFF, 0.88 + hash(i + 13) * 0.28);
            for (u, v) in [(a, b), (b, c), (c, e), (e, a)] {
                triangle(m, u, v, top, col);
            }
        }
    }
}
fn waterfall(m: &mut SurfaceMeshData, x: f32, w: f32, h: f32) {
    // Separate actual sheets skirt the irregular cliff. The larger east
    // plunge and narrow kettle fall are distinct volumes, not a flat icon.
    for i in 0..14 {
        let u = i as f32 / 14.;
        let v = (i + 1) as f32 / 14.;
        for j in 0..18 {
            let t = j as f32 / 18.;
            let q = (j + 1) as f32 / 18.;
            let at = |u: f32, t: f32| {
                let spread = 1. + 0.18 * (1. - t).powi(3);
                p(
                    x + (u - 0.5) * w * spread,
                    8.7 + 0.45 * t - 0.55 * (1. - t).powi(4) + 0.065 * (u * 29. + t * 13.).sin(),
                    -0.06 + h * t,
                )
            };
            let color = if i % 4 == 0 || i % 7 == 0 {
                [0.76, 0.93, 0.94, 1.]
            } else {
                tint([0.32, 0.70, 0.77, 1.], 0.94 + 0.17 * hash(i * 13 + j))
            };
            quad(m, at(u, t), at(v, t), at(v, q), at(u, q), color);
        }
    }
    // Three crescent-shaped whitewater bars at each specific plunge foot.
    for i in 0..16 {
        let a = (i as f32 / 16.) * std::f32::consts::PI;
        let b = (i + 1) as f32 / 16. * std::f32::consts::PI;
        let r = 0.54 + 0.7 * hash(i + 78);
        let at = |t: f32, widen: f32| {
            p(
                x + t.cos() * (w * 0.62 + widen),
                8.3 - t.sin() * (r + widen),
                -0.075,
            )
        };
        quad(
            m,
            at(a, 0.),
            at(b, 0.),
            at(b, 0.12),
            at(a, 0.12),
            [0.77, 0.94, 0.94, 1.],
        );
    }
}

pub(super) fn append(ground: &mut SurfaceMeshData, m: &mut SurfaceMeshData) {
    shelf(ground, m);
    basin(m);
    wall(m);
    for &(x, w, h) in &FALLS {
        waterfall(m, x, w, h);
    }
}

#[derive(Component, Clone, Copy)]
pub(super) struct Runoff(f32);
impl Runoff {
    fn pose(self, t: f32) -> Transform {
        Transform::from_translation(Vec3::Y * (-((t * 1.7 + self.0).rem_euclid(0.62))))
    }
}
pub(super) fn populate(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    stage: Entity,
) {
    for (k, &(x, w, h)) in FALLS.iter().enumerate() {
        for phase in 0..3 {
            let mut m = SurfaceMeshData::default();
            for j in 1..6 {
                // Bright small white flow filaments traverse the real
                // falling surface, masked by leaving top/bottom margins.
                let y = 0.83 + j as f32 * (h - 1.68) / 6.;
                let a = x - w * 0.43 + ((j + phase) % 5) as f32 * w * 0.15;
                let d = 8.55 + 0.45 * (y / h);
                quad(
                    &mut m,
                    p(a, d, y),
                    p(a + 0.044, d, y),
                    p(a + 0.062, d, y + 0.40),
                    p(a + 0.018, d, y + 0.40),
                    [0.86, 0.97, 0.97, 1.],
                );
            }
            let motion = Runoff((k + phase) as f32 * 0.21);
            commands.spawn((
                motion,
                Mesh3d(meshes.add(m.into_mesh())),
                MeshMaterial3d(material.clone()),
                motion.pose(0.),
                ChildOf(stage),
                RenderLayers::layer(BATTLE_LAYER),
                NotShadowCaster,
            ));
        }
    }
}
pub(super) fn drift(
    status: Res<BattleViewStatus>,
    reduced: Option<Res<ReducedMotion>>,
    time: Res<Time>,
    mut flows: Query<(&Runoff, &mut Transform, Option<&InheritedVisibility>)>,
) {
    if !status.active || reduced.is_some_and(|r| r.0) {
        return;
    }
    for (m, mut tr, visible) in &mut flows {
        if visible.is_none_or(|v| v.get()) {
            tr.set_if_neq(m.pose(time.elapsed_secs()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_kettle_map_selects_gorge_without_replacing_other_water_arenas() {
        use crystal_render_api::{VisualBattleEnvironment, VisualBattleFrame};
        let mut frame = VisualBattleFrame::default();
        frame.environment = VisualBattleEnvironment::Water;
        for map in [
            "MnDevilsKettle",
            "MnGrandMarais",
            "MnBoundaryWaters",
            "MnRainyRiverIcefields",
            "Route44",
        ] {
            frame.map_id = map.into();
            assert_eq!(super::super::kettle_arena(&frame), map == "MnDevilsKettle");
        }
        frame.map_id = "MnDevilsKettle".into();
        frame.environment = VisualBattleEnvironment::Cave;
        assert!(!super::super::kettle_arena(&frame));
    }
    #[test]
    fn devil_kettle_stage_has_two_distinct_falls_connected_basalt_and_clear_support_datum() {
        let mut g = SurfaceMeshData::default();
        let mut m = SurfaceMeshData::default();
        append(&mut g, &mut m);
        assert!(g.positions.len() > 4000 && m.positions.len() > 6000);
        assert!(g.positions.iter().all(|p| (p[1] - 0.07).abs() < 1e-6));
        assert!(g.positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
        assert_eq!(g.positions.len(), g.uvs.len());
        assert_eq!(m.positions.len(), m.uvs.len());
        for &(x, w, h) in &FALLS {
            let mut drop = SurfaceMeshData::default();
            waterfall(&mut drop, x, w, h);
            assert!(drop.positions.iter().any(|v| v[1] > h - 0.1));
            assert!(drop.positions.iter().any(|v| v[1] < 0.));
            assert!(
                drop.positions
                    .iter()
                    .all(|v| Vec3::from_array(*v).dot(BACK) > 7.0)
            );
        }
        assert_ne!(
            Runoff(0.).pose(0.).translation,
            Runoff(0.).pose(0.1).translation
        );
    }
}
