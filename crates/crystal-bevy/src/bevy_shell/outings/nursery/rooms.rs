//! Native 160px room views. At the Glasshouse the glass panes open onto
//! flowering prairie. At the Lodge a birch fire warms the lake windows.
use crystal_core::northstar::weather::{Season, Sky, Weather};
use crystal_core::state::DayCareState;
use crystal_core::systems::special_routines;

use super::super::canvas::{Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, wave};
use super::super::scenery;
use super::{Visit, resident};
use crate::bevy_shell::northstar_lcd::Ink;

const THYME: Ink = [34, 99, 87];
const HONEY: Ink = [231, 143, 70];
const ROSE: Ink = [198, 66, 80];
const MAPLE: Ink = [140, 69, 52];
const CEDAR: Ink = [87, 45, 51];
const PEACH: Ink = [255, 211, 150];
const MOSS: Ink = [117, 180, 80];

fn window(c: &mut Canvas, sky: Sky, t: i32, north: bool) {
    let night = sky.night();
    let (top, base, land, pines) = if night {
        (NIGHT, [125, 94, 154], [58, 99, 138], [25, 58, 91])
    } else if sky.weather.wet() {
        (SEA, SKY, THYME, NAVY)
    } else if sky.season == Season::Autumn {
        ([106, 167, 215], PEACH, HONEY, ROSE)
    } else if sky.depth > 0 {
        ([81, 130, 203], WHITE, SKY, SEA)
    } else {
        ([62, 167, 227], [225, 254, 197], MOSS, THYME)
    };
    c.gradient(14, 35, top, base);
    c.oval(48, 32, 9, 9, if night { SKY } else { GOLD });
    c.oval(48, 32, 7, 7, PAPER);
    if night {
        c.oval(51, 30, 6, 6, [79, 67, 127]);
        for i in 0..17 {
            c.star(
                (i * 47 + 7) % 160,
                17 + (i * 23) % 17,
                wave(t / 6 + i * 7, 14, 2),
                PAPER,
            );
        }
        if sky.weather == Weather::Aurora {
            for x in 0..160 {
                let y = 16 + wave(x + t / 5, 30, 7);
                c.rect(x, y, 1, 5, SEA);
                c.rect(x, y + 4, 1, 2, MINT);
            }
        }
    } else {
        for i in 0..5 {
            let x = (i * 43 + t / 8) % 200 - 20;
            let y = 27 + i * 7 % 10;
            c.oval(x, y, 10, 2, PAPER);
            c.oval(x + 2, y - 2, 5, 3, PAPER);
            c.rect(x - 15, y + 2, 29, 1, WHITE);
        }
    }
    for x in 0..160 {
        let h = wave(x + 8, 39, 7);
        c.rect(x, 42 - h, 1, 15 + h, land);
        if north && x % 4 == 0 {
            scenery::pine(c, x, 46, 8 + (x * 7) % 10, pines, land, sky.depth > 0);
        }
        if !north {
            let rise = wave(x, 27, 4);
            c.rect(x, 48 - rise, 1, 8 + rise, pines);
            c.dot(x, 47 - rise + x % 3, if x % 5 == 0 { RED } else { GOLD });
        }
    }
    if north {
        c.rect(0, 45, 160, 12, if night { NAVY } else { SEA });
        for i in 0..36 {
            c.rect(
                (i * 31 + wave(t / 5 + i, 12, 5)) % 160,
                45 + i % 11,
                2 + i % 8,
                1,
                if i % 3 == 0 { SKY } else { land },
            );
        }
    }
    if sky.weather.wet() || sky.weather.snowing() {
        for i in 0..38 {
            let rain = sky.weather.wet();
            let x = (i * 29 + wave(t / 6 + i, 15, 8)) % 160;
            let y = 16 + (i * 13 + if rain { t } else { t / 4 }) % 35;
            c.rect(x, y, 1, if rain { 4 } else { 1 }, WHITE);
        }
    }
}

fn flower(c: &mut Canvas, x: i32, y: i32, petals: Ink) {
    c.oval(x, y + 1, 4, 3, THYME);
    for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        c.oval(x + dx, y + dy, 1, 1, petals);
    }
    c.oval(x, y, 1, 1, HONEY);
    c.dot(x, y - 1, PAPER);
}

fn glasshouse(c: &mut Canvas, sky: Sky, t: i32) {
    window(c, sky, t, false);
    for x in (0..=160).step_by(32) {
        for i in 0..16 {
            let height = 29 - ((16 - i) * (16 - i)) / 28;
            c.rect(x + i, 14, 1, height - 14, THYME);
            c.rect(x - i, 14, 1, height - 14, THYME);
            c.dot(x + i, height, MINT);
            c.dot(x - i, height, MINT);
        }
        c.rect(x - 1, 17, 3, 44, THYME);
        c.rect(x, 19, 1, 42, MINT);
        c.line(x + 4, 41, x + 15, 29, WHITE);
        c.line(x + 6, 45, x + 17, 33, MINT);
    }
    for y in [14, 29, 51] {
        c.rect(0, y, 160, 2, THYME);
        c.rect(0, y, 160, 1, MINT);
    }
    for x in (0..160).step_by(5) {
        let y = 48 + (x * 3 % 7);
        c.oval(x, y, 5, 4, THYME);
        c.oval(x + 2, y + 1, 3, 3, MOSS);
        if x % 15 == 0 {
            flower(
                c,
                x + 3,
                y - 1,
                [GOLD, RED, WHITE, [237, 151, 228]][(x as usize / 15) % 4],
            );
        }
    }
    c.rect(0, 54, 160, 6, THYME);
    c.rect(0, 54, 160, 1, GOLD);
    c.rect(0, 56, 160, 2, MOSS);
    c.rect(0, 60, 160, 31, [121, 193, 168]);
    for y in 60..91 {
        let step = 11 + (y - 60) / 3;
        for i in -8..8 {
            let x = 80 + i * step;
            if (i + (y - 60) / 8) % 2 == 0 {
                c.rect(x, y, step - 1, 1, [194, 229, 173]);
            }
            c.dot(x, y, THYME);
        }
        if (y - 60) % 8 == 0 {
            c.rect(0, y, 160, 1, THYME);
        }
    }
    for x in (0..160).step_by(7) {
        let len = 7 + (x * 13) % 10;
        c.oval(x, 15, 6, 4, THYME);
        c.oval(x + 1, 17, 4, 2, MOSS);
        if x % 3 == 0 {
            for j in 0..len {
                let u = x + wave(t / 10 + j + x, 12, 3);
                c.dot(u, 16 + j, THYME);
                if j % 4 == 1 {
                    c.oval(u + if j % 8 == 1 { 2 } else { -2 }, 16 + j, 2, 1, MOSS);
                }
            }
            flower(c, x + 2, 17 + len, if x % 2 == 0 { PAPER } else { RED });
        }
    }
    for i in 0..7 {
        let x = (i * 37 + t / 5) % 160;
        let y = 23 + (i * 13 + t / 5) % 42;
        c.star(x, y, wave(t / 5 + i * 8, 14, 2), PAPER);
    }
}

fn lodge(c: &mut Canvas, sky: Sky, t: i32) {
    window(c, sky, t, true);
    for x in [0, 24, 54, 102, 132, 156] {
        c.rect(x, 14, 5, 47, CEDAR);
        c.rect(x + 1, 14, 2, 44, HONEY);
        c.rect(x + 3, 14, 1, 44, MAPLE);
    }
    for y in [14, 19, 54, 59] {
        c.rect(0, y, 160, 5, CEDAR);
        c.rect(0, y, 160, 3, MAPLE);
        c.rect(0, y, 160, 1, HONEY);
        for x in (2..160).step_by(9) {
            c.rect(x, y + 2, 4, 1, CEDAR);
        }
    }
    for y in 64..91 {
        c.rect(0, y, 160, 1, if y % 6 == 4 { CEDAR } else { MAPLE });
        for i in 0..6 {
            c.rect((y * 13 + i * 29) % 160, y, 2 + i * 2, 1, [180, 94, 62]);
        }
    }
    for y in (14..60).step_by(6) {
        c.rect(59, y, 42, 6, NAVY);
        for i in 0..3 {
            let x = 59 + i * 14;
            c.rect(
                x + 1,
                y,
                13,
                5,
                if (y / 6 + i) % 2 == 0 {
                    [133, 94, 97]
                } else {
                    [122, 92, 107]
                },
            );
            c.rect(x + 2, y, 10, 1, [190, 138, 109]);
        }
    }
    c.frame(56, 32, 48, 6, CEDAR, HONEY);
    c.oval(80, 50, 15, 12, CEDAR);
    c.rect(65, 49, 31, 13, CEDAR);
    c.oval(80, 51, 13, 11, NIGHT);
    c.rect(67, 49, 27, 12, NIGHT);
    for x in 68_i32..93 {
        let h = (13 - (80 - x).abs()) / 2 + wave(t / 3 + x * 13, 9, 5);
        c.rect(x, 59 - h, 1, h + 1, ROSE);
        c.rect(x, 61 - h, 1, h, HONEY);
        c.rect(x, 61 - h / 2, 1, h / 2, GOLD);
        if x % 4 == 0 {
            c.dot(x, 44 + ((x - t / 3).rem_euclid(9)), GOLD);
        }
    }
    c.rect(58, 61, 45, 4, CEDAR);
    c.rect(58, 61, 45, 1, HONEY);
    c.oval(80, 23, 8, 7, CEDAR);
    c.oval(80, 23, 6, 5, THYME);
    c.star(80, 23, 5, GOLD);
    c.star(80, 23, 2, PAPER);
    for x in [13, 147] {
        c.rect(x, 15, 2, 17, CEDAR);
        c.frame(x - 6, 28, 13, 17, CEDAR, HONEY);
        c.rect(x - 3, 31, 7, 10, GOLD);
        let sway = wave(t / 8 + x, 5, 2);
        c.oval(x, 35 + sway, 2, 3, PAPER);
        c.rect(x - 7, 29, 15, 2, CEDAR);
        c.rect(x - 7, 41, 15, 2, CEDAR);
    }
}

pub(super) fn paint(c: &mut Canvas, site: usize, sky: Sky, care: &DayCareState, visit: &Visit) {
    let t = visit.time();
    if site == 0 {
        glasshouse(c, sky, t);
    } else {
        lodge(c, sky, t);
    }
    let paired = care.man.pokemon.is_some() && care.lady.pokemon.is_some();
    let compatible = special_routines::day_care_threshold(care.compatibility_score) > 0;
    for i in 0..2 {
        let sign = if i == 0 { -1 } else { 1 };
        let base = 80 + sign * 49;
        c.oval(base, 81, 25, 8, if site == 0 { THYME } else { CEDAR });
        c.oval(base, 80, 23, 7, if site == 0 { GOLD } else { PEACH });
        c.oval(
            base,
            79,
            21,
            6,
            if site == 0 { [233, 139, 92] } else { ROSE },
        );
        for dx in [-15, -9, 9, 15] {
            c.star(base + dx, 79, 2, GOLD);
        }
        let Some(mon) = resident(care, i) else {
            continue;
        };
        // Approach, touch noses, trade a hop, return to the rugs. Keep a
        // wider berth when a ready egg occupies the center of the room.
        let cycle = (t / 2) % 180;
        let distance = if care.egg_present {
            16
        } else if paired {
            34
        } else {
            24
        };
        let step = (cycle - 18).clamp(0, 38) - (cycle - 105).clamp(0, 38);
        let x = base - sign * distance * step / 38;
        let jump = if paired {
            cycle - 62 - i as i32 * 17
        } else {
            cycle - 64
        };
        let h = if (0..14).contains(&jump) {
            jump * (14 - jump) / 9
        } else {
            0
        };
        let walking = step > 0 && step < 38;
        let facing = if step == 0 {
            0
        } else if (i == 0) != (cycle > 105) {
            3
        } else {
            2
        };
        c.oval(x, 78, 12 - h, 3, CEDAR);
        c.walker(
            visit.art.partner(mon),
            x,
            79 - h,
            2,
            facing,
            if walking { t / 9 } else { 0 },
        );
        if h > 1 && compatible {
            let y = 43 - h;
            c.oval(x - 2, y, 2, 2, RED);
            c.oval(x + 2, y, 2, 2, RED);
            for n in 0..4 {
                c.rect(x - 3 + n, y + 1 + n, 7 - 2 * n, 1, RED);
            }
            c.dot(x - 2, y - 1, PAPER);
        }
    }
    if care.egg_present || !paired {
        nest(c, 80, 81, care.egg_present, t);
    }
}

pub(super) fn nest(c: &mut Canvas, x: i32, y: i32, occupied: bool, t: i32) {
    c.oval(x, y + 3, 18, 5, CEDAR);
    c.oval(x, y - 2, 17, 6, HONEY);
    c.oval(x, y - 3, 14, 4, CEDAR);
    if occupied {
        egg(c, x, y - 14, 2, t);
    }
    for i in 0_i32..7 {
        let u = x - 15 + i * 5;
        let v = y + 2 - (i - 3).abs();
        c.oval(u, v, 3, 2, MAPLE);
        c.oval(u, v - 1, 2, 1, GOLD);
        c.dot(u - 1, v - 1, PAPER);
    }
}

/// A complete 14×15 hand-drawn shell. Rock about its base in two short
/// rolls, with a long hold so subtle movement reads at native scale.
pub(super) fn egg(c: &mut Canvas, x: i32, y: i32, scale: i32, t: i32) {
    const CEL: [&str; 15] = [
        ".....####.....",
        "....#wwww#....",
        "...#wwwwpp#...",
        "..#wwwgggpp#..",
        "..#wwgggggp#..",
        ".#wwppgggppt#.",
        ".#wwpppppppt#.",
        ".#wppppppggt#.",
        "#pgpppppggggt#",
        "#gggppppggggt#",
        "#gggpppppggtt#",
        ".#gpppgppttt#.",
        ".#tppgggtttt#.",
        "..##tttttt##..",
        "....######....",
    ];
    let tilt = match (t / 5) % 34 {
        11 | 15 => -1,
        12 | 16 => 1,
        _ => 0,
    };
    for (row, line) in CEL.iter().enumerate() {
        let offset = tilt * (14 - row as i32) / 8;
        for (col, symbol) in line.bytes().enumerate() {
            let ink = match symbol {
                b'#' => NIGHT,
                b'w' => WHITE,
                b'p' => PAPER,
                b't' => [218, 173, 131],
                b'g' => [65, 182, 117],
                _ => continue,
            };
            c.rect(
                x + (col as i32 - 7 + offset) * scale,
                y + (row as i32 - 7) * scale,
                scale,
                scale,
                ink,
            );
        }
    }
}
