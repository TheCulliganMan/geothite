//! Two tiny inclusions blink until the hidden encounter is resolved.

use crystal_core::northstar::agatot;

use super::{Field, Pen, Point, Window, variation};

pub(super) fn scatter(field: &Field<'_>, window: Window, snow: bool, put: &mut Pen<'_>) {
    for &(x, y) in agatot::shingle(&field.map.map_name) {
        let center = [x * 16 + 8, y * 16 + 8];
        if !window.sees([center[0] - 8, center[1] - 8], 16, 16)
            || !matches!(field.block(x, y), Some(1 | 2))
            || field.cell(x, y) != Some("FLOOR")
        {
            continue;
        }
        for (dx, dy, size, color) in agatot::pebbles(x, y) {
            let (cx, cy) = (center[0] + dx, center[1] + dy);
            let [body, band] = agatot::AGATE_INKS[color];
            let rad = size / 2;
            let high = (size - 1) / 2;
            for v in -high..=high {
                let cut = i32::from(v.abs() == high);
                for u in -rad + cut..size - rad - cut {
                    let stripe = match color % 4 {
                        0 => (u + v).abs() == 1,
                        1 => v == u.signum(),
                        2 => u - v == 0,
                        _ => u.abs() + v.abs() == high - 1,
                    };
                    let ink = if v == high { 0x181825 }
                        else if snow && v == -high { 0xdbe5ed }
                        else if v == -high && u == -1 { 0xffe8bf }
                        else if size > 3 && stripe { band }
                        else { body };
                    put(cx + u, cy + v, ink, 255);
                }
            }
        }
    }
}

// Rust-colored, wave-worn slabs at the end of the charcoal beach.
// Let the brightest planes catch the sun above a thin wet foot.
pub(super) fn iron_point(snow: bool, put: &mut Pen<'_>) {
    let top = if snow { 0xf2eee3 } else { 0xd68a55 };
    let face = if snow { 0x9d9ba9 } else { 0xac5742 };
    for (x, y, span, height) in [
        (3, 7, 5, 6), (10, 12, 4, 5), (5, 18, 8, 10),
        (12, 21, 3, 4), (5, 25, 6, 8), (3, 30, 4, 4),
    ] {
        for row in 0..=height {
            let cut = (height - row * 2).max(0) / 2 + i32::from(row == height);
            for u in (-span + cut)..=(span - cut) {
                let grain = variation(u + x, y + row);
                let ink = if row == height || u == span - cut {
                    0x373446
                } else if row * 3 + u < height && grain % 8 != 1 {
                    top
                } else if u + row / 3 < 3 && grain % 7 != 0 {
                    face
                } else {
                    0x713e41
                };
                put(62 * 16 + 8 + x + u, 18 * 16 + y - height + row, ink, 255);
            }
        }
    }
}

const STONE: [&[u8; 11]; 8] = [
    b"....###....",
    b"..##cco##..",
    b".#owrrwro#.",
    b".#crcwrrr#.",
    b"#orwrccro##",
    b"#boeoooeob#",
    b".#bbbobb##.",
    b"..######...",
];

pub(super) struct Stone {
    pub(super) at: Point,
    pub(super) flag: String,
}

impl Stone {
    pub(super) fn draw(&self, window: Window, tick: usize, asleep: bool, put: &mut Pen<'_>) {
        let [x, y] = self.at;
        let [body, band] = agatot::shell_inks(x / 16, y / 16);
        let shade = (body >> 1) & 0x7f7f7f;
        let phase = (tick + variation(x, y)) % 112;
        let blink = asleep || matches!(phase, 0..=2 | 9..=10);
        for (v, row) in STONE.iter().enumerate() {
            for (u, ink) in row.iter().enumerate() {
                let color = match ink {
                    b'#' => 0x37313b,
                    b'b' => shade,
                    b'o' => body,
                    b'r' => shade + ((band >> 1) & 0x7f7f7f),
                    b'c' => band,
                    b'w' => 0xfff3d5,
                    b'e' if blink => body,
                    b'e' => 0x211d2c,
                    _ => continue,
                };
                put(x + 3 + u as i32, y + 5 + v as i32, window.tint(color), 255);
            }
        }
        if !asleep && (43..=47).contains(&phase) {
            put(x + 6, y + 7, window.tint(0xfffee9), 255);
        }
    }
}
