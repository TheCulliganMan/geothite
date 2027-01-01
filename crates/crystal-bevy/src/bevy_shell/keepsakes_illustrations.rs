//! Full-bleed, opaque story paintings at the game's native pixel pitch.
//! The staging is fixed. Seeds place brush marks, never game objects.
#[path = "keepsakes_illustrations/afterglow.rs"]
mod afterglow;
#[path = "keepsakes_illustrations/arrival.rs"]
mod arrival;
#[path = "keepsakes_illustrations/branches.rs"]
mod branches;
#[path = "keepsakes_illustrations/evidence.rs"]
mod evidence;
#[path = "keepsakes_illustrations/fair.rs"]
mod fair;
#[path = "keepsakes_illustrations/guardian.rs"]
mod guardian;
#[path = "keepsakes_illustrations/home.rs"]
mod home;
#[path = "keepsakes_illustrations/partners.rs"]
mod partners;
#[path = "keepsakes_illustrations/roads.rs"]
mod roads;
#[path = "keepsakes_illustrations/shoreline.rs"]
mod shoreline;

#[path = "keepsakes_illustrations/speakers.rs"]
mod speakers;
#[path = "keepsakes_illustrations/towns.rs"]
mod towns;

pub(super) use arrival::arrival;

#[cfg(feature = "voxel-view")]
pub(super) fn kitchen() -> Vec<u8> {
    let mut frame = Canvas(vec![0; 160 * 96 * 4]);
    frame.counter();
    frame.0
}

pub(super) fn mother(skin: [u32; 3]) -> Vec<u8> {
    let mut frame = Canvas(vec![0; 160 * 96 * 4]);
    frame.mother(skin);
    frame.0
}

pub(super) fn station() -> Vec<u8> {
    let mut frame = Canvas(vec![0; 160 * 96 * 4]);
    frame.station();
    frame.oval(80, 77, 24, 4, PLUM);
    frame.0
}

const NIGHT: u32 = 0x15172e;
const INK: u32 = 0x282342;
const PLUM: u32 = 0x503354;
const RUST: u32 = 0xa34443;
const RED: u32 = 0xe75944;
const CORAL: u32 = 0xff9262;
const GOLD: u32 = 0xffbd58;
const LEMON: u32 = 0xffea91;
const LIGHT: u32 = 0xfff8d1;
const SNOW: u32 = 0xdcfff2;
const ICE: u32 = 0x8ce4da;
const WAVE: u32 = 0x37a9b8;
const TEAL: u32 = 0x226180;
const BLUE: u32 = 0x333863;

/// Returns a 160 by 96 illustration in row-major RGBA8, or a plain night
/// background when the scene is unknown. Each pixel has full opacity.
pub(super) fn render(scene: usize) -> Vec<u8> {
    let mut frame = Canvas(vec![0; 160 * 96 * 4]);
    match scene {
        0 => frame.doorway(),
        1 => frame.partners(),
        2 => frame.nest(),
        3 => frame.case(),
        4 => frame.pump(),
        5 => frame.train(),
        6 => frame.lantern(),
        7 => frame.ashore(),
        8 => frame.ladder(),
        9 => frame.intake(),
        10 => frame.free(),
        11 => frame.supper(),
        12 => frame.ledger(),
        13 => frame.phone(),
        14 => frame.beacon(),
        15 => frame.midway(),
        16 => frame.fiddler(),
        17 => frame.encore(),
        18 => frame.roast_corn(),
        19 => frame.blue_ribbon(),
        20 => frame.giant_wheel(),
        21 => frame.timer_photo(),
        22 => frame.show_ring(),
        _ => frame.rect(0, 0, 160, 96, NIGHT),
    }
    frame.0
}

struct Canvas(Vec<u8>);
type Point = (i32, i32);

// A stateless grain field lets foreground objects change without moving the sky.
fn grain(x: i32, y: i32, limit: i32) -> i32 {
    let mut n = (x as u32).wrapping_mul(0xb5297a4d) ^ (y as u32).wrapping_mul(0x68e31da4);
    n = (n ^ (n >> 13)).wrapping_mul(0x1b56c4e9);
    ((n ^ (n >> 15)) % limit as u32) as i32
}
impl Canvas {
    fn show_ring(&mut self) {
        self.rect(0, 0, 160, 96, ICE);
        self.rect(0, 38, 160, 58, GOLD);
        for i in 0..20 {
            let x = i * 8;
            let ink = if i % 2 == 0 { RED } else { LIGHT };
            self.rect(x, 0, 8, 9, ink);
            self.oval(x + 4, 9, 4, 3, ink);
            let y = 31 - grain(x, 11, 9);
            self.rect(x, y, 8, 38 - y, [PLUM, TEAL, RED][i as usize % 3]);
            self.oval(x + 4, y - 4, 3, 4, RUST);
            self.rect(x + 2, y - 5, 5, 4, CORAL);
        }
        for y in [36, 44] {
            self.rect(0, y, 160, 4, RUST);
            self.rect(0, y, 160, 2, LIGHT);
        }
        self.oval(80, 84, 56, 7, RUST);
        self.rect(39, 70, 82, 16, TEAL);
        self.rect(38, 68, 84, 4, LIGHT);
        self.rect(79, 75, 3, 8, LEMON);
        self.rect(77, 76, 2, 2, LEMON);
        for x in [22, 132] {
            self.shine(x, 53, 6, LIGHT);
            self.shine(x + 6, 61, 2, SNOW);
        }
    }

    fn dot(&mut self, x: i32, y: i32, c: u32) {
        if !(0..160).contains(&x) || !(0..96).contains(&y) {
            return;
        }
        let start = ((y * 160 + x) * 4) as usize;
        self.0[start..start + 4].copy_from_slice(&((c << 8) | 255).to_be_bytes());
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y.max(0)..(y + h).min(96) {
            for i in x.max(0)..(x + w).min(160) {
                self.dot(i, j, c);
            }
        }
    }

    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in -h..=h {
            let dx = ((w * w * (h * h - j * j)) as f64 / (h * h) as f64)
                .sqrt()
                .round() as i32;
            self.rect(x - dx, y + j, dx * 2 + 1, 1, c);
        }
    }

    fn path(&mut self, p: &[Point], c: u32) {
        for edge in p.windows(2) {
            let (x, y) = edge[0];
            let (u, v) = edge[1];
            let n = (x - u).abs().max((y - v).abs()).max(1);
            for j in 0..=n {
                self.dot(
                    (x * (n - j) + u * j + n / 2).div_euclid(n),
                    (y * (n - j) + v * j + n / 2).div_euclid(n),
                    c,
                );
            }
        }
    }

    fn shape(&mut self, p: &[Point], c: u32) {
        let (Some(&first), Some(&last)) = (p.first(), p.last()) else {
            return;
        };
        let mut cuts = Vec::with_capacity(p.len());
        for y in p.iter().map(|v| v.1).min().unwrap_or(0).max(0)
            ..=p.iter().map(|v| v.1).max().unwrap_or(0).min(95)
        {
            cuts.clear();
            for (&(x, a), &(u, b)) in p.iter().zip(p.iter().cycle().skip(1)) {
                if (a > y) != (b > y) {
                    cuts.push(x + (u - x) * (y - a) / (b - a));
                }
            }
            cuts.sort_unstable();
            for pair in cuts.as_chunks::<2>().0 {
                self.rect(pair[0], y, pair[1] - pair[0] + 1, 1, c);
            }
        }
        self.path(p, c);
        self.path(&[last, first], c);
    }

    fn shine(&mut self, x: i32, y: i32, r: i32, c: u32) {
        self.rect(x - r, y, 2 * r + 1, 1, c);
        self.rect(x, y - r - 1, 1, 2 * r + 3, c);
        self.rect(x - 1, y - 1, 3, 3, c);
    }

    fn pine(&mut self, x: i32, y: i32, h: i32, c: u32) {
        self.rect(x, y - h, 1, h, c);
        let branch = (h / 6).clamp(3, 9);
        for i in 2..h - 2 {
            let tier = (i + branch / 3) % branch;
            let width = (i * 3 / 11 - i * (branch - tier) / (branch * 8)).max(0);
            let left = width + grain(x, i / 2, 2);
            let right = width + grain(i / 2, x, 2);
            self.rect(x - left, y - h + i, left + right + 1, 1, c);
            if tier == branch - 1 && i > 6 {
                self.rect(x - left - 1, y - h + i + 1, 2, 1, c);
                self.rect(x + right, y - h + i + 1, 2, 1, c);
            }
        }
    }

    fn stars(&mut self) {
        for i in 1..78 {
            self.dot(
                grain(i, 7, 160),
                grain(19, i, 48),
                [SNOW, ICE, WAVE][i as usize % 3],
            );
        }
        for (x, y) in [(12, 8), (66, 19), (98, 7), (147, 30)] {
            self.shine(x, y, 2, SNOW);
        }
    }

    // Each horizon is cut from six bands of sky, two ridges, a tree line and water.
    fn lake(&mut self, h: i32, sun: i32, phase: usize) {
        let [a, b, d, e, f, ridge, trees, water, foam] = [
            [
                0x378eb5, 0x64c4cb, ICE, 0xffde97, LIGHT, 0x589397, 0x28617a, WAVE, ICE,
            ],
            [
                BLUE, 0x80547f, 0xd66b7a, CORAL, GOLD, 0x9a5271, PLUM, 0x664371, 0xcb6c78,
            ],
            [
                NIGHT, 0x282b5c, 0x344981, TEAL, WAVE, BLUE, INK, 0x26335d, 0x41688c,
            ],
        ][phase];
        for y in 0..h {
            for x in 0..160 {
                let row = ((y * 10 / h)
                    + (if (x + y) % 2 == 0 && (y * 10) % h > h * 2 / 3 {
                        1
                    } else {
                        0
                    }))
                .min(9);
                self.dot(x, y, [a, a, a, b, b, b, d, d, e, f][row as usize]);
            }
        }
        if phase == 2 {
            self.stars();
        }
        let sy = h - if phase == 2 {
            32
        } else if h >= 60 {
            48
        } else {
            23
        };
        let lit = if phase == 2 { SNOW } else { LIGHT };
        if phase == 2 {
            for j in -12..=12 {
                for i in -12..=12 {
                    if i * i + j * j <= 144 && (i + 5) * (i + 5) + (j + 4) * (j + 4) > 121 {
                        self.dot(sun + i, sy + j, SNOW);
                    }
                }
            }
        } else {
            self.oval(sun, sy, 15, 15, e);
            self.oval(sun, sy, 13, 13, f);
            self.oval(sun, sy, 12, 12, lit);
            self.oval(sun, sy - 1, 10, 10, LIGHT);
        }
        for i in 0..22 {
            let x = grain(i, 42, 170) - 12;
            let y = h - 9 - grain(3, i, 27);
            let c = if phase == 2 {
                d
            } else if y > h - 19 {
                f
            } else {
                e
            };
            if phase == 2 && (x - sun).abs() < 32 && (y - sy).abs() < 13 {
                continue;
            }
            self.rect(x, y, grain(i, 9, 23) + 6, 1, c);
            if i % 2 == 0 {
                self.rect(x + 6, y - 1, grain(i, 4, 12) + 5, 1, c);
            }
        }
        for x in 0..160 {
            let y = h - 11
                + (x as f64 / 14.)
                    .sin()
                    .mul_add(4., (x as f64 / 9.).cos() * 3.) as i32;
            self.rect(x, y + grain(x, 8, 3), 1, 22, ridge);
            let base = h - 2 - ((x - sun).abs() / 19) - grain(x, 9, 3);
            self.rect(x, base, 1, 20, trees);
            if x % 4 == 0 {
                let height = grain(x, 5, 3) + (grain(x, 4, 6) + (x / 12) % 4);
                self.pine(x, base + 3, height + 3, trees);
            }
        }
        self.rect(0, h, 160, 96 - h, water);
        for y in h..96 {
            let w = grain(y, 29, 12) + 3 + (y - h) / 4;
            if y % 4 != 1 {
                self.rect(
                    sun - w + grain(y, 13, 8),
                    y,
                    w * 2 - 4,
                    1,
                    if y % 3 == 1 {
                        lit
                    } else if phase == 2 {
                        WAVE
                    } else {
                        GOLD
                    },
                );
            }
            for i in 0..8 {
                let x = grain(i, y, 165) - 5;
                self.rect(
                    x,
                    y,
                    1 + grain(y, i, 11),
                    1,
                    if (x - sun).abs() < w {
                        lit
                    } else if i % 3 == 2 {
                        trees
                    } else {
                        foam
                    },
                );
            }
        }
    }

    fn aurora(&mut self) {
        // A folded curtain. Keep the stars and the crescent visible through it.
        for x in 0..160 {
            let t = f64::from(x);
            let y = 14 + (6.0 * (t / 21.).sin() + 3.0 * (t / 9.).sin()) as i32;
            let height = 7 + grain(x / 2, 7, 8);
            for dy in 0..height {
                let row = y - dy;
                if row < 0 || self.0[((row * 160 + x) * 4) as usize] > 130 {
                    continue;
                }
                let colors = [ICE, 0x4bcbb5, WAVE, 0x288a9b, TEAL, 0x344981];
                self.dot(x, row, colors[((dy * 6 + x % 2) / height) as usize]);
            }
        }
    }

    fn canoe(&mut self, x: i32, y: i32) {
        self.oval(x, y + 2, 10, 1, INK);
        self.rect(x - 9, y - 2, 19, 3, RED);
        self.rect(x - 12, y - 3, 25, 2, CORAL);
        for tip in [x - 13, x + 11] {
            self.rect(tip, y - 5, 3, 3, CORAL);
            self.rect(tip, y - 5, 3, 1, LIGHT);
        }
        self.rect(x - 2, y - 7, 5, 5, NIGHT);
        self.oval(x, y - 9, 2, 2, NIGHT);
        self.rect(x - 1, y - 11, 4, 1, RED);
        self.path(&[(x + 1, y - 8), (x + 9, y + 1)], LEMON);
        self.rect(x + 7, y - 1, 2, 3, GOLD);
        self.rect(x + 8, y + 2, 5, 1, ICE);
    }

    fn reeds(&mut self, x: i32, y: i32, c: u32) {
        for i in 0..15 {
            let bx = x + grain(i, y, 25) - 12;
            let t = y - grain(x, i, 25) - 7;
            let lean = grain(y, i, 21) - 10;
            self.shape(
                &[
                    (bx, y),
                    (bx + lean / 3, t + 6),
                    (bx + lean, t),
                    (bx + lean / 3 + 2, t + 7),
                    (bx + 3, y),
                ],
                c,
            );
            if i % 4 == 0 {
                self.rect(bx + lean, t - 6, 2, 7, c);
            }
        }
    }
}
