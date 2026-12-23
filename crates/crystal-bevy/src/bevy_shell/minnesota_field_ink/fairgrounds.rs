//! The State Fair is a street festival, not a meadow full of identical booths.
//! Paving is flat and drawn only over installed FLOOR quarters; tables keep
//! the existing solid bench footprints. The
//! actual attraction, vendor, trainer and gate geometry remains in the pack.
use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) struct Grounds<'a> {
    field: Field<'a>,
    light: Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paving {
    Avenue,
    Walk,
    Midway,
    Food,
    Stock,
    Court,
    Ring,
}

const AVENUE: Palette = [
    [248, 219, 169],
    [211, 163, 125],
    [188, 127, 103],
    [145, 89, 84],
];
const WALK: Palette = [
    [244, 229, 199],
    [215, 194, 167],
    [192, 173, 152],
    [147, 133, 121],
];
const MIDWAY: Palette = [
    [248, 226, 179],
    [214, 184, 148],
    [190, 145, 115],
    [143, 105, 100],
];
const FOOD: Palette = [
    [242, 232, 206],
    [216, 211, 187],
    [187, 187, 166],
    [144, 149, 132],
];
const STOCK: Palette = [
    [243, 219, 171],
    [226, 193, 139],
    [196, 159, 116],
    [164, 131, 107],
];
const COURT: Palette = [
    [238, 226, 187],
    [213, 190, 148],
    [198, 171, 127],
    [149, 125, 99],
];
const RING: Palette = [
    [249, 236, 198],
    [230, 203, 151],
    [217, 188, 133],
    [169, 127, 91],
];

fn paving(x: i32, y: i32, block: u16) -> Option<Paving> {
    use Paving::*;
    if !matches!(block, 1 | 2 | 0x71) {
        return None;
    }
    // Gate 5's main axis and its branch to Grandstand use one continuous
    // brick surface. A few widened intersections lead to the other districts.
    if block == 0x71
        || (48..=51).contains(&x) && (11..=65).contains(&y)
        || (18..=51).contains(&x) && (33..=35).contains(&y)
        || (48..=95).contains(&x) && (63..=65).contains(&y)
        || (10..=23).contains(&x) && (18..=19).contains(&y)
        || (19..=21).contains(&x) && (18..=35).contains(&y)
    {
        return Some(Avenue);
    }
    // Flat chalk-and-sawdust ring inside the existing exhibition railings.
    if (25..=38).contains(&x) && (47..=57).contains(&y) {
        return Some(Ring);
    }
    // Keep the native short meadow, flowers and encounter grass between
    // avenues. Only the old sand paths receive a district material.
    if block == 2 {
        return None;
    }
    // Deliberately limit hard plazas to the actual aisles connecting vendor
    // rows. The quieter in-between spaces remain ordinary fairground grass
    // or the installed earth, rather than wall-to-wall checkerboard.
    match (x, y) {
        (4..=39, 14..=26) | (4..=39, 29..=30) => Some(Midway),
        (18..=43, 8..=11) | (52..=89, 12..=15) | (52..=89, 23..=26) | (54..=87, 40..=43) => {
            Some(Food)
        }
        (4..=21, 44..=63) | (70..=89, 46..=61) => Some(Stock),
        (35..=69, 55..=57) | (35..=69, 62..=63) => Some(Court),
        (22..=24, 18..=45)
        | (50..=51, 10..=64)
        | (54..=89, 18..=19)
        | (12..=39, 43..=43)
        | (70..=71, 35..=61) => Some(Walk),
        _ => None,
    }
}

fn color(paving: Paving) -> Palette {
    use Paving::*;
    match paving {
        Avenue => AVENUE,
        Walk => WALK,
        Midway => MIDWAY,
        Food => FOOD,
        Stock => STOCK,
        Court => COURT,
        Ring => RING,
    }
}

fn texture(paving: Paving, x: i32, y: i32) -> u8 {
    let noise = (x.wrapping_mul(73) ^ y.wrapping_mul(157)).rem_euclid(17);
    use Paving::*;
    match paving {
        Avenue => {
            let row = y.div_euclid(8);
            let v = y.rem_euclid(8);
            let u = (x + row.rem_euclid(2) * 8).rem_euclid(16);
            if v == 7 || u == 15 {
                3
            } else if v == 0 || u == 0 {
                0
            } else if noise == 0 || (x.div_euclid(16) + row).rem_euclid(3) == 0 {
                2
            } else {
                1
            }
        }
        Walk | Food => {
            let row = y.div_euclid(16);
            let v = y.rem_euclid(16);
            let u = (x + row.rem_euclid(2) * 16).rem_euclid(32);
            if v == 15 || u == 31 {
                2
            } else if (v == 0 || noise == 0) && (x + y).rem_euclid(3) == 0 {
                0
            } else {
                1
            }
        }
        Midway => {
            // Warm buff pavement beneath the carnival booths: small cut
            // joints, with no alternating artificial checkerboard squares.
            let v = y.rem_euclid(8);
            let u = (x + y.div_euclid(8).rem_euclid(2) * 8).rem_euclid(16);
            if (v == 7 || u == 15) && noise > 3 {
                2
            } else if noise == 0 {
                0
            } else {
                1
            }
        }
        Stock => {
            // Raked, packed earth outside the livestock and dairy buildings.
            // No artificial pavement on the actual encounter lawn.
            if y.rem_euclid(8) == 7 && x.rem_euclid(11) < 4 {
                2
            } else if noise <= 1 {
                2
            } else if noise == 5 {
                0
            } else {
                1
            }
        }
        Court => {
            let v = y.rem_euclid(8);
            let u = (x + y.div_euclid(8).rem_euclid(2) * 8).rem_euclid(16);
            if v == 7 || u == 15 {
                2
            } else if v == 0 || noise == 1 {
                0
            } else {
                1
            }
        }
        Ring => {
            // Painted exhibit bays, a central presentation aisle and clear
            // boundaries; all lines are flat, not a new obstacle.
            let (u, v) = (x - 25 * 16, y - 47 * 16);
            let on_line = (4..=5).contains(&u)
                || (14 * 16 - 6..=14 * 16 - 5).contains(&u)
                || (4..=5).contains(&v)
                || (11 * 16 - 6..=11 * 16 - 5).contains(&v)
                || ((u == 6 * 16 || u == 8 * 16) && (16..=160).contains(&v))
                || (((44..=45).contains(&v) || v == 116)
                    && ((12..=80).contains(&u) || (144..=210).contains(&u)));
            if on_line {
                0
            } else if noise == 0 {
                2
            } else {
                1
            }
        }
    }
}

// Six actual benches stand in the food court. Their existing solid upper
// quarters can depict picnic tables; the lower walking quarters remain the
// installed ground, so the player is never blocked by a painted table edge.
fn picnic(x: i32, y: i32) -> bool {
    matches!(
        (x.div_euclid(2) * 2, y.div_euclid(2) * 2),
        (58 | 64 | 70, 28) | (56 | 64 | 72, 32)
    )
}

fn picnic_pixel(x: i32, y: i32) -> u8 {
    match (x, y) {
        // Dark metal frame and its diagonal braces under the two benches.
        (5..=7 | 24..=26, 5..=14) => 3,
        (2..=29, 11 | 15) => 3,
        // Foreground bench: beveled edge and visible wooden slat.
        (2..=29, 12) => 0,
        (2..=29, 13..=14) => 2,
        // Broad table with trim and board seams, seen in the 2D perspective.
        (2..=29, 0 | 9) => 3,
        (1 | 30, 1..=8) => 3,
        (2..=29, 1) => 0,
        (2..=29, 2..=8) if x % 7 == 0 => 3,
        (2..=29, 8) => 2,
        (2..=29, 2..=7) => 0,
        _ => 1,
    }
}
impl<'a> Grounds<'a> {
    pub(super) fn new(source: &ResolvedRenderSource<'a>) -> Option<Self> {
        if source.map.map_name != "MnStateFairgrounds"
            || source.tileset.tileset_id != "mn_state_fair_native"
            || (source.map.attributes.width, source.map.attributes.height) != (48, 36)
        {
            return None;
        }
        Some(Self {
            field: Field {
                map: source.map,
                tileset: source.tileset,
            },
            light: Light::for_time(&source.art_key.time_of_day)?,
        })
    }

    fn surface(&self, x: i32, y: i32) -> Option<Paving> {
        (self.field.cell(x, y)? == "FLOOR").then_some(())?;
        paving(x, y, self.field.block(x, y)?)
    }

    pub(super) fn draw(
        &self,
        [u, v]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (u.div_euclid(2), v.div_euclid(2));
        if block == 0x86
            && picnic(x, y)
            && self.field.cell(x, y) == Some("WALL")
            && tile.priority_from_row.is_none()
        {
            tile.palette = self.light.illuminate([
                [231, 178, 111],
                [255, 247, 206],
                [167, 108, 81],
                [74, 57, 66],
            ]);
            tile.indices = std::array::from_fn(|i| {
                picnic_pixel(
                    (u * 8 + i as i32 % 8).rem_euclid(32),
                    (v * 8 + i as i32 / 8).rem_euclid(32),
                )
            });
            return true;
        } // Require the live collision quadrant. No signs, walls, counters,
        // narrow doors, grass encounters, stairs or fence posts are painted.
        if self.field.cell(x, y) != Some("FLOOR") || tile.priority_from_row.is_some() {
            return false;
        }
        let Some(style) = paving(x, y, block) else {
            return false;
        };
        let sides = [
            self.surface(x - 1, y),
            self.surface(x + 1, y),
            self.surface(x, y - 1),
            self.surface(x, y + 1),
        ];
        tile.palette = self.light.illuminate(color(style));
        tile.indices = std::array::from_fn(|i| {
            let (px, py) = (u * 8 + (i % 8) as i32, v * 8 + (i / 8) as i32);
            let (a, b) = (px.rem_euclid(16), py.rem_euclid(16));
            if style == Paving::Avenue {
                // A continuous curb runs only along the edge of the whole
                // avenue; intersections do not acquire a grid of extra lines.
                let edge = [a, 15 - a, b, 15 - b]
                    .into_iter()
                    .zip(sides)
                    .filter(|(_, adjoining)| *adjoining != Some(style))
                    .map(|(distance, _)| distance)
                    .min()
                    .unwrap_or(16);
                if edge == 0 {
                    return 3;
                } else if edge < 3 {
                    return 0;
                }
            }
            texture(style, px, py)
        });
        true
    }
}
