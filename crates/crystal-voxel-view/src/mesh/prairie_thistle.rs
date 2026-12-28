//! Physical thistles for nine exact Route16 botanical ink prints. In 2D
//! these are true vegetation decals; in native battle zoom a printed
//! 16px thistle becomes a giant flat bitmap. Keep its original three
//! flower heads, foliage colors and native walkable ground.
use super::*;
use std::f32::consts::TAU;

fn native_plot(map: &str, x: i32, z: i32) -> Option<u16> {
    Some(match (map, x, z) {
        ("MnR16C00R00", 11, 16) | ("MnR16C00R00", 40, 39) | ("MnR16C01R00", 12, 33) => 1,
        ("MnR16C00R00", 54, 18) | ("MnR16C00R00", 59, 38) | ("MnR16C01R00", 11, 13) => 2,
        ("MnR16C01R00", 23, 8) => 0x83,
        ("MnR16C01R00", 26, 23) => 0xf0,
        ("MnR16C01R00", 28, 24) => 0xf1,
        _ => return None,
    })
}
fn native_glyph(b: u16, i: usize) -> u16 {
    match b {
        1 => 6,
        2 => 5,
        0x83 => 53,
        0xf0 => [5, 6, 6, 6, 5, 6, 6, 6, 5, 5, 6, 6, 5, 5, 6, 6][i],
        0xf1 => [6, 6, 6, 6, 6, 6, 6, 6, 5, 6, 6, 5, 5, 5, 5, 5][i],
        _ => 0xffff,
    }
}
fn native_phase(t: &VisualTile, b: u16, p: IVec2) -> bool {
    let s = &t.source;
    let col = p.x.rem_euclid(4) as usize;
    let row = p.y.rem_euclid(4) as usize;
    let glyph = native_glyph(b, row * 4 + col);
    if t.priority || [s.subtile_column, s.subtile_row] != [col as u8, row as u8] {
        return false;
    }
    // The regional projection may have already substituted exact ordinary
    // earth/lawn donors. Both retain the same level source support.
    (s.tileset_id.as_ref() == "mn_prairie_headwaters"
        && s.metatile_id == b
        && s.tile_index == glyph)
        || (s.tileset_id.as_ref() == "johto"
            && matches!(
                (b, glyph, s.metatile_id, s.tile_index),
                (1 | 0xf0 | 0xf1, 6, 1, 6) | (2 | 0xf0 | 0xf1, 5, 2, 5) | (0x83, 53, 2, 5)
            ))
}
fn shade(c: [f32; 4], factor: f32) -> [f32; 4] {
    [c[0] * factor, c[1] * factor, c[2] * factor, 1.]
}
fn triangle(out: &mut SurfaceMeshData, points: [Vec3; 3], color: [f32; 4]) {
    let normal = (points[1] - points[0])
        .cross(points[2] - points[0])
        .normalize_or_zero();
    if normal.length_squared() < 0.01 {
        return;
    }
    let i = out.positions.len() as u32;
    out.positions.extend(points.map(|q| q.to_array()));
    out.normals.extend([normal.to_array(); 3]);
    out.colors.extend([color; 3]);
    out.uvs.extend([crate::scenery_finish::ATLAS_PAINT_UV; 3]);
    out.indices.extend([i, i + 1, i + 2]);
}
fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}
fn plant(
    out: &mut SurfaceMeshData,
    root: Vec3,
    u: f32,
    angle: f32,
    height: f32,
    inks: [[f32; 4]; 4],
    snow: f32,
) {
    let top = root + Vec3::Y * height * u + radial(angle) * 0.065 * u;
    let [gold, rose, leaf, stem] = inks;
    let pale = [0.78, 0.84, 0.88, 1.];
    let blend = |c: [f32; 4], n: f32| std::array::from_fn(|i| c[i] + (pale[i] - c[i]) * snow * n);
    let stem = blend(stem, 0.38);
    let leaf = blend(leaf, 0.52);
    let rose = blend(rose, 0.78);
    let gold = blend(gold, 0.84);
    // Tiny tapered stem, not a pair of crossed pixel billboards.
    for i in 0..5 {
        let a = radial(angle + i as f32 * TAU / 5.) * u * 0.026;
        let b = radial(angle + (i + 1) as f32 * TAU / 5.) * u * 0.026;
        let p = [root + a, top + a * 0.50, top + b * 0.50, root + b];
        triangle(out, [p[0], p[1], p[2]], stem);
        triangle(out, [p[0], p[2], p[3]], shade(stem, 0.86));
    }
    // Each thistle leaf is folded, sharply serrated and pruned into the
    // original source footprint; all three plants remain low enough to walk.
    for k in 0..5 {
        let a = angle + k as f32 * 2.40;
        let d = radial(a);
        let side = Vec3::Y.cross(d);
        let base = root + Vec3::Y * u * (0.035 + 0.043 * k as f32);
        let len = (0.29 - 0.022 * k as f32) * u;
        let tip = base + d * len + Vec3::Y * u * 0.075;
        for j in 0..3 {
            let t = j as f32 / 3.;
            let s = (j + 1) as f32 / 3.;
            let p0 = base.lerp(tip, t) + Vec3::Y * u * 0.018;
            let p1 = base.lerp(tip, s) + Vec3::Y * u * 0.018;
            let edge = base.lerp(tip, (t + s) * 0.5) + d * u * 0.027;
            let width = u * (0.080 - 0.017 * j as f32);
            for sign in [-1., 1.] {
                triangle(
                    out,
                    if sign > 0. {
                        [p1, edge + side * width * sign, p0]
                    } else {
                        [p0, edge + side * width * sign, p1]
                    },
                    if sign < 0. { leaf } else { shade(leaf, 0.72) },
                );
            }
        }
    }
    // Spiny green bracts and a dense rounded rose-purple flower crown.
    // Small raised gold stamens preserve the exact source accent.
    let lower = top - Vec3::Y * u * 0.070;
    let crown = top + Vec3::Y * u * 0.065;
    for i in 0..9 {
        let a = angle + i as f32 * TAU / 9.;
        let b = a + TAU / 9.;
        let d = radial(a);
        let e = radial(b);
        let edge = top + d * u * 0.085;
        let next = top + e * u * 0.085;
        triangle(out, [lower, edge, next], shade(stem, 1.13));
        triangle(out, [edge, crown + d * u * 0.058, next], rose);
        triangle(
            out,
            [crown, crown + e * u * 0.058, crown + d * u * 0.058],
            shade(rose, 1.20),
        );
        let nib = crown + radial((a + b) * 0.5) * u * 0.039;
        triangle(
            out,
            [
                nib - d * u * 0.012,
                nib + Vec3::Y * u * 0.018,
                nib + e * u * 0.012,
            ],
            gold,
        );
    }
}

pub(super) fn append(
    surface: &Surface<'_>,
    out: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    region: Option<&VisualSourceRegion>,
    print: Print,
) -> bool {
    let owner = region.map_or(surface.frame.map_id.as_ref(), |r| r.map_id.as_ref());
    if !minnesota_places::thistle_print(&print) {
        return false;
    }
    let Some(b) = native_plot(owner, print.x, print.y) else {
        return false;
    };
    let expected = if owner == "MnR16C00R00" {
        bevy::prelude::UVec2::new(128, 96)
    } else {
        bevy::prelude::UVec2::new(64, 96)
    };
    let size = region.map_or_else(
        || surface.frame.source_map_size_core_tiles.map(|s| s * 2),
        |r| Some(r.size),
    );
    if size != Some(expected) {
        return false;
    }
    let local = IVec2::new(print.x, print.y) * 2;
    let p = local + region.map_or(IVec2::ZERO, |r| r.origin) - surface.frame.grid_origin;
    let g = surface.grid;
    if p.x < 0 || p.y < 0 || p.x + 2 > g.width as i32 || p.y + 2 > g.height as i32 {
        return true;
    }
    let index = |x: i32, z: i32| (p.y + z) as usize * g.width + (p.x + x) as usize;
    let u = g.tile_width.min(g.tile_height);
    if !(0..2).all(|z| {
        (0..2).all(|x| {
            let i = index(x, z);
            let t = cells[i];
            surface.frame.source_region_at(t.column, t.row) == region
                && native_phase(t, b, local + IVec2::new(x, z))
                && matches!(
                    surface.shapes[i],
                    CellShape::Flat | CellShape::PlaneAt { height: 0. }
                )
                && surface.heights[i].is_finite()
        })
    }) {
        return false;
    }
    let (w, _, n, _) = g.bounds(p.x as usize, p.y as usize);
    let (_, e, _, s) = g.bounds((p.x + 1) as usize, (p.y + 1) as usize);
    let inks = print
        .inks
        .map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
    let snow = crate::minnesota::frame_snow_cover(
        surface.frame,
        owner,
        [local.x as f32 + 1., local.y as f32 + 1.],
    );
    let turn = (print.x * 3 + print.y) as f32 * 0.42;
    for (x, z, height, ang) in [
        (0.56, 0.31, 0.49, 0.),
        (0.23, 0.54, 0.33, 2.1),
        (0.77, 0.67, 0.37, 4.3),
    ] {
        // Use precisely the original surface's interpolated footing at each
        // plant root, including a real grade rather than rejecting the print.
        let q = Vec2::new(w + (e - w) * x, n + (s - n) * z);
        let cx = (x * 2.).floor() as i32;
        let cz = (z * 2.).floor() as i32;
        let i = index(cx, cz);
        let (a, b, c, d) = g.bounds((p.x + cx) as usize, (p.y + cz) as usize);
        let center = Vec2::new((a + b) * 0.5, (c + d) * 0.5);
        let base = surface.heights[i]
            + surface
                .field
                .as_ref()
                .map_or(0., |field| field.height(q) - field.height(center));
        plant(
            out,
            Vec3::new(q.x, base, q.y),
            u,
            turn + ang,
            height,
            inks,
            snow,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn witnessed_lyle_thistle_is_original_volume_not_a_literal_floor_stamp() {
        let mut found = None;
        minnesota_places::draw("MnR16C00R00", &mut |p| {
            if (p.x, p.y) == (11, 16) && minnesota_places::thistle_print(&p) {
                found = Some(p);
            }
        });
        let p = found.expect("original mounted thistle print");
        assert_eq!(native_plot("MnR16C00R00", p.x, p.y), Some(1));
        assert!(native_plot("MnR16C00R00", 12, 16).is_none());
        use crate::mesh::tests::{frame, source_with_tile};
        let sources = (0..2)
            .flat_map(|z| (2..4).map(move |x| source_with_tile(1, x, z, 6)))
            .collect::<Vec<_>>();
        let mut f = frame(2, 2, sources);
        f.map_id = "MnR16C00R00".into();
        f.grid_origin = IVec2::new(22, 32);
        f.source_map_size_core_tiles = Some(bevy::prelude::UVec2::new(64, 48));
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let flat = [CellShape::Flat; 4];
        let heights = [0.; 4];
        let surface = Surface {
            frame: &f,
            grid: &g,
            field: None,
            shapes: &flat,
            heights: &heights,
        };
        let mut placed = SurfaceMeshData::default();
        assert!(
            append(&surface, &mut placed, &cells, None, p),
            "actual source print selects physical plant"
        );
        assert!(placed.positions.iter().any(|q| q[1] > 3.));
        assert!(
            placed
                .positions
                .iter()
                .all(|q| q[0] >= 0. && q[0] <= 16. && q[2] >= 0. && q[2] <= 16.)
        );
        let mut out = SurfaceMeshData::default();
        plant(
            &mut out,
            Vec3::new(8., 0., 8.),
            8.,
            0.,
            0.49,
            [[0.7, 0.4, 0.1, 1.]; 4],
            0.,
        );
        assert!(out.positions.iter().any(|p| p[1] > 3.));
        assert!(out.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 16.
            && p[1] >= 0.
            && p[1] < 5.
            && p[2] >= 0.
            && p[2] <= 16.));
        assert!(out.normals.iter().any(|n| n[1].abs() < 0.8));
    }
}
