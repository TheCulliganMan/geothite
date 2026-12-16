//! Native-scale lakers and a shorter harbor tug. Project each deck and its
//! fittings about the keel so the ship can round the end of the pier.

use std::f32::consts::PI;

const SIDE: usize = 192;
const MID: i32 = SIDE as i32 / 2;
const INK: u32 = 0x18243d;
const STEEL: u32 = 0x405372;
const SHADE: u32 = 0x8997a5;
const WHITE: u32 = 0xfff3cd;
const GLASS: u32 = 0x35849c;
const ICE: u32 = 0x9de4df;
const BRASS: u32 = 0xfaa73d;
const RED: u32 = 0xd63e31;
const LAMP: u32 = 0xffe388;
const GREEN: u32 = 0x63ffba;
const PORT: u32 = 0xff6451;

type Point = [i32; 2];
type Station = [i32; 3];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Vessel {
    Laker,
    Unloader,
    Tug,
}

pub(super) struct Ship {
    pub(super) vessel: Vessel,
    pub(super) bearing: f32,
    pub(super) throttle: i32,
}

struct Drawing<'a> {
    pixels: &'a mut [u32],
    sin: f32,
    cos: f32,
    night: bool,
    tick: usize,
}

impl Drawing<'_> {
    // Fore/aft station, starboard offset and height above the waterline.
    fn project(&self, [a, b, z]: Station) -> Point {
        let (a, b) = (a as f32, b as f32);
        [
            (a * self.cos - b * self.sin).round() as i32,
            ((a * self.sin + b * self.cos) * 0.66).round() as i32 - z,
        ]
    }

    fn dot(&mut self, [x, y]: Point, color: u32) {
        if (-MID..MID).contains(&x) && (-MID..MID).contains(&y) {
            self.pixels[(y + MID) as usize * SIDE + (x + MID) as usize] = color;
        }
    }

    fn stroke(&mut self, [x, y]: Point, [u, v]: Point, color: u32) {
        let steps = (x - u).abs().max((y - v).abs()).max(1);
        for i in 0..=steps {
            self.dot([x + (u - x) * i / steps, y + (v - y) * i / steps], color);
        }
    }

    fn line(&mut self, a: Station, b: Station, color: u32) {
        self.stroke(self.project(a), self.project(b), color);
    }

    // Convex deck plates, including the cutaway corners of the bow.
    fn plate<const N: usize>(&mut self, vertices: [Station; N], color: u32, outline: u32) {
        let points = vertices.map(|p| self.project(p));
        let mut last = points[N - 1];
        let mut spans = [[MID, -MID]; SIDE];
        let mut top = MID;
        let mut bottom = -MID;
        for [x, y] in points {
            let [u, v] = last;
            let steps = (v - y).abs().max(1);
            for i in 0..=steps {
                let row = v + (y - v) * i / steps;
                let col = u + (x - u) * i / steps;
                top = top.min(row);
                bottom = bottom.max(row);
                let span = &mut spans[(row + MID) as usize];
                span[0] = span[0].min(col);
                span[1] = span[1].max(col);
            }
            last = [x, y];
        }
        for y in top..=bottom {
            let [x, u] = spans[(y + MID) as usize];
            let row = (y + MID) as usize * SIDE;
            self.pixels[row + (x + MID) as usize..=row + (u + MID) as usize].fill(color);
        }
        for p in points {
            self.stroke(last, p, outline);
            last = p;
        }
    }

    fn cabin(&mut self, [a, b, z]: Station, [l, w, h]: Station, walls: u32, roof: u32) {
        let x = a + l;
        let y = b + w;
        let top = z + h;
        let front = if self.sin > 0.0 { x } else { a };
        let side = if self.cos > 0.0 { y } else { b };
        self.plate(
            [[a, side, z], [x, side, z], [x, side, top], [a, side, top]],
            walls,
            INK,
        );
        self.plate(
            [
                [front, b, z],
                [front, y, z],
                [front, y, top],
                [front, b, top],
            ],
            if walls == WHITE { SHADE } else { walls },
            INK,
        );
        self.plate(
            [[a, b, top], [x, b, top], [x, y, top], [a, y, top]],
            roof,
            INK,
        );
    }

    fn hull(&mut self, vessel: Vessel, half: i32) {
        let (shade, paint, rim, deck) = match vessel {
            Vessel::Laker => (0x792f3b, 0xc44636, 0xf07b48, 0xb46647),
            Vessel::Unloader => (0x17334c, 0x19636c, 0x46ab98, 0x708b8d),
            Vessel::Tug => (0x242942, 0x3a475b, 0xffae35, 0xa57852),
        };
        for (z, color) in [
            INK, RED, shade, shade, paint, paint, paint, paint, rim, INK, WHITE, deck,
        ]
        .into_iter()
        .enumerate()
        {
            let z = z as i32;
            let l = half + z / 3;
            let w = 9 + z / 4;
            let shape = [
                [-l, -w + 5, z],
                [-l + 5, -w, z],
                [l - 13, -w, z],
                [l - 4, -w + 4, z],
                [l, 0, z],
                [l - 4, w - 4, z],
                [l - 13, w, z],
                [-l + 5, w, z],
                [-l, w - 5, z],
            ];
            self.plate(shape, color, if z == 11 { INK } else { color });
        }
        let edge = if self.cos > 0.0 { 11 } else { -11 };
        if vessel == Vessel::Tug {
            for a in [-17, -7, 4, 14] {
                let [x, y] = self.project([a, edge, 6]);
                for dy in -3_i32..=3 {
                    for dx in -3_i32..=3 {
                        if (3..=11).contains(&(dy * dy + dx * dx)) {
                            self.dot([x + dx, y + dy], if dy == -3 { SHADE } else { INK });
                        }
                    }
                }
            }
        } else {
            for a in (-half + 6..half - 10).step_by(8) {
                self.line([a, edge, 6], [a + 1, edge, 6], INK);
                self.dot(self.project([a, edge, 7]), rim);
            }
        }
        self.line([half - 6, -4, 12], [half - 6, 4, 12], INK);
        self.dot(self.project([half - 6, 0, 13]), WHITE);
    }

    fn wheelhouse(&mut self, a: i32, z: i32, tug: bool) {
        let walls = if tug { BRASS } else { WHITE };
        self.cabin([a - 7, -8, z], [14, 16, 8], walls, WHITE);
        self.cabin([a - 6, -9, z + 8], [12, 18, 6], INK, WHITE);
        let front = if self.sin > 0.0 { a + 6 } else { a - 6 };
        let edge = if self.cos > 0.0 { 9 } else { -9 };
        for h in [z + 4, z + 10] {
            let pane = if self.night {
                LAMP
            } else if h == z + 4 {
                INK
            } else {
                ICE
            };
            for b in [-7, -3, 1, 5] {
                for j in 0..2 {
                    self.line([front, b + j, h], [front, b + j, h + 2], pane);
                }
            }
            for x in [-4, 0, 4] {
                self.line([a + x, edge, h], [a + x, edge, h + 2], pane);
                self.line(
                    [a + x + 1, edge, h],
                    [a + x + 1, edge, h + 2],
                    if self.night { BRASS } else { GLASS },
                );
            }
        }
        self.line([a - 6, edge, z + 13], [a + 6, edge, z + 13], WHITE);
        self.line([a, -9, z + 14], [a, 9, z + 14], RED);
        if self.night {
            self.line([a - 5, edge, z + 13], [a + 5, edge, z + 13], LAMP);
        }
        for (side, color) in [(-10, PORT), (10, GREEN)] {
            let [x, y] = self.project([a, side, z + 10]);
            self.stroke([x - 1, y], [x + 1, y], INK);
            self.dot([x, y], color);
        }
        let [x, y] = self.project([a, 0, z + 14]);
        self.stroke([x, y], [x, y - 13], INK);
        self.stroke([x + 1, y], [x + 1, y - 10], SHADE);
        self.stroke([x - 4, y - 5], [x + 4, y - 5], INK);
        let sweep = ((self.tick % 24) as f32 * PI / 12.0).cos();
        let span = (sweep * 4.0).round() as i32;
        self.stroke([x - span, y - 6], [x + span, y - 6], WHITE);
        self.dot([x, y - 13], if self.tick % 16 < 3 { LAMP } else { PORT });
        for i in 1..=10 {
            let wave = [0, 0, 1, 1, 0, 0, -1, -1][(self.tick + i) % 8];
            let height = y - 12 + wave;
            self.stroke(
                [x + i as i32, height],
                [x + i as i32, height + 4 - i as i32 / 3],
                if i < 3 { WHITE } else { RED },
            );
        }
    }

    fn funnel(&mut self, a: i32, b: i32, z: i32, throttle: i32) {
        self.cabin([a - 3, b - 3, z], [6, 6, 10], RED, INK);
        self.cabin([a - 3, b - 3, z + 6], [6, 6, 2], WHITE, WHITE);
        self.cabin([a - 3, b - 3, z + 9], [6, 6, 2], STEEL, INK);
        if throttle == 0 {
            return;
        }
        let [x, y] = self.project([a, b, z + 11]);
        for delay in [0, 7, 14] {
            let age = ((self.tick + delay) % 21) as i32;
            let px = x + age / 2 - (self.cos * (age * throttle) as f32 / 5.0) as i32;
            let py = y - 2 - age * 2 / 3 - (self.sin * (age * throttle) as f32 / 9.0) as i32;
            let radius = 1 + age / 6;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx * dx + dy * dy <= radius * radius
                        && (age < 10 || (dx + dy) & 1 == 0)
                        && (age < 17 || dx & 1 == 0)
                    {
                        self.dot([px + dx, py + dy], if dy > 0 { SHADE } else { 0xd2d8ce });
                    }
                }
            }
        }
    }

    fn draw(&mut self, vessel: Vessel, half: i32, throttle: i32) {
        self.hull(vessel, half);
        if vessel == Vessel::Tug {
            self.cabin([-18, -6, 11], [14, 12, 4], BRASS, STEEL);
            if self.sin <= 0.0 {
                self.wheelhouse(7, 11, true);
            }
            self.funnel(-11, 0, 15, throttle);
            if self.sin > 0.0 {
                self.wheelhouse(7, 11, true);
            }
            return;
        }
        let unloader = vessel == Vessel::Unloader;
        let hatch = if unloader { 0x51a6a2 } else { 0xec985c };
        for i in 0..if unloader { 7 } else { 6 } {
            let x = -27
                + 9 * if self.sin > 0.0 {
                    i
                } else {
                    5 - i + i32::from(unloader)
                };
            self.cabin([x, -8, 11], [7, 16, 2], STEEL, hatch);
            self.line([x + 2, -7, 13], [x + 2, 7, 13], WHITE);
            self.line(
                [x + 5, -7, 13],
                [x + 5, 7, 13],
                if unloader { GLASS } else { 0x963a30 },
            );
        }
        if unloader {
            // Raised self-unloading conveyor with triangular truss and cables.
            for a in [-23, -13] {
                self.line([a, 0, 13], [-18, 0, 32], INK);
            }
            self.line([-18, 0, 32], [29, 0, 23], INK);
            for i in 0..10 {
                let a = -25 + i * 6;
                self.line([a, 0, 18], [a + 3, 0, 23], STEEL);
                self.line([a + 3, 0, 23], [a + 6, 0, 18], STEEL);
            }
            for (z, color) in [(18, INK), (19, BRASS), (23, INK), (24, WHITE)] {
                self.line([-25, 0, z], [35, 0, z], color);
            }
            self.cabin([33, -2, 14], [4, 4, 10], BRASS, WHITE);
        } else if self.sin <= 0.0 {
            self.wheelhouse(35, 11, false);
        }
        self.cabin([-47, -9, 11], [18, 18, 7], WHITE, WHITE);
        let window = if self.night { LAMP } else { INK };
        for x in [-44, -40, -36, -32] {
            let edge = if self.cos > 0.0 { 9 } else { -9 };
            self.line([x, edge, 13], [x, edge, 15], window);
            self.line([x + 1, edge, 13], [x + 1, edge, 15], window);
        }
        for b in [-6, -2, 2, 6] {
            self.line([-47, b, 13], [-47, b, 15], window);
        }
        if unloader {
            self.wheelhouse(-34, 18, false);
            self.funnel(-44, 0, 18, throttle);
        } else {
            self.funnel(-34, -3, 18, throttle);
            self.funnel(-42, 3, 18, throttle);
            if self.sin > 0.0 {
                self.wheelhouse(35, 11, false);
            }
        }
    }
}

impl Ship {
    fn half_length(&self) -> i32 {
        if self.vessel == Vessel::Tug { 23 } else { 50 }
    }

    pub(super) fn bow_reach(&self) -> f32 {
        self.half_length() as f32 * 0.66 * (-self.bearing.sin()).max(0.0)
    }

    pub(super) fn paint(
        &self,
        pixels: &mut Vec<u32>,
        night: bool,
        tick: usize,
        mut put: impl FnMut(i32, i32, u32, u8),
    ) {
        pixels.resize(SIDE * SIDE, 0);
        pixels.fill(0);
        let (sin, cos) = self.bearing.sin_cos();
        let mut d = Drawing {
            pixels,
            sin,
            cos,
            night,
            tick,
        };
        let half = self.half_length();
        d.draw(self.vessel, half, self.throttle);

        // A feather of displaced water runs back along each side. The two
        // stern trails spread and break up as the throttle comes off.
        let speed = self.throttle.abs();
        let sign = self.throttle.signum();
        let foam = if night { 0x78bde0 } else { 0xe6ffff };
        if speed != 0 {
            for side in [-1, 1] {
                for i in 0..=half * 2 + speed * 5 {
                    let ripple = (i + 32 - (tick % 16) as i32 * 2).rem_euclid(16);
                    let trail = (i - half * 2).max(0);
                    let width = 4 + i.min(10) + trail / 3 + ripple / 6;
                    let [x, y] = d.project([(half - i) * sign, side * width, 0]);
                    let strength = (speed * 43 - trail * 7).max(0) as u8;
                    if ripple < 11 || i < 14 {
                        put(x, y, foam, strength);
                        put(x, y + 1, 0x78deee, strength / 2);
                    }
                    if i < 12 || (trail > 0 && ripple < 6) {
                        let [u, v] =
                            d.project([(half - i) * sign, side * (width - 3 - ripple / 4), 0]);
                        put(u, v, foam, strength);
                    }
                    if trail > 0 {
                        let [u, v] =
                            d.project([(half - i) * sign, side * (2 + ripple % 4 + trail / 5), 0]);
                        put(u, v, foam, strength);
                    }
                }
            }
        }

        // Reflect each column in its own waterline. Compress the superstructure
        // into horizontal bands, and let the lamps carry farthest after dark.
        for col in 0..SIDE {
            let x = col as i32 - MID;
            let Some(bottom) = (0..SIDE).rev().find(|&row| d.pixels[row * SIDE + col] != 0) else {
                continue;
            };
            let y = bottom as i32 - MID;
            put(x, y + 1, INK, 165);
            for i in 1..=16 {
                let phase = (tick / 2 + i * 3 + col / 10) % 8;
                let shift = [0, 1, 1, 2, 0, -1, -2, -1][phase];
                let Some(row) = bottom.checked_sub(i * 2) else {
                    break;
                };
                let color = d.pixels[row * SIDE + col];
                if color != 0 && phase != 4 {
                    let light = night && matches!(color, LAMP | GREEN | PORT);
                    put(
                        x + shift,
                        y + i as i32 + 1,
                        color,
                        if light { 196 } else { 111 - 6 * i as u8 },
                    );
                }
            }
        }
        for (row, line) in d.pixels.chunks_exact(SIDE).enumerate() {
            for (col, &color) in line.iter().enumerate() {
                if color != 0 {
                    put(col as i32 - MID, row as i32 - MID, color, 255);
                }
            }
        }
    }
}
