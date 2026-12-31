//! Native pixel ink for exposed Minnesota bedrock, not a map/collision overlay.
//! The contours, joints and mineral bands operate in continuous world pixels,
//! rather than stamping the same 32px decorative tile everywhere.

pub(super) type Color = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stone {
    Iron,
    Basalt,
    Granite,
    Shield,
    Moraine,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Left,
    Right,
    WestTurn,
    EastTurn,
    SouthWest,
    SouthEast,
    LowerWest,
    LowerEast,
    UpperEast,
    Crown,
    Flat,
    Foot,
    Buttress,
    Boulder,
    Scree,
}

/// The reviewed native rock families (not stairs, signs, cave entrances, water,
/// shrubs, or pebbles). Some banks already use all 256 IDs, so no logical glyph
/// is allocated and old dynamic saved blocks remain native.
pub(super) fn shape(bank: &str, id: u16) -> Option<Shape> {
    // These bank-specific plateau interiors are weathered rock, not generic
    // dirt paths. Keep the granular pixels, but make them the same mineral
    // as the surrounding cliff rather than isolated orange squares.
    if super::super::super::route_geology::scree(bank, id) {
        return Some(Shape::Scree);
    }
    let normal = match bank {
        "mn_winter_iron_range"
        | "mn_north_shore"
        | "mn_outdoor_winter_stairs"
        | "mn_winter_north_shore"
        | "mn_outdoor_johto_stairs"
        | "mn_winter_tamarack" => id,
        "mn_iron_descent_thaw" => match id {
            0x96..=0xa0 => id - 0x2e,
            0xba..=0xc4 => id - 0x52,
            0x8b | 0xaf => 0x0a,
            0xa9 => return Some(Shape::UpperEast),
            0xd7 | 0xe6 => 0x72,
            _ => id,
        },
        "mn_winter_gunflint" => match id {
            0x29..=0x32 => id + 0x3f,
            // Native Gunflint has two distinct bottom-face tiles.
            0x4a => 0x72,
            _ => return None,
        },
        "mn_tamarack_thaw" => match id {
            0x9e..=0xa8 => id - 0x36,
            0xc8 => 0x69,
            0xca => 0x6b,
            0xcc => 0x6d,
            _ => return None,
        },
        _ => return None,
    };
    Some(match normal {
        0x68 => Shape::Left,
        0x69 => Shape::Right,
        0x6a => Shape::WestTurn,
        0x6b => Shape::EastTurn,
        0x6c => Shape::SouthWest,
        0x6d => Shape::SouthEast,
        0x6e => Shape::LowerWest,
        0x6f => Shape::LowerEast,
        0x70 => Shape::Crown,
        0x71 => Shape::Flat,
        0x72 => Shape::Foot,
        // The blind end beside Knife River and Stoney Point is all
        // exposed basalt. It has no walkable half or flat cap.
        0x88 if bank == "mn_north_shore" => Shape::Buttress,
        0x0a | 0x90 if (normal == 0x0a || bank == "mn_winter_iron_range") => Shape::Boulder,
        _ => return None,
    })
}

pub(super) fn material(map: &str) -> Option<Stone> {
    // Distinct geology, drawn only on selected numbered outdoor routes.
    if map.starts_with("MnR09C") || map.starts_with("MnR10C") {
        Some(Stone::Iron)
    } else if map.starts_with("MnR11C") {
        Some(Stone::Basalt)
    } else if map.starts_with("MnR13C") {
        Some(Stone::Shield)
    } else if map.starts_with("MnR12C") {
        Some(Stone::Granite)
    } else if map.starts_with("MnR19C") || map.starts_with("MnR20C") {
        Some(Stone::Moraine)
    } else {
        None
    }
}

struct Finish {
    base: Color,
    pale: Color,
    seam: Color,
    layer: Color,
    ore: Color,
    shade: Color,
    rim: Color,
    lichen: Color,
}
fn finish(stone: Stone, snow: bool) -> Finish {
    if snow && stone == Stone::Shield {
        return Finish {
            base: [211, 225, 231],
            pale: [245, 249, 247],
            seam: [113, 142, 158],
            layer: [177, 199, 211],
            ore: [165, 151, 157],
            shade: [58, 72, 88],
            rim: [216, 233, 239],
            lichen: [166, 187, 192],
        };
    }
    if snow {
        // Snow settles on upper rock, not the near-vertical faces. Blue exposed
        // seams and a small warm mineral note prevent a monochrome white shelf.
        return Finish {
            base: [214, 230, 239],
            pale: [244, 249, 247],
            seam: [157, 183, 195],
            layer: [198, 218, 230],
            ore: match stone {
                Stone::Iron => [166, 138, 132],
                Stone::Basalt => [110, 148, 165],
                Stone::Granite | Stone::Shield => [161, 149, 161],
                Stone::Moraine => [171, 161, 146],
            },
            shade: [59, 77, 94],
            rim: [195, 218, 231],
            lichen: [187, 206, 218],
        };
    }
    match stone {
        Stone::Iron => Finish {
            base: [188, 139, 109],
            pale: [222, 178, 134],
            seam: [142, 91, 81],
            layer: [177, 119, 93],
            ore: [166, 83, 67],
            shade: [70, 53, 60],
            rim: [229, 187, 144],
            lichen: [128, 147, 89],
        },
        Stone::Basalt => Finish {
            base: [129, 150, 145],
            pale: [162, 177, 165],
            seam: [83, 105, 109],
            layer: [111, 131, 132],
            ore: [153, 111, 91],
            shade: [43, 65, 73],
            rim: [184, 195, 174],
            lichen: [134, 155, 99],
        },
        Stone::Granite => Finish {
            base: [186, 170, 157],
            pale: [218, 202, 177],
            seam: [139, 119, 121],
            layer: [171, 153, 145],
            ore: [174, 123, 111],
            shade: [77, 66, 79],
            rim: [230, 213, 188],
            lichen: [135, 150, 96],
        },
        Stone::Shield => Finish {
            base: [177, 164, 154],
            pale: [218, 205, 180],
            seam: [104, 94, 103],
            layer: [144, 133, 133],
            ore: [177, 129, 121],
            shade: [62, 53, 67],
            rim: [223, 208, 184],
            lichen: [113, 141, 91],
        },
        Stone::Moraine => Finish {
            base: [193, 167, 124],
            pale: [222, 196, 153],
            seam: [150, 125, 98],
            layer: [180, 151, 111],
            ore: [170, 119, 87],
            shade: [84, 68, 68],
            rim: [230, 207, 157],
            lichen: [135, 153, 88],
        },
    }
}

fn mix(a: Color, b: Color, n: u16) -> Color {
    std::array::from_fn(|i| ((u16::from(a[i]) * (16 - n) + u16::from(b[i]) * n + 8) / 16) as u8)
}

fn resolve(shape: Shape, x: i32, y: i32) -> bool {
    match shape {
        Shape::Left | Shape::WestTurn => x >= 16,
        Shape::Right | Shape::EastTurn => x < 16,
        Shape::SouthWest => x >= 16 && y < 16,
        Shape::SouthEast => x < 16 && y < 16,
        Shape::LowerWest => x >= 16 || y < 16,
        Shape::LowerEast => x < 16 || y < 16,
        Shape::UpperEast => x < 16 || y >= 16,
        Shape::Crown => y >= 5,
        Shape::Flat => true,
        Shape::Foot => y < 16,
        Shape::Buttress | Shape::Boulder | Shape::Scree => false,
    }
}

// Hand-drawn, almost flat granite fractures; small enough not to imply a new
// collision object. This anisotropic set of flakes sits inside a plate, not on
// every tile. Pattern never crosses a face, stair, cliff edge or unrelated art.
const FLAKE: [&str; 8] = [
    "......h.........",
    "....hh+hh.......",
    "...h+++~~h......",
    "..h++~~~===h....",
    "...s~~===s......",
    ".....ssss.......",
    "........s.......",
    "................",
];
const LICHEN: [&str; 7] = [
    "...l........",
    "..ll...l....",
    "..llll.ll...",
    "....ll.ll...",
    ".....l......",
    ".......l....",
    "............",
];

// Keep the exposed minerals in chart space: uneven, angular cleavage,
// interrupted hairline fractures, and small crystalline chips instead of
// a regular tiled slab grid. All silhouette/face permissions stay native.
fn shield_hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b) ^ seed;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

#[derive(Clone, Copy)]
struct ShieldSeed {
    x: i32,
    y: i32,
    hash: u32,
    column: i32,
    row: i32,
}

fn shield_seed(column: i32, row: i32) -> ShieldSeed {
    let hash = shield_hash(column, row, 0x6d8cb43d);
    ShieldSeed {
        x: column * 39 + 8 + ((hash & 31) * 23 / 31) as i32,
        y: row * 29 + 5 + (((hash >> 8) & 31) * 20 / 31) as i32,
        hash,
        column,
        row,
    }
}

struct ShieldSeedCell {
    column: i32,
    row: i32,
    seeds: [ShieldSeed; 9],
}

// Raster glyphs repeatedly query the same small neighborhood. Cache only
// its nine deterministic seeds per thread, not arbitrary world pixels or
// a map-sized texture. Cache contents cannot change the result or seam.
std::thread_local! {
    static SHIELD_SEEDS: std::cell::RefCell<Option<ShieldSeedCell>> =
        const { std::cell::RefCell::new(None) };
}

type ShieldFacet = (i32, u32, i32, i32);
fn shield_facets(x: i32, y: i32) -> (ShieldFacet, ShieldFacet) {
    let u = x - y.div_euclid(5);
    let v = y + x.div_euclid(6);
    let (column, row) = (u.div_euclid(39), v.div_euclid(29));
    SHIELD_SEEDS.with(|stored| {
        let mut cached = stored.borrow_mut();
        if cached
            .as_ref()
            .is_none_or(|cell| cell.column != column || cell.row != row)
        {
            *cached = Some(ShieldSeedCell {
                column,
                row,
                seeds: std::array::from_fn(|i| {
                    shield_seed(column + i as i32 % 3 - 1, row + i as i32 / 3 - 1)
                }),
            });
        }
        let mut best = (i32::MAX, u32::MAX, i32::MAX, i32::MAX);
        let mut other = best;
        for seed in &cached.as_ref().expect("Shield seed cell").seeds {
            let (dx, dy) = (u - seed.x, v - seed.y);
            let candidate = (dx * dx + dy * dy, seed.hash, seed.column, seed.row);
            if candidate < best {
                other = best;
                best = candidate;
            } else if candidate < other {
                other = candidate;
            }
        }
        (best, other)
    })
}

fn shield_value(x: i32, y: i32, width: i32, height: i32, seed: u32) -> u32 {
    let (qx, qy) = (x.div_euclid(width), y.div_euclid(height));
    let fade = |t: u32| t * t * (768 - 2 * t) / 65536;
    let u = fade((x.rem_euclid(width) * 256 / width) as u32);
    let v = fade((y.rem_euclid(height) * 256 / height) as u32);
    let lerp = |a: u32, b: u32, t: u32| (a * (256 - t) + b * t + 128) / 256;
    let q = |i, j| shield_hash(i, j, seed) >> 24;
    lerp(
        lerp(q(qx, qy), q(qx + 1, qy), u),
        lerp(q(qx, qy + 1), q(qx + 1, qy + 1), u),
        v,
    )
}

// Small, asymmetric angular mineral clusters. They are deliberately only
// color on the existing flat cap, not an interactive boulder or tree.
fn shield_chip(x: i32, y: i32) -> Option<(u32, i8)> {
    let (qx, rx) = (x.div_euclid(13), x.rem_euclid(13));
    let (qy, ry) = (y.div_euclid(12), y.rem_euclid(12));
    let h = shield_hash(qx, qy, 0xf9d25c81);
    if h % 100 >= 61 {
        return None;
    }
    let cx = 3 + (((h >> 8) & 7) % 7) as i32;
    let cy = 3 + (((h >> 11) & 7) % 6) as i32;
    let (dx, dy) = (rx - cx, ry - cy);
    let size = 2 + (((h >> 17) & 3) % 3) as i32;
    let inside = match (h >> 14) & 3 {
        0 => dx.abs() * 2 + dy.abs() * 3 <= size * 3 + 1,
        1 => (dx + dy.div_euclid(2)).abs() + 2 * dy.abs() <= size + 2,
        2 => dx.abs() * 3 + dy.abs() * 2 <= size * 3 && dx - dy <= size,
        _ => dx.abs() + dy.abs() <= size && dx + dy <= size - 1,
    };
    if !inside {
        return None;
    }
    let edge = dx.abs() + dy.abs() >= size;
    let grain = shield_hash(x, y, h) & 7;
    let relief = if (dy < 0 || dx < 0) && edge && grain > 2 {
        -1
    } else if edge && grain > 3 {
        1
    } else {
        0
    };
    Some(((h >> 20) & 7, relief))
}

/// Canadian Shield granite: sharp, uneven mineral planes are visible at
/// native pixel scale. Winter chips expose cool shale/crystalline frost,
/// retaining the same fracture coordinates and avoiding warm pink blotches.
fn shield(snow: bool, x: i32, y: i32) -> Color {
    let f = finish(Stone::Shield, snow);
    let cool = [158, 180, 193];
    let ((da, ha, ia, ja), (db, hb, ib, jb)) = shield_facets(x, y);
    let mut color = match (ha >> 16) & 7 {
        0 => f.base,
        1 => mix(f.base, f.pale, 4),
        2 => mix(f.base, f.layer, 5),
        3 => mix(f.base, f.seam, 3),
        4 => mix(f.base, f.pale, 2),
        5 => mix(f.base, f.layer, 3),
        6 => mix(f.base, f.pale, 5),
        _ => mix(f.base, if snow { cool } else { f.ore }, 2),
    };
    let dist = db - da;
    let along = if (ia - ib).abs() >= (ja - jb).abs() {
        x + y.div_euclid(4)
    } else {
        y + x.div_euclid(3)
    };
    let seam_mask = (shield_hash(
        along.div_euclid(13),
        ia.min(ib) * 17 + ja.min(jb),
        0x8aac14b3,
    ) >> 24)
        > 62;
    if (ha ^ hb) & 7 < 5 && seam_mask {
        if dist < 20 {
            color = mix(color, f.seam, if snow { 9 } else { 12 });
        } else if dist < 37 {
            color = mix(color, f.pale, 10);
        } else if dist < 52 {
            color = mix(color, f.layer, 3);
        }
    }
    let c = shield_value(x, y + x.div_euclid(7), 67, 22, 0x47d30ac9);
    if (123..=126).contains(&c) && dist > 90 && (ha >> 6) & 3 == 0 {
        color = mix(color, f.seam, 6);
    }
    if let Some((kind, relief)) = shield_chip(x, y) {
        let target = match kind {
            0 | 1 | 4 => f.pale,
            2 | 3 => f.seam,
            5 | 6 => {
                if snow {
                    cool
                } else {
                    f.ore
                }
            }
            _ => {
                if snow {
                    f.layer
                } else {
                    f.lichen
                }
            }
        };
        color = mix(color, target, if kind >= 5 { 5 } else { 7 });
        if relief < 0 {
            color = mix(color, f.pale, 5);
        } else if relief > 0 {
            color = mix(color, f.seam, 4);
        }
    }
    let grain = shield_hash(x, y, 0xa7b51c93) & 255;
    if grain < 10 {
        mix(color, f.pale, 8)
    } else if grain > 245 {
        mix(color, f.seam, 6)
    } else {
        color
    }
}

// Rim sits INSIDE the authentic 32 x 128 px spring; the untouched central
// channel retains actual water animation or frozen water art. No new terrain,
// object, tile or collision is created. Jagged rim depth is 2-4 pixels.
pub(super) fn spring_rim(frozen: bool, rgb: Color, time: &str, x: i32, y: i32) -> Color {
    if !(0..32).contains(&x) || !(0..128).contains(&y) {
        return rgb;
    }
    let d = x.min(31 - x).min(y.min(127 - y));
    let along = if x.min(31 - x) < y.min(127 - y) { y } else { x };
    let width = [2, 3, 3, 4, 3, 2, 2][along.div_euclid(5).rem_euclid(7) as usize];
    if d >= width {
        return rgb;
    }
    let f = finish(Stone::Shield, frozen);
    let c = if d == 0 {
        mix(f.seam, f.shade, 5)
    } else if d == 1 {
        if frozen { f.rim } else { f.layer }
    } else if frozen {
        mix(f.base, f.pale, 8)
    } else {
        mix(f.seam, [65, 125, 143], 9)
    };
    if d == width - 1 {
        mix(rgb, light(c, time), 12)
    } else {
        light(c, time)
    }
}

/// Stepped, lithographic rock plates. Broad strata sag across the ridge then
/// break along short seams; different material changes the period and mineral
/// tone, not the silhouette. Ground facets have low contrast; actual wall and
/// ledge collision always remains visually dominant.
fn top(stone: Stone, snow: bool, x: i32, y: i32) -> Color {
    if stone == Stone::Shield {
        return shield(snow, x, y);
    }
    let f = finish(stone, snow);
    let period = match stone {
        Stone::Iron => 53,
        Stone::Basalt => 66,
        Stone::Granite | Stone::Shield => 71,
        Stone::Moraine => 61,
    };
    let bend = [0, 0, 1, 2, 3, 4, 5, 5, 4, 3, 2, 1][(x.div_euclid(11).rem_euclid(12)) as usize];
    let tilt = match stone {
        Stone::Iron => x.div_euclid(7),
        Stone::Basalt => x.div_euclid(11),
        Stone::Granite | Stone::Shield => -x.div_euclid(17),
        Stone::Moraine => x.div_euclid(19),
    };
    let z = y + tilt + bend;
    let layer = z.div_euclid(period);
    let b = z.rem_euclid(period);
    let mineral = (layer + x.div_euclid(173)).rem_euclid(4) == 0;
    // Slabs have irregular broad sun-facing facets, interrupted by a near
    // vertical joint. The shifts come from an authored eight-plate sequence
    // shared along the bed, not random flecks in every tiny tile.
    let span = 61 + (layer.rem_euclid(3)) * 13;
    let fault = x + layer.rem_euclid(7) * 19 + b.div_euclid(7);
    let facet = (fault.div_euclid(span) + layer * 3).rem_euclid(8) as usize;
    let base = match [0, 1, 1, 2, 0, 3, 2, 1][facet] {
        1 => mix(f.base, f.pale, 3),
        2 => mix(f.base, f.layer, 5),
        3 => mix(f.base, f.seam, 4),
        _ => f.base,
    };
    let mut c = match b {
        0 => mix(f.base, f.seam, 14),
        1 => mix(f.base, f.pale, 11),
        2..=4 => mix(f.base, f.layer, 6),
        8..=11 if mineral => mix(f.base, f.ore, 12),
        18 => mix(f.base, f.seam, 5),
        19..=21 => mix(f.base, f.pale, 5),
        30..=32 => mix(f.base, f.layer, 9),
        33 if mineral => mix(f.base, f.ore, 9),
        40 => mix(f.base, f.seam, 7),
        41 => mix(f.base, f.pale, 7),
        _ => base,
    };
    // Offset joints in alternate beds; terminate at the next lamination.
    let shift = layer.rem_euclid(3) * 23;
    let along = (x + shift + b.div_euclid(4)).rem_euclid(83);
    let joint = fault.rem_euclid(span);
    if (b > 4 && b < 35) && joint == 0 {
        c = mix(c, f.seam, 7);
    }
    if (b > 4 && b < 35) && joint == 1 {
        c = mix(c, f.pale, 5);
    }
    if b > 3 && b < 19 && along == 1 || b > 24 && b < 40 && along == 44 {
        c = mix(c, f.seam, 7);
    } else if b > 4 && b < 18 && along == 2 || b > 25 && b < 39 && along == 45 {
        c = mix(c, f.pale, 4);
    }
    // Keep this geometry coherent at viewport pan/section seams. Only one
    // small splinter per rock plate; no repeated 16px grid or upright rocks.
    let px = x.rem_euclid(89);
    let py = z.rem_euclid(period);
    if py >= 22 && py < 30 && px >= 16 && px < 32 && (x.div_euclid(89) + layer).rem_euclid(2) == 0 {
        c = match FLAKE[(py - 22) as usize].as_bytes()[(px - 16) as usize] {
            b'h' => mix(c, f.pale, 10),
            b'+' => mix(c, f.pale, 5),
            b'~' => mix(c, f.layer, 3),
            b'=' => mix(c, f.seam, 4),
            b's' => mix(c, f.seam, 11),
            _ => c,
        }
    }
    if !snow
        && py >= 43
        && py < 50
        && px >= 58
        && px < 70
        && (x.div_euclid(89) + layer * 2).rem_euclid(3) == 1
        && LICHEN[(py - 43) as usize].as_bytes()[(px - 58) as usize] == b'l'
    {
        c = mix(c, f.lichen, 9);
    }
    // Two-value speckled light on occasional pixels in the rock grain.
    let grain =
        (x.wrapping_mul(37) ^ y.wrapping_mul(101) ^ (x + 3 * y).wrapping_mul(17)).rem_euclid(47);
    if grain == 1 || grain == 13 {
        mix(c, f.pale, 6)
    } else if grain == 22 || grain == 34 {
        mix(c, f.seam, 7)
    } else {
        c
    }
}

fn light(rgb: Color, time: &str) -> Color {
    let gain: [u16; 3] = match time {
        "nite" | "night" => [119, 146, 195],
        "morn" | "morning" => [250, 229, 203],
        _ => [255; 3],
    };
    std::array::from_fn(|i| ((u16::from(rgb[i]) * gain[i] + 127) / 255) as u8)
}

/// Preserve the entire existing extruded cliff drawing: its outline, faces,
/// lips, boulder silhouette and depth cues. Re-ink its existing tones only.
fn face(stone: Stone, snow: bool, rgb: Color, time: &str) -> Color {
    let f = finish(stone, snow);
    // Correct the displayed luminance for the night bank's lower intensities.
    let luminance = if matches!(time, "night" | "nite") {
        (u16::from(rgb[0]) * 3 + u16::from(rgb[1]) * 5 + u16::from(rgb[2]) * 2) * 2 / 10
    } else {
        (u16::from(rgb[0]) * 3 + u16::from(rgb[1]) * 5 + u16::from(rgb[2]) * 2) / 10
    };
    let shade = if luminance < 82 {
        f.shade
    } else if luminance < 146 {
        mix(f.shade, f.seam, 10)
    } else if luminance < 196 {
        mix(f.seam, f.base, 8)
    } else {
        f.rim
    };
    light(shade, time)
}

pub(super) fn pixel(
    stone: Stone,
    shape: Shape,
    snow: bool,
    rgb: Color,
    time: &str,
    x: i32,
    y: i32,
) -> Color {
    let bx = x.rem_euclid(32);
    let by = y.rem_euclid(32);
    // Native blocks with mixed grass or water keep that portion of their old
    // glyph. Their saturated greens/blue distinguish them even in warm light.
    if !snow
        && !matches!(time, "nite" | "night")
        && (rgb[1] > rgb[0].saturating_add(8) || rgb[2] > rgb[0].saturating_add(8))
    {
        return rgb;
    }
    if shape == Shape::Scree {
        if stone == Stone::Shield {
            return light(shield(snow, x, y), time);
        }
        let f = finish(stone, snow);
        let plate = top(stone, snow, x, y);
        let seed = (x.wrapping_mul(29) ^ y.wrapping_mul(71)).rem_euclid(31);
        let gravel = match seed {
            0 | 1 => mix(f.base, f.seam, 8),
            2 | 3 | 7 => mix(f.base, f.pale, 10),
            _ => mix(f.base, plate, 10),
        };
        return light(gravel, time);
    }
    if shape == Shape::Boulder {
        // A boulder has green/white scenery outside its actual shape. Never
        // change it unless the pixel belongs to the warm stone in daylight.
        if snow || matches!(time, "nite" | "night") || rgb[0] < rgb[1] || rgb[1] < rgb[2] {
            return rgb;
        }
        return face(stone, false, rgb, time);
    }
    if resolve(shape, bx, by) {
        // Existing dark rim and face silhouette in curved pieces survives.
        if shape != Shape::Flat
            && !snow
            && !matches!(time, "nite" | "night")
            && rgb[0] < 105
            && rgb[1] < 100
        {
            return face(stone, snow, rgb, time);
        }
        light(top(stone, snow, x, y), time)
    } else {
        face(stone, snow, rgb, time)
    }
}

/// Wheat stubble is short enough to walk through (FLOOR), unlike the standing
/// golden encounter grass. Fine rows and irregular cut bundles give Route 16
/// its recognizable harvested fields; untouched standing crop remains tall.
pub(super) fn stubble(rgb: Color, snow: bool, time: &str, x: i32, y: i32) -> Color {
    // The native field mask is additionally color guarded, so a canopy edge
    // or shadow painted into a crop block cannot become yellow plough-lines.
    if snow {
        if if matches!(time, "nite" | "night") {
            rgb[0] < 65 || rgb[1] < 86
        } else {
            rgb[0] < 144 || rgb[1] < 159
        } {
            return rgb;
        }
    } else if matches!(time, "nite" | "night") {
        if u16::from(rgb[0]) * 146 < u16::from(rgb[1]) * 113 || rgb[0] < 55 {
            return rgb;
        }
    } else if rgb[0] < rgb[1].saturating_add(8) || rgb[0] < 135 {
        return rgb;
    }

    let (base, shade, pale) = if snow {
        ([219, 232, 238], [174, 193, 201], [241, 247, 245])
    } else {
        ([224, 184, 113], [176, 133, 80], [247, 213, 148])
    };
    let furrow = (x + y.div_euclid(22)).rem_euclid(10);
    let step = y.rem_euclid(13);
    let c = if furrow == 0 && step != 0 {
        mix(base, shade, 8)
    } else if furrow == 1 && step > 1 {
        mix(base, pale, 13)
    } else if furrow == 2 && step == 4 {
        mix(base, shade, 6)
    } else {
        mix(base, pale, 2)
    };
    mix(rgb, light(c, time), 11)
}

/// Shallow angular rock chips and tiny moss under a cliff, never tall stones
/// or a cuttable bush. Printed only at separately curated exact floor sites.
const TALUS: [[&str; 8]; 3] = [
    [
        "..............",
        "...hh.........",
        "..h++s....h...",
        ".h++ss...h+s..",
        "...ss.....ss..",
        ".......h......",
        "......h+s.....",
        ".......s......",
    ],
    [
        "...h..........",
        "..h+s.........",
        "...s....hhh...",
        ".......h++s...",
        "..hh....ss....",
        ".h++s.........",
        "...ss.....h...",
        ".........h+s..",
    ],
    [
        ".......hh.....",
        "......h++s....",
        "..h....sss....",
        ".h+s..........",
        "..ss......h...",
        ".....hh..h+s..",
        "....h++s..ss..",
        "......ss......",
    ],
];
pub(super) fn chips(
    stone: Stone,
    variant: usize,
    snow: bool,
    rgb: Color,
    time: &str,
    x: i32,
    y: i32,
) -> Color {
    if snow {
        if matches!(time, "nite" | "night") {
            if rgb[0] < 65 || rgb[1] < 86 {
                return rgb;
            }
        } else if rgb[0] < 145 || rgb[1] < 158 {
            return rgb;
        }
    } else if matches!(time, "nite" | "night") {
        if rgb[1] < 55 {
            return rgb;
        }
    } else if rgb[1] < 115 || (rgb[2] > rgb[0].saturating_add(8)) {
        return rgb;
    }
    let f = finish(stone, snow);
    let (a, b) = (x.rem_euclid(16), y.rem_euclid(16));
    if !(1..15).contains(&a) || !(4..12).contains(&b) {
        return rgb;
    }
    let swatch = match TALUS[variant % TALUS.len()][(b - 4) as usize].as_bytes()[(a - 1) as usize] {
        b'h' => f.pale,
        b'+' => f.base,
        b's' => f.seam,
        _ => return rgb,
    };
    mix(rgb, light(swatch, time), 13)
}

/// Shared bedrock swatch and stratum, applied only to authenticated stair
/// cuts by the native terrain painter; preserve the drawing of all treads.
pub(super) fn stair_palette(stone: Stone, snow: bool, time: &str) -> [Color; 4] {
    let f = finish(stone, snow);
    [f.rim, f.base, f.seam, f.shade].map(|c| light(c, time))
}
pub(super) fn landing_pixel(
    stone: Stone,
    snow: bool,
    time: &str,
    cap: bool,
    old: Color,
    x: i32,
    y: i32,
) -> Color {
    if cap {
        light(top(stone, snow, x, y), time)
    } else {
        face(stone, snow, old, time)
    }
}

#[cfg(test)]
mod shield_tests {
    use super::*;
    #[test]
    fn route13_cleavage_is_varied_and_continuous_in_snow() {
        assert_eq!(material("MnR13C00R00"), Some(Stone::Shield));
        assert_eq!(material("MnR13C00R01"), Some(Stone::Shield));
        assert_eq!(material("MnR12C00R00"), Some(Stone::Granite));
        for snow in [false, true] {
            let ink: std::collections::HashSet<_> = (0..128)
                .flat_map(|x| (0..128).map(move |y| shield(snow, x, y)))
                .collect();
            assert!(ink.len() > 20);
            for x in 0..128 {
                assert_eq!(
                    pixel(
                        Stone::Shield,
                        Shape::Flat,
                        snow,
                        [180, 147, 115],
                        "day",
                        x,
                        768
                    ),
                    shield(snow, x, 768)
                );
            }
        }
        for old in [[24, 80, 154], [24, 80, 20]] {
            assert_eq!(
                pixel(Stone::Shield, Shape::Flat, false, old, "day", 25, 10),
                old
            );
        }
    }
    // Independent reviewed V2 source study: exact chart pixels in the
    // Wind Tor / Cedar sample, seam crossing, negative origin and Long
    // Lake. Also exercises the bounded seed cache after a nonlocal query.
    #[test]
    fn route13_angular_shield_matches_reviewed_source_study() {
        let cases = [
            (
                (1096, 208, 96, 80),
                [0x2c36e03ec30e221du64, 0x2ace9f2585ec5f73],
            ),
            ((31, 736, 64, 64), [0x7a3d45f33c7cb608, 0xc44b835ac52c6606]),
            ((-53, -39, 37, 33), [0x4a83f3a195290f1f, 0xbe30ddf404838a1c]),
            (
                (1440, 1216, 56, 56),
                [0x99b3f6aabac344d7, 0xe957940adb9523b1],
            ),
        ];
        for ((x, y, w, h), expected) in cases {
            for (index, snow) in [false, true].into_iter().enumerate() {
                let mut hash = 0xcbf29ce484222325u64;
                for py in y..y + h {
                    for px in x..x + w {
                        for channel in shield(snow, px, py) {
                            hash = (hash ^ u64::from(channel)).wrapping_mul(0x100000001b3);
                        }
                    }
                }
                assert_eq!(hash, expected[index]);
                let before = shield(snow, x, y);
                let _ = shield(snow, x + 2048, y + 1536);
                assert_eq!(shield(snow, x, y), before);
            }
        }
        let samples = [
            ((1120, 256), [[167, 154, 147], [200, 217, 225]]),
            ((1664, 208), [[141, 130, 129], [163, 184, 195]]),
            ((1632, 992), [[187, 174, 161], [220, 231, 235]]),
            ((-35, -15), [[182, 169, 157], [215, 228, 233]]),
        ];
        for ((x, y), expected) in samples {
            for (index, snow) in [false, true].into_iter().enumerate() {
                assert_eq!(shield(snow, x, y), expected[index]);
                assert_eq!(
                    pixel(
                        Stone::Shield,
                        Shape::Flat,
                        snow,
                        [180, 147, 115],
                        "day",
                        x,
                        y
                    ),
                    expected[index]
                );
            }
        }
    }
    #[test]
    fn spring_rim_is_perimeter_only_and_seasonal() {
        let old = [47, 136, 192];
        for frozen in [false, true] {
            for y in 4..124 {
                for x in 4..28 {
                    assert_eq!(spring_rim(frozen, old, "day", x, y), old);
                }
            }
        }
        assert_ne!(
            spring_rim(true, old, "day", 1, 15),
            spring_rim(false, old, "day", 1, 15)
        );
        assert_eq!(spring_rim(true, old, "day", -1, 15), old);
    }
}
