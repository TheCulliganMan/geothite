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

// A continuous Canadian Shield outcrop. Two crossing cleavage sets divide the
// rock into uneven oblique plates. Small pockets of bare stone and oxidized
// mica interrupt the drift, rather than printing a repeating slab grid.
fn shield(snow: bool, x: i32, y: i32) -> Color {
    let f = finish(Stone::Shield, snow);
    let bend = [0, 1, 3, 5, 5, 3, 2, 0][x.div_euclid(13).rem_euclid(8) as usize];
    let u = y + x.div_euclid(5) + bend;
    let bed = u.div_euclid(39);
    let v = u.rem_euclid(39);
    let fault = x - y.div_euclid(3) + bed.rem_euclid(5) * 17;
    let span = 37 + bed.rem_euclid(4) * 11;
    let joint = fault.rem_euclid(span);
    let facet = (fault.div_euclid(span) + bed * 3).rem_euclid(7);
    let mut c = match facet {
        0 => mix(f.base, f.layer, 8),
        1 | 4 => mix(f.base, f.pale, 5),
        3 => mix(f.base, f.seam, 4),
        6 if !snow => mix(f.base, f.ore, 6),
        _ => f.base,
    };
    if v == 0 || (joint == 0 && (4..35).contains(&v)) {
        c = mix(c, f.seam, 13);
    } else if v == 1 || (joint == 1 && (5..34).contains(&v)) {
        c = mix(c, f.pale, 12);
    } else if v == 2 || (joint == 2 && (5..34).contains(&v)) {
        c = mix(c, f.layer, 9);
    } else if (22..=25).contains(&v) && (facet == 0 || facet == 3) {
        c = mix(c, f.layer, 11);
    }
    let px = fault.rem_euclid(83);
    if (10..26).contains(&px) && (10..18).contains(&v) && (facet + bed).rem_euclid(3) == 0 {
        c = match FLAKE[(v - 10) as usize].as_bytes()[(px - 10) as usize] {
            b'h' => mix(c, f.pale, 12),
            b'+' => mix(c, f.pale, 8),
            b'~' => mix(c, f.ore, 7),
            b'=' => mix(c, f.layer, 9),
            b's' => mix(c, f.seam, 11),
            _ => c,
        };
    }
    if (28..35).contains(&v)
        && (50..62).contains(&px)
        && (facet + bed).rem_euclid(3) == 1
        && LICHEN[(v - 28) as usize].as_bytes()[(px - 50) as usize] == b'l'
    {
        c = mix(c, if snow { f.ore } else { f.lichen }, 10);
    }
    let grain = (x.wrapping_mul(37) ^ y.wrapping_mul(101)).rem_euclid(43);
    if grain < 2 {
        mix(c, f.pale, 8)
    } else if grain > 40 {
        mix(c, f.seam, 7)
    } else {
        c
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
