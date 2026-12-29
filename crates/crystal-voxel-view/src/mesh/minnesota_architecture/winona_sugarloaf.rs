//! Complete native SugarLoaf right rock course. The adjoining four tree
//! blocks are authenticated but not claimed; their independent native grove
//! mesh, weather and tree identity remain untouched.
use super::*;
use crystal_core::northstar::winona_lots as source;
use crate::mesh::strata::winona::Bluff;

const MAP: &str = "MnWinona";
const PINES: [[u16; 4]; 4] = [
    [30, 31, 30, 31],
    [46, 47, 46, 47],
    [46, 47, 46, 47],
    [62, 63, 62, 63],
];
fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == source::SUGARLOAF_ORIGIN
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l < 4 || l + 4 > g.width || t + 16 > g.height {
        return None;
    }
    (0..16)
        .all(|y| {
            (0..8).all(|x| {
                let tile = cells[(t + y) * g.width + l - 4 + x];
                let s = &tile.source;
                let o = frame.scenery_grid_origin_at(tile.column, tile.row);
                if frame.scenery_map_at(tile.column, tile.row) != MAP
                    || [o.x + tile.column as i32, o.y + tile.row as i32]
                        != [x as i32, 20 + y as i32]
                    || s.subtile_column as usize != x % 4
                    || s.subtile_row as usize != y % 4
                {
                    return false;
                }
                if x < 4 {
                    matches!(s.tileset_id.as_ref(), "johto_glacier_rail" | "johto")
                        && s.metatile_id == 5
                        && s.tile_index == PINES[y % 4][x]
                } else {
                    s.tileset_id.as_ref() == source::BANK
                        && source::sugarloaf(x - 4, y) == Some((s.metatile_id, s.tile_index))
                }
            })
        })
        .then_some([l, t])
        .filter(|_| Bluff::SugarLoaf.ready())
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..16).any(|y| (0..4).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 16 {
        reserved[y * g.width + l..y * g.width + l + 4].fill(true);
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some([l, t]) = plot(frame, cells, g) else {
        return;
    };
    if (0..16).any(|y| {
        (0..4).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [6., 28.]) >= 0.5;
    let (west, _, _, _) = g.bounds(l, t);
    let (_, _, _, south) = g.bounds(l + 3, t + 15);
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    // Mossy, quiet blocked base at the actual original datum, never a new
    // walkable ledge. The authored geology does not alter footing data.
    h.block(
        [0., 4.],
        [0., 0.10],
        [0., 16.],
        if snow { [0.88, 0.93, 0.97] } else { [0.26, 0.31, 0.17] },
    );
    Bluff::SugarLoaf.append(h.surface, g, Vec3::new(west, 0., south), snow);
    for y in t..t + 16 {
        claimed[y * g.width + l..y * g.width + l + 4].fill(true);
    }
    super::super::mark_authored_rect(mesh, g, [l, t, 4, 16], "northstar/winona-sugarloaf");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_real_rock_source_preserves_neighboring_native_conifers() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..16 {
            for x in 0..8 {
                let (b, v) = if x < 4 {
                    (5, PINES[y % 4][x])
                } else {
                    source::sugarloaf(x - 4, y).unwrap()
                };
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = if x < 4 { "johto" } else { source::BANK }.into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(8, 16, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(0, 20);
        let g = GridGeometry {
            width: 8,
            height: 16,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut r = vec![false; 128];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert_eq!(r.iter().filter(|v| **v).count(), 64);
        assert!((0..16).all(|y| (0..4).all(|x| !r[y * 8 + x])));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 128],
            footing_heights: vec![0.; 128],
            ..Default::default()
        };
        let feet = m.footing_heights.clone();
        let mut c = vec![false; 128];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert_eq!(r, c);
        assert_eq!(m.footing_heights, feet);
        assert!(m.solid.positions.iter().all(|p| p[0] >= 4.
            && p[0] <= 8.
            && p[1] >= 0.
            && p[1] < 5.8
            && p[2] >= 0.
            && p[2] <= 16.));
        f.tiles[4].source.tile_index ^= 1;
        let mut r = vec![false; 128];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut r);
        assert!(!r.contains(&true));
    }
}
