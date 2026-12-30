//! Two tiny inclusions blink until the hidden encounter is resolved.

use super::{Pen, Point, Window, variation};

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
                put(54 * 16 + x + u, 14 * 16 + y - height + row, ink, 255);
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
        let phase = (tick + variation(x, y)) % 112;
        let blink = asleep || matches!(phase, 0..=2 | 9..=10);
        for (v, row) in STONE.iter().enumerate() {
            for (u, ink) in row.iter().enumerate() {
                let color = match ink {
                    b'#' => 0x37313b,
                    b'b' => 0x673e39,
                    b'o' => 0xab5b3c,
                    b'r' => 0xd97e48,
                    b'c' => 0xf4b077,
                    b'w' => 0xffedbc,
                    b'e' if blink => 0xbe6b4c,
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
