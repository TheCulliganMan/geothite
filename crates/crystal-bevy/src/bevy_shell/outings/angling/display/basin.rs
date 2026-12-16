//! The surface and the underwater cutaway use the same horizontal casting
//! scale. The lure, fish and strike ring are at simulation coordinates.
use super::super::super::super::northstar_lcd::Ink;
use super::super::super::canvas::{mix, wave};
use super::{
    Canvas, GOLD, Habitat, Line, MINT, NAVY, NIGHT, PAPER, RED, SKY, Stage, Tackle, Visit, WHITE,
};

struct Palette {
    glass: Ink,
    bottom: Ink,
    foam: Ink,
    kelp: Ink,
    trim: Ink,
}

impl Palette {
    fn new(habitat: Habitat, dark: bool) -> Self {
        let (glass, bottom, foam, kelp, trim) = match habitat {
            Habitat::Lake => (
                [42, 164, 184],
                [14, 40, 90],
                [172, 252, 237],
                [27, 92, 101],
                [108, 204, 130],
            ),
            Habitat::River => (
                [86, 179, 167],
                [22, 66, 89],
                [230, 249, 199],
                [52, 96, 73],
                [179, 206, 115],
            ),
            Habitat::Ice => (
                [90, 189, 228],
                [29, 41, 104],
                [218, 250, 255],
                [57, 91, 152],
                [138, 183, 255],
            ),
            Habitat::Reeds => (
                [96, 180, 122],
                [27, 69, 85],
                [248, 227, 136],
                [27, 92, 80],
                [182, 217, 99],
            ),
            Habitat::Superior => (
                [56, 133, 204],
                [30, 29, 79],
                [144, 221, 247],
                [62, 63, 124],
                [201, 119, 106],
            ),
            Habitat::Cavern => (
                [57, 74, 153],
                [24, 17, 61],
                [131, 237, 255],
                [74, 57, 130],
                [193, 111, 164],
            ),
        };
        let shade = |color| if dark { mix(color, NIGHT, 2, 5) } else { color };
        Self {
            glass: shade(glass),
            bottom: shade(bottom),
            foam,
            kelp: shade(kelp),
            trim,
        }
    }
}

pub(super) fn water(c: &mut Canvas, v: &Visit, line: &Line, t: i32) {
    if c.0.pixels.is_empty() {
        return;
    }
    let p = Palette::new(line.water, v.sky.night());
    c.gradient(13, 22, if v.sky.night() { NIGHT } else { SKY }, p.foam);
    c.gradient(35, 70, p.glass, p.bottom);
    horizon(c, line, &p, t);
    for y in 37..104 {
        let base = mix(p.glass, p.bottom, y - 35, 70);
        for i in 0..4 {
            let x = 9 + i * 47 - (y - 35) / 3 + wave(t / 2 + i * 17, 57, 8);
            c.rect(x, y, 7 + (y - 35) / 7, 1, mix(base, p.foam, 104 - y, 700));
            c.rect(x + 12, y, 2, 1, mix(base, p.foam, 104 - y, 470));
        }
    }
    landscape(c, line.water, &p, t);
    if line.shadow && (32..=214).contains(&line.total) {
        // A current running the wrong way. The giant is atmospheric only:
        // no line target, capture entry or Dex update is ever created here.
        let x = if v.reduced {
            78
        } else {
            210 - (line.total - 32) * 3 / 2
        };
        let y = 72 + wave(t, 41, 4);
        for i in 0..11 {
            c.rect(
                x + 27 + (i * 17 + t / 3) % 47,
                y + 2 * i - 10,
                i + 2,
                1,
                p.glass,
            );
        }
        shadow(
            c,
            v,
            "KETTLURK",
            x,
            y,
            4,
            false,
            t,
            mix(p.bottom, NIGHT, 1, 2),
        );
    }
    for i in 0..26 {
        let x = (i * 67 + 13) % 160 + wave(t + i * 3, 31, 2);
        let y = 101 - (i * 19 + t / (2 + i % 4)).rem_euclid(63);
        if i % 5 == 0 {
            c.oval(x, y, 1, 1, p.glass);
            c.dot(x - 1, y - 1, p.foam);
        } else {
            c.dot(x, y, mix(p.glass, p.foam, 2, 5));
        }
    }
    let latched = matches!(line.stage, Stage::Nibble | Stage::Strike | Stage::Fight);
    for i in 0..3 {
        let (id, x, y, right) = line.swimmer(i);
        if latched && i == line.target {
            continue;
        }
        shadow(c, v, id, x, y, 1, right, t + i as i32 * 7, NIGHT);
    }
    let ice = line.water == Habitat::Ice;
    if ice {
        let hole = if line.stage == Stage::Aim {
            line.landing_x()
        } else {
            line.x
        };
        c.oval(hole, 34, 11, 3, NAVY);
        c.oval(hole, 34, 8, 2, p.glass);
        c.rect(hole - 6, 36, 13, 1, p.foam);
    }
    let cast_x = if ice { line.x } else { 17 };
    let cast_y = if ice { 27 } else { 19 };
    let (mut x, mut y) = (line.x, line.y);
    match line.stage {
        Stage::Aim => {
            x = line.landing_x();
            c.line(cast_x, cast_y, x, 33, PAPER);
            for j in (37..y - 5).step_by(4) {
                c.dot(x, j, WHITE);
            }
            let r = 7 + wave(t, 14, 2);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                c.line(
                    x + dx * r,
                    y + dy * r,
                    x + dx * (r + 3),
                    y + dy * (r + 3),
                    NIGHT,
                );
                c.line(
                    x + dx * r + 1,
                    y + dy * r,
                    x + dx * (r + 3) + 1,
                    y + dy * (r + 3),
                    GOLD,
                );
            }
            c.star(x, y, 2, WHITE);
            return;
        }
        Stage::Flight => {
            let f = line.age;
            x = cast_x + (line.x - cast_x) * f / 38;
            if ice {
                y = 26 + (line.y - 26) * f / 38;
                for i in 0..3 {
                    c.rect(x - 4 + wave(t + i * 7, 6, 5), 27 + 3 * i, 6, 1, GOLD);
                }
            } else {
                y = cast_y + (line.y - cast_y) * f / 38 - f * (38 - f) / 30;
            }
        }
        Stage::Fight => {
            let dir = if line.pull_left() { -1 } else { 1 };
            let origin = if ice { line.x } else { 22 };
            let swing = if line.surging() { 22 } else { 11 };
            x = (origin
                + (line.x - origin) * line.distance / 105
                + dir * wave(line.age, 26, swing))
            .clamp(9, 150);
            y = 44 + line.distance / 3 + wave(line.age, 18, 6);
        }
        Stage::Lost(_) | Stage::Landed => return,
        _ => {}
    }
    let float_x = if ice { line.x } else { x };
    let float_y = 34
        + match line.stage {
            Stage::Nibble => wave(line.age, 7, 4),
            Stage::Strike => 7,
            _ => wave(t, 21, 1),
        };
    if line.stage == Stage::Flight {
        c.line(cast_x, cast_y, x, y, PAPER);
    } else {
        let bend = if line.stage == Stage::Fight {
            line.tension / 15
        } else {
            0
        };
        c.line(cast_x, cast_y + bend, float_x, float_y, PAPER);
        c.line(float_x, float_y, x, y, SKY);
        c.rect(float_x - 2, float_y - 4, 5, 7, NIGHT);
        c.rect(float_x - 1, float_y - 4, 3, 3, RED);
        c.rect(float_x - 1, float_y - 1, 3, 3, PAPER);
        c.rect(float_x - 1, float_y - 3, 1, 2, WHITE);
        if latched {
            let close = if line.stage == Stage::Nibble {
                (19 - line.age / 3).max(7)
            } else {
                6
            };
            let dir = if x > 125 { -1 } else { 1 };
            let id = &line.catch().name;
            shadow(c, v, id, x + dir * close, y, 1, dir < 0, t, NIGHT);
            for i in 0..3 {
                let radius = 3 + (line.age + i * 6) % 18;
                c.rect(float_x - radius, 35 + i, 3, 1, WHITE);
                c.rect(float_x + radius, 35 + i, 3, 1, WHITE);
            }
        }
    }
    lure(c, x, y, line.tackle, 1);
    if line.stage == Stage::Strike {
        let x = x.clamp(14, 145);
        c.frame(x - 9, y - 27, 18, 18, NIGHT, RED);
        c.middle(x, y - 22, "!", WHITE);
    } else if line.stage == Stage::Fight && line.surging() {
        c.frame(53, 16, 54, 14, RED, NIGHT);
        c.center(20, "RUN!", GOLD);
    }
}

fn shadow(
    c: &mut Canvas,
    v: &Visit,
    name: &str,
    x: i32,
    y: i32,
    scale: i32,
    right: bool,
    t: i32,
    ink: Ink,
) {
    let Some(sheet) = v.art.get(name, false) else {
        c.oval(x, y, 6, 2, ink);
        c.dot(x, y - 1, SKY);
        return;
    };
    let frame = [2, 5, 2, 8][(t / 10).rem_euclid(4) as usize] % (sheet.height() / 16).max(1);
    for j in 0..16 {
        for i in 0..16 {
            let source = if right { 15 - i } else { i };
            let rgba = sheet.get_pixel(source, j + frame * 16).0;
            if rgba[3] == 0 {
                continue;
            }
            let color = if j < 6 && rgba[0] > 180 {
                mix(ink, SKY, 1, 3)
            } else {
                ink
            };
            c.rect(
                x + (i as i32 - 8) * scale,
                y + (j as i32 - 8) * scale,
                scale,
                scale,
                color,
            );
        }
    }
}

pub(super) fn lure(c: &mut Canvas, x: i32, y: i32, kind: Tackle, size: i32) {
    let colors = match kind {
        Tackle::Spoon => (GOLD, PAPER),
        Tackle::Berry => (RED, MINT),
        Tackle::Jig => (SKY, GOLD),
        Tackle::Glow => (MINT, WHITE),
        Tackle::Prism => ([218, 117, 244], SKY),
    };
    c.rect(x, y + size, 1, 4 * size, PAPER);
    c.rect(x - 2 * size, y + 5 * size, 2 * size + 1, 1, PAPER);
    c.rect(x - 2 * size, y + 3 * size, 1, 2 * size, PAPER);
    let width = if kind == Tackle::Berry { 3 } else { 2 };
    if kind == Tackle::Glow {
        c.star(x, y, 5 * size, [65, 208, 182]);
    }
    c.oval(x, y, width * size + 1, 3 * size + 1, NIGHT);
    c.oval(x, y, width * size, 3 * size, colors.0);
    c.rect(x - size, y - 2 * size, size, 3 * size, colors.1);
    c.dot(x - size, y - 2 * size, WHITE);
    if kind == Tackle::Jig {
        c.line(x, y, x + 4 * size, y + 3 * size, GOLD);
        c.line(x + size, y + size, x + 4 * size, y + size, RED);
    }
    if kind == Tackle::Prism {
        c.rect(x - 2 * size, y, 4 * size, size, colors.1);
        c.rect(x - size, y + size, 3 * size, size, GOLD);
    }
    if kind == Tackle::Berry {
        c.rect(x, y - 4 * size, 3 * size, size, MINT);
    }
}

pub(super) fn hut(c: &mut Canvas, x: i32, y: i32, t: i32) {
    let cedar = [164, 65, 48];
    c.rect(x - 15, y - 17, 30, 17, NIGHT);
    for i in 0..6 {
        c.rect(x - 14 + i * 5, y - 16, 4, 15, cedar);
    }
    c.rect(x - 11, y - 13, 9, 13, [94, 42, 52]);
    c.rect(x - 4, y - 7, 1, 2, GOLD);
    c.rect(x + 1, y - 13, 11, 9, NIGHT);
    c.rect(x + 2, y - 12, 9, 7, GOLD);
    c.rect(x + 6, y - 12, 1, 7, cedar);
    c.rect(x + 2, y - 9, 9, 1, cedar);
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
    for i in 0..4 {
        c.rect(
            x - 10 + wave(t + i * 7, 18, 4),
            y - 26 - i * 3,
            3 + i,
            2,
            PAPER,
        );
    }
    c.line(x + 14, y - 15, x + 19, y + 1, NAVY);
}

fn horizon(c: &mut Canvas, l: &Line, p: &Palette, t: i32) {
    let sunset = matches!(l.water, Habitat::Lake | Habitat::River);
    c.oval(124, 24, 7, 7, if sunset { GOLD } else { PAPER });
    for x in 0..160 {
        let h = wave(x * 3, 53, 6) + wave(x, 18, 5);
        c.rect(x, 33 - h, 1, h + 2, mix(p.bottom, p.glass, 1, 2));
    }
    for i in 0..6 {
        let x = i * 31 + wave(t / 4 + 12 * i, 64, 10) - 9;
        c.rect(x, 18 + (i * 11) % 10, 12, 1, PAPER);
    }
    match l.water {
        Habitat::Ice => {
            c.rect(0, 14, 160, 21, [114, 53, 52]);
            for i in 0..20 {
                c.rect(i * 8, 14, 1, 21, [66, 36, 57]);
            }
            for x in [8, 115] {
                c.frame(x, 16, 37, 15, NIGHT, SKY);
                for j in 0..16 {
                    c.dot(x + 3 + (j * 11) % 30, 18 + (j * 17 + t / 7) % 11, WHITE);
                }
                c.rect(x + 17, 16, 2, 15, NIGHT);
                c.rect(x, 22, 37, 2, NIGHT);
            }
            c.rect(54, 16, 12, 15, NIGHT);
            c.rect(56, 18, 8, 10, GOLD);
            c.star(60, 23, 3 + wave(t, 9, 2), PAPER);
            c.rect(0, 32, 160, 5, WHITE);
            c.rect(0, 37, 160, 3, SKY);
            for i in 0..32 {
                c.rect(i * 5, 39, 3, 1 + (i * 7) % 5, SKY);
            }
        }
        Habitat::Cavern => {
            c.rect(0, 14, 160, 21, NIGHT);
            for i in 0..16 {
                let h = 4 + i * 19 % 14;
                for row in 0..h {
                    c.rect(i * 10 + row / 4, 14 + row, 10 - row / 2, 1, p.kelp);
                }
                c.dot(i * 10 + 4, 13 + h, p.foam);
            }
        }
        _ => {
            if l.water == Habitat::Superior {
                c.rect(86, 17, 6, 16, PAPER);
                c.rect(86, 22, 6, 4, RED);
                c.rect(85, 15, 8, 4, NIGHT);
                c.rect(87, 16, 4, 2, GOLD);
                c.rect(92, 17, wave(t, 54, 26), 1, GOLD);
            }
            c.rect(0, 33, 160, 2, p.foam);
            c.rect(0, 32, 25, 4, [132, 73, 48]);
            c.rect(3, 29, 4, 13, NAVY);
            c.line(0, 30, 12, 19, NIGHT);
            c.line(
                12,
                19,
                17,
                19 + if l.stage == Stage::Fight {
                    l.tension / 15
                } else {
                    0
                },
                NIGHT,
            );
        }
    }
}

fn landscape(c: &mut Canvas, habitat: Habitat, p: &Palette, t: i32) {
    match habitat {
        Habitat::Superior => {
            // Wreck of a small ore boat tilted against the reef.
            for x in 0..85 {
                let y = 72 + x / 6;
                c.rect(x, y, 1, 15, p.kelp);
                c.dot(x, y, p.trim);
                if x % 8 < 3 {
                    c.rect(x, y + 4, 1, 3, NAVY);
                }
            }
            c.line(40, 80, 51, 43, p.kelp);
            c.line(41, 80, 52, 43, p.kelp);
            c.line(48, 53, 14, 75, p.kelp);
            c.line(48, 53, 78, 85, p.kelp);
            c.line(39, 53, 59, 57, p.trim);
        }
        Habitat::River => {
            for x in [16, 22, 125, 131] {
                c.rect(x, 35, 5, 67, p.kelp);
                c.rect(x + 1, 37, 1, 64, p.trim);
                for y in [42, 43, 84, 85] {
                    c.rect(x - 1, y, 7, 1, NAVY);
                }
            }
            for i in 0..19 {
                let x = (t / 3 + i * 27) % 180 - 11;
                c.rect(x, 47 + (i * 7) % 51, 2 + i % 8, 1, p.glass);
            }
        }
        Habitat::Reeds => {
            for i in 0..9 {
                let x = 7 + i * 19;
                let y = 35 + i % 3;
                c.oval(x, y, 7, 2, p.kelp);
                c.line(x, y, x + (i % 3 - 1) * 7, 100, p.kelp);
                if i % 3 == 1 {
                    c.oval(x, y - 3, 5, 2, [251, 135, 174]);
                    c.oval(x, y - 4, 2, 2, GOLD);
                }
            }
        }
        Habitat::Lake => {
            for x in 72..160 {
                let y = 65 + (160 - x) / 3;
                c.rect(x, y, 1, 7, p.kelp);
                c.dot(x, y, p.trim);
            }
            for i in 0..4 {
                c.line(84 + i * 18, 90 - i * 6, 78 + i * 18, 81 - i * 8, p.kelp);
            }
        }
        Habitat::Cavern | Habitat::Ice => {
            for i in 0..10 {
                let x = i * 17;
                let h = 11 + (i * 37) % 21;
                for j in 0..h {
                    let w = 1 + j / 6;
                    c.rect(x - w, 101 - h + j, 2 * w, 1, p.kelp);
                    c.dot(x - w, 101 - h + j, p.trim);
                }
            }
        }
    }
    for i in 0..30 {
        let x = i * 6 - 6;
        let y = 99 + (i * 7) % 5;
        let r = 4 + (i * 13) % 6;
        c.oval(x, y, r, r, p.bottom);
        c.rect(x - 2, y - r + 1, 5, 1, p.kelp);
    }
    for x in [2, 8, 15, 56, 69, 77, 116, 143, 151, 157] {
        let h = 10 + (x * 79) % 21;
        for i in 0..h {
            let curve = wave(t / 3 + i + x, 22, 6) - 3;
            let left = x + curve * i / h;
            c.rect(left, 101 - i, 2, 1, p.kelp);
            if i % 7 == 0 {
                c.line(left, 101 - i, left + (i % 2 * 2 - 1) * 4, 96 - i, p.trim);
            }
        }
    }
}
