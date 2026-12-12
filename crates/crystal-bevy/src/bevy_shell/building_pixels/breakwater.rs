//! The rescue pack's lighthouse is painted into the shore sheet. Expose the
//! live lake behind its upper stories without changing the shared 3D atlas.

use bevy::prelude::{Assets, Image};

use super::super::RenderedTilesetArt;
use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, Cache, ResolvedRenderSource, cave_pixels, resolved_render_source_at,
};

const COLUMNS: i32 = CLASSIC_SCROLL_TILES_X as i32;
const ROWS: i32 = CLASSIC_SCROLL_TILES_Y as i32;
// The white tower meets the stone pier twelve tiles down. Its base extends
// another four tiles into the masonry above the keeper's door.
pub(super) const WATER_ROWS: i32 = 12;
const TOWER_ROWS: i32 = WATER_ROWS + 4;
type Rgb = [u8; 3];

pub(in super::super) struct Breakwater {
    source: usize,
    origin: (i32, i32),
    left: i32,
    top: i32,
    pub(in super::super) phase: usize,
    water: [Rgb; 64],
    night: bool,
}

impl Cache {
    pub(in super::super) fn breakwater(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        tilesets: &RenderedTilesetArt,
        images: &Assets<Image>,
        frame: u64,
    ) -> Option<Breakwater> {
        let (id, plot) = self.breakwater?;
        let source = &sources[id];
        let (x, y) = self.origin?;
        let halo = i32::from(CLASSIC_SCROLL_HALO_TILES);
        let origin = (i32::from(x) - halo, i32::from(y) - halo);
        let left = source.origin_x + plot.x - origin.0;
        let top = source.origin_y + plot.y - origin.1;
        if left >= COLUMNS || left + plot.width <= 0 || top >= ROWS || top + TOWER_ROWS <= 0 {
            return None;
        }
        let art = tilesets.cache.get(&source.art_key)?;
        // Resolve the same open water block as the neighboring cove, including
        // palette and animation timing. Never key transparency off a blue hue.
        if art.metatile_layout.get(0x35 * 16) != Some(&0x14) {
            return None;
        }
        let handle = art.tile_handle_at_frame(0x35, 0, 0, frame, false)?;
        let animation = art.animated_tiles.get(&0x14)?;
        let phase = animation.frames.iter().position(|h| *h == handle)?;
        let bytes: &[u8; 256] = images.get(&handle)?.data.as_deref()?.try_into().ok()?;
        Some(Breakwater {
            source: id,
            origin,
            left,
            top,
            phase,
            night: matches!(source.art_key.time_of_day.as_str(), "nite" | "night"),
            water: std::array::from_fn(|i| [bytes[i * 4], bytes[i * 4 + 1], bytes[i * 4 + 2]]),
        })
    }
}

impl Breakwater {
    pub(in super::super) fn paint(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        data: &mut [u8],
        tiles: &mut [BattleTransitionTile],
    ) {
        let source = &sources[self.source];
        for row in self.top.max(0)..(self.top + TOWER_ROWS).min(ROWS) {
            for col in self.left.max(0)..(self.left + 8).min(COLUMNS) {
                if self.source != 0
                    && !std::ptr::eq(
                        source,
                        resolved_render_source_at(
                            sources,
                            self.origin.0 + col,
                            self.origin.1 + row,
                        )
                        .0,
                    )
                {
                    continue;
                }
                let slot = (row * COLUMNS + col) as usize;
                let tile = &mut tiles[slot];
                if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                    continue;
                }
                let left = (col - self.left) as usize * 8;
                let top = (row - self.top) as usize * 8;
                let start = (row * COLUMNS * 8 + col) as usize * 8 * 4;
                self.paint_cell(left, top, &mut data[start..], tile);
            }
        }
    }

    fn paint_cell(
        &self,
        left: usize,
        top: usize,
        data: &mut [u8],
        tile: &mut BattleTransitionTile,
    ) {
        let mut colors = [[0; 3]; 64];
        let mut changed = false;
        for (i, color) in colors.iter_mut().enumerate() {
            let x = left + i % 8;
            let y = top + i / 8;
            let dest = (i / 8 * COLUMNS as usize * 8 + i % 8) * 4;
            let pixel = &mut data[dest..dest + 3];
            if let Some(ink) = self.overlay(x, y, tile.indices[i], self.water[i]) {
                pixel.copy_from_slice(&ink);
                changed = true;
            }
            color.copy_from_slice(pixel);
        }
        if changed {
            cave_pixels::reduce(&colors, tile);
        }
    }

    fn overlay(&self, x: usize, y: usize, ink: u8, water: Rgb) -> Option<Rgb> {
        if !silhouette(x, y) {
            return Some(water);
        }
        // A brass finial and sunward seam pick out the cap on dark water.
        match (x, y, ink) {
            (30..=32, 1..=3, 1) => return Some([255, 207, 96]),
            (..=31, 9..=22, 0) => return Some([156, 231, 203]),
            (9..=54, 25, 1) => return Some([253, 196, 94]),
            (_, 30..=44, _) => return lantern(x, y, self.phase),
            // Paint on the tower uses the same palette slot as the sky.
            // Keep the lit face brighter than the east side after sunset.
            (_, 59..=79, 0) | (14..=51, 96..=122, 0) if self.night => return Some([167, 192, 218]),
            (_, 59..=79, 1) | (14..=51, 96..=122, 1) if self.night => return Some([112, 142, 171]),
            _ => {}
        }
        None
    }
}

// Distances from the nearer side of the 64px breakwater-light drawing.
// Keep the blue roof facets, iron posts and the solid back of the gallery.
fn silhouette(x: usize, y: usize) -> bool {
    let edge = x.min(63 - x);
    let inset = match y {
        0..=7 => [31, 30, 29, 29, 30, 31, 31, 31][y],
        8..=23 => [
            27, 23, 21, 20, 18, 17, 17, 16, 15, 14, 14, 13, 13, 13, 12, 12,
        ][y - 8],
        24..=27 => 8,
        28..=42 => 14,
        43..=45 => return edge >= 14 || matches!(edge, 3 | 4),
        46..=47 => 3,
        48..=53 => return edge >= 14 || matches!(edge, 3 | 4 | 9),
        54..=58 => 2,
        59..=63 => y - 48,
        64..=77 => 16,
        78..=95 => 15,
        _ => 0,
    };
    edge >= inset
}

fn lantern(x: usize, y: usize, phase: usize) -> Option<Rgb> {
    // Pass a Fresnel highlight across the three panes and behind the lamp.
    // The authored centre uses palette zero, which otherwise turns violet at night.
    if matches!(x, 16..=22 | 24..=40 | 42..=47) {
        let sweep = [19, 32, 44, 32][phase % 4];
        let radius = (2 * x).abs_diff(63).pow(2) + (2 * y).abs_diff(75).pow(2);
        let bright = phase % 4 == 1;
        if radius <= 64 {
            return Some(if bright {
                [255, 255, 236]
            } else {
                [255, 232, 132]
            });
        }
        if radius <= 144 && bright {
            return Some([255, 211, 83]);
        }
        if phase % 4 != 3 && x.abs_diff(sweep) <= 1 && (32..=42).contains(&y) {
            return Some([255, 250, 183]);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, Breakwater, COLUMNS, lantern, silhouette};

    #[test]
    fn roof_profile_gallery_posts_and_pier_stay_solid() {
        for (edge, y) in [
            (31, 0),
            (18, 12),
            (8, 25),
            (14, 33),
            (2, 55),
            (16, 65),
            (15, 92),
        ] {
            assert!(silhouette(edge, y) && silhouette(63 - edge, y));
            assert!(!silhouette(edge - 1, y) && !silhouette(64 - edge, y));
        }
        for x in 0..64 {
            assert!(silhouette(x, 96));
            assert_eq!(
                silhouette(x, 51),
                matches!(x, 3 | 4 | 9 | 14..=49 | 54 | 59 | 60)
            );
        }
    }

    #[test]
    fn current_ripples_show_through_the_rails_on_both_surfaces() {
        for phase in 0..4 {
            let scene = Breakwater {
                source: 0,
                origin: (0, 0),
                left: 0,
                top: 0,
                phase,
                water: std::array::from_fn(|i| [phase as u8, (i % 2) as u8 * 200, 156]),
                night: false,
            };
            let mut tile = BattleTransitionTile {
                priority_from_row: None,
                palette: [[40; 3]; 4],
                indices: [0; 64],
            };
            let mut data = vec![40; COLUMNS as usize * 64 * 4];
            scene.paint_cell(0, 48, &mut data, &mut tile);
            for i in 0..64 {
                let start = (i / 8 * COLUMNS as usize * 8 + i % 8) * 4;
                // The deck starts two pixels in from the water's edge.
                let expected = if (i >= 48 && i % 8 >= 2) || matches!(i % 8, 3 | 4) {
                    [40; 3]
                } else {
                    scene.water[i]
                };
                assert_eq!(data[start..start + 3], expected);
                assert_eq!(data[start + 3], 40);
                assert_eq!(tile.palette[usize::from(tile.indices[i])], expected);
            }
        }
    }

    #[test]
    fn highlight_crosses_the_glass_without_erasing_the_frame() {
        for (phase, x) in [19, 32, 44].into_iter().enumerate() {
            assert_ne!(lantern(x, 37, phase), lantern(x, 37, 3));
            assert_eq!(lantern(23, 37, phase), None);
            assert_eq!(lantern(41, 37, phase), None);
        }
        assert_eq!(lantern(19, 37, 0), lantern(19, 37, 4));
    }
}
