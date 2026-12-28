//! Map-anchored illustrations below actors, shared by the LCD and world atlas.

use std::sync::{LazyLock, OnceLock};

use image::ImageFormat;

use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, COLUMNS, ROWS, ResolvedRenderSource,
    cave_pixels, pigment, resolved_render_source_at,
};

mod ambient;
mod cinematic_panels;
mod kettle;
mod landings;
mod stillroot;
mod works;

static TALL_TALE: LazyLock<Vec<Tile>> =
    LazyLock::new(|| decode([48, 0], include_bytes!("legends/tall-tale.png")));
static TWIN_FALLS: [OnceLock<Vec<Tile>>; 2] = [const { OnceLock::new() }; 2];
static WALKING_BIRCH: [OnceLock<Vec<Tile>>; 2] = [const { OnceLock::new() }; 2];
static TRAILHEAD: LazyLock<Vec<Tile>> = LazyLock::new(stillroot::trailhead);

struct Tile {
    x: i32,
    y: i32,
    pixels: [[u8; 4]; 64],
    guard: Option<kettle::Guard>,
}

// The source illustrations align to 8px boundaries. Discard clear tiles once
// so the compositor only visits ink, even on the larger connected maps.
fn decode([left, top]: [i32; 2], png: &[u8]) -> Vec<Tile> {
    let image = image::load_from_memory_with_format(png, ImageFormat::Png)
        .expect("embedded landmark artwork must be a valid PNG")
        .into_rgba8();
    let mut tiles = Vec::new();
    for y in (0..image.height()).step_by(8) {
        for x in (0..image.width()).step_by(8) {
            let pixels: [[u8; 4]; 64] =
                std::array::from_fn(|i| image.get_pixel(x + i as u32 % 8, y + i as u32 / 8).0);
            if pixels.iter().any(|pixel| pixel[3] != 0) {
                tiles.push(Tile {
                    x: (left + x as i32) / 8,
                    y: (top + y as i32) / 8,
                    pixels,
                    guard: None,
                });
            }
        }
    }
    tiles
}

fn landmark(source: &ResolvedRenderSource<'_>, snow: bool) -> &'static [Tile] {
    match source.map.map_name.as_str() {
        "MnTallTaleTrail" => &TALL_TALE,
        "MnDevilsKettle" => TWIN_FALLS[usize::from(snow)].get_or_init(|| kettle::tiles(snow)),
        "MnR08C00R00"
            if source.map.events.bg_events.iter().any(|e| {
                (e.x, e.y) == (58, 21) && e.script == "MnStillrootTrail"
            }) => &TRAILHEAD,
        "MnStillrootGrove" => {
            let night = source.art_key.time_of_day == "nite";
            WALKING_BIRCH[usize::from(night)]
                .get_or_init(|| stillroot::grove(&source.map.blocks, night))
        }
        _ => &[],
    }
}

/// One bit per painted pixel. The rest of a partly illustrated tile keeps
/// its native water motion and its exact foreground cutout.
#[derive(Default)]
pub(in crate::bevy_shell) struct Coverage {
    ink: Vec<[u8; 8]>,
    effects: Vec<ambient::Effect>,
}

/// Composited colors for the native sprite occlusion mask.
#[derive(Default)]
pub(in crate::bevy_shell) struct Foreground(Vec<(usize, [[u8; 3]; 64])>);

impl Coverage {
    pub(in crate::bevy_shell) fn draw(
        &mut self,
        sources: &[ResolvedRenderSource<'_>],
        start: [i16; 2],
        data: &mut [u8],
        snow: bool,
    ) {
        let origin = start.map(|s| i32::from(s) - i32::from(CLASSIC_SCROLL_HALO_TILES));
        paint(sources, origin, [COLUMNS, ROWS], data, snow, Some(self));
    }

    pub(in crate::bevy_shell) fn row(&self, slot: usize, y: usize) -> u8 {
        self.ink.get(slot).map_or(0, |rows| rows[y])
    }

    pub(in crate::bevy_shell) fn covers(&self, x: usize, y: usize) -> bool {
        self.row(y / 8 * COLUMNS + x / 8, y % 8) & (1 << (x % 8)) != 0
    }

    // Bind waves to the original water palette before reducing the composite.
    // Otherwise a newly chosen background ink can turn into a moving crest.
    pub(in crate::bevy_shell) fn finish(
        &self,
        data: &[u8],
        tiles: &mut [BattleTransitionTile],
    ) -> Foreground {
        let mut foreground = Foreground::default();
        for (slot, (mask, tile)) in self.ink.iter().zip(tiles).enumerate() {
            if *mask == [0; 8] {
                continue;
            }
            let start = (slot / COLUMNS * COLUMNS * 8 + slot % COLUMNS) * 32;
            let colors = std::array::from_fn(|i| {
                let offset = start + (i / 8 * COLUMNS * 8 + i % 8) * 4;
                [data[offset], data[offset + 1], data[offset + 2]]
            });
            let original = tile.indices;
            cave_pixels::reduce(&colors, tile);
            if let Some(row) = tile.priority_from_row {
                // Transition index zero is the hole through which actors show.
                let first = usize::from(row) * 8;
                for (ink, old) in tile.indices.iter_mut().zip(original).skip(first) {
                    *ink = if old == 0 { 0 } else { (*ink).max(1) };
                }
                foreground.0.push((start, colors));
            }
        }
        foreground
    }
}

impl Foreground {
    pub(in crate::bevy_shell) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(in crate::bevy_shell) fn paint(&self, data: &mut [u8]) {
        for (start, colors) in &self.0 {
            for (i, rgb) in colors.iter().enumerate() {
                let offset = *start + (i / 8 * COLUMNS * 8 + i % 8) * 4;
                if data[offset + 3] != 0 {
                    data[offset..offset + 3].copy_from_slice(rgb);
                }
            }
        }
    }
}

/// Blend into a tile-aligned RGBA window without changing its alpha.
pub(in crate::bevy_shell) fn paint(
    sources: &[ResolvedRenderSource<'_>],
    [west, north]: [i32; 2],
    [width, height]: [usize; 2],
    data: &mut [u8],
    snow: bool,
    mut coverage: Option<&mut Coverage>,
) {
    for source in sources {
        let time = source.art_key.time_of_day.as_str();
        let col = source.origin_x - west;
        let row = source.origin_y - north;
        if time == "dark"
            || col >= width as i32
            || row >= height as i32
            || col + source.width <= 0
            || row + source.height <= 0
        {
            continue;
        }
        let room = works::tiles(source);
        let base = room.as_deref().unwrap_or_else(|| landmark(source,snow));
        if !base.is_empty()
            && let Some(view) = coverage.as_deref_mut()
        {
            view.bind_effects(sources, source, [col * 8, row * 8]);
        }
        for tile in base
            .iter()
            .chain(kettle::trail_tiles(source,snow))
            .chain(landings::tiles(source))
            .chain(cinematic_panels::tiles(source))
        {
            if tile
                .guard
                .is_some_and(|guard| !guard.accepts(source, tile.x, tile.y))
            {
                continue;
            }
            let sx = col + tile.x;
            let sy = row + tile.y;
            if tile.x >= source.width
                || tile.y >= source.height
                || !(0..width as i32).contains(&sx)
                || !(0..height as i32).contains(&sy)
            {
                continue;
            }
            let (owner, _, _) = resolved_render_source_at(sources, west + sx, north + sy);
            if !std::ptr::eq(owner, source) {
                continue;
            }
            let start = (sy as usize * width * 8 + sx as usize) * 8 * 4;
            let mask = tile.blend(&mut data[start..], width * 8 * 4, time);
            if let Some(view) = coverage.as_deref_mut() {
                if view.ink.is_empty() {
                    view.ink.resize(width * height, [0; 8]);
                }
                let slot = sy as usize * width + sx as usize;
                for (row, ink) in view.ink[slot].iter_mut().zip(mask) {
                    *row |= ink;
                }
            }
        }
    }
}

impl Tile {
    fn blend(&self, data: &mut [u8], stride: usize, time: &str) -> [u8; 8] {
        let mut mask = [0; 8];
        for (y, row) in self.pixels.chunks_exact(8).enumerate() {
            let destination = &mut data[y * stride..][..32];
            for (x, (pixel, &[r, g, b, alpha])) in
                destination.chunks_exact_mut(4).zip(row).enumerate()
            {
                if alpha != 0 && pixel[3] != 0 {
                    mask[y] |= 1 << x;
                    let ink = pigment([r, g, b], time);
                    if alpha == 255 {
                        pixel[..3].copy_from_slice(&ink);
                    } else {
                        let opacity = u16::from(alpha);
                        for c in 0..3 {
                            let under = u16::from(pixel[c]) * (255 - opacity);
                            pixel[c] = ((under + u16::from(ink[c]) * opacity + 127) / 255) as u8;
                        }
                    }
                }
            }
        }
        mask
    }
}
