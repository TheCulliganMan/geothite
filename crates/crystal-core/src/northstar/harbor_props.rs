//! Duluth's decks, Lakewalk and boarding pier. The fixed ore berth uses
//! some of the same drawings on a different shoreline.

/// West, north, width and depth of the Lakewalk overlook in visual cells.
pub const LAKEWALK: [i32; 4] = [232, 68, 16, 12];

/// Identify the paved point at the east end of the walk. Its short
/// transverse guard has one open fishing square at either end.
pub fn lakewalk_glyph(x: i32, y: i32, block: u16, col: usize, row: usize, glyph: u16) -> bool {
    let [west, north, width, depth] = LAKEWALK;
    let (u, v) = (x - west, y - north);
    if !(0..width).contains(&u) || !(0..depth).contains(&v)
        || col != (u % 4) as usize || row != (v % 4) as usize
    {
        return false;
    }
    let source = match v {
        0..=3 => (0x41, [0x5a, 0x59, 6, 6][row]),
        4..=7 if u >= 12 => (0x46, if col == 3 { 0x4a } else { 6 }),
        4..=7 => (1, 6),
        _ => (0x49, [6, 6, 0x5a, 0x59][row]),
    };
    (block, glyph) == source
}

/// A complete timber deck, excluding the open-water border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// Gangway attached to shore.
    Launch,
    /// Compass rose platform north of the ore carrier.
    Sounding,
    /// Outer platform with the life-ring marking.
    Rescue,
    /// Fixed boarding pier from the western quay to the ship's gangway.
    Boarding,
}

impl Landing {
    /// West, north, width and depth in visual cells, in the owning map.
    pub const fn plot(self) -> [i32; 4] {
        match self {
            Self::Launch => [94, 120, 4, 10],
            Self::Sounding => [106, 146, 8, 8],
            Self::Rescue => [138, 158, 8, 8],
            Self::Boarding => [44, 172, 24, 4],
        }
    }

    /// Only dry timber belongs to the platform, even on mixed metatiles.
    pub fn at(x: i32, y: i32) -> Option<Self> {
        [Self::Launch, Self::Sounding, Self::Rescue, Self::Boarding].into_iter().find(|landing| {
            let [w, n, width, depth] = landing.plot();
            (w..w + width).contains(&x) && (n..n + depth).contains(&y)
        })
    }

    fn block(self, x: i32, y: i32) -> u16 {
        let [w, n, ..] = self.plot();
        let dx = (x.div_euclid(4) - w.div_euclid(4)) as usize;
        let dy = (y.div_euclid(4) - n.div_euclid(4)) as usize;
        match self {
            Self::Launch => [0x91, 0x94, 0x92, 0x95, 0x93, 0x96][dy * 2 + dx],
            Self::Boarding => 0x9a,
            Self::Sounding | Self::Rescue => {
                [0x9d, 0x98, 0x99, 0x92, 0x9a, 0x95, 0x93, 0x9c, 0x96][dy * 3 + dx]
            }
        }
    }
}

/// Match the exact native source glyph on the deck, including its phase.
pub fn landing_glyph(x: i32, y: i32, block: u16, col: usize, row: usize, glyph: u16) -> bool {
    let Some(landing) = Landing::at(x, y) else { return false };
    if col != x.rem_euclid(4) as usize || row != y.rem_euclid(4) as usize
        || block != landing.block(x, y)
    {
        return false;
    }
    let recipe:[u16;16]=match block {
        0x91=>[0x6,0x6,0xc4,0xc4,0x6,0x6,0xc2,0xc3,0x14,0x14,0xce,0xcf,0x14,0x14,0xc2,0xc3],
        0x94=>[0xc4,0xc4,0x6,0x6,0xc0,0xc1,0x6,0x6,0xce,0xcf,0x14,0x14,0xc0,0xc1,0x14,0x14],
        0x92=>[0x14,0x14,0xce,0xcf,0x14,0x14,0xc2,0xc3,0x14,0x14,0xce,0xcf,0x14,0x14,0xc2,0xc3],
        0x95=>[0xce,0xcf,0x14,0x14,0xc0,0xc1,0x14,0x14,0xce,0xcf,0x14,0x14,0xc0,0xc1,0x14,0x14],
        0x93=>[0x14,0x14,0xce,0xcf,0x14,0x14,0xc6,0xc6,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14],
        0x96=>[0xce,0xcf,0x14,0x14,0xc6,0xc6,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14],
        0x9d=>[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0xc4,0xc4,0x14,0x14,0xc2,0xc3],
        0x98=>[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0xc4,0xc4,0xc4,0xc4,0xc0,0xc1,0xc2,0xc3],
        0x99=>[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0xc4,0xc4,0x14,0x14,0xc0,0xc1,0x14,0x14],
        0x9a=>[0xce,0xcf,0xce,0xcf,0xc0,0xc1,0xc2,0xc3,0xce,0xcf,0xce,0xcf,0xc0,0xc1,0xc2,0xc3],
        0x9c=>[0xce,0xcf,0xce,0xcf,0xc6,0xc6,0xc6,0xc6,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14],
        _=>return false,
    };
    recipe[row * 4 + col] == glyph
}

#[cfg(test)]
mod tests {
    use super::landing_glyph;

    #[test]
    fn landings_exclude_open_water_and_other_berths() {
        assert!(landing_glyph(94, 120, 0x91, 2, 0, 0xc4));
        assert!(!landing_glyph(92, 122, 0x91, 0, 2, 0x14));
        assert!(!landing_glyph(94, 124, 0x91, 2, 0, 0xc4));
        assert!(landing_glyph(106, 146, 0x9d, 2, 2, 0xc4));
        assert!(landing_glyph(44, 172, 0x9a, 0, 0, 0xce));
        assert!(landing_glyph(67, 175, 0x9a, 3, 3, 0xc3));
        assert!(!landing_glyph(68, 175, 0x9a, 0, 3, 0xc0));
        assert!(!landing_glyph(67, 175, 0x9a, 1, 3, 0xc1));
    }
}
