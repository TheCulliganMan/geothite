//! The backboard and light are above the last rung of a climb. A pair of
//! curved handles and a shrinking flight mark the lip of a descending shaft.

use crystal_render_api::minnesota_places::flights::{self, Flight};

use super::style::Motif;
use super::{Color, Site, Style, mix};

pub(super) fn at(style: Style, site: Site) -> Option<Flight> {
    let x = site.x.rem_euclid(4);
    let y = site.y.rem_euclid(4);
    if site.outside || x < 2 {
        return None;
    }
    if let Some(layout) = flights::layout(style.map) {
        if y >= 2 || u16::from(site.tile) != layout.first_glyph + (2 * y + x - 2) as u16 {
            return None;
        }
        let pos = [site.x.div_euclid(2), site.y.div_euclid(2)];
        // The track variants on the pump floor share Haulage's source
        // drawing even when only the plain block is used for its two warps.
        let mut shared = layout.sheet == "mn_iron_haulage_rock" && matches!(site.block, 0x56 | 0x57);
        for &(point, block, flight) in layout.landings {
            if block == site.block {
                if point == pos {
                    return Some(flight);
                }
                shared = true;
            }
        }
        // A cropped or relocated source drawing retains its native brass
        // rungs. Do not infer an upward exit from an unrelated landing.
        return shared.then_some(Flight::IronDrop);
    }
    if y < 2 || style.map == "MnR05RockCut" {
        return None;
    }
    let ice = style.motif == Motif::Frost;
    let first = match (ice, site.block) {
        (true, 3) => 0x0a,
        (_, 7) => 0x2a,
        (false, 0x0b | 0x15) => 0x22,
        (false, 0x1f) => 0x20,
        _ => return None,
    };
    if site.tile != first + (x - 2 + 16 * (y - 2)) as u8 {
        return None;
    }
    let origin = [i64::from(site.x & !1), i64::from(site.y & !1)];
    let sheet = if ice { "ice_path" } else { "cave" };
    Some(flights::flight(style.map, sheet, origin, site.block))
}

pub(super) fn pixel(flight: Flight, s: Style, x: i32, y: i32) -> Color {
    let x = x.rem_euclid(16);
    let y = y.rem_euclid(16);
    let edge = x.min(15 - x);
    let iron = matches!(flight, Flight::IronRise | Flight::IronDrop);
    let (post, shine, glow) = match flight {
        Flight::IronRise | Flight::IronDrop => ([46, 75, 88], [255, 196, 87], [252, 244, 173]),
        Flight::IceRise | Flight::IceDrop => ([32, 92, 107], [235, 158, 74], [187, 255, 241]),
        Flight::TimberRise | Flight::TimberDrop => ([138, 76, 39], [244, 176, 80], [255, 241, 167]),
    };
    let dark = mix(s.shadow, [5, 8, 17], 19);
    let bolt = [195, 214, 203];
    if matches!(flight, Flight::TimberRise | Flight::IronRise | Flight::IceRise) {
        return match (edge, y) {
            (0..=1, 0..=1 | 15) => s.ground,
            (_, 0) | (0, _) | (_, 15) => s.shadow,
            (2..=7, 1) if !iron || x % 3 != 0 => shine,
            (7, 2) | (6, 3) | (5, 4) => glow,
            (1..=2, 3 | 12) => bolt,
            (1..=2, _) | (_, 5) => post,
            (4, 6..=14) => shine,
            (5..=7, 6 | 9 | 12) => glow,
            (5..=7, 7 | 10 | 13) | (3, 6..=14) => post,
            _ => dark,
        };
    }
    match (edge, y) {
        (0..=1, 0..=1 | 14..=15) | (0, _) => s.ground,
        (_, 0 | 15) | (1, _) => s.shadow,
        (3..=4, 1) | (2 | 5, 2..=4) => shine,
        (3..=4, 2..=4) => dark,
        (_, 5) | (2, 6..=13) => post,
        (4, 6..=8) | (5, 9..=11) => shine,
        (5..=7, 6) => glow,
        (6..=7, 9) => mix(shine, post, 12),
        (6..=7, 11..=12) => mix(post, dark, 8),
        (_, 14) if iron && x % 4 < 2 => shine,
        (_, 14) => post,
        _ => dark,
    }
}
