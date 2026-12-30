//! Cedar gates at the forest trails. The passage is inset on its native
//! left-hand door. Side glazing and a second gable face the reverse camera.

use std::f32::consts::TAU;

use bevy::math::Vec2;

use super::{CREAM, Facade, GOLD, GridGeometry, IRON, Paint, SPRUCE, Structure, TerrainMeshData};
use crate::mesh::{mark_authored_rect, northstar};
use crate::scenery_finish::{ATLAS_LIGHT_UV, material_uv};

const PINE: Paint = [0.115, 0.049, 0.025];
const HEARTWOOD: Paint = [0.373, 0.108, 0.034];
const BIRCH: Paint = [0.692, 0.351, 0.124];
const WINDOW: Paint = [0.072, 0.218, 0.269];
const SNOW: Paint = [0.817, 0.912, 0.969];

fn walls(h: &mut Structure<'_>, snow: bool) {
    h.block([0.16, 7.84], [0., 4.64], [1.28, 7.83], PINE);
    for wing in [[0.16, 1.97], [4.03, 7.84]] {
        h.block(wing, [0., 4.65], [0.46, 1.37], PINE);
        h.block(wing, [0., 0.53], [0.32, 1.29], IRON);
    }
    // Alternating courses terminate under the corner boards. The recessed
    // front bay stays open across the full two-cell entrance.
    for j in 0..12 {
        let y = 0.49 + j as f32 * 0.336;
        let top = [y, y + 0.31];
        let wood = HEARTWOOD.map(|c| c * [1.12, 0.98, 1.05, 0.91, 0.97][j % 5]);
        for wing in [[0.17, 1.95], [4.05, 7.83]] {
            h.block(wing, top, [0.37, 0.51], wood);
        }
        for side in [[0.1, 0.23], [7.77, 7.9]] {
            h.block(side, top, [0.44, 7.78], wood);
        }
        h.block([0.13, 7.87], top, [7.77, 7.89], wood);
    }
    for x in [0.23, 1.83, 4.17, 7.77] {
        h.block([x - 0.146, x + 0.146], [0., 4.68], [0.17, 0.54], PINE);
        h.block([x - 0.105, x + 0.105], [0.26, 4.35], [0.12, 0.2], BIRCH);
        for y in [0.42, 3.78] {
            h.block([x - 0.16, x + 0.16], [y, y + 0.18], [0.09, 0.56], IRON);
        }
    }
    for x in [0.2, 7.8] {
        h.block([x - 0.173, x + 0.173], [0., 4.69], [7.54, 7.95], PINE);
    }
    h.block([1.96, 4.04], [0., 0.086], [0., 1.3], [0.45, 0.36, 0.27]);
    h.block([1.95, 4.05], [3.41, 4.67], [0.34, 1.32], PINE);
    for i in 0..6 {
        let x = 2. + i as f32 * 0.333;
        h.block([x, x + 0.316], [0.086, 3.425], [1.16, 1.35], SPRUCE);
    }
    for y in [0.29, 1.91, 3.19] {
        h.block([2., 4.], [y, y + 0.13], [1.06, 1.17], PINE);
    }
    for x in [2.13, 2.69, 3.25] {
        h.block([x, x + 0.514], [2.04, 3.18], [1.1, 1.17], WINDOW);
    }
    h.block([3.68, 3.84], [1.19, 1.48], [0.93, 1.18], GOLD);
    for x in [1.62, 4.38] {
        h.block([x - 0.144, x + 0.144], [2.44, 3.57], [0.1, 0.44], PINE);
        let first = h.surface.uvs.len();
        h.block([x - 0.113, x + 0.113], [2.58, 3.31], [0.028, 0.22], [1., 0.657, 0.18]);
        h.surface.uvs[first..].fill([ATLAS_LIGHT_UV[0], 0.89]);
        h.block([x - 0.205, x + 0.205], [3.27, 3.42], [0., 0.37], IRON);
    }
    // The long side faces the path into the woods. Carry the sill,
    // reflected sky and bronze muntins right round the corner.
    for x in [0.08, 7.92] {
        for d in [2.39, 5.85] {
            h.block([x - 0.11, x + 0.11], [1.2, 3.48], [d - 1.1, d + 1.1], PINE);
            for i in [-1., 1.] {
                let c = d + i * 0.495;
                for y in [1.39, 2.37] {
                    h.block([x - 0.14, x + 0.14], [y, y + 0.873], [c - 0.44, c + 0.44], WINDOW);
                }
            }
            h.block([x - 0.206, x + 0.206], [1.15, 1.32], [d - 1.28, d + 1.28], BIRCH);
        }
    }
    for depth in [0.259, 8.031] {
        let x = if depth < 1. { 5.95 } else { 4. };
        h.block([x - 1.22, x + 1.22], [1.12, 3.6], [depth - 0.09, depth + 0.131], PINE);
        for j in 0..3 {
            let a = x - 1.073 + j as f32 * 0.742;
            for y in [1.3, 2.39] {
                h.block([a, a + 0.642], [y, y + 0.993], [depth - 0.13, depth + 0.158], WINDOW);
            }
        }
        h.block([x - 1.39, x + 1.39], [1.04, 1.22], [depth - 0.234, depth + 0.26],
            if snow { SNOW } else { BIRCH });
    }
}

fn gable(h: &mut Structure<'_>, snow: bool, north: bool) {
    let peak = |x: f32| 7.427 - (x - 4.).abs() * 0.646;
    let roof = if north { [0.353, 0.101, 0.039] } else { [0.24, 0.069, 0.041] };
    h.block([0.02, 7.98], [4.35, 4.63], [0.084, 7.99], PINE);
    for depth in [0.225, 7.817] {
        for i in 0..16 {
            let x = i as f32 * 0.5;
            let l = x + 0.009;
            let r = x + 0.498;
            let mut p = [
                [l, 4.51, depth], [r, 4.51, depth],
                [r, peak(r) - 0.17, depth], [l, peak(l) - 0.17, depth],
            ];
            if depth > 4. {
                p.reverse();
            }
            h.panel(p, if i % 3 == 0 { BIRCH } else { HEARTWOOD });
        }
        for [a, b] in [[-0.26, 4.], [4., 8.26]] {
            let d = if depth < 4. { 0.013 } else { 8.1 };
            let strip = |y0: f32, y1: f32| {
                let mut p = [
                    [a, peak(a) + y0, d], [b, peak(b) + y0, d],
                    [b, peak(b) + y1, d], [a, peak(a) + y1, d],
                ];
                if d > 4. {
                    p.reverse();
                }
                p
            };
            h.panel(strip(-0.36, 0.01), PINE);
            h.panel(strip(0.01, 0.093), GOLD);
        }
    }
    // Each course overlaps the next. Snow rests on the raised shingles,
    // leaving the fascia, ridge trim and soffits exposed.
    for row in 0..14 {
        let x = -0.26 + row as f32 * (4.26 / 7.);
        let y = x + 4.26 / 7.;
        let left = if row < 7 { 0.101 } else { 0.028 };
        let right = if row < 7 { 0.028 } else { 0.101 };
        let mut d = 0.007_f32;
        for j in 0..12 {
            let e = (d + if j == 0 && row % 2 != 0 { 0.392 } else { 0.796 }).min(8.12_f32);
            let pigment = if snow { SNOW } else { roof };
            let tint = 0.86 + 0.048 * ((j * 7 + row * 11) % 5) as f32;
            h.panel(
                [
                    [x, peak(x) + left, d], [y, peak(y) + right, d],
                    [y, peak(y) + right, e], [x, peak(x) + left, e],
                ],
                pigment.map(|c| c * tint),
            );
            let outward = if row < 7 { x } else { y };
            let mut edge = [
                [outward, peak(outward) - 0.265, d], [outward, peak(outward) + 0.101, d],
                [outward, peak(outward) + 0.101, e], [outward, peak(outward) - 0.265, e],
            ];
            if row >= 7 {
                edge.reverse();
            }
            h.panel(edge, roof.map(|v| v * 0.69));
            if e >= 8.12 { break; }
            d = e;
        }
    }
    h.block([3.84, 4.16], [7.35, 7.64], [0.004, 8.129], if snow { SNOW } else { PINE });
    // A corbelled stone flue catches the silhouette from the woods.
    for j in 0..7 {
        let y = 5.6 + j as f32 * 0.285;
        let lip = if j == 6 { 0.115 } else { 0. };
        let stone = if snow && j == 6 { SNOW } else { [0.267, 0.196, 0.161] };
        h.block([5.968 - lip, 6.808 + lip], [y, y + 0.274], [5.48 - lip, 6.417 + lip], stone);
    }
    h.block([6.103, 6.693], [7.545, 7.62], [5.62, 6.289], IRON);
}

fn medallion(h: &mut Structure<'_>) {
    let disk = |angle: f32, radius: f32, depth: f32| {
        [4. + angle.cos() * radius, 5.587 + angle.sin() * radius, depth]
    };
    for i in 0..24 {
        let a = i as f32 * TAU / 24.;
        let b = (i + 1) as f32 * TAU / 24.;
        for (inner, outer, d, paint) in [
            (0., 0.936, 0.078, CREAM),
            (0.936, 1.016, 0.078, GOLD),
            (1.016, 1.103, 0.078, PINE),
        ] {
            h.panel(
                [disk(a, inner, d), disk(a, outer, d), disk(b, outer, d), disk(b, inner, d)],
                paint,
            );
        }
        h.panel(
            [disk(a, 1.103, 0.078), disk(a, 1.103, 0.261),
             disk(b, 1.103, 0.261), disk(b, 1.103, 0.078)],
            PINE,
        );
    }
    h.block([3.933, 4.067], [4.942, 5.242], [0.039, 0.083], PINE);
    for (level, width, d) in [(5.108, 0.554, 0.03), (5.407, 0.437, 0.022), (5.667, 0.312, 0.014)] {
        let tip = [4., level + 0.57, d];
        h.panel([[4. - width, level, d], [4. + width, level, d], tip, tip], SPRUCE);
    }
}

fn firewood(h: &mut Structure<'_>) {
    for j in 0..3 {
        for k in 0..4 - j {
            let x = 6.102 + 0.25 * j as f32 + k as f32 * 0.475;
            let y = 0.268 + j as f32 * 0.383;
            let rim = |a: f32, d: f32| [x + 0.234 * a.cos(), y + 0.234 * a.sin(), d];
            for m in 0..8 {
                let a = m as f32 * TAU / 8.;
                let b = (m + 1) as f32 * TAU / 8.;
                h.panel([rim(a, 0.008), rim(a, 0.51), rim(b, 0.51), rim(b, 0.008)], PINE);
                let center = [x, y, 0.008];
                h.panel([center, rim(a, 0.008), rim(b, 0.008), center],
                    if (k + j) % 3 == 0 { BIRCH } else { CREAM });
            }
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
    north: bool,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (_, _, _, south) = grid.bounds(site.left + 7, site.top + 7);
    let start = mesh.solid.positions.len();
    let mut h = Structure { surface: &mut mesh.solid, grid, west, south };
    walls(&mut h, snow);
    gable(&mut h, snow, north);
    medallion(&mut h);
    firewood(&mut h);
    for uv in &mut mesh.solid.uvs[start..] {
        if uv[0] != ATLAS_LIGHT_UV[0] {
            *uv = material_uv(0.78, 0.);
        }
    }
    let (x, _, z, _) = grid.bounds(site.left + site.door + 1, site.top + 7);
    paintings.link_reveal(mesh, start, paintings.surface.positions.len(), Vec2::new(x, z));
    mark_authored_rect(mesh, grid, [site.left, site.top, 8, 8], "northstar/forest-gate");
}
