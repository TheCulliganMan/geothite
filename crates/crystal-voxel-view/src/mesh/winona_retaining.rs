//! Complete source-authenticated southern terraces. No overlap with
//! SugarLoaf, the canal's east rock, or any native adjacent conifers.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::winona_retaining_sites as source;
#[path = "winona_retaining_art.rs"]
mod art;
const LABEL: &str = "northstar/winona-southern-limestone";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Plot {
    l: usize,
    t: usize,
    h: usize,
    local: [i32; 2],
}
fn locate(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    local: [i32; 2],
    h: usize,
) -> Option<Plot> {
    let tile = cells.iter().find(|t| {
        frame.scenery_map_at(t.column, t.row) == "MnWinona"
            && (frame.scenery_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32))
            .to_array()
                == local
    })?;
    let (l, t) = (tile.column as usize, tile.row as usize);
    if l + 4 > g.width || t + h > g.height {
        return None;
    }
    for y in 0..h {
        for x in 0..4 {
            let a = cells[(t + y) * g.width + l + x];
            let s = &a.source;
            let p = frame.scenery_grid_origin_at(a.column, a.row)
                + IVec2::new(a.column as i32, a.row as i32);
            if p.to_array() != [local[0] + x as i32, local[1] + y as i32]
                || !source::capture(
                    frame.scenery_map_at(a.column, a.row),
                    &s.tileset_id,
                    p.x,
                    p.y,
                    s.metatile_id,
                    s.subtile_column as usize,
                    s.subtile_row as usize,
                    s.tile_index,
                )
            {
                return None;
            }
        }
    }
    Some(Plot { l, t, h, local })
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Plot> {
    let mut plots = vec![];
    for (p, h) in source::PLOTS {
        let Some(q) = locate(frame, cells, g, p, h) else {
            continue;
        };
        if (0..h).any(|y| (0..4).any(|x| reserved[(q.t + y) * g.width + q.l + x])) {
            continue;
        }
        for y in q.t..q.t + h {
            reserved[y * g.width + q.l..y * g.width + q.l + 4].fill(true);
        }
        plots.push(q);
    }
    plots
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    for &Plot { l, t, h, local } in plots {
        if (0..h).any(|y| {
            (0..4).any(|x| {
                let i = (t + y) * g.width + l + x;
                claimed[i] || mesh.authored_cells[i].is_some()
            })
        }) {
            continue;
        }
        let (west, _, north, _) = g.bounds(l, t);
        let (_, east, _, south) = g.bounds(l + 3, t + h - 1);
        let u = g.tile_width;
        let v = g.tile_height;
        let base = mesh.footing_heights[t * g.width + l];
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnWinona",
            [local[0] as f32 + 2., local[1] as f32 + h as f32 / 2.],
        ) >= 0.5;
        // Keep the entire blocked source footprint as coherent underlying rock
        // and never expose an apparently open path through the older silhouette.
        append_solid_quad(
            &mut mesh.solid,
            [
                [west, base, north],
                [west, base, south],
                [east, base, south],
                [east, base, north],
            ],
            [0., 1., 0.],
            if snow {
                [0.77, 0.85, 0.89, 1.]
            } else {
                [0.36, 0.28, 0.18, 1.]
            },
        );
        for (q, k) in art::walls(h as f32, snow) {
            let p = q.map(|[x, y, z]| Vec3::new(west + x * u, base + y * v, north + z * v));
            let [a, b, c, _] = p;
            append_solid_quad(
                &mut mesh.solid,
                p.map(|v| v.to_array()),
                (b - a).cross(c - a).normalize().to_array(),
                [k[0], k[1], k[2], 1.],
            );
        }
        for y in t..t + h {
            claimed[y * g.width + l..y * g.width + l + 4].fill(true);
        }
        mark_authored_rect(mesh, g, [l, t, 4, h], LABEL);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_terrace_claims_16_cells_and_never_absorbs_adjacent_pine() {
        use crate::mesh::tests as fixture;
        let mut tiles = vec![];
        for y in 40..44 {
            for x in 4..8 {
                let (b, g) = source::source(x, y).unwrap();
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, g);
                s.tileset_id = source::BANK.into();
                tiles.push(s);
            }
        }
        let mut f = fixture::frame(4, 4, tiles);
        f.map_id = "MnWinona".into();
        f.grid_origin = IVec2::new(4, 40);
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut r = vec![false; 16];
        let plots = reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert_eq!(plots.len(), 1);
        assert!(r.iter().all(|v| *v));
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            footing_heights: vec![0.; 16],
            ..Default::default()
        };
        let before = mesh.footing_heights.clone();
        let mut claimed = vec![false; 16];
        append(&mut mesh, &f, &g, &plots, &mut claimed);
        assert_eq!(claimed, r);
        assert_eq!(mesh.footing_heights, before);
        f.tiles[0].source.metatile_id = 5;
        let mut r = vec![false; 16];
        assert!(reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r).is_empty());
        assert!(!r.contains(&true));
    }
}
