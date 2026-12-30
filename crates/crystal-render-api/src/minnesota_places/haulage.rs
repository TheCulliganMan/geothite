//! Tramway segments and pump drains on the Iron Range haulage sheet.
//! A bend fills one movement square. Its centre lies on the corner named
//! by the two exits. The stair openings share blocks with several rails.

/// Part occupying an individual 8-pixel glyph on the mine sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitting {
    /// A pair of parallel rails across the room.
    Across,
    /// Westbound rail curving south.
    SouthWest,
    /// Eastbound rail curving south.
    SouthEast,
    /// Eastbound rail curving north.
    NorthEast,
    /// Fixed stop at the east end of the haulage line.
    Buffer,
    /// A flush pump grille with two brass keepers.
    Drain,
    /// Perforated inspection plate beside the shaft.
    Plate,
}

/// Match the live drawing, including the two blocks that share a ladder.
/// The column and row are local to the 4-by-4 metatile.
pub fn fitting(map: &str, block: u16, column: u8, row: u8, tile: u16) -> Option<Fitting> {
    if column >= 4 || row >= 4 {
        return None;
    }
    let east = column >= 2;
    let south = row >= 2;
    let quadrant = u16::from(column % 2 + 2 * (row % 2));
    let line = 0x63 + u16::from(row % 2);
    let (part, expected) = match (map, block) {
        ("MnIronHaulage", 0x55) if east && south => (Fitting::SouthWest, 0x5f + quadrant),
        ("MnIronHaulage", 0x55) if south => (Fitting::Across, line),
        ("MnIronHaulage", 0x56) if east && south => {
            (Fitting::Across, line + if column == 2 { 2 } else { 0 })
        }
        ("MnIronHaulage", 0x57) if south => {
            (Fitting::Across, line + if column == 3 { 4 } else { 0 })
        }
        ("MnIronHaulage", 0x58) if east && south => (Fitting::SouthEast, 0x69 + quadrant),
        ("MnIronHaulage", 0x59) if east && !south => (Fitting::NorthEast, 0x6d + quadrant),
        ("MnIronHaulage", 0x5a) if !south => (Fitting::Across, line),
        ("MnIronHaulage", 0x5b) if east && !south => (Fitting::Buffer, 0x71 + quadrant),
        ("MnIronHaulage", 0x5b) if !south => (Fitting::Across, line),
        ("MnIronHaulage", 0x5c) if column == 2 && row == 0 => (Fitting::Plate, 0x75),
        ("MnIronHaulage", 0x5d) if !south => (Fitting::Across, 0x76 + quadrant),
        ("MnIronPumpGallery", 0x5e) if east && south => (Fitting::Drain, 0x76 + quadrant),
        ("MnIronPumpGallery", 0x5f | 0x61) if south => (Fitting::Drain, 0x76 + quadrant),
        ("MnIronPumpGallery", 0x60) if south => (Fitting::Drain, 0x7a + quadrant),
        _ => return None,
    };
    (tile == expected).then_some(part)
}
