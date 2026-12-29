//! Source addresses of Minnesota public buildings. A shared
//! doorway or wall can project to a different town's generic drawing. Keep
//! its native identity at these addresses only, before resolving a 3D lot.

/// Local building plan selected by its map, footprint and actual doorway.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Red River Grain Exchange.
    Grain,
    /// Brainerd lockworks.
    Locks,
    /// Grand Marais harbor office.
    Harbor,
    /// Leech Lake hatchery.
    Hatchery,
    /// Mille Lacs observatory.
    Observatory,
    /// Detroit Lakes canoe outfitter.
    Canoe,
    /// Ely portage outfitter.
    Portage,
    /// Grand Rapids logging museum.
    LoggingMuseum,
    /// Grand Rapids millwright hall.
    Millwright,
    /// Grand Rapids public library.
    Library,
    /// Grand Rapids river cabin.
    Cabin,
    /// International Falls weather station.
    Weather,
    /// International Falls tackle shop.
    Tackle,
    /// International Falls warming house.
    Warming,
    /// International Falls café.
    Cafe,
    /// East Side aid station in St. Paul.
    EastAid,
    /// Second clinic in the Minneapolis mill district.
    MillClinic,
    /// Duluth field clinic by the east breakwater.
    FieldClinic,
}

#[derive(Clone, Copy)]
struct Panel(u16, u128);

struct Panels {
    roof: Option<Panel>,
    wall: Panel,
    entry: Panel,
}

impl Lot {
    fn panel(self, x: usize, y: usize) -> Option<Panel> {
        let index = (y / 4) * (self.width / 2) + x / 4;
        // One group per row in the 4 by 4 native panel, north to south.
        let panels = match self.kind {
            Kind::EastAid => return [
                Panel(0xbb, 0x63647171_64657272_66667374_6262d3d4),
                Panel(0xbc, 0x71719394_72729593_73746666_d3d46262),
                Panel(0xc2, 0x62629b9c_62629d9e_62626d6e_62626f70),
                Panel(0xc3, 0x79796262_7a7a6262_79796262_7a7a6262),
            ].get(index).copied(),
            Kind::MillClinic => return [
                Panel(0x93, 0xbfc0c0c0_c1c2c2c2_c1c2c2c2_c1c2c2c2),
                Panel(0x95, 0xc0c0c0c3_c2c2c2c4_c2c2c2c4_c2c2c2c4),
                Panel(0x96, 0xc1c2c2c2_c5c6c6c6_1a2f2f2f_1a2f2f2f),
                Panel(0xd6, 0x64646363_65656363_6a6b6363_6c6d6363),
            ].get(index).copied(),
            Kind::FieldClinic => return [
                Panel(0xc4, 0x60616666_61626767_66666666_66666666),
                Panel(0xc5, 0x66666666_67676767_66666666_66666666),
                Panel(0xc6, 0x6666a9aa_6767aba9_66666666_66666666),
                Panel(0xca, 0x1a070707_1a262607_6c6c6c6c_6d6d6d6d),
                Panel(0xcb, 0xe7e8dcdc_e9ead8d8_6e6fd9d9_7071dfdf),
                Panel(0xcc, 0x0707071c_0726261c_07076c6c_02026d6d),
            ].get(index).copied(),
            Kind::Grain => Panels {
                roof: None,
                wall: Panel(0x88, 0x60616667_61616869_61616a6b_61616c6d),
                entry: Panel(0x8a, 0x62626e6f_63637071_64647273_65657475),
            },
            Kind::Locks => Panels {
                roof: None,
                wall: Panel(0x96, 0x20202020_20202020_35353535_35353535),
                entry: Panel(0x97, 0x35356161_35356262_61616768_6262696a),
            },
            Kind::Harbor => Panels {
                roof: None,
                wall: Panel(0x95, 0x21212020_21212120_21212121_21212121),
                entry: Panel(0x97, 0x6a6a6a6a_6b6b6b6b_5b5b6566_60606768),
            },
            Kind::Hatchery | Kind::Observatory => Panels {
                roof: None,
                wall: Panel(0xa5, 0x74747474_74747474_75756a6a_76766a6a),
                entry: Panel(0xa4, 0x74747778_7474797a_75756f70_76767172),
            },
            Kind::Canoe => Panels {
                roof: None,
                wall: Panel(0x96, 0x65666464_67686464_65666464_67686464),
                entry: Panel(0x90, 0xf9fbf0ef_f9fbf4f3_f9fbf8f7_f9faf6f5),
            },
            Kind::Portage => Panels {
                roof: None,
                wall: Panel(0x85, 0x70719c9c_72739d9d_74749c9c_74749d9d),
                entry: Panel(0x8e, 0x9b9bbbbc_9b9bbdbe_9b9b8788_9b9b898a),
            },
            Kind::LoggingMuseum | Kind::Millwright | Kind::Library | Kind::Cabin
            | Kind::Weather | Kind::Tackle | Kind::Warming | Kind::Cafe => Panels {
                roof: Some(Panel(0x08, 0x31323232_41464646_41464646_51525252)),
                wall: Panel(0x11, 0x0707071c_0726261c_0707071c_02020216),
                entry: Panel(0x1a, 0x1a070707_1a070707_1a073738_0102393a),
            },
        };
        Some(if y < 4 {
            panels.roof.unwrap_or(panels.wall)
        } else if y >= self.depth * 2 - 4 && x / 4 == self.offset / 2 {
            panels.entry
        } else {
            panels.wall
        })
    }
}

/// A district frontage with an entry on its southern edge.
#[derive(Clone, Copy)]
pub struct Lot {
    /// Town owning this complete lot.
    pub owner: &'static str,
    /// Original drawing bank, before native donor projection.
    pub bank: &'static str,
    /// Gameplay doorway coordinates in movement cells.
    pub address: [i32; 2],
    /// East-west width in movement cells.
    pub width: usize,
    /// North-south depth in movement cells.
    pub depth: usize,
    /// Doorway offset from the western edge in movement cells.
    pub offset: usize,
    /// The model and native drawing set at this address.
    pub kind: Kind,
}

/// Public lots with a complete source drawing and door.
pub const LOTS: &[Lot] = &[
    Lot {
        owner: "MnStPaul",
        bank: "kanto_glacier_rail",
        address: [53, 31],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::EastAid,
    },
    Lot {
        owner: "MnMinneapolis",
        bank: "mn_minneapolis_city",
        address: [50, 43],
        width: 4,
        depth: 4,
        offset: 2,
        kind: Kind::MillClinic,
    },
    Lot {
        owner: "MnDuluth",
        bank: "mn_duluth_expanded",
        address: [102, 25],
        width: 6,
        depth: 4,
        offset: 2,
        kind: Kind::FieldClinic,
    },
    Lot {
        owner: "MnMoorhead",
        bank: "johto_modern",
        address: [19, 31],
        width: 10,
        depth: 6,
        offset: 5,
        kind: Kind::Grain,
    },
    Lot {
        owner: "MnBrainerd",
        bank: "mn_outdoor_johto_stairs",
        address: [35, 19],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Locks,
    },
    Lot {
        owner: "MnGrandMarais",
        bank: "mn_marais_shore",
        address: [31, 5],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Harbor,
    },
    Lot {
        owner: "MnLeechLake",
        bank: "mn_headwaters",
        address: [19, 13],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Hatchery,
    },
    Lot {
        owner: "MnMilleLacs",
        bank: "mn_headwaters",
        address: [17, 7],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Observatory,
    },
    Lot {
        owner: "MnDetroitLakes",
        bank: "mn_detroit_lakes_glacier_rail",
        address: [7, 17],
        width: 6,
        depth: 4,
        offset: 5,
        kind: Kind::Canoe,
    },
    Lot {
        owner: "MnEly",
        bank: "mn_ely_snow",
        address: [21, 27],
        width: 6,
        depth: 4,
        offset: 1,
        kind: Kind::Portage,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        address: [15, 11],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::LoggingMuseum,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        address: [27, 11],
        width: 8,
        depth: 6,
        offset: 3,
        kind: Kind::Millwright,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        address: [21, 17],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Library,
    },
    Lot {
        owner: "MnGrandRapids",
        bank: "mn_winter_grand_rapids",
        address: [35, 17],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Cabin,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        address: [37, 9],
        width: 6,
        depth: 6,
        offset: 3,
        kind: Kind::Weather,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        address: [43, 9],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Tackle,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        address: [35, 21],
        width: 4,
        depth: 4,
        offset: 1,
        kind: Kind::Warming,
    },
    Lot {
        owner: "MnInternationalFalls",
        bank: "mn_international_falls",
        address: [43, 21],
        width: 6,
        depth: 4,
        offset: 3,
        kind: Kind::Cafe,
    },
];

impl Lot {
    /// Northwest source pixel tile in the town's 8-pixel grid.
    pub fn origin(self) -> [i32; 2] {
        [
            (self.address[0] - self.offset as i32) * 2,
            (self.address[1] + 1 - self.depth as i32) * 2,
        ]
    }

    /// Original block and glyph for a lot-local 8-pixel tile.
    pub fn source(self, x: usize, y: usize) -> Option<(u16, u16)> {
        let Self { width, depth, .. } = self;
        if x >= width * 2 || y >= depth * 2 {
            return None;
        }
        let panel = self.panel(x, y)?;
        let glyph = panel.1.to_be_bytes()[y % 4 * 4 + x % 4];
        Some((panel.0, u16::from(glyph)))
    }
}

/// The four FLOOR quadrants under a northern entry repeat a two-by-two
/// brick. Other blocks in these banks use the same glyphs on door jambs.
pub fn entry_paver(bank: &str, block: u16, column: u8, row: u8, glyph: u16) -> bool {
    block == 6
        && column < 4
        && row < 4
        && matches!(bank, "mn_winter_grand_rapids" | "mn_international_falls")
        && glyph == [0xfe, 0xfd, 0xfc, 0xfb][usize::from(2 * (row % 2) + column % 2)]
}

/// Preserve the original drawing only for a matching bank, address and glyph.
pub fn native_cell(map: &str, bank: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
    if block == 6 {
        return matches!(
            (map, bank),
            ("MnGrandRapids", "mn_winter_grand_rapids")
                | ("MnInternationalFalls", "mn_international_falls")
        ) && entry_paver(bank, block, x.rem_euclid(4) as u8, y.rem_euclid(4) as u8, glyph);
    }
    // The high-frequency projection path usually visits terrain.
    if !matches!(block, 0x08 | 0x11 | 0x1a | 0x85 | 0x88 | 0x8a | 0x8e | 0x90 | 0x93 | 0x95..=0x97 | 0xa4 | 0xa5
        | 0xbb | 0xbc | 0xc2..=0xc6 | 0xca..=0xcc | 0xd6) {
        return false;
    }
    LOTS.iter().filter(|lot| lot.owner == map).any(|lot| {
        let [left, top] = lot.origin();
        bank == lot.bank && x >= left && y >= top
            && lot.source((x - left) as usize, (y - top) as usize) == Some((block, glyph))
    })
}

#[cfg(test)]
mod tests {
    use super::{entry_paver, native_cell};

    #[test]
    fn private_entry_stones_retain_their_bank_and_phase() {
        for (town, bank) in [
            ("MnGrandRapids", "mn_winter_grand_rapids"),
            ("MnInternationalFalls", "mn_international_falls"),
        ] {
            for (i, glyph) in [
                0xfe, 0xfd, 0xfe, 0xfd, 0xfc, 0xfb, 0xfc, 0xfb,
                0xfe, 0xfd, 0xfe, 0xfd, 0xfc, 0xfb, 0xfc, 0xfb,
            ].into_iter().enumerate() {
                let (x, y) = ((i % 4) as u8, (i / 4) as u8);
                assert!(native_cell(town, bank, i32::from(x), i32::from(y), 6, glyph));
                assert!(!entry_paver(bank, 6, x ^ 1, y, glyph));
                assert!(!entry_paver(bank, 0x1a, x, y, glyph));
                assert!(!entry_paver("johto_modern", 6, x, y, glyph));
            }
        }
    }
}
