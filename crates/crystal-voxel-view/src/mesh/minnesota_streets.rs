//! Street furniture in the unused rear half of a notice or rail square.
//! The original model owns the inscription, floor and interaction face.

use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, TerrainMeshData};
use crate::exterior_models::Kind as Exterior;
use crate::outdoor_sign_models::Kind as Board;

pub(super) mod boundary;
mod fittings;

#[derive(Clone, Copy)]
enum Fixture {
    Lanterns,
    Clock,
    Ring,
    Banner([f32; 3]),
    Windsock,
    Flowers,
    Mailbox,
}

// Addresses are local 16px movement squares. Place details at the stations,
// landings and public rooms of each town, leaving ordinary notices alone.
fn fixture(map: &str, x: i32, y: i32) -> Option<Fixture> {
    use Fixture::{Banner, Clock, Flowers, Lanterns, Mailbox, Ring, Windsock};

    const LAKE: Fixture = Banner([0.033, 0.257, 0.626]);
    const PINE: Fixture = Banner([0.022, 0.299, 0.184]);
    const BERRY: Fixture = Banner([0.658, 0.038, 0.113]);
    const VIOLET: Fixture = Banner([0.329, 0.079, 0.477]);
    Some(match (map, x, y) {
        // Follow the water, grain and workers plaques in Minneapolis and
        // the three river records in St Paul by their matching blue flags.
        ("MnMinneapolis", 28, 12) | ("MnMinneapolis", 26, 42) | ("MnMinneapolis", 42, 54) => LAKE,
        ("MnStPaul", 19, 47) | ("MnStPaul", 55, 57) | ("MnStPaul", 47, 45) => LAKE,
        ("MnWinona", 12, 10) | ("MnMinneapolis", 42, 10) => Mailbox,
        ("MnBemidji", 22, 22) => PINE,
        ("MnBemidji", 16, 28) => Lanterns,
        ("MnBemidji", 26, 40) => Ring,
        ("MnBoundaryWaters", 24, 20) => Ring,
        ("MnBoundaryWaters", 42, 22) => Windsock,
        ("MnBoundaryWaters", 28, 10) => PINE,
        ("MnBoundaryWaters", 46, 34) => Lanterns,
        // Each landing flies its own color above the four camp journals.
        ("MnBoundarySafariC00R02", 32, 8) => Banner([0.91, 0.37, 0.035]),
        ("MnBoundarySafariC00R00", 32, 28) => PINE,
        ("MnBoundarySafariC01R00", 52, 42) => BERRY,
        ("MnBoundarySafariC01R01", 40, 46) => LAKE,
        ("MnBoundarySafariC00R02", 16, 8) | ("MnBoundarySafariC01R02", 36, 4) => Ring,
        ("MnBoundarySafariC00R01", 28, 2)
        | ("MnBoundarySafariC01R00", 34, 14)
        | ("MnBoundarySafariC01R01", 28, 22) => Windsock,
        ("MnBoundarySafariC01R01", 2, 12) => Lanterns,
        ("MnBrainerd", 12, 14) => PINE,
        ("MnBrainerd", 54, 22) => Ring,
        ("MnBrainerd", 8 | 40, 27) => Flowers,
        ("MnBrainerd", 14, 39) => Lanterns,
        ("MnDetroitLakes", 16, 6) => Clock,
        ("MnDetroitLakes", 18, 20) => Ring,
        ("MnDetroitLakes", 26, 20) => LAKE,
        ("MnDetroitLakes", 30 | 34, 13) => Flowers,
        ("MnDetroitLakes", 10, 15) => Lanterns,
        ("MnDuluth", 36, 42) | ("MnDuluth", 14, 44) => LAKE,
        ("MnDuluth", 44, 58) | ("MnDuluth", 56, 56) | ("MnDuluth", 84, 72) => Ring,
        ("MnDuluth", 20, 16) | ("MnDuluth", 80, 44) => Windsock,
        ("MnDuluth", 60, 50) | ("MnDuluth", 102, 60) | ("MnDuluth", 14, 78) => Lanterns,
        ("MnDuluth", 64 | 70, 53) => Lanterns,
        ("MnDuluth", 66 | 68, 53) | ("MnDuluth", 118, 39) => Flowers,
        ("MnEly", 21, 3) => Windsock,
        ("MnEly", 15, 21) => PINE,
        ("MnGrandMarais", 10, 10) => LAKE,
        ("MnGrandMarais", 26, 18) => Windsock,
        ("MnGrandRapids", 26, 22) => Clock,
        ("MnGrandRapids", 14 | 38, 22) => PINE,
        ("MnInternationalFalls", 6, 12) => Windsock,
        ("MnInternationalFalls", 18, 22) => LAKE,
        ("MnLeechLake", 26, 22) => Ring,
        ("MnLeechLake", 28, 26) => Windsock,
        ("MnLeechLake", 34, 38) => PINE,
        ("MnMankato", 16, 10) => VIOLET,
        ("MnMankato", 24, 28) => Lanterns,
        ("MnMinneapolis", 22, 34) | ("MnMinneapolis", 40, 58) => Clock,
        ("MnMinneapolis", 2 | 14, 30) | ("MnMinneapolis", 2, 46) => Ring,
        ("MnMinneapolis", 38, 48) | ("MnMinneapolis", 14, 22) | ("MnMinneapolis", 50, 10) => VIOLET,
        ("MnMinneapolis", 48, 36) | ("MnMinneapolis", 18, 12) | ("MnMinneapolis", 56, 60) => {
            Lanterns
        }
        ("MnMinneapolis", 30 | 36, 17 | 59) => Flowers,
        ("MnMinneapolis", 30 | 36, 39) => Lanterns,
        ("MnMoorhead", 12, 14) => Ring,
        ("MnMoorhead", 28, 10) => BERRY,
        ("MnRochester", 18, 8) => Clock,
        ("MnRochester", 26, 10) => Lanterns,
        ("MnRochester", 34, 16) => LAKE,
        ("MnStCloud", 42, 6) => Clock,
        ("MnStCloud", 28, 24) => Ring,
        ("MnStCloud", 4, 28) => BERRY,
        ("MnStPaul", 15, 9) => Clock,
        ("MnStPaul", 47, 13) | ("MnStPaul", 29, 39) => Lanterns,
        ("MnStPaul", 31, 7) | ("MnStPaul", 51, 33) => BERRY,
        ("MnStPaul", 41, 45) | ("MnStPaul", 15, 63) => Ring,
        ("MnStateFairgrounds", 18, 66) | ("MnStateFairgrounds", 26, 18) => BERRY,
        ("MnStateFairgrounds", 6, 22) | ("MnStateFairgrounds", 50, 12) => Lanterns,
        ("MnStateFairgrounds", 8 | 18 | 24 | 34, 23) => Flowers,
        ("MnStateFairgrounds", 26 | 36 | 78 | 88, 57) => Flowers,
        ("MnWinona", 14, 6) => Lanterns,
        ("MnWinona", 14, 16) => VIOLET,
        ("MnWinona", 24, 20) => Windsock,
        _ => return None,
    })
}

// Require a complete matching native drawing AND its successful model
// placement. A cropped board, replacement profile or changed tile is a veto.
fn backing(owner: &str, tile: &VisualTile) -> Option<[u16; 4]> {
    let source = &tile.source;
    match (
        source.metatile_id,
        source.subtile_column,
        source.subtile_row,
    ) {
        (0x45, 0, 0) if owner == Board::Modern.label() || owner == Exterior::RouteSign.label() => {
            Some([0x4e, 0x4f, 0x5e, 0x5f])
        }
        (0x08 | 0x79, 2, 2) if owner == Board::Kanto.label() => Some([0x46, 0x47, 0x56, 0x57]),
        (0x49, 0, 2) if owner == Exterior::TimberFence.label() => Some([0x5a, 0x5a, 0x59, 0x59]),
        _ => None,
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if s.metatile_id == 2
            && s.subtile_column.is_multiple_of(2)
            && s.subtile_row.is_multiple_of(2)
        {
            boundary::hearth(mesh, frame, cells, grid, i);
            continue;
        }
        if mesh.authored_cells[i] == Some(boundary::PLOT) {
            if s.subtile_column == 0 && s.subtile_row == 0 {
                boundary::append(mesh, frame, tile, grid, i);
            }
            continue;
        }
        if !matches!(s.tile_index, 0x4e | 0x46 | 0x5a) {
            continue;
        }
        let Some(owner) = mesh.authored_cells[i] else {
            continue;
        };
        let Some(art) = backing(owner, tile) else {
            continue;
        };
        let (x, y) = (i % grid.width, i / grid.width);
        if x + 1 >= grid.width || y + 1 >= grid.height {
            continue;
        }
        let map = frame.source_map_at(tile.column, tile.row);
        let local = frame.source_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        if local.x % 2 != 0 || local.y % 2 != 0 {
            continue;
        }
        let Some(detail) = fixture(map, local.x / 2, local.y / 2) else {
            continue;
        };
        if !(0..4).all(|q| {
            let j = i + q % 2 + q / 2 * grid.width;
            let next = cells[j];
            let t = &next.source;
            mesh.authored_cells[j] == Some(owner)
                && frame.source_map_at(next.column, next.row) == map
                && t.tileset_id == s.tileset_id
                && t.metatile_id == s.metatile_id
                && t.subtile_column == s.subtile_column + (q % 2) as u8
                && t.subtile_row == s.subtile_row + (q / 2) as u8
                && t.tile_index == art[q]
        }) {
            continue;
        }
        let (_, east, north, _) = grid.bounds(x, y);
        let base = mesh.footing_heights[i];
        let origin = Vec3::new(east, base, north + grid.tile_height * 0.67);
        let scale = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height);
        let first = mesh.solid.positions.len();
        let snow=crate::minnesota::frame_snow_cover(frame,map,[local.x as f32,local.y as f32])>=0.5;
        fittings::place(&mut mesh.solid,detail,origin,scale,snow);
        let range = first..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.depth_coverage_solid_ranges.push(range);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::{VisualSourceRegion, VisualWorldFrame};

    use super::{Board, Exterior, GridGeometry, TerrainMeshData, append};
    use crate::city_lights;
    use crate::mesh::tests::{frame, source_with_tile};

    const GRID: GridGeometry = GridGeometry {
        width: 2,
        height: 2,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };

    fn site(map: &str, x: i32, y: i32, block: u16) -> (VisualWorldFrame, TerrainMeshData) {
        let (sheet, col, row, art, owner) = match block {
            0x08 | 0x79 => (
                "kanto",
                2,
                2,
                [0x46, 0x47, 0x56, 0x57],
                Board::Kanto.label(),
            ),
            0x49 => (
                "johto",
                0,
                2,
                [0x5a, 0x5a, 0x59, 0x59],
                Exterior::TimberFence.label(),
            ),
            _ => (
                "johto",
                0,
                0,
                [0x4e, 0x4f, 0x5e, 0x5f],
                Board::Modern.label(),
            ),
        };
        let sources = art
            .into_iter()
            .enumerate()
            .map(|(i, tile)| {
                let mut s = source_with_tile(block, col + (i % 2) as u8, row + (i / 2) as u8, tile);
                s.tileset_id = sheet.into();
                s
            })
            .collect();
        let mut view = frame(2, 2, sources);
        view.map_id = map.into();
        view.grid_origin = IVec2::new(x, y) * 2;
        let mesh = TerrainMeshData {
            authored_cells: vec![Some(owner); 4],
            footing_heights: vec![17.; 4],
            ..Default::default()
        };
        (view, mesh)
    }

    #[test]
    fn fittings_leave_the_inscription_and_approach_clear_at_terrace_height() {
        for (map, x, y, block, lights) in [
            ("MnStPaul", 47, 13, 0x79, 2),
            ("MnEly", 15, 21, 0x08, 1),
            ("MnDetroitLakes", 16, 6, 0x45, 1),
            ("MnDuluth", 44, 58, 0x45, 0),
            ("MnInternationalFalls", 6, 12, 0x45, 0),
            ("MnMinneapolis", 30, 17, 0x49, 0),
            ("MnWinona", 12, 10, 0x45, 0),
        ] {
            let (view, mut mesh) = site(map, x, y, block);
            let cells = view.tiles.iter().collect::<Vec<_>>();
            let owners = mesh.authored_cells.clone();
            append(&mut mesh, &view, &cells, &GRID);
            assert_eq!(mesh.authored_cells, owners);
            assert!(mesh.textured.positions.is_empty());
            assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
            assert_eq!(mesh.depth_coverage_solid_ranges, mesh.solid.cutaway_ranges);
            assert_eq!(city_lights::collect(&mesh.solid).len(), lights, "{map}");
            assert!(mesh.solid.positions.iter().any(|p| p[1] == 17.));
            for &[px, py, pz] in &mesh.solid.positions {
                assert!(
                    px > 0. && px < 16. && py >= 17. && pz > 0. && pz < 8. * 1.38,
                    "{map}"
                );
            }
            assert!(mesh.solid.normals.iter().flatten().all(|n| n.is_finite()));
        }
    }

    #[test]
    fn authentic_waterfront_lantern_planter_and_mailbox_collect_snow_without_moving_notice(){
        // Actual native source receipts: Duluth (60,50) and Grand Marais
        // (10,10) = complete $45 sign, Duluth (66,53) and Brainerd
        // (8,27) = complete $49 fence, Winona (12,10) = complete $45.
        for (map,x,y,block) in [("MnDuluth",60,50,0x45),("MnGrandMarais",10,10,0x45),
            ("MnDuluth",66,53,0x49),("MnBrainerd",8,27,0x49),("MnWinona",12,10,0x45)] {
            let (mut clear_frame,mut clear)=site(map,x,y,block);clear_frame.snow_ground=Some(false);
            let cells=clear_frame.tiles.iter().collect::<Vec<_>>();append(&mut clear,&clear_frame,&cells,&GRID);
            let (mut snow_frame,mut snow)=site(map,x,y,block);snow_frame.snow_ground=Some(true);
            let cells=snow_frame.tiles.iter().collect::<Vec<_>>();append(&mut snow,&snow_frame,&cells,&GRID);
            assert_eq!(clear.authored_cells,snow.authored_cells);assert_eq!(clear.footing_heights,snow.footing_heights);
            assert_eq!(clear.textured,snow.textured);
            assert_ne!(clear.solid,snow.solid,"{map} {x},{y}");
            assert_eq!(city_lights::collect(&clear.solid).len(),city_lights::collect(&snow.solid).len());
            assert!(snow.solid.positions.iter().all(|p|p[0]>0.&&p[0]<16.&&p[1]>=17.&&p[2]>0.&&p[2]<8.*1.38));
            assert_eq!(snow.solid.cutaway_ranges,[0..snow.solid.positions.len()]);
        }
    }
    #[test]
    fn connected_board_uses_local_address_and_rejects_incomplete_ownership() {
        let (mut view, mut mesh) = site("MnRoute", 14, 16, 0x45);
        let offset = IVec2::new(120, 0);
        view.grid_origin += offset;
        view.source_regions = [
            VisualSourceRegion {
                map_id: "MnRoute".into(),
                origin: IVec2::ZERO,
                size: UVec2::splat(120),
            },
            VisualSourceRegion {
                map_id: "MnWinona".into(),
                origin: offset,
                size: UVec2::splat(64),
            },
        ]
        .into();
        let sign = Some(Exterior::RouteSign.label());
        mesh.authored_cells.fill(sign);
        let build = |mesh: &mut TerrainMeshData, view: &VisualWorldFrame| {
            let cells = view.tiles.iter().collect::<Vec<_>>();
            append(mesh, view, &cells, &GRID);
        };
        mesh.authored_cells[3] = None;
        build(&mut mesh, &view);
        mesh.authored_cells[3] = sign;
        view.tiles[1].source.tile_index ^= 1;
        build(&mut mesh, &view);
        view.tiles[1].source.tile_index ^= 1;
        view.grid_origin.x += 2;
        build(&mut mesh, &view);
        assert!(mesh.solid.positions.is_empty());
        view.grid_origin.x -= 2;
        build(&mut mesh, &view);
        assert_eq!(city_lights::collect(&mesh.solid).len(), 1);
    }
}
