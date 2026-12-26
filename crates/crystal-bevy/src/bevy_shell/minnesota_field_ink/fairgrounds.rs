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
    // The open north lane is now a single crop-art court, not scattered
    // meadow between unrelated stalls. The pictures themselves are flat
    // floor mosaics, while their judge remains at the actual north stand.
    if (19..=44).contains(&x) && (2..=7).contains(&y) {
        return Some(Court);
    }
    // Lay out the actual wheel queue and the picnic court as continuous
    // walkable festival grounds; unrelated gardens and encounter lawns stay.
    if (4..=9).contains(&x) && (14..=20).contains(&y) {
        return Some(Midway);
    }
    if (55..=75).contains(&x) && (28..=33).contains(&y) {
        return Some(Food);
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
            let rx = u - 7 * 16;
            let ry = v - 5 * 16;
            let radius = rx * rx + ry * ry;
            if (50..=145).contains(&radius) {
                return if (rx + ry).rem_euclid(6) <= 2 { 0 } else { 3 };
            }
            if ry > 7 && ry < 24 && ((rx + ry / 3 + 3).abs() < 3 || (rx - ry / 3 - 3).abs() < 3) {
                return 3;
            }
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
// Each canopy occupies the already-solid wall row immediately north of a
// small counter. Match the location and collision, never paint across a
// vendor aperture, the path, a doorway or a grass encounter.
type Roof = (&'static str, i32, i32, Palette, bool);
const GOLD_ROOF: Palette = [
    [255, 242, 182],
    [238, 169, 74],
    [189, 101, 51],
    [80, 50, 60],
];
const RED_ROOF: Palette = [[255, 239, 191], [237, 108, 86], [168, 50, 65], [71, 37, 53]];
const BLUE_ROOF: Palette = [[242, 247, 221], [95, 177, 207], [46, 94, 151], [35, 40, 77]];
const GREEN_ROOF: Palette = [[246, 241, 174], [137, 188, 91], [47, 121, 87], [32, 61, 58]];
const PLUM_ROOF: Palette = [
    [252, 221, 172],
    [195, 130, 187],
    [119, 74, 142],
    [58, 38, 76],
];
const BOOTH_ROOFS: [Roof; 20] = [
    ("BERRIES", 24, 7, PLUM_ROOF, true),
    ("WATER", 34, 7, BLUE_ROOF, false),
    ("LEMON", 56, 21, GOLD_ROOF, true),
    ("MILK", 64, 21, BLUE_ROOF, false),
    ("CROPS", 72, 21, GREEN_ROOF, false),
    ("BAKE", 80, 21, RED_ROOF, true),
    ("QUIZ", 8, 23, BLUE_ROOF, true),
    ("RINGS", 16, 23, RED_ROOF, true),
    ("BALLS", 24, 23, PLUM_ROOF, true),
    ("PRIZES", 32, 23, GOLD_ROOF, true),
    ("GEAR", 6, 37, BLUE_ROOF, false),
    ("FEED", 14, 37, GREEN_ROOF, false),
    ("HERBS", 54, 39, GREEN_ROOF, false),
    ("CRAFT", 62, 39, PLUM_ROOF, true),
    ("APPLE", 70, 39, RED_ROOF, false),
    ("BLOOMS", 78, 39, PLUM_ROOF, false),
    ("SNACKS", 6, 57, GOLD_ROOF, true),
    ("HONEY", 14, 57, GOLD_ROOF, false),
    ("AID", 78, 57, RED_ROOF, false),
    ("GARDEN", 86, 57, GREEN_ROOF, false),
];
const PRIZE_ROOF: Roof = ("RIBBON", 20, 63, BLUE_ROOF, false);

fn booth_roof(x: i32, y: i32) -> Option<Roof> {
    BOOTH_ROOFS
        .into_iter()
        .chain([PRIZE_ROOF])
        .find(|&(_, left, row, _, _)| y == row && (left..left + 4).contains(&x))
}

// Flat striped tents at the midway, standing-seam roofs on the market
// stands, each marked with a real product or activity in the native glyphs.
fn canopy(px: i32, py: i32, label: &str, stripe: bool) -> u8 {
    use crate::bevy_shell::northstar_journal::glyph;
    if px == 0 || px == 63 || py == 0 || py == 15 {
        return 3;
    }
    if py <= 2 {
        return 0;
    }
    let sign_w = label.len() as i32 * 6 + 4;
    let left = (64 - sign_w) / 2;
    if (left..left + sign_w).contains(&px) && (4..=12).contains(&py) {
        if px == left || px == left + sign_w - 1 || py == 4 || py == 12 {
            return 2;
        }
        let u = px - left - 2;
        if u >= 0
            && (5..=11).contains(&py)
            && let Some(letter) = label.as_bytes().get((u / 6) as usize)
            && u % 6 < 5
            && (glyph(*letter)[(py - 5) as usize] & (16 >> (u % 6))) != 0
        {
            return 0;
        }
        return 3;
    }
    if py == 13 {
        return 0;
    }
    if py == 14 {
        return 2;
    }
    if stripe {
        if (px / 8) % 2 == 0 { 0 } else { 1 }
    } else if (px + py * 2) % 16 == 0 {
        2
    } else {
        1
    }
}

// Two large seed pictures in the north court are deliberately flat. From the
// aisle the player can inspect a stalk of corn and a fish fashioned from
// colored seed mosaics. The nearby crop-art judge asks for these two pictures.
const CORN_SEEDS: [&str; 10] = [
    ".......y........",
    "......yyy.......",
    ".....yyyy.......",
    ".....yyyy.......",
    ".....gyyyg......",
    ".....ggyyg......",
    "..gg..gggg..gg..",
    "...gg.gggg.gg...",
    "...gg...g...gg..",
    ".......gg.......",
];
const FISH_SEEDS: [&str; 10] = [
    "................",
    "......bb........",
    "....bbbbbb......",
    "..bbbbbbbbbb..bb",
    ".bbd.bbbbbbbbbbb",
    ".bbbbbbbbbbbbbbb",
    "..bbbbbbbbbb..bb",
    "....bbbbbb......",
    "......bb........",
    "................",
];
const CORN_PALETTE: Palette = [[244, 221, 169], [236, 179, 56], [57, 125, 76], [97, 58, 48]];
const FISH_PALETTE: Palette = [
    [238, 221, 175],
    [54, 143, 185],
    [98, 191, 177],
    [41, 61, 70],
];

fn mosaic(x: i32, y: i32) -> Option<(i32, i32, bool)> {
    if !(2..=5).contains(&y) {
        return None;
    }
    if (23..=30).contains(&x) {
        Some((23, 2, false))
    } else if (35..=42).contains(&x) {
        Some((35, 2, true))
    } else {
        None
    }
}

fn seed_pixel(px: i32, py: i32, fish: bool) -> u8 {
    // Each panel is 128 by 64. A flat, patterned border frames the artwork
    // rather than suggesting a solid obstacle over a traversable tile.
    if !(2..=125).contains(&px) || !(2..=61).contains(&py) {
        return 3;
    }
    if !(5..=122).contains(&px) || !(5..=58).contains(&py) {
        return if (px + py) % 4 < 2 { 1 } else { 2 };
    }
    // Individual seeds repeat within the 6px squares of a larger image.
    let (u, v) = (px - 16, py - 7);
    if u < 0 || v < 0 || u >= 96 || v >= 50 {
        return 0;
    }
    let art = if fish { &FISH_SEEDS } else { &CORN_SEEDS };
    let seed = art[(v / 5) as usize].as_bytes()[(u / 6) as usize];
    if seed == b'.' || (u % 3 == 0 && v % 3 == 0) {
        return 0;
    }
    match seed {
        b'y' | b'b' => 1,
        b'g' => 2,
        b'd' => 3,
        _ => 0,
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
        if let Some((label, left, row, palette, stripe)) = booth_roof(x, y)
            && self.field.cell(x, y) == Some("WALL")
            && self.field.cell(x, y + 2) == Some("COUNTER")
        {
            tile.palette = self.light.illuminate(palette);
            tile.indices = std::array::from_fn(|i| {
                canopy(
                    u * 8 + i as i32 % 8 - left * 16,
                    v * 8 + i as i32 / 8 - row * 16,
                    label,
                    stripe,
                )
            });
            return true;
        }
        if let Some((left, row, fish)) = mosaic(x, y)
            && self.field.cell(x, y) == Some("FLOOR")
        {
            tile.priority_from_row = None;
            tile.palette = self
                .light
                .illuminate(if fish { FISH_PALETTE } else { CORN_PALETTE });
            tile.indices = std::array::from_fn(|i| {
                seed_pixel(
                    u * 8 + i as i32 % 8 - left * 16,
                    v * 8 + i as i32 / 8 - row * 16,
                    fish,
                )
            });
            return true;
        }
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
