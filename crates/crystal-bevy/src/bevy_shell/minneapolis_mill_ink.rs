//! The mill's pale service aisles, raised banks of coils and feeder controls.
//! Leave the three electrical curtains, badge lamp, clue faces, hop and exit
//! to their original tiles and event-driven animations.

type Ink = [u8; 12];
const FLOOR: Ink = [24, 27, 29, 19, 22, 25, 17, 20, 23, 12, 15, 19];
const STEEL: Ink = [23, 22, 28, 13, 12, 19, 7, 6, 12, 3, 3, 6];
const WEST: Ink = [28, 31, 31, 8, 28, 29, 5, 15, 20, 2, 3, 6];
const EAST: Ink = [29, 27, 31, 20, 13, 27, 10, 7, 16, 3, 3, 6];
const OFF: Ink = [31, 31, 22, 31, 23, 6, 27, 9, 5, 8, 3, 7];
const ON: Ink = [31, 31, 27, 14, 31, 26, 4, 16, 18, 2, 4, 8];

const PLAN: [[u16; 9]; 11] = [
    [5, 8, 8, 18, 8, 8, 8, 6, 0],
    [14, 15, 29, 28, 27, 12, 34, 10, 0],
    [9, 14, 3, 15, 10, 16, 10, 6, 0],
    [32, 24, 36, 15, 22, 12, 12, 7, 10],
    [9, 12, 37, 12, 38, 25, 12, 7, 10],
    [9, 14, 1, 15, 2, 13, 16, 15, 10],
    [9, 24, 36, 15, 38, 25, 12, 12, 10],
    [9, 12, 20, 9, 15, 15, 15, 25, 10],
    [9, 12, 37, 15, 12, 12, 12, 25, 10],
    [9, 30, 12, 26, 12, 4, 15, 15, 10],
    [9, 9, 9, 17, 10, 10, 10, 10, 0],
];

pub(super) fn matches(width: usize, height: usize, blocks: &[u16]) -> bool {
    (width, height, blocks.len()) == (9, 11, 99)
        && blocks.iter().zip(PLAN.into_iter().flatten()).all(|(&live, base)| {
            live == base || alternate(base) == Some(live)
        })
}

pub(super) fn alternate(block: u16) -> Option<u16> {
    match block {
        1..=3 => Some(12),
        18..=23 | 30..=35 => Some(block ^ 1),
        _ => None,
    }
}

pub(super) fn cell(x: usize, y: usize, block: u16) -> Option<[(Ink, [u8; 64]); 4]> {
    let east = x % 2 == 1;
    let south = y % 2 == 1;
    let feeder = matches!(block, 20..=23);
    let floor = match block {
        0..=3 | 13 => return None,
        17 if south => return None,
        18 | 19 if !south => return None,
        30 | 31 if east => return None,
        32..=35 => return None,
        4 => east,
        7 => !east,
        8 => south,
        12 | 17..=19 | 24..=31 | 36..=38 => true,
        _ => false,
    };
    let approach = matches!((x, y), (4 | 5, 16) | (8 | 9, 8));
    let coil = match block {
        5 | 9 if !east => Some(WEST),
        6 | 10 if east => Some(EAST),
        4 | 7 | 16 => Some(if x < 8 { WEST } else { EAST }),
        _ => None,
    };
    Some(std::array::from_fn(|q| {
        let left = x % 2 * 16 + q % 2 * 8;
        let top = y % 2 * 16 + q / 2 * 8;
        let ink = if feeder {
            if block % 2 == 0 { OFF } else { ON }
        } else if floor {
            FLOOR
        } else {
            coil.unwrap_or(STEEL)
        };
        let pixels = std::array::from_fn(|i| {
            let u = left + i % 8;
            let v = top + i / 8;
            if feeder {
                console(u, v, block % 2 == 1)
            } else if floor {
                aisle(u, v, approach)
            } else if coil.is_some() {
                winding(u % 16, v)
            } else {
                machinery(u % 16, v % 16, block == 15)
            }
        });
        (ink, pixels)
    }))
}

// A recessed ribbed mat spans the two safe tiles facing each feeder. Its
// bright corner brackets remain visible with a trainer standing on it.
fn aisle(x: usize, y: usize, approach: bool) -> u8 {
    if approach {
        let d = x.min(31 - x);
        return match (d, y) {
            (1..=6, 1 | 14) | (1, 2..=5 | 10..=13) => 0,
            (2..=15, 2 | 13) | (2, 3..=12) => 3,
            (4..=15, 4..=11) if x % 3 == 0 => 3,
            (_, 3..=12) if d >= 3 => 2,
            _ => 1,
        };
    }
    match (x, y) {
        (0..=3 | 28..=31, 31) | (31, 28..=31) | (2, 29) => 2,
        (2, 28) => 0,
        _ => 1,
    }
}

fn winding(x: usize, y: usize) -> u8 {
    match (x, y) {
        (2..=13, 1 | 27) => 1,
        (2..=13, 2..=4 | 28..=30) => 2,
        (3..=12, 6..=25) => match y % 5 {
            1 if (5..=10).contains(&x) => 1,
            2 if x < 6 => 0,
            2 => 1,
            3 => 2,
            _ if (6..=9).contains(&x) => 2,
            _ => 3,
        },
        _ => 3,
    }
}

fn machinery(x: usize, y: usize, vent: bool) -> u8 {
    match (x, y) {
        (1..=14, 1) => 1,
        (2 | 13, 3) => 0,
        (1..=14, 2..=4) => 2,
        (1..=14, 5) => 1,
        (2..=13, 6..=12) if vent => if y % 2 == 0 { 2 } else { 3 },
        (2..=13, 6..=12) => if (5..=10).contains(&x) { 3 } else { 2 },
        (1..=14, 13) => 2,
        _ => 3,
    }
}

// A live switch changes both the position of the handle and the shape of
// its pilot light. The native input prompt can reflect the user's binding.
fn console(x: usize, y: usize, on: bool) -> u8 {
    let d = x.min(31 - x);
    let handle = if on { 16 } else { 22 };
    if d >= 7 && (handle..handle + 5).contains(&y) {
        return match y - handle {
            0 | 4 => 3,
            1 => 0,
            2 => 1,
            _ => 2,
        };
    }
    match (d, y) {
        (2.., 0 | 30) | (0, _) => 3,
        (1.., 1) | (2 | 3, 3 | 27) => 0,
        (1, 2..=28) | (2.., 2 | 13) => 1,
        (2..=4, 3..=28) | (2.., 28..=29) => 2,
        (6.., 4..=11) => {
            let lit = if on {
                (x == 15 || x == 16) && (5..=10).contains(&y)
            } else {
                (d == 13 && (6..=9).contains(&y)) || (d >= 14 && (y == 5 || y == 10))
            };
            if lit { 0 } else { 3 }
        }
        (5.., 12) | (5.., 14) => 2,
        (11.., 16..=26) => 2,
        (6..=7, 17 | 20 | 23 | 26) => 1,
        _ => 3,
    }
}
