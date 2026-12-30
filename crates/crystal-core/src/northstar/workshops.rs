//! The workshops use the same private floor sheet. Every table
//! occupies four movement squares, with two clear lanes at the entry.

/// Source dimensions and event addresses shared by the map and both views.
pub struct Workshop {
    /// Indoor map name.
    pub room: &'static str,
    /// Indoor map constant used in the outdoor warp table.
    pub constant: &'static str,
    /// Exterior map name.
    pub city: &'static str,
    /// Northwest movement square of the lot.
    pub corner: (u16, u16),
    /// Number of two-square metatiles in each row of the facade.
    pub columns: usize,
    /// Exterior door in movement squares.
    pub door: (u16, u16),
    /// Complete exterior block drawing, north to south.
    pub front: &'static [u16],
    /// Six by four metatiles in the room behind the door.
    pub floor: &'static [u16; 24],
}

/// Private sheet used by the workshops, including their double exit carpet.
pub const BANK: &str = "mn_home_house_minneapolisboathouse";

/// Western square and event label for a two-square display on the north wall.
/// Players can examine either side from the clear row immediately below it.
pub fn display(map: &str) -> Option<(u16, &'static str)> {
    Some(match map {
        "MnMinneapolisSodaWorks" => (8, "MnGlassTank"),
        "MnMinneapolisLampRepair" => (2, "MnLampStar"),
        "MnMinneapolisFlourMill" => (6, "MnMillHopper"),
        "MnDuluthRiggingLoft" => (8, "MnHelmRope"),
        "MnRochesterChimeRoom" => (2, "MnClockWeights"),
        "MnR01NelsonPress" => (2, "MnAppleScale"),
        "MnMinneapolisFoundDesk" => (8, "MnWallCoats"),
        "MnMinneapolisHatShop" => (4, "MnHatMirror"),
        _ => return None,
    })
}

/// Footprint in movement squares of a walkable design set into an aisle.
pub struct Inlay {
    /// Name shared by the carved piece and its 16-pixel drawings.
    pub name: &'static str,
    /// Leftmost movement square, counting from the west wall.
    pub x: usize,
    /// Top movement square, counting from the north wall.
    pub y: usize,
    /// Width in movement squares.
    pub width: usize,
    /// Height in movement squares.
    pub height: usize,
}

/// Places an inlay between the furniture and the clear approach to the exit.
pub fn inlay(map: &str) -> Option<Inlay> {
    let (name, x, y, width) = match map {
        "MnMinneapolisSodaWorks" => ("Bubbles", 3, 3, 3),
        "MnDuluthRiggingLoft" => ("Windrose", 1, 3, 3),
        "MnRochesterChimeRoom" => ("HourRing", 6, 4, 3),
        "MnMinneapolisPianoFlat" => ("FanWeave", 2, 3, 4),
        _ => return None,
    };
    Some(Inlay { name, x, y, width, height: 3 })
}

/// Whether the installed map still has its complete workshop floor and furniture.
pub fn matches_room(map: &str, bank: &str, width: usize, blocks: &[u16]) -> bool {
    bank == BANK && width == 6
        && WORKSHOPS.iter().any(|shop| shop.room == map && shop.floor == blocks)
}

/// Public rooms, in save order. Append new workshops after the installed ones.
#[rustfmt::skip]
pub const WORKSHOPS: &[Workshop] = &[
    Workshop {
        room: "MnMinneapolisSodaWorks",
        constant: "MN_MINNEAPOLIS_SODA_WORKS",
        city: "MnMinneapolis",
        corner: (42, 40),
        columns: 2,
        door: (44, 43),
        front: &[0xc6, 0xc7, 0xd5, 0xd6],
        floor: &[
            0x04, 0x04, 0x05, 0x05, 0x04, 0x04,
            0x06, 0x44, 0x44, 0x01, 0x02, 0x07,
            0x06, 0x0f, 0x44, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisLampRepair",
        constant: "MN_MINNEAPOLIS_LAMP_REPAIR",
        city: "MnMinneapolis",
        corner: (54, 40),
        columns: 2,
        door: (56, 43),
        front: &[0xc6, 0xc7, 0xd5, 0xd6],
        floor: &[
            0x04, 0x04, 0x04, 0x05, 0x05, 0x04,
            0x06, 0x01, 0x02, 0x44, 0x44, 0x07,
            0x06, 0x0c, 0x0d, 0x44, 0x0f, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisFlourMill",
        constant: "MN_MINNEAPOLIS_FLOUR_MILL",
        city: "MnMinneapolis",
        corner: (42, 28),
        columns: 3,
        door: (46, 35),
        front: &[
            0xc0, 0xc1, 0xc2,
            0xc3, 0xc4, 0xc5,
            0xc3, 0xc4, 0xc5,
            0xcf, 0xd5, 0xd6,
        ],
        floor: &[
            0x04, 0x05, 0x05, 0x04, 0x04, 0x04,
            0x01, 0x02, 0x44, 0x01, 0x02, 0x07,
            0x0c, 0x0d, 0x0f, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnDuluthRiggingLoft",
        constant: "MN_DULUTH_RIGGING_LOFT",
        city: "MnDuluth",
        corner: (10, 30),
        columns: 3,
        door: (12, 35),
        front: &[
            0x82, 0x83, 0x84,
            0x89, 0x8a, 0x8b,
            0x85, 0x87, 0x88,
        ],
        floor: &[
            0x04, 0x05, 0x05, 0x05, 0x04, 0x04,
            0x06, 0x44, 0x01, 0x02, 0x44, 0x07,
            0x06, 0x44, 0x0c, 0x0d, 0x0f, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnRochesterChimeRoom",
        constant: "MN_ROCHESTER_CHIME_ROOM",
        city: "MnRochester",
        corner: (10, 24),
        columns: 2,
        door: (11, 25),
        front: &[0x1a, 0x05],
        floor: &[
            0x04, 0x04, 0x05, 0x05, 0x04, 0x04,
            0x06, 0x01, 0x02, 0x44, 0x44, 0x07,
            0x06, 0x0c, 0x0d, 0x0f, 0x44, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnR01NelsonPress",
        constant: "MN_R01_NELSON_PRESS",
        city: "MnR01C00R00",
        corner: (44, 4),
        columns: 3,
        door: (47, 11),
        front: &[
            0xb5, 0xb0, 0xb0,
            0xb1, 0xa6, 0xa5,
            0xa5, 0xa6, 0xb2,
            0xb0, 0x91, 0x8e,
        ],
        floor: &[
            0x04, 0x04, 0x05, 0x05, 0x05, 0x04,
            0x06, 0x44, 0x44, 0x01, 0x02, 0x07,
            0x06, 0x44, 0x0f, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisFoundDesk",
        constant: "MN_MINNEAPOLIS_FOUND_DESK",
        city: "MnMinneapolis",
        corner: (12, 0),
        columns: 3,
        door: (15, 3),
        front: &[0xc0, 0xc1, 0xc2, 0xcf, 0xd0, 0xd1],
        floor: &[
            0x04, 0x04, 0x05, 0x05, 0x04, 0x04,
            0x06, 0x01, 0x02, 0x01, 0x02, 0x07,
            0x06, 0x0c, 0x0d, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x0f, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisSupperHouse",
        constant: "MN_MINNEAPOLIS_SUPPER_HOUSE",
        city: "MnMinneapolis",
        corner: (44, 0),
        columns: 3,
        door: (47, 3),
        front: &[0xc0, 0xc1, 0xc2, 0xcf, 0xd0, 0xd1],
        floor: &[
            0x04, 0x04, 0x05, 0x05, 0x04, 0x04,
            0x06, 0x44, 0x01, 0x02, 0x44, 0x07,
            0x06, 0x0f, 0x0c, 0x0d, 0x44, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisHatShop",
        constant: "MN_MINNEAPOLIS_HAT_SHOP",
        city: "MnMinneapolis",
        corner: (72, 0),
        columns: 4,
        door: (77, 3),
        front: &[0xc0, 0xc1, 0xc1, 0xc2, 0xcf, 0xd2, 0xd3, 0xd1],
        floor: &[
            0x04, 0x04, 0x04, 0x04, 0x05, 0x04,
            0x06, 0x44, 0x44, 0x01, 0x02, 0x07,
            0x06, 0x44, 0x0f, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisPottery",
        constant: "MN_MINNEAPOLIS_POTTERY",
        city: "MnMinneapolis",
        corner: (16, 14),
        columns: 2,
        door: (17, 15),
        front: &[0xda, 0xdb],
        floor: &[
            0x04, 0x05, 0x05, 0x04, 0x04, 0x04,
            0x06, 0x01, 0x02, 0x01, 0x02, 0x07,
            0x06, 0x0c, 0x0d, 0x0c, 0x0d, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x0f, 0x07,
        ],
    },
    Workshop {
        room: "MnMinneapolisPianoFlat",
        constant: "MN_MINNEAPOLIS_PIANO_FLAT",
        city: "MnMinneapolis",
        corner: (50, 0),
        columns: 5,
        door: (51, 3),
        front: &[0xc0, 0xc1, 0xc1, 0xc1, 0xc2, 0xd0, 0xcf, 0xd2, 0xcf, 0xd1],
        floor: &[
            0x04, 0x05, 0x05, 0x04, 0x04, 0x04,
            0x06, 0x44, 0x44, 0x44, 0x44, 0x07,
            0x06, 0x44, 0x0f, 0x04, 0x44, 0x07,
            0x06, 0x0b, 0x44, 0x44, 0x44, 0x07,
        ],
    },
];
