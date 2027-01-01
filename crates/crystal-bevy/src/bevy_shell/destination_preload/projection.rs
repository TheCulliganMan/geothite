//! Project predicted terrain using immutable source art. Only publication
//! needs access to the live seasonal cache and Bevy's image collection.

use std::cell::LazyCell;
use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use bevy::asset::Assets;
use bevy::image::Image;
use bevy::math::IVec2;
use crystal_assets::AssetRoot;
use crystal_core::northstar::winter_water::Phase;
use crystal_render_api::{VisualTile, VisualWorldFrame};
use crystal_runtime::CrystalRuntime;

use crate::bevy_shell::{
    ResolvedRenderSource, TilesetArt, VisualWorldWindow, authored_visual_sources,
    minnesota_field_ink::{self, VisualSeasonCache}, outdoor_weather_policy::Ground,
    resolved_visual_render_source_at, source_tile_art, source_window::Slide,
};

#[derive(Clone, Copy)]
pub(super) struct View {
    pub window: VisualWorldWindow,
    pub ground: Ground,
    pub frame: u64,
    pub sparse: bool,
}

pub(super) struct Grid {
    tiles: Vec<VisualTile>,
    slide: Option<Slide>,
    sparse: bool,
    swatches: Vec<([u8; 256], Vec<usize>)>,
    water: [Vec<usize>; 2],
}

impl Grid {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn retire(self) {
        crate::bevy_shell::source_window::retire(self.tiles);
    }

    /// Bind shared image IDs after checking that the request still matches.
    pub(super) fn publish(
        mut self,
        previous: Option<&mut Arc<VisualWorldFrame>>,
        cache: &mut VisualSeasonCache,
        images: &mut Assets<Image>,
        root: &AssetRoot,
        frame: u64,
    ) -> Result<(Vec<VisualTile>, Option<Slide>)> {
        for (pixels, slots) in self.swatches {
            let handle = cache.swatch(pixels, images);
            for slot in slots {
                self.tiles[slot].texture = handle.clone();
            }
        }
        for (slots, period) in self.water.into_iter().zip(["day", "nite"]) {
            if !slots.is_empty() {
                let (handle, family) = cache.thaw_animation(period, frame, root, images)?;
                for slot in slots {
                    self.tiles[slot].texture = handle.clone();
                    self.tiles[slot].animation_frames = Some(Arc::clone(&family));
                }
            }
        }
        if self.sparse && let Some(slide) = &self.slide {
            let old = previous.context("missing overlapping terrain for predicted strip")?;
            // Another reader may have acquired the frame during projection.
            let tiles = match Arc::get_mut(old) {
                Some(frame) => std::mem::take(&mut frame.tiles),
                None => old.tiles.clone(),
            };
            self.tiles = slide.finish(tiles, self.tiles);
        }
        Ok((self.tiles, self.slide))
    }
}

pub(super) fn build(
    view: View,
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    snapshot: &crate::RuntimeShellSnapshot,
    sources: &[ResolvedRenderSource<'_>],
    sheets: &[Arc<TilesetArt>],
    previous: Option<&VisualWorldFrame>,
) -> Result<Grid> {
    let window = view.window;
    let capacity = window.size.element_product() as usize;
    let slide = previous.and_then(|old| {
        if cfg!(target_arch = "wasm32") || !old.map_id.starts_with("Mn")
            || old.grid_size != window.size || old.tiles.len() != capacity
        {
            return None;
        }
        let animated = old.tiles.iter().enumerate()
            .filter_map(|(slot, tile)| tile.animation_frames.is_some().then_some(slot));
        Slide::new(old.grid_origin, window, animated)
    });
    let sparse = view.sparse && slide.is_some();
    let count = slide.as_ref().filter(|_| sparse).map_or(capacity, Slide::refresh_count);
    let mut tiles = Vec::with_capacity(count);
    let mut visual = authored_visual_sources::Projection::prepare(runtime, sources);
    let restless = snapshot.progression.active_engine_flags.contains("ENGINE_FOREST_IS_RESTLESS");
    let art_by_map: HashMap<_, _> = sources.iter().zip(sheets).map(|(source, sheet)| {
        let art = sheet.as_ref();
        let classic = LazyCell::new(move || {
            minnesota_field_ink::sheet(source, &art.transition_tiles, &art.metatile_layout, view.ground)
        });
        let phase = if source.map.map_name == snapshot.overworld.map_name
            && snapshot.seasonal_water != Phase::Native
        {
            snapshot.seasonal_water
        } else if view.ground == Ground::Snow {
            Phase::Frozen
        } else {
            Phase::Open
        };
        (source.map.map_name.as_str(), (art, classic, phase))
    }).collect();
    let mut swatches: Vec<([u8; 256], Vec<usize>)> = Vec::new();
    let mut colors = HashMap::new();
    let mut water = [Vec::new(), Vec::new()];
    for row in 0..window.size.y {
        for column in 0..window.size.x {
            let point = window.origin + IVec2::new(column as i32, row as i32);
            if sparse {
                if slide.as_ref().is_some_and(|plan| !plan.needs_refresh(column as usize, row as usize)) {
                    continue;
                }
            } else if let Some(old) = previous {
                let p = point - old.grid_origin;
                if p.min_element() >= 0 && p.as_uvec2().cmplt(old.grid_size).all() {
                    let tile = &old.tiles[p.y as usize * old.grid_size.x as usize + p.x as usize];
                    if tile.animation_frames.is_none() {
                        tiles.push(VisualTile { column, row, ..tile.clone() });
                        continue;
                    }
                }
            }
            let (source, x, y) = resolved_visual_render_source_at(sources, point.x, point.y);
            let (art, classic, phase) = &art_by_map[source.map.map_name.as_str()];
            let (block, sx, sy, index, texture, priority, _) =
                source_tile_art(source, art, x, y, view.frame, restless)?;
            let bank = &source.tileset.tileset_id;
            let mut shape = visual.source(root, bank, block, sx, sy, index)?;
            art.rooms.shape(source, x, y, &mut shape, block, index);
            visual.duluth_home(&source.map.map_name, [x, y], block, index, &mut shape);
            authored_visual_sources::Projection::farm_plot_source(
                &source.map.map_name, bank, x, y, block, sx, sy, index, &mut shape,
            );
            authored_visual_sources::Projection::fallen_cedar_source(
                source.map, source.tileset, &art.metatile_layout, x, y, block, sx, sy, index, &mut shape,
            );
            let (index, texture) = authored_visual_sources::boundary_water(
                bank, art, &shape, index, view.frame,
            ).unwrap_or((index, texture));
            let painted = art.transition_tiles.get(index as usize).and_then(|tile| {
                VisualSeasonCache::pixels(
                    source, classic, tile.clone(), block, sx, sy, index, [x, y], *phase, &mut shape,
                )
            });
            let animation_frames = if shape.tileset_id.as_ref() == "mn_live_water" {
                let night = matches!(source.art_key.time_of_day.as_str(), "nite" | "night");
                water[usize::from(night)].push(tiles.len());
                None
            } else if let Some(pixels) = painted {
                // Keep first-use order for deterministic handle allocation.
                let slot = colors.entry(pixels).or_insert_with(|| {
                    swatches.push((pixels, Vec::new()));
                    swatches.len() - 1
                });
                swatches[*slot].1.push(tiles.len());
                None
            } else {
                art.animated_tiles.get(&(index as usize))
                    .filter(|a| !a.frames.is_empty())
                    .map(|a| Arc::clone(&a.frames))
            };
            tiles.push(VisualTile { column, row, source: shape, texture, priority, animation_frames });
        }
    }
    Ok(Grid { tiles, slide, sparse, swatches, water })
}
