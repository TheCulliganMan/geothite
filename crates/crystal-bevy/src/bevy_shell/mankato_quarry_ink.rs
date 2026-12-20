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
// Five-bit companions to Torven's battle court: amber caps, terracotta
// strata, a walnut-plum foot, and compact crystal fans set into the stone.
const STONE: Palette = [29, 21, 13, 25, 17, 11, 20, 12, 9, 13, 7, 8];
const APRON: Palette = [29, 22, 14, 24, 16, 11, 18, 11, 8, 12, 7, 7];
const SCREE: Palette = [27, 18, 11, 22, 14, 10, 17, 10, 9, 12, 7, 8];
const CAP: Palette = [28, 18, 10, 21, 12, 9, 15, 8, 8, 9, 5, 7];
const CUT: Palette = [23, 13, 10, 18, 9, 8, 13, 7, 8, 8, 4, 6];
const AMBER: Palette = [31, 25, 14, 25, 16, 9, 15, 8, 8, 9, 5, 7];
const TURQUOISE: Palette = [20, 28, 25, 8, 19, 18, 15, 8, 8, 9, 5, 7];
const METAL: Palette = [30, 23, 12, 23, 15, 9, 17, 10, 8, 9, 5, 7];
const VOID: Palette = [14, 8, 10, 10, 5, 8, 8, 4, 7, 6, 3, 6];

// Coarse terraces rather than a repeated 16px brick stamp. Evaluate in
// room coordinates so facets and cleavage continue across metatile edges.
fn strata(gx: usize, gy: usize) -> u8 {
    let step = (gx / 17 + gx / 53) % 4;
    let band = (gy + step * 2) % 12;
    let split = (gx + gy / 12 * 9) % 29;
    if band <= 1 && split > 1 {
        0
    } else if band >= 10 || split <= 1 && band >= 3 {
        3
    } else if band >= 7 || split == 2 {
        2
    } else {
        1
    }
}

#[derive(Clone, Copy)]
struct Fan {
    x: usize,
    y: usize,
    kind: Palette,
    shards: [(i32, i32, i32); 3],
}

// A single sunstone outcrop at the captain's court, one split vein at
// the lower quarry, and a few little seams left in the workman's rock.
const FANS: [Fan; 6] = [
    Fan {
        x: 207,
        y: 57,
        kind: AMBER,
        shards: [(-7, 11, 4), (0, 21, 6), (6, 14, 4)],
    },
    Fan {
        x: 210,
        y: 181,
        kind: TURQUOISE,
        shards: [(-7, 10, 3), (0, 18, 5), (6, 11, 4)],
    },
    Fan {
        x: 137,
        y: 140,
        kind: AMBER,
        shards: [(-5, 8, 3), (0, 13, 4), (5, 8, 2)],
    },
    Fan {
        x: 77,
        y: 157,
        kind: TURQUOISE,
        shards: [(-4, 6, 2), (0, 10, 3), (4, 5, 2)],
    },
    Fan {
        x: 145,
        y: 112,
        kind: TURQUOISE,
        shards: [(-4, 5, 2), (0, 10, 3), (4, 6, 2)],
    },
    Fan {
        x: 302,
        y: 214,
        kind: AMBER,
        shards: [(-3, 5, 2), (0, 8, 3), (4, 6, 2)],
    },
];

fn shard(fan: Fan, gx: usize, gy: usize) -> Option<u8> {
    let (dx, z) = (gx as i32 - fan.x as i32, fan.y as i32 - gy as i32);
    if z < 0 {
        return None;
    }
    fan.shards.into_iter().find_map(|(base, height, width)| {
        if z > height {
            return None;
        }
        let center = base + z * base.signum() / height;
        let off = dx - center;
        let shoulder = (height - z + 1).min(width);
        if !(-shoulder..=shoulder).contains(&off) {
            return None;
        }
        Some(if z <= 1 {
            3
        } else if off <= 0 && z >= 3 {
            0
        } else {
            1
        })
    })
}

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
    let lower_gallery = y >= 16;
    let padding = PLAN[y / 2][x / 2] == 0;
    let fan = (s == Rock)
        .then(|| {
            FANS.into_iter().find(|fan| {
                (0..8).any(|ry| {
                    (0..8)
                        .any(|rx| shard(*fan, x * 16 + tx * 8 + rx, y * 16 + ty * 8 + ry).is_some())
                })
            })
        })
        .flatten();
    let palette = match s {
        Rock if padding => VOID,
        Rock if fan.is_some() => fan.unwrap().kind,
        Rock if sides.into_iter().any(|edge| edge) => CAP,
        Rock => CUT,
        Ledge => METAL,
        Floor if lower_gallery => APRON,
        Floor if y >= 8 && x >= 6 => SCREE,
        Floor => STONE,
    };
    let indices = std::array::from_fn(|i| {
        let (px, py) = (tx * 8 + i % 8, ty * 8 + i / 8);
        let (gx, gy) = (x * 16 + px, y * 16 + py);
        let grain = (gx * 29 + gy * 13 + gx * gy) % 59;
        match s {
            Rock if padding => {
                if sides[2] && py == 0 || sides[0] && px == 0 {
                    0
                } else if gy % 11 == 9 {
                    2
                } else {
                    3
                }
            }
            Rock => {
                if let Some(fan) = fan {
                    if let Some(shade) = shard(fan, gx, gy) {
                        return shade;
                    }
                    return if strata(gx, gy) == 3 { 3 } else { 2 };
                }
                if sides[3] && py >= 12 {
                    // A broad shadowing face, then a narrow foundation foot.
                    return match py {
                        12 => 2,
                        13 | 14 => 3,
                        _ => 1,
                    };
                }
                if sides[2] && py <= 3 {
                    // Sun-lit cut edge, with irregular chips reflected in the cut.
                    return match py {
                        0 => 3,
                        1 => 0,
                        2 if gx % 9 < 7 => 0,
                        _ => 1,
                    };
                }
                if sides[0] && px <= 2 {
                    return if px == 0 {
                        3
                    } else if px == 1 && gy % 8 < 7 {
                        0
                    } else {
                        1
                    };
                }
                if sides[1] && px >= 13 {
                    return if px >= 14 { 3 } else { 1 };
                }
                strata(gx, gy)
            }
            Ledge => match py {
                9 => 1,
                10 | 11 => 0,
                12 if gx % 8 < 6 => 1,
                12..=14 => 3,
                15 => 2,
                _ => 1,
            },
            Floor => {
                if marker {
                    let (dx, dy) = (px.abs_diff(7), py.abs_diff(7));
                    let radius = dx * dx + dy * dy;
                    if (24..=38).contains(&radius) || (dx < 2 && dy < 2) {
                        return 0;
                    }
                    if (40..=52).contains(&radius) {
                        return 2;
                    }
                }
                // Torven's grounded court inlay echoes the banded battle ring.
                let ring = gx.abs_diff(239).max(gy.abs_diff(43) * 2)
                    + gx.abs_diff(239).min(gy.abs_diff(43) * 2) / 2;
                if (16..=17).contains(&ring) {
                    return 0;
                }
                if (18..=20).contains(&ring) {
                    return 2;
                }
                if py == 0 && !sides[2] || px == 0 && !sides[0] || px == 15 && !sides[1] {
                    return 2;
                }
                if py == 1 && !sides[2] || px == 1 && !sides[0] {
                    return 0;
                }
                if lower_gallery {
                    if gy % 10 == 9 || (gx + gy / 10 * 11) % 24 == 23 {
                        return 2;
                    }
                    if (263..=264).contains(&gy) || (277..=278).contains(&gy) {
                        return if gx % 8 <= 1 { 2 } else { 0 };
                    }
                }
                if grain < 2 {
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
    fn crystal_landmarks_are_built_into_solid_quarry() {
        for (x, y, palette) in [(12, 3, AMBER), (13, 11, TURQUOISE), (8, 8, AMBER)] {
            assert!(surface(x, y) == Rock);
            assert!(
                cell(x as usize, y as usize)
                    .unwrap()
                    .iter()
                    .any(|(ink, pixels)| { *ink == palette && pixels.contains(&0) })
            );
        }
        assert_ne!(glyph(6, 16, 0, 0).0, glyph(12, 9, 0, 0).0);
    }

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
