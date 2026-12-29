//! Glacier Line halls: authentic source floors and overhead rear-platform
//! canopy. No floor is raised, no new post is placed in an access lane, and
//! the existing train body/door/rail model continues to own its source.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad};
use crate::profile::CellShape;
use crystal_render_api::{
    VisualTile, VisualWorldFrame,
    station_hall::{self, Floor, Station},
};

mod canopy;
mod returns;
mod rolling_stock;

pub(super) use canopy::{append_canopy, masonry};
pub(super) use returns::append as append_returns;
pub(super) use rolling_stock::Streamliner;

pub(super) fn has_pendant(bay: usize, count: usize) -> bool {
    (2 * bay + 1).abs_diff(count) > 3 && (bay + 1).min(count - bay).is_multiple_of(3)
}

// Use the same continuous floor under the seats as in the passenger aisle.
// One face per cell, anchored at map coordinates even when the camera crops it.
pub(super) fn pave(
    out: &mut SurfaceMeshData,
    stop: Station,
    floor: Floor,
    [x, z]: [i32; 2],
    [w, e, n, s]: [f32; 4],
) {
    let group = match floor {
        Floor::Platform => 30,
        Floor::Hall => 35,
        Floor::Garden => 40,
    };
    let chart = (group + stop as u8) as f32;
    let u = 84_050. + x as f32 * 8.;
    let v = 10_000. + chart * 1024. + z as f32 * 8.;
    let [r, g, b] = stop.palette(floor)[2].map(|c| (f32::from(c) / 255.).powf(2.2));
    append_quad(
        out,
        [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        [0., 1., 0.],
        [[u, v], [u, v + 8.], [u + 8., v + 8.], [u + 8., v]],
        [r, g, b, 1.],
    );
}
pub(super) fn append_floor_cell(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    let Some(s) = Station::named(&frame.map_id) else {
        return false;
    };
    let source = &t.source;
    if source.tileset_id.as_ref() != "train_station"
        || t.priority
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let Some(f) = station_hall::floor(
        s,
        source.metatile_id,
        source.subtile_column,
        source.subtile_row,
        Some(source.tile_index),
    ) else {
        return false;
    };
    let [x, z] =
        (frame.grid_origin + bevy::math::IVec2::new(t.column as i32, t.row as i32)).to_array();
    let [sx, sz] = s.size();
    if !(0..sx).contains(&x) || !(0..sz).contains(&z) || !station_hall::floor_allowed_at(s, [x, z])
    {
        return false;
    }
    let bounds = g.bounds(index % g.width, index / g.width);
    pave(&mut mesh.solid, s, f, [x, z], bounds.into());
    if mesh.authored_cells.len() == g.width * g.height {
        mesh.authored_cells[index] = Some("northstar/station-hall-floor");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::tests::{frame, source_with_tile};
    use super::*;
    use crystal_render_api::station_hall::rear;
    #[test]
    fn exact_rear_wall_canopy_and_real_floor_leave_boarding_plane_untouched() {
        let ids = rear(Station::Winona);
        let mut sources = vec![];
        for r in 0..4 {
            for (i, &b) in ids.iter().enumerate() {
                let _ = i;
                for c in 0..4 {
                    let mut q =
                        source_with_tile(b, c, r, station_hall::rear_glyph(b, c, r).unwrap());
                    q.tileset_id = "train_station".into();
                    sources.push(q);
                }
            }
        }
        let mut f = frame(40, 4, sources);
        f.map_id = "MnWinonaStation".into();
        f.grid_origin = bevy::math::IVec2::ZERO;
        let g = GridGeometry {
            width: 40,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData::default();
        let cells = f.tiles.iter().collect::<Vec<_>>();
        append_canopy(&mut mesh, &f, &cells, &g);
        assert!(mesh.solid.positions.len() > 1000);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] >= 30. && p[2] > 47. && p[2] < 83.
                    && (p[2] <= 67. || p[1] > 36.))
        );
        let mut bad = f.clone();
        bad.tiles[0].source.tile_index = 0;
        let mut without = TerrainMeshData::default();
        let cells = bad.tiles.iter().collect::<Vec<_>>();
        append_canopy(&mut without, &bad, &cells, &g);
        assert!(without.solid.positions.len() < mesh.solid.positions.len());
        let mut src = source_with_tile(0x04, 0, 0, 50);
        src.tileset_id = "train_station".into();
        let mut mini = frame(1, 1, vec![src]);
        mini.map_id = "MnWinonaStation".into();
        mini.grid_origin = bevy::math::IVec2::new(4, 12);
        let gg = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut floor = TerrainMeshData::default();
        assert!(append_floor_cell(
            &mut floor,
            &mini,
            &mini.tiles[0],
            &gg,
            0,
            CellShape::Flat
        ));
        assert!(floor.solid.positions.iter().all(|p| p[1] == 0.));
    }
}
