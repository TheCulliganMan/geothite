//! Small landmarks players can recognize from the Minnesota trail hints.
//! Their art shares a metatile with ordinary walking ground. Both views
//! must agree on every subtile before replacing that drawing.

/// Identity of the landmark in the authored clue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clue {
    /// A bent waterside sapling with bright roots.
    Sapling,
    /// Two dropped cones in a patch of needles.
    Cones,
    /// A quartz vein cutting through ironstone.
    Seam,
    /// A discarded dressing on a strip of bark.
    Bandage,
    /// The mooring ring and its slack line.
    Ring,
    /// A capstone balanced on a glacial stone.
    Balance,
    /// The lone fir above the ice.
    Fir,
    /// A pile of stones in the Tamarack maze.
    Cairn,
}

/// One original 32-pixel drawing, addressed in its own map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Site {
    /// Name of the owning map, including at a connection.
    pub map: &'static str,
    sheet: &'static str,
    /// Northwest corner in eight-pixel cells.
    pub start: [i32; 2],
    /// Landmark shown at this site.
    pub kind: Clue,
    block: u16,
    glyphs: [u8; 16],
    /// Movement roles, ordered northwest to southeast.
    pub roles: [&'static str; 4],
}

impl Site {
    /// Return the exact native drawing for this subtile. Other uses of the
    /// same sheet or metatile elsewhere in the forest stay untouched.
    pub fn at(
        map: &str,
        bank: &str,
        [x, z]: [i32; 2],
        block: u16,
        glyph: u16,
    ) -> Option<Self> {
        if !matches!(block, 0x47 | 0x53 | 0x8e | 0x8f | 0x90 | 0x93 | 0xb7 | 0xed) {
            return None;
        }
        let offset = (z.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        SITES.iter().find(|site| {
            site.block == block
                && site.start == [x & !3, z & !3]
                && site.map == map
                && site.sheet == bank
                && u16::from(site.glyphs[offset]) == glyph
        }).copied()
    }
}

const SITES: &[Site] = &[
    Site {
        map: "MnR07C00R01",
        sheet: "mn_headwaters",
        start: [48, 48],
        kind: Clue::Sapling,
        block: 0x8f,
        glyphs: [
            0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
            0xc0, 0x1f, 0x05, 0x05, 0xc1, 0xc2, 0x05, 0x05,
        ],
        roles: ["FLOOR", "FLOOR", "HEADBUTT_TREE", "FLOOR"],
    },
    Site {
        map: "MnR08C00R01",
        sheet: "mn_headwaters_thaw",
        start: [68, 84],
        kind: Clue::Cones,
        block: 0xb7,
        glyphs: [
            0x05, 0x05, 0xc4, 0xc5, 0x05, 0x05, 0xc6, 0xc7,
            0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
        ],
        roles: ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
    },
    Site {
        map: "MnR09C01R00",
        sheet: "mn_winter_iron_range",
        start: [60, 36],
        kind: Clue::Seam,
        block: 0x90,
        glyphs: [
            0x2b, 0x2c, 0xc4, 0x2d, 0x3b, 0x3c, 0xc5, 0x3d,
            0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d,
        ],
        roles: ["WALL", "WALL", "WALL", "WALL"],
    },
    Site {
        map: "MnR09C01R01",
        sheet: "mn_winter_iron_range",
        start: [108, 16],
        kind: Clue::Seam,
        block: 0x90,
        glyphs: [
            0x2b, 0x2c, 0xc4, 0x2d, 0x3b, 0x3c, 0xc5, 0x3d,
            0x3b, 0x3c, 0x3c, 0x3d, 0x4b, 0x4c, 0x4c, 0x4d,
        ],
        roles: ["WALL", "WALL", "WALL", "WALL"],
    },
    Site {
        map: "MnR10C01R00",
        sheet: "mn_iron_descent_thaw",
        start: [44, 28],
        kind: Clue::Bandage,
        block: 0xed,
        glyphs: [
            0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
            0xc4, 0xc5, 0x05, 0x05, 0xc6, 0xc7, 0xc8, 0x05,
        ],
        roles: ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
    },
    Site {
        map: "MnR11C00R02",
        sheet: "mn_north_shore",
        start: [100, 36],
        kind: Clue::Ring,
        block: 0x93,
        glyphs: [
            0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c,
            0xc8, 0xc9, 0xc4, 0xc5, 0x35, 0xca, 0xc6, 0xc7,
        ],
        roles: ["FLOOR", "FLOOR", "FLOOR", "WALL"],
    },
    Site {
        map: "MnR13C00R00",
        sheet: "mn_outdoor_winter_stairs",
        start: [76, 64],
        kind: Clue::Balance,
        block: 0x8e,
        glyphs: [
            0xc0, 0xc1, 0xe0, 0xe0, 0xc2, 0xc3, 0xe1, 0xe1,
            0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
        ],
        roles: ["WALL", "FLOOR", "FLOOR", "FLOOR"],
    },
    Site {
        map: "MnR17C00R01",
        sheet: "mn_winter_border_pines",
        start: [48, 4],
        kind: Clue::Fir,
        block: 0x47,
        glyphs: [
            0xe0, 0xe1, 0xfa, 0xfb, 0xe1, 0xe0, 0xfc, 0xfd,
            0xe0, 0xe1, 0xe1, 0xe1, 0xe2, 0xe1, 0xe1, 0xe0,
        ],
        roles: ["FLOOR", "HEADBUTT_TREE", "FLOOR", "FLOOR"],
    },
    Site {
        map: "MnR17C00R01",
        sheet: "mn_winter_border_pines",
        start: [104, 72],
        kind: Clue::Cairn,
        block: 0x53,
        glyphs: [
            0xdb, 0xda, 0xd3, 0xd2, 0xd9, 0xd8, 0xbd, 0xbc,
            0xd7, 0xd6, 0xbb, 0xba, 0xd5, 0xd4, 0xb9, 0xb8,
        ],
        roles: ["WALL", "WALL", "WALL", "WALL"],
    },
];
