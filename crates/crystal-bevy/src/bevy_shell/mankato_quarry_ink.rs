//! 8px stonework for Torven's existing quarry puzzle. This is ink only:
//! the mounted pack still owns collision, doors, actors, and switches.
pub(super) const MAP: &str = "MnMankatoGym";
pub(super) const BANK: &str = "mn_gym_2_spotlight";
const PLAN: [[u16; 10]; 10] = [
    [0x07, 0x08, 0x08, 0x04, 0x0c, 0x15, 0x08, 0x08, 0x04, 0],
    [0x1f, 0x11, 0x18, 0x11, 0x17, 0x11, 0x18, 0x1e, 0x0e, 0],
    [0x23, 0x1e, 0x11, 0x27, 0x18, 0x27, 0x11, 0x11, 0x1d, 0],
    [0x13, 0x10, 0x0c, 0x14, 0x0c, 0x14, 0x03, 0x1b, 0x0c, 0],
    [0x0b, 0x11, 0x17, 0x28, 0x18, 0x01, 0x01, 0x25, 0, 0],
    [0x0b, 0x10, 0x0c, 0x01, 0x01, 0x01, 0x20, 0x01, 0x29, 0x0e],
    [0x0b, 0x11, 0x17, 0x01, 0x18, 0x28, 0x01, 0x01, 0x01, 0x1d],
    [0x19, 0x02, 0x0c, 0x0d, 0x0c, 0x17, 0x0d, 0x0d, 0x0d, 0x0c],
    [0x05, 0x2a, 0x2a, 0x12, 0x2a, 0x2a, 0x2a, 0x2a, 0x2a, 0x06],
    [0, 0, 0x21, 0x0f, 0, 0, 0, 0, 0, 0],
];
// Location and exact open/lit block. Native faces remain alive inside
// the authored surround, even when a save loads with gates already open.
const SIGNALS: [(usize, usize, u16); 8] = [
    (0, 7, 0x1a),
    (0, 2, 0x24),
    (5, 0, 0x16),
    (7, 3, 0x1c),
    (7, 4, 0x26),
    (2, 9, 0x22),
    (1, 7, 0x12),
    (6, 3, 0x10),
];

pub(super) fn matches(width: usize, height: usize, blocks: &[u16]) -> bool {
    width == 10
        && height == 10
        && blocks.len() == 100
        && blocks
            .iter()
            .zip(PLAN.iter().flatten())
            .enumerate()
            .all(|(i, (live, original))| live == original || valid_variant(i % 10, i / 10, *live))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Rock,
    Floor,
    Ledge,
}
use Surface::*;
type Palette = [u8; 12];
const STONE: Palette = [24, 25, 22, 21, 22, 20, 17, 19, 18, 13, 16, 17];
const APRON: Palette = [25, 24, 20, 23, 22, 18, 20, 19, 16, 17, 17, 15];
const SCREE: Palette = [22, 22, 19, 19, 20, 18, 17, 18, 16, 14, 15, 15];
const CUT: Palette = [15, 17, 18, 12, 14, 16, 9, 11, 13, 6, 8, 10];
const VEIN: Palette = [21, 25, 22, 13, 19, 18, 10, 14, 15, 7, 9, 11];
const METAL: Palette = [27, 22, 13, 22, 18, 12, 13, 13, 13, 7, 9, 10];

fn surface(x: i32, y: i32) -> Surface {
    if !(0..20).contains(&x) || !(0..20).contains(&y) {
        return Rock;
    }
    let (x, y) = (x as usize, y as usize);
    let q = (x % 2, y % 2);
    match PLAN[y / 2][x / 2] {
        0x01 | 0x10 | 0x11 | 0x12 | 0x1e | 0x27 | 0x28 | 0x29 | 0x2a | 0x0f => Floor,
        0x07 if q == (1, 1) => Floor,
        0x04 if q == (0, 1) => Floor,
        0x13 if q == (1, 0) => Floor,
        0x08 | 0x15 if q.1 == 1 => Floor,
        0x05 | 0x0b | 0x1f | 0x23 if q.0 == 1 => Floor,
        0x06 | 0x0e | 0x1d | 0x25 if q.0 == 0 => Floor,
        0x0d | 0x14 if q.1 == 0 => Ledge,
        _ => Rock,
    }
}

pub(super) fn valid_variant(block_x: usize, block_y: usize, live: u16) -> bool {
    PLAN.get(block_y).and_then(|row| row.get(block_x)) == Some(&live)
        || SIGNALS.contains(&(block_x, block_y, live))
}

/// Returns native 5-bit RGB palettes and indexed 8x8 texels. Leave the
/// lamps, crests, gates, stairs and bottom exit arrows to their packed art,
/// but join the neighboring stone and flooring flush around each fixture.
pub(super) fn cell(x: usize, y: usize) -> Option<[(Palette, [u8; 64]); 4]> {
    let (bx, by) = (x / 2, y / 2);
    PLAN.get(by)?.get(bx)?;
    let (qx, qy) = (x % 2, y % 2);
    let native_face = match (bx, by) {
        (0, 7) => qx == 1,
        (2, 9) => qx == 1 && qy == 0,
        (0, 2) => qx == 0 && qy == 0,
        (5, 0) => qx == 1 && qy == 0,
        (7, 3) => qx == 0,
        (7, 4) => qx == 1 && qy == 1,
        (3, 9) => qy == 1,
        (1, 7) | (6, 3) | (1, 3) | (1, 5) => true,
        _ => false,
    };
    (!native_face).then(|| std::array::from_fn(|i| glyph(x, y, i % 2, i / 2)))
}

fn glyph(x: usize, y: usize, tx: usize, ty: usize) -> (Palette, [u8; 64]) {
    let s = surface(x as i32, y as i32);
    let sides = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .map(|(dx, dy)| surface(x as i32 + dx, y as i32 + dy) != Rock);
    let marker = [(3, 4), (15, 2), (6, 9), (10, 13), (16, 10)].contains(&(x, y));
    let vein = [(4, 9), (9, 5), (18, 12), (12, 10)].contains(&(x, y));
    let lower_gallery = y >= 16;
    let cut_rock = (2..16).contains(&y) && x > 3;
    let palette = match s {
        Rock if vein => VEIN,
        Rock => CUT,
        Ledge => METAL,
        Floor if marker => METAL,
        Floor if lower_gallery => APRON,
        Floor if y >= 8 && x >= 6 => SCREE,
        Floor => STONE,
    };
    let indices = std::array::from_fn(|i| {
        let (px, py) = (tx * 8 + i % 8, ty * 8 + i / 8);
        let (gx, gy) = (x * 16 + px, y * 16 + py);
        let grain = (gx * 29 + gy * 13 + gx * gy) % 59;
        match s {
            Rock => {
                if vein && (5..=10).contains(&px) && ((px + py) == 17 || (px + 2 * py) == 27) {
                    return 0;
                }
                let exposed = [px, 15 - px, py, 15 - py]
                    .into_iter()
                    .zip(sides)
                    .filter_map(|(distance, floor)| floor.then_some(distance))
                    .min();
                if exposed == Some(0) {
                    3
                } else if exposed == Some(1) || (gy % 8 == 0 && (gx + gy / 8 * 3) % 13 < 10) {
                    1
                } else if exposed == Some(2) || grain < 3 {
                    2
                } else if cut_rock && (gx + gy * 2 + (gy / 8) % 3) % 29 < 2 {
                    3
                } else if gy % 8 == 6 || (!cut_rock && (gx + gy / 8 * 3) % 19 == 0) {
                    3
                } else {
                    2
                }
            }
            Ledge if py >= 12 => {
                if py == 12 || (py == 14 && px % 8 < 5) {
                    1
                } else {
                    3
                }
            }
            Ledge if py == 10 => 0,
            Ledge => 2,
            Floor if marker => {
                let (dx, dy) = (px.abs_diff(7), py.abs_diff(7));
                let radius = dx * dx + dy * dy;
                if (23..=39).contains(&radius) || (dx < 2 && dy < 2) {
                    0
                } else if (40..=53).contains(&radius) {
                    3
                } else {
                    1
                }
            }
            Floor => {
                if lower_gallery && (gy % 12 == 11 || (gx + gy / 12 * 9) % 24 == 23) {
                    2
                } else if py == 0 && !sides[2] || px == 0 && !sides[0] || grain < 2 {
                    2
                } else if grain == 6 || grain == 13 {
                    0
                } else {
                    1
                }
            }
        }
    });
    (palette, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_published_room_and_script_swaps_only() {
        let mut blocks: Vec<_> = PLAN.into_iter().flatten().collect();
        assert!(matches(10, 10, &blocks));
        for (x, y, replacement) in SIGNALS {
            blocks[y * 10 + x] = replacement;
            assert!(valid_variant(x, y, replacement));
        }
        assert!(matches(10, 10, &blocks));
        // The crest stays native over the now-continuous stone surround.
        assert!(cell(0, 4).is_none());
        assert!(cell(0, 5).is_some());
        assert!(cell(1, 4).is_some());
        assert!(cell(11, 0).is_none());
        assert!(cell(10, 0).is_some());
        assert!(cell(7, 19).is_none());
        assert!(cell(7, 18).is_some());
        for q in [(2, 14), (3, 15), (12, 6), (13, 7)] {
            assert!(cell(q.0, q.1).is_none());
        }
        blocks[4] = 0xff;
        assert!(!matches(10, 10, &blocks));
    }
}
