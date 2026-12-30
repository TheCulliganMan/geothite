//! Two tiny inclusions blink until the hidden encounter is resolved.

use super::{Pen, Point, Window, variation};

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
