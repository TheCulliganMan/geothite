//! Original modeled scenery for a source-verified connected Johto slice.
//!
//! The pack remains authoritative: source cells place scenery, the original
//! ground/footing stays in place, and this module never reads or edits collision.
use self::minnesota_landscape::Palette;
use super::*;
use crate::new_bark_models::{ModelKind, model};
use bevy::prelude::Vec2;

const MAP: &str = "NewBarkTown";
pub(super) use crate::new_bark_models::supports_map;

/// Outdoor grove coverage is independent of the narrower verified building kit.
pub(super) fn supports_grove(map: &str) -> bool {
    crate::minnesota::outdoors(map)
        || map.starts_with("Route")
        || map.ends_with("City")
        || map.ends_with("Town")
        || matches!(
            map,
            "LakeOfRage" | "RuinsOfAlphOutside" | "SilverCaveOutside" | "IlexForest"
        )
}

const TRADITIONAL_DOOR_TILES: [[u16; 2]; 2] = [[0x27, 0x28], [0x29, 0x2a]];
const DOOR_TILES: [[u16; 2]; 2] = [[0x37, 0x38], [0x39, 0x3a]];

#[derive(Clone, Copy, Debug, PartialEq)]
struct BuildingModel {
    kind: ModelKind,
    /// Threshold center in native 8px source-cell units, measured from west.
    door_column: usize,
}

fn matches_drawing(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    blocks: &[&[u16]],
) -> bool {
    matches_drawing_offset(cells, geometry, placement, blocks, 0)
}

/// Traditional roofs begin below a two-cell strip of background tree crowns.
/// Validate those cells' original metatile phase while leaving them unclaimed.
fn matches_drawing_offset(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    blocks: &[&[u16]],
    skip_top: usize,
) -> bool {
    matches_drawing_in_tileset(cells, geometry, placement, blocks, skip_top, "johto")
}

fn matches_drawing_in_tileset(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
    blocks: &[&[u16]],
    skip_top: usize,
    tileset: &str,
) -> bool {
    placement.width == blocks[0].len() * 4
        && placement.height + skip_top == blocks.len() * 4
        && placement.column + placement.width <= geometry.width
        && placement.row + placement.height <= geometry.height
        && (0..placement.height).all(|y| {
            (0..placement.width).all(|x| {
                let source =
                    &cells[(placement.row + y) * geometry.width + placement.column + x].source;
                let sy = y + skip_top;
                source.tileset_id.as_ref() == tileset
                    && source.metatile_id == blocks[sy / 4][x / 4]
                    && usize::from(source.subtile_column) == x % 4
                    && usize::from(source.subtile_row) == sy % 4
            })
        })
}

fn building_model(
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: BuildingPlacement,
) -> Option<BuildingModel> {
    let minnesota = crate::minnesota::outdoors(map);
    if !supports_map(map) {
        return None;
    }
    // Exact map + complete native drawing + doorway vocabulary. Roof IDs alone
    // never replace a prop, cropped building, stair platform or unrelated map.
    let (kind, door_column, traditional) = if map == MAP
        && (matches_drawing(
            cells,
            geometry,
            placement,
            &[&[0x18, 0x1f, 0x19], &[0x1c, 0x77, 0x1e]],
        ) || matches_drawing(
            cells,
            geometry,
            placement,
            &[&[0x18, 0x1f, 0x19], &[0x1c, 0x1d, 0x1e]],
        )) {
        (ModelKind::Lab, 5, false)
    } else if map == MAP
        && matches_drawing(cells, geometry, placement, &[&[0x18, 0x19], &[0x16, 0x1e]])
    {
        (ModelKind::PlayerHouse, 3, false)
    } else if (minnesota
        || matches!(
            map,
            "NewBarkTown" | "CherrygroveCity" | "Route30" | "VioletCity"
        ))
        && matches_drawing(cells, geometry, placement, &[&[0x14, 0x15]])
    {
        (ModelKind::House, 3, false)
    } else if (minnesota || matches!(map, "CherrygroveCity" | "VioletCity"))
        && matches_drawing(cells, geometry, placement, &[&[0x18, 0x19], &[0x1a, 0x17]])
    {
        (ModelKind::Mart, 3, false)
    } else if (minnesota || matches!(map, "CherrygroveCity" | "VioletCity"))
        && matches_drawing(cells, geometry, placement, &[&[0x18, 0x19], &[0x1a, 0x1b]])
    {
        (ModelKind::Pokecenter, 3, false)
    } else if map == "Route29" && matches_drawing(cells, geometry, placement, &[&[0x1a, 0x11]]) {
        // This is the complete native border-gate drawing, not a cropped roof.
        (ModelKind::RouteGate, 3, false)
    } else if map == "VioletCity"
        && matches_drawing(
            cells,
            geometry,
            placement,
            &[&[0x18, 0x1f, 0x19], &[0x1c, 0x1d, 0x1e]],
        )
    {
        (ModelKind::VioletGym, 5, false)
    } else if map == "VioletCity"
        && matches_drawing_offset(
            cells,
            geometry,
            placement,
            &[&[0x2c, 0x2d], &[0x2e, 0x2f]],
            2,
        )
    {
        (ModelKind::TraditionalHouse, 3, true)
    } else if map == "VioletCity"
        && matches_drawing_offset(
            cells,
            geometry,
            placement,
            &[&[0x2c, 0x2a, 0x2d], &[0x26, 0x27, 0x2f]],
            2,
        )
    {
        (ModelKind::TraditionalHouse, 5, true)
    } else if map == "VioletCity"
        && matches_drawing_offset(
            cells,
            geometry,
            placement,
            &[&[0x2c, 0x2d], &[0x22, 0x23], &[0x28, 0x29]],
            2,
        )
    {
        (ModelKind::SproutTower, 3, true)
    } else {
        return None;
    };
    let art = if traditional {
        TRADITIONAL_DOOR_TILES
    } else {
        DOOR_TILES
    };
    let doorway_matches = (0..2).all(|y| {
        (0..2).all(|x| {
            cells[(placement.row + placement.height - 2 + y) * geometry.width
                + placement.column
                + door_column
                - 1
                + x]
                .source
                .tile_index
                == art[y][x]
        })
    });
    doorway_matches.then_some(BuildingModel { kind, door_column })
}

/// Add only source-complete drawings absent from the generic roof catalog.
/// Sprout's platform stays separate; Route31's east-facing gate keeps its
/// faithful existing renderer until an east-entry model is separately verified.
pub(super) fn building_placements(
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<BuildingPlacement> {
    let mut placements = outdoor_building_placements(cells, geometry);
    let extra = match map {
        "Route29" => Some((0x1a, 0, 8, 4)),
        "VioletCity" => Some((0x2c, 2, 8, 10)),
        _ => None,
    };
    if let Some((first, skip, width, height)) = extra {
        for tile in cells {
            if tile.source.tileset_id.as_ref() != "johto"
                || tile.source.metatile_id != first
                || tile.source.subtile_column != 0
                || usize::from(tile.source.subtile_row) != skip
            {
                continue;
            }
            let placement = BuildingPlacement {
                column: tile.column as usize,
                row: tile.row as usize,
                width,
                height,
                roof_rows: height - 2,
                ground_tile_index: 0x06,
            };
            if building_model(map, cells, geometry, placement).is_some() {
                placements.push(placement);
            }
        }
    }
    if map == "Route29" {
        let mut complete = Vec::new();
        for tile in cells {
            if tile.source.tileset_id.as_ref() != "johto"
                || tile.source.metatile_id != 0x08
                || tile.source.subtile_column != 0
                || tile.source.subtile_row != 0
            {
                continue;
            }
            let p = BuildingPlacement {
                column: tile.column as usize,
                row: tile.row as usize,
                width: 8,
                height: 8,
                roof_rows: 4,
                ground_tile_index: 0x06,
            };
            if building_model(map, cells, geometry, p).is_some() {
                complete.push(p);
            }
        }
        placements.retain(|p| {
            !complete
                .iter()
                .any(|whole| p.column == whole.column && p.row == whole.row + 4 && p.height == 4)
        });
        placements.extend(complete);
    }
    placements.sort_by_key(|p| (p.row, p.column));
    placements.dedup();
    placements
}

fn sprout_platform(cells: &[&VisualTile], geometry: &GridGeometry, p: BuildingPlacement) -> bool {
    const ART: [[u16; 8]; 4] = [
        [0x3b, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x3d],
        [0x4b, 0x4c, 0x9a, 0x9a, 0x4c, 0x4c, 0x4c, 0x4d],
        [0x06; 8],
        [0x06; 8],
    ];
    matches_drawing(cells, geometry, p, &[&[0x74, 0x75]])
        && (0..4).all(|y| {
            (0..8).all(|x| {
                cells[(p.row + y) * geometry.width + p.column + x]
                    .source
                    .tile_index
                    == ART[y][x]
            })
        })
}

fn append_sprout_platform(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    p: BuildingPlacement,
    claimed: &mut [bool],
) -> bool {
    let Some(ground) = authored_ground_cell(cells, shapes, 0x06) else {
        return false;
    };
    // The platform's native walking support is zero. Its old generic building
    // fold was an elevated roof, which hid an actor's legs. Keep the original
    // datum, full path rows and source-footing buffer completely unchanged.
    for y in 0..4 {
        for x in 0..8 {
            claimed[(p.row + y) * g.width + p.column + x] = true;
        }
    }
    append_ground(
        mesh,
        cells,
        shapes,
        g,
        p.column,
        p.row + 2,
        8,
        2,
        ground,
        claimed,
    );
    let (w, _, n, _) = g.bounds(p.column, p.row);
    let unit = g.tile_height;
    let e = w + 8.0 * g.tile_width;
    let south = n + 2.0 * unit;
    // Sixteen quiet transverse planks; their tops, including the entrance,
    // sit exactly on the unchanged walking datum rather than above the actor.
    for row in 0..8 {
        let z0 = n + row as f32 * unit * 0.25;
        let z1 = z0 + unit * 0.25;
        sign_box(
            &mut mesh.solid,
            [w, e, -unit * 0.18, 0.0, z0, z1],
            if row % 3 == 0 {
                [0.49, 0.37, 0.22, 1.0]
            } else {
                [0.54, 0.42, 0.27, 1.0]
            },
        );
        if row > 0 {
            sign_box(
                &mut mesh.solid,
                [w, e, 0.001, 0.004, z0 - unit * 0.008, z0 + unit * 0.008],
                [0.37, 0.29, 0.19, 1.0],
            );
        }
    }
    let open_w = w + 2.0 * g.tile_width;
    let open_e = w + 4.0 * g.tile_width;
    // Inlaid threshold matches the native 9a/9a stair opening. It is flush.
    for row in 0..3 {
        let z0 = south - unit * 0.65 + row as f32 * unit * 0.21;
        sign_box(
            &mut mesh.solid,
            [open_w, open_e, 0.004, 0.008, z0, z0 + unit * 0.18],
            [0.61, 0.61, 0.48, 1.0],
        );
    }
    // Low cream piers and brown rails only on the source's outer edge bands.
    // The exact two-cell central opening remains unobstructed.
    for x in [w + unit * 0.20, e - unit * 0.20] {
        for z in [n + unit * 0.18, south - unit * 0.18] {
            sign_box(
                &mut mesh.solid,
                [
                    x - unit * 0.12,
                    x + unit * 0.12,
                    -unit * 0.20,
                    unit * 0.68,
                    z - unit * 0.12,
                    z + unit * 0.12,
                ],
                [0.67, 0.66, 0.52, 1.0],
            );
            sign_box(
                &mut mesh.solid,
                [
                    x - unit * 0.16,
                    x + unit * 0.16,
                    unit * 0.65,
                    unit * 0.73,
                    z - unit * 0.16,
                    z + unit * 0.16,
                ],
                [0.78, 0.76, 0.61, 1.0],
            );
        }
        for y in [unit * 0.29, unit * 0.56] {
            sign_box(
                &mut mesh.solid,
                [
                    x - unit * 0.055,
                    x + unit * 0.055,
                    y,
                    y + unit * 0.08,
                    n + unit * 0.18,
                    south - unit * 0.18,
                ],
                [0.32, 0.24, 0.16, 1.0],
            );
        }
    }
    for (a, b) in [
        (w + unit * 0.22, open_w - unit * 0.10),
        (open_e + unit * 0.10, e - unit * 0.22),
    ] {
        for y in [unit * 0.29, unit * 0.56] {
            sign_box(
                &mut mesh.solid,
                [
                    a,
                    b,
                    y,
                    y + unit * 0.08,
                    south - unit * 0.22,
                    south - unit * 0.11,
                ],
                [0.32, 0.24, 0.16, 1.0],
            );
        }
        let x = if a < w + unit { b } else { a };
        sign_box(
            &mut mesh.solid,
            [
                x - unit * 0.10,
                x + unit * 0.10,
                -unit * 0.15,
                unit * 0.65,
                south - unit * 0.27,
                south - unit * 0.07,
            ],
            [0.67, 0.66, 0.52, 1.0],
        );
    }
    true
}

pub(super) fn append_building(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    map: &str,
    placement: BuildingPlacement,
    claimed: &mut [bool],
) -> bool {
    append_building_with_samples(mesh, cells, shapes, geometry, map, placement, claimed, None)
}

pub(super) fn compact_wall_colors(
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: BuildingPlacement,
    images: &TerrainImageSamples,
) -> Option<[[f32; 4]; 2]> {
    let tileset = cells[p.row * g.width + p.column].source.tileset_id.as_ref();
    if p.roof_rows != 2
        || !matches!(tileset, "johto" | "johto_modern")
        || !matches_drawing_in_tileset(cells, g, p, &[&[0x14, 0x15]], 0, tileset)
    {
        return None;
    }
    let mut colors = std::collections::BTreeMap::<[u8; 3], usize>::new();
    // Complete plaster tiles beside the door. Edge posts, door glass/leaf,
    // roof underside and the lower outline must not select the wall pigment.
    for column in [1, 4, 5, 6] {
        let pixels = tile_rgba(images, cells[(p.row + 2) * g.width + p.column + column]).ok()?;
        for y in 1..7 {
            for x in 1..7 {
                let pixel = &pixels[(y * 8 + x) * 4..(y * 8 + x + 1) * 4];
                if pixel[3] != 255 {
                    return None;
                }
                *colors.entry([pixel[0], pixel[1], pixel[2]]).or_default() += 1;
            }
        }
    }
    if !(2..=4).contains(&colors.len()) {
        return None;
    }
    let (&plaster, _) = colors.iter().max_by_key(|(c, _)| {
        u32::from(c[0]) * 2126 + u32::from(c[1]) * 7152 + u32::from(c[2]) * 722
    })?;
    let (&ochre, _) = colors
        .iter()
        .max_by_key(|(c, n)| (c.iter().max().unwrap() - c.iter().min().unwrap(), **n))?;
    Some([plaster, ochre].map(|rgb| {
        let c = rgb.map(|v| {
            let s = f32::from(v) / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        [c[0], c[1], c[2], 1.]
    }))
}

pub(super) fn service_wall_color(
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: BuildingPlacement,
    images: &TerrainImageSamples,
) -> Option<[[f32; 4]; 2]> {
    let mut colors = std::collections::BTreeMap::<[u8; 3], usize>::new();
    // The route gate shares the civic wall drawing, but its right window
    // starts on the second row. Its yellow light is not a clay swatch.
    let gate = matches_drawing(cells, g, p, &[&[0x08, 0x09], &[0x1a, 0x11]])
        || matches_drawing(cells, g, p, &[&[0x18, 0x19], &[0x1a, 0x11]]);
    // Only the two complete brick courses above the door/plaque. Exclude
    // timber edge posts, roof paint, signage and the floor/doorway palette.
    for row in p.row + p.roof_rows..p.row + p.roof_rows + 2 {
        for column in p.column + 2..p.column + p.width - 2 {
            let tile = cells[row * g.width + column];
            if gate && tile.source.tile_index != 0x07 {
                continue;
            }
            for pixel in tile_rgba(images, tile).ok()?.chunks_exact(4) {
                if pixel[3] == 255 {
                    *colors.entry([pixel[0], pixel[1], pixel[2]]).or_default() += 1;
                }
            }
        }
    }
    if !(2..=4).contains(&colors.len()) {
        return None;
    }
    // Pale mortar is the bright role, brick the next lightest. Chroma cannot
    // identify brick: the live dawn mortar is yellower than the pink clay.
    // Dark outlines/trim do not become either exposed masonry pigment.
    let mut ranked = colors.keys().copied().collect::<Vec<_>>();
    ranked.sort_by_key(|c| u32::from(c[0]) * 2126 + u32::from(c[1]) * 7152 + u32::from(c[2]) * 722);
    let mortar = ranked[ranked.len() - 1];
    let color = ranked[ranked.len() - 2];
    let linear = |color: [u8; 3]| {
        let rgb = color.map(|v| {
            let s = f32::from(v) / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        [rgb[0], rgb[1], rgb[2], 1.]
    };
    Some([linear(color), linear(mortar)])
}

pub(super) fn entrance_source_colors(
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: BuildingPlacement,
    door_column: usize,
    images: &TerrainImageSamples,
) -> Option<[[f32; 4]; 2]> {
    let mut fields = Vec::new();
    for row in 0..2 {
        let mut field = None;
        for column in 0..2 {
            let tile =
                cells[(p.row + p.height - 2 + row) * g.width + p.column + door_column - 1 + column];
            if !matches!(tile.source.tileset_id.as_ref(), "johto" | "johto_modern")
                || tile.source.tile_index != DOOR_TILES[row][column]
            {
                return None;
            }
            let pixels = tile_rgba(images, tile).ok()?;
            // Interior of the authenticated upper light / lower door leaf.
            // Border, jamb, handle and neighboring wall pixels are excluded.
            for y in if row == 0 { 5..7 } else { 1..3 } {
                for x in if column == 0 { 5..7 } else { 1..3 } {
                    let offset = (y * 8 + x) * 4;
                    let pixel: [u8; 4] = pixels[offset..offset + 4].try_into().ok()?;
                    if pixel[3] != 255 || field.is_some_and(|previous| previous != pixel) {
                        return None;
                    }
                    field = Some(pixel);
                }
            }
        }
        let field = field?;
        let rgb = [field[0], field[1], field[2]].map(|v| {
            let s = f32::from(v) / 255.;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        });
        fields.push([rgb[0], rgb[1], rgb[2], 1.]);
    }
    fields.try_into().ok()
}

pub(super) fn append_building_with_samples(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    map: &str,
    placement: BuildingPlacement,
    claimed: &mut [bool],
    images: Option<&TerrainImageSamples>,
) -> bool {
    if map == "VioletCity" && sprout_platform(cells, geometry, placement) {
        let appended = append_sprout_platform(mesh, cells, shapes, geometry, placement, claimed);
        if appended {
            mark_authored_rect(
                mesh,
                geometry,
                [
                    placement.column,
                    placement.row,
                    placement.width,
                    placement.height,
                ],
                "johto/sprout_forecourt",
            );
        }
        return appended;
    }
    let Some(descriptor) = building_model(map, cells, geometry, placement) else {
        return false;
    };
    let source_colors = if matches!(
        descriptor.kind,
        ModelKind::House | ModelKind::Pokecenter | ModelKind::Mart
    ) {
        if let Some(images) = images {
            let roof = modeled_exteriors::cabin_roof_palette(cells, geometry, placement, images);
            let colors = if descriptor.kind == ModelKind::House {
                roof.zip(compact_wall_colors(cells, geometry, placement, images))
                    .map(|(roof, wall)| (roof, Some(wall)))
            } else {
                roof.zip(service_wall_color(cells, geometry, placement, images))
                    .map(|(roof, wall)| (roof, Some(wall)))
            };
            let colors = colors.zip(entrance_source_colors(
                cells,
                geometry,
                placement,
                descriptor.door_column,
                images,
            ));
            let Some(colors) = colors else {
                // Unavailable source paint stays visible as its original drawing.
                // Never replace it with a guessed red roof or cream facade.
                for row in placement.row..placement.row + placement.height {
                    for column in placement.column..placement.column + placement.width {
                        let (w, e, n, s) = geometry.bounds(column, row);
                        append_top(
                            &mut mesh.textured,
                            [w, e, n, s],
                            0.,
                            geometry.uv(column, row),
                        );
                        claimed[row * geometry.width + column] = true;
                    }
                }
                return true;
            };
            Some(colors)
        } else {
            None
        }
    } else {
        None
    };
    let landmark_roof = if matches!(
        descriptor.kind,
        ModelKind::SproutTower | ModelKind::VioletGym
    ) {
        images.and_then(|images| {
            modeled_exteriors::cabin_roof_palette(cells, geometry, placement, images)
        })
    } else {
        None
    };
    let Some(ground) = authored_ground_cell(cells, shapes, placement.ground_tile_index) else {
        return false;
    };
    append_ground(
        mesh,
        cells,
        shapes,
        geometry,
        placement.column,
        placement.row,
        placement.width,
        placement.height,
        ground,
        claimed,
    );
    let (west, _, north, _) = geometry.bounds(placement.column, placement.row);
    let east = west + placement.width as f32 * geometry.tile_width;
    let south = north + placement.height as f32 * geometry.tile_height;
    let cutaway_start = mesh.solid.positions.len();
    model(descriptor.kind).append_fitted(
        &mut mesh.solid,
        [west, east, north, south],
        0.0,
        geometry.tile_height * 2.0,
        Some(west + descriptor.door_column as f32 * geometry.tile_width),
    );
    if let Some(((roof, wall), entrance)) = source_colors {
        model(descriptor.kind).recolor_fitted_roof(&mut mesh.solid, cutaway_start, roof);
        if let Some(wall) = wall {
            if descriptor.kind == ModelKind::House {
                model(descriptor.kind).recolor_fitted_compact_wall(
                    &mut mesh.solid,
                    cutaway_start,
                    wall,
                );
            } else {
                model(descriptor.kind).recolor_fitted_service_wall(
                    &mut mesh.solid,
                    cutaway_start,
                    wall,
                );
            }
        }
        model(descriptor.kind).recolor_fitted_entrance(&mut mesh.solid, cutaway_start, entrance);
        model(descriptor.kind).light_fitted_source_paint(&mut mesh.solid, cutaway_start);
    }
    if let Some(palette) = landmark_roof {
        model(descriptor.kind).recolor_fitted_roof(&mut mesh.solid, cutaway_start, palette);
        model(descriptor.kind).light_fitted_source_paint(&mut mesh.solid, cutaway_start);
    }
    if crate::city_lights::enabled(map) {
        model(descriptor.kind).mark_city_lights(&mut mesh.solid, cutaway_start);
    }
    // Mark only the successfully appended building. The backing was emitted
    // above; later terrain, trees and props must keep their ordinary depth.
    mesh.coverage_fade_ranges
        .push(cutaway_start..mesh.solid.positions.len());
    mesh.depth_coverage_solid_ranges
        .push(cutaway_start..mesh.solid.positions.len());
    mesh.rigid_buildings.push(super::rigid_buildings::Building {
        vertices: cutaway_start..mesh.solid.positions.len(),
        doorway: Vec2::new(
            west + descriptor.door_column as f32 * geometry.tile_width,
            south - geometry.tile_height * 0.5,
        ),
    });
    mesh.solid
        .cutaway_ranges
        .push(cutaway_start..mesh.solid.positions.len());
    mark_authored_rect(
        mesh,
        geometry,
        [
            placement.column,
            placement.row,
            placement.width,
            placement.height,
        ],
        descriptor.kind.label(),
    );
    true
}

#[derive(Clone, Copy)]
struct SignPlacement {
    column: usize,
    row: usize,
    ground: usize,
}

fn sign_placements(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
) -> Vec<SignPlacement> {
    let mut placements = Vec::new();
    for tile in cells {
        let source = &tile.source;
        let (origin, ground) = match source.metatile_id {
            0x45 => (0, 0x06),
            0x47 => (2, 0x05),
            0x78 => (2, 0x06),
            _ => continue,
        };
        if source.tileset_id.as_ref() != "johto"
            || source.subtile_column != origin
            || source.subtile_row != origin
        {
            continue;
        }
        let (column, row) = (tile.column as usize, tile.row as usize);
        if column + 1 >= geometry.width || row + 1 >= geometry.height {
            continue;
        }
        let art = [[0x4e, 0x4f], [0x5e, 0x5f]];
        if !(0..2).all(|y| {
            (0..2).all(|x| {
                let s = &cells[(row + y) * geometry.width + column + x].source;
                s.tileset_id.as_ref() == "johto"
                    && s.metatile_id == source.metatile_id
                    && s.subtile_column == origin + x as u8
                    && s.subtile_row == origin + y as u8
                    && s.tile_index == art[y][x]
            })
        }) {
            continue;
        }
        if let Some(ground) =
            super::modeled_exteriors::structure_ground(cells, shapes, "johto", ground)
        {
            placements.push(SignPlacement {
                column,
                row,
                ground,
            });
        }
    }
    placements
}

#[cfg(test)]
fn append_signs(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    claimed: &mut [bool],
) {
    append_signs_with_samples(mesh, map, cells, shapes, geometry, claimed, None);
}

pub(super) fn append_signs_with_samples(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    claimed: &mut [bool],
    images: Option<&TerrainImageSamples>,
) {
    if !supports_map(map) {
        return;
    }
    for placement in sign_placements(cells, shapes, geometry) {
        if (0..2).any(|y| {
            (0..2).any(|x| claimed[(placement.row + y) * geometry.width + placement.column + x])
        }) {
            continue;
        }
        let tiles = [0, 1, geometry.width, geometry.width + 1]
            .map(|offset| cells[placement.row * geometry.width + placement.column + offset]);
        let palette =
            images.and_then(|images| super::modeled_exteriors::fence_palette(images, &tiles));
        if images.is_some() && palette.is_none() {
            continue;
        }
        append_ground(
            mesh,
            cells,
            shapes,
            geometry,
            placement.column,
            placement.row,
            2,
            2,
            placement.ground,
            claimed,
        );
        let (w, _, n, _) = geometry.bounds(placement.column, placement.row);
        let e = w + 2.0 * geometry.tile_width;
        let south = n + 2.0 * geometry.tile_height;
        let unit = geometry.tile_height;
        let cx = (w + e) * 0.5;
        let z = south - unit * 0.35;
        // Use the same compact notice panel as every other verified route
        // sign. Source ownership, ground sample and interactions stay here.
        let model = crate::exterior_models::model(crate::exterior_models::Kind::RouteSign);
        let first = mesh.solid.positions.len();
        model.append_fitted(
            &mut mesh.solid,
            [
                cx - unit * 0.825,
                cx + unit * 0.825,
                z - unit * 0.12,
                z + unit * 0.12,
            ],
            0.0,
            unit * 2.0 / (model.max[1] - model.min[1]),
            None,
        );
        if let Some(palette) = palette {
            model.recolor_fitted_sign(&mut mesh.solid, first, palette);
        }
        mark_authored_rect(
            mesh,
            geometry,
            [placement.column, placement.row, 2, 2],
            "johto/signboard",
        );
    }
}

fn sign_box(mesh: &mut SurfaceMeshData, bounds: [f32; 6], color: [f32; 4]) {
    let [w, e, low, high, n, s] = bounds;
    for (p, normal, shade) in [
        (
            [[w, high, n], [w, high, s], [e, high, s], [e, high, n]],
            [0.0, 1.0, 0.0],
            1.0,
        ),
        (
            [[w, low, n], [e, low, n], [e, low, s], [w, low, s]],
            [0.0, -1.0, 0.0],
            0.65,
        ),
        (
            [[w, low, n], [w, high, n], [e, high, n], [e, low, n]],
            [0.0, 0.0, -1.0],
            0.72,
        ),
        (
            [[e, low, s], [e, high, s], [w, high, s], [w, low, s]],
            [0.0, 0.0, 1.0],
            0.91,
        ),
        (
            [[w, low, s], [w, high, s], [w, high, n], [w, low, n]],
            [-1.0, 0.0, 0.0],
            0.80,
        ),
        (
            [[e, low, n], [e, high, n], [e, high, s], [e, low, s]],
            [1.0, 0.0, 0.0],
            0.75,
        ),
    ] {
        append_solid_quad(
            mesh,
            p,
            normal,
            [color[0] * shade, color[1] * shade, color[2] * shade, 1.0],
        );
    }
}

fn mixed_tree_origins(metatile: u16) -> &'static [(u8, u8)] {
    match metatile {
        0x3c => &[(0, 0)],
        0x3d => &[(2, 0)],
        0x3e => &[(0, 2)],
        0x3f => &[(2, 2)],
        0x5b => &[(0, 0)],
        0x5c => &[(0, 0), (2, 0), (0, 2)],
        0x5d => &[(0, 0), (2, 0)],
        0x5e => &[(0, 0), (2, 0), (2, 2)],
        0x5f => &[(2, 0)],
        0x60 => &[(0, 0), (0, 2)],
        0x61 => &[(0, 0), (2, 0), (0, 2), (2, 2)],
        0x62 => &[(2, 0), (2, 2)],
        0x63 => &[(2, 2)],
        0x64 => &[(0, 0), (0, 2), (2, 2)],
        0x65 => &[(0, 2), (2, 2)],
        0x66 => &[(2, 0), (0, 2), (2, 2)],
        0x67 => &[(0, 2)],
        _ => &[],
    }
}

/// Complete small-tree drawings embedded in mixed route blocks. These blocks
/// also contain lawn and Cut trees; an ID or collision class alone is not
/// sufficient. Every accepted crown has the exact 2x2 art and source phase.
fn complete_mixed_tree(
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    placement: TreePlacement,
) -> bool {
    if placement.width != 2
        || placement.height != 2
        || placement.column + 2 > geometry.width
        || placement.row + 2 > geometry.height
    {
        return false;
    }
    let first = &cells[placement.row * geometry.width + placement.column].source;
    let origins: &[(u8, u8)] = match (first.tileset_id.as_ref(), first.metatile_id) {
        ("johto", block) => mixed_tree_origins(block),
        ("johto_modern", 0x2f) => &[(0, 0), (2, 0)],
        ("johto_modern", 0x37) => &[(0, 0)],
        ("johto_modern", 0x3b) => &[(0, 2), (2, 2)],
        _ => &[],
    };
    if !origins.contains(&(first.subtile_column, first.subtile_row)) {
        return false;
    }
    let art = [[0x1e, 0x1f], [0x3e, 0x3f]];
    (0..2).all(|y| {
        (0..2).all(|x| {
            let source = &cells[(placement.row + y) * geometry.width + placement.column + x].source;
            source.tileset_id == first.tileset_id
                && source.metatile_id == first.metatile_id
                && source.subtile_column == first.subtile_column + x as u8
                && source.subtile_row == first.subtile_row + y as u8
                && source.tile_index == art[y][x]
        })
    })
}

pub(super) fn tree_placements(
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<TreePlacement> {
    let mut result = complete_tree_placements(cells, geometry);
    if !supports_grove(map) {
        return result;
    }
    let minnesota = crate::minnesota::outdoors(map);
    for tile in cells {
        // The lone northwest crown was verified on Minnesota's modern
        // sheet. Leave other regions' mixed-block selections intact.
        if !minnesota
            && tile.source.metatile_id == 0x37
            && tile.source.tileset_id.as_ref() == "johto_modern"
        {
            continue;
        }
        let placement = TreePlacement {
            column: tile.column as usize,
            row: tile.row as usize,
            width: 2,
            height: 2,
            ground_tile_index: 0x05,
            ground_metatile_id: None,
            base_height: 0.0,
            rounded: true,
            outline_mask: true,
            remove_all_ground: false,
            card_thickness: 0.0,
        };
        if complete_mixed_tree(cells, geometry, placement)
            && !result.iter().any(|p| {
                p.column == placement.column
                    && p.row == placement.row
                    && p.width == 2
                    && p.height == 2
            })
        {
            result.push(placement);
        }
    }
    result.sort_by_key(|p| (p.row, p.column));
    result
}

pub(super) fn modeled_tree_ground(
    map: &str,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
) -> Option<usize> {
    if supports_grove(map) && complete_mixed_tree(cells, geometry, placement) {
        return grove_ground_sample(cells, shapes, geometry, placement);
    }
    // Ilex uses its own source drawing, but the same production grove recipe
    // and shared geometry as Johto. Validate all four cells before claiming it.
    if map == "IlexForest"
        && placement.width == 2
        && placement.height == 2
        && placement.column + 2 <= geometry.width
        && placement.row + 2 <= geometry.height
        && (0..2).all(|y| {
            (0..2).all(|x| {
                let source =
                    &cells[(placement.row + y) * geometry.width + placement.column + x].source;
                source.tileset_id.as_ref() == "forest"
                    && source.tile_index == 0x26 + y as u16 * 0x10 + x as u16
            })
        })
    {
        return modeled_exteriors::tree_ground(map, cells, shapes, geometry, placement);
    }
    if !supports_grove(map)
        || placement.width != 2
        || !matches!(placement.height, 2 | 4)
        || !(0..placement.height).all(|y| {
            (0..placement.width).all(|x| {
                let index = (placement.row + y) * geometry.width + placement.column + x;
                let source = &cells[index].source;
                let expected = if y == 0 {
                    0x1e
                } else if y + 1 == placement.height {
                    0x3e
                } else {
                    0x2e
                } + x as u16;
                source.tileset_id.as_ref() == "johto"
                    && source.tile_index == expected
                    && (shape_for_source(source).solid_kind() == SolidKind::Tree
                        || complete_mixed_tree(cells, geometry, placement))
            })
        })
    {
        return None;
    }
    // Route 4 projects paired pine drawings onto standard 2×4 trees,
    // but the only local turf is the park lawn. Keep the same supporting
    // height and shared crown recipe as the adjoining forest.
    if map == "MnR04C00R00"
        && placement.height == 4
        && cells[placement.row * geometry.width + placement.column].source.metatile_id == 5
    {
        return cells.iter().zip(shapes).position(|(tile, shape)| {
            !tile.priority
                && super::minnesota_route_art::formal_lawn_source(&tile.source)
                && matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
        });
    }
    grove_ground_sample(cells, shapes, geometry, placement).or_else(|| {
        // Route 2's full two-tree private canopy is restored to Johto's
        // known 2x4 geometry. Its actual lawn is the Kanto bank, unlike
        // all other restored private crowns. Admit only an authenticated
        // flat local lawn sample; keep the trunk support at the original
        // plot datum. Never borrow a path, water, tree or other map family.
        if !matches!(map,"MnR02C00R00"|"MnR15C00R00") || placement.width!=2 || placement.height!=4
            || cells[placement.row*geometry.width+placement.column].source.metatile_id!=5
        {return None;}
        cells.iter().zip(shapes).enumerate().filter(|(_, (tile,shape))|{
            matches!(shape,CellShape::Flat|CellShape::PlaneAt{height:0.})
              && (tile.source.tileset_id.as_ref()=="kanto"
                  || matches!((map,tile.source.tileset_id.as_ref()),("MnR02C00R00","mn_prairie_kanto")|("MnR15C00R00","mn_shiner_narrows")))
              && ground_material(&tile.source)==Some(GroundMaterial::Lawn)
        }).min_by_key(|(i,_)|i.div_euclid(geometry.width).abs_diff(placement.row)+
            (i%geometry.width).abs_diff(placement.column)).map(|(i,_)|i)
    })
}

fn grove_ground_sample(
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    placement: TreePlacement,
) -> Option<usize> {
    let tileset = &cells[placement.row * geometry.width + placement.column]
        .source
        .tileset_id;
    // The grid is row-major, so the first flat match always wins. Only use
    // the first raised bank if the entire source lacks that flat paint.
    let mut bank = None;
    for (i, (tile, shape)) in cells.iter().zip(shapes).enumerate() {
        if tile.source.tile_index != placement.ground_tile_index
            || tile.source.tileset_id != *tileset
        {
            continue;
        }
        match shape {
            CellShape::Flat => return Some(i),
            CellShape::RaisedTop {
                solid: SolidKind::Bank,
                ..
            } if bank.is_none() => bank = Some(i),
            _ => {}
        }
    }
    bank
}

/// Reserve complete source trees and signboards that can actually be replaced.
/// Otherwise preserve the existing profile, including clipped views with no ground sample.
pub(super) fn preferred_scenery_cells(
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> Vec<bool> {
    let mut reserved = vec![false; cells.len()];
    if !supports_grove(map) {
        return reserved;
    }
    let shapes: Vec<_> = cells
        .iter()
        .map(|tile| shape_for_source(&tile.source))
        .collect();
    for placement in tree_placements(map, cells, geometry) {
        if modeled_tree_ground(map, cells, &shapes, geometry, placement).is_none() {
            continue;
        }
        for y in 0..placement.height {
            for x in 0..placement.width {
                reserved[(placement.row + y) * geometry.width + placement.column + x] = true;
            }
        }
    }
    for placement in sign_placements(cells, &shapes, geometry)
        .into_iter()
        .filter(|_| supports_map(map))
    {
        for y in 0..2 {
            for x in 0..2 {
                reserved[(placement.row + y) * geometry.width + placement.column + x] = true;
            }
        }
    }
    // Route29's legacy live profile contains one pixel tuft per source phase.
    // Complete modeled grass must claim those exact cells before masking.
    if supports_map(map) && authored_ground_cell(cells, &shapes, 0x05).is_some() {
        for (index, tile) in cells.iter().enumerate() {
            if grass_source(&tile.source) {
                reserved[index] = true;
            }
        }
    }
    reserved
}

/// The source halo is much wider than the playable camera focus. Preserve
/// close foliage detail, use a silhouette-matched authored LOD farther out.
/// Every original object remains, with identical fit bounds and footing.
fn foliage_lod(g: &GridGeometry, x: f32, z: f32, radius_cells: f32) -> bool {
    !crate::new_bark_models::scenery_full_detail()
        && ((x / g.tile_width).powi(2) + (z / g.tile_height).powi(2)) > radius_cells.powi(2)
}

/// Adjacent recognized tree plots allow overlapping crowns inside continuous groves.
pub(super) fn grove_neighbors(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    map: &str,
    p: TreePlacement,
) -> [bool; 4] {
    let occupied = mesh.tree_neighborhood.get_or_insert_with(|| {
        let mut occupied = vec![false; g.width * g.height];
        for plot in tree_placements(map, cells, g) {
            for row in plot.row..(plot.row + plot.height).min(g.height) {
                for column in plot.column..(plot.column + plot.width).min(g.width) {
                    occupied[row * g.width + column] = true;
                }
            }
        }
        occupied
    });
    let contains = |x: i32, y: i32| {
        x >= 0
            && y >= 0
            && (x as usize) < g.width
            && (y as usize) < g.height
            && occupied[y as usize * g.width + x as usize]
    };
    let x = p.column as i32;
    let y = p.row as i32;
    [
        contains(x - 1, y + p.height as i32 / 2),
        contains(x + p.width as i32, y + p.height as i32 / 2),
        contains(x + p.width as i32 / 2, y - 1),
        contains(x + p.width as i32 / 2, y + p.height as i32),
    ]
}

/// Ground flora belongs to corners shared by at least three authored ancient
/// canopy plots. Nearby small Headbutt drawings never qualify a junction.
pub(super) fn ancient_understory_join(
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: TreePlacement,
) -> bool {
    if map != "IlexForest" || p.width != 4 || p.height != 4 {
        return false;
    }
    let ancient = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= g.width as i32 || y >= g.height as i32 {
            return false;
        }
        let s = &cells[y as usize * g.width + x as usize].source;
        s.tileset_id.as_ref() == "forest" && s.metatile_id == 0x05
    };
    let (x, y) = (p.column as i32, p.row as i32);
    ancient(x, y)
        && [-4, 0].into_iter().any(|dx| {
            [-4, 0].into_iter().any(|dy| {
                [(0, 0), (4, 0), (0, 4), (4, 4)]
                    .into_iter()
                    .filter(|&(ox, oy)| ancient(x + dx + ox, y + dy + oy))
                    .count()
                    >= 3
            })
        })
}

/// Check the source drawing without changing canopy recognition or ownership.
fn understory_drawing_complete(cells: &[&VisualTile], g: &GridGeometry, p: TreePlacement) -> bool {
    if complete_mixed_tree(cells, g, p) {
        return true;
    }
    let first = &cells[p.row * g.width + p.column].source;
    let pine = matches!(first.tileset_id.as_ref(), "johto" | "johto_modern")
        && p.width == 2
        && matches!(p.height, 2 | 4);
    if first.tileset_id.as_ref() == "kanto" {
        return p.width == 2
            && p.height == 2
            && [[0x2d, 0x2e, 0x3d, 0x3e], [0x40, 0x41, 0x50, 0x51]]
                .iter()
                .any(|art| {
                    (0..2).all(|z| {
                        (0..2).all(|x| {
                            let source = &cells[(p.row + z) * g.width + p.column + x].source;
                            source.tileset_id.as_ref() == "kanto"
                                && source.tile_index == art[z * 2 + x]
                        })
                    })
                });
    }
    let ancient = first.tileset_id.as_ref() == "forest"
        && first.metatile_id == 0x05
        && p.width == 4
        && p.height == 4;
    (pine || ancient)
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| {
                let source = &cells[(p.row + z) * g.width + p.column + x].source;
                let expected = if ancient {
                    0x0c + z as u16 * 0x10 + x as u16
                } else if first.tileset_id.as_ref() == "johto_modern" && z > 0 && z + 1 < p.height {
                    [0x13, 0x15][x]
                } else {
                    (if z == 0 {
                        0x1e
                    } else if z + 1 == p.height {
                        0x3e
                    } else {
                        0x2e
                    }) + x as u16
                };
                source.tileset_id == first.tileset_id && source.tile_index == expected
            })
        })
}

// Source ownership can change at a connection. Validate the drawings once
// per owner, then sample only the local one-cell border around each tree.
fn understory_coverage(map: &str, cells: &[&VisualTile], g: &GridGeometry) -> Vec<bool> {
    let mut covered = vec![false; cells.len()];
    for neighbor in tree_placements(map, cells, g) {
        let source = &cells[neighbor.row * g.width + neighbor.column].source;
        if !matches!(
            source.tileset_id.as_ref(),
            "johto" | "johto_modern" | "kanto"
        ) && !ancient_understory_join(map, cells, g, neighbor)
        {
            continue;
        }
        if !understory_drawing_complete(cells, g, neighbor) {
            continue;
        }
        for z in neighbor.row..neighbor.row + neighbor.height {
            let first = z * g.width + neighbor.column;
            covered[first..first + neighbor.width].fill(true);
        }
    }
    covered
}

/// Ground plants occupy the complete source plot independently of its crown.
pub(super) fn grove_understory_bounds(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: TreePlacement,
) -> Option<crate::understory::Plot> {
    let tileset = cells[p.row * g.width + p.column].source.tileset_id.as_ref();
    if !matches!(tileset, "johto" | "johto_modern" | "kanto")
        && !ancient_understory_join(map, cells, g, p)
    {
        // Regional atlas drawings lack the legacy coverage mask. Only use
        // the two ground rows owned by the confirmed tree, never its crown.
        if crate::minnesota::outdoors(map) && p.width == 2 && p.height >= 2 {
            let (w, _, n, _) = g.bounds(p.column, p.row + p.height - 2);
            return Some(crate::understory::Plot::isolated([
                w, w + 2. * g.tile_width, n, n + 2. * g.tile_height,
            ]));
        }
        return None;
    }
    if !mesh.understory_coverage.contains_key(map) {
        mesh.understory_coverage
            .insert(map.to_owned(), understory_coverage(map, cells, g));
    }
    let covered = &mesh.understory_coverage[map];
    let (west, _, north, _) = g.bounds(p.column, p.row);
    let mut occupied = 0u64;
    for z in p.row.saturating_sub(1)..(p.row + p.height + 1).min(g.height) {
        for x in p.column.saturating_sub(1)..(p.column + p.width + 1).min(g.width) {
            if covered[z * g.width + x] {
                occupied |= 1 << ((x + 1 - p.column) + (z + 1 - p.row) * 6);
            }
        }
    }
    Some(crate::understory::Plot {
        bounds: [
            west,
            west + p.width as f32 * g.tile_width,
            north,
            north + p.height as f32 * g.tile_height,
        ],
        cells: [p.width as u8, p.height as u8],
        occupied,
    })
}

pub(super) fn append_tree(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    map: &str,
    placement: TreePlacement,
    claimed: &mut [bool],
    map_origin: [i32; 2],
) -> bool {
    let Some(grove) = claim_grove(
        mesh, cells, shapes, geometry, map, placement, claimed, map_origin,
    ) else {
        return false;
    };
    grove.append(mesh);
    true
}

/// Retain source placement parameters while the rest of the terrain establishes
/// bank claims. Runtime construction expands one complete grove at a time.
#[derive(Clone)]
pub(super) struct GroveRecipe {
    pub(super) family: crate::foliage::GroveFamily,
    pub(super) bounds: [f32; 4],
    pub(super) base_height: f32,
    pub(super) tile_height: f32,
    pub(super) coordinates: [i32; 2],
    pub(super) neighbors: [bool; 4],
    pub(super) understory_bounds: Option<crate::understory::Plot>,
    pub(super) coverage_fade: bool,
}
impl GroveRecipe {
    pub(super) fn coordinates_for_trace(&self) -> [i32; 2] {
        self.coordinates
    }
    pub(super) fn conservative_bounds(&self) -> (bevy::prelude::Vec3, bevy::prelude::Vec3) {
        let [w, e, n, s] = self.bounds;
        let spacing = (e - w).min(s - n);
        let understory_margin = (self.tile_height * 0.5 - spacing * 0.2).max(0.);
        let margin = if self.family == crate::foliage::GroveFamily::ParkBroadleaf {
            spacing * 2.0 + self.tile_height * 0.125
        } else if self.family != crate::foliage::GroveFamily::AncientForest {
            // Pine generation proportionally fits every crown vertex
            // inside a 0.75-spacing margin. Keep the understory bound
            // and allow the bank lip's <= 0.113-tile recession as well.
            (spacing * 0.75 + self.tile_height * 0.125).max(understory_margin)
        } else {
            (e - w).max(s - n) * 2.
        };
        let mut low =
            bevy::prelude::Vec3::new(w - margin, self.base_height - self.tile_height, n - margin);
        let mut high = bevy::prelude::Vec3::new(
            e + margin,
            self.base_height
                + self.tile_height
                    * if self.family == crate::foliage::GroveFamily::AncientForest {
                        30.
                    } else {
                        18.
                    },
            s + margin,
        );
        if let Some(plot) = self.understory_bounds {
            let [west, east, north, south] = plot.bounds;
            let width = (east - west) / plot.cells[0] as f32;
            let depth = (south - north) / plot.cells[1] as f32;
            low.x = low.x.min(west - width);
            low.z = low.z.min(north - depth);
            high.x = high.x.max(east + width);
            high.z = high.z.max(south + depth);
        }
        (low, high)
    }
    pub(super) fn prepare_shared(self) -> Vec<crate::occluder_fade::PreparedGroup> {
        let coverage_fade = self.coverage_fade;
        let mut mesh = TerrainMeshData::default();
        self.append(&mut mesh);
        let mut groups = crate::shared_groves::prepare_surface(mesh.solid);
        crate::occluder_fade::use_foliage_reveal(&mut groups, coverage_fade);
        groups
    }
    pub(super) fn prepare_instanced(
        self,
        library: &crate::forest_instances::Library,
    ) -> Vec<crate::occluder_fade::PreparedGroup> {
        let mut groups = library.prepare_with_ground(
            self.bounds,
            self.base_height,
            self.tile_height,
            self.coordinates,
            self.neighbors,
            self.family,
            self.understory_bounds,
        );
        crate::occluder_fade::use_foliage_reveal(&mut groups, self.coverage_fade);
        groups
    }
    pub(super) fn on_terrace(
        mut self,
        edges: &[crystal_render_api::VisualJumpLedge],
        g: &GridGeometry,
        origin: [i32; 2],
        datum: Option<&crystal_render_api::VisualTerraceDatum>,
    ) -> Self {
        let [w, e, n, s] = self.bounds;
        let field = super::terraces::Field::new(edges, g, origin);
        let field = if matches!(
            self.family,
            crate::foliage::GroveFamily::KantoDeciduous
                | crate::foliage::GroveFamily::Minnesota { kanto: true, .. }
        ) {
            field.with_kanto_levels()
        } else {
            field
        };
        self.base_height += field
            .with_datum(datum)
            .height(bevy::prelude::Vec2::new((w + e) * 0.5, (n + s) * 0.5));
        self
    }
    pub(super) fn append(self, mesh: &mut TerrainMeshData) {
        crate::foliage::append_family_canopy(
            mesh,
            self.bounds,
            self.base_height,
            self.tile_height,
            self.coordinates,
            self.neighbors,
            self.family,
        );
        if let Some(bounds) = self.understory_bounds {
            let first = mesh.solid.positions.len();
            crate::understory::append(
                &mut mesh.solid,
                bounds,
                self.base_height,
                self.tile_height,
                self.coordinates,
                self.family,
            );
            mesh.solid
                .cutaway_ranges
                .push(first..mesh.solid.positions.len());
        }
    }
}

// The seven native mixed compact conifer/path plots beside the Iron
// Descent mine are projected to the existing small-tree drawing. Require
// the original exact map-local anchors as well as the complete phase pair.
fn iron_mine_verge_crown(map:&str,p:[i32;2],s:&VisualTileSource,snow:bool)->Option<(crate::foliage::GroveFamily,f32)> {
    use crate::foliage::{GroveFamily,Tree};
    if map!="MnR10C00R00" || s.tileset_id.as_ref()!="johto" || s.tile_index!=0x1e
        || s.subtile_column!=p[0].rem_euclid(4) as u8 || s.subtile_row!=p[1].rem_euclid(4) as u8 {return None;}
    let expected=match p {
        [88|90,16]|[92|94,16]=>0x5d,
        [90,20|22|28|30]=>0x62,
        [90,24]=>0x3d,
        [92,20|22]=>0x60,
        [92,24]=>0x3c,
        _=>return None,
    };
    if s.metatile_id!=expected{return None;}
    let clear=Tree::ScreenSpruce;
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},0.62))
}

#[cfg(test)]
#[test]
fn iron_mixed_mine_conifers_keep_exact_anchor_and_evergreen_identity() {
    use crate::foliage::{GroveFamily,Tree};
    let mut count=0;
    for y in 16..32 {for x in 88..96 {
        for b in [0x5d,0x62,0x3d,0x60,0x3c] {
            let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:b,subtile_column:(x%4) as u8,subtile_row:(y%4) as u8,tile_index:0x1e};
            if let Some(v)=iron_mine_verge_crown("MnR10C00R00",[x,y],&s,false) {
                assert_eq!(v,(GroveFamily::Minnesota{tree:Tree::ScreenSpruce,kanto:false},0.62));
                assert_eq!(iron_mine_verge_crown("MnR10C00R00",[x,y],&s,true),Some((GroveFamily::Minnesota{tree:Tree::ScreenSpruce.winter_form(),kanto:false},0.62)));
                s.tile_index=0x3e;
                assert!(iron_mine_verge_crown("MnR10C00R00",[x,y],&s,false).is_none());
                count+=1;
            }
        }
    }}
    assert_eq!(count,12);
}
// Complete exact western mixed crowns only. The adjoining clipped lower
// fragments deliberately retain native art rather than invented trunks.
fn iron_mine_left_crown(map:&str,p:[i32;2],s:&VisualTileSource,height:usize,snow:bool)->Option<(crate::foliage::GroveFamily,f32)> {
    use crate::foliage::{GroveFamily,Tree};
    if map!="MnR10C00R00" || s.tileset_id.as_ref()!="johto" || s.tile_index!=0x1e
        || s.subtile_column!=p[0].rem_euclid(4) as u8 || s.subtile_row!=0 {return None;}
    let scale=match (p,s.metatile_id,height){
        ([20,8]|[40,12]|[38,12]|[40,16]|[54,8],5,4)=>0.86,
        ([40|42,8],0x5d,2)=>0.62,
        _=>return None,
    };
    let clear=Tree::ScreenSpruce;
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale))
}
#[cfg(test)]
#[test]
fn iron_left_verge_exact_tall_and_short_conifers_keep_species() {
    use crate::foliage::{GroveFamily,Tree};
    let mut count=0;
    for y in 0..32 {for x in 0..64 {for (block,height) in [(5,4),(0x5d,2)]{
        let mut s=VisualTileSource{tileset_id:"johto".into(),metatile_id:block,subtile_column:(x%4) as u8,subtile_row:0,tile_index:0x1e};
        if let Some((family,scale))=iron_mine_left_crown("MnR10C00R00",[x,y],&s,height,false) {
            assert_eq!(family,GroveFamily::Minnesota{tree:Tree::ScreenSpruce,kanto:false});
            assert_eq!(iron_mine_left_crown("MnR10C00R00",[x,y],&s,height,true),Some((GroveFamily::Minnesota{tree:Tree::ScreenSpruce.winter_form(),kanto:false},scale)));
            assert!(iron_mine_left_crown("MnR10C01R00",[x,y],&s,height,true).is_none());
            s.tile_index=0x2e;assert!(iron_mine_left_crown("MnR10C00R00",[x,y],&s,height,false).is_none());count+=1;
        }
    }}}
    assert_eq!(count,7);
}
fn shiner_native_crown(map:&str,coordinates:[i32;2],source:&crystal_render_api::VisualTileSource,height:usize,snow:bool)
    ->Option<(crate::foliage::GroveFamily,f32)> {
    use crate::foliage::{GroveFamily,Tree};
    if height!=4 || source.tileset_id.as_ref()!="johto" || source.metatile_id!=5
        || source.tile_index!=0x1e || source.subtile_row!=0
        || source.subtile_column!=coordinates[0].rem_euclid(4) as u8 {return None;}
    let h=crystal_core::northstar::tree_seasons::shiner::half_at(map,coordinates[0],coordinates[1])?;
    let (clear,scale)=if h.hardwood {(Tree::Oak,if h.short{0.64}else{0.85})}
        else {(Tree::ScreenSpruce,if h.short{0.76}else{1.0})};
    Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale))
}

/// The Device Works frontage is a low spruce screen in the original city
/// drawing, not a riverside orchard. Keep every authenticated tree footprint
/// and ground/collision owner while restoring the building's name sightline.
fn device_works_pine_screen(
    map: &str,
    coordinates: [i32; 2],
    source: &crystal_render_api::VisualTileSource,
    height: usize,
    snow: bool,
) -> Option<(crate::foliage::GroveFamily, f32)> {
    use crate::foliage::{GroveFamily, Tree};
    let [x, z] = coordinates;
    if map != "MnMinneapolis" || source.tileset_id.as_ref() != "johto"
        || source.metatile_id != 5 || source.tile_index != 0x1e || height != 4
    {
        return None;
    }
    let scale = if (4..12).contains(&x) && (104..108).contains(&z) {
        0.50
    } else if ((0..4).contains(&x) && (96..108).contains(&z))
        || ((4..16).contains(&x) && (108..112).contains(&z))
    {
        0.61
    } else {
        return None;
    };
    let clear = if x.rem_euclid(4)==0 {Tree::AtlasSpruce} else {Tree::AtlasCedar};
    let tree=if snow {clear.winter_form()} else {clear};
    Some((GroveFamily::Minnesota { tree, kanto: false }, scale))
}
pub(super) fn claim_grove(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    map: &str,
    placement: TreePlacement,
    claimed: &mut [bool],
    map_origin: [i32; 2],
) -> Option<GroveRecipe> {
    let Some(ground) = modeled_tree_ground(map, cells, shapes, geometry, placement) else {
        return None;
    };
    if (0..placement.height).any(|y| {
        (0..placement.width)
            .any(|x| claimed[(placement.row + y) * geometry.width + placement.column + x])
    }) {
        return None;
    }
    let ground_start = mesh.textured.positions.len();
    append_ground(
        mesh,
        cells,
        shapes,
        geometry,
        placement.column,
        placement.row,
        placement.width,
        placement.height,
        ground,
        claimed,
    );
    // A borrowed atlas cell supplies paint, not the elevation of this plot.
    // In a connected halo its first lawn sample may live on a raised bank.
    for p in &mut mesh.textured.positions[ground_start..] {
        p[1] = placement.base_height;
    }
    let (west, _, north, _) = geometry.bounds(placement.column, placement.row);
    let width = placement.width as f32 * geometry.tile_width;
    let south = north + placement.height as f32 * geometry.tile_height;
    let depth = width.min(placement.height as f32 * geometry.tile_height);
    let coordinates = [
        map_origin[0] + placement.column as i32,
        map_origin[1] + placement.row as i32,
    ];
    let source = &cells[placement.row * geometry.width + placement.column].source;
    let small_forest =
        source.tileset_id.as_ref() == "forest" && placement.width == 2 && placement.height == 2;
    let neighbors = if small_forest {
        [false; 4]
    } else {
        grove_neighbors(mesh, cells, geometry, map, placement)
    };
    let mut family = crate::foliage::GroveFamily::from_drawing(
        source.tileset_id.as_ref(),
        placement.width,
        placement.height,
    );
    if family == crate::foliage::GroveFamily::JohtoPine
        && crate::minnesota::snow_at(mesh.snow_ground, map, coordinates.map(|v| v as f32 + 1.)) >= 0.5
    {
        family = crate::foliage::GroveFamily::WinterPine;
    }
    mark_authored_rect(
        mesh,
        geometry,
        [
            placement.column,
            placement.row,
            placement.width,
            placement.height,
        ],
        family.label(),
    );
    let snowy=crate::minnesota::snow_at(mesh.snow_ground,map,coordinates.map(|v|v as f32+1.))>=0.5;
    let screening = super::lake_native_canopies::screen(map,coordinates,source,placement.width,placement.height,snowy)
        .or_else(||device_works_pine_screen(map, coordinates, source, placement.height,snowy))
        .or_else(||complete_mixed_tree(cells,geometry,placement).then(||iron_mine_verge_crown(map,coordinates,source,snowy)).flatten())
        .or_else(||(placement.height==4 || complete_mixed_tree(cells,geometry,placement)).then(||iron_mine_left_crown(map,coordinates,source,placement.height,snowy)).flatten())
        .or_else(||super::route19_native_headbutt::tall(map,coordinates,source,placement.width,placement.height,snowy))
        .or_else(||complete_mixed_tree(cells,geometry,placement).then(||super::route19_native_headbutt::screen(map,coordinates,source,placement.width,placement.height,snowy)).flatten())
        .or_else(||super::mankato_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||super::metro_south_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||super::shore_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||super::boreal_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||shiner_native_crown(map,coordinates,source,placement.height,snowy))
        .or_else(||super::moorhead_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||super::boundary_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(||complete_mixed_tree(cells,geometry,placement).then(||super::winona_native_canopies::compact_headbutt(map,coordinates,source,placement.width,placement.height,snowy)).flatten())
        .or_else(||super::winona_native_canopies::screen(map,coordinates,source,placement.height,snowy))
        .or_else(|| {
            // The exact private 2x4 Route 2 crown has already passed the
            // native complete tree + local terrain guard above. Tractor
            // and sales-house source glyphs never receive this donor.
            (map=="MnR02C00R00" && placement.width==2 && placement.height==4
                && source.tileset_id.as_ref()=="johto" && source.metatile_id==5
                && source.tile_index==0x1e).then(||{
                    let clear=crate::foliage::Tree::orchard([coordinates[0],coordinates[1]+2]);
                    let tree=if snowy{clear.winter_form()}else{clear};
                    (crate::foliage::GroveFamily::Minnesota{tree,kanto:false},0.79)
                })
        });
    Some(GroveRecipe {
        family: screening
            .map(|v| v.0)
            .unwrap_or_else(|| family.regional_ground(map, coordinates, mesh.snow_ground))
            .at_stage(mesh.canopy_stage),
        bounds: [west, west + width, south - depth, south],
        base_height: placement.base_height,
        tile_height: geometry.tile_height
            * if let Some((_, scale)) = screening { scale } else if small_forest || complete_mixed_tree(cells, geometry, placement) {
                if crate::minnesota::outdoors(map) {
                    0.74
                } else {
                    0.5
                }
            } else {
                1.
            },
        coordinates,
        neighbors,
        understory_bounds: grove_understory_bounds(mesh, map, cells, geometry, placement),
        coverage_fade: true,
    })
}

#[allow(clippy::too_many_arguments)]
fn append_ground(
    mesh: &mut TerrainMeshData,
    _cells: &[&VisualTile],
    shapes: &[CellShape],
    geometry: &GridGeometry,
    column: usize,
    row: usize,
    width: usize,
    height: usize,
    ground: usize,
    claimed: &mut [bool],
) {
    for y in row..row + height {
        for x in column..column + width {
            let (west, east, north, south) = geometry.bounds(x, y);
            append_top(
                &mut mesh.textured,
                [west, east, north, south],
                shapes[ground].surface_height(geometry.tile_height),
                geometry.uv(ground % geometry.width, ground / geometry.width),
            );
            claimed[y * geometry.width + x] = true;
        }
    }
}

pub(super) fn append_flower(
    target: &mut SurfaceMeshData,
    map: &str,
    tile: &VisualTile,
    geometry: &GridGeometry,
    base_height: f32,
) -> bool {
    if !supports_map(map)
        || tile.source.tileset_id.as_ref() != "johto"
        || tile.source.metatile_id != 0x04
        || !matches!(
            (tile.source.subtile_column, tile.source.subtile_row),
            (1, 1) | (3, 1) | (0, 2) | (2, 2)
        )
        || crate::flower::flower_shape(&tile.source).is_none()
    {
        return false;
    }
    let start = target.positions.len();
    let (west, east, north, south) = geometry.bounds(tile.column as usize, tile.row as usize);
    let flowers = model(ModelKind::Flowers);
    flowers.append_fitted(
        target,
        [
            west + geometry.tile_width * 0.08,
            east - geometry.tile_width * 0.08,
            north + geometry.tile_height * 0.08,
            south - geometry.tile_height * 0.08,
        ],
        base_height,
        geometry.tile_height * 0.65 / (flowers.max[1] - flowers.min[1]),
        None,
    );
    crate::flower::mark_sway(target, start, base_height);
    true
}

/// A modeled tree's ground replaces its original hull. Preserve the land's
/// exposed water contact even though ordinary exposed-side meshing skips it.
pub(super) fn append_grove_water_contacts(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
) {
    let bottom = CellShape::Water.surface_height(g.tile_height);
    for (i, tile) in cells.iter().enumerate() {
        if !matches!(
            mesh.authored_cells.get(i).copied().flatten(),
            Some(
                "johto/tree"
                    | "johto/small_tree"
                    | "forest/ancient_tree"
                    | "world-exterior/kanto_canopy"
                    | "world-exterior/park_tree"
            )
        ) || mesh.footing_heights.get(i).is_none_or(|h| h.abs() > 0.001)
            || !matches!(
                tile.source.tileset_id.as_ref(),
                "johto" | "johto_modern" | "kanto" | "forest" | "park" | "battle_tower_outside"
            )
        {
            continue;
        }
        let x = i % g.width;
        let y = i / g.width;
        let (w, e, n, s) = g.bounds(x, y);
        for direction in Direction::ALL {
            let (dx, dy) = direction.offset();
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 || nx >= g.width as isize || ny >= g.height as isize {
                continue;
            }
            let neighbor = &cells[ny as usize * g.width + nx as usize].source;
            if neighbor.tileset_id != tile.source.tileset_id
                || !matches!(shape_for_source(neighbor), CellShape::Water)
            {
                continue;
            }
            let (p, normal) = match direction {
                Direction::North => (
                    [[w, bottom, n], [w, 0., n], [e, 0., n], [e, bottom, n]],
                    [0., 0., -1.],
                ),
                Direction::South => (
                    [[e, bottom, s], [e, 0., s], [w, 0., s], [w, bottom, s]],
                    [0., 0., 1.],
                ),
                Direction::West => (
                    [[w, bottom, s], [w, 0., s], [w, 0., n], [w, bottom, n]],
                    [-1., 0., 0.],
                ),
                Direction::East => (
                    [[e, bottom, n], [e, 0., n], [e, 0., s], [e, bottom, s]],
                    [1., 0., 0.],
                ),
            };
            // Reuse the same mineral wall and pigment as native shoreline
            // terrain. Its perimeter stays fixed to the existing floor/water.
            let append = if matches!(
                tile.source.tileset_id.as_ref(),
                "johto" | "johto_modern" | "kanto"
            ) {
                ledge_finish::append_natural_bank
            } else if tile.source.tileset_id.as_ref() == "forest" {
                ledge_finish::append_unpainted_shore
            } else {
                ledge_finish::append_shore
            };
            append(
                &mut mesh.solid,
                p,
                normal,
                g,
                origin,
                [[0.51, 0.43, 0.29], [0.29, 0.27, 0.20]],
            );
        }
    }
}

/// Original folded-blade tuft, emitted only for the verified complete Johto
/// grass-cell identity. It changes presentation, never encounter/collision data.
pub(super) fn grass_source(source: &VisualTileSource) -> bool {
    source.tileset_id.as_ref() == "johto"
        && source.metatile_id == 0x03
        && source.tile_index == 0x04
        && source.subtile_column < 4
        && source.subtile_row < 4
}

#[cfg(test)]
pub(super) fn append_grass(
    target: &mut SurfaceMeshData,
    map: &str,
    tile: &VisualTile,
    geometry: &GridGeometry,
    base_height: f32,
    map_origin: [i32; 2],
) -> bool {
    append_connected_grass(
        target,
        map,
        tile,
        geometry,
        base_height,
        map_origin,
        [false; 4],
    )
}

pub(super) fn append_connected_grass(
    target: &mut SurfaceMeshData,
    map: &str,
    tile: &VisualTile,
    geometry: &GridGeometry,
    base_height: f32,
    map_origin: [i32; 2],
    joined: [bool; 4],
) -> bool {
    if !supports_map(map) || !grass_source(&tile.source) {
        return false;
    }
    let (w, e, n, s) = geometry.bounds(tile.column as usize, tile.row as usize);
    let kind = crate::grass_blades::PatchKind::meadow_for_overworld(map);
    crate::grass_blades::append_styled_patch(
        target,
        [w, e, n, s],
        base_height,
        kind.overworld_height(geometry.tile_height, map),
        [
            map_origin[0] + tile.column as i32,
            map_origin[1] + tile.row as i32,
        ],
        !foliage_lod(geometry, (w + e) * 0.5, (n + s) * 0.5, 10.0),
        joined,
        kind,
    );
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroundMaterial {
    Lawn,
    Path,
    Water,
    Shore,
    Bank,
    Pavers,
    Stone,
    Ice,
}

// The tower's plain native forecourt is architectural paving, while its
// separate ochre brick approach and lawn retain their own source identities.
fn tower_courtyard_source(s: &VisualTileSource) -> bool {
    s.tileset_id.as_ref() == "battle_tower_outside"
        && s.subtile_column < 4
        && s.subtile_row < 4
        && (s.tile_index == 0x06
            || s.tile_index == 0
                && s.subtile_row < 2
                && match s.metatile_id {
                    0x2d | 0x2f => s.subtile_column >= 2,
                    0x0c => true,
                    0x0d => s.subtile_column < 2,
                    _ => false,
                })
}

/// The alternating native speckles are one sand field, never masonry.
/// The southeast quadrant of $79 is a separate prop, including cropped views.
fn kanto_sand_material(source: &VisualTileSource) -> Option<GroundMaterial> {
    let x = source.subtile_column;
    let y = source.subtile_row;
    if source.tileset_id.as_ref() != "kanto"
        || x >= 4
        || y >= 4
        || (source.metatile_id == 0x79 && x >= 2 && y >= 2)
    {
        return None;
    }
    let expected = if (x + y) % 2 == 0 { 0x30 } else { 0x39 };
    (matches!(source.metatile_id, 0x79 | 0x7b) && source.tile_index == expected)
        .then_some(GroundMaterial::Path)
}

/// A bit is one source cell in a native 4x4 metatile, in row-major order.
/// Masks deliberately omit prop, stair, wall and lettering cells.
fn source_cell_in_mask(source: &VisualTileSource, mask: u16) -> bool {
    source.subtile_column < 4
        && source.subtile_row < 4
        && mask & (1 << (source.subtile_row * 4 + source.subtile_column)) != 0
}

pub(super) fn ice_path_ground_material(source: &VisualTileSource) -> Option<GroundMaterial> {
    if source.tile_index == 0x12 {
        let (x, y) = (source.subtile_column, source.subtile_row);
        let native_grain = match source.metatile_id {
            0x10 => matches!((x, y), (3, 1) | (1, 3)),
            0x12 => matches!((x, y), (0, 0) | (3, 0)),
            0x37 => matches!((x, y), (1, 2) | (1, 3)),
            0x38 => matches!((x, y), (0, 2) | (1, 3)),
            _ => false,
        };
        return native_grain.then_some(GroundMaterial::Stone);
    }
    // The fifth dotted ground variation appears at these exact native
    // positions. It is grain beneath props and openings, not another prop.
    if source.tile_index == 0xab {
        let phase = match source.metatile_id {
            0x07 => Some((1, 0)),
            0x12 => Some((1, 1)),
            0x1a => Some((0, 3)),
            0x24 => Some((3, 2)),
            0x29 => Some((1, 3)),
            0x37 => Some((3, 1)),
            _ => None,
        };
        return (phase == Some((source.subtile_column, source.subtile_row)))
            .then_some(GroundMaterial::Stone);
    }
    // Each 2x2 pool quadrant has four distinct diagonal-highlight samples.
    // The mixed blocks replace exactly one quadrant with a separate boulder.
    if source.metatile_id == 0x44 && source.subtile_column == 0 && source.subtile_row < 4 {
        return (source.tile_index == 0x30 + u16::from(source.subtile_row % 2))
            .then_some(GroundMaterial::Ice);
    }
    let pool = match source.metatile_id {
        0x1f => 0xffff,
        // Voyageurs retains a narrow etched line on its western edge.
        0x44 => 0xeeee,
        0x2c => 0xffcc,
        0x2d => 0xccff,
        0x2e => 0xff33,
        0x2f => 0x33ff,
        _ => 0,
    };
    if source_cell_in_mask(source, pool) {
        let expected =
            0xc6 + u16::from(source.subtile_column % 2) + u16::from(source.subtile_row % 2) * 0x10;
        return (source.tile_index == expected).then_some(GroundMaterial::Ice);
    }
    // Exact locations of the four plain ground samples: rock grain $19 and
    // dotted variations $9a/$9b/$aa. Dark rock fragments, ladders, entrances,
    // and the Hall of Fame atlas reuse remain source art.
    let masks: [u16; 4] = match source.metatile_id {
        0x02 => [0x6ed2, 0x812d, 0x0000, 0x1000],
        0x03 => [0x236c, 0x1093, 0x0000, 0x0000],
        0x04 => [0x0000, 0xc4c0, 0x0800, 0x0000],
        0x05 => [0x0000, 0x8df0, 0x4200, 0x3000],
        0x06 => [0x0000, 0x3330, 0x0000, 0x0000],
        0x07 => [0x2370, 0x1001, 0x0084, 0x0008],
        0x08 => [0x0000, 0x4cc4, 0x8008, 0x0000],
        0x09 => [0x8660, 0x5088, 0x0800, 0x2117],
        0x0a => [0x0000, 0x3233, 0x0100, 0x0000],
        0x0c => [0x0000, 0x00c4, 0x0008, 0x0000],
        0x0d => [0x0000, 0x00ff, 0x0000, 0x0000],
        0x0e => [0x0000, 0x0032, 0x0001, 0x0000],
        0x10 => [0x0000, 0x113f, 0x0240, 0x0000],
        0x11 => [0x0000, 0x88cf, 0x0010, 0x4420],
        0x12 => [0x0000, 0x0000, 0x00d2, 0x0004],
        0x13 => [0x0000, 0x0001, 0x0092, 0x0048],
        0x14 => [0x8800, 0x0000, 0x0400, 0x4000],
        0x15 => [0xd300, 0x0c00, 0x0000, 0x2000],
        0x16 => [0x3100, 0x0200, 0x0000, 0x0000],
        0x17 => [0xc421, 0x0846, 0x0000, 0x0098],
        0x18 => [0x8cc4, 0x0008, 0x0000, 0x4000],
        0x1a => [0x2222, 0x0000, 0x0010, 0x0101],
        0x1b => [0x0622, 0xc811, 0x3000, 0x0100],
        0x1c => [0x0080, 0x0040, 0x0000, 0x000c],
        0x1d => [0x0073, 0x0000, 0x008c, 0x0000],
        0x1e => [0x0001, 0x0000, 0x0002, 0x0030],
        0x20 => [0xaec8, 0x0004, 0x0000, 0x5100],
        0x21 => [0xc431, 0x0000, 0x0006, 0x08c8],
        0x22 => [0xb532, 0x0000, 0x0800, 0x4201],
        0x23 => [0x31e6, 0x0000, 0x0201, 0x0018],
        0x24 => [0x0084, 0x0022, 0x0200, 0x0448],
        0x25 => [0x0037, 0x0000, 0x0e00, 0x01c8],
        0x26 => [0x0012, 0x0000, 0x0541, 0x0224],
        0x27 => [0x4eae, 0x0000, 0x0000, 0xa040],
        0x28 => [0x2010, 0x0120, 0x4447, 0x1200],
        0x29 => [0x4fd6, 0x0009, 0x8020, 0x1000],
        0x2a => [0x0020, 0x0000, 0xffc0, 0x0010],
        0x37 => [0x0040, 0x0000, 0x001f, 0x1120],
        0x38 => [0x0220, 0x0008, 0x0005, 0x10d2],
        0x39 => [0x0000, 0x00cc, 0x0000, 0x0000],
        0x3a => [0x0000, 0x0033, 0x0000, 0x0000],
        0x3e => [0x0000, 0x00ef, 0x0010, 0x0000],
        0x46 => [0x0000, 0x00ff, 0x0000, 0x0000],
        _ => return None,
    };
    let mask = match source.tile_index {
        0x19 => masks[0],
        0x9a => masks[1],
        0x9b => masks[2],
        0xaa => masks[3],
        _ => return None,
    };
    source_cell_in_mask(source, mask).then_some(GroundMaterial::Stone)
}

fn port_water_source(source: &VisualTileSource) -> bool {
    // Water-only cells from the native quay, ship and gym blocks. In
    // particular, the four bollard tiles never become water or pavement.
    let mask = match source.metatile_id {
        0x02 => 0xcccc,
        0x03 => 0x3333,
        0x05 => 0xcc00,
        0x06 => 0xff00,
        0x07 => 0x3300,
        0x08 => 0xfff0,
        0x09 => 0xcccc,
        0x0a => 0xffff,
        0x0b => 0x3333,
        0x0c => 0x00ff,
        0x0d => 0x00cc,
        0x0e => 0x00ff,
        0x0f => 0x0033,
        0x10 => 0x7777,
        0x12 => 0xeeee,
        0x13 => 0x3333,
        0x14 => 0x3330,
        0x15 => 0xfff0,
        0x16 => 0x7770,
        0x17 => 0x0033,
        0x18 => 0x00ff,
        0x19 => 0x0033,
        0x1a => 0x000f,
        0x1b => 0x88ef,
        0x1c => 0xf100,
        0x1d => 0xf000,
        0x1e => 0xf000,
        0x1f => 0xfec8,
        0x20 => 0x3300,
        0x22 => 0xcc00,
        0x23 => 0x3300,
        0x24 => 0xff00,
        0x25 => 0xff00,
        0x27 => 0xf000,
        0x28 => 0xc000,
        0x29 => 0x3000,
        0x2c => 0x00cc,
        0x2d => 0x0033,
        0x2e => 0xcccc,
        0x2f => 0x3333,
        0x30 => 0xff00,
        0x34 => 0xccc0,
        0x36 => 0xfff0,
        0x37 => 0xccc0,
        0x38 => 0x3330,
        0x39 => 0x00f0,
        _ => return false,
    };
    source.tile_index == 0x14 && source_cell_in_mask(source, mask)
}

// Modern routes alternate a blank path cell with sparse speckles. Tile00 is
// also the unknown/empty atlas slot, so only native ground phases may join
// the earth finish. Fence/wall phases and the all-blank block stay untouched.
fn modern_quiet_path(source: &VisualTileSource) -> bool {
    if source.tileset_id.as_ref() != "johto_modern" || source.tile_index != 0 {
        return false;
    }
    let mask = match source.metatile_id {
        0x07 => 0xfbef,
        0x0b => 0xc8cc,
        0x0c | 0x0d => 0x00ef,
        0x0e => 0x3323,
        0x3e => 0xfb23,
        _ => return false,
    };
    source_cell_in_mask(source, mask)
}

/// The atlas sample, not an object's plot, identifies the exposed ground under
/// a modeled tree, house, sign or flower. Unknown art stays untouched.
pub(super) fn ground_material(source: &VisualTileSource) -> Option<GroundMaterial> {
    if source.tileset_id.as_ref() == crystal_render_api::WOODLAND_CLUE {
        return Some(if matches!(source.metatile_id, 0x81 | 0x84 | 0x85) {
            GroundMaterial::Path
        } else {
            GroundMaterial::Lawn
        });
    }
    if matches!(
        source.tileset_id.as_ref(),
        crystal_render_api::SHELL_RIDGE | crystal_render_api::FIELD_EARTH
    ) {
        return Some(GroundMaterial::Path);
    }
    // Authenticated private Minnesota banks otherwise fall through to a raw
    // 8px atlas stretched over the 3D ground. These exact FLOOR phases have
    // native plain ground art; never derive them from a guessed bank prefix.
    if let Some(material) = northstar_native_ground::material(source)
        && matches!(shape_for_source(source), CellShape::Flat | CellShape::PlaneAt { height: 0.0 })
    {
        return Some(material);
    }
    if source.tileset_id.as_ref() == "mn_live_water"
        || super::headwaters_crossings::water_source(source)
        || super::north_shore_life::source(source)
        || crate::minnesota::rapids(source)
        || crate::minnesota::kettle_channel(source)
    {
        return Some(GroundMaterial::Water);
    }
    let tileset = source.tileset_id.as_ref();
    if tileset=="mn_live_ice" {return Some(GroundMaterial::Ice);}
    if !matches!(
        tileset,
        "johto"
            | "johto_modern"
            | "kanto"
            | "forest"
            | "park"
            | "battle_tower_outside"
            | "cave"
            | "dark_cave"
            | "ice_path"
            | "port"
    ) {
        return None;
    }
    match shape_for_source(source) {
        CellShape::Flat | CellShape::PlaneAt { height: 0.0 } => {
            match (tileset, source.tile_index) {
                ("battle_tower_outside",_) if tower_courtyard_source(source) => Some(GroundMaterial::Pavers),
                ("kanto", _) if matches!(source.metatile_id, 0x79 | 0x7b) => {
                    kanto_sand_material(source)
                }
                ("ice_path", _) => ice_path_ground_material(source),
                ("johto" | "johto_modern" | "forest" | "battle_tower_outside", 0x05)
                | ("kanto", 0x2c)
                | ("park", 0x01) => Some(GroundMaterial::Lawn),
                ("johto_modern",0x00) if modern_quiet_path(source) => Some(GroundMaterial::Path),
                ("johto" | "johto_modern" | "battle_tower_outside", 0x06)
                // Kanto's quiet path alternates blank $23 and speckled $39.
                // Both samples are the same ground; finishing only the
                // speckles leaves pale source-cell patches across the path.
                | ("kanto", 0x0d | 0x23 | 0x39) => Some(GroundMaterial::Path),
                ("johto_modern", 0x2f) if matches!(source.metatile_id, 0x06 | 0x66 | 0x77) => {
                    Some(GroundMaterial::Pavers)
                }
                ("park", _) if crate::park::masonry_ground(source) => Some(GroundMaterial::Pavers),
                ("cave" | "dark_cave", 0x16) => Some(GroundMaterial::Stone),
                _ => None,
            }
        }
        CellShape::Water if tileset == "port" => {
            port_water_source(source).then_some(GroundMaterial::Water)
        }
        CellShape::Water => Some(GroundMaterial::Water),
        CellShape::ShoreBand => Some(GroundMaterial::Shore),
        _ => None,
    }
}

pub(super) fn cell_at(geometry: &GridGeometry, x: f32, z: f32) -> Option<usize> {
    let column = ((x - geometry.origin_x) / geometry.tile_width).floor();
    let row = ((z - geometry.origin_z) / geometry.tile_height).floor();
    (column >= 0.0 && row >= 0.0 && column < geometry.width as f32 && row < geometry.height as f32)
        .then_some(row as usize * geometry.width + column as usize)
}

pub(super) fn lattice(x: i32, z: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x8da6_b343) ^ (z as u32).wrapping_mul(0xd816_3841);
    n ^= n >> 13;
    n = n.wrapping_mul(0xcb1a_b31f);
    (n & 0xffff) as f32 / 65535.0
}

/// Continuous, low-amplitude color fields avoid a noisy cell checkerboard.
/// This never displaces vertices or changes the authoritative walking datum.
pub(super) fn meadow_noise(x: f32, z: f32) -> f32 {
    let (ix, iz) = (x.floor() as i32, z.floor() as i32);
    let (tx, tz) = (x - x.floor(), z - z.floor());
    let (tx, tz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let a = lattice(ix, iz) * (1.0 - tx) + lattice(ix + 1, iz) * tx;
    let b = lattice(ix, iz + 1) * (1.0 - tx) + lattice(ix + 1, iz + 1) * tx;
    a * (1.0 - tz) + b * tz - 0.5
}

#[cfg(test)]
fn ground_color(material: GroundMaterial, p: [f32; 3], geometry: &GridGeometry) -> [f32; 4] {
    ground_color_with_path_palette(material, p, geometry, None)
}

fn ground_color_with_path_palette(
    material: GroundMaterial,
    p: [f32; 3],
    geometry: &GridGeometry,
    path_palette: Option<Palette>,
) -> [f32; 4] {
    let local = [p[0] / geometry.tile_width, p[2] / geometry.tile_height];
    let [x, z] = path_palette.map_or(local, |p| p.coordinates(local));
    let broad = meadow_noise(x / 5.0, z / 5.0);
    let fine = meadow_noise(x / 1.7, z / 1.7);
    let (mut base, variation) = match material {
        GroundMaterial::Lawn => ([0.24, 0.37, 0.105], broad * 0.19 + fine * 0.085),
        GroundMaterial::Path => ([0.68, 0.52, 0.31], broad * 0.195 + fine * 0.100),
        GroundMaterial::Water => ([0.095, 0.30, 0.32], broad * 0.036 + fine * 0.010),
        GroundMaterial::Shore => ([0.45, 0.46, 0.37], broad * 0.032 + fine * 0.024),
        GroundMaterial::Bank => ([0.39, 0.37, 0.29], broad * 0.035 + fine * 0.020),
        GroundMaterial::Pavers => ([0.53, 0.51, 0.45], broad * 0.035 + fine * 0.015),
        GroundMaterial::Stone => ([0.35, 0.36, 0.33], broad * 0.055 + fine * 0.020),
        GroundMaterial::Ice => ([0.38, 0.56, 0.61], broad * 0.040 + fine * 0.015),
    };
    if let Some(palette) = path_palette
        && matches!(
            material,
            GroundMaterial::Lawn | GroundMaterial::Path | GroundMaterial::Water
        )
    {
        base = palette.pigment(material, local, broad);
    }
    [
        (base[0] + variation).clamp(0.0, 1.0),
        (base[1] + variation).clamp(0.0, 1.0),
        (base[2] + variation).clamp(0.0, 1.0),
        1.0,
    ]
}

/// Share the exact outdoor lawn pigments/noise with a separately owned,
/// geometry-only railway verge. The input is the host owner's local 8px vertex.
pub(super) fn regional_lawn_vertex(map: &str, ground: Option<bool>, local: [f32; 2]) -> [f32; 4] {
    lawn_vertex(Palette::for_ground(map, ground), local)
}

/// Sample an already resolved lawn in map-local source cells.
fn lawn_vertex(palette: Option<Palette>, local: [f32; 2]) -> [f32; 4] {
    let [x, z] = palette.map_or(local, |p| p.coordinates(local));
    let broad = meadow_noise(x / 5., z / 5.);
    let fine = meadow_noise(x / 1.7, z / 1.7);
    let base = palette.map_or([0.24, 0.37, 0.105], |p| {
        p.pigment(GroundMaterial::Lawn, local, broad)
    });
    let variation = broad * 0.19 + fine * 0.085;
    let [r, g, b] = base.map(|channel| (channel + variation).clamp(0., 1.));
    [r, g, b, 1.]
}

/// The verified local path beneath a dimensional source object retains
/// the same native material palette and stable grain phase as its neighbors.
pub(super) fn regional_path_vertex(map:&str,ground:Option<bool>,[x,z]:[f32;2],g:&GridGeometry)->[f32;4] {
    ground_color_with_path_palette(GroundMaterial::Path,[x*g.tile_width,0.,z*g.tile_height],g,
        Palette::for_ground(map,ground))
}

pub(super) fn sampled_cell(uvs: &[[f32; 2]], geometry: &GridGeometry) -> Option<usize> {
    let u = uvs.iter().map(|uv| uv[0]).sum::<f32>() / uvs.len() as f32;
    let v = uvs.iter().map(|uv| uv[1]).sum::<f32>() / uvs.len() as f32;
    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
        return None;
    }
    Some(
        (v * geometry.height as f32) as usize * geometry.width
            + (u * geometry.width as f32) as usize,
    )
}

pub(super) fn shallow_bank_source(source: &VisualTileSource) -> bool {
    if !matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
        || source.subtile_column >= 4
        || source.subtile_row >= 4
    {
        return false;
    }
    let x = source.subtile_column;
    let y = source.subtile_row;
    let expected = match source.metatile_id {
        0x4b => {
            if y == 3 && x < 2 {
                0x4c
            } else {
                0x05
            }
        }
        0x4c | 0x4e => {
            if x == 0 {
                0x3b
            } else {
                if source.metatile_id == 0x4c {
                    0x06
                } else {
                    0x05
                }
            }
        }
        0x4d | 0x4f => {
            if x == 3 {
                0x3d
            } else {
                if source.metatile_id == 0x4d {
                    0x06
                } else {
                    0x05
                }
            }
        }
        0x50 | 0x52 => {
            if y == 3 {
                if x == 0 { 0x4b } else { 0x4c }
            } else if x == 0 {
                0x3b
            } else if source.metatile_id == 0x50 {
                0x06
            } else {
                0x05
            }
        }
        0x51 | 0x53 => {
            if y == 3 {
                if x == 3 { 0x4d } else { 0x4c }
            } else if x == 3 {
                0x3d
            } else if source.metatile_id == 0x51 {
                0x06
            } else {
                0x05
            }
        }
        0x56 => {
            if y == 3 {
                0x4c
            } else {
                0x06
            }
        }
        0x57 => {
            if y == 3 {
                0x4c
            } else {
                0x05
            }
        }
        0x5a => {
            if y == 3 && x < 2 {
                0x4c
            } else {
                0x06
            }
        }
        _ => return false,
    };
    source.tile_index == expected
}

/// Require the complete native jump-ledge drawing, including $2f's flat
/// eastern half. A clipped or changed block cannot authorize a bank finish.
fn complete_kanto_shallow_bank(index: usize, cells: &[&VisualTile], g: &GridGeometry) -> bool {
    let source = &cells[index].source;
    if source.tileset_id.as_ref() != "kanto"
        || !matches!(source.metatile_id, 0x07 | 0x1a | 0x2f | 0x42 | 0x58..=0x5c)
        || source.subtile_column >= 4
        || source.subtile_row >= 4
    {
        return false;
    }
    let Some(west) = (index % g.width).checked_sub(usize::from(source.subtile_column)) else {
        return false;
    };
    let Some(north) = (index / g.width).checked_sub(usize::from(source.subtile_row)) else {
        return false;
    };
    west + 4 <= g.width
        && north + 4 <= g.height
        && (0..4).all(|y| {
            (0..4).all(|x| {
                let candidate = &cells[(north + y) * g.width + west + x].source;
                let expected = if source.metatile_id == 0x5c {
                    if y < 3 {
                        0x39
                    } else {
                        [0x04, 0x04, 0x36, 0x37][x]
                    }
                } else if source.metatile_id == 0x42 {
                    if x < 2 {
                        if y == 3 { [0x37, 0x34][x] } else { 0x2c }
                    } else if y % 2 == 0 {
                        [0x40, 0x41][x - 2]
                    } else {
                        [0x50, 0x51][x - 2]
                    }
                } else if matches!(source.metatile_id, 0x58..=0x5b) {
                    let west = matches!(source.metatile_id, 0x58 | 0x5a);
                    let side = if west { x == 0 } else { x == 3 };
                    if matches!(source.metatile_id, 0x5a | 0x5b) && y == 3 {
                        if side {
                            if west { 0x36 } else { 0x34 }
                        } else {
                            0x37
                        }
                    } else if side {
                        if west { 0x27 } else { 0x24 }
                    } else {
                        0x2c
                    }
                } else if y < 3 {
                    if source.metatile_id == 0x1a {
                        0x39
                    } else {
                        0x2c
                    }
                } else if source.metatile_id == 0x2f {
                    [0x37, 0x34, 0x04, 0x04][x]
                } else {
                    0x37
                };
                candidate.tileset_id == source.tileset_id
                    && candidate.metatile_id == source.metatile_id
                    && usize::from(candidate.subtile_column) == x
                    && usize::from(candidate.subtile_row) == y
                    && candidate.tile_index == expected
            })
        })
}

/// Match the native bank mesher's complete cell quads and cropped face UVs.
/// Tops may borrow cap paint across a connected run; exposed sides sample the
/// authored $37/$34 front course (including the east/west fallback). Never
/// recolor a facade, partial/custom quad, deeper cliff, or claimed model cell.
fn kanto_shallow_bank_surface(
    positions: &[[f32; 3]],
    normal: [f32; 3],
    uvs: &[[f32; 2]],
    sample: usize,
    cells: &[&VisualTile],
    g: &GridGeometry,
    authored_cells: &[Option<&str>],
) -> Option<GroundMaterial> {
    if !complete_kanto_shallow_bank(sample, cells, g) {
        return None;
    }
    let center = positions.iter().fold([0.0; 3], |mut sum, p| {
        for a in 0..3 {
            sum[a] += p[a] * 0.25;
        }
        sum
    });
    let world = cell_at(
        g,
        center[0] - normal[0] * g.tile_width * 0.001,
        center[2] - normal[2] * g.tile_height * 0.001,
    )?;
    if !complete_kanto_shallow_bank(world, cells, g)
        || [world, sample]
            .into_iter()
            .any(|i| authored_cells.get(i).is_some_and(Option::is_some))
    {
        return None;
    }
    let height = g.tile_height * crate::profile::JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT;
    // The native bank also retains a flat source underlay beneath its front
    // course. Its old $37/$34 ink remained visible along the finished 3D lip.
    // Replace only this exact, complete bank-cell quad with its cap ground.
    if normal == [0., 1., 0.]
        && matches!(
            cells[sample].source.tile_index,
            0x37 | 0x34 | 0x36 | 0x27 | 0x24
        )
    {
        let (w, e, n, s) = g.bounds(world % g.width, world / g.width);
        let (u0, u1, v0, v1) = g.uv(sample % g.width, sample / g.width);
        if positions == [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]]
            && uvs == [[u0, v0], [u0, v1], [u1, v1], [u1, v0]]
            && shape_for_source(&cells[world].source).surface_height(g.tile_height) == height
        {
            return Some(if matches!(cells[world].source.metatile_id, 0x1a | 0x5c) {
                GroundMaterial::Path
            } else {
                GroundMaterial::Lawn
            });
        }
    }
    if shape_for_source(&cells[world].source).surface_height(g.tile_height) != height {
        return None;
    }
    let (w, e, n, s) = g.bounds(world % g.width, world / g.width);
    let (u0, u1, v0, v1) = g.uv(sample % g.width, sample / g.width);
    let tile = cells[sample].source.tile_index;
    if normal == [0.0, 1.0, 0.0] {
        // These are append_top_shaded's original vertices and UV order.
        return (positions
            == [
                [w, height, n],
                [w, height, s],
                [e, height, s],
                [e, height, n],
            ]
            && uvs == [[u0, v0], [u0, v1], [u1, v1], [u1, v0]]
            && (cells[sample].source.subtile_row < 3
                || matches!(cells[sample].source.metatile_id, 0x58 | 0x59)))
        .then_some(match tile {
            0x2c => GroundMaterial::Lawn,
            0x39 => GroundMaterial::Path,
            _ => return None,
        });
    }
    if !matches!(tile, 0x37 | 0x34 | 0x36 | 0x27 | 0x24)
        && !(matches!(tile, 0x2c | 0x39) && cells[sample].source.subtile_row < 3)
        && !(tile == 0x2c && matches!(cells[sample].source.metatile_id, 0x58..=0x5b))
    {
        return None;
    }
    // append_bank_run_side crops the one native course to JUMP_LEDGE_HEIGHT.
    let cv0 = v0 + (v1 - v0) * ((g.tile_height - height) / g.tile_height);
    let cv1 = v0 + (v1 - v0);
    let (expected_positions, expected_uvs) = match normal {
        [0.0, 0.0, 1.0] => (
            [[e, 0.0, s], [e, height, s], [w, height, s], [w, 0.0, s]],
            [[u1, cv1], [u1, cv0], [u0, cv0], [u0, cv1]],
        ),
        [0.0, 0.0, -1.0] => (
            [[w, 0.0, n], [w, height, n], [e, height, n], [e, 0.0, n]],
            [[u0, cv1], [u0, cv0], [u1, cv0], [u1, cv1]],
        ),
        [-1.0, 0.0, 0.0] => (
            [[w, 0.0, s], [w, height, s], [w, height, n], [w, 0.0, n]],
            [[u1, cv1], [u1, cv0], [u0, cv0], [u0, cv1]],
        ),
        [1.0, 0.0, 0.0] => (
            [[e, 0.0, n], [e, height, n], [e, height, s], [e, 0.0, s]],
            [[u0, cv1], [u0, cv0], [u1, cv0], [u1, cv1]],
        ),
        _ => return None,
    };
    (positions == expected_positions && uvs == expected_uvs).then_some(GroundMaterial::Bank)
}

/// A finish on the exact native shallow-bank surfaces, never a new cliff.
/// Explicit source blocks and their paint distinguish these low jumps from
/// doors, tower platforms, deep mountain faces and shoreline reuse.
fn shallow_bank_surface(
    positions: &[[f32; 3]],
    normal: [f32; 3],
    sample: &VisualTileSource,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<GroundMaterial> {
    if !matches!(sample.tileset_id.as_ref(), "johto" | "johto_modern") {
        return None;
    }
    let center = positions.iter().fold([0.0; 3], |mut sum, p| {
        for a in 0..3 {
            sum[a] += p[a] * 0.25;
        }
        sum
    });
    let index = cell_at(
        g,
        center[0] - normal[0] * g.tile_width * 0.001,
        center[2] - normal[2] * g.tile_height * 0.001,
    )?;
    let world = &cells[index].source;
    if !shallow_bank_source(world) {
        return None;
    }
    let shallow = matches!(world.metatile_id, 0x4b | 0x50..=0x53 | 0x56 | 0x57 | 0x5a);
    let flat_edge = matches!(world.metatile_id, 0x4e | 0x4f);
    if !shallow && !flat_edge {
        return None;
    }
    let maximum = g.tile_height * crate::profile::JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT;
    if positions
        .iter()
        .any(|p| p[1] < -0.001 || p[1] > maximum + 0.001)
    {
        return None;
    }
    let shape = shape_for_source(world);
    if normal[1] > 0.01
        && matches!(sample.tile_index, 0x05 | 0x06)
        && matches!(
            shape,
            CellShape::RaisedTop {
                solid: SolidKind::Bank,
                ..
            } | CellShape::LedgeBand { .. }
        )
    {
        return Some(if sample.tile_index == 0x05 {
            GroundMaterial::Lawn
        } else {
            GroundMaterial::Path
        });
    }
    if matches!(sample.tile_index, 0x3b | 0x3d | 0x4b | 0x4c | 0x4d)
        && sample.metatile_id == world.metatile_id
        && shallow_bank_source(sample)
        && (shallow
            || (flat_edge && normal[1] > 0.999 && positions.iter().all(|p| p[1].abs() < 0.001)))
    {
        return Some(GroundMaterial::Bank);
    }
    None
}

fn owned_rock_surface(
    positions: &[[f32; 3]],
    normal: [f32; 3],
    cells: &[&VisualTile],
    geometry: &GridGeometry,
) -> bool {
    let center = positions.iter().fold([0.0; 3], |mut sum, p| {
        for axis in 0..3 {
            sum[axis] += p[axis] * 0.25;
        }
        sum
    });
    cell_at(
        geometry,
        center[0] - normal[0] * 0.01,
        center[2] - normal[2] * 0.01,
    )
    .is_some_and(|i| {
        let source = &cells[i].source;
        (crate::battle_tower::cliff_source(source)
            || (matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
                && source.metatile_id == 0x0a))
            && source.subtile_column < 4
            && source.subtile_row < 4
            && matches!(
                shape_for_source(source),
                CellShape::RaisedTop {
                    solid: SolidKind::Bank,
                    ..
                }
            )
    })
}

/// Finish the existing Forest ledge hull, including its borrowed cap sample.
/// Its source classifier already distinguishes the ramp opening and side courses.
fn forest_bank_surface(
    positions: &[[f32; 3]],
    normal: [f32; 3],
    sample: &VisualTileSource,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claims: &[Option<&str>],
) -> Option<GroundMaterial> {
    if sample.tileset_id.as_ref() != "forest" {
        return None;
    }
    let center = positions
        .iter()
        .fold(Vec3::ZERO, |sum, p| sum + Vec3::from_array(*p))
        * 0.25;
    let i = cell_at(
        g,
        center.x - normal[0] * g.tile_width * 0.001,
        center.z - normal[2] * g.tile_height * 0.001,
    )?;
    if claims.get(i).is_some_and(Option::is_some) {
        return None;
    }
    let shape = crate::forest::forest_ledge_shape(&cells[i].source)?;
    if !matches!(
        shape,
        CellShape::RaisedTop {
            solid: SolidKind::Bank,
            ..
        } | CellShape::LedgeBand { .. }
            | CellShape::RampNorth { .. }
    ) {
        return None;
    }
    let maximum = g.tile_height * crate::profile::JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT;
    if positions
        .iter()
        .any(|p| p[1] < -0.001 || p[1] > maximum + 0.001)
    {
        return None;
    }
    Some(if normal[1] > 0.01 {
        GroundMaterial::Lawn
    } else {
        GroundMaterial::Bank
    })
}

pub(super) fn ordinary_lawn_map(map: &str) -> bool {
    crate::minnesota::outdoors(map)
        || map
            .strip_prefix("Route")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        || map.ends_with("Town")
        || map.ends_with("City")
        || matches!(
            map,
            "LakeOfRage" | "RuinsOfAlphOutside" | "SilverCaveOutside" | "MountMoonSquare"
        )
}

fn lawn_water_bank(
    map: &str,
    positions: &[[f32; 3]; 4],
    normal: [f32; 3],
    sample: &VisualTileSource,
    cells: &[&VisualTile],
    g: &GridGeometry,
    authored: &[Option<&str>],
) -> bool {
    let outdoor = ordinary_lawn_map(map)
        || matches!(map, "IlexForest" | "NationalPark" | "BattleTowerOutside");
    let land_material = ground_material(sample);
    if !outdoor
        || normal[1].abs() > 0.001
        || !matches!(
            sample.tileset_id.as_ref(),
            "johto" | "johto_modern" | "kanto" | "forest" | "park" | "battle_tower_outside"
        )
        || !matches!(
            land_material,
            Some(GroundMaterial::Lawn | GroundMaterial::Path)
        )
    {
        return false;
    }
    let center = positions.iter().map(|p| Vec3::from_array(*p)).sum::<Vec3>() / 4.;
    let n = Vec3::from_array(normal);
    if n.length_squared() < 0.99 {
        return false;
    }
    let Some(land) = cell_at(
        g,
        center.x - normal[0] * g.tile_width * 0.001,
        center.z - normal[2] * g.tile_height * 0.001,
    ) else {
        return false;
    };
    let Some(water) = cell_at(
        g,
        center.x + normal[0] * g.tile_width * 0.001,
        center.z + normal[2] * g.tile_height * 0.001,
    ) else {
        return false;
    };
    let low = CellShape::Water.surface_height(g.tile_height);
    let epsilon = g.tile_height * 0.0001;
    cells[land].source.tileset_id == sample.tileset_id
        && ground_material(&cells[land].source) == land_material
        && authored.get(land).is_some_and(|claim| claim.is_none())
        && cells[water].source.tileset_id == sample.tileset_id
        && matches!(shape_for_source(&cells[water].source), CellShape::Water)
        && positions
            .iter()
            .all(|p| p[1] >= low - epsilon && p[1] <= epsilon)
        && positions.iter().any(|p| (p[1] - low).abs() < epsilon)
        && positions.iter().any(|p| p[1].abs() < epsilon)
}

/// The classic southern-plaza painter deliberately restyles these real
/// FLOOR blocks before publishing their texture. Keep the same campus
/// address and native source family in 3D, rather than growing flowers
/// through Rochester's limestone slabs. Source collision in the pack is
/// FLOOR in all four quadrants of 01/02/04/06.
fn rochester_campus_paving(
    map: &str,
    [x,z]: [i32;2],
    t: &VisualTile,
) -> bool {
    let s = &t.source;
    map == "MnRochester"
        && s.tileset_id.as_ref() == "johto_modern"
        && !t.priority
        && matches!(shape_for_source(s), CellShape::Flat | CellShape::PlaneAt {height:0.0})
        && (s.metatile_id == 0x06
            || (matches!((x.div_euclid(4), z.div_euclid(4)),
                (16..=17, 3..=4) | (15..=17, 5))
                && matches!(s.metatile_id, 1|2|4)))
}

// Exact western Minneapolis district from the actual native 2D Tech
// surface painter. The southern brick road is the private 06/47 FLOOR
// drawing, never the bridge in columns 16/17 or bank/structure glyph.
pub(super) fn minneapolis_medical_street(map: &str, [x,z]: [i32;2], t: &VisualTile) -> Option<GroundMaterial> {
    let s=&t.source;
    if map!="MnMinneapolis" || t.priority || !matches!(s.tileset_id.as_ref(),"mn_minneapolis_city"|"johto"|"johto_modern")
        || !matches!(shape_for_source(s),CellShape::Flat|CellShape::PlaneAt {height:0.}) {return None;}
    let [bx,bz]=[x.div_euclid(4),z.div_euclid(4)];
    if (matches!((bx,bz),(2..=13,23..=26)|(4..=9,27..=28))
        || matches!((bx,bz),(2..=9,29)|(9..=13,28)))
        && matches!(s.metatile_id,1|0x45) && s.tile_index==6 {
        return Some(GroundMaterial::Path);
    }
    if bz==28 && matches!(bx,14|15|18..=20) && s.metatile_id==6 && s.tile_index==47 {
        return Some(GroundMaterial::Pavers);
    }
    None
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrackSurface {
    Grass,
    Dirt,
    Sand,
    Paving,
}

/// Only ground pigment which also resolves to a level source face can
/// receive a shoe print. A water or ledge drawing must retain its edge.
pub(crate) fn track_surface(map: &str, source: &VisualTileSource) -> Option<TrackSurface> {
    if !matches!(crate::profile::shape_for_source(source), CellShape::Flat) {
        return None;
    }
    match outdoor_material(map, source)? {
        GroundMaterial::Lawn => Some(TrackSurface::Grass),
        GroundMaterial::Path => Some(TrackSurface::Dirt),
        GroundMaterial::Shore => Some(TrackSurface::Sand),
        GroundMaterial::Pavers => Some(TrackSurface::Paving),
        _ => None,
    }
}

/// Moorhead uses the whole blank Modern drawing as its town green.
/// Slot zero elsewhere can also be empty space in a facade.
pub(super) fn moorhead_green(map: &str, source: &VisualTileSource) -> bool {
    map == "MnMoorhead"
        && source.tileset_id.as_ref() == "johto_modern"
        && source.metatile_id == 0
        && source.tile_index == 0
        && source.subtile_column < 4
        && source.subtile_row < 4
}

pub(super) fn outdoor_material(map: &str, source: &VisualTileSource) -> Option<GroundMaterial> {
    if map == "MnR04C00R00"
        && (super::minnesota_route_art::formal_lawn_source(source)
            || super::minnesota_route_art::formal_rose(map, source))
    {
        return Some(GroundMaterial::Lawn);
    }
    // The winter forest's blue checker is the sliding ice field. Preserve
    // the edge drawings and open channels as distinct surfaces.
    if source.metatile_id == 0x3e
        && matches!(
            (
                crate::minnesota::chunk(map).unwrap_or(map),
                source.tileset_id.as_ref()
            ),
            ("MnRainyRiverIcefields", "mn_winter_outdoor")
                | ("MnR12", "mn_winter_gunflint")
                | ("MnR17", "mn_winter_border_pines")
        )
        && source.tile_index == 0xe4 + u16::from((source.subtile_column ^ source.subtile_row) & 1)
    {
        return Some(GroundMaterial::Ice);
    }
    if map == "MnInternationalFalls"
        && source.tileset_id.as_ref() == "mn_international_falls"
        && source.metatile_id == 0x80
    {
        return Some(GroundMaterial::Lawn);
    }
    // The native St. Paul road is repainted before the atlas reaches
    // the canonical Kanto brick pass. The complete star inlay remains
    // its own drawing. Finish exposed 55/5b floors in the same brick
    // as their kanto_glacier_rail equivalents, including at night.
    if map == "MnStPaul"
        && source.tileset_id.as_ref() == "kanto"
        && source.metatile_id == 0x55
        && source.tile_index == 0x5b
        && source.subtile_column < 4
        && source.subtile_row < 4
        && matches!(shape_for_source(source), CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return Some(GroundMaterial::Pavers);
    }
    if moorhead_green(map, source) {
        return Some(GroundMaterial::Lawn);
    }
    ground_material(source)
}

fn surface_material(
    map: &str,
    positions: &[[f32; 3]],
    normal: [f32; 3],
    sample: &VisualTileSource,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    authored_cells: &[Option<&str>],
) -> Option<GroundMaterial> {
    if (crate::battle_tower::cliff_source(sample)
        || map == "BattleTowerOutside"
            && super::outdoor_mountains::permanent(sample, shape_for_source(sample)))
        && positions.iter().all(|p| p[1] >= -0.05)
    {
        return Some(GroundMaterial::Stone);
    }
    if let Some(material) =
        forest_bank_surface(positions, normal, sample, cells, geometry, authored_cells)
    {
        return Some(material);
    }
    if (ordinary_lawn_map(map) || sample.tileset_id.as_ref() == "battle_tower_outside")
        && owned_rock_surface(positions, normal, cells, geometry)
    {
        return Some(GroundMaterial::Stone);
    }
    if normal[1] > 0.999 {
        let center = positions.iter().fold([0.0; 3], |mut sum, p| {
            for axis in 0..3 {
                sum[axis] += p[axis] * 0.25;
            }
            sum
        });
        if let Some(i) = cell_at(geometry, center[0], center[2]) {
            let owned = &cells[i].source;
            // Rose beds borrow a park lawn glyph. Its atlas pixels can
            // include the animated petals of a different flower patch.
            if super::minnesota_route_art::formal_rose(map, owned)
                && authored_cells.get(i) == Some(&Some("johto/flowers"))
                && matches!(sample.tileset_id.as_ref(), "park" | "mn_river_park")
                && sample.tile_index == 1
                && positions.iter().all(|p| p[1].abs() < 0.001)
            {
                return Some(GroundMaterial::Lawn);
            }
            let shape = shape_for_source(owned);
            let height = shape.surface_height(geometry.tile_height);
            if shallow_bank_source(owned)
                && height > 0.0
                && positions.iter().all(|p| (p[1] - height).abs() < 0.001)
                && matches!(
                    shape,
                    CellShape::RaisedTop {
                        solid: SolidKind::Bank,
                        ..
                    } | CellShape::LedgeBand { .. }
                )
            {
                let top = match shape {
                    CellShape::LedgeBand { top_tile_index, .. } => top_tile_index,
                    _ => match owned.tile_index {
                        0x3b | 0x3d => 0x05,
                        tile => tile,
                    },
                };
                if let Some(material) = match top {
                    0x05 => Some(GroundMaterial::Lawn),
                    0x06 => Some(GroundMaterial::Path),
                    _ => None,
                } {
                    return Some(material);
                }
            }
        }
    }
    // The same outdoor domain supplies mountain relief and mineral paint.
    // Suffix-only town/route checks left the identical rock platform raw in
    // named outdoor sites such as the Ruins of Alph.
    if ordinary_lawn_map(map)
        && matches!(sample.tileset_id.as_ref(), "johto" | "johto_modern")
        && sample.metatile_id == 0x0a
        && sample.subtile_column < 4
        && sample.subtile_row < 4
    {
        const ROCK_DRAWING: [u16; 16] = [
            0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d, 0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c,
            0x4c, 0x4d,
        ];
        if ROCK_DRAWING.contains(&sample.tile_index) {
            // The exact native drawing identifies this terrain hull even
            // where its folded side course probes the neighboring cliff.
            if positions.iter().all(|p| p[1] >= -0.05) {
                return Some(GroundMaterial::Stone);
            }
        }
    }
    if let Some(material) = shallow_bank_surface(positions, normal, sample, cells, geometry) {
        return Some(material);
    }
    let material = outdoor_material(map, sample)?;
    let center = positions.iter().fold([0.0; 3], |mut sum, p| {
        for axis in 0..3 {
            sum[axis] += p[axis] * 0.25;
        }
        sum
    });
    // Move a vertical face's probe slightly inside the originating land cell.
    let world = cell_at(
        geometry,
        center[0] - normal[0] * geometry.tile_width * 0.001,
        center[2] - normal[2] * geometry.tile_height * 0.001,
    );
    let water_height = CellShape::Water.surface_height(geometry.tile_height);
    let epsilon = geometry.tile_height * 0.0001;
    if normal[1] > 0.999 {
        let datum = if material == GroundMaterial::Water {
            water_height
        } else {
            0.0
        };
        if positions.iter().any(|p| (p[1] - datum).abs() > epsilon) {
            // Preserve the existing visual-only background apron as well.
            return (world.is_none()
                && matches!(
                    material,
                    GroundMaterial::Lawn | GroundMaterial::Path | GroundMaterial::Pavers
                )
                && positions
                    .iter()
                    .all(|p| (p[1] - super::background::BACKGROUND_HEIGHT).abs() < epsilon))
            .then_some(material);
        }
        let world = world?;
        // A complete imported pine or winter hut has a separately verified
        // snow floor. Give it the same grain as the surrounding drifts.
        let owner = authored_cells.get(world).copied().flatten();
        // A genuine unclaimed flat source cell needs its own plain drawing,
        // not a borrowed sampler from an unrelated feature or boundary.
        if northstar_native_ground::material(sample).is_some()
            && owner.is_none()
            && (cells[world].priority
                || northstar_native_ground::material(&cells[world].source) != Some(material))
        {
            return None;
        }
        let snow_floor = material == GroundMaterial::Lawn
            && cells[world].source.tileset_id.as_ref() == "forest"
            && (owner == Some("northstar/winter-hut")
                || cells[world].source.metatile_id == 5
                    && owner == Some(crate::foliage::GroveFamily::WinterPine.label()));
        // An imported forest $05 canopy is still the same reserved plot in
        // thaw. The renderer labels its actual green model AncientForest
        // instead of WinterPine; that must not invalidate the already proved
        // donor underlay. Admit only the original map-specific donor identity.
        let thawed_imported_floor = material == GroundMaterial::Lawn
            && owner == Some(crate::foliage::GroveFamily::AncientForest.label())
            && cells[world].source.tileset_id.as_ref() == "forest"
            && cells[world].source.metatile_id == 5
            && modeled_exteriors::imported_tree_floor_donor(map, sample);
        // Only fully claimed Boundary camps may borrow the surrounding
        // forest floor. Raw doorway tiles would expose the bright atlas.
        let camp = owner == Some(super::fallen_cedar::LABEL)
            || owner == Some(super::minnesota_streets::boundary::PLOT)
                && matches!(
                    cells[world].source.metatile_id,
                    0x83 | crystal_core::northstar::boundary_tents::BOUNDARY_TENT_DOOR
                );
        let camp_floor = camp
            && cells[world].source.tileset_id.as_ref() == "mn_boundary_safari"
            && sample.tileset_id.as_ref() == "johto"
            && sample.metatile_id == 2
            && sample.tile_index == 5
            && material == GroundMaterial::Lawn;
        // Shiner's normalized full 4x4 mixed-crown stands use the actual
        // local Kanto lawn; only their verified source claim may borrow it.
        // Otherwise the 8px donor texture leaks as a bright checkerboard.
        let shiner_forest_floor = map=="MnR15C00R00"
            && owner==Some("northstar/mixed-forest-stand")
            && cells[world].source.tileset_id.as_ref()=="johto"
            && (0xe6..=0xf3).contains(&cells[world].source.metatile_id)
            && sample.tileset_id.as_ref()=="kanto" && sample.tile_index==0x2c
            && material==GroundMaterial::Lawn;
        // The exact C7/C8 motifs are private art, but their admitted
        // physical wavelets use the genuine neighboring Johto water
        // sampler. The ordinary cross-bank guard left this underlay
        // as a hard blue atlas square instead of the moving lake.
        // Require the completed original motif claim and original
        // center glyph; no unrelated private painting gains admission.
        let shiner_water_bed = map == "MnR15C00R00"
            && owner == Some("northstar/shiner-blooms")
            && super::shiner_blooms::source(&cells[world].source)
            && sample.tileset_id.as_ref() == "johto"
            && sample.metatile_id == 0x35
            && sample.tile_index == 0x14
            && material == GroundMaterial::Water;
        if cells[world].source.tileset_id != sample.tileset_id
            && !snow_floor
            && !thawed_imported_floor
            && !camp_floor
            && !shiner_forest_floor
            && !shiner_water_bed
        {
            return None;
        }
        // Water beds beneath the complete harbor models were authored at
        // this same water datum. Their existing claims prove the underlay;
        // a clipped, unknown or changed prop never gains a claim here.
        let harbor_bed = material == GroundMaterial::Water
            && sample.tileset_id.as_ref() == "port"
            && matches!(
                authored_cells.get(world).copied().flatten(),
                Some("special:harbor-bollard" | "special:dock-railing" | "special:harbor-ferry")
            );
        // Complete park fixtures replace their basin/spray cells with a
        // same-atlas water underlay. Those cells originally contain spray,
        // so their raw source material cannot identify the replacement bed.
        let park_basin_bed = matches!(map, "NationalPark" | "NationalParkBugContest")
            && material == GroundMaterial::Water
            && sample.tileset_id.as_ref() == "park"
            && sample.tile_index == 0x14
            && authored_cells.get(world).copied().flatten() == Some("park/pond-basin")
            && matches!(cells[world].source.metatile_id, 0x3f | 0x33)
            && matches!(
                cells[world].source.tile_index,
                0x5f | 0x80 | 0x81 | 0x90 | 0x91
            );
        // The closed Kanto shore-rock adapter proves a complete source drawing
        // and supplies a live same-atlas water sample at the native datum.
        let kanto_rock_bed = material == GroundMaterial::Water
            && sample.tileset_id.as_ref() == "kanto"
            && sample.tile_index == 0x14
            && authored_cells.get(world).copied().flatten()
                == Some("world-exterior/kanto_boundary_shore");
        let buoy_bed = material == GroundMaterial::Water
            && sample.tile_index == 0x14
            && sample.tileset_id == cells[world].source.tileset_id
            && authored_cells.get(world).copied().flatten() == Some(buoy_course::LABEL)
            && buoy_course::source(&cells[world].source);
        // Route19's two all-rock blocks are surrounded by native water. The
        // exact binding keeps the land-rock sculpture, but supplies block $43
        // water at the same datum as its neighbors, never a square paving island.
        let route19_rock_bed = map == "Route19"
            && material == GroundMaterial::Water
            && sample.tileset_id.as_ref() == "kanto"
            && sample.metatile_id == 0x43
            && sample.tile_index == 0x14
            && authored_cells.get(world).copied().flatten()
                == Some("world-exterior/kanto_boundary_land")
            && cells[world].source.metatile_id == 0x13
            && cells[world].source.subtile_column < 4
            && cells[world].source.subtile_row < 4
            && cells[world].source.tile_index
                == [[0x2a, 0x2b], [0x3a, 0x3b]][cells[world].source.subtile_row as usize % 2]
                    [cells[world].source.subtile_column as usize % 2];
        // Other water and shore faces must agree with the actual source cell.
        if matches!(material, GroundMaterial::Water | GroundMaterial::Shore)
            && ground_material(&cells[world].source) != Some(material)
            && !harbor_bed
            && !park_basin_bed
            && !kanto_rock_bed
            && !buoy_bed
            && !route19_rock_bed
            && !shiner_water_bed
        {
            return None;
        }
        Some(material)
    } else if normal[1].abs() < epsilon
        && material == GroundMaterial::Pavers
        && sample.tileset_id.as_ref() == "park"
        && sample.tile_index == 0x15
        && world.is_some_and(|i| crate::park::masonry_ground(&cells[i].source))
        && positions
            .iter()
            .all(|p| p[1] <= epsilon && p[1] >= water_height - epsilon)
    {
        Some(GroundMaterial::Pavers)
    } else if normal[1].abs() < epsilon
        && material == GroundMaterial::Shore
        && world.is_some_and(|i| ground_material(&cells[i].source) == Some(GroundMaterial::Shore))
        && positions
            .iter()
            .all(|p| p[1] <= epsilon && p[1] >= water_height - epsilon)
    {
        Some(GroundMaterial::Shore)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct GroundShadow {
    bounds: [f32; 4],
    tree: bool,
    trunk_center: Option<[f32; 2]>,
}

// Build the contact-shading index and mark the verified lawn under each
// tree in the same pass. Partial cells take shade but keep their material.
fn index_ground_shadows(
    shadows: &[GroundShadow],
    materials: &mut [Option<GroundMaterial>],
    geometry: &GridGeometry,
) -> Vec<Vec<usize>> {
    let mut cells = vec![Vec::new(); geometry.width * geometry.height];
    for (index, shadow) in shadows.iter().enumerate() {
        let [w, e, n, s] = shadow.bounds;
        let column = |x: f32| ((x - geometry.origin_x) / geometry.tile_width).floor() as usize;
        let row = |z: f32| ((z - geometry.origin_z) / geometry.tile_height).floor() as usize;
        let east = column(e).saturating_add(1).min(geometry.width);
        let south = row(s).saturating_add(1).min(geometry.height);
        for y in row(n)..south {
            for x in column(w)..east {
                let cell = y * geometry.width + x;
                cells[cell].push(index);
                if shadow.tree {
                    let (x0, x1, z0, z1) = geometry.bounds(x, y);
                    if x0 >= w && x1 <= e && z0 >= n && z1 <= s {
                        materials[cell] = Some(GroundMaterial::Lawn);
                    }
                }
            }
        }
    }
    cells
}

impl GroundShadow {
    fn darkness(self, p: [f32; 3], geometry: &GridGeometry) -> f32 {
        let [w, e, n, s] = self.bounds;
        if p[0] <= w || p[0] >= e || p[2] <= n || p[2] >= s {
            return 0.0;
        }
        let cx = (w + e) * 0.5;
        let cz = (n + s) * 0.5;
        if self.tree {
            let [tx, tz] = self.trunk_center.unwrap_or([cx, cz]);
            // The crown spreads across the plot while the root flare can be
            // well off center. Its outermost tips reach 0.174 plot widths.
            // Carry the low, soft contact beyond those tips, then feather
            // both lobes to zero before the neighboring material begins.
            let x = (p[0] - cx) / (e - w);
            let z = (p[2] - cz) / (s - n);
            let root_x = (p[0] - tx) / (e - w);
            let root_z = (p[2] - tz) / (s - n);
            let canopy_x = 0.62 * x + 0.38 * root_x;
            let canopy_z = 0.62 * z + 0.38 * root_z;
            let canopy = (1. - (canopy_x * canopy_x + canopy_z * canopy_z) * 3.6).max(0.);
            let trunk = (1. - (root_x * root_x + root_z * root_z) * 9.5).max(0.);
            let edge = ((0.5 - x.abs().max(z.abs())) / 0.11).clamp(0., 1.);
            (0.23 * canopy * canopy + 0.36 * trunk * trunk) * edge * edge * (3. - 2. * edge)
        } else {
            // Soft AO around the foundation, feathered to zero at the source
            // plot edge. The house's original plot is the hard outer bound.
            let dx = ((p[0] - cx).abs() - (e - w) * 0.38).max(0.0);
            let dz = ((p[2] - cz).abs() - (s - n) * 0.40).max(0.0);
            let distance = (dx * dx + dz * dz).sqrt();
            let edge = ((p[0] - w).min(e - p[0]) / geometry.tile_width)
                .min((p[2] - n).min(s - p[2]) / geometry.tile_height)
                .min(1.0);
            (1.0 - distance / (geometry.tile_width * 0.8)).max(0.0) * 0.25 * edge
        }
    }
}

#[path = "cave_finish.rs"]
pub(super) mod cave_finish;
#[path = "city_paving.rs"]
pub(super) mod city_paving;
#[path = "forest_floor.rs"]
mod forest_floor;
#[path = "minnesota_turf.rs"]
mod minnesota_turf;
#[path = "native_floor_recovery.rs"]
mod native_floor_recovery;
pub(super) use native_floor_recovery::recover_native_floor;
#[path = "ground_blend.rs"]
mod ground_blend;
#[path = "ground_cover.rs"]
mod ground_cover;
pub(super) use ground_cover::wildflowers::{crevice_plant, planter, seedheads};
pub(super) use ground_cover::{pebble, straw};
#[path = "ice_rim.rs"]
mod ice_rim;
#[path = "ledge_finish.rs"]
pub(super) mod ledge_finish;
#[path = "minnesota_landscape.rs"]
pub(super) mod minnesota_landscape;
#[path = "northstar_native_ground.rs"]
mod northstar_native_ground;
#[path = "minnesota_mosaic.rs"]
pub(super) mod minnesota_mosaic;
#[path = "shore_blend.rs"]
mod shore_blend;

// Rounding exposes small pieces of the ground underneath a rock. Share the
// adjacent floor's snow cover even when it is on top of a planted terrace.
fn rock_floor<'a>(
    map: &str,
    cells: &[&VisualTile],
    g: &'a GridGeometry,
    origin: [i32; 2],
    snow_ground: Option<bool>,
) -> GroundFinish<'a> {
    GroundFinish {
        path_palette: Palette::for_ground(map, snow_ground),
        ..GroundFinish::new(map, cells, g, origin)
    }
}

/// Continue the verified neighboring floor beneath a rounded rock corner.
pub(super) fn append_rock_floor_patches(
    terrain: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
    patches: &[(usize, usize)],
) {
    let finish = rock_floor(map, cells, g, origin, terrain.snow_ground);
    let mesh = &mut terrain.solid;
    for &(cell, ground) in patches {
        let donor = &cells[ground].source;
        let trail = if crate::minnesota::route(map) {
            ground_material(donor) == Some(GroundMaterial::Path)
        } else {
            donor.tile_index == 0x06
        };
        let material = if trail { GroundMaterial::Path } else { GroundMaterial::Lawn };
        let (w, e, n, s) = g.bounds(cell % g.width, cell / g.width);
        finish.append_surface(
            mesh,
            material,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        );
    }
}

/// Back only the existing sculpted cap silhouette; raw tile rectangles can
/// protrude past rounded rock as exposed horizontal shelves.
pub(super) fn append_rock_reveal_caps(
    terrain: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
    caps: &[(usize, [[f32; 3]; 3])],
) {
    if caps.is_empty() {
        return;
    }
    let finish = rock_floor(map, cells, g, origin, terrain.snow_ground);
    let mesh = &mut terrain.solid;
    let planted = crate::minnesota::route(map);
    for &(ground, p) in caps {
        let raised = p[0][1] > 0.02;
        let donor = &cells[ground].source;
        let material = if (raised && !planted) || donor.tileset_id.as_ref() == "kanto" {
            GroundMaterial::Bank
        } else if donor.tile_index == 0x06 {
            GroundMaterial::Path
        } else {
            GroundMaterial::Lawn
        };
        let first = mesh.positions.len();
        mesh.positions.extend(p);
        mesh.normals.extend([[0., 1., 0.]; 3]);
        mesh.colors.extend(p.map(|p| finish.color(material, p)));
        mesh.uvs.extend(p.map(|p| {
            [
                88000. + (p[0] - g.origin_x) / g.tile_width + origin[0] as f32,
                -20000. - (p[2] - g.origin_z) / g.tile_height - origin[1] as f32,
            ]
        }));
        mesh.indices
            .extend([first as u32, first as u32 + 1, first as u32 + 2]);
        finish.tag_floor(mesh, first, material);
    }
}

struct GroundFinish<'a> {
    cerulean_pool: bool,
    tower_courtyard: bool,
    urban_courtyards: bool,
    path_palette: Option<Palette>,
    seam_understory: Option<super::rochester_seam_floor::Understory>,
    city_paving: Option<Vec<u8>>,
    forest: bool,
    sunlit_grove: bool,
    blend: ground_blend::GroundBlend,
    shore: shore_blend::ShoreBlend,
    geometry: &'a GridGeometry,
    map_origin: [i32; 2],
    shadows: Vec<GroundShadow>,
    // Source-cell broad phase makes contact shading O(local occluders), not
    // O(all trees in the published halo) for every ground vertex.
    shadow_cells: Option<Vec<Vec<usize>>>,
}

impl<'a> GroundFinish<'a> {
    fn new(
        map: &str,
        cells: &[&VisualTile],
        geometry: &'a GridGeometry,
        map_origin: [i32; 2],
    ) -> Self {
        Self::new_with_sources(map, cells, geometry, map_origin, None, &[])
    }

    fn new_with_sources(
        map: &str,
        cells: &[&VisualTile],
        geometry: &'a GridGeometry,
        map_origin: [i32; 2],
        frame: Option<&crystal_render_api::VisualWorldFrame>,
        claims: &[Option<&str>],
    ) -> Self {
        let owner = |column: usize, row: usize| {
            frame.map_or(map, |frame| frame.scenery_map_at(column as u32, row as u32))
        };
        let origin = |column: usize, row: usize| {
            frame.map_or(map_origin, |frame| {
                frame
                    .scenery_grid_origin_at(column as u32, row as u32)
                    .to_array()
            })
        };
        let shapes: Vec<_> = cells
            .iter()
            .map(|tile| shape_for_source(&tile.source))
            .collect();
        let mut shadows = Vec::new();
        let mut grove_floors = Vec::new();
        for placement in tree_placements(map, cells, geometry) {
            let map = owner(placement.column, placement.row);
            let map_origin = origin(placement.column, placement.row);
            let ground = if matches!(map, "NationalPark" | "NationalParkBugContest") {
                super::modeled_exteriors::park_tree_ground(map, cells, &shapes, geometry, placement)
            } else {
                modeled_tree_ground(map, cells, &shapes, geometry, placement).or_else(|| {
                    super::modeled_exteriors::tree_ground(map, cells, &shapes, geometry, placement)
                })
            };
            let Some(sample) = ground else { continue };
            // The crown may be twice as long as the patch of shade under
            // the trunk. Its entire floor meets the trail, even at the back.
            if crate::minnesota::outdoors(map)
                && placement.base_height.abs() < 0.001
                && placement.height > placement.width
                && outdoor_material(map, &cells[sample].source) == Some(GroundMaterial::Lawn)
            {
                grove_floors.push(placement);
            }
            let (west, _, north, _) = geometry.bounds(placement.column, placement.row);
            let width = placement.width as f32 * geometry.tile_width;
            let south = north + placement.height as f32 * geometry.tile_height;
            let depth = width.min(placement.height as f32 * geometry.tile_height);
            let source = &cells[placement.row * geometry.width + placement.column].source;
            let displaced = matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
                || crate::minnesota::outdoors(map);
            shadows.push(GroundShadow {
                bounds: [west, west + width, south - depth, south],
                tree: true,
                trunk_center: displaced.then(|| {
                    let offset = crate::foliage::grove_trunk_offset(
                        [
                            map_origin[0] + placement.column as i32,
                            map_origin[1] + placement.row as i32,
                        ],
                        width.min(depth),
                    );
                    [
                        west + width * 0.5 + offset.x,
                        south - depth * 0.5 + offset.y,
                    ]
                }),
            });
        }
        for placement in building_placements(map, cells, geometry) {
            let map = owner(placement.column, placement.row);
            if building_model(map, cells, geometry, placement).is_none() {
                continue;
            }
            let (west, _, north, _) = geometry.bounds(placement.column, placement.row);
            shadows.push(GroundShadow {
                bounds: [
                    west,
                    west + placement.width as f32 * geometry.tile_width,
                    north,
                    north + placement.height as f32 * geometry.tile_height,
                ],
                tree: false,
                trunk_center: None,
            });
        }
        for placement in sign_placements(cells, &shapes, geometry) {
            let (w, _, n, _) = geometry.bounds(placement.column, placement.row);
            let unit = geometry.tile_height;
            shadows.push(GroundShadow {
                bounds: [
                    w + unit * 0.65,
                    w + unit * 1.35,
                    n + unit * 1.44,
                    n + unit * 1.99,
                ],
                tree: true,
                trunk_center: None,
            });
        }
        let mut materials: Vec<_> = cells
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let map = owner(t.column as usize, t.row as usize);
                let [x,z] = origin(t.column as usize, t.row as usize);
                if t.priority && northstar_native_ground::material(&t.source).is_some() {
                    return None;
                }
                // A mixed pine stand has its own understory builder. It
                // already verified the four-by-four plot and its local turf.
                if claims.get(i).copied().flatten() == Some("northstar/mixed-forest-stand") {
                    return Some(GroundMaterial::Lawn);
                }
                // The cutout is a plant, while the borrowed level surface
                // under it is continuous turf. Include that turf in the
                // shared verge calculation on both sides of a trail.
                if !t.priority
                    && crate::minnesota::outdoors(map)
                    && let CellShape::Cutout { solid, ground_tile_index } = shapes[i]
                    && matches!(
                        (t.source.tileset_id.as_ref(), ground_tile_index),
                        ("johto" | "johto_modern" | "forest", 0x05) | ("kanto", 0x2c)
                    )
                    && (solid == SolidKind::Flower
                        || solid == SolidKind::Grass && crate::grass::grass_shape(&t.source).is_some())
                {
                    return Some(GroundMaterial::Lawn);
                }
                if let Some(m)=minneapolis_medical_street(map,[x+t.column as i32,z+t.row as i32],t) { Some(m) } else if rochester_campus_paving(map,[x+t.column as i32,z+t.row as i32],t) {
                    Some(GroundMaterial::Pavers)
                } else {
                    outdoor_material(map,&t.source)
                }
            })
            .collect();
        for plot in grove_floors {
            let map = owner(plot.column, plot.row);
            for row in plot.row..plot.row + plot.height - plot.width {
                for col in plot.column..plot.column + plot.width {
                    let index = row * geometry.width + col;
                    if materials[index].is_none() && owner(col, row) == map {
                        materials[index] = Some(GroundMaterial::Lawn);
                    }
                }
            }
        }
        let mut heights = vec![[0.0; 4]; cells.len()];
        let mut cap_shapes = shapes.clone();
        taper_johto_ledge_ends(cells, &mut cap_shapes, geometry.width);
        // Raised ledge caps use borrowed lawn/path art. Include those proven
        // caps in the seam field at their real tier, so dirt cap edges do not
        // remain hard rectangles while ordinary ground gets a soft transition.
        for (i, cell) in cells.iter().enumerate() {
            if !shallow_bank_source(&cell.source) {
                continue;
            }
            let top = match shapes[i] {
                CellShape::LedgeBand { top_tile_index, .. } => top_tile_index,
                CellShape::RaisedTop {
                    solid: SolidKind::Bank,
                    ..
                } => match cell.source.tile_index {
                    0x3b | 0x3d => 0x05,
                    tile => tile,
                },
                CellShape::Flat => match cell.source.tile_index {
                    0x3b | 0x3d | 0x4b | 0x4c | 0x4d => 0x05,
                    tile => tile,
                },
                _ => continue,
            };
            materials[i] = match top {
                0x05 => Some(GroundMaterial::Lawn),
                0x06 => Some(GroundMaterial::Path),
                _ => materials[i],
            };
            heights[i] =
                ledge_approach::cap_heights(&cell.source, cap_shapes[i], geometry.tile_height)
                    .unwrap_or([shapes[i].surface_height(geometry.tile_height); 4]);
        }
        let shadow_cells = index_ground_shadows(&shadows, &mut materials, geometry);
        // Ecruteak's residential courtyards continue the town's earth right
        // up to the walls, including the borrowed floor beneath nearby trees.
        // This is terrain styling; the shared house and tree assets stay shared.
        if cells
            .iter()
            .any(|t| owner(t.column as usize, t.row as usize) == "EcruteakCity")
        {
            for p in building_placements(map, cells, geometry) {
                if owner(p.column, p.row) != "EcruteakCity" {
                    continue;
                }
                let source = &cells[p.row * geometry.width + p.column].source;
                if source.tileset_id.as_ref() != "johto"
                    || !matches!(
                        (source.metatile_id, p.height),
                        (0x2c, 6) | (0x14, 4) | (0x18, 8)
                    )
                {
                    continue;
                }
                let pad = 4;
                for row in p.row.saturating_sub(pad)..(p.row + p.height + pad).min(geometry.height)
                {
                    for col in
                        p.column.saturating_sub(pad)..(p.column + p.width + pad).min(geometry.width)
                    {
                        let i = row * geometry.width + col;
                        if owner(col, row) != "EcruteakCity" {
                            continue;
                        }
                        if shapes[i] != CellShape::Water
                            && matches!(materials[i], None | Some(GroundMaterial::Lawn))
                        {
                            materials[i] = Some(GroundMaterial::Path);
                        }
                    }
                }
            }
        }
        let tower_courtyard = cells.iter().any(|t| tower_courtyard_source(&t.source));
        let city_paving = (cells.iter().any(|t| {
            matches!(
                owner(t.column as usize, t.row as usize),
                "GoldenrodCity" | "NationalPark" | "NationalParkBugContest" | "MnMinneapolis"
            )
        }) || tower_courtyard)
            .then(|| {
                let eligible: Vec<_> = cells
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let map = owner(t.column as usize, t.row as usize);
                        let map_origin = origin(t.column as usize, t.row as usize);
                        let park_paving = matches!(map, "NationalPark" | "NationalParkBugContest");
                        if map=="MnMinneapolis" {
                            return minneapolis_medical_street(map,[map_origin[0]+t.column as i32,map_origin[1]+t.row as i32],t).is_some();
                        }
                        if tower_courtyard_source(&t.source) {
                            return materials[i] == Some(GroundMaterial::Pavers);
                        }
                        if kanto_sand_material(&t.source).is_some() {
                            return false;
                        }
                        if park_paving {
                            return crate::park::masonry_ground(&t.source)
                                && materials[i] == Some(GroundMaterial::Pavers);
                        }
                        if frame.is_some() && map != "GoldenrodCity" {
                            return false;
                        }
                        city_paving::city_cell(
                            t.source.tileset_id.as_ref(),
                            [
                                i as i32 % geometry.width as i32 + map_origin[0],
                                i as i32 / geometry.width as i32 + map_origin[1],
                            ],
                        )
                    })
                    .collect();
                let local: Vec<_> = materials
                    .iter()
                    .enumerate()
                    .map(|(i, m)| if eligible[i] { *m } else { None })
                    .collect();
                let mut flags = city_paving::borders(&local, geometry);
                for (i, flag) in flags.iter_mut().enumerate() {
                    if eligible[i] {
                        *flag |= if owner(i % geometry.width, i / geometry.width)=="MnMinneapolis" {
                            0x10
                        } else if matches!(
                            owner(i % geometry.width, i / geometry.width),
                            "NationalPark" | "NationalParkBugContest"
                        ) || tower_courtyard_source(&cells[i].source)
                        {
                            0x40
                        } else {
                            0x80
                        };
                    }
                }
                flags
            });
        let mut blend =
            ground_blend::GroundBlend::at_owned_corners(&materials, &heights, geometry, owner);
        if let Some(frame) = frame {
            blend.connect(frame, geometry);
        }
        Self {
            cerulean_pool: map == "CeruleanGym",
            tower_courtyard,
            urban_courtyards: map == "EcruteakCity",
            // New Bark's pale gravel has a cool green cast in the native
            // drawing. Keep Route29's earth and coastal sand separate.
            path_palette: Palette::for_ground(map, frame.and_then(|f| f.snow_ground)),
            seam_understory: None,
            city_paving,
            sunlit_grove: ((map.starts_with("Route") || map == "LakeOfRage")
                && cells
                    .iter()
                    .any(|t| matches!(t.source.tileset_id.as_ref(), "johto" | "johto_modern")))
                || matches!(map, "NationalPark" | "NationalParkBugContest"),
            forest: !crate::minnesota::outdoors(map)
                && cells
                    .iter()
                    .any(|t| t.source.tileset_id.as_ref() == "forest"),
            blend,
            shore: shore_blend::ShoreBlend::new(map, cells, geometry),
            geometry,
            map_origin,
            shadows,
            shadow_cells: Some(shadow_cells),
        }
    }

    fn select_source_style(&mut self, map: &str, origin: [i32; 2], forest: bool, johto: bool, ground: Option<bool>) {
        self.map_origin = origin;
        self.cerulean_pool = map == "CeruleanGym";
        self.urban_courtyards = map == "EcruteakCity";
        self.path_palette = Palette::for_ground(map, ground);
        self.seam_understory = None;
        self.sunlit_grove = ((map.starts_with("Route") || map == "LakeOfRage") && johto)
            || matches!(map, "NationalPark" | "NationalParkBugContest");
        // A snow canopy can borrow the forest drawing. Its ground still
        // belongs to the winter landscape, including the snow under pines.
        self.forest = forest && !crate::minnesota::outdoors(map);
    }

    fn darkness(&self, p: [f32; 3]) -> f32 {
        if let Some(index) = &self.shadow_cells {
            return cell_at(self.geometry, p[0], p[2]).map_or(0.0, |cell| {
                index[cell]
                    .iter()
                    .map(|&i| self.shadows[i].darkness(p, self.geometry))
                    .fold(0.0, f32::max)
            });
        }
        self.shadows
            .iter()
            .map(|s| s.darkness(p, self.geometry))
            .fold(0.0, f32::max)
    }

    fn tree_darkness(&self, p: [f32; 3]) -> f32 {
        if let Some(index) = &self.shadow_cells {
            return cell_at(self.geometry, p[0], p[2]).map_or(0., |cell| {
                index[cell]
                    .iter()
                    .filter(|&&i| self.shadows[i].tree)
                    .map(|&i| self.shadows[i].darkness(p, self.geometry))
                    .fold(0., f32::max)
            });
        }
        self.shadows
            .iter()
            .filter(|s| s.tree)
            .map(|s| s.darkness(p, self.geometry))
            .fold(0., f32::max)
    }

    fn floor_material(&self, material: GroundMaterial, p: [f32; 3]) -> GroundMaterial {
        if self.urban_courtyards
            && material == GroundMaterial::Lawn
            && self.blend.material_at(p, self.geometry) == Some(GroundMaterial::Path)
        {
            GroundMaterial::Path
        } else {
            material
        }
    }

    fn color(&self, material: GroundMaterial, p: [f32; 3]) -> [f32; 4] {
        let material = self.floor_material(material, p);
        // Stable map coordinates prevent grain/grass from swimming when the
        // renderer's published grid scrolls by one source cell.
        let map_p = [
            p[0] - self.geometry.origin_x + self.map_origin[0] as f32 * self.geometry.tile_width,
            p[1],
            p[2] - self.geometry.origin_z + self.map_origin[1] as f32 * self.geometry.tile_height,
        ];
        let mut color =
            ground_color_with_path_palette(material, map_p, self.geometry, self.path_palette);
        // Water classification has already passed the source and datum guards.
        // Cerulean's blue pool is distinct from outdoor teal water; only its
        // color changes here, never its cells, height or animation ownership.
        if self.cerulean_pool && material == GroundMaterial::Water {
            color[0] = (color[0] - 0.025).clamp(0., 1.);
            color[1] = (color[1] - 0.080).clamp(0., 1.);
            color[2] = (color[2] + 0.420).clamp(0., 1.);
        }

        if self.forest && material == GroundMaterial::Lawn {
            let x = map_p[0] / self.geometry.tile_width;
            let z = map_p[2] / self.geometry.tile_height;
            let moss = meadow_noise(x * 0.18, z * 0.18);
            let litter = meadow_noise(x * 1.7 + 19.0, z * 1.7 - 7.0);
            let t = ((moss + 0.16) * 2.8).clamp(0.0, 1.0);
            let t = t * t * (3.0 - 2.0 * t);
            let soil = [0.31, 0.205, 0.105];
            let green = [0.13, 0.34, 0.075];
            for c in 0..3 {
                color[c] = (soil[c] * (1.0 - t) + green[c] * t) * (0.90 + litter * 0.18);
            }
        }
        if self.sunlit_grove && material == GroundMaterial::Bank {
            color[0] *= 0.80;
            color[1] *= 0.65;
            color[2] *= 0.40;
        }
        if matches!(material, GroundMaterial::Lawn | GroundMaterial::Path) {
            if let Some(mixed) = self.blend.color_with_path_palette(
                p,
                self.geometry,
                self.map_origin,
                self.path_palette,
            ) {
                color = mixed;
            }
            self.blend.soften_connection(p, self.geometry, self.map_origin, material, &mut color);
            if material == GroundMaterial::Lawn && let Some(understory) = self.seam_understory {
                let local = [map_p[0] / self.geometry.tile_width, map_p[2] / self.geometry.tile_height];
                let snow = self.path_palette
                    .and_then(|p| p.regional_turf(local))
                    .map_or(0., |(_, snow)| snow);
                color = understory.pigment(color, local, snow);
            }
            let mut darkness = self.darkness(p);
            if self.sunlit_grove {
                let grass = ((0.60 - color[0]) / 0.34).clamp(0.0, 1.0);
                let x = map_p[0] / self.geometry.tile_width;
                let z = map_p[2] / self.geometry.tile_height;
                // Several continuous scales give the forest floor moss,
                // dry soil and small sunlit breaks without a per-tile stencil.
                let moss = meadow_noise(x * 0.63 + 31.0, z * 0.63 - 13.0);
                let grain = meadow_noise(x * 3.1, z * 3.1) * 0.045;
                let soil = ((moss + 0.10) * 1.8).clamp(0.0, 0.65) * grass;
                let earth = [0.34, 0.29, 0.095];
                for c in 0..3 {
                    color[c] = color[c] * (1.0 - soil) + earth[c] * soil + grain;
                }
                let patch = meadow_noise(x * 1.3, z * 1.3)
                    + meadow_noise(x * 0.47 + 17.0, z * 0.47 - 9.0) * 0.55;
                let fleck = ((patch + 0.16) / 0.40).clamp(0.0, 1.0);
                let fleck = fleck * fleck * (3.0 - 2.0 * fleck);
                // Filtered canopy light changes only ground contact shading;
                // the dense trunk contact stays dark and cast shadows remain real.
                darkness = (darkness - 0.30).max(0.0) + darkness.min(0.30) * (1.0 - fleck * 0.48);
            }
            if matches!(material, GroundMaterial::Lawn | GroundMaterial::Path) {
                color = self.shore.color(p, self.geometry, self.map_origin, color);
            }
            for c in &mut color[..3] {
                *c *= 1.0 - darkness;
            }
        }
        color
    }

    fn park_canopy_darkness(&self, p: [f32; 3]) -> f32 {
        // The tree's lawn backing is restricted to its source plot. Canopy
        // shade is a separate presentation field and may fall on nearby
        // masonry without changing that backing or its source ownership.
        let cover = self
            .shadows
            .iter()
            .filter(|s| s.tree)
            .filter_map(|s| {
                let [w, e, n, south] = s.bounds;
                let width = e - w;
                let depth = south - n;
                if width < self.geometry.tile_width * 2. {
                    return None;
                }
                let x = (p[0] - ((w + e) * 0.5 - width * 0.36)) / (width * 0.80);
                let z = (p[2] - ((n + south) * 0.5 - depth * 0.44)) / (depth * 0.75);
                Some((1. - x * x - z * z).max(0.).powi(2))
            })
            .fold(0.0_f32, f32::max);
        if cover == 0. {
            return 0.;
        }
        let x =
            (p[0] - self.geometry.origin_x) / self.geometry.tile_width + self.map_origin[0] as f32;
        let z =
            (p[2] - self.geometry.origin_z) / self.geometry.tile_height + self.map_origin[1] as f32;
        let patch =
            meadow_noise(x * 1.3, z * 1.3) + meadow_noise(x * 0.47 + 17., z * 0.47 - 9.) * 0.55;
        let light = ((patch + 0.16) / 0.40).clamp(0., 1.);
        let light = light * light * (3. - 2. * light);
        cover * 0.22 * (1. - light * 0.70)
    }

    // Only the verified floor is tagged; accent meshes retain their own
    // pigments. A map-space projection survives scrolling and native steps.
    fn tag_floor(&self, mesh: &mut SurfaceMeshData, first: usize, material: GroundMaterial) {
        let role = match material {
            GroundMaterial::Path => 6.0,
            GroundMaterial::Lawn if self.forest => 7.0,
            GroundMaterial::Pavers => 8.0,
            GroundMaterial::Lawn => 9.0,
            _ => return,
        };
        for i in first..mesh.positions.len() {
            let p = mesh.positions[i];
            mesh.uvs[i] = [
                66000.0
                    + (p[0] - self.geometry.origin_x) / self.geometry.tile_width
                    + self.map_origin[0] as f32,
                -role * 10000.0
                    + (p[2] - self.geometry.origin_z) / self.geometry.tile_height
                    + self.map_origin[1] as f32,
            ];
        }
    }

    fn append_surface(
        &self,
        mesh: &mut SurfaceMeshData,
        material: GroundMaterial,
        positions: [[f32; 3]; 4],
    ) {
        let first_floor = mesh.positions.len();
        let [w, e, n, s] = face_bounds(&positions);
        let material =
            self.floor_material(material, [(w + e) * 0.5, positions[0][1], (n + s) * 0.5]);
        let full_cell = (e - w - self.geometry.tile_width).abs() < 0.001
            && (s - n - self.geometry.tile_height).abs() < 0.001;
        // The exact district is marked from source cells, not atlas colour.
        // Partition the sidewalk and curb into physical, disjoint faces at
        // the original walking datum before the generic regional palette.
        if full_cell && positions.iter().all(|p|p[1].abs()<0.001) && matches!(material,GroundMaterial::Path|GroundMaterial::Pavers)
            && let Some(flags)=self.city_paving.as_ref().and_then(|b| cell_at(self.geometry,(w+e)*0.5,(n+s)*0.5).and_then(|i|b.get(i))).copied()
            && flags & 0x10 != 0 {
            let first=mesh.positions.len();
            city_paving::append(mesh,positions,self.geometry,self.map_origin,material,flags&15);
            let local=[((w-self.geometry.origin_x)/self.geometry.tile_width).round() as i32+self.map_origin[0],((n-self.geometry.origin_z)/self.geometry.tile_height).round() as i32+self.map_origin[1]];
            let district=matches!((local[0].div_euclid(4),local[1].div_euclid(4)),(2..=13,23..=26)|(4..=9,27..=28));
            let (base,tint)=if material==GroundMaterial::Pavers {([0.57,0.43,0.35],[0.483,0.231,0.153])} else if district {([0.72,0.69,0.60],[0.46,0.59,0.60])} else {([0.72,0.69,0.60],[0.70,0.60,0.46])};
            let snow=self.path_palette.map_or(0.,|p|p.street_frost([local[0] as f32+0.5,local[1] as f32+0.5]));
            for i in first..mesh.positions.len(){let shade=self.darkness(mesh.positions[i]);for c in 0..3{mesh.colors[i][c]=((mesh.colors[i][c]*tint[c]/base[c])*(1.-snow)+[0.79,0.86,0.92][c]*snow)*(1.-shade);}}
            self.tag_floor(mesh,first_floor,GroundMaterial::Pavers);
            return;
        }
        if full_cell
            && let Some(palette) = self.path_palette
            && (palette.inlay.is_some_and(|inlay| {
                inlay.append(
                    mesh,
                    positions,
                    self.geometry,
                    self.map_origin,
                    &self.blend,
                    material,
                )
            }) || palette.pave(
                mesh,
                positions,
                self.geometry,
                self.map_origin,
                material,
                &self.blend,
            ))
        {
            for i in first_floor..mesh.positions.len() {
                let shade = self.darkness(mesh.positions[i]);
                for c in &mut mesh.colors[i][..3] {
                    *c *= 1. - shade;
                }
            }
            self.tag_floor(mesh, first_floor, GroundMaterial::Pavers);
            return;
        }
        if full_cell
            && matches!(material, GroundMaterial::Path | GroundMaterial::Pavers)
            && let Some(borders) = &self.city_paving
        {
            let flags = cell_at(self.geometry, (w + e) * 0.5, (n + s) * 0.5)
                .and_then(|i| borders.get(i))
                .copied()
                .unwrap_or(0);
            if flags & 0xe0 != 0 {
                // Park limestone uses staggered flags with worn light edges,
                // rather than the old two-cell grid of uniform gray squares.
                // Reuse the disjoint, world-anchored limestone partition;
                // source ownership and the original floor remain unchanged.
                let park = flags & 0x40 != 0;
                let plaza = flags & 0x20 != 0;
                let first = mesh.positions.len();
                city_paving::append(
                    mesh,
                    positions,
                    self.geometry,
                    self.map_origin,
                    if park || plaza {
                        GroundMaterial::Path
                    } else {
                        material
                    },
                    if park {
                        0x40
                    } else if plaza {
                        0x20
                    } else {
                        flags & 15
                    },
                );
                if self.tower_courtyard {
                    // Retain the existing disjoint flagstones, with quiet
                    // neutral limestone beside the tower's coral and cyan.
                    for color in &mut mesh.colors[first..] {
                        for (channel, gain) in [0.90, 1.0, 1.27].into_iter().enumerate() {
                            color[channel] *= gain;
                        }
                    }
                }
                if park {
                    for i in first..mesh.positions.len() {
                        let shade = self.park_canopy_darkness(mesh.positions[i]);
                        for (c, gain) in [1.02, 0.96, 0.86].into_iter().enumerate() {
                            mesh.colors[i][c] *= 1. - shade * gain;
                        }
                    }
                }
                self.tag_floor(mesh, first_floor, GroundMaterial::Pavers);
                self.append_accents(mesh, material, positions);
                return;
            }
        }
        if full_cell && material == GroundMaterial::Pavers {
            let column = ((w - self.geometry.origin_x) / self.geometry.tile_width).round() as i32
                + self.map_origin[0];
            let row = ((n - self.geometry.origin_z) / self.geometry.tile_height).round() as i32
                + self.map_origin[1];
            let gap = self.geometry.tile_width * 0.02;
            let inset_w = if column.rem_euclid(2) == 0 { gap } else { 0.0 };
            let inset_n = if row.rem_euclid(2) == 0 { gap } else { 0.0 };
            let mut seam = self.color(material, [(w + e) * 0.5, 0.0, (n + s) * 0.5]);
            for c in &mut seam[..3] {
                *c *= 0.79;
            }
            let rectangles = [
                ([w, w + inset_w, n, s], true),
                ([w + inset_w, e, n, n + inset_n], true),
                ([w + inset_w, e, n + inset_n, s], false),
            ];
            for ([x0, x1, z0, z1], is_seam) in rectangles {
                if x1 <= x0 || z1 <= z0 {
                    continue;
                }
                let p = [[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0]];
                append_quad_colors(
                    mesh,
                    p,
                    [0.0, 1.0, 0.0],
                    [[0.0; 2]; 4],
                    if is_seam {
                        [seam; 4]
                    } else {
                        p.map(|p| self.color(material, p))
                    },
                );
            }
            self.tag_floor(mesh, first_floor, material);
            self.append_accents(mesh, material, positions);
            return;
        }
        let level_rectangle = positions
            == [
                [w, positions[0][1], n],
                [w, positions[0][1], s],
                [e, positions[0][1], s],
                [e, positions[0][1], n],
            ];
        if !level_rectangle || !matches!(material, GroundMaterial::Lawn | GroundMaterial::Path) {
            append_quad_colors(
                mesh,
                positions,
                [0.0, 1.0, 0.0],
                [[0.0; 2]; 4],
                positions.map(|p| self.color(material, p)),
            );
            self.tag_floor(mesh, first_floor, material);
            return;
        }
        // Spend the extra ground samples only where a root flare can land
        // between the corners of the coarse lattice.
        let center = [(w + e) * 0.5, positions[0][1], (n + s) * 0.5];
        // Keep the original color field and walking plane. Outside the focus
        // area, sample that field more coarsely and leave sub-tile lawn
        // decoration to the closer window. Encounter grass is a separate mesh.
        let adaptive = cfg!(not(target_arch = "wasm32"))
            && self.geometry.width == 80 && self.geometry.height == 80
            && self.path_palette.is_some_and(|p| p.regional)
            && !crate::new_bark_models::scenery_full_detail();
        let distance = (center[0] / self.geometry.tile_width).abs()
            .max((center[2] / self.geometry.tile_height).abs());
        let subdivisions = if adaptive && distance > 20. {
            1
        } else if adaptive && distance > 12. {
            2
        } else if self.forest
            || (self.sunlit_grove
                && self
                    .shadow_cells
                    .as_ref()
                    .and_then(|cells| {
                        cell_at(self.geometry, (w + e) * 0.5, (n + s) * 0.5)
                            .and_then(|i| cells.get(i))
                    })
                    .is_some_and(|shadows| !shadows.is_empty()))
            || self.shore.near(center, self.geometry)
            || self.blend.near(center, self.geometry)
        {
            6
        } else if self.path_palette.is_some_and(|p| p.regional)
            && self.tree_darkness(center) > 0.055
        {
            4
        } else {
            2
        };
        let columns = ((e - w) / self.geometry.tile_width * subdivisions as f32)
            .ceil()
            .max(1.0) as usize;
        let rows = ((s - n) / self.geometry.tile_height * subdivisions as f32)
            .ceil()
            .max(1.0) as usize;
        for row in 0..rows {
            for column in 0..columns {
                let fraction_x = 1.0 / columns as f32;
                let fraction_z = 1.0 / rows as f32;
                let x0 = if column == 0 {
                    w
                } else {
                    w + (e - w) * column as f32 * fraction_x
                };
                let x1 = if column + 1 == columns {
                    e
                } else {
                    w + (e - w) * (column + 1) as f32 * fraction_x
                };
                let z0 = if row == 0 {
                    n
                } else {
                    n + (s - n) * row as f32 * fraction_z
                };
                let z1 = if row + 1 == rows {
                    s
                } else {
                    n + (s - n) * (row + 1) as f32 * fraction_z
                };
                let y = positions[0][1];
                let p = [[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]];
                append_quad_colors(
                    mesh,
                    p,
                    [0.0, 1.0, 0.0],
                    [[0.0; 2]; 4],
                    p.map(|p| self.color(material, p)),
                );
            }
        }
        self.tag_floor(mesh, first_floor, material);
        if !adaptive || distance <= 15. {
            self.append_grain(mesh, material, positions);
        }
    }

    fn append_accents(
        &self,
        mesh: &mut SurfaceMeshData,
        material: GroundMaterial,
        positions: [[f32; 3]; 4],
    ) {
        if positions
            .iter()
            .any(|p| (p[1] - positions[0][1]).abs() > 0.001)
        {
            return;
        }
        let [w, _, n, _] = face_bounds(&positions);
        let column = ((w - self.geometry.origin_x) / self.geometry.tile_width).round() as i32
            + self.map_origin[0];
        let row = ((n - self.geometry.origin_z) / self.geometry.tile_height).round() as i32
            + self.map_origin[1];
        forest_floor::append_scatter(
            mesh,
            positions,
            self.geometry,
            [column, row],
            self.forest || self.sunlit_grove || self.darkness(positions[0]) > 0.1,
            material == GroundMaterial::Lawn,
        );
    }

    fn append_grain(
        &self,
        mesh: &mut SurfaceMeshData,
        material: GroundMaterial,
        positions: [[f32; 3]; 4],
    ) {
        let [w, e, n, s] = face_bounds(&positions);
        let column = ((w - self.geometry.origin_x) / self.geometry.tile_width).round() as i32
            + self.map_origin[0];
        let row = ((n - self.geometry.origin_z) / self.geometry.tile_height).round() as i32
            + self.map_origin[1];
        // A native Northstar lawn needs a continuous, short physical turf
        // rather than many isolated paper flecks. Never touch its walking
        // plane or force encounters, and never emit summer tufts over snow.
        let center = [column as f32 + 0.5, row as f32 + 0.5];
        if let Some(palette) = self.path_palette.filter(|p| p.regional)
            && (e - w - self.geometry.tile_width).abs() < 0.001
            && (s - n - self.geometry.tile_height).abs() < 0.001
        {
            ground_cover::append(self, mesh, material, positions, [column, row], palette);
        }
        if material == GroundMaterial::Lawn
            && let Some((short, snow)) = self.path_palette.and_then(|p| p.regional_turf(center))
        {
            let cell = self.path_palette.map_or([column, row], |p| {
                p.coordinates([column as f32, row as f32]).map(|c| c as i32)
            });
            minnesota_turf::append(
                mesh, positions, self.geometry, cell, short, snow,
                |p| self.color(material, p),
            );
            return;
        }
        if self.forest && material == GroundMaterial::Lawn {
            let canopy = (self.tree_darkness([(w + e) * 0.5, positions[0][1], (n + s) * 0.5])
                / 0.30)
                .clamp(0., 1.);
            forest_floor::append_with_canopy(mesh, positions, self.geometry, [column, row], canopy);
            return;
        }
        self.append_accents(mesh, material, positions);
        if self.path_palette.is_some_and(|p| p.regional) {
            return;
        }
        // Irregular gravel and small lawn clumps. Stable, uneven positions
        // give grass a soft surface without changing the walking datum.
        let samples = if material == GroundMaterial::Lawn {
            8
        } else {
            3
        };
        for sample in 0..samples {
            let seed = lattice(column.wrapping_mul(7) + sample, row.wrapping_mul(13) + 83);
            let threshold = if material == GroundMaterial::Path {
                0.46
            } else {
                0.56
            };
            if seed < threshold {
                continue;
            }
            let cx = w + (e - w) * (0.16 + lattice(column + sample * 19, row + 109) * 0.68);
            let cz = n + (s - n) * (0.16 + lattice(column + 211, row + sample * 23) * 0.68);
            let angle = lattice(column + 41, row + sample * 31) * std::f32::consts::TAU;
            let rx = (e - w) * (0.018 + seed * 0.036);
            let rz = (s - n)
                * (if material == GroundMaterial::Path {
                    0.014 + seed * 0.018
                } else {
                    0.012
                });
            let y = positions[0][1] + self.geometry.tile_height * 0.0015;
            let point = |x: f32, z: f32| {
                [
                    cx + angle.cos() * x - angle.sin() * z,
                    y,
                    cz + angle.sin() * x + angle.cos() * z,
                ]
            };
            let p = [
                point(-rx, -rz * 0.3),
                point(-rx * 0.6, rz),
                point(rx, rz * 0.2),
                point(rx * 0.65, -rz),
            ];
            let mut color = self.color(material, [cx, positions[0][1], cz]);
            let contrast = if seed > 0.76 { 1.07 } else { 0.87 };
            for c in &mut color[..3] {
                *c *= contrast;
            }
            append_solid_quad(mesh, p, [0.0, 1.0, 0.0], color);
            if material == GroundMaterial::Lawn {
                let root = Vec3::new(cx, y, cz);
                let height = self.geometry.tile_height * (0.040 + seed * 0.030);
                for blade in 0..3 {
                    let a = angle + blade as f32 * 2.094395;
                    let side = Vec3::new(a.cos(), 0., a.sin()) * self.geometry.tile_width * 0.023;
                    let lean = Vec3::new(-a.sin(), 0., a.cos()) * self.geometry.tile_width * 0.050;
                    let tip = root + Vec3::Y * height + lean;
                    let points = [
                        (root - side).to_array(),
                        (root + side).to_array(),
                        tip.to_array(),
                        (root + lean * 0.4 + Vec3::Y * height * 0.55).to_array(),
                    ];
                    let normal = (Vec3::from_array(points[1]) - Vec3::from_array(points[0]))
                        .cross(Vec3::from_array(points[2]) - Vec3::from_array(points[0]))
                        .normalize()
                        .to_array();
                    let leaf = [color[0] * 1.09, color[1] * 1.06, color[2] * 0.9, 1.];
                    append_solid_quad(mesh, points, normal, leaf);
                    append_solid_quad(
                        mesh,
                        [points[3], points[2], points[1], points[0]],
                        [-normal[0], -normal[1], -normal[2]],
                        leaf,
                    );
                }
            }
        }
    }
}

fn face_bounds(positions: &[[f32; 3]]) -> [f32; 4] {
    [
        positions.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min),
        positions
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max),
        positions.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min),
        positions
            .iter()
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max),
    ]
}

/// A few broad, quiet highlights break up the water without tiling bright
/// pixels. Every highlight remains fully inside an existing water-cell face.
fn append_water_ripple(
    target: &mut SurfaceMeshData,
    p: &[[f32; 3]],
    geometry: &GridGeometry,
    map_origin: [i32; 2],
) {
    let west = p.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let east = p.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
    let north = p.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
    let south = p.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
    if east - west < geometry.tile_width * 0.99 || south - north < geometry.tile_height * 0.99 {
        return;
    }
    let x = ((west - geometry.origin_x) / geometry.tile_width).floor() as i32 + map_origin[0];
    let z = ((north - geometry.origin_z) / geometry.tile_height).floor() as i32 + map_origin[1];
    let seed = lattice(x, z);
    if seed < 0.76 {
        return;
    }
    let length = geometry.tile_width * (0.34 + seed * 0.14);
    let cx = (west + east) * 0.5;
    let cz = north + geometry.tile_height * (0.30 + lattice(z + 91, x) * 0.40);
    let thickness = geometry.tile_height * 0.024;
    let y = p[0][1] + geometry.tile_height * 0.001;
    append_solid_quad(
        target,
        [
            [cx - length * 0.5, y, cz],
            [cx - length * 0.28, y, cz + thickness],
            [cx + length * 0.5, y, cz + thickness * 0.2],
            [cx + length * 0.28, y, cz - thickness * 0.6],
        ],
        [0.0, 1.0, 0.0],
        [0.16, 0.37, 0.38, 1.0],
    );
}

/// Finish source-authored terrain colors and low decorative ice-edge relief.
/// No cells are reclassified and footing is unchanged. Plain ground faces may
/// be subdivided for contact shading while preserving their boundary and datum.
pub(super) fn polish_surfaces(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_origin: [i32; 2],
) {
    if supports_map(map) {
        polish_world_surfaces(mesh, map, cells, geometry, map_origin);
    }
}

/// Finish known atlas ground throughout the authored world. The source sampler
/// and actual world cell must agree; new object/coverage claims are never made.
pub(super) fn polish_world_surfaces(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_origin: [i32; 2],
) {
    polish_world_surfaces_with_shapes(mesh, map, cells, geometry, map_origin, &[]);
}

pub(super) fn polish_world_surfaces_with_shapes(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_origin: [i32; 2],
    shapes: &[CellShape],
) {
    polish_world_surfaces_from_sources(mesh, map, cells, geometry, map_origin, shapes, None);
}

pub(super) fn polish_world_surfaces_from_frame(
    mesh: &mut TerrainMeshData,
    frame: &crystal_render_api::VisualWorldFrame,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    shapes: &[CellShape],
) {
    polish_world_surfaces_from_sources(
        mesh,
        &frame.map_id,
        cells,
        geometry,
        frame.grid_origin.to_array(),
        shapes,
        (!frame.source_regions.is_empty() || frame.snow_ground.is_some()).then_some(frame),
    );
}

/// Render the exact 2D formal lawn footprint before generic atlas fallback.
/// Actual low bent blades, continuous terrain color and weather are shared
/// with all other native modeled lawns; no encounter or movement ownership.
pub(super) fn append_formal_park_lawns(
    mesh: &mut TerrainMeshData,
    frame: &crystal_render_api::VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    use super::minnesota_route_art::{formal_lawn_source, formal_rose, park_garden};

    const MAP: &str = "MnR04C00R00";
    if cells.len() != g.width * g.height || claimed.len() != cells.len()
        || reserved.len() != cells.len() || mesh.authored_cells.len() != cells.len()
        || !cells.iter().any(|t| frame.scenery_map_at(t.column, t.row) == MAP)
    {
        return;
    }
    let mut finish = GroundFinish::new_with_sources(
        &frame.map_id, cells, g, frame.grid_origin.to_array(), Some(frame), &mesh.authored_cells,
    );
    for (i, t) in cells.iter().enumerate() {
        if frame.scenery_map_at(t.column, t.row) != MAP || claimed[i]
            || reserved[i] || mesh.authored_cells[i].is_some()
        {
            continue;
        }
        let rose = formal_rose(MAP, &t.source);
        let meadow = park_garden::meadow(&t.source);
        // Tall grass uses a foreground mask for the player's boots in
        // classic view. Its modeled blades provide that occlusion here.
        if !meadow && (t.priority || (!rose &&
            (t.animation_frames.is_some() || !formal_lawn_source(&t.source)))) {
            continue;
        }
        let origin = frame.scenery_grid_origin_at(t.column, t.row);
        let p = origin + bevy::prelude::IVec2::new(t.column as i32, t.row as i32);
        if !(0..112).contains(&p.x) || !(0..72).contains(&p.y)
            || i32::from(t.source.subtile_column) != p.x % 4
            || i32::from(t.source.subtile_row) != p.y % 4
            || frame.boundary_warps.iter().any(|w| w.x == p.x / 2 && w.y == p.y / 2)
        {
            continue;
        }
        let Some(&base) = mesh.footing_heights.get(i).filter(|h| h.is_finite()) else {
            continue;
        };
        finish.select_source_style(MAP, origin.to_array(), false, false, frame.snow_ground);
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        let first = mesh.solid.positions.len();
        finish.append_surface(
            &mut mesh.solid, GroundMaterial::Lawn,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        );
        if mesh.solid.positions.len() == first {
            continue;
        }
        for pos in &mut mesh.solid.positions[first..] {
            pos[1] += base;
        }
        let label = if rose {
            let winter = crate::minnesota::frame_snow_cover(frame, MAP, p.as_vec2().to_array()) >= 0.5;
            park_garden::rose(mesh, [w, e, n, s], p, base, winter, true);
            "northstar/park-lawn-rose"
        } else if meadow && t.source.tile_index == 4 {
            park_garden::tufts(mesh, frame, cells, g, p, i);
            "northstar/park-meadow"
        } else {
            "northstar/park-mown-lawn"
        };
        claimed[i] = true;
        mesh.authored_cells[i] = Some(label);
    }
}

fn polish_world_surfaces_from_sources(
    mesh: &mut TerrainMeshData,
    map: &str,
    cells: &[&VisualTile],
    geometry: &GridGeometry,
    map_origin: [i32; 2],
    shapes: &[CellShape],
    frame: Option<&crystal_render_api::VisualWorldFrame>,
) {
    let mut finish = GroundFinish::new_with_sources(
        map, cells, geometry, map_origin, frame, &mesh.authored_cells,
    );
    let mut styles = std::collections::HashMap::<&str, (bool, bool)>::new();
    if let Some(frame) = frame {
        for tile in cells {
            let style = styles
                .entry(frame.scenery_map_at(tile.column, tile.row))
                .or_default();
            style.0 |= tile.source.tileset_id.as_ref() == "forest";
            style.1 |= matches!(tile.source.tileset_id.as_ref(), "johto" | "johto_modern");
        }
    }
    let source_at = |p: [f32; 3]| {
        let column = ((p[0] - geometry.origin_x) / geometry.tile_width)
            .floor()
            .clamp(0., geometry.width.saturating_sub(1) as f32) as u32;
        let row = ((p[2] - geometry.origin_z) / geometry.tile_height)
            .floor()
            .clamp(0., geometry.height.saturating_sub(1) as f32) as u32;
        frame.map_or((map, map_origin), |frame| {
            (
                frame.scenery_map_at(column, row),
                frame.scenery_grid_origin_at(column, row).to_array(),
            )
        })
    };
    // Natural banks continue the adjacent floor; their mineral stones and
    // submerged faces keep independent pigments. Never recolour other assets.
    let mut bank_materials = std::collections::HashMap::new();
    for vertex in 0..mesh.solid.positions.len() {
        if mesh.solid.uvs[vertex] != ledge_finish::BANK_GROUND_UV {
            continue;
        }
        let p = mesh.solid.positions[vertex];
        let (map, map_origin) = source_at(p);
        if let Some(&(forest, johto)) = styles.get(map) {
            finish.select_source_style(map, map_origin, forest, johto, frame.and_then(|f| f.snow_ground));
        }
        // A vertex on a cell boundary still belongs to the tagged bank face.
        // Nearest dry source ground is independent of triangle/chunk order.
        let column = ((p[0] - geometry.origin_x) / geometry.tile_width).floor() as isize;
        let row = ((p[2] - geometry.origin_z) / geometry.tile_height).floor() as isize;
        let material = *bank_materials.entry((column, row)).or_insert_with(|| {
            if crate::minnesota::chunk(map) == Some("MnR11") {
                return finish.blend.wooded_bank(column, row, geometry);
            }
            let mut nearest = None;
            for dz in -4isize..=4 {
                for dx in -4isize..=4 {
                    let (x, z) = (column + dx, row + dz);
                    if x < 0
                        || z < 0
                        || x >= geometry.width as isize
                        || z >= geometry.height as isize
                    {
                        continue;
                    }
                    let tile = cells[z as usize * geometry.width + x as usize];
                    let Some(m) = ground_material(&tile.source)
                        .filter(|m| matches!(m, GroundMaterial::Path | GroundMaterial::Lawn))
                    else {
                        continue;
                    };
                    if shape_for_source(&tile.source) != CellShape::Flat {
                        continue;
                    }
                    let distance = dx * dx + dz * dz;
                    if nearest.is_none_or(|(d, _)| distance < d) {
                        nearest = Some((distance, m));
                    }
                }
            }
            nearest.map_or(GroundMaterial::Path, |(_, m)| m)
        });
        let material = finish.floor_material(material, p);
        mesh.solid.colors[vertex] = finish.color(material, p);
        mesh.solid.uvs[vertex] = [
            66000. + (p[0] - geometry.origin_x) / geometry.tile_width + map_origin[0] as f32,
            // Retain bank ownership after terrace fitting. Only exposed steep
            // bank faces receive mineral paint; gentle caps keep floor pigment.
            -if finish.forest || map.contains("Forest") {
                if material == GroundMaterial::Path {
                    60000.
                } else {
                    90000.
                }
            } else if material == GroundMaterial::Path {
                110000.
            } else {
                100000.
            } + (p[2] - geometry.origin_z) / geometry.tile_height
                + map_origin[1] as f32,
        ];
    }
    let corners = if cave_crowns::enabled(map) && shapes.len() == cells.len() {
        cave_cliff::RockCorners::new_with_shapes(map, cells, shapes, geometry)
    } else {
        cave_cliff::RockCorners::new_on_map(map, cells, geometry)
    };
    let cave_trace = std::env::var_os("CRYSTAL_CAVE_RENDER_TRACE").is_some()
        && cells.first().is_some_and(|t| {
            matches!(
                t.source.tileset_id.as_ref(),
                "cave" | "dark_cave" | "ice_path"
            )
        });
    // The terrain mesher encodes faces as four vertices and six indices,
    // including polygon fans. Refuse unfamiliar topology rather than alter it.
    if mesh.textured.positions.len() % 4 != 0
        || mesh.textured.indices.len() != mesh.textured.positions.len() / 4 * 6
        || mesh
            .textured
            .indices
            .chunks_exact(6)
            .enumerate()
            .any(|(i, face)| {
                let b = (i * 4) as u32;
                face != [b, b + 1, b + 2, b, b + 2, b + 3]
            })
    {
        if cave_trace {
            eprintln!("cave finish skipped unfamiliar topology on {map}");
        }
        return;
    }
    let fountain_center =
        super::park_fountain_basin::pool_center(cells, geometry, &mesh.authored_cells);
    let old = std::mem::take(&mut mesh.textured);
    let mut cave_faces = 0;
    let mut shallow_cave_faces = Vec::new();
    let mut currents = std::collections::HashMap::new();
    for base in (0..old.positions.len()).step_by(4) {
        let positions: [[f32; 3]; 4] = old.positions[base..base + 4].try_into().unwrap();
        let uvs: [[f32; 2]; 4] = old.uvs[base..base + 4].try_into().unwrap();
        let normal = old.normals[base];
        let midpoint = positions.iter().map(|p| Vec3::from_array(*p)).sum::<Vec3>() / 4.;
        let background_floor = normal[1] > 0.999
            && cell_at(geometry, midpoint.x, midpoint.z).is_none()
            && positions.iter().all(|p| {
                (p[1] - super::background::BACKGROUND_HEIGHT).abs() < geometry.tile_height * 0.0001
            });
        // A repeated apron has no world cell. Its sampled source identifies
        // the real donor map; clamping to the nearest frame edge can select
        // another connected map's palette and coordinate origin.
        let owner_point = background_floor
            .then(|| sampled_cell(&uvs, geometry))
            .flatten()
            .map(|i| {
                [
                    geometry.origin_x
                        + (i % geometry.width) as f32 * geometry.tile_width
                        + geometry.tile_width * 0.5,
                    0.,
                    geometry.origin_z
                        + (i / geometry.width) as f32 * geometry.tile_height
                        + geometry.tile_height * 0.5,
                ]
            })
            .unwrap_or_else(|| midpoint.to_array());
        let (map, map_origin) = source_at(owner_point);
        if let Some(&(forest, johto)) = styles.get(map) {
            finish.select_source_style(map, map_origin, forest, johto, frame.and_then(|f| f.snow_ground));
        }
        // A genuine tree's own level backing, not every lawn or crop near
        // this connected town. The source owner is the geometric face, never
        // the borrowed ground UV from farther across the route.
        finish.seam_understory = if !background_floor
            && matches!(map, "MnR02C00R00" | "MnRochester")
            && normal[1] > 0.999
            && positions.iter().all(|p| (p[1] - positions[0][1]).abs() < 0.001)
        {
            cell_at(geometry, midpoint.x, midpoint.z).and_then(|i| {
                use super::rochester_seam_floor::Side;

                let label = mesh.authored_cells.get(i).copied().flatten();
                let t = cells[i];
                let local = [map_origin[0] + t.column as i32, map_origin[1] + t.row as i32];
                let side = Side::owned(map, label)
                    .or_else(|| Side::garden(map, &t.source, local, label))?;
                Some(side.at(local, |[dx, dz]| {
                    let x = t.column as i32 + dx;
                    let z = t.row as i32 + dz;
                    if x < 0 || z < 0 || x as usize >= geometry.width || z as usize >= geometry.height {
                        return false;
                    }
                    let cell = z as usize * geometry.width + x as usize;
                    let owner = frame.map_or(map, |f| f.scenery_map_at(x as u32, z as u32));
                    Side::owned(owner, mesh.authored_cells.get(cell).copied().flatten()).is_some()
                }))
            })
        } else {
            None
        };
        // Exposed Route13 shield/St Cloud granite cap. Replace only a complete
        // unclaimed, exact source plane; the terrace pass later lifts these
        // same coordinates with its existing actor datum. No overlay or new
        // plane occurs on stairs, waterfall, lake, ledge face or canopy.
        if normal == [0.,1.,0.]
            && let Some(i)=sampled_cell(&uvs,geometry)
            && cell_at(geometry,midpoint.x,midpoint.z)==Some(i)
            && mesh.authored_cells.get(i).is_some_and(Option::is_none)
            && !cells[i].priority
            && matches!(shape_for_source(&cells[i].source),CellShape::Flat|CellShape::PlaneAt{height:0.0})
            && crystal_render_api::shore_terrace::cap(map,&cells[i].source.tileset_id,cells[i].source.metatile_id,cells[i].source.subtile_column,cells[i].source.subtile_row,cells[i].source.tile_index)
            && let Some(stone)=crystal_render_api::shore_terrace::owner(map,&cells[i].source.tileset_id)
        {
            let (w,e,n,s)=geometry.bounds(i%geometry.width,i/geometry.width);
            let y=positions[0][1];
            if positions==[[w,y,n],[w,y,s],[e,y,s],[e,y,n]] {
                let local=[map_origin[0]+cells[i].column as i32,map_origin[1]+cells[i].row as i32];
                let snow=crate::minnesota::snow_at(frame.and_then(|f|f.snow_ground),map,local.map(|v|v as f32))>0.45;
                let palette=crystal_render_api::shore_terrace::palette(stone,snow);
                let chart_y=if map=="MnR13C00R01"{96}else{0};
                // Quarter-cell mineral facets retain planar support. World
                // coordinates, not cell template indices, carry the grain.
                for zz in 0..4 {for xx in 0..4 {
                    let x0=w+(e-w)*xx as f32/4.;let x1=w+(e-w)*(xx+1)as f32/4.;
                    let z0=n+(s-n)*zz as f32/4.;let z1=n+(s-n)*(zz+1)as f32/4.;
                    let pts=[[x0,y,z0],[x0,y,z1],[x1,y,z1],[x1,y,z0]];
                    let q=crystal_render_api::shore_terrace::ink(stone,local[0]*8+xx*2+1,(local[1]+chart_y)*8+zz*2+1,snow)as usize;
                    let rgb=palette[q].map(|c|(c as f32/255.).powf(2.2));
                    append_quad_colors(&mut mesh.solid,pts,[0.,1.,0.],[[0.,0.];4],[[rgb[0],rgb[1],rgb[2],1.];4]);
                }}
                continue;
            }
        }
        if crate::minnesota::outdoors(map) && normal[1] > 0.999
            && let Some(i)=sampled_cell(&uvs,geometry)
            && cell_at(geometry, midpoint.x, midpoint.z)==Some(i)
            && cells[i].source.tileset_id.as_ref()=="mn_live_ice_hole"
        {
            let source=&cells[i].source;
            ice_ground::append_lake_hole_on_shore(&mut mesh.solid,positions,geometry,map_origin,
                [source.subtile_column%2,source.subtile_row%2],cells);
            continue;
        }
        if let Some(i) = sampled_cell(&uvs, geometry).filter(|&i| {
            lawn_water_bank(
                map,
                &positions,
                normal,
                &cells[i].source,
                cells,
                geometry,
                &mesh.authored_cells,
            )
        }) {
            let finished = if ground_material(&cells[i].source) == Some(GroundMaterial::Path) {
                ledge_finish::append_bare_rock(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                )
            } else {
                ledge_finish::append(&mut mesh.solid, positions, normal, geometry, map_origin)
            };
            if finished {
                ledge_finish::append_water_rim(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                );
                continue;
            }
        }
        let center = positions.iter().map(|p| Vec3::from_array(*p)).sum::<Vec3>() / 4.;
        let owned_x = ((center.x - geometry.origin_x) / geometry.tile_width).floor() as isize;
        let owned_z = ((center.z - geometry.origin_z) / geometry.tile_height).floor() as isize;
        let owned = (owned_x >= 0
            && owned_z >= 0
            && owned_x < geometry.width as isize
            && owned_z < geometry.height as isize)
            .then(|| owned_z as usize * geometry.width + owned_x as usize);
        if crate::minnesota::cave(map)
            && normal[1] >= 0.
            && sampled_cell(&uvs, geometry)
                .is_some_and(|i| northstar_terrain::mineral_surface(map, &cells[i].source))
        {
            let points = positions.map(Vec3::from_array);
            append_quad_colors(
                &mut mesh.solid,
                positions,
                normal,
                points.map(|p| cave_cliff::floor_uv(p, geometry, map_origin, false)),
                points.map(|p| {
                    cave_cliff::pigment([0.36, 0.32, 0.29, 1.], p, geometry, map_origin, false)
                }),
            );
            continue;
        }
        if map == "VictoryRoad"
            && normal[1] > 0.3
            && normal[1] < 0.999
            && owned.is_some_and(|i| {
                let s = &cells[i].source;
                s.tileset_id.as_ref() == "cave"
                    && (s.tile_index == 0x16
                        || (matches!(s.metatile_id, 0x12 | 0x30)
                            && matches!(s.tile_index, 0x36 | 0x37)))
            })
        {
            let points = positions.map(Vec3::from_array);
            append_quad_colors(
                &mut mesh.solid,
                positions,
                normal,
                points.map(|p| cave_cliff::floor_uv(p, geometry, map_origin, false)),
                points.map(|p| {
                    cave_cliff::pigment([0.40, 0.40, 0.38, 1.], p, geometry, map_origin, false)
                }),
            );
            continue;
        }
        if ledge_approach::obsolete_toe_wall(&positions, normal, cells, geometry) {
            continue;
        }
        if sampled_cell(&uvs, geometry).is_some_and(|i| {
            cave_shore::append(mesh, positions, normal, cells, geometry, i, map_origin)
        }) {
            continue;
        }
        if let Some(color) = sampled_cell(&uvs, geometry).and_then(|i| {
            cave_finish::enclosing_color(&positions, normal, &cells[i].source, geometry)
        }) {
            cave_cliff::quad_with_point(
                &mut mesh.solid,
                positions,
                color,
                geometry,
                map_origin,
                |p, g, o| corners.point(p, g, o),
                false,
            );
            cave_faces += 1;
            continue;
        }
        if let Some(color) = sampled_cell(&uvs, geometry)
            .and_then(|i| cave_finish::shallow_face(&positions, normal, &cells[i].source, geometry))
        {
            shallow_cave_faces.push((positions, normal, color));
            cave_faces += 1;
            continue;
        }
        if sampled_cell(&uvs, geometry).is_some_and(|i| {
            cave_finish::append(
                &mut mesh.solid,
                positions,
                normal,
                &cells[i].source,
                geometry,
                map_origin,
            )
        }) {
            if let Some(i) = sampled_cell(&uvs, geometry) {
                cave_finish::floor_detail(
                    &mut mesh.solid,
                    positions,
                    normal,
                    &cells[i].source,
                    geometry,
                    map_origin,
                );
            }
            cave_faces += 1;
            continue;
        }
        if map == "VictoryRoad"
            && normal[1] > 0.999
            && owned.is_some_and(|i| {
                let s = &cells[i].source;
                s.tileset_id.as_ref() == "cave" && s.tile_index == 0x16
            })
        {
            if center.y >= crate::cave::CAVE_ROCK_HEIGHT * geometry.tile_height / SOURCE_TILE_HEIGHT
            {
                cave_cliff::quad_with_point(
                    &mut mesh.solid,
                    positions,
                    [0.34, 0.345, 0.31, 1.],
                    geometry,
                    map_origin,
                    |p, g, o| corners.point(p, g, o),
                    false,
                );
            } else {
                let points = positions.map(Vec3::from_array);
                append_quad_colors(
                    &mut mesh.solid,
                    positions,
                    normal,
                    points.map(|p| cave_cliff::floor_uv(p, geometry, map_origin, false)),
                    points.map(|p| {
                        cave_cliff::pigment([0.40, 0.40, 0.38, 1.], p, geometry, map_origin, false)
                    }),
                );
            }
            continue;
        }
        if map != "HallOfFame"
            && sampled_cell(&uvs, geometry).is_some_and(|i| {
                let x = i % geometry.width;
                let y = i / geometry.width;
                // A borrowed atlas sample is paint, not an edge at a new location.
                if (positions[0][0] - (geometry.origin_x + x as f32 * geometry.tile_width)).abs()
                    > 0.001
                    || (positions[0][2] - (geometry.origin_z + y as f32 * geometry.tile_height))
                        .abs()
                        > 0.001
                {
                    return false;
                }
                let neighbors = std::array::from_fn(|j| {
                    let nx = x as isize + (j % 3) as isize - 1;
                    let ny = y as isize + (j / 3) as isize - 1;
                    if nx < 0
                        || ny < 0
                        || nx >= geometry.width as isize
                        || ny >= geometry.height as isize
                    {
                        return None;
                    }
                    let ni = ny as usize * geometry.width + nx as usize;
                    (mesh
                        .authored_cells
                        .get(ni)
                        .is_none_or(|claim| claim.is_none())
                        && ice_rim::has_edge(&cells[ni].source))
                    .then_some(&cells[ni].source)
                });
                if matches!(map, "MnVoyageursIce1F" | "MnVoyageursIceB1F")
                    && ice_rim::voyageurs::append(
                        &mut mesh.solid,
                        positions,
                        normal,
                        geometry,
                        map_origin,
                        cells,
                        neighbors,
                    )
                {
                    return true;
                }
                ice_rim::append(
                    &mut mesh.solid,
                    positions,
                    normal,
                    &cells[i].source,
                    geometry,
                    map_origin,
                    neighbors,
                )
            })
        {
            continue;
        }
        // The actual native Kettle 0a canyon donor is byte-identical to
        // Johto's canonical supplier. This seasonal finish is map-specific
        // and exact to the source 4x4 rock recipe: never the falls or streams.
        if map=="MnDevilsKettle" && let Some(i)=sampled_cell(&uvs,geometry) {
            let t=cells[i];let source=&t.source;
            let raw=[0x2b,0x2c,0x2c,0x2d,0x3b,0x3c,0x3c,0x3d,0x3b,0x3c,0x3c,0x3d,0x4b,0x4c,0x4c,0x4d];
            let rim=matches!(source.tileset_id.as_ref(),"johto"|"mn_north_shore") && source.metatile_id==0x0a
                && source.subtile_column<4 && source.subtile_row<4
                && raw[usize::from(source.subtile_row)*4+usize::from(source.subtile_column)]==source.tile_index;
            let spine=crate::minnesota::kettle_divider(source)&&!crate::minnesota::kettle_channel(source);
            let local=[map_origin[0]+t.column as i32,map_origin[1]+t.row as i32];
            if (rim||spine)&&shape_for_source(source)!=CellShape::Water
                && crate::minnesota::snow_at(frame.and_then(|f|f.snow_ground),map,local.map(|v|v as f32))>0.45 {
                outdoor_stone::append_kettle_winter(&mut mesh.solid,positions,normal,geometry,map_origin,spine);
                continue;
            }
        }
        if map == "MnDevilsKettle"
            && let Some(i) = sampled_cell(&uvs, geometry)
            && crate::minnesota::kettle_divider(&cells[i].source)
            && !crate::minnesota::kettle_channel(&cells[i].source)
        {
            minnesota_banks::divider_face(&mut mesh.solid, positions, normal, geometry);
            continue;
        }
        // Actual native Rochester pine halves use a stock Modern path donor;
        // the path/paver classifier must not reassign that borrowed texture's
        // ground material to their already claimed WALL woodland footprint.
        // Require the complete half-crown, exact owner and original full-cell
        // level face; all neighboring public path and plaza faces stay stone.
        if normal == [0.,1.,0.] && !background_floor
            && let Some(i)=owned
            && super::rochester_forest_backing::complete(map,map_origin,i,cells,geometry,&mesh.authored_cells,frame)
        {
            let(w,e,n,s)=geometry.bounds(i%geometry.width,i/geometry.width);
            let y=positions[0][1];
            if positions==[[w,y,n],[w,y,s],[e,y,s],[e,y,n]] {
                finish.append_surface(&mut mesh.solid,GroundMaterial::Lawn,positions);
                continue;
            }
        }
        // Native Moorhead civic $00 Green plots have a distinctive muted
        // Red River turf in the classic view, not the generic yellow lawn.
        // Verify the actual (unsampled) level source before replacing its one
        // floor with graded green samples and separately rooted mown blades.
        if normal == [0.,1.,0.] && !background_floor && let Some(i)=owned
            && sampled_cell(&uvs,geometry)==Some(i) && mesh.authored_cells[i].is_none() {
            let tile=cells[i];
            let local=[map_origin[0]+tile.column as i32,map_origin[1]+tile.row as i32];
            if super::moorhead_civic_turf::source(map,local,tile) {
                let (w,e,n,s)=geometry.bounds(i%geometry.width,i/geometry.width);
                if positions==[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]] {
                    let snow=crate::minnesota::snow_at(frame.and_then(|f|f.snow_ground),map,local.map(|v|v as f32+0.5));
                    let paint=|p:[f32;3]| {
                        let point=[local[0]as f32+(p[0]-w)/geometry.tile_width,local[1]as f32+(p[2]-n)/geometry.tile_height];
                        let mut color=super::moorhead_civic_turf::color(point,snow);
                        let dark=finish.darkness(p);for v in &mut color[..3]{*v*=1.-dark;}
                        color
                    };
                    let first=mesh.solid.positions.len();
                    super::moorhead_civic_turf::append_floor(&mut mesh.solid,[w,e,n,s],0.,&paint);
                    finish.tag_floor(&mut mesh.solid,first,GroundMaterial::Lawn);
                    minnesota_turf::append(&mut mesh.solid,positions,geometry,local,true,snow,paint);
                    continue;
                }
            }
        }
        // The open Gym/Market forecourts are original compacted path, not the
        // adjacent limestone courses. Its actual LCD winter surface is cold
        // snow, not the generic warm tan path material.
        if normal == [0.,1.,0.] && !background_floor && let Some(i)=owned
            && sampled_cell(&uvs,geometry)==Some(i) && mesh.authored_cells[i].is_none() {
            let tile=cells[i];
            let local=[map_origin[0]+tile.column as i32,map_origin[1]+tile.row as i32];
            if super::mankato_gym_forecourt::source(map,local,tile) {
                let(w,e,n,s)=geometry.bounds(i%geometry.width,i/geometry.width);
                let snow=crate::minnesota::snow_at(frame.and_then(|f|f.snow_ground),map,local.map(|v|v as f32+0.5));
                if snow>0. && positions==[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]] {
                    let paint=|p:[f32;3]| {
                        let point=[local[0]as f32+(p[0]-w)/geometry.tile_width,local[1]as f32+(p[2]-n)/geometry.tile_height];
                        let mut color=super::mankato_gym_forecourt::color(point,finish.color(GroundMaterial::Path,p),snow);
                        let dark=finish.darkness(p);for v in &mut color[..3]{*v*=1.-dark*snow;}
                        color
                    };
                    super::mankato_gym_forecourt::append(&mut mesh.solid,[w,e,n,s],paint);
                    continue;
                }
            }
        }
        // Native Mankato city lawn around the real Market and ornamental
        // pond: retain its bright green source role rather than straw clay.
        // The flower itself stays on its exact animated owner; only its
        // verified ground donor plate is recolored.
        if normal == [0.,1.,0.] && !background_floor && let Some(i)=owned {
            let tile=cells[i];let local=[map_origin[0]+tile.column as i32,map_origin[1]+tile.row as i32];
            let donor=sampled_cell(&uvs,geometry);
            let flower=tile.source.metatile_id==4 && tile.source.tile_index==3;
            let ground_ok=if flower {mesh.authored_cells[i]==Some("johto/flowers") && donor.is_some_and(|j|cells[j].source.tileset_id.as_ref()=="johto" && cells[j].source.tile_index==5)}else{mesh.authored_cells[i].is_none() && donor==Some(i)};
            if ground_ok && super::mankato_civic_turf::source(map,local,tile) {
                let(w,e,n,s)=geometry.bounds(i%geometry.width,i/geometry.width);
                if positions==[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]] {
                    let snow=crate::minnesota::snow_at(frame.and_then(|f|f.snow_ground),map,local.map(|v|v as f32+0.5));
                    let paint=|p:[f32;3]| {
                        let point=[local[0]as f32+(p[0]-w)/geometry.tile_width,local[1]as f32+(p[2]-n)/geometry.tile_height];
                        let mut color=super::mankato_civic_turf::color(point,snow);
                        let dark=finish.darkness(p);for v in &mut color[..3]{*v*=1.-dark;}
                        color
                    };
                    let first=mesh.solid.positions.len();
                    super::moorhead_civic_turf::append_floor(&mut mesh.solid,[w,e,n,s],0.,&paint);
                    finish.tag_floor(&mut mesh.solid,first,GroundMaterial::Lawn);
                    if !flower {minnesota_turf::append(&mut mesh.solid,positions,geometry,local,true,snow,paint);}
                    continue;
                }
            }
        }
        let material = sampled_cell(&uvs, geometry).and_then(|i| {
            let t = cells[i];
            // Animated foreground and priority overlays remain their actual
            // native art even if the same grayscale ground pixel is reused.
            if t.priority && northstar_native_ground::material(&t.source).is_some() {
                return None;
            }
            if normal[1]>0.999 && positions.iter().all(|p|p[1].abs()<0.001)
                && let Some(m)=minneapolis_medical_street(map,[map_origin[0]+t.column as i32,map_origin[1]+t.row as i32],t) { return Some(m); }
            if normal[1] > 0.999
                && positions.iter().all(|p| p[1].abs() < 0.001)
                && rochester_campus_paving(map,[map_origin[0]+t.column as i32,map_origin[1]+t.row as i32],t)
            {
                return Some(GroundMaterial::Pavers);
            }
            kanto_shallow_bank_surface(
                &positions,
                normal,
                &uvs,
                i,
                cells,
                geometry,
                &mesh.authored_cells,
            )
            .or_else(|| {
                surface_material(
                    map,
                    &positions,
                    normal,
                    &cells[i].source,
                    cells,
                    geometry,
                    &mesh.authored_cells,
                )
            })
        });
        if let Some(material) = material {
            if map == "MnBoundaryWaters"
                && material == GroundMaterial::Path
                && normal == [0., 1., 0.]
                && let Some(i) = owned
                && mesh.authored_cells[i].is_none()
                && sampled_cell(&uvs, geometry) == Some(i)
                && cells[i].source.tileset_id.as_ref() == "mn_boundary_safari"
                && matches!(cells[i].source.metatile_id, 0x87..=0x89)
            {
                ground_cover::survey_gravel(
                    &finish,
                    &mut mesh.solid,
                    positions,
                    cells[i].source.tile_index,
                );
            }
            if material == GroundMaterial::Water
                && normal[1] > 0.999
                && matches!(map, "NationalPark" | "NationalParkBugContest")
                && sampled_cell(&uvs, geometry).is_some_and(|i| {
                    cells[i].source.tileset_id.as_ref() == "park"
                        && cells[i].source.tile_index == 0x14
                })
                && let Some(center) = fountain_center
            {
                // Keep the exact pool plane and source clock. Only a complete
                // authored fountain supplies its local ripple origin.
                super::park_fountain_basin::append_pool_surface(
                    &mut mesh.solid,
                    positions,
                    center,
                    geometry.tile_height,
                );
                continue;
            }
            // This native floor is buried by the proved bank cap. Finishing
            // its paint also generated loose detail which terraces lifted
            // onto that cap, creating overlapping cards and surface flicker.
            if normal == [0., 1., 0.]
                && matches!(material, GroundMaterial::Lawn | GroundMaterial::Path)
                && let Some(owner) = owned
                && complete_kanto_shallow_bank(owner, cells, geometry)
                && mesh.authored_cells[owner].is_none()
                && shape_for_source(&cells[owner].source).surface_height(geometry.tile_height)
                    == geometry.tile_height * crate::profile::JUMP_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT
            {
                let (w, e, n, s) = geometry.bounds(owner % geometry.width, owner / geometry.width);
                if positions == [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]] {
                    continue;
                }
            }
            if material == GroundMaterial::Water
                && normal[1] > 0.999
                && let Some(i) = sampled_cell(&uvs, geometry)
                && let Some(uvs) =
                    minnesota_banks::current_uvs(map, frame, cells, geometry, i, uvs, &mut currents)
            {
                // Keep authenticated pool water on its original atlas UVs
                // so the source-phase shader can draw continuous currents.
                // Painting it into the solid mesh discarded that clock and
                // left only static short ripple bars on a uniform plane.
                append_quad_colors(
                    &mut mesh.textured,
                    positions,
                    normal,
                    uvs,
                    old.colors[base..base + 4].try_into().unwrap(),
                );
                continue;
            }
            let painted_start = mesh.solid.positions.len();
            if material == GroundMaterial::Shore
                && sampled_cell(&uvs, geometry)
                    .is_some_and(|i| crate::forest::forest_shore_shape(&cells[i].source).is_some())
            {
                // The forest pond's exact rocky rim uses a damp native mineral
                // finish, sharing the existing closed water-face geometry.
                let first = mesh.solid.positions.len();
                ledge_finish::append_unpainted_shore(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                    [[0.38, 0.41, 0.34], [0.20, 0.23, 0.18]],
                );
                if normal[1] > 0.999 {
                    let owner = sampled_cell(&uvs, geometry).unwrap();
                    let source = &cells[owner].source;
                    let (w, e, n, s) =
                        geometry.bounds(owner % geometry.width, owner / geometry.width);
                    for vertex in first..mesh.solid.positions.len() {
                        let p = mesh.solid.positions[vertex];
                        let x = ((p[0] - w) / (e - w)).clamp(0., 1.);
                        let z = ((p[2] - n) / (s - n)).clamp(0., 1.);
                        let across = match source.tile_index {
                            0x1b => x,
                            0x19 => 1. - x,
                            0x2a => z,
                            0x09 => x * z,
                            0x0b => (1. - x) * z,
                            _ => 1.,
                        };
                        let mx =
                            (p[0] - geometry.origin_x) / geometry.tile_width + map_origin[0] as f32;
                        let mz = (p[2] - geometry.origin_z) / geometry.tile_height
                            + map_origin[1] as f32;
                        let rough = meadow_noise(mx * 2.1 + 31., mz * 2.1 - 17.) * 0.16;
                        let t = ((across + rough - 0.12) / 0.62).clamp(0., 1.);
                        let stone = t * t * (3. - 2. * t);
                        let humus = finish.color(GroundMaterial::Lawn, p);
                        for c in 0..3 {
                            mesh.solid.colors[vertex][c] =
                                humus[c] * (1. - stone) + mesh.solid.colors[vertex][c] * stone;
                        }
                    }
                    // The dry shoulder shares the forest floor's material
                    // projection, keeping its pigment continuous at the seam.
                    finish.tag_floor(&mut mesh.solid, first, GroundMaterial::Lawn);
                    // Small stones and fallen leaves are retained in the dry
                    // source bank cell. Nothing is placed on swimmable water.
                    forest_floor::append_scatter(
                        &mut mesh.solid,
                        positions,
                        geometry,
                        [
                            owner as i32 % geometry.width as i32 + map_origin[0],
                            owner as i32 / geometry.width as i32 + map_origin[1],
                        ],
                        true,
                        false,
                    );
                }
                continue;
            }
            if material == GroundMaterial::Shore
                && sampled_cell(&uvs, geometry).is_some_and(|i| {
                    matches!(
                        cells[i].source.tileset_id.as_ref(),
                        "johto" | "johto_modern"
                    )
                })
            {
                // Both the dry shelf and water face are fractured 3D rock.
                ledge_finish::append_shore(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                    [[0.51, 0.43, 0.29], [0.29, 0.27, 0.20]],
                );
                continue;
            }
            if material == GroundMaterial::Stone
                && (owned_rock_surface(&positions, normal, cells, geometry)
                    || map == "BattleTowerOutside"
                        && sampled_cell(&uvs, geometry).is_some_and(|i| {
                            super::outdoor_mountains::permanent(
                                &cells[i].source,
                                shape_for_source(&cells[i].source),
                            )
                        })
                    || sampled_cell(&uvs, geometry).is_some_and(|i| {
                        matches!(
                            cells[i].source.tileset_id.as_ref(),
                            "johto" | "johto_modern"
                        ) && cells[i].source.metatile_id == 0x0a
                    }))
            {
                // The byte-identical $0a drawing shares one mineral finish
                // across towns and routes, including coastal copies.
                // Mountain cap/face samples belong to the same ochre source
                // family. A map-name-dependent slate finish left dark gravel
                // strips through Blackthorn's otherwise joined canyon walls.
                outdoor_stone::append_canyon(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                );
                continue;
            }
            if material == GroundMaterial::Ice && crate::minnesota::outdoors(map) {
                if let Some(i)=sampled_cell(&uvs,geometry).filter(|&i|cells[i].source.tileset_id.as_ref()=="mn_live_ice") {
                    let t=cells[i];let x=map_origin[0]+t.column as i32;let y=map_origin[1]+t.row as i32;
                    let p=crystal_core::world::map::TilePosition::new(x.div_euclid(2)as i16,y.div_euclid(2)as i16);
                    let river=crystal_core::northstar::winter_water::river_ice_at(map,p)&&!crystal_core::northstar::winter_water::standing_basin(map,p);
                    if river && normal[1]>0.99 {
                        ice_ground::append_river_shore(&mut mesh.solid,positions,geometry,map_origin,cells);
                    } else if river && normal[1].abs()<0.1 {
                        ice_ground::append_river_face(&mut mesh.solid,positions,normal,geometry,map_origin);
                    } else {ice_ground::append_lake_shore(&mut mesh.solid,positions,geometry,map_origin,cells);}
                }else{ice_ground::append(&mut mesh.solid, positions, true, geometry, map_origin);}
                continue;
            }
            if (map.starts_with("IcePath") || crate::minnesota::ice_cave(map))
                && normal[1] > 0.999
                && positions.iter().all(|p| p[1].abs() < 0.001)
                && matches!(material, GroundMaterial::Stone | GroundMaterial::Ice)
                && sampled_cell(&uvs, geometry)
                    .is_some_and(|i| cells[i].source.tileset_id.as_ref() == "ice_path")
            {
                ice_ground::append_blended(
                    &mut mesh.solid,
                    positions,
                    material == GroundMaterial::Ice,
                    geometry,
                    map_origin,
                    cells,
                );
                continue;
            }
            let center = positions.iter().fold([0.0; 3], |mut a, p| {
                for i in 0..3 {
                    a[i] += p[i] * 0.25;
                }
                a
            });
            // A bank run can borrow path paint for its grassy side verge.
            // Resolve the cap by its owned source cell, not the borrowed UV.
            let bank_verge = normal[1] > 0.999
                && positions
                    .iter()
                    .all(|p| (p[1] - positions[0][1]).abs() < 0.001)
                && cell_at(geometry, center[0], center[2]).is_some_and(|i| {
                    let source = &cells[i].source;
                    shallow_bank_source(source)
                        && matches!(source.tile_index, 0x3b | 0x3d)
                        && matches!(
                            shape_for_source(source),
                            CellShape::Flat
                                | CellShape::RaisedTop {
                                    solid: SolidKind::Bank,
                                    ..
                                }
                                | CellShape::LedgeBand { .. }
                        )
                });
            if bank_verge {
                finish.append_surface(&mut mesh.solid, GroundMaterial::Lawn, positions);
                continue;
            }
            if material == GroundMaterial::Bank
                && normal[1] > 0.999
                && positions
                    .iter()
                    .all(|p| (p[1] - positions[0][1]).abs() < 0.001)
                && sampled_cell(&uvs, geometry)
                    .is_some_and(|i| shallow_bank_source(&cells[i].source))
            {
                finish.append_surface(&mut mesh.solid, GroundMaterial::Lawn, positions);
                continue;
            }
            if material == GroundMaterial::Bank {
                let forest_first = mesh.solid.positions.len();
                if sampled_cell(&uvs, geometry).is_some_and(|i| {
                    forest_bank_surface(
                        &positions,
                        normal,
                        &cells[i].source,
                        cells,
                        geometry,
                        &mesh.authored_cells,
                    ) == Some(GroundMaterial::Bank)
                }) && ledge_finish::append(
                    &mut mesh.solid,
                    positions,
                    normal,
                    geometry,
                    map_origin,
                ) {
                    mesh.solid.uvs[forest_first..].fill([0.; 2]);
                    continue;
                }
                let owner = sampled_cell(&uvs, geometry).filter(|&i| {
                    cells[i].source.tileset_id.as_ref() == "johto"
                        && shallow_bank_source(&cells[i].source)
                });
                if sampled_cell(&uvs, geometry)
                    .is_some_and(|i| complete_kanto_shallow_bank(i, cells, geometry))
                {
                    // A connected bank may borrow its UV sample from a
                    // different cell. Retain the geometric owner for the
                    // cumulative terrace pass, including protruding rim detail.
                    let owner = cell_at(
                        geometry,
                        center[0] - normal[0] * geometry.tile_width * 0.001,
                        center[2] - normal[2] * geometry.tile_height * 0.001,
                    )
                    .filter(|&i| complete_kanto_shallow_bank(i, cells, geometry));
                    let first = mesh.solid.positions.len();
                    // The directed closed lip owns the rim stones. Retain
                    // only sealed support here, never the old protruding rocks.
                    if ledge_finish::append_support_face(
                        &mut mesh.solid,
                        positions,
                        normal,
                        geometry,
                        map_origin,
                    ) {
                        if let Some(owner) = owner {
                            super::ledge_approach::mark_bank_surface(&mut mesh.solid, first, owner);
                        }
                        continue;
                    }
                }
                if let Some(owner) = owner {
                    let first = mesh.solid.positions.len();
                    let append_bank = if map == "BlackthornCity" {
                        ledge_finish::append_support_face
                    } else {
                        ledge_finish::append
                    };
                    if append_bank(&mut mesh.solid, positions, normal, geometry, map_origin) {
                        super::ledge_approach::mark_bank_surface(&mut mesh.solid, first, owner);
                        continue;
                    }
                }
            }
            // Native raised lawn/path caps need the same fine contact and
            // blending finish as the floor. Verify their source and datum;
            // borrowed wall paint must never authorize a raised surface.
            let native_bank_cap = matches!(material, GroundMaterial::Lawn | GroundMaterial::Path)
                && cell_at(geometry, center[0], center[2]).is_some_and(|i| {
                    let source = &cells[i].source;
                    let shape = shape_for_source(source);
                    let height = shape.surface_height(geometry.tile_height);
                    (shallow_bank_source(source)
                        || complete_kanto_shallow_bank(i, cells, geometry)
                        || crate::forest::forest_ledge_shape(source).is_some())
                        && height > 0.0
                        && matches!(
                            shape,
                            CellShape::RaisedTop {
                                solid: SolidKind::Bank,
                                ..
                            } | CellShape::LedgeBand { .. }
                        )
                        && positions.iter().all(|p| (p[1] - height).abs() < 0.001)
                });
            if normal[1] > 0.999
                && (positions[0][1].abs() < 0.001
                    || native_bank_cap
                    || (map == "Route29"
                        && matches!(material, GroundMaterial::Lawn | GroundMaterial::Path)))
            {
                finish.append_surface(&mut mesh.solid, material, positions);
            } else {
                append_quad_colors(
                    &mut mesh.solid,
                    positions,
                    normal,
                    [[0.0; 2]; 4],
                    positions.map(|p| finish.color(material, p)),
                );
                // The approach can have distinct normals at its four
                // corners. Painting unchanged geometry must retain them.
                let start = mesh.solid.normals.len() - 4;
                mesh.solid.normals[start..].copy_from_slice(&old.normals[base..base + 4]);
            }
            if material == GroundMaterial::Water && normal[1] > 0.999 {
                if matches!(map, "NationalPark" | "NationalParkBugContest") {
                    // Proven park water carries stable source coordinates for
                    // moving pigment; the authored floor and atlas stay intact.
                    for i in painted_start..mesh.solid.positions.len() {
                        let p = mesh.solid.positions[i];
                        mesh.solid.uvs[i] = [
                            50000.
                                + (p[0] - geometry.origin_x) / geometry.tile_width
                                + map_origin[0] as f32,
                            -50000.
                                + (p[2] - geometry.origin_z) / geometry.tile_height
                                + map_origin[1] as f32,
                        ];
                    }
                } else {
                    let start = mesh.solid.colors.len();
                    append_water_ripple(&mut mesh.solid, &positions, geometry, map_origin);
                    if finish.cerulean_pool {
                        for color in &mut mesh.solid.colors[start..] {
                            *color = [0.24, 0.48, 0.88, 1.];
                        }
                    }
                }
            }
            if background_floor {
                finish.tag_floor(&mut mesh.solid, painted_start, material);
            }
        } else {
            append_quad_colors(
                &mut mesh.textured,
                positions,
                normal,
                uvs,
                old.colors[base..base + 4].try_into().unwrap(),
            );
            let start = mesh.textured.normals.len() - 4;
            mesh.textured.normals[start..].copy_from_slice(&old.normals[base..base + 4]);
        }
    }
    cave_cliff::scarps(&mut mesh.solid, shallow_cave_faces, geometry, map_origin);
    cave_finish::blend_wall_feet(&mut mesh.solid, cells, geometry, map_origin);
    cave_finish::weather_shelf_lips(&mut mesh.solid, cells, geometry, map_origin);
    cave_finish::weather_shelf_lips(&mut mesh.textured, cells, geometry, map_origin);
    if cave_trace {
        eprintln!(
            "cave finish {map}: {cave_faces} of {} faces",
            old.positions.len() / 4
        );
    }
    // Carry the existing strips into the same finished material domain. Park
    // masonry is known ground too; retaining its repeated native texture
    // leaves a raw pixel band beyond an otherwise finished promenade.
    let background_material = mesh.background.as_ref().and_then(|background| {
        ground_material(&background.source).filter(|m| {
            matches!(
                m,
                GroundMaterial::Lawn | GroundMaterial::Path | GroundMaterial::Pavers
            )
        })
    });
    if let Some(material) = background_material {
        let background = mesh.background.take().unwrap();
        let [column, row] = background.source_cell;
        let (map, map_origin) = frame.map_or((map, map_origin), |frame| {
            (
                frame.scenery_map_at(column as u32, row as u32),
                frame
                    .scenery_grid_origin_at(column as u32, row as u32)
                    .to_array(),
            )
        });
        let tileset = background.source.tileset_id.as_ref();
        let (forest, johto) = styles.get(map).copied().unwrap_or((
            tileset == "forest",
            matches!(tileset, "johto" | "johto_modern"),
        ));
        finish.select_source_style(map, map_origin, forest, johto, frame.and_then(|f| f.snow_ground));
        for base in (0..background.mesh.positions.len()).step_by(4) {
            let positions: [[f32; 3]; 4] = background.mesh.positions[base..base + 4]
                .try_into()
                .unwrap();
            let first = mesh.solid.positions.len();
            append_quad_colors(
                &mut mesh.solid,
                positions,
                background.mesh.normals[base],
                [[0.0; 2]; 4],
                positions.map(|p| finish.color(material, p)),
            );
            finish.tag_floor(&mut mesh.solid, first, material);
        }
    }
}

#[cfg(test)]
#[path = "background_finish_tests.rs"]
mod background_finish_tests;

#[cfg(test)]
mod tests {
    use super::super::tests::{frame, source_with_tile};
    use super::*;
    use bevy::prelude::IVec2;
    #[test]
    fn source_owned_ground_retains_palette_grain_and_geometry_across_handoff() {
        use crystal_render_api::VisualSourceRegion;
        let mut before = frame(20, 4, vec![source_with_tile(1, 0, 0, 6); 80]);
        before.map_id = "Route29".into();
        before.grid_origin = IVec2::new(72, 0);
        before.source_regions = vec![
            VisualSourceRegion {
                map_id: "Route29".into(),
                origin: IVec2::ZERO,
                size: bevy::prelude::UVec2::new(80, 40),
            },
            VisualSourceRegion {
                map_id: "NewBarkTown".into(),
                origin: IVec2::new(80, 0),
                size: bevy::prelude::UVec2::new(40, 40),
            },
        ]
        .into();
        let mut after = before.clone();
        after.map_id = "NewBarkTown".into();
        after.grid_origin -= IVec2::new(80, 0);
        after.source_regions = vec![
            VisualSourceRegion {
                map_id: "NewBarkTown".into(),
                origin: IVec2::ZERO,
                size: bevy::prelude::UVec2::new(40, 40),
            },
            VisualSourceRegion {
                map_id: "Route29".into(),
                origin: IVec2::new(-80, 0),
                size: bevy::prelude::UVec2::new(80, 40),
            },
        ]
        .into();
        let g = geometry(&before);
        let render = |frame: &VisualWorldFrame| {
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 80],
                footing_heights: vec![0.; 80],
                ..Default::default()
            };
            for i in 0..80 {
                let (w, e, n, s) = g.bounds(i % 20, i / 20);
                append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(i % 20, i / 20));
            }
            polish_world_surfaces_from_frame(
                &mut mesh,
                frame,
                &cells,
                &g,
                &vec![CellShape::Flat; 80],
            );
            mesh
        };
        let first = render(&before);
        let second = render(&after);
        assert!(!first.solid.positions.is_empty());
        assert_eq!(first.solid.positions, second.solid.positions);
        assert_eq!(first.solid.indices, second.solid.indices);
        assert_eq!(
            first.solid.colors, second.solid.colors,
            "source palette and grain must not change at the handoff"
        );
        assert_eq!(
            first.solid.uvs, second.solid.uvs,
            "shader ground coordinates stay in the owning map"
        );
        assert_eq!(first.textured.positions, second.textured.positions);
        let mut legacy = before.clone();
        legacy.source_regions = Default::default();
        assert_ne!(
            first.solid.colors,
            render(&legacy).solid.colors,
            "the connected town must receive town pigment while the route still owns the camera"
        );
    }
    #[test]
    fn named_outdoor_sites_finish_the_same_rock_platform_without_reclassifying_support() {
        let mut source = source_with_tile(0x0a, 0, 0, 0x2b);
        source.tileset_id = "johto".into();
        let f = frame(1, 1, vec![source.clone()]);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = geometry(&f);
        let (w, e, n, s) = g.bounds(0, 0);
        let shape = shape_for_source(&source);
        let y = shape.surface_height(g.tile_height);
        let cap = [[w, y, n], [w, y, s], [e, y, s], [e, y, n]];
        for map in [
            "RuinsOfAlphOutside",
            "LakeOfRage",
            "SilverCaveOutside",
            "MountMoonSquare",
            "Route26",
            "BlackthornCity",
        ] {
            assert_eq!(
                surface_material(map, &cap, [0., 1., 0.], &source, &cells, &g, &[None]),
                Some(GroundMaterial::Stone),
                "{map}"
            );
            // Folded side/cap courses may borrow the path sample. The source
            // owner, rather than that borrowed pigment, still owns the rock.
            let mut borrowed = source.clone();
            borrowed.metatile_id = 1;
            borrowed.tile_index = 6;
            assert_eq!(
                surface_material(map, &cap, [0., 1., 0.], &borrowed, &cells, &g, &[None]),
                Some(GroundMaterial::Stone)
            );
        }
        for map in [
            "IlexForest",
            "UnionCave1F",
            "RuinsOfAlphInnerChamber",
            "UnseenInterior",
        ] {
            assert_ne!(
                surface_material(map, &cap, [0., 1., 0.], &source, &cells, &g, &[None]),
                Some(GroundMaterial::Stone),
                "{map}"
            );
        }
        assert_eq!(shape_for_source(&source), shape);
        assert_eq!(
            shape.surface_height(g.tile_height),
            g.tile_height * crate::profile::MOUNTAIN_LEDGE_HEIGHT / SOURCE_TILE_HEIGHT
        );
        for (block, tile) in [(1, 5), (7, 0x14)] {
            let mut source = source_with_tile(block, 0, 0, tile);
            source.tileset_id = "johto".into();
            let f = frame(1, 1, vec![source.clone()]);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let g = geometry(&f);
            let (w, e, n, s) = g.bounds(0, 0);
            let y = shape_for_source(&source).surface_height(g.tile_height);
            let cap = [[w, y, n], [w, y, s], [e, y, s], [e, y, n]];
            assert_ne!(
                surface_material(
                    "RuinsOfAlphOutside",
                    &cap,
                    [0., 1., 0.],
                    &source,
                    &cells,
                    &g,
                    &[None]
                ),
                Some(GroundMaterial::Stone)
            );
        }
    }

    #[test]
    fn tower_backdrop_finishes_the_connected_routes_proven_mountain_faces() {
        let mut s = source_with_tile(0x69, 3, 2, 0x3d);
        s.tileset_id = "johto".into();
        let f = frame(1, 1, vec![s.clone()]);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = geometry(&f);
        let p = [[8., 0., 0.], [8., 16., 0.], [8., 16., 8.], [8., 0., 8.]];
        assert_eq!(
            surface_material(
                "BattleTowerOutside",
                &p,
                [1., 0., 0.],
                &s,
                &cells,
                &g,
                &[None]
            ),
            Some(GroundMaterial::Stone)
        );
        let mut lawn = s;
        lawn.metatile_id = 1;
        lawn.tile_index = 5;
        assert!(!super::super::outdoor_mountains::permanent(
            &lawn,
            shape_for_source(&lawn)
        ));
    }

    #[test]
    fn battle_tower_forecourt_uses_level_flagstones_without_promoting_lawn_or_native_brick() {
        let mut source = source_with_tile(0, 0, 0, 0x06);
        source.tileset_id = "battle_tower_outside".into();
        assert_eq!(ground_material(&source), Some(GroundMaterial::Pavers));
        for (tile, expected) in [
            (0x05, Some(GroundMaterial::Lawn)),
            (0x2f, None),
            (0x14, None),
        ] {
            let mut other = source.clone();
            other.tile_index = tile;
            assert!(!tower_courtyard_source(&other));
            assert_eq!(ground_material(&other), expected);
        }
        let mut johto = source.clone();
        johto.tileset_id = "johto".into();
        assert_eq!(ground_material(&johto), Some(GroundMaterial::Path));
        for block in [0x2d, 0x2f, 0x0c, 0x0d, 0x08] {
            for x in 0..4 {
                for y in 0..4 {
                    let mut approach = source.clone();
                    approach.tile_index = 0;
                    approach.metatile_id = block;
                    approach.subtile_column = x;
                    approach.subtile_row = y;
                    assert_eq!(
                        tower_courtyard_source(&approach),
                        y < 2
                            && match block {
                                0x2d | 0x2f => x >= 2,
                                0x0c => true,
                                0x0d => x < 2,
                                _ => false,
                            }
                    );
                }
            }
        }
        let f = frame(4, 4, vec![source; 16]);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = geometry(&f);
        let finish = GroundFinish::new("BattleTowerOutside", &cells, &g, [0, 0]);
        assert!(finish.tower_courtyard);
        let mut mesh = SurfaceMeshData::default();
        let (w, e, n, s) = g.bounds(1, 1);
        finish.append_surface(
            &mut mesh,
            GroundMaterial::Pavers,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        );
        assert!(
            mesh.positions.len() > 24,
            "flagstones have real disjoint joints"
        );
        assert!(
            mesh.positions.iter().all(|p| p[1] == 0.),
            "paving never changes the walking datum"
        );
    }

    #[test]
    fn ilex_pine_recipe_requires_complete_source_art_and_keeps_footing() {
        let sources = (0..4)
            .flat_map(|row| {
                (0..4).map(move |column| {
                    let tile = if row < 2 && column < 2 {
                        0x26 + row * 16 + column
                    } else {
                        1
                    };
                    let mut source = source_with_tile(0, column as u8, row as u8, tile);
                    source.tileset_id = "forest".into();
                    source
                })
            })
            .collect();
        let f = frame(4, 4, sources);
        let g = geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let shapes = vec![CellShape::Flat; 16];
        let p = TreePlacement {
            column: 0,
            row: 0,
            width: 2,
            height: 2,
            ground_tile_index: 1,
            ground_metatile_id: None,
            base_height: 0.,
            rounded: true,
            outline_mask: true,
            remove_all_ground: false,
            card_thickness: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            footing_heights: vec![0.; 16],
            ..Default::default()
        };
        let mut claimed = vec![false; 16];
        let recipe = claim_grove(
            &mut mesh,
            &cells,
            &shapes,
            &g,
            "IlexForest",
            p,
            &mut claimed,
            [0, 0],
        )
        .expect("complete native forest drawing");
        assert_eq!(recipe.family, crate::foliage::GroveFamily::JohtoPine);
        assert_eq!(claimed.iter().filter(|&&c| c).count(), 4);
        assert!(mesh.footing_heights.iter().all(|&height| height == 0.));
        assert_eq!(mesh.authored_cells[0], Some("johto/tree"));
        let mut changed = f.tiles.clone();
        changed[0].source.tile_index = 1;
        assert!(
            modeled_tree_ground(
                "IlexForest",
                &changed.iter().collect::<Vec<_>>(),
                &shapes,
                &g,
                p
            )
            .is_none()
        );
    }
    #[test]
    fn grove_ground_borrows_paint_without_borrowing_a_bank_height() {
        let f = frame(
            4,
            4,
            (0..4)
                .flat_map(|y| {
                    (0..4).map(move |x| {
                        if x >= 2 {
                            source_with_tile(
                                0x05,
                                x,
                                y,
                                (if y == 0 {
                                    0x1e
                                } else if y == 3 {
                                    0x3e
                                } else {
                                    0x2e
                                }) + (x - 2) as u16,
                            )
                        } else {
                            source_with_tile(if x == 0 && y == 0 { 0x57 } else { 0x00 }, x, y, 5)
                        }
                    })
                })
                .collect(),
        );
        let g = geometry(&f);
        for foreign in [false, true] {
            let mut tiles = f.tiles.clone();
            if foreign {
                for tile in &mut tiles {
                    if tile.column < 2 && !(tile.column == 0 && tile.row == 0) {
                        tile.source.tileset_id = "johto_modern".into();
                    }
                }
            }
            let cells = tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|c| shape_for_source(&c.source))
                .collect::<Vec<_>>();
            assert_eq!(shapes[0].surface_height(g.tile_height), 6.);
            let plot = tree_placements("Route46", &cells, &g)[0];
            let ground = modeled_tree_ground("Route46", &cells, &shapes, &g, plot).unwrap();
            assert_eq!(
                ground,
                if foreign { 0 } else { 1 },
                "prefer level same-atlas lawn"
            );
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                footing_heights: vec![0.; 16],
                ..Default::default()
            };
            let mut claimed = vec![false; 16];
            claim_grove(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                "Route46",
                plot,
                &mut claimed,
                [0, 0],
            )
            .unwrap();
            assert!(
                mesh.textured
                    .positions
                    .iter()
                    .all(|p| p[1] == plot.base_height)
            );
            assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
            let (u0, u1, v0, v1) = g.uv(ground % 4, ground / 4);
            assert!(
                mesh.textured
                    .uvs
                    .iter()
                    .all(|uv| (u0..=u1).contains(&uv[0]) && (v0..=v1).contains(&uv[1]))
            );
        }
    }

    #[test]
    fn mixed_small_tree_corner_variants_replace_complete_art_only() {
        for (block, column, row) in [(0x3c, 0, 0), (0x3d, 2, 0), (0x3e, 0, 2), (0x3f, 2, 2)] {
            let f = frame(
                4,
                4,
                (0..4)
                    .flat_map(|y| {
                        (0..4).map(move |x| {
                            let tile = if (column..column + 2).contains(&x)
                                && (row..row + 2).contains(&y)
                            {
                                [[0x1e, 0x1f], [0x3e, 0x3f]][(y - row) as usize]
                                    [(x - column) as usize]
                            } else {
                                5
                            };
                            source_with_tile(block, x, y, tile)
                        })
                    })
                    .collect(),
            );
            let g = geometry(&f);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|c| shape_for_source(&c.source))
                .collect::<Vec<_>>();
            let plots = tree_placements("Route36", &cells, &g);
            assert_eq!(plots.len(), 1, "block {block:02x}");
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                footing_heights: vec![0.; 16],
                ..Default::default()
            };
            let mut claimed = vec![false; 16];
            let recipe = claim_grove(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                "Route36",
                plots[0],
                &mut claimed,
                [0, 0],
            )
            .expect("complete mixed corner crown");
            assert_eq!(recipe.tile_height, g.tile_height * 0.5);
            assert_eq!(claimed.iter().filter(|&&v| v).count(), 4);
            recipe.append(&mut mesh);
            assert!(mesh.solid.positions.iter().any(|p| p[1] > 12.));
            assert!(mesh.footing_heights.iter().all(|&height| height == 0.));
            // All four crown cells become native foliage; the source texture
            // retained underneath it must be lawn, never the old tree card.
            let lawn = f
                .tiles
                .iter()
                .position(|tile| tile.source.tile_index == 5)
                .unwrap();
            let (u0, u1, v0, v1) = g.uv(lawn % 4, lawn / 4);
            assert!(mesh.textured.positions.iter().all(|p| p[1] == 0.));
            assert!(
                mesh.textured
                    .uvs
                    .iter()
                    .all(|uv| (u0..=u1).contains(&uv[0]) && (v0..=v1).contains(&uv[1]))
            );
            let mut changed = f.tiles.clone();
            changed[row as usize * 4 + column as usize]
                .source
                .tile_index = 5;
            assert!(!complete_mixed_tree(
                &changed.iter().collect::<Vec<_>>(),
                &g,
                plots[0]
            ));
        }
    }
    #[test]
    fn winona_quilt_headbutt_four_native_evergreen_crowns_are_compact_both_seasons() {
        use crate::foliage::{GroveFamily,Tree};
        let mut f=frame(6,4,(0..4).flat_map(|y|(0..6).map(move |x|{
            if x<4 {
                let tile=[[0x1e,0x1f],[0x3e,0x3f]][(y%2) as usize][(x%2) as usize];
                source_with_tile(0x61,x,y,tile)
            } else {
                source_with_tile(2,x%4,y,5)
            }
        })).collect());
        f.map_id="MnWinona".into();f.grid_origin=bevy::prelude::IVec2::new(24,28);
        let g=geometry(&f);
        let cells=f.tiles.iter().collect::<Vec<_>>();
        let shapes=cells.iter().map(|t|shape_for_source(&t.source)).collect::<Vec<_>>();
        let plots=tree_placements(&f.map_id,&cells,&g);
        assert_eq!(plots.len(),4);
        for snow in [false,true] {
            let mut mesh=TerrainMeshData{snow_ground:Some(snow),authored_cells:vec![None;24],
                footing_heights:vec![0.;24],..Default::default()};
            let mut claims=[false;24];
            let mut anchors=Vec::new();
            for plot in &plots {
                assert!(complete_mixed_tree(&cells,&g,*plot));
                let recipe=claim_grove(&mut mesh,&cells,&shapes,&g,&f.map_id,*plot,
                    &mut claims,[24,28]).expect("actual compact four-headbutt source");
                assert_eq!(recipe.family,GroveFamily::Minnesota{
                    tree:if snow{Tree::ScreenCedar.winter_form()}else{Tree::ScreenCedar},kanto:false});
                assert_eq!(recipe.tile_height,g.tile_height*0.56);
                anchors.push(recipe.coordinates);
                recipe.append(&mut mesh);
            }
            anchors.sort();
            assert_eq!(anchors,vec![[24,28],[24,30],[26,28],[26,30]]);
            assert_eq!(claims.iter().filter(|&&p|p).count(),16);
            assert!(mesh.footing_heights.iter().all(|&v|v==0.));
            assert!(mesh.solid.positions.iter().all(|p|p[1]<g.tile_height*2.2));
            assert!(mesh.solid.positions.iter().any(|p|p[1]>g.tile_height*1.4));
        }
        let mut changed=f.tiles.clone();changed[0].source.tile_index=5;
        let changed=changed.iter().collect::<Vec<_>>();
        assert_eq!(plots.iter().filter(|&&p|complete_mixed_tree(&changed,&g,p)).count(),3);
    }

    #[test]
    fn route2_restored_private_crown_uses_only_local_level_kanto_lawn() {
        let mut sources=Vec::new();
        for y in 0..4 {for x in 0..6 {
            let src=if x<4{
                source_with_tile(5,x,y,match y{0=>0x1e,3=>0x3e,_=>0x2e}+u16::from(x%2))
            }else{
                let mut t=source_with_tile(0x0a,x-4,y,0x2c);
                t.tileset_id="kanto".into();t
            };
            sources.push(src);
        }}
        let mut f=frame(6,4,sources);f.map_id="MnR02C00R00".into();
        let g=geometry(&f);
        let cells=f.tiles.iter().collect::<Vec<_>>();
        let shapes=cells.iter().map(|t|shape_for_source(&t.source)).collect::<Vec<_>>();
        let plots=tree_placements(&f.map_id,&cells,&g);
        assert_eq!(plots.len(),2);
        for plot in plots {
            let donor=modeled_tree_ground(&f.map_id,&cells,&shapes,&g,plot).unwrap();
            assert_eq!(cells[donor].source.tileset_id.as_ref(),"kanto");
            assert_eq!(cells[donor].source.tile_index,0x2c);
            assert!(modeled_tree_ground("MnR01C00R00",&cells,&shapes,&g,plot).is_none());
            let mut wrong=shapes.clone();for i in 0..wrong.len(){if i%6>=4{wrong[i]=CellShape::Water;}}
            assert!(modeled_tree_ground(&f.map_id,&cells,&wrong,&g,plot).is_none());
        }
    }

    #[test]
    fn shiner_source_halves_keep_both_families_and_original_height_phase() {
        use crate::foliage::{GroveFamily,Tree};
        let mut count=[0;2];
        for y in (0..72).step_by(4) {for x in (0..128).step_by(2) {
            let p=[x,y]; let Some(h)=crystal_core::northstar::tree_seasons::shiner::half_at("MnR15C00R00",x,y) else {continue;};
            let src=source_with_tile(5,(x%4) as u8,0,0x1e);
            let (clear,scale)=if h.hardwood {(Tree::Oak,if h.short{0.64}else{0.85})}
                else {(Tree::ScreenSpruce,if h.short{0.76}else{1.0})};
            count[usize::from(h.hardwood)]+=1;
            for snow in [false,true] {assert_eq!(shiner_native_crown("MnR15C00R00",p,&src,4,snow),
                Some((GroveFamily::Minnesota{tree:if snow{clear.winter_form()}else{clear},kanto:false},scale)));}
            assert!(shiner_native_crown("MnR15C00R00",p,&src,2,false).is_none());
            assert!(shiner_native_crown("MnR16C00R00",p,&src,4,false).is_none());
        }}
        assert_eq!(count,[286,72]);
    }

    #[test]
    fn route2_removed_tractor_plots_restore_all_native_orchard_crowns_in_both_seasons() {
        use crate::foliage::{GroveFamily, Tree};
        // Both original WALL plots consisted entirely of exact native crown
        // recipes. Normal live/preload projection recovers each as two Johto
        // $05 crowns once the farm-prop override is removed. Keep the real
        // map-local anchors, and a nearby genuine Kanto lawn donor.
        for (origin, width, height) in [([108,44],12u32,12u32),([24,0],16,8)] {
            let stride=width+2;
            let mut sources=Vec::new();
            for y in 0..height { for x in 0..stride {
                let source=if x<width {
                    source_with_tile(5,(x%4) as u8,(y%4) as u8,
                        match y%4 {0=>0x1e,3=>0x3e,_=>0x2e}+u16::from((x%2) as u8))
                } else {
                    let mut t=source_with_tile(0x0a,(x%4) as u8,(y%4) as u8,0x2c);
                    t.tileset_id="kanto".into();t
                };
                // Explicit WALL crowns; lawn is never included in a claim.
                if x<width {assert_eq!(shape_for_source(&source).solid_kind(),SolidKind::Tree);}
                sources.push(source);
            }}
            let mut f=frame(stride,height,sources);
            f.map_id="MnR02C00R00".into();
            let g=geometry(&f);
            let cells=f.tiles.iter().collect::<Vec<_>>();
            let shapes=cells.iter().map(|t|shape_for_source(&t.source)).collect::<Vec<_>>();
            let plots=tree_placements(&f.map_id,&cells,&g);
            assert_eq!(plots.len(),(width*height/8) as usize);
            for snow in [false,true] {
                let mut mesh=TerrainMeshData {
                    snow_ground:Some(snow),
                    authored_cells:vec![None;cells.len()],
                    footing_heights:vec![0.;cells.len()],
                    ..Default::default()
                };
                let mut claimed=vec![false;cells.len()];
                for plot in &plots {
                    let recipe=claim_grove(&mut mesh,&cells,&shapes,&g,&f.map_id,
                        *plot,&mut claimed,origin).expect("removed tractor donor is a complete native crown");
                    let anchor=[origin[0]+plot.column as i32,origin[1]+plot.row as i32];
                    assert_eq!(recipe.coordinates,anchor);
                    let clear=Tree::orchard([anchor[0],anchor[1]+2]);
                    assert!(matches!(clear,Tree::Oak|Tree::Maple));
                    assert_eq!(recipe.family,GroveFamily::Minnesota {
                        tree:if snow {clear.winter_form()} else {clear},kanto:false
                    });
                    assert_eq!(recipe.base_height,0.0);
                    assert!((recipe.tile_height/g.tile_height-0.79).abs()<0.0001);
                }
                assert_eq!(claimed.iter().filter(|v|**v).count(),(width*height) as usize);
                assert!(claimed.iter().enumerate().all(|(i,v)|*v==(i%(stride as usize)<width as usize)));
                assert!(mesh.footing_heights.iter().all(|h|*h==0.0));
                assert!(mesh.textured.positions.iter().all(|p|p[1]==0.0));
            }
        }
    }

    #[test]
    fn staples_corner_crown_keeps_three_quadrants_of_open_lawn() {
        let mut sources = Vec::new();
        for y in 0..4 {
            for x in 0..4 {
                let tile = if x < 2 && y < 2 {
                    [[0x1e, 0x1f], [0x3e, 0x3f]][y][x]
                } else {
                    5
                };
                let mut source = source_with_tile(0x37, x as u8, y as u8, tile);
                source.tileset_id = "johto_modern".into();
                sources.push(source);
            }
        }
        let mut f = frame(4, 4, sources);
        f.map_id = "MnStaplesRailJunction".into();
        let g = geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let plots = tree_placements(&f.map_id, &cells, &g);
        assert_eq!(plots.len(), 1);
        assert_eq!((plots[0].column, plots[0].row), (0, 0));
        assert!(tree_placements("AzaleaTown", &cells, &g).is_empty());
        let shapes = cells
            .iter()
            .map(|c| shape_for_source(&c.source))
            .collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 16],
            footing_heights: vec![0.; 16],
            ..Default::default()
        };
        let mut claimed = [false; 16];
        let grove = claim_grove(
            &mut mesh,
            &cells,
            &shapes,
            &g,
            &f.map_id,
            plots[0],
            &mut claimed,
            [0, 0],
        )
        .expect("northwest tree over a lawn sample");
        grove.append(&mut mesh);
        assert_eq!(claimed, std::array::from_fn(|i| matches!(i, 0 | 1 | 4 | 5)));
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 1.));
        let (u0, u1, v0, v1) = g.uv(2, 0);
        assert!(
            mesh.textured
                .uvs
                .iter()
                .all(|[u, v]| (u0..=u1).contains(u) && (v0..=v1).contains(v))
        );
        f.tiles[5].source.tile_index = 5;
        let clipped = f.tiles.iter().collect::<Vec<_>>();
        assert!(tree_placements(&f.map_id, &clipped, &g).is_empty());
    }

    #[test]
    fn modern_mixed_small_trees_replace_both_complete_phases_without_source_cards() {
        let sources = (0..4)
            .flat_map(|y| {
                (0..8).map(move |x| {
                    let block = if x < 4 { 0x2f } else { 0x3b };
                    let crown = if x < 4 { y < 2 } else { y >= 2 };
                    let tile = if crown {
                        [[0x1e, 0x1f], [0x3e, 0x3f]][y % 2][x % 2]
                    } else {
                        5
                    };
                    let mut source = source_with_tile(block, (x % 4) as u8, y as u8, tile);
                    source.tileset_id = "johto_modern".into();
                    source
                })
            })
            .collect();
        let f = frame(8, 4, sources);
        let g = geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|c| shape_for_source(&c.source))
            .collect::<Vec<_>>();
        let plots = tree_placements("AzaleaTown", &cells, &g);
        assert_eq!(plots.len(), 4);
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; 32],
            footing_heights: vec![0.; 32],
            ..Default::default()
        };
        let mut claimed = vec![false; 32];
        for plot in &plots {
            let recipe = claim_grove(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                "AzaleaTown",
                *plot,
                &mut claimed,
                [0, 0],
            )
            .expect("complete native small tree");
            assert_eq!(recipe.tile_height, g.tile_height * 0.5);
            recipe.append(&mut mesh);
        }
        assert_eq!(claimed.iter().filter(|&&c| c).count(), 16);
        assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 12.));
        // Original crown glyphs must not remain underneath the native foliage.
        let (u0, u1, v0, v1) = g.uv(4, 0);
        assert!(mesh.textured.positions.iter().all(|p| p[1] == 0.));
        assert!(
            mesh.textured
                .uvs
                .iter()
                .all(|uv| (u0..=u1).contains(&uv[0]) && (v0..=v1).contains(&uv[1]))
        );
        let lower = *plots.iter().find(|p| p.row == 2 && p.column == 4).unwrap();
        let mut changed = f.tiles.clone();
        changed[2 * 8 + 5].source.tile_index = 5;
        assert!(!complete_mixed_tree(
            &changed.iter().collect::<Vec<_>>(),
            &g,
            lower
        ));
        changed = f.tiles.clone();
        changed[2 * 8 + 4].source.subtile_row = 0;
        assert!(!complete_mixed_tree(
            &changed.iter().collect::<Vec<_>>(),
            &g,
            lower
        ));
        let clipped = GridGeometry { height: 3, ..g };
        assert!(!complete_mixed_tree(&cells, &clipped, lower));
    }
    #[test]
    fn runtime_groves_preserve_completed_bank_geometry_claims_and_footing() {
        fn same_geometry(mut expected: Vec<Vec<u32>>, mut actual: Vec<Vec<u32>>) {
            // Native render normals deliberately use Bevy's bounded octahedral
            // representation. Compare the reference in that same format; every
            // position, color, UV and winding bit remains exact.
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "terrain-worker")))]
            if std::env::var("CRYSTAL_PACKED_GROVE_NORMALS").as_deref() != Ok("off") {
                fn render_normals(triangles: &mut [Vec<u32>]) {
                    use bevy::{
                        math::Vec2,
                        mesh::{Mesh, PrimitiveTopology, VertexAttributeValues},
                    };
                    let mut normals = Vec::new();
                    let mut offsets = Vec::new();
                    for (triangle, bits) in triangles.iter().enumerate() {
                        for vertex in [0, 12, 24] {
                            let normal = Vec3::from_array(std::array::from_fn(|axis| {
                                f32::from_bits(bits[vertex + 3 + axis])
                            }));
                            if normal.try_normalize().is_some() {
                                normals.push(normal.to_array());
                                offsets.push((triangle, vertex));
                            }
                        }
                    }
                    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default());
                    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals.clone());
                    mesh.compress_normals().unwrap();
                    let Some(VertexAttributeValues::Snorm16x2(encoded)) =
                        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                    else {
                        panic!()
                    };
                    for ((&(triangle, vertex), normal), &[x, y]) in
                        offsets.iter().zip(normals).zip(encoded)
                    {
                        let decoded = bevy::mesh::octahedral_decode_signed(Vec2::new(
                            (f32::from(x) / 32767.).max(-1.),
                            (f32::from(y) / 32767.).max(-1.),
                        ));
                        assert!(Vec3::from_array(normal).normalize().distance(decoded) < 0.00015);
                        // Folded octahedral seam aliases can decode a zero
                        // component as +/- one float epsilon. Canonicalize
                        // that arithmetic residue, far below the codec bound.
                        let normal_bits = decoded
                            .to_array()
                            .map(|value| {
                                if value.abs() <= f32::EPSILON {
                                    0.0
                                } else {
                                    value
                                }
                            })
                            .map(f32::to_bits);
                        triangles[triangle][vertex + 3..vertex + 6].copy_from_slice(&normal_bits);
                    }
                    triangles.sort_unstable();
                }
                render_normals(&mut expected);
                render_normals(&mut actual);
            }
            assert_eq!(expected.len(), actual.len(), "retain every triangle");
            if let Some(index) = expected.iter().zip(&actual).position(|(a, b)| a != b) {
                assert_eq!(expected[index], actual[index], "triangle {index} differs");
            }
        }
        let profiles: crate::live_profiles::Document = serde_json::from_str(include_str!(
            "../../../../modpacks/voxel-view/profiles.json"
        ))
        .unwrap();
        for (width, height) in [(8_u32, 8_u32), (10, 16)] {
            for origin in [IVec2::ZERO, IVec2::new(-3, 4)] {
                let sources = (0..height)
                    .flat_map(|y| {
                        (0..width).map(move |x| {
                            if x < width - 4 {
                                source_with_tile(
                                    0x05,
                                    (x % 2) as u8,
                                    (y % 4) as u8,
                                    (if y % 4 == 0 {
                                        0x1e
                                    } else if y % 4 == 3 {
                                        0x3e
                                    } else {
                                        0x2e
                                    }) + (x % 2) as u16,
                                )
                            } else if x >= width - 4 && y < 4 {
                                source_with_tile(
                                    0x56,
                                    (x % 4) as u8,
                                    y as u8,
                                    if y == 3 { 0x4c } else { 0x06 },
                                )
                            } else {
                                source_with_tile(0x01, (x % 4) as u8, (y % 4) as u8, 0x05)
                            }
                        })
                    })
                    .collect();
                let mut f = frame(width, height, sources);
                f.map_id = std::sync::Arc::from("NewBarkTown");
                f.grid_origin = origin;
                let samples = TerrainImageSamples::default();
                let reference =
                    build_instanced_terrain_mesh_with_profiles(&f, &samples, &profiles).unwrap();
                let runtime =
                    build_runtime_terrain_mesh_with_profiles(&f, &samples, &profiles).unwrap();
                let mut deferred =
                    begin_runtime_terrain_mesh_with_profiles(&f, &samples, &profiles).unwrap();
                while !deferred.advance(1) {}
                let deferred = deferred.finish();
                assert_eq!(runtime.terrain, deferred.terrain);
                assert_eq!(runtime.grove_opaque, deferred.grove_opaque);
                let empty = SurfaceMeshData::default();
                let comparison =
                    build_runtime_terrain_mesh_with_profiles(&f, &samples, &profiles).unwrap();
                same_geometry(
                    crate::occluder_fade::geometry_signature(&empty, deferred.grove_groups),
                    crate::occluder_fade::geometry_signature(&empty, comparison.grove_groups),
                );
                assert!(
                    !runtime.grove_groups.is_empty(),
                    "fixture must exercise detached trees"
                );
                assert!(
                    runtime.grove_opaque.is_empty(),
                    "complete grove ownership must survive"
                );
                assert_eq!(reference.authored_cells, runtime.terrain.authored_cells);
                assert_eq!(reference.footing_heights, runtime.terrain.footing_heights);
                let (textured, solid, text_groups, solid_groups) =
                    crate::occluder_fade::prepare_linked(
                        reference.textured,
                        reference.solid,
                        reference.cutaway_links,
                    );
                let (next_textured, next_solid, next_text_groups, mut next_solid_groups) =
                    crate::occluder_fade::prepare_linked(
                        runtime.terrain.textured,
                        runtime.terrain.solid,
                        runtime.terrain.cutaway_links,
                    );
                next_solid_groups.extend(runtime.grove_groups);
                assert_eq!(
                    solid_groups.len(),
                    next_solid_groups.len(),
                    "retain each independent fade owner"
                );
                same_geometry(
                    crate::occluder_fade::geometry_signature(&textured, text_groups),
                    crate::occluder_fade::geometry_signature(&next_textured, next_text_groups),
                );
                same_geometry(
                    crate::occluder_fade::geometry_signature(&solid, solid_groups),
                    crate::occluder_fade::geometry_signature(&next_solid, next_solid_groups),
                );
            }
        }
    }

    #[test]
    fn forest_ledge_finish_uses_owned_hull_and_rejects_foreign_or_claimed_art() {
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut f = frame(1, 1, vec![source_with_tile(0x18, 1, 1, 0x05)]);
        f.tiles[0].source.tileset_id = "forest".into();
        let cap = [[0., 6., 0.], [0., 6., 8.], [8., 6., 8.], [8., 6., 0.]];
        let wall = [[0., 0., 0.], [0., 6., 0.], [0., 6., 8.], [0., 0., 8.]];
        let cells = vec![&f.tiles[0]];
        let sample = &cells[0].source;
        assert_eq!(
            forest_bank_surface(&cap, [0., 1., 0.], sample, &cells, &g, &[None]),
            Some(GroundMaterial::Lawn)
        );
        assert_eq!(
            forest_bank_surface(&wall, [-1., 0., 0.], sample, &cells, &g, &[None]),
            Some(GroundMaterial::Bank)
        );
        assert_eq!(
            forest_bank_surface(
                &cap,
                [0., 1., 0.],
                sample,
                &cells,
                &g,
                &[Some("authored/prop")]
            ),
            None
        );
        let high = cap.map(|mut p| {
            p[1] += 8.;
            p
        });
        assert_eq!(
            forest_bank_surface(&high, [0., 1., 0.], sample, &cells, &g, &[None]),
            None
        );
        let mut foreign = sample.clone();
        foreign.tileset_id = "johto".into();
        assert_eq!(
            forest_bank_surface(&cap, [0., 1., 0.], &foreign, &cells, &g, &[None]),
            None
        );
        drop(cells);
        f.tiles[0].source.metatile_id = 0x20;
        let cells = vec![&f.tiles[0]];
        assert_eq!(
            forest_bank_surface(&cap, [0., 1., 0.], &cells[0].source, &cells, &g, &[None]),
            None
        );
    }

    #[test]
    fn forest_ledge_relief_and_litter_keep_native_cap_and_floor_contacts() {
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut f = frame(1, 1, vec![source_with_tile(0x18, 1, 1, 0x05)]);
        f.tiles[0].source.tileset_id = "forest".into();
        let cells = vec![&f.tiles[0]];
        let cap = [[0., 6., 0.], [0., 6., 8.], [8., 6., 8.], [8., 6., 0.]];
        let wall = [[0., 0., 8.], [0., 6., 8.], [0., 6., 0.], [0., 0., 0.]];
        let mut mesh = TerrainMeshData {
            footing_heights: vec![6.],
            authored_cells: vec![None],
            ..Default::default()
        };
        let (u0, u1, v0, v1) = g.uv(0, 0);
        let uvs = [[u0, v0], [u0, v1], [u1, v1], [u1, v0]];
        append_quad_colors(&mut mesh.textured, cap, [0., 1., 0.], uvs, [[1.; 4]; 4]);
        append_quad_colors(&mut mesh.textured, wall, [-1., 0., 0.], uvs, [[1.; 4]; 4]);
        polish_world_surfaces(&mut mesh, "IlexForest", &cells, &g, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert_eq!(mesh.footing_heights, vec![6.]);
        assert_eq!(mesh.authored_cells, vec![None]);
        assert!(
            !mesh
                .solid
                .uvs
                .iter()
                .any(|uv| uv[0] > 87000. && uv[0] < 90000. && uv[1] < -10000.),
            "standard town/route cliff material must not change the existing forest finish"
        );
        for corner in cap.into_iter().chain(wall) {
            assert!(
                mesh.solid.positions.contains(&corner),
                "native ledge perimeter moved"
            );
        }
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|p| p[0] < -0.01 && p[1] > 0. && p[1] < 6.),
            "earthen face must have relief inside its fixed perimeter"
        );
        assert!(
            mesh.solid.positions.iter().any(|p| p[0] > 0.
                && p[0] < 8.
                && p[2] > 0.
                && p[2] < 8.
                && p[1] > 6.),
            "native raised cap must receive the forest litter finish"
        );
    }

    #[test]
    fn cave_shelf_return_faces_share_the_front_scarp_finish() {
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -17.,
            origin_z: 29.,
        };
        for tileset in ["cave", "dark_cave", "johto"] {
            let mut tiles: Vec<_> = (0..9)
                .map(|i| VisualTile {
                    column: (i % 3) as u32,
                    row: (i / 3) as u32,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: tileset.into(),
                        metatile_id: 0x02,
                        subtile_column: (i % 3) as u8,
                        subtile_row: (i / 3) as u8,
                        tile_index: if i == 4 { 0x01 } else { 0x16 },
                    },
                })
                .collect();
            let mut shapes = vec![CellShape::Flat; 9];
            shapes[4] = CellShape::RaisedTop {
                height: 6.,
                solid: SolidKind::Bank,
            };
            for known in [true, false] {
                tiles[4].source.tile_index = if known { 0x01 } else { 0xff };
                let cells: Vec<_> = tiles.iter().collect();
                let mut mesh = TerrainMeshData {
                    footing_heights: vec![0.; 9],
                    ..Default::default()
                };
                append_exposed_sides(
                    &mut mesh,
                    "UnionCave1F",
                    &g,
                    &cells,
                    &shapes,
                    &vec![None; 9],
                    1,
                    1,
                );
                if known && tileset != "johto" {
                    assert_eq!(mesh.textured.positions.len(), 16);
                    assert!(mesh.solid.positions.is_empty());
                    let joins = mesh.textured.positions.clone();
                    polish_world_surfaces(&mut mesh, "UnionCave1F", &cells, &g, [0, 0]);
                    assert!(mesh.textured.positions.is_empty());
                    assert!(mesh.solid.positions.len() > 16);
                    assert!(
                        mesh.solid
                            .uvs
                            .iter()
                            .all(|uv| (uv[1] / 100000.).round() == 6.)
                    );
                    assert!(
                        mesh.solid
                            .positions
                            .iter()
                            .all(|p| p[1] >= 0. && p[1] <= 6.)
                    );
                    for p in joins.into_iter().filter(|p| p[1] == 0.) {
                        assert!(mesh.solid.positions.contains(&p), "lost exact floor join");
                    }
                    assert_eq!(mesh.footing_heights, vec![0.; 9]);
                } else {
                    assert!(mesh.textured.positions.is_empty());
                    assert_eq!(mesh.solid.positions.len(), 16);
                    assert!(mesh.solid.uvs.iter().all(|uv| *uv == [0., 0.]));
                }
            }
        }
    }

    #[test]
    fn tall_cave_return_faces_use_joined_rock_and_participate_in_the_cutaway() {
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -17.,
            origin_z: 29.,
        };
        for tileset in ["cave", "dark_cave"] {
            let tiles: Vec<_> = (0..9)
                .map(|i| VisualTile {
                    column: (i % 3) as u32,
                    row: (i / 3) as u32,
                    priority: false,
                    texture: Handle::default(),
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: tileset.into(),
                        metatile_id: if i == 4 { 0x2e } else { 0x02 },
                        subtile_column: (i % 3) as u8,
                        subtile_row: (i / 3) as u8,
                        tile_index: if i == 4 { 0x26 } else { 0x16 },
                    },
                })
                .collect();
            let cells: Vec<_> = tiles.iter().collect();
            let height = crate::cave::rock_height(&cells[4].source);
            let mut shapes = vec![CellShape::Flat; 9];
            shapes[4] = CellShape::RaisedTop {
                height,
                solid: SolidKind::Bank,
            };
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 9],
                ..Default::default()
            };
            append_exposed_sides(
                &mut mesh,
                "UnionCave1F",
                &g,
                &cells,
                &shapes,
                &vec![None; 9],
                1,
                1,
            );
            assert_eq!(mesh.textured.positions.len(), 16);
            assert!(mesh.solid.positions.is_empty());
            polish_world_surfaces(&mut mesh, "UnionCave1F", &cells, &g, [0, 0]);
            assert!(mesh.textured.positions.is_empty());
            assert!(mesh.solid.positions.len() > 16);
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|uv| (uv[1] / 100000.).round() == 2.),
                "an enclosing return face must share the wall reveal category"
            );
            assert!(
                mesh.solid
                    .normals
                    .iter()
                    .all(|n| Vec3::from_array(*n).is_finite())
            );
            assert_eq!(mesh.footing_heights, vec![0.; 9]);
        }
    }

    #[test]
    fn folded_cave_faces_join_across_cells_without_moving_floor_or_lip() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let t: Vec<_> = (0..2)
            .map(|x| VisualTile {
                column: x,
                row: 0,
                priority: false,
                texture: Handle::default(),
                animation_frames: None,
                source: VisualTileSource {
                    tileset_id: "cave".into(),
                    metatile_id: 0x02,
                    subtile_column: x as u8,
                    subtile_row: 0,
                    tile_index: 0x16,
                },
            })
            .collect();
        let cells: Vec<_> = t.iter().collect();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![6.; 2],
            ..Default::default()
        };
        for x in 0..2 {
            let (w, e, _, s) = g.bounds(x, 0);
            let (u0, u1, v0, v1) = g.uv(x, 0);
            append_quad_colors(
                &mut mesh.textured,
                [[w, 0., s], [e, 0., s], [e, 6., s], [w, 6., s]],
                [0., 0., 1.],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
                [[1.; 4]; 4],
            );
        }
        polish_world_surfaces(&mut mesh, "UnionCave1F", &cells, &g, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert_eq!(mesh.footing_heights, vec![6.; 2]);
        for x in [0., 16.] {
            for y in [0., 6.] {
                assert!(mesh.solid.positions.contains(&[x, y, 8.]));
            }
        }
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|p| p[0] == 8. && p[1] > 0. && p[1] < 6. && p[2] < 8.),
            "native tile join incorrectly became a new flat bank end"
        );
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] >= 0. && p[1] <= 6.)
        );
        assert!(
            mesh.solid
                .uvs
                .iter()
                .all(|uv| (uv[1] / 100000.).round() == 6.)
        );
    }

    fn drawing(blocks: &[&[u16]], door_column: usize) -> VisualWorldFrame {
        let width = blocks[0].len() * 4;
        let height = blocks.len() * 4;
        let sources = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    let tile = if y >= height - 2 && (door_column - 1..door_column + 1).contains(&x)
                    {
                        DOOR_TILES[y - (height - 2)][x - (door_column - 1)]
                    } else {
                        0x06
                    };
                    source_with_tile(blocks[y / 4][x / 4], (x % 4) as u8, (y % 4) as u8, tile)
                })
            })
            .collect();
        frame(width as u32, height as u32, sources)
    }

    fn geometry(frame: &VisualWorldFrame) -> GridGeometry {
        GridGeometry {
            width: frame.grid_size.x as usize,
            height: frame.grid_size.y as usize,
            tile_width: 8.0,
            tile_height: 8.0,
            origin_x: -32.0,
            origin_z: -40.0,
        }
    }

    fn traditional_drawing(blocks: &[&[u16]], door: usize) -> VisualWorldFrame {
        let mut result = drawing(blocks, door);
        let width = result.grid_size.x as usize;
        let height = result.grid_size.y as usize;
        for y in 0..2 {
            for x in 0..2 {
                result.tiles[(height - 2 + y) * width + door - 1 + x]
                    .source
                    .tile_index = TRADITIONAL_DOOR_TILES[y][x];
            }
        }
        result
    }

    fn set_entrance_samples(
        images: &mut TerrainImageSamples,
        cells: &[&VisualTile],
        light: [u8; 4],
        leaf: [u8; 4],
    ) {
        for tile in cells {
            let field = match tile.source.tile_index {
                0x37 | 0x38 => light,
                0x39 | 0x3a => leaf,
                _ => continue,
            };
            images
                .pixels
                .insert(tile.texture.id(), TileImageSample::Rgba(field.repeat(64)));
        }
    }

    #[test]
    fn town_building_full_reveal_owns_only_its_model_not_neighbor_or_ground() {
        let original = drawing(&[&[0x14, 0x15]], 3);
        let mut sources: Vec<_> = original.tiles.into_iter().map(|t| t.source).collect();
        sources.extend((0..8).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
        let f = frame(8, 5, sources);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let p = building_placements("CherrygroveCity", &cells, &g)[0];
        let shapes: Vec<_> = cells.iter().map(|c| shape_for_source(&c.source)).collect();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; cells.len()],
            ..Default::default()
        };
        sign_box(&mut mesh.solid, [100., 101., 0., 1., 100., 101.], [1.; 4]);
        let neighbor = mesh.solid.clone();
        let first = neighbor.positions.len();
        mesh.solid.cutaway_ranges.push(0..first);
        let mut claimed = vec![false; cells.len()];
        assert!(append_building(
            &mut mesh,
            &cells,
            &shapes,
            &g,
            "CherrygroveCity",
            p,
            &mut claimed
        ));
        let building = first..mesh.solid.positions.len();
        assert_eq!(mesh.coverage_fade_ranges, vec![building.clone()]);
        assert_eq!(mesh.depth_coverage_solid_ranges, vec![building.clone()]);
        assert_eq!(mesh.solid.cutaway_ranges, vec![0..first, building]);
        assert_eq!(mesh.solid.positions[..first], neighbor.positions);
        assert_eq!(mesh.textured.quad_count(), p.width * p.height);
        assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
    }

    #[test]
    fn entrance_paint_samples_the_light_and_leaf_without_their_border() {
        let original = drawing(&[&[0x14, 0x15]], 3);
        let f = frame(8, 4, original.tiles.into_iter().map(|t| t.source).collect());
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let p = building_placements("CherrygroveCity", &cells, &g)[0];
        let mut images = TerrainImageSamples::default();
        for (light, leaf) in [
            ([220, 245, 220, 255], [165, 123, 24, 255]),
            ([245, 245, 80, 255], [100, 40, 95, 255]),
        ] {
            set_entrance_samples(&mut images, &cells, light, leaf);
            for tile in &cells {
                if !matches!(tile.source.tile_index, 0x37 | 0x38 | 0x39 | 0x3a) {
                    continue;
                }
                let TileImageSample::Rgba(pixels) =
                    images.pixels.get_mut(&tile.texture.id()).unwrap()
                else {
                    unreachable!()
                };
                // A very different frame swatch cannot select the light color.
                pixels[..4].copy_from_slice(&[10, 20, 250, 255]);
                if matches!(tile.source.tile_index, 0x39 | 0x3a) {
                    // The lower panel has a lighter horizontal trim at row4.
                    // It must not enter the door-leaf field sample.
                    for pixel in pixels[4 * 8 * 4..5 * 8 * 4].chunks_exact_mut(4) {
                        pixel.copy_from_slice(&[10, 20, 250, 255]);
                    }
                }
            }
            let colors = entrance_source_colors(&cells, &g, p, 3, &images).unwrap();
            let linear = |v: u8| {
                let s = f32::from(v) / 255.;
                if s <= 0.04045 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            for (paint, source) in colors.iter().zip([light, leaf]) {
                for c in 0..3 {
                    assert!((paint[c] - linear(source[c])).abs() < 0.00001);
                }
            }
        }
        let door = cells.iter().find(|t| t.source.tile_index == 0x3a).unwrap();
        images.pixels.remove(&door.texture.id());
        assert!(entrance_source_colors(&cells, &g, p, 3, &images).is_none());
        set_entrance_samples(&mut images, &cells, [245, 245, 80, 255], [100, 40, 95, 255]);
        let light = cells.iter().find(|t| t.source.tile_index == 0x37).unwrap();
        let TileImageSample::Rgba(pixels) = images.pixels.get_mut(&light.texture.id()).unwrap()
        else {
            unreachable!()
        };
        pixels[(5 * 8 + 5) * 4 + 3] = 0;
        assert!(entrance_source_colors(&cells, &g, p, 3, &images).is_none());
    }

    #[test]
    fn compact_plaster_samples_exclude_door_and_keep_live_ochre_separate() {
        let original = drawing(&[&[0x14, 0x15]], 3);
        let f = frame(8, 4, original.tiles.into_iter().map(|t| t.source).collect());
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let p = building_placements("CherrygroveCity", &cells, &g)[0];
        for (plaster, ochre) in [
            ([222, 255, 222, 255], [198, 148, 57, 255]),
            ([123, 123, 189, 255], [115, 49, 148, 255]),
        ] {
            let mut images = TerrainImageSamples::default();
            for tile in &cells {
                images.pixels.insert(
                    tile.texture.id(),
                    TileImageSample::Rgba(
                        (0..64)
                            .flat_map(|i| if i % 4 == 0 { ochre } else { plaster })
                            .collect(),
                    ),
                );
            }
            set_entrance_samples(&mut images, &cells, [255, 255, 20, 255], [255, 10, 10, 255]);
            let paint = compact_wall_colors(&cells, &g, p, &images).unwrap();
            let linear = |c: u8| {
                let s = f32::from(c) / 255.;
                if s <= 0.04045 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            };
            for channel in 0..3 {
                assert!((paint[0][channel] - linear(plaster[channel])).abs() < 1e-6);
                assert!((paint[1][channel] - linear(ochre[channel])).abs() < 1e-6);
            }
            let tile = cells[(p.row + 2) * g.width + p.column + 1];
            images.pixels.insert(
                tile.texture.id(),
                TileImageSample::Rgba([0, 0, 0, 0].repeat(64)),
            );
            assert!(compact_wall_colors(&cells, &g, p, &images).is_none());
        }
    }

    #[test]
    fn route_gate_wall_paint_excludes_the_yellow_window_on_its_second_course() {
        let mut f = drawing(&[&[0x08, 0x09], &[0x1a, 0x11]], 3);
        let g = geometry(&f);
        let mut assets = Assets::<Image>::default();
        let brick = assets.add(Image::default());
        let window = assets.add(Image::default());
        for tile in &mut f.tiles {
            tile.source.tile_index = 0x07;
            tile.texture = brick.clone();
            if tile.row == 5 && matches!(tile.column, 5 | 6) {
                tile.source.tile_index = 0x26;
                tile.texture = window.clone();
            }
        }
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let p = BuildingPlacement {
            column: 0,
            row: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            ground_tile_index: 6,
        };
        let mut images = TerrainImageSamples::default();
        images.pixels.insert(
            brick.id(),
            TileImageSample::Rgba(
                (0..64)
                    .flat_map(|i| {
                        if i % 2 == 0 {
                            [255, 155, 195, 255]
                        } else {
                            [222, 255, 222, 255]
                        }
                    })
                    .collect(),
            ),
        );
        images.pixels.insert(
            window.id(),
            TileImageSample::Rgba(
                (0..64)
                    .flat_map(|i| {
                        if i % 2 == 0 {
                            [255, 255, 0, 255]
                        } else {
                            [0, 0, 0, 255]
                        }
                    })
                    .collect(),
            ),
        );
        let paint = service_wall_color(&cells, &g, p, &images).unwrap();
        assert!(
            paint[0][0] > paint[0][2] && paint[0][2] > paint[0][1],
            "pink clay: {:?}",
            paint[0]
        );
        assert!(paint[1][1] > paint[1][0], "pale source mortar");
        images.pixels.remove(&brick.id());
        assert!(service_wall_color(&cells, &g, p, &images).is_none());
    }

    #[test]
    fn compact_house_source_roof_tracks_live_paint_without_changing_plot_or_door() {
        let original = drawing(&[&[0x14, 0x15]], 3);
        let mut sources: Vec<_> = original.tiles.into_iter().map(|t| t.source).collect();
        sources.extend((0..8).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
        let f = frame(8, 5, sources);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let p = building_placements("CherrygroveCity", &cells, &g)[0];
        let shapes: Vec<_> = cells.iter().map(|t| shape_for_source(&t.source)).collect();
        let mut baseline = TerrainMeshData {
            footing_heights: vec![0.; cells.len()],
            ..Default::default()
        };
        let mut base_claims = vec![false; cells.len()];
        assert!(append_building(
            &mut baseline,
            &cells,
            &shapes,
            &g,
            "CherrygroveCity",
            p,
            &mut base_claims
        ));
        let mut paints = Vec::new();
        for field in [[55, 200, 230, 255], [180, 135, 45, 255]] {
            let mut images = TerrainImageSamples::default();
            let pixels: Vec<_> = (0..64)
                .flat_map(|i| {
                    if i % 3 == 0 {
                        [25, 25, 25, 255]
                    } else if i % 3 == 1 {
                        field
                    } else {
                        [235, 245, 235, 255]
                    }
                })
                .collect();
            for tile in &cells {
                images
                    .pixels
                    .insert(tile.texture.id(), TileImageSample::Rgba(pixels.clone()));
            }
            set_entrance_samples(
                &mut images,
                &cells,
                [230, 240, 200, 255],
                [130, 80, 40, 255],
            );
            let mut painted = TerrainMeshData {
                footing_heights: vec![0.; cells.len()],
                ..Default::default()
            };
            let mut claims = vec![false; cells.len()];
            assert!(append_building_with_samples(
                &mut painted,
                &cells,
                &shapes,
                &g,
                "CherrygroveCity",
                p,
                &mut claims,
                Some(&images)
            ));
            assert_eq!(painted.solid.positions, baseline.solid.positions);
            assert_eq!(painted.solid.normals, baseline.solid.normals);
            assert_eq!(painted.solid.indices, baseline.solid.indices);
            assert_eq!(painted.footing_heights, baseline.footing_heights);
            assert_eq!(claims, base_claims);
            assert_ne!(painted.solid.colors, baseline.solid.colors);
            paints.push(painted.solid.colors);
        }
        assert_ne!(
            paints[0], paints[1],
            "source swatches, not a fixed town RGB, select roof paint"
        );
        let mut fallback = TerrainMeshData::default();
        let mut claims = vec![false; cells.len()];
        assert!(append_building_with_samples(
            &mut fallback,
            &cells,
            &shapes,
            &g,
            "CherrygroveCity",
            p,
            &mut claims,
            Some(&TerrainImageSamples::default())
        ));
        assert!(fallback.solid.positions.is_empty());
        assert_eq!(fallback.textured.quad_count(), p.width * p.height);
    }

    #[test]
    fn service_brick_role_stays_separate_from_high_chroma_dawn_mortar() {
        let original = drawing(&[&[0x18, 0x19], &[0x1a, 0x17]], 3);
        let g = geometry(&original);
        let cells = original.tiles.iter().collect::<Vec<_>>();
        let p = building_placements("CherrygroveCity", &cells, &g)[0];
        for (brick, mortar) in [
            ([250, 145, 195, 255], [220, 240, 205, 255]),
            ([250, 145, 195, 255], [239, 255, 123, 255]),
            ([115, 49, 148, 255], [123, 123, 189, 255]),
        ] {
            let mut images = TerrainImageSamples::default();
            for tile in &cells {
                images.pixels.insert(
                    tile.texture.id(),
                    TileImageSample::Rgba(
                        (0..64)
                            .flat_map(|i| {
                                if i % 7 == 0 {
                                    [0, 0, 0, 255]
                                } else if i % 3 == 0 {
                                    mortar
                                } else {
                                    brick
                                }
                            })
                            .collect(),
                    ),
                );
            }
            let colors = service_wall_color(&cells, &g, p, &images).unwrap();
            for (actual, expected) in colors.into_iter().zip([brick, mortar]) {
                for channel in 0..3 {
                    let s = f32::from(expected[channel]) / 255.;
                    let value = if s <= 0.04045 {
                        s / 12.92
                    } else {
                        ((s + 0.055) / 1.055).powf(2.4)
                    };
                    assert!((actual[channel] - value).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn service_source_colors_cover_roof_and_masonry_without_changing_claims_or_footing() {
        for last in [0x17, 0x1b] {
            let original = drawing(&[&[0x18, 0x19], &[0x1a, last]], 3);
            let mut sources: Vec<_> = original.tiles.into_iter().map(|t| t.source).collect();
            sources.extend((0..8).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
            let f = frame(8, 9, sources);
            let g = geometry(&f);
            let cells: Vec<_> = f.tiles.iter().collect();
            let p = building_placements("CherrygroveCity", &cells, &g)[0];
            let shapes: Vec<_> = cells.iter().map(|t| shape_for_source(&t.source)).collect();
            let mut images = TerrainImageSamples::default();
            let roof: Vec<_> = (0..64)
                .flat_map(|i| match i % 4 {
                    0 => [20, 35, 55, 255],
                    1 => [30, 130, 230, 255],
                    2 => [100, 230, 240, 255],
                    _ => [245, 245, 245, 255],
                })
                .collect();
            let wall: Vec<_> = (0..64)
                .flat_map(|i| {
                    if i % 3 == 0 {
                        [220, 240, 205, 255]
                    } else {
                        [250, 145, 195, 255]
                    }
                })
                .collect();
            for tile in &cells {
                images.pixels.insert(
                    tile.texture.id(),
                    TileImageSample::Rgba(if (tile.row as usize) < p.roof_rows {
                        roof.clone()
                    } else {
                        wall.clone()
                    }),
                );
            }
            set_entrance_samples(
                &mut images,
                &cells,
                [250, 245, 100, 255],
                [120, 70, 90, 255],
            );
            assert!(modeled_exteriors::cabin_roof_palette(&cells, &g, p, &images).is_some());
            let paint = service_wall_color(&cells, &g, p, &images).unwrap();
            let brick = paint[0];
            assert!(brick[0] > brick[2] && brick[2] > brick[1]);
            assert!(
                paint[1][1] > paint[1][0] && paint[1][0] > paint[1][2],
                "source mortar stays separate from pink clay"
            );
            let mut before = TerrainMeshData {
                footing_heights: vec![0.; cells.len()],
                ..Default::default()
            };
            let mut before_claimed = vec![false; cells.len()];
            assert!(append_building(
                &mut before,
                &cells,
                &shapes,
                &g,
                "CherrygroveCity",
                p,
                &mut before_claimed
            ));
            let mut after = TerrainMeshData {
                footing_heights: vec![0.; cells.len()],
                ..Default::default()
            };
            let mut claimed = vec![false; cells.len()];
            assert!(append_building_with_samples(
                &mut after,
                &cells,
                &shapes,
                &g,
                "CherrygroveCity",
                p,
                &mut claimed,
                Some(&images)
            ));
            assert_eq!(before.solid.positions, after.solid.positions);
            assert_eq!(before.solid.indices, after.solid.indices);
            assert_eq!(before.solid.normals, after.solid.normals);
            assert_eq!(before.textured, after.textured);
            assert_ne!(before.solid.colors, after.solid.colors);
            assert_eq!(before_claimed, claimed);
            assert_eq!(before.footing_heights, after.footing_heights);
            assert_eq!(before.solid.cutaway_ranges, after.solid.cutaway_ranges);
            images.pixels.remove(
                &cells[(p.row + p.roof_rows) * g.width + p.column + 2]
                    .texture
                    .id(),
            );
            let mut fallback = TerrainMeshData::default();
            let mut claimed = vec![false; cells.len()];
            assert!(append_building_with_samples(
                &mut fallback,
                &cells,
                &shapes,
                &g,
                "CherrygroveCity",
                p,
                &mut claimed,
                Some(&images)
            ));
            assert!(
                fallback.solid.positions.is_empty(),
                "missing swatches must not introduce guessed paint"
            );
            assert_eq!(fallback.textured.quad_count(), p.width * p.height);
        }
    }

    #[test]
    fn connected_city_models_require_native_complete_signatures_and_doors() {
        for (map, blocks, door, kind) in [
            (
                "CherrygroveCity",
                &[&[0x18, 0x19][..], &[0x1a, 0x17][..]][..],
                3,
                ModelKind::Mart,
            ),
            (
                "CherrygroveCity",
                &[&[0x18, 0x19][..], &[0x1a, 0x1b][..]][..],
                3,
                ModelKind::Pokecenter,
            ),
            (
                "VioletCity",
                &[&[0x18, 0x19][..], &[0x1a, 0x17][..]][..],
                3,
                ModelKind::Mart,
            ),
            (
                "VioletCity",
                &[&[0x18, 0x1f, 0x19][..], &[0x1c, 0x1d, 0x1e][..]][..],
                5,
                ModelKind::VioletGym,
            ),
            ("Route30", &[&[0x14, 0x15][..]][..], 3, ModelKind::House),
            ("Route29", &[&[0x1a, 0x11][..]][..], 3, ModelKind::RouteGate),
        ] {
            let mut f = drawing(blocks, door);
            let g = geometry(&f);
            let cells: Vec<_> = f.tiles.iter().collect();
            let placements = building_placements(map, &cells, &g);
            assert_eq!(placements.len(), 1, "{map}");
            assert_eq!(
                building_model(map, &cells, &g, placements[0]),
                Some(BuildingModel {
                    kind,
                    door_column: door
                })
            );
            assert_eq!(
                building_model("AzaleaTown", &cells, &g, placements[0]),
                None
            );
            // One changed source phase or missing doorway must leave old art.
            let last = f.tiles.len() - g.width + door - 1;
            f.tiles[last].source.tile_index = 0;
            let cells: Vec<_> = f.tiles.iter().collect();
            assert_eq!(building_model(map, &cells, &g, placements[0]), None);
        }
    }

    #[test]
    fn violet_traditional_plots_preserve_tree_rows_and_native_thresholds() {
        for (blocks, door, kind) in [
            (
                &[&[0x2c, 0x2d][..], &[0x2e, 0x2f][..]][..],
                3,
                ModelKind::TraditionalHouse,
            ),
            (
                &[&[0x2c, 0x2a, 0x2d][..], &[0x26, 0x27, 0x2f][..]][..],
                5,
                ModelKind::TraditionalHouse,
            ),
            (
                &[&[0x2c, 0x2d][..], &[0x22, 0x23][..], &[0x28, 0x29][..]][..],
                3,
                ModelKind::SproutTower,
            ),
        ] {
            let original = traditional_drawing(blocks, door);
            let width = original.grid_size.x;
            let height = original.grid_size.y;
            let mut sources: Vec<_> = original.tiles.into_iter().map(|t| t.source).collect();
            sources.extend((0..width).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
            let f = frame(width, height + 1, sources);
            let g = geometry(&f);
            let cells: Vec<_> = f.tiles.iter().collect();
            let shapes: Vec<_> = cells.iter().map(|c| shape_for_source(&c.source)).collect();
            let placements = building_placements("VioletCity", &cells, &g);
            assert_eq!(placements.len(), 1);
            let p = placements[0];
            assert_eq!(p.row, 2, "native crown cells are not part of the building");
            assert_eq!(p.height, g.height - 3);
            assert_eq!(
                building_model("VioletCity", &cells, &g, p),
                Some(BuildingModel {
                    kind,
                    door_column: door
                })
            );
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.0; cells.len()],
                ..Default::default()
            };
            let mut claimed = vec![false; cells.len()];
            // The extra unclaimed path row is a real source ground sample.
            assert!(append_building(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                "VioletCity",
                p,
                &mut claimed
            ));
            assert!(claimed[..g.width * 2].iter().all(|c| !c));
            assert!(
                claimed[g.width * 2..g.width * (g.height - 1)]
                    .iter()
                    .all(|c| *c)
            );
            assert!(claimed[g.width * (g.height - 1)..].iter().all(|c| !c));
            assert_eq!(mesh.footing_heights, vec![0.0; cells.len()]);
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|v| v[0] >= g.origin_x - 0.001
                        && v[0] <= g.origin_x + g.width as f32 * 8.0 + 0.001
                        && v[2] >= g.origin_z + 16.0 - 0.001
                        && v[2] <= g.origin_z + (g.height - 1) as f32 * 8.0 + 0.001)
            );
        }
    }

    #[test]
    fn johto_landmark_roofs_track_native_paint_without_changing_geometry_or_forecourts() {
        for original in [
            traditional_drawing(&[&[0x2c, 0x2d], &[0x22, 0x23], &[0x28, 0x29]], 3),
            drawing(&[&[0x18, 0x1f, 0x19], &[0x1c, 0x1d, 0x1e]], 5),
        ] {
            let width = original.grid_size.x;
            let height = original.grid_size.y;
            let mut sources = original
                .tiles
                .into_iter()
                .map(|t| t.source)
                .collect::<Vec<_>>();
            sources.extend((0..width).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
            let f = frame(width, height + 1, sources);
            let g = geometry(&f);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| shape_for_source(&t.source))
                .collect::<Vec<_>>();
            let p = building_placements("VioletCity", &cells, &g)[0];
            let build = |images: Option<&TerrainImageSamples>| {
                let mut mesh = TerrainMeshData {
                    footing_heights: vec![0.; cells.len()],
                    ..Default::default()
                };
                let mut claims = vec![false; cells.len()];
                assert!(append_building_with_samples(
                    &mut mesh,
                    &cells,
                    &shapes,
                    &g,
                    "VioletCity",
                    p,
                    &mut claims,
                    images
                ));
                (mesh, claims)
            };
            let (baseline, claims) = build(None);
            let mut previous = None;
            for level in [1., 0.35] {
                let mut images = TerrainImageSamples::default();
                let pixels = (0..64)
                    .flat_map(|i| {
                        let rgb =
                            [[45, 31, 18], [134, 91, 28], [207, 162, 58], [249, 244, 211]][i % 4];
                        [
                            (rgb[0] as f32 * level) as u8,
                            (rgb[1] as f32 * level) as u8,
                            (rgb[2] as f32 * level) as u8,
                            255,
                        ]
                    })
                    .collect::<Vec<_>>();
                for row in p.row..p.row + p.roof_rows {
                    for col in p.column..p.column + p.width {
                        images.pixels.insert(
                            cells[row * g.width + col].texture.id(),
                            TileImageSample::Rgba(pixels.clone()),
                        );
                    }
                }
                assert!(modeled_exteriors::cabin_roof_palette(&cells, &g, p, &images).is_some());
                let (mesh, owned) = build(Some(&images));
                assert_eq!(owned, claims);
                assert_eq!(mesh.footing_heights, baseline.footing_heights);
                assert_eq!(
                    mesh.textured, baseline.textured,
                    "native underlay and forecourt"
                );
                assert_eq!(mesh.solid.positions, baseline.solid.positions);
                assert_eq!(mesh.solid.normals, baseline.solid.normals);
                assert_eq!(mesh.solid.indices, baseline.solid.indices);
                assert_ne!(mesh.solid.colors, baseline.solid.colors);
                if let Some(colors) = previous {
                    assert_ne!(mesh.solid.colors, colors, "night palette remains live");
                }
                previous = Some(mesh.solid.colors);
            }
            let (missing, owned) = build(Some(&TerrainImageSamples::default()));
            assert_eq!(owned, claims);
            assert_eq!(
                missing, baseline,
                "missing paint retains the existing model"
            );
        }
    }

    #[test]
    fn route29_modeled_grass_owns_every_phase_before_legacy_live_profiles() {
        let sources = (0..4)
            .flat_map(|y| {
                (0..5).map(move |x| {
                    if x < 4 {
                        source_with_tile(0x03, x, y, 0x04)
                    } else {
                        source_with_tile(0x01, 0, 0, 0x05)
                    }
                })
            })
            .collect();
        let mut f = frame(5, 4, sources);
        f.map_id = std::sync::Arc::from("Route29");
        let profiles: crate::live_profiles::Document = serde_json::from_str(include_str!(
            "../../../../modpacks/voxel-view/profiles.json"
        ))
        .unwrap();
        let mesh = build_instanced_terrain_mesh_with_profiles(
            &f,
            &TerrainImageSamples::default(),
            &profiles,
        )
        .unwrap();
        assert_eq!(mesh.textured.quad_count(), 0);
        assert!(mesh.tree_instances.is_empty());
        assert!(
            mesh.solid.positions.len()
                >= model(ModelKind::Grass).surface_mesh().positions.len() * 16
        );
        assert_eq!(mesh.footing_heights, vec![0.0; 20]);
    }

    #[test]
    fn grass_is_source_scoped_tall_and_contained_without_footing_changes() {
        let mut f = frame(1, 1, vec![source_with_tile(0x03, 1, 2, 0x04)]);
        let g = geometry(&f);
        let mut mesh = SurfaceMeshData::default();
        assert!(append_grass(
            &mut mesh,
            "Route29",
            &f.tiles[0],
            &g,
            0.0,
            [7, 9]
        ));
        assert!(!mesh.indices.is_empty());
        assert!(mesh.positions.iter().all(|p| p[0] > -32.0
            && p[0] < -24.0
            && p[2] > -40.0
            && p[2] < -32.0
            && p[1] >= 0.0
            && p[1] < 8.0 * 3.0));
        assert!(mesh.positions.iter().any(|p| p[1] > 16.0));
        assert!(
            mesh.normals
                .iter()
                .all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 0.001)
        );
        assert!(!append_grass(
            &mut mesh,
            "AzaleaTown",
            &f.tiles[0],
            &g,
            0.0,
            [7, 9]
        ));
        f.tiles[0].source.metatile_id = 0x04;
        assert!(!append_grass(
            &mut mesh,
            "Route29",
            &f.tiles[0],
            &g,
            0.0,
            [7, 9]
        ));
    }

    #[test]
    fn sprout_platform_is_a_ground_level_walkway_with_an_open_native_threshold() {
        let art = [
            [0x3b, 0x06, 0x06, 0x06, 0x06, 0x06, 0x06, 0x3d],
            [0x4b, 0x4c, 0x9a, 0x9a, 0x4c, 0x4c, 0x4c, 0x4d],
            [0x06; 8],
            [0x06; 8],
        ];
        let sources = (0..4)
            .flat_map(|y| {
                (0..8).map(move |x| {
                    source_with_tile(
                        if x < 4 { 0x74 } else { 0x75 },
                        (x % 4) as u8,
                        y as u8,
                        art[y][x],
                    )
                })
            })
            .collect();
        let mut f = frame(8, 4, sources);
        f.map_id = std::sync::Arc::from("VioletCity");
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let p = building_placements("VioletCity", &cells, &g)[0];
        assert!(sprout_platform(&cells, &g, p));
        let mesh = build_terrain_mesh_with_samples(&f, &TerrainImageSamples::default()).unwrap();
        assert_eq!(mesh.footing_heights, vec![0.0; 32]);
        assert_eq!(
            mesh.textured.quad_count(),
            0,
            "all platform pixel roof/rail art is replaced"
        );
        // Check structural geometry before the ordinary lower-path grain
        // finish. That separate pass adds 0.01–0.02px dust flecks, not rails or
        // a walking deck. The actual landing/treads retain the stricter bound.
        let mut structure = TerrainMeshData {
            footing_heights: vec![0.0; 32],
            ..Default::default()
        };
        let mut claimed = vec![false; 32];
        let shapes: Vec<_> = cells.iter().map(|t| shape_for_source(&t.source)).collect();
        assert!(append_sprout_platform(
            &mut structure,
            &cells,
            &shapes,
            &g,
            p,
            &mut claimed
        ));
        let west = g.origin_x;
        let open_w = west + 16.0;
        let open_e = west + 32.0;
        assert!(
            structure
                .solid
                .positions
                .iter()
                .all(|v| v[1] <= 0.009 || v[0] <= open_w + 0.001 || v[0] >= open_e - 0.001),
            "no elevated structural geometry covers the native two-cell stair/walk channel"
        );
        assert_eq!(structure.footing_heights, vec![0.0; 32]);
        assert!(claimed.iter().all(|v| *v));
        assert!(mesh.solid.positions.iter().any(|v| v[1] == 0.0));
        assert!(
            mesh.solid.positions.iter().all(|v| v[1] < 6.0),
            "no false roof-height deck remains"
        );
        f.tiles[8 + 2].source.tile_index = 0x06;
        let cells: Vec<_> = f.tiles.iter().collect();
        assert!(
            !sprout_platform(&cells, &g, p),
            "modified native stair art is not promoted"
        );
    }

    // Literal pack signatures, independent of the finish classifier.
    #[test]
    fn ice_rim_finishing_preserves_source_and_all_footing_heights() {
        let f = frame(
            4,
            4,
            (0..4)
                .flat_map(|y| {
                    (0..4).map(move |x| {
                        material_source(
                            "ice_path",
                            0x08,
                            x,
                            y,
                            if x < 2 { 0xa8 + u16::from(x) } else { 0x9a },
                        )
                    })
                })
                .collect(),
        );
        let g = GridGeometry {
            origin_x: -(f.grid_size.x as f32 * f.tile_size.x) * 0.5,
            origin_z: -(f.grid_size.y as f32 * f.tile_size.y) * 0.5,
            ..geometry(&f)
        };
        let cells: Vec<_> = f.tiles.iter().collect();
        let source = f.clone();
        let mut mesh = build_terrain_mesh(&f).unwrap();
        let footing = mesh.footing_heights.clone();
        let claims = mesh.authored_cells.clone();
        let textured = mesh.textured.indices.len();
        polish_world_surfaces(&mut mesh, "IcePath1F", &cells, &g, [0, 0]);
        assert!(
            mesh.textured.indices.len() < textured,
            "edge paint becomes ice relief"
        );
        assert_eq!(mesh.footing_heights, footing);
        assert_eq!(mesh.authored_cells, claims);
        assert_eq!(f, source);
    }

    fn kanto_bank_fixture(blocks: &[u16]) -> VisualWorldFrame {
        let height = blocks.len() * 4 + 2;
        frame(
            6,
            height as u32,
            (0..height)
                .flat_map(|y| {
                    (0..6).map(move |x| {
                        if x == 0 || x == 5 || y == 0 || y == height - 1 {
                            return material_source("unknown_mod", 0, 0, 0, 0);
                        }
                        let block = blocks[(y - 1) / 4];
                        let art = match block {
                            0x07 => [
                                0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c,
                                0x2c, 0x37, 0x37, 0x37, 0x37,
                            ],
                            0x1a => [
                                0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39,
                                0x39, 0x37, 0x37, 0x37, 0x37,
                            ],
                            0x2f => [
                                0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c, 0x2c,
                                0x2c, 0x37, 0x34, 0x04, 0x04,
                            ],
                            0x42 => [
                                0x2c, 0x2c, 0x40, 0x41, 0x2c, 0x2c, 0x50, 0x51, 0x2c, 0x2c, 0x40,
                                0x41, 0x37, 0x34, 0x50, 0x51,
                            ],
                            0x5c => [
                                0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39, 0x39,
                                0x39, 0x04, 0x04, 0x36, 0x37,
                            ],
                            0x58 => [
                                0x27, 0x2c, 0x2c, 0x2c, 0x27, 0x2c, 0x2c, 0x2c, 0x27, 0x2c, 0x2c,
                                0x2c, 0x27, 0x2c, 0x2c, 0x2c,
                            ],
                            0x59 => [
                                0x2c, 0x2c, 0x2c, 0x24, 0x2c, 0x2c, 0x2c, 0x24, 0x2c, 0x2c, 0x2c,
                                0x24, 0x2c, 0x2c, 0x2c, 0x24,
                            ],
                            0x5a => [
                                0x27, 0x2c, 0x2c, 0x2c, 0x27, 0x2c, 0x2c, 0x2c, 0x27, 0x2c, 0x2c,
                                0x2c, 0x36, 0x37, 0x37, 0x37,
                            ],
                            0x5b => [
                                0x2c, 0x2c, 0x2c, 0x24, 0x2c, 0x2c, 0x2c, 0x24, 0x2c, 0x2c, 0x2c,
                                0x24, 0x37, 0x37, 0x37, 0x34,
                            ],
                            _ => unreachable!(),
                        };
                        let sx = x - 1;
                        let sy = (y - 1) % 4;
                        material_source("kanto", block, sx as u8, sy as u8, art[sy * 4 + sx])
                    })
                })
                .collect(),
        )
    }

    fn kanto_bank_geometry(f: &VisualWorldFrame) -> GridGeometry {
        GridGeometry {
            origin_x: -f.viewport_size.x * 0.5,
            origin_z: -f.viewport_size.y * 0.5,
            ..geometry(f)
        }
    }

    #[test]
    fn kanto_cliff_side_ink_is_mineral_geometry_without_boulders_or_flat_paving() {
        let mut f = frame(
            4,
            4,
            (0..4)
                .flat_map(|y| {
                    (0..4).map(move |x| {
                        material_source("kanto", 0x29, x, y, if x < 2 { 0x11 } else { 0x24 })
                    })
                })
                .collect(),
        );
        f.map_id = "Route24".into();
        let g = kanto_bank_geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| shape_for_source(&t.source))
            .collect::<Vec<_>>();
        assert!(
            cells
                .iter()
                .all(|tile| ground_material(&tile.source).is_none()),
            "native cliff courses cannot borrow a flat ground finish"
        );
        let mut mesh = TerrainMeshData {
            footing_heights: vec![16.; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        let mut claimed = vec![false; 16];
        modeled_exteriors::append_props(&mut mesh, &cells, &shapes, &g, &mut claimed);
        assert!(claimed.iter().all(|claimed| !*claimed));
        assert!(
            mesh.solid.positions.is_empty(),
            "the cliff drawing contains no boulder model"
        );
        let source = f.clone();
        let finished = audit_terrain_mesh_with_images(&f, &Assets::default()).unwrap();
        assert_eq!(
            f, source,
            "render-only cliff recognition preserves native state"
        );
        assert!(
            finished
                .authored_cells
                .iter()
                .all(|claim| *claim != Some("world-exterior/kanto_boundary_path"))
        );
        assert!(
            finished
                .solid
                .positions
                .iter()
                .zip(&finished.solid.uvs)
                .any(|(p, uv)| p[1] > 6. && uv[0] < -9000.),
            "the side drawing must become a real mineral face"
        );
        for (block, x, y, tile) in [
            (0x28, 0, 0, 0x11),
            (0x29, 2, 0, 0x11),
            (0x29, 0, 4, 0x11),
            (0x29, 0, 0, 0x24),
        ] {
            assert_eq!(
                ground_material(&material_source("kanto", block, x, y, tile)),
                None
            );
        }
    }

    #[test]
    fn kanto_directed_bank_replaces_owned_detail_and_grains_caps_without_support_changes() {
        let f = kanto_bank_fixture(&[0x07]);
        let g = kanto_bank_geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let source = f.clone();
        let mut mesh = build_terrain_mesh(&f).unwrap();
        // Model adapters can retain the native zero-height front underlay.
        // Include it here so its fine paint cannot be lifted onto the cap.
        for x in 1..5 {
            let (w, e, n, s) = g.bounds(x, 4);
            append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(x, 4));
        }
        let mut baseline = mesh.clone();
        let raw_top_vertices = mesh
            .textured
            .positions
            .iter()
            .filter(|p| p[1] == 6.)
            .count();
        polish_world_surfaces(&mut mesh, "ViridianCity", &cells, &g, [0, 0]);
        assert!(
            mesh.solid.positions.iter().filter(|p| p[1] == 6.).count() > raw_top_vertices,
            "raised caps receive the same fine ground finish as adjacent lawn"
        );
        let marker = super::super::ledge_approach::BANK_OWNER_UV;
        let owned = mesh
            .solid
            .uvs
            .iter()
            .enumerate()
            .filter_map(|(i, uv)| {
                (uv[0] == marker && mesh.solid.normals[i][2] > 0.7).then_some(i as u32)
            })
            .collect::<std::collections::HashSet<_>>();
        assert!(
            !owned.is_empty(),
            "relief retains authenticated source ownership"
        );
        let cap_grain = mesh
            .solid
            .positions
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                (p[1] > 6. && p[1] < 6.05 && mesh.solid.normals[i][1] > 0.99).then_some(i as u32)
            })
            .collect::<std::collections::HashSet<_>>();
        let underlay_grain = mesh
            .solid
            .positions
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                (p[1] > 0.001 && p[1] < 0.05 && mesh.solid.normals[i][1] > 0.99).then_some(i as u32)
            })
            .collect::<std::collections::HashSet<_>>();
        assert!(!cap_grain.is_empty());
        assert!(
            underlay_grain.is_empty(),
            "buried source floors must not generate a second layer of decoration"
        );
        let claims = mesh.authored_cells.clone();
        let edges = [crystal_render_api::VisualJumpLedge {
            start: bevy::prelude::IVec2::new(1, 5),
            end: bevy::prelude::IVec2::new(5, 5),
            descent: bevy::prelude::IVec2::Y,
        }];
        super::super::terraces::finish_on_map(
            &mut baseline,
            "ViridianCity",
            &cells,
            &g,
            [0, 0],
            &edges,
        );
        super::super::terraces::finish_on_map(
            &mut mesh,
            "ViridianCity",
            &cells,
            &g,
            [0, 0],
            &edges,
        );
        assert_eq!(mesh.footing_heights, baseline.footing_heights);
        assert_eq!(
            (0..6)
                .map(|y| mesh.footing_heights[y * 6 + 2])
                .collect::<Vec<_>>(),
            [6., 6., 6., 6., 6., 0.]
        );
        assert_eq!(mesh.authored_cells, claims);
        assert_eq!(f, source);
        assert!(
            mesh.solid
                .indices
                .iter()
                .all(|i| !underlay_grain.contains(i)),
            "buried underlay detail must not be lifted onto the cap as duplicate coplanar cards"
        );
        assert!(
            mesh.solid
                .indices
                .iter()
                .filter(|i| cap_grain.contains(i))
                .all(|&i| mesh.solid.positions[i as usize][1] > 6.001),
            "cap grain must retain its clearance above the floor"
        );

        assert!(
            mesh.solid.indices.iter().all(|i| !owned.contains(i)),
            "the old front is retired; lateral support returns seal stair openings"
        );
        assert!(
            mesh.solid
                .indices
                .iter()
                .all(|&i| mesh.solid.uvs[i as usize][0] != marker)
        );
        assert!(
            mesh.solid
                .uvs
                .iter()
                .any(|uv| uv[0] < -9000. && uv[1] < -30000.),
            "closed mineral lip is present"
        );
    }

    #[test]
    fn kanto_shallow_banks_finish_actual_mesher_caps_and_all_four_sides() {
        for (block, cap, top_count, side_count) in [
            (0x07, GroundMaterial::Lawn, 16, 16),
            (0x1a, GroundMaterial::Path, 16, 16),
            (0x2f, GroundMaterial::Lawn, 8, 12),
            (0x42, GroundMaterial::Lawn, 8, 12),
            (0x5c, GroundMaterial::Path, 8, 12),
            (0x58, GroundMaterial::Lawn, 16, 16),
            (0x59, GroundMaterial::Lawn, 16, 16),
            (0x5a, GroundMaterial::Lawn, 16, 16),
            (0x5b, GroundMaterial::Lawn, 16, 16),
        ] {
            let f = kanto_bank_fixture(&[block]);
            let g = kanto_bank_geometry(&f);
            let cells: Vec<_> = f.tiles.iter().collect();
            let raw = build_terrain_mesh(&f).unwrap();
            let mut counts = [0; 5];
            let mut mesh = TerrainMeshData {
                footing_heights: raw.footing_heights.clone(),
                authored_cells: raw.authored_cells.clone(),
                ..Default::default()
            };
            for base in (0..raw.textured.positions.len()).step_by(4) {
                let p = &raw.textured.positions[base..base + 4];
                let n = raw.textured.normals[base];
                let uv = &raw.textured.uvs[base..base + 4];
                let sample = sampled_cell(uv, &g).unwrap();
                let material = kanto_shallow_bank_surface(p, n, uv, sample, &cells, &g, &[]);
                if p.iter().all(|v| v[1] == 0.0) {
                    let front_underlay = n == [0., 1., 0.]
                        && matches!(
                            cells[sample].source.tile_index,
                            0x37 | 0x34 | 0x36 | 0x27 | 0x24
                        );
                    assert_eq!(
                        material,
                        front_underlay.then_some(cap),
                        "only the complete raised front's underlay loses its pixel bank ink"
                    );
                    continue;
                }
                assert_eq!(
                    material,
                    Some(if n[1] == 1.0 {
                        cap
                    } else {
                        GroundMaterial::Bank
                    })
                );
                let direction = match n {
                    [0.0, 1.0, 0.0] => 0,
                    [0.0, 0.0, -1.0] => 1,
                    [0.0, 0.0, 1.0] => 2,
                    [-1.0, 0.0, 0.0] => 3,
                    [1.0, 0.0, 0.0] => 4,
                    _ => panic!("unexpected native bank normal"),
                };
                counts[direction] += 1;
                for axis in 0..3 {
                    let mut changed = p.to_vec();
                    changed[0][axis] += 0.25;
                    assert_eq!(
                        kanto_shallow_bank_surface(&changed, n, uv, sample, &cells, &g, &[]),
                        None,
                        "clipped/custom geometry must retain source art"
                    );
                }
                append_quad_colors(
                    &mut mesh.textured,
                    p.try_into().unwrap(),
                    n,
                    uv.try_into().unwrap(),
                    raw.textured.colors[base..base + 4].try_into().unwrap(),
                );
            }
            assert_eq!(counts[0], top_count);
            assert_eq!(counts[1..].iter().sum::<usize>(), side_count);
            assert!(counts.iter().all(|&count| count > 0));
            // Apply the real finish to every original bank quad together.
            // Caps retain their support plane; the earthen side finish adds
            // bounded relief and rim grass instead of retaining flat gray walls.
            let before = mesh.clone();
            polish_world_surfaces(&mut mesh, "Route4", &cells, &g, [0, 0]);
            assert!(mesh.textured.positions.is_empty());
            for (&point, &normal) in before
                .textured
                .positions
                .iter()
                .zip(&before.textured.normals)
            {
                if normal == [0., 1., 0.] {
                    assert!(
                        mesh.solid
                            .positions
                            .iter()
                            .zip(&mesh.solid.normals)
                            .any(|(p, n)| *p == point && *n == normal),
                        "native cap support stays exact"
                    );
                }
            }
            let min = before
                .textured
                .positions
                .iter()
                .fold([f32::INFINITY; 3], |a, p| {
                    std::array::from_fn(|i| a[i].min(p[i]))
                });
            let max = before
                .textured
                .positions
                .iter()
                .fold([f32::NEG_INFINITY; 3], |a, p| {
                    std::array::from_fn(|i| a[i].max(p[i]))
                });
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| p.iter().all(|v| v.is_finite())
                        && p[0] >= min[0] - g.tile_width * 0.2
                        && p[0] <= max[0] + g.tile_width * 0.2
                        && p[2] >= min[2] - g.tile_height * 0.2
                        && p[2] <= max[2] + g.tile_height * 0.2),
                "soil relief stays close to the original face footprint: block={block:x}, min={min:?}, max={max:?}, outside={:?}",
                mesh.solid
                    .positions
                    .iter()
                    .filter(|p| p[0] < min[0] - g.tile_width * 0.2
                        || p[0] > max[0] + g.tile_width * 0.2
                        || p[2] < min[2] - g.tile_height * 0.2
                        || p[2] > max[2] + g.tile_height * 0.2)
                    .take(4)
                    .collect::<Vec<_>>()
            );
            assert_eq!(mesh.footing_heights, before.footing_heights);
            assert_eq!(mesh.authored_cells, before.authored_cells);
            assert!(mesh.animated_textured.positions.is_empty());
            assert!(mesh.animated_solid.positions.is_empty());
            if block == 0x2f {
                for y in 1..5 {
                    assert_eq!(&mesh.footing_heights[y * 6 + 3..y * 6 + 5], &[0.0, 0.0]);
                }
            }
        }
    }

    #[test]
    fn kanto_shallow_bank_finish_uses_the_actual_connected_run_uv_sample() {
        let f = kanto_bank_fixture(&[0x07, 0x1a]);
        let g = kanto_bank_geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mesh = build_terrain_mesh(&f).unwrap();
        let mut borrowed = 0;
        for base in (0..mesh.textured.positions.len()).step_by(4) {
            let p = &mesh.textured.positions[base..base + 4];
            let n = mesh.textured.normals[base];
            if n != [0.0, 1.0, 0.0] || p[0][1] == 0.0 {
                continue;
            }
            let uv = &mesh.textured.uvs[base..base + 4];
            let sample = sampled_cell(uv, &g).unwrap();
            let expected = if cells[sample].source.tile_index == 0x2c {
                GroundMaterial::Lawn
            } else {
                GroundMaterial::Path
            };
            assert_eq!(
                kanto_shallow_bank_surface(p, n, uv, sample, &cells, &g, &[]),
                Some(expected)
            );
            let owner = cell_at(&g, (p[0][0] + p[2][0]) * 0.5, (p[0][2] + p[2][2]) * 0.5).unwrap();
            borrowed +=
                usize::from(cells[owner].source.metatile_id != cells[sample].source.metatile_id);
        }
        assert!(
            borrowed > 0,
            "the mesher really borrows cap UVs across a mixed bank run"
        );
    }

    #[test]
    fn kanto_shallow_bank_finish_rejects_changed_clipped_unknown_and_claimed_sources() {
        for block in [0x07, 0x1a, 0x2f, 0x42, 0x58, 0x59, 0x5a, 0x5b, 0x5c] {
            let f = kanto_bank_fixture(&[block]);
            let g = kanto_bank_geometry(&f);
            let source_index = 7;
            assert!(complete_kanto_shallow_bank(
                source_index,
                &f.tiles.iter().collect::<Vec<_>>(),
                &g
            ));
            for y in 1..5 {
                for x in 1..5 {
                    for field in 0..4 {
                        let mut changed = f.clone();
                        let source = &mut changed.tiles[y * 6 + x].source;
                        match field {
                            0 => source.tile_index ^= 1,
                            1 => source.subtile_column = 4,
                            2 => source.subtile_row = 4,
                            _ => source.tileset_id = std::sync::Arc::from("unknown_mod"),
                        }
                        assert!(!complete_kanto_shallow_bank(
                            source_index,
                            &changed.tiles.iter().collect::<Vec<_>>(),
                            &g
                        ));
                    }
                }
            }
            for (width, height, dx, dy) in [(3, 4, 0, 0), (3, 4, 1, 0), (4, 3, 0, 0), (4, 3, 0, 1)]
            {
                let sources = (0..height)
                    .flat_map(|y| {
                        (0..width).map({
                            let f = &f;
                            move |x| f.tiles[(y + 1 + dy) * 6 + x + 1 + dx].source.clone()
                        })
                    })
                    .collect();
                let cropped = frame(width as u32, height as u32, sources);
                let cg = kanto_bank_geometry(&cropped);
                let cells: Vec<_> = cropped.tiles.iter().collect();
                for i in 0..cells.len() {
                    assert!(!complete_kanto_shallow_bank(i, &cells, &cg));
                }
            }
        }
        let f = kanto_bank_fixture(&[0x07]);
        let g = kanto_bank_geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mut top = SurfaceMeshData::default();
        append_top(
            &mut top,
            g.bounds(1, 1).into(),
            crate::profile::JUMP_LEDGE_HEIGHT,
            g.uv(1, 1),
        );
        let p = &top.positions;
        let uv = &top.uvs;
        let n = [0.0, 1.0, 0.0];
        for block in [0x06, 0x28, 0x3f, 0x57, 0x79] {
            let mut changed = f.clone();
            for t in &mut changed.tiles {
                t.source.metatile_id = block;
            }
            assert_eq!(
                kanto_shallow_bank_surface(
                    p,
                    n,
                    uv,
                    7,
                    &changed.tiles.iter().collect::<Vec<_>>(),
                    &g,
                    &[]
                ),
                None
            );
        }
        let mut claims = vec![None; cells.len()];
        claims[7] = Some("custom/model");
        assert_eq!(
            kanto_shallow_bank_surface(p, n, uv, 7, &cells, &g, &claims),
            None
        );
        for axis in 0..3 {
            let mut changed = p.clone();
            changed[0][axis] += 0.25;
            assert_eq!(
                kanto_shallow_bank_surface(&changed, n, uv, 7, &cells, &g, &[]),
                None
            );
        }
        for height in [0.0, 3.0, 8.0, 16.0] {
            let mut changed = p.clone();
            for v in &mut changed {
                v[1] = height;
            }
            assert_eq!(
                kanto_shallow_bank_surface(&changed, n, uv, 7, &cells, &g, &[]),
                None
            );
        }
        let mut changed_uv = uv.clone();
        changed_uv[0][0] += 0.01;
        assert_eq!(
            kanto_shallow_bank_surface(p, n, &changed_uv, 7, &cells, &g, &[]),
            None
        );
        assert_eq!(
            kanto_shallow_bank_surface(p, [0.1, 0.99, 0.0], uv, 7, &cells, &g, &[]),
            None
        );
    }

    #[test]
    fn johto_ledge_side_verges_use_owned_ground_with_original_footing() {
        for block in [0x4f, 0x51] {
            let mut f = frame(
                4,
                4,
                (0..4)
                    .flat_map(|y| {
                        (0..4).map(move |x| {
                            let tile = if block == 0x51 && y == 3 {
                                if x == 3 { 0x4d } else { 0x4c }
                            } else if x == 3 {
                                0x3d
                            } else if block == 0x51 {
                                0x06
                            } else {
                                0x05
                            };
                            source_with_tile(block, x, y, tile)
                        })
                    })
                    .collect(),
            );
            let before = build_terrain_mesh(&f).unwrap();
            f.map_id = std::sync::Arc::from("Route29");
            let after = build_terrain_mesh(&f).unwrap();
            assert_eq!(before.footing_heights, after.footing_heights);
            let mut g = geometry(&f);
            g.origin_x = -f.viewport_size.x * 0.5;
            g.origin_z = -f.viewport_size.y * 0.5;
            let (west, _, _, _) = g.bounds(3, 0);
            let height = shape_for_source(&source_with_tile(block, 3, 0, 0x3d))
                .surface_height(g.tile_height);
            let border: Vec<_> = after
                .solid
                .positions
                .iter()
                .zip(&after.solid.colors)
                .zip(&after.solid.normals)
                .filter(|((p, _), n)| {
                    p[0] > west + 0.001
                        && (p[1]
                            - height
                                * if block == 0x51 {
                                    ((p[2] - g.origin_z) / (4.0 * g.tile_height)).clamp(0.0, 1.0)
                                } else {
                                    1.0
                                })
                        .abs()
                            < 0.05
                        && n[1] > 0.9
                })
                .collect();
            assert!(!border.is_empty(), "side verge missing for block {block:x}");
            assert!(
                border.iter().any(|((_, c), _)| c[1] > c[0] + 0.04),
                "borrowed path art painted the flat border of block {block:x}"
            );
        }
    }

    #[test]
    fn shallow_ledge_finish_preserves_the_native_datum_vertices_and_normals() {
        let mut f = frame(
            4,
            4,
            (0..4)
                .flat_map(|y| {
                    (0..4).map(move |x| {
                        source_with_tile(0x56, x, y, if y == 3 { 0x4c } else { 0x06 })
                    })
                })
                .collect(),
        );
        let before = build_terrain_mesh(&f).unwrap();
        f.map_id = std::sync::Arc::from("Route30");
        let after = build_terrain_mesh(&f).unwrap();
        assert_eq!(before.footing_heights, after.footing_heights);
        for (p, n) in before
            .textured
            .positions
            .iter()
            .zip(&before.textured.normals)
        {
            assert!(
                after
                    .textured
                    .positions
                    .iter()
                    .zip(&after.textured.normals)
                    .chain(after.solid.positions.iter().zip(&after.solid.normals))
                    .any(|(q, m)| p == q && n == m),
                "material finish must preserve every native ledge vertex/normal"
            );
        }
        assert!(
            after
                .solid
                .positions
                .iter()
                .any(|v| (v[1] - 6.0).abs() < 0.001)
        );
        let source = source_with_tile(0x74, 0, 0, 0x3b);
        assert!(
            !shallow_bank_source(&source),
            "tower-side reuse is outside the shallow-bank vocabulary"
        );
        assert!(!shallow_bank_source(&source_with_tile(0x56, 0, 0, 0x37)));
    }

    #[test]
    fn lawn_shore_soil_keeps_all_four_bank_perimeters_and_rejects_unknown_contacts() {
        let mut f = frame(3, 3, vec![source_with_tile(0x35, 0, 0, 0x14); 9]);
        f.tiles[4].source = source_with_tile(0x01, 0, 0, 0x05);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let low = CellShape::Water.surface_height(g.tile_height);
        for direction in Direction::ALL {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: vec![low; 9],
                ..Default::default()
            };
            mesh.footing_heights[4] = 0.;
            let (w, e, n, s) = g.bounds(1, 1);
            append_textured_shoreline(
                &mut mesh.textured,
                &g,
                1,
                1,
                direction,
                [w, e, n, s],
                low,
                0.,
            );
            let p: [[f32; 3]; 4] = mesh.textured.positions[..].try_into().unwrap();
            let normal = mesh.textured.normals[0];
            assert!(lawn_water_bank(
                "LakeOfRage",
                &p,
                normal,
                &cells[4].source,
                &cells,
                &g,
                &mesh.authored_cells
            ));
            for map in ["Route26", "Route43", "CherrygroveCity", "NewBarkTown"] {
                assert!(lawn_water_bank(
                    map,
                    &p,
                    normal,
                    &cells[4].source,
                    &cells,
                    &g,
                    &mesh.authored_cells
                ));
            }
            assert!(!lawn_water_bank(
                "Route43Gate",
                &p,
                normal,
                &cells[4].source,
                &cells,
                &g,
                &mesh.authored_cells
            ));
            let mut claims = mesh.authored_cells.clone();
            claims[4] = Some("johto/tree");
            assert!(!lawn_water_bank(
                "LakeOfRage",
                &p,
                normal,
                &cells[4].source,
                &cells,
                &g,
                &claims
            ));
            let changed = p.map(|mut v| {
                v[1] -= g.tile_height;
                v
            });
            assert!(!lawn_water_bank(
                "LakeOfRage",
                &changed,
                normal,
                &cells[4].source,
                &cells,
                &g,
                &mesh.authored_cells
            ));
            let footing = mesh.footing_heights.clone();
            let claims = mesh.authored_cells.clone();
            polish_world_surfaces(&mut mesh, "LakeOfRage", &cells, &g, [0, 0]);
            assert!(mesh.textured.positions.is_empty());
            assert!(!mesh.solid.indices.is_empty());
            for corner in p {
                assert!(mesh.solid.positions.contains(&corner));
            }
            assert_eq!(mesh.footing_heights, footing);
            assert_eq!(mesh.authored_cells, claims);
            let mut changed = f.clone();
            changed.tiles[4].source.tileset_id = std::sync::Arc::from("unknown");
            let changed_cells: Vec<_> = changed.tiles.iter().collect();
            assert!(!lawn_water_bank(
                "LakeOfRage",
                &p,
                normal,
                &cells[4].source,
                &changed_cells,
                &g,
                &claims
            ));
            changed = f.clone();
            for tile in &mut changed.tiles {
                tile.source = source_with_tile(0x01, 0, 0, 0x05);
            }
            let changed_cells: Vec<_> = changed.tiles.iter().collect();
            assert!(!lawn_water_bank(
                "LakeOfRage",
                &p,
                normal,
                &cells[4].source,
                &changed_cells,
                &g,
                &claims
            ));
        }
    }

    #[test]
    fn rocky_lawn_water_contacts_cover_kanto_and_forest_without_claiming_foreign_art() {
        for (map, tileset, land_tile) in [
            ("CeruleanCity", "kanto", 0x2c),
            ("IlexForest", "forest", 0x05),
        ] {
            let mut f = frame(3, 3, vec![source_with_tile(0x35, 0, 0, 0x14); 9]);
            for tile in &mut f.tiles {
                tile.source.tileset_id = tileset.into();
            }
            f.tiles[4].source = source_with_tile(0x01, 0, 0, land_tile);
            f.tiles[4].source.tileset_id = tileset.into();
            let g = geometry(&f);
            let cells: Vec<_> = f.tiles.iter().collect();
            let low = CellShape::Water.surface_height(g.tile_height);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: vec![low; 9],
                ..Default::default()
            };
            mesh.footing_heights[4] = 0.;
            let (w, e, n, s) = g.bounds(1, 1);
            append_textured_shoreline(
                &mut mesh.textured,
                &g,
                1,
                1,
                Direction::South,
                [w, e, n, s],
                low,
                0.,
            );
            let feet = mesh.footing_heights.clone();
            polish_world_surfaces(&mut mesh, map, &cells, &g, [0, 0]);
            assert!(
                mesh.textured.positions.is_empty(),
                "{map} must use native rock at its water edge"
            );
            assert!(
                mesh.solid.positions.iter().any(|p| p[2] > s + 0.05),
                "{map} water wall needs physical rock relief"
            );
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|uv| *uv == [0.; 2]
                        || (uv[0] > 87000. && uv[0] < 90000. && uv[1] < -10000.)),
                "water banks retain solid or shader-finished mineral, never atlas sprites"
            );
            assert_eq!(mesh.footing_heights, feet);
            assert!(mesh.authored_cells.iter().all(Option::is_none));
        }
    }

    #[test]
    fn path_shore_soil_closes_cherrygrove_water_contacts_at_exact_source_datums() {
        let mut f = frame(3, 3, vec![source_with_tile(0x35, 0, 0, 0x14); 9]);
        f.tiles[4].source = source_with_tile(0x00, 0, 0, 0x06);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let low = CellShape::Water.surface_height(g.tile_height);
        for direction in Direction::ALL {
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: vec![low; 9],
                ..Default::default()
            };
            mesh.footing_heights[4] = 0.;
            let (w, e, n, s) = g.bounds(1, 1);
            append_textured_shoreline(
                &mut mesh.textured,
                &g,
                1,
                1,
                direction,
                [w, e, n, s],
                low,
                0.,
            );
            let corners = mesh.textured.positions.clone();
            let floor = mesh.footing_heights.clone();
            let claims = mesh.authored_cells.clone();
            polish_world_surfaces(&mut mesh, "CherrygroveCity", &cells, &g, [0, 0]);
            assert!(
                mesh.textured.positions.is_empty(),
                "path edge must receive the soil finish"
            );
            for corner in corners {
                assert!(mesh.solid.positions.contains(&corner));
            }
            assert_eq!(mesh.footing_heights, floor);
            assert_eq!(mesh.authored_cells, claims);
            // Raising the water must not move the existing buried rim stones.
            // Their support extends below the new shallow liquid surface.
            let buried = (low - g.tile_height * 0.20).min(-g.tile_height * 0.40);
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| p[1] >= buried && p[1] <= g.tile_height * 0.23)
            );
            assert!(
                mesh.solid.positions.iter().any(|p| p[1] > 0.05),
                "a dry-side rock lip must make the water boundary visible from above"
            );
        }
    }

    #[test]
    fn lake_cabin_corner_crowns_share_grove_without_sprite_floor_fragments() {
        for (block, crown_row) in [(0x3c, 0usize), (0x3e, 2usize)] {
            let mut sources = (0..4)
                .flat_map(|y| (0..4).map(move |x| source_with_tile(block, x, y, 0x05)))
                .collect::<Vec<_>>();
            for (dy, row) in [[0x1e, 0x1f], [0x3e, 0x3f]].iter().enumerate() {
                for (x, &tile) in row.iter().enumerate() {
                    sources[(crown_row + dy) * 4 + x].tile_index = tile;
                }
            }
            let mut f = frame(4, 4, sources);
            f.map_id = std::sync::Arc::from("LakeOfRage");
            let mut g = geometry(&f);
            g.origin_x = -(g.width as f32 * g.tile_width) * 0.5;
            g.origin_z = -(g.height as f32 * g.tile_height) * 0.5;
            let cells: Vec<_> = f.tiles.iter().collect();
            for map in ["LakeOfRage", "Route43", "CherrygroveCity"] {
                let plots = tree_placements(map, &cells, &g);
                assert_eq!(plots.len(), 1);
                assert_eq!(
                    (
                        plots[0].column,
                        plots[0].row,
                        plots[0].width,
                        plots[0].height
                    ),
                    (0, crown_row, 2, 2)
                );
                let reserved = preferred_scenery_cells(map, &cells, &g);
                assert_eq!(reserved.iter().filter(|&&v| v).count(), 4);
            }
            let mut mesh =
                build_terrain_mesh_with_samples(&f, &TerrainImageSamples::default()).unwrap();
            // Exercise the production outdoor finish even when the test
            // process has authored exterior loading disabled.
            polish_world_surfaces(&mut mesh, "LakeOfRage", &cells, &g, [0, 0]);
            assert!(
                mesh.textured.positions.is_empty(),
                "block {block:x}: complete corner crown must not retain a sprite square"
            );
            assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
            assert!(!mesh.solid.indices.is_empty());
            f.tiles[crown_row * 4].source.subtile_column = 1;
            let cells: Vec<_> = f.tiles.iter().collect();
            assert!(
                tree_placements("LakeOfRage", &cells, &g).is_empty(),
                "changed source phase must retain its original drawing"
            );
        }
    }

    #[test]
    fn cherrygrove_mixed_shoreline_block_models_three_complete_trees_only() {
        // Actual source drawing east of Cherrygrove Center: three independent
        // crowns and one open lawn quadrant, not a single four-cell-wide tree.
        let art = [
            [0x1e, 0x1f, 0x05, 0x05],
            [0x3e, 0x3f, 0x05, 0x05],
            [0x1e, 0x1f, 0x1e, 0x1f],
            [0x3e, 0x3f, 0x3e, 0x3f],
        ];
        let sources = (0..4)
            .flat_map(|y| {
                (0..4).map(move |x| source_with_tile(0x64, x, y, art[y as usize][x as usize]))
            })
            .collect();
        let mut f = frame(4, 4, sources);
        f.map_id = std::sync::Arc::from("CherrygroveCity");
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let plots = tree_placements("CherrygroveCity", &cells, &g);
        assert_eq!(
            plots.iter().map(|p| (p.column, p.row)).collect::<Vec<_>>(),
            vec![(0, 0), (0, 2), (2, 2)]
        );
        assert!(tree_placements("UnionCave1F", &cells, &g).is_empty());
        for map in [
            "LakeOfRage",
            "Route43",
            "Route32",
            "Route35",
            "Route42",
            "Route44",
            "Route45",
            "Route46",
            "BlackthornCity",
            "EcruteakCity",
            "MahoganyTown",
        ] {
            let lake_plots = tree_placements(map, &cells, &g);
            assert_eq!(
                lake_plots
                    .iter()
                    .map(|p| (p.column, p.row, p.width, p.height))
                    .collect::<Vec<_>>(),
                plots
                    .iter()
                    .map(|p| (p.column, p.row, p.width, p.height))
                    .collect::<Vec<_>>(),
                "{map} reuses exact mixed crown signatures"
            );
            let reserved = preferred_scenery_cells(map, &cells, &g);
            assert_eq!(reserved.iter().filter(|&&v| v).count(), 12);
            let finish = GroundFinish::new(map, &cells, &g, [0, 0]);
            assert_eq!(finish.shadows.iter().filter(|s| s.tree).count(), 3);
            assert!(finish.shadows.iter().all(|s| s.trunk_center.is_some()));
        }
        let reserved = preferred_scenery_cells("CherrygroveCity", &cells, &g);
        assert_eq!(reserved.iter().filter(|&&v| v).count(), 12);
        assert!(!reserved[2] && !reserved[3] && !reserved[6] && !reserved[7]);
        let mesh = build_terrain_mesh_with_samples(&f, &TerrainImageSamples::default()).unwrap();
        assert!(
            mesh.textured.positions.is_empty(),
            "verified crown art must not remain as bright sprite fragments"
        );
        assert!(mesh.solid.positions.len() >= 3 * 1000);
        assert!(mesh.footing_heights.iter().all(|h| *h == 0.0));
        let canopy_height = mesh
            .solid
            .positions
            .iter()
            .map(|p| p[1])
            .fold(0.0_f32, f32::max);
        assert!(
            canopy_height > g.tile_height * 3. && canopy_height <= g.tile_height * 8.,
            "coastal town trees need a broad town crown, not vertically stretched world trees: {canopy_height}"
        );
        f.tiles[0].source.tile_index = 0x05;
        let cells: Vec<_> = f.tiles.iter().collect();
        assert_eq!(
            tree_placements("CherrygroveCity", &cells, &g).len(),
            2,
            "altered or incomplete crown remains faithful source art"
        );
        f.tiles[0].source.tile_index = 0x1e;
        f.tiles[1].source.subtile_column = 3;
        let cells: Vec<_> = f.tiles.iter().collect();
        assert_eq!(
            tree_placements("CherrygroveCity", &cells, &g).len(),
            2,
            "source phase is part of the complete signature"
        );
    }

    #[test]
    fn modeled_signs_require_the_complete_verified_art_and_stay_in_the_source_plot() {
        let mut sources = vec![source_with_tile(0x01, 0, 0, 0x06); 12];
        let art = [[0x4e, 0x4f], [0x5e, 0x5f]];
        for y in 0..2 {
            for x in 0..2 {
                sources[y * 4 + x] = source_with_tile(0x45, x as u8, y as u8, art[y][x]);
            }
        }
        let mut frame = frame(4, 3, sources);
        let geometry = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let shapes: Vec<_> = cells.iter().map(|c| shape_for_source(&c.source)).collect();
        assert_eq!(sign_placements(&cells, &shapes, &geometry).len(), 1);
        let mut claimed = vec![false; cells.len()];
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0; cells.len()],
            ..Default::default()
        };
        append_signs(
            &mut mesh,
            "AzaleaTown",
            &cells,
            &shapes,
            &geometry,
            &mut claimed,
        );
        assert!(mesh.solid.positions.is_empty());
        append_signs(&mut mesh, MAP, &cells, &shapes, &geometry, &mut claimed);
        assert_eq!(claimed.iter().filter(|&&c| c).count(), 4);
        assert!(mesh.solid.positions.iter().all(|p| p[0] > -32.0
            && p[0] < -16.0
            && p[2] > -40.0
            && p[2] < -24.0
            && p[1] >= 0.0
            && p[1] <= 16.001));
        assert!(mesh.footing_heights.iter().all(|&y| y == 0.0));
        frame.tiles[1].source.tile_index = 0x06;
        let cells: Vec<_> = frame.tiles.iter().collect();
        assert!(sign_placements(&cells, &shapes, &geometry).is_empty());
    }

    #[test]
    fn johto_signs_follow_live_paint_without_moving_posts_or_footing() {
        let mut sources = vec![source_with_tile(0x01, 0, 0, 0x06); 12];
        for (y, row) in [[0x4e, 0x4f], [0x5e, 0x5f]].into_iter().enumerate() {
            for (x, tile) in row.into_iter().enumerate() {
                sources[y * 4 + x] = source_with_tile(0x45, x as u8, y as u8, tile);
            }
        }
        let f = frame(4, 3, sources);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let shapes: Vec<_> = cells.iter().map(|c| shape_for_source(&c.source)).collect();
        let mut baseline = TerrainMeshData {
            footing_heights: vec![0.; 12],
            ..Default::default()
        };
        let mut baseline_claims = vec![false; 12];
        append_signs(
            &mut baseline,
            MAP,
            &cells,
            &shapes,
            &g,
            &mut baseline_claims,
        );
        for palette in [
            [
                [40, 40, 40, 255],
                [130, 130, 130, 255],
                [230, 230, 230, 255],
            ],
            [[8, 16, 40, 255], [48, 72, 120, 255], [120, 176, 240, 255]],
        ] {
            let mut images = TerrainImageSamples::default();
            let pixels: Vec<_> = (0..64).flat_map(|i| palette[i % 3]).collect();
            for tile in &cells {
                images
                    .pixels
                    .insert(tile.texture.id(), TileImageSample::Rgba(pixels.clone()));
            }
            for generic in [false, true] {
                let mut mesh = TerrainMeshData {
                    footing_heights: vec![0.; 12],
                    ..Default::default()
                };
                let mut claims = vec![false; 12];
                if generic {
                    super::super::modeled_exteriors::append_props_with_samples(
                        &mut mesh,
                        &cells,
                        &shapes,
                        &g,
                        &mut claims,
                        Some(&images),
                    );
                } else {
                    append_signs_with_samples(
                        &mut mesh,
                        MAP,
                        &cells,
                        &shapes,
                        &g,
                        &mut claims,
                        Some(&images),
                    );
                }
                assert_eq!(mesh.solid.positions, baseline.solid.positions);
                assert_eq!(mesh.solid.normals, baseline.solid.normals);
                assert_eq!(mesh.solid.indices, baseline.solid.indices);
                assert_eq!(mesh.footing_heights, baseline.footing_heights);
                assert_eq!(claims, baseline_claims);
                assert_ne!(mesh.solid.colors, baseline.solid.colors);
                assert!(
                    mesh.solid
                        .uvs
                        .iter()
                        .all(|uv| *uv == crate::scenery_finish::SOURCE_PAINT_UV)
                );
                if palette[0][0] == palette[0][1] {
                    assert!(
                        mesh.solid
                            .colors
                            .iter()
                            .all(|c| (c[0] - c[1]).abs() < 0.001 && (c[1] - c[2]).abs() < 0.001)
                    );
                }
            }
        }
        let mut mesh = TerrainMeshData::default();
        let mut claims = vec![false; 12];
        append_signs_with_samples(
            &mut mesh,
            MAP,
            &cells,
            &shapes,
            &g,
            &mut claims,
            Some(&TerrainImageSamples::default()),
        );
        assert!(mesh.solid.positions.is_empty());
        assert!(claims.iter().all(|&claimed| !claimed));
    }

    #[test]
    fn indexed_tree_underlay_matches_full_scan_at_clipped_and_partial_plots() {
        let g = GridGeometry {
            width: 128,
            height: 96,
            tile_width: 8.,
            tile_height: 6.,
            origin_x: -47.5,
            origin_z: -12.25,
        };
        let mut shadows = Vec::new();
        for row in (0..g.height).step_by(4) {
            for col in (0..g.width).step_by(4) {
                let (x, _, z, _) = g.bounds(col, row);
                shadows.push(GroundShadow {
                    bounds: [x - 3., x + 16., z + 0.25, z + 19.],
                    tree: col % 12 != 0,
                    trunk_center: None,
                });
            }
        }
        let (x, _, z, _) = g.bounds(g.width - 1, g.height - 1);
        shadows.push(GroundShadow {
            bounds: [x, x + 40., z, z + 30.],
            tree: true,
            trunk_center: None,
        });
        let mut materials = vec![Some(GroundMaterial::Path); g.width * g.height];
        let cells = index_ground_shadows(&shadows, &mut materials, &g);
        assert!(cells.iter().map(Vec::len).sum::<usize>() <= 16 * shadows.len());
        let mut expected = vec![Some(GroundMaterial::Path); materials.len()];
        for shadow in shadows.iter().filter(|s| s.tree) {
            let [w, e, n, s] = shadow.bounds;
            for (i, material) in expected.iter_mut().enumerate() {
                let (x0, x1, z0, z1) = g.bounds(i % g.width, i / g.width);
                if x0 >= w && x1 <= e && z0 >= n && z1 <= s {
                    *material = Some(GroundMaterial::Lawn);
                }
            }
        }
        assert_eq!(materials, expected);
    }

    #[test]
    fn spatial_shadow_lookup_is_color_identical_to_full_scene_scan() {
        let width = 68;
        let height = 66;
        let sources = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    if x < 64 && y < 64 {
                        source_with_tile(
                            0x05,
                            (x % 4) as u8,
                            (y % 4) as u8,
                            (if y % 4 == 0 {
                                0x1e
                            } else if y % 4 == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + (x % 2) as u16,
                        )
                    } else {
                        source_with_tile(0x01, (x % 4) as u8, (y % 4) as u8, 0x05)
                    }
                })
            })
            .collect();
        let f = frame(width, height, sources);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let fast = GroundFinish::new("Route29", &cells, &g, [0, 0]);
        let reference = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: fast.sunlit_grove,
            blend: fast.blend.clone(),
            shore: fast.shore.clone(),
            geometry: &g,
            map_origin: [0, 0],
            shadows: fast.shadows.clone(),
            shadow_cells: None,
        };
        assert_eq!(fast.shadows.len(), 512);
        let max_candidates = fast
            .shadow_cells
            .as_ref()
            .unwrap()
            .iter()
            .map(Vec::len)
            .max()
            .unwrap();
        assert!(
            max_candidates <= 4,
            "contact shade must consider local plots, not the entire forest"
        );
        for y in 0..height * 2 + 1 {
            for x in 0..width * 2 + 1 {
                let p = [
                    g.origin_x + x as f32 * 4.0,
                    0.0,
                    g.origin_z + y as f32 * 4.0,
                ];
                assert_eq!(
                    fast.color(GroundMaterial::Lawn, p),
                    reference.color(GroundMaterial::Lawn, p)
                );
            }
        }
    }

    #[test]
    #[ignore = "opt-in full/adaptive geometry and build-time measurement"]
    fn benchmark_dense_modeled_terrain_budget() {
        let width = 68;
        let height = 66;
        let sources = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    if x < 48 && y < 64 {
                        source_with_tile(
                            0x05,
                            (x % 4) as u8,
                            (y % 4) as u8,
                            (if y % 4 == 0 {
                                0x1e
                            } else if y % 4 == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + (x % 2) as u16,
                        )
                    } else if x < 64 && y < 64 {
                        source_with_tile(0x03, (x % 4) as u8, (y % 4) as u8, 0x04)
                    } else {
                        source_with_tile(0x01, (x % 4) as u8, (y % 4) as u8, 0x05)
                    }
                })
            })
            .collect();
        let mut f = frame(width, height, sources);
        f.map_id = std::sync::Arc::from("Route29");
        let profiles: crate::live_profiles::Document = serde_json::from_str(include_str!(
            "../../../../modpacks/voxel-view/profiles.json"
        ))
        .unwrap();
        let start = std::time::Instant::now();
        let mesh = build_instanced_terrain_mesh_with_profiles(
            &f,
            &TerrainImageSamples::default(),
            &profiles,
        )
        .unwrap();
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert!(mesh.footing_heights.iter().all(|h| *h == 0.0));
        assert!(mesh.textured.positions.is_empty());
        println!(
            "terrain_budget detail={} grid=68x66 trees=384 grass=1024 vertices={} triangles={} bytes={} build_ms={:.2}",
            if crate::new_bark_models::scenery_full_detail() {
                "full"
            } else {
                "adaptive"
            },
            mesh.solid.positions.len(),
            mesh.solid.indices.len() / 3,
            mesh.solid.positions.len() * 48 + mesh.solid.indices.len() * 4,
            elapsed
        );
    }

    #[test]
    #[ignore = "opt-in comparative CPU benchmark; correctness is covered separately"]
    fn benchmark_dense_forest_contact_shadow_lookup() {
        let width = 68;
        let height = 66;
        let sources = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    if x < 64 && y < 64 {
                        source_with_tile(
                            0x05,
                            (x % 4) as u8,
                            (y % 4) as u8,
                            (if y % 4 == 0 {
                                0x1e
                            } else if y % 4 == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + (x % 2) as u16,
                        )
                    } else {
                        source_with_tile(0x01, 0, 0, 0x05)
                    }
                })
            })
            .collect();
        let f = frame(width, height, sources);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let fast = GroundFinish::new("Route29", &cells, &g, [0, 0]);
        let reference = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: fast.sunlit_grove,
            blend: fast.blend.clone(),
            shore: fast.shore.clone(),
            geometry: &g,
            map_origin: [0, 0],
            shadows: fast.shadows.clone(),
            shadow_cells: None,
        };
        let run = |finish: &GroundFinish| {
            let started = std::time::Instant::now();
            let mut checksum = 0.0;
            for _ in 0..10 {
                for y in 0..height * 2 {
                    for x in 0..width * 2 {
                        checksum += std::hint::black_box(finish.color(
                            GroundMaterial::Lawn,
                            [
                                g.origin_x + x as f32 * 4.0,
                                0.0,
                                g.origin_z + y as f32 * 4.0,
                            ],
                        ))[0];
                    }
                }
            }
            (started.elapsed().as_secs_f64() * 1000.0, checksum)
        };
        let old = run(&reference);
        let new = run(&fast);
        assert_eq!(old.1, new.1);
        println!(
            "shadow_lookup trees={} samples={} full_scan_ms={:.2} indexed_ms={:.2} speedup={:.2}",
            fast.shadows.len(),
            width * height * 4 * 10,
            old.0,
            new.0,
            old.0 / new.0
        );
    }

    #[test]
    fn contact_shadows_are_soft_bounded_and_do_not_change_surface_height() {
        let frame = frame(2, 2, vec![source_with_tile(0x01, 0, 0, 0x05); 4]);
        let geometry = geometry(&frame);
        let shadow = GroundShadow {
            bounds: [-32.0, -16.0, -40.0, -24.0],
            tree: true,
            trunk_center: None,
        };
        let anchored = GroundShadow {
            trunk_center: Some([-20.0, -28.0]),
            ..shadow
        };
        assert!(
            anchored.darkness([-20.0, 0.0, -28.0], &geometry)
                > shadow.darkness([-20.0, 0.0, -28.0], &geometry) + 0.20,
            "contact shade must follow the displaced trunk"
        );
        assert_eq!(
            anchored.darkness([-32.0, 0.0, -32.0], &geometry),
            0.0,
            "shadow bounds retain the source underlay"
        );
        assert!(shadow.darkness([-24.0, 0.0, -32.0], &geometry) > 0.45);
        assert_eq!(shadow.darkness([-32.0, 0.0, -32.0], &geometry), 0.0);
        assert_eq!(shadow.darkness([-15.9, 0.0, -32.0], &geometry), 0.0);
        assert!(
            shadow.darkness([-30.0, 0.0, -32.0], &geometry)
                < shadow.darkness([-28.0, 0.0, -32.0], &geometry)
        );
        let finish = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: false,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &geometry,
            map_origin: [0, 0],
            shadows: vec![shadow],
            shadow_cells: None,
        };
        let unshaded = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: false,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &geometry,
            map_origin: [0, 0],
            shadows: vec![],
            shadow_cells: None,
        };
        assert!(
            finish.color(GroundMaterial::Lawn, [-24.0, 0.0, -32.0])[0]
                < unshaded.color(GroundMaterial::Lawn, [-24.0, 0.0, -32.0])[0]
        );
        let mut mesh = SurfaceMeshData::default();
        finish.append_surface(
            &mut mesh,
            GroundMaterial::Lawn,
            [
                [-32.0, 0.0, -40.0],
                [-32.0, 0.0, -32.0],
                [-24.0, 0.0, -32.0],
                [-24.0, 0.0, -40.0],
            ],
        );
        assert_eq!(
            &mesh.positions[..16]
                .iter()
                .map(|p| p[1])
                .collect::<Vec<_>>(),
            &vec![0.0; 16]
        );
    }

    #[test]
    fn route26_native_raised_path_receives_detail_without_lowering_its_cap() {
        let f = frame(1, 1, vec![source_with_tile(0x56, 1, 1, 0x06)]);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let height = shape_for_source(&cells[0].source).surface_height(g.tile_height);
        assert!(height > 0.);
        let (w, e, n, s) = g.bounds(0, 0);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![height],
            ..Default::default()
        };
        append_top(&mut mesh.textured, [w, e, n, s], height, g.uv(0, 0));
        let original = mesh.textured.positions.clone();
        polish_world_surfaces(&mut mesh, "Route26", &cells, &g, [10, 28]);
        assert!(mesh.textured.positions.is_empty());
        assert!(
            mesh.solid.positions.len() > 4,
            "raised cap needs fine ground detail"
        );
        assert!(original.iter().all(|p| mesh.solid.positions.contains(p)));
        assert_eq!(mesh.footing_heights, vec![height]);
        assert!(mesh.solid.positions.iter().all(|p| p[1] >= height));
        for offset in [-0.5, 0.5] {
            let mut displaced = TerrainMeshData::default();
            append_top(
                &mut displaced.textured,
                [w, e, n, s],
                height + offset,
                g.uv(0, 0),
            );
            let before = displaced.textured.positions.clone();
            polish_world_surfaces(&mut displaced, "Route26", &cells, &g, [10, 28]);
            assert_eq!(
                displaced
                    .textured
                    .positions
                    .iter()
                    .chain(&displaced.solid.positions)
                    .copied()
                    .collect::<Vec<_>>(),
                before,
                "a different raised datum must retain the original coarse geometry"
            );
            assert_eq!(
                displaced.textured.indices.len() + displaced.solid.indices.len(),
                6,
                "borrowed native paint must not authorize fine raised-cap tessellation"
            );
        }
    }

    #[test]
    fn terrace_finish_keeps_level_cap_boundaries_and_sloped_support() {
        let f = frame(2, 2, vec![source_with_tile(0x01, 0, 0, 0x05); 4]);
        let g = geometry(&f);
        let floor = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: true,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &g,
            map_origin: [10, 9],
            shadows: vec![],
            shadow_cells: None,
        };
        let (w, _, n, _) = g.bounds(0, 0);
        let cap = [
            [w, 3., n],
            [w, 3., n + g.tile_height * 0.5],
            [w + g.tile_width * 2., 3., n + g.tile_height * 0.5],
            [w + g.tile_width * 2., 3., n],
        ];
        let mut mesh = SurfaceMeshData::default();
        floor.append_surface(&mut mesh, GroundMaterial::Lawn, cap);
        assert!(cap.iter().all(|p| mesh.positions.contains(p)));
        assert!(mesh.positions.iter().all(|p| p[1] >= 3.
            && p[1] < 3. + g.tile_height * 0.08
            && p[0] >= w
            && p[0] <= w + g.tile_width * 2.
            && p[2] >= n
            && p[2] <= n + g.tile_height * 0.5));
        let slope = [
            cap[0],
            [cap[1][0], 0., cap[1][2]],
            [cap[2][0], 0., cap[2][2]],
            cap[3],
        ];
        let mut sloped = SurfaceMeshData::default();
        floor.append_surface(&mut sloped, GroundMaterial::Lawn, slope);
        assert_eq!(sloped.positions, slope);
    }

    #[test]
    fn rochester_seam_understory_changes_only_authenticated_lawn_pigment() {
        use crate::mesh::rochester_seam_floor::Side;
        let f=frame(2,2,vec![source_with_tile(0x01,0,0,0x05);4]);
        let g=geometry(&f);
        for snow in [false,true] {
            let mut farm=GroundFinish::new("MnR02C00R00",&f.tiles.iter().collect::<Vec<_>>(),&g,[119,30]);
            farm.select_source_style("MnR02C00R00",[119,30],false,true,Some(snow));
            let [w,e,n,s]=g.bounds(0,0).into();
            let positions=[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]];
            let mut clear=SurfaceMeshData::default();farm.append_surface(&mut clear,GroundMaterial::Lawn,positions);
            let path=farm.color(GroundMaterial::Path,positions[0]);
            let water=farm.color(GroundMaterial::Water,positions[0]);
            farm.seam_understory = Some(Side::Route.at([119, 30], |_| true));
            let mut joined=SurfaceMeshData::default();farm.append_surface(&mut joined,GroundMaterial::Lawn,positions);
            assert_eq!(clear.positions,joined.positions);assert_eq!(clear.indices,joined.indices);
            assert_ne!(clear.colors,joined.colors);
            assert_eq!(farm.color(GroundMaterial::Path,positions[0]),path);
            assert_eq!(farm.color(GroundMaterial::Water,positions[0]),water);
            farm.select_source_style("MnR02C00R00",[119,30],false,true,Some(snow));
            let mut unchanged=SurfaceMeshData::default();farm.append_surface(&mut unchanged,GroundMaterial::Lawn,positions);
            assert_eq!(clear.colors,unchanged.colors);
        }
    }

    #[test]
    fn route_floor_light_stays_map_anchored_and_preserves_other_surface_materials() {
        let f = frame(2, 2, vec![source_with_tile(0x01, 0, 0, 0x05); 4]);
        let g = geometry(&f);
        let shifted_g = GridGeometry {
            origin_x: g.origin_x - 8.0,
            ..g
        };
        let floor = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: true,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &g,
            map_origin: [10, 9],
            shadows: vec![GroundShadow {
                bounds: [-32., -16., -40., -24.],
                tree: true,
                trunk_center: None,
            }],
            shadow_cells: None,
        };
        let shifted = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: true,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &shifted_g,
            map_origin: [10, 9],
            shadows: vec![GroundShadow {
                bounds: [-40., -24., -40., -24.],
                tree: true,
                trunk_center: None,
            }],
            shadow_cells: None,
        };
        for z in 0..16 {
            for x in 0..16 {
                let p = [-31.5 + x as f32, 0., -39.5 + z as f32];
                for material in [GroundMaterial::Lawn, GroundMaterial::Path] {
                    let a = floor.color(material, p);
                    let b = shifted.color(material, [p[0] - 8., p[1], p[2]]);
                    assert!(a.iter().zip(b).all(|(a, b)| (*a - b).abs() < 0.00001));
                    assert!(a.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
                }
            }
        }
        let p = [-24., 0., -32.];
        let map_p = [p[0] - g.origin_x + 80., 0., p[2] - g.origin_z + 72.];
        for material in [
            GroundMaterial::Water,
            GroundMaterial::Shore,
            GroundMaterial::Stone,
        ] {
            assert_eq!(floor.color(material, p), ground_color(material, map_p, &g));
        }
    }

    #[test]
    fn cerulean_pool_palette_is_scoped_and_changes_no_other_material() {
        let mut native = source_with_tile(0x2e, 2, 0, 0x14);
        native.tileset_id = "port".into();
        let f = frame(1, 1, vec![native]);
        let g = geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let pool = GroundFinish::new("CeruleanGym", &cells, &g, [0, 0]);
        let harbor = GroundFinish::new("OlivinePort", &cells, &g, [0, 0]);
        let point = [0., CellShape::Water.surface_height(g.tile_height), 0.];
        let blue = pool.color(GroundMaterial::Water, point);
        assert!(blue[2] > blue[1] * 2.);
        let map_point = [point[0] - g.origin_x, point[1], point[2] - g.origin_z];
        assert_eq!(
            harbor.color(GroundMaterial::Water, point),
            ground_color(GroundMaterial::Water, map_point, &g)
        );
        for material in [
            GroundMaterial::Stone,
            GroundMaterial::Path,
            GroundMaterial::Bank,
        ] {
            assert_eq!(pool.color(material, point), harbor.color(material, point));
        }
    }
    #[test]
    fn northstar_turf_keeps_the_verified_ground_plane_and_winter_walkway() {
        let f = frame(1, 1, vec![source_with_tile(0x01, 0, 0, 0x05)]);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mut finish = GroundFinish::new("MnMinneapolis", &cells, &g, [10, 9]);
        let (w, e, n, s) = g.bounds(0, 0);
        let footprint = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
        finish.path_palette = Palette::for_ground("MnMinneapolis", Some(false));
        let mut lawn = SurfaceMeshData::default();
        finish.append_surface(&mut lawn, GroundMaterial::Lawn, footprint);
        let mut dry_path = SurfaceMeshData::default();
        finish.append_surface(&mut dry_path, GroundMaterial::Path, footprint);
        finish.path_palette = Palette::for_ground("MnMinneapolis", Some(true));
        let mut snow = SurfaceMeshData::default();
        finish.append_surface(&mut snow, GroundMaterial::Lawn, footprint);
        let mut snow_path = SurfaceMeshData::default();
        finish.append_surface(&mut snow_path, GroundMaterial::Path, footprint);
        assert!(footprint.iter().all(|p| lawn.positions.contains(p) && snow.positions.contains(p)));
        assert!(lawn.positions.iter().any(|p| p[1] > g.tile_height * 0.06));
        assert!(snow.positions.iter().all(|p| p[1] == 0.));
        assert_eq!(dry_path.positions, snow_path.positions);
        assert_eq!(dry_path.indices, snow_path.indices);
        assert_eq!(lawn.positions.iter().filter(|p| p[1] == 0.).count(), snow.positions.len());
    }

    #[test]
    fn surface_grain_and_color_remain_anchored_when_the_source_grid_scrolls() {
        let frame = frame(1, 1, vec![source_with_tile(0x01, 0, 0, 0x06)]);
        let geometry = geometry(&frame);
        let finish = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: false,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &geometry,
            map_origin: [10, 9],
            shadows: vec![],
            shadow_cells: None,
        };
        let shifted = GroundFinish {
            cerulean_pool: false,
            tower_courtyard: false,
            urban_courtyards: false,
            path_palette: None,
            seam_understory: None,
            city_paving: None,
            forest: false,
            sunlit_grove: false,
            blend: Default::default(),
            shore: Default::default(),
            geometry: &geometry,
            map_origin: [11, 9],
            shadows: vec![],
            shadow_cells: None,
        };
        let p = [-28.0, 0.0, -36.0];
        assert_eq!(
            finish.color(GroundMaterial::Path, p),
            shifted.color(GroundMaterial::Path, [p[0] - 8.0, p[1], p[2]])
        );
        for material in [GroundMaterial::Path, GroundMaterial::Lawn] {
            let mut count = 0;
            for column in 0..20 {
                let w = -32.0 + column as f32 * 8.0;
                let positions = [
                    [w, 0.0, -40.0],
                    [w, 0.0, -32.0],
                    [w + 8.0, 0.0, -32.0],
                    [w + 8.0, 0.0, -40.0],
                ];
                let mut mesh = SurfaceMeshData::default();
                finish.append_grain(&mut mesh, material, positions);
                count += mesh.quad_count();
                assert!(mesh.positions.iter().all(|p| p[0] > w
                    && p[0] < w + 8.0
                    && p[2] > -40.0
                    && p[2] < -32.0
                    && p[1] > 0.0
                    && p[1]
                        < if material == GroundMaterial::Lawn {
                            0.9
                        } else {
                            // Pebble relief stays below ankle height; the
                            // underlying source plane remains at zero.
                            0.9
                        }));
            }
            assert!(count > 0, "expected some irregular surface detail");
        }
    }

    #[test]
    fn forest_pond_rim_uses_native_mineral_without_moving_source_support() {
        let mut rim = source_with_tile(0x0a, 0, 0, 0x1b);
        rim.tileset_id = "forest".into();
        let mut water = source_with_tile(0x0a, 1, 0, 0x14);
        water.tileset_id = "forest".into();
        let mut f = frame(2, 1, vec![rim, water]);
        f.map_id = "IlexForest".into();
        let original = f.clone();
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0., crate::profile::WATER_HEIGHT],
            authored_cells: vec![None; 2],
            ..Default::default()
        };
        let (w, e, n, s) = g.bounds(0, 0);
        let corners = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
        append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(0, 0));
        polish_world_surfaces(&mut mesh, "IlexForest", &cells, &g, [0, 0]);
        assert!(
            mesh.textured.positions.is_empty(),
            "verified rim must not remain pixel art"
        );
        assert_eq!(mesh.footing_heights, vec![0., crate::profile::WATER_HEIGHT]);
        assert_eq!(mesh.authored_cells, vec![None; 2]);
        assert!(corners.iter().all(|p| mesh.solid.positions.contains(p)));
        // Measure the continuous ground, excluding the separately tagged litter.
        let footprint = mesh
            .solid
            .indices
            .chunks_exact(3)
            .filter(|ids| {
                ids.iter()
                    .all(|&i| (66000. ..67000.).contains(&mesh.solid.uvs[i as usize][0]))
            })
            .map(|ids| {
                assert!(ids.iter().all(|&i| mesh.solid.normals[i as usize][1] > 0.));
                let p = [ids[0], ids[1], ids[2]]
                    .map(|i| Vec3::from_array(mesh.solid.positions[i as usize]));
                f64::from((p[1] - p[0]).cross(p[2] - p[0]).y.abs()) * 0.5
            })
            .sum::<f64>();
        assert!(
            (footprint - f64::from(g.tile_width * g.tile_height)).abs() < 0.001,
            "the relieved bank must still cover the complete source footprint"
        );
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (0. ..0.9).contains(&p[1]))
        );
        assert_eq!(
            f, original,
            "source tiles and gameplay state remain authoritative"
        );
    }

    #[test]
    fn outdoor_floor_material_coordinates_are_stable_and_exclude_accents() {
        let f = frame(2, 2, vec![source_with_tile(0x01, 0, 0, 0x05); 4]);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let floor = GroundFinish::new("NewBarkTown", &cells, &g, [-7, 11]);
        let shifted_g = GridGeometry {
            origin_x: g.origin_x + 64.,
            origin_z: g.origin_z - 32.,
            ..g
        };
        let shifted = GroundFinish::new("NewBarkTown", &cells, &shifted_g, [-7, 11]);
        for material in [
            GroundMaterial::Lawn,
            GroundMaterial::Path,
            GroundMaterial::Pavers,
        ] {
            let (w, e, n, s) = g.bounds(0, 0);
            let p = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
            let mut a = SurfaceMeshData::default();
            let mut b = SurfaceMeshData::default();
            floor.append_surface(&mut a, material, p);
            shifted.append_surface(&mut b, material, p.map(|v| [v[0] + 64., v[1], v[2] - 32.]));
            assert_eq!(a.uvs, b.uvs, "material grain must not swim with the camera");
            assert_eq!(a.indices, b.indices);
            for (p, uv) in a.positions.iter().zip(&a.uvs) {
                if p[1] == 0. {
                    assert!((65000. ..69000.).contains(&uv[0]) && uv[1] < -55000.);
                } else {
                    assert_eq!(
                        *uv,
                        [0., 0.],
                        "flowers and stones retain their own pigments"
                    );
                }
            }
        }
    }

    #[test]
    fn forest_floor_is_continuous_world_anchored_and_leaves_walk_datum_intact() {
        let f = frame(2, 2, vec![source_with_tile(0x01, 0, 0, 0x05); 4]);
        let g = geometry(&f);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mut floor = GroundFinish::new("IlexForest", &cells, &g, [0, 0]);
        floor.forest = true;
        let soil = floor.color(GroundMaterial::Lawn, [-28.0, 0.0, -36.0]);
        assert_ne!(
            soil,
            ground_color(GroundMaterial::Lawn, [4.0, 0.0, 4.0], &g)
        );
        let near = floor.color(GroundMaterial::Lawn, [-28.0001, 0.0, -36.0]);
        assert!(soil.iter().zip(near).all(|(a, b)| (a - b).abs() < 0.001));
        // Litter accumulates at tree contacts; an empty clearing may be bare.
        // Keep the existing litter/footing assertions on an explicit canopy.
        floor.shadows.push(GroundShadow {
            bounds: [-32., -24., -40., -32.],
            tree: true,
            trunk_center: Some([-28., -36.]),
        });
        floor.shadow_cells = None;
        let mut mesh = SurfaceMeshData::default();
        floor.append_surface(
            &mut mesh,
            GroundMaterial::Lawn,
            [
                [-32.0, 0.0, -40.0],
                [-32.0, 0.0, -32.0],
                [-24.0, 0.0, -32.0],
                [-24.0, 0.0, -40.0],
            ],
        );
        assert!(mesh.positions.iter().all(|p| p[1] >= 0.0 && p[1] < 3.0));
        assert!(
            mesh.positions.iter().any(|p| p[1] > 0.0),
            "forest must include leaf litter"
        );
    }

    #[test]
    fn cached_grove_neighbors_match_source_plot_scans_at_edges_and_interiors() {
        let sources = (0..8)
            .flat_map(|row| {
                (0..6).map(move |column| {
                    let y = row % 4;
                    let x = column % 2;
                    source_with_tile(
                        0x05,
                        x,
                        y,
                        (if y == 0 {
                            0x1e
                        } else if y == 3 {
                            0x3e
                        } else {
                            0x2e
                        }) + x as u16,
                    )
                })
            })
            .collect();
        let frame = frame(6, 8, sources);
        let g = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        for map in ["NewBarkTown", "Route29", "Route30", "MnWinona"] {
            let plots = tree_placements(map, &cells, &g);
            assert!(plots.len() > 4);
            let mut mesh = TerrainMeshData::default();
            let mut allocation = None;
            let mut coverage = None;
            for &p in &plots {
                let contains = |x: i32, y: i32| {
                    plots.iter().any(|q| {
                        x >= q.column as i32
                            && x < (q.column + q.width) as i32
                            && y >= q.row as i32
                            && y < (q.row + q.height) as i32
                    })
                };
                let x = p.column as i32;
                let y = p.row as i32;
                let expected = [
                    contains(x - 1, y + p.height as i32 / 2),
                    contains(x + p.width as i32, y + p.height as i32 / 2),
                    contains(x + p.width as i32 / 2, y - 1),
                    contains(x + p.width as i32 / 2, y + p.height as i32),
                ];
                assert_eq!(grove_neighbors(&mut mesh, &cells, &g, map, p), expected);
                let plot = grove_understory_bounds(&mut mesh, map, &cells, &g, p)
                    .expect("complete source tree");
                let mut expected_mask = 0;
                for dz in -1..=p.height as i32 {
                    for dx in -1..=p.width as i32 {
                        if contains(x + dx, y + dz) {
                            expected_mask |= 1 << (dx + 1 + 6 * (dz + 1));
                        }
                    }
                }
                assert_eq!(plot.occupied, expected_mask);
                let cells_ptr = mesh.understory_coverage[map].as_ptr();
                assert_eq!(*coverage.get_or_insert(cells_ptr), cells_ptr);
                let pointer = mesh.tree_neighborhood.as_ref().unwrap().as_ptr();
                if let Some(previous) = allocation {
                    assert_eq!(pointer, previous);
                }
                allocation = Some(pointer);
            }
        }
    }

    #[test]
    fn modeled_grove_keeps_closed_water_contacts_without_changing_floor_or_claims() {
        for scale in [1., 4.] {
            let mut f = frame(4, 4, vec![source_with_tile(0x35, 0, 0, 0x14); 16]);
            f.tile_size *= scale;
            for (i, tile) in [(5, 0x1e), (6, 0x1f), (9, 0x3e), (10, 0x3f)] {
                f.tiles[i].source =
                    source_with_tile(0x61, ((i % 4) - 1) as u8, ((i / 4) - 1) as u8, tile);
            }
            let mut g = geometry(&f);
            g.tile_width *= scale;
            g.tile_height *= scale;
            let cells: Vec<_> = f.tiles.iter().collect();
            let mut mesh = TerrainMeshData {
                footing_heights: vec![CellShape::Water.surface_height(g.tile_height); 16],
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            for i in [5, 6, 9, 10] {
                mesh.footing_heights[i] = 0.;
                mesh.authored_cells[i] = Some("johto/tree");
            }
            let footing = mesh.footing_heights.clone();
            let claims = mesh.authored_cells.clone();
            append_grove_water_contacts(&mut mesh, &cells, &g, [0, 0]);
            assert_eq!(mesh.footing_heights, footing);
            assert_eq!(mesh.authored_cells, claims);
            assert!(!mesh.solid.indices.is_empty());
            let mut contacts = 0;
            for i in [5, 6, 9, 10] {
                for direction in Direction::ALL {
                    let (dx, dy) = direction.offset();
                    let x = i % 4;
                    let y = i / 4;
                    let neighbor = (y as isize + dy) as usize * 4 + (x as isize + dx) as usize;
                    if claims[neighbor].is_some() {
                        continue;
                    }
                    contacts += 1;
                    let (w, e, n, s) = g.bounds(x, y);
                    let origin = Vec3::new(
                        (w + e) * 0.5,
                        CellShape::Water.surface_height(g.tile_height) * 0.5,
                        (n + s) * 0.5,
                    );
                    let direction = Vec3::new(dx as f32, 0., dy as f32);
                    let hit = mesh.solid.indices.chunks_exact(3).any(|ids| {
                        let p = [ids[0], ids[1], ids[2]]
                            .map(|i| Vec3::from_array(mesh.solid.positions[i as usize]));
                        let e1 = p[1] - p[0];
                        let e2 = p[2] - p[0];
                        let h = direction.cross(e2);
                        let det = e1.dot(h);
                        if det.abs() < 1e-7 {
                            return false;
                        }
                        let delta = origin - p[0];
                        let u = delta.dot(h) / det;
                        let q = delta.cross(e1);
                        let v = direction.dot(q) / det;
                        let distance = e2.dot(q) / det;
                        (0.0..=1.0).contains(&u)
                            && v >= 0.
                            && u + v <= 1.
                            && distance > 0.
                            && distance < g.tile_width * 0.75
                    });
                    assert!(hit, "open modeled grove contact at {i}, scale {scale}");
                }
            }
            assert_eq!(contacts, 8);
            assert!(mesh.solid.positions.iter().all(|p| p[1]
                >= CellShape::Water.surface_height(g.tile_height) - g.tile_height * 0.20
                && p[1] <= g.tile_height * 0.32));
            assert!(
                mesh.solid
                    .normals
                    .iter()
                    .any(|n| n[1].abs() > 0.001 && n[1].abs() < 0.9),
                "the short submerged bank retains physical fracture relief"
            );
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|uv| uv[0] > 87000. && uv[0] < 90000. && uv[1] < -10000.),
                "the entire town waterfront shares the rock texture"
            );
            for invalid in 0..3 {
                let mut mesh = TerrainMeshData {
                    footing_heights: footing.clone(),
                    authored_cells: claims.clone(),
                    ..Default::default()
                };
                let mut changed = f.clone();
                match invalid {
                    0 => mesh.authored_cells.fill(Some("custom/tree")),
                    1 => {
                        for i in [5, 6, 9, 10] {
                            mesh.footing_heights[i] = g.tile_height;
                        }
                    }
                    _ => {
                        for i in [0, 1, 2, 3, 4, 7, 8, 11, 12, 13, 14, 15] {
                            changed.tiles[i].source.tileset_id = std::sync::Arc::from("unknown");
                        }
                    }
                }
                append_grove_water_contacts(
                    &mut mesh,
                    &changed.tiles.iter().collect::<Vec<_>>(),
                    &g,
                    [0, 0],
                );
                assert!(mesh.solid.positions.is_empty());
            }
        }
    }

    #[test]
    fn tree_variants_preserve_horizontal_plot_and_ground_anchor() {
        let sources = (0..4)
            .flat_map(|row| {
                (0..3).map(move |column| {
                    if column < 2 {
                        source_with_tile(
                            0x05,
                            column,
                            row,
                            (if row == 0 {
                                0x1e
                            } else if row == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + column as u16,
                        )
                    } else {
                        source_with_tile(0x01, 0, 0, 0x05)
                    }
                })
            })
            .collect();
        let mut frame = frame(3, 4, sources);
        frame.map_id = std::sync::Arc::from(MAP);
        let a = build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()).unwrap();
        frame.grid_origin.x += 1;
        let b = build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()).unwrap();
        assert_ne!(a.solid.positions, b.solid.positions);
        assert_eq!(
            b,
            build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()).unwrap()
        );
        // The shared pine's elevated limbs and needles may overlap adjacent
        // crowns. Its 13-by-13 fluted trunk stays in the blocked source plot;
        // the former broadleaf generator's vertex count included crown faces.
        assert!(
            a.solid.positions[..13 * 13]
                .iter()
                .chain(&b.solid.positions[..13 * 13])
                .all(|p| p[0] >= -12.001
                    && p[0] <= 4.001
                    && p[2] >= -0.001
                    && p[2] <= 16.001
                    && p[1] >= 0.)
        );
        // A full 2x4 source pine carries a separate ground-flora reveal
        // range across all four original source rows, while the upper tree
        // crown has its own first reveal range centered on the lower 2x2.
        // Verify each genuine semantic volume independently: never mistake
        // low plants on the upper two blocked rows for an oversized crown.
        for mesh in [&a.solid,&b.solid] {
            assert_eq!(mesh.cutaway_ranges.len(),2);
            let ground=&mesh.cutaway_ranges[1];
            assert!(!ground.is_empty());
            assert!(mesh.positions[ground.clone()].iter().all(|p|p[0]>=-12.001 && p[0]<=4.001
                && p[2]>=-16.001 && p[2]<=16.001 && p[1]>=0.),"understory must remain on all four native source rows");
        }
        let crowns = || {
            [&a.solid,&b.solid].into_iter().flat_map(|mesh| {
                mesh.positions[mesh.cutaway_ranges[0].clone()].iter()
            })
        };
        assert!(
            crowns().filter(|p| p[1] > 0.6).all(|p| p[0] >= -24.
                && p[0] <= 16.
                && p[2] >= -12.
                && p[2] <= 28.
                && p[1] <= 64.),
            "crown exceeds the readable plot margin: {:?}",
            crowns()
                .filter(|p| p[1] > 0.6
                    && (p[0] < -24. || p[0] > 16. || p[2] < -12. || p[2] > 28. || p[1] > 64.))
                .take(3)
                .collect::<Vec<_>>()
        );
        assert_eq!(a.footing_heights, b.footing_heights);

        let mut shared = None;
        for map in [
            "NewBarkTown",
            "Route29",
            "CherrygroveCity",
            "Route30",
            "Route31",
            "VioletCity",
            "Route26",
            "Route43",
            "LakeOfRage",
            "Route32",
            "Route35",
            "Route42",
            "Route44",
            "Route45",
            "Route46",
            "BlackthornCity",
            "EcruteakCity",
            "MahoganyTown",
        ] {
            let g = geometry(&frame);
            let cells: Vec<_> = frame.tiles.iter().collect();
            let shapes: Vec<_> = cells.iter().map(|c| shape_for_source(&c.source)).collect();
            let plots = tree_placements(map, &cells, &g);
            assert_eq!(plots.len(), 1, "{map}");
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; cells.len()],
                ..Default::default()
            };
            let mut claimed = vec![false; cells.len()];
            assert!(
                append_tree(
                    &mut mesh,
                    &cells,
                    &shapes,
                    &g,
                    map,
                    plots[0],
                    &mut claimed,
                    frame.grid_origin.to_array()
                ),
                "{map}"
            );
            assert_eq!(claimed.iter().filter(|&&c| c).count(), 8);
            assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
            if let Some(reference) = &shared {
                assert_eq!(
                    &mesh.solid, reference,
                    "{map} must use the shared grove asset"
                );
            } else {
                shared = Some(mesh.solid);
            }
        }
    }

    #[test]
    fn minnesota_icefields_finish_only_the_sliding_surface() {
        let mut source = source_with_tile(0x3e, 2, 1, 0xe5);
        source.tileset_id = "mn_winter_gunflint".into();
        assert_eq!(
            outdoor_material("MnR12C00R00", &source),
            Some(GroundMaterial::Ice)
        );
        assert_eq!(outdoor_material("MnR17C00R00", &source), None);
        source.tile_index = 0xe4;
        assert_eq!(outdoor_material("MnR12C00R00", &source), None);
    }

    #[test]
    fn modern_quiet_path_finishes_the_complete_native_floor_and_retains_unknown_blank_art() {
        let sources = (0..16)
            .map(|i| {
                let mut s = source_with_tile(
                    7,
                    (i % 4) as u8,
                    (i / 4) as u8,
                    if matches!(i, 4 | 10) { 6 } else { 0 },
                );
                s.tileset_id = "johto_modern".into();
                s
            })
            .collect();
        let frame = frame(4, 4, sources);
        let g = geometry(&frame);
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        for map in ["Route34", "Route35", "GoldenrodCity", "AzaleaTown"] {
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 16],
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            for i in 0..16 {
                let (w, e, n, s) = g.bounds(i % 4, i / 4);
                append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(i % 4, i / 4));
            }
            let before = mesh.clone();
            polish_world_surfaces(&mut mesh, map, &cells, &g, [0, 0]);
            assert!(
                mesh.textured.indices.is_empty(),
                "{map}: no mint blank cells may remain between the speckles"
            );
            assert_eq!(mesh.footing_heights, before.footing_heights);
            assert_eq!(mesh.authored_cells, before.authored_cells);
            for p in before.textured.positions {
                assert!(
                    mesh.solid.positions.contains(&p),
                    "retain each native floor corner"
                );
            }
        }
        // Independent source recipes check every permitted blank phase; this
        // must never become a blanket interpretation of atlas slot00.
        for (block, art) in [
            (7, [0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0]),
            (
                0x0b,
                [64, 64, 0, 0, 64, 64, 0, 0, 64, 64, 6, 0, 64, 64, 0, 0],
            ),
            (
                0x0c,
                [0, 0, 0, 0, 6, 0, 0, 0, 90, 90, 64, 64, 89, 89, 64, 64],
            ),
            (
                0x0d,
                [0, 0, 0, 0, 6, 0, 0, 0, 64, 64, 90, 90, 64, 64, 89, 89],
            ),
            (
                0x0e,
                [0, 0, 64, 64, 6, 0, 64, 64, 0, 0, 64, 64, 0, 0, 64, 64],
            ),
            (0x3e, [0, 0, 90, 90, 6, 0, 89, 89, 0, 0, 6, 0, 0, 0, 0, 0]),
        ] {
            for i in 0..16 {
                let mut s = source_with_tile(block, (i % 4) as u8, (i / 4) as u8, 0);
                s.tileset_id = "johto_modern".into();
                assert_eq!(
                    modern_quiet_path(&s),
                    art[i] == 0,
                    "block{block:x} phase{i}"
                );
            }
        }
        let mut unknown = cells[0].source.clone();
        unknown.metatile_id = 0;
        assert_eq!(ground_material(&unknown), None);
        assert_eq!(
            outdoor_material("MnMoorhead", &unknown),
            Some(GroundMaterial::Lawn)
        );
        assert_eq!(outdoor_material("GoldenrodCity", &unknown), None);
        unknown.metatile_id = 7;
        unknown.subtile_column = 4;
        assert!(!modern_quiet_path(&unknown));
        unknown.subtile_column = 0;
        for family in ["johto", "forest", "kanto", "port"] {
            unknown.tileset_id = family.into();
            assert!(!modern_quiet_path(&unknown));
        }
    }

    #[test]
    fn ground_materials_require_the_actual_source_and_preserve_unknown_art() {
        for (tile, expected) in [(0x05, GroundMaterial::Lawn), (0x06, GroundMaterial::Path)] {
            assert_eq!(
                ground_material(&source_with_tile(0x01, 0, 0, tile)),
                Some(expected)
            );
        }
        assert_eq!(
            ground_material(&source_with_tile(0x54, 1, 1, 0x14)),
            Some(GroundMaterial::Water)
        );
        for tile in [0x5c, 0x4c, 0x3d] {
            assert_eq!(
                ground_material(&source_with_tile(0x54, 0, 0, tile)),
                Some(GroundMaterial::Shore)
            );
        }
        assert_eq!(ground_material(&source_with_tile(0x01, 0, 0, 0x07)), None);
        assert_eq!(
            ground_material(&source_with_tile(0x05, 0, 0, 0x05)),
            None,
            "a source tree is not ground, even when a synthetic fixture uses lawn pixels"
        );
        let mut non_johto = source_with_tile(0x01, 0, 0, 0x05);
        non_johto.tileset_id = std::sync::Arc::from("forest");
        assert_eq!(
            ground_material(&non_johto),
            Some(GroundMaterial::Lawn),
            "the source-verified forest underlay shares the meadow finish"
        );
        non_johto.tileset_id = std::sync::Arc::from("unknown_mod");
        assert_eq!(ground_material(&non_johto), None);
    }

    #[test]
    fn northstar_private_archive_ground_finishes_exact_cells_without_touching_props() {
        // Exact St Paul native archive source: brick 55/$5b, lawn 0a/$2c,
        // path 01/$23, canopy 0f/$40; priority art must stay textured.
        let mut f = frame(5, 1, vec![
            material_source("kanto_glacier_rail",0x55,0,0,0x5b),
            material_source("kanto_glacier_rail",0x0a,1,0,0x2c),
            material_source("kanto_glacier_rail",0x01,2,0,0x23),
            material_source("kanto_glacier_rail",0x0f,0,0,0x40),
            material_source("kanto_glacier_rail",0x0a,0,0,0x2c),
        ]);
        f.tiles[4].priority = true;
        let cells = f.tiles.iter().collect::<Vec<_>>();
        for (i, expected) in [Some(GroundMaterial::Pavers),Some(GroundMaterial::Lawn),
            Some(GroundMaterial::Path),None,Some(GroundMaterial::Lawn)].into_iter().enumerate() {
            assert_eq!(ground_material(&cells[i].source),expected);
        }
        let g=geometry(&f);
        let mut mesh=TerrainMeshData{footing_heights:vec![0.;5],authored_cells:vec![None;5],..Default::default()};
        for i in 0..5 {
            let (w,e,n,s)=g.bounds(i,0);
            append_top(&mut mesh.textured,[w,e,n,s],0.0,g.uv(i,0));
        }
        let before=mesh.clone();
        polish_world_surfaces(&mut mesh,"MnStPaul",&cells,&g,[0,0]);
        assert_eq!(mesh.textured.quad_count(),2,"canopy and priority drawing retained");
        assert_eq!(mesh.footing_heights,before.footing_heights);
        assert_eq!(mesh.authored_cells,before.authored_cells);
        assert!(mesh.solid.uvs.iter().any(|uv|uv[0]>=66000. && uv[1] < -89990.));
        assert!(mesh.solid.uvs.iter().any(|uv|uv[0]>=66000. && (-80001. ..-79990.).contains(&uv[1])));
    }

    #[test]
    fn kanto_quiet_path_finishes_blank_and_speckled_samples_together() {
        let f = frame(
            4,
            4,
            (0..16)
                .map(|i| {
                    material_source(
                        "kanto",
                        0x01,
                        i % 4,
                        i / 4,
                        if i == 4 || i == 14 { 0x39 } else { 0x23 },
                    )
                })
                .collect(),
        );
        let g = geometry(&f);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        for (i, tile) in cells.iter().enumerate() {
            assert_eq!(ground_material(&tile.source), Some(GroundMaterial::Path));
            let (w, e, n, s) = g.bounds(i % 4, i / 4);
            append_top(&mut mesh.textured, [w, e, n, s], 0., g.uv(i % 4, i / 4));
        }
        let feet = mesh.footing_heights.clone();
        let claims = mesh.authored_cells.clone();
        let corners = mesh.textured.positions.clone();
        polish_world_surfaces(&mut mesh, "Route22", &cells, &g, [0, 0]);
        assert!(
            mesh.textured.positions.is_empty(),
            "blank path cells must not retain raster paint"
        );
        assert!(corners.iter().all(|p| mesh.solid.positions.contains(p)));
        assert_eq!(mesh.footing_heights, feet);
        assert_eq!(mesh.authored_cells, claims);
        assert_eq!(
            ground_material(&material_source("unknown_mod", 0x01, 0, 0, 0x23)),
            None
        );
        assert_eq!(
            ground_material(&material_source("kanto", 0x01, 0, 0, 0x24)),
            None
        );
    }

    #[test]
    fn finishing_preserves_ground_geometry_footing_and_every_other_map() {
        let mut frame = frame(
            4,
            1,
            vec![
                source_with_tile(0x01, 0, 0, 0x05),
                source_with_tile(0x01, 1, 0, 0x06),
                source_with_tile(0x54, 0, 0, 0x5c),
                source_with_tile(0x54, 1, 0, 0x14),
            ],
        );
        frame.map_id = std::sync::Arc::from(MAP);
        let geometry = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0, 0.0, 0.0, -2.0],
            ..Default::default()
        };
        for (i, cell) in cells.iter().enumerate() {
            let (w, e, n, s) = geometry.bounds(i, 0);
            append_top(
                &mut mesh.textured,
                [w, e, n, s],
                shape_for_source(&cell.source).surface_height(geometry.tile_height),
                geometry.uv(i, 0),
            );
        }
        let before = mesh.clone();
        polish_surfaces(&mut mesh, "AzaleaTown", &cells, &geometry, [0, 0]);
        assert_eq!(mesh, before, "unverified maps keep their original finish");
        polish_surfaces(&mut mesh, MAP, &cells, &geometry, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert_eq!(mesh.footing_heights, before.footing_heights);
        for p in before.textured.positions {
            assert!(
                mesh.solid.positions.contains(&p),
                "original ground vertex {p:?} was changed"
            );
        }
        assert!(
            mesh.solid
                .colors
                .iter()
                .all(|color| color[3] == 1.0 && color.iter().all(|v| (0.0..=1.0).contains(v)))
        );
    }

    #[test]
    fn authored_ground_below_objects_changes_but_object_faces_do_not() {
        let frame = frame(
            2,
            1,
            vec![
                source_with_tile(0x05, 0, 0, 0x20),
                source_with_tile(0x01, 0, 0, 0x05),
            ],
        );
        let geometry = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let (w, e, n, s) = geometry.bounds(0, 0);
        let mut mesh = TerrainMeshData::default();
        append_top(&mut mesh.textured, [w, e, n, s], 0.0, geometry.uv(1, 0));
        append_top(&mut mesh.textured, [w, e, n, s], 4.0, geometry.uv(1, 0));
        append_top(&mut mesh.textured, [w, e, n, s], 0.0, geometry.uv(0, 0));
        polish_surfaces(&mut mesh, MAP, &cells, &geometry, [0, 0]);
        assert!(
            mesh.solid.quad_count() >= 4 && mesh.solid.positions.iter().all(|p| p[1] < 0.6),
            "sampled ground keeps its datum, with only low decorative grass"
        );
        assert_eq!(
            mesh.textured.quad_count(),
            2,
            "raised and unknown artwork survives"
        );
    }

    #[test]
    fn shore_caps_and_the_existing_water_drop_share_the_stone_material() {
        let frame = frame(
            2,
            1,
            vec![
                source_with_tile(0x54, 0, 1, 0x3d),
                source_with_tile(0x54, 1, 1, 0x14),
            ],
        );
        let geometry = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let mut mesh = TerrainMeshData::default();
        let (w, e, n, s) = geometry.bounds(0, 0);
        append_top(&mut mesh.textured, [w, e, n, s], 0.0, geometry.uv(0, 0));
        append_textured_shoreline(
            &mut mesh.textured,
            &geometry,
            0,
            0,
            Direction::East,
            [w, e, n, s],
            crate::profile::WATER_HEIGHT,
            0.0,
        );
        let original = mesh.textured.positions.clone();
        polish_surfaces(&mut mesh, MAP, &cells, &geometry, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert!(mesh.solid.positions.len() > original.len());
        for p in original {
            assert!(
                mesh.solid.positions.contains(&p),
                "native shoreline endpoints stay closed"
            );
        }
        assert!(mesh.solid.positions.iter().all(|p| p[1]
            >= crate::profile::WATER_HEIGHT - geometry.tile_height * 0.20
            && p[1] <= geometry.tile_height * 0.23));
        assert!(
            mesh.solid.positions.iter().any(|p| p[1] > 0.05),
            "shore shelves need visible physical relief above the native datum"
        );
        assert!(
            mesh.solid
                .uvs
                .iter()
                .all(|uv| *uv == [0.; 2] || (uv[0] > 87000. && uv[0] < 90000. && uv[1] < -10000.)),
            "shore caps and water faces use solid rock, never source sprites"
        );
    }

    #[test]
    fn ecruteak_house_courtyards_are_earth_without_changing_other_town_yards_or_water() {
        let mut sources = vec![source_with_tile(0x01, 0, 0, 0x05); 16 * 16];
        for y in 4..12 {
            for x in 4..12 {
                let block = [[0x2c, 0x2d], [0x26, 0x2f]][(y - 4) / 4][(x - 4) / 4];
                sources[y * 16 + x] =
                    source_with_tile(block, ((x - 4) % 4) as u8, ((y - 4) % 4) as u8, 0x99);
            }
        }
        sources[8 * 16 + 14] = source_with_tile(0x35, 0, 0, 0x14);
        let frame = frame(16, 16, sources);
        let g = geometry(&frame);
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let finish = GroundFinish::new("EcruteakCity", &cells, &g, [0, 0]);
        let other = GroundFinish::new("VioletCity", &cells, &g, [0, 0]);
        let (w, e, n, s) = g.bounds(3, 8);
        let near = [(w + e) * 0.5, 0., (n + s) * 0.5];
        assert_eq!(
            finish.floor_material(GroundMaterial::Lawn, near),
            GroundMaterial::Path
        );
        assert_eq!(
            other.floor_material(GroundMaterial::Lawn, near),
            GroundMaterial::Lawn
        );
        let (w0, e0, n0, s0) = g.bounds(0, 0);
        assert_eq!(
            finish.floor_material(GroundMaterial::Lawn, [(w0 + e0) * 0.5, 0., (n0 + s0) * 0.5]),
            GroundMaterial::Lawn
        );
        let (ww, ee, nn, ss) = g.bounds(14, 8);
        assert_eq!(
            finish
                .blend
                .material_at([(ww + ee) * 0.5, 0., (nn + ss) * 0.5], &g),
            Some(GroundMaterial::Water)
        );
        let mut mesh = SurfaceMeshData::default();
        finish.append_surface(
            &mut mesh,
            GroundMaterial::Lawn,
            [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
        );
        assert!(
            mesh.uvs
                .iter()
                .any(|uv| uv[0] > 65000. && uv[0] < 69000. && uv[1] > -61000. && uv[1] < -59000.)
        );
        assert!(
            mesh.uvs
                .iter()
                .all(|uv| !(uv[0] > 65000. && uv[0] < 69000. && uv[1] < -85000.)),
            "a courtyard must not retain lawn texture or lawn clumps"
        );
    }

    #[test]
    fn natural_bank_ground_uses_adjacent_earth_grain_without_repainting_other_assets() {
        let frame = frame(
            3,
            1,
            vec![
                source_with_tile(0x01, 0, 0, 0x06),
                source_with_tile(0x54, 0, 1, 0x3d),
                source_with_tile(0x54, 1, 1, 0x14),
            ],
        );
        let g = geometry(&frame);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let mut mesh = TerrainMeshData::default();
        let (w, e, n, s) = g.bounds(1, 0);
        let bank_uv = super::ledge_finish::BANK_GROUND_UV;
        append_top(
            &mut mesh.solid,
            [w, e, n, s],
            0.,
            (bank_uv[0], bank_uv[0], bank_uv[1], bank_uv[1]),
        );
        let first = mesh.solid.positions.len();
        // Existing flower meshes reserve x86000, including vertices at their base.
        append_top(&mut mesh.solid, [w, e, n, s], 1., (86000., 86000., 0., 0.));
        let other_uvs = mesh.solid.uvs[first..].to_vec();
        let rocks = mesh.solid.colors[first..].to_vec();
        let positions = mesh.solid.positions.clone();
        let normals = mesh.solid.normals.clone();
        let indices = mesh.solid.indices.clone();
        let footing = mesh.footing_heights.clone();
        let mut forest = TerrainMeshData {
            solid: mesh.solid.clone(),
            ..Default::default()
        };
        let finish = GroundFinish::new("EcruteakCity", &cells, &g, [0, 0]);
        polish_world_surfaces(&mut mesh, "EcruteakCity", &cells, &g, [0, 0]);
        assert_eq!(mesh.solid.positions, positions);
        assert_eq!(mesh.solid.normals, normals);
        assert_eq!(mesh.solid.indices, indices);
        assert_eq!(mesh.footing_heights, footing);
        assert_eq!(mesh.solid.colors[first..], rocks);
        assert_eq!(mesh.solid.uvs[first..], other_uvs);
        for i in 0..first {
            assert_eq!(
                mesh.solid.colors[i],
                finish.color(GroundMaterial::Path, positions[i])
            );
            assert_eq!(
                mesh.solid.uvs[i],
                [
                    66000. + (positions[i][0] - g.origin_x) / g.tile_width,
                    -110000. + (positions[i][2] - g.origin_z) / g.tile_height
                ]
            );
        }
        polish_world_surfaces(&mut forest, "IlexForest", &cells, &g, [0, 0]);
        for i in 0..first {
            assert_eq!(
                forest.solid.uvs[i],
                [
                    66000. + (positions[i][0] - g.origin_x) / g.tile_width,
                    -60000. + (positions[i][2] - g.origin_z) / g.tile_height
                ]
            );
        }
    }

    #[test]
    fn terrain_color_is_deterministic_continuous_and_water_ripples_stay_inside() {
        let frame = frame(1, 1, vec![source_with_tile(0x54, 1, 1, 0x14)]);
        let geometry = geometry(&frame);
        let p = [17.0, 0.0, -19.0];
        assert_eq!(
            ground_color(GroundMaterial::Lawn, p, &geometry),
            ground_color(GroundMaterial::Lawn, p, &geometry)
        );
        let a = ground_color(GroundMaterial::Lawn, [15.9999, 0.0, 8.0], &geometry);
        let b = ground_color(GroundMaterial::Lawn, [16.0001, 0.0, 8.0], &geometry);
        assert!((a[0] - b[0]).abs() < 0.00001);
        let mut emitted = 0;
        for x in 0..20 {
            let w = x as f32 * 8.0;
            let positions = [
                [w, crate::profile::WATER_HEIGHT, 0.0],
                [w, crate::profile::WATER_HEIGHT, 8.0],
                [w + 8.0, crate::profile::WATER_HEIGHT, 8.0],
                [w + 8.0, crate::profile::WATER_HEIGHT, 0.0],
            ];
            let mut mesh = SurfaceMeshData::default();
            append_water_ripple(&mut mesh, &positions, &geometry, [0, 0]);
            assert!(mesh.positions.iter().all(|p| p[0] > w
                && p[0] < w + 8.0
                && p[2] > 0.0
                && p[2] < 8.0
                && p[1] > crate::profile::WATER_HEIGHT
                && p[1] < crate::profile::WATER_HEIGHT + 0.01));
            emitted += mesh.quad_count();
        }
        assert!(emitted > 0 && emitted < 10, "ripples should remain sparse");
    }

    #[test]
    fn exact_source_signatures_select_the_four_new_bark_buildings() {
        for (blocks, door, kind) in [
            (
                &[&[0x18, 0x1f, 0x19][..], &[0x1c, 0x77, 0x1e][..]][..],
                5,
                ModelKind::Lab,
            ),
            (
                &[&[0x18, 0x19][..], &[0x16, 0x1e][..]][..],
                3,
                ModelKind::PlayerHouse,
            ),
            (&[&[0x14, 0x15][..]][..], 3, ModelKind::House),
        ] {
            let frame = drawing(blocks, door);
            let cells: Vec<_> = frame.tiles.iter().collect();
            let geometry = geometry(&frame);
            let placements = outdoor_building_placements(&cells, &geometry);
            assert_eq!(placements.len(), 1);
            assert_eq!(
                building_model(MAP, &cells, &geometry, placements[0]),
                Some(BuildingModel {
                    kind,
                    door_column: door
                })
            );
            assert_eq!(
                building_model("Route29", &cells, &geometry, placements[0]),
                None
            );
        }
    }

    #[test]
    fn partial_or_reused_source_art_is_not_enough_to_replace_a_building() {
        let mut frame = drawing(&[&[0x18, 0x19], &[0x16, 0x1e]], 3);
        let geometry = geometry(&frame);
        let placement = BuildingPlacement {
            column: 0,
            row: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            ground_tile_index: 0x06,
        };
        frame.tiles[7 * 8 + 2].source.tile_index = 0;
        let cells: Vec<_> = frame.tiles.iter().collect();
        assert_eq!(building_model(MAP, &cells, &geometry, placement), None);
        frame.tiles[7 * 8 + 2].source.tile_index = 0x39;
        frame.tiles[1].source.subtile_column = 0;
        let cells: Vec<_> = frame.tiles.iter().collect();
        assert_eq!(building_model(MAP, &cells, &geometry, placement), None);
    }

    #[test]
    fn runtime_path_uses_authored_geometry_with_live_source_roof_paint() {
        let source_frame = drawing(&[&[0x14, 0x15]], 3);
        let mut sources: Vec<_> = source_frame
            .tiles
            .into_iter()
            .map(|tile| tile.source)
            .collect();
        sources.extend((0..8).map(|_| source_with_tile(0x01, 0, 0, 0x06)));
        let mut frame = frame(8, 5, sources);
        frame.map_id = std::sync::Arc::from(MAP);
        // Replacement geometry keeps the live roof paint. Missing paint must
        // preserve the original drawing rather than invent a building color.
        let missing =
            build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()).unwrap();
        assert_eq!(missing.textured.quad_count(), 32);
        let mut images = TerrainImageSamples::default();
        let roof: Vec<_> = (0..64)
            .flat_map(|i| match i % 4 {
                0 => [20, 35, 55, 255],
                1 => [30, 130, 230, 255],
                2 => [100, 230, 240, 255],
                _ => [245, 245, 245, 255],
            })
            .collect();
        for tile in &frame.tiles {
            images
                .pixels
                .insert(tile.texture.id(), TileImageSample::Rgba(roof.clone()));
        }
        let mesh = build_terrain_mesh_with_samples(&frame, &images).unwrap();
        assert_eq!(mesh.textured.quad_count(), 0);
        assert!(
            mesh.solid.indices.len()
                >= model(ModelKind::House).surface_mesh().indices.len() + 40 * 24
        );
        assert!(
            mesh.solid.positions[..model(ModelKind::House).surface_mesh().positions.len()]
                .iter()
                .all(|p| p[0] >= -32.001 && p[0] <= 32.001 && p[2] >= -20.001 && p[2] <= 12.001)
        );
        assert!(mesh.footing_heights.iter().all(|height| *height == 0.0));
        frame.map_id = std::sync::Arc::from("Route29");
        assert!(matches!(
            build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()),
            Err(TerrainMeshError::MissingMaskImage { .. })
        ));
    }

    #[test]
    fn modeled_trees_take_ownership_before_the_old_live_card_profile() {
        let sources = (0..4)
            .flat_map(|row| {
                (0..3).map(move |column| {
                    if column < 2 {
                        source_with_tile(
                            0x05,
                            column,
                            row,
                            (if row == 0 {
                                0x1e
                            } else if row == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + column as u16,
                        )
                    } else {
                        source_with_tile(0x01, 0, 0, 0x05)
                    }
                })
            })
            .collect();
        let mut frame = frame(3, 4, sources);
        frame.map_id = std::sync::Arc::from(MAP);
        let profiles: crate::live_profiles::Document = serde_json::from_str(
            r#"{
            "objects":[{"name":"test source tree", "tileset":"johto", "metatile":5,
                "origin":[0,0], "tiles":[[30,31],[46,47],[46,47],[62,63]],
                "ground":5,"top_pixels":0,"depth_pixels":0,"mask":"ground"}]
        }"#,
        )
        .unwrap();
        let mesh = build_instanced_terrain_mesh_with_profiles(
            &frame,
            &TerrainImageSamples::default(),
            &profiles,
        )
        .unwrap();
        assert!(mesh.solid.indices.len() >= 1000 + 12 * 24);
        assert_eq!(mesh.textured.quad_count(), 0);
        assert!(mesh.tree_instances.is_empty());
        assert!(mesh.footing_heights.iter().all(|height| *height == 0.0));
    }

    #[test]
    fn modeled_flowers_are_map_scoped_and_stay_inside_the_source_cell() {
        let frame = frame(1, 1, vec![source_with_tile(0x04, 1, 1, 0x03)]);
        let geometry = geometry(&frame);
        let mut mesh = SurfaceMeshData::default();
        assert!(!append_flower(
            &mut mesh,
            "AzaleaTown",
            &frame.tiles[0],
            &geometry,
            0.0
        ));
        assert!(mesh.positions.is_empty());
        assert!(append_flower(
            &mut mesh,
            MAP,
            &frame.tiles[0],
            &geometry,
            0.0
        ));
        assert!(mesh.positions.iter().all(|p| p[0] > -32.0
            && p[0] < -24.0
            && p[2] > -40.0
            && p[2] < -32.0
            && p[1] >= 0.0));
    }

    #[test]
    fn flower_animation_refresh_retains_the_authored_model() {
        let mut frame = frame(
            2,
            1,
            vec![
                source_with_tile(0x04, 1, 1, 0x03),
                source_with_tile(0x01, 1, 0, 0x05),
            ],
        );
        frame.map_id = std::sync::Arc::from(MAP);
        let terrain =
            build_terrain_mesh_with_samples(&frame, &TerrainImageSamples::default()).unwrap();
        let (textured, solid) =
            build_animated_flowers(&frame, &Assets::<Image>::default(), &[]).unwrap();
        assert_eq!(textured.count_vertices(), 0);
        assert_eq!(
            solid.count_vertices(),
            terrain.animated_solid.positions.len()
        );
        assert_eq!(
            solid.indices().unwrap().len(),
            terrain.animated_solid.indices.len()
        );
        assert!(!terrain.animated_solid.positions.is_empty());
        assert!(terrain.animated_textured.positions.is_empty());
    }

    #[test]
    fn model_placement_leaves_authoritative_footing_unchanged() {
        let frame = drawing(&[&[0x14, 0x15]], 3);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let geometry = geometry(&frame);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0; cells.len()],
            ..Default::default()
        };
        let before = mesh.footing_heights.clone();
        let shapes = vec![CellShape::Flat; cells.len()];
        let mut claimed = vec![false; cells.len()];
        let placement = outdoor_building_placements(&cells, &geometry)[0];
        assert!(append_building(
            &mut mesh,
            &cells,
            &shapes,
            &geometry,
            MAP,
            placement,
            &mut claimed
        ));
        assert_eq!(mesh.footing_heights, before);
        assert!(claimed.iter().all(|claimed| *claimed));
        assert!(!mesh.solid.indices.is_empty());
        assert_eq!(mesh.textured.quad_count(), cells.len());
    }
    #[test]
    fn expanded_ground_finishes_are_source_exact_and_never_object_coverage() {
        let mut source = source_with_tile(0x06, 0, 0, 0x2f);
        source.tileset_id = "johto_modern".into();
        assert_eq!(ground_material(&source), Some(GroundMaterial::Pavers));
        source.tileset_id = "johto".into();
        assert_eq!(
            ground_material(&source),
            None,
            "same number in another atlas is not pavement"
        );
        source.tileset_id = "cave".into();
        source.tile_index = 0x16;
        assert_eq!(ground_material(&source), Some(GroundMaterial::Stone));
        source.tileset_id = "unknown_mod".into();
        assert_eq!(ground_material(&source), None);
    }

    #[test]
    fn paving_finish_preserves_support_and_source_bounds() {
        let mut source = source_with_tile(0x06, 0, 0, 0x2f);
        source.tileset_id = "johto_modern".into();
        let frame = frame(1, 1, vec![source]);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.0,
            tile_height: 8.0,
            origin_x: 0.0,
            origin_z: 0.0,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0],
            authored_cells: vec![None],
            ..Default::default()
        };
        append_top(&mut mesh.textured, [0.0, 8.0, 0.0, 8.0], 0.0, g.uv(0, 0));
        polish_world_surfaces(&mut mesh, "GoldenrodCity", &cells, &g, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] == 0.0 && (0.0..=8.0).contains(&p[0]) && (0.0..=8.0).contains(&p[2]))
        );
        assert_eq!(mesh.footing_heights, vec![0.0]);
        assert_eq!(mesh.authored_cells, vec![None]);
    }

    #[test]
    fn native_rock_shoulders_share_source_pigment_across_routes_without_changing_support() {
        let f = frame(1, 1, vec![material_source("johto", 0x0a, 1, 1, 0x3c)]);
        let cells: Vec<_> = f.tiles.iter().collect();
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let h = shape_for_source(&cells[0].source).surface_height(8.);
        let mut gray = TerrainMeshData {
            footing_heights: vec![h],
            authored_cells: vec![None],
            ..Default::default()
        };
        append_top(&mut gray.textured, g.bounds(0, 0).into(), h, g.uv(0, 0));
        let mut ochre = gray.clone();
        polish_world_surfaces(&mut gray, "Route29", &cells, &g, [0, 0]);
        polish_world_surfaces(&mut ochre, "Route26", &cells, &g, [0, 0]);
        assert_eq!(gray.footing_heights, ochre.footing_heights);
        assert_eq!(gray.solid.positions, ochre.solid.positions);
        assert_eq!(gray.solid.normals, ochre.solid.normals);
        assert!(!ochre.solid.uvs.is_empty());
        assert!(
            ochre
                .solid
                .uvs
                .iter()
                .all(|uv| uv[0] < -9000. && uv[1] < -30000.)
        );
        // The byte-identical native drawing owns the material family.
        // A map name alone must not recolor the same shoulder gray.
        assert_eq!(gray.solid.uvs, ochre.solid.uvs);
        assert_eq!(gray.solid.colors, ochre.solid.colors);
    }

    #[test]
    fn park_water_glints_keep_source_phase_and_original_floor() {
        let f = frame(1, 1, vec![material_source("park", 0x3f, 0, 0, 0x14)]);
        let cells: Vec<_> = f.tiles.iter().collect();
        let mut previous = None;
        for (x, z) in [(0., 0.), (-8., -16.)] {
            let g = GridGeometry {
                width: 1,
                height: 1,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: x,
                origin_z: z,
            };
            let mut mesh = TerrainMeshData {
                footing_heights: vec![crate::profile::WATER_HEIGHT],
                authored_cells: vec![None],
                ..Default::default()
            };
            append_top(
                &mut mesh.textured,
                g.bounds(0, 0).into(),
                crate::profile::WATER_HEIGHT,
                g.uv(0, 0),
            );
            let before = mesh.textured.positions.clone();
            polish_world_surfaces(&mut mesh, "NationalPark", &cells, &g, [20, 24]);
            assert_eq!(mesh.solid.positions, before);
            assert_eq!(mesh.footing_heights, vec![crate::profile::WATER_HEIGHT]);
            assert!(mesh.textured.positions.is_empty());
            assert!(
                mesh.solid
                    .uvs
                    .iter()
                    .all(|uv| uv[0] > 40000. && uv[0] < 60000. && uv[1] < -40000.)
            );
            if let Some(uvs) = previous {
                assert_eq!(mesh.solid.uvs, uvs);
            }
            previous = Some(mesh.solid.uvs);
        }
    }

    #[test]
    fn live_pools_keep_original_uvs_geometry_and_support_across_map_families() {
        for (map, tileset, metatile, column, row) in [
            ("LakeOfRage", "johto", 0x35, 0, 0),
            ("Route40", "johto", 0x35, 0, 0),
            ("Route19", "kanto", 0x43, 0, 0),
            ("CinnabarIsland", "kanto", 0x43, 0, 0),
            ("IlexForest", "forest", 0x35, 0, 0),
            ("NationalPark", "park", 0x3f, 0, 0),
            ("SafariZoneBeta", "park", 0x3f, 0, 0),
            ("VermilionPort", "port", 0x0a, 0, 0),
            ("CeruleanGym", "port", 0x2e, 2, 0),
        ] {
            let mut f = frame(
                1,
                1,
                vec![material_source(tileset, metatile, column, row, 0x14)],
            );
            f.map_id = map.into();
            let first = Handle::<Image>::Uuid(
                bevy::asset::uuid::Uuid::from_u128(8101),
                std::marker::PhantomData,
            );
            let second = Handle::<Image>::Uuid(
                bevy::asset::uuid::Uuid::from_u128(8102),
                std::marker::PhantomData,
            );
            f.tiles[0].texture = first.clone();
            f.tiles[0].animation_frames = Some(vec![first, second].into());
            let cells: Vec<_> = f.tiles.iter().collect();
            let g = GridGeometry {
                width: 1,
                height: 1,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let p = [[0., -2., 0.], [0., -2., 8.], [8., -2., 8.], [8., -2., 0.]];
            let uv = [[0., 0.], [0., 1.], [1., 1.], [1., 0.]];
            let mut mesh = TerrainMeshData {
                footing_heights: vec![-2.],
                authored_cells: vec![None],
                ..Default::default()
            };
            append_quad_colors(&mut mesh.textured, p, [0., 1., 0.], uv, [[1.; 4]; 4]);
            let source = mesh.textured.clone();
            polish_world_surfaces(&mut mesh, map, &cells, &g, [10, 20]);
            assert_eq!(mesh.textured, source, "{map} keeps its live water binding");
            assert!(
                mesh.solid.positions.is_empty(),
                "{map} must not bake static ripple bars"
            );
            assert_eq!(mesh.footing_heights, [-2.]);
            assert_eq!(mesh.authored_cells, [None]);
        }
    }

    #[test]
    fn thawed_imported_canopy_uses_exact_same_lawn_donor_as_snow() {
        let f = frame(1, 1, vec![material_source("forest", 5, 0, 0, 0x0c)]);
        let cells: Vec<_> = f.tiles.iter().collect();
        let g = GridGeometry {
            width: 1, height: 1, tile_width: 8., tile_height: 8.,
            origin_x: 0., origin_z: 0.,
        };
        let p = [[0.,0.,0.],[0.,0.,8.],[8.,0.,8.],[8.,0.,0.]];
        let donor = material_source("johto", 1, 0, 0, 5);
        let owner = Some(crate::foliage::GroveFamily::AncientForest.label());
        let material = |map, source: &VisualTileSource, claimed| {
            surface_material(map, &p, [0.,1.,0.], source, &cells, &g, &[claimed])
        };
        // Exact live thaw forest owner previously failed the cross-atlas
        // check; snow's WinterPine owner already admitted the same donor.
        assert_eq!(material("MnRainyRiverIcefields", &donor, owner), Some(GroundMaterial::Lawn));
        assert_eq!(material("MnRainyRiverIcefields", &donor, Some("winter/pine")), Some(GroundMaterial::Lawn));
        assert_eq!(material("MnRainyRiverIcefields", &donor, None), None);
        assert_eq!(material("IlexForest", &donor, owner), None);
        let changed = material_source("johto", 2, 0, 0, 5);
        assert_eq!(material("MnRainyRiverIcefields", &changed, owner), None);
        let path = material_source("johto", 1, 0, 0, 6);
        assert_eq!(material("MnRainyRiverIcefields", &path, owner), None);
    }

    #[test]
    fn park_basin_water_underlay_requires_complete_fixture_ownership() {
        let f = frame(1, 1, vec![material_source("park", 0x3f, 3, 0, 0x5f)]);
        let cells: Vec<_> = f.tiles.iter().collect();
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = [
            [0., crate::profile::WATER_HEIGHT, 0.],
            [0., crate::profile::WATER_HEIGHT, 8.],
            [8., crate::profile::WATER_HEIGHT, 8.],
            [8., crate::profile::WATER_HEIGHT, 0.],
        ];
        let water = material_source("park", 0x3f, 0, 0, 0x14);
        assert_eq!(
            surface_material(
                "NationalPark",
                &p,
                [0., 1., 0.],
                &water,
                &cells,
                &g,
                &[Some("park/pond-basin")]
            ),
            Some(GroundMaterial::Water)
        );
        assert_eq!(
            surface_material(
                "NationalPark",
                &p,
                [0., 1., 0.],
                &water,
                &cells,
                &g,
                &[None]
            ),
            None
        );
        assert_eq!(
            surface_material(
                "Route29",
                &p,
                [0., 1., 0.],
                &water,
                &cells,
                &g,
                &[Some("park/pond-basin")]
            ),
            None
        );
    }

    #[test]
    fn park_masonry_receives_canopy_shade_without_changing_its_partition() {
        let sources = (0..36)
            .map(|i| {
                let x = i % 6;
                let y = i / 6;
                if (1..5).contains(&x) && (1..5).contains(&y) {
                    material_source(
                        "park",
                        6,
                        (x - 1) as u8,
                        (y - 1) as u8,
                        (0x0c + x - 1 + (y - 1) * 0x10) as u16,
                    )
                } else if y == 0 {
                    material_source("park", 0x01, x as u8 % 4, 0, 0)
                } else {
                    material_source("park", crate::park::PARK_TREE_GROUND_METATILE, 0, 0, 1)
                }
            })
            .collect();
        let f = frame(6, 6, sources);
        let cells: Vec<_> = f.tiles.iter().collect();
        let g = GridGeometry {
            width: 6,
            height: 6,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]];
        let mut finish = GroundFinish::new("NationalPark", &cells, &g, [0, 0]);
        assert_eq!(finish.shadows.iter().filter(|s| s.tree).count(), 1);
        let mut shaded = SurfaceMeshData::default();
        finish.append_surface(&mut shaded, GroundMaterial::Pavers, p);
        assert_eq!(finish.park_canopy_darkness([128., 0., 128.]), 0.);
        finish.shadows.clear();
        let mut exposed = SurfaceMeshData::default();
        finish.append_surface(&mut exposed, GroundMaterial::Pavers, p);
        assert_eq!(exposed.positions, shaded.positions);
        assert_eq!(exposed.indices, shaded.indices);
        assert_eq!(exposed.normals, shaded.normals);
        assert!(
            exposed
                .colors
                .iter()
                .zip(&shaded.colors)
                .any(|(a, b)| b[0] < a[0] - 0.01)
        );
        assert!(
            exposed
                .colors
                .iter()
                .zip(&shaded.colors)
                .all(|(a, b)| (0..3).all(|c| b[c] <= a[c] && b[c] >= a[c] * 0.77))
        );
        for y in 1..5 {
            for x in 1..5 {
                let mut changed = f.tiles.clone();
                changed[y * 6 + x].source.tile_index ^= 1;
                let cells: Vec<_> = changed.iter().collect();
                let refused = GroundFinish::new("NationalPark", &cells, &g, [0, 0]);
                assert!(refused.shadows.iter().all(|s| !s.tree));
            }
        }
    }

    #[test]
    fn park_plaza_finishes_all_pavement_samples_at_the_original_floor() {
        let drawing = [0, 0x16, 0, 0x16, 6, 0, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0];
        let sources = drawing
            .into_iter()
            .enumerate()
            .map(|(i, tile)| material_source("park", 0x01, (i % 4) as u8, (i / 4) as u8, tile))
            .collect();
        let frame = frame(4, 4, sources);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        for i in 0..16 {
            append_top(
                &mut mesh.textured,
                g.bounds(i % 4, i / 4).into(),
                0.,
                g.uv(i % 4, i / 4),
            );
        }
        polish_world_surfaces(&mut mesh, "NationalPark", &cells, &g, [0, 0]);
        assert!(
            mesh.textured.positions.is_empty(),
            "no checker or pixel-art pavement remains"
        );
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (0. ..0.9).contains(&p[1])
                    && (0. ..=32.).contains(&p[0])
                    && (0. ..=32.).contains(&p[2]))
        );
        // Decorations sit above the plane; indexed floor triangles must
        // still partition exactly the original plaza at its original height.
        let area = level_floor_area(&mesh.solid);
        assert!(
            (area - 32. * 32.).abs() < 0.001,
            "staggered park masonry must cover exactly the original plaza"
        );
        assert_eq!(mesh.footing_heights, vec![0.; 16]);
        assert_eq!(mesh.authored_cells, vec![None; 16]);
    }

    #[test]
    fn park_pool_coping_finishes_its_recessed_wall_without_moving_it() {
        let frame = frame(1, 1, vec![material_source("park", 0x08, 1, 0, 0x15)]);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let floor = CellShape::Water.surface_height(g.tile_height);
        let wall = [[0., floor, 0.], [0., floor, 8.], [0., 0., 8.], [0., 0., 0.]];
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.],
            authored_cells: vec![None],
            ..Default::default()
        };
        let (u0, u1, v0, v1) = g.uv(0, 0);
        append_quad_colors(
            &mut mesh.textured,
            wall,
            [-1., 0., 0.],
            [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
            [TEXTURED_SHADE; 4],
        );
        polish_world_surfaces(&mut mesh, "NationalPark", &cells, &g, [0, 0]);
        assert!(mesh.textured.positions.is_empty());
        assert_eq!(mesh.solid.positions, wall);
        assert_eq!(mesh.solid.normals, vec![[-1., 0., 0.]; 4]);
        assert_eq!(mesh.footing_heights, vec![0.]);
    }

    fn level_floor_area(mesh: &SurfaceMeshData) -> f64 {
        mesh.indices
            .chunks_exact(3)
            .filter_map(|indices| {
                let p = [indices[0], indices[1], indices[2]]
                    .map(|i| Vec3::from_array(mesh.positions[i as usize]));
                p.iter()
                    .all(|p| p.y == 0.0)
                    .then(|| f64::from((p[1] - p[0]).cross(p[2] - p[0]).y.abs()) * 0.5)
            })
            .sum()
    }

    fn material_source(tileset: &str, block: u16, x: u8, y: u8, tile: u16) -> VisualTileSource {
        let mut source = source_with_tile(block, x, y, tile);
        source.tileset_id = tileset.into();
        source
    }

    #[test]
    fn native_kanto_sand_uses_continuous_ground_without_moving_floor_or_props() {
        for block in [0x79, 0x7b] {
            let f = frame(
                4,
                4,
                (0..16)
                    .map(|i| {
                        let (x, y) = ((i % 4) as u8, (i / 4) as u8);
                        let tile = if block == 0x79 && x >= 2 && y >= 2 {
                            0x46 + u16::from(x - 2) + u16::from(y - 2) * 0x10
                        } else if (x + y) % 2 == 0 {
                            0x30
                        } else {
                            0x39
                        };
                        material_source("kanto", block, x, y, tile)
                    })
                    .collect(),
            );
            let g = geometry(&f);
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let mut original = TerrainMeshData {
                footing_heights: vec![0.; 16],
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            for i in 0..16 {
                let (w, e, n, s) = g.bounds(i % 4, i / 4);
                append_top(&mut original.textured, [w, e, n, s], 0., g.uv(i % 4, i / 4));
            }
            let mut reference = None;
            for map in ["FuchsiaCity", "LavenderTown", "UnseenTown"] {
                let mut mesh = original.clone();
                polish_world_surfaces(&mut mesh, map, &cells, &g, [0, 0]);
                assert_eq!(mesh.footing_heights, original.footing_heights);
                assert_eq!(mesh.authored_cells, original.authored_cells);
                let finish = GroundFinish::new(map, &cells, &g, [0, 0]);
                assert!(
                    finish.city_paving.is_none(),
                    "sand must never acquire plaza joints"
                );
                let area = level_floor_area(&mesh.solid) + level_floor_area(&mesh.textured);
                assert!(
                    (area - 16. * f64::from(g.tile_width * g.tile_height)).abs() < 0.001,
                    "sand preserves the original walking plane"
                );
                let warm = mesh.solid.colors.iter().map(|c| c[0] - c[2]).sum::<f32>()
                    / mesh.solid.colors.len() as f32;
                assert!(
                    warm > 0.12,
                    "native ochre paths must not become uniform gray slabs"
                );
                assert_eq!(
                    mesh.textured.positions.len(),
                    if block == 0x79 { 16 } else { 0 },
                    "the prop quadrant retains its complete original art"
                );
                if block == 0x79 {
                    for (q, p) in mesh.textured.positions.chunks_exact(4).enumerate() {
                        let i = sampled_cell(&mesh.textured.uvs[q * 4..q * 4 + 4], &g).unwrap();
                        assert!(i % 4 >= 2 && i / 4 >= 2);
                        assert_eq!(p, &original.textured.positions[i * 4..i * 4 + 4]);
                    }
                }
                let surfaces = (mesh.solid, mesh.textured);
                if let Some(old) = &reference {
                    assert_eq!(&surfaces, old, "one shared finish across maps");
                } else {
                    reference = Some(surfaces);
                }
            }
        }
    }

    #[test]
    fn kanto_plaza_finishes_both_checker_samples_but_preserves_the_prop_quadrant() {
        for block in [0x79, 0x7b] {
            for y in 0..4 {
                for x in 0..4 {
                    let prop = block == 0x79 && x >= 2 && y >= 2;
                    let tile = if prop {
                        0x46 + u16::from(x - 2) + u16::from(y - 2) * 0x10
                    } else if (x + y) % 2 == 0 {
                        0x30
                    } else {
                        0x39
                    };
                    let source = material_source("kanto", block, x, y, tile);
                    assert_eq!(
                        ground_material(&source),
                        (!prop).then_some(GroundMaterial::Path),
                        "block {block:x}, source cell ({x}, {y})"
                    );
                    // A changed known tile at the wrong phase is not enough.
                    let mut changed = source.clone();
                    changed.tile_index = if tile == 0x30 { 0x39 } else { 0x30 };
                    assert_eq!(ground_material(&changed), None);
                }
            }
        }
        assert_eq!(
            ground_material(&material_source("kanto", 0x78, 0, 0, 0x30)),
            None
        );
        assert_eq!(
            ground_material(&material_source("unknown_mod", 0x7b, 0, 0, 0x30)),
            None
        );
        assert_eq!(
            ground_material(&material_source("kanto", 0x7b, 4, 0, 0x30)),
            None
        );
    }

    #[test]
    fn ice_pools_finish_every_native_quadrant_and_reject_boulder_reuse() {
        for (block, boulder) in [
            (0x1f, None),
            (0x2c, Some((0, 0))),
            (0x2d, Some((0, 1))),
            (0x2e, Some((1, 0))),
            (0x2f, Some((1, 1))),
        ] {
            for y in 0..4 {
                for x in 0..4 {
                    let is_boulder = boulder == Some((x / 2, y / 2));
                    let tile = if is_boulder { 0x82 } else { 0xc6 }
                        + u16::from(x % 2)
                        + u16::from(y % 2) * 0x10;
                    let source = material_source("ice_path", block, x, y, tile);
                    assert_eq!(
                        ground_material(&source),
                        (!is_boulder).then_some(GroundMaterial::Ice)
                    );
                    let mut changed = source.clone();
                    changed.tile_index = if is_boulder { 0xc6 } else { 0x19 };
                    assert_eq!(ground_material(&changed), None);
                }
            }
        }
        for source in [
            material_source("ice_path", 0x1f, 0, 0, 0xc7),
            material_source("ice_path", 0x30, 0, 0, 0xc6),
            material_source("ice_path", 0x1f, 4, 0, 0xc6),
            material_source("unknown_mod", 0x1f, 0, 0, 0xc6),
        ] {
            assert_eq!(ground_material(&source), None);
        }
    }

    #[test]
    fn ice_floor_variations_keep_ladder_rock_and_changed_cells_as_source_art() {
        for (block, art) in [
            (
                0x02,
                [
                    0x9a, 0x19, 0x9a, 0x9a, 0x19, 0x9a, 0x19, 0x19, 0x9a, 0x19, 0x19, 0x19, 0xaa,
                    0x19, 0x19, 0x9a,
                ],
            ),
            (
                0x14,
                [
                    0xc0, 0xc1, 0xc2, 0xc3, 0xd0, 0xd1, 0xd2, 0xd3, 0xc4, 0xc5, 0x9b, 0x19, 0xd4,
                    0xd5, 0xaa, 0x19,
                ],
            ),
            (
                0x37,
                [
                    0x9b, 0x9b, 0x9b, 0x9b, 0x9b, 0xaa, 0x19, 0xab, 0xaa, 0x12, 0x0a, 0x0b, 0xaa,
                    0x12, 0x1a, 0x1b,
                ],
            ),
        ] {
            for (i, tile) in art.into_iter().enumerate() {
                let source = material_source("ice_path", block, (i % 4) as u8, (i / 4) as u8, tile);
                assert_eq!(
                    ground_material(&source),
                    matches!(tile, 0x12 | 0x19 | 0x9a | 0x9b | 0xaa | 0xab)
                        .then_some(GroundMaterial::Stone)
                );
                let mut changed = source;
                changed.tile_index = if tile == 0x19 { 0x9a } else { 0x19 };
                assert_eq!(ground_material(&changed), None);
            }
        }
        assert_eq!(
            ground_material(&material_source("ice_path", 0x30, 0, 0, 0x9a)),
            None
        );
    }

    #[test]
    fn ice_dotted_ground_requires_the_exact_native_phase() {
        for (block, x, y) in [
            (0x10, 3, 1),
            (0x10, 1, 3),
            (0x12, 0, 0),
            (0x12, 3, 0),
            (0x37, 1, 2),
            (0x37, 1, 3),
            (0x38, 0, 2),
            (0x38, 1, 3),
        ] {
            assert_eq!(
                ground_material(&material_source("ice_path", block, x, y, 0x12)),
                Some(GroundMaterial::Stone)
            );
            assert_eq!(
                ground_material(&material_source("ice_path", block, 2, y, 0x12)),
                None
            );
        }
        for (block, x, y) in [
            (0x07, 1, 0),
            (0x12, 1, 1),
            (0x1a, 0, 3),
            (0x24, 3, 2),
            (0x29, 1, 3),
            (0x37, 3, 1),
        ] {
            assert_eq!(
                ground_material(&material_source("ice_path", block, x, y, 0xab)),
                Some(GroundMaterial::Stone)
            );
            assert_eq!(
                ground_material(&material_source("ice_path", block, (x + 1) % 4, y, 0xab)),
                None
            );
            assert_eq!(
                ground_material(&material_source("ice_path", block, x, y, 0xff)),
                None
            );
        }
        assert_eq!(
            ground_material(&material_source("ice_path", 0x30, 1, 0, 0xab)),
            None
        );
        assert_eq!(
            ground_material(&material_source("cave", 0x07, 1, 0, 0xab)),
            None
        );
    }

    #[test]
    fn mixed_plaza_finishing_keeps_source_prop_faces_and_support_untouched() {
        let art = [
            0x30, 0x39, 0x30, 0x39, 0x39, 0x30, 0x39, 0x30, 0x30, 0x39, 0x46, 0x47, 0x39, 0x30,
            0x56, 0x57,
        ];
        let sources = art
            .into_iter()
            .enumerate()
            .map(|(i, tile)| material_source("kanto", 0x79, (i % 4) as u8, (i / 4) as u8, tile))
            .collect();
        let frame = frame(4, 4, sources);
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = geometry(&frame);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.0; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        for i in 0..16 {
            append_top(
                &mut mesh.textured,
                g.bounds(i % 4, i / 4).into(),
                0.0,
                g.uv(i % 4, i / 4),
            );
        }
        let before = mesh.clone();
        polish_world_surfaces(&mut mesh, "LavenderTown", &cells, &g, [0, 0]);
        assert_eq!(mesh.textured.quad_count(), 4);
        for (survivor, source) in [10, 11, 14, 15].into_iter().enumerate() {
            assert_eq!(
                mesh.textured.positions[survivor * 4..survivor * 4 + 4],
                before.textured.positions[source * 4..source * 4 + 4]
            );
            assert_eq!(
                mesh.textured.uvs[survivor * 4..survivor * 4 + 4],
                before.textured.uvs[source * 4..source * 4 + 4]
            );
        }
        assert_eq!(mesh.footing_heights, before.footing_heights);
        assert_eq!(mesh.authored_cells, before.authored_cells);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (0.0..0.9).contains(&p[1]))
        );
        assert!(
            (level_floor_area(&mesh.solid) - 12.0 * f64::from(g.tile_width * g.tile_height)).abs()
                < 0.001,
            "decoration must retain the full source floor outside the prop quadrant"
        );
        for p in &before.textured.positions {
            assert!(mesh.solid.positions.contains(p) || mesh.textured.positions.contains(p));
        }
    }

    #[test]
    fn port_water_finish_requires_native_cells_and_preserves_bollards_and_hull() {
        for source in [
            material_source("port", 0x0a, 0, 0, 0x14),
            material_source("port", 0x18, 3, 1, 0x14),
            material_source("port", 0x1c, 0, 2, 0x14),
        ] {
            assert_eq!(ground_material(&source), Some(GroundMaterial::Water));
        }
        for source in [
            material_source("port", 0x01, 0, 0, 0x01),
            material_source("port", 0x01, 1, 0, 0x02),
            material_source("port", 0x01, 0, 1, 0x11),
            material_source("port", 0x01, 1, 1, 0x12),
            material_source("port", 0x01, 0, 0, 0x14),
            material_source("port", 0x18, 0, 2, 0x14),
            material_source("port", 0x18, 0, 2, 0x2b),
            material_source("port", 0x0a, 4, 0, 0x14),
            material_source("unknown_mod", 0x0a, 0, 0, 0x14),
        ] {
            assert_eq!(ground_material(&source), None);
        }
    }

    #[test]
    fn harbor_water_underlays_use_existing_model_claims_and_keep_the_water_datum() {
        let frame = frame(
            5,
            1,
            vec![
                material_source("port", 0x0a, 0, 0, 0x14),
                material_source("port", 0x01, 0, 0, 0x01),
                material_source("port", 0x08, 0, 0, 0x22),
                material_source("port", 0x18, 0, 2, 0x2b),
                material_source("port", 0x3f, 0, 0, 0x05),
            ],
        );
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = geometry(&frame);
        let water = CellShape::Water.surface_height(g.tile_height);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![water, 0.0, 0.0, crate::port::SHIP_HEIGHT, 0.0],
            authored_cells: vec![
                None,
                Some("special:harbor-bollard"),
                Some("special:dock-railing"),
                Some("special:harbor-ferry"),
                None,
            ],
            ..Default::default()
        };
        for i in 0..5 {
            append_top(&mut mesh.textured, g.bounds(i, 0).into(), water, g.uv(0, 0));
            // Prop/ship faces and raised surfaces are never ground finishes.
            append_top(&mut mesh.textured, g.bounds(i, 0).into(), 4.0, g.uv(i, 0));
        }
        let before = mesh.clone();
        let mut no_claims = mesh.clone();
        no_claims.authored_cells.fill(None);
        polish_world_surfaces(&mut no_claims, "OlivinePort", &cells, &g, [0, 0]);
        assert_eq!(
            no_claims.textured.quad_count(),
            9,
            "only actual source water can finish without claims"
        );
        polish_world_surfaces(&mut mesh, "OlivinePort", &cells, &g, [0, 0]);
        assert_eq!(
            mesh.textured.quad_count(),
            6,
            "five object faces and the unknown underlay remain"
        );
        assert_eq!(mesh.footing_heights, before.footing_heights);
        assert_eq!(mesh.authored_cells, before.authored_cells);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (p[1] - water).abs() <= 0.0081)
        );
        for i in 0..4 {
            for p in &before.textured.positions[i * 8..i * 8 + 4] {
                assert!(
                    mesh.solid.positions.contains(p),
                    "water boundary changed: {p:?}"
                );
            }
        }
    }
    #[test]
    fn kanto_shore_rock_bed_uses_water_finish_only_with_complete_model_claim() {
        let frame = frame(
            3,
            1,
            vec![
                material_source("kanto", 0x01, 0, 0, 0x14),
                material_source("kanto", 0x19, 2, 0, 0x2a),
                material_source("kanto", 0x19, 2, 0, 0x2a),
            ],
        );
        let cells: Vec<_> = frame.tiles.iter().collect();
        let g = geometry(&frame);
        let water = CellShape::Water.surface_height(g.tile_height);
        let mut mesh = TerrainMeshData {
            footing_heights: vec![water, 0.0, 0.0],
            authored_cells: vec![None, Some("world-exterior/kanto_boundary_shore"), None],
            ..Default::default()
        };
        for i in 0..3 {
            append_top(&mut mesh.textured, g.bounds(i, 0).into(), water, g.uv(0, 0));
            append_top(&mut mesh.textured, g.bounds(i, 0).into(), 4.0, g.uv(0, 0));
        }
        let before = mesh.clone();
        polish_world_surfaces(&mut mesh, "Route20", &cells, &g, [0, 0]);
        assert_eq!(
            mesh.textured.quad_count(),
            4,
            "raised faces and unclaimed rock underlay remain"
        );
        assert_eq!(mesh.footing_heights, before.footing_heights);
        assert_eq!(mesh.authored_cells, before.authored_cells);
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (p[1] - water).abs() <= 0.0081)
        );
        for i in 0..2 {
            for p in &before.textured.positions[i * 8..i * 8 + 4] {
                assert!(
                    mesh.solid.positions.contains(p),
                    "native water boundary changed: {p:?}"
                );
            }
        }
    }
    #[test]
    fn route19_water_bed_requires_native_donor_complete_claim_and_rock_identity() {
        let frame = frame(
            3,
            1,
            vec![
                material_source("kanto", 0x43, 0, 0, 0x14),
                material_source("kanto", 0x13, 0, 0, 0x2a),
                material_source("kanto", 0x13, 0, 0, 0x2a),
            ],
        );
        let g = geometry(&frame);
        let water = CellShape::Water.surface_height(g.tile_height);
        let mut original = TerrainMeshData {
            footing_heights: vec![water, 0.0, 0.0],
            authored_cells: vec![None, Some("world-exterior/kanto_boundary_land"), None],
            ..Default::default()
        };
        for i in 0..3 {
            append_top(
                &mut original.textured,
                g.bounds(i, 0).into(),
                water,
                g.uv(0, 0),
            );
            append_top(
                &mut original.textured,
                g.bounds(i, 0).into(),
                0.0,
                g.uv(0, 0),
            );
        }
        for mode in 0..5 {
            let mut frame = frame.clone();
            let mut mesh = original.clone();
            let map = if mode == 1 { "Route10South" } else { "Route19" };
            if mode == 2 {
                frame.tiles[0].source.metatile_id = 0x44;
            }
            if mode == 3 {
                frame.tiles[1].source.tile_index = 0x2b;
            }
            if mode == 4 {
                mesh.authored_cells[1] = None;
            }
            polish_world_surfaces(
                &mut mesh,
                map,
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
                [0, 0],
            );
            assert_eq!(
                mesh.textured.quad_count(),
                if mode == 0 { 4 } else { 5 },
                "mode {mode}"
            );
            assert_eq!(mesh.footing_heights, original.footing_heights);
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| (p[1] - water).abs() < 0.001)
            );
        }
    }
}

#[cfg(test)]
mod streamed_grove_bounds_tests {
    use super::*;
    #[test]
    fn kanto_understory_joins_both_native_drawings_and_preserves_source_footing() {
        for art in [[0x2d, 0x2e, 0x3d, 0x3e], [0x40, 0x41, 0x50, 0x51]] {
            let sources = (0..2)
                .flat_map(|y| {
                    (0..5).map(move |x| {
                        let mut s = super::super::tests::source_with_tile(
                            if x < 4 { 0x05 } else { 0x01 },
                            x % 4,
                            y,
                            if x < 4 {
                                art[y as usize * 2 + (x % 2) as usize]
                            } else {
                                0x2c
                            },
                        );
                        s.tileset_id = "kanto".into();
                        s
                    })
                })
                .collect();
            let mut frame = super::super::tests::frame(5, 2, sources);
            let g = GridGeometry {
                width: 5,
                height: 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let p = TreePlacement {
                column: 0,
                row: 0,
                width: 2,
                height: 2,
                ground_tile_index: 0x2c,
                ground_metatile_id: None,
                base_height: 0.,
                rounded: true,
                outline_mask: true,
                remove_all_ground: false,
                card_thickness: 0.,
            };
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| shape_for_source(&t.source))
                .collect::<Vec<_>>();
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 10],
                authored_cells: vec![None; 10],
                ..Default::default()
            };
            let mut claimed = vec![false; 10];
            let mut recipes = Vec::new();
            assert!(modeled_exteriors::append_tree_with_groves(
                &mut mesh,
                &cells,
                &shapes,
                &g,
                "ViridianCity",
                p,
                &mut claimed,
                [0, 0],
                Some(&mut recipes)
            ));
            assert_eq!(
                recipes[0].family,
                crate::foliage::GroveFamily::KantoDeciduous
            );
            assert!(recipes[0].coverage_fade);
            assert_eq!(mesh.footing_heights, vec![0.; 10]);
            assert_eq!(
                claimed,
                vec![
                    true, true, false, false, false, true, true, false, false, false
                ]
            );
            let plot = recipes[0].understory_bounds.unwrap();
            assert_ne!(
                plot.occupied & (1 << (3 + 1 * 6)),
                0,
                "native neighboring tree cells must connect: art={art:?} plots={:?} mask={:x}",
                tree_placements("ViridianCity", &cells, &g),
                plot.occupied
            );
            for z in 0..2 {
                for x in 2..4 {
                    frame.tiles[z * 5 + x].source.metatile_id = 0x32;
                }
            }
            let cut = grove_understory_bounds(
                &mut TerrainMeshData::default(),
                "ViridianCity",
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
                p,
            )
            .unwrap();
            assert_eq!(
                cut.occupied & (1 << (3 + 1 * 6)),
                0,
                "a native Cut tree must not extend ordinary grove planting"
            );
            for z in 0..2 {
                for x in 2..4 {
                    frame.tiles[z * 5 + x].source.metatile_id = 0x05;
                }
            }
            frame.tiles[2].source.tile_index = 0x2c;
            let clipped = grove_understory_bounds(
                &mut TerrainMeshData::default(),
                "ViridianCity",
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
                p,
            )
            .unwrap();
            assert_eq!(
                clipped.occupied & (1 << (3 + 1 * 6)),
                0,
                "partial native drawings must not extend vegetation"
            );
        }
    }

    #[test]
    fn understory_joins_complete_neighbor_plots_and_rejects_clipped_art() {
        for tileset in ["johto", "johto_modern"] {
            let sources = (0..4)
                .flat_map(|y| {
                    (0..5).map(move |x| {
                        let art = if x >= 4 {
                            0x05
                        } else if y == 0 {
                            0x1e + u16::from(x % 2)
                        } else if y == 3 {
                            0x3e + u16::from(x % 2)
                        } else if tileset == "johto_modern" {
                            [0x13, 0x15][(x % 2) as usize]
                        } else {
                            0x2e + u16::from(x % 2)
                        };
                        let mut source = super::super::tests::source_with_tile(
                            if x < 4 { 0x05 } else { 0x01 },
                            x % 4,
                            y,
                            art,
                        );
                        source.tileset_id = tileset.into();
                        source
                    })
                })
                .collect();
            let mut frame = super::super::tests::frame(5, 4, sources);
            let g = GridGeometry {
                width: 5,
                height: 4,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let p = TreePlacement {
                column: 0,
                row: 0,
                width: 2,
                height: 4,
                ground_tile_index: 0x05,
                ground_metatile_id: None,
                base_height: 0.,
                rounded: true,
                outline_mask: true,
                remove_all_ground: false,
                card_thickness: 0.,
            };
            let plot = grove_understory_bounds(
                &mut TerrainMeshData::default(),
                "NewBarkTown",
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
                p,
            )
            .unwrap();
            assert_ne!(
                plot.occupied & (1 << (3 + 2 * 6)),
                0,
                "{tileset}: adjacent complete tree cells must join"
            );
            assert_eq!(
                plot.occupied & (1 << (0 + 2 * 6)),
                0,
                "walkable edge must stay exposed"
            );
            let joined = crate::understory::plants(plot, 0., [0, 0]);
            assert!(
                joined
                    .iter()
                    .any(|p| p.transform.translation.x + p.transform.scale.x > 16.),
                "leaves may cross internal seams inside the connected grove"
            );
            frame.tiles[7].source.tile_index = 0x05;
            let clipped = grove_understory_bounds(
                &mut TerrainMeshData::default(),
                "NewBarkTown",
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
                p,
            )
            .unwrap();
            assert_eq!(
                clipped.occupied & (1 << (3 + 2 * 6)),
                0,
                "incomplete source art cannot extend planting"
            );
            assert!(
                crate::understory::plants(clipped, 0., [0, 0])
                    .iter()
                    .all(|p| p.transform.translation.x + p.transform.scale.x < 16.)
            );
        }
    }

    #[test]
    fn pine_undergrowth_uses_complete_source_plots_without_changing_the_tree_or_footing() {
        let sources = (0..4)
            .flat_map(|y| {
                (0..3).map(move |x| {
                    super::super::tests::source_with_tile(
                        if x < 2 { 0x05 } else { 0x01 },
                        x,
                        y,
                        if x < 2 {
                            (if y == 0 {
                                0x1e
                            } else if y == 3 {
                                0x3e
                            } else {
                                0x2e
                            }) + u16::from(x)
                        } else {
                            0x05
                        },
                    )
                })
            })
            .collect();
        let frame = super::super::tests::frame(3, 4, sources);
        let g = GridGeometry {
            width: 3,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let p = TreePlacement {
            column: 0,
            row: 0,
            width: 2,
            height: 4,
            ground_tile_index: 0x05,
            ground_metatile_id: None,
            base_height: 0.,
            rounded: true,
            outline_mask: true,
            remove_all_ground: false,
            card_thickness: 0.,
        };
        for map in ["NewBarkTown", "Route29", "CherrygroveCity"] {
            let mut source = TerrainMeshData {
                footing_heights: vec![0.; 12],
                authored_cells: vec![None; 12],
                ..Default::default()
            };
            let mut claimed = vec![false; 12];
            let recipe = claim_grove(
                &mut source,
                &cells,
                &shapes,
                &g,
                map,
                p,
                &mut claimed,
                [0, 0],
            )
            .unwrap();
            assert_eq!(
                recipe.understory_bounds.map(|p| p.bounds),
                Some([0., 16., 0., 32.])
            );
            assert_eq!(source.footing_heights, vec![0.; 12]);
            assert_eq!(claimed, (0..12).map(|i| i % 3 < 2).collect::<Vec<_>>());
            let mut canopy = TerrainMeshData::default();
            let mut bare = recipe.clone();
            bare.understory_bounds = None;
            bare.append(&mut canopy);
            let mut augmented = TerrainMeshData::default();
            let (low, high) = recipe.conservative_bounds();
            recipe.append(&mut augmented);
            let count = canopy.solid.positions.len();
            assert_eq!(canopy.solid.positions, augmented.solid.positions[..count]);
            assert_eq!(canopy.solid.normals, augmented.solid.normals[..count]);
            assert_eq!(canopy.solid.colors, augmented.solid.colors[..count]);
            assert_eq!(
                canopy.solid.indices,
                augmented.solid.indices[..canopy.solid.indices.len()]
            );
            assert!(augmented.solid.positions[count..].iter().all(|p| p[0] >= 0.
                && p[0] <= 16.
                && p[2] >= 0.
                && p[2] <= 32.
                && p[1] >= 0.));
            assert!(
                augmented.solid.positions.iter().all(|p| {
                    let p = bevy::prelude::Vec3::from_array(*p);
                    p.cmpge(low).all() && p.cmple(high).all()
                }),
                "streaming bounds must include the whole undergrowth plot"
            );
        }
        let mut incomplete = frame.clone();
        incomplete.tiles[4].source.tile_index = 0x05;
        assert!(
            claim_grove(
                &mut TerrainMeshData::default(),
                &incomplete.tiles.iter().collect::<Vec<_>>(),
                &shapes,
                &g,
                "NewBarkTown",
                p,
                &mut vec![false; 12],
                [0, 0]
            )
            .is_none()
        );
        for tileset in ["johto", "johto_modern"] {
            let mut modern = frame.clone();
            modern.tiles[0].source.tileset_id = tileset.into();
            let bounds = grove_understory_bounds(
                &mut TerrainMeshData::default(),
                "OtherTown",
                &modern.tiles.iter().collect::<Vec<_>>(),
                &g,
                p,
            );
            assert_eq!(bounds.map(|p| p.bounds), Some([0., 16., 0., 32.]));
        }
    }

    #[test]
    fn ancient_understory_requires_three_authored_canopies_at_a_corner() {
        let mut sources = (0..144)
            .map(|_| {
                let mut s = super::super::tests::source_with_tile(0x01, 0, 0, 0x05);
                s.tileset_id = "forest".into();
                s
            })
            .collect::<Vec<_>>();
        let g = GridGeometry {
            width: 12,
            height: 12,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = TreePlacement {
            column: 4,
            row: 4,
            width: 4,
            height: 4,
            ground_tile_index: 0x05,
            ground_metatile_id: None,
            base_height: 0.,
            rounded: true,
            outline_mask: true,
            remove_all_ground: false,
            card_thickness: 0.,
        };
        let set_plot = |sources: &mut Vec<crystal_render_api::VisualTileSource>,
                        x: usize,
                        y: usize,
                        ancient: bool| {
            for row in 0..4 {
                for col in 0..4 {
                    let s = &mut sources[(y + row) * 12 + x + col];
                    s.metatile_id = if ancient { 0x05 } else { 0x08 };
                    s.subtile_column = col as u8;
                    s.subtile_row = row as u8;
                    s.tile_index = if ancient {
                        0x0c + col as u16 + row as u16 * 0x10
                    } else {
                        0x26 + (col % 2) as u16 + (row % 2) as u16 * 0x10
                    };
                }
            }
        };
        set_plot(&mut sources, 4, 4, true);
        set_plot(&mut sources, 0, 4, true);
        for north_is_ancient in [false, true] {
            set_plot(&mut sources, 4, 0, north_is_ancient);
            let frame = super::super::tests::frame(12, 12, sources.clone());
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            assert_eq!(
                ancient_understory_join("IlexForest", &cells, &g, p),
                north_is_ancient,
                "small Headbutt trees cannot qualify an ancient-tree junction"
            );
            if north_is_ancient {
                for other_map in [
                    "NationalPark",
                    "NationalParkBugContest",
                    "OtherForest",
                    "Route29",
                ] {
                    assert!(
                        !ancient_understory_join(other_map, &cells, &g, p),
                        "new underbrush belongs only to Ilex's ancient-tree junctions"
                    );
                }
                assert!(ancient_understory_join(
                    "IlexForest",
                    &cells,
                    &g,
                    TreePlacement { column: 0, ..p }
                ));
                assert!(
                    ancient_understory_join(
                        "IlexForest",
                        &cells,
                        &g,
                        TreePlacement { row: 0, ..p }
                    ),
                    "growth must span all three plots sharing the junction"
                );
            }
        }
        set_plot(&mut sources, 4, 0, false);
        set_plot(&mut sources, 8, 4, true);
        let frame = super::super::tests::frame(12, 12, sources);
        assert!(
            !ancient_understory_join("IlexForest", &frame.tiles.iter().collect::<Vec<_>>(), &g, p),
            "a straight row is not a shared three-tile corner"
        );
    }
    #[test]
    fn streaming_bounds_contain_every_source_leaf_and_branch() {
        for coordinates in [[-7, 3], [0, 0], [4, 8], [15, -19], [1, 2], [3, 5]] {
            for mask in 0u32..16 {
                let neighbors = std::array::from_fn(|i| mask & (1 << i) != 0);
                for tile_height in [8., 32.] {
                    for plot in [[2., 2.], [1., 4.], [4., 1.]] {
                        for family in [
                            crate::foliage::GroveFamily::JohtoPine,
                            crate::foliage::GroveFamily::AncientForest,
                            crate::foliage::GroveFamily::KantoDeciduous,
                        ] {
                            let recipe = GroveRecipe {
                                family,
                                bounds: [-tile_height * plot[0], 0., 0., tile_height * plot[1]],
                                base_height: 13.,
                                tile_height,
                                coordinates,
                                neighbors,
                                understory_bounds: Some(crate::understory::Plot::isolated([
                                    -tile_height * plot[0],
                                    0.,
                                    0.,
                                    tile_height * plot[1],
                                ])),
                                coverage_fade: true,
                            };
                            let (low, high) = recipe.conservative_bounds();
                            let mut mesh = TerrainMeshData::default();
                            recipe.append(&mut mesh);
                            for p in mesh.solid.positions {
                                let p = bevy::prelude::Vec3::from_array(p);
                                assert!(
                                    p.cmpge(low).all() && p.cmple(high).all(),
                                    "{coordinates:?} {neighbors:?} {family:?} {plot:?}: {p:?} outside {low:?}..{high:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn shiner_bloom_bed_accepts_only_complete_raw_center_and_local_water() {
    let mut bloom=super::tests::source_with_tile(0xc7,1,1,0xc6);
    bloom.tileset_id="mn_shiner_narrows".into();
    let donor=super::tests::source_with_tile(0x35,0,0,0x14);
    let mut view=super::tests::frame(2,1,vec![bloom,donor]);
    let g=GridGeometry{width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let y=CellShape::Water.surface_height(8.);
    let p=[[0.,y,0.],[0.,y,8.],[8.,y,8.],[8.,y,0.]];
    let claims=[Some("northstar/shiner-blooms"),None];
    let check=|f:&crystal_render_api::VisualWorldFrame,map:&str,owner:&[Option<&str>]|{
        let cells=f.tiles.iter().collect::<Vec<_>>();
        surface_material(map,&p,[0.,1.,0.],&cells[1].source,&cells,&g,owner)
    };
    assert_eq!(check(&view,"MnR15C00R00",&claims),Some(GroundMaterial::Water));
    assert_eq!(check(&view,"MnR15C00R00",&[None,None]),None);
    assert_eq!(check(&view,"MnR14C00R00",&claims),None);
    view.tiles[0].source.tile_index=0x90;
    assert_eq!(check(&view,"MnR15C00R00",&claims),None);
    view.tiles[0].source.tile_index=0xc6;
    view.tiles[1].source.metatile_id=0x58;
    assert_eq!(check(&view,"MnR15C00R00",&claims),None);
}

#[cfg(test)]
#[test]
fn shiner_mixed_forest_floor_finishes_only_proved_cross_atlas_backing() {
    let mut tree=super::tests::source_with_tile(0xe6,0,0,254);
    tree.tileset_id="johto".into();
    let mut donor=super::tests::source_with_tile(0x0a,0,0,0x2c);
    donor.tileset_id="kanto".into();
    let view=super::tests::frame(2,1,vec![tree,donor]);
    let grid=GridGeometry{width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let cells:Vec<_>=view.tiles.iter().collect();
    let p=[[0.,0.,0.],[0.,0.,8.],[8.,0.,8.],[8.,0.,0.]];
    let sample=&cells[1].source;
    assert_eq!(surface_material("MnR15C00R00",&p,[0.,1.,0.],sample,&cells,&grid,&[Some("northstar/mixed-forest-stand"),None]),Some(GroundMaterial::Lawn));
    assert_eq!(surface_material("MnR15C00R00",&p,[0.,1.,0.],sample,&cells,&grid,&[None,None]),None);
    assert_eq!(surface_material("MnR14C00R00",&p,[0.,1.,0.],sample,&cells,&grid,&[Some("northstar/mixed-forest-stand"),None]),None);
}

#[cfg(test)]
mod medtech_screen_tests {
    use super::*;
    #[test]
    fn preserve_only_native_screen_by_device_works_and_season() {
        use crate::foliage::{GroveFamily, Tree};
        let mut source = crystal_render_api::VisualTileSource {
            tileset_id: "johto".into(), metatile_id: 5,
            subtile_column: 0, subtile_row: 0, tile_index: 0x1e,
        };
        assert_eq!(device_works_pine_screen("MnMinneapolis", [4, 104], &source, 4, false),
            Some((GroveFamily::Minnesota { tree: Tree::AtlasSpruce, kanto: false }, 0.50)));
        assert_eq!(device_works_pine_screen("MnMinneapolis", [6, 104], &source, 4, true),
            Some((GroveFamily::Minnesota { tree: Tree::SnowAtlasCedar, kanto: false }, 0.50)));
        assert_eq!(device_works_pine_screen("MnMinneapolis", [14, 108], &source, 4, false).unwrap().1, 0.61);
        assert!(device_works_pine_screen("MnMinneapolis", [48, 104], &source, 4, false).is_none());
        assert!(device_works_pine_screen("MnDuluth", [4, 104], &source, 4, false).is_none());
        source.metatile_id = 7;
        assert!(device_works_pine_screen("MnMinneapolis", [4, 104], &source, 4, false).is_none());
    }
}
#[cfg(test)]
mod medtech_paving_tests {
    use super::*;
    use super::super::tests::{frame,source_with_tile};
    #[test]
    fn source_owned_tech_walk_and_brick_approach_are_not_bridges_or_banks() {
        let mut floor=source_with_tile(1,0,0,6);
        floor.tileset_id="mn_minneapolis_city".into();
        let mut f=frame(1,1,vec![floor]);
        let t=&f.tiles[0];
        assert_eq!(minneapolis_medical_street("MnMinneapolis",[24,104],t),Some(GroundMaterial::Path));
        assert_eq!(minneapolis_medical_street("MnMinneapolis",[10,116],t),Some(GroundMaterial::Path));
        assert_eq!(minneapolis_medical_street("MnMinneapolis",[50,112],t),Some(GroundMaterial::Path));
        assert!(minneapolis_medical_street("MnStPaul",[24,104],t).is_none());
        assert!(minneapolis_medical_street("MnMinneapolis",[24,80],t).is_none());
        f.tiles[0].source.metatile_id=6;f.tiles[0].source.tile_index=47;
        assert_eq!(minneapolis_medical_street("MnMinneapolis",[56,112],&f.tiles[0]),Some(GroundMaterial::Pavers));
        assert!(minneapolis_medical_street("MnMinneapolis",[64,112],&f.tiles[0]).is_none());
        f.tiles[0].source.metatile_id=0x9b;
        assert!(minneapolis_medical_street("MnMinneapolis",[56,112],&f.tiles[0]).is_none());
        f.tiles[0].source.metatile_id=0x45; f.tiles[0].source.tile_index=78;
        assert!(minneapolis_medical_street("MnMinneapolis",[20,104],&f.tiles[0]).is_none());
        f.tiles[0].source.tile_index=6; f.tiles[0].priority=true;
        assert!(minneapolis_medical_street("MnMinneapolis",[20,104],&f.tiles[0]).is_none());
    }
}
