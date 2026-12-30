//! The classic map and its battle-transition copy use the same building art.
//! Keep the sprites separate from the shared source atlas used by 3D.
use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X,
    CLASSIC_SCROLL_TILES_Y, ResolvedRenderSource, cave_pixels, resolved_render_source_at,
};

mod art;
mod evening;
mod nightlife;
mod plots;
mod shadows;
mod water;

pub(super) use nightlife::Nightlife;

/// Use the same validated WALL rectangle, single DOOR and live warp for
/// the 3D elevations and classic composition. A return warp is on FLOOR.
pub(super) fn duluth_homes(
    map: &crate::RuntimeMapCatalogSnapshot,
    tileset: &crate::RuntimeTilesetCatalogSnapshot,
) -> Vec<crystal_render_api::duluth_homes::Home> {
    use crystal_render_api::duluth_homes::HOMES;
    let plots = plots::build(map, tileset);
    HOMES.iter().copied().filter(|home| {
        map.events.warps.iter().any(|warp| {
            [i32::from(warp.x), i32::from(warp.y)] == home.door
                && warp.target_map == home.destination
        }) && plots.iter().any(|plot| {
            !plot.double && plot.door == home.offset * 16 + 8
                && [plot.x, plot.y, plot.width, plot.height] == home.bounds()
        })
    }).collect()
}

/// Exact active scenery clearings, sharing the same live plot/footprint
/// validator as the compositor. Movement coordinates, never global glyph IDs.
/// A covered four-glyph WALL square cannot host a partially covered crown.
pub(super) fn canopy_clearings(
    map: &crate::RuntimeMapCatalogSnapshot,
    tileset: &crate::RuntimeTilesetCatalogSnapshot,
) -> std::collections::BTreeSet<(i32,i32)> {
    let mut cells=std::collections::BTreeSet::new();
    for plot in plots::build(map,tileset).into_iter().filter(|p|p.replaces_forest()) {
        for y in (plot.y..plot.y+plot.height).step_by(2) {
            for x in (plot.x..plot.x+plot.width).step_by(2) {
                if [(0,0),(1,0),(0,1),(1,1)].into_iter().all(|(dx,dy)|plot.covers(x+dx,y+dy)) {
                    cells.insert((x.div_euclid(2),y.div_euclid(2)));
                }
            }
        }
    }
    cells
}

/// Borrow the current map's already-coloured terrain only while rasterizing a plot.
pub(super) struct Street<'a> {
    pub(super) map: &'a crate::RuntimeMapCatalogSnapshot,
    pub(super) tileset: &'a crate::RuntimeTilesetCatalogSnapshot,
    pub(super) layout: &'a [u8],
    pub(super) tiles: &'a [BattleTransitionTile],
}

#[cfg(feature = "voxel-view")]
type Waterfront = (i32, i32, usize, usize, Vec<[u8; 3]>);

/// Atlas origins are in native 8px tiles. The dimensions and RGB rows are
/// in pixels. Modelled fixtures get their own lighting on the 3D mesh.
#[cfg(feature = "voxel-view")]
pub(super) fn waterfront(
    map: &crate::RuntimeMapCatalogSnapshot,
    tileset: &crate::RuntimeTilesetCatalogSnapshot,
    time: &str,
) -> impl Iterator<Item = Waterfront> {
    plots::build(map, tileset)
        .into_iter()
        .filter_map(move |plot| {
            let rgb = art::waterfront(plot, time)?;
            Some((
                plot.x,
                plot.y,
                plot.width as usize * 8,
                plot.height as usize * 8,
                rgb,
            ))
        })
}

struct Cell {
    rgba: [[u8; 4]; 64],
    transition: BattleTransitionTile,
    overhead: bool,
}

impl Cell {
    fn transfer(&self, tile: &mut BattleTransitionTile, priority: bool) {
        if !priority {
            tile.clone_from(&self.transition);
            return;
        }
        // On a battle flash, index zero is also the transparent mask.
        // Keep exactly the eave's native silhouette across that handoff.
        tile.palette = self.transition.palette;
        for (index, &ink) in tile.indices.iter_mut().zip(&self.transition.indices) {
            if *index != 0 {
                *index = ink.max(1);
            }
        }
    }

    fn blit(&self, slot: usize, data: &mut [u8], priority_only: bool, reveal: bool) {
        let columns = CLASSIC_SCROLL_TILES_X as usize;
        let left = slot % columns * 8;
        let top = slot / columns * 8;
        for (i, row) in self.rgba.as_chunks::<8>().0.iter().enumerate() {
            let dest = ((top + i) * columns * 8 + left) * 4;
            let target = &mut data[dest..dest + 32];
            if self.overhead {
                for (dst, src) in target.as_chunks_mut::<4>().0.iter_mut().zip(row) {
                    if src[3] != 0 {
                        dst.copy_from_slice(src);
                        // The complete tower is already on the ground layer.
                        // Only soften its foreground copy over passing actors.
                        if priority_only && reveal {
                            dst[3] = 54;
                        }
                    }
                }
            } else if priority_only {
                for (dst, src) in target.as_chunks_mut::<4>().0.iter_mut().zip(row) {
                    if dst[3] != 0 {
                        dst[..3].copy_from_slice(&src[..3]);
                    }
                }
            } else {
                target.copy_from_slice(row.as_flattened());
            }
        }
    }
}

struct Blit {
    slot: usize,
    building: usize,
    offset: usize,
    priority: bool,
}

struct Building {
    source: usize,
    plot: plots::Plot,
    cells: Vec<Cell>,
    fixtures: Option<std::sync::Arc<nightlife::Fixtures>>,
}

impl Building {
    fn draw(&mut self, time: &str, street: &Street<'_>) {
        let (pixels, mut fixtures) = art::on_street(self.plot, time, street);
        let silhouette = std::mem::take(&mut fixtures.silhouette);
        self.fixtures = Some(std::sync::Arc::new(fixtures));
        let width = self.plot.width as usize;
        let height = self.plot.height as usize;
        self.cells.reserve(width * height);
        for y in 0..height {
            for x in 0..width {
                let rgb =
                    std::array::from_fn(|i| pixels[(y * 8 + i / 8) * width * 8 + x * 8 + i % 8]);
                let mut transition = BattleTransitionTile {
                    priority_from_row: None,
                    indices: [0; 64],
                    palette: [[0; 3]; 4],
                };
                cave_pixels::reduce(&rgb, &mut transition);
                let overhead = self.plot.overhead(y as i32);
                let rgba = std::array::from_fn(|i| {
                    let [r, g, b] = rgb[i];
                    let at = (self.plot.crop as usize + y * 8 + i / 8) * width * 8 + x * 8 + i % 8;
                    [r, g, b, if !overhead || silhouette[at] { 255 } else { 0 }]
                });
                self.cells.push(Cell {
                    rgba,
                    transition,
                    overhead,
                });
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Cache {
    scene: Option<u64>,
    fields: Vec<[i32; 2]>,
    buildings: Vec<Building>,
    origin: Option<(i16, i16)>,
    owners: Vec<Option<usize>>,
    painted: Vec<Blit>,
    pub(super) has_eaves: bool,
}

impl Cache {
    /// Whether a building occupies this slot in the current scrolling surface.
    pub(super) fn covers(&self, slot: usize) -> bool {
        self.owners.get(slot).is_some_and(Option::is_some)
    }

    /// Building cutouts already shade their own terrain. Test the full plot,
    /// including the ring just outside the scrolling surface used by floor light.
    pub(super) fn shades_ground(
        &self,
        sources: &[ResolvedRenderSource<'_>],
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
    ) -> bool {
        let owns = |id: usize, plot: plots::Plot| {
            std::ptr::eq(&sources[id], source) && shades_at(plot, x, y)
        };
        self.buildings
            .iter()
            .any(|building| owns(building.source, building.plot))
    }

    /// The scene key covers each connected map's blocks, offset and effective
    /// time of day. Ordinary camera steps only change the window into that art.
    pub(super) fn begin(
        &mut self,
        key: u64,
        sources: &[ResolvedRenderSource<'_>],
        start_x: i16,
        start_y: i16,
        snow: bool,
    ) -> bool {
        self.painted.clear();
        self.has_eaves = false;
        if self.scene != Some(key) {
            self.scene = Some(key);
            self.origin = None;
            self.buildings.clear();
            self.fields.clear();
            for (source, region) in sources.iter().enumerate() {
                if !region.map.map_name.starts_with("Mn") {
                    continue;
                }
                if source == 0 {
                    self.fields = nightlife::prairie_fields(region);
                }
                for mut plot in plots::build(region.map, region.tileset) {
                    // Rainy River's five pressure ridges are separate scenery
                    // plots atop native solid rocks/evergreens, not ice glyphs
                    // in the shared forest bank. In a thaw, omit the overlay
                    // entirely so the authored vegetation and boulder show.
                    // Their collision and winter rendering remain unchanged.
                    if !snow && plot.kind == plots::Kind::PressureRidge {
                        continue;
                    }
                    plot.snow = snow;
                    self.buildings.push(Building {
                        source,
                        plot,
                        cells: Vec::new(),
                        fixtures: None,
                    });
                }
            }
        }
        if self.origin != Some((start_x, start_y)) {
            self.origin = Some((start_x, start_y));
            self.clip(
                sources,
                i32::from(start_x) - i32::from(CLASSIC_SCROLL_HALO_TILES),
                i32::from(start_y) - i32::from(CLASSIC_SCROLL_HALO_TILES),
            );
        }
        !self.owners.is_empty()
    }

    fn clip(&mut self, sources: &[ResolvedRenderSource<'_>], left: i32, top: i32) {
        let width = i32::from(CLASSIC_SCROLL_TILES_X);
        let height = i32::from(CLASSIC_SCROLL_TILES_Y);
        self.owners.clear();
        for (id, building) in self.buildings.iter().enumerate() {
            let source = &sources[building.source];
            let plot = building.plot;
            let x = source.origin_x + plot.x - left;
            let y = source.origin_y + plot.y - top;
            let columns = x.max(0)..(x + plot.width).min(width);
            let rows = y.max(0)..(y + plot.height).min(height);
            if columns.is_empty() || rows.is_empty() {
                continue;
            }
            self.owners.resize((width * height) as usize, None);
            for row in rows {
                for col in columns.clone() {
                    if !plot.covers(col + left - source.origin_x, row + top - source.origin_y) {
                        continue;
                    }
                    // The active map owns its whole rectangle. Connected
                    // regions can overlap one another beyond that rectangle.
                    if building.source != 0
                        && !std::ptr::eq(
                            source,
                            resolved_render_source_at(sources, left + col, top + row).0,
                        )
                    {
                        continue;
                    }
                    self.owners[(row * width + col) as usize] = Some(id);
                }
            }
        }
    }

    pub(super) fn paint(
        &mut self,
        slot: usize,
        position: (i32, i32),
        time: &str,
        priority: bool,
        tile: &mut BattleTransitionTile,
        street: Street<'_>,
    ) {
        let Some(id) = self.owners[slot] else {
            return;
        };
        if tile.palette == [[0; 3]; 4] {
            return;
        }
        let building = &mut self.buildings[id];
        if building.cells.is_empty() {
            building.draw(time, &street);
        }
        let plot = building.plot;
        let (x, y) = position;
        let offset = ((y - plot.y) * plot.width + x - plot.x) as usize;
        let cell = &building.cells[offset];
        // Keep the underlying lake or path intact for the surface painter.
        // The two layers share the same pixel silhouette over moving actors.
        if !cell.overhead {
            cell.transfer(tile, priority);
        }
        let priority = priority || cell.overhead;
        self.has_eaves |= priority;
        self.painted.push(Blit {
            slot,
            building: id,
            offset,
            priority,
        });
    }

    /// After waves bind to the real lake, give battle transitions the same
    /// foreground shape as the overworld. Index zero passes the actor through.
    pub(super) fn finish_overhead(&self, data: &[u8], tiles: &mut [BattleTransitionTile]) {
        let columns = CLASSIC_SCROLL_TILES_X as usize;
        for paint in &self.painted {
            let cell = &self.buildings[paint.building].cells[paint.offset];
            if !cell.overhead || cell.rgba.iter().all(|pixel| pixel[3] == 0) {
                continue;
            }
            let top = paint.slot / columns * 8;
            let left = paint.slot % columns * 8;
            let colors = std::array::from_fn(|i| {
                let at = ((top + i / 8) * columns * 8 + left + i % 8) * 4;
                [data[at], data[at + 1], data[at + 2]]
            });
            let tile = &mut tiles[paint.slot];
            cave_pixels::reduce(&colors, tile);
            tile.priority_from_row = Some(0);
            for (ink, pixel) in tile.indices.iter_mut().zip(&cell.rgba) {
                *ink = if pixel[3] == 0 { 0 } else { (*ink).max(1) };
            }
        }
    }

    pub(super) fn blit(&self, data: &mut [u8], priority_only: bool) {
        for paint in &self.painted {
            if !priority_only || paint.priority {
                let building = &self.buildings[paint.building];
                let cell = &building.cells[paint.offset];
                let split_rock = building.plot.kind == plots::Kind::Beacon
                    && building.plot.seed == 0;
                cell.blit(paint.slot, data, priority_only, split_rock);
            }
        }
    }
}

fn shades_at(plot: plots::Plot, x: i32, y: i32) -> bool {
    let rows = match plot.kind {
        plots::Kind::Beacon => plot.height,
        plots::Kind::Stall => return false,
        _ if plot.full_height != plot.height * 8 => return false,
        _ => plot.height,
    };
    (plot.x..plot.x + plot.width).contains(&x)
        && (plot.y..plot.y + rows).contains(&y)
        && plot.covers(x, y)
}

#[cfg(test)]
mod tests {
    use super::plots::{Kind, Plot};
    use super::{BattleTransitionTile, CLASSIC_SCROLL_TILES_X, Cell, shades_at};

    #[test]
    fn shadow_exemption_stops_at_the_house_and_beacon_edges() {
        let studio = Plot {
            x: 16,
            y: 24,
            width: 8,
            height: 8,
            full_height: 64,
            crop: 0,
            rear_inset: 0,
            door: 24,
            double: false,
            seed: 1,
            snow: false,
            kind: Kind::House,
        };
        assert!(shades_at(studio, 16, 24) && shades_at(studio, 23, 31));
        for (x, y) in [(15, 24), (24, 24), (16, 23), (16, 32)] {
            assert!(!shades_at(studio, x, y));
        }
        let tower = Plot {
            x: 28,
            y: 36,
            height: 20,
            full_height: 160,
            kind: Kind::Beacon,
            ..studio
        };
        assert!(shades_at(tower, 28, 36) && shades_at(tower, 35, 47));
        assert!(shades_at(tower, 28, 48));
        assert!(!shades_at(tower, 28, 56));
        assert!(!shades_at(
            Plot {
                kind: Kind::Stall,
                ..studio
            },
            16,
            24
        ));
    }

    #[test]
    fn tower_rails_leave_the_same_openings_over_water_and_actors() {
        let ink = [73, 60, 66, 255];
        let cell = Cell {
            rgba: std::array::from_fn(|i| if i % 8 == 3 { ink } else { [0; 4] }),
            overhead: true,
            transition: BattleTransitionTile {
                priority_from_row: None,
                indices: [0; 64],
                palette: [[0; 3]; 4],
            },
        };
        let stride = CLASSIC_SCROLL_TILES_X as usize * 8 * 4;
        for (priority, ground) in [(false, [41, 89, 133, 255]), (true, [0; 4])] {
            let mut layer = ground.repeat(stride * 2);
            cell.blit(0, &mut layer, priority, false);
            for row in layer.chunks_exact(stride) {
                assert_eq!(row[..12], ground.repeat(3));
                assert_eq!(row[12..16], ink);
                assert_eq!(row[16..32], ground.repeat(4));
            }
        }
    }

    #[test]
    fn farm_eave_keeps_its_native_mask_on_the_lcd_and_during_a_flash() {
        let cell = Cell {
            rgba: [[94, 47, 32, 255]; 64],
            overhead: false,
            transition: BattleTransitionTile {
                priority_from_row: None,
                indices: [0; 64],
                palette: [[94, 47, 32]; 4],
            },
        };
        let mut tile = BattleTransitionTile {
            priority_from_row: Some(0),
            indices: std::array::from_fn(|i| (i % 4) as u8),
            palette: [[32; 3]; 4],
        };
        let source = tile.indices;
        cell.transfer(&mut tile, true);
        assert_eq!(tile.priority_from_row, Some(0));
        assert_eq!(tile.indices.map(|i| i == 0), source.map(|i| i == 0));

        let stride = CLASSIC_SCROLL_TILES_X as usize * 8 * 4;
        let mut overlay = vec![0; stride * 8];
        overlay[4..8].copy_from_slice(&[0, 0, 0, 255]);
        cell.blit(0, &mut overlay, true, false);
        assert_eq!(&overlay[..4], &[0; 4]);
        assert_eq!(&overlay[4..8], &cell.rgba[1]);
        assert!(overlay[8..].iter().all(|&b| b == 0));
    }
}
