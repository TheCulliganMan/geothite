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
    snow: bool,
}

use crystal_render_api::fair_surface::{Paving, paving, Waymark as Mark, waymark, WAY_RED, WAY_GOLD, WAY_GREEN};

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
    [251, 224, 174],
    [211, 171, 130],
    [184, 130, 105],
    [119, 88, 91],
];
const FOOD: Palette = [
    [246, 239, 214],
    [194, 206, 188],
    [155, 178, 165],
    [97, 132, 131],
];
const STOCK: Palette = [
    [243, 219, 171],
    [226, 193, 139],
    [196, 159, 116],
    [164, 131, 107],
];
const COURT: Palette = [
    [249, 233, 180],
    [218, 191, 145],
    [180, 140, 111],
    [118, 96, 93],
];
const RING: Palette = [
    [249, 236, 198],
    [230, 203, 151],
    [217, 188, 133],
    [169, 127, 91],
];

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
        Food => {
            // Square limestone flags interrupted by narrow sea-green
            // mosaic joints. The small inner corner diamond makes the
            // food court distinct from the carnival's terracotta.
            let v = y.rem_euclid(12);
            let u = (x + y.div_euclid(12).rem_euclid(2) * 12).rem_euclid(24);
            if v == 11 || u == 23 {
                3
            } else if v == 0 || u == 0 {
                0
            } else if (u - 12).abs() + (v - 6).abs() == 2 || noise == 0 {
                2
            } else {
                1
            }
        }
        Walk => {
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
            // Herringbone terracotta in the midway; alternating diagonal
            // keys are a deliberate arcade material, not generic sand.
            let band = (x - y).div_euclid(8);
            let u = if band.rem_euclid(2) == 0 {
                (x + y).rem_euclid(16)
            } else {
                (x - y).rem_euclid(16)
            };
            let v = if band.rem_euclid(2) == 0 {
                (x - y).rem_euclid(8)
            } else {
                (x + y).rem_euclid(8)
            };
            if v == 7 || u == 15 {
                3
            } else if v == 0 || u == 0 {
                0
            } else if noise == 0 || band.rem_euclid(5) == 2 {
                2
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
            // The horticultural and ribbon courts have large glazed
            // squares, each with a tiny inlaid seed-cross in the center.
            let u = x.rem_euclid(16);
            let v = y.rem_euclid(16);
            if u == 15 || v == 15 {
                3
            } else if u == 0 || v == 0 {
                0
            } else if ((u - 8).abs() <= 1 && (6..=10).contains(&v))
                || ((v - 8).abs() <= 1 && (6..=10).contains(&u))
            {
                2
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

// Only the upper four-pixel crown of the native booth is exposed roof.
// The four-ink art shares its light ink with label text, so give the top
// 8px tile a dedicated ice index without changing any sign or lower fascia.
fn snowy_canopy(px:i32,py:i32,label:&str,stripe:bool)->u8 {
    let clear=canopy(px,py,label,stripe);
    if py>=8{return clear;}
    if (1..63).contains(&px) && (py==1||py==2||py==3&&(px.div_euclid(4).rem_euclid(5)<2)) {return 1;}
    if clear==1 {2}else{clear}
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

// The seed art is a flat, traversable floor in the north exhibition court.
// Snow caught between the colored kernels makes the ground read as winter,
// while the corn's golden/green silhouette and the fish's blue eye and body
// remain recognizable to the judge and player. Every seed index is preserved.
const CORN_FROST: Palette = [[232,244,249],[205,169,96],[89,133,105],[85,96,104]];
const FISH_FROST: Palette = [[232,244,249],[90,151,181],[133,185,178],[66,94,112]];
fn mosaic_palette(fish:bool,snow:bool,light:Light)->Palette {
    light.illuminate(match (fish,snow) {
        (false,false)=>CORN_PALETTE,(true,false)=>FISH_PALETTE,
        (false,true)=>CORN_FROST,(true,true)=>FISH_FROST,
    })
}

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
fn word_pixel(label: &str, x: i32, y: i32, scale: i32) -> bool {
    use crate::bevy_shell::northstar_journal::glyph;
    if x < 0 || y < 0 || y >= 7 * scale {
        return false;
    }
    let glyph_x = x / scale;
    let Some(&letter) = label.as_bytes().get((glyph_x / 6) as usize) else {
        return false;
    };
    glyph_x % 6 < 5 && glyph(letter)[(y / scale) as usize] & (16 >> (glyph_x % 6)) != 0
}

// The source Waymarks are flat direction paint embedded in the real
// pedestrian aisle, never vertical sheltered signs. Snow banks the
// authentic 2px outside course. The traveled label field is kept visible
// through thin, subdued cold pavement rather than burying the arrow/text.
fn waymark_palette(m:Mark,snow:bool,light:Light)->Palette {
    let mut colors=m.colors;
    if snow {
        colors[0]=[239,247,248]; // high contrast readable letters and arrow
        let blend=|old:[u8;3],cold:[u8;3],n:u16,d:u16|std::array::from_fn(|i|
            ((u16::from(old[i])*(d-n)+u16::from(cold[i])*n+d/2)/d) as u8);
        colors[1]=blend(colors[1],[194,218,229],2,3);
        colors[2]=[211,229,239]; // the exact exposed outer snow course
        colors[3]=blend(colors[3],[128,150,167],1,4);
    }
    light.illuminate(colors)
}

fn direction_pixel(m: Mark, px: i32, py: i32) -> u8 {
    let w = m.w * 16;
    let h = m.h * 16;
    if px < 2 || px >= w - 2 || py < 2 || py >= h - 2 {
        return 2;
    }
    if px < 4 || px >= w - 4 || py < 4 || py >= h - 4 {
        return 0;
    }
    let scale = if m.label.len() as i32 * 12 + 26 <= w {
        2
    } else {
        1
    };
    let text_width = m.label.len() as i32 * 6 * scale;
    let text_x = (w - text_width - 19) / 2;
    let text_y = (h - 7 * scale) / 2;
    if word_pixel(m.label, px - text_x, py - text_y, scale) {
        return 0;
    }
    let (dx, dy) = (px - (w - 16), py - h / 2);
    let (u, v) = match m.arrow {
        '^' => (dx, -dy),
        '<' => (dy, -dx),
        _ => (dx, dy),
    };
    if u.abs() <= 2 && (-8..=1).contains(&v) || (0..=8).contains(&v) && u.abs() <= 8 - v {
        return 0;
    }
    if py == 5 || py == h - 6 {
        return 1;
    }
    3
}

// A real line for roasting corn, and an open picnic meeting spot between
// the existing picnic tables. The dashes are pavement paint, not ropes or
// fences, so passing players and moving visitors keep their own tile rights.
fn queue_mark(x: i32, y: i32) -> Option<(i32, i32, i32, i32, Palette)> {
    for (left, top, w, h, colors) in [
        (57, 14, 6, 5, WAY_GOLD),
        (60, 30, 10, 2, WAY_GREEN),
        (4, 18, 6, 2, WAY_RED),
    ] {
        if (left..left + w).contains(&x) && (top..top + h).contains(&y) {
            return Some((left, top, w, h, colors));
        }
    }
    None
}
fn court_lane(px: i32, py: i32, width: i32, height: i32) -> u8 {
    let (w, h) = (width * 16, height * 16);
    if px < 2 || px >= w - 2 || py < 2 || py >= h - 2 {
        2
    } else if (3..=4).contains(&px)
        || (w - 5..=w - 4).contains(&px)
        || ((px - w / 2).abs() <= 1 && py % 12 < 6)
    {
        0
    } else if py % 16 == 15 || (px + (py / 16) * 8) % 32 == 31 {
        2
    } else {
        1
    }
}

// The horticulture court has intentional flower rows across the existing
// decorative grass rather than isolated flower stamps scattered at random.
// Maintain the crossing between the two rows as ordinary floor.
const FLOWER_WARM: Palette = [
    [248, 223, 120],
    [221, 95, 90],
    [112, 173, 94],
    [70, 120, 76],
];
const FLOWER_COOL: Palette = [
    [248, 231, 163],
    [166, 114, 180],
    [120, 175, 92],
    [70, 120, 76],
];
// Outdoor display beds go dormant under settled snow. Preserve the row
// artwork with muted seed heads and stems, but give it a snow backing instead
// of coating every index with the generic lawn palette (index 2 is the soil).
const FLOWER_FROST: Palette = [
    [236, 242, 245],
    [182, 168, 158],
    [221, 237, 245],
    [136, 162, 175],
];
fn show_garden(x: i32, y: i32) -> Option<(i32, Palette)> {
    if !(47..=51).contains(&y) {
        return None;
    }
    for (left, palette) in [(52, FLOWER_WARM), (59, FLOWER_COOL), (66, FLOWER_WARM)] {
        if (left..left + 4).contains(&x) {
            return Some((left, palette));
        }
    }
    None
}
fn flower_row(px: i32, py: i32) -> u8 {
    if px < 3 || px >= 61 || py < 3 || py >= 77 {
        return 2;
    }
    let row = (py / 12).rem_euclid(2);
    let u = (px + row * 6).rem_euclid(12) - 6;
    let v = py.rem_euclid(12) - 4;
    match (u.abs(), v.abs()) {
        (0, 0) => 0,
        (0, 1 | 2) | (1 | 2, 0) | (1, 1) => 1,
        (0, 3..=5) => 3,
        (1, 3 | 4) | (2, 4) => 2,
        _ if (px + py * 3) % 11 == 0 => 3,
        _ => 2,
    }
}
impl<'a> Grounds<'a> {
    pub(super) fn new(source: &ResolvedRenderSource<'a>, snow: bool) -> Option<Self> {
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
            snow,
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
            let mut palette=palette;
            if self.snow && v*8-row*16<8 {palette[1]=[233,246,249];}
            tile.palette = self.light.illuminate(palette);
            tile.indices = std::array::from_fn(|i| {
                (if self.snow {snowy_canopy}else{canopy})(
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
            tile.palette = mosaic_palette(fish,self.snow,self.light);
            tile.indices = std::array::from_fn(|i| {
                seed_pixel(
                    u * 8 + i as i32 % 8 - left * 16,
                    v * 8 + i as i32 / 8 - row * 16,
                    fish,
                )
            });
            return true;
        }
        if self.field.cell(x, y) == Some("FLOOR") {
            if let Some(mark) = waymark(x, y) {
                tile.priority_from_row = None;
                tile.palette = waymark_palette(mark,self.snow,self.light);
                tile.indices = std::array::from_fn(|i| {
                    direction_pixel(
                        mark,
                        u * 8 + i as i32 % 8 - mark.x * 16,
                        v * 8 + i as i32 / 8 - mark.y * 16,
                    )
                });
                return true;
            }
            if let Some((left, top, w, h, colors)) = queue_mark(x, y) {
                tile.priority_from_row = None;
                tile.palette = self.light.illuminate(colors);
                tile.indices = std::array::from_fn(|i| {
                    court_lane(
                        u * 8 + i as i32 % 8 - left * 16,
                        v * 8 + i as i32 / 8 - top * 16,
                        w,
                        h,
                    )
                });
                if self.snow {
                    // Court paint is visible through a thin coating, not a
                    // bright summer-colored rectangle in a snowy street.
                    let frost = self.light.illuminate([
                        [230, 243, 248],
                        [214, 228, 239],
                        [156, 177, 199],
                        [104, 127, 151],
                    ]);
                    for (color, ice) in tile.palette.iter_mut().zip(frost) {
                        for (channel, value) in color.iter_mut().zip(ice) {
                            *channel = ((u16::from(*channel) + 3 * u16::from(value) + 2) / 4) as u8;
                        }
                    }
                }
                return true;
            }
            if let Some((left, colors)) = show_garden(x, y) {
                tile.priority_from_row = None;
                tile.palette = self
                    .light
                    .illuminate(if self.snow { FLOWER_FROST } else { colors });
                tile.indices = std::array::from_fn(|i| {
                    flower_row(
                        u * 8 + i as i32 % 8 - left * 16,
                        v * 8 + i as i32 / 8 - 47 * 16,
                    )
                });
                return true;
            }
        }
        if block == 0x86
            && picnic(x, y)
            && self.field.cell(x, y) == Some("WALL")
            && tile.priority_from_row.is_none()
        {
            tile.palette = self.light.illuminate(if self.snow {
                [[234,244,246],[222,234,239],[151,132,115],[74,57,66]]
            }else{[
                [231, 178, 111],
                [255, 247, 206],
                [167, 108, 81],
                [74, 57, 66],
            ]});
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
            if matches!(
                style,
                Paving::Avenue | Paving::Midway | Paving::Food | Paving::Court
            ) {
                // One consistent perimeter emphasizes the festival's
                // districts. Internal tiles don't acquire a grid of curbs.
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
        if self.snow {
            super::winter_streets::coat(tile, self.light, super::winter_streets::Material::Stone);
        }
        true
    }
}

#[cfg(test)]
mod district_tests {
    use super::*;
    #[test]
    fn seed_mosaic_snow_preserves_all_seed_ink_and_clear_palette_in_day_and_night() {
        for fish in [false,true] {for light in [Light::Day,Light::Night] {
            let clear=mosaic_palette(fish,false,light);let snowy=mosaic_palette(fish,true,light);
            assert_eq!(clear,light.illuminate(if fish{FISH_PALETTE}else{CORN_PALETTE}));
            assert_eq!(snowy[0],light.illuminate([[232,244,249];4])[0]);
            let mut counts=[0;4];
            for y in 0..64 {for x in 0..128 {let ix=seed_pixel(x,y,fish);counts[ix as usize]+=1;}}
            assert_eq!(counts.iter().sum::<usize>(),8192);
            assert_eq!(counts,if fish{[4532,2349,533,778]}else{[5174,989,1277,752]});
            assert_ne!(clear,snowy);
            if fish {assert!(snowy[1][2]>snowy[1][0]&&snowy[2][1]>snowy[2][0]);}
            else {
                assert!(snowy[2][1]>snowy[2][0]);
                // The global night light is blue, but corn still reads
                // significantly warmer than the corresponding fish pigment.
                if matches!(light,Light::Day){assert!(snowy[1][0]>snowy[1][2]);}
                assert!(snowy[1][0]>mosaic_palette(true,true,light)[1][0]);
            }
            let left=if fish{35}else{23};for y in 2..=5 {for x in left..left+8 {assert_eq!(mosaic(x,y),Some((left,2,fish)));}}
            assert!(mosaic(left,1).is_none());assert!(mosaic(left+8,2).is_none());
        }}
    }
    #[test]
    fn native_floor_waymark_snow_retains_every_readable_arrow_and_clipped_border() {
        use crystal_render_api::fair_surface::WAYMARKS;
        let mut cells=0;
        for mark in WAYMARKS {
            cells+=mark.w*mark.h;
            for light in [Light::Day,Light::Night] {
                assert_eq!(waymark_palette(mark,false,light),light.illuminate(mark.colors));
                let p=waymark_palette(mark,true,light);
                assert_eq!(p[2],light.illuminate([[211,229,239];4])[0]);
                let luminance=|c:[u8;3]|u16::from(c[0])*3+u16::from(c[1])*6+u16::from(c[2]);
                assert!(luminance(p[0])>luminance(p[3])+600,"{} remains readable under clock light",mark.label);
                let mut counts=[0;4];
                for y in 0..mark.h*16 {for x in 0..mark.w*16 {let k=direction_pixel(mark,x,y);counts[k as usize]+=1;
                    if x<2||y<2||x>=mark.w*16-2||y>=mark.h*16-2 {assert_eq!(k,2);}
                }}
                assert!(counts[0]>350&&counts[3]>500&&counts[2]>300,"{} {counts:?}",mark.label);
            }
        }
        assert_eq!(cells,80);
    }
    #[test]
    fn all_21_native_counter_roofs_have_snow_but_no_label_or_service_change() {
        for (label,_,_,_,stripe) in BOOTH_ROOFS.into_iter().chain([PRIZE_ROOF]) {
            let width=label.len()as i32*6+4;let left=(64-width)/2;
            let powder=(1..63).flat_map(|x|(1..=2).map(move|y|(x,y))).filter(|&(x,y)|snowy_canopy(x,y,label,stripe)==1).count();
            assert_eq!(powder,124);
            for x in left..left+width {for y in 4..=12{assert_eq!(snowy_canopy(x,y,label,stripe),canopy(x,y,label,stripe),"native label {label}");}}
            for x in 0..64 {for y in 8..16{assert_eq!(snowy_canopy(x,y,label,stripe),canopy(x,y,label,stripe));}}
        }
    }

    #[test]
    fn paved_festival_aisles_keep_native_encounters_and_distinct_craft() {
        assert_eq!(paving(70, 18, 2), Some(Paving::Food));
        assert_eq!(paving(18, 30, 1), Some(Paving::Midway));
        for b in [3, 4, 5, 7, 0x86] {
            assert_eq!(paving(70, 18, b), None);
            assert_eq!(paving(18, 30, b), None);
        }
        let art = |p| {
            (0..32)
                .flat_map(|y| (0..32).map(move |x| texture(p, x, y)))
                .collect::<Vec<_>>()
        };
        assert_ne!(art(Paving::Food), art(Paving::Walk));
        assert_ne!(art(Paving::Avenue), art(Paving::Midway));
        assert_ne!(art(Paving::Court), art(Paving::Food));
    }
}
