//! Native southern institutions: hand-finished metal skins, layered glass,
//! proper mechanical roof infrastructure, and physical dimensional lettering.
//! All measurements are inside the source lot, in 8px source units.
use super::{
    CREAM, GOLD, IRON, PEARL, Paint, REFLECTION, SLATE, SNOW, STONE, Structure, city_lights,
};

fn face(h: &mut Structure<'_>, x: [f32; 2], y: [f32; 2], d: f32, c: Paint) {
    h.panel(
        [
            [x[0], y[0], d],
            [x[1], y[0], d],
            [x[1], y[1], d],
            [x[0], y[1], d],
        ],
        c,
    );
}
fn blend(a: Paint, b: Paint, t: f32) -> Paint {
    std::array::from_fn(|i| a[i] * (1. - t) + b[i] * t)
}
pub(super) fn glazing(
    h: &mut Structure<'_>,
    [a, b]: [f32; 2],
    [lo, hi]: [f32; 2],
    d: f32,
    glass: Paint,
    frame: Paint,
    start: usize,
) {
    // A recessed rubber gasket surrounds smaller insulated glass leaves.
    // A thin transom breaks the overlarge uniform green panel; individual
    // panes carry the sky, deep interior and distant floor as subtle colors.
    let span = b - a;
    let ht = hi - lo;
    let n = (span / 0.92).round().max(2.) as usize;
    let step = span / n as f32;
    let dark = blend(glass, IRON, 0.61);
    let z = d - 0.125;
    face(h, [a, b], [lo, hi], z + 0.017, dark);
    for i in 0..n {
        let l = a + i as f32 * step + 0.042;
        let r = a + (i + 1) as f32 * step - 0.042;
        let split = lo + ht * 0.66;
        let tint = if i % 3 == 0 {
            0.11
        } else if i % 3 == 1 {
            0.03
        } else {
            0.07
        };
        let lamp = h.surface.positions.len();
        for (y, tone) in [
            (
                [lo + 0.045, lo + ht * 0.28],
                blend(glass, IRON, 0.28 + tint),
            ),
            (
                [lo + ht * 0.28, split - 0.035],
                blend(glass, PEARL, 0.10 + tint),
            ),
            (
                [split + 0.035, hi - 0.045],
                blend(glass, REFLECTION, 0.22 + tint),
            ),
        ] {
            face(h, [l, r], y, z, tone);
        }
        city_lights::mark_window(h.surface, lamp..h.surface.positions.len(), start, false);
        // Narrow specular ribbons are shaped surfaces, not thick white posts.
        let y = lo + ht * 0.38;
        h.panel(
            [
                [l + 0.035, y, z - 0.009],
                [r - 0.035, split - 0.095, z - 0.009],
                [r - 0.035, split - 0.041, z - 0.009],
                [l + 0.035, y + 0.054, z - 0.009],
            ],
            blend(glass, REFLECTION, 0.48),
        );
        if i > 0 {
            let x = a + i as f32 * step;
            h.block(
                [x - 0.035, x + 0.035],
                [lo, hi],
                [z - 0.047, z + 0.024],
                frame,
            );
            face(
                h,
                [x - 0.027, x - 0.016],
                [lo + 0.025, hi - 0.025],
                z - 0.051,
                PEARL,
            );
        }
        h.block(
            [l, r],
            [split - 0.026, split + 0.026],
            [z - 0.044, z + 0.02],
            frame,
        );
    }
    for x in [[a - 0.045, a + 0.035], [b - 0.035, b + 0.045]] {
        h.block(x, [lo, hi], [z - 0.052, z + 0.025], frame);
    }
    for y in [[lo - 0.04, lo + 0.034], [hi - 0.034, hi + 0.04]] {
        h.block([a - 0.04, b + 0.04], y, [z - 0.048, z + 0.03], frame);
    }
}
pub(super) fn medical_cladding(h: &mut Structure<'_>, w: f32, c: f32, wall: f32, accent: Paint) {
    // Pearl facade panels meet at hairline joints and a darker water table.
    // The metal coping and sill remain one continuous architectural datum.
    let stone = blend(PEARL, SLATE, 0.22);
    h.block([0.24, w - 0.24], [0.33, 0.51], [0.88, 0.99], stone);
    h.block([0.24, w - 0.24], [2.89, 3.00], [0.90, 0.99], accent);
    h.block(
        [0.25, w - 0.25],
        [wall - 0.31, wall - 0.18],
        [0.83, 0.99],
        stone,
    );
    for (l, r) in [(0.24, c - 1.86), (c + 1.86, w - 0.24)] {
        let bays = ((r - l) / 1.45).round().max(1.) as usize;
        for i in 0..bays {
            let x = l + (r - l) * i as f32 / bays as f32;
            face(h, [x, x + 0.032], [3.06, wall - 0.35], 0.994, stone);
            face(h, [x + 0.033, x + 0.05], [3.06, wall - 0.35], 0.993, CREAM);
        }
    }
    // Clad the corner returns as panels rather than bare oversize cubes.
    for x in [0.162, w - 0.162] {
        for z in [1.26, 3.44, 5.65, 7.62] {
            let a = [x, 0.52, z];
            let b = [x, wall - 0.22, z];
            let c = [x, wall - 0.22, z + 0.045];
            let d = [x, 0.52, z + 0.045];
            let mut pts = [a, b, c, d];
            if x > w * 0.5 {
                pts.reverse();
            }
            h.panel(pts, stone);
        }
    }
}
pub(super) fn air_handler(h: &mut Structure<'_>, x: f32, wall: f32, accent: Paint, snowy: bool) {
    // A real raised HVAC skid, service panel split, deep intake louvers,
    // rounded-looking angular fan ring and drainage rather than a slab.
    let base = wall + 0.24;
    h.block([x, x + 2.35], [base, base + 0.09], [3.0, 6.46], STONE);
    h.block(
        [x + 0.12, x + 2.23],
        [base + 0.09, base + 0.88],
        [3.15, 6.31],
        blend(PEARL, accent, 0.28),
    );
    h.block(
        [x + 0.08, x + 2.27],
        [base + 0.88, base + 0.985],
        [3.10, 6.37],
        accent,
    );
    for d in [3.43, 4.84, 6.04] {
        h.block(
            [x + 0.16, x + 2.2],
            [base + 0.15, base + 0.79],
            [d, d + 0.035],
            IRON,
        );
        for i in 0..5 {
            let y = base + 0.21 + i as f32 * 0.117;
            h.block(
                [x + 0.21, x + 2.15],
                [y, y + 0.049],
                [d - 0.045, d + 0.01],
                SLATE,
            );
        }
    }
    // The circular intake rims are actual twelve-sided metal rings in
    // the roof plane; fan blades sit within, with no added world props.
    let top = base + 0.985;
    for d in [4.03, 5.45] {
        let pt = |i: usize, rad: f32, y: f32| {
            let q = i as f32 * std::f32::consts::TAU / 16.;
            [x + 1.175 + q.cos() * rad, y, d + q.sin() * rad]
        };
        for i in 0..16 {
            h.panel(
                [
                    pt(i, 0.61, top + 0.025),
                    pt(i + 1, 0.61, top + 0.025),
                    pt(i + 1, 0.49, top + 0.025),
                    pt(i, 0.49, top + 0.025),
                ],
                PEARL,
            );
            h.panel(
                [
                    pt(i, 0.48, top + 0.01),
                    pt(i + 1, 0.48, top + 0.01),
                    pt(i + 1, 0.12, top + 0.01),
                    pt(i, 0.12, top + 0.01),
                ],
                if i % 4 < 2 { IRON } else { SLATE },
            );
        }
        h.block(
            [x + 1.075, x + 1.275],
            [top + 0.02, top + 0.075],
            [d - 0.10, d + 0.10],
            STONE,
        );
        for k in 0..3 {
            let p = d - 0.28 + k as f32 * 0.28;
            h.block(
                [x + 0.73, x + 1.62],
                [top + 0.034, top + 0.073],
                [p - 0.02, p + 0.02],
                SLATE,
            );
        }
    }
    if snowy {
        // Snow stays on cool housing shoulders rather than obstructing vents.
        for a in [x + 0.12, x + 1.87] {
            h.block([a, a + 0.30], [top, top + 0.055], [3.14, 6.30], SNOW);
        }
    }
}
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [7, 4, 4, 4, 7],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'G' => [7, 4, 5, 5, 7],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [7, 5, 5, 5, 7],
        b'P' => [7, 5, 7, 4, 4],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [7, 4, 7, 1, 7],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'Y' => [5, 5, 2, 2, 2],
        _ => [0; 5],
    }
}
pub(in crate::mesh::minnesota_architecture) fn wordmark(
    h: &mut Structure<'_>,
    [l, r]: [f32; 2],
    y: f32,
    name: &str,
    color: Paint,
) {
    let unit = ((r - l - 0.32) / (name.len() * 4 - 1) as f32).min(0.145);
    let width = (name.len() * 4 - 1) as f32 * unit;
    let mid = (l + r) * 0.5;
    let half = width * 0.5 + 0.155;
    h.block(
        [mid - half, mid + half],
        [y - 0.46, y + 0.46],
        [0.62, 0.95],
        color,
    );
    h.block(
        [mid - half + 0.05, mid + half - 0.05],
        [y - 0.40, y + 0.40],
        [0.58, 0.63],
        IRON,
    );
    for (i, ch) in name.bytes().enumerate() {
        for (j, bits) in glyph(ch).into_iter().enumerate() {
            for k in 0..3 {
                if bits & (4 >> k) == 0 {
                    continue;
                }
                let x = mid - width * 0.5 + (i * 4 + k) as f32 * unit;
                let b = y + 2.5 * unit - j as f32 * unit;
                face(h, [x, x + unit * 0.91], [b - unit, b], 0.568, CREAM);
            }
        }
    }
    for x in [mid - half + 0.085, mid + half - 0.085] {
        h.block(
            [x - 0.032, x + 0.032],
            [y - 0.025, y + 0.025],
            [0.55, 0.585],
            GOLD,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn glass_roof_mechanical_and_letter_relief_fit_the_actual_lot() {
        let grid = GridGeometry {
            width: 16,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snowy in [false, true] {
            let mut surface = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            glazing(
                &mut h,
                [1., 4.],
                [0.8, 2.8],
                0.96,
                [0.05, 0.31, 0.37],
                SLATE,
                0,
            );
            glazing(
                &mut h,
                [5., 8.],
                [2.36, 2.95],
                0.96,
                [0.05, 0.31, 0.37],
                SLATE,
                0,
            );
            air_handler(&mut h, 0.72, 4.15, SLATE, snowy);
            wordmark(&mut h, [0.73, 5.08], 3.45, "MOBILITY", SLATE);
            assert!(surface.positions.len() > 900);
            assert!(surface.positions.iter().all(|[x, y, z]| *x >= 0.
                && *x <= 16.
                && *y >= 0.
                && *z >= -8.
                && *z <= 0.));
            assert!(surface.normals.iter().flatten().all(|p| p.is_finite()));
            assert!(
                surface
                    .uvs
                    .iter()
                    .any(|uv| uv[1] > crate::city_lights::UV_BASE)
            );
            assert!(surface.colors.iter().any(|p| p[0] > 0.8 && p[1] > 0.65));
        }
    }
}
