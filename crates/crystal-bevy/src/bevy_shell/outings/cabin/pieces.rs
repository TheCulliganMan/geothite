//! Furniture at one native square. Turning changes the visible side,
//! handles and front panels. The catalog uses this same live artwork.
use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};

type Ink = [u8; 3];
const TEAL: Ink = [22, 132, 128];
const WOOD: Ink = [120, 53, 42];
const OAK: Ink = [177, 84, 47];
const LIGHT: Ink = [241, 162, 74];
const WINE: Ink = [121, 30, 62];
const CHERRY: Ink = [203, 53, 73];
const PURPLE: Ink = [131, 87, 185];

struct Brush<'a> {
    c: &'a mut Canvas,
    x: i32,
    y: i32,
    flip: bool,
    scale: i32,
}

impl Brush<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let left = if self.flip { 16 - x - w } else { x };
        self.c.rect(
            self.x + left * self.scale,
            self.y + y * self.scale,
            w * self.scale,
            h * self.scale,
            ink,
        );
    }

    fn d(&mut self, x: i32, y: i32, ink: Ink) {
        self.r(x, y, 1, 1, ink);
    }

    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, edge: Ink, ink: Ink) {
        self.r(x, y, w, h, edge);
        self.r(x + 1, y + 1, w - 2, h - 2, ink);
    }

    fn sparkle(&mut self, x: i32, y: i32, ink: Ink) {
        self.r(x - 2, y, 5, 1, ink);
        self.r(x, y - 2, 1, 5, ink);
        self.d(x, y, WHITE);
    }

    fn trophy(&mut self, kind: u8, t: i32, back: bool, side: bool) {
        let color = [GOLD, MINT, SKY, RED, PURPLE, GOLD, RED, MINT][(kind - 16) as usize];
        self.frame(2, 11, 12, 5, NIGHT, WOOD);
        self.r(3, 12, 10, 1, LIGHT);
        self.r(5, 13, 6, 2, if back { OAK } else { GOLD });
        if !back {
            self.r(6, 13, 3, 1, PAPER);
        }
        self.r(6, 8, 4, 4, OAK);
        self.r(7, 8, 1, 4, color);
        match kind {
            16 | 19 => {
                self.frame(1, 3, 14, 5, NIGHT, GOLD);
                self.r(2, 4, 12, 2, WOOD);
                self.frame(3, 1, 10, 8, WOOD, LIGHT);
                self.r(4, 2, 6, 6, GOLD);
                self.r(3, 2, 10, 1, PAPER);
                self.r(5, 3, 1, 4, WHITE);
                if kind == 19 {
                    self.frame(6, 4, 6, 4, NIGHT, RED);
                    self.d(9, 6, WHITE);
                }
            }
            17 => {
                self.r(7, 0, 2, 11, TEAL);
                self.r(1, 4, 14, 2, TEAL);
                for j in 0..4 {
                    self.r(6 - j, 2 + j, 4 + 2 * j, 7 - 2 * j, MINT);
                }
                self.sparkle(7, 5, WHITE);
            }
            18 => {
                self.frame(3, 3, 11, 7, NAVY, SKY);
                self.r(2, 4, 12, 3, MINT);
                self.r(1, 3, 2, 6, SEA);
                self.r(3, 6, 10, 2, GOLD);
                self.d(11, 5, NIGHT);
                self.r(5, 2, 3, 2, TEAL);
                self.d(12, 6, PAPER);
            }
            20 => {
                self.r(4, 4, 3, 7, CHERRY);
                self.r(9, 4, 3, 7, PURPLE);
                self.frame(3, 2, 10, 7, NIGHT, PURPLE);
                self.r(4, 1, 8, 9, PURPLE);
                self.frame(5, 3, 6, 5, WOOD, GOLD);
                self.d(7, 4, WHITE);
            }
            21 => {
                self.frame(5, 0, 6, 7, WOOD, LIGHT);
                self.r(6, 1, 3, 5, GOLD);
                self.r(7, 2, 2, 2, PAPER);
                self.r(7, 6, 2, 6, GOLD);
            }
            22 => {
                self.r(3, 0, 2, 12, GOLD);
                for j in 0..10 {
                    self.r(
                        5 + j,
                        1 + j / 3,
                        1,
                        7 - 2 * (j / 3),
                        if j % 2 == 0 { CHERRY } else { RED },
                    );
                }
                self.sparkle(8, 4, GOLD);
            }
            _ => {
                self.r(7, 0, 2, 3, GOLD);
                self.frame(4, 2, 8, 7, WOOD, GOLD);
                self.r(3, 7, 10, 2, LIGHT);
                self.r(2, 8, 12, 1, PAPER);
                self.r(5, 3, 1, 4, WHITE);
                self.r(7, 9, 2, 2, color);
            }
        }
        if side {
            self.r(11, 4, 1, 4, OAK);
        }
        if t / 14 % 3 == 0 {
            self.sparkle(if side { 12 } else { 4 }, 2, WHITE);
        }
    }
}

pub(super) fn paint(
    c: &mut Canvas,
    center: i32,
    bottom: i32,
    kind: u8,
    rotation: u8,
    scale: i32,
    t: i32,
) {
    let back = rotation >= 2;
    let side = rotation % 2 == 1;
    let mut p = Brush {
        c,
        x: center - 8 * scale,
        y: bottom - 16 * scale,
        flip: matches!(rotation, 1 | 2),
        scale,
    };
    p.r(2, 14, 13, 2, [75, 42, 52]);
    let (x, w) = if side { (3, 10) } else { (1, 14) };
    match kind {
        0 => {
            p.frame(x, 0, w, 16, NIGHT, WOOD);
            p.r(x + 1, 1, w - 2, 1, LIGHT);
            p.r(x + 1, 3, w - 2, 11, if back { CHERRY } else { WINE });
            p.r(x + 2, if back { 11 } else { 3 }, w - 4, 3, PAPER);
            for j in 0..3 {
                for i in 0..(w - 2) / 2 {
                    let ink = [RED, CHERRY, GOLD][((i + j) % 3) as usize];
                    p.r(x + 1 + 2 * i, if back { 4 } else { 7 } + j * 2, 2, 2, ink);
                }
            }
            p.r(x + 1, 14, w - 2, 1, OAK);
        }
        1 => {
            let top = if side { 2 } else { 4 };
            let left = if side { 2 } else { 3 };
            p.frame(left, top, if side { 5 } else { 10 }, 9, NIGHT, WOOD);
            p.r(
                left + 1,
                top + 1,
                if side { 3 } else { 8 },
                4,
                if back { OAK } else { TEAL },
            );
            p.r(left + 1, top + 1, if side { 3 } else { 8 }, 1, LIGHT);
            p.frame(2, 8, 12, 5, NIGHT, if back { OAK } else { MINT });
            p.r(3, 10, 10, 2, if back { WOOD } else { TEAL });
            for x in [3, 11] {
                p.r(x, 12, 2, 3, WOOD);
            }
        }
        2 => {
            for dx in [1, w - 3] {
                p.r(x + dx, 9, 2, 6, WOOD);
                p.d(x + dx, 12, LIGHT);
            }
            p.frame(x, 4, w, 8, NIGHT, OAK);
            p.r(x + 1, 5, w - 2, 4, LIGHT);
            p.r(x + 1, 8, w - 2, 1, GOLD);
            p.r(7, 3, 4, 3, PAPER);
            p.r(8, 3, 2, 1, WOOD);
            p.d(11, 4, WHITE);
            p.d(8, 1 + wave(t, 20, 1), WHITE);
        }
        3 => {
            p.frame(4, 12, 8, 3, NIGHT, LIGHT);
            p.r(7, 7, 2, 6, WOOD);
            p.r(7, 7, 1, 6, GOLD);
            for i in 0..6 {
                p.r(
                    5 - i / 2,
                    2 + i,
                    6 + 2 * (i / 2),
                    1,
                    if back { TEAL } else { LIGHT },
                );
                p.r(
                    6 - i / 2,
                    2 + i,
                    3 + i / 2,
                    1,
                    if back { MINT } else { PAPER },
                );
            }
            p.r(2, 8, 12, 1, WOOD);
            p.r(11, 9, 1, 3, GOLD);
            p.d(11, 11, PAPER);
            if t / 30 % 2 == 0 {
                p.d(3, 1, WHITE);
            }
        }
        4 => {
            p.frame(x, 0, w, 15, NIGHT, WOOD);
            for j in 0..3 {
                let y = 1 + j * 4;
                for i in 0..(w - 2) / 2 {
                    let ink = if back {
                        OAK
                    } else {
                        [MINT, RED, GOLD, SKY, PURPLE][((i + 2 * j) % 5) as usize]
                    };
                    p.r(x + 1 + i * 2, y, 1, 3, ink);
                    if !back {
                        p.d(x + 1 + i * 2, y + 1, PAPER);
                    }
                }
                p.r(x + 1, y + 3, w - 2, 1, LIGHT);
            }
        }
        5 => {
            p.frame(x, 1, w, 14, NIGHT, SEA);
            for j in 0..5 {
                for i in 0..3 {
                    p.r(
                        x + 1 + i * (w - 2) / 3,
                        2 + j * 2,
                        (w - 2) / 3 - 1,
                        1,
                        if j % 2 == 0 { SKY } else { [111, 142, 165] },
                    );
                }
            }
            p.r(x - 1, 3, w + 2, 2, WOOD);
            p.r(x - 1, 3, w + 2, 1, LIGHT);
            if !back {
                p.frame(4, 6, 8, 8, WOOD, NIGHT);
                for i in 0..6 {
                    let h = 2 + wave(t + 11 * i, 10, 3);
                    p.r(5 + i, 13 - h, 1, h, RED);
                    p.r(5 + i, 14 - h, 1, h - 1, GOLD);
                }
                p.r(5, 13, 6, 1, OAK);
            }
        }
        6 | 8 => {
            let y = if kind == 6 { 6 } else { 0 };
            p.frame(x, y, w, 15 - y, NIGHT, if kind == 6 { OAK } else { PURPLE });
            if !back {
                p.frame(
                    x + 1,
                    y + 1,
                    w - 2,
                    if y == 0 { 8 } else { 5 },
                    DEEP_BLUE,
                    SEA,
                );
                if kind == 6 {
                    for i in 0..4 {
                        p.r(5 + i * 2, 8, 1, 3, GOLD);
                    }
                    p.r(10, 2, 1, 5, SKY);
                } else {
                    p.r(x + 1, 1, w - 2, 1, RED);
                    p.sparkle(6 + wave(t, 18, 3), 5, MINT);
                }
                p.r(x + 1, 11, w - 2, 1, PAPER);
                p.r(x + 2, 10, 2, 1, RED);
                p.d(x + w - 3, 10, GOLD);
            }
        }
        7 => {
            p.frame(x + 1, 2, w - 2, 12, WOOD, LIGHT);
            if !back {
                p.frame(5, 4, 6, 7, NIGHT, PAPER);
                p.r(7, 5, 1, 3, WOOD);
                p.r(7, 7, 3, 1, CHERRY);
                p.d(6 + wave(t, 25, 2), 12, GOLD);
            }
        }
        9 => {
            p.r(7, 6, 2, 8, WOOD);
            for i in 0..5 {
                p.r(7 - i, 10 + i, 2, 1, LIGHT);
                p.r(7 + i, 10 + i, 2, 1, OAK);
            }
            for i in 0..10 {
                let y = if back { 1 + i / 2 } else { 6 - i / 2 };
                p.r(3 + i, y, 1, 4, NIGHT);
                p.r(3 + i, y + 1, 1, 2, GOLD);
            }
            p.r(12, if back { 5 } else { 1 }, 2, 5, TEAL);
        }
        10 => {
            p.r(6, 9, 4, 6, WOOD);
            p.r(3, 14, 10, 1, LIGHT);
            p.frame(x, 0, w, 12, WOOD, GOLD);
            if !back {
                p.frame(x + 1, 1, w - 2, 10, PAPER, SKY);
                p.r(x + 2, 7, w - 4, 3, TEAL);
                p.r(6, 4, 3, 5, SPRUCE);
                p.r(5, 6, 5, 2, SPRUCE);
                p.d(10, 3, GOLD);
            }
        }
        11 => {
            p.frame(x, 3, w, 12, NIGHT, SKY);
            p.r(x, 4, w, 1, PAPER);
            p.r(4, 1, 7, 3, WOOD);
            p.r(3, 1, 9, 1, RED);
            p.r(6, 0, 3, 1, WOOD);
            if !back {
                p.frame(x + 2, 8, w - 4, 6, SEA, NAVY);
                p.r(x + 3, 10, w - 6, 2, LIGHT);
                for i in 0..3 {
                    p.d(x + 2 + 2 * i, 6, CHERRY);
                }
            }
        }
        12 => {
            p.frame(4, 9, 8, 6, WOOD, OAK);
            p.r(3, 9, 10, 2, LIGHT);
            for i in 0..8 {
                let left = 2 + (i * 7) % 12;
                let h = 2 + (i * 3) % 6;
                let shade = if i % 2 == 0 { SPRUCE } else { TEAL };
                p.r(left, 9 - h, 2, h, shade);
                p.d(left, 8 - h, MINT);
            }
            p.r(6, 2, 3, 7, TEAL);
            p.d(7, 1, MINT);
        }
        13 | 15 => {
            if kind == 15 {
                p.r(7, 1, 1, 10, WOOD);
                for i in 0..7 {
                    p.r(6 - i / 2, 2 + i, 1 + i / 2, 1, PAPER);
                    p.r(9, 2 + i, 1 + i / 2, 1, if back { SKY } else { RED });
                }
            } else {
                for i in 0..10 {
                    p.r(3 + i, 4 + i / 2, 2, 1, LIGHT);
                }
                p.r(3, 3, 3, 2, WOOD);
            }
            for j in 0..4 {
                p.r(
                    1 + j,
                    10 + j,
                    14 - j * 2,
                    1,
                    [GOLD, RED, CHERRY, WOOD][j as usize],
                );
            }
            p.r(4, 14, 8, 1, NAVY);
        }
        14 => {
            for i in 0..11 {
                let w = 6 - ((i - 5_i32).abs().saturating_sub(2)).max(0);
                p.r(
                    8 - w,
                    4 + i,
                    2 * w,
                    1,
                    if i == 5 {
                        NIGHT
                    } else if i < 5 {
                        CHERRY
                    } else {
                        PAPER
                    },
                );
            }
            p.r(5, 5, 3, 2, RED);
            p.d(6, 5, WHITE);
            if !back {
                p.frame(6, 7, 4, 4, NIGHT, WHITE);
            }
        }
        _ => p.trophy(kind, t, back, side),
    }
}

const DEEP_BLUE: Ink = [23, 19, 58];
const SPRUCE: Ink = [14, 80, 82];
