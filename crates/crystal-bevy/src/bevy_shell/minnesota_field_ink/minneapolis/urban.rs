//! Closed city plots in the former solid-pine blocks. At street level the
//! stone coping, parapets or raised beds explain why these tiles block
//! movement. Only the ink changes: routes, warps and interaction cells stay
//! in the installed map, and no new facade implies an enterable room.
use super::{BattleTransitionTile, Field, Light, Palette, landscape};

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
            Self::Garden => unreachable!("garden uses the installed lawn palette"),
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
    lawn: &[BattleTransitionTile; 16],
    small_tree: &[BattleTransitionTile; 4],
    snow:bool,
) {
    let (x, y) = (u.div_euclid(2), v.div_euclid(2));
    let plot = Plot::district(x, y);
    let edge = Edge::at(field, x, y, plot);
    let (a, b) = (u.rem_euclid(4) as usize, v.rem_euclid(4) as usize);
    if plot == Plot::Garden {
        let ground = &lawn[b * 4 + a];
        // One small existing tree, centred in a selected 32px bay. Native
        // grass and its palette fill all other garden pixels.
        if STREET_TREES.contains(&(x.div_euclid(2), y.div_euclid(2)))
            && (1..=2).contains(&a)
            && (1..=2).contains(&b)
        {
            let tree = &small_tree[(b - 1) * 2 + a - 1];
            tile.indices = tree.indices;
            tile.palette = tree.palette;
            return;
        }
        let border = |i: usize| {
            let (px, py) = (a * 8 + i % 8, b * 8 + i / 8);
            // A single modest low edging, only at the actual blocked lot
            // outline. No repeated planter lips, boxes, or decorative grids.
            if edge.south && py >= 29 {
                Some(if py == 30 { 0 } else { 3 })
            } else if edge.north && py < 3 {
                Some(if py == 1 { 0 } else { 3 })
            } else if edge.west && px < 3 {
                Some(if px == 1 { 0 } else { 3 })
            } else if edge.east && px >= 29 {
                Some(if px == 30 { 0 } else { 3 })
            } else {
                None
            }
        };
        if !(0..64).any(|i| border(i).is_some()) {
            tile.indices = ground.indices;
            tile.palette = ground.palette;
            return;
        }
        let stone = light.illuminate([[222, 209, 175], [0; 3], [0; 3], [77, 83, 88]]);
        tile.palette = [stone[0], ground.palette[0], ground.palette[1], stone[3]];
        tile.indices = std::array::from_fn(|i| {
            border(i).unwrap_or(if ground.indices[i] == 0 { 1 } else { 2 })
        });
        return;
    }
    let roof_plane=plot==Plot::Roof&&snow&&winter_plane(u,v);
    tile.palette = light.illuminate(if roof_plane {
        // Cold roof skin and exposed ridge retain the dark standing seams.
        // The clerestory beneath the eave continues to use its warm facade.
        [[238,248,251],[199,221,229],[151,184,197],[54,77,101]]
    } else {plot.palette(x)});
    tile.indices = std::array::from_fn(|i| {
        let px = u * 8 + i as i32 % 8;
        let py = v * 8 + i as i32 / 8;
        let (a, b) = (px.rem_euclid(32), py.rem_euclid(32));
        edge.ink(a, b).unwrap_or_else(|| match plot {
            Plot::Service => service(px, py),
            Plot::Roof if roof_plane=>winter_roof(px,py),
            Plot::Roof => roof(px, py),
            Plot::Garden => unreachable!("garden has already been drawn"),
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
    // Pocket gardens beside storefronts and the river walk.
    (26, 6),
    (34, 6),
    (22, 10),
    (29, 10),
    (33, 21),
    (15, 24),
    (15, 26),
    (23, 27),
    (28, 28),
];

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
pub(super) fn roof_lot(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    crystal_core::northstar::winter_scenery::metro_roof_lot(x,y)
}

fn winter_plane(u:i32,v:i32)->bool {
    roof_lot(u.div_euclid(4),v.div_euclid(4)).is_some_and(|(_,top,_,bottom)|{
        v*8+7 < (bottom-top)*32-26+top*32
    })
}
fn winter_roof(x:i32,y:i32)->u8 {
    let Some((left,top,right,_))=roof_lot(x.div_euclid(32),y.div_euclid(32))else{return roof(x,y)};
    let (u,v,w)=(x-left*32,y-top*32,(right-left)*32);
    let c=if u<w/2{w/4}else{w*3/4};let a=u-c;
    // Snow does not fill the recessed rooflight panes. Their mullions and
    // cold glass remain visible within the original two skylight outlines.
    if (-9..=9).contains(&a)&&(9..=19).contains(&v) {
        return if a==0||v==14 {3}else if a==-9||v==9 {0}else{2};
    }
    roof(x,y)
}

#[cfg(test)]
#[test]
fn metro_roof_snow_stops_before_facade_and_keeps_skylight() {
    assert!(winter_plane(24,0));assert!(winter_plane(24,7));assert!(!winter_plane(24,8));
    assert!(winter_plane(104,3));assert!(!winter_plane(104,4));
    assert_eq!(winter_roof(6*32+24,14),3);
    assert_eq!(winter_roof(6*32+24+3,15),2);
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
