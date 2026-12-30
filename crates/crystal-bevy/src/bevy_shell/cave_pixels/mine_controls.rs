//! Machine faces on the Iron Range. A painted gauge has no fixed reading.
//! The script reports the current pressure when the player inspects it.

use crystal_render_api::minnesota_places::haulage::{self, Control};

use super::{Color, Site};

const INK: Color = [19, 26, 38];
const SHADE: Color = [37, 52, 69];
const IRON: Color = [79, 101, 115];
const EDGE: Color = [169, 193, 195];
const BRASS: Color = [236, 159, 49];
const SUN: Color = [255, 225, 117];
const PUMP: Color = [47, 132, 120];
const LIGHT: Color = [112, 206, 168];
const RED: Color = [208, 57, 42];
const RIM: Color = [255, 123, 66];

pub(super) fn pixel(map: &str, site: Site, x: i32, y: i32) -> Option<Color> {
    let kind = haulage::control(
        map, site.block, site.x.rem_euclid(4) as u8, site.y.rem_euclid(4) as u8,
        u16::from(site.tile),
    )?;
    let (u, v) = (x.rem_euclid(32), y.rem_euclid(32));
    Some(match kind {
        Control::Shutter if map == "MnIronSump" => shutter(u, v),
        Control::Shutter => shutter(v, 31 - u),
        Control::Gauges => meters(u, v),
        Control::Housing if map == "MnIronHaulage" && site.x.div_euclid(4) == 7 => meters(u, v),
        Control::Housing => wheel(u, v),
        Control::Fan => fan(u, v),
    })
}

fn safety(x: i32, y: i32) -> Color {
    if (x + y).rem_euclid(8) < 4 {
        if y % 4 == 0 { SUN } else { BRASS }
    } else {
        INK
    }
}

fn shutter(x: i32, y: i32) -> Color {
    match (x, y) {
        (0 | 31, _) | (_, 0 | 31) => INK,
        (2 | 29, 2 | 29) => EDGE,
        (1..=3 | 28..=30, 5..=8) => RED,
        (1..=3 | 28..=30, 4) => RIM,
        (1..=3 | 28..=30, _) => SHADE,
        (4 | 27, _) => EDGE,
        (_, 1 | 7 | 26) => IRON,
        (_, 2..=5 | 27..=30) => safety(x, y),
        (_, 6 | 25) => INK,
        (7 | 24, 10 | 15 | 20) => EDGE,
        _ => match y % 5 {
            0 => IRON,
            1 | 2 => SHADE,
            4 => EDGE,
            _ => INK,
        },
    }
}

fn housing(x: i32, y: i32) -> Color {
    match (x, y) {
        (0 | 31, _) | (_, 0 | 31) => INK,
        (2 | 29, 2 | 24 | 29) => EDGE,
        (1..=3 | 28..=30, _) => SHADE,
        (_, 1 | 22) => LIGHT,
        (_, 2..=21) => PUMP,
        (_, 23..=25) => SHADE,
        (_, 26 | 30) => INK,
        (_, 27..=29) => safety(x, y),
        _ => IRON,
    }
}

fn wheel(x: i32, y: i32) -> Color {
    let (dx, dy) = (2 * x - 31, 2 * y - 23);
    let r = dx * dx + dy * dy;
    match r {
        0..=15 => SUN,
        16..=38 => INK,
        39..=245 if dx.abs() < 3 || (dx.abs() - 2 * dy.abs()).abs() <= 3 => RED,
        39..=230 => SHADE,
        231..=271 => INK,
        272..=403 if dy < -4 => RIM,
        272..=403 => RED,
        404..=489 => INK,
        _ => housing(x, y),
    }
}

fn meters(x: i32, y: i32) -> Color {
    let (u, v) = (if x < 16 { x - 9 } else { x - 22 }, y - 10);
    let r = u * u + v * v;
    match (r, x, y) {
        (0..=16, _, _) if v <= -2 && u % 2 == 0 => SHADE,
        (0..=16, _, _) => [242, 234, 195],
        (17..=25, _, _) => BRASS,
        (26..=36, _, _) => INK,
        (_, 7..=10 | 20..=23, 18..=20) => LIGHT,
        (_, 6..=25, 17..=21) => SHADE,
        _ => housing(x, y),
    }
}

fn fan(x: i32, y: i32) -> Color {
    let (dx, dy) = (2 * x - 31, 2 * y - 27);
    let r = dx * dx + dy * dy;
    match r {
        0..=17 => BRASS,
        18..=49 => SHADE,
        50..=364 if dx.abs() < 2 || dy.abs() < 2 => SHADE,
        50..=364 => {
            let (u, v) = if dx * dy >= 0 { (dx.abs(), dy.abs()) } else { (dy.abs(), dx.abs()) };
            if u > v && u - v < 12 { LIGHT } else if v <= u * 3 { PUMP } else { INK }
        }
        365..=440 => INK,
        441..=533 => BRASS,
        534..=612 => EDGE,
        _ if y >= 27 => safety(x, y),
        _ => SHADE,
    }
}
