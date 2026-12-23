//! Closed city plots in the former solid-pine blocks. At street level the
//! stone coping, parapets or raised beds explain why these tiles block
//! movement. Only the ink changes: routes, warps and interaction cells stay
//! in the installed map, and no new facade implies an enterable room.
use super::{BattleTransitionTile, Field, Light, Palette, landscape};

const PARK: Palette = [
    [226, 213, 151], // limestone and sunlit leaves
    [123, 175, 98],
    [61, 129, 101],
    [34, 79, 79],
];
const COURT: Palette = [
    [244, 213, 169],
    [203, 160, 123],
    [151, 113, 104],
    [83, 67, 82],
];
const ROOF: Palette = [
    [184, 191, 174],
    [92, 137, 151],
    [65, 102, 127],
    [34, 58, 82],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plot {
    Garden,
    Service,
    Roof,
}

impl Plot {
    fn district(x: i32, y: i32) -> Self {
        // North contains the culture/institutional roofs and grain exchange;
        // the west waterfront has enclosed service yards rather than pines.
        // Residential and nursery edges remain leafy but formally planted.
        if roof_lot(x.div_euclid(2), y.div_euclid(2)).is_some() {
            return Self::Roof;
        }
        match (x, y) {
            (18..=29, 0..=1)
            | (14..=27, 22..=31)
            | (18..=27, 36..=43)
            | (76..=79, 20..=33 | 42..=61) => Self::Service,
            _ => Self::Garden,
        }
    }

    fn palette(self, x: i32) -> Palette {
        match self {
            Self::Garden => PARK,
            Self::Service => COURT,
            Self::Roof if x < 20 || x >= 72 => [
                [236, 200, 153],
                [174, 126, 104],
                [123, 88, 90],
                [63, 56, 77],
            ],
            Self::Roof => ROOF,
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
) {
    let (x, y) = (u.div_euclid(2), v.div_euclid(2));
    let plot = Plot::district(x, y);
    let edge = Edge::at(field, x, y, plot);
    tile.palette = light.illuminate(plot.palette(x));
    tile.indices = std::array::from_fn(|i| {
        let px = u * 8 + i as i32 % 8;
        let py = v * 8 + i as i32 / 8;
        let (a, b) = (px.rem_euclid(32), py.rem_euclid(32));
        edge.ink(a, b).unwrap_or_else(|| match plot {
            Plot::Garden => garden(px, py),
            Plot::Service => service(px, py),
            Plot::Roof => roof(px, py),
        })
    });
}

// Intentional plantings, specified in metatile coordinates. The low, joined
// border greens form a city belt rather than a tiled grid of miniature yards.
// The NW lawn has paired tree clusters; the river and nursery keep their own
// small groups. Everything outside these selected bays stays low.
const STREET_TREES: &[(i32, i32)] = &[
    (1, 1),
    (4, 1),
    (7, 1),
    (2, 3),
    (6, 4),
    (0, 8),
    (0, 14),
    (0, 20),
    (1, 24),
    (1, 28),
    (18, 9),
    (19, 11),
    (7, 13),
    (14, 19),
    (18, 22),
    (10, 23),
    (13, 23),
    (5, 27),
    (2, 30),
    (6, 30),
    (10, 31),
    (15, 31),
    (38, 6),
    (39, 10),
    (39, 13),
    (35, 16),
    (39, 21),
    (39, 27),
    (39, 30),
    (24, 31),
    (33, 31),
];

// Formal arrangements span more than one tile. Their dimensions are
// deliberately varied around the actual river, north green and nursery.
const BEDS: &[(i32, i32, i32, i32)] = &[
    (110, 42, 68, 19),
    (224, 42, 35, 19),
    (44, 107, 33, 22),
    (604, 338, 24, 49),
    (338, 746, 57, 16),
    (90, 996, 65, 17),
    (259, 997, 51, 18),
    (433, 1010, 48, 12),
    (1245, 251, 11, 41),
    (1245, 465, 11, 37),
    (796, 1007, 33, 11),
    (1107, 1007, 40, 11),
];

fn garden(x: i32, y: i32) -> u8 {
    let cell = (x.div_euclid(32), y.div_euclid(32));
    let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
    let seed = landscape::variation(x.div_euclid(5), y.div_euclid(4));
    if STREET_TREES.contains(&cell) {
        // A full native crown and short shaded trunk; stamp only within the
        // bay so the walkable street and sprites never inherit its pixels.
        const CROWN: [&[u8; 20]; 24] = [
            b"........333.........",
            b"......3311133.......",
            b"....3311111223......",
            b"...3110111112233....",
            b"..311111111222223...",
            b".31111121112222223..",
            b".31111011122212223..",
            b"3111121111222222223.",
            b"3111111122221222223.",
            b"3111221222112222233.",
            b"3111222222112222223.",
            b".311122212222222223.",
            b".31222222222222233..",
            b"..322222222223333...",
            b"...33222222333......",
            b"....333323333.......",
            b".......3233.........",
            b"........303.........",
            b"........303.........",
            b"........323.........",
            b"........303.........",
            b"........303.........",
            b".......33333........",
            b"......33333333......",
        ];
        if (6..26).contains(&u) && (2..26).contains(&v) {
            let ink = CROWN[(v - 2) as usize][(u - 6) as usize];
            if ink != b'.' {
                return ink - b'0';
            }
        }
        if (u - 19).pow(2) + (2 * (v - 24)).pow(2) < 66 {
            return 3;
        }
    }
    for &(cx, cy, rx, ry) in BEDS {
        let (dx, dy) = (x - cx, y - cy);
        if dx.abs() >= rx || dy.abs() >= ry {
            continue;
        }
        let d = dx * dx * ry * ry + dy * dy * rx * rx;
        let outer = rx * rx * ry * ry;
        if d < outer {
            return if d > outer * 8 / 10 {
                if dy < 0 { 0 } else { 3 }
            } else if d > outer * 6 / 10 {
                3
            } else if seed % 11 == 0 {
                0
            } else if seed % 4 == 0 {
                2
            } else {
                1
            };
        }
    }
    // Larger green spaces have lawn around their deliberately placed beds.
    // Small rear/side lots read as clipped planting, not unwalkable lawn.
    let lawn = x < 192 && y < 128
        || y >= 960 && x < 480
        || (300..448).contains(&x) && (724..=767).contains(&y);
    if lawn {
        return if seed % 11 == 0 && (x + y) % 5 == 0 {
            2
        } else {
            1
        };
    }
    clipped_hedge(x, y)
}

// Overlapping low clipped shrubs. Small pixel-defined lobes combine into a
// continuous crown; the staggered ranks and subdued shadow avoid every
// 16px square reading as a separate ornamental tree or a stripe of grass.
fn clipped_hedge(x: i32, y: i32) -> u8 {
    let row = y.div_euclid(7);
    let mut ink = 2;
    // Paint the back crowns first, then their low overlapping front foliage.
    for r in row - 1..=row + 1 {
        let offset = r.rem_euclid(2) * 5;
        let col = (x - offset).div_euclid(10);
        for c in col - 1..=col + 1 {
            let seed = landscape::variation(c, r);
            let cx = c * 10 + offset + 5 + (seed % 3) as i32 - 1;
            let cy = r * 7 + 3 + ((seed / 3) % 3) as i32 - 1;
            let (dx, dy) = (x - cx, y - cy);
            // Three overlapping rounded lobes make the top of the clipped
            // bush look leafy, with a slightly deeper outline to the south.
            let lobes = [(0, 0, 6, 5), (-3, -2, 3, 3), (3, -2, 3, 3)];
            let mut inside = false;
            let mut inner = false;
            for (lx, ly, rx, ry) in lobes {
                let (a, b) = (dx - lx, dy - ly);
                let d = a * a * ry * ry + b * b * rx * rx;
                let radius = rx * rx * ry * ry;
                inside |= d <= radius;
                inner |= d < radius * 2 / 3;
            }
            if !inside {
                continue;
            }
            ink = if dy >= 3 && !inner {
                3
            } else if dy <= -1
                && dx <= 2
                && inner
                && (dx + dy + (seed % 5) as i32).rem_euclid(5) != 0
            {
                1
            } else if !inner && dy >= 1 {
                3
            } else {
                2
            };
            // Occasional two-pixel leaf glint, not a regular flower dot.
            if seed % 9 == 0 && (dx == -2 || dx == -1) && dy == -2 {
                ink = 0;
            }
        }
    }
    ink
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

// Distinct solid compounds behind the grain exchange, theater and library.
// These rectangles are inside the verified former pine mask; there is no
// invented door. Positions are metatile coordinates.
const ROOF_LOTS: &[(i32, i32, i32, i32)] =
    &[(6, 0, 9, 3), (22, 0, 26, 3), (26, 0, 31, 2), (36, 0, 40, 3)];

fn roof_lot(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    ROOF_LOTS
        .iter()
        .copied()
        .find(|&(l, t, r, b)| (l..r).contains(&x) && (t..b).contains(&y))
}

// Taller rear wall, roof cornice, a standing-seam roof and broad recessed
// clerestories. The facade has no entrance: it is a closed background lot.
fn roof(x: i32, y: i32) -> u8 {
    let Some((left, top, right, bottom)) = roof_lot(x.div_euclid(32), y.div_euclid(32)) else {
        return 3;
    };
    let (u, v) = (x - left * 32, y - top * 32);
    let (w, h) = ((right - left) * 32, (bottom - top) * 32);
    let eave = h - 26;
    if u < 3 || u >= w - 3 {
        return if u == 2 { 0 } else { 3 };
    }
    if v >= eave {
        return match v - eave {
            0 | 5 | 20 | 25 => 3,
            1 | 6 | 21 => 0,
            2..=4 => 2,
            8..=18 if (5..=25).contains(&u.rem_euclid(32)) => match (u.rem_euclid(32), v - eave) {
                (5 | 14 | 25, _) | (_, 8 | 18) => 3,
                (6 | 15, _) | (_, 9) => 0,
                _ => 2,
            },
            _ if v.rem_euclid(5) == 0 || (u + v / 5 * 7).rem_euclid(14) == 0 => 2,
            _ => 1,
        };
    }
    if v < 5 || v >= eave - 5 {
        return if v == 1 || v == eave - 4 { 0 } else { 3 };
    }
    let ridge = (eave - 5) / 2;
    if v == ridge || v == ridge + 2 {
        return 3;
    }
    if v == ridge + 1 {
        return 0;
    }
    // Two recessed rooflights set into each solid building, not a tile grid.
    let centre = if u < w / 2 { w / 4 } else { w * 3 / 4 };
    let skylight = u - centre;
    if (-10..=10).contains(&skylight) && (8..=20).contains(&v) {
        return match (skylight, v) {
            (-10 | 0 | 10, _) | (_, 8 | 20) => 3,
            (-9 | 1, _) | (_, 9 | 14) => 0,
            _ => 2,
        };
    }
    if u.rem_euclid(14) == 0 {
        3
    } else if u.rem_euclid(14) == 1 {
        if v < ridge { 0 } else { 1 }
    } else if v < ridge {
        1
    } else {
        2
    }
}
