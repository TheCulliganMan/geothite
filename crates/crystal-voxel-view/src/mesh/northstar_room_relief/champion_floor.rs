//! The native Champion compass as precision floor inlay. Its actual map
//! source is 26x24 core squares and the medallion is centered at (208,179)
//! authored pixels. Preserve the original gold perimeter, other floor art,
//! movement, threshold, camera and characters.
use super::*;
use bevy::prelude::Vec2;
const MAP: &str = "MnLeagueChampion";
const BANK: &str = "mn_echo_champion";
#[derive(Clone, Copy)]
struct Part {
    p: [Vec2; 4],
    pigment: Paint,
    layer: u8,
}
fn rect(a: f32, b: f32, c: f32, d: f32, pigment: Paint, layer: u8) -> Part {
    Part {
        p: [
            Vec2::new(a, c),
            Vec2::new(a, d),
            Vec2::new(b, d),
            Vec2::new(b, c),
        ],
        pigment,
        layer,
    }
}
fn from_rgb(c: [f32; 3]) -> Paint {
    c.map(|v| ((v / 255. + 0.055) / 1.055).powf(2.4))
}
fn design() -> Vec<Part> {
    let mut out = Vec::new();
    let floor = from_rgb([49., 99., 123.]);
    let mortar = from_rgb([38., 67., 97.]);
    let lip = from_rgb([83., 138., 149.]);
    let copper = from_rgb([137., 90., 49.]);
    let gold = from_rgb([230., 176., 91.]);
    let ivory = from_rgb([239., 231., 198.]);
    let slate = from_rgb([49., 58., 90.]);
    out.push(rect(160., 256., 112., 240., floor, 0));
    // Same north-south run of sixteen-pixel ashlar courses as the original.
    for row in 6..=15 {
        let z = 10. + 16. * row as f32;
        out.push(rect(160., 256., z - 0.38, z + 0.27, mortar, 1));
        out.push(rect(160., 256., z + 0.27, z + 0.50, lip, 1));
        for i in 2..7 {
            let x = 48. * i as f32 + if row % 2 == 0 { 0. } else { 24. };
            if !(160.2..255.8).contains(&x) {
                continue;
            }
            out.push(rect(x - 0.34, x + 0.34, z - 16., z, mortar, 1));
        }
    }
    let c = Vec2::new(208., 179.);
    let ring = |out: &mut Vec<Part>, center: Vec2, r: f32, w: f32, n: usize, pigment, layer| {
        for i in 0..n {
            let v = |j: usize, rad: f32| {
                let angle = std::f32::consts::TAU * j as f32 / n as f32;
                center + Vec2::new(angle.sin(), angle.cos()) * rad
            };
            out.push(Part {
                p: [v(i, r), v(i + 1, r), v(i + 1, r - w), v(i, r - w)],
                pigment,
                layer,
            });
        }
    };
    // Recessed dark ring, bronze exterior and fine gold inner line.
    ring(&mut out, c, 30., 4., 64, slate, 2);
    ring(&mut out, c, 29.65, 1.5, 64, copper, 3);
    ring(&mut out, c, 27.8, 0.7, 64, gold, 3);
    for i in [1, 3, 5, 7] {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let v = Vec2::new(a.sin(), a.cos());
        let w = Vec2::new(-v.y, v.x) * 0.55;
        out.push(Part {
            p: [
                c + v * 29. - w,
                c + v * 33. - w,
                c + v * 33. + w,
                c + v * 29. + w,
            ],
            pigment: if i % 4 == 1 { gold } else { lip },
            layer: 3,
        });
    }
    // Four long cardinal rays and short diagonals, each from two cut
    // triangles with contrasting metal/ivory. Four-sided piece, no tiny
    // pixel boxes; all in the flush original floor plane.
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let ray = Vec2::new(angle.sin(), angle.cos());
        let across = Vec2::new(-ray.y, ray.x);
        let len = if i % 2 == 0 { 25.5 } else { 13.5 };
        let half = if i % 2 == 0 { 3.55 } else { 2.15 };
        let tip = c + ray * len;
        let left = c + ray * 4. + across * half;
        let right = c + ray * 4. - across * half;
        out.push(Part {
            p: [c, left, tip, c + ray * 0.03],
            pigment: gold,
            layer: 3,
        });
        out.push(Part {
            p: [c, tip, right, c + ray * 0.03],
            pigment: ivory,
            layer: 3,
        });
    }
    ring(&mut out, c, 4.4, 4.4, 8, slate, 4);
    for (z, col) in [(136.5, gold), (220., ivory)] {
        // Original north/south diamond heraldry, not more disks.
        let dc = Vec2::new(208., z);
        let pt = |i: usize, r: f32| {
            let a = (i as f32) * std::f32::consts::FRAC_PI_2;
            dc + Vec2::new(a.sin(), a.cos()) * r
        };
        for i in 0..4 {
            out.push(Part {
                p: [pt(i, 17.), pt(i + 1, 17.), pt(i + 1, 14.9), pt(i, 14.9)],
                pigment: slate,
                layer: 2,
            });
            out.push(Part {
                p: [pt(i, 16.7), pt(i + 1, 16.7), pt(i + 1, 15.1), pt(i, 15.1)],
                pigment: col,
                layer: 3,
            });
        }
    }
    out
}
// Clip every source polygon against the exact rendered native 8px cell.
// Shared seams use the same material and source coordinates at every crop.
fn clip(p: &[Vec2], axis: usize, k: f32, greater: bool) -> Vec<Vec2> {
    if p.is_empty() {
        return vec![];
    }
    let mut out = Vec::with_capacity(8);
    let inside = |v: Vec2| if greater { v[axis] >= k } else { v[axis] <= k };
    let mut prev = *p.last().unwrap();
    for &q in p {
        if inside(prev) != inside(q) {
            let (a, b) = if (prev.x, prev.y) < (q.x, q.y) {
                (prev, q)
            } else {
                (q, prev)
            };
            let t = ((f64::from(k) - f64::from(a[axis]))
                / (f64::from(b[axis]) - f64::from(a[axis])))
            .clamp(0., 1.);
            let between = |u: f32, v: f32| {
                ((f64::from(u) + (f64::from(v) - f64::from(u)) * t) as f32)
                    .clamp(u.min(v), u.max(v))
            };
            let mut v = Vec2::new(between(a.x, b.x), between(a.y, b.y));
            v[axis] = k;
            out.push(v);
        }
        if inside(q) {
            out.push(q);
        }
        prev = q;
    }
    out
}
fn native_floor(source: &crystal_render_api::VisualTileSource, sx: i32, sz: i32) -> bool {
    source.tileset_id.as_ref() == BANK
        && source.metatile_id == 0x10
        && (20..32).contains(&sx)
        && (14..30).contains(&sz)
        && u8::try_from(sx % 4).ok() == Some(source.subtile_column)
        && u8::try_from(sz % 4).ok() == Some(source.subtile_row)
}
pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    if frame.map_id.as_ref() != MAP
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|v| v.x == 26 && v.y == 24)
    {
        return;
    }
    let parts = design();
    for t in &frame.tiles {
        let [col, row] = [t.column as usize, t.row as usize];
        if col >= g.width || row >= g.height || t.priority {
            continue;
        }
        let [sx, sz] = [
            frame.grid_origin.x + col as i32,
            frame.grid_origin.y + row as i32,
        ];
        if !native_floor(&t.source, sx, sz) {
            continue;
        }
        let i = row * g.width + col;
        if !matches!(
            mesh.authored_cells.get(i).copied().flatten(),
            None | Some(
                "special-room:surface-ceramic"
                    | "special-room:surface-timber"
                    | "special-room:surface-stone"
                    | "special-room:surface-live-inlay"
            )
        ) || mesh
            .footing_heights
            .get(i)
            .is_some_and(|h| h.abs() > 0.05 * g.tile_height)
            || frame
                .boundary_warps
                .iter()
                .any(|w| w.x == sx / 2 && w.y == sz / 2)
        {
            continue;
        }
        let (w, e, n, s) = g.bounds(col, row);
        let start = Vec2::new(sx as f32 * 8., sz as f32 * 8.);
        for part in &parts {
            let mut poly = part.p.to_vec();
            for (axis, v, greater) in [
                (0, start.x, true),
                (0, start.x + 8., false),
                (1, start.y, true),
                (1, start.y + 8., false),
            ] {
                poly = clip(&poly, axis, v, greater);
            }
            if poly.len() < 3 {
                continue;
            }
            let world = |p: Vec2| {
                [
                    w + (e - w) * (p.x - start.x) / 8.,
                    (0.12 + part.layer as f32 * 0.018) * g.tile_height / 8.,
                    n + (s - n) * (p.y - start.y) / 8.,
                ]
            };
            for j in 1..poly.len() - 1 {
                let mut tri = [poly[0], poly[j], poly[j + 1]];
                let area = (tri[1] - tri[0]).perp_dot(tri[2] - tri[0]);
                if area.abs() < 0.00001 {
                    continue;
                }
                if area > 0. {
                    tri.swap(1, 2);
                }
                let [a, b, c] = tri.map(world);
                // Native mesh helper accepts a triangle as the fourth repeated
                // point; use actual single triangle indices to avoid a zero face.
                let start = mesh.solid.positions.len() as u32;
                mesh.solid.positions.extend([a, b, c]);
                mesh.solid.normals.extend([[0., 1., 0.]; 3]);
                mesh.solid.uvs.extend([[0., 0.]; 3]);
                mesh.solid
                    .colors
                    .extend([[part.pigment[0], part.pigment[1], part.pigment[2], 1.]; 3]);
                mesh.solid.indices.extend([start, start + 1, start + 2]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;
    #[test]
    fn compass_is_exact_source_flush_and_never_covers_a_gate_or_changed_floor() {
        let p = plans().iter().find(|p| p.map == MAP).unwrap();
        let g = GridGeometry {
            width: 12,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let tiles = (0..16)
            .flat_map(|r| {
                (0..12).map(move |c| {
                    let [sx, sz] = [c + 20, r + 14];
                    assert_eq!(p.cell(sx / 2, sz / 2), Some((0x10, b'.')));
                    VisualTile {
                        column: c as u32,
                        row: r as u32,
                        source: VisualTileSource {
                            tileset_id: BANK.into(),
                            metatile_id: 0x10,
                            subtile_column: (sx % 4) as u8,
                            subtile_row: (sz % 4) as u8,
                            tile_index: 0,
                        },
                        texture: Default::default(),
                        animation_frames: None,
                        priority: false,
                    }
                })
            })
            .collect::<Vec<_>>();
        let frame = VisualWorldFrame {
            map_id: MAP.into(),
            source_map_size_core_tiles: Some(UVec2::new(26, 24)),
            grid_origin: IVec2::new(20, 14),
            grid_size: UVec2::new(12, 16),
            tiles,
            ..Default::default()
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 192],
            footing_heights: vec![0.; 192],
            ..Default::default()
        };
        append(&mut mesh, &frame, &g);
        assert!(mesh.solid.indices.len() > 3000);
        assert!(mesh.solid.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 96.
            && p[1] >= 0.12
            && p[1] <= 0.20
            && p[2] >= 0.
            && p[2] <= 128.));
        assert!(mesh.solid.normals.iter().all(|p| *p == [0., 1., 0.]));
        assert!(
            mesh.authored_cells.iter().all(Option::is_none)
                && mesh.footing_heights.iter().all(|&h| h == 0.)
        );
        let area = mesh
            .solid
            .indices
            .chunks_exact(3)
            .filter_map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.solid.positions[i as usize]);
                (a[1] == 0.12 && b[1] == 0.12 && c[1] == 0.12).then_some(
                    ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs() * 0.5,
                )
            })
            .sum::<f32>();
        assert!((area - 96. * 128.).abs() < 0.01);
        let mut frame = frame;
        frame.tiles[0].source.metatile_id = 0x0a;
        let mut changed = TerrainMeshData {
            authored_cells: vec![None; 192],
            footing_heights: vec![0.; 192],
            ..Default::default()
        };
        append(&mut changed, &frame, &g);
        assert!(
            changed
                .solid
                .positions
                .iter()
                .all(|p| p[0] >= 8. || p[2] >= 8.)
        );
    }
}
