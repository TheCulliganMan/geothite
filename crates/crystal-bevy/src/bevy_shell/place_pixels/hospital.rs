//! Rochester's ground-floor rehabilitation ward, in native map pixels.
//! Verify every service island, aisle and exit before replacing the donor art.
use std::sync::OnceLock;

use super::{BattleTransitionTile, ResolvedRenderSource, tileset_collision_tokens};

mod equipment;

const WIDTH: usize = 288;
const HEIGHT: usize = 224;
const INK: u32 = 0x302642;
const DEEP: u32 = 0x29405b;
const TEAL: u32 = 0x246478;
const JADE: u32 = 0x339c9e;
const SEA: u32 = 0x73d6bd;
const MINT: u32 = 0xb7efda;
const PEARL: u32 = 0xfff9e4;
const PAPER: u32 = 0xffffff;
const SAND: u32 = 0xffda9f;
const OAK: u32 = 0xbb7855;
const RUSSET: u32 = 0x764050;
const WINE: u32 = 0x932747;
const RED: u32 = 0xe54751;
const CORAL: u32 = 0xff8370;
const GOLD: u32 = 0xffc14e;
const SHADE: u32 = 0x978894;
const STEEL: u32 = 0x647391;
const SILVER: u32 = 0xa2bbcb;
const MILK: u32 = 0xe4f3f2;

fn matches_plan(source: &ResolvedRenderSource<'_>) -> bool {
    if source.map.map_name != "MnRochesterMobilityLab"
        || (source.width, source.height) != (36, 28)
        || source.map.blocks.len() != 63
    {
        return false;
    }
    source.map.blocks.iter().enumerate().all(|(i, &block)| {
        let Some(cells) = tileset_collision_tokens(source.tileset, block) else {
            return false;
        };
        cells.len() == 4
            && cells.iter().enumerate().all(|(q, token)| {
                let x = 2 * (i % 9) + q % 2;
                let y = 2 * (i / 9) + q / 2;
                let expected = match (x, y) {
                    (8..=9, 13) => "WARP_CARPET_DOWN",
                    (8..=9, 12) => "FLOOR",
                    (0 | 17, _)
                    | (_, 0..=1 | 12..=13)
                    | (2..=7 | 10..=13, 2..=3)
                    | (2..=5 | 12..=15, 6..=7)
                    | (2..=3 | 14..=15, 10..=11) => "WALL",
                    _ => "FLOOR",
                };
                token == expected
            })
    })
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) -> bool {
    if !matches_plan(source) {
        return false;
    }
    static WARD: OnceLock<Ward> = OnceLock::new();
    let ward = WARD.get_or_init(Ward::draw);
    super::blit_room(source, col, row, &ward.0, data, tiles);
    true
}

struct Ward(Vec<[u8; 3]>);

impl Ward {
    fn draw() -> Self {
        let mut room = Self(vec![[0; 3]; WIDTH * HEIGHT]);
        room.floor();
        room.walls();
        room.exam_bay();
        room.telemetry();
        room.treadmill();
        room.weights();
        room.carts();
        room.reception();
        room
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        for row in y..y + h {
            let start = row as usize * WIDTH + x as usize;
            self.0[start..start + w as usize].fill([r, g, b]);
        }
    }

    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, edge: u32, face: u32) {
        self.fill(x, y, w, h, edge);
        self.fill(x + 1, y + 1, w - 2, h - 2, face);
    }

    fn bands(&mut self, x: i32, y: i32, w: i32, colors: &[u32]) {
        for (i, &ink) in colors.iter().enumerate() {
            self.fill(x, y + i as i32, w, 1, ink);
        }
    }

    fn disc(&mut self, x: i32, y: i32, r: i32, color: u32) {
        for dy in -r..=r {
            let dx = (r * r + r / 2 - dy * dy).isqrt();
            self.fill(x - dx, y + dy, dx * 2 + 1, 1, color);
        }
    }

    fn cross(&mut self, x: i32, y: i32, t: i32, color: u32) {
        self.fill(x - t, y - 3 * t, 2 * t, 6 * t, color);
        self.fill(x - 3 * t, y - t, 6 * t, 2 * t, color);
    }

    fn floor(&mut self) {
        for y in 2..13 {
            for x in 1..17 {
                let (a, b) = (16 * x, 16 * y);
                self.fill(a, b, 16, 16, 0xe1c6b2);
                self.fill(
                    a,
                    b,
                    15,
                    15,
                    if (x + y) % 2 == 0 { 0xfff1d6 } else { 0xf9e4c6 },
                );
                self.fill(a, b, 15, 1, PEARL);
                self.fill(a, b + 1, 1, 12, 0xfff5de);
                self.fill(a + 14, b + 14, 2, 2, 0xcdab9e);
            }
        }
        // Two slip-resistant exercise lanes. The inlaid ticks are a ruler
        // for the therapist, with a wider landing in front of each machine.
        for x in [32, 192] {
            for (y, h) in [(64, 32), (128, 32)] {
                self.panel(x, y, 64, h, TEAL, SEA);
                self.panel(x + 2, y + 2, 60, h - 4, MILK, 0x8dd6cb);
                for dx in (6..60).step_by(4) {
                    let n = if dx % 16 == 6 { 5 } else { 2 };
                    self.fill(x + dx, y + h - 3 - n, 1, n, TEAL);
                    self.fill(x + dx, y + 3, 1, n, PEARL);
                }
                for dx in [12, 32, 52] {
                    self.paw(x + dx, y + 16, if dx == 32 { PEARL } else { JADE });
                }
            }
        }
        for (x, w) in [(18, 252), (114, 60)] {
            self.fill(x, 32, 2, 160, 0xe4b391);
            self.fill(x + w - 2, 32, 2, 160, 0xe4b391);
        }
        // Terrazzo recovery emblem, set in the central aisle.
        let (cx, cy) = (143, 121);
        for (r, ink) in [
            (27, 0xcb9481),
            (26, SAND),
            (24, 0xd88976),
            (22, PEARL),
            (18, 0x906078),
            (16, MILK),
        ] {
            self.disc(cx, cy, r, ink);
        }
        for j in -16i32..0 {
            let w = (264 - j * j).isqrt();
            self.fill(
                cx - w,
                cy + j,
                2 * w + 1,
                1,
                if j < -10 { 0xff9d82 } else { 0xf27970 },
            );
        }
        self.fill(cx - 17, cy - 1, 35, 3, 0x906078);
        self.disc(cx, cy, 7, 0x906078);
        self.disc(cx, cy, 5, PEARL);
        self.cross(cx, cy, 1, RED);
        for (x, y) in [(119, 121), (167, 121), (143, 97), (143, 145)] {
            self.disc(x, y, 2, PEARL);
        }
        // Keep the whole two-square exit carpet visible.
        self.panel(128, 183, 32, 41, WINE, RED);
        for x in [130, 156] {
            self.fill(x, 185, 2, 39, CORAL);
            self.fill(x, 186, 1, 38, GOLD);
        }
        self.bands(130, 185, 28, &[GOLD, CORAL]);
        for j in 0..5 {
            self.fill(137 + j, 212 + j, 14 - 2 * j, 1, PEARL);
        }
    }

    fn paw(&mut self, x: i32, y: i32, ink: u32) {
        self.disc(x, y + 2, 2, ink);
        self.fill(x - 3, y + 2, 7, 2, ink);
        for (dx, dy) in [(-4, -1), (0, -3), (4, -1)] {
            self.disc(x + dx, y + dy, 1, ink);
        }
    }

    fn walls(&mut self) {
        self.panel(0, 0, 288, 32, INK, SAND);
        for x in (1..285).step_by(8) {
            self.fill(x, 1, 7, 30, PEARL);
            self.fill(x + 1, 1, 1, 30, PAPER);
        }
        self.bands(1, 1, 286, &[WINE, RED, CORAL, WINE, OAK]);
        self.bands(1, 23, 286, &[OAK, SAND, PEARL, SEA, JADE, TEAL, DEEP, INK]);
        for x in [0, 272] {
            self.panel(x, 0, 16, 224, INK, TEAL);
            self.fill(x + 2, 1, 12, 222, SILVER);
            for y in (1..220).step_by(16) {
                self.bands(
                    x + 2,
                    y,
                    12,
                    &[PEARL, MILK, MILK, MILK, SEA, JADE, TEAL, DEEP],
                );
                self.fill(x + 3, y + 8, 10, 7, MINT);
            }
            self.fill(x + 5, 1, 5, 222, DEEP);
            self.fill(x + 6, 1, 3, 222, RED);
            self.fill(x + 6, 1, 1, 222, CORAL);
        }
        for x in [31, 162] {
            self.panel(x, 5, 56, 23, RUSSET, OAK);
            self.panel(x + 2, 6, 52, 19, DEEP, 0x63b5da);
            for i in 0..4 {
                let left = x + 3 + i * 13;
                self.fill(left, 14, 11, 8, 0xace6e6);
                for j in 0..6 {
                    self.fill(left + 1 + j, 8 + j, 2, 1, MILK);
                    self.fill(left + 7 - j, 19 + j / 2, 4, 2, JADE);
                }
                self.fill(left + 10, 7, 2, 17, DEEP);
                self.fill(left + 10, 7, 1, 17, PEARL);
            }
            self.bands(x - 1, 24, 58, &[DEEP, PEARL, SAND, RUSSET]);
            for a in [x - 3, x + 51] {
                for j in 0..20 {
                    let w = 4 + (j - 13i32).abs() / 2;
                    self.fill(a, 6 + j, w, 1, WINE);
                    self.fill(a + 1, 6 + j, w - 2, 1, RED);
                    self.fill(a + 2, 6 + j, 1, 1, CORAL);
                }
                self.fill(a, 18, 5, 2, GOLD);
            }
        }
        self.panel(103, 8, 54, 16, RUSSET, OAK);
        self.panel(104, 9, 52, 14, GOLD, DEEP);
        for x in [110, 148] {
            self.paw(x, 16, SEA);
        }
        self.disc(130, 16, 13, INK);
        self.disc(130, 16, 12, GOLD);
        self.disc(130, 16, 11, WINE);
        self.disc(130, 15, 10, RED);
        self.cross(130, 15, 2, PAPER);
        self.staff_stairs();
    }

    fn staff_stairs(&mut self) {
        // The staff opening is part of the solid north wall. A short red
        // cord marks it as closed, leaving the service aisle untouched.
        self.panel(238, 10, 20, 21, DEEP, PEARL);
        for (y, row) in super::stairs::closed_steps(true).iter().enumerate() {
            let start = (12 + y) * WIDTH + 240;
            self.0[start..start + row.len()].copy_from_slice(row);
        }
        for i in -8i32..=8 {
            self.bands(248 + i, 26 - i.abs() / 4, 1, &[RED, WINE]);
        }
        for x in [239, 256] {
            self.panel(x - 1, 24, 3, 7, INK, GOLD);
            self.disc(x, 23, 2, INK);
            self.disc(x, 23, 1, GOLD);
        }
    }
}
