//! Rochester household layouts shared by classic and dimensional scenery.
//! Measure furniture against the installed pack in movement squares.

/// Which household's furnishings belong to a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Household {
    /// Two packed lunches.
    Clerk,
    /// Resting trainer and visiting friend.
    Patient,
    /// Family cycle workshop.
    Bike,
    /// Photographer and portrait sitter.
    Camera,
    /// Night nurse's breakfast room.
    Tea,
}

/// An exact source footprint plus the textile placement in native pixels.
pub struct Home {
    /// Stable map name.
    pub map: &'static str,
    /// Reused tile bank, independent of the building's address.
    pub bank: &'static str,
    /// Pack metatiles in row order.
    pub blocks: &'static [u16],
    /// Wall, fixtures, walkable floor (.) and exits (E), one byte per square.
    pub rows: [&'static str; 8],
    /// Room identity for furniture and palette selection.
    pub household: Household,
    /// Left, top, width and height of the carpet.
    pub carpet: [i32; 4],
}

const WEST_HOUSES: &[u16] = &[
    0x02, 0x08, 0x14, 0x40, 0x1a, 0x1b, 0x1c, 0x20, 0x41, 0x42, 0x18, 0x19, 0x43, 0x44, 0x45, 0x46,
    0x47, 0x21, 0x22, 0x48,
];

impl Home {
    /// The rear architecture, working appliances and doorway retain their
    /// native models. All other squares get furniture or a flush floor.
    pub fn relief(&self, x: usize, y: usize) -> Option<u8> {
        let token = *self.rows.get(y)?.as_bytes().get(x)?;
        match token {
            _ if y == 0 => None,
            b'E' | b'R' | b'T' => None,
            b'.' => Some(b'f'),
            _ => Some(b'D'),
        }
    }
}

/// The five residential destinations on Rochester's street map.
pub const HOMES: &[Home] = &[
    Home {
        map: "MnRochesterClerkHouse",
        bank: "mn_home_traditional_house_rochesterclerkhouse",
        blocks: WEST_HOUSES,
        rows: [
            "##########",
            "SS......BB",
            "........##",
            ".##.....BB",
            "..........",
            "..........",
            "..........",
            ".....EE...",
        ],
        household: Household::Clerk,
        carpet: [52, 38, 65, 48],
    },
    Home {
        map: "MnRochesterPatientHouse",
        bank: "mn_home_traditional_house_rochesterpatienthouse",
        blocks: WEST_HOUSES,
        rows: [
            "##########",
            "SS......BB",
            "........##",
            ".##.....BB",
            ".#........",
            "..........",
            "..........",
            ".....EE...",
        ],
        household: Household::Patient,
        carpet: [53, 40, 64, 52],
    },
    Home {
        map: "MnRochesterBikeHouse",
        bank: "mn_home_house_minneapoliscouriersdesk",
        blocks: &[
            0x04, 0x1e, 0x05, 0x1d, 0x04, 0x04, 0x42, 0x44, 0x44, 0x01, 0x02, 0x07, 0x06, 0x0f,
            0x44, 0x0c, 0x0d, 0x44, 0x06, 0x0b, 0x44, 0x44, 0x44, 0x44,
        ],
        rows: [
            "###M#W######",
            "BBT....RBBBB",
            "...........#",
            ".......##..#",
            "#......##...",
            "#...........",
            "#...........",
            "#.EE........",
        ],
        household: Household::Bike,
        carpet: [33, 46, 64, 46],
    },
    Home {
        map: "MnRochesterCameraHouse",
        bank: "mn_home_house_minneapolisbookbinder",
        blocks: &[
            0x04, 0x05, 0x05, 0x1a, 0x41, 0x45, 0x0f, 0x07, 0x43, 0x2d, 0x45, 0x07, 0x06, 0x0b,
            0x47, 0x07,
        ],
        rows: [
            "###W#W##", "BB....BB", "##.....#", "BB.....#", "..##...#", ".......#", "#......#",
            "#.EE...#",
        ],
        household: Household::Camera,
        carpet: [34, 31, 62, 54],
    },
    Home {
        map: "MnRochesterTeaHouse",
        bank: "mn_home_house_minneapolisrivernaturalist",
        blocks: &[
            0x04, 0x05, 0x29, 0x04, 0x30, 0x41, 0x42, 0x1f, 0x0f, 0x42, 0x2c, 0x31, 0x06, 0x0b,
            0x44, 0x07,
        ],
        rows: [
            "###W####", "BB....BB", "#.....##", "#.....##", "....##.#", "....##.#", "#......#",
            "#.EE...#",
        ],
        household: Household::Tea,
        carpet: [24, 51, 68, 50],
    },
];
