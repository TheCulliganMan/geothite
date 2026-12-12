//! Iron Range shafts occupy the northeast quadrant of their private drawings.
//! The same ink is reused for opposite journeys on several floors. Match the
//! current landings as well as the art so a climb always faces a descent.

use bevy::math::Vec3;
use crystal_render_api::VisualTile;

use super::{Form, Placement, Resolver, cave_hatch};
use crate::mesh::{self, GridGeometry, SOURCE_TILE_HEIGHT, TerrainMeshData};

pub(super) const STEEL: [f32; 4] = [0.21, 0.27, 0.33, 1.];
pub(super) const YELLOW: [f32; 4] = [1., 0.53, 0.05, 1.];
const PLATE: [f32; 4] = [0.05, 0.08, 0.11, 1.];

struct Layout {
    sheet: &'static str,
    first_glyph: u16,
    // Active warp in player squares, source block, and vertical travel.
    landings: &'static [([i32; 2], u16, Form)],
}

fn layout(map: &str) -> Option<Layout> {
    use Form::{MineLadder, MineShaft};

    Some(match map {
        "MnIronHaulage" => Layout {
            sheet: "mn_iron_haulage_rock",
            first_glyph: 0x41,
            landings: &[
                ([13, 14], 0x46, MineShaft),
                ([9, 4], 0x56, MineShaft),
                ([15, 4], 0x46, MineShaft),
                ([33, 4], 0x57, MineShaft),
                ([39, 4], 0x46, MineShaft),
            ],
        },
        "MnIronVentilation" => Layout {
            sheet: "mn_iron_vent_rock",
            first_glyph: 0x41,
            landings: &[
                ([7, 4], 0x46, MineLadder),
                ([23, 26], 0x46, MineLadder),
                ([11, 18], 0x46, MineShaft),
                ([23, 10], 0x46, MineShaft),
            ],
        },
        "MnIronSump" => Layout {
            sheet: "mn_iron_sump_rock",
            first_glyph: 0x55,
            landings: &[
                ([9, 22], 0x4e, MineLadder),
                ([9, 4], 0x46, MineLadder),
                ([25, 24], 0x46, MineLadder),
                ([25, 16], 0x46, MineLadder),
                ([23, 6], 0x46, MineShaft),
            ],
        },
        "MnIronPumpGallery" => Layout {
            sheet: "mn_iron_haulage_rock",
            first_glyph: 0x41,
            landings: &[([9, 4], 0x46, MineLadder), ([35, 4], 0x46, MineShaft)],
        },
        "MnIronDrillCore" => Layout {
            sheet: "mn_iron_core_rock",
            first_glyph: 0x52,
            landings: &[([13, 24], 0x47, MineLadder)],
        },
        _ => return None,
    })
}

pub(super) fn reserve(resolver: &mut Resolver, origin: [i32; 2]) {
    let Some(layout) = layout(resolver.map) else {
        return;
    };
    let Some(ground) = super::ground(resolver.map, resolver.cells, layout.sheet, 0x16) else {
        return;
    };
    let grid = resolver.g;
    for &([x, y], block, form) in layout.landings {
        let column = (2 * x).saturating_sub(origin[0]);
        let row = (2 * y).saturating_sub(origin[1]);
        let (Ok(column), Ok(row)) = (usize::try_from(column), usize::try_from(row)) else {
            continue;
        };
        if column + 2 > grid.width || row + 2 > grid.height {
            continue;
        }
        let placement = Placement {
            column,
            row,
            width: 2,
            height: 2,
            ground,
            form,
            rise_pixels: 0.,
            depth_pixels: 16.,
            front_rows: 2.,
        };
        if placement.indices(grid.width).enumerate().all(|(j, i)| {
            let source = &resolver.cells[i].source;
            source.tileset_id.as_ref() == layout.sheet
                && source.metatile_id == block
                && source.subtile_column == 2 + (j % 2) as u8
                && source.subtile_row == (j / 2) as u8
                && source.tile_index == layout.first_glyph + j as u16
        }) {
            resolver.add(placement);
        }
    }
}

/// Bolt the flight to a steel frame with a striped approach lip. Only the
/// upright ladder gets a solid deck. The shaft keeps its deep, open lining.
pub(super) fn append(
    terrain: &mut TerrainMeshData,
    grid: &GridGeometry,
    placement: &Placement,
    cells: &[&VisualTile],
    origin: [i32; 2],
) {
    let (west, _, north, _) = grid.bounds(placement.column, placement.row);
    let unit = grid.tile_height / SOURCE_TILE_HEIGHT;
    let point = |x: f32, y: f32, z: f32| Vec3::new(west + x * unit, y * unit, north + z * unit);
    if placement.cuts_foundation() {
        cave_hatch::append_shaft(terrain, grid, placement, cells, 0., origin);
    } else {
        mesh::append_solid_quad(
            &mut terrain.solid,
            [(0., 0.), (0., 16.), (16., 16.), (16., 0.)].map(|(x, z)| point(x, 0., z).to_array()),
            Vec3::Y.to_array(),
            PLATE,
        );
        cave_hatch::append(terrain, grid, placement, false, false, origin);
    }
    let out = &mut terrain.solid;
    for x in [1., 15.] {
        cave_hatch::beam(
            out,
            point(x, 0.3, 1.),
            point(x, 0.3, 15.),
            1.6 * unit,
            1.4 * unit,
            STEEL,
        );
    }
    for z in [1., 15.] {
        cave_hatch::beam(
            out,
            point(1., 0.3, z),
            point(15., 0.3, z),
            1.8 * unit,
            1.4 * unit,
            PLATE,
        );
    }
    for x in [2., 5., 8., 11.] {
        mesh::append_solid_quad(
            out,
            [
                (x + 0.8, 14.56),
                (x, 15.44),
                (x + 1.6, 15.44),
                (x + 2.4, 14.56),
            ]
            .map(|(x, z)| point(x, 1.02, z).to_array()),
            Vec3::Y.to_array(),
            YELLOW,
        );
    }
}

#[cfg(test)]
mod tests {
    use crystal_render_api::VisualTile;

    use super::{YELLOW, layout};
    use crate::mesh::TerrainMeshData;
    use crate::mesh::modeled_dungeons::{self, tests as fixtures};

    fn drawing(sheet: &str, block: u16, first: u16) -> Vec<VisualTile> {
        let mut tiles = fixtures::tiles(4, 4, sheet);
        for tile in &mut tiles {
            tile.source.metatile_id = block;
        }
        for (j, i) in [2, 3, 6, 7].into_iter().enumerate() {
            tiles[i].source.tile_index = first + j as u16;
        }
        tiles
    }

    #[test]
    fn iron_range_flights_cover_each_landing_and_keep_the_arrival_clear() {
        let grid = fixtures::grid(4, 4);
        for (map, count, climbs) in [
            ("MnIronHaulage", 5, 0),
            ("MnIronVentilation", 4, 2),
            ("MnIronSump", 5, 4),
            ("MnIronPumpGallery", 2, 1),
            ("MnIronDrillCore", 1, 1),
        ] {
            let layout = layout(map).expect("reviewed mine floor");
            assert_eq!(layout.landings.len(), count);
            let mut ladders = 0;
            for &([x, y], block, _) in layout.landings {
                let tiles = drawing(layout.sheet, block, layout.first_glyph);
                let cells: Vec<_> = tiles.iter().collect();
                let origin = [2 * x - 2, 2 * y];
                let placements = modeled_dungeons::resolve_at(map, &cells, &grid, None, origin);
                assert_eq!(placements.len(), 1, "{map} at ({x}, {y})");
                let flight = &placements[0];
                assert_eq!(flight.indices(4).collect::<Vec<_>>(), [2, 3, 6, 7]);
                let mut mesh = TerrainMeshData {
                    footing_heights: vec![0.; 16],
                    ..Default::default()
                };
                modeled_dungeons::append(&mut mesh, &grid, flight, &cells, origin);
                assert_eq!(mesh.footing_heights, [0.; 16]);
                assert!(mesh.solid.colors.contains(&YELLOW));
                let points = &mesh.solid.positions;
                assert!(
                    points.iter().all(|&[x, _, z]| {
                        (16.0..=32.0).contains(&x) && (0.0..=16.0).contains(&z)
                    })
                );
                if flight.cuts_foundation() {
                    assert!(points.iter().any(|p| p[1] < -12.));
                    assert!(points.iter().all(|p| p[1] < 6.));
                } else {
                    ladders += 1;
                    assert!(points.iter().all(|p| p[1] >= -0.5));
                    assert!(points.iter().any(|p| p[1] > 26.));
                }
            }
            assert_eq!(ladders, climbs, "{map}");
        }
    }

    #[test]
    fn shared_sheet_does_not_grant_a_shaft_on_foreign_or_incomplete_art() {
        let grid = fixtures::grid(4, 4);
        let resolves = |map, origin, tiles: &[VisualTile]| {
            let cells: Vec<_> = tiles.iter().collect();
            !modeled_dungeons::resolve_at(map, &cells, &grid, None, origin).is_empty()
        };
        let mut tiles = drawing("mn_iron_haulage_rock", 0x46, 0x41);
        let map = "MnIronPumpGallery";
        let origin = [16, 8];
        assert!(resolves(map, origin, &tiles));
        assert!(!resolves("MnIronHaulage", origin, &tiles));
        assert!(!resolves("UnionCave1F", origin, &tiles));
        assert!(!resolves(map, [15, 8], &tiles));
        assert!(!resolves(map, [19, 8], &tiles));
        tiles[7].source.tile_index = 0xff;
        assert!(!resolves(map, origin, &tiles));
        tiles[7].source.tile_index = 0x44;
        tiles[6].source.subtile_row = 3;
        assert!(!resolves(map, origin, &tiles));
        tiles[6].source.subtile_row = 1;
        for tile in &mut tiles {
            if tile.source.tile_index == 0x16 {
                tile.source.tile_index = 0xff;
            }
        }
        assert!(!resolves(map, origin, &tiles));
    }
}
