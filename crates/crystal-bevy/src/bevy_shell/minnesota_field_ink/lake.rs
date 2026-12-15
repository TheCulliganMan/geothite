//! Long, broken strips of reflected sky on open water. The pack's moving
//! crest still catches light on every frame, with less contrast in the lee.

use super::{BattleTransitionTile, Color, Palette, WATER, landscape};

pub(super) const GLYPH: u8 = 0x14;

pub(super) fn native_water(tile: &BattleTransitionTile) -> bool {
    // Mixed sheets can override the first ink for the clock. Only the
    // standard day and night ramps share this drawing at the lake address.
    tile.palette[1..] == WATER[1..]
        || tile.palette[1..] == [[41, 41, 140], [24, 24, 82], [0, 0, 0]]
}

type Strokes = [&'static [u8; 32]; 8];

const SWELL: Strokes = [
    b"....................::::::......",
    b"...............::++****++::.....",
    b"...........::++::..------.......",
    b".......:::++..-----.............",
    b".....::..--..............::.....",
    b".............::::::.............",
    b".............------.............",
    b"................................",
];

const CHOP: Strokes = [
    b".........:::....................",
    b".....::+++::...........:::......",
    b"....::..---.......::++**++:.....",
    b"....-----......:::..-----.......",
    b".................---............",
    b".......:........................",
    b"....::++*++::..........:::......",
    b"......-------...................",
];

const LEE: Strokes = [
    b".........................:......",
    b"....................:::.........",
    b"...............:::...---........",
    b".........:::..------............",
    b".........----...................",
    b"...:::............:::...........",
    b".....-----........---...........",
    b"................................",
];

const GLITTER: Strokes = [
    b"...................::...........",
    b"...................---..........",
    b"......::.................:......",
    b"....:++**+:............:........",
    b".......---..:::++**++:..........",
    b".......:.........---............",
    b"......................::........",
    b"................................",
];

#[derive(Clone, Copy)]
pub(super) struct Ripples {
    strokes: &'static Strokes,
    left: usize,
    top: i32,
}

impl Ripples {
    pub(super) fn at([x, y]: [i32; 2]) -> Self {
        // Stagger each strip, then place its crest at a different height.
        // Euclidean division keeps the drawing continuous on negative borders.
        let band = y.div_euclid(2);
        let column = x + (landscape::variation(0, band) % 4) as i32;
        let choice = landscape::variation(column.div_euclid(4), band);
        let strokes = match choice % 5 {
            0 => &SWELL,
            1 => &CHOP,
            2 => &GLITTER,
            _ => &LEE,
        };
        Self {
            strokes,
            left: column.rem_euclid(4) as usize * 8,
            top: y.rem_euclid(2) * 8 - (choice / 5 % 9) as i32,
        }
    }

    pub(super) fn color(self, x: usize, y: usize, ink: u8, palette: &Palette) -> Color {
        let stroke = self
            .strokes
            .get((self.top + y as i32) as usize)
            .map_or(b'.', |line| line[self.left + x]);
        let moving = matches!(ink, 0 | 1);
        let (light, shade): (u16, u16) = match stroke {
            b'*' => (if moving { 16 } else { 11 }, 0),
            b'+' => (if moving { 13 } else { 7 }, 0),
            b':' => (if moving { 9 } else { 3 }, 0),
            b'-' => (if moving { 4 } else { 0 }, 2),
            _ => (0, 0),
        };
        std::array::from_fn(|i| {
            let sky = u16::from(palette[0][i]);
            let depth = u16::from(palette[2][i]);
            ((depth * (16 - light - shade) + sky * light + 8) / 16) as u8
        })
    }
}
