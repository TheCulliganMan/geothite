//! A small, actor-free view of the actual encounter neighborhood. This also
//! works when entering 3D during a fight, with no preceding field camera.
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, IVec2, Image, Res, ResMut, Vec2};
use bevy::render::render_resource::{Extent3d, TextureDimension};
use crystal_render_api::{
    VisualBattleField, VisualBattleFieldOrigin, VisualBattleFrame, VisualOutdoorWeather,
    VisualWorldFrame,
};

use super::{RenderedViewport, SOURCE_TILE_SIZE, TILE_SIZE};

pub(super) fn publish(
    battle: Res<VisualBattleFrame>,
    rendered: Res<RenderedViewport>,
    weather: Option<Res<VisualOutdoorWeather>>,
    mut images: ResMut<Assets<Image>>,
    mut field: ResMut<VisualBattleField>,
) {
    let Some(origin) = battle.field.filter(|_| battle.active) else {
        if field.source.is_some() {
            field.source = None;
        }
        return;
    };
    if field
        .source
        .as_ref()
        .is_some_and(|(key, grid)| *key == origin && grid.map_id == battle.map_id)
    {
        return;
    }
    field.source = capture(&battle, origin, &rendered, weather.as_deref(), &mut images)
        .map(|grid| (origin, Arc::new(grid)));
}

fn capture(
    battle: &VisualBattleFrame,
    origin: VisualBattleFieldOrigin,
    rendered: &RenderedViewport,
    weather: Option<&VisualOutdoorWeather>,
    images: &mut Assets<Image>,
) -> Option<VisualWorldFrame> {
    if !rendered.visual_world_enabled
        || rendered.map_name.as_deref() != Some(battle.map_id.as_ref())
    {
        return None;
    }
    let map_size = rendered.source_map_size_core_tiles?;
    let atlas = images.get(rendered.visual_world_texture.as_ref()?)?;
    let source_size = rendered.visual_world_grid_size;
    let source = rendered.visual_world_grid_origin;
    let cell = origin.core_tile * 2;
    let lo = source.max(IVec2::ZERO);
    let hi = (source + source_size.as_ivec2()).min(map_size.as_ivec2() * 2);
    if cell.cmplt(lo).any() || (cell + IVec2::ONE).cmpge(hi).any() {
        return None;
    }
    // Preserve complete 4x4 metatiles. At the edge of a room bias the
    // window inward instead of treating its repeated border as scenery.
    let size = (hi - lo).min(IVec2::splat(32));
    let start = ((cell / 4) * 4 - IVec2::splat(16)).clamp(lo, hi - size);
    let offset = (start - source).as_uvec2();
    let size = size.as_uvec2();
    let mut tiles = Vec::with_capacity((size.x * size.y) as usize);
    for row in 0..size.y {
        for column in 0..size.x {
            let x = offset.x + column;
            let y = offset.y + row;
            let mut tile = rendered
                .visual_tiles
                .get((y * source_size.x + x) as usize)?
                .clone();
            if (tile.column, tile.row) != (x, y) {
                return None;
            }
            tile.column = column;
            tile.row = row;
            tiles.push(tile);
        }
    }

    // Copy the composed pixels, including local signs, seasonal surfaces
    // and window treatments, before the walking compositor reuses its atlas.
    let pixels = atlas.data.as_deref()?;
    let texels = SOURCE_TILE_SIZE as u32;
    if atlas.size() != source_size * texels {
        return None;
    }
    let extent = size * texels;
    let corner = offset * texels;
    let mut data = Vec::with_capacity((extent.x * extent.y * 4) as usize);
    for row in corner.y..corner.y + extent.y {
        let first = ((row * atlas.width() + corner.x) * 4) as usize;
        data.extend_from_slice(pixels.get(first..first + extent.x as usize * 4)?);
    }
    let mut image = Image::new(
        Extent3d {
            width: extent.x,
            height: extent.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        atlas.texture_descriptor.format,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Some(VisualWorldFrame {
        active: true,
        map_id: battle.map_id.clone(),
        source_map_size_core_tiles: Some(map_size),
        source_regions: rendered.visual_source_regions.clone(),
        jump_ledges: rendered.visual_jump_ledges.clone(),
        terrace_datum: rendered.visual_terrace_datum.clone(),
        canopy_stage: weather.map_or_else(Default::default, |w| w.canopy.stage),
        snow_ground: weather.and_then(|w| w.snow_ground),
        terrain_revision: rendered.visual_tiles_revision?,
        grid_origin: start,
        grid_size: size,
        tile_size: Vec2::splat(TILE_SIZE),
        viewport_size: size.as_vec2() * TILE_SIZE,
        map_texture: images.add(image),
        tiles,
        ..Default::default()
    })
}
