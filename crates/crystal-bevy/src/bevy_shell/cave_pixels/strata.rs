//! Cut stone and scree. Sample the same cliff across the solid backing and
//! the mixed edge tiles. All distances and fractures are in room pixels.
use super::{Color, Motif, Site, Style, mix, seed};

pub(super) fn wall_glyph(s: Style, block: u16, id: u8, x: i32, y: i32) -> bool {
    if s.motif == Motif::Frost {
        return false;
    }
    // The top tip of each returning bank uses a dust glyph inside a
    // blocked square. The iron sheets have their own high block numbers.
    match id {
        0x05 | 0x07 | 0x0a | 0x0b | 0x15 | 0x17 | 0x25..=0x27 => true,
        0x01 if y.rem_euclid(4) == 0 && !s.industrial_sheet(block) => {
            matches!(
                (block, x.rem_euclid(4)),
                (0x04 | 0x46 | 0x4d | 0x5d, 0) | (0x06 | 0x48, 3)
            )
        }
        _ => false,
    }
}

// Openings to the south expose a tall face. Across the sides and back the
// same rock has a much narrower rim. Include diagonal openings at bends.
fn depth(site: Site, x: i32, y: i32) -> i32 {
    let [n, e, s, w, nw, ne, se, sw] = site.bank;
    let [sw2, s2, se2] = site.south;
    let u = x.rem_euclid(8);
    let v = y.rem_euclid(8);
    let left = u * 2;
    let right = (7 - u) * 2;
    // Leave a pixel of light above the ridge and two of contact shadow
    // below it. Both sit inside the blocked cell.
    let top = (v - 1) * 2;
    let bottom = 5 - v;
    let gap = |closed: bool, d| if closed { 32 } else { d };
    let horizontal = gap(w, left).min(gap(e, right));
    let vertical = gap(n, top).min(gap(s, bottom)).min(gap(s2, bottom + 8));
    // Clip the outer points of shelves, leaving an angled foot on the dust.
    let mut distance = horizontal
        .min(vertical)
        .min((horizontal + vertical - 10).div_euclid(2));
    for (closed, a, b) in [
        (nw, left, top),
        (ne, right, top),
        (se, right, bottom),
        (sw, left, bottom),
        (sw2, left, bottom + 8),
        (se2, right, bottom + 8),
    ] {
        if !closed {
            distance = distance.min(a.max(b) + a.min(b) / 2 + 2);
        }
    }
    distance
}

fn fold(t: i32, width: i32) -> i32 {
    (t.rem_euclid(2 * width) - width).abs()
}

// Broad tilted beds recessed behind the lip. Offset their fracture lines
// so short fractures meet a horizontal seam instead of forming a brick grid.
fn interior(s: Style, x: i32, y: i32) -> Color {
    let elevation = y + fold(x + 11, 43) / 3 - fold(x, 19) / 4 + fold(x, 7) / 4;
    let band = elevation.div_euclid(17);
    let v = elevation.rem_euclid(17);
    let along = x + band * 17 - v / 2 + fold(y, 7) / 3;
    let h = seed(along.div_euclid(37), band);
    let u = along.rem_euclid(37);
    let ledge = v - (u - 19).abs() / 8;
    let tint = match (u, ledge) {
        (0..=1, _) | (_, -1) | (2..=7, 9..=10) => 0,
        (5..=30, 0) if h % 4 == 0 => 17,
        (3..=28, 0..=1) | (5..=11, 7..=8) => 10 + h % 4,
        (2..=6, 2..=6) | (8..=22, 2..=4) => 7 + h % 4,
        (25.., 7..) if u + v >= 39 => 2,
        _ => 2 + h % 5,
    };
    mix(s.shadow, s.rock, tint)
}

pub(super) fn wall(s: Style, site: Site, x: i32, y: i32) -> Color {
    if site.outside {
        return mix(s.shadow, interior(s, x, y), 16);
    }
    let v = y.rem_euclid(8);
    if !site.bank[0] && v == 0 {
        // Broken highlights separate dark boots from the ridge below.
        return match fold(x + y / 5, 11) {
            0..=2 => mix(s.ground, s.sun, 7),
            3..=6 => s.ground,
            _ => mix(s.ground, s.rock, 7),
        };
    }
    let d = depth(site, x, y);
    if !site.bank[2] && v >= 6 {
        // Fade the shadow around the clipped corners of short shelves.
        let shade = if v == 6 { 24 } else { 19 };
        return mix(s.ground, s.rock, shade.min(26 + 2 * d));
    }
    if d > 15 {
        return interior(s, x, y);
    }
    let shoulder = fold(x + y / 6, 12) / 4 + fold(y - x / 7, 15) / 4;
    let h = d + shoulder - 1;
    if h > 14 {
        return interior(s, x, y);
    }
    // Follow one side of a split through the cap and down the face.
    let seam = x + fold(y, 9) / 3 + y.div_euclid(19) * 5;
    let split = seed(seam.div_euclid(23), y.div_euclid(19));
    let p = seam.rem_euclid(23);
    let fissure = p == 0 || p == 8 + split % 8 || (y + x / 4).rem_euclid(15) == 0;
    let facet = if p < 8 + split % 8 { 5 } else { 0 };
    let shade = mix(s.shadow, s.rock, 17 + facet + split % 8);
    match h {
        ..=-1 => mix(s.ground, s.rock, 14),
        0..=2 => mix(s.shadow, [0; 3], 5),
        3..=7 if fissure => s.shadow,
        3..=4 => mix(s.shadow, shade, 19),
        5 if p > 4 && p < 14 => mix(s.rock, s.ground, 8),
        5..=7 => shade,
        8..=9 if fissure => shade,
        8..=9 => mix(s.rock, s.ground, 7 + facet),
        10..=11 if p > 1 && p < 8 => mix(s.ground, s.sun, 10),
        10..=11 if !fissure => mix(s.rock, s.ground, 21),
        12..=13 if !fissure => mix(s.rock, s.ground, facet),
        _ => mix(s.shadow, s.rock, 12),
    }
}

// Broken patches of packed dust with occasional groups of small chips.
// Keep the middle of the lane low contrast under sprites and placed marks.
pub(super) fn floor(s: Style, site: Site, x: i32, y: i32) -> Color {
    let u = x.rem_euclid(8);
    let v = y.rem_euclid(8);
    let [n, e, south, w, nw, ne, se, sw] = site.bank;
    let gap = |bank: bool, d: i32| if bank { d } else { 8 };
    let top = gap(n, v);
    let left = gap(w, u);
    let mut d = top.min(left).min(gap(e, 8 - u)).min(gap(south, 9 - v));
    for (bank, a, b) in [(nw, u, v), (ne, 7 - u, v), (se, 7 - u, 7 - v), (sw, u, 7 - v)] {
        if bank {
            d = d.min(a.max(b) + a.min(b) / 2 + 1);
        }
    }
    let dust = y + fold(x, 33) / 4 - fold(x + 12, 17) / 5 + fold(x, 7) / 5;
    let grain = dust.rem_euclid(19);
    let chip = seed(x.div_euclid(5), y.div_euclid(3));
    let shade = match d + chip % 2 {
        0 => 17,
        1..=2 => 12,
        3..=4 if d == top || d == left => 8,
        3..=5 => 5,
        6..=7 if chip % 3 == 0 => 4,
        _ if grain <= 4 && (x + dust * 2).rem_euclid(41) < 27 => 2,
        _ if grain >= 16 && (x - dust).rem_euclid(33) < 13 => {
            return mix(s.ground, s.sun, 3);
        }
        _ => 0,
    };
    let base = mix(s.ground, s.rock, shade);
    let row = y.div_euclid(14);
    let offset = x + row * 17;
    let h = seed(offset.div_euclid(25), row);
    let a = offset.rem_euclid(25) - h % 13;
    let b = y.rem_euclid(14) - (h / 13) % 8;
    // The larger flakes settle in the shade. A short, broken seam in
    // occasional patches of dry ground keeps the chips from repeating.
    if d < 6 && h % 2 == 0 {
        match (a, b) {
            (1..=3, 2) | (5..=6, 4) => return mix(base, s.sun, 15),
            (0..=3, 3) | (4..=6, 5) => return mix(base, s.rock, 21),
            (2..=3, 4) | (8, 3) => return mix(base, s.rock, 12),
            _ => {}
        }
    } else if h % 7 == 0 {
        let line = match a {
            0..=3 => 5,
            4..=6 => 8 - a,
            7..=10 => 2,
            11..=13 => 1,
            _ => return base,
        };
        return match b - line {
            0 => mix(base, s.rock, 6),
            1 if a < 10 => mix(base, s.sun, 5),
            _ => base,
        };
    }
    match (a, b) {
        (1..=3, 2) | (6, 1) | (8..=9, 5) if h % 3 == 0 || d < 6 => mix(base, s.sun, 12),
        (0..=3, 3) | (6, 2) | (9..=10, 6) if h % 3 == 0 || d < 6 => mix(base, s.rock, 9),
        (3..=5, 4) | (7, 3) if h % 3 == 1 => mix(base, s.rock, 5),
        (2..=4, 5) if h % 3 == 1 => mix(base, s.sun, 6),
        _ => base,
    }
}
