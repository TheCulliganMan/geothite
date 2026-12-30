//! Original dry Winona wharf: north-south timber, pegged courses and
//! weathered joints. Every fragment remains exactly at the original datum.
use super::*;
use bevy::prelude::IVec2;
const LABEL: &str = "northstar/winona-timber-promenade";
fn position(frame: &VisualWorldFrame, t: &VisualTile) -> Option<IVec2> {
    if t.priority {
        return None;
    }
    let a = &t.source;
    let map = frame.scenery_map_at(t.column, t.row);
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    crystal_core::northstar::winona_boardwalk::site(
        map,
        &a.tileset_id,
        p.x,
        p.y,
        a.metatile_id,
        a.subtile_column as usize,
        a.subtile_row as usize,
        a.tile_index,
    )
    .then_some(p)
}
// Reserve before all legacy stamp/yard classifiers, while retaining the
// original zero-height walking datum. These are already authenticated FLOOR.
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<(usize, IVec2)> {
    cells
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let p = position(frame, t)?;
            if reserved[i] {
                return None;
            }
            reserved[i] = true;
            Some((i, p))
        })
        .collect()
}
fn cell(out: &mut SurfaceMeshData, b: [f32; 4], base: f32, p: IVec2, snow: bool) {
    timber_walk::Planks {
        grain: timber_walk::Grain::NorthSouth,
        wood: [0.45, 0.28, 0.155],
        snow: if snow { 1. } else { 0. },
    }
    .append(out, b, base, p);
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    sites: &[(usize, IVec2)],
    claimed: &mut [bool],
) {
    for &(i, p) in sites {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnWinona",
            [p.x as f32 + 0.5, p.y as f32 + 0.5],
        ) >= 0.5;
        let base = mesh.footing_heights[i];
        cell(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            base,
            p,
            snow,
        );
        mesh.authored_cells[i] = Some(LABEL);
        claimed[i] = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::IVec2;
    #[test]
    fn reserve_uses_native_source_instead_of_borrowed_stone() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut source = source_with_tile(0xad, 0, 0, 85);
        source.tileset_id = "johto_glacier_rail".into();
        let mut f = frame(1, 1, vec![source]);
        f.map_id = "MnWinona".into();
        f.grid_origin = IVec2::new(44, 16);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mut reserved = [false];
        assert_eq!(
            reserve(&f, &cells, &mut reserved),
            vec![(0, IVec2::new(44, 16))]
        );
        assert_eq!(reserved, [true]);
        f.tiles[0].source.tile_index = 84;
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mut reserved = [false];
        assert!(reserve(&f, &cells, &mut reserved).is_empty());
    }
    #[test]
    fn wharf_has_no_gaps_or_trip_edges_at_live_height() {
        for snow in [false, true] {
            for p in [IVec2::new(44, 16), IVec2::new(48, 28)] {
                let mut mesh = SurfaceMeshData::default();
                cell(&mut mesh, [0., 0.5, 0., 0.5], 0.137, p, snow);
                assert!(mesh.positions.iter().all(|q| q[1] == 0.137));
                let area: f32 = mesh
                    .indices
                    .chunks_exact(3)
                    .map(|t| {
                        let [a, b, c] = [t[0], t[1], t[2]]
                            .map(|i| Vec3::from_array(mesh.positions[i as usize]));
                        (b - a).cross(c - a).length() * 0.5
                    })
                    .sum();
                assert!((area - 0.25).abs() < 1e-6);
                assert!(
                    mesh.uvs
                        .iter()
                        .all(|uv| crate::scenery_finish::town_timber_coordinates(*uv).is_some())
                );
            }
        }
    }
}
