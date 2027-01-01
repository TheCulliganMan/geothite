//! Furnish the whole room in map space so wood joints, sunbeams, and woven
//! borders continue through tile boundaries and camera moves.
use std::sync::OnceLock;

use crystal_render_api::rochester_homes::{HOMES, Home, Household};

use super::{BattleTransitionTile, ResolvedRenderSource, blit_room, tileset_collision_tokens};

mod finishing;
mod furnishings;
mod households;
mod textiles;

pub(in super::super) use finishing::finish_home;

fn matches_room(source: &ResolvedRenderSource<'_>, home: &Home) -> bool {
    let columns = home.rows[0].len();
    if source.tileset.tileset_id != home.bank
        || source.width != 2 * columns as i32
        || source.height != 2 * home.rows.len() as i32
        || source.map.blocks.as_slice() != home.blocks
    {
        return false;
    }
    home.blocks.iter().enumerate().all(|(i, &block)| {
        let Some(tokens) = tileset_collision_tokens(source.tileset, block) else {
            return false;
        };
        tokens.len() == 4
            && tokens.iter().enumerate().all(|(q, token)| {
                let x = i % (columns / 2) * 2 + q % 2;
                let y = i / (columns / 2) * 2 + q / 2;
                let expected = match home.rows[y].as_bytes()[x] {
                    b'#' => "WALL",
                    b'.' => "FLOOR",
                    b'E' => "WARP_CARPET_DOWN",
                    b'S' => "MART_SHELF",
                    b'B' => "BOOKSHELF",
                    b'M' => "TOWN_MAP",
                    b'W' => "WINDOW",
                    b'T' => "TV",
                    b'R' => "RADIO",
                    _ => return false,
                };
                token == expected
            })
    })
}

pub(crate) fn layout(source: &ResolvedRenderSource<'_>) -> Option<(usize, &'static Home)> {
    HOMES
        .iter()
        .enumerate()
        .find(|(_, h)| source.map.map_name == h.map && matches_room(source, h))
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) -> bool {
    static ROOMS: [OnceLock<Room>; HOMES.len()] = [const { OnceLock::new() }; HOMES.len()];
    let Some((idx, home)) = layout(source) else {
        return false;
    };
    let room = ROOMS[idx].get_or_init(|| Room::draw(home));
    blit_room(source, col, row, &room.pixels, data, tiles);
    true
}

const INK: u32 = 0x281e39;
const WALNUT: u32 = 0x613344;
const OAK: u32 = 0x995047;
const COPPER: u32 = 0xca774e;
const HONEY: u32 = 0xf6ae66;
const WHEAT: u32 = 0xffda91;
const CREAM: u32 = 0xfff1c1;
const WHITE: u32 = 0xfffdf0;
const PINE: u32 = 0x16515c;
const LEAF: u32 = 0x309675;
const LIME: u32 = 0x9ed664;
const ROSE: u32 = 0xab2a4d;
const RED: u32 = 0xf64d4e;
const PINK: u32 = 0xff9380;
const SUN: u32 = 0xffbd39;
const STEEL: u32 = 0x50557a;
const SKY: u32 = 0x6ccbe1;
const ICE: u32 = 0xc4f6ec;

struct Room {
    pixels: Vec<[u8; 3]>,
    width: i32,
    // Shadow, middle tone, light and binding of the house fabrics.
    cloth: [u32; 4],
}

impl Room {
    fn draw(home: &Home) -> Self {
        let width = home.rows[0].len() as i32 * 16;
        let cloth = match home.household {
            Household::Clerk => [0x204354, 0x1e7875, 0x48b499, 0xffe5a0],
            Household::Patient => [0x42365e, 0x7960a0, 0xba91d1, 0xffdfc3],
            Household::Bike => [0x203857, 0x2a5481, 0x4887ae, 0xf7b955],
            Household::Camera => [0x522444, 0x9e3552, 0xe86664, 0xfac47b],
            Household::Tea => [0x6d3240, 0xb7503a, 0xf38847, 0xffdf92],
        };
        let mut room = Room {
            pixels: vec![[0; 3]; width as usize * 128],
            width,
            cloth,
        };
        room.interior(home);
        match home.household {
            Household::Clerk => room.kitchen(),
            Household::Patient => room.recovery(),
            Household::Bike => room.workshop(),
            Household::Camera => room.studio(),
            Household::Tea => room.tearoom(),
        }
        room
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        for row in y..y + h {
            let start = (row * self.width + x) as usize;
            self.pixels[start..start + w as usize].fill([r, g, b]);
        }
    }

    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, line: u32, face: u32) {
        self.fill(x, y, w, h, line);
        self.fill(x + 1, y + 1, w - 2, h - 2, face);
    }

    fn dot(&mut self, x: i32, y: i32, color: u32) {
        self.fill(x, y, 1, 1, color);
    }

    fn line(&mut self, x: i32, y: i32, end_x: i32, end_y: i32, color: u32) {
        let n = (end_x - x).abs().max((end_y - y).abs()).max(1);
        for i in 0..=n {
            self.dot(x + (end_x - x) * i / n, y + (end_y - y) * i / n, color);
        }
    }

    fn disk(&mut self, x: i32, y: i32, radius: i32, color: u32) {
        for dy in -radius..=radius {
            let dx = (radius * (radius + 1) - dy * dy).isqrt();
            self.fill(x - dx, y + dy, 2 * dx + 1, 1, color);
        }
    }

    fn tint(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: u16) {
        let rgb = color.to_be_bytes();
        // A shadow can run off the bottom of a bedside or entry cabinet.
        let height = self.pixels.len() as i32 / self.width;
        for row in y.max(0)..(y + h).min(height) {
            let start = (row * self.width + x.max(0)) as usize;
            let end = (row * self.width + (x + w).min(self.width)) as usize;
            for px in &mut self.pixels[start..end] {
                for (channel, &to) in px.iter_mut().zip(&rgb[1..]) {
                    *channel =
                        ((u16::from(*channel) * (16 - alpha) + u16::from(to) * alpha) / 16) as u8;
                }
            }
        }
    }
}
