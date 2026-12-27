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
    let hill = (d.max(0.) * 0.08).min(1.);
    // Natural shore/bluff snowbanks are broad, layered rises with irregular
    // crests, not identical rocks on a uniformly flat white plane. The
    // stage itself remains the exact original actor/shadow datum.
    let drifts = match env {
        Env::Ice => {
            let crest = 0.65 + 0.35 * (x * 0.43 + 0.25).sin();
            let back = (1.0 - ((d - 9.2 - (x * 0.14).sin()) / 4.5).powi(2)).max(0.) * crest;
            let flank = (1. - ((x.abs() - 9.4) / 3.8).powi(2)).max(0.)
                * (1. - ((d - 0.9) / 9.).powi(2)).max(0.);
            back * 1.36 + flank * 0.68 + hill * 0.56
        }
        Env::Forest => hill * 1.22 + (1. - ((d - 9.4) / 5.).powi(2)).max(0.) * 0.53,
        Env::Meadow => hill * 0.86 + (1. - ((d - 10.8) / 5.).powi(2)).max(0.) * 0.47,
        Env::Cave => hill * 1.28,
        _ => 0.,
    };
    0.07 + away * (wave(x, d) * 0.36 + drifts)
}
fn color(x: f32, d: f32, env: Env, palette: &ArenaPalette) -> [f32; 4] {
    let grain = wave(x * 1.58, d * 1.58) * 0.11 + wave(x * 0.28, d * 0.28) * 0.075;
    let stage = Vec3::from_slice(&palette.stage[..3]);
    let (center, field) = match env {
        Env::Meadow => (Vec3::new(0.47, 0.40, 0.23), Vec3::new(0.17, 0.33, 0.10)),
        Env::Forest => (Vec3::new(0.31, 0.25, 0.15), Vec3::new(0.085, 0.22, 0.10)),
        Env::Ice => (Vec3::new(0.25, 0.45, 0.64), Vec3::new(0.78, 0.89, 0.97)),
        Env::Cave => (Vec3::new(0.28, 0.25, 0.23), Vec3::new(0.14, 0.17, 0.20)),
        _ => (stage, Vec3::from_slice(&palette.ground[..3])),
    };
    let t = blend(x, d);
    tint(center.lerp(field, t * t * (3. - 2. * t)), 1. + grain)
}
fn mesh_vertex(mesh: &mut SurfaceMeshData, point: Vec3, n: Vec3, c: [f32; 4]) {
    mesh.positions.push(point.to_array());
    mesh.normals.push(n.to_array());
    mesh.uvs
        .push([point.dot(RIGHT) / 4.8, point.dot(BACK) / 4.8]);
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
    let ring = |j: usize, course: usize| {
        let a = j as f32 / SIDES as f32 * std::f32::consts::TAU;
        let rr = r * (0.77 + 0.41 * seed(id * 13 + j as u32));
        let [radial, rise] = match course {
            0 => [1., -0.09],
            1 => [0.89, h * (0.32 + 0.28 * seed(id + 33 + j as u32))],
            _ => [
                0.45 + 0.19 * seed(id + 41 + j as u32),
                h * (0.75 + 0.19 * seed(id + j as u32)),
            ],
        };
        center
            + Vec3::new(
                a.cos() * rr * radial + if course == 2 { r * 0.11 } else { 0. },
                rise,
                a.sin() * rr * 0.86 * radial - if course == 2 { r * 0.07 } else { 0. },
            )
    };
    let top = center + Vec3::new(r * 0.17, h * 0.97, -r * 0.095);
    let mineral = if snow {
        Vec3::new(0.22, 0.31, 0.39)
    } else {
        Vec3::new(0.23, 0.25, 0.24)
    };
    let pale = if snow {
        Vec3::new(0.81, 0.90, 0.98)
    } else {
        Vec3::new(0.42, 0.41, 0.35)
    };
    for j in 0..SIDES {
        let k = (j + 1) % SIDES;
        for course in 0..2 {
            let [a, b, c, d] = [
                ring(j, course),
                ring(k, course),
                ring(j, course + 1),
                ring(k, course + 1),
            ];
            let seam = if course == 0 { 0.68 } else { 0.98 };
            triangle(
                mesh,
                a,
                c,
                d,
                tint(mineral, seam * (0.82 + seed(id + j as u32) * 0.30)),
            );
            triangle(
                mesh,
                a,
                d,
                b,
                tint(mineral, seam * (0.79 + seed(id + 20 + j as u32) * 0.24)),
            );
        }
        let (a, b) = (ring(j, 2), ring(k, 2));
        let edge = if snow {
            0.66 + 0.34 * seed(id + 80 + j as u32)
        } else {
            0.91 + 0.12 * seed(id + 80 + j as u32)
        };
        triangle(mesh, top, b, a, tint(pale, edge));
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

// Minnesota's far landform is a sculpted terrain skin, not a line of
// extruded wedges. The bluff rises out of the actual ground and descends on
// the other side; small wooded summits break the horizon in three dimensions.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn bluff_profile(t: f32) -> f32 {
    smooth(t / 0.43) * (1. - smooth((t - 0.57) / 0.43))
}
fn ridge_point(layer: usize, x: f32, t: f32, env: Env) -> Vec3 {
    let l = layer as f32;
    let center =
        24.0 + l * 8.2 + 0.74 * (x * 0.19 + l * 0.7).sin() + 0.37 * (x * 0.42 - l * 0.3).cos();
    let depth = 10.2 + l * 0.8 + (x * 0.16 + l * 1.4).sin() * 1.35;
    let d = center + (t - 0.50) * depth;
    // Round limestone-capped driftless bluffs, and the quieter northern
    // uplands. Broad asymmetrical shelves are interrupted by wooded ravines.
    let h = 1.56
        + l * 0.78
        + 0.60 * (x * 0.153 + l * 1.5).sin()
        + 0.30 * (x * 0.337 - l * 0.7).cos()
        + 0.12 * (x * 0.71 + l).sin();
    let rise = if env == Env::Ice { h * 0.72 } else { h };
    let profile = bluff_profile(t);
    let ravine = wave(x * 0.46, d * 0.54) * 0.23 * profile;
    let shelf = (smooth((t - 0.18) / 0.11) - smooth((t - 0.43) / 0.13))
        * if layer == 0 && env != Env::Ice {
            0.17 + 0.08 * (x * 0.42).sin()
        } else {
            0.06
        };
    p(
        x,
        d,
        height(x, d, env) - 0.12 + rise * profile + ravine + shelf,
    )
}
fn ridge_paint(layer: usize, x: f32, t: f32, env: Env) -> Vec3 {
    let (shade, light) = match (layer, env) {
        (0, Env::Ice) => (Vec3::new(0.17, 0.30, 0.34), Vec3::new(0.39, 0.51, 0.52)),
        (_, Env::Ice) => (Vec3::new(0.32, 0.43, 0.50), Vec3::new(0.49, 0.59, 0.63)),
        (0, _) => (Vec3::new(0.115, 0.24, 0.145), Vec3::new(0.22, 0.34, 0.215)),
        _ => (Vec3::new(0.27, 0.37, 0.34), Vec3::new(0.40, 0.48, 0.43)),
    };
    let canopy =
        (0.48 + wave(x * 1.17, t * 27.) * 0.31 + wave(x * 0.31, t * 8.) * 0.22).clamp(0., 1.);
    let base = shade.lerp(light, canopy);
    // Sparse bands of eroded limestone are nested in the steep slopes, not
    // an artificial straight stripe across the entire hill.
    if layer == 0 && env != Env::Ice {
        let outcrop = smooth((t - 0.22) / 0.10)
            * (1. - smooth((t - 0.35) / 0.08))
            * smooth(((x * 0.32 + 1.3).sin() + (x * 0.73).cos() * 0.30 - 0.42) / 0.5)
            * 0.48;
        base.lerp(Vec3::new(0.34, 0.34, 0.26), outcrop)
    } else {
        base
    }
}
fn ridge_copse(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    r: f32,
    h: f32,
    phase: f32,
    shade: Vec3,
    pine: bool,
) {
    // Small narrow trunks support distinct vertical woodland silhouettes.
    // Layered, irregular crown skirts and tapered leaders read as real
    // conifers/hardwoods at distance rather than rocks along a ridgeline.
    const S: usize = 7;
    let trunk_top = root + Vec3::Y * h * 0.35;
    let trunk_color = tint(shade, 0.64);
    for side in [RIGHT, BACK] {
        triangle(
            mesh,
            root - side * r * 0.08,
            root + side * r * 0.08,
            trunk_top,
            trunk_color,
        );
        triangle(
            mesh,
            root + side * r * 0.08,
            root - side * r * 0.08,
            trunk_top,
            trunk_color,
        );
    }
    let base = mesh.positions.len() as u32;
    for row in 0..3 {
        for j in 0..S {
            let theta = j as f32 * std::f32::consts::TAU / S as f32 + phase + row as f32 * 0.23;
            let (s, c) = theta.sin_cos();
            let course = if pine {
                [0.72, 0.92, 0.38][row]
            } else {
                [0.64, 0.98, 0.64][row]
            };
            let radius = r
                * course
                * (1. + 0.20 * (theta * 3. + phase).sin() + 0.08 * (theta * 5. - phase).cos());
            let height = if pine {
                [0.26, 0.45, 0.76][row]
            } else {
                [0.34, 0.55, 0.82][row]
            };
            let rise = h * (height + 0.075 * (theta * 2. + phase).sin());
            let point = root + RIGHT * (c * radius) + BACK * (s * radius * 0.86) + Vec3::Y * rise;
            let up = if row == 0 {
                -0.12
            } else if row == 1 {
                0.18
            } else {
                0.66
            };
            let normal = (RIGHT * c + BACK * s + Vec3::Y * up).normalize();
            mesh_vertex(
                mesh,
                point,
                normal,
                tint(
                    shade,
                    0.79 + 0.13 * row as f32 + 0.08 * (theta + phase).cos(),
                ),
            );
        }
    }
    let tip = base + 3 * S as u32;
    mesh_vertex(
        mesh,
        root + RIGHT * (r * 0.11 * phase.sin()) + Vec3::Y * h,
        Vec3::Y,
        tint(shade, 1.13),
    );
    let bottom = tip + 1;
    mesh_vertex(
        mesh,
        root + Vec3::Y * h * 0.27,
        Vec3::Y * (-1.),
        tint(shade, 0.64),
    );
    for j in 0..S {
        let a = base + j as u32;
        let b = base + ((j + 1) % S) as u32;
        let c = a + S as u32;
        let d = b + S as u32;
        let e = c + S as u32;
        let f = d + S as u32;
        mesh.indices
            .extend([bottom, b, a, a, b, d, a, d, c, c, d, f, c, f, e, e, f, tip]);
    }
}
fn ridges(mesh: &mut SurfaceMeshData, env: Env) {
    if env == Env::Cave {
        return;
    }
    // The old face had two large triangles sharing one linear peak. A
    // regular 101 by 13 indexed mesh per ridge gives continuous slope normals
    // across ravines, without a visible polygon seam or overdraw burden.
    const COLS: usize = 101;
    const ROWS: usize = 13;
    for layer in 0..2 {
        let first = mesh.positions.len() as u32;
        for row in 0..ROWS {
            let t = row as f32 / (ROWS - 1) as f32;
            for col in 0..COLS {
                let x = col as f32 * 0.68 - 34.;
                let point = ridge_point(layer, x, t, env);
                let tx =
                    ridge_point(layer, x + 0.04, t, env) - ridge_point(layer, x - 0.04, t, env);
                let tz =
                    ridge_point(layer, x, t + 0.006, env) - ridge_point(layer, x, t - 0.006, env);
                let norm = tx.cross(tz).normalize_or_zero();
                mesh_vertex(mesh, point, norm, tint(ridge_paint(layer, x, t, env), 1.));
                if row > 0 && col > 0 {
                    let i = first + (row * COLS + col) as u32;
                    let a = i - COLS as u32 - 1;
                    let b = i - COLS as u32;
                    let c = i - 1;
                    mesh.indices.extend([a, b, i, a, i, c]);
                }
            }
        }
        // Irregular interlocking groves continue down the shoulder. Upper
        // and lower trees overlap in projection; selective open areas show
        // real pale bluff stone rather than evenly spaced pebbles.
        for row in 0..2 {
            let count = if row == 0 { 94 } else { 48 };
            for i in 0..count {
                let id = i + row * 203 + layer as u32 * 480 + 1901;
                let step = if row == 0 { 0.70 } else { 1.31 };
                let x =
                    (i as f32 - (count as f32 - 1.) * 0.5) * step + (seed(id + 19) - 0.5) * 1.02;
                let stand = (x * 0.41 + 0.9 * row as f32).sin() * 0.68 + (x * 0.13).cos() * 0.32;
                if (row == 1 && stand < -0.28)
                    || (layer == 0 && stand > 0.87 && seed(id + 47) < 0.28)
                {
                    continue;
                }
                let t = if row == 0 {
                    0.47 + (x * 0.27 + 0.7).sin() * 0.11 + (seed(id + 57) - 0.5) * 0.34
                } else {
                    0.33 + (x * 0.33 - 0.6).cos() * 0.08 + (seed(id + 57) - 0.5) * 0.24
                }
                .clamp(0.21, 0.69);
                let root = ridge_point(layer, x, t, env) - Vec3::Y * 0.024;
                let pine = env == Env::Ice || seed(id + 101) > 0.60;
                let r = 0.36 + seed(id + 83) * 0.31;
                let h = if pine {
                    0.72 + seed(id + 37) * 0.47
                } else {
                    0.59 + seed(id + 37) * 0.38
                };
                let woodland = match (layer, env) {
                    (0, Env::Ice) => Vec3::new(0.12, 0.24, 0.25),
                    (_, Env::Ice) => Vec3::new(0.24, 0.37, 0.39),
                    (0, _) => Vec3::new(0.06, 0.17, 0.085),
                    _ => Vec3::new(0.18, 0.29, 0.24),
                };
                let color = woodland.lerp(ridge_paint(layer, x, t, env), seed(id + 81) * 0.34);
                ridge_copse(
                    mesh,
                    root,
                    r * if pine { 0.73 } else { 1. },
                    h,
                    seed(id + 71) * 6.28,
                    color,
                    pine,
                );
            }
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
pub(super) fn landscape(
    ground: &mut SurfaceMeshData,
    mesh: &mut SurfaceMeshData,
    env: Env,
    palette: &ArenaPalette,
) {
    terrain(ground, env, palette);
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
                let d = 7.6 + row as f32 * 4.0 + seed(id + 80) * 2.05;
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
                    0.89 + seed(id + 22) * 0.61,
                );
            }
        }
        // Taller near side trees bracket the scene, never its central actors.
        for (i, (x, d)) in [(-8.9, 4.8), (-10.8, 3.7), (8.6, 5.2), (10.8, 4.1)]
            .into_iter()
            .enumerate()
        {
            tree(
                mesh,
                x,
                d,
                env,
                700 + i as u32,
                if i % 2 == 0 {
                    Tree::SnowSpruce
                } else {
                    Tree::SnowPine
                },
                1.35,
            );
        }
        for i in 0..34 {
            let x = (seed(i * 7 + 82) - 0.5) * 28.;
            let d = 5.8 + seed(i * 6 + 18) * 7.;
            rock(
                mesh,
                p(x, d, height(x, d, env)),
                0.26 + seed(i + 320) * 0.78,
                0.26 + seed(i + 94) * 0.73,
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
pub(super) fn beach(mesh: &mut SurfaceMeshData, scenery: &mut SurfaceMeshData) {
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
            scenery,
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
    fn distant_bluffs_form_smooth_volumetric_woodland_without_stage_geometry() {
        for env in [Env::Meadow, Env::Forest, Env::Ice] {
            let mut m = SurfaceMeshData::default();
            ridges(&mut m, env);
            assert!(m.positions.len() > 9000 && m.positions.len() < 14000);
            assert!(m.indices.len() / 3 < 18500);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len()));
            assert!(
                m.positions
                    .iter()
                    .all(|&v| Vec3::from_array(v).dot(BACK) > 16.0)
            );
            assert!(
                m.normals
                    .iter()
                    .all(|&n| Vec3::from_array(n).is_normalized())
            );
            for x in -18..=18 {
                let x = x as f32;
                let a = ridge_point(0, x, 0., env);
                let summit = ridge_point(0, x, 0.50, env);
                let b = ridge_point(0, x, 1., env);
                assert!(summit.y > a.y + 0.50 && summit.y > b.y + 0.50);
                assert!((ridge_point(0, x + 0.05, 0.5, env).y - summit.y).abs() < 0.09);
            }
        }
        let mut m = SurfaceMeshData::default();
        ridges(&mut m, Env::Cave);
        assert!(m.positions.is_empty());
    }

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
