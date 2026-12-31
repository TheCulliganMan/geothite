//! Snow backing for the imported forest drawing on Minnesota's winter sheets.
use super::{CellShape, GridGeometry, TreePlacement, VisualTile, VisualTileSource};

pub(super) fn sample(
    map: &str,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    tree: TreePlacement,
) -> Option<usize> {
    let source = &cells[tree.row * geometry.width + tree.column].source;
    if source.tileset_id.as_ref() != "forest" || source.metatile_id != 0x05 {
        return None;
    }
    cells.iter().zip(shapes).position(|(tile, shape)| {
        donor_matches(map, &tile.source)
            && matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0.0 })
    })
}

// The imported forest drawing keeps exactly the same backing proof when
// the local canopy and ground thaw. This is a source identity, not a season.
pub(super) fn donor_matches(map: &str, source: &VisualTileSource) -> bool {
    let (sheet, block, glyph) = match map {
        "MnInternationalFalls" => ("mn_international_falls", 0x80, None),
        "MnEly" | "MnSoudan" => ("kanto", 0x0a, Some(0x2c)),
        "MnRainyRiverIcefields" | "MnElyShorePass" => ("johto", 1, Some(5)),
        "MnR13C00R00" => ("johto", 2, Some(5)),
        _ if matches!(
            crate::minnesota::chunk(map),
            Some("MnR12" | "MnR13" | "MnR17")
        ) =>
        {
            ("johto", 1, Some(5))
        }
        _ => return false,
    };
    source.tileset_id.as_ref() == sheet
        && source.metatile_id == block
        && glyph.is_none_or(|expected| source.tile_index == expected)
}

#[cfg(test)]
mod tests {
    use super::super::{TerrainMeshData, append_tree, complete_tree_placements, shape_for_source};
    use super::{GridGeometry, sample};

    #[test]
    fn rainy_river_both_seasons_paint_the_same_complete_canopy_footprint() {
        let sources = (0..4)
            .flat_map(|row| {
                (0..5).map(move |column| {
                    let canopy = column < 4;
                    let mut source = super::super::super::tests::source_with_tile(
                        if canopy { 5 } else { 1 },
                        column,
                        row,
                        if canopy {
                            0x0c + u16::from(row) * 0x10 + u16::from(column)
                        } else {
                            5
                        },
                    );
                    source.tileset_id = if canopy { "forest" } else { "johto" }.into();
                    source
                })
            })
            .collect();
        let mut frame = super::super::super::tests::frame(5, 4, sources);
        frame.map_id = "MnRainyRiverIcefields".into();
        let g = GridGeometry {
            width: 5,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            frame.snow_ground = Some(snow);
            let cells: Vec<_> = frame.tiles.iter().collect();
            let shapes: Vec<_> = cells
                .iter()
                .map(|tile| shape_for_source(&tile.source))
                .collect();
            let tree = complete_tree_placements(&cells, &g)[0];
            let mut mesh = TerrainMeshData {
                snow_ground: Some(snow),
                footing_heights: vec![0.; 20],
                authored_cells: vec![None; 20],
                ..Default::default()
            };
            let mut claimed = vec![false; 20];
            assert!(append_tree(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                &frame.map_id,
                tree,
                &mut claimed,
                [0, 0]
            ));
            assert_eq!(mesh.textured.quad_count(), 16);
            let expected = if snow {
                "winter/pine"
            } else {
                "forest/ancient_tree"
            };
            assert_eq!(mesh.authored_cells[0], Some(expected));
            let ownership = mesh.authored_cells.clone();
            let footing = mesh.footing_heights.clone();
            super::super::super::new_bark::polish_world_surfaces_from_frame(
                &mut mesh, &frame, &cells, &g, &shapes,
            );
            assert_eq!(
                mesh.textured.quad_count(),
                0,
                "continuous high-resolution lawn under native canopy in snow={snow}"
            );
            assert_eq!(mesh.authored_cells, ownership);
            assert_eq!(mesh.footing_heights, footing);
            assert_eq!(claimed, (0..20).map(|i| i % 5 < 4).collect::<Vec<_>>());
        }
    }

    #[test]
    fn falls_snow_builds_a_solid_canopy_without_borrowing_unrelated_ground() {
        let sources = (0..4)
            .flat_map(|row| {
                (0..5).map(move |column| {
                    let canopy = column < 4;
                    let mut source = super::super::super::tests::source_with_tile(
                        if canopy { 0x05 } else { 0x80 },
                        column,
                        row,
                        if canopy {
                            0x0c + u16::from(row) * 0x10 + u16::from(column)
                        } else {
                            0x05
                        },
                    );
                    source.tileset_id = if canopy {
                        "forest"
                    } else {
                        "mn_international_falls"
                    }
                    .into();
                    source
                })
            })
            .collect();
        let mut frame = super::super::super::tests::frame(5, 4, sources);
        let geometry = GridGeometry {
            width: 5,
            height: 4,
            tile_width: 8.0,
            tile_height: 8.0,
            origin_x: 0.0,
            origin_z: 0.0,
        };
        let cells: Vec<_> = frame.tiles.iter().collect();
        let shapes: Vec<_> = cells
            .iter()
            .map(|tile| shape_for_source(&tile.source))
            .collect();
        let tree = complete_tree_placements(&cells, &geometry)[0];
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0; 20],
            authored_cells: vec![None; 20],
            ..Default::default()
        };
        let mut claimed = vec![false; 20];
        assert!(append_tree(
            &mut mesh,
            &cells,
            &shapes,
            &geometry,
            "MnInternationalFalls",
            tree,
            &mut claimed,
            [0, 0]
        ));
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|position| position[1] > 8.0)
        );
        assert_eq!(mesh.textured.quad_count(), 16);
        super::super::super::new_bark::polish_world_surfaces(
            &mut mesh,
            "MnInternationalFalls",
            &cells,
            &geometry,
            [0, 0],
        );
        assert_eq!(
            mesh.textured.quad_count(),
            0,
            "continuous snow under the canopy"
        );
        assert_eq!(
            claimed,
            (0..20).map(|index| index % 5 < 4).collect::<Vec<_>>()
        );
        assert!(sample("IlexForest", &cells, &shapes, &geometry, tree).is_none());
        for tile in &mut frame.tiles {
            if tile.source.metatile_id == 0x80 {
                tile.source.metatile_id = 0x7f;
            }
        }
        let cells: Vec<_> = frame.tiles.iter().collect();
        assert!(sample("MnInternationalFalls", &cells, &shapes, &geometry, tree).is_none());
        let mut refused = TerrainMeshData::default();
        assert!(!append_tree(
            &mut refused,
            &cells,
            &shapes,
            &geometry,
            "MnInternationalFalls",
            tree,
            &mut [false; 20],
            [0, 0]
        ));
        assert!(refused.solid.positions.is_empty());
        for tile in &mut frame.tiles {
            if tile.source.metatile_id == 0x7f {
                tile.source.tileset_id = "kanto".into();
                tile.source.metatile_id = 0x0a;
                tile.source.tile_index = 0x2c;
            }
        }
        let cells: Vec<_> = frame.tiles.iter().collect();
        assert_eq!(sample("MnEly", &cells, &shapes, &geometry, tree), Some(4));
        assert!(sample("MnInternationalFalls", &cells, &shapes, &geometry, tree).is_none());
    }
}
