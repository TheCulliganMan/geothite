//! Five optional northern depths. The existing cave stratum, cliff faces,
//! actor sprites and movement cells are retained; this is source-space ink.
//! Interactions are keyed to their exact authored blocked blocks and the
//! current gate block, so an opened shortcut never looks closed.
use super::{Color, Site, Style, mix, seed};

const BRASS: Color = [231, 177, 91];
const LIGHT: Color = [250, 225, 167];
const IRON: Color = [96, 112, 128];
const DARK: Color = [35, 34, 43];
const WOOD: Color = [130, 79, 54];

pub(super) fn paint(s: Style, site: Site, rgb: &mut [Color; 64]) {
    if site.outside
        || !matches!(
            s.map,
            "MnR10CaveB1F" | "MnR13CaveB1F" | "MnR17CaveB1F" | "MnR17CaveB2F" | "MnR20CaveB1F"
        )
    {
        return;
    }
    let (bx, by) = (site.x.div_euclid(4), site.y.div_euclid(4));
    let frozen = matches!(s.map, "MnR17CaveB2F" | "MnR20CaveB1F");
    for (i, c) in rgb.iter_mut().enumerate() {
        let (x, y) = (site.x * 8 + (i % 8) as i32, site.y * 8 + (i / 8) as i32);
        let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
        if frozen {
            // Native block 1f is all ICE, 02 all FLOOR. 03 and 07 contain
            // three floor squares and the southeast ladder. Do not flatten it.
            if site.block == 0x1f {
                *c = ice(s, site, x, y);
            } else if site.block == 0x02 || matches!(site.block, 0x03 | 0x07) && (u < 16 || v < 16)
            {
                *c = bench(s, x, y);
            } else if matches!(site.block, 0x03 | 0x07) {
                *c = ladder(s, u - 16, v - 16, bench(s, x, y));
            } else if site.block == 0x47 && site.rock.iter().all(|b| !b) {
                // Full 32px solid crystal spur, not an undersized square
                // pretending its surrounding ice is walkable.
                *c = pillar(s, u, v, *c);
            }
        } else {
            let floor = matches!(site.block, 0x6f..=0x71);
            if matches!(site.block, 7 | 11) {
                let ground = if u < 16 || v < 16 {
                    mix(s.ground, s.sun, 4)
                } else {
                    s.ground
                };
                *c = if u >= 16 && v >= 16 {
                    ladder(s, u - 16, v - 16, ground)
                } else {
                    mix(*c, ground, 12)
                };
            }
            if site.block == 0x34 {
                *c = seam(s, x, y, *c);
            }
            if floor {
                *c = match s.map {
                    "MnR10CaveB1F" => haulage(bx, by, x, y, *c),
                    "MnR13CaveB1F" => aquifer(s, bx, by, u, v, *c),
                    _ => survey(s, bx, by, u, v, *c),
                };
            }
            if site.block == 0x0f && s.map == "MnR13CaveB1F" {
                *c = waterline(s, site, x, y, *c);
            }
        }
        if site.block == 0x34
            && matches!(
                (s.map, bx, by),
                ("MnR10CaveB1F", 10, 6)
                    | ("MnR10CaveB1F", 13, 9)
                    | ("MnR13CaveB1F", 11, 6)
                    | ("MnR17CaveB1F", 11, 6)
            )
        {
            *c = gate(s, u, v, *c);
        }
        // Use the live physical asset ID as well as the authored site. A
        // reward remains a carved cache marker when already claimed, not an
        // enticing but fictitious replenishing item ball.
        if site.block == 0x60 {
            *c = fitting(s, u, v, *c, true);
        }
        if site.block == 0x61 {
            *c = fitting(s, u, v, *c, false);
        }
        if matches!(site.block, 0x50 | 0x48)
            && matches!(
                (s.map, bx, by),
                ("MnR10CaveB1F", 16, 1)
                    | ("MnR13CaveB1F", 15, 3)
                    | ("MnR17CaveB1F", 16, 4)
                    | ("MnR17CaveB2F", 14, 2)
                    | ("MnR20CaveB1F", 17, 2)
            )
        {
            *c = cache(s, u, v, *c);
        }
    }
}

fn fold(n: i32, w: i32) -> i32 {
    (n.rem_euclid(w * 2) - w).abs()
}
fn seam(s: Style, x: i32, y: i32, base: Color) -> Color {
    let (period, slope, tint) = match s.map {
        "MnR10CaveB1F" => (43, x / 3 + fold(x, 23) / 3, [180, 83, 56]),
        "MnR13CaveB1F" => (67, x / 6 + fold(x, 31) / 3, [76, 138, 111]),
        _ => (49, -x / 4 + fold(x, 25) / 2, [196, 185, 176]),
    };
    let band = (y + slope).rem_euclid(period);
    let skip = seed(x.div_euclid(29), y.div_euclid(24));
    // Irregular mineral ledges with a dark underside; every map has a
    // distinct geological grain rather than recolored identical boulders.
    match band {
        0 | 1 if skip % 5 != 0 => mix(base, tint, 17),
        2 if skip % 4 != 0 => mix(base, s.shadow, 17),
        3..=5 if s.map == "MnR10CaveB1F" && skip % 5 < 2 => mix(base, tint, 10),
        6 if s.map == "MnR17CaveB1F" && skip % 3 == 0 => mix(base, s.sun, 14),
        _ => base,
    }
}

fn haulage(bx: i32, by: i32, x: i32, y: i32, base: Color) -> Color {
    // One coherent buried rail line through the actual survey passage, with
    // a branching east gallery. The old sidings terminate in visible buffers.
    // Every rail segment follows an existing floor (the live gate becomes
    // a floor only when its switch opens); there is no rail over collision.
    const N: u8 = 1;
    const E: u8 = 2;
    const S: u8 = 4;
    const W: u8 = 8;
    let mask = match (bx, by) {
        (4, 1) => E,
        (5..=7, 1) => E | W,
        (8, 1) => S | W,
        (8, 2..=5 | 7..=9) => N | S,
        (8, 6) => N | E | S,
        (8, 10) => N | W,
        (3..=7, 10) => E | W,
        (2, 10) => E,
        (9..=15, 6) => E | W,
        (16, 6) => N | W,
        (16, 3..=5) => N | S,
        (16, 2) => S,
        _ => 0,
    };
    let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
    let track = if matches!(mask, 3 | 6 | 9 | 12) {
        let (a, b) = (
            if mask & W != 0 { u } else { 31 - u },
            if mask & N != 0 { v } else { 31 - v },
        );
        let radius = a * a + b * b;
        if (95..=128).contains(&radius) || (395..=475).contains(&radius) {
            Some([159, 152, 139])
        } else if (80..=94).contains(&radius) || (370..=394).contains(&radius) {
            Some(DARK)
        } else if (64..=550).contains(&radius) && ((a - b).abs() < 2 || a < 2 || b < 2) {
            Some(WOOD)
        } else {
            None
        }
    } else {
        let n = mask & N != 0 && v <= 16;
        let e = mask & E != 0 && u >= 16;
        let south = mask & S != 0 && v >= 16;
        let w = mask & W != 0 && u <= 16;
        let rail = |across: i32, along: i32| match (across, along.rem_euclid(12)) {
            (10 | 21, _) => Some([154, 147, 132]),
            (11 | 22, _) => Some(DARK),
            (8..=24, 0 | 1) => Some(WOOD),
            (8..=24, 2) => Some(mix(WOOD, DARK, 14)),
            _ => None,
        };
        if mask.count_ones() == 1
            && (u == 15 || u == 16)
            && (mask == E || mask == W)
            && (7..=25).contains(&v)
            || mask.count_ones() == 1
                && (v == 15 || v == 16)
                && (mask == N || mask == S)
                && (7..=25).contains(&u)
        {
            Some(WOOD)
        } else {
            (n || south)
                .then(|| rail(u, y))
                .flatten()
                .or_else(|| (e || w).then(|| rail(v, x)).flatten())
        }
    };
    if let Some(c) = track {
        return mix(base, c, 28);
    }
    let h = seed(x.div_euclid(9), y.div_euclid(8));
    if h % 17 == 0 && x.rem_euclid(9) < 3 && y.rem_euclid(8) < 2 {
        mix(base, [177, 81, 47], 17)
    } else {
        base
    }
}

fn aquifer(s: Style, bx: i32, by: i32, u: i32, v: i32, base: Color) -> Color {
    // Damp sediments on the real banks. They remain solid dry collision and
    // there are no painted fake pools on traversable land.
    let d = if (2..=8).contains(&by) && bx == 3 {
        31 - u
    } else if (2..=8).contains(&by) && bx == 9 {
        u
    } else if by == 1 && (4..=8).contains(&bx) {
        31 - v
    } else if by == 8 && (4..=8).contains(&bx) {
        v
    } else {
        32
    };
    if d < 9 + fold(u + v, 11) / 2 {
        let h = seed(bx * 5 + u / 5, by * 5 + v / 5);
        let moss = if h % 3 == 0 {
            [74, 130, 111]
        } else {
            [56, 117, 106]
        };
        let pigment = mix(base, moss, (23 - 2 * d).max(5));
        // Tiny sediment fans at the water's edge; they are flat ground ink.
        return if h % 4 == 0 && u % 5 < 3 && v % 5 == 1 {
            mix(pigment, s.sun, 13)
        } else {
            pigment
        };
    }
    let h = seed(bx * 4 + u / 8, by * 4 + v / 8);
    if h % 19 == 0 && (u % 8) < 3 && (v % 8) < 2 {
        mix(base, s.rock, 14)
    } else {
        base
    }
}
fn waterline(s: Style, site: Site, x: i32, y: i32, base: Color) -> Color {
    let (u, v) = (x.rem_euclid(8), y.rem_euclid(8));
    let d = [v, 7 - u, 7 - v, u]
        .into_iter()
        .zip(site.bank)
        .filter_map(|(d, b)| b.then_some(d))
        .min()
        .unwrap_or(8);
    match d {
        0 => mix(s.rock, s.shadow, 15),
        1 => mix([102, 181, 159], s.water, 8),
        2..=5 => mix(base, [69, 151, 143], 20 - 3 * d),
        _ => base,
    }
}

fn survey(s: Style, bx: i32, by: i32, u: i32, v: i32, base: Color) -> Color {
    // Chalk survey benchmark on the broad south crossing. It is painted
    // dust, not another hidden event. The datum joins the actual route back
    // from the north number marker and toward the southeast latch.
    if (bx, by) == (9, 10) {
        let (dx, dy) = ((u - 16).abs(), (v - 16).abs());
        let d = dx * dx + dy * dy;
        let pale = mix(base, s.sun, 17);
        if (80..=112).contains(&d) || dx == 0 && dy <= 13 || dy == 0 && dx <= 13 {
            return pale;
        }
        if (dx == dy && (4..=7).contains(&dx)) || (dx + dy <= 2) {
            return mix(base, s.sun, 24);
        }
    }
    // Quiet chalk arrows lead toward the real plaques, rather than generic
    // decorative wall markers that require trial and error.
    if matches!((bx, by), (4, 1) | (16, 12)) {
        let y = if by == 1 { v } else { 31 - v };
        let dx = (u - 16).abs();
        if dx <= 1 && (8..=20).contains(&y) || (13..=20).contains(&y) && dx == 20 - y {
            return mix(base, s.sun, 21);
        }
    }
    // Small bronze survey pins and pale chalk datum ticks near the marked
    // exploration path; the directions on the carved token remain authoritative.
    if matches!(
        (bx, by),
        (4, 1) | (3, 5) | (5, 8) | (8, 10) | (13, 10) | (16, 12) | (14, 2) | (14, 5)
    ) {
        if (u - 16).abs() <= 1 && (11..=20).contains(&v)
            || (v - 16).abs() <= 1 && (11..=20).contains(&u)
        {
            return mix(base, s.sun, 20);
        }
        if (u - 16).abs() + (v - 16).abs() <= 2 {
            return BRASS;
        }
    }
    // Uneven pale feldspar seams slant across the pink granite floor.
    let x = 32 * bx + u;
    let y = 32 * by + v;
    let a = (y - x / 5 + fold(x, 19) / 3).rem_euclid(47);
    if a == 0 && seed(x / 32, y / 32) % 3 != 0 {
        mix(base, s.sun, 8)
    } else if a == 1 {
        mix(base, s.rock, 8)
    } else {
        base
    }
}

fn ice(s: Style, site: Site, x: i32, y: i32) -> Color {
    let granite = s.map == "MnR17CaveB2F";
    let (deep, mid, shine) = if granite {
        ([65, 107, 143], [112, 164, 194], [190, 221, 231])
    } else {
        ([78, 92, 143], [132, 153, 190], [209, 214, 237])
    };
    // Broad translucent planes and a few tapered pressure fractures. No
    // per-tile checkerboards or dense diagonal stripes; direction changes
    // still clearly read on the uniform unobstructed slide surface.
    let slope = if granite { x / 4 } else { -x / 5 };
    let plane = (y + slope + fold(x, 83) / 5).rem_euclid(96);
    let mut color = mix(
        deep,
        mid,
        20 + (28 - plane.abs()).max(0) / 5 + (plane - 87).max(0) / 3,
    );
    let slant = (x + if granite { y * 2 } else { -y * 2 }).rem_euclid(113);
    if (9..=13).contains(&slant) && plane > 40 && plane < 69 {
        color = mix(color, shine, 11);
    }
    let line =
        (y + fold(x + 13, 71) / 2 + fold(x, 23) / 4).rem_euclid(if granite { 83 } else { 107 });
    let phase = (x + 17 * (y / 64)).rem_euclid(94);
    if (8..=70).contains(&phase) {
        if line == 0 {
            color = mix(color, deep, 24);
        } else if line == 1 && (12..=59).contains(&phase) {
            color = mix(color, shine, 16);
        }
        if (42..=57).contains(&phase) && line == phase - 42 {
            color = mix(color, deep, 15);
        }
    }
    let (u, v) = (x.rem_euclid(8), y.rem_euclid(8));
    let d = [v, 7 - u, 7 - v, u]
        .into_iter()
        .zip(site.bank)
        .filter_map(|(d, b)| b.then_some(d))
        .min()
        .unwrap_or(8);
    if d == 0 {
        mix(color, deep, 17)
    } else if d == 1 {
        mix(color, shine, 13)
    } else {
        color
    }
}
fn bench(s: Style, x: i32, y: i32) -> Color {
    let base = if s.map == "MnR17CaveB2F" {
        [155, 173, 194]
    } else {
        [178, 174, 201]
    };
    let h = seed(x.div_euclid(21), y.div_euclid(15));
    let a = (x + 7 * (y / 15)).rem_euclid(21) - h % 8;
    let b = y.rem_euclid(15) - h % 5;
    match (a, b) {
        (2..=6, 2) if h % 3 == 0 => mix(base, s.sun, 13),
        (1..=7, 3) if h % 3 == 0 => mix(base, s.rock, 15),
        (2..=5, 4) if h % 3 == 0 => mix(base, s.rock, 8),
        _ => base,
    }
}
fn pillar(s: Style, u: i32, v: i32, base: Color) -> Color {
    // A faceted ice-covered spur of solid granite with a broad footprint and
    // separate small shard along its shoulder. The dark contact base spans
    // the cell, not a floating little ornament players can mistake for ice.
    let (f, h) = ((u - 15).abs(), v - 3);
    if v >= 26 && (2..=29).contains(&u) && v <= 30 {
        return mix(s.shadow, base, (v - 26) * 4);
    }
    let width = if h < 0 {
        0
    } else if h < 9 {
        3 + h
    } else {
        14 - (h - 17).abs() / 4
    };
    if f > width || v > 27 || v < 3 {
        return mix(base, s.shadow, 8);
    }
    if f == width || v == 27 {
        return s.shadow;
    }
    let seam = 12 + v / 5;
    let seam2 = 26 - v / 4;
    if u == seam || u == seam2 || v == 4 + f / 2 {
        return mix(s.rock, s.sun, 22);
    }
    if u < seam {
        return mix(s.rock, s.sun, 7 + ((u + v) / 6) % 6);
    }
    if u < seam2 {
        return mix(s.rock, s.glow, 13 + ((u + v) / 5) % 4);
    }
    mix(s.rock, s.shadow, 12)
}

fn ladder(s: Style, u: i32, v: i32, base: Color) -> Color {
    match (u, v) {
        (1..=14, 1..=14) if u == 1 || u == 14 || v == 1 || v == 14 => s.shadow,
        (3 | 12, 2..=13) => BRASS,
        (4..=11, 3 | 7 | 11) => LIGHT,
        (4..=11, 4 | 8 | 12) => WOOD,
        (2..=13, 2..=13) => mix(s.shadow, DARK, 18),
        _ => base,
    }
}
fn gate(s: Style, u: i32, v: i32, base: Color) -> Color {
    // Closed slatted shutter recessed into the existing full WALL cell.
    // On its live changeblock the same coordinate becomes FLOOR and no
    // shutter remains. Two side frame uprights and an arch read at 1x.
    if !(2..=29).contains(&u) || !(4..=29).contains(&v) {
        return base;
    }
    let wet = s.map == "MnR13CaveB1F";
    if u < 5 || u > 26 || v < 7 {
        return if u == 3 || v == 5 {
            mix(s.rock, s.sun, 13)
        } else {
            s.shadow
        };
    }
    if v >= 27 {
        return if v == 27 { IRON } else { s.shadow };
    }
    if v == 13 || v == 20 {
        return if wet { [83, 139, 140] } else { IRON };
    }
    if u % 5 == 0 {
        return mix(IRON, s.sun, 10);
    }
    if u % 5 == 1 {
        return DARK;
    }
    if v == 16 && (12..=19).contains(&u) {
        return BRASS;
    }
    mix(s.shadow, if wet { [56, 111, 113] } else { WOOD }, 12)
}
fn fitting(s: Style, u: i32, v: i32, base: Color, switch: bool) -> Color {
    // A mounted, readable artifact, sized inside the blocked square.
    // Brass token/number plaque and iron ring or signal wheel have different
    // silhouettes. Their exact event IDs are deliberately not remapped.
    if !(5..=26).contains(&u) || !(6..=27).contains(&v) {
        return base;
    }
    if u == 5 || u == 26 || v == 6 || v == 27 {
        return s.shadow;
    }
    let inner = if switch {
        mix(s.shadow, IRON, 15)
    } else {
        mix(s.rock, IRON, 14)
    };
    if u == 6 || v == 7 {
        return mix(s.sun, BRASS, 10);
    }
    if switch {
        let dx = u - 16;
        let dy = v - 16;
        let d = dx * dx + dy * dy;
        if (32..=65).contains(&d) || dx == 0 && dy.abs() < 7 || dy == 0 && dx.abs() < 7 {
            return BRASS;
        }
        if d < 5 {
            return LIGHT;
        }
        if (68..=85).contains(&d) {
            return s.shadow;
        }
    } else if s.map == "MnR17CaveB1F" {
        if (10..=20).contains(&u) && (10..=12).contains(&v)
            || (10..=12).contains(&u) && (12..=22).contains(&v)
            || (12..=20).contains(&u) && (16..=18).contains(&v)
            || (18..=20).contains(&u) && (18..=23).contains(&v)
            || (12..=20).contains(&u) && v == 23
        {
            return LIGHT;
        }
    } else {
        let d = (u - 16) * (u - 16) + (v - 16) * (v - 16);
        if d < 54 {
            return if d < 25 { LIGHT } else { BRASS };
        }
    }
    inner
}
fn cache(s: Style, u: i32, v: i32, base: Color) -> Color {
    // A lettered survey-cache alcove, not a loose ball that looks collectible
    // forever. Gold inlay marks the actual inspectable reward.
    if !(4..=27).contains(&u) || !(8..=25).contains(&v) {
        return base;
    }
    if u <= 6 || u >= 25 || v >= 24 {
        return s.shadow;
    }
    if v <= 10 {
        return mix(s.rock, s.sun, 13);
    }
    if (11..=23).contains(&v) {
        if u == 8 || u == 23 || v == 17 {
            return IRON;
        }
        if (14..=17).contains(&u) && (14..=20).contains(&v) {
            return BRASS;
        }
        if v == 12 {
            return mix(WOOD, LIGHT, 14);
        }
        return mix(s.rock, WOOD, 18);
    }
    base
}
