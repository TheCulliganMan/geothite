//! Wind, local light and weather on the stage. Field precipitation stays
//! on the horizon. A move that changes the battle weather fills the arena.
use crystal_core::battle::damage::Weather;
use crystal_core::northstar::weather::{Season, Sky, Weather as Front};
use crystal_core::world::encounters::TimeOfDay;

use super::{HEIGHT, Ink, Landscape, Scene, Shore, WIDTH};

impl Scene {
    /// A circle in thirty-two steps. Use the same rounded points for spokes,
    /// impact rings and rays so that opposite ends stay centered.
    pub(super) fn orbit(angle: i32, radius: i32) -> (i32, i32) {
        const SINE: [i32; 9] = [0, 25, 49, 71, 91, 106, 118, 126, 128];
        let project = |a: i32| {
            let phase = a.rem_euclid(32);
            let d = 8 - (phase % 16 - 8).abs();
            let value = (SINE[d as usize] * radius + 64) / 128;
            if phase < 16 { value } else { -value }
        };
        (project(angle + 8), project(angle))
    }

    pub(super) fn glint(&mut self, x: i32, y: i32, r: i32, ink: Ink) {
        self.span(x - r, y, 2 * r + 1, ink);
        self.post(x, y - r, 1, 2 * r + 1, ink);
        self.span(x, y, 1, 0xfffbe6);
    }

    // RGB interpolation on the scene only, never on the actor or HUD banks.
    pub(super) fn wash(&mut self, y: i32, x: i32, w: i32, ink: Ink, weight: i32) {
        if !(0..HEIGHT).contains(&y) || w <= 0 || weight <= 0 {
            return;
        }
        let [_, r, g, b] = ink.to_be_bytes();
        let pixels = self.row_span(x, y, w);
        let w = weight.min(32) as u16;
        for [red, green, blue, _] in pixels {
            let mix = |value: u8, goal: u8| {
                ((u16::from(value) * (32 - w) + u16::from(goal) * w) / 32) as u8
            };
            *red = mix(*red, r);
            *green = mix(*green, g);
            *blue = mix(*blue, b);
        }
    }

    pub(super) fn ray(&mut self, a: (i32, i32), b: (i32, i32), ink: Ink) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.span(a.0 + i * dx / n, a.1 + i * dy / n, 1, ink);
        }
    }

    pub(super) fn petal(&mut self, x: i32, y: i32, flip: bool, leaf: Ink, rim: Ink) {
        let d = if flip { -1 } else { 1 };
        self.span(x - 1, y, 3, leaf);
        self.span(x + d, y - 1, 1, rim);
        self.span(x, y - 1, 1, leaf);
        self.span(x - d, y + 1, 1, rim);
    }
}

pub(super) fn outdoor(s: &mut Scene, place: Landscape, period: TimeOfDay, near: Shore, snowy: bool) {
    let t = s.1;
    match place {
        Landscape::Kettle => {
            for (cx, base, width) in [(53, 50, 10), (76, 64, 16)] {
                for i in 0..9 {
                    let age = (t + i * 7) % 12;
                    let x = cx + (i * 13 % width - width / 2) * (age + 3) / 5;
                    let y = base - 3 - age * (11 - age) / (3 + i % 3);
                    s.span(x, y, if age < 4 { 2 } else { 1 }, 0xe6fffa);
                }
            }
        }
        Landscape::Superior if period != TimeOfDay::Day => {
            // Sweep through the notch between the nameplates and under the
            // far ledge. A shutter covers the lantern on its return.
            let a = t % 84;
            if a < 60 {
                let strength = a.min(60 - a).min(9);
                for x in 0..143 {
                    let d = 151 - x;
                    let top = 7 + (a - 9) * d / 100;
                    let radius = 1 + d / 23;
                    s.post(x, top, 1, 1, 0xffe69b);
                    for row in top - radius..=top + radius {
                        s.wash(row, x, 1, 0xfff2b3, strength);
                    }
                }
                s.glint(151, 7, 2, 0xffeaab);
            }
        }
        Landscape::Pines | Landscape::Bluff if !snowy => {
            for i in 0..10 {
                let age = (i * 13 + t) % 80;
                let x = (i * 41 + t + age / 2) % 168 - 4 + s.drift(i);
                let y = 9 + age + s.drift(i * 7);
                let (leaf, rim) = if period == TimeOfDay::Night {
                    (0x6bc0aa, 0xcfed9d)
                } else if i % 3 == 0 {
                    (0xba693f, 0xffcb6b)
                } else {
                    (0x498258, 0xd0e96e)
                };
                s.petal(x, y, (age / 6) % 2 == 0, leaf, rim);
            }
        }
        Landscape::Prairie if near == Shore::Wheat => {
            // Arc the seed heads together, then let the ripple die away.
            for x in s.repeats(4) {
                let y = 55 + (x * 7).rem_euclid(9);
                let lean = s.drift(-x / 6);
                s.ray((x, y), (x + lean, y - 6), 0xbd703f);
                s.span(x + lean, y - 6, 2, 0xffe18a);
                s.span(x + lean, y - 7, 1, 0xfff7c7);
            }
        }
        Landscape::Mill | Landscape::Harbor => {
            let (x, y) = if place == Landscape::Mill {
                (52, 15)
            } else {
                (69, 34)
            };
            for j in 0..3 {
                let p = (j * 8 + t) % 24;
                let cx = x + p / 2 + s.drift(j * 2);
                let cy = y - p / 2;
                for k in -1..=1 {
                    s.wash(cy + k, cx, 3 + p / 4 - 2 * k * k, 0xffedc7, 17 - p * 2 / 3);
                }
            }
        }
        _ => {}
    }
    if period == TimeOfDay::Night && !snowy {
        // Fireflies glow beside the banks without flashing over the portraits.
        for (x, y) in [(6, 61), (15, 54), (61, 38), (68, 46), (73, 73), (155, 35)] {
            let light = (Scene::orbit(t + x, 18).1 + 4).max(0);
            s.wash(y, x - 1, 3, 0xffda80, light / 4);
            s.wash(y, x, 1, 0xffefae, light);
        }
    }
}

/// Carry the field's horizon through the encounter. The low bands sit
/// behind the two footholds. A battle weather move clears this pass.
pub(super) fn forecast(s: &mut Scene, sky: Sky, near: Shore) {
    let t = s.1;
    match sky.weather {
        Front::Aurora => {
            for x in s.columns() {
                let rise = Scene::orbit(t / 2 + x / 6, 4).1;
                let hem = 12 + rise + Scene::orbit(x / 13 - t / 4, 6).1;
                let silk = 7 + Scene::orbit(x / 2 + t / 3, 3).0;
                for j in 0..silk {
                    s.wash(
                        hem - j,
                        x,
                        1,
                        if j < 3 { 0x6cffff } else { 0x79ccab },
                        16 - j,
                    );
                }
                s.wash(hem + 1, x, 1, 0xee74f0, 8);
            }
        }
        Front::Mist => {
            for n in 0..6 {
                let y = 25 + n * 4;
                let head = (t * (1 + n % 2) / 3 + n * 103) % 248 - 88;
                for row in -3_i32..=3 {
                    let edge = row.abs() * 6;
                    s.wash(
                        y + row,
                        head + edge,
                        88 - edge * 2,
                        0xd1d6eb,
                        9 - row.abs() * 2,
                    );
                }
            }
        }
        Front::Wind => {
            for i in 0..9 {
                let x = (t * (2 + i % 2) + i * 37) % 183 - 8;
                let y = 15 + (i * 23) % 49 + Scene::orbit(t + i * 5, 4).1;
                s.wash(y, x - 6, 6, 0xfffced, 6);
                s.petal(x, y, (t + i) % 8 < 4, 0xb8c66b, 0xf8ffdd);
            }
        }
        _ => {}
    }
    if matches!(near, Shore::Grass | Shore::Wheat) {
        let (leaf, rim) = match sky.season {
            Season::Spring => (0xfa8da8, 0xfff8ec),
            Season::Autumn => (0xcf5541, 0xffbf49),
            _ => return,
        };
        for i in 0..9 {
            let age = (t + 13 * i) % 82;
            let x = (t + 71 * i) % 174 - 7 + Scene::orbit(age / 2 + i, 4).0;
            s.petal(x, age + 9, age % 12 < 6, leaf, rim);
        }
    }
}

pub(super) fn underground(s: &mut Scene, pool: bool) {
    let t = s.1;
    for i in 0..10 {
        let n = (t + i * 17) % 48;
        let x = (i * 41 + 4) % WIDTH;
        if pool && i % 3 == 0 {
            if n < 14 {
                let y = 13 + n * 4;
                s.post(x, y, 1, 3, 0xb7eaff);
            } else if n < 19 {
                let r = n - 13;
                s.span(x - r, 69, 2, 0xa9ebed);
                s.span(x + r, 69, 2, 0xa9ebed);
            }
        } else if n < 24 {
            let y = 23 + i * 29 % 45 - n / 2;
            let gleam = (12 - (12 - n).abs()) * 2;
            s.wash(y, x + s.drift(i), 1, 0xffdb9a, gleam);
        }
    }
}

pub(super) fn weather(s: &mut Scene, weather: Weather, snow: bool, shower: bool) {
    let t = s.1;
    let columns = s.columns();
    let width = columns.end - columns.start;
    let distance = if weather == Weather::None { 48 } else { 100 };
    match weather {
        Weather::None if snow => {
            for i in 0..46 * width / WIDTH {
                let x = columns.start + (i * 43 + t / 3 + 4 + s.drift(i)) % width;
                let y = (i * 37 + t * (i % 2 + 1)) % distance;
                s.span(x, y, 1 + i % 2, 0xf9fffb);
                if i % 5 == 0 {
                    s.span(x, y - 1, 1, 0xd4f3ff);
                }
            }
        }
        Weather::None if !shower => {}
        Weather::Rain | Weather::None => {
            for y in 0..distance {
                s.wash(y, 0, WIDTH, 0x133b64, 9 - y * 5 / distance);
            }
            for i in 0..distance * 2 * width / (3 * WIDTH) {
                let x = columns.start + (27 * i - t * (1 + i % 2)).rem_euclid(width);
                let y = (i * 31 + t * (5 + i % 4)) % distance;
                s.post(x, y, 1, 2, 0xabdaf2);
                s.post(x - 1, y + 2, 1, 2, 0xe7ffff);
                if y + 5 >= distance {
                    s.span(x - 4, y, 2, 0xe7ffff);
                }
            }
        }
        Weather::Sandstorm => {
            for y in 0..distance {
                let u = (t * 4 + y / 4) % 80;
                s.wash(y, 0, WIDTH, 0xcd7645, 7);
                for i in s.repeats(80) {
                    s.wash(y, u + i - 28, 25, 0xffc367, 5);
                }
                if y % 2 == 1 {
                    let x = columns.start + (y * 11 + t * (5 + y % 3)) % width;
                    s.span(x, y, 1 + y % 6, 0xffdd8b);
                }
            }
        }
        Weather::Sun => {
            let phase = s.drift(0);
            for y in 0..distance {
                s.wash(y, 0, WIDTH, 0xffae45, 6 - y / 22);
                for (x, w) in [(47, 4), (59, 16), (82, 7), (152, 13)] {
                    let col = x + phase + y * (phase - 19) / 32;
                    s.wash(y, col, w + y / 13, 0xffef96, 11 - y / 10);
                }
            }
        }
    }
}
