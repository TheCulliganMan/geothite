//! Sleepered tramway bends, using the same 2.5 and 13.5 pixel radii as
//! the rails on the mine floor. Pixel centres sit half a pixel inboard.
use crystal_render_api::minnesota_places::haulage::{self, Track};

use super::{Color, Site};

const BED: Color = [31, 39, 48];
const SLEEPER: Color = [114, 72, 53];
const EDGE: Color = [67, 80, 85];
const RAIL: Color = [167, 187, 183];
const BOLT: Color = [228, 204, 144];
const AMBER: Color = [243, 163, 46];

pub(super) fn pixel(map: &str, site: Site, x: i32, y: i32) -> Option<Color> {
    let part = haulage::track(
        map,
        site.block,
        site.x.rem_euclid(4) as u8,
        site.y.rem_euclid(4) as u8,
        u16::from(site.tile),
    )?;
    let (u, v) = (x.rem_euclid(16), y.rem_euclid(16));
    Some(match part {
        Track::Across => straight(u, v),
        Track::Buffer => match (u, v) {
            (0..=4, _) => straight(u, v),
            (5..=7, 1..=4 | 11..=14) => EDGE,
            (9, 2 | 13) => BOLT,
            (8..=10, 1..=14) if (u + v).rem_euclid(6) < 3 => AMBER,
            (11, 1..=14) | (12..=14, 2 | 13) => RAIL,
            (12..=14, 3..=12) => EDGE,
            _ => BED,
        },
        Track::Plate => match (u % 8, v % 8) {
            (0, _) | (_, 0) => RAIL,
            (7, _) | (_, 7) => BED,
            (1 | 6, 1 | 6) => BOLT,
            (2..=5, 2 | 4) => BED,
            _ => EDGE,
        },
        Track::SouthWest => bend(u, 15 - v),
        Track::SouthEast => bend(15 - u, 15 - v),
        Track::NorthEast => bend(15 - u, v),
    })
}

fn straight(u: i32, v: i32) -> Color {
    match v {
        2 | 13 => RAIL,
        3 | 14 => EDGE,
        1 | 12 if u % 4 == 1 => BOLT,
        _ if u % 4 == 1 || u % 4 == 2 => SLEEPER,
        _ => BED,
    }
}

fn bend(u: i32, v: i32) -> Color {
    let (a, b) = (2 * u + 1, 2 * v + 1);
    let radius_sq = a * a + b * b;
    match radius_sq {
        16..=36 | 676..=784 => RAIL,
        37..=64 | 785..=900 => EDGE,
        _ if (a - 5 * b).abs() <= 6 || (b - 5 * a).abs() <= 6
            || (2 * a - 3 * b).abs() <= 4 || (2 * b - 3 * a).abs() <= 4 => SLEEPER,
        _ => BED,
    }
}
