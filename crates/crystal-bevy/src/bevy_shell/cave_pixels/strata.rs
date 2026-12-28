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

// Map-continuous bedding and fissures, sampled in native room pixels.
// Long, irregular facets replace the old repeating 17px diagonal scallops.
// Keep their darkest values behind the existing bright playable cliff lip.
fn bend(x: i32, length: i32, salt: i32, amplitude: i32) -> i32 {
    let cell = x.div_euclid(length);
    let t = x.rem_euclid(length);
    let a = seed(cell, salt) % (amplitude * 2 + 1) - amplitude;
    let b = seed(cell + 1, salt) % (amplitude * 2 + 1) - amplitude;
    (a * (length - t) + b * t).div_euclid(length)
}

fn interior(s: Style, x: i32, y: i32) -> Color {
    // Distinct geological construction is more than a tint. Limestone
    // shelves are low; iron-bearing stone is tilted and fractured;
    // agate has sinuous fine laminae, and frozen granite has long breaks.
    let (bed, length, slant, rise, salt) = match s.motif {
        Motif::Calcite => (18, 39, 9, 4, 17),
        Motif::Lamps => (22, 49, 4, 6, 31),
        Motif::Ore => (20, 37, 3, 5, 47),
        Motif::Agate => (24, 57, 7, 8, 59),
        Motif::Mushrooms => (24, 43, 11, 6, 73),
        Motif::Basin => (20, 55, 13, 4, 89),
        Motif::Frost => (27, 53, 5, 7, 101),
    };
    let wave = bend(x, length, salt, rise + 3) + bend(x + 13, length / 2, salt + 1, 3);
    let elevation = match s.motif {
        Motif::Frost | Motif::Ore => y - x.div_euclid(slant) + wave,
        Motif::Agate => y + x.div_euclid(slant) + wave + fold(x + 9, 29) / 4,
        _ => y + x.div_euclid(slant) + wave,
    };
    let band = elevation.div_euclid(bed);
    let v = elevation.rem_euclid(bed);
    let offset = seed(band, salt + 2) % length;
    // One staggered shear follows a long face. It can meet a bedding seam
    // across an arbitrary 8px glyph and never resets at a metatile edge.
    let along = x + offset + bend(y, bed + 11, salt + band, 4);
    let cell = along.div_euclid(length);
    let u = along.rem_euclid(length);
    let local = seed(cell, band + salt);
    let split = length / 3 + local % (length / 3);
    let lean = if local % 2 == 0 { 1 } else { -1 };
    let shear = split + lean * (v - bed / 2).div_euclid(2)
        + fold(v + local % 11, 6) / 2 - 2;
    let broad = if u < shear { 6 + local % 4 } else { 3 + (local / 7) % 4 };
    // Natural sedimentary boundaries are torn and interrupted, not a
    // continuous square outline. Open faults taper toward the bed seam.
    let broken = (u + local % 17).rem_euclid(length) < length * 2 / 3;
    let seam = v == 0 && broken || (v == bed - 1 && local % 5 == 0 && u < shear);
    let fissure = (u == shear && local % 3 != 1 && v > 2 && v < bed * 2 / 3)
        || (u == 0 && local % 5 == 2 && v > bed / 2 && v < bed - 2);
    // Secondary angular fault is a few pixels wide and ends inside the
    // facet, resembling a crack rather than repeating masonry joints.
    let fracture = local % 6 == 1 && v > bed / 3 && v < bed - 3
        && u == (shear - 5 + (2 * v - bed).div_euclid(3));
    let rim_zone = (u + local % 7).rem_euclid(19) < 13;
    let cap = rim_zone && match s.motif {
        Motif::Calcite | Motif::Basin => v <= 2 && u > 3 && u < length - 4,
        Motif::Agate => matches!(v, 1 | 4 | 8) && local % 5 != 0,
        Motif::Frost => v <= 1 && u > 3 && u < shear,
        Motif::Ore | Motif::Lamps => v == 1 && u > 5 && u < shear + 5,
        Motif::Mushrooms => v <= 2 && u > shear && u < length - 6,
    };
    let facet = if seam || fissure {
        1
    } else if fracture {
        2
    } else if cap {
        11 + local % 5
    } else if v + fold(u + local % 17, 13) / 3 < bed / 3
        && u < shear - 2 && local % 4 != 0 {
        broad + 3
    } else if v > 2 * bed / 3 && u > shear + 1 {
        broad.saturating_sub(2)
    } else {
        broad
    };
    // Subtle hand-sized cleaved flakes along the lower half of long
    // stratal faces, rather than random high-contrast pixel noise.
    let chip_x = u - (local % (length - 10) + 5);
    let chip_y = v - (local / 31) % (bed - 6) - 3;
    let flake = if local % 3 == 0 {
        match (chip_x, chip_y) {
            (0..=2, 0) | (3..=4, 1) => 2,
            (1..=2, 1) | (4, 2) => -2,
            _ => 0,
        }
    } else { 0 };
    // The large planes still have small rock cleavage. Broken ridges are
    // laid out along a second geological scale (11–15 pixels), with
    // shorter splinters and granular mineral pockets. Only subdued ink
    // variation is used; this must never compete with walkable faces.
    let (grain_height, grain_length, grain_slant) = match s.motif {
        Motif::Calcite | Motif::Basin => (11, 18, 9),
        Motif::Ore | Motif::Lamps => (13, 19, 3),
        Motif::Agate => (11, 23, 7),
        Motif::Mushrooms => (15, 17, 11),
        Motif::Frost => (15, 21, 5),
    };
    let small_y = if matches!(s.motif,Motif::Ore|Motif::Frost) {
        y - x.div_euclid(grain_slant)
    } else {
        y + x.div_euclid(grain_slant)
    } + bend(x, 19, salt + 7, 2);
    let small_row = small_y.div_euclid(grain_height);
    let grain_v = small_y.rem_euclid(grain_height);
    let grain_x = x + seed(small_row,salt+8).rem_euclid(grain_length);
    let grain_u = grain_x.rem_euclid(grain_length);
    let grit = seed(grain_x.div_euclid(grain_length),small_row+salt);
    let tip = (grain_u - grit % grain_length).abs();
    let cut = grain_v - (tip / 5 + grit % 3);
    let small = if !seam && !fissure && !fracture {
        if grit % 5 != 0 && grain_u > 1 && grain_u < grain_length - 2 {
            match cut {
                0 if tip < 7 => 4,
                1 if tip < 6 => 2,
                2 if tip < 5 && grit%3==0 => -3,
                -1 if tip < 4 && grit%4==0 => -2,
                _ => 0,
            }
        } else if grit%3==0 && (2..=4).contains(&grain_u) && (5..=7).contains(&grain_v) {
            if (grain_u+grain_v)%2==0 { 2 } else { -1 }
        } else { 0 }
    } else { 0 };
    let mut color = mix(s.shadow, s.rock, (facet + flake + small).clamp(0,20));
    // Sparse mineral seams are attached to the actual bed, not freestanding
    // glitter. Frost's cold quartz and iron/agate mineral bands read
    // differently even when their local room palettes are similar.
    if !seam && !fissure && local % 5 == 0 && u > 9 && u < shear - 3 {
        let mineral = match s.motif {
            Motif::Ore if v == 4 || v == 5 => 5,
            Motif::Agate if v == 8 || v == 9 => 4,
            Motif::Frost if v == 2 && u % 7 < 5 => 4,
            _ => 0,
        };
        if mineral > 0 {
            color = mix(color, s.ground, mineral);
        }
    }
    color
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_bedrock_bedding_is_geologically_distinct_and_not_a_repeating_tile() {
        let maps = [
            ("MnR01Cave1F", "cave"),
            ("MnR09Cave1F", "cave"),
            ("MnR10Cave1F", "cave"),
            ("MnR20Cave1F", "cave"),
            ("MnR03Cave1F", "cave"),
            ("MnInnerBasin", "cave"),
            ("MnVoyageursIce1F", "ice_path"),
        ];
        let mut profiles = std::collections::BTreeSet::new();
        for (map, bank) in maps {
            let style = Style::room(map, bank).expect("native cave motif");
            // Evaluate geometry in one neutral palette so the proof is not
            // merely seven different color schemes. The actual production
            // call still retains each map's existing palette.
            let neutral = Style {
                shadow: [24, 26, 35],
                rock: [91, 98, 113],
                ground: [151, 156, 169],
                ..style
            };
            let mut profile = Vec::new();
            let mut horizontal_matches = 0;
            let mut vertical_matches = 0;
            let mut shades = std::collections::BTreeSet::new();
            for y in 0..96 {
                for x in 0..128 {
                    let c = interior(neutral, x, y);
                    horizontal_matches += usize::from(c == interior(neutral, x + 32, y));
                    vertical_matches += usize::from(c == interior(neutral, x, y + 32));
                    assert!(c.iter().zip(neutral.rock).all(|(&n, rock)| n < rock));
                    shades.insert(c);
                    profile.push(c);
                }
            }
            assert!(horizontal_matches < profile.len() * 9 / 10, "{map}: 32px repeat");
            assert!(vertical_matches < profile.len() * 9 / 10, "{map}: 32px repeat");
            assert!(shades.len() >= 7, "{map}: no readable layered faces");
            assert!(profiles.insert(profile), "{map}: duplicated geology");
        }
        assert_eq!(profiles.len(),7);
    }
}
