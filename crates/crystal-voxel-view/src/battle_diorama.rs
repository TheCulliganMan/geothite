use super::{ArenaPalette, SurfaceMeshData, append_transformed, triangle};
use crate::foliage::{GroveFamily, Tree};
use bevy::prelude::{Quat, Vec3};
use crystal_render_api::VisualBattleEnvironment as Env;

const BACK: Vec3 = Vec3::new(-0.558, 0., -0.830);
const RIGHT: Vec3 = Vec3::new(0.830, 0., -0.558);

fn p(x: f32, d: f32, y: f32) -> Vec3 {
    RIGHT * x + BACK * d + Vec3::Y * y
}
fn seed(n: u32) -> f32 {
    let n = n.wrapping_mul(0x9e3779b9);
    let n = (n ^ (n >> 16)).wrapping_mul(0x85ebca6b);
    (n >> 8) as f32 / 16777216.
}
fn tint(c: Vec3, k: f32) -> [f32; 4] {
    [c.x * k, c.y * k, c.z * k, 1.]
}
fn wave(x: f32, d: f32) -> f32 {
    0.48 * (x * 0.61 + d * 0.28).sin()
        + 0.26 * (d * 0.86 - x * 0.39).cos()
        + 0.16 * (x * 1.41 + d * 1.22).sin()
}
fn blend(x: f32, d: f32) -> f32 {
    let edge = 5.3 + 0.48 * (x * 0.72 + d * 0.16).sin() + 0.24 * (d * 1.19).cos();
    ((x.hypot(d) - edge) / 2.4).clamp(0., 1.)
}
fn height(x: f32, d: f32, env: Env) -> f32 {
    // A flat playable datum covers both actor stations, contact shadows,
    // effects and double-battle positions. Only the unoccupied backdrop rolls.
    let away = blend(x, d);
    let hill = if d > 0. { (d * 0.062).min(1.) } else { 0. };
    0.07 + away
        * (wave(x, d) * 0.25
            + hill
                * match env {
                    Env::Meadow => 0.48,
                    Env::Forest => 0.76,
                    Env::Ice => 0.31,
                    Env::Cave => 0.89,
                    _ => 0.,
                })
}
fn color(x: f32, d: f32, env: Env, palette: &ArenaPalette) -> [f32; 4] {
    let grain = wave(x * 1.58, d * 1.58) * 0.11 + wave(x * 0.28, d * 0.28) * 0.075;
    let stage = Vec3::from_slice(&palette.stage[..3]);
    let (center, field) = match env {
        Env::Meadow => (Vec3::new(0.43, 0.52, 0.22), Vec3::new(0.16, 0.31, 0.11)),
        Env::Forest => (Vec3::new(0.27, 0.35, 0.16), Vec3::new(0.09, 0.22, 0.12)),
        Env::Ice => (Vec3::new(0.35, 0.58, 0.69), Vec3::new(0.72, 0.84, 0.87)),
        Env::Cave => (Vec3::new(0.28, 0.25, 0.23), Vec3::new(0.14, 0.17, 0.20)),
        _ => (stage, Vec3::from_slice(&palette.ground[..3])),
    };
    let t = blend(x, d);
    tint(center.lerp(field, t * t * (3. - 2. * t)), 1. + grain)
}
fn mesh_vertex(mesh: &mut SurfaceMeshData, point: Vec3, n: Vec3, c: [f32; 4]) {
    mesh.positions.push(point.to_array());
    mesh.normals.push(n.to_array());
    mesh.uvs.push([0., 0.]);
    mesh.colors.push(c);
}
fn terrain(mesh: &mut SurfaceMeshData, env: Env, palette: &ArenaPalette) {
    // Uniform indexed lattice, smooth normals and continuous weathered color
    // prevent the old concentric hard arena disk and flat background seam.
    const N: usize = 61;
    let start = mesh.positions.len() as u32;
    for row in 0..N {
        let d = row as f32 - 26.;
        for col in 0..N {
            let x = col as f32 - 30.;
            let h = height(x, d, env);
            let dx = height(x + 0.08, d, env) - height(x - 0.08, d, env);
            let dz = height(x, d + 0.08, env) - height(x, d - 0.08, env);
            let norm = (Vec3::Y - RIGHT * dx / 0.16 - BACK * dz / 0.16).normalize();
            mesh_vertex(mesh, p(x, d, h), norm, color(x, d, env, palette));
            if row > 0 && col > 0 {
                let i = start + (row * N + col) as u32;
                let a = i - N as u32 - 1;
                let b = i - N as u32;
                let c = i - 1;
                mesh.indices.extend([a, b, i, a, i, c]);
            }
        }
    }
}
/// An irregular weathered boulder, with a broken broad upper plane, rather
/// than triangular spikes. Rings taper asymmetrically and sink into dirt.
pub(super) fn rock(mesh: &mut SurfaceMeshData, center: Vec3, r: f32, h: f32, id: u32, snow: bool) {
    const SIDES: usize = 7;
    let ring = |j: usize, top: bool| {
        let a = (j as f32 / SIDES as f32) * std::f32::consts::TAU;
        let rr = r * (0.82 + seed(id * 13 + j as u32) * 0.37);
        center
            + Vec3::new(
                a.cos() * rr * if top { 0.67 } else { 1. },
                if top {
                    h * (0.72 + 0.25 * seed(id + j as u32))
                } else {
                    -0.09
                },
                a.sin() * rr * if top { 0.72 } else { 0.86 },
            )
    };
    let top = center + Vec3::new(r * 0.09, h * 0.94, -r * 0.12);
    let stone = if snow {
        Vec3::new(0.29, 0.42, 0.47)
    } else {
        Vec3::new(0.23, 0.25, 0.24)
    };
    let cap = if snow {
        Vec3::new(0.78, 0.88, 0.92)
    } else {
        Vec3::new(0.37, 0.38, 0.34)
    };
    for j in 0..SIDES {
        let k = (j + 1) % SIDES;
        let (a, b, c, d) = (ring(j, false), ring(k, false), ring(j, true), ring(k, true));
        triangle(
            mesh,
            a,
            c,
            d,
            tint(stone, 0.88 + seed(id + j as u32) * 0.21),
        );
        triangle(
            mesh,
            a,
            d,
            b,
            tint(stone, 0.83 + seed(id + 20 + j as u32) * 0.19),
        );
        triangle(
            mesh,
            top,
            d,
            c,
            tint(cap, 0.93 + seed(id + 50 + j as u32) * 0.14),
        );
    }
}
fn tree(mesh: &mut SurfaceMeshData, x: f32, d: f32, env: Env, id: u32, kind: Tree, size: f32) {
    let mut source = crate::mesh::TerrainMeshData::default();
    // Same regional prototype producer as the overworld. Use the exact
    // arena point and ground contour; no unique collision-bearing object.
    let at = p(x, d, height(x, d, env));
    crate::foliage::append_family_canopy(
        &mut source,
        [-size * 0.66, size * 0.66, -size * 0.66, size * 0.66],
        0.,
        size * 0.54,
        [id as i32, 520],
        [false; 4],
        GroveFamily::Minnesota {
            tree: kind,
            kanto: false,
        },
    );
    append_transformed(mesh, &source.solid, at, Vec3::ONE, Quat::IDENTITY);
}
/// The near-bank forest uses actual native Atlas/model-derived canopies;
/// it shares exactly the outdoor project's silhouette and mesh material.
pub(super) fn shore_tree(mesh: &mut SurfaceMeshData, base: Vec3, height: f32, id: u32) {
    let mut source = crate::mesh::TerrainMeshData::default();
    let kind = match id % 6 {
        0 => Tree::WhitePine,
        1 => Tree::AtlasAspen,
        2 => Tree::AtlasCedar,
        _ => Tree::AtlasSpruce,
    };
    let scale = height
        / match kind {
            Tree::WhitePine => 6.4,
            _ => 4.8,
        };
    let width = height * 0.35;
    crate::foliage::append_family_canopy(
        &mut source,
        [-width, width, -width, width],
        0.,
        scale,
        [id as i32, 501],
        [false; 4],
        GroveFamily::Minnesota {
            tree: kind,
            kanto: false,
        },
    );
    append_transformed(mesh, &source.solid, base, Vec3::ONE, Quat::IDENTITY);
}

// Behind the native local foreground, rounded overlapping bluffs re-create
// the regional landform in continuous strips, not a row of pyramids. Each
// ridge has a full descending back slope. Muted colors recede into the same
// atmospheric fog as the native actor stage.
fn ridges(mesh: &mut SurfaceMeshData, env: Env) {
    if env == Env::Cave {
        return;
    }
    for layer in 0..2 {
        let d = 22. + layer as f32 * 6.5;
        let ice = env == Env::Ice;
        let palette = if ice {
            [Vec3::new(0.16, 0.31, 0.39), Vec3::new(0.49, 0.62, 0.69)]
        } else {
            [Vec3::new(0.13, 0.26, 0.17), Vec3::new(0.24, 0.39, 0.27)]
        };
        let at = |i: i32, row: i32| {
            let x = i as f32 * 1.15;
            let crest = 2.2
                + layer as f32 * 0.65
                + 0.76 * (x * 0.20 + layer as f32).sin()
                + 0.47 * (x * 0.39).cos()
                + 0.22 * (x * 0.92 + layer as f32).sin();
            let d = d + 0.66 * (x * 0.23).sin();
            match row {
                0 => p(x, d - 3.1, 0.34),
                1 => p(x, d, crest),
                _ => p(x, d + 4.5, 0.65),
            }
        };
        for i in -28..28 {
            let color = tint(
                palette[layer as usize],
                0.96 + 0.07 * (i as f32 * 0.3).cos(),
            );
            triangle(mesh, at(i, 0), at(i + 1, 0), at(i + 1, 1), color);
            triangle(mesh, at(i, 0), at(i + 1, 1), at(i, 1), color);
            triangle(mesh, at(i, 1), at(i + 1, 1), at(i + 1, 2), color);
            triangle(mesh, at(i, 1), at(i + 1, 2), at(i, 2), color);
        }
    }
}

fn blades(mesh: &mut SurfaceMeshData, x: f32, d: f32, env: Env, id: u32) {
    let root = p(x, d, height(x, d, env) + 0.006);
    let leaf = Vec3::new(0.25, 0.43, 0.13);
    let wild = seed(id + 220);
    for k in 0..5 {
        let angle = seed(id * 7 + k) * std::f32::consts::TAU;
        let stem = Vec3::new(angle.cos(), 0., angle.sin());
        let h = 0.11 + seed(id + k + 77) * 0.22;
        let b = root + stem * (k as f32 * 0.017);
        let v = (Vec3::Y.cross(stem)) * 0.028;
        triangle(
            mesh,
            b - v,
            b + v,
            b + stem * h * 0.38 + Vec3::Y * h,
            tint(leaf, 0.64 + wild * 0.65),
        );
        triangle(
            mesh,
            b + v,
            b - v,
            b + stem * h * 0.38 + Vec3::Y * h,
            tint(leaf, 0.64 + wild * 0.65),
        );
    }
    // A few native-style buttercup blooms, clustered only at clearing edge.
    if wild > 0.85 {
        let b = root + Vec3::Y * 0.19;
        let petal = [0.92, 0.71, 0.23, 1.];
        for q in 0..5 {
            let a = q as f32 * std::f32::consts::TAU / 5.;
            let tip = b + Vec3::new(a.cos() * 0.046, 0.028, a.sin() * 0.046);
            triangle(
                mesh,
                b,
                tip + Vec3::new(-a.sin() * 0.018, 0., a.cos() * 0.018),
                tip + Vec3::new(a.sin() * 0.018, 0., -a.cos() * 0.018),
                petal,
            );
        }
    }
}
fn cracks(mesh: &mut SurfaceMeshData, env: Env) {
    // A small set of connected, angular ice faults. Thin muted blue seams
    // remain distant from feet and the central attack presentation.
    for i in 0..19 {
        let angle = seed(i + 51) * std::f32::consts::TAU;
        let r = 3.7 + seed(i + 318) * 3.55;
        let x = angle.cos() * r;
        let d = angle.sin() * r;
        if x.abs() < 3.5 && d.abs() < 2.5 {
            continue;
        }
        let mut a = [x, d];
        for j in 0..3 {
            let heading = angle + 0.65 * (seed(i * 7 + j + 111) - 0.5);
            let b = [a[0] + heading.cos() * 0.54, a[1] + heading.sin() * 0.54];
            let (a0, b0) = (
                p(a[0], a[1], height(a[0], a[1], env) + 0.012),
                p(b[0], b[1], height(b[0], b[1], env) + 0.012),
            );
            let off = RIGHT * (-heading.sin()) * 0.019 + BACK * heading.cos() * 0.019;
            triangle(mesh, a0 - off, b0 + off, a0 + off, [0.18, 0.36, 0.48, 1.]);
            triangle(mesh, a0 - off, b0 - off, b0 + off, [0.18, 0.36, 0.48, 1.]);
            a = b;
        }
    }
}
pub(super) fn landscape(mesh: &mut SurfaceMeshData, env: Env, palette: &ArenaPalette) {
    terrain(mesh, env, palette);
    ridges(mesh, env);
    if matches!(env, Env::Meadow | Env::Forest) {
        let forest = env == Env::Forest;
        for row in 0..2 {
            for i in 0..15 {
                let id = (row * 15 + i) as u32;
                let x = (i as f32 - 7.) * 2.02 + (seed(id + 73) - 0.5) * 1.4;
                // Stands frame the two sides; center rear is lower and
                // deeper, giving the actors an uncluttered negative space.
                let d = 7.1
                    + row as f32 * 3.4
                    + 2.6 * (1. - (x.abs() / 14.).min(1.))
                    + seed(id + 89) * 1.6;
                if !forest && row == 0 && i % 5 == 2 {
                    continue;
                }
                let kind = match id % 5 {
                    0 => Tree::AtlasMaple,
                    1 => Tree::AtlasOak,
                    2 => Tree::AtlasAspen,
                    3 => Tree::WhitePine,
                    _ => Tree::AtlasCedar,
                };
                tree(mesh, x, d, env, id, kind, 0.65 + seed(id + 77) * 0.54);
            }
        }
        for i in 0..420 {
            let x = (seed(i * 9 + 11) - 0.5) * 28.;
            let d = seed(i * 9 + 15) * 16. - 5.8;
            if x.hypot(d) > 6.05 && x.hypot(d) < 16. && wave(x, d) > -0.30 {
                blades(mesh, x, d, env, i);
            }
        }
        for i in 0..18 {
            let x = (seed(i + 240) - 0.5) * 24.;
            let d = 5.7 + seed(i + 42) * 6.;
            rock(
                mesh,
                p(x, d, height(x, d, env)),
                0.15 + seed(i + 500) * 0.29,
                0.14 + seed(i + 800) * 0.20,
                i,
                false,
            );
        }
    } else if env == Env::Ice {
        cracks(mesh, env);
        for row in 0..2 {
            for i in 0..12 {
                let id = (row * 12 + i) as u32;
                let x = (i as f32 - 5.5) * 2.75 + (seed(id + 19) - 0.5) * 1.7;
                let d = 8.2 + row as f32 * 4.6 + seed(id + 80) * 1.65;
                tree(
                    mesh,
                    x,
                    d,
                    env,
                    id,
                    if i % 3 == 0 {
                        Tree::SnowPine
                    } else {
                        Tree::SnowSpruce
                    },
                    0.65 + seed(id + 22) * 0.45,
                );
            }
        }
        for i in 0..34 {
            let x = (seed(i * 7 + 82) - 0.5) * 28.;
            let d = 5.8 + seed(i * 6 + 18) * 7.;
            rock(
                mesh,
                p(x, d, height(x, d, env)),
                0.30 + seed(i + 320) * 0.78,
                0.19 + seed(i + 94) * 0.48,
                i,
                true,
            );
        }
    } else if env == Env::Cave {
        for i in 0..40 {
            let x = (i as f32 / 39. - 0.5) * 34.;
            let d = 9.3 + seed(i + 70) * 4.;
            rock(
                mesh,
                p(x, d, height(x, d, env)),
                0.82 + seed(i + 63) * 1.3,
                1.05 + seed(i + 76) * 2.4,
                i,
                false,
            );
        }
    }
}

/// Water encounters occupy a natural broad shingle beach, not a circular
/// floating platform. All battlers and shadows retain their original datum.
/// The broad foreground extends beyond the edge of the frame into the bank.
pub(super) fn beach_limit(angle: f32) -> f32 {
    5.62 + 0.36 * (angle * 3.0 + 0.6).sin()
        + 0.27 * (angle * 5. - 0.35).cos()
        + 4.65 * (-angle.sin()).max(0.).powi(3)
}
pub(super) fn beach(mesh: &mut SurfaceMeshData) {
    const S: usize = 96;
    const R: usize = 12;
    let start = mesh.positions.len() as u32;
    for row in 0..=R {
        let f = 0.018 + 0.982 * row as f32 / R as f32;
        for i in 0..S {
            let a = i as f32 * std::f32::consts::TAU / S as f32;
            let rr = beach_limit(a) * f;
            let (x, d) = (a.cos() * rr, a.sin() * rr);
            let h = 0.07 + 0.005 * (1. - f) * wave(x, d);
            let wet = ((f - 0.77) / 0.23).clamp(0., 1.);
            let dry = Vec3::new(0.53, 0.48, 0.34);
            let damp = Vec3::new(0.30, 0.32, 0.27);
            let c = dry.lerp(damp, wet * wet);
            mesh_vertex(
                mesh,
                p(x, d, h),
                Vec3::Y,
                tint(c, 1. + 0.12 * wave(x * 1.6, d * 1.6)),
            );
            if row > 0 {
                let a0 = start + ((row - 1) * S + i) as u32;
                let b0 = start + ((row - 1) * S + (i + 1) % S) as u32;
                let a1 = start + (row * S + i) as u32;
                let b1 = start + (row * S + (i + 1) % S) as u32;
                mesh.indices.extend([a0, a1, b1, a0, b1, b0]);
            }
        }
    }
    let center = mesh.positions.len() as u32;
    mesh_vertex(mesh, Vec3::Y * 0.07, Vec3::Y, [0.53, 0.48, 0.34, 1.]);
    for i in 0..S {
        mesh.indices
            .extend([center, start + i as u32, start + ((i + 1) % S) as u32]);
    }
    // Rounded cobbles along the distant wet edge; none in the fight zone.
    for i in 0..70 {
        let a = i as f32 * std::f32::consts::TAU / 70.;
        let r = beach_limit(a) - 0.18 - seed(i + 721) * 0.38;
        let x = a.cos() * r;
        let d = a.sin() * r;
        rock(
            mesh,
            p(x, d, 0.074),
            0.066 + seed(i + 219) * 0.14,
            0.045 + seed(i + 747) * 0.10,
            i + 510,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_stays_flat_and_cleared_at_every_actor_station() {
        for env in [Env::Meadow, Env::Forest, Env::Ice, Env::Cave] {
            for x in -3..=3 {
                for d in -3..=3 {
                    assert_eq!(height(x as f32, d as f32, env), 0.07);
                }
            }
        }
        assert!(
            beach_limit(-std::f32::consts::FRAC_PI_2) - beach_limit(std::f32::consts::FRAC_PI_2)
                > 3.
        );
    }
}
