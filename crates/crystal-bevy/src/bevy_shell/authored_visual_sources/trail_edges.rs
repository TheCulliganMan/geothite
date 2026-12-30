//! One movement square can contain a notice or a tree inside a larger
//! cliff drawing. Match the complete original panel before splitting its
//! floor, wall and foliage. Keep the native lettering and collision.

use crystal_render_api::RIDGE_NOTICE;

use super::{Drawing, Sheet};
use crate::bevy_shell::route_geology::{self, NOTICE, TREE, quadrant};

/// Match the short trees on the headwaters islands. Their original bank
/// uses a separate snow drawing, including in July. Each crown occupies a
/// single movement square, with the cuttable sapling retaining its own art.
pub(super) fn island_grove(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    roles: &[String],
    native: &Sheet<'_>,
) -> Option<Drawing<'static>> {
    if roles.len() != 4 || !art.contains(&0xe6) {
        return None;
    }
    let donor = match (bank, block) {
        (
            "mn_winter_headwaters" | "mn_winter_headwaters_stairs" | "mn_winter_itasca_trail",
            0x3c..=0x3f | 0x5b..=0x67,
        ) => block,
        // A meadow over two short crowns. The same address on the
        // summer sheet holds a shoreline, so use the actual tree pair.
        ("mn_winter_headwaters_stairs", 0x8a)
            if art[..8] == [0xe0, 0xe1, 0xe0, 0xe0, 0xe1, 0xe0, 0xe1, 0xe1] => 0x65,
        _ => return None,
    };
    let glyphs = *native.layout.get(usize::from(donor))?;
    for (q, role) in roles.iter().enumerate() {
        let expected = match (role.as_str(), quadrant(art, q)) {
            ("HEADBUTT_TREE", [0xe6, 0xe7, 0xea, 0xeb]) => TREE,
            ("CUT_TREE", [0xec, 0xed, 0xee, 0xef]) => [0x13, 0x15, 0x45, 0x1d],
            ("FLOOR", [0xe4, 0xe4, 0xe4, 0xe4]) => [5; 4],
            ("FLOOR", _) if block == 0x8a && q < 2 => [5; 4],
            _ => return None,
        };
        if quadrant(&glyphs, q) != expected {
            return None;
        }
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

pub(super) fn mixed(bank: &str, block: u16) -> bool {
    matches!(
        (bank, block),
        ("mn_r18_shore", 0x96..=0x9c | 0xa0 | 0xa2 | 0xa3 | 0xa5 | 0xa6 | 0xa9..=0xac | 0xd4..=0xd8)
            | ("mn_prairie_headwaters", 0xc7 | 0xc8 | 0xca | 0xcb)
            | ("mn_outdoor_johto_stairs", 0x82 | 0x8c)
            | ("mn_winter_headwaters_stairs", 0x89)
            | ("mn_winter_border_pines", 0x4b)
            | ("mn_outdoor_headwaters_stairs", 0x9e | 0x9f | 0xa1 | 0xa7..=0xc3)
    ) || trail_extension(bank, block)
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
    match (bank, block) {
        _ if trail_extension(bank, block) => trail_panel(bank, art, roles),
        // The path out of Brainerd weaves through five short pine
        // drawings. Each mask runs NW, NE, SW, SE from the low bit.
        ("mn_r18_shore", 0xd4..=0xd8) => {
            let paths = [0b1100, 0b0100, 0b1101, 0b0101, 0b0001][usize::from(block - 0xd4)];
            (0..4).all(|q| {
                let path = paths & (1 << q) != 0;
                let (role, drawing) = if path {
                    ("FLOOR", [6; 4])
                } else {
                    ("WALL", [0x1e, 0x1f, 0x2e, 0x2f])
                };
                roles[q] == role && quadrant(art, q) == drawing
            })
        }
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
    match bank {
        _ if trail_extension(bank, block) => match quadrant(art, q) {
            [0xfa, 0xfb, 0xfc, 0xfd] | [0xf3, 0xf4, 0xf5, 0xf6] => tree(),
            [0xf6, 0xf7, 0xf8, 0xf9] => (RIDGE_NOTICE, 2, 5),
            [6, 6, 6, 6] | [0x41, 0x41, 0x41, 0x41] => path,
            _ if matches!(glyph, 0xe3 | 0xfb) => ("johto", 3, 4),
            _ => lawn,
        },
        "mn_r18_shore" if matches!(block, 0xd4..=0xd8) => {
            if glyph == 6 { path } else { tree() }
        }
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
