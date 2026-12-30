//! Northstar's classic cave tiles. Paint the LCD and its transition copy
//! from the same resolved drawing. Never change a source image, a collision
//! cell, an actor, or a tile handle used by the perspective renderer.
use std::collections::HashMap;

use crystal_runtime::CrystalRuntime;

use super::BattleTransitionTile;

mod accents;
mod daylight;
mod deep_caves;
mod equipment;
mod flights;
mod haulage;
mod ice;
mod industry;
mod mine_controls;
mod scenery;
mod spring;
mod stone;
mod strata;
mod style;
mod superior;
use scenery::Surface;
pub(super) use style::{Motif, Style};

type Color = [u8; 3];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Site {
    x: i32,
    y: i32,
    block: u16,
    tile: u8,
    surface: Surface,
    // N E S W. Edges outside the map continue through solid bedrock.
    rock: [bool; 4],
    // Neighbouring 8px glyphs that stop the current surface.
    bank: [bool; 8],
    // The front face of a cliff reaches higher than one 8px glyph.
    south: [bool; 3],
    outside: bool,
}

impl Site {
    pub(super) fn new(
        style: Style,
        blocks: &[u16],
        width: usize,
        position: (i32, i32),
        (block, tile): (u16, u8),
        layout: &[u8],
        surfaces: &[Surface],
    ) -> Self {
        let (x, y) = position;
        let col = x.div_euclid(4);
        let row = y.div_euclid(4);
        let at = |col: i32, row: i32| {
            if col < 0 || row < 0 || col as usize >= width {
                return None;
            }
            blocks.get(row as usize * width + col as usize).copied()
        };
        let surface = |id| surfaces.get(usize::from(id)).copied().unwrap_or_default();
        let solid = |id| surface(id).solid(style, id);
        let rock = [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .map(|(dx, dy)| at(col + dx, row + dy).is_none_or(solid));
        let bank_at = |(dx, dy): (i32, i32)| {
            let (u, v) = (x + dx, y + dy);
            let Some(block) = at(u.div_euclid(4), v.div_euclid(4)) else {
                return true;
            };
            if matches!(style.map, "MnR17CaveB2F" | "MnR20CaveB1F")
                && matches!(tile, 0xc6 | 0xc7 | 0xd6 | 0xd7)
            {
                return block != 0x1f;
            }
            if solid(block) {
                return true;
            }
            let offset = usize::from(block) * 16 + (v.rem_euclid(4) * 4 + u.rem_euclid(4)) as usize;
            let Some(&id) = layout.get(offset) else {
                return false;
            };
            if tile == 0x14 {
                id != 0x14
            } else {
                strata::wall_glyph(style, block, id, u, v)
            }
        };
        let bank = [
            (0, -1),
            (1, 0),
            (0, 1),
            (-1, 0),
            (-1, -1),
            (1, -1),
            (1, 1),
            (-1, 1),
        ]
        .map(bank_at);
        Self {
            x,
            y,
            block,
            tile,
            surface: surface(block),
            rock,
            bank,
            south: [(-1, 2), (0, 2), (1, 2)].map(bank_at),
            outside: at(col, row).is_none(),
        }
    }
}

struct Cached {
    site: Site,
    original: BattleTransitionTile,
    transition: BattleTransitionTile,
    rgb: [Color; 64],
}

#[derive(Default)]
pub(super) struct Cache {
    room: String,
    pub(super) surfaces: Vec<Surface>,
    ladders: Vec<daylight::Ladder>,
    cells: HashMap<(i32, i32), Cached>,
    window: Vec<(usize, (i32, i32))>,
}

impl Cache {
    pub(super) fn prepare(&mut self, runtime: &CrystalRuntime, style: Option<Style>, sheet: &str) {
        if let Some(style) = style
            && self.room != style.map
        {
            self.surfaces = scenery::surfaces(runtime, style, sheet);
            self.ladders = daylight::surface_ladders(runtime, style, sheet);
        }
        self.begin(style.map(|style| style.map));
    }

    pub(super) fn begin(&mut self, map: Option<&str>) {
        self.window.clear();
        let map = map.unwrap_or_default();
        if self.room != map {
            self.cells.clear();
            self.room.clear();
            self.room.push_str(map);
        }
    }

    pub(super) fn paint(
        &mut self,
        index: usize,
        style: Style,
        mut site: Site,
        tile: &mut BattleTransitionTile,
    ) {
        if tile.palette.iter().all(|c| *c == [0; 3]) {
            return;
        }
        // The fullscreen overscan is often larger than the room. Tile one
        // dark apron there instead of retaining thousands of off-map cells.
        if site.outside {
            site.x = site.x.rem_euclid(16) - 16;
            site.y = site.y.rem_euclid(16) - 16;
            site.rock = [true; 4];
            site.bank = [true; 8];
            site.south = [true; 3];
        }
        let key = (site.x, site.y);
        self.window.push((index, key));
        if let Some(cached) = self.cells.get(&key)
            && cached.site == site
            && tile.palette == cached.original.palette
            && tile.indices == cached.original.indices
        {
            tile.clone_from(&cached.transition);
            return;
        }
        let original = tile.clone();
        let mut rgb = stone::draw(style, site, tile);
        deep_caves::paint(style, site, &mut rgb);
        for ladder in &self.ladders {
            ladder.paint(style, site, &mut rgb);
        }
        reduce(&rgb, tile);
        self.cells.insert(
            key,
            Cached {
                site,
                original,
                transition: tile.clone(),
                rgb,
            },
        );
    }

    pub(super) fn blit(&self, columns: usize, rgba: &mut [u8]) {
        for &(index, key) in &self.window {
            let pixels = &self.cells[&key].rgb;
            let left = index % columns * 8;
            let top = index / columns * 8;
            for row in 0..8 {
                let start = ((top + row) * columns * 8 + left) * 4;
                let (scanline, _) = rgba[start..start + 32].as_chunks_mut::<4>();
                for (dst, src) in scanline.iter_mut().zip(&pixels[row * 8..]) {
                    dst[..3].copy_from_slice(src);
                }
            }
        }
    }
}

// The transition compositor has four ink slots per 8x8. Keep its darkest
// and brightest texels, then take the two most distinct remaining inks.
pub(super) fn reduce(pixels: &[Color; 64], tile: &mut BattleTransitionTile) {
    let luma = |[r, g, b]: Color| 3 * u16::from(r) + 6 * u16::from(g) + u16::from(b);
    let mut light = pixels[0];
    let mut dark = light;
    for &color in pixels {
        if luma(color) > luma(light) {
            light = color;
        }
        if luma(color) < luma(dark) {
            dark = color;
        }
    }
    let distance = |a: Color, b: Color| {
        let d = |i: usize| i32::from(a[i]) - i32::from(b[i]);
        d(0) * d(0) + d(1) * d(1) + d(2) * d(2)
    };
    let mut palette = [light, dark, light, dark];
    for end in 2..4 {
        let mut best = 0;
        for &c in pixels {
            let delta = palette[..end]
                .iter()
                .map(|&ink| distance(c, ink))
                .min()
                .unwrap_or(0);
            if delta > best {
                best = delta;
                palette[end] = c;
            }
        }
    }
    palette.sort_by_key(|&c| std::cmp::Reverse(luma(c)));
    tile.palette = palette;
    for (index, &color) in tile.indices.iter_mut().zip(pixels) {
        *index = (0..4)
            .min_by_key(|&i| distance(color, palette[i]))
            .unwrap_or(0) as u8;
    }
}

fn mix(a: Color, b: Color, ratio: i32) -> Color {
    let ratio = ratio.clamp(0, 32);
    std::array::from_fn(|i| {
        ((i32::from(a[i]) * (32 - ratio) + i32::from(b[i]) * ratio + 16) / 32) as u8
    })
}

// Cell hashes select hand-drawn clusters. Never use the LCD crop or a
// gameplay clock; a seam must meet its neighbour even when scrolling back.
fn seed(x: i32, y: i32) -> i32 {
    let h = (x as u32).wrapping_mul(0x6c8e_9cf5) ^ (y as u32).wrapping_mul(0x91e1_0da5);
    let h = (h ^ (h >> 13)).wrapping_mul(0x85eb_ca6b);
    ((h ^ (h >> 16)) & 0x7fff) as i32
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, Cache, Site, Style, Surface, stone};

    fn source() -> BattleTransitionTile {
        BattleTransitionTile {
            indices: [1; 64],
            palette: [[232; 3], [172; 3], [55; 3], [0; 3]],
            priority_from_row: None,
        }
    }

    #[test]
    fn maps_select_their_own_rock_drawings_without_reclassifying_controls() {
        assert!(Style::room("UnionCave1F", "cave").is_none());
        assert!(Style::room("MnR03Cave1F", "ice_path").is_none());
        let sump = Style::room("MnIronSump", "mn_iron_sump_rock").expect("Sump art");
        assert!(sump.rock(0x4c) && sump.rock(0x54) && sump.rock(0x55));
        assert!(!sump.rock(0x44));
        let core = Style::room("MnIronDrillCore", "mn_iron_core_rock").expect("Core art");
        assert!(!core.rock(0x50));
        let natural = Style::room("MnR01Cave1F", "cave").expect("Driftless art");
        assert!(natural.rock(0x50));
        assert!(!natural.rock(0x4b));
    }

    #[test]
    fn driftless_gravel_matches_dust_and_stops_at_the_exit() {
        let style = Style::room("MnR01Cave1F", "cave").expect("limestone");
        let mut surfaces = [Surface::Native; 0x72];
        surfaces[0x6b] = Surface::Bedrock;
        surfaces[0x70] = Surface::Floor;
        let draw = |block, tile, pos| {
            let cells = [0x70, 0x70, 0x70, 0x6b, block, 0x70, 0x70, 0x70, 0x70];
            let site = Site::new(style, &cells, 3, pos, (block, tile), &[], &surfaces);
            assert_eq!(site.rock, [false, false, false, true]);
            stone::draw(style, site, &source())
        };
        for row in 4..8 {
            for col in 4..8 {
                let pos = (col, row);
                let floor = draw(2, 1, pos);
                assert_eq!(draw(0x70, 0x7d, pos), floor);
                let clear = Site::new(style, &[2; 9], 3, pos, (2, 1), &[], &surfaces);
                assert_eq!(floor == stone::draw(style, clear, &source()), col > 4);
                assert_eq!(draw(0x24, 1, pos) != floor, col >= 6 && row >= 6);
            }
        }
    }

    #[test]
    fn only_walls_cast_a_continuous_shadow_on_adjacent_dust() {
        let style = Style::room("MnR01Cave1F", "cave").expect("limestone");
        let cells = [2; 9];
        let draw = |neighbor| {
            let mut layout = [1; 48];
            layout[32 + 1] = neighbor;
            let site = Site::new(style, &cells, 3, (6, 4), (2, 1), &layout, &[]);
            stone::draw(style, site, &source())
        };
        let plain = draw(1);
        assert_eq!(draw(0x0d), plain, "boulder");
        assert_eq!(draw(0x24), plain, "lateral path along a lip");
        assert_ne!(draw(0x15), plain, "side wall");
    }

    #[test]
    fn mixed_blocks_repaint_the_bank_but_keep_the_control_pixels() {
        let pump = Style::room("MnIronPumpGallery", "mn_iron_haulage_rock").expect("pump art");
        let spring = Style::room("MnR03Cave1F", "cave").expect("spring art");
        let mut tile = source();
        tile.palette[1] = [143, 23, 201];
        let draw = |style, block, id, pos| {
            let site = Site::new(style, &[block], 1, pos, (block, id), &[], &[]);
            stone::draw(style, site, &tile)
        };
        assert_eq!(draw(pump, 0x60, 0x24, (0, 0)), draw(pump, 5, 0x24, (0, 0)));
        assert_eq!(draw(pump, 0x60, 0x7a, (0, 2)), [tile.palette[1]; 64]);
        // The ladder remains clear against the track even on a mixed block.
        assert_eq!(
            draw(pump, 0x56, 0x41, (2, 0)),
            draw(pump, 0x46, 0x41, (2, 0))
        );
        assert!(draw(pump, 0x56, 0x41, (2, 0)).contains(&[255, 196, 87]));
        assert_eq!(draw(pump, 0x56, 0x65, (2, 2)), [tile.palette[1]; 64]);
        assert_eq!(
            draw(spring, 0x4d, 0x50, (0, 2)),
            draw(spring, 2, 0x0c, (0, 2))
        );
        assert_ne!(draw(spring, 0x4d, 0x50, (0, 2)), [tile.palette[1]; 64]);
    }

    #[test]
    fn repaint_tracks_map_pixels_and_never_leaks_into_dark_or_unpainted_slots() {
        let style = Style::room("MnR12Cave1F", "cave").expect("spring art");
        let site = Site::new(
            style,
            &[0x0f; 9],
            3,
            (6, 6),
            (0x0f, 0x14),
            &[0x14; 256],
            &[],
        );
        let mut cache = Cache::default();
        let mut paint = |index, tile: &mut BattleTransitionTile| {
            let mut data = vec![17; 512];
            cache.begin(Some(style.map));
            cache.paint(index, style, site, tile);
            cache.blit(2, &mut data);
            data
        };
        let mut first = source();
        let left = paint(0, &mut first);
        let right = paint(1, &mut source());
        assert!(left.as_chunks::<4>().0.iter().all(|p| p[3] == 17));
        let (left_rows, _) = left.as_chunks::<64>();
        let (right_rows, _) = right.as_chunks::<64>();
        for (a, b) in left_rows.iter().zip(right_rows) {
            assert_eq!(&a[..32], &b[32..]);
            assert_eq!(&a[32..], &[17; 32]);
        }
        let mut next = source();
        next.indices.fill(2);
        assert_ne!(paint(0, &mut next), left);
        let mut dark = source();
        dark.palette = [[0; 3]; 4];
        assert_eq!(paint(0, &mut dark), vec![17; 512]);
        assert_eq!(dark.indices, source().indices);
        cache.begin(None);
        assert!(cache.cells.is_empty() && cache.window.is_empty());
    }

    #[test]
    fn live_change_to_a_neighbor_rebuilds_the_bank_without_moving_the_floor() {
        let style = Style::room("MnInnerBasin", "cave").expect("basin");
        let mut cells = [2; 9];
        let mut cache = Cache::default();
        let mut draw = |cells: &[u16]| {
            let mut data = vec![255; 256];
            let site = Site::new(style, cells, 3, (4, 4), (2, 1), &[1; 48], &[]);
            cache.begin(Some(style.map));
            cache.paint(0, style, site, &mut source());
            cache.blit(1, &mut data);
            data
        };
        let dry = draw(&cells);
        cells[1] = 0x50;
        assert_ne!(draw(&cells), dry);
        cells[1] = 2;
        assert_eq!(draw(&cells), dry);
    }
}
