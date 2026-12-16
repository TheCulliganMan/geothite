//! A cedar ice house, the living water below the shelf and a hand auger.
use super::{
    Canvas, GOLD, Line, NAVY, NIGHT, PAPER, Palette, RED, SKY, Stage, WHITE, bubble, mix, wave,
};

const BOARD: [u8; 3] = [138, 62, 56];
const BEAM: [u8; 3] = [75, 38, 56];

pub(super) fn hut(c: &mut Canvas, x: i32, y: i32, t: i32) {
    c.oval(x, y + 1, 20, 3, SKY);
    c.rect(x - 15, y - 17, 30, 17, NIGHT);
    for i in 0..6 {
        c.rect(x - 14 + i * 5, y - 16, 4, 15, BOARD);
        c.rect(x - 14 + i * 5, y - 16, 1, 15, [204, 95, 69]);
    }
    c.rect(x - 11, y - 13, 9, 13, BEAM);
    c.rect(x - 4, y - 7, 1, 2, GOLD);
    c.rect(x + 1, y - 13, 11, 9, NIGHT);
    c.rect(x + 2, y - 12, 9, 7, GOLD);
    c.rect(x + 6, y - 12, 1, 7, BOARD);
    c.rect(x + 2, y - 9, 9, 1, BOARD);
    c.rect(x + 2, y - 7, 2, 1, PAPER);
    for i in 0..5 {
        c.rect(
            x - 18 + i,
            y - 17 - i,
            36 - i * 2,
            1,
            if i == 0 { NAVY } else { WHITE },
        );
    }
    c.rect(x - 11, y - 24, 4, 4, NIGHT);
    for i in 0..5 {
        let n = (t / 5 + i * 4) % 20;
        c.oval(
            x - 10 + n / 3 + wave(n, 8, 2),
            y - 26 - n / 2,
            1 + n / 8,
            1,
            PAPER,
        );
    }
    c.line(x + 14, y - 15, x + 19, y + 1, NAVY);
    c.rect(x + 17, y - 13, 6, 3, RED);
}

pub(super) fn room(c: &mut Canvas, t: i32) {
    c.rect(0, 14, 160, 21, BOARD);
    for i in 0..21 {
        c.rect(i * 8, 14, 1, 21, BEAM);
        c.rect(i * 8 + 1, 14, 1, 21, [167, 81, 60]);
    }
    for x in [5, 111] {
        c.frame(x, 15, 44, 16, NIGHT, SKY);
        c.rect(x + 1, 24, 42, 6, [192, 233, 249]);
        for i in 0..8 {
            let u = x + 3 + i * 5;
            let h = 4 + i * 3 % 7;
            for n in 0..h {
                c.rect(u - n / 4, 28 - h + n, 1 + 2 * (n / 4), 1, NAVY);
            }
        }
        for i in 0..17 {
            let d = (i * 17 + t / 5) % 13;
            c.dot(x + 2 + (i * 23 + d / 4) % 40, 16 + d, WHITE);
        }
        c.rect(x + 20, 15, 2, 15, NIGHT);
        c.rect(x, 22, 44, 1, NIGHT);
        c.rect(x - 1, 30, 46, 2, BEAM);
    }
    c.rect(70, 14, 6, 7, NIGHT);
    c.frame(64, 18, 19, 14, NIGHT, NAVY);
    c.rect(67, 20, 13, 9, BEAM);
    for x in 68..79 {
        let h = 2 + wave(t / 3 + x * 7, 9, 5);
        c.rect(x, 28 - h, 1, h, RED);
        c.rect(x, 28 - h / 2, 1, h / 2 + 1, GOLD);
    }
    for x in [55, 92, 102] {
        c.rect(x, 14, 1, 6, NIGHT);
        c.oval(x, 20, 2, 3, NIGHT);
        c.oval(x, 20, 1, 2, GOLD);
        c.dot(x, 20, PAPER);
    }
}

pub(super) fn shelf(c: &mut Canvas, line: &Line, p: &Palette, air: i32, t: i32) {
    c.rect(0, 32, 160, 3, WHITE);
    c.rect(0, 35, 160, 4, SKY);
    c.rect(0, 39, 160, 1, NAVY);
    for i in 0..29 {
        let x = i * 6;
        let h = 2 + i * 47 % 5;
        c.line(x, 35, x + 3, 37, p.foam);
        c.rect(x, 39, 4, h / 2, SKY);
        c.rect(x + 1, 39, 2, h, mix(p.glass, p.foam, 1, 2));
        if (i + air / 12) % 17 == 0 {
            c.dot(x, 33, SKY);
        }
    }
    let x = if line.stage == Stage::Aim {
        line.landing_x()
    } else {
        line.x
    };
    if line.stage == Stage::Aim {
        c.oval(x, 34, 10, 3, NAVY);
        c.oval(x, 34, 8, 2, SKY);
        c.rect(x - 4, 34, 9, 1, WHITE);
        c.rect(x, 32, 1, 5, WHITE);
        return;
    }
    let drilling = line.stage == Stage::Flight;
    let r = if drilling {
        (line.age / 2).clamp(2, 11)
    } else {
        11
    };
    c.oval(x, 35, r + 1, 4, NAVY);
    c.oval(x, 35, r, 3, p.glass);
    c.rect(x - r + 1, 37, r * 2 - 1, 5, p.glass);
    c.rect(x - r + 1, 37, r * 2 - 1, 1, p.foam);
    for d in [-1, 1] {
        c.line(x + d * r, 35, x + d * (r + 6), 37, NAVY);
        c.line(x + d * (r + 4), 36, x + d * (r + 7), 34, NAVY);
        c.rect(x + d * r - 1, 37, 2, 4, WHITE);
    }
    if !drilling || line.age >= 29 {
        return;
    }
    // Crank and flight share the same phase. Sink the bit through the ice
    // first, clearing the shavings before the tackle goes down.
    let f = line.age;
    let depth = 32 + f.min(19) * 2 / 3 - (f - 19).max(0) * 2;
    let crank = wave(t, 6, 14) - 7;
    c.rect(x - 1, 18, 3, (depth - 17).max(1), NIGHT);
    c.rect(x, 18, 1, (depth - 17).max(1), PAPER);
    c.line(x, 18, x + crank, 18, NIGHT);
    c.rect(x + crank - 1, 16, 3, 5, RED);
    for n in 0..4 {
        let offset = (t / 2 + n * 4) % 16;
        let y = depth - offset;
        if y < 20 {
            continue;
        }
        c.line(x - 4, y - 2, x + 4, y, NAVY);
        c.line(x - 4, y - 3, x + 4, y - 1, GOLD);
    }
    for i in 0..8 {
        let age = (t + 3 * i) % 16;
        let dir = if i % 2 == 0 { -1 } else { 1 };
        c.rect(x + dir * (age + 2), 33 - age * (16 - age) / 10, 2, 1, WHITE);
        if f > 9 {
            bubble(c, p, x + dir * age / 2, 45 - age / 2, true);
        }
    }
}
