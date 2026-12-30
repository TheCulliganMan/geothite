//! Detroit Lakes viaduct, between the clock and the east approach.
//! Ink only in the track clearing. The station door, bridge deck, train,
//! road and tree masks all remain with their usual owners.

type Color = [u8; 3];

const OUTLINE: usize = 0;
const DARK: usize = 1;
const BLUE: usize = 2;
const GLASS: usize = 3;
const GILT: usize = 4;
const BRICK: usize = 5;
const RED: usize = 6;
const JOINT: usize = 7;
const SHADE: usize = 8;
const STONE: usize = 9;
const CAP: usize = 10;
const DEEP: usize = 11;
const LEAF: usize = 12;
const BUD: usize = 13;

pub(super) struct Finish {
    inks: [Color; 14],
}

impl Finish {
    pub(super) fn new(time: &str, snow: bool) -> Self {
        let mut colors: [Color; 14] = [
            [33, 41, 62], [25, 62, 82], [43, 98, 117], [74, 155, 158],
            [255, 201, 104], [169, 73, 53], [204, 107, 72], [103, 58, 57],
            [117, 103, 103], [203, 168, 130], [251, 225, 178],
            [38, 84, 74], [64, 143, 84], [156, 202, 81],
        ];
        if snow {
            colors[CAP] = [235, 246, 251];
            colors[LEAF] = [115, 167, 176];
            colors[BUD] = [216, 233, 244];
        }
        let mut inks = colors.map(|[r, g, b]| match time {
            "nite" => [r / 2, g / 2, b / 2 + 42],
            "morn" => [r.saturating_add(12), g - g / 20, b - b / 8],
            _ => [r, g, b],
        });
        if time == "nite" {
            inks[GILT] = [255, 218, 130];
            inks[GLASS] = [129, 169, 153];
        }
        Self { inks }
    }

    // Use regional pixels on both sides of the Route 19 connection.
    pub(super) fn tile(
        &self,
        col: i32,
        row: i32,
        verge: &[u8; 64],
        grass: &[Color; 12],
    ) -> Option<[Color; 64]> {
        if !(4..8).contains(&row) || !matches!(col, 32..=47 | 56..=83) {
            return None;
        }
        Some(std::array::from_fn(|i| {
            let x = col * 8 + i as i32 % 8;
            let y = row * 8 + i as i32 / 8;
            let pigment = if x < 12 * 32 {
                Some(arcade(x - 8 * 32, y))
            } else {
                east(x - 14 * 32, y)
            };
            pigment.map_or(grass[verge[i] as usize], |ink| self.inks[ink])
        }))
    }
}

// Recessed fanlights echo the three teal arches of the railway building.
// The continuous sill keeps them distinct from the one usable gate.
fn arcade(x: i32, y: i32) -> usize {
    let dx = (x - 4).rem_euclid(40) - 20;
    let dy = (54 - y).max(0);
    let ring = dx * dx + dy * dy;
    match y {
        32..=33 => return DARK,
        34 | 59 => return CAP,
        35 | 60 => return STONE,
        36 | 58 | 61 | 63 => return JOINT,
        62 => return SHADE,
        _ => {}
    }
    if ring <= 12 * 12 {
        if y == 54 || dx == 0 || y < 54 && (dx.abs() - dy).abs() <= 1 {
            return if y == 54 && dx.abs() < 4 { GILT } else { DARK };
        }
        return match (dx, y) {
            (_, 55..=57) if (dx + 12) % 6 == 0 => DARK,
            (-10..=-8 | -4..=-3 | 7..=8, 43..=52) => GLASS,
            _ if ring >= 100 => DARK,
            _ => BLUE,
        };
    }
    if ring <= 17 * 17 {
        return match (dx.abs(), dy) {
            (0..=2, 13..=17) => CAP,
            (_, 0 | 6 | 12) => SHADE,
            _ if ring >= 260 || ring <= 185 => JOINT,
            _ if dx < 0 => CAP,
            _ => STONE,
        };
    }
    if dx.abs() >= 18 {
        return match y {
            40 | 52 => CAP,
            41 | 53 => STONE,
            42 | 54 => JOINT,
            44..=50 if dx.abs() == 20 => GILT,
            _ => BRICK,
        };
    }
    if y % 4 == 0 || (x + y / 4 * 5) % 10 == 0 {
        JOINT
    } else if y % 4 == 1 {
        RED
    } else {
        BRICK
    }
}

// The open span rests on the same two piers as the modeled line, at
// regional columns 15 and 20. A low coping and a staggered row of shrubs
// run beneath it, leaving grass visible through the span.
fn east(x: i32, y: i32) -> Option<usize> {
    let pier = (x - 48).abs().min((x - 208).abs());
    let outer = x < 9;
    if pier < 22 || outer {
        let r = if outer { x } else { pier };
        let width = match y {
            32..=34 => 21,
            35..=38 => 15,
            39..=41 => 10,
            42..=54 => 6,
            55..=56 => 8,
            _ => 10,
        };
        if r <= width {
            return Some(match (y, r) {
                (_, n) if n == width => OUTLINE,
                (32 | 35 | 39 | 42 | 56 | 62, _) => DARK,
                (33 | 40 | 55 | 57, _) => CAP,
                (34 | 36 | 41 | 58, _) => STONE,
                (37 | 38, 0..=2) => GILT,
                (43..=53, 0..=2) => BLUE,
                (43..=53, 3) => DARK,
                (_, 0..=4) => STONE,
                _ => SHADE,
            });
        }
    }
    if x >= 208 {
        return None;
    }
    if y >= 58 {
        return Some(match y {
            58 | 62 => OUTLINE,
            59 => CAP,
            60 if x % 12 != 1 => STONE,
            63 => DEEP,
            _ => SHADE,
        });
    }
    // Small overlapping sprays break up the straight run below the train.
    for shift in [0, 8] {
        let crown = (x + shift).div_euclid(16);
        let seed = super::seed(crown, shift);
        let center = 57 - (seed % 6) as i32 + (shift / 8) * 2;
        let u = (x + shift) % 16 - 8;
        let v = y - center;
        let d = u * u + v * v;
        if d <= 72 {
            return Some(match (u, v) {
                (-3..=-2, -4) | (-2, -5) if seed % 4 == 0 => GILT,
                _ if d > 56 || v > 3 => DEEP,
                _ if (u + v * 2 + 16).rem_euclid(5) <= 1 && v < 0 => BUD,
                _ if v <= 0 || (u + v).rem_euclid(3) == 0 => LEAF,
                _ => DEEP,
            });
        }
    }
    None
}
