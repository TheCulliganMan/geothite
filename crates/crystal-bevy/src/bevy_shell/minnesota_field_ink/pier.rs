//! The pier head and the two floating fishing decks. Side rails occupy
//! exactly one blocked square. The western boarding faces have no rail.

use super::super::{CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y};

const LINE: u32 = 0x28253b;
const OAK: u32 = 0x895043;
const LIGHT: u32 = 0xffe5a4;
const IRON: u32 = 0x486078;
const RED: u32 = 0xea4d34;
const CREAM: u32 = 0xfff4d9;

struct Pier<'a> {
    left: i32,
    top: i32,
    night: bool,
    snow: bool,
    data: &'a mut [u8],
}

impl Pier<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: u32) {
        const WIDTH: i32 = CLASSIC_SCROLL_TILES_X as i32 * 8;
        const HEIGHT: i32 = CLASSIC_SCROLL_TILES_Y as i32 * 8;
        let [_, r, g, b] = ink.to_be_bytes();
        let rgb = if self.night && ink != LIGHT {
            [r / 2, g / 2 + g / 8, b / 2 + b / 4 + 28]
        } else {
            [r, g, b]
        };
        let x = self.left + x;
        let y = self.top + y;
        for v in y.max(0)..(y + h).min(HEIGHT) {
            for u in x.max(0)..(x + w).min(WIDTH) {
                let i = ((v * WIDTH + u) * 4) as usize;
                self.data[i..i + 3].copy_from_slice(&rgb);
            }
        }
    }

    fn boards(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for row in (0..h).step_by(8) {
            let v = y + row;
            let color = (if self.snow {[0xddebf1,0xeaf3f7,0xd2e3ed]} else {[0xd9965c,0xe6ad6b,0xd99961]})[(row / 8 % 3) as usize];
            self.rect(x, v, w, 8, if self.snow {0x7e929a} else {OAK});
            self.rect(x,v+1,w,1,if self.snow {0xf5fbff}else {0xffd48d});
            self.rect(x, v + 2, w, 6, color);
            for u in ((row * 7 + 5) % 31..w).step_by(32) {
                self.rect(x+u,v,1,8,if self.snow {0x93a5ac}else {0xaa643f});
                if u + 8 < w {
                    self.rect(x+u+2,v+3,1,1,if self.snow {0x92a4ad}else{OAK});
                    self.rect(x+u+4,v+5,4,1,if self.snow {0xf6fbfe}else{0xeeb676});
                }
            }
        }
    }

    fn post(&mut self, x: i32, y: i32) {
        self.rect(x - 4, y - 6, 9, 14, LINE);
        self.rect(x - 3, y - 4, 7, 11, OAK);
        self.rect(x - 2, y - 4, 2, 11, 0xcd8648);
        self.rect(x - 5, y - 7, 11, 5, LINE);
        self.rect(x - 4, y - 6, 9, 3, IRON);
        self.rect(x - 4, y - 6, 6, 1, if self.snow {0xf2fbff}else {CREAM});
        if self.snow {self.rect(x-4,y-5,8,1,0xc7dce9);}
        self.rect(x - 3, y + 1, 7, 2, LINE);
    }

    fn rail(&mut self, y: i32) {
        self.rect(0, y - 8, 96, 16, LINE);
        self.rect(0, y - 7, 96, 9, IRON);
        for x in (0..96).step_by(8) {
            self.rect(x, y - 5, 5, 6, LINE);
        }
        self.rect(0, y - 7, 96, 1, CREAM);
        self.rect(0, y + 2, 96, 4, 0xb8724b);
        self.rect(0, y + 2, 96, 1, 0xffcf7a);
        for x in [7, 33, 62, 88] {
            self.post(x, y);
        }
    }

    fn ring(&mut self, x: i32, y: i32) {
        for v in -7_i32..=7 {
            for u in -7_i32..=7 {
                let color = match u * u + v * v {
                    9..=12 | 42..=52 => LINE,
                    13..=41 if (u.abs() - v.abs()).abs() < 3 => CREAM,
                    13..=41 => RED,
                    _ => continue,
                };
                self.rect(x + u, y + v, 1, 1, color);
            }
        }
    }

    fn deck(&mut self, east: bool) {
        self.boards(0, 16, 80, 64);
        for x in [0, 80] {
            self.rect(x, 16, 16, 64, LINE);
            self.rect(x + 3, 16, 10, 64, IRON);
            self.rect(x + 4, 16, 2, 64, CREAM);
            if x == 0 {
                self.boards(0, 32, 16, 32);
            }
        }
        self.rail(8);
        self.rail(88);
        self.ring(if east { 20 } else { 74 }, 8);
        self.ring(88, 52);
        self.post(88, 29);
        self.post(88, 73);
    }

    fn head(&mut self) {
        self.boards(16, 0, 32, 64);
        for x in [0, 48] {
            self.rect(x, 0, 16, 64, LINE);
            self.rect(x + 3, 0, 10, 64, IRON);
            self.rect(x + 4, 0, 2, 64, CREAM);
            for y in [8, 30, 54] {
                self.post(x + 8, y);
            }
        }
        self.ring(56, 19);
        // A curb at the edge of the walkable planks. Keep the rock bases
        // exposed below the two bollards, as the entire tip is impassable.
        self.rect(0, 64, 64, 6, LINE);
        self.rect(1, 65, 62, 3, 0xffb347);
        for x in (3..60).step_by(8) {
            for v in 0..3 {
                self.rect(x + v, 65 + v, 4, 1, LINE);
            }
        }
        for (x, color) in [(8, RED), (56, 0x40dbab)] {
            self.post(x, 77);
            self.rect(x - 4, 62, 9, 11, LINE);
            self.rect(x - 3, 63, 7, 8, color);
            self.rect(x - 2, 64, 5, 4, LIGHT);
            self.rect(x - 5, 61, 11, 2, LINE);
        }
    }
}

/// The western slip has two open lanes, with the last northern panel
/// lifted against the hull. The east lamp marks the end of the planks.
pub(super) fn gangway(left: i32, top: i32, night: bool, snow: bool, data: &mut [u8]) {
    let mut p = Pier {
        left: 22 * 16 - left,
        top: 86 * 16 - top,
        night,
        snow,
        data,
    };
    if p.left + 192 <= 0
        || p.left >= CLASSIC_SCROLL_TILES_X as i32 * 8
        || p.top + 40 <= 0
        || p.top >= CLASSIC_SCROLL_TILES_Y as i32 * 8
    {
        return;
    }
    p.boards(0, 0, 192, 32);
    for (y, len) in [(0, 175), (29, 192)] {
        p.rect(0, y, len, 3, LINE);
        p.rect(0, y + 1, len, 1, CREAM);
    }
    for x in [6, 47, 89, 131, 172] {
        for y in [0, 29] {
            p.rect(x - 2, y - 1, 5, 5, LINE);
            p.rect(x - 1, y, 3, 2, IRON);
            p.rect(x - 1, y, 2, 1, CREAM);
        }
    }
    p.ring(74, 2);
    p.post(185, 31);
    p.rect(182, 22, 7, 5, LINE);
    p.rect(183, 23, 5, 3, LIGHT);
    for y in (1..15).step_by(4) {
        p.rect(177, y, 14, 3, IRON);
        p.rect(177, y, 14, 1, CREAM);
    }
}

pub(super) fn draw(left: i32, top: i32, night: bool, snow:bool, floating: bool, data: &mut [u8]) {
    for (x, y) in [(46, 60), (52, 72), (68, 78)] {
        let u = x * 16 - left;
        let v = y * 16 - top;
        if u + 96 <= 0
            || v + 96 <= 0
            || u >= CLASSIC_SCROLL_TILES_X as i32 * 8
            || v >= CLASSIC_SCROLL_TILES_Y as i32 * 8
        {
            continue;
        }
        let mut pier = Pier {
            left: u,
            top: v,
            night,
            snow,
            data,
        };
        if floating {
            // On the water-backed pontoons the outer ring is Surf water.
            // Preserve those native banks and keep all boarding faces clear.
            if y == 60 {
                pier.boards(16, 16, 32, 64);
                for x in [20, 44] {
                    pier.post(x, 73);
                }
            } else {
                pier.boards(16, 16, 64, 64);
                for x in [21, 74] {
                    pier.post(x, 22);
                    pier.post(x, 73);
                }
                pier.ring(31, 22);
            }
        } else if y == 60 {
            pier.head();
        } else {
            pier.deck(x == 68);
        }
    }
}
