//! The actual Rochester medical clinic is a special native block recipe, not
//! a stock Johto pavilion. Keep its original four courses and southern warp.
use super::*;
const MAP: &str = "MnRochester";
const BLOCKS: [[u16; 2]; 2] = [[0x90, 0x91], [0x94, 0x95]];
const GLYPHS: [[u16; 16]; 4] = [
    [
        132, 133, 139, 140, 133, 133, 141, 142, 133, 133, 143, 107, 133, 133, 144, 109,
    ],
    [
        145, 139, 133, 134, 146, 147, 133, 133, 121, 148, 133, 133, 123, 149, 133, 133,
    ],
    [
        98, 98, 110, 111, 99, 99, 112, 113, 100, 100, 114, 115, 101, 101, 116, 117,
    ],
    [98, 98, 98, 98, 99, 99, 99, 99, 8, 9, 7, 28, 23, 23, 2, 22],
];

fn source(x: usize, y: usize) -> (u16, u16) {
    let b = [y / 4, x / 4];
    (BLOCKS[b[0]][b[1]], GLYPHS[b[0] * 2 + b[1]][y % 4 * 4 + x % 4])
}
fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == [28, 8]
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l + 8 > g.width || t + 8 > g.height {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..8).all(|x| {
                let t = cells[(t + y) * g.width + l + x];
                let s = &t.source;
                let (b, glyph) = source(x, y);
                frame.scenery_map_at(t.column, t.row) == MAP
                    && s.tileset_id.as_ref() == "johto_modern"
                    && s.metatile_id == b
                    && s.tile_index == glyph
                    && s.subtile_column as usize == x % 4
                    && s.subtile_row as usize == y % 4
            })
        })
        .then_some([l, t])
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
    if (0..8).any(|y| (0..8).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 8 {
        reserved[y * g.width + l..y * g.width + l + 8].fill(true);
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
    if (0..8).any(|y| {
        (0..8).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let (west, _, _, _) = g.bounds(l, t);
    let (_, _, _, south) = g.bounds(l + 7, t + 7);
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [30., 14.]) >= 0.5;
    let origin = frame.scenery_grid_origin_at(l as u32, t as u32);
    Foundation::new(MAP, origin.to_array(), mesh.snow_ground, GroundMaterial::Path)
        .lay(mesh, g, [l, t, 8, 8]);
    let start = mesh.solid.positions.len();
    if !clinic_fronts::ROCHESTER.place_clinic(&mut mesh.solid, g, west, south, snow) {
        return;
    }
    let range = start..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range.clone());
    let (x, _, z, _) = g.bounds(l + 3, t + 7);
    mesh.rigid_buildings
        .push(super::super::rigid_buildings::Building {
            vertices: range,
            doorway: Vec2::new(x, z),
        });
    for y in t..t + 8 {
        claimed[y * g.width + l..y * g.width + l + 8].fill(true);
    }
    super::super::mark_authored_rect(mesh, g, [l, t, 8, 8], "northstar/rochester-clinic");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_native_clinic_occupies_only_original_lot() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..8 {
                let (b, v) = source(x, y);
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_modern".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(8, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(28, 8);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut rs = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(rs.iter().all(|v| *v));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 64],
            ..Default::default()
        };
        let mut c = vec![false; 64];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|v| *v));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index ^= 1;
        let mut rs = vec![false; 64];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(!rs.contains(&true));
        for snow in [false, true] {
            let mut o = SurfaceMeshData::default();
            assert!(clinic_fronts::ROCHESTER.place_clinic(&mut o, &g, 0., 8., snow));
            assert!(o.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 5.4
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
}
