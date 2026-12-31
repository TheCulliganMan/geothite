//! One movement square can contain a notice or a tree inside a larger
//! cliff drawing. Match the complete original panel before splitting its
//! floor, wall and foliage. Keep the native lettering and collision.

use crystal_render_api::RIDGE_NOTICE;

use super::{Drawing, Sheet};
use crate::bevy_shell::route_geology::{self, NOTICE, TREE, quadrant};

/// Require the complete local tree drawing in the destination bank too.
pub(super) fn island_grove(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    roles: &[String],
    native: &Sheet<'_>,
) -> Option<Drawing<'static>> {
    let (donor, squares) = route_geology::island_grove(bank, block, art, roles)?;
    let glyphs = *native.layout.get(usize::from(donor))?;
    if [0, 1, 2, 3].map(|q| quadrant(&glyphs, q)) != squares {
        return None;
    }
    Some(Drawing { tileset: "johto", block: donor, glyphs })
}

// late_routes appends only the variants each map needs. The address
// within that extension depends on occupied squares in the supplied pack.
fn trail_extension(bank: &str, block: u16) -> bool {
    matches!(
        (bank, block),
        ("mn_winter_border_pines", 0x7f..=0xff)
            | ("mn_winter_border_pines_south", 0x53..=0xff)
            | ("mn_outdoor_winter_stairs", 0xac..=0xff)
            | ("mn_winter_north_shore", 0xc1..=0xff)
    )
}

// Short pines use the top half of a full pine on these sheets. A full
// trunk would cover a neighboring walk, so project each complete movement
// square onto the existing single-tree, sapling or ground model instead.
#[derive(Clone, Copy)]
enum Verge {
    Pine,
    Path,
    Lawn,
    Prairie,
    Grass,
    Sapling,
    DownHop,
    LeftHop,
    SouthLip,
    WestLip,
}

impl Verge {
    fn drawing(self) -> (&'static str, [u8; 4]) {
        match self {
            Self::Pine => ("WALL", [0x1e, 0x1f, 0x2e, 0x2f]),
            Self::Path => ("FLOOR", [6; 4]),
            Self::Lawn => ("FLOOR", [5; 4]),
            Self::Prairie => ("FLOOR", [0x35; 4]),
            Self::Grass => ("TALL_GRASS", [4; 4]),
            Self::Sapling => ("CUT_TREE", [0x13, 0x15, 0x45, 0x1d]),
            Self::DownHop => ("HOP_DOWN", [5; 4]),
            Self::LeftHop => ("HOP_LEFT", [6; 4]),
            Self::SouthLip => ("WALL", [5, 5, 0x4c, 0x4c]),
            Self::WestLip => ("WALL", [0x3b, 6, 0x3b, 6]),
        }
    }
}

// NW, NE, SW, SE in movement-square order. Do not borrow the adjacent
// four-square woods, shoreline, tall grass or notice designs.
fn verge(bank: &str, block: u16) -> Option<[Verge; 4]> {
    use Verge::{DownHop, Grass, Lawn, LeftHop, Path, Pine, Prairie, Sapling, SouthLip, WestLip};

    Some(match (bank, block) {
        ("mn_outdoor_johto_stairs", 0xc6) | ("mn_outdoor_headwaters_stairs", 0x1c)
        | ("mn_headwaters", 0xd3) | ("mn_north_shore", 0xf8) | ("mn_r18_shore", 0xd4)
            => [Pine, Pine, Path, Path],
        ("mn_outdoor_johto_stairs", 0xc7) | ("mn_outdoor_headwaters_stairs", 0x1a)
            => [Pine, Path, Pine, Path],
        ("mn_outdoor_johto_stairs", 0xc8) => [Pine, Path, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xc9) => [Pine, Pine, Pine, Path],
        ("mn_outdoor_johto_stairs", 0xca) => [Path, Path, Pine, Path],
        ("mn_outdoor_johto_stairs", 0xcb) => [Pine, Path, Path, Path],
        ("mn_outdoor_johto_stairs", 0xcc) => [Pine, Path, Pine, Sapling],
        ("mn_outdoor_johto_stairs", 0xcd) => [Pine, Pine, Pine, Grass],
        ("mn_outdoor_johto_stairs", 0xce) => [Pine, Grass, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xcf) => [Pine, Pine, Grass, Pine],
        ("mn_outdoor_johto_stairs", 0xd0) => [Grass, Lawn, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xd1) => [Pine, Lawn, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xd2) | ("mn_outdoor_headwaters_stairs", 0xff)
        | ("mn_itasca_thaw", 0x12) => [Lawn, Lawn, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xd3) => [DownHop, Lawn, SouthLip, Pine],
        ("mn_outdoor_johto_stairs", 0xd4) => [Lawn, Lawn, Lawn, Pine],
        ("mn_outdoor_johto_stairs", 0xd5) | ("mn_outdoor_headwaters_stairs", 0x14)
            => [Lawn, Pine, Lawn, Pine],
        ("mn_outdoor_johto_stairs", 0xd6) | ("mn_outdoor_headwaters_stairs", 0x15)
            => [Lawn, Pine, Pine, Pine],
        ("mn_outdoor_johto_stairs", 0xd7) | ("mn_outdoor_headwaters_stairs", 0x23)
            => [Lawn, Pine, Sapling, Pine],
        ("mn_outdoor_headwaters_stairs", 0x10) => [Pine, Pine, Pine, Lawn],
        ("mn_outdoor_headwaters_stairs", 0x11) | ("mn_itasca_thaw", 0x13)
            => [Pine, Lawn, Pine, Lawn],
        ("mn_outdoor_headwaters_stairs", 0x12) => [Pine, Pine, Lawn, Lawn],
        ("mn_outdoor_headwaters_stairs", 0x13) => [Pine, Pine, Lawn, Pine],
        ("mn_outdoor_headwaters_stairs", 0x17) => [Sapling, Lawn, Pine, Pine],
        ("mn_outdoor_headwaters_stairs", 0x1b) => [Path, Path, Pine, Pine],
        ("mn_outdoor_headwaters_stairs", 0x1f) | ("mn_r18_shore", 0xd8)
            => [Path, Pine, Pine, Pine],
        ("mn_outdoor_headwaters_stairs", 0x20) | ("mn_north_shore", 0xfb)
            => [Sapling, Pine, Path, Pine],
        ("mn_outdoor_headwaters_stairs", 0x21) => [Lawn, Pine, Lawn, Lawn],
        ("mn_outdoor_headwaters_stairs", 0x22) => [Pine, Lawn, Lawn, Lawn],
        ("mn_headwaters", 0xd4) | ("mn_north_shore", 0xfa) | ("mn_r18_shore", 0xd5)
            => [Pine, Pine, Path, Pine],
        ("mn_headwaters", 0xd5) | ("mn_north_shore", 0xf6) | ("mn_r18_shore", 0xd6)
            => [Path, Pine, Path, Path],
        ("mn_headwaters", 0xd6) | ("mn_north_shore", 0xf5) | ("mn_r18_shore", 0xd7)
            => [Path, Pine, Path, Pine],
        ("mn_north_shore", 0xf7) => [Pine, Grass, Pine, Grass],
        ("mn_north_shore", 0xf9) => [Grass, Pine, Grass, Pine],
        ("mn_itasca_thaw", 0x14) => [Lawn, Lawn, Pine, Lawn],
        ("mn_itasca_thaw", 0x15) => [WestLip, LeftHop, Pine, Pine],
        ("mn_prairie_headwaters", 0x10) => [Prairie, Pine, Prairie, Prairie],
        ("mn_prairie_headwaters", 0x11) => [Pine, Prairie, Prairie, Prairie],
        ("mn_prairie_headwaters", 0x12) => [Pine, Pine, Prairie, Prairie],
        ("mn_prairie_headwaters", 0x13) => [Prairie, Prairie, Pine, Pine],
        ("mn_prairie_headwaters", 0xfd) => [Pine, Prairie, Pine, Prairie],
        ("mn_prairie_headwaters", 0xfe) => [Pine, Prairie, Pine, Pine],
        ("mn_prairie_headwaters", 0xff) => [Pine, Pine, Pine, Prairie],
        _ => return None,
    })
}

pub(super) fn mixed(bank: &str, block: u16) -> bool {
    bank.starts_with("mn_") && (matches!(
        (bank, block),
        ("mn_r18_shore", 0x96..=0x9c | 0xa0 | 0xa2 | 0xa3 | 0xa5 | 0xa6 | 0xa9..=0xac)
            | ("mn_prairie_headwaters", 0xc7 | 0xc8 | 0xca | 0xcb)
            | ("mn_outdoor_johto_stairs", 0x82 | 0x8c)
            | ("mn_winter_headwaters_stairs", 0x89)
            | ("mn_outdoor_winter_stairs" | "mn_winter_north_shore", 0x88)
            | ("mn_winter_border_pines", 0x4b)
            | ("mn_outdoor_headwaters_stairs", 0x9e | 0x9f | 0xa1 | 0xa7..=0xc3)
    ) || trail_extension(bank, block) || verge(bank, block).is_some())
}

fn trail_panel(bank: &str, art: &[u8; 16], roles: &[String]) -> bool {
    let blade = if bank == "mn_winter_border_pines_south" { 0xfb } else { 0xe3 };
    art.contains(&6) && roles.iter().enumerate().all(|(q, role)| {
        let face = quadrant(art, q);
        match role.as_str() {
            "FLOOR" => face == [6; 4]
                || face.iter().all(|g| matches!(g, 0xdf..=0xe2))
                || (bank == "mn_winter_border_pines_south" && face == [0x41; 4]),
            "TALL_GRASS" => face.contains(&blade)
                && face.iter().all(|&g| g == blade || (0xe0..=0xe2).contains(&g)),
            "WALL" => bank == "mn_winter_border_pines" && face == [0xf6, 0xf7, 0xf8, 0xf9],
            "HEADBUTT_TREE" => matches!(
                (bank, face),
                ("mn_winter_border_pines", [0xfa, 0xfb, 0xfc, 0xfd])
                    | ("mn_winter_border_pines_south", [0xf3, 0xf4, 0xf5, 0xf6])
            ),
            _ => false,
        }
    })
}

pub(super) fn accepts(bank: &str, block: u16, art: &[u8; 16], roles: &[String]) -> bool {
    if roles.len() != 4 || !mixed(bank, block) {
        return false;
    }
    if let Some(squares) = verge(bank, block) {
        return squares.into_iter().enumerate().all(|(q, square)| {
            let (role, drawing) = square.drawing();
            roles[q] == role && quadrant(art, q) == drawing
        });
    }
    match (bank, block) {
        ("mn_outdoor_winter_stairs" | "mn_winter_north_shore", 0x88) => {
            roles == ["WALL", "FLOOR", "FLOOR", "FLOOR"]
                && *art == [
                    0xf6, 0xf7, 0xe0, 0xe0, 0xf8, 0xf9, 0xe1, 0xe1,
                    0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
                ]
        }
        _ if trail_extension(bank, block) => trail_panel(bank, art, roles),
        // The fishing pier and both road bridges share the same decking.
        // Only the road bridge has blocked rails on the river half.
        ("mn_prairie_headwaters", _) => {
            let (edge, boards) = if block < 0xca {
                ("WATER", "FLOOR")
            } else {
                ("BRIDGE_NS_RAIL", "BRIDGE_NS_DECK")
            };
            if matches!(block, 0xc7 | 0xca) {
                roles == [edge, edge, boards, boards]
                    && art[..8] == [0x14; 8]
                    && art[8..12] == [0xd7; 4]
                    && art[12..] == [0xd3, 0xd4, 0xd5, 0xd6]
            } else {
                roles == [boards, boards, edge, edge]
                    && art[..4] == [0xdb, 0xdc, 0xdb, 0xdc]
                    && art[4..8] == [0xd9; 4]
                    && art[8..] == [0x14; 8]
            }
        }
        // The blue swash is part of the lake, including the wave on
        // entirely wet plots. A few pieces of sand share the same sheet.
        ("mn_r18_shore", _) => {
            roles.iter().enumerate().all(|(i, role)| {
                let face = quadrant(art, i);
                match role.as_str() {
                    "WATER" => face.iter().all(|&g| matches!(g, 0x14 | 0x60..=0x6d)),
                    "FLOOR" => matches!(face, [6, 6, 6, 6] | [0x6b, 6, 0x6c | 6, 6]),
                    _ => false,
                }
            })
        }
        ("mn_winter_border_pines", 0x4b) => {
            roles == ["FLOOR", "FLOOR", "WALL", "WALL"]
                && art[..8] == [0x48; 8]
                && quadrant(art, 2) == [0x4d; 4]
                && quadrant(art, 3) == [0xf6, 0xf7, 0xf8, 0xf9]
        }
        _ => route_geology::mixed_terrace(bank, block, art, roles),
    }
}

/// Resolve one glyph of an already verified mixed drawing.
pub(super) fn cell(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    x: usize,
    y: usize,
) -> (&'static str, u16, u8) {
    let q = (y / 2) * 2 + x / 2;
    let glyph = art[y * 4 + x];
    let cap = ("johto", 0x71, 0x3c);
    let wall = ("johto", 0x72, 0x4c);
    let lawn = ("johto", 2, 5);
    let path = ("johto", 1, 6);
    let tree = || ("johto", 0x3c + q as u16, TREE[(y % 2) * 2 + x % 2]);
    if let Some(squares) = verge(bank, block) {
        return match squares[q] {
            Verge::Pine => tree(),
            Verge::Path | Verge::LeftHop => path,
            Verge::Lawn | Verge::Prairie | Verge::DownHop => lawn,
            Verge::Grass => ("johto", 3, 4),
            Verge::Sapling => ("johto", [0x67, 0x5b, 0x63, 0x5f][q], glyph),
            Verge::SouthLip => if glyph == 5 { lawn } else { wall },
            Verge::WestLip => if glyph == 6 { path } else { ("mn_itasca_thaw", block, glyph) },
        };
    }
    match bank {
        "mn_outdoor_winter_stairs" | "mn_winter_north_shore" if block == 0x88 => {
            if q == 0 { (RIDGE_NOTICE, 2, 5) } else { lawn }
        }
        _ if trail_extension(bank, block) => match quadrant(art, q) {
            [0xfa, 0xfb, 0xfc, 0xfd] | [0xf3, 0xf4, 0xf5, 0xf6] => tree(),
            [0xf6, 0xf7, 0xf8, 0xf9] => (RIDGE_NOTICE, 2, 5),
            [6, 6, 6, 6] | [0x41, 0x41, 0x41, 0x41] => path,
            _ if matches!(glyph, 0xe3 | 0xfb) => ("johto", 3, 4),
            _ => lawn,
        },
        "mn_prairie_headwaters" if glyph == 0x14 => ("johto", 0x35, 0x14),
        "mn_prairie_headwaters" => ("mn_prairie_headwaters", block, glyph),
        "mn_r18_shore" => {
            if quadrant(art, q).contains(&6) { path } else { ("johto", 0x35, 0x14) }
        }
        "mn_outdoor_johto_stairs" if block == 0x8c => cap,
        "mn_outdoor_headwaters_stairs" if block == 0xb6 => {
            if q == 1 { cap } else { lawn }
        }
        "mn_outdoor_headwaters_stairs" if block == 0xa1 => match (q, glyph) {
            (1, _) => cap,
            (_, 3) => ("johto", 4, 3),
            _ => lawn,
        },
        "mn_outdoor_johto_stairs" => {
            if q == 0 { (RIDGE_NOTICE, 0x71, 0x3c) } else { cap }
        }
        "mn_winter_border_pines" => match q {
            0 | 1 => cap,
            2 => wall,
            _ => (RIDGE_NOTICE, 2, 5),
        },
        _ if block == 0xb5 => ("johto", 0x73, if q == 3 { 0x4c } else { glyph }),
        _ if q == 0 && quadrant(art, q) == NOTICE => {
            if block == 0xab { (RIDGE_NOTICE, 1, 6) } else { (RIDGE_NOTICE, 2, 5) }
        }
        _ if quadrant(art, q) == TREE => ("johto", 0x3c + q as u16, glyph),
        _ => match glyph {
            5 => lawn,
            6 => path,
            0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f => ("johto", 5, glyph),
            0x4b..=0x4d if y >= 2 => wall,
            _ => cap,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::accepts;
    use super::super::Drawing;

    #[test]
    fn mille_lacs_original_wave_and_open_water_stay_wet_and_trail_stays_dry() {
        // Native block 0x97: two upper FLOOR quadrants and two lower WATER
        // quadrants. The actual swash glyph is 0x63, plain water 0x14.
        let bank = "mn_r18_shore";
        let block = 0x97;
        let recipes: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/shore-watch-v01/route-terrain.json"
        )).expect("published Route 18 shore");
        let recipe = &recipes["metatiles"][1]; // second appended block, 0x97
        let art: [u8; 16] = serde_json::from_value(recipe["tiles"].clone()).unwrap();
        let roles: [String; 4] = serde_json::from_value(recipe["collision"].clone()).unwrap();
        assert_eq!(art, [
            6, 6, 6, 6, 6, 6, 6, 6,
            0x63, 0x63, 0x63, 0x63, 0x14, 0x14, 0x14, 0x14,
        ]);
        assert_eq!(roles, ["FLOOR", "FLOOR", "WATER", "WATER"].map(str::to_owned));
        assert!(accepts(bank, block, &art, &roles));

        let drawing = Drawing { tileset: bank, block, glyphs: art };
        for row in 0..4 {
            for col in 0..4 {
                let expected = if row < 2 {
                    ("johto", 1, 6)
                } else {
                    ("johto", 0x35, 0x14)
                };
                assert_eq!(drawing.cell(col, row), expected, "phase {col},{row}");
            }
        }

        let mut wrong_roles = roles.clone();
        wrong_roles[3] = "FLOOR".into();
        assert!(!accepts(bank, block, &art, &wrong_roles));
        wrong_roles = roles.clone();
        wrong_roles[1] = "WATER".into();
        assert!(!accepts(bank, block, &art, &wrong_roles));

        let mut wrong_art = art;
        wrong_art[10] = 0x6e; // outside the authenticated wet glyph family
        assert!(!accepts(bank, block, &wrong_art, &roles));
        wrong_art = art;
        wrong_art[6] = 0x63; // wet swash in a dry FLOOR quadrant
        assert!(!accepts(bank, block, &wrong_art, &roles));
    }
}
