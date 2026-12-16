//! Cedar porch with gas lamps and brass-and-shell compass inlays.
use super::{GOLD, ICE, Ink, Scene};
use crate::bevy_shell::minnesota_battle_backdrop::HEIGHT;

const EDGE: Ink = 0x1a1831;
const BARK: Ink = 0x452335;
const WOOD: Ink = 0x743b3f;
const GRAIN: Ink = 0xc06d4d;
const BRASS: Ink = 0xeb9353;
const PEARL: Ink = 0xffecb1;

pub(super) fn draw(s: &mut Scene, doubles: bool) {
    for d in [-1, 1] {
        let e = if d > 0 { 0 } else { 159 };
        for x in 0..30 {
            let len = (30 - x) / 3;
            s.post(e + d * x, 0, 1, len, EDGE);
            s.span(e + d * x, len, 1, WOOD);
        }
        for i in 0..4 {
            let x = e + d * (3 + i * 10);
            s.post(x, 40, 4, 20, BARK);
            s.post(x + 1, 41, 1, 16, GRAIN);
        }
        let left = if d > 0 { 0 } else { 121 };
        s.post(left, 39, 39, 4, BARK);
        s.span(left, 39, 39, BRASS);
        s.span(left, 40, 39, WOOD);
        s.post(left, 50, 39, 2, BARK);
        s.span(left, 50, 39, WOOD);
        for x in [3, 4, 5, 6, 7] {
            s.post(e + d * x, 0, 1, 59, if x == 5 { WOOD } else { BARK });
        }
        for y in [8, 11, 29, 33] {
            s.span(e + d * 5 - 3, y, 7, GRAIN);
        }
        lamp(s, e + d * 36);
    }
    deck(s);
    if doubles {
        plinth(s, 119, 48, 44);
    } else {
        plinth(s, 124, 54, 36);
    }
    plinth(s, 40, 94, 54);
}

fn lamp(s: &mut Scene, x: i32) {
    s.post(x - 3, 38, 7, 21, EDGE);
    s.post(x - 2, 38, 5, 20, WOOD);
    s.post(x - 2, 38, 1, 20, GRAIN);
    for y in [39, 41, 53] {
        s.span(x - 4, y, 9, BARK);
        s.span(x - 3, y, 7, BRASS);
    }
    s.post(x - 4, 29, 9, 10, EDGE);
    s.post(x - 3, 30, 7, 7, 0xe96c36);
    s.post(x - 2, 31, 5, 5, GOLD);
    s.post(x - 1, 31, 3, 4, PEARL);
    s.span(x - 5, 29, 11, GRAIN);
    s.span(x - 3, 28, 7, WOOD);
    s.span(x - 1, 27, 3, GOLD);
    let pulse = Scene::orbit(s.1 * 2 + x, 3).0;
    for j in -10_i32..=10 {
        let r = (100 - j * j).isqrt();
        for i in -r..=r {
            s.wash(
                33 + j,
                x + i,
                1,
                0xff9636,
                (100 - i * i - j * j) * (11 + pulse) / 100,
            );
        }
    }
    s.glint(x, 33, 1, PEARL);
    for y in 45..57 {
        s.wash(
            y,
            x - 2 + s.drift(y),
            4 + (y - 45) / 3,
            GOLD,
            14 + pulse - (y - 45) / 2,
        );
    }
}

fn deck(s: &mut Scene) {
    s.band(58, HEIGHT - 58, EDGE);
    let mut y = 58;
    let mut space = 5;
    while y < HEIGHT {
        let face = if y % 2 == 0 { 0x894544 } else { 0x733740 };
        s.band(y, 1, GRAIN);
        s.band(y + 1, space - 2, face);
        // Offset the butt joints on successive runs. The hammered pegs
        // appear in pairs along the two long edges of each plank.
        for i in 0..5 {
            let x = (y * 37 + i * 59) % 210 - 24;
            s.span(x + 3, y + 2, 4 + x.rem_euclid(16), WOOD);
            s.span(x - 6, y + space - 2, 14, 0x592f40);
            s.span(x + 18, y + space - 2, 9, BARK);
            if i % 2 == 0 {
                s.ray((x, y), (x + (x - 80) * space / 94, y + space - 1), BARK);
                for a in [-2, 2] {
                    s.span(x + a, y + 1, 1, BRASS);
                }
            }
        }
        y += space;
        space += 1;
    }
    // A cool reflection from the gorge travels over the satin wood.
    for y in 58..HEIGHT {
        let r = 13 + (y - 58) / 4;
        let x = 81 + s.drift(y / 5);
        s.wash(y, x - r, r * 2, ICE, 5);
        s.wash(y, x - r / 2, r, 0x428ba4, 6);
    }
    for (x, y) in [(10, 69), (79, 70), (150, 69)] {
        compass(s, x, y);
    }
}

fn compass(s: &mut Scene, x: i32, y: i32) {
    for (r, h, ink) in [(15, 7, BARK), (14, 6, BRASS), (12, 5, EDGE)] {
        s.oval(x, y, r, h, ink);
    }
    for i in 0..8 {
        let r = if i % 2 == 0 { 12 } else { 8 };
        let (dx, dy) = Scene::orbit(i * 4, r);
        let point = (x + dx, y + dy / 2);
        s.ray((x, y), point, if i % 2 == 0 { GOLD } else { GRAIN });
    }
    s.glint(x, y, 2, ICE);
}

fn plinth(s: &mut Scene, x: i32, y: i32, r: i32) {
    let h = r / 4;
    for i in (1..=5).rev() {
        s.oval(x, y + i, r, h, if i == 5 { EDGE } else { BARK });
    }
    for i in -r..=r {
        let y = y + (r * r - i * i).isqrt() / 4;
        if i.rem_euclid(9) == 0 {
            s.post(x + i, y, 1, 4, GRAIN);
        }
    }
    for (rim, ink) in [
        (0, EDGE),
        (1, BRASS),
        (2, GOLD),
        (3, 0x126972),
        (4, 0x174055),
    ] {
        s.oval(x, y, r - 2 * rim, h - rim, ink);
    }
    let t = s.1;
    for i in 0..24 {
        let a = i * 32 / 24;
        let dx = Scene::orbit(a, r - 5).0;
        let dy = Scene::orbit(a, h - 2).1;
        let phase = (t / 2 + i * 2) % 48;
        let light = if phase < 4 { PEARL } else { ICE };
        s.span(x + dx - 1, y + dy, 3, light);
    }
    s.oval(x, y, r / 2, h / 2, 0x102a3d);
    for d in [-1, 1] {
        let u = x + d * (r - 11);
        s.glint(u, y, 2, GOLD);
    }
}
