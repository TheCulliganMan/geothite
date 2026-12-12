//! Heights for Ely's new drawings. Each group of four consecutive glyphs
//! belongs to one whole 16-pixel drawing in ely-lodge-v01/plans.json.

use crystal_render_api::VisualTileSource;

use crate::profile::{CellShape, SolidKind};

pub(super) fn shape(source: &VisualTileSource) -> Option<CellShape> {
    let block = source.metatile_id;
    let glyph = source.tile_index;
    // The town, registration desk, chamber and gallery reuse their earlier
    // sheets. Restrict these profiles to their new blocks AND unused glyphs.
    let height = match (source.tileset_id.as_ref(), block, glyph) {
        ("mn_ely_snow", 0x85.., 204..=211 | 240..=243) => 11.,
        ("mn_ely_snow", 0x85.., 216..=219 | 232..=239) => 5.,
        ("mn_ely_snow", 0x85.., 220..=231) => return Some(CellShape::Water),
        ("mn_echo_league", 0x49.., 160..=187) => 6.,
        ("mn_echo_league", 0x49.., 188..=191 | 224..=231) => 12.,
        // Only the upper half of the closed door is solid. The lower
        // threshold stays at grade, as does the entire open gate (0x16).
        ("mn_ely_prairie" | "mn_ely_timber" | "mn_ely_search" | "mn_ely_portage", 0x22, _)
            if source.subtile_row < 2 =>
        {
            9.
        }
        (
            "mn_ely_prairie" | "mn_ely_timber" | "mn_ely_search" | "mn_ely_portage",
            0x40..,
            160..=183,
        ) => 4.,
        (
            "mn_ely_prairie" | "mn_ely_timber" | "mn_ely_search" | "mn_ely_portage",
            0x40..,
            184..=207,
        ) => 9.,
        (
            "mn_ely_prairie" | "mn_ely_timber" | "mn_ely_search" | "mn_ely_portage",
            0x40..,
            208..=239,
        ) => 13.,
        ("mn_ely_portage", 0x40.., 240..=251) => return Some(CellShape::Water),
        ("mn_echo_champion", 0x4a.., 25..=28 | 76..=79 | 84..=87) => 7.,
        ("mn_echo_champion", 0x4a.., 29..=32 | 40..=47 | 80..=83) => 13.,
        ("mn_echo_champion", 0x4a.., 64..=75) => return Some(CellShape::Water),
        ("mn_ely_register", 0x62.., 96..=107) => 12.,
        // Earlier scenery uses glyph 115 in gallery block 0x63.
        ("mn_ely_register", 0x64.., 108..=115) => return Some(CellShape::Water),
        _ => return None,
    };
    Some(CellShape::RaisedTop {
        height,
        solid: SolidKind::Prop,
    })
}

#[cfg(test)]
mod tests {
    use crystal_render_api::VisualTileSource;
    use serde_json::Value;

    #[test]
    fn ely_lodge_drawings_leave_every_standing_tile_at_grade() {
        let plans: Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/revisions/ely-lodge-v01/plans.json"
        ))
        .expect("Ely plans");
        for (map, bank, first) in [
            ("MnEly", "mn_ely_snow", 0x85),
            ("MnLeagueLobby", "mn_echo_league", 0x49),
            ("MnLeagueRoom1", "mn_ely_prairie", 0x40),
            ("MnLeagueRoom2", "mn_ely_timber", 0x40),
            ("MnLeagueRoom3", "mn_ely_search", 0x40),
            ("MnLeagueRoom4", "mn_ely_portage", 0x40),
            ("MnLeagueChampion", "mn_echo_champion", 0x4a),
            ("MnLeagueHallOfFame", "mn_ely_register", 0x62),
        ] {
            for piece in plans[map]["tiles"].as_object().expect("drawings").values() {
                let start =
                    u16::try_from(piece["start"].as_u64().expect("glyph")).expect("tile index");
                for part in 0..4 {
                    let mut source = VisualTileSource {
                        tileset_id: bank.into(),
                        metatile_id: first + 2,
                        tile_index: start + part,
                        subtile_column: (part % 2) as u8,
                        subtile_row: (part / 2) as u8,
                    };
                    assert_eq!(
                        super::shape(&source).is_none(),
                        piece["footing"] == "FLOOR",
                        "{map} {piece}"
                    );
                    source.metatile_id = first - 1;
                    assert!(super::shape(&source).is_none(), "{map} legacy drawing");
                }
            }
        }
    }

    #[test]
    fn ely_lodge_keeps_door_threshold_and_older_gallery_level() {
        let mut tile = VisualTileSource {
            tileset_id: "mn_ely_register".into(),
            metatile_id: 0x63,
            tile_index: 115,
            subtile_column: 3,
            subtile_row: 3,
        };
        assert_eq!(super::shape(&tile), None);
        tile.tileset_id = "mn_ely_portage".into();
        for row in 0..4 {
            tile.subtile_row = row;
            tile.metatile_id = 0x22;
            assert_eq!(super::shape(&tile).is_some(), row < 2);
            tile.metatile_id = 0x16;
            assert_eq!(super::shape(&tile), None);
        }
    }
}
