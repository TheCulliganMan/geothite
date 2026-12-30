//! Deck surfaces and the returns at the Minnesota Valley crossing.
//! A section includes one 32-pixel length from rail to rail. The fascia
//! beyond the southern rail stays part of the water, even in winter.

/// One east-west bridge identified by its original metatile rectangle.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    /// Owner in a connected view.
    pub map: &'static str,
    sheet: &'static str,
    /// Left and top in 8-pixel source cells.
    pub corner: [i32; 2],
    /// Number of 32-pixel sections from bank to bank.
    pub sections: i32,
    /// Depth including the two outer rails in 8-pixel source cells.
    pub depth: i32,
}

const fn span(
    map: &'static str,
    sheet: &'static str,
    x: i32,
    y: i32,
    sections: i32,
    rows: i32,
) -> Span {
    Span { map, sheet, corner: [4 * x, 4 * y], sections, depth: 4 * rows }
}

const SPANS: &[Span] = &[
    span("MnR03C00R00", "mn_outdoor_headwaters_stairs", 9, 13, 4, 3),
    span("MnR03C00R01", "mn_headwaters", 14, 2, 4, 3),
    span("MnR06C00R01", "mn_headwaters", 13, 8, 6, 3),
    span("MnR07C00R00", "mn_outdoor_headwaters_stairs", 12, 18, 10, 2),
    span("MnR07C00R01", "mn_headwaters", 13, 9, 9, 3),
    span("MnR09C00R00", "mn_winter_iron_range", 12, 21, 3, 2),
    span("MnR14C00R00", "mn_itasca_thaw", 21, 18, 6, 2),
    span("MnR20C00R00", "mn_winter_tamarack", 19, 20, 6, 2),
    span("MnR20C01R00", "mn_tamarack_thaw", 13, 17, 5, 2),
];

impl Span {
    /// The original bridge on this map, if present.
    pub fn on(map: &str, sheet: &str) -> Option<Self> {
        SPANS.iter().find(|s| s.map == map && s.sheet == sheet).copied()
    }

    /// Match the address, block and glyph together. The Pine Country
    /// gravel bed has three distinct drawings along its walking course.
    pub fn matches(self, x: i32, y: i32, block: u16, glyph: u16) -> bool {
        let col = (x - self.corner[0]).div_euclid(4);
        let row = y - self.corner[1];
        if !(0..self.sections).contains(&col) || !(0..self.depth).contains(&row) {
            return false;
        }
        let itasca = self.map == "MnR14C00R00";
        let east = self.map == "MnR20C01R00";
        if row < 4 {
            let head = if itasca || (east && col == 0) { 0xd7 } else { 0x82 };
            return block == head && glyph == [0x20, 0x30, 6, 6][row as usize];
        }
        if row >= self.depth - 4 {
            let foot = if itasca || east { 0xd6 } else { 0x81 };
            return block == foot && glyph == [6, 6, 0x20, 0x30][(row % 4) as usize];
        }
        if self.map != "MnR06C00R01" {
            return block == 1 && glyph == 6;
        }
        let course = [0xd1, 0xcf, 0xd1, 0xd1, 0xcf, 0xd2][col as usize];
        let phase = (row % 4) * 4 + x.rem_euclid(4);
        block == course && glyph == match (course, phase) {
            (0xcf, 0 | 14) | (0xd1, 1 | 10) | (0xd2, 2 | 8 | 15) => 0x3c,
            (0xcf, 2) | (0xd1, 12) | (0xd2, 5) => 0xe4,
            (0xcf, 9) | (0xd1, 7) | (0xd2, 11) => 0xe3,
            _ => 0xe5,
        }
    }
}

/// The rail, planks and front mask of the Prairie Farm Road crossing.
/// Coordinates are local 8-pixel cells on the farm map. Its southern
/// posts share a glyph with the field fences away from the drain.
pub fn farm_crossing(x: i32, y: i32, block: u16, glyph: u16) -> bool {
    if !(56..72).contains(&x) {
        return false;
    }
    let expected = match y {
        44 => (0x51, 0x2a + x as u16 % 2),
        45 => (0x51, 0x3a + x as u16 % 2),
        46..=47 => (0x51, 0x2c),
        48..=51 => (0x31, 0x39),
        52..=53 => (0x77, 0x39),
        54 => (0x77, 0x0e),
        55 => (0x77, 0x55),
        _ => return false,
    };
    (block, glyph) == expected
}

/// A post on the Lind farm occupies a single blocked step. The spillway
/// uses the same pair of glyphs for its downstream bridge truss.
pub fn farm_rail(sheet: &str, [x, y]: [i32; 2], block: u16, glyph: u16) -> bool {
    if !matches!(sheet, "mn_prairie_kanto" | "kanto")
        || glyph != if y % 2 == 0 { 0x0e } else { 0x55 }
        || farm_crossing(x, y, block, glyph)
    {
        return false;
    }
    let (col, row) = (x.rem_euclid(4), y.rem_euclid(4));
    match block {
        0x1b => col < 2,
        0x5f => col >= 2,
        0x56 => col < 2 && row >= 2,
        0x77 => row >= 2,
        _ => false,
    }
}

/// Bounds of a complete east-west crossing in local 8-pixel cells.
/// Each cell must match its original sheet, position and drawing. The
/// renderer can use the same evidence to seat the walker and the beams.
pub fn deck_at(
    map: &str,
    sheet: &str,
    x: i32,
    y: i32,
    block: u16,
    glyph: u16,
) -> Option<[i32; 4]> {
    if map == "MnR02C00R00" && sheet == "mn_prairie_kanto" {
        return farm_crossing(x, y, block, glyph).then_some([56, 44, 16, 12]);
    }
    if !matches!(block, 1 | 0x81 | 0x82 | 0xcf | 0xd1 | 0xd2 | 0xd6 | 0xd7) {
        return None;
    }
    let span = Span::on(map, sheet)?;
    let [west, north] = span.corner;
    span.matches(x, y, block, glyph).then_some([west, north, span.sections * 4, span.depth])
}

/// Water pixels below the downstream girder that share a drawing with the
/// bank. Preserve both outside corners, pads and real shoreline cells.
pub fn channel(
    map: &str,
    sheet: &str,
    [x, y]: [i32; 2],
    block: u16,
    glyph: u8,
) -> bool {
    let (first, last, row, blocks): (_, _, _, &[u16]) = match (map, sheet) {
        ("MnR02C00R00", "mn_prairie_kanto") => (60, 67, 56, &[0x8f, 0x1f]),
        ("MnR09C00R00", "mn_winter_iron_range") => (48, 59, 92, &[0x54, 0xba, 0x55]),
        ("MnR14C00R00", "mn_itasca_thaw") => (88, 103, 80, &[0xc7, 0xd3, 0xd3, 0xc8]),
        ("MnR20C00R00", "mn_winter_tamarack") => (80, 95, 88, &[0x54, 0xae, 0xae, 0x55]),
        ("MnR20C01R00", "mn_tamarack_thaw") => (56, 67, 76, &[0xbf, 0xd3, 0xc0]),
        _ => return false,
    };
    if x <= first || x >= last || blocks[((x - first) / 4) as usize] != block {
        return false;
    }
    // The notched stone on the Range and west of the portage spans two rows.
    match (y - row, block, x % 4) {
        (0, 0x8f | 0x1f, _) => glyph == 0x33,
        (0, 0xba | 0xae, 1) => glyph == 0x3c,
        (1, 0xba | 0xae, 1) | (0, _, _) => glyph == 0x4c,
        _ => false,
    }
}

/// Whether the movement square at this 8px origin carries a bridge rail.
/// A rail can cast a shadow, but it should never grow a rocky shoreline.
pub fn rail_at(map: &str, sheet: &str, x: i32, y: i32, block: u16) -> bool {
    if map == "MnR02C00R00" && sheet == "mn_prairie_kanto" {
        return (56..72).contains(&x) && matches!((y, block), (44, 0x51) | (54, 0x77));
    }
    if !matches!(block, 0x81 | 0x82 | 0xd6 | 0xd7) {
        return false;
    }
    Span::on(map, sheet).is_some_and(|span| span.matches(x, y, block, 0x20))
}

/// The blocked cells occupied by a return rail. The neighboring walking
/// lane stays outside the drawing, including on the Voyageurs approach.
pub fn return_rail(map: &str, sheet: &str, x: i32, y: i32, block: u16, glyph: u16) -> bool {
    let edge = match (map, sheet, block, x, y) {
        ("MnR20C01R00", "mn_tamarack_thaw", 0xba, 40..=51, 68 | 69) => {
            return glyph == if y == 68 { 0x5a } else { 0x59 };
        }
        ("MnR03C00R00", "mn_outdoor_headwaters_stairs", 0x44, 52 | 53, 60..=67) => 52,
        ("MnR03C00R01", "mn_headwaters", 0x46, 54 | 55, 4..=11 | 20..=27) => 55,
        ("MnR03C00R01", "mn_headwaters", 0x44, 72 | 73, 20..=27) => 72,
        _ => return false,
    };
    glyph == if x == edge { 0x4a } else { 6 }
}

/// Owner of a blocked split-rail square along Pine Country Road.
/// The last two columns in each source block are the open walking lane.
pub fn pine_rail(
    map: &str,
    sheet: &str,
    [x, y]: [i32; 2],
    block: u16,
    glyph: u16,
) -> Option<&'static str> {
    if block != 0x44 || glyph != if x % 2 == 0 { 0x4a } else { 6 } {
        return None;
    }
    match (map, sheet, x, y) {
        ("MnR06C00R00", "mn_outdoor_headwaters_stairs", 80..=81, 72..=79) => Some("MnR06C00R00"),
        ("MnR06C00R01", "mn_headwaters", 88..=89, 8..=23) => Some("MnR06C00R01"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Span;

    #[test]
    fn portage_and_itasca_keep_both_rails_out_of_the_walking_course() {
        for (map, sheet, north, south) in [
            ("MnR14C00R00", "mn_itasca_thaw", 0xd7, 0xd6),
            ("MnR20C00R00", "mn_winter_tamarack", 0x82, 0x81),
        ] {
            let span = Span::on(map, sheet).expect("the six bays are on this sheet");
            let [x, y] = span.corner;
            let mut floor = 0;
            let mut posts = 0;
            for (row, glyph) in [32, 48, 6, 6, 6, 6, 32, 48].into_iter().enumerate() {
                let block = if row < 4 { north } else { south };
                for column in x..x + 24 {
                    let line = y + row as i32;
                    assert!(span.matches(column, line, block, glyph));
                    assert!(!span.matches(column, line, block ^ 1, glyph));
                    assert!(!span.matches(column, line, block, glyph ^ 1));
                    if glyph == 6 {
                        floor += 1;
                    } else {
                        posts += 1;
                    }
                }
            }
            assert_eq!((floor, posts), (96, 96));
            assert!(!span.matches(x + 24, y + 2, north, 6));
        }
    }
}
