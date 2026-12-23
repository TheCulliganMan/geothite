//! The ICE stations and the Lode intake share a steelwork vocabulary.
//! Draw in map pixels, keyed to the live blocks so opening a door or
//! restoring a saved pump state also changes its picture.

mod equipment;
mod headquarters;
mod intake;
mod service;
mod structure;

use std::sync::{Arc, Mutex};

use super::{ResolvedRenderSource, Tile};
use crate::bevy_shell::tileset_collision_tokens;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    Dispatch,
    Cargo,
    Operations,
    Records,
    Maintenance,
    Transfer,
    Relay,
    Intake,
}

impl Room {
    fn identify(source: &ResolvedRenderSource<'_>) -> Option<Self> {
        let map = source.map;
        let attr = &map.attributes;
        match (
            map.map_name.as_str(),
            attr.tileset_name.as_str(),
            attr.width,
            attr.height,
        ) {
            ("MnMinneapolisDispatchOffice", "mn_northstar_holding", 10, 8) => Some(Self::Dispatch),
            ("MnIceCargoBasement", "underground", 15, 12) => Some(Self::Cargo),
            ("MnIceOperations", "mn_ice_headquarters", 16, 12) => Some(Self::Operations),
            ("MnIceRecords", "mn_ice_headquarters", 16, 12) => Some(Self::Records),
            ("MnIceMaintenance", "mn_ice_headquarters", 16, 12) => Some(Self::Maintenance),
            ("MnIceTransfer", "mn_ice_headquarters", 16, 12) => Some(Self::Transfer),
            ("MnIceRelayFloor", "facility", 13, 10) => Some(Self::Relay),
            ("MnBoundaryIntake", "mn_verdigrim_intake", 16, 12) => Some(Self::Intake),
            _ => None,
        }
    }
}

struct Drawing {
    room: Room,
    blocks: Vec<u16>,
    tiles: Arc<[Tile]>,
}

// These interiors have no seamless neighbours. Retain one floor, including
// its exact lock states, across scrolling. The compositor owns day/night ink.
pub(super) fn tiles(source: &ResolvedRenderSource<'_>) -> Option<Arc<[Tile]>> {
    static LAST: Mutex<Option<Drawing>> = Mutex::new(None);
    let room = Room::identify(source)?;
    let mut last = LAST.lock().ok()?;
    let map = source.map;
    if let Some(drawing) = &*last
        && drawing.room == room
        && drawing.blocks[..] == map.blocks[..]
    {
        return Some(Arc::clone(&drawing.tiles));
    }
    let width = i32::from(map.attributes.width) * 2;
    let height = i32::from(map.attributes.height) * 2;
    let mut cells = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            let id = *map.blocks.get((y / 2 * (width / 2) + x / 2) as usize)?;
            let token =
                tileset_collision_tokens(source.tileset, id)?.get((y % 2 * 2 + x % 2) as usize)?;
            cells.push((id, token.as_str()));
        }
    }
    let cols = width * 2;
    let mut art = Plan {
        room,
        width,
        height,
        cells,
        tiles: (0..cols * height * 2)
            .map(|i| Tile {
                x: i % cols,
                y: i / cols,
                pixels: [[0; 4]; 64],
                guard: None,
            })
            .collect(),
    };
    art.deck();
    if room == Room::Intake {
        art.intake();
    } else {
        art.headquarters();
    }
    art.shade();
    art.access();
    let tiles = Arc::from(art.tiles);
    *last = Some(Drawing {
        room,
        blocks: map.blocks.to_vec(),
        tiles: Arc::clone(&tiles),
    });
    Some(tiles)
}

struct Plan<'a> {
    room: Room,
    width: i32,
    height: i32,
    cells: Vec<(u16, &'a str)>,
    tiles: Vec<Tile>,
}

type Color = u32;
const INK: Color = 0x10182c;
const DARK: Color = 0x202e4a;
const IRON: Color = 0x374968;
const SLATE: Color = 0x546f8b;
const BLUE: Color = 0x7395aa;
const STEEL: Color = 0x9cbcc8;
const LIGHT: Color = 0xc7e1df;
const WHITE: Color = 0xf0fff2;
const TEAL: Color = 0x127088;
const ICE: Color = 0x3bcdd3;
const MINT: Color = 0x9ffff1;
const RED: Color = 0xc23150;
const CORAL: Color = 0xff6c58;
const RUST: Color = 0x974839;
const AMBER: Color = 0xf39846;
const GOLD: Color = 0xffda74;
const GREEN: Color = 0x66ef9c;

impl Plan<'_> {
    fn cell(&self, x: i32, y: i32) -> (u16, &str) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return (0, "WALL");
        }
        self.cells[(y * self.width + x) as usize]
    }

    fn solid(&self, x: i32, y: i32) -> bool {
        matches!(self.cell(x, y).1, "WALL" | "BOOKSHELF" | "COUNTER")
    }

    fn dot(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width * 16 || y >= self.height * 16 {
            return;
        }
        let tile = &mut self.tiles[(y / 8 * self.width * 2 + x / 8) as usize];
        tile.pixels[(y % 8 * 8 + x % 8) as usize] =
            [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255];
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for v in y..y + h {
            for u in x..x + w {
                self.dot(u, v, color);
            }
        }
    }

    fn bevel(&mut self, x: i32, y: i32, w: i32, h: i32, [top, face, low]: [Color; 3]) {
        self.rect(x, y, w, h, INK);
        self.rect(x + 1, y + 1, w - 2, h - 2, low);
        self.rect(x + 1, y + 1, w - 3, h - 3, top);
        self.rect(x + 2, y + 2, w - 4, h - 4, face);
    }

    fn disc(&mut self, x: i32, y: i32, r: i32, color: Color) {
        for v in -r..=r {
            for u in -r..=r {
                if u * u + v * v <= r * r + r / 2 {
                    self.dot(x + u, y + v, color);
                }
            }
        }
    }

    fn stripes(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.rect(x, y, w, h, INK);
        for v in 1..h - 1 {
            for u in 0..w {
                if (u + v) % 8 < 4 {
                    self.dot(x + u, y + v, color);
                }
            }
        }
    }
}
