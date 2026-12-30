//! Tramway segments and pump drains on the Iron Range haulage sheet.
//! A bend fills one movement square. Its centre lies on the corner named
//! by the two exits. The stair openings share blocks with several rails.

/// Original instrument drawings that sit on solid rock, separate from the track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// Common mounting plate for the winch gauges and valve wheel.
    Housing,
    /// Striped isolation door across the track.
    Shutter,
    /// Pressure gauges below the sump ladder.
    Gauges,
    /// The extractor rotor in the ventilation room.
    Fan,
}

/// Identify the exact glyph of an installed control. Its surface in 3D is a
/// stone footing under a modeled machine. Classic draws the mechanism here.
pub fn control(map: &str, block: u16, col: u8, row: u8, glyph: u16) -> Option<Control> {
    if col >= 4 || row >= 4 {
        return None;
    }
    let (kind, art): (Control, [u16; 16]) = match (map, block) {
        ("MnIronHaulage" | "MnIronVentilation", 0x40) => (
            Control::Housing,
            [0, 0, 0, 0, 2, 3, 6, 8, 9, 0x11, 0x12, 0x13, 0x18, 0x19, 0x2c, 0x2d],
        ),
        ("MnIronHaulage" | "MnIronPumpGallery" | "MnIronVentilation" | "MnIronSump", 0x41) => (
            Control::Shutter,
            [
                0x2e, 0x2f, 0x2e, 0x2f, 0x34, 0x2f, 0x34, 0x2f,
                0x35, 0x2f, 0x35, 0x2f, 0x3c, 0x2f, 0x3c, 0x2f,
            ],
        ),
        ("MnIronSump", 0x48) => (
            Control::Gauges,
            [
                0x4d, 0x4e, 0x4b, 0x4b, 0x4f, 0x50, 0x4c, 0x4c,
                0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26,
            ],
        ),
        ("MnIronVentilation", 0x43) => (
            Control::Fan,
            [
                0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26, 0x26,
                0x45, 0x46, 0x26, 0x26, 0x47, 0x48, 0x26, 0x26,
            ],
        ),
        _ => return None,
    };
    (art[usize::from(row * 4 + col)] == glyph).then_some(kind)
}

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
