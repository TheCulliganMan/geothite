//! Split a verified regional cliff drawing into its existing upper walk,
//! blocking cheek and two-cell stair lane. A tread stays on its original
//! quadrant, even when the stair is in the northern half of the block.

use crystal_render_api::RIDGE_TREAD;

#[derive(Clone, Copy)]
pub(super) enum Plan {
    Right,
    Left,
    EastWall,
    LowerEast,
    PathExit,
    RockExit,
    Apron,
}

impl Plan {
    pub(super) fn allows(self, roles: &[String]) -> bool {
        let expected = match self {
            Self::Right => ["FLOOR", "FLOOR", "WALL", "FLOOR"],
            Self::Left => ["FLOOR", "FLOOR", "FLOOR", "WALL"],
            Self::EastWall | Self::LowerEast => ["FLOOR", "WALL", "FLOOR", "WALL"],
            Self::PathExit | Self::RockExit => ["WALL", "FLOOR", "FLOOR", "FLOOR"],
            Self::Apron => ["WALL", "WALL", "FLOOR", "FLOOR"],
        };
        roles == expected
    }

    pub(super) fn cell(
        self,
        block: u16,
        x: usize,
        y: usize,
        glyph: u8,
    ) -> (&'static str, u16, u8) {
        let front = y >= 2;
        let right = x >= 2;
        let step = (RIDGE_TREAD, block, glyph);
        let cap = ("johto", 0x71, 0x3c);
        let path = ("johto", 1, 6);
        match self {
            Self::Right | Self::Left => {
                if !front {
                    cap
                } else if matches!(self, Self::Right) == right {
                    step
                } else {
                    ("johto", 0x72, 0x4c)
                }
            }
            Self::EastWall | Self::LowerEast => {
                if right {
                    ("johto", 0x69, 0x3d)
                } else if matches!(self, Self::EastWall) == front {
                    step
                } else {
                    cap
                }
            }
            Self::PathExit | Self::RockExit | Self::Apron => {
                if !front && right && !matches!(self, Self::Apron) {
                    step
                } else if front && !matches!(self, Self::RockExit) {
                    path
                } else {
                    cap
                }
            }
        }
    }
}

/// A matching pair of stair pixels outside the original stone frame
/// cannot turn a roof, a sign or ordinary paving into a flight.
pub(super) fn plan(bank: &str, block: u16, art: &[u8; 16]) -> Option<Plan> {
    use Plan::{Apron, EastWall, Left, LowerEast, PathExit, Right, RockExit};

    let front = |top, stones, a, b, side| {
        let row = if matches!(side, Right) { [stones, stones, a, b] } else { [a, b, stones, stones] };
        (art[..8] == [top; 8] && art[8..12] == row && art[12..] == row).then_some(side)
    };
    let flank = |a, b, corner, wall, last| {
        (art[..8] == [0x3c, 0x3c, 0x3d, 0x3d, 0x3c, 0x3c, 0x3d, 0x3d]
            && art[8..] == [a, b, wall, corner, a, b, last, wall])
            .then_some(EastWall)
    };
    match (bank, block) {
        ("mn_outdoor_johto_stairs", 0x80) => front(0x3c, 0x4c, 0x21, 0x30, Right),
        ("mn_outdoor_headwaters_stairs" | "mn_winter_headwaters_stairs", 0x86) => {
            front(0x3c, 0x4c, 0x5b, 0x9d, Right)
        }
        ("mn_outdoor_headwaters_stairs" | "mn_winter_headwaters_stairs", 0x87 | 0x88)
            if art[..8] == [0x4c, 0x4c, 0x5b, 0x9d, 0x4c, 0x4c, 0x5b, 0x9d] =>
        {
            let paved = block == 0x87;
            (art[8..] == [if paved { 6 } else { 0x3c }; 8])
                .then_some(if paved { PathExit } else { RockExit })
        }
        ("mn_boundary_safari", 0x84) => front(0x3c, 0xc0, 0xc1, 0xc2, Right),
        ("mn_winter_iron_range", 0x85) => front(0x3c, 0x9d, 0x9e, 0x9f, Right),
        ("mn_winter_iron_range", 0x86) => front(0x3c, 0x9d, 0x9e, 0x9f, Left),
        ("mn_winter_iron_range", 0x87) => flank(0x9e, 0x9f, 0xc0, 0xc1, 0x9d),
        ("mn_winter_iron_range", 0x89)
            if art[..8] == [0x9e, 0x9f, 0x3d, 0x3d, 0x9e, 0x9f, 0x3d, 0x3d]
                && art[8..] == [0x3c, 0x3c, 0x4d, 0x4d, 0x48, 0x3c, 0x4c, 0x4d] => Some(LowerEast),
        ("mn_winter_iron_range", 0x8c | 0x8d) if art[8..] == [6; 8] => {
            let stone = if block == 0x8c {
                [6, 0x3b, 0x4b, 0x4c, 6, 0x4b, 0x4c, 0x4c]
            } else {
                [0x4c, 0x4d, 0x3d, 6, 0x4c, 0x4c, 0x4d, 6]
            };
            (art[..8] == stone).then_some(Apron)
        }
        ("mn_iron_descent_thaw", 0x80 | 0x82 | 0xca) => front(0x3c, 0x21, 0x30, 0x35, Right),
        ("mn_iron_descent_thaw", 0xa6) => front(0xf1, 0xf4, 0x61, 0x62, Right),
        ("mn_north_shore", 0x81) => front(0x3c, 0x30, 0x35, 0x5b, Right),
        ("mn_north_shore", 0x82) => front(0x3c, 0x30, 0x35, 0x5b, Left),
        ("mn_north_shore", 0x83) => flank(0x9f, 0xc0, 0x9e, 0xc1, 0xc2),
        ("mn_north_shore", 0x87)
            if art[..8] == [0x3c; 8]
                && art[8..] == [0x35, 0x5b, 0xc4, 0xc5, 0x35, 0x5b, 0xc6, 0xc7] => Some(Left),
        ("mn_outdoor_winter_stairs", 0x8c) => front(0x3c, 0x4c, 0x35, 0x5b, Right),
        ("mn_winter_bemidji", 0x84) => front(0x3c, 0x4c, 0x81, 0x5b, Right),
        ("mn_duluth_expanded", 0x8d) => front(0x3c, 0xa4, 0xa5, 0xa6, Right),
        ("mn_duluth_expanded", 0x8e) => front(0x3c, 0xa4, 0xa5, 0xa6, Left),
        ("mn_duluth_expanded", 0x8f) => flank(0xa5, 0xa6, 0xa8, 0xa7, 0xa4),
        ("mn_duluth_expanded", 0x90)
            if art[..8] == [0xa4, 0xa4, 0xa5, 0xa6, 0xa4, 0xa4, 0xa5, 0xa6]
                && art[8..] == [0x3c; 8] => Some(RockExit),
        _ => None,
    }
}
