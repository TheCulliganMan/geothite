//! The two narrow firs and lower gravel put-in on the original Winona
//! riverbank. The authored 8px-wide crowns are only the third column of
//! two mixed WALL blocks; do not absorb the donor tree or the stone rim.
use super::*;
use crate::foliage::{GroveFamily, Tree};
use bevy::prelude::IVec2;

const MAP: &str = "MnWinona";
const BANK: &str = "johto_glacier_rail";
const FIR: &str = "northstar/winona-narrow-fir";
const GRAVEL: &str = "northstar/winona-gravel-put-in";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Fir,
    Gravel,
}

fn site(map: &str, p: [i32; 2], s: &VisualTileSource) -> Option<Kind> {
    if map != MAP
        || s.tileset_id.as_ref() != BANK
        || [s.subtile_column, s.subtile_row] != p.map(|v| v.rem_euclid(4) as u8)
    {
        return None;
    }
    match p {
        [50, y @ 8..=15]
            if s.metatile_id == if y < 12 { 0x82 } else { 0x83 }
                && s.tile_index == [0xc4, 0xc5, 0xc5, 0xc6][(y % 4) as usize] =>
        {
            Some(Kind::Fir)
        }
        [51, y @ 16..=23]
            if s.metatile_id == if y < 20 { 0x84 } else { 0x85 }
                && s.tile_index == if y <= 20 { 0xc8 } else { 0xc7 } =>
        {
            Some(Kind::Gravel)
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Plot {
    ids: [usize; 4],
    local: [i32; 2],
    kind: Kind,
}
fn local(frame: &VisualWorldFrame, tile: &VisualTile) -> [i32; 2] {
    (frame.source_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32))
    .to_array()
}
fn authentic(frame: &VisualWorldFrame, t: &VisualTile, p: [i32; 2], kind: Kind) -> bool {
    !t.priority
        && t.animation_frames.is_none()
        && frame.scenery_map_at(t.column, t.row) == MAP
        && frame.scenery_grid_origin_at(t.column, t.row)
            == frame.source_grid_origin_at(t.column, t.row)
        && local(frame, t) == p
        && site(frame.source_map_at(t.column, t.row), p, &t.source) == Some(kind)
}

// Complete four-phase strips only; partial chunk boundaries retain their
// source fallback rather than erasing a crown with no visible root.
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Plot> {
    if frame.map_id.as_ref() != MAP
        && !frame
            .source_regions
            .iter()
            .any(|r| r.map_id.as_ref() == MAP)
    {
        return vec![];
    }
    let mut plots = vec![];
    for (i, t) in cells.iter().enumerate() {
        let p = local(frame, t);
        if p[1].rem_euclid(4) != 0 || i / g.width + 3 >= g.height {
            continue;
        }
        let Some(kind) = site(frame.source_map_at(t.column, t.row), p, &t.source) else {
            continue;
        };
        let ids = std::array::from_fn(|j| i + j * g.width);
        if ids.iter().enumerate().any(|(j, &k)| {
            reserved[k] || !authentic(frame, cells[k], [p[0], p[1] + j as i32], kind)
        }) {
            continue;
        }
        for k in ids {
            reserved[k] = true;
        }
        plots.push(Plot {
            ids,
            local: p,
            kind,
        });
    }
    plots
}

fn family(snow: bool) -> GroveFamily {
    let tree = Tree::ScreenSpruce;
    GroveFamily::Minnesota {
        tree: if snow { tree.winter_form() } else { tree },
        kanto: false,
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    for &Plot {
        ids,
        local: p,
        kind,
    } in plots
    {
        if ids
            .into_iter()
            .any(|k| claimed[k] || mesh.authored_cells[k].is_some())
        {
            continue;
        }
        for (j, k) in ids.into_iter().enumerate() {
            let y = mesh.footing_heights[k];
            let (w, e, n, s) = g.bounds(k % g.width, k / g.width);
            let [a, b] = [p[0] as f32, p[1] as f32 + j as f32];
            let phase = [[a, b], [a, b + 1.], [a + 1., b + 1.], [a + 1., b]];
            let ink = phase.map(|q| match kind {
                Kind::Fir => new_bark::regional_lawn_vertex(MAP, frame.snow_ground, q),
                Kind::Gravel => {
                    let c = new_bark::regional_path_vertex(MAP, frame.snow_ground, q, g);
                    // The warm gravel and rotated stone share a pale mineral
                    // floor rather than the adjacent saturated lawn. Snow
                    // remains the same outdoor path coverage as its neighbor.
                    let snow = crate::minnesota::frame_snow_cover(frame, MAP, q);
                    let amount = (1. - snow) * 0.55;
                    let gray = c[0] * 0.25 + c[1] * 0.55 + c[2] * 0.20;
                    [
                        c[0] + (gray - c[0]) * amount,
                        c[1] + (gray - c[1]) * amount,
                        c[2] + (gray - c[2]) * amount,
                        1.,
                    ]
                }
            });
            let uv = phase.map(|[x, z]| {
                [
                    66000. + x,
                    if kind == Kind::Fir {
                        -90000. + z
                    } else {
                        -60000. + z
                    },
                ]
            });
            append_quad_colors(
                &mut mesh.solid,
                [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
                [0., 1., 0.],
                uv,
                ink,
            );
            claimed[k] = true;
            mesh.authored_cells[k] = Some(if kind == Kind::Fir { FIR } else { GRAVEL });
        }
        if kind == Kind::Fir {
            // The source contains a single 8px-wide fir, not a complete
            // 16px stock tree. Fit the existing needle-and-trunk model into
            // the last foliage cell; its four-pixel-phase height remains
            // narrow and tall. The stone side of the block never moves.
            let k = ids[3];
            let (w, e, n, s) = g.bounds(k % g.width, k / g.width);
            let snow = crate::minnesota::frame_snow_cover(
                frame,
                MAP,
                [p[0] as f32 + 0.5, p[1] as f32 + 3.5],
            ) >= 0.5;
            let base = mesh.footing_heights[k];
            crate::foliage::append_family_canopy(
                mesh,
                [
                    w + (e - w) * 0.18,
                    e - (e - w) * 0.18,
                    n + (s - n) * 0.18,
                    s - (s - n) * 0.18,
                ],
                base,
                g.tile_height * 0.85,
                [p[0], p[1] + 3],
                [false; 4],
                family(snow),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_winona_narrow_fir_gravel_claims_keep_donor_and_stone() {
        use crate::mesh::tests::{frame, source_with_tile};
        let recipes = [
            [
                30, 31, 196, 92, 46, 47, 197, 199, 46, 47, 197, 199, 62, 63, 198, 199,
            ],
            [
                30, 31, 196, 199, 46, 47, 197, 199, 46, 47, 197, 199, 62, 63, 198, 199,
            ],
            [5, 5, 5, 200, 5, 5, 5, 200, 5, 5, 5, 200, 5, 5, 5, 200],
            [5, 5, 5, 200, 5, 5, 5, 199, 5, 5, 5, 199, 5, 5, 5, 199],
        ];
        let mut src = Vec::new();
        for y in 0..16 {
            for x in 0..4 {
                let b = y / 4;
                let mut s = source_with_tile(
                    0x82 + b as u16,
                    x as u8,
                    (y % 4) as u8,
                    recipes[b][y % 4 * 4 + x],
                );
                s.tileset_id = BANK.into();
                src.push(s);
            }
        }
        let mut f = frame(4, 16, src);
        f.map_id = MAP.into();
        f.grid_origin = IVec2::new(48, 8);
        let g = GridGeometry {
            width: 4,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let draw = |f: &VisualWorldFrame| {
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 64],
                authored_cells: vec![None; 64],
                ..Default::default()
            };
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let mut reserved = vec![false; 64];
            let plots = reserve(f, &cells, &g, &mut reserved);
            let mut claimed = vec![false; 64];
            append(&mut mesh, f, &g, &plots, &mut claimed);
            assert_eq!(claimed, reserved);
            (mesh, claimed)
        };
        f.snow_ground = Some(false);
        let (a, claims) = draw(&f);
        f.snow_ground = Some(true);
        let (b, winter) = draw(&f);
        assert_eq!(claims, winter);
        assert_eq!(a.authored_cells, b.authored_cells);
        assert_eq!(
            a.authored_cells.iter().filter(|&&c| c == Some(FIR)).count(),
            8
        );
        assert_eq!(
            a.authored_cells
                .iter()
                .filter(|&&c| c == Some(GRAVEL))
                .count(),
            8
        );
        for y in 0..16 {
            for x in 0..4 {
                assert_eq!(claims[y * 4 + x], if y < 8 { x == 2 } else { x == 3 });
            }
        }
        assert_eq!(a.footing_heights, b.footing_heights);
        assert_eq!(a.footing_heights, vec![0.; 64]);
        assert_eq!(a.solid.cutaway_ranges.len(), 2);
        assert_eq!(b.solid.cutaway_ranges.len(), 2);
        assert_ne!(a.solid.colors, b.solid.colors);
        for m in [&a, &b] {
            for range in &m.solid.cutaway_ranges {
                let points = &m.solid.positions[range.clone()];
                assert!(points.iter().all(|q| q[0] >= 16. && q[0] <= 24.));
                assert!(points.iter().any(|q| q[1] > 16.));
            }
        }
        assert_eq!(
            family(false),
            GroveFamily::Minnesota {
                tree: Tree::ScreenSpruce,
                kanto: false
            }
        );
        assert_eq!(
            family(true),
            GroveFamily::Minnesota {
                tree: Tree::ScreenSpruce.winter_form(),
                kanto: false
            }
        );
        f.tiles[2].source.tile_index = 0x1e; // incomplete crown stays source.
        let (_, partial) = draw(&f);
        assert_eq!(partial.iter().filter(|&&v| v).count(), 12);
        f.map_id = "MnRochester".into();
        let (_, foreign) = draw(&f);
        assert!(!foreign.contains(&true));
    }
}
