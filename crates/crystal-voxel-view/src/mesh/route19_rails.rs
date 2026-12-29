//! The six original Route19 north mixed WALL/FLOOR horizontal rail blocks.
//! Native LCD art has dark upright wooden posts, two pale rail courses and
//! clear openings; it is not a uniformly cream-painted tall picket enclosure.
use super::*;
use bevy::prelude::IVec2;
const MAP: &str = "MnR19C00R00";

fn native_site(at: [i32; 2], block: u16) -> bool {
    match block {
        0x41 => matches!((at[0], at[1]), (20 | 21, 10)),
        0x49 => matches!((at[0], at[1]), (20..=23, 12)),
        _ => false,
    }
}

fn phase(block: u16, row: u8) -> Option<u16> {
    match (block, row) {
        (0x41, 0) | (0x49, 2) => Some(0x5a),
        (0x41, 1) | (0x49, 3) => Some(0x59),
        (0x41, 2 | 3) | (0x49, 0 | 1) => Some(0x06),
        _ => None,
    }
}

pub(super) fn site(
    f: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    r: [usize; 4],
) -> Option<[i32; 2]> {
    let [x, y, w, h] = r;
    if w != 1 || h != 2 || x >= g.width || y >= g.height || cells.len() != g.width * g.height {
        return None;
    }
    let t = cells[y * g.width + x];
    let s = &t.source;
    let row = match s.metatile_id {
        0x41 => 0,
        0x49 => 2,
        _ => return None,
    };
    if s.subtile_row != row || s.subtile_column >= 4 || s.tileset_id.as_ref() != "johto" {
        return None;
    }
    let p = (f.source_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32))
        .to_array();
    let bx = x.checked_sub(s.subtile_column as usize)?;
    let bz = y.checked_sub(row as usize)?;
    if bx + 4 > g.width
        || bz + 4 > g.height
        || !native_site([p[0].div_euclid(4), p[1].div_euclid(4)], s.metatile_id)
    {
        return None;
    }
    for dy in 0..4 {
        for dx in 0..4 {
            let q = cells[(bz + dy) * g.width + bx + dx];
            let v = &q.source;
            let at = (f.source_grid_origin_at(q.column, q.row)
                + IVec2::new(q.column as i32, q.row as i32))
            .to_array();
            if f.source_map_at(q.column, q.row) != MAP
                || q.priority
                || v.tileset_id.as_ref() != "johto"
                || v.metatile_id != s.metatile_id
                || v.subtile_column != dx as u8
                || v.subtile_row != dy as u8
                || phase(v.metatile_id, dy as u8) != Some(v.tile_index)
                || at
                    != [
                        p[0] - s.subtile_column as i32 + dx as i32,
                        p[1] - row as i32 + dy as i32,
                    ]
            {
                return None;
            }
        }
    }
    Some(p)
}

pub(super) fn draw(out: &mut SurfaceMeshData, b: [f32; 4], unit: f32, snow: bool) {
    let [w, e, n, s] = b;
    let x = (w + e) * 0.5;
    let z = (n + s) * 0.5;
    // Original rail/posts remain strictly in the same blocked strip,
    // with an open lower opening and the two native horizontal courses.
    let mut block = |b, c| super::kanto_craft::block(out, b, 0.035 * unit, c, -1., unit);
    for (lo, hi, c) in [
        (0.20, 0.32, [0.23, 0.115, 0.051]),
        (0.53, 0.67, [0.66, 0.49, 0.26]),
    ] {
        block(
            [w, e, lo * unit, hi * unit, z - 0.09 * unit, z + 0.09 * unit],
            c,
        );
        if snow {
            block(
                [
                    w,
                    e,
                    hi * unit,
                    (hi + 0.033) * unit,
                    z - 0.094 * unit,
                    z + 0.094 * unit,
                ],
                [0.82, 0.89, 0.92],
            );
        }
    }
    block(
        [
            x - 0.105 * unit,
            x + 0.105 * unit,
            0.,
            0.79 * unit,
            z - 0.13 * unit,
            z + 0.13 * unit,
        ],
        [0.27, 0.132, 0.057],
    );
    block(
        [
            x - 0.116 * unit,
            x + 0.116 * unit,
            0.76 * unit,
            0.85 * unit,
            z - 0.141 * unit,
            z + 0.141 * unit,
        ],
        if snow {
            [0.85, 0.91, 0.94]
        } else {
            [0.35, 0.19, 0.085]
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_source_and_connected_origin_are_required() {
        use crate::mesh::tests::{frame, source_with_tile};
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (block, by, row) in [(0x41, 40, 0), (0x49, 48, 2)] {
            let src = (0..4)
                .flat_map(|y| {
                    (0..4).map(move |x| source_with_tile(block, x, y, phase(block, y).unwrap()))
                })
                .collect();
            let mut f = frame(4, 4, src);
            f.map_id = MAP.into();
            f.grid_origin = IVec2::new(80, by);
            let rect = [1, row, 1, 2];
            let check =
                |f: &VisualWorldFrame| site(f, &f.tiles.iter().collect::<Vec<_>>(), &g, rect);
            assert_eq!(check(&f), Some([81, by + row as i32]));
            f.tiles[15].source.tile_index ^= 1;
            assert!(check(&f).is_none());
            f.tiles[15].source.tile_index ^= 1;
            f.grid_origin.x += 4 * 4;
            assert!(check(&f).is_none());
            f.grid_origin.x -= 4 * 4;
            f.map_id = "MnR19C00R01".into();
            assert!(check(&f).is_none());
        }
    }
    #[test]
    fn exact_six_blocks_and_open_low_wooden_rails() {
        let mut count = 0;
        for y in 0..24 {
            for x in 0..32 {
                for b in [0x41, 0x49] {
                    if native_site([x, y], b) {
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 6);
        assert_eq!(
            (0..4).map(|r| phase(0x41, r).unwrap()).collect::<Vec<_>>(),
            [90, 89, 6, 6]
        );
        assert_eq!(
            (0..4).map(|r| phase(0x49, r).unwrap()).collect::<Vec<_>>(),
            [6, 6, 90, 89]
        );
        for snow in [false, true] {
            let mut m = SurfaceMeshData::default();
            draw(&mut m, [0., 8., 6., 8.], 8., snow);
            assert!(m.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] <= 6.8 + 1e-4
                && p[2] > 5.8
                && p[2] < 8.2));
            assert!(m.positions.iter().any(|p| p[1] == 0.));
            assert!(m.colors.iter().any(|c| c[0] < 0.30 && c[2] < 0.10));
            assert_eq!(m.colors.iter().any(|c| c[2] > 0.7), snow);
        }
    }
}
