//! Sleepered tramway bends, using the same 2.5 and 13.5 pixel radii as
//! the rails on the mine floor. Pixel centres sit half a pixel inboard.
use crystal_render_api::minnesota_places::haulage::{self, Fitting};

use super::{Color, Site};

const BED: Color = [31, 39, 48];
const SLEEPER: Color = [114, 72, 53];
const STEEL: Color = [111, 135, 142];
const EDGE: Color = [67, 80, 85];
const RAIL: Color = [167, 187, 183];
const BOLT: Color = [228, 204, 144];
const AMBER: Color = [243, 163, 46];

pub(super) fn pixel(map: &str, site: Site, x: i32, y: i32) -> Option<Color> {
    let part = haulage::fitting(
        map,
        site.block,
        site.x.rem_euclid(4) as u8,
        site.y.rem_euclid(4) as u8,
        u16::from(site.tile),
    )?;
    let (u, v) = (x.rem_euclid(16), y.rem_euclid(16));
    Some(match part {
        Fitting::Across => straight(u, v),
        Fitting::Drain => match (u, v) {
            (1 | 14, 1 | 14) => BOLT,
            (_, 0 | 14) => RAIL,
            (0 | 15, _) | (_, 1 | 15) => EDGE,
            (2 | 13, 6..=9) => AMBER,
            _ if u % 2 == 1 => STEEL,
            _ if v % 5 == 3 => [35, 85, 82],
            _ => BED,
        },
        Fitting::Buffer => match (u, v) {
            (0..=4, _) => straight(u, v),
            (5..=7, 1..=4 | 11..=14) => EDGE,
            (9, 2 | 13) => BOLT,
            (8..=10, 1..=14) if (u + v).rem_euclid(6) < 3 => AMBER,
            (11, 1..=14) | (12..=14, 2 | 13) => RAIL,
            (12..=14, 3..=12) => EDGE,
            _ => BED,
        },
        Fitting::Plate => match (u % 8, v % 8) {
            (0, _) | (_, 0) => RAIL,
            (7, _) | (_, 7) => BED,
            (1 | 6, 1 | 6) => BOLT,
            (2..=5, 2 | 4) => BED,
            _ => EDGE,
        },
        Fitting::SouthWest => bend(u, 15 - v),
        Fitting::SouthEast => bend(15 - u, 15 - v),
        Fitting::NorthEast => bend(15 - u, v),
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
