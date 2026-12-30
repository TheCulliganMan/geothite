//! Three stone courses around Winona. The canal and two western benches
//! own whole blocked metatiles. Narrower beds keep their drawn edges.
use super::*;
use bevy::prelude::IVec2;
use crystal_core::northstar::winona_retaining_sites as source;
use crate::mesh::strata::winona::Bluff;

mod rivercut;
pub(super) use rivercut::append_courses;

const LABEL: &str = "northstar/winona-southern-limestone";
const CANAL: [i32; 2] = [52, 24];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Plot {
    l: usize,
    t: usize,
    h: usize,
    local: [i32; 2],
}
impl Plot {
    fn bluff(self) -> Bluff {
        match self.local {
            CANAL => Bluff::Canal,
            _ if self.h == 4 => Bluff::Rim,
            _ => Bluff::Shelf,
        }
    }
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
            let owner = frame.scenery_map_at(a.column, a.row);
            let c = usize::from(s.subtile_column);
            let r = usize::from(s.subtile_row);
            let native = if local == CANAL {
                crystal_render_api::winter_scenery::winona_canal_rock(
                    owner, &s.tileset_id, p.x, p.y, s.metatile_id, r, c, s.tile_index,
                )
            } else {
                source::capture(owner, &s.tileset_id, p.x, p.y, s.metatile_id, c, r, s.tile_index)
            };
            if !native || p.to_array() != [local[0] + x as i32, local[1] + y as i32] {
                return None;
            }
        }
    }
    Some(Plot { l, t, h, local }).filter(|plot| plot.bluff().ready())
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Plot> {
    let mut plots = vec![];
    for (p, h) in source::PLOTS.into_iter().chain([(CANAL, 12)]) {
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
    for &plot in plots {
        let Plot { l, t, h, local } = plot;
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
        if local == CANAL {
            // This deck replaces all three raised rock drawings, including
            // their original sides. Follow the whole perimeter down past
            // the waterline, retaining the height of the flood gauge.
            let bed = crate::profile::WATER_HEIGHT * g.tile_height / SOURCE_TILE_HEIGHT
                - 0.13 * g.tile_height;
            for (a, b, normal, count) in [
                ([west, north], [east, north], -Vec3::Z, 4),
                ([east, north], [east, south], Vec3::X, h),
                ([east, south], [west, south], Vec3::Z, 4),
                ([west, south], [west, north], -Vec3::X, h),
            ] {
                let at = |i: usize, y| {
                    let s = i as f32 / count as f32;
                    [a[0] + s * (b[0] - a[0]), y, a[1] + s * (b[1] - a[1])]
                };
                for i in 0..count {
                    super::new_bark::ledge_finish::append_shore(
                        &mut mesh.solid,
                        [at(i, bed), at(i, base), at(i + 1, base), at(i + 1, bed)],
                        normal.to_array(),
                        g,
                        frame.grid_origin.to_array(),
                        [[0.53, 0.34, 0.20], [0.18, 0.093, 0.054]],
                    );
                }
            }
        }
        plot.bluff().append(&mut mesh.solid, g, Vec3::new(west, base, south), snow);
        for y in t..t + h {
            claimed[y * g.width + l..y * g.width + l + 4].fill(true);
        }
        let label = if local == CANAL { "northstar/winona-canal" } else { LABEL };
        mark_authored_rect(mesh, g, [l, t, 4, h], label);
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
