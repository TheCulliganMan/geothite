//! Layered lakeshores. Pixel patterns are tied to world coordinates so a
//! photograph can re-create the exposure without copying a framebuffer.
use crystal_core::northstar::Photo;
use crystal_core::northstar::weather::{Region, Season, Sky, Weather};

use super::super::northstar_lcd::Ink;
use super::canvas::{Canvas, GOLD, MINT, NIGHT, PAPER, SKY, WHITE, mix, wave};

pub(super) fn from_photo(p: &Photo) -> Sky {
    use Region::*;
    use Weather::*;
    let region = [
        River, Prairie, Cities, Lakes, Pines, Superior, Range, Boundary,
    ]
    .get(p.landscape as usize)
    .copied()
    .unwrap_or(River);
    let weather = [Fair, Rain, Storm, Snow, Mist, Aurora, Wind, Flurries][p.weather as usize];
    let season = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ][p.season as usize];
    Sky {
        region,
        season,
        weather,
        hour: p.hour,
        depth: p.depth,
    }
}

fn noise(x: i32) -> i32 {
    let mut n = x.wrapping_mul(0x45d9f3b);
    n = (n ^ (n >> 16)).wrapping_mul(0x45d9f3b);
    (n ^ (n >> 16)) & 0x7fffffff
}

fn sky_colors(s: Sky) -> (Ink, Ink, Ink, Ink) {
    if s.night() {
        ([10, 14, 45], [45, 48, 108], [169, 99, 142], [40, 79, 120])
    } else if s.weather.wet() {
        ([34, 49, 84], [80, 115, 162], [210, 203, 182], [54, 93, 129])
    } else if s.hour < 8 || s.hour >= 17 {
        (
            [70, 54, 121],
            [224, 102, 120],
            [255, 211, 121],
            [115, 115, 157],
        )
    } else if s.season == Season::Winter {
        (
            [64, 108, 176],
            [116, 182, 219],
            [255, 234, 205],
            [100, 157, 201],
        )
    } else {
        (
            [43, 104, 169],
            [103, 194, 211],
            [255, 230, 170],
            [41, 136, 173],
        )
    }
}

pub(super) fn pine(c: &mut Canvas, x: i32, y: i32, h: i32, shade: Ink, lit: Ink, snow: bool) {
    c.rect(x - 1, y - h, 2, h, shade);
    for j in 1..h * 9 / 10 {
        let width = (j / 4 - ((j * 4 / h.max(1)) * h / 4) / 9 + (j % 6) / 2).max(1);
        let left = x - width - (j % 3) / 2;
        c.rect(left, y - h + j, x + width + 1 - left, 1, shade);
        c.rect(x + width / 4, y - h + j, width - width / 4, 1, lit);
        if j % 6 == 0 {
            c.rect(left - 1, y - h + j, 2 * width + 2, 1, shade);
            if snow {
                c.rect(left, y - h + j - 2, width + 1, 1, SKY);
                c.rect(x + 1, y - h + j - 2, width, 1, PAPER);
            }
        }
    }
}

fn city(c: &mut Canvas, t: i32, night: bool) {
    for i in 0..13 {
        let x = i * 13 - 4;
        let h = 7 + noise(500 + i) % 20;
        let top = 60 - h;
        c.rect(x, top, 12, h, [39, 49, 90]);
        c.rect(x, top, 4, h, [75, 70, 115]);
        if i % 3 == 0 {
            c.rect(x + 4, top - 3, 5, 3, NIGHT);
            c.rect(x + 5, top - 9, 1, 7, NIGHT);
        }
        for row in 0..h / 4 {
            for col in 0..3 {
                let on = noise(8 * i + row * 120 + col + t / 200) % 5 < 2;
                c.rect(
                    x + 2 + 3 * col,
                    top + 2 + 4 * row,
                    2,
                    2,
                    if on && night { GOLD } else { [86, 128, 168] },
                );
            }
        }
    }
    for x in 0..160 {
        let y = 58 - wave(x, 22, 9);
        c.rect(x, y, 1, 2, [193, 102, 81]);
        if x % 4 == 0 {
            c.rect(x, y + 1, 1, 59 - y, NIGHT);
        }
    }
    c.rect(0, 58, 160, 2, NIGHT);
    c.rect((t / 2) % 182 - 20, 54, 19, 4, PAPER);
    c.rect((t / 2) % 182 - 18, 55, 16, 2, [80, 128, 157]);
}

pub(super) fn shore(c: &mut Canvas, s: Sky, time: i32) {
    if c.0.pixels.is_empty() {
        return;
    }
    let (zenith, mid, glow, water) = sky_colors(s);
    c.gradient(0, 37, zenith, mid);
    c.gradient(37, 26, mid, glow);
    let night = s.night();
    let winter = s.season == Season::Winter;
    if night {
        for i in 0..68 {
            let (x, y) = (noise(i + 17) % 160, noise(i + 500) % 48);
            let light = mix(mid, WHITE, wave(time + 19 * i, 44, 9), 10);
            if i % 13 == 1 {
                c.star(x, y, 1, light);
            } else {
                c.dot(x, y, light);
            }
        }
    }
    if s.weather == Weather::Aurora {
        for x in 0..160 {
            let bottom = 32 + wave(x * 3 + time / 4, 115, 12) - wave(x + time / 3, 29, 8);
            let height = 10 + wave(x + time / 6, 17, 19);
            for j in 0..height {
                let hue = mix(MINT, [164, 120, 232], wave(x + time / 5, 60, 16), 16);
                c.dot(
                    x,
                    bottom - j,
                    mix(mid, hue, (height - j) * (10 + x % 4), height * 15),
                );
            }
        }
    }
    let sun = if matches!(s.region, Region::Superior | Region::Lakes) {
        54
    } else {
        104
    };
    let top = if night {
        26
    } else {
        30 + (i32::from(s.hour) - 12).abs() * 2
    };
    let disc = if night {
        [255, 246, 204]
    } else {
        [255, 226, 132]
    };
    for r in (9..14).rev() {
        c.oval(sun, top, r, r, mix(mid, disc, 14 - r, 10));
    }
    c.oval(sun, top, 9, 9, disc);
    if night {
        c.oval(sun + 3, top - 3, 8, 8, mid);
    }
    for i in 0..10 {
        let x = (noise(i + 16) % 210 + time / (8 + i % 4)).rem_euclid(210) - 43;
        let y = 14 + noise(i + 27) % 34;
        let ink = if s.weather.wet() {
            mix(zenith, mid, i % 4, 5)
        } else {
            mix(mid, glow, 1 + i % 4, 5)
        };
        let w = 13 + noise(i + 5) % 29;
        c.rect(x, y, w, 2, ink);
        c.rect(x + w / 3, y - 2, w / 3, 3, ink);
        c.rect(x + w / 3 - 6, y + 3, w / 2, 1, ink);
    }
    for layer in 0..2 {
        for x in 0..160 {
            let a = x + layer * 37 + 13 * s.region as i32;
            let h = match s.region {
                Region::River => 8 + (wave(a, 36, 12) / 4) * 4,
                Region::Range => 7 + wave(a, 27, 17) / 5 * 5,
                Region::Superior => {
                    if x > 95 {
                        13 + wave(a, 21, 6)
                    } else {
                        2
                    }
                }
                Region::Prairie => 3 + wave(a, 65, 6),
                _ => 6 + wave(a, 30, 9) + noise(x + 72) % 4,
            } - layer * 4;
            c.rect(
                x,
                61 - h,
                1,
                h + 1,
                if layer == 0 {
                    mix(mid, glow, 1, 4)
                } else {
                    mix(NIGHT, water, 2, 5)
                },
            );
        }
    }
    match s.region {
        Region::Cities => city(c, time, night),
        Region::Superior => {
            c.rect(119, 30, 6, 20, [211, 192, 165]);
            c.rect(123, 31, 3, 18, PAPER);
            c.rect(118, 27, 9, 4, NIGHT);
            c.rect(120, 28, 5, 2, GOLD);
            c.rect(120, 25, 5, 2, [186, 68, 70]);
            c.rect(122, 22, 1, 4, NIGHT);
            let u = wave(time, 105, 100) - 50;
            if night {
                c.line(122, 29, 122 + u, 25, GOLD);
                c.line(122, 29, 122 + u, 33, GOLD);
            }
        }
        Region::Prairie => {
            for x in [23, 46, 129] {
                c.rect(x, 41, 2, 19, [93, 65, 90]);
                for d in [0, 8, 16] {
                    let a = (time / 4 + d) % 24;
                    c.line(
                        x,
                        41,
                        x + wave(a, 12, 18) - 9,
                        41 + wave(a + 6, 12, 18) - 9,
                        PAPER,
                    );
                }
            }
        }
        _ => {
            for x in (0..160).step_by(3) {
                let h = noise(x + 86) % 11 + 5;
                pine(c, x, 61, h, NIGHT, mix(NIGHT, water, 1, 3), false);
            }
        }
    }
    c.gradient(
        61,
        44,
        if s.frozen() { SKY } else { water },
        mix(NIGHT, water, 2, 5),
    );
    for i in 0..185 {
        let x = noise(7 * i + 3) % 160;
        let y = noise(i + 93) % 42 + 61;
        let dx = if s.frozen() {
            0
        } else {
            wave(time / 2 + i, 13, 5)
        };
        let color = if (x - sun).abs() < 4 + (y - 60) / 3 {
            disc
        } else {
            if i % 2 == 1 { SKY } else { NIGHT }
        };
        c.rect(
            x + dx - 2,
            y,
            2 + noise(i) % 9,
            1,
            mix(water, color, 3 + i % 5, 9),
        );
    }
    if s.frozen() {
        for (x, y) in [(12, 64), (86, 73), (119, 77)] {
            c.line(x, y, x + 16, y + 6, PAPER);
            c.line(x + 16, y + 6, x + 12, y + 10, SKY);
            c.line(x + 16, y + 6, x + 26, y + 5, PAPER);
        }
    }
    let (lo, hi) = match s.season {
        Season::Autumn => ([104, 48, 66], [230, 119, 54]),
        Season::Winter => ([76, 110, 160], [198, 228, 241]),
        Season::Spring => ([22, 84, 88], [106, 180, 94]),
        Season::Summer => ([18, 70, 75], [62, 144, 92]),
    };
    let grass = if night { mix(lo, NIGHT, 1, 2) } else { lo };
    let light = if night { mix(hi, NIGHT, 3, 5) } else { hi };
    for x in 0..160 {
        let y = 94 + wave(x, 54, 5) + wave(x, 11, 3);
        c.rect(x, y - 2, 1, 144 - y + 2, grass);
        c.rect(x, y, 1, 2, light);
    }
    for i in 0..290 {
        let x = noise(i + 75) % 160;
        let y = 102 + noise(i + 18) % 42;
        c.rect(
            x,
            y,
            noise(35 + i) % 4 + 1,
            1,
            if i % 4 == 0 {
                mix(NIGHT, grass, 2, 3)
            } else {
                mix(grass, light, 1 + i % 4, 4)
            },
        );
        if i % 13 == 0 && !winter {
            c.dot(x, y - 1, light);
            c.dot(
                x,
                y - 2,
                if s.season == Season::Spring {
                    PAPER
                } else {
                    GOLD
                },
            );
        }
    }
    for (x, y, h) in [(2, 93, 63), (17, 96, 39), (140, 95, 35), (156, 98, 70)] {
        pine(c, x, y, h, mix(NIGHT, grass, 1, 3), grass, winter);
    }
}

pub(super) fn air(c: &mut Canvas, sky: Sky, t: i32) {
    if c.0.pixels.is_empty() {
        return;
    }
    let snow = sky.weather.snowing();
    let leaves = sky.season == Season::Autumn;
    if sky.weather.wet() || snow || leaves || sky.weather == Weather::Wind {
        let count = if sky.weather.wet() {
            55
        } else if snow {
            22 + 7 * i32::from(sky.depth)
        } else {
            11
        };
        for i in 1..=count {
            let x = (noise(i + 112) % 183 + t / (i % 4 + 1)).rem_euclid(183) - 12;
            let y = (noise(i + 16) % 154
                + t * (if sky.weather.wet() { 10 } else { 2 }) / (1 + i % 3))
                % 154
                - 5;
            if sky.weather.wet() {
                c.line(x, y, x - 1, y + 3, SKY);
                if y > 61 && y < 90 && i % 3 == 0 {
                    c.rect(x - 2, y, 5, 1, SKY);
                }
            } else if snow {
                c.rect(x + wave(t + i, 20, 5), y, 1 + i % 2, 1, WHITE);
            } else {
                c.rect(
                    x,
                    y,
                    2 + i % 3,
                    1,
                    if leaves { [246, 148, 76] } else { PAPER },
                );
            }
        }
    }
    if sky.weather == Weather::Mist {
        for i in 0..9 {
            c.rect(
                (noise(44 + i) % 232 + t / 6) % 232 - 72,
                59 + i * 3,
                45 + i * 3,
                1,
                SKY,
            );
        }
    }
    if sky.weather == Weather::Storm && t.rem_euclid(233) < 5 {
        c.line(37, 2, 44, 24, WHITE);
        c.line(44, 24, 39, 26, WHITE);
        c.line(39, 26, 47, 46, WHITE);
    }
}
