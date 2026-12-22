//! Retaining walls occupy the old solid border. Only the two real
//! openings interrupt the coursing on the west and south sides.
pub(super) fn bluff(u: i32, v: i32) -> u8 {
    let x = u % 32;
    let y = v % 32;
    let west = u < 32;
    let east = u >= 78 * 16;
    let face = if west { x == 31 } else { east && x == 0 };
    if face || y == 31 {
        return 0;
    }
    let offset = (u + 9 * (v / 7)) % 19;
    // Square piers cap the two returns onto Route 4.
    if west && (736..=831).contains(&v) && x < 24 {
        match (x, y) {
            (0 | 23, _) | (_, 0 | 9 | 28) => return 0,
            (_, 1..=2 | 7 | 27) => return 3,
            (1..=4, _) => return 2,
            (19..=22, _) | (_, 10..=12) => return 1,
            _ => {}
        }
    }
    match (x, y) {
        (_, 0 | 7) => 0,
        (_, 1 | 5) => 3,
        (0, 2..=6) | (_, 6 | 8..=9) => 1,
        (_, 2..=4) => 2,
        _ if offset == 0 || y % 7 == 2 => 1,
        _ if y % 7 == 3 && offset < 13 => 3,
        _ if (u / 19 + v / 7) % 7 == 0 => 1,
        _ => 2,
    }
}

pub(super) fn railing(u: i32, v: i32) -> u8 {
    let (x, y) = (u % 16, v % 16);
    let east = u >= 54 * 16;
    let end = matches!(v / 16, 48 | 55) || (v / 16 == 50 && u >= 54 * 16);
    match (x, y) {
        (0 | 15, _) | (_, 0 | 15) => 0,
        (1 | 13, _) | (_, 1 | 13) => 2,
        (4..=11, 4..=11) if end => match (x, y) {
            (4 | 11, _) | (_, 4 | 11) => 0,
            (5..=10, 5..=9) => 3,
            _ => 2,
        },
        (4 | 8 | 12, 3..=12) if east => 2,
        _ if !east && (x == y || x + y == 15) => 2,
        (3..=12, 3..=12) => 0,
        _ => 1,
    }
}

pub(in crate::bevy_shell::minnesota_field_ink) fn deck(u: i32, v: i32) -> u8 {
    // At the survey landing the old timber causeway has longitudinal
    // boards, a central spine and paired brass straps over each joint.
    if u >= 54 * 16 {
        return match ((u - 55 * 16) % 32, v % 16) {
            (0 | 31, _) | (_, 0) => 0,
            (1 | 30, _) | (_, 1) => 3,
            (3 | 28, 3 | 14) => 0,
            (x, _) if x % 5 == 0 => 1,
            _ => 2,
        };
    }
    let along = u - 25 * 16;
    match (along, v % 8) {
        (0 | 63, _) | (3 | 60, 3) => 0,
        (1 | 62, _) | (_, 1) => 3,
        (_, 0) | (2..=4 | 59..=61, _) => 1,
        _ if (u + 16 * (v / 8)) % 32 == 0 => 1,
        _ => 2,
    }
}

// A brass ribbon turns up West Seventh from Route 4. It follows the
// unobstructed side of the fair block on either installed street layout.
// The short dash pattern branches at the kiosk for the Fair entrance.
pub(super) fn inlay(u: i32, v: i32, midway_open: bool) -> bool {
    let across =
        |x1, x2, y| (x1 * 16 - 1..=x2 * 16).contains(&u) && (y * 16 - 1..=y * 16).contains(&v);
    let up = |x, y1, y2| (x * 16 - 1..=x * 16).contains(&u) && (y1 * 16 - 1..=y2 * 16).contains(&v);
    across(0, 11, 49)
        || up(11, 37, 49)
        || across(11, 19, 37)
        || up(19, 29, 37)
        || if midway_open {
            up(19, 17, 29) || across(9, 19, 17) || (across(19, 29, 17) && u % 8 < 5)
        } else {
            across(19, 29, 29) || up(29, 17, 29) || across(9, 29, 17)
        }
        || up(9, 10, 17)
        || (up(29, 4, 17) && v % 8 < 5)
}
