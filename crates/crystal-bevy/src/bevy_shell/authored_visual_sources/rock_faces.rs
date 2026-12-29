//! Regional redraws of high, traversable stone. Ordinary repacked rock
//! already matches by pixel identity. Only these redrawn shapes need an
//! explicit projection. Keep the native collision, map art and warp.

use super::super::super::route_geology;
use super::{Drawing, Sheet};

pub(super) enum Face {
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
        let face = match block {
            0x71 => [0x3c; 8],
            0x6e => [0x4c, 0x4c, 0x3c, 0x3c, 0x4c, 0x3b, 0x3c, 0x3c],
            0x72 => [0x4c; 8],
            0x73 => [0x46, 0x47, 0x4c, 0x4c, 0x56, 0x57, 0x4c, 0x4c],
            _ => return None,
        };
        (glyphs[..8] == [0x3c; 8] && glyphs[8..] == face).then_some(Drawing {
            tileset: "johto",
            block,
            glyphs,
        })
    }
}

fn weathered(bank: &str, block: u16, art: &[u8; 16]) -> bool {
    if !route_geology::scree(bank, block) {
        return false;
    }
    // Gravel, three exposed corners and (on some sheets) two smaller chips.
    let (base, chips): (u8, &[u8]) = match bank {
        "mn_winter_iron_range" => (0x61, &[0x60, 0x2f]),
        "mn_winter_tamarack" => (0x61, &[0x60, 0x35]),
        "mn_outdoor_winter_stairs" => (0x68, &[0x67, 0x66]),
        "mn_outdoor_johto_stairs" => (0x79, &[]),
        "mn_winter_north_shore" => (0x60, &[]),
        "mn_north_shore" => (0x21, &[]),
        _ => return false,
    };
    let count = |glyph| art.iter().filter(|&&g| g == glyph).count();
    count(0x3c) == 3 && count(base) == 13 - chips.len() && chips.iter().all(|&v| count(v) == 1)
}

pub(super) fn surface(bank: &str, block: u16, art: &[u8; 16]) -> Option<Face> {
    if weathered(bank, block, art) {
        return Some(Face::Crest);
    }
    // The Iron Range mine occupies two adjacent blocks. Its left cheek
    // belongs to the wall. Only the right block contains the warp.
    let high = |top, lip| art[..12] == [top; 12] && art[12..] == [lip; 4];
    match (bank, block) {
        ("mn_winter_iron_range", 0x8e)
            if art[..7] == [0x3c; 7]
                && art[7..] == [0xf3, 0x4c, 0x4c, 0x4c, 0x44, 0x4c, 0x4c, 0x4c, 0x44] =>
        {
            Some(Face::Wall)
        }
        ("mn_winter_iron_range", 0x8f)
            if art[..8] == [0x3c, 0x3c, 0x3c, 0x3c, 0xf4, 0xf4, 0xf4, 0xf5]
                && art[8..] == [0xf6, 0xf7, 0x44, 0x4c, 0xf9, 0xfa, 0x44, 0x4c] =>
        {
            Some(Face::Mouth)
        }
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
