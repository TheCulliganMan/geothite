//! Regional redraws of high, traversable stone. Ordinary repacked rock
//! already matches by pixel identity. Only these redrawn shapes need an
//! explicit projection. Keep the native collision, map art and warp.

use super::super::super::route_geology::{self, iron};
use super::{Drawing, Sheet};

pub(super) enum Face {
    Buttress,
    Crest,
    Corner,
    Wall,
    Mouth,
    Drop,
    LowDrop,
}

impl Face {
    pub(super) fn drawing(self, roles: &[String], donor: &Sheet<'_>) -> Option<Drawing<'static>> {
        let (block, expected) = match self {
            Self::Buttress => (0x0a, ["WALL"; 4]),
            Self::Crest => (0x71, ["FLOOR"; 4]),
            Self::Corner => (0x6e, ["FLOOR", "FLOOR", "WALL", "FLOOR"]),
            Self::Wall => (0x72, ["FLOOR", "FLOOR", "WALL", "WALL"]),
            Self::Mouth => (0x73, ["FLOOR", "FLOOR", "CAVE", "WALL"]),
            Self::Drop => (0x72, ["HOP_DOWN", "HOP_DOWN", "WALL", "WALL"]),
            Self::LowDrop => (0x72, ["FLOOR", "FLOOR", "HOP_DOWN", "HOP_DOWN"]),
        };
        if roles != expected {
            return None;
        }
        let glyphs = *donor.layout.get(usize::from(block))?;
        let top = if block == 0x0a {
            [0x2b, 0x2c, 0x2c, 0x2d, 0x3b, 0x3c, 0x3c, 0x3d]
        } else {
            [0x3c; 8]
        };
        let face = match block {
            0x0a => [0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d],
            0x71 => [0x3c; 8],
            0x6e => [0x4c, 0x4c, 0x3c, 0x3c, 0x4c, 0x3b, 0x3c, 0x3c],
            0x72 => [0x4c; 8],
            0x73 => [0x46, 0x47, 0x4c, 0x4c, 0x56, 0x57, 0x4c, 0x4c],
            _ => return None,
        };
        (glyphs[..8] == top && glyphs[8..] == face).then_some(Drawing {
            tileset: "johto",
            block,
            glyphs,
        })
    }
}

fn weathered(bank: &str, block: u16, art: &[u8; 16]) -> bool {
    // The two lake districts also scatter the same three patches on
    // ordinary caps. Their 2D painter uses a different set of materials.
    let lake = matches!(
        (bank, block),
        ("mn_outdoor_headwaters_stairs", 0xf7 | 0xf8 | 0xfb)
            | ("mn_winter_headwaters_stairs", 0xab | 0xad | 0xaf)
    );
    if !lake && !route_geology::scree(bank, block) {
        return false;
    }
    let (base, chips) = match bank {
        "mn_winter_iron_range" => (0x61, [0x60, 0x2f]),
        "mn_winter_tamarack" => (0x61, [0x60, 0x35]),
        "mn_outdoor_winter_stairs" => (0x68, [0x67, 0x66]),
        "mn_outdoor_headwaters_stairs" => (0x67, [0x66, 0x65]),
        "mn_winter_headwaters_stairs" => (0x79, [0x78, 0x77]),
        "mn_outdoor_johto_stairs" => (0x79, [0x79; 2]),
        "mn_winter_north_shore" => (0x60, [0x60; 2]),
        "mn_north_shore" => (0x21, [0x21; 2]),
        _ => return false,
    };
    // Two variants expose two corners, the third exposes three. Match
    // both the corner positions and every chip in the underlying gravel.
    let mut expected = [base; 16];
    let spots = if art[0] == 0x3c {
        expected[0] = 0x3c;
        expected[14] = 0x3c;
        [2, 9]
    } else if art[1] == 0x3c {
        expected[1] = 0x3c;
        expected[10] = 0x3c;
        [12, 7]
    } else {
        expected[2] = 0x3c;
        expected[8] = 0x3c;
        expected[15] = 0x3c;
        [5, 11]
    };
    expected[spots[0]] = chips[0];
    expected[spots[1]] = chips[1];
    art == &expected
}

/// A lake margin can bend out one glyph into open water. Keep the small
/// projection in the silhouette and the animated water in the other cells.
pub(super) fn lake_margin(
    bank: &str,
    block: u16,
    art: &[u8; 16],
    roles: &[String],
) -> Option<Drawing<'static>> {
    if !matches!(
        (bank, block),
        ("mn_winter_iron_range", 0xb5..=0xba)
            | ("mn_winter_tamarack", 0xab..=0xaf | 0xb2)
            | ("mn_north_shore", 0xec..=0xef | 0xf3 | 0xf4)
            | ("mn_winter_north_shore", 0xae | 0xb0 | 0xb2 | 0xb4 | 0xb7)
            | ("mn_outdoor_winter_stairs", 0xa7..=0xab)
            | ("mn_outdoor_johto_stairs", 0xc0..=0xc5)
            | ("mn_outdoor_headwaters_stairs", 0xf6 | 0xf9 | 0xfa | 0xfc..=0xfe)
            | ("mn_winter_headwaters_stairs", 0xa7..=0xaa | 0xac | 0xae)
    ) || roles != ["WATER"; 4] {
        return None;
    }
    let tip = art.iter().position(|&g| g == 0x3c)?;
    let (edge, start, step, side, inset) = match tip {
        i @ (4 | 8) => (0x58, 0, 4, 0x3d, i + 1),
        i @ (7 | 11) => (0x59, 3, 4, 0x3b, i - 1),
        i @ (1 | 2) => (0x76, 0, 1, 0x4c, i + 4),
        _ => return None,
    };
    let mut expected = [0x14; 16];
    for k in 0..4 {
        let i = start + k * step;
        expected[i] = if i == tip { 0x3c } else { side };
    }
    expected[inset] = side;
    (art == &expected).then_some(Drawing { tileset: "johto", block: edge, glyphs: *art })
}

pub(super) fn surface(bank: &str, block: u16, art: &[u8; 16]) -> Option<Face> {
    if weathered(bank, block, art) {
        return Some(Face::Crest);
    }
    // The Iron Range mine occupies two adjacent blocks. Its left cheek
    // belongs to the wall. Only the right block contains the warp.
    let high = |top, lip| art[..12] == [top; 12] && art[12..] == [lip; 4];
    match (bank, block) {
        // The two short west abutments below Knife River and Stoney Point
        // have an inset crown, but every quadrant is solid rock.
        ("mn_north_shore", 0x88)
            if art[..4] == [0x3b, 0x3b, 0x3d, 0x3d]
                && art[4..8] == art[..4]
                && art[8..] == [0x3b, 0x4b, 0x4d, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d] =>
        {
            Some(Face::Buttress)
        }
        ("mn_winter_iron_range", 0x8e) if art == &iron::SUPPORT => Some(Face::Wall),
        ("mn_winter_iron_range", 0x8f) if art == &iron::MOUTH => Some(Face::Mouth),
        ("mn_outdoor_johto_stairs", 0x81) | ("mn_outdoor_winter_stairs", 0x8d)
            if high(0x3c, 0x4c) => Some(Face::Drop),
        ("mn_iron_descent_thaw", 0xd7) if high(0xf1, 0x4c) => Some(Face::Drop),
        ("mn_iron_descent_thaw", 0xe6) if high(0xf1, 0x4c) => Some(Face::LowDrop),
        ("mn_winter_gunflint", 0x4a)
            if art[..8] == [0x48; 8]
                && art[8..] == [0x4d, 0x4d, 0x48, 0x48, 0x4d, 0x4d, 0x48, 0x48] =>
        {
            Some(Face::Corner)
        }
        ("mn_winter_gunflint", 0x4d) if art[..8] == [5; 8] && art[8..] == [0x4d; 8] => {
            Some(Face::Drop)
        }
        _ => None,
    }
}
