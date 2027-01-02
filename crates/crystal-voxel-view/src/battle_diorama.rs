use super::{ArenaPalette, GroundCover, SurfaceMeshData, append_transformed, triangle};
use crate::foliage::{GroveFamily, Tree};
use bevy::prelude::{Quat, Vec3};
use crystal_render_api::VisualBattleEnvironment as Env;

/// Water can remain open even after snow has settled on the banks.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Trees {
    pub(super) snow: bool,
    pub(super) season: crystal_render_api::CanopySeason,
}

impl Trees {
    fn form(self, tree: Tree) -> Tree {
        if self.snow {
            tree.winter_form()
        } else {
            tree.at_stage(self.season.stage)
        }
    }
}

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
fn color(x: f32, d: f32, env: Env, palette: &ArenaPalette, cover: GroundCover) -> [f32; 4] {
    let grain = wave(x * 1.58, d * 1.58) * 0.11 + wave(x * 0.28, d * 0.28) * 0.075;
    if let GroundCover::Glacier(ice) = cover {
        let seam = wave(x * 0.64 + d * 0.45, d * 1.77);
        let fill = ice.deep.lerp(ice.frost, 0.42 - 0.22 * blend(x, d));
        return tint(fill.lerp(ice.vein, 0.13 * smooth(seam)), 1. + grain);
    }
    if cover == GroundCover::Snow {
        // Compressed snow in the clearing, wind-packed drifts towards the
        // treeline. Preserve the rough ground normal and every foot height.
        let exposure = blend(x, d);
        let needles = if env == Env::Forest { 0.22 } else { 0.09 };
        let bank = Vec3::new(0.89, 0.96, 1.) * (1. - needles * smooth((d - 5.) / 5.));
        let track = Vec3::new(0.57, 0.71, 0.83);
        let drift = wave(x * 0.74 + d * 0.5, d * 1.78) * 0.23;
        return tint(track.lerp(bank, smooth(exposure + drift)), 1. + grain * 0.62);
    }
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
// Low-frequency domain warping breaks the regular lattice of repeating
// stone joints, blades and snow crust. The gradients stay small and smooth
// so tangent-space details remain legible and the actor datum never moves.
fn ground_uv(point: Vec3) -> [f32; 2] {
    let x = point.dot(RIGHT);
    let d = point.dot(BACK);
    let u = x + 0.71 * (0.18 * x + 0.21 * d).sin() + 0.24 * (0.45 * d - 0.27 * x).cos();
    let v = d + 0.64 * (0.26 * x - 0.15 * d).cos() + 0.27 * (0.39 * d + 0.31 * x).sin();
    [u / 4.8, v / 4.8]
}

fn mesh_vertex(mesh: &mut SurfaceMeshData, point: Vec3, n: Vec3, c: [f32; 4]) {
    mesh.positions.push(point.to_array());
    mesh.normals.push(n.to_array());
    mesh.uvs.push(ground_uv(point));
    mesh.colors.push(c);
}
fn terrain(mesh: &mut SurfaceMeshData, env: Env, palette: &ArenaPalette, cover: GroundCover) {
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
            mesh_vertex(mesh, p(x, d, h), norm, color(x, d, env, palette, cover));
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
pub(super) fn shore_tree(
    mesh: &mut SurfaceMeshData,
    base: Vec3,
    height: f32,
    id: u32,
    trees: Trees,
) {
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
            tree: trees.form(kind),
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
// A distant woodland should read as a contiguous canopy, not separately
// modeled landscape props. The real near trees retain their detailed models;
// the far bluff keeps a dense, source-space canopy heightfield with softly
// scalloped crown tops. No collision, billboard or extra foliage instance.
fn woodland_cover(layer: usize, x: f32, t: f32) -> f32 {
    let l = layer as f32;
    // The tree line descends toward ravines and retreats from occasional
    // exposed slopes. Keep the entire upland backbone wooded, not a row of
    // identical ornamental islands.
    let front = 0.235 + 0.064 * (x * 0.23 + l).sin() + 0.036 * (x * 0.77 + 1.3 * l).cos();
    let back = 0.78 + 0.075 * (x * 0.18 - l).cos() + 0.026 * (x * 0.69 + l).sin();
    let band = smooth((t - front) / 0.105) * smooth((back - t) / 0.12);
    let glade = smooth(((x * 0.32 + l * 1.4).sin() + (x * 0.61).cos() * 0.28 - 0.70) / 0.50)
        * smooth((0.50 - t) / 0.20);
    band * (1. - glade * 0.77)
}
fn canopy_micro(layer: usize, x: f32, d: f32) -> (f32, f32) {
    // A spatially jittered, overlapping crown field. Each crown has a
    // consistent center and size, while shared edges are nested into the
    // forest mass. All coordinates belong to the bluff, never the camera.
    let spacing = 0.74 - layer as f32 * 0.10;
    let (a, b) = ((x / spacing).floor() as i32, (d / spacing).floor() as i32);
    let mut height = 0.0;
    let mut pigment = 0.5;
    for z in b - 1..=b + 1 {
        for k in a - 1..=a + 1 {
            let id = (k as u32).wrapping_mul(16777619)
                ^ (z as u32).wrapping_mul(2166136261)
                ^ (layer as u32).wrapping_mul(0x9e3779b9);
            let cx = (k as f32 + 0.5 + (seed(id.wrapping_add(31)) - 0.5) * 0.64) * spacing;
            let cz = (z as f32 + 0.5 + (seed(id.wrapping_add(53)) - 0.5) * 0.64) * spacing;
            let r = spacing * (0.72 + 0.19 * seed(id.wrapping_add(79)));
            let q = ((x - cx) / r).powi(2) + ((d - cz) / (r * 0.88)).powi(2);
            let crown = (1. - q).max(0.).sqrt() * (0.57 + 0.33 * seed(id.wrapping_add(113)));
            if crown > height {
                height = crown;
                pigment = seed(id.wrapping_add(137));
            }
        }
    }
    (height, pigment)
}
fn wooded_point(layer: usize, x: f32, t: f32, env: Env) -> Vec3 {
    let p = ridge_point(layer, x, t, env);
    let cover = woodland_cover(layer, x, t);
    let (crown, _) = canopy_micro(layer, x, p.dot(BACK));
    let scale = if layer == 0 { 1. } else { 0.80 };
    let winter = if env == Env::Ice { 0.84 } else { 1. };
    // Stay beneath the previous highest individual silhouette. Continuous
    // low crest relief suggests crowns with depth rather than giant bumps.
    p + Vec3::Y * (cover * (0.25 + crown * 0.78) * scale * winter)
}
fn wooded_paint(layer: usize, x: f32, t: f32, env: Env) -> Vec3 {
    let base = ridge_paint(layer, x, t, env);
    let p = ridge_point(layer, x, t, env);
    let (crown, pigment) = canopy_micro(layer, x, p.dot(BACK));
    let (deep, light) = match (layer, env) {
        (0, Env::Ice) => (Vec3::new(0.07, 0.14, 0.14), Vec3::new(0.26, 0.39, 0.39)),
        (_, Env::Ice) => (Vec3::new(0.15, 0.25, 0.29), Vec3::new(0.35, 0.45, 0.47)),
        (0, _) => (Vec3::new(0.025, 0.085, 0.037), Vec3::new(0.12, 0.25, 0.11)),
        _ => (Vec3::new(0.08, 0.17, 0.10), Vec3::new(0.22, 0.32, 0.23)),
    };
    // Interleaved dark crown recesses and warmer/snow-dusted upper leaves.
    // Enough contrast remains after the existing distance fog.
    let treetops = deep.lerp(
        light,
        (smooth((crown - 0.32) / 0.54) * 0.80 + pigment * 0.20).clamp(0., 1.),
    );
    base.lerp(treetops, woodland_cover(layer, x, t))
}
fn canopy_tuft(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    r: f32,
    h: f32,
    phase: f32,
    pigment: Vec3,
    pine: bool,
) {
    // Tiny exposed treetops emerge from the connected foliage skin. Unlike
    // the old boulder-sized props, all roots are buried into the canopy;
    // only the upper leafy tier shapes the actual skyline.
    const S: usize = 6;
    let first = mesh.positions.len() as u32;
    for j in 0..S {
        let theta = j as f32 * std::f32::consts::TAU / S as f32 + phase;
        let (a, b) = theta.sin_cos();
        let rr = r * (1. + (theta * 3. + phase).sin() * 0.14);
        let y = h * (0.16 + 0.16 * (theta * 2. + phase).cos());
        mesh_vertex(
            mesh,
            root + RIGHT * (a * rr) + BACK * (b * rr) + Vec3::Y * y,
            (RIGHT * a + BACK * b + Vec3::Y * 0.35).normalize(),
            tint(pigment, 0.84),
        );
    }
    let tip = first + S as u32;
    let top = root + RIGHT * (r * 0.17 * phase.sin()) + Vec3::Y * h * if pine { 1. } else { 0.75 };
    mesh_vertex(mesh, top, Vec3::Y, tint(pigment, 1.17));
    for j in 0..S {
        let a = first + j as u32;
        let b = first + ((j + 1) % S) as u32;
        // RIGHT/HORIZONTAL back basis has the source terrain's winding.
        mesh.indices.extend([b, a, tip]);
    }
}
/// Only the distant skyline is shared with a cropped route. Place its
/// front slope just beyond the last source row and sink the skirt below
/// the riverbed, so the finite mesh never ends in a straight sky seam.
pub(super) fn horizon(mesh: &mut SurfaceMeshData, env: Env, distance: f32, doubles: bool) {
    let mut hills = SurfaceMeshData::default();
    ridges(&mut hills, env, GroundCover::Normal);
    let rotation = if doubles {
        Quat::from_rotation_y(-7.8_f32.atan2(11.6))
    } else {
        Quat::IDENTITY
    };
    let offset = rotation * (BACK * (distance - 21.) - Vec3::Y * 2.1);
    append_transformed(mesh, &hills, offset, Vec3::new(1., 1.38, 1.), rotation);
}

fn ridges(mesh: &mut SurfaceMeshData, env: Env, cover: GroundCover) {
    if env == Env::Cave {
        return;
    }
    // Continuous triangulated mesh with canopy relief and smooth normals:
    // 12,240 triangles, below the prior 16,024 individual-prop approach.
    const COLS: usize = 171;
    const ROWS: usize = 19;
    let paint = if cover == GroundCover::Snow { Env::Ice } else { env };
    for layer in 0..2 {
        let first = mesh.positions.len() as u32;
        for row in 0..ROWS {
            let t = row as f32 / (ROWS - 1) as f32;
            for col in 0..COLS {
                let x = col as f32 * 0.4 - 34.;
                let point = wooded_point(layer, x, t, env);
                let tx =
                    wooded_point(layer, x + 0.04, t, env) - wooded_point(layer, x - 0.04, t, env);
                let tz =
                    wooded_point(layer, x, t + 0.006, env) - wooded_point(layer, x, t - 0.006, env);
                let norm = tx.cross(tz).normalize_or_zero();
                mesh_vertex(mesh, point, norm, tint(wooded_paint(layer, x, t, paint), 1.));
                if row > 0 && col > 0 {
                    let i = first + (row * COLS + col) as u32;
                    let a = i - COLS as u32 - 1;
                    let b = i - COLS as u32;
                    let c = i - 1;
                    mesh.indices.extend([a, b, i, a, i, c]);
                }
            }
        }
        // Forest skyline relief is intentionally attached to the contiguous
        // crown field, with gaps and overlapping groups rather than planted
        // rows. Tiny tips cannot detach or turn into giant distant rocks.
        for i in 0..88 {
            let id = i + layer as u32 * 113 + 811;
            let x = (i as f32 - 43.5) * 0.77 + (seed(id + 11) - 0.5) * 0.64;
            let t = 0.49 + 0.065 * (x * 0.43 + layer as f32).sin() + (seed(id + 17) - 0.5) * 0.105;
            if seed(id + 37) < 0.15 || woodland_cover(layer, x, t) < 0.85 {
                continue;
            }
            let root = wooded_point(layer, x, t, env) - Vec3::Y * 0.13;
            let pine = (cover == GroundCover::Normal && env == Env::Ice) || seed(id + 61) > 0.60;
            let r = 0.17 + 0.13 * seed(id + 74);
            let h = 0.31 + 0.15 * seed(id + 96);
            if paint == Env::Ice && !pine {
                // These are the same tiny distant hardwood anchors as the
                // thawed bank. Preserve their rounded/forked silhouette as
                // bare twigs instead of inventing a new pine skyline.
                let a = seed(id + 53) * 6.28;
                let bark = Vec3::new(0.24,0.24,0.23);
                for j in 0..3 {
                    let angle=a+j as f32*std::f32::consts::TAU/3.;
                    let out=RIGHT*angle.cos()+BACK*angle.sin();
                    let side=Vec3::Y.cross(out)*r*0.085;
                    let stem=root+Vec3::Y*h*0.20;
                    let tip=root+out*r*0.72+Vec3::Y*h*0.75;
                    triangle(mesh,stem-side,stem+side,tip,tint(bark,0.85));
                    triangle(mesh,stem+side,stem-side,tip,tint(bark,0.85));
                }
            } else {
                canopy_tuft(mesh,root,r,h,seed(id+53)*6.28,
                    wooded_paint(layer,x,t,paint),pine);
            }
        }
    }
}

fn blades(mesh: &mut SurfaceMeshData, x: f32, d: f32, env: Env, id: u32, snow: bool) {
    let root = p(x, d, height(x, d, env) + 0.006);
    let leaf = if snow { Vec3::new(0.52, 0.39, 0.21) } else { Vec3::new(0.25, 0.43, 0.13) };
    let wild = seed(id + 220);
    if snow && wild < 0.75 {
        return;
    }
    for k in 0..5 {
        let angle = seed(id * 7 + k) * std::f32::consts::TAU;
        let stem = Vec3::new(angle.cos(), 0., angle.sin());
        let h = (0.11 + seed(id + k + 77) * 0.22) * if snow { 0.62 } else { 1. };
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
    if !snow && wild > 0.85 {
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
// The Rainy River winter route and its thawed meadow use this same set
// of planted anchors, including row openings. Only the crown form changes.
fn meadow_trees(forest: bool, snowy: bool) -> impl Iterator<Item=(u32,f32,f32,Tree,f32)> {
    (0..2).flat_map(move |row| (0..15).filter_map(move |i| {
        if !forest && row==0 && i%5==2 {return None;}
        let id=(row*15+i) as u32;
        let x=(i as f32-7.)*2.02+(seed(id+73)-0.5)*1.4;
        let d=7.1+row as f32*3.4+2.6*(1.-(x.abs()/14.).min(1.))+seed(id+89)*1.6;
        let clear=match id%5 {
            0=>Tree::AtlasMaple,1=>Tree::AtlasOak,2=>Tree::AtlasAspen,
            3=>Tree::WhitePine,_=>Tree::AtlasCedar,
        };
        let kind=if snowy {clear.winter_form()}else{clear};
        Some((id,x,d,kind,0.65+seed(id+77)*0.54))
    }))
}
pub(super) fn landscape(
    ground: &mut SurfaceMeshData,
    mesh: &mut SurfaceMeshData,
    env: Env,
    palette: &ArenaPalette,
    cover: GroundCover,
    trees: Trees,
) {
    if let GroundCover::Glacier(ice) = cover {
        // The cave shell sits on its own sloping scree. Follow that profile
        // with the ice surface and its faults, without a second outdoor bank.
        terrain(ground, Env::Cave, palette, cover);
        cracks(mesh, Env::Cave);
        super::venues::ice::append(mesh, ice);
        return;
    }
    let snow = cover == GroundCover::Snow;
    terrain(ground, env, palette, cover);
    ridges(mesh, env, cover);
    if matches!(env, Env::Meadow | Env::Forest) {
        for (id, x, d, kind, size) in meadow_trees(env == Env::Forest, snow) {
            tree(mesh, x, d, env, id, kind.at_stage(trees.season.stage), size);
        }
        for i in 0..420 {
            let x = (seed(i * 9 + 11) - 0.5) * 28.;
            let d = seed(i * 9 + 15) * 16. - 5.8;
            if x.hypot(d) > 6.05 && x.hypot(d) < 16. && wave(x, d) > -0.30 {
                blades(mesh, x, d, env, i, snow);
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
                snow,
            );
        }
    } else if env == Env::Ice {
        cracks(mesh, env);
        if cover == GroundCover::RiverBank {
            for (id,x,d,kind,size) in meadow_trees(false,true) {
                tree(mesh,x,d,env,id,kind,size);
            }
        } else {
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
        if let GroundCover::Soudan(station) = cover {
            super::venues::soudan::append(mesh, station);
        } else {
            super::venues::append(mesh, env, cover);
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
            ridges(&mut m, env, GroundCover::Normal);
            assert!(m.positions.len() > 2 * 171 * 19 && m.positions.len() < 7800);
            assert!(m.indices.len() / 3 > 12240 && m.indices.len() / 3 < 13500);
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
                assert_eq!(wooded_point(0, x, 0., env), a);
                assert_eq!(wooded_point(0, x, 1., env), b);
                // True continuous forest backbone, calibrated to smaller
                // height than the old miniature individual tree props.
                assert!(woodland_cover(0, x, 0.50) > 0.95);
                assert!(wooded_point(0, x, 0.50, env).y > summit.y + 0.22);
                assert!(wooded_point(0, x, 0.50, env).y < summit.y + 1.0);
            }
        }
        let mut m = SurfaceMeshData::default();
        ridges(&mut m, Env::Cave, GroundCover::Normal);
        assert!(m.positions.is_empty());
    }

    #[test]
    fn rainy_river_frozen_bank_keeps_every_thawed_tree_anchor_and_species() {
        let thaw=meadow_trees(false,false).collect::<Vec<_>>();
        let frozen=meadow_trees(false,true).collect::<Vec<_>>();
        assert_eq!(thaw.len(),27);
        assert_eq!(frozen.len(),thaw.len());
        let mut hardwoods=0;
        for ((a,x,d,kind,size),(b,x2,d2,winter,size2)) in thaw.into_iter().zip(frozen) {
            assert_eq!((a,x,d,size),(b,x2,d2,size2));
            assert_eq!(winter,kind.winter_form());
            if matches!(kind,Tree::AtlasMaple|Tree::AtlasOak|Tree::AtlasAspen) {
                hardwoods+=1;
                assert!(matches!(winter,Tree::WinterAtlasMaple|Tree::WinterAtlasOak|Tree::WinterAtlasAspen));
            }
        }
        assert!(hardwoods>12);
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
