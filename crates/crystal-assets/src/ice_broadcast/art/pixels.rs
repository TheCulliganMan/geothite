//! Draw at native resolution. Each 8px character has one palette and
//! two bitplanes; each 16px quadrant has an independent movement permission.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use super::Files;
use crate::{GameDataSet, TilesetDefinition, native_tile_png};

pub(in crate::ice_broadcast) const WALL: &str = "WALL";
pub(in crate::ice_broadcast) const FLOOR: &str = "FLOOR";
pub(in crate::ice_broadcast) const LADDER: &str = "LADDER";

pub(in crate::ice_broadcast) struct Block {
    pub collision: [&'static str; 4],
    pub ink: [u8; 16],
    pixels: [[u8; 32]; 32],
}

impl Block {
    pub fn solid(ink: u8, shade: u8) -> Self {
        Self {
            collision: [WALL; 4],
            ink: [ink; 16],
            pixels: [[shade; 32]; 32],
        }
    }

    pub fn dot(&mut self, x: usize, y: usize, shade: u8) {
        self.pixels[y][x] = shade;
    }

    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, shade: u8) {
        for row in &mut self.pixels[y..y + h] {
            row[x..x + w].fill(shade);
        }
    }

    // Cast a one-pixel bevel down and to the right.
    pub fn rim(&mut self, x: usize, y: usize, w: usize, h: usize, face: u8) {
        self.fill(x, y, w, h, 3);
        self.fill(x + 1, y + 1, w - 2, h - 2, 1);
        self.fill(x + 2, y + 2, w - 3, h - 3, face);
        self.fill(x + 2, y + 1, w - 4, 1, 0);
    }

    pub fn stamp(&mut self, x: usize, y: usize, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, pixel) in row.bytes().enumerate() {
                if pixel != b'.' {
                    self.dot(x + dx, y + dy, pixel - b'0');
                }
            }
        }
    }

    pub fn word(&mut self, x: usize, y: usize, text: &str, shade: u8) {
        for (index, ch) in text.bytes().enumerate() {
            // Each octal digit is a three-pixel row, from top to bottom.
            let shape: u16 = match ch {
                b'5' => 0o74717,
                b'6' => 0o34757,
                b'7' => 0o71122,
                b'8' => 0o75757,
                b'4' => 0o55711,
                b'B' => 0o65656,
                b'1' => 0o26227,
                b'2' => 0o71747,
                b'3' => 0o71717,
                b'A' => 0o25755,
                b'C' => 0o34443,
                b'D' => 0o65556,
                b'E' => 0o74647,
                b'F' => 0o74644,
                b'H' => 0o55755,
                b'I' => 0o72227,
                b'K' => 0o55655,
                b'L' => 0o44447,
                b'M' => 0o57755,
                b'N' => 0o57555,
                b'O' => 0o25552,
                b'P' => 0o65644,
                b'R' => 0o65655,
                b'S' => 0o34716,
                b'T' => 0o72222,
                b'U' => 0o55557,
                b'W' => 0o55575,
                b'Y' => 0o55222,
                b'V' => 0o55552,
                b'>' => 0o42124,
                b' ' => 0,
                _ => unreachable!("unsupported equipment legend"),
            };
            for k in 0..15 {
                if shape & (1 << (14 - k)) != 0 {
                    self.dot(x + index * 4 + k % 3, y + k / 3, shade);
                }
            }
        }
    }

    pub(super) fn matches(&self, index: usize, tile: &[u8; 64]) -> bool {
        let x = index % 4 * 8;
        let y = index / 4 * 8;
        tile.chunks_exact(8).enumerate().all(|(row, bytes)| {
            self.pixels[y + row][x..x + 8] == *bytes
        })
    }

    fn glyph(&self, index: usize) -> [u8; 16] {
        let x = index % 4 * 8;
        let y = index / 4 * 8;
        let mut bits = [0; 16];
        for v in 0..8 {
            for u in 0..8 {
                let pixel = self.pixels[y + v][x + u];
                bits[v * 2] |= (pixel & 1) << (7 - u);
                bits[v * 2 + 1] |= (pixel >> 1) << (7 - u);
            }
        }
        bits
    }
}

#[derive(Default)]
pub(in crate::ice_broadcast) struct Sheet {
    pub layout: Vec<u8>,
    pub colors: Vec<u8>,
    pub graphics: Vec<u8>,
    pub collision: BTreeMap<String, Vec<String>>,
    pub known: BTreeMap<(u8, [u8; 16]), u8>,
    pub free: Vec<u8>,
}

impl Sheet {
    pub fn new() -> Self {
        Self {
            colors: vec![0; 256],
            graphics: vec![0; 256 * 16],
            free: (0..=255).rev().collect(),
            ..Self::default()
        }
    }

    pub fn append(&mut self, block: &Block) -> Result<()> {
        let id = self.layout.len() / 16;
        let key = format!("{id:02x}");
        ensure!(
            id < 256 && !self.collision.contains_key(&key),
            "occupied radio block {id}"
        );
        self.collision
            .insert(key, block.collision.map(str::to_owned).into());
        for (index, &ink) in block.ink.iter().enumerate() {
            let glyph = block.glyph(index);
            let id = if let Some(&existing) = self.known.get(&(ink, glyph)) {
                existing
            } else {
                let tile = self.free.pop().context("radio character banks exhausted")?;
                let slot = usize::from(tile);
                self.graphics[slot * 16..slot * 16 + 16].copy_from_slice(&glyph);
                self.colors[slot] = ink | if tile >= 128 { 8 } else { 0 };
                self.known.insert((ink, glyph), tile);
                tile
            };
            self.layout.push(id);
        }
        Ok(())
    }

    pub fn publish(self, data: &mut GameDataSet, files: &mut Files, bank: &str) -> Result<()> {
        files.insert(format!("data/tilesets/{bank}_metatiles.bin"), self.layout);
        files.insert(
            format!("data/tilesets/{bank}.json"),
            serde_json::to_vec(&self.collision)?,
        );
        files.insert(
            format!("data/tilesets/{bank}_palette_map.json"),
            serde_json::to_vec(&self.colors)?,
        );
        files.insert(
            format!("gfx/tilesets/{bank}.png"),
            native_tile_png::from_2bpp(&self.graphics)?,
        );
        files.insert(format!("gfx/tilesets/{bank}.2bpp"), self.graphics);
        data.tilesets.insert(
            bank.into(),
            TilesetDefinition {
                collision: self.collision,
                palette_map: self.colors,
            },
        );
        Ok(())
    }
}
