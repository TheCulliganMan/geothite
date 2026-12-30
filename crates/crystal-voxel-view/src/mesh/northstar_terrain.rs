//! In Northstar the dust above a cliff drawing is a walking lane. Only
//! the face belongs to the wall. A whole raised block would put a walker
//! forty pixels above the adjoining ladder or the next step.
use crystal_render_api::minnesota_places::{flights, lower_passage};
use crystal_render_api::minnesota_places::spring::Detail;
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{GridGeometry, cave_shore};
use crate::cave::CAVE_SHELF_HEIGHT;
use crate::profile::{CellShape, SolidKind};

// A single dark course at a ledge is a waist-high obstacle. In particular
// the narrow piers beside the stairs must not look like part of the ceiling.
fn course(s: &VisualTileSource) -> bool {
    matches!(s.metatile_id, 0x0c..=0x0e | 0x12 | 0x30 | 0x36 | 0x44 | 0x4b | 0x4c |
        0x4e | 0x57 | 0x5a..=0x5c)
        && matches!(s.tile_index, 0x15 | 0x17 | 0x25..=0x27 | 0x0b)
}

fn ledge(map: &str, s: &VisualTileSource) -> Option<Detail> {
    Detail::at(map, s.metatile_id).filter(|detail| {
        detail.matches(s.subtile_column, s.subtile_row, s.tile_index)
    })
}

pub(super) fn survey_dust(map: &str, s: &VisualTileSource) -> bool {
    s.tileset_id.as_ref() == "cave"
        && lower_passage::mapped(map)
        && s.subtile_column < 4
        && s.subtile_row < 4
        && lower_passage::dust(s.metatile_id).is_some_and(|tiles| {
            tiles[usize::from(4 * s.subtile_row + s.subtile_column)] == s.tile_index
        })
}

// The modeled inspection pieces cover a single 16px square. The other
// three quadrants can contain a walking lane, a ledge, or loose boulders.
fn inspection_base(map: &str, s: &VisualTileSource) -> bool {
    let (left, top, first): (u8, u8, u16) = match (map, s.metatile_id) {
        ("MnInnerBasin", 0x49) => (2, 0, 0x48),
        ("MnInnerBasin", 0x4a) => (0, 0, 0x48),
        ("MnInnerBasin" | "MnDriftlessLampGallery", 0x4b) => (0, 0, 0x4c),
        ("MnR03Cave1F", 0x4d) => (0, 2, 0x50),
        ("MnR03Cave1F" | "MnR12Cave1F" | "MnR17Cave1F" | "MnR20Cave1F", 0x4e) => {
            (0, 0, 0x54)
        }
        ("MnR03Cave1F" | "MnR10Cave1F" | "MnR13Cave1F", 0x4f) => (2, 2, 0x58),
        _ => return false,
    };
    let x = s.subtile_column.wrapping_sub(left);
    let y = s.subtile_row.wrapping_sub(top);
    x < 2 && y < 2 && s.tile_index == first + u16::from(2 * y + x)
}

/// Private sheets leave some floor cells in the live atlas between
/// instruments. Only finish the stone, rail beds and plain ledge faces.
pub(super) fn mineral_surface(map: &str, s: &VisualTileSource) -> bool {
    match s.tileset_id.as_ref() {
        "cave" => {
            course(s) || gravel(map, s) || inspection_base(map, s) || survey_dust(map, s)
                || ledge(map, s).is_some()
        }
        "mn_iron_haulage_rock" | "mn_iron_vent_rock" | "mn_iron_sump_rock"
            if crystal_render_api::minnesota_places::haulage::control(
                map,
                s.metatile_id,
                s.subtile_column,
                s.subtile_row,
                s.tile_index,
            ).is_some() =>
        {
            true
        }
        "mn_iron_haulage_rock"
            if crystal_render_api::minnesota_places::haulage::fitting(
                map,
                s.metatile_id,
                s.subtile_column,
                s.subtile_row,
                s.tile_index,
            ).is_some() =>
        {
            true
        }
        "mn_iron_haulage_rock" | "mn_iron_sump_rock" | "mn_iron_core_rock"
            if matches!(s.metatile_id, 0x44 | 0x4c..=0x4e | 0x61)
                && matches!(s.tile_index, 0x0c | 0x0d | 0x1c | 0x1d) =>
        {
            true
        }
        "mn_r05_rock_cut" => matches!(s.tile_index, 0x01 | 0x15..=0x17 | 0x26 | 0x36 | 0x37),
        "mn_iron_core_rock"
        | "mn_iron_haulage_rock"
        | "mn_iron_vent_rock"
        | "mn_iron_sump_rock" => {
            matches!(s.tile_index, 0x01 | 0x15..=0x17 | 0x24 | 0x26) && s.metatile_id != 0x40
        }
        _ => false,
    }
}

// The ceiling field and its inlaid variants occupy different slots on
// each private sheet. The mine sheets can also resolve to a cave donor.
pub(super) fn ceiling(map: &str, s: &VisualTileSource) -> Option<[u16; 16]> {
    if !crate::minnesota::cave(map) {
        return None;
    }
    // Raw R10 inlays retain the exact same enclosed bedrock footprint as
    // their previous cave $50 donor; do not turn them into floor or props.
    if map == crystal_core::northstar::ore_cave_source::ROOM && s.tileset_id.as_ref()=="cave" {
        if let Some(signature)=crystal_core::northstar::ore_cave_source::signature(s.metatile_id) {
            return Some(signature);
        }
    }
    let ice = crate::minnesota::ice_cave(map);
    let (base, inset) = match (s.tileset_id.as_ref(), s.metatile_id) {
        // The survey floors have a full perimeter of solid cliff faces.
        // A released gate changes the drawing in place and ceases to qualify.
        ("cave", 0x34)
            if matches!(map, "MnR01Cave1F" | "MnR10CaveB1F" | "MnR13CaveB1F" | "MnR17CaveB1F") =>
        {
            return Some([
                0x0c, 0x0d, 0x0c, 0x0d, 0x1c, 0x1d, 0x1c, 0x1d,
                0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26,
            ]);
        }
        ("cave", 0x6e) => return Some([0xf8; 16]),
        ("cave", 0x6b..=0x6d) => {
            let rows = [
                0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8, 0xf7,
                0xf8, 0xf8, 0xf8, 0xf8, 0xf6, 0xf5, 0xf4, 0xf3,
            ];
            let phase = 4 * usize::from(s.metatile_id - 0x6a);
            return Some(std::array::from_fn(|i| rows[(i + phase) % 16]));
        }
        ("ice_path", 0x4e) if ice => return Some([0xfa; 16]),
        ("ice_path", 0x48 | 0x4d | 0x4f | 0x50) if ice => {
            let rows = [
                0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8, 0xf7,
                0xfa, 0xfa, 0xfa, 0xfa, 0xfa, 0xf6, 0xf5, 0xf4,
            ];
            let phase = match s.metatile_id {
                0x4d => 4,
                0x4f => 12,
                0x50 => 8,
                _ => 0,
            };
            return Some(std::array::from_fn(|i| rows[(i + phase) % 16]));
        }
        ("cave", 0x50) => return Some([0x16; 16]),
        ("ice_path", 0x47) if ice => {
            let mut field = [0x3c; 16];
            field[7] = 0x3d;
            return Some(field);
        }
        ("ice_path", 0x49) if ice => (0xfe, Some(0xfa)),
        ("ice_path", 0x4a) if ice => return Some(std::array::from_fn(|i| 0xef - i as u16)),
        ("cave", 0x5e) => (0xfe, None),
        ("cave", 0x5f) => {
            return Some([
                0xfa, 0xf9, 0xf8, 0xfa, 0xfa, 0xf7, 0xf6, 0xfa, 0xfa, 0xf5, 0xf4, 0xfa, 0xfa, 0xf3,
                0xf3, 0xfa,
            ]);
        }
        ("cave", 0x60..=0x62) => (0xfe, Some(0xf2 - 4 * (s.metatile_id - 0x60))),
        ("mn_iron_haulage_rock", 0x64..=0x65) | ("mn_iron_core_rock", 0x55..=0x56) => {
            (0xf2, matches!(s.metatile_id, 0x65 | 0x56).then_some(0xee))
        }
        ("mn_iron_sump_rock", 0x54..=0x55)
        | ("mn_iron_vent_rock", 0x4e..=0x4f)
        | ("mn_r05_rock_cut", 0x66..=0x67) => (0xfe, (s.metatile_id % 2 == 1).then_some(0xfa)),
        _ => return None,
    };
    let mut field = std::array::from_fn(|i| base - (i % 2 + 2 * (i / 4 % 2)) as u16);
    if let Some(first) = inset {
        for (offset, index) in [5, 6, 9, 10].into_iter().enumerate() {
            field[index] = first - offset as u16;
        }
    }
    Some(field)
}

/// Native repaints and the projected donors have different glyphs. Compare
/// whole drawings independently so a damaged hybrid cannot pass either.
pub(super) fn native_wall(map: &str, s: &VisualTileSource) -> Option<[u16; 16]> {
    match (s.tileset_id.as_ref(), s.metatile_id) {
        ("ice_path", 0x48) if crate::minnesota::ice_cave(map) => {
            Some(std::array::from_fn(|i| 0xfe - (i % 2 + 2 * (i / 4 % 2)) as u16))
        }
        ("ice_path", 0x49) if crate::minnesota::ice_cave(map) => Some([
            0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf3, 0xf2, 0xf7,
            0xfa, 0xf1, 0xf0, 0xfa, 0xfa, 0xf6, 0xf5, 0xf4,
        ]),
        ("cave", 0x5e | 0x64 | 0x65 | 0x67) => {
            let mut field = [
                0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8, 0xf7,
                0xf8, 0xf8, 0xf8, 0xf8, 0xf6, 0xf5, 0xf4, 0xf3,
            ];
            let first = match s.metatile_id {
                0x64 => 0xd1,
                0x65 => 0xb0,
                0x67 => 0x9c,
                _ => return Some(field),
            };
            for (offset, index) in [5, 6, 9, 10].into_iter().enumerate() {
                field[index] = first - offset as u16;
            }
            Some(field)
        }
        ("cave", 0x5f) => Some([
            0xeb, 0xdb, 0xda, 0xe8, 0xd9, 0xd8, 0xd7, 0xd6,
            0xd5, 0xd4, 0xd3, 0xd2, 0xdf, 0xde, 0xdd, 0xdc,
        ]),
        ("cave", id @ (0x60 | 0x63 | 0x68)) => crystal_core::northstar::ore_cave_source::signature(id),
        ("cave", 0x61) => Some(std::array::from_fn(|i| 0xeb - i as u16)),
        ("cave", 0x62) => Some([
            0xeb, 0xc1, 0xc0, 0xbf, 0xbe, 0xbd, 0xbc, 0xbb,
            0xba, 0xb9, 0xb8, 0xb7, 0xb6, 0xb4, 0xb3, 0xb2,
        ]),
        ("cave", 0x66) => Some(std::array::from_fn(|i| 0xac - i as u16)),
        ("cave", 0x6a) => Some([
            0xeb, 0x89, 0x88, 0xe8, 0x87, 0x86, 0x85, 0x84,
            0x83, 0x82, 0x81, 0x80, 0xdf, 0xde, 0x7f, 0x7e,
        ]),
        _ => None,
    }
}

// Several short banks use the darker $16 drawing for dust behind the
// lip. If that patch meets the lit walking plane, carry its level through
// the corner. Never import a height across a wall, pool or stair landing.
fn join_dust(map: &str, cells: &[&VisualTile], shapes: &mut [CellShape], g: &GridGeometry) {
    let mine = flights::layout(map);
    let upper = !lower_passage::mapped(map);
    let joins = |s: &VisualTileSource, shape: CellShape| {
        if bank_dust(s, shape) {
            return true;
        }
        // The floor and ladder occupy the same level in these drawings.
        // Include the rungs in the flood so the other three quarters of a
        // landing cannot rise independently. Exclude mixed tracks and pumps.
        if !upper || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. }) {
            return false;
        }
        if s.tileset_id.as_ref() == "cave" {
            return matches!(s.metatile_id, 0x07 | 0x0b)
                && (s.tile_index == 0x16 || crate::cave::flat_ladder_local(s).is_some());
        }
        mine.as_ref().is_some_and(|layout| {
            s.tileset_id.as_ref() == layout.sheet
                && matches!(s.metatile_id, 0x46 | 0x47)
                && layout.landings.iter().any(|&(_, block, _)| block == s.metatile_id)
                && (s.tile_index == 0x16
                    || (s.subtile_column >= 2 && s.subtile_row < 2
                        && s.tile_index == layout.first_glyph
                            + u16::from(2 * s.subtile_row + s.subtile_column - 2)))
        })
    };
    let mut pending = Vec::new();
    let mut visited = vec![false; cells.len()];
    let mut patch = Vec::new();
    for start in 0..cells.len() {
        if visited[start] || !joins(&cells[start].source, shapes[start]) {
            continue;
        }
        pending.push(start);
        visited[start] = true;
        patch.clear();
        let mut meets_shelf = false;
        let mut landing = false;
        while let Some(i) = pending.pop() {
            patch.push(i);
            let column = i % g.width;
            for j in [
                i.checked_sub(g.width),
                (column > 0).then(|| i - 1),
                (column + 1 < g.width).then_some(i + 1),
                (i + g.width < cells.len()).then_some(i + g.width),
            ]
            .into_iter()
            .flatten()
            {
                let s = &cells[j].source;
                if visited[j] {
                    continue;
                }
                if joins(s, shapes[j]) {
                    visited[j] = true;
                    pending.push(j);
                } else if s.tileset_id.as_ref() != "cave" {
                    continue;
                } else if (s.tile_index == 0x16 && shapes[j] == CellShape::Flat)
                    || matches!(shapes[j], CellShape::RampNorth { .. })
                {
                    landing = true;
                } else if s.tile_index == 0x01 && shapes[j] == DUST {
                    meets_shelf = true;
                }
            }
        }
        if meets_shelf && !landing {
            for &i in &patch {
                shapes[i] = DUST;
            }
        }
    }
}

const DUST: CellShape = CellShape::RaisedTop {
    height: CAVE_SHELF_HEIGHT,
    solid: SolidKind::Bank,
};

fn bank_dust(s: &VisualTileSource, shape: CellShape) -> bool {
    s.tileset_id.as_ref() == "cave"
        && s.tile_index == 0x16
        && matches!(
            s.metatile_id,
            0x04..=0x06 | 0x08..=0x0a | 0x0c..=0x0e | 0x10 | 0x11 | 0x43 | 0x4b | 0x4d
        )
        && shape == CellShape::Flat
}

fn gravel(map: &str, s: &VisualTileSource) -> bool {
    crystal_render_api::minnesota_places::iron_gravel(
        map, s.metatile_id, s.subtile_column, s.subtile_row, s.tile_index,
    )
}

pub(super) fn resolve(
    map: &str,
    cells: &[&VisualTile],
    shapes: &mut [CellShape],
    g: &GridGeometry,
) {
    for (i, cell) in cells.iter().enumerate() {
        let s = &cell.source;
        if s.tileset_id.as_ref() != "cave" {
            continue;
        }
        if let Some(detail) = ledge(map, s) {
            shapes[i] = if detail == Detail::Bench { DUST } else { CellShape::Flat };
            continue;
        }
        // On a survey drawing a single light fleck shares glyph $01 with
        // a six-pixel shelf. All sixteen cells of the drawing support
        // the tramway and the survey pins on the same level.
        if survey_dust(map, s) {
            shapes[i] = CellShape::Flat;
            continue;
        }
        if gravel(map, s) {
            shapes[i] = DUST;
            continue;
        }
        if course(s) {
            shapes[i] = CellShape::RaisedTop {
                height: 2. * CAVE_SHELF_HEIGHT,
                solid: SolidKind::Bank,
            };
            continue;
        }
        if cave_shore::is_water_edge(s)
            || (s.subtile_row < 2
                && s.tile_index == 0x16
                && matches!(s.metatile_id, 0x0c..=0x0e | 0x36))
        {
            shapes[i] = CellShape::Flat;
        }
        let left = match s.metatile_id {
            0x12 => 2,
            0x30 | 0x36 => 0,
            _ => continue,
        };
        if s.subtile_column != left
            || s.subtile_row != 2
            || i % g.width + 1 >= g.width
            || i / g.width + 1 >= g.height
        {
            continue;
        }
        // Some flights end at water or turn back into dust. Preserve their
        // native treads on level ground unless both landing cells rise.
        let complete = (0..4).all(|j| {
            let q = &cells[i + j / 2 * g.width + j % 2].source;
            q.tileset_id == s.tileset_id
                && q.metatile_id == s.metatile_id
                && q.subtile_column == left + (j % 2) as u8
                && q.subtile_row == 2 + (j / 2) as u8
                && q.tile_index == 0x36 + (j % 2) as u16
        });
        if !complete {
            continue;
        }
        let shelf = i / g.width + 2 < g.height
            && (0..2).all(|dx| {
                let q = &cells[i + 2 * g.width + dx].source;
                q.tileset_id == s.tileset_id && q.tile_index == 1
            });
        for row in 0..2 {
            let start = i + row * g.width;
            let half = CAVE_SHELF_HEIGHT * 0.5;
            shapes[start..start + 2].fill(if shelf {
                CellShape::RampNorth {
                    north_height: row as f32 * half,
                    south_height: (row + 1) as f32 * half,
                }
            } else {
                CellShape::Flat
            });
        }
    }
    join_dust(map, cells, shapes, g);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::frame;
    use crate::profile::shape_for_source;

    #[test]
    fn upper_lanes_stay_level_and_complete_flights_meet_their_landing() {
        let grid = GridGeometry {
            width: 4,
            height: 5,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (block, left) in [(0x12, 2), (0x30, 0), (0x36, 0)] {
            let mut room = frame(
                4,
                5,
                (0..20)
                    .map(|i| {
                        let x = i % 4;
                        let y = i / 4;
                        VisualTileSource {
                            tileset_id: "cave".into(),
                            metatile_id: if y == 4 { 2 } else { block },
                            subtile_column: x as u8,
                            subtile_row: (y % 4) as u8,
                            tile_index: if y == 4 {
                                1
                            } else if y < 2 {
                                0x16
                            } else if x / 2 == left / 2 {
                                0x36 + (x % 2) as u16
                            } else {
                                0x26
                            },
                        }
                    })
                    .collect(),
            );
            let check = |room: &crystal_render_api::VisualWorldFrame| {
                let cells = room.tiles.iter().collect::<Vec<_>>();
                let mut shapes = cells
                    .iter()
                    .map(|c| shape_for_source(&c.source))
                    .collect::<Vec<_>>();
                resolve("MnR09Cave1F", &cells, &mut shapes, &grid);
                shapes
            };
            let shapes = check(&room);
            assert_eq!(shapes[left], CellShape::Flat);
            for i in 0..2 {
                assert_eq!(
                    shapes[8 + left + i],
                    CellShape::RampNorth {
                        north_height: 0.,
                        south_height: 3.
                    }
                );
                assert_eq!(
                    shapes[12 + left + i],
                    CellShape::RampNorth {
                        north_height: 3.,
                        south_height: 6.
                    }
                );
                assert_eq!(shapes[8 + (2 - left) + i].surface_height(8.), 12.);
            }
            room.tiles[16 + left].source.tile_index = 0x14;
            assert_eq!(check(&room)[8 + left], CellShape::Flat);
            room.tiles[13 + left].source.tile_index = 0x16;
            assert_eq!(
                check(&room)[8 + left],
                shape_for_source(&room.tiles[8 + left].source)
            );
        }
    }

    #[test]
    fn ceiling_variants_keep_their_own_sheet_and_inset() {
        let mut source = VisualTileSource {
            tileset_id: "cave".into(),
            metatile_id: 0x60,
            tile_index: 0xfe,
            subtile_column: 0,
            subtile_row: 0,
        };
        let field = ceiling("MnR01Cave1F", &source).expect("inlaid rock");
        assert_eq!(
            [field[5], field[6], field[9], field[10]],
            [0xf2, 0xf1, 0xf0, 0xef]
        );
        assert!(ceiling("UnionCave1F", &source).is_none());
        source.tileset_id = "mn_iron_haulage_rock".into();
        assert!(ceiling("MnIronHaulage", &source).is_none());
        source.metatile_id = 0x65;
        let mine = ceiling("MnIronHaulage", &source).expect("iron inlay");
        assert_eq!(
            [mine[0], mine[5], mine[10], mine[15]],
            [0xf2, 0xee, 0xeb, 0xef]
        );
    }
}
