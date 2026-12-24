//! Trunk-free boughs over the only opening in a trail glade. The little
//! notch and the fallen needles leave a clue even with the player behind it.

use super::super::RuntimeShellSnapshot;
use super::scenery::{Field, Point, Window};
use super::seasonal_palette;
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

const BRANCHES: [&str; 19] = [
    ".....0000.......00......",
    "...00344300...003300....",
    "..03443322300034423300..",
    ".0323332134334232233430.",
    "033221214433233213323230",
    "332114333233211232133123",
    "223323213321032113221332",
    "013212213110012321122110",
    ".010112310..00121201100.",
    "..0233210....00332200...",
    ".0343210......01343210..",
    "03222120.......012332210",
    "21102310........01121011",
    "10.0110..........010..00",
    "....00............0.....",
    "......5.................",
    ".....55.........2.......",
    "............5..22.......",
    "...........55...........",
];

pub(in crate::bevy_shell) struct Canopy {
    window: Window,
    anchor: Point,
    palette: [u32; 6],
}

impl Canopy {
    pub(in crate::bevy_shell) fn new(
        snapshot: &RuntimeShellSnapshot,
        map: &RuntimeMapCatalogSnapshot,
        tileset: &RuntimeTilesetCatalogSnapshot,
        start: [i16; 2],
        time: &str,
    ) -> Option<Self> {
        let zone = snapshot.encounters.wild.get(&map.map_name)?.zones.iter()
            .find(|z| z.id.starts_with("MN_GLADE_"))?;
        let window = Window::new(start, time);
        let (x, y) = (i32::from(zone.min_x), i32::from(zone.min_y));
        if !window.sees([x * 16 - 20, y * 16 - 20], 72, 72) {
            return None;
        }
        // The compiler leaves exactly one adjacent native floor square.
        // Derive it from the installed zone instead of duplicating map data.
        let field = Field { map, tileset };
        let [u, v] = [
            [x - 1, y], [x - 1, y + 1], [x + 2, y], [x + 2, y + 1],
            [x, y - 1], [x + 1, y - 1], [x, y + 2], [x + 1, y + 2],
        ].into_iter().find(|&[u, v]| field.cell(u, v) == Some("FLOOR"))?;
        let palette = if seasonal_palette::snow_at(&map.map_name, &tileset.tileset_id, u, v) {
            [0x203958, 0x325575, 0x6088a3, 0xb3dcf1, 0xfaffff, 0x6f9bad]
        } else {
            [0x153e38, 0x20604b, 0x368056, 0x69aa66, 0xb2d574, 0xb8833b]
        };
        Some(Self { window, anchor: [u * 16 - 4, v * 16 - 3], palette })
    }

    pub(in crate::bevy_shell) fn paint(&self, data: &mut [u8]) {
        let [x, y] = self.anchor;
        for (dy, row) in BRANCHES.iter().enumerate() {
            for (dx, ink) in row.bytes().enumerate() {
                if ink == b'.' {
                    continue;
                }
                let Some(offset) = self.window.offset(x + dx as i32, y + dy as i32) else {
                    continue;
                };
                let [_, r, g, b] = self.window.tint(self.palette[usize::from(ink - b'0')]).to_be_bytes();
                data[offset..offset + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
}
