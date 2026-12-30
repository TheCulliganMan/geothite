//! Stone edging and service courts on the solid blocks between open lots.
use super::{BattleTransitionTile, Field, Light, Palette, landscape};

const COURT: Palette = [
    [244, 213, 169],
    [203, 160, 123],
    [151, 113, 104],
    [83, 67, 82],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plot {
    Garden,
    Service,
}

impl Plot {
    fn district(x: i32, y: i32) -> Self {
        match (x, y) {
            (18..=29, 0..=1)
            | (14..=27, 22..=31)
            | (18..=27, 36..=43)
            | (76..=79, 20..=33 | 42..=61) => Self::Service,
            _ => Self::Garden,
        }
    }
}

#[derive(Clone, Copy)]
struct Edge {
    north: bool,
    east: bool,
    south: bool,
    west: bool,
}

impl Edge {
    fn at(field: &Field<'_>, x: i32, y: i32, plot: Plot) -> Self {
        // The map border is also solid, so no edge cap on a continued lot.
        let exposed = |ax, ay| {
            field
                .block(ax, ay)
                .is_some_and(|block| block != 5 || Plot::district(ax, ay) != plot)
        };
        let x = x & !1;
        let y = y & !1;
        Self {
            north: exposed(x, y - 2),
            east: exposed(x + 2, y),
            south: exposed(x, y + 2),
            west: exposed(x - 2, y),
        }
    }

    // Coping runs along the outline of the solid lot. No apparently open
    // courtyard, gate, stair or pavement on the obstructing side of a street.
    fn ink(self, u: i32, v: i32) -> Option<u8> {
        if self.south && v >= 25 {
            return Some(match v {
                25 | 31 => 3,
                26 | 29 => 0,
                27 => 1,
                28 | 30 if u % 10 < 2 => 3,
                _ => 2,
            });
        }
        if self.north && v < 5 {
            return Some(match v {
                0 | 4 => 3,
                1 => 0,
                2 if u % 10 < 2 => 3,
                _ => 2,
            });
        }
        if self.west && u < 5 {
            return Some(match u {
                0 | 4 => 3,
                1 => 0,
                2 if v % 10 < 2 => 3,
                _ => 2,
            });
        }
        if self.east && u > 26 {
            return Some(match u {
                27 | 31 => 3,
                28 => 0,
                29 if v % 10 < 2 => 3,
                _ => 2,
            });
        }
        None
    }
}

pub(super) fn draw(
    tile: &mut BattleTransitionTile,
    u: i32,
    v: i32,
    field: &Field<'_>,
    light: Light,
    lawn: &[BattleTransitionTile; 16],
    snow: bool,
) {
    let (x, y) = (u.div_euclid(2), v.div_euclid(2));
    let plot = Plot::district(x, y);
    let edge = Edge::at(field, x, y, plot);
    if plot == Plot::Garden {
        let index = (v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize;
        super::boulevard::garden(
            tile,
            [u, v],
            light,
            snow,
            &lawn[index],
            [edge.north, edge.east, edge.south, edge.west],
        );
        return;
    }
    tile.palette = light.illuminate(COURT);
    tile.indices = std::array::from_fn(|i| {
        let px = u * 8 + i as i32 % 8;
        let py = v * 8 + i as i32 / 8;
        let (a, b) = (px.rem_euclid(32), py.rem_euclid(32));
        edge.ink(a, b).unwrap_or_else(|| service(px, py))
    });
}

// Brick-walled service lots with a low sealed equipment hood. The brick
// bond is shared across blocks; the optional hood remains inside the lot.
fn service(x: i32, y: i32) -> u8 {
    let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
    let pick = landscape::variation(x.div_euclid(32), y.div_euclid(32));
    if pick % 3 == 0 && (7..=24).contains(&u) && (8..=23).contains(&v) {
        return match (u, v) {
            (_, 8 | 18 | 23) | (7 | 24, _) => 3,
            (_, 9 | 19) => 0,
            (10 | 14 | 18 | 22, 11..=15) => 3,
            (_, 11..=15) => 2,
            _ => 1,
        };
    }
    if y.rem_euclid(7) == 0 || (x + y.div_euclid(7) * 7).rem_euclid(14) == 0 {
        2
    } else {
        1
    }
}
