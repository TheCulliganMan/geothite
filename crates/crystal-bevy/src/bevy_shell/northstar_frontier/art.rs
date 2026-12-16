//! Miniature Ely waterfront at blue hour. The same six landmarks appear on
//! the admission cards. All coordinates are native 160 × 144 LCD pixels.
use crystal_core::northstar::frontier::Venue;

use super::super::northstar_lcd::{CREAM, GOLD, Ink, MINT, Screen};

pub(super) const INK: Ink = [13, 16, 42];
pub(super) const DEEP: Ink = [28, 28, 64];
pub(super) const DENIM: Ink = [45, 55, 98];
pub(super) const ICE: Ink = [159, 211, 242];
pub(super) const CORAL: Ink = [255, 114, 113];
const PINE: Ink = [23, 46, 69];
const SPRUCE: Ink = [39, 105, 112];
const STEEL: Ink = [89, 116, 162];
const WOOD: Ink = [129, 61, 61];
const TILE: Ink = [194, 74, 76];
const BRASS: Ink = [213, 122, 63];
const LAMP: Ink = [255, 229, 146];

pub(super) fn accent(venue: Venue) -> Ink {
    match venue {
        Venue::Lodge => MINT,
        Venue::Mine => [255, 167, 103],
        Venue::Lab => [192, 151, 255],
        Venue::Arena => CORAL,
        Venue::Lighthouse => [115, 218, 255],
        Venue::Grandstand => GOLD,
    }
}

struct Canvas<'a> {
    lcd: &'a mut Screen,
    x: i32,
    y: i32,
    phase: i32,
}

impl Canvas<'_> {
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let left = (self.x + x).max(0);
        let top = (self.y + y).max(0);
        let right = (self.x + x + w).min(160);
        let bottom = (self.y + y + h).min(144);
        if right > left && bottom > top {
            self.lcd.rect(
                left as usize,
                top as usize,
                (right - left) as usize,
                (bottom - top) as usize,
                ink,
            );
        }
    }

    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        self.bar(x, y, 1, 1, ink);
    }

    fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, ink: Ink) {
        for dy in -ry..=ry {
            let mut dx = rx;
            while dx > 0 && dx * dx * ry * ry + dy * dy * rx * rx > rx * rx * ry * ry {
                dx -= 1;
            }
            self.bar(cx - dx, cy + dy, dx * 2 + 1, 1, ink);
        }
    }

    fn star(&mut self, x: i32, y: i32, color: Ink) {
        self.bar(x - 2, y, 5, 1, color);
        self.bar(x, y - 2, 1, 5, color);
        self.dot(x, y, CREAM);
    }

    fn tree(&mut self, x: i32, base: i32, height: i32) {
        self.bar(x, base - 3, 1, 4, INK);
        for y in 0..height {
            let w = y / 5 + (y % 5) / 2;
            self.bar(x - w, base - height + y, 2 * w + 1, 1, PINE);
            self.bar(x - w, base - height + y, w, 1, SPRUCE);
            if y % 5 == 2 {
                self.dot(x - w, base - height + y, MINT);
            }
        }
    }

    fn flag(&mut self, x: i32, y: i32, ink: Ink) {
        let rise = (self.phase / 2 + x).rem_euclid(2);
        self.bar(x, y, 1, 10, ICE);
        self.bar(x + 1, y, 4, 4, ink);
        self.bar(x + 4, y + rise, 3, 3, ink);
        self.bar(x + 7, y + rise + 1, 1, 1, ink);
        self.bar(x + 1, y, 3, 1, CREAM);
    }

    fn window(&mut self, x: i32, y: i32) {
        self.bar(x, y, 5, 6, INK);
        self.bar(x + 1, y + 1, 3, 4, BRASS);
        self.bar(x + 1, y + 1, 3, 2, LAMP);
        self.bar(x + 2, y + 1, 1, 4, WOOD);
        self.bar(x, y + 6, 5, 1, STEEL);
    }

    fn lodge(&mut self) {
        self.bar(28, 4, 5, 10, WOOD);
        self.bar(27, 4, 7, 2, ICE);
        for i in 0..4 {
            let t = (self.phase + i * 3) % 12;
            self.bar(29 + t / 3, 3 - t / 2, 3 - t / 5, 1, ICE);
        }
        self.bar(6, 14, 32, 15, INK);
        for y in (15..28).step_by(3) {
            self.bar(7, y, 30, 2, WOOD);
            self.bar(7, y, 23, 1, BRASS);
        }
        for i in 0..14 {
            let w = i * 3 / 2;
            self.bar(22 - w, 2 + i, w * 2 + 1, 4, INK);
            self.bar(22 - w, 2 + i, w * 2 + 1, 2, MINT);
            self.bar(22 - w / 2, 4 + i, w + 1, 2, SPRUCE);
        }
        self.oval(22, 12, 4, 4, INK);
        self.oval(22, 12, 3, 3, GOLD);
        self.bar(22, 9, 1, 7, WOOD);
        self.bar(19, 12, 7, 1, WOOD);
        self.window(10, 19);
        self.window(30, 19);
        self.bar(18, 18, 9, 11, INK);
        self.bar(19, 19, 7, 9, BRASS);
        self.bar(20, 20, 5, 4, LAMP);
        self.bar(22, 19, 1, 9, WOOD);
        self.bar(17, 28, 11, 1, ICE);
    }

    fn mine(&mut self) {
        for (x, y, w) in [(10, 19, 8), (21, 15, 12), (33, 20, 8)] {
            for i in 0..w {
                self.bar(x - i, y - w + i * 2, 2 * i + 1, 3, DENIM);
                self.bar(x - i, y - w + i * 2, i + 1, 2, STEEL);
                if i < 3 {
                    self.bar(x - i, y - w + i * 2, i + 1, 2, ICE);
                }
            }
        }
        self.bar(2, 23, 40, 6, DENIM);
        self.oval(22, 21, 10, 9, INK);
        self.bar(12, 19, 21, 10, INK);
        for x in [11, 30] {
            self.bar(x, 12, 4, 17, WOOD);
            self.bar(x, 12, 2, 17, BRASS);
            self.bar(x, 22, 4, 2, STEEL);
        }
        self.bar(9, 11, 27, 4, WOOD);
        self.bar(9, 11, 27, 2, BRASS);
        self.bar(21, 14, 2, 2, STEEL);
        self.oval(22, 18, 3, 3, BRASS);
        self.oval(22, 18, 2, 2, GOLD);
        self.dot(22, 17, CREAM);
        for i in 0..6 {
            self.bar(19 - i, 23 + i, 2, 1, ICE);
            self.bar(24 + i, 23 + i, 2, 1, STEEL);
        }
        self.bar(4, 22, 8, 4, PINE);
        self.bar(3, 21, 10, 1, ICE);
        self.bar(5, 25, 2, 2, INK);
        self.bar(9, 25, 2, 2, INK);
        self.dot(8, 20, GOLD);
        self.bar(35, 22, 3, 6, CORAL);
        self.bar(35, 22, 3, 2, LAMP);
    }

    fn lab(&mut self) {
        let lilac = accent(Venue::Lab);
        self.bar(21, 0, 2, 9, ICE);
        self.star(22, 2, lilac);
        self.oval(22, 19, 15, 14, INK);
        self.oval(22, 18, 14, 12, DENIM);
        self.oval(21, 17, 12, 10, STEEL);
        self.oval(21, 17, 8, 10, lilac);
        self.oval(22, 17, 6, 11, DENIM);
        self.bar(9, 12, 26, 1, ICE);
        self.bar(7, 17, 30, 3, INK);
        self.bar(6, 17, 32, 1, MINT);
        self.bar(3, 21, 38, 8, INK);
        self.bar(4, 22, 36, 6, ICE);
        self.bar(4, 24, 36, 3, STEEL);
        self.bar(18, 19, 9, 10, INK);
        self.bar(19, 21, 7, 7, lilac);
        self.bar(22, 21, 1, 7, DEEP);
        for x in [5, 10, 29, 34] {
            self.bar(x, 23, 4, 3, DEEP);
            self.bar(x, 23, 3, 1, MINT);
        }
        self.star(10 + (self.phase % 6), 9, CREAM);
    }

    fn arena(&mut self) {
        for x in [5, 32] {
            self.flag(x, 2, CORAL);
        }
        self.oval(22, 20, 20, 10, INK);
        self.bar(2, 14, 41, 7, INK);
        self.oval(22, 15, 20, 9, TILE);
        self.oval(22, 14, 18, 7, LAMP);
        self.oval(22, 14, 16, 6, WOOD);
        self.oval(22, 15, 13, 4, DEEP);
        self.oval(22, 16, 10, 3, SPRUCE);
        self.bar(22, 13, 1, 6, CREAM);
        self.bar(18, 15, 9, 2, ICE);
        for i in 0..8 {
            let x = 4 + 5 * i;
            let y = 20 + i.min(7 - i);
            self.bar(x, y, 2, 5, BRASS);
            self.bar(x, y, 2, 2, LAMP);
        }
        self.bar(18, 22, 9, 7, INK);
        self.bar(19, 23, 7, 6, TILE);
        self.bar(21, 24, 3, 5, GOLD);
        for i in 0..9 {
            self.dot(
                7 + i * 4,
                12 - i.min(8 - i),
                [CORAL, CREAM, GOLD][((i + self.phase / 2) % 3) as usize],
            );
        }
    }

    fn lighthouse(&mut self) {
        for i in 1..=21 {
            let x = if (self.phase / 4) % 2 == 0 {
                22 - i
            } else {
                22 + i
            };
            self.bar(
                x,
                8 - i / 6,
                1,
                1 + i / 3,
                if i < 12 { LAMP } else { BRASS },
            );
        }
        self.oval(21, 28, 18, 4, PINE);
        for y in 0..18 {
            let w = 4 + y / 5;
            let (lit, shade) = if (y / 4) % 2 == 0 {
                (CREAM, ICE)
            } else {
                (CORAL, TILE)
            };
            self.bar(21 - w, 11 + y, 2 * w + 1, 1, INK);
            self.bar(22 - w, 11 + y, w, 1, lit);
            self.bar(22, 11 + y, w - 1, 1, shade);
        }
        self.bar(19, 24, 5, 5, INK);
        self.bar(20, 25, 3, 4, BRASS);
        self.bar(16, 5, 11, 7, INK);
        self.bar(17, 6, 9, 4, GOLD);
        self.bar(19, 6, 4, 4, CREAM);
        self.bar(14, 11, 15, 2, DENIM);
        for y in 0..5 {
            self.bar(21 - y, 1 + y, 2 * y + 1, 1, TILE);
        }
        self.dot(21, 0, CREAM);
        self.window(30, 22);
    }

    fn grandstand(&mut self) {
        self.flag(21, 0, GOLD);
        self.bar(3, 13, 39, 16, INK);
        self.bar(4, 14, 37, 14, TILE);
        for x in (5..41).step_by(5) {
            self.bar(x, 15, 4, 13, WOOD);
            self.bar(x, 15, 1, 13, LAMP);
        }
        for y in 0..7 {
            self.bar(
                22 - y * 3,
                7 + y,
                1 + 6 * y,
                2,
                if y % 2 == 0 { GOLD } else { BRASS },
            );
        }
        self.bar(2, 14, 41, 3, WOOD);
        for i in 0..19 {
            self.dot(
                4 + 2 * i,
                15,
                [GOLD, CREAM][((i + self.phase) % 2) as usize],
            );
        }
        self.oval(22, 19, 6, 5, INK);
        self.bar(16, 19, 13, 10, INK);
        self.star(22, 19, GOLD);
        for i in 0..5 {
            self.bar(
                20 - i,
                24 + i,
                5 + 2 * i,
                1,
                if i % 2 == 0 { ICE } else { STEEL },
            );
        }
        for x in [6, 34] {
            self.bar(x, 18, 3, 8, CORAL);
        }
    }
}

pub(super) fn coast(lcd: &mut Screen, frame: u64) {
    if lcd.pixels.is_empty() {
        return;
    }
    let t = (frame / 8 % 120) as i32;
    let mut a = Canvas {
        lcd,
        x: 0,
        y: 0,
        phase: t,
    };
    a.bar(0, 12, 160, 88, [34, 72, 118]);
    for y in 13..43 {
        let n = (y - 13) as u8;
        a.bar(0, y, 160, 1, [66 + n * 5, 71 + n * 2, 134 + n]);
    }
    a.oval(99, 21, 7, 7, LAMP);
    a.oval(97, 19, 6, 6, [96, 83, 140]);
    for i in 0..23 {
        let x = (37 * i + 11) % 160;
        let y = 14 + (i * 7) % 16;
        if (i + t) % 23 == 0 {
            a.star(x, y, LAMP);
        } else {
            a.dot(x, y, ICE);
        }
    }
    for x in 0..160 {
        let ridge = (x % 24 - 12_i32).abs() / 2 + (x % 43 - 21_i32).abs() / 3;
        a.bar(x, 30 + ridge, 1, 14 - ridge, DENIM);
        let base = 37 + (x % 13 - 6_i32).abs();
        a.bar(x, base, 1, 7, PINE);
    }
    for i in 0..88 {
        let x = (43 * i + t / 2) % 160;
        let y = 49 + (37 * i) % 49;
        a.bar(
            x,
            y,
            1 + i % 8,
            1,
            if (i + t) % 9 == 0 { MINT } else { STEEL },
        );
    }
    for y in [46, 88] {
        a.bar(0, y, 160, 4, WOOD);
        a.bar(0, y, 160, 1, BRASS);
        for x in (0..160).step_by(4) {
            a.dot(x, y + 2, INK);
        }
    }
    for x in [27, 80, 133] {
        a.bar(x - 3, 50, 6, 34, INK);
        for y in (50..84).step_by(3) {
            a.bar(x - 2, y, 4, 2, BRASS);
        }
    }
}

pub(super) fn building(lcd: &mut Screen, venue: Venue, x: i32, y: i32, frame: u64) {
    if lcd.pixels.is_empty() {
        return;
    }
    let mut a = Canvas {
        lcd,
        x,
        y,
        phase: (frame / 8 % 120) as i32,
    };
    a.oval(22, 29, 24, 6, INK);
    a.oval(22, 28, 23, 5, SPRUCE);
    a.oval(22, 27, 22, 4, MINT);
    a.tree(3, 27, 12);
    a.tree(40, 27, 16);
    match venue {
        Venue::Lodge => a.lodge(),
        Venue::Mine => a.mine(),
        Venue::Lab => a.lab(),
        Venue::Arena => a.arena(),
        Venue::Lighthouse => a.lighthouse(),
        Venue::Grandstand => a.grandstand(),
    }
}

pub(super) fn marker(lcd: &mut Screen, x: i32, y: i32, color: Ink, frame: u64) {
    if lcd.pixels.is_empty() {
        return;
    }
    let mut a = Canvas {
        lcd,
        x,
        y,
        phase: 0,
    };
    for i in 0..4 {
        let dx = if i % 2 == 0 { -2 } else { 46 };
        let dy = if i < 2 { 0 } else { 34 };
        a.bar(dx, dy, 2, 6, color);
        a.bar(dx, dy + if i < 2 { 0 } else { 4 }, 2, 2, CREAM);
        a.bar(
            dx + if i % 2 == 0 { 0 } else { -5 },
            dy + if i < 2 { 0 } else { 5 },
            7,
            1,
            color,
        );
    }
    let bounce = [0, 1, 2, 1][(frame / 9 % 4) as usize];
    for s in 0..5 {
        a.bar(17 + s, -2 + bounce + s, 11 - s * 2, 1, INK);
        a.bar(18 + s, -2 + bounce + s, 9 - s * 2, 1, color);
    }
}
