//! Stepped ice ridges and blue shards on Superior's blocked interior plots.
use crystal_render_api::minnesota_places::superior::Ridge;

use super::{Color, Site, Style, mix, seed, strata};

pub(super) fn ridge(s: Style, site: Site) -> Option<Ridge> {
    if site.outside {
        return None;
    }
    crystal_render_api::minnesota_places::superior::ridge(
        s.map, [site.x, site.y], site.block, u16::from(site.tile),
    )
}

pub(super) fn pixel(form: Ridge, s: Style, site: Site, x: i32, y: i32) -> Color {
    let (cx, peak, lean) = match form {
        Ridge::Rift => (18, 4, 1),
        Ridge::Crown => (12, 6, -1),
        Ridge::Moraine => (19, 1, -1),
        Ridge::Splinter => (10, 5, 1),
    };
    let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
    // Each shaft has a bright broken top, a blue blade and a thin edge
    // catching light. Draw the overlapping front pair first.
    for (dx, top, base, half, tilt) in [
        (3 * lean, peak + 10, 24, 3, lean),
        (-5 * lean, peak + 7, 23, 4, -lean),
        (0, peak, 21, 5, lean),
        (7 * lean, peak + 5, 20, 3, lean),
    ] {
        let axis = cx + dx + (base - v) * tilt / 5;
        let a = u - axis;
        let tip = v - top;
        let d = a.abs();
        if v > base || tip < d || d > half {
            continue;
        }
        return match (d, tip) {
            _ if d == half || v == base => s.shadow,
            _ if d == tip || tip == 1 => [235, 254, 253],
            _ if tip < half + 1 && a < 0 => mix(s.glow, s.sun, 23),
            _ if a == 1 && v < base - 4 => s.glow,
            _ if a >= 1 => mix(s.water, s.shadow, 8),
            _ if a == 0 => mix(s.glow, s.water, 5),
            _ => mix(s.glow, s.water, 20),
        };
    }
    let corner = (u - 15).abs();
    let grain = seed(x.div_euclid(3), y.div_euclid(2));
    let crown = 8 + (corner - 7).max(0) / 2 + (u - cx).abs() / 6;
    let foot = 29 - corner / 4 - (u + v).rem_euclid(7) / 6;
    let edge = corner + (v - 18).abs() / 3;
    if v < crown || v > foot || edge > 16 {
        let bed = strata::floor(s, site, x, y);
        if v < crown {
            return bed;
        }
        return match grain % 29 {
            0 => s.sun,
            1 | 2 => s.rock,
            _ if v <= foot + 2 => mix(bed, s.shadow, 16),
            _ => bed,
        };
    }
    let joint = (u + v / 3 - cx).rem_euclid(8);
    match v {
        _ if v == foot || edge == 16 || v == crown => s.shadow,
        _ if v < crown + 3 => s.sun,
        _ if v < crown + 7 => mix(s.ground, s.glow, 7),
        _ if joint == 0 => s.shadow,
        _ if joint == 1 && v <= 21 => s.ground,
        _ if grain % 13 == 0 || (v == 23 && joint <= 4) => mix(s.rock, s.glow, 12),
        _ if v >= foot - 2 => mix(s.rock, s.shadow, 20),
        _ => s.rock,
    }
}
