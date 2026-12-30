//! The fluted rock continues under the spring. Its lit top and dark foot
//! stay within the four wall cells even where the player surfs beside it.
use crystal_render_api::minnesota_places::spring::Detail;

use super::{Color, Site, Style, mix};

pub(super) fn detail(map: &str, site: Site) -> Option<Detail> {
    let detail = Detail::at(map, site.block)?;
    let col = site.x.rem_euclid(4) as u8;
    let row = site.y.rem_euclid(4) as u8;
    detail.matches(col, row, u16::from(site.tile)).then_some(detail)
}

pub(super) fn paint(
    detail: Detail,
    style: Style,
    x: i32,
    y: i32,
    ground: Color,
) -> Color {
    let (x, y) = (x.rem_euclid(32), y.rem_euclid(32));
    if detail == Detail::Bench {
        return bench(x, y).unwrap_or(ground);
    }
    let tint = if detail == Detail::Quartz { [92, 214, 232] } else { [192, 134, 248] };
    for (cx, tip, h) in [(11, 5, 8), (16, 1, 13), (20, 6, 7)] {
        let dx = x - cx;
        let dy = y - tip;
        if dy < 0 || dy > h || dx.abs() > 2.min(dy) {
            continue;
        }
        return if dy <= 2 {
            mix(tint, [255; 3], 26)
        } else if dx == -2 || dy == h {
            style.shadow
        } else if dx < 1 {
            tint
        } else {
            mix(style.rock, tint, 10)
        };
    }
    let dx = (x - 15).abs();
    let dy = (y - 17).abs();
    let rim = (dx * 2 + dy).max(dy * 2 + dx);
    let step = (x / 4 % 3) - 1;
    if rim > 32 + step || dx > 14 || dy > 13 {
        return ground;
    }
    if rim > 29 + step || dy == 13 || dx == 14 {
        return if y > 19 { mix(style.water, tint, 14) } else { style.shadow };
    }
    let band = y + dx / 4 + step;
    match band {
        0..=10 | 21 => mix(style.rock, tint, 17),
        11..=15 => mix(style.ground, style.rock, 12),
        16 | 22 | 27 => style.shadow,
        24..=26 => mix(style.rock, [57, 117, 85], 16),
        _ => style.rock,
    }
}

// Folded blanket, rolled pad and enamel flask on Otta's folding bench.
fn bench(x: i32, y: i32) -> Option<Color> {
    Some(match (x, y) {
        (25..=27, 0) | (24..=28, 1) | (24..=28, 7) => [41, 45, 62],
        (25, 2..=6) => [255, 241, 168],
        (24..=28, 2..=6) => [239, 158, 49],
        (20..=22, 5) => [205, 226, 216],
        (20..=22, 6..=8) => [69, 108, 122],
        (4..=13, 1 | 5) | (4 | 13, 2..=4) => [22, 56, 63],
        (6 | 11, 2..=4) => [120, 64, 42],
        (5..=12, 2) => [132, 198, 141],
        (5..=12, 3..=4) => [49, 125, 96],
        (5 | 12, 6..=12) => [248, 201, 126],
        (4..=13, 6..=9) => [202, 61, 49],
        (4..=13, 10..=12) => [133, 39, 41],
        (1..=30, 3 | 6 | 9) => [94, 48, 42],
        (1..=30, 4 | 7) => [221, 152, 79],
        (1..=30, 5 | 8 | 10) => [153, 84, 52],
        (3..=28, 11) => [63, 43, 42],
        (3 | 4 | 26 | 27, 12..=14) | (25, 12) => [44, 51, 63],
        (2..=5 | 25..=28, 15) => [29, 33, 48],
        _ => return None,
    })
}
