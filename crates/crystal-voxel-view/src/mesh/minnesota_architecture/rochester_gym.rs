//! Rochester's original six-block gym has its own tile drawings.
//! Match those exactly before using the same Heartbeat Track lot as the
//! remapped modern sheet and its south-facing entrance.

use super::{Facade, GridGeometry, Style, TerrainMeshData, VisualTile, VisualWorldFrame};
use super::{northstar, street_model};

const MAP: &str = "MnRochester";
const BLOCKS: [[u16; 3]; 2] = [[0x8e, 0x99, 0x8f], [0x9a, 0x9b, 0x9c]];
const GLYPHS: [[u16; 16]; 6] = [
    [
        132, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133,
    ],
    [
        139, 140, 145, 139, 141, 142, 146, 147, 143, 107, 121, 148, 144, 109, 123, 149,
    ],
    [
        133, 133, 133, 134, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133,
    ],
    [
        158, 158, 159, 179, 158, 158, 180, 181, 158, 158, 182, 182, 158, 158, 182, 182,
    ],
    [
        35, 36, 27, 27, 27, 27, 27, 27, 114, 115, 183, 184, 116, 117, 185, 186,
    ],
    [
        159, 179, 158, 158, 180, 181, 158, 158, 182, 182, 158, 158, 182, 182, 158, 158,
    ],
];
fn source(x: usize, y: usize) -> (u16, u16) {
    (
        BLOCKS[y / 4][x / 4],
        GLYPHS[y / 4 * 3 + x / 4][y % 4 * 4 + x % 4],
    )
}

fn plot(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let t = cells.iter().find(|t| {
        let p = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == MAP
            && [p.x + t.column as i32, p.y + t.row as i32] == [48, 28]
    })?;
    let (l, t) = (t.column as usize, t.row as usize);
    if l + 12 > g.width || t + 8 > g.height {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..12).all(|x| {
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
    if (0..8).any(|y| (0..12).any(|x| reserved[(t + y) * g.width + l + x])) {
        return;
    }
    for y in t..t + 8 {
        reserved[y * g.width + l..y * g.width + l + 12].fill(true);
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
        (0..12).any(|x| {
            let i = (t + y) * g.width + l + x;
            claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
        })
    }) {
        return;
    }
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [52., 34.]) >= 0.5;
    if place(mesh, g, l, t, snow) {
        for y in t..t + 8 {
            claimed[y * g.width + l..y * g.width + l + 12].fill(true);
        }
    }
}

fn place(mesh: &mut TerrainMeshData, g: &GridGeometry, left: usize, top: usize, snow: bool) -> bool {
    let site = Facade {
        left,
        top,
        width: 12,
        height: 8,
        roof_rows: 4,
        door: 4,
        double: false,
        west_sign: false,
        style: Style::Gym,
    };
    street_model::append(
        mesh,
        g,
        MAP,
        [26, 17],
        site,
        &mut northstar::Paintings::default(),
        snow,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_original_rochester_gym_source_claim() {
        use crate::mesh::tests as fixture;
        let mut ss = vec![];
        for y in 0..8 {
            for x in 0..12 {
                let (b, v) = source(x, y);
                let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, v);
                s.tileset_id = "johto_modern".into();
                ss.push(s);
            }
        }
        let mut f = fixture::frame(12, 8, ss);
        f.map_id = MAP.into();
        f.grid_origin = bevy::prelude::IVec2::new(48, 28);
        let g = GridGeometry {
            width: 12,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut rs = vec![false; 96];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(rs.iter().all(|x| *x));
        let mut m = TerrainMeshData {
            authored_cells: vec![None; 96],
            ..Default::default()
        };
        let mut c = vec![false; 96];
        append(&mut m, &f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut c);
        assert!(c.iter().all(|x| *x));
        assert_eq!(m.rigid_buildings.len(), 1);
        f.tiles[1].source.tile_index ^= 1;
        let mut rs = vec![false; 96];
        reserve(&f, &f.tiles.iter().collect::<Vec<_>>(), &g, &mut rs);
        assert!(!rs.contains(&true));
        for snow in [false, true] {
            let mut lot = TerrainMeshData {
                authored_cells: vec![None; 96],
                ..Default::default()
            };
            assert!(place(&mut lot, &g, 0, 0, snow));
            let o = &lot.solid;
            assert!(o.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 12.
                && p[1] >= 0.
                && p[1] < 6.2
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(o.normals.iter().flatten().all(|p| p.is_finite()));
        }
    }
}
