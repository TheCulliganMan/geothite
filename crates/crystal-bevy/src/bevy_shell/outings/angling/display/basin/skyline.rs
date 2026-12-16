//! Keep each bank identifiable in the twenty-pixel strip above the water.
use super::{
    Canvas, GOLD, Habitat, Line, NAVY, NIGHT, PAPER, Palette, RED, SKY, Visit, WHITE, ice, mix,
    wave,
};
use crystal_core::northstar::weather::{Season, Weather};

pub(super) fn paint(c: &mut Canvas, v: &Visit, line: &Line, p: &Palette, t: i32) {
    if line.water == Habitat::Ice {
        ice::room(c, t);
        return;
    }
    if line.water == Habitat::Cavern {
        c.gradient(14, 21, NIGHT, p.glass);
        for i in 0..26 {
            let h = 4 + i * 31 % 14;
            for j in 0..h {
                let w = (h - j) / 4 + 1;
                c.rect(i * 7 - w, 14 + j, 2 * w, 1, p.kelp);
                c.dot(i * 7 - w, 14 + j, mix(p.glass, p.trim, 1, 4));
            }
        }
        for x in [42, 93, 135] {
            c.rect(x - 1, 14, 3, 6, p.kelp);
            c.dot(x, 20, p.foam);
        }
        return;
    }
    let dark = v.sky.night();
    let (sky, low) = if dark {
        (NIGHT, [96, 116, 169])
    } else if matches!(v.sky.hour,5..=7|17..=19) {
        ([145, 128, 184], [255, 183, 124])
    } else if v.sky.weather.wet() {
        (NAVY, SKY)
    } else {
        (SKY, [251, 227, 175])
    };
    c.gradient(14, 21, sky, low);
    if dark {
        for i in 0..19 {
            c.dot(
                4 + i * 47 % 151,
                15 + i * 31 % 11,
                mix(sky, PAPER, 2 + wave(t / 8 + i * 4, 18, 4), 7),
            );
        }
    }
    c.oval(124, 23, 6, 6, if dark { PAPER } else { GOLD });
    if dark {
        c.oval(122, 22, 5, 5, mix(sky, low, 1, 3));
    }
    let dx = t * line.wind / 94;
    for i in 0..6 {
        let x = (i * 43 + dx).rem_euclid(192) - 17;
        let y = 17 + (i * 11) % 10;
        let ink = mix(sky, low, 3, 5);
        c.oval(x, y, 11, 1, ink);
        c.oval(x + 3, y - 1, 5, 2, ink);
    }
    let ridge = mix(p.bottom, p.glass, 1, 2);
    for x in 0..160 {
        let h = wave(x * 2, 38, 5) + wave(x + 17, 40, 4);
        c.rect(x, 33 - h, 1, h + 2, ridge);
    }
    let cedar = if v.sky.season == Season::Autumn && !dark {
        [147, 78, 68]
    } else {
        p.kelp
    };
    for i in 0..28 {
        let x = i * 31 % 167;
        if x > 57 && x < 111 {
            continue;
        }
        let h = 5 + x * 23 % 8;
        for row in 0..h {
            let w = row / 3;
            c.rect(x - w, 34 - h + row, 1 + 2 * w, 1, cedar);
        }
    }
    match line.water {
        Habitat::Superior => {
            let len = wave(t / 2, 58, 62) - 31;
            let a = 88 + len;
            for i in 0..len.abs() {
                let d = i / 12;
                c.rect(
                    88 + len.signum() * i,
                    18 - d,
                    1,
                    2 * d + 1,
                    mix(GOLD, sky, i + 8, 43),
                );
            }
            c.dot(a, 18, mix(sky, GOLD, 1, 4));
            c.rect(83, 19, 10, 15, NIGHT);
            c.rect(84, 19, 8, 14, PAPER);
            c.rect(88, 19, 4, 14, SKY);
            c.rect(84, 23, 8, 4, RED);
            c.rect(82, 16, 12, 5, NIGHT);
            c.rect(85, 17, 6, 3, GOLD);
            c.rect(87, 17, 2, 3, WHITE);
            c.rect(85, 14, 6, 2, RED);
            c.rect(81, 28, 3, 6, NIGHT);
        }
        Habitat::River => {
            for x in [18, 132] {
                c.rect(x - 1, 18, 4, 16, NIGHT);
                c.rect(x, 19, 2, 15, [178, 88, 69]);
            }
            for x in 18..=132 {
                let h = (x - 75) * (x - 75) / 360;
                c.dot(x, 27 - h, NAVY);
                if x % 7 == 0 {
                    c.rect(x, 27 - h, 1, h + 3, NAVY);
                }
            }
            c.rect(0, 30, 160, 3, NIGHT);
            c.rect(0, 30, 160, 1, [177, 98, 73]);
            for i in 0..12 {
                c.dot(i * 13 + 3, 29, GOLD);
            }
        }
        Habitat::Lake => {
            for x in [57, 73, 96] {
                let y = if x == 73 { 25 } else { 27 };
                c.rect(x, y, 13, 34 - y, [138, 62, 56]);
                c.rect(x + 3, y + 3, 4, 3, GOLD);
                c.rect(x + 9, y + 2, 2, 5, NIGHT);
                c.rect(x + 9, y - 4, 2, 5, NIGHT);
                for i in 0..4 {
                    c.rect(x - 1 + 2 * i, y - i, 15 - i * 4, 1, NAVY);
                }
                for i in 0..3 {
                    c.rect(
                        x + 9 + wave(t / 5 + i * 4, 15, 3),
                        y - 5 - i * 2,
                        2 + i,
                        1,
                        mix(sky, PAPER, 2, 5),
                    );
                }
            }
        }
        Habitat::Reeds => {
            for i in 0..28 {
                let x = i * 23 % 160;
                let h = 5 + (i * 17) % 10;
                let tip = x + line.wind / 4 + wave(t / 4 + i, 27, 4) - 2;
                c.line(x, 34, tip, 34 - h, p.kelp);
                c.rect(tip - 1, 32 - h, 2, 4, [113, 59, 52]);
                c.dot(tip - 1, 32 - h, GOLD);
            }
        }
        _ => {}
    }
    if v.sky.weather.wet() || v.sky.weather.snowing() {
        for i in 0..16 {
            let y = 15 + (t / 3 + i * 19) % 16;
            let x = (i * 41 + y * line.wind / 13).rem_euclid(160);
            c.line(
                x,
                y,
                x + line.wind / 5,
                y + if v.sky.weather.wet() { 2 } else { 0 },
                p.foam,
            );
        }
    } else if v.sky.weather == Weather::Mist {
        for i in 0..4 {
            c.rect(
                42 * i - 10 + wave(t / 7 + i * 7, 36, 21),
                25 + 2 * i,
                38,
                1,
                mix(sky, low, 2, 3),
            );
        }
    }
    // Watch the cloth trail the actual wind direction while setting range.
    if line.wind != 0 {
        let pole = 143;
        let d = line.wind.signum();
        let len = 5 + line.wind.abs() * 2 / 3;
        c.rect(pole, 16, 1, 16, NIGHT);
        c.dot(pole, 15, GOLD);
        for j in 1..=len {
            let u = pole + d * j;
            let y = 17 + (wave(t / 4 - j, 14, 4) - 2) * j / len;
            c.rect(
                u,
                y,
                1,
                5 - 3 * j / len,
                if j % 4 < 2 { RED } else { PAPER },
            );
        }
    }
}

pub(super) fn dock(c: &mut Canvas) {
    c.rect(0, 31, 22, 5, NIGHT);
    for i in 0..5 {
        c.rect(i * 4, 31, 4, 3, [134, 72, 55]);
        c.rect(i * 4, 31, 3, 1, [250, 186, 119]);
    }
    for x in [1, 16] {
        c.rect(x, 29, 4, 15, NAVY);
        c.rect(x, 29, 3, 5, [118, 67, 52]);
        c.rect(x, 29, 4, 1, PAPER);
        c.rect(x, 35, 4, 1, SKY);
    }
}
