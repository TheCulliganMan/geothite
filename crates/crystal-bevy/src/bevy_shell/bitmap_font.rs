fn bitmap_font_2bpp_tile_handle(
    data: &[u8],
    tile_index: usize,
    images: &mut Assets<Image>,
) -> Result<Handle<Image>> {
    let offset = tile_index
        .checked_mul(16)
        .context("font tile offset overflow")?;
    let tile = data
        .get(offset..offset + 16)
        .with_context(|| format!("font 2bpp tile {tile_index} is missing"))?;
    let mut pixels = vec![0_u8; BITMAP_FONT_TILE_SIZE * BITMAP_FONT_TILE_SIZE * 4];
    for row in 0..BITMAP_FONT_TILE_SIZE {
        let lo = tile[row * 2];
        let hi = tile[row * 2 + 1];
        for col in 0..BITMAP_FONT_TILE_SIZE {
            let bit = 1 << (7 - col);
            let level = ((hi & bit != 0) as u8) << 1 | (lo & bit != 0) as u8;
            if level == 0 {
                continue;
            }
            let target = (row * BITMAP_FONT_TILE_SIZE + col) * 4;
            pixels[target] = 0;
            pixels[target + 1] = 0;
            pixels[target + 2] = 0;
            pixels[target + 3] = 255;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: BITMAP_FONT_TILE_SIZE as u32,
            height: BITMAP_FONT_TILE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(images.add(image))
}

fn bitmap_font_tile_handle(
    source: &image::RgbaImage,
    tile_index: usize,
    tiles_per_row: usize,
    images: &mut Assets<Image>,
) -> Result<Handle<Image>> {
    let source_width = source.width() as usize;
    let source_height = source.height() as usize;
    let source_x = (tile_index % tiles_per_row) * BITMAP_FONT_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * BITMAP_FONT_TILE_SIZE;
    if source_x + BITMAP_FONT_TILE_SIZE > source_width
        || source_y + BITMAP_FONT_TILE_SIZE > source_height
    {
        anyhow::bail!(
            "bitmap font tile {} is outside source dimensions {}x{}",
            tile_index,
            source_width,
            source_height
        );
    }
    let mut data = vec![0_u8; BITMAP_FONT_TILE_SIZE * BITMAP_FONT_TILE_SIZE * 4];
    for row in 0..BITMAP_FONT_TILE_SIZE {
        for col in 0..BITMAP_FONT_TILE_SIZE {
            let pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            let [r, g, b, a] = pixel.0;
            let target = (row * BITMAP_FONT_TILE_SIZE + col) * 4;
            // Crystal's font PNG is a 2-bit grayscale sheet: white is the
            // transparent paper/background and dark pixels are the glyph.
            // Treating bright pixels as opaque (the old condition) produced
            // black rectangles around every letter in dialogue and YES/NO
            // prompts.  Match the TypeScript font normalizer by discarding
            // near-white pixels and retaining the glyph levels.
            if bitmap_font_glyph_pixel(r, g, b, a) {
                data[target] = 0;
                data[target + 1] = 0;
                data[target + 2] = 0;
                data[target + 3] = 255;
            } else {
                data[target + 3] = 0;
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: BITMAP_FONT_TILE_SIZE as u32,
            height: BITMAP_FONT_TILE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(images.add(image))
}

fn load_window_frame_art(
    asset_root: &AssetRoot,
    frame_id: u8,
    images: &mut Assets<Image>,
) -> Result<WindowFrameArt> {
    let palette_path = asset_root
        .runtime_assets()
        .join("gfx/stats/party_menu_bg.pal");
    let palette_source = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read textbox palette {}", palette_path.display()))?;
    let palette = parse_palette_file(&palette_source, None)?
        .into_iter()
        .next()
        .with_context(|| format!("textbox palette {} is empty", palette_path.display()))?;
    load_window_frame_art_with_palette(asset_root, frame_id, &palette, images)
}

fn load_window_frame_art_with_palette(
    asset_root: &AssetRoot,
    frame_id: u8,
    palette: &Palette,
    images: &mut Assets<Image>,
) -> Result<WindowFrameArt> {
    anyhow::ensure!(
        (1..=8).contains(&frame_id),
        "invalid textbox frame {frame_id}"
    );
    let frame_path = asset_root
        .runtime_assets()
        .join(format!("gfx/frames/{frame_id}.png"));
    let source = crate::open_runtime_image(&frame_path)
        .with_context(|| format!("load battle window frame {}", frame_path.display()))?
        .to_rgba8();
    let expected_width = BITMAP_FONT_TILE_SIZE * 3;
    let expected_height = BITMAP_FONT_TILE_SIZE * 2;
    if source.width() as usize != expected_width || source.height() as usize != expected_height {
        anyhow::bail!(
            "battle window frame {} has invalid dimensions {}x{}; expected {}x{}",
            frame_path.display(),
            source.width(),
            source.height(),
            expected_width,
            expected_height
        );
    }
    Ok(WindowFrameArt {
        top_left: window_frame_tile(&source, &palette, 0, 0, images)?,
        top_edge: window_frame_tile(&source, &palette, 1, 0, images)?,
        top_right: window_frame_tile(&source, &palette, 2, 0, images)?,
        side_edge: window_frame_tile(&source, &palette, 0, 1, images)?,
        bottom_left: window_frame_tile(&source, &palette, 1, 1, images)?,
        bottom_right: window_frame_tile(&source, &palette, 2, 1, images)?,
    })
}

fn window_frame_tile(
    source: &image::RgbaImage,
    palette: &Palette,
    tile_x: usize,
    tile_y: usize,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let mut data = vec![0_u8; BITMAP_FONT_TILE_SIZE * BITMAP_FONT_TILE_SIZE * 4];
    let source_x = tile_x * BITMAP_FONT_TILE_SIZE;
    let source_y = tile_y * BITMAP_FONT_TILE_SIZE;
    for row in 0..BITMAP_FONT_TILE_SIZE {
        for col in 0..BITMAP_FONT_TILE_SIZE {
            let pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            let target = (row * BITMAP_FONT_TILE_SIZE + col) * 4;
            let color = palette[palette_index_from_gray(pixel[0])];
            data[target..target + 3].copy_from_slice(&color);
            data[target + 3] = 255;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: BITMAP_FONT_TILE_SIZE as u32,
            height: BITMAP_FONT_TILE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::splat(TILE_SIZE),
    })
}

fn bitmap_font_char_map() -> HashMap<char, u16> {
    let mut map = HashMap::new();
    map.insert(' ', 0x7f);
    for (index, ch) in "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().enumerate() {
        map.insert(ch, 0x80 + index as u16);
    }
    for (index, ch) in "abcdefghijklmnopqrstuvwxyz".chars().enumerate() {
        map.insert(ch, 0xa0 + index as u16);
    }
    for index in 0..10 {
        map.insert(char::from(b'0' + index as u8), 0xf6 + index as u16);
    }
    for (ch, tile_id) in [
        ('(', 0x9a),
        (')', 0x9b),
        ('“', 0x72),
        ('”', 0x73),
        (':', 0x9c),
        (';', 0x9d),
        ('[', 0x9e),
        (']', 0x9f),
        ('\'', 0xe0),
        ('-', 0xe3),
        ('?', 0xe6),
        ('!', 0xe7),
        ('.', 0xe8),
        ('&', 0xe9),
        ('é', 0xea),
        ('É', 0xea),
        ('Ä', 0xc0),
        ('Ö', 0xc1),
        ('Ü', 0xc2),
        ('ä', 0xc3),
        ('ö', 0xc4),
        ('ü', 0xc5),
        ('×', 0xf1),
        ('/', 0xf3),
        (',', 0xf4),
        ('>', 0xed),
        ('<', 0x71),
        ('◀', 0x71),
        ('▷', 0xec),
        ('▶', 0xed),
        ('▼', 0xee),
        ('▲', 0x61),
        ('♂', 0xef),
        ('♀', 0xf5),
        ('¥', 0xf0),
        ('№', 0x74), // font_battle_extra: source number symbol
        ('☎', 0x62),
        ('…', 0x75),
        ('—', 0x7a),
        ('–', 0x7a),
        ('┌', 0x79),
        ('─', 0x7a),
        ('┐', 0x7b),
        ('│', 0x7c),
        ('└', 0x7d),
        ('┘', 0x7e),
        ('#', 0x54),
        ('_', 0x5f),
        ('=', 0x3d),
        ('+', 0x2b),
        ('"', 0x73),
    ] {
        map.insert(ch, tile_id);
    }
    for (ch, tile_id) in [
        ('\u{e105}', 0xe1), // <PK>
        ('\u{e106}', 0xe2), // <MN>
        ('\u{e107}', 0xf2), // <DOT>
        ('\u{e108}', 0x70), // <PO>
        ('\u{e109}', 0x71), // <KE>
        ('\u{e10a}', 0x6e), // <LV>
        ('\u{e10b}', 0x73), // <ID>
        ('\u{e110}', 0x5d), // battle caught marker (literal tile, not a text command)
        ('\u{e120}', 0xd0), // 'd
        ('\u{e121}', 0xd1), // 'l
        ('\u{e122}', 0xd2), // 'm
        ('\u{e123}', 0xd3), // 'r
        ('\u{e124}', 0xd4), // 's
        ('\u{e125}', 0xd5), // 't
        ('\u{e126}', 0xd6), // 'v
    ] {
        map.insert(ch, tile_id);
    }
    map
}

/// Apply PlaceString command expansions and source single-tile contractions.
/// Private-use characters preserve these glyphs until bitmap lookup.
fn normalize_bitmap_font_text(text: &str) -> String {
    [
        ("<TRAINER>", "TRAINER"),
        ("<ROCKET>", "ROCKET"),
        ("<PKMN>", "\u{e105}\u{e106}"),
        ("<POKE>", "\u{e108}\u{e109}"),
        ("<PC>", "PC"),
        ("<TM>", "TM"),
        ("<PK>", "\u{e105}"),
        ("<MN>", "\u{e106}"),
        ("<DOT>", "\u{e107}"),
        ("<PO>", "\u{e108}"),
        ("<KE>", "\u{e109}"),
        ("<LV>", "\u{e10a}"),
        ("<ID>", "\u{e10b}"),
        ("<……>", "……"),
        ("'d", "\u{e120}"),
        ("'l", "\u{e121}"),
        ("'m", "\u{e122}"),
        ("'r", "\u{e123}"),
        ("'s", "\u{e124}"),
        ("'t", "\u{e125}"),
        ("'v", "\u{e126}"),
    ]
    .into_iter()
    .fold(text.to_string(), |normalized, (token, replacement)| {
        normalized.replace(token, replacement)
    })
    .replace('#', "POKé")
}

type Palette = [[u8; 3]; 4];

fn compose_viewport_tiles(
    tile_handles: &[Handle<Image>],
    existing: Option<Handle<Image>>,
    images: &mut Assets<Image>,
) -> Handle<Image> {
    compose_tile_grid(
        tile_handles,
        VIEWPORT_TILES_X as usize,
        VIEWPORT_TILES_Y as usize,
        existing,
        images,
    )
}

fn compose_tile_grid(
    tile_handles: &[Handle<Image>],
    grid_width: usize,
    grid_height: usize,
    existing: Option<Handle<Image>>,
    images: &mut Assets<Image>,
) -> Handle<Image> {
    // Keep the retained LCD at its native 160x144 resolution. The sprite is
    // displayed at PLAYFIELD_WIDTH x PLAYFIELD_HEIGHT with nearest sampling,
    // so expanding every source texel 4x4 on the CPU only creates sixteen
    // times more composition and upload work without changing a visible pixel.
    let width = grid_width * SOURCE_TILE_SIZE;
    let height = grid_height * SOURCE_TILE_SIZE;
    let data_len = width * height * 4;
    let mut data = existing
        .as_ref()
        .and_then(|handle| images.get_mut(handle))
        .map(|mut image| image.data.take().unwrap_or_default())
        .unwrap_or_default();
    data.resize(data_len, 0);
    data.fill(0);
    for (tile_index, handle) in tile_handles.iter().enumerate() {
        let Some(tile) = images.get(handle) else {
            continue;
        };
        let tile_x = (tile_index % grid_width) * SOURCE_TILE_SIZE;
        let tile_y = (tile_index / grid_width) * SOURCE_TILE_SIZE;
        for source_y in 0..SOURCE_TILE_SIZE {
            let source_row_start = source_y * SOURCE_TILE_SIZE * 4;
            let source_row_end = source_row_start + SOURCE_TILE_SIZE * 4;
            if source_row_end > tile.data.as_ref().expect("CPU image pixels").len() {
                continue;
            }

            let destination_offset = ((tile_y + source_y) * width + tile_x) * 4;
            data[destination_offset..destination_offset + SOURCE_TILE_SIZE * 4].copy_from_slice(
                &tile.data.as_ref().expect("CPU image pixels")[source_row_start..source_row_end],
            );
        }
    }
    if let Some(handle) = existing {
        if let Some(mut image) = images.get_mut(&handle) {
            image.data = Some(data);
            image.sampler = ImageSampler::nearest();
            return handle;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    crystal_render_api::stream_composed_image(&mut image);
    images.add(image)
}

#[cfg(feature = "voxel-view")]
fn compose_visual_world_tiles<'a>(
    map: &str,
    tile_handles: impl IntoIterator<Item = &'a Handle<Image>>,
    grid_width: usize,
    grid_height: usize,
    existing: Option<marais_atlas::Reuse<'_>>,
    images: &mut Assets<Image>,
) -> (Handle<Image>, bool) {
    let width = grid_width * SOURCE_TILE_SIZE;
    let height = grid_height * SOURCE_TILE_SIZE;
    let data_len = width * height * 4;
    let (existing, slide, read_only) = match existing {
        Some(marais_atlas::Reuse::Owned { handle, slide }) => (Some(handle), slide, None),
        Some(marais_atlas::Reuse::ReadOnly { handle, slide }) => (None, Some(slide), Some(handle)),
        None => (None, None, None),
    };
    let mut data = existing
        .as_ref()
        .and_then(|handle| images.get_mut(handle))
        .filter(|image| {
            image.texture_descriptor.size.width == width as u32
                && image.texture_descriptor.size.height == height as u32
        })
        .map(|mut image| image.data.take().unwrap_or_default())
        .unwrap_or_default();
    // Check the original buffer before resizing. An absent CPU image must
    // be fully repainted even when the source tile records were retained.
    let previous = read_only
        .and_then(|handle| images.get(handle))
        .filter(|image| image.size() == UVec2::new(width as u32, height as u32))
        .and_then(|image| image.data.as_deref())
        .filter(|pixels| pixels.len() == data_len);
    let slide = slide.filter(|plan| {
        (data.len() == data_len || previous.is_some()) && plan.matches_size(grid_width, grid_height)
    });
    let _trace = crystal_voxel_view::loading_trace::span("world.source_pixels", || {
        serde_json::json!({
            "map": map,
            "cells": grid_width * grid_height,
            "updated": slide.map_or(grid_width * grid_height, source_window::Slide::refresh_count),
        })
    });
    if let Some(plan) = slide {
        if let Some(pixels) = previous {
            data = plan.copy_rgba(pixels, SOURCE_TILE_SIZE);
        } else {
            plan.shift_rgba(&mut data, SOURCE_TILE_SIZE);
        }
    }
    data.resize(data_len, 0);
    // Only missing or incomplete rows need a clear.
    const ROW: usize = SOURCE_TILE_SIZE * 4;
    let stride = width * 4;
    let mut handles = tile_handles.into_iter();
    let mut complete = true;
    for y in 0..grid_height {
        for x in 0..grid_width {
            let handle = handles.next();
            if slide.is_some_and(|plan| !plan.needs_refresh(x, y)) {
                continue;
            }
            let pixels = handle
                .and_then(|handle| images.get(handle))
                .and_then(|image| image.data.as_deref())
                .unwrap_or_default();
            let start = y * SOURCE_TILE_SIZE * stride + x * ROW;
            for row in 0..SOURCE_TILE_SIZE {
                let dest = start + row * stride;
                let target = &mut data[dest..dest + ROW];
                if let Some(source) = pixels.get(row * ROW..(row + 1) * ROW) {
                    target.copy_from_slice(source);
                } else {
                    complete = false;
                    target.fill(0);
                }
            }
        }
    }
    if let Some(handle) = existing {
        if let Some(mut image) = images.get_mut(&handle)
            && image.texture_descriptor.size.width == width as u32
            && image.texture_descriptor.size.height == height as u32
        {
            image.data = Some(data);
            image.sampler = ImageSampler::nearest();
            return (handle, complete);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    crystal_render_api::stream_composed_image(&mut image);
    (images.add(image), complete)
}

fn compose_priority_viewport_tiles(
    tile_specs: &[Option<(Handle<Image>, usize)>],
    existing: Option<Handle<Image>>,
    images: &mut Assets<Image>,
) -> Handle<Image> {
    compose_priority_tile_grid(
        tile_specs,
        VIEWPORT_TILES_X as usize,
        VIEWPORT_TILES_Y as usize,
        existing,
        images,
    )
}

fn compose_priority_tile_grid(
    tile_specs: &[Option<(Handle<Image>, usize)>],
    grid_width: usize,
    grid_height: usize,
    existing: Option<Handle<Image>>,
    images: &mut Assets<Image>,
) -> Handle<Image> {
    let width = grid_width * SOURCE_TILE_SIZE;
    let height = grid_height * SOURCE_TILE_SIZE;
    let data_len = width * height * 4;
    let mut data = existing
        .as_ref()
        .and_then(|handle| images.get_mut(handle))
        .map(|mut image| image.data.take().unwrap_or_default())
        .unwrap_or_default();
    data.resize(data_len, 0);
    data.fill(0);
    for (tile_index, spec) in tile_specs.iter().enumerate() {
        let Some((handle, clip_top)) = spec else {
            continue;
        };
        let Some(tile) = images.get(handle) else {
            continue;
        };
        let tile_x = (tile_index % grid_width) * SOURCE_TILE_SIZE;
        let tile_y = (tile_index / grid_width) * SOURCE_TILE_SIZE;
        for source_y in (*clip_top).min(SOURCE_TILE_SIZE)..SOURCE_TILE_SIZE {
            let source_row_start = source_y * SOURCE_TILE_SIZE * 4;
            let source_row_end = source_row_start + SOURCE_TILE_SIZE * 4;
            if source_row_end > tile.data.as_ref().expect("CPU image pixels").len() {
                continue;
            }
            let destination_offset = ((tile_y + source_y) * width + tile_x) * 4;
            data[destination_offset..destination_offset + SOURCE_TILE_SIZE * 4].copy_from_slice(
                &tile.data.as_ref().expect("CPU image pixels")[source_row_start..source_row_end],
            );
        }
    }
    if let Some(handle) = existing {
        if let Some(mut image) = images.get_mut(&handle) {
            image.data = Some(data);
            image.sampler = ImageSampler::nearest();
            return handle;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    crystal_render_api::stream_composed_image(&mut image);
    images.add(image)
}

// The 2D clients need only CPU pixels for tiles, title artwork and partner sheets
// sampled by a compositor. Directly displayed sprites keep default usage.
fn composition_source_usage() -> RenderAssetUsages {
    // A switchable build can reuse these handles in a modeled scene.
    if RETAINED_2D_SURFACES && !cfg!(feature = "voxel-view") {
        RenderAssetUsages::MAIN_WORLD
    } else {
        RenderAssetUsages::default()
    }
}

fn load_tileset_art(
    asset_root: &AssetRoot,
    tileset_id: &str,
    time_of_day: &str,
    palette_map: &[u8],
    images: &mut Assets<Image>,
) -> Result<TilesetArt> {
    #[cfg(feature = "voxel-view")]
    let _trace = crystal_voxel_view::loading_trace::span("world.tileset_decode", || {
        serde_json::json!({"asset": tileset_id, "kind": "immediate"})
    });
    build_tileset_art(asset_root, tileset_id, time_of_day, palette_map, images)
}

fn build_tileset_art(
    asset_root: &AssetRoot,
    tileset_id: &str,
    time_of_day: &str,
    palette_map: &[u8],
    images: &mut impl tileset_images::Store,
) -> Result<TilesetArt> {
    let runtime_assets = asset_root.runtime_assets();
    let metatile_path = runtime_assets
        .join("data/tilesets")
        .join(format!("{tileset_id}_metatiles.bin"));
    let image_path = runtime_assets
        .join("gfx/tilesets")
        .join(format!("{tileset_id}.png"));
    let metatile_layout = crate::read_runtime_asset(&metatile_path)
        .with_context(|| format!("read tileset metatile layout {}", metatile_path.display()))?;
    if metatile_layout.len() % METATILE_TILE_COUNT != 0 {
        anyhow::bail!(
            "tileset {} metatile layout length {} is not divisible by {}",
            tileset_id,
            metatile_layout.len(),
            METATILE_TILE_COUNT
        );
    }
    let mut source = crate::open_runtime_image(&image_path)
        .with_context(|| format!("decode tileset PNG {}", image_path.display()))?
        .to_rgba8();
    if tileset_id == "battle_tower_outside" {
        apply_battle_tower_outside_roof(&runtime_assets, &mut source)?;
    }
    let (width, height) = source.dimensions();
    if width % SOURCE_TILE_SIZE as u32 != 0 || height % SOURCE_TILE_SIZE as u32 != 0 {
        anyhow::bail!(
            "tileset {} PNG has invalid dimensions {}x{}",
            tileset_id,
            width,
            height
        );
    }
    let source_tile_count =
        (width as usize / SOURCE_TILE_SIZE) * (height as usize / SOURCE_TILE_SIZE);
    let palette_bank = load_tileset_palette_bank(asset_root, tileset_id, time_of_day)?;
    let foregrounds =
        seasonal_palette::load_foregrounds(asset_root, tileset_id, palette_bank.as_deref())?;
    let backgrounds =
        seasonal_palette::load_native_backgrounds(asset_root, tileset_id, time_of_day)?;
    let renderable_tile_count = source_tile_count.max(palette_map.len()).max(1);
    let mut tile_handles = Vec::with_capacity(renderable_tile_count);
    let mut priority_tile_handles = Vec::with_capacity(renderable_tile_count);
    let profiles = crystal_assets::northstar_scenery::refresh(
        tileset_id, width as usize, source.as_mut(),
    );
    let loobit = minnesota_field_ink::Loobit::default();
    let mut transition_tiles = Vec::with_capacity(renderable_tile_count);
    for tile_index in 0..renderable_tile_count {
        let palette_value = palette_map.get(tile_index).copied().unwrap_or(0);
        let palette_index = usize::from(palette_value & 0x07);
        let vram_bank = (palette_value >> 3) & 0x01;
        let source_tile_index =
            resolve_tileset_tile_index(source_tile_count, tile_index, vram_bank);
        let resolved_palette = tile_foreground::resolve_with_background(
            tile_index,
            palette_index,
            palette_bank.as_deref(),
            &foregrounds,
            &backgrounds,
        );
        let palette = resolved_palette.as_ref();
        let mut data = vec![0_u8; SOURCE_TILE_SIZE * SOURCE_TILE_SIZE * 4];
        let indices = copy_source_tile_rgba(
            &source,
            width as usize,
            source_tile_index,
            palette,
            &mut data,
        );
        let mut tile = BattleTransitionTile {
            priority_from_row: None,
            indices,
            palette: palette
                .copied()
                .unwrap_or([[255; 3], [170; 3], [85; 3], [0; 3]]),
        };
        if let Some(part) = profiles.part(source_tile_index) {
            loobit.paint(part, asset_root, tileset_id, time_of_day, &mut tile, &mut data);
        }
        transition_tiles.push(tile);
        // Use the original indices for priority, even if Loobit changed
        // the transition drawing. Without colour zero both layers are identical.
        let priority_data = indices.contains(&0).then(|| {
            let mut masked = data.clone();
            clear_source_tile_palette_zero_alpha(&indices, &mut masked);
            masked
        });
        let mut add_tile = |pixels, usage| {
            let mut image = Image::new(
                Extent3d {
                    width: SOURCE_TILE_SIZE as u32,
                    height: SOURCE_TILE_SIZE as u32,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8UnormSrgb,
                usage,
            );
            image.sampler = ImageSampler::nearest();
            images.add(image)
        };
        let usage = if tile_index == 5 {
            RenderAssetUsages::default()
        } else {
            composition_source_usage()
        };
        let base = add_tile(data, usage);
        let priority = match priority_data {
            Some(masked) => add_tile(masked, composition_source_usage()),
            None => base.clone(),
        };
        tile_handles.push(base);
        priority_tile_handles.push(priority);
    }
    let mut animated_tiles = load_common_tileset_animations(
        asset_root,
        tileset_id,
        palette_map,
        palette_bank.as_ref(),
        tile_foreground::Overrides {
            foregrounds: &foregrounds,
            backgrounds: &backgrounds,
        },
        &tile_handles,
        images,
    )?;
    minneapolis_falls_animation::register(
        asset_root,
        tileset_id,
        &metatile_layout,
        palette_map,
        &tile_handles,
        images,
        &mut animated_tiles,
    )?;
    Ok(TilesetArt {
        rooms: timber_rooms::Cache::default(),
        metatile_layout,
        transition_tiles,
        tile_handles,
        priority_tile_handles,
        animated_tiles,
        render_flags: metatile_render_flags::MetatileRenderFlags::default(),
    })
}

fn apply_battle_tower_outside_roof(
    runtime_assets: &std::path::Path,
    source: &mut image::RgbaImage,
) -> Result<()> {
    const FIRST_ROOF_TILE: u32 = 0x0a;
    const ROOF_TILE_COUNT: u32 = 9;
    let roof_path = runtime_assets.join("gfx/tilesets/roofs/olivine.png");
    let roof = crate::open_runtime_image(&roof_path)
        .with_context(|| format!("decode Battle Tower map-group roof {}", roof_path.display()))?
        .to_rgba8();
    if roof.width() * roof.height()
        != ROOF_TILE_COUNT * SOURCE_TILE_SIZE as u32 * SOURCE_TILE_SIZE as u32
        || roof.width() % SOURCE_TILE_SIZE as u32 != 0
        || roof.height() % SOURCE_TILE_SIZE as u32 != 0
    {
        anyhow::bail!(
            "Battle Tower map-group roof {} must contain exactly {} aligned tiles",
            roof_path.display(),
            ROOF_TILE_COUNT,
        );
    }
    let source_tiles_wide = source.width() / SOURCE_TILE_SIZE as u32;
    let roof_tiles_wide = roof.width() / SOURCE_TILE_SIZE as u32;
    for tile in 0..ROOF_TILE_COUNT {
        let source_tile = FIRST_ROOF_TILE + tile;
        let source_x = (source_tile % source_tiles_wide) * SOURCE_TILE_SIZE as u32;
        let source_y = (source_tile / source_tiles_wide) * SOURCE_TILE_SIZE as u32;
        let roof_x = (tile % roof_tiles_wide) * SOURCE_TILE_SIZE as u32;
        let roof_y = (tile / roof_tiles_wide) * SOURCE_TILE_SIZE as u32;
        for y in 0..SOURCE_TILE_SIZE as u32 {
            for x in 0..SOURCE_TILE_SIZE as u32 {
                source.put_pixel(
                    source_x + x,
                    source_y + y,
                    *roof.get_pixel(roof_x + x, roof_y + y),
                );
            }
        }
    }
    Ok(())
}

// The private Mothlight bank is repacked, so native water does not occupy
// address $14. Only its uniform open-water block can bind the wave frames;
// the legacy blank block must not animate lodge walls or foliage.
fn mothlight_water_glyph(layout: &[u8]) -> Option<u8> {
    let cells = layout.get(0x35 * 16..0x36 * 16)?;
    let glyph = cells[0];
    (glyph != 0 && cells.iter().all(|&tile| tile == glyph)).then_some(glyph)
}

fn load_common_tileset_animations(
    asset_root: &AssetRoot,
    tileset_id: &str,
    palette_map: &[u8],
    palette_bank: Option<&Vec<Palette>>,
    overrides: tile_foreground::Overrides<'_>,
    tile_handles: &[Handle<Image>],
    images: &mut impl tileset_images::Store,
) -> Result<HashMap<usize, TilesetAnimatedTile>> {
    const FLOWER_TILE: usize = 0x03;
    const WATER_TILE: usize = 0x14;
    const FLOWER_TILESETS: [&str; 12] = [
        "johto",
        "mn_north_shore",
        "mn_headwaters",
        "mn_prairie_kanto",
        "mn_prairie_headwaters",
        "mn_bemidji",
        "johto_modern",
        "johto_modern_generated",
        "kanto",
        "park",
        "forest",
        "mn_gunflint",
    ];
    const WATER_TILESETS: [&str; 18] = [
        "johto",
        "mn_north_shore",
        "mn_headwaters",
        "mn_prairie_kanto",
        "mn_prairie_headwaters",
        "mn_bemidji",
        "mn_detroit_lakes",
        "mn_boundary_safari",
        "johto_modern",
        "johto_modern_generated",
        "kanto",
        "park",
        "forest",
        "mn_gunflint",
        "port",
        "cave",
        "dark_cave",
        "ice_path",
    ];
    let mut animated = HashMap::new();
    let root = asset_root.runtime_assets().join("gfx/tilesets");
    let animation_source = match tileset_id {
        "mn_northwoods_props" | "mn_marais_shore" | "mn_campfire" => "johto",
        "mn_minneapolis_city" | "mn_duluth_expanded" => "johto_modern",
        _ => winter_render_behavior::animation_source(tileset_id),
    };
    if FLOWER_TILESETS.contains(&animation_source) {
        let palette = tileset_animation_palette(FLOWER_TILE, palette_map, palette_bank)
            .copied()
            .map(|mut colors| {
                if let Some(background) = overrides.backgrounds.get(&FLOWER_TILE) {
                    colors[0] = *background;
                }
                colors
            });
        let mut frames = Vec::with_capacity(2);
        for name in ["cgb_1.2bpp", "cgb_2.2bpp"] {
            frames.extend(load_2bpp_animation_frames(
                &root.join("flower").join(name),
                1,
                palette.as_ref(),
                images,
            )?);
        }
        animated.insert(FLOWER_TILE, sequential_tileset_animation(frames, 60, 0));
    }
    let water_tile = if tileset_id == "mn_mothlight_exterior" {
        let layout = crate::read_runtime_asset(
            asset_root
                .runtime_assets()
                .join("data/tilesets/mn_mothlight_exterior_metatiles.bin"),
        )?;
        mothlight_water_glyph(&layout)
            .map(usize::from)
            .filter(|&glyph| palette_map.get(glyph).is_some_and(|p| p & 7 == 3))
    } else {
        WATER_TILESETS
            .contains(&animation_source)
            .then_some(WATER_TILE)
    };
    if let Some(water_tile) = water_tile {
        let palette = tileset_animation_palette(water_tile, palette_map, palette_bank)
            .copied()
            .map(|mut colors| {
                if let Some(background) = overrides.backgrounds.get(&water_tile) {
                    colors[0] = *background;
                }
                colors
            });
        let frames = load_2bpp_animation_frames(
            &root.join("water/water.2bpp"),
            4,
            palette.as_ref(),
            images,
        )?;
        // ASM/TypeScript: ((wTileAnimationTimer / 11) >> 1) & 3.
        animated.insert(water_tile, sequential_tileset_animation(frames, 22, 0));
    }
    if tileset_id == "park" {
        const FOUNTAIN_TILE: usize = 0x5f;
        let palette = tileset_animation_palette(FOUNTAIN_TILE, palette_map, palette_bank);
        let source =
            load_numbered_2bpp_animation_frames(&root.join("fountain"), 5, palette, images)?;
        let frames = [0_usize, 1, 2, 3, 2, 3, 4, 0]
            .into_iter()
            .map(|index| source[index].clone())
            .collect();
        animated.insert(FOUNTAIN_TILE, sequential_tileset_animation(frames, 11, 0));
    }
    if tileset_id == "elite_four_room" {
        const LAVA_TILE_1: usize = 0x5b;
        const LAVA_TILE_2: usize = 0x38;
        let source_1 = load_numbered_2bpp_animation_frames(
            &root.join("lava"),
            4,
            tileset_animation_palette(LAVA_TILE_1, palette_map, palette_bank),
            images,
        )?;
        let source_2 = load_numbered_2bpp_animation_frames(
            &root.join("lava"),
            4,
            tileset_animation_palette(LAVA_TILE_2, palette_map, palette_bank),
            images,
        )?;
        let offset_frames = [2_usize, 3, 0, 1]
            .into_iter()
            .map(|index| source_1[index].clone())
            .collect();
        animated.insert(
            LAVA_TILE_1,
            sequential_tileset_animation(offset_frames, 2, 0),
        );
        animated.insert(LAVA_TILE_2, sequential_tileset_animation(source_2, 2, 0));
    }
    if tileset_id == "tower" {
        const DESTINATIONS: [usize; 10] =
            [0x2d, 0x2f, 0x3d, 0x3f, 0x3c, 0x2c, 0x4d, 0x4f, 0x5d, 0x5f];
        const UPDATE_SEQUENCE: [usize; 10] =
            [0x5d, 0x5f, 0x4d, 0x4f, 0x3c, 0x2c, 0x3d, 0x3f, 0x2d, 0x2f];
        const FRAME_ORDER: [usize; 8] = [0, 1, 2, 3, 4, 3, 2, 1];
        for (file_index, destination) in DESTINATIONS.into_iter().enumerate() {
            let source = load_2bpp_animation_frames(
                &root
                    .join("tower-pillar")
                    .join(format!("{}.2bpp", file_index + 1)),
                5,
                tileset_animation_palette(destination, palette_map, palette_bank),
                images,
            )?;
            let frames = FRAME_ORDER
                .into_iter()
                .map(|index| source[index].clone())
                .collect();
            let phase_offset = UPDATE_SEQUENCE
                .iter()
                .position(|candidate| *candidate == destination)
                .with_context(|| {
                    format!("tower animation destination ${destination:02x} has no command slot")
                })? as u64;
            animated.insert(
                destination,
                sequential_tileset_animation(frames, 16, phase_offset),
            );
        }
    }
    if matches!(animation_source, "forest" | "mn_gunflint") {
        const LEFT_TILE: usize = 0x0c;
        const RIGHT_TILE: usize = 0x0f;
        let directory = root.join("forest-tree");
        let left_frames = load_numbered_2bpp_animation_frames(
            &directory,
            2,
            tileset_animation_palette(LEFT_TILE, palette_map, palette_bank),
            images,
        )?;
        let mut right_frames = Vec::with_capacity(2);
        for index in 3..=4 {
            right_frames.extend(load_2bpp_animation_frames(
                &directory.join(format!("{index}.2bpp")),
                1,
                tileset_animation_palette(RIGHT_TILE, palette_map, palette_bank),
                images,
            )?);
        }
        animated.insert(
            LEFT_TILE,
            TilesetAnimatedTile {
                frames: left_frames.into(),
                frame_ticks: 1,
                phase_offset: 0,
                requires_forest_restless: true,
                cave_water_composite: false,
                advance_on_phase_offset: false,
                additional_schedule: Vec::new(),
            },
        );
        animated.insert(
            RIGHT_TILE,
            TilesetAnimatedTile {
                frames: right_frames.into(),
                frame_ticks: 1,
                phase_offset: 0,
                requires_forest_restless: true,
                cave_water_composite: false,
                advance_on_phase_offset: false,
                additional_schedule: Vec::new(),
            },
        );
    }
    if matches!(animation_source, "cave" | "dark_cave") {
        const HORIZONTAL_TILE: usize = 0x14;
        const VERTICAL_TILE: usize = 0x40;
        let water_sources = animated
            .get(&HORIZONTAL_TILE)
            .map(|animation| animation.frames.clone())
            .context("cave scroll animation requires the four water frames")?;
        let mut composite_frames = Vec::with_capacity(32);
        for source in water_sources.iter() {
            for shift in 0..8 {
                composite_frames.push(shifted_tileset_tile_handle(source, shift, 0, images)?);
            }
        }
        animated.insert(
            HORIZONTAL_TILE,
            TilesetAnimatedTile {
                frames: composite_frames.into(),
                frame_ticks: 22,
                phase_offset: 0,
                requires_forest_restless: false,
                cave_water_composite: true,
                advance_on_phase_offset: false,
                additional_schedule: vec![(19, 4)],
            },
        );
        let vertical_source = tile_handles
            .get(VERTICAL_TILE)
            .context("cave waterfall animation requires tile $40")?;
        animated.insert(
            VERTICAL_TILE,
            scrolled_tileset_animation(vertical_source, false, 3, 19, 16, images)?,
        );
    }
    if winter_render_behavior::has_north_shore_waterfall(tileset_id) {
        // The bounded Rust extension places the native cave waterfall in the
        // unused Johto tile $20; retain its source scroll phase and cadence.
        const WATERFALL_TILE: usize = 0x20;
        let source = tile_handles
            .get(WATERFALL_TILE)
            .context("North Shore waterfall requires its derived tile $20")?;
        animated.insert(
            WATERFALL_TILE,
            scrolled_tileset_animation(source, false, 3, 19, 16, images)?,
        );
    }
    if tileset_id == "ice_path" {
        const HORIZONTAL_VISIBLE_TILE: usize = 0xb5;
        const VERTICAL_VISIBLE_TILE: usize = 0xb1;
        let horizontal_source = tile_handles
            .get(HORIZONTAL_VISIBLE_TILE)
            .context("Ice Path water animation requires visible tile $b5")?;
        let vertical_source = tile_handles
            .get(VERTICAL_VISIBLE_TILE)
            .context("Ice Path waterfall animation requires visible tile $b1")?;
        animated.insert(
            HORIZONTAL_VISIBLE_TILE,
            scrolled_tileset_animation(horizontal_source, true, 1, 19, 4, images)?,
        );
        animated.insert(
            VERTICAL_VISIBLE_TILE,
            scrolled_tileset_animation(vertical_source, false, 3, 19, 16, images)?,
        );
    }
    if let Some(authored_path) =
        winter_render_behavior::authored_animation_path(asset_root, tileset_id)
    {
        let clips: BTreeMap<u8, AuthoredTileAnimation> =
            serde_json::from_str(&crate::read_runtime_asset_to_string(&authored_path)?)
                .context("parse authored ambient tile animation")?;
        for (tile, clip) in clips {
            clip.validate()?;
            anyhow::ensure!(
                !animated.contains_key(&usize::from(tile)),
                "authored tile animation overlaps a native animation"
            );
            let palette_index = usize::from(
                *palette_map
                    .get(usize::from(tile))
                    .context("authored animation palette")?
                    & 7,
            );
            let palette = tile_foreground::resolve_with_background(
                usize::from(tile),
                palette_index,
                palette_bank.map(Vec::as_slice),
                overrides.foregrounds,
                overrides.backgrounds,
            );
            let frames = decode_2bpp_animation_frames(
                clip.frames.as_flattened(),
                clip.frames.len(),
                palette.as_ref(),
                images,
            )?;
            animated.insert(
                usize::from(tile),
                sequential_tileset_animation(frames, clip.frame_ticks, 0),
            );
        }
    }
    Ok(animated)
}

fn sequential_tileset_animation(
    frames: Vec<Handle<Image>>,
    frame_ticks: u64,
    phase_offset: u64,
) -> TilesetAnimatedTile {
    TilesetAnimatedTile {
        frames: frames.into(),
        frame_ticks,
        phase_offset,
        requires_forest_restless: false,
        cave_water_composite: false,
        advance_on_phase_offset: false,
        additional_schedule: Vec::new(),
    }
}

fn scrolled_tileset_animation(
    source: &Handle<Image>,
    horizontal: bool,
    pixels_per_step: usize,
    frame_ticks: u64,
    phase_offset: u64,
    images: &mut impl tileset_images::Store,
) -> Result<TilesetAnimatedTile> {
    let mut frames = Vec::with_capacity(8);
    for stage in 0..8 {
        let shift = (stage * pixels_per_step) % 8;
        frames.push(shifted_tileset_tile_handle(
            source,
            if horizontal { shift } else { 0 },
            if horizontal { 0 } else { shift },
            images,
        )?);
    }
    Ok(TilesetAnimatedTile {
        frames: frames.into(),
        frame_ticks,
        phase_offset,
        requires_forest_restless: false,
        cave_water_composite: false,
        advance_on_phase_offset: true,
        additional_schedule: Vec::new(),
    })
}

fn shifted_tileset_tile_handle(
    source: &Handle<Image>,
    left_pixels: usize,
    down_pixels: usize,
    images: &mut impl tileset_images::Store,
) -> Result<Handle<Image>> {
    let source_data = images
        .get(source)
        .context("tileset scroll animation source image is unavailable")?
        .data
        .as_ref()
        .expect("CPU image pixels");
    if source_data.len() != SOURCE_TILE_SIZE * SOURCE_TILE_SIZE * 4 {
        anyhow::bail!(
            "tileset scroll animation source must be one 8x8 RGBA tile, found {} bytes",
            source_data.len()
        );
    }
    let mut shifted = vec![0_u8; source_data.len()];
    for y in 0..SOURCE_TILE_SIZE {
        for x in 0..SOURCE_TILE_SIZE {
            let source_x = (x + left_pixels) % SOURCE_TILE_SIZE;
            let source_y =
                (y + SOURCE_TILE_SIZE - (down_pixels % SOURCE_TILE_SIZE)) % SOURCE_TILE_SIZE;
            let source_offset = (source_y * SOURCE_TILE_SIZE + source_x) * 4;
            let target_offset = (y * SOURCE_TILE_SIZE + x) * 4;
            shifted[target_offset..target_offset + 4]
                .copy_from_slice(&source_data[source_offset..source_offset + 4]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SOURCE_TILE_SIZE as u32,
            height: SOURCE_TILE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        shifted,
        TextureFormat::Rgba8UnormSrgb,
        composition_source_usage(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(images.add(image))
}

fn load_numbered_2bpp_animation_frames(
    directory: &std::path::Path,
    frame_count: usize,
    palette: Option<&Palette>,
    images: &mut impl tileset_images::Store,
) -> Result<Vec<Handle<Image>>> {
    let mut frames = Vec::with_capacity(frame_count);
    for index in 1..=frame_count {
        frames.extend(load_2bpp_animation_frames(
            &directory.join(format!("{index}.2bpp")),
            1,
            palette,
            images,
        )?);
    }
    Ok(frames)
}

fn tileset_animation_palette<'a>(
    tile_index: usize,
    palette_map: &[u8],
    palette_bank: Option<&'a Vec<Palette>>,
) -> Option<&'a Palette> {
    let palette_index = usize::from(palette_map.get(tile_index).copied().unwrap_or(0) & 0x07);
    palette_bank.and_then(|bank| bank.get(palette_index).or_else(|| bank.first()))
}

fn load_2bpp_animation_frames(
    path: &std::path::Path,
    frame_count: usize,
    palette: Option<&Palette>,
    images: &mut impl tileset_images::Store,
) -> Result<Vec<Handle<Image>>> {
    let bytes = crate::read_runtime_asset(path)
        .with_context(|| format!("read tileset animation {}", path.display()))?;
    decode_2bpp_animation_frames(&bytes, frame_count, palette, images)
}

fn decode_2bpp_animation_frames(
    bytes: &[u8],
    frame_count: usize,
    palette: Option<&Palette>,
    images: &mut impl tileset_images::Store,
) -> Result<Vec<Handle<Image>>> {
    let expected = frame_count * SOURCE_TILE_SIZE * 2;
    if bytes.len() != expected {
        anyhow::bail!(
            "tileset animation must contain {} bytes ({} frames), found {}",
            expected,
            frame_count,
            bytes.len()
        );
    }
    let mut frames = Vec::with_capacity(frame_count);
    for frame_index in 0..frame_count {
        let frame = &bytes[frame_index * 16..frame_index * 16 + 16];
        let mut rgba = vec![0_u8; SOURCE_TILE_SIZE * SOURCE_TILE_SIZE * 4];
        for row in 0..SOURCE_TILE_SIZE {
            let lo = frame[row * 2];
            let hi = frame[row * 2 + 1];
            for col in 0..SOURCE_TILE_SIZE {
                let bit = 1 << (7 - col);
                let color_index = (((hi & bit != 0) as usize) << 1) | (lo & bit != 0) as usize;
                let color = palette
                    .map(|colors| colors[color_index])
                    .unwrap_or_else(|| {
                        let gray = [255_u8, 170, 85, 0][color_index];
                        [gray, gray, gray]
                    });
                let offset = (row * SOURCE_TILE_SIZE + col) * 4;
                rgba[offset..offset + 3].copy_from_slice(&color);
                rgba[offset + 3] = 255;
            }
        }
        let mut image = Image::new(
            Extent3d {
                width: SOURCE_TILE_SIZE as u32,
                height: SOURCE_TILE_SIZE as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba,
            TextureFormat::Rgba8UnormSrgb,
            composition_source_usage(),
        );
        image.sampler = ImageSampler::nearest();
        frames.push(images.add(image));
    }
    Ok(frames)
}

fn copy_source_tile_rgba(
    source: &image::RgbaImage,
    source_width: usize,
    tile_index: usize,
    palette: Option<&Palette>,
    target: &mut [u8],
) -> [u8; 64] {
    // Retain the original indices for transitions and priority. Distinct
    // source inks can resolve to identical RGB values.
    let mut indices = [0; 64];
    let tiles_per_row = (source_width / SOURCE_TILE_SIZE).max(1);
    let source_x = (tile_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        for col in 0..SOURCE_TILE_SIZE {
            let source_pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            let i = row * SOURCE_TILE_SIZE + col;
            let offset = i * 4;
            let palette_index = if source_pixel[3] == 0 {
                0
            } else {
                palette_index_from_gray(source_pixel[0])
            };
            indices[i] = palette_index as u8;
            if let Some(palette) = palette {
                // Exported PNG alpha represents Game Boy colour zero. BG
                // pixels are never transparent on hardware, so the base map
                // layer must paint palette[0]; only the separately composed
                // priority/OBJ layer clears colour zero below.
                let [red, green, blue] = palette[palette_index];
                target[offset] = red;
                target[offset + 1] = green;
                target[offset + 2] = blue;
                target[offset + 3] = 255;
            } else {
                // Some source tilesets use their already-coloured PNG
                // directly and therefore have no separate runtime palette
                // bank. PNG alpha still marks Game Boy colour zero in that
                // path; it is not transparency for a BG tile. Preserve the
                // exported RGB value and make every base-layer pixel opaque.
                target[offset] = source_pixel[0];
                target[offset + 1] = source_pixel[1];
                target[offset + 2] = source_pixel[2];
                target[offset + 3] = 255;
            }
        }
    }
    indices
}

fn clear_source_tile_palette_zero_alpha(indices: &[u8; 64], target: &mut [u8]) {
    for (pixel, &index) in target.chunks_exact_mut(4).zip(indices) {
        if index == 0 {
            pixel[3] = 0;
        }
    }
}

/// Shared source-art bank addressing for the renderer and pack-contained
/// geometry auditor. Source identity remains the original tile index.
pub fn resolve_tileset_tile_index(
    source_tile_count: usize,
    tile_index: usize,
    vram_bank: u8,
) -> usize {
    if source_tile_count == 0 {
        return 0;
    }
    if vram_bank == 1 && source_tile_count % 2 == 0 {
        let half = source_tile_count / 2;
        let candidate = (tile_index & 0x7f) + half;
        if candidate < source_tile_count {
            return candidate;
        }
    }
    if vram_bank == 1 {
        let bank_one_tile = (tile_index & 0x7f) + 0x80;
        if bank_one_tile < source_tile_count {
            return bank_one_tile;
        }
    }
    if tile_index < source_tile_count {
        return tile_index;
    }
    if tile_index >= 0x80 {
        let mirrored = tile_index - 0x80;
        if mirrored < source_tile_count {
            return mirrored;
        }
    }
    0
}

fn load_tileset_palette_bank(
    asset_root: &AssetRoot,
    tileset_id: &str,
    time_of_day: &str,
) -> Result<Option<Vec<Palette>>> {
    let runtime_assets = asset_root.runtime_assets();
    let tileset_palette_path = runtime_assets
        .join("gfx/tilesets")
        .join(format!("{tileset_id}.pal"));
    // LoadSpecialMapPalette deliberately bypasses Ice Path's cave bank in an
    // indoor map (the Hall of Fame). The effective indoor key is shared by
    // normal rendering and destination preloading.
    let indoor_ice_path =
        tileset_id == "ice_path" && normalize_tileset_time_of_day(time_of_day) == "indoor";
    if !indoor_ice_path && crate::runtime_asset_exists(&tileset_palette_path) {
        let content = crate::read_runtime_asset_to_string(&tileset_palette_path)
            .with_context(|| format!("read tileset palette {}", tileset_palette_path.display()))?;
        let palettes = parse_palette_file(&content, None)?;
        if !palettes.is_empty() {
            let mut bank: Vec<Palette> = palettes.into_iter().take(8).collect();
            if seasonal_palette::is_winter(tileset_id) {
                let day = load_shared_tileset_palette_bank(asset_root, "day")?
                    .context("winter palette requires the native daylight bank")?;
                let current = load_shared_tileset_palette_bank(asset_root, time_of_day)?
                    .context("winter palette requires the native clock bank")?;
                seasonal_palette::light_winter_bank(&mut bank, &day, &current);
            }
            return Ok(Some(bank));
        }
    }
    let mut bank = load_shared_tileset_palette_bank(asset_root, time_of_day)?;
    if seasonal_palette::is_prairie(tileset_id)
        && let Some(bank) = &mut bank
    {
        let day = load_shared_tileset_palette_bank(asset_root, "day")?
            .context("harvest palette requires the native daylight bank")?;
        seasonal_palette::light_prairie_bank(bank, &day);
    }
    Ok(bank)
}

fn load_shared_tileset_palette_bank(
    asset_root: &AssetRoot,
    time_of_day: &str,
) -> Result<Option<Vec<Palette>>> {
    let runtime_assets = asset_root.runtime_assets();
    let bg_palette_path = runtime_assets.join("gfx/tilesets/bg_tiles.pal");
    if !crate::runtime_asset_exists(&bg_palette_path) {
        return Ok(None);
    }
    let content = crate::read_runtime_asset_to_string(&bg_palette_path)
        .with_context(|| format!("read bg tiles palette {}", bg_palette_path.display()))?;
    let normalized = normalize_tileset_time_of_day(time_of_day);
    for group in [normalized.as_str(), "day", "morn", "indoor"] {
        let palettes = parse_palette_file(&content, Some(group))?;
        if !palettes.is_empty() {
            return Ok(Some(palettes.into_iter().take(8).collect()));
        }
    }
    Ok(None)
}

fn title_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    asset_id: &str,
    palette_id: u8,
    transparent_zero: bool,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let key = TitleArtKey {
        asset_id: asset_id.to_string(),
        palette_id,
        transparent_zero,
    };
    if !rendered_art.title_cache.contains_key(&key) {
        match load_title_frame(asset_root, asset_id, palette_id, transparent_zero, images) {
            Ok(frame) => {
                rendered_art.title_errors.remove(&key);
                rendered_art.title_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .title_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.title_cache.get(&key).cloned()
}

fn title_screen_art_key(title: &TitleMenu) -> TitleScreenArtKey {
    TitleScreenArtKey {
        scx: title.source_scx(),
        frame: u32::from(title.source_suicune_frame() & title.suicune_selector_mask),
        show_version_window: !matches!(title.source_phase(), VisibleTitlePhase::Entrance),
        teardown: matches!(title.source_phase(), VisibleTitlePhase::Teardown),
    }
}

fn title_screen_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    title: &TitleMenu,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let key = title_screen_art_key(title);
    if let Some(opening) = &title.northstar_opening {
        return match northstar_opening_art::Art::get(rendered_art, asset_root) {
            Ok(art) => Some(art.render(opening, images)),
            Err(error) => {
                rendered_art
                    .title_screen_errors
                    .insert(key, format!("{error:#}"));
                None
            }
        };
    }
    if !rendered_art.title_screen_cache.contains_key(&key) {
        match load_title_screen_frame(asset_root, title, images) {
            Ok(frame) => {
                rendered_art.title_screen_errors.remove(&key);
                rendered_art.title_screen_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .title_screen_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.title_screen_cache.get(&key).cloned()
}

/// Key the persistent intro surface by the entire visible LCD state.  The
/// texture is updated in place, so retaining the exact frame does not require
/// creating one GPU image per Game Boy frame.
fn intro_scene_art_key(intro: &VisibleIntroScreen) -> IntroSceneArtKey {
    let mut sprite_hasher = std::collections::hash_map::DefaultHasher::new();
    intro.sprites.hash(&mut sprite_hasher);
    let mut ly_overrides_hasher = std::collections::hash_map::DefaultHasher::new();
    intro.ly_overrides.hash(&mut ly_overrides_hasher);
    let mut background_effect_hasher = std::collections::hash_map::DefaultHasher::new();
    intro
        .attrmap_palette_overrides
        .hash(&mut background_effect_hasher);
    intro.keepsakes_frame.hash(&mut background_effect_hasher);
    intro.tile_override.hash(&mut background_effect_hasher);
    intro.tilemap_xor_mask.hash(&mut background_effect_hasher);
    IntroSceneArtKey {
        scene_index: intro.jumptable_index,
        scene_frame_counter: intro.scene_frame_counter,
        scene_timer: intro.scene_timer,
        scroll_x: intro.scroll_x,
        scroll_y: intro.scroll_y,
        ly_overrides_hash: ly_overrides_hasher.finish(),
        lcdc_pointer: intro.lcdc_pointer,
        background_effect_hash: background_effect_hasher.finish(),
        tilemap_cleared: intro.tilemap_cleared,
        global_anim_x_offset: intro.global_anim_x_offset,
        sprite_hash: sprite_hasher.finish(),
        palette_effect: intro.palette_effect.clone(),
    }
}

fn intro_scene_frame_for_art_with_bundle(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    sprite_anim_bundle: &str,
    intro: &VisibleIntroScreen,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    intro_renderer::compose_frame(rendered_art, asset_root, sprite_anim_bundle, intro, images)
}

#[cfg(test)]
fn intro_scene_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    intro: &VisibleIntroScreen,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let path = asset_root
        .runtime_assets()
        .join("data/sprite_anim_bundle.json");
    let sprite_anim_bundle = crate::read_runtime_asset_to_string(&path).ok()?;
    let title_path = asset_root
        .runtime_assets()
        .join("data/content-packs/core-modular/runtime_title_screen/title.json");
    let title: crystal_assets::RuntimeTitleScreen =
        serde_json::from_str(&crate::read_runtime_asset_to_string(&title_path).ok()?).ok()?;
    let mut render_intro = intro.clone();
    apply_visible_intro_background_binding(&mut render_intro, &title.program).ok()?;
    intro_scene_frame_for_art_with_bundle(
        rendered_art,
        asset_root,
        &sprite_anim_bundle,
        &render_intro,
        images,
    )
}

fn load_intro_scene_frame(
    asset_root: &AssetRoot,
    sprite_anim_bundle: &str,
    intro: &VisibleIntroScreen,
    rendered_art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    const INTRO_SURFACE_TILES: usize = 32;
    const INTRO_SURFACE_SIZE: usize = INTRO_SURFACE_TILES * SOURCE_TILE_SIZE;
    let mut data = vec![0_u8; INTRO_SURFACE_SIZE * INTRO_SURFACE_SIZE * 4];
    let mut background_priority = vec![0_u8; INTRO_SURFACE_SIZE * INTRO_SURFACE_SIZE];
    ensure_intro_effect_palette_banks(asset_root, rendered_art)?;
    if intro.tilemap_cleared {
        for pixel in data.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[u8::MAX, u8::MAX, u8::MAX, u8::MAX]);
        }
    } else {
        let background = intro
            .background_binding
            .as_ref()
            .context("visible intro has no source-derived background binding")?;
        draw_intro_tilemap(
            asset_root,
            intro,
            background,
            intro.scroll_x,
            intro.scroll_y,
            rendered_art,
            &mut data,
            &mut background_priority,
        )?;
    }
    apply_visible_intro_scanline_scroll(intro, &mut data)?;
    apply_visible_intro_scanline_scroll_indices(intro, &mut background_priority)?;
    draw_visible_intro_sprites(
        sprite_anim_bundle,
        asset_root,
        intro,
        rendered_art,
        &background_priority,
        &mut data,
    )?;
    // The intro uses a 32x32 BG map as its backing store, but the LCD exposes
    // only its top-left 20x18-tile viewport.  Never present the backing store:
    // doing so leaks the offscreen rows/columns and OAM staging area.
    let data = crop_intro_lcd_viewport(&data);
    let mut image = Image::new(
        Extent3d {
            width: TITLE_SCREEN_WIDTH as u32,
            height: TITLE_SCREEN_HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(TITLE_SCREEN_WIDTH as f32, TITLE_SCREEN_HEIGHT as f32),
    })
}

fn apply_visible_intro_scanline_scroll(
    intro: &VisibleIntroScreen,
    target: &mut [u8],
) -> Result<()> {
    const INTRO_BACKING_WIDTH: usize = 32 * SOURCE_TILE_SIZE;
    if intro.lcdc_pointer == 0 {
        return Ok(());
    }
    anyhow::ensure!(
        intro.ly_overrides.len() == TITLE_SCREEN_HEIGHT,
        "visible intro has {} LY overrides instead of {TITLE_SCREEN_HEIGHT}",
        intro.ly_overrides.len()
    );
    let mut row = vec![0_u8; INTRO_BACKING_WIDTH * 4];
    for (y, override_x) in intro.ly_overrides.iter().copied().enumerate() {
        let delta = override_x.wrapping_sub(intro.scroll_x) as usize;
        if delta == 0 {
            continue;
        }
        let start = y * INTRO_BACKING_WIDTH * 4;
        row.copy_from_slice(&target[start..start + INTRO_BACKING_WIDTH * 4]);
        for x in 0..INTRO_BACKING_WIDTH {
            let source_x = (x + delta) % INTRO_BACKING_WIDTH;
            let destination = start + x * 4;
            let source = source_x * 4;
            target[destination..destination + 4].copy_from_slice(&row[source..source + 4]);
        }
    }
    Ok(())
}

fn apply_visible_intro_scanline_scroll_indices(
    intro: &VisibleIntroScreen,
    target: &mut [u8],
) -> Result<()> {
    const INTRO_BACKING_WIDTH: usize = 32 * SOURCE_TILE_SIZE;
    if intro.lcdc_pointer == 0 {
        return Ok(());
    }
    let mut row = vec![0_u8; INTRO_BACKING_WIDTH];
    for (y, override_x) in intro.ly_overrides.iter().copied().enumerate() {
        let delta = override_x.wrapping_sub(intro.scroll_x) as usize;
        if delta == 0 {
            continue;
        }
        let start = y * INTRO_BACKING_WIDTH;
        row.copy_from_slice(&target[start..start + INTRO_BACKING_WIDTH]);
        for x in 0..INTRO_BACKING_WIDTH {
            target[start + x] = row[(x + delta) % INTRO_BACKING_WIDTH];
        }
    }
    Ok(())
}

fn ensure_intro_effect_palette_banks(
    asset_root: &AssetRoot,
    rendered_art: &mut RenderedTilesetArt,
) -> Result<()> {
    let intro_root = asset_root.runtime_assets().join("gfx/intro");
    for (palette_name, transparent_zero) in [
        ("unowns", false),
        ("unown_1", true),
        ("unown_2", true),
        ("fade", false),
    ] {
        let key = format!("{palette_name}:{transparent_zero}");
        if !rendered_art.intro_palette_cache.contains_key(&key) {
            rendered_art.intro_palette_cache.insert(
                key,
                load_intro_palette_bank_for_kind(&intro_root, palette_name, transparent_zero)?,
            );
        }
    }
    Ok(())
}

fn crop_intro_lcd_viewport(backing: &[u8]) -> Vec<u8> {
    const INTRO_BACKING_WIDTH: usize = 32 * SOURCE_TILE_SIZE;
    let mut viewport = vec![0_u8; TITLE_SCREEN_WIDTH * TITLE_SCREEN_HEIGHT * 4];
    for row in 0..TITLE_SCREEN_HEIGHT {
        let source_start = row * INTRO_BACKING_WIDTH * 4;
        let target_start = row * TITLE_SCREEN_WIDTH * 4;
        viewport[target_start..target_start + TITLE_SCREEN_WIDTH * 4]
            .copy_from_slice(&backing[source_start..source_start + TITLE_SCREEN_WIDTH * 4]);
    }
    viewport
}

fn draw_intro_tilemap(
    asset_root: &AssetRoot,
    intro: &VisibleIntroScreen,
    background: &VisibleIntroBackgroundBinding,
    scroll_x: u8,
    scroll_y: u8,
    rendered_art: &mut RenderedTilesetArt,
    target: &mut [u8],
    background_priority: &mut [u8],
) -> Result<()> {
    const INTRO_SURFACE_TILES: usize = 32;
    let intro_root = asset_root.runtime_assets().join("gfx/intro");
    let tilemap_path =
        visible_intro_resource_path(&intro_root, &background.tilemap_resource, ".tilemap")?;
    let attrmap_path =
        visible_intro_resource_path(&intro_root, &background.attrmap_resource, ".attrmap")?;
    let palette_name = visible_intro_resource_stem(&background.palette_resource, ".pal")?;
    let tilemap = crate::read_runtime_asset(&tilemap_path)
        .with_context(|| format!("read {}", tilemap_path.display()))?;
    let attrmap = crate::read_runtime_asset(&attrmap_path)
        .with_context(|| format!("read {}", attrmap_path.display()))?;
    let expected_tile_count = INTRO_SURFACE_TILES * INTRO_SURFACE_TILES;
    if tilemap.len() != expected_tile_count || attrmap.len() != expected_tile_count {
        anyhow::bail!(
            "intro map {} requires exactly {expected_tile_count} tile and attribute bytes; found {} and {}",
            background.tilemap_resource,
            tilemap.len(),
            attrmap.len()
        );
    }
    let tile_count = expected_tile_count;
    for tile_offset in 0..tile_count {
        let tile_x = tile_offset % INTRO_SURFACE_TILES;
        let tile_y = tile_offset / INTRO_SURFACE_TILES;
        let mut tile_id = tilemap[tile_offset];
        if tile_id != 0 && tile_id < 0x80 {
            tile_id ^= intro.tilemap_xor_mask;
        }
        let attr = if tile_x < TITLE_SCREEN_WIDTH / SOURCE_TILE_SIZE
            && tile_y < TITLE_SCREEN_HEIGHT / SOURCE_TILE_SIZE
        {
            let visible_offset = tile_y * (TITLE_SCREEN_WIDTH / SOURCE_TILE_SIZE) + tile_x;
            intro
                .attrmap_palette_overrides
                .iter()
                .find(|fill| visible_offset >= fill.start && visible_offset < fill.end)
                .map_or(attrmap[tile_offset], |fill| {
                    (attrmap[tile_offset] & !0x07) | (fill.value & 0x07)
                })
        } else {
            attrmap[tile_offset]
        };
        let bank = (attr >> 3) & 1;
        let override_binding = intro.tile_override.as_ref().filter(|tile_override| {
            tile_override.target_vram_bank == bank
                && tile_id >= tile_override.tile_id_start
                && tile_id
                    < tile_override
                        .tile_id_start
                        .saturating_add(tile_override.tile_count)
        });
        let (resource, resource_tile) = if let Some(tile_override) = override_binding {
            (
                tile_override.resource.as_str(),
                u16::from(tile_id - tile_override.tile_id_start),
            )
        } else {
            let Some(binding) = background.tile_bindings.iter().find(|binding| {
                binding.target_vram_bank == bank
                    && tile_id >= binding.tile_id_start
                    && tile_id <= binding.tile_id_end
            }) else {
                continue;
            };
            (
                binding.resource.as_str(),
                binding.resource_tile_start + u16::from(tile_id - binding.tile_id_start),
            )
        };
        let resource_tile = u8::try_from(resource_tile).with_context(|| {
            format!(
                "intro background resource {} tile index {resource_tile} exceeds one byte",
                resource
            )
        })?;
        let graphic_name = visible_intro_resource_stem(resource, ".2bpp")?;
        draw_intro_tile(
            &intro_root,
            intro,
            &graphic_name,
            &palette_name,
            resource_tile,
            attr,
            0,
            IntroTileIndexMode::Offset,
            false,
            rendered_art,
            ((tile_x * SOURCE_TILE_SIZE) as i16 - i16::from(scroll_x)).rem_euclid(256) as usize,
            ((tile_y * SOURCE_TILE_SIZE) as i16 - i16::from(scroll_y)).rem_euclid(256) as usize,
            target,
            Some(background_priority),
        )?;
    }
    Ok(())
}

fn visible_intro_resource_path(intro_root: &Path, resource: &str, suffix: &str) -> Result<PathBuf> {
    let relative = resource
        .strip_prefix("gfx/intro/")
        .with_context(|| format!("intro resource {resource} is outside gfx/intro"))?;
    let relative = relative.strip_suffix(".lz").unwrap_or(relative);
    anyhow::ensure!(
        relative.ends_with(suffix) && !relative.contains('/') && !relative.contains('\\'),
        "intro resource {resource} is not one exact {suffix} file"
    );
    Ok(intro_root.join(relative))
}

fn visible_intro_resource_stem(resource: &str, suffix: &str) -> Result<String> {
    let relative = resource
        .strip_prefix("gfx/intro/")
        .with_context(|| format!("intro resource {resource} is outside gfx/intro"))?;
    let relative = relative.strip_suffix(".lz").unwrap_or(relative);
    relative
        .strip_suffix(suffix)
        .filter(|stem| !stem.is_empty() && !stem.contains('/') && !stem.contains('\\'))
        .map(str::to_string)
        .with_context(|| format!("intro resource {resource} is not one exact {suffix} file"))
}

fn draw_visible_intro_sprites(
    sprite_anim_bundle: &str,
    asset_root: &AssetRoot,
    intro: &VisibleIntroScreen,
    rendered_art: &mut RenderedTilesetArt,
    background_priority: &[u8],
    target: &mut [u8],
) -> Result<()> {
    if rendered_art.intro_sprite_bundle_cache.is_none() {
        rendered_art.intro_sprite_bundle_cache =
            Some(load_intro_sprite_anim_bundle(sprite_anim_bundle)?);
    }
    let bundle = rendered_art
        .intro_sprite_bundle_cache
        .as_ref()
        .expect("intro sprite bundle cache initialized")
        .clone();
    let intro_root = asset_root.runtime_assets().join("gfx/intro");
    let palette_name = visible_intro_resource_stem(
        &intro
            .background_binding
            .as_ref()
            .context("visible intro sprite has no scene palette binding")?
            .palette_resource,
        ".pal",
    )?;
    for sprite in &intro.sprites {
        if sprite.start_delay > 0 {
            continue;
        }
        let Some(oam_set_name) = visible_intro_sprite_oam_set(sprite, &bundle)? else {
            continue;
        };
        let oam_set = bundle.oam_sets.get(&oam_set_name).with_context(|| {
            format!("intro OAM set {oam_set_name} missing from sprite_anim_bundle")
        })?;
        let tile_offset = oam_set.tile_offset;
        let frame_flags = sprite.attr_flags & 0xe0;
        for piece in &oam_set.pieces {
            let piece_x = piece.x;
            let piece_y = piece.y;
            let piece_tile = piece.tile;
            let piece_attr = piece.attributes;
            let base_attr = piece_attr | sprite.oam_attr;
            let flipped_attr = (base_attr ^ frame_flags) & 0xe0;
            let attr = (base_attr & !0xe0) | flipped_attr;
            let offset_x = apply_visible_intro_frame_flip(piece_x, (frame_flags & 0x20) != 0);
            let offset_y = apply_visible_intro_frame_flip(piece_y, (frame_flags & 0x40) != 0);
            let draw_x =
                (sprite.x + sprite.x_offset + i16::from(intro.global_anim_x_offset) + offset_x)
                    .rem_euclid(256)
                    - 8;
            let draw_y = (sprite.y + sprite.y_offset + offset_y).rem_euclid(256) - 16;
            let tile_id = sprite
                .tile_id
                .wrapping_add((piece_tile + tile_offset).rem_euclid(256) as u8);
            // OBJ $80..$ff and signed BG $80..$ff address the same
            // $8800..$8fff VRAM. Resolve that shared region through the
            // authored VRAM bindings, including single-tile grass uploads.
            let shared_binding = intro.background_binding.as_ref().and_then(|background| {
                background.tile_bindings.iter().find(|binding| {
                    tile_id >= 0x80
                        && binding.target_vram_bank == ((attr >> 3) & 1)
                        && tile_id >= binding.tile_id_start
                        && tile_id <= binding.tile_id_end
                })
            });
            let shared_graphic_name;
            let (graphic_name, source_tile, tile_base) = if let Some(binding) = shared_binding {
                let source_tile =
                    binding.resource_tile_start + u16::from(tile_id - binding.tile_id_start);
                shared_graphic_name = visible_intro_resource_stem(&binding.resource, ".2bpp")?;
                (
                    shared_graphic_name.as_str(),
                    u8::try_from(source_tile).context("intro OBJ source tile exceeds one byte")?,
                    0,
                )
            } else {
                (sprite.gfx_name.as_str(), tile_id, sprite.gfx_tile_base)
            };
            draw_intro_sprite_tile(
                &intro_root,
                intro,
                graphic_name,
                &palette_name,
                source_tile,
                attr,
                tile_base,
                IntroTileIndexMode::Offset,
                true,
                rendered_art,
                draw_x,
                draw_y,
                background_priority,
                target,
            )?;
        }
    }
    Ok(())
}

/// OBJ tiles are composited directly onto the LCD in the TypeScript renderer.
/// Unlike the 32x32 BG tilemap, coordinates outside the 160x144 viewport must
/// be clipped, never wrapped onto the opposite side of the staging surface.
fn draw_intro_sprite_tile(
    intro_root: &Path,
    intro: &VisibleIntroScreen,
    graphic_name: &str,
    palette_name: &str,
    tile_id: u8,
    attr: u8,
    tile_shift: u8,
    tile_mode: IntroTileIndexMode,
    transparent_zero: bool,
    rendered_art: &mut RenderedTilesetArt,
    dest_x: i16,
    dest_y: i16,
    background_priority: &[u8],
    target: &mut [u8],
) -> Result<()> {
    let image_path = intro_root.join(format!("{graphic_name}.png"));
    let source_key = graphic_name.to_string();
    if !rendered_art.intro_source_cache.contains_key(&source_key) {
        let source = crate::open_runtime_image(&image_path)
            .with_context(|| format!("decode intro PNG {}", image_path.display()))?
            .to_rgba8();
        rendered_art
            .intro_source_cache
            .insert(source_key.clone(), source);
    }
    let source = rendered_art
        .intro_source_cache
        .get(&source_key)
        .expect("intro source cache initialized");
    let (width, height) = source.dimensions();
    if width % SOURCE_TILE_SIZE as u32 != 0 || height % SOURCE_TILE_SIZE as u32 != 0 {
        anyhow::bail!(
            "intro PNG {} has invalid tile dimensions {}x{}",
            image_path.display(),
            width,
            height
        );
    }
    let source_tile_count =
        (width as usize / SOURCE_TILE_SIZE) * (height as usize / SOURCE_TILE_SIZE);
    let palette_key = format!("{palette_name}:{transparent_zero}");
    if !rendered_art.intro_palette_cache.contains_key(&palette_key) {
        rendered_art.intro_palette_cache.insert(
            palette_key.clone(),
            load_intro_palette_bank_for_kind(intro_root, palette_name, transparent_zero)?,
        );
    }
    let palette_bank = rendered_art
        .intro_palette_cache
        .get(&palette_key)
        .expect("intro palette cache initialized");
    let palette_index = usize::from(attr & 0x07);
    let palette = palette_bank
        .get(palette_index)
        .with_context(|| format!("intro palette {palette_name} has no bank {palette_index}"))?;
    let palette_override = visible_intro_effective_palette_cached(
        intro,
        rendered_art,
        palette_name,
        palette_index,
        palette,
        true,
    )?;
    let source_tile_index =
        resolve_intro_tile_index(tile_id, tile_shift, tile_mode, source_tile_count)
            .with_context(|| format!("intro graphic {graphic_name}, shift {tile_shift:#04x}"))?;
    blit_intro_sprite_source_tile(
        source,
        width as usize,
        source_tile_index,
        &palette_override,
        transparent_zero,
        (attr & 0x20) != 0,
        (attr & 0x40) != 0,
        dest_x,
        dest_y,
        attr,
        background_priority,
        target,
    );
    Ok(())
}

fn load_intro_sprite_anim_bundle(sprite_anim_bundle: &str) -> Result<SpriteAnimRuntimeBundle> {
    let bundle: SpriteAnimRuntimeBundle =
        serde_json::from_str(sprite_anim_bundle).context("parse packed sprite animation bundle")?;
    validate_sprite_anim_runtime_bundle(&bundle)?;
    Ok(bundle)
}

fn visible_intro_sprite_oam_set(
    sprite: &VisibleIntroSprite,
    bundle: &SpriteAnimRuntimeBundle,
) -> Result<Option<String>> {
    if let Some(oam_set) = &sprite.current_oam_set {
        return Ok(Some(oam_set.clone()));
    }
    let frame_index = match sprite.frameset_step {
        -1 => 0,
        step if step >= 0 => usize::try_from(step).expect("nonnegative i16 fits usize"),
        step => anyhow::bail!(
            "intro sprite {} has invalid pre-frame step {step}",
            sprite.gfx_name
        ),
    };
    let step = bundle
        .framesets
        .get(&sprite.frameset_name)
        .with_context(|| format!("intro frameset {} is missing", sprite.frameset_name))?
        .steps
        .get(frame_index)
        .with_context(|| {
            format!(
                "intro frameset {} has no step {frame_index}",
                sprite.frameset_name
            )
        })?;
    Ok(step.oam_set.clone())
}

fn validate_sprite_anim_runtime_bundle(bundle: &SpriteAnimRuntimeBundle) -> Result<()> {
    if bundle.objects.is_empty() {
        anyhow::bail!("sprite animation bundle has no object definitions");
    }
    for (name, oam_set) in &bundle.oam_sets {
        if oam_set.name != *name {
            anyhow::bail!(
                "sprite animation OAM key {name} contains mismatched name {}",
                oam_set.name
            );
        }
        if oam_set.pieces.is_empty() {
            anyhow::bail!("sprite animation OAM set {name} has no pieces");
        }
    }
    for (name, frameset) in &bundle.framesets {
        if frameset.name.is_empty() {
            anyhow::bail!("sprite animation frameset {name} has an empty source label");
        }
        if frameset.steps.is_empty() {
            anyhow::bail!("sprite animation frameset {name} has no steps");
        }
        for (index, step) in frameset.steps.iter().enumerate() {
            if !matches!(
                step.command.as_str(),
                "frame" | "end" | "restart" | "wait" | "delete"
            ) {
                anyhow::bail!(
                    "sprite animation frameset {name} step {index} has unknown command {}",
                    step.command
                );
            }
            if step.attr_flags & !0xe0 != 0 {
                anyhow::bail!(
                    "sprite animation frameset {name} step {index} has invalid attribute flags {:#04x}",
                    step.attr_flags
                );
            }
            match (&*step.command, &step.oam_set) {
                ("frame", Some(oam_set)) if bundle.oam_sets.contains_key(oam_set) => {}
                ("frame", Some(oam_set)) => anyhow::bail!(
                    "sprite animation frameset {name} step {index} references missing OAM set {oam_set}"
                ),
                ("frame", None) => {
                    anyhow::bail!("sprite animation frameset {name} step {index} has no OAM set")
                }
                (_, Some(oam_set)) => anyhow::bail!(
                    "sprite animation frameset {name} non-frame step {index} unexpectedly references OAM set {oam_set}"
                ),
                (_, None) => {}
            }
            if step.command == "frame" && step.duration == 0 {
                anyhow::bail!(
                    "sprite animation frameset {name} frame step {index} has zero duration"
                );
            }
        }
    }
    Ok(())
}

fn apply_visible_intro_frame_flip(offset: i16, flip: bool) -> i16 {
    if flip { -8 - offset } else { offset }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IntroTileIndexMode {
    Offset,
    Signed,
}

fn draw_intro_tile(
    intro_root: &Path,
    intro: &VisibleIntroScreen,
    graphic_name: &str,
    palette_name: &str,
    tile_id: u8,
    attr: u8,
    tile_shift: u8,
    tile_mode: IntroTileIndexMode,
    transparent_zero: bool,
    rendered_art: &mut RenderedTilesetArt,
    dest_x: usize,
    dest_y: usize,
    target: &mut [u8],
    mut background_priority: Option<&mut [u8]>,
) -> Result<()> {
    let image_path = intro_root.join(format!("{graphic_name}.png"));
    let source_key = graphic_name.to_string();
    if !rendered_art.intro_source_cache.contains_key(&source_key) {
        let source = crate::open_runtime_image(&image_path)
            .with_context(|| format!("decode intro PNG {}", image_path.display()))?
            .to_rgba8();
        rendered_art
            .intro_source_cache
            .insert(source_key.clone(), source);
    }
    let source = rendered_art
        .intro_source_cache
        .get(&source_key)
        .expect("intro source cache initialized");
    let (width, height) = source.dimensions();
    if width % SOURCE_TILE_SIZE as u32 != 0 || height % SOURCE_TILE_SIZE as u32 != 0 {
        anyhow::bail!(
            "intro PNG {} has invalid tile dimensions {}x{}",
            image_path.display(),
            width,
            height
        );
    }
    let source_tile_count =
        (width as usize / SOURCE_TILE_SIZE) * (height as usize / SOURCE_TILE_SIZE);
    let palette_key = format!("{palette_name}:{transparent_zero}");
    if !rendered_art.intro_palette_cache.contains_key(&palette_key) {
        rendered_art.intro_palette_cache.insert(
            palette_key.clone(),
            load_intro_palette_bank_for_kind(intro_root, palette_name, transparent_zero)?,
        );
    }
    let palette_bank = rendered_art
        .intro_palette_cache
        .get(&palette_key)
        .expect("intro palette cache initialized");
    let palette_index = usize::from(attr & 0x07);
    let palette = palette_bank
        .get(palette_index)
        .with_context(|| format!("intro palette {palette_name} has no bank {palette_index}"))?;
    let palette_override = visible_intro_effective_palette_cached(
        intro,
        rendered_art,
        palette_name,
        palette_index,
        palette,
        false,
    )?;
    let source_tile_index = if graphic_name == "crystal_unowns" && tile_id == 0xff {
        source_tile_count
            .checked_sub(1)
            .context("intro crystal_unowns sheet has no blank terminal tile")?
    } else {
        resolve_intro_tile_index(tile_id, tile_shift, tile_mode, source_tile_count)
            .with_context(|| format!("intro graphic {graphic_name}, shift {tile_shift:#04x}"))?
    };
    let xflip = (attr & 0x20) != 0;
    let yflip = (attr & 0x40) != 0;
    blit_intro_source_tile(
        &source,
        width as usize,
        source_tile_index,
        &palette_override,
        transparent_zero,
        xflip,
        yflip,
        dest_x,
        dest_y,
        target,
    );
    if let Some(priority) = background_priority.as_deref_mut() {
        blit_intro_background_priority(
            source,
            width as usize,
            source_tile_index,
            xflip,
            yflip,
            dest_x,
            dest_y,
            priority,
        );
    }
    Ok(())
}

fn visible_intro_effective_palette_cached(
    intro: &VisibleIntroScreen,
    rendered_art: &RenderedTilesetArt,
    palette_name: &str,
    palette_index: usize,
    base_palette: &Palette,
    is_obj_palette: bool,
) -> Result<Palette> {
    let black = [[0_u8, 0, 0]; 4];
    Ok(match &intro.palette_effect {
        VisibleIntroPaletteEffect::None => *base_palette,
        VisibleIntroPaletteEffect::ClearBg { color } => [*color; 4],
        VisibleIntroPaletteEffect::UnownFade {
            palette_idx,
            colors,
        } if !is_obj_palette && palette_name == "unowns" => {
            let target = usize::from(*palette_idx & 0x07);
            if palette_index != target {
                black
            } else {
                let source_palette = rendered_art
                    .intro_palette_cache
                    .get("unowns:false")
                    .context("intro palette cache missing unowns")?;
                let mut palette = source_palette.get(target).copied().with_context(|| {
                    format!("intro palette unowns has no source entry for index {target}")
                })?;
                palette[1] = colors[0];
                palette[2] = colors[1];
                palette[3] = colors[2];
                palette
            }
        }
        VisibleIntroPaletteEffect::UnownFade { .. } => *base_palette,
        VisibleIntroPaletteEffect::AppearUnown {
            palette_resource,
            revealed,
        } if !is_obj_palette
            && (palette_name == "unowns" || palette_name == "suicune")
            && palette_index >= 2
            && palette_index <= usize::from(*revealed) =>
        {
            let palette_set = palette_resource
                .strip_prefix("gfx/intro/")
                .and_then(|resource| resource.strip_suffix(".pal"))
                .context("intro indexed palette resource is outside gfx/intro/*.pal")?;
            rendered_art
                .intro_palette_cache
                .get(&format!("{palette_set}:true"))
                .with_context(|| format!("intro palette cache missing {palette_set}"))?
                .first()
                .copied()
                .with_context(|| format!("intro palette {palette_set} has no OBJ palette"))?
        }
        VisibleIntroPaletteEffect::AppearUnown { .. } => *base_palette,
        VisibleIntroPaletteEffect::Scene24Fade { colors } if !is_obj_palette => *colors,
        VisibleIntroPaletteEffect::Scene24Fade { .. } => *base_palette,
        VisibleIntroPaletteEffect::CrystalWordFade { palette_colors }
            if palette_name == "crystal_unowns"
                && palette_colors
                    .get(palette_index)
                    .is_some_and(Option::is_some) =>
        {
            let colors = palette_colors[palette_index]
                .context("intro Crystal-word palette disappeared after validation")?;
            let mut palette = *base_palette;
            palette[2] = colors[0];
            palette[3] = colors[1];
            palette
        }
        VisibleIntroPaletteEffect::CrystalWordFade { .. } => *base_palette,
    })
}

#[cfg(test)]
fn visible_intro_effective_palette(
    intro: &VisibleIntroScreen,
    intro_root: &Path,
    palette_name: &str,
    palette_index: usize,
    base_palette: &Palette,
) -> Result<Palette> {
    let mut rendered_art = RenderedTilesetArt::default();
    for name in [palette_name, "unowns", "unown_1", "unown_2", "fade"] {
        for transparent_zero in [false, true] {
            let key = format!("{name}:{transparent_zero}");
            if !rendered_art.intro_palette_cache.contains_key(&key) {
                rendered_art.intro_palette_cache.insert(
                    key,
                    load_intro_palette_bank_for_kind(intro_root, name, transparent_zero)?,
                );
            }
        }
    }
    visible_intro_effective_palette_cached(
        intro,
        &rendered_art,
        palette_name,
        palette_index,
        base_palette,
        false,
    )
}

fn resolve_intro_tile_index(
    tile_id: u8,
    tile_shift: u8,
    tile_mode: IntroTileIndexMode,
    source_tile_count: usize,
) -> Result<usize> {
    let mut resolved = tile_id;
    if tile_shift != 0 {
        resolved = match tile_mode {
            IntroTileIndexMode::Signed => resolved.wrapping_sub(tile_shift),
            IntroTileIndexMode::Offset if resolved >= tile_shift => {
                resolved.wrapping_sub(tile_shift)
            }
            IntroTileIndexMode::Offset => resolved,
        };
    }
    let resolved = usize::from(resolved);
    if resolved >= source_tile_count {
        anyhow::bail!(
            "intro tile id {tile_id:#04x} resolves to {resolved}, outside {source_tile_count} source tiles"
        );
    }
    Ok(resolved)
}

#[cfg(test)]
fn load_intro_palette_bank(intro_root: &Path, palette_name: &str) -> Result<Vec<Palette>> {
    let palette_path = intro_root.join(format!("{palette_name}.pal"));
    let content = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read intro palette {}", palette_path.display()))?;
    let palettes = parse_palette_file(&content, None)?;
    if palettes.is_empty() {
        anyhow::bail!(
            "intro palette {} produced no palettes",
            palette_path.display()
        );
    }
    Ok(palettes.into_iter().take(8).collect())
}

fn load_intro_palette_bank_for_kind(
    intro_root: &Path,
    palette_name: &str,
    transparent_zero: bool,
) -> Result<Vec<Palette>> {
    let palette_path = intro_root.join(format!("{palette_name}.pal"));
    let content = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read intro palette {}", palette_path.display()))?;
    let palettes = parse_palette_file(&content, None)?;
    let selected = if transparent_zero && palettes.len() >= 16 {
        palettes.into_iter().skip(8).take(8).collect::<Vec<_>>()
    } else {
        palettes.into_iter().take(8).collect::<Vec<_>>()
    };
    if selected.is_empty() {
        anyhow::bail!(
            "intro palette {} produced no {} palettes",
            palette_path.display(),
            if transparent_zero {
                "OBJ"
            } else {
                "background"
            }
        );
    }
    Ok(selected)
}

fn blit_intro_source_tile(
    source: &image::RgbaImage,
    source_width: usize,
    tile_index: usize,
    palette: &Palette,
    transparent_zero: bool,
    xflip: bool,
    yflip: bool,
    dest_x: usize,
    dest_y: usize,
    target: &mut [u8],
) {
    const INTRO_SURFACE_SIZE: usize = 32 * SOURCE_TILE_SIZE;
    let tiles_per_row = (source_width / SOURCE_TILE_SIZE).max(1);
    let source_x = (tile_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        for col in 0..SOURCE_TILE_SIZE {
            let source_col = if xflip {
                SOURCE_TILE_SIZE - 1 - col
            } else {
                col
            };
            let source_row = if yflip {
                SOURCE_TILE_SIZE - 1 - row
            } else {
                row
            };
            let source_pixel = source.get_pixel(
                (source_x + source_col) as u32,
                (source_y + source_row) as u32,
            );
            // Match the TypeScript intro compositor: exported alpha remains
            // transparent when the recolored tile is blitted.  Forcing these
            // pixels to palette color zero paints opaque 8x8 rectangles over
            // Suicune's close-up.
            if source_pixel[3] == 0 {
                continue;
            }
            let palette_index = palette_index_from_gray(source_pixel[0]);
            if transparent_zero && palette_index == 0 {
                continue;
            }
            let [red, green, blue] = palette[palette_index];
            let target_x = (dest_x + col) % INTRO_SURFACE_SIZE;
            let target_y = (dest_y + row) % INTRO_SURFACE_SIZE;
            let offset = (target_y * INTRO_SURFACE_SIZE + target_x) * 4;
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn blit_intro_background_priority(
    source: &image::RgbaImage,
    source_width: usize,
    tile_index: usize,
    xflip: bool,
    yflip: bool,
    dest_x: usize,
    dest_y: usize,
    target: &mut [u8],
) {
    const INTRO_SURFACE_SIZE: usize = 32 * SOURCE_TILE_SIZE;
    let tiles_per_row = (source_width / SOURCE_TILE_SIZE).max(1);
    let source_x = (tile_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        for col in 0..SOURCE_TILE_SIZE {
            let source_col = if xflip {
                SOURCE_TILE_SIZE - 1 - col
            } else {
                col
            };
            let source_row = if yflip {
                SOURCE_TILE_SIZE - 1 - row
            } else {
                row
            };
            let source_pixel = source.get_pixel(
                (source_x + source_col) as u32,
                (source_y + source_row) as u32,
            );
            let palette_index = if source_pixel[3] == 0 {
                0
            } else {
                palette_index_from_gray(source_pixel[0]) as u8
            };
            let target_x = (dest_x + col) % INTRO_SURFACE_SIZE;
            let target_y = (dest_y + row) % INTRO_SURFACE_SIZE;
            target[target_y * INTRO_SURFACE_SIZE + target_x] = palette_index;
        }
    }
}

fn blit_intro_sprite_source_tile(
    source: &image::RgbaImage,
    source_width: usize,
    tile_index: usize,
    palette: &Palette,
    transparent_zero: bool,
    xflip: bool,
    yflip: bool,
    dest_x: i16,
    dest_y: i16,
    attr: u8,
    background_priority: &[u8],
    target: &mut [u8],
) {
    const INTRO_SURFACE_SIZE: usize = 32 * SOURCE_TILE_SIZE;
    const LCD_WIDTH: i16 = 20 * SOURCE_TILE_SIZE as i16;
    const LCD_HEIGHT: i16 = 18 * SOURCE_TILE_SIZE as i16;
    let tiles_per_row = (source_width / SOURCE_TILE_SIZE).max(1);
    let source_x = (tile_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        let target_y = dest_y + row as i16;
        if !(0..LCD_HEIGHT).contains(&target_y) {
            continue;
        }
        for col in 0..SOURCE_TILE_SIZE {
            let target_x = dest_x + col as i16;
            if !(0..LCD_WIDTH).contains(&target_x) {
                continue;
            }
            let source_col = if xflip {
                SOURCE_TILE_SIZE - 1 - col
            } else {
                col
            };
            let source_row = if yflip {
                SOURCE_TILE_SIZE - 1 - row
            } else {
                row
            };
            let source_pixel = source.get_pixel(
                (source_x + source_col) as u32,
                (source_y + source_row) as u32,
            );
            if source_pixel[3] == 0 {
                continue;
            }
            let palette_index = palette_index_from_gray(source_pixel[0]);
            if transparent_zero && palette_index == 0 {
                continue;
            }
            let priority =
                background_priority[target_y as usize * INTRO_SURFACE_SIZE + target_x as usize];
            if priority != 0 && attr & 0x80 != 0 {
                continue;
            }
            let [red, green, blue] = palette[palette_index];
            let target_index = ((target_y as usize * INTRO_SURFACE_SIZE) + target_x as usize) * 4;
            target[target_index] = red;
            target[target_index + 1] = green;
            target[target_index + 2] = blue;
            target[target_index + 3] = 255;
        }
    }
}

fn load_title_frame(
    asset_root: &AssetRoot,
    asset_id: &str,
    palette_id: u8,
    transparent_zero: bool,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let image_path = title_asset_path(asset_root, asset_id);
    let source = crate::open_runtime_image(&image_path)
        .with_context(|| format!("decode title PNG {}", image_path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 {
        anyhow::bail!(
            "title asset {} has invalid dimensions {}x{}",
            asset_id,
            width,
            height
        );
    }
    let palette_bank = load_title_palette_bank(asset_root)?;
    let palette = palette_bank
        .get(usize::from(palette_id))
        .with_context(|| {
            format!(
                "title asset {asset_id} references palette {palette_id}, but the title palette bank has {} entries",
                palette_bank.len()
            )
        })?;
    let mut data = vec![0_u8; width as usize * height as usize * 4];
    copy_source_image_rgba(
        &source,
        width as usize,
        height as usize,
        palette,
        transparent_zero,
        &mut data,
    );
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

const TITLE_SCREEN_WIDTH: usize = 20 * SOURCE_TILE_SIZE;
const TITLE_SCREEN_HEIGHT: usize = 18 * SOURCE_TILE_SIZE;
const TITLE_LOGO_ROWS: usize = 7;
const TITLE_LOGO_COLS: usize = 20;
const TITLE_BG_SCY: usize = 8;
const TITLE_LOGO_ASM_Y_TILE: usize = 3;
const TITLE_SUICUNE_ASM_Y_TILE: usize = 12;
const TITLE_VERSION_WINDOW_Y: usize = 0x88;
const TITLE_VERSION_TEXT_START_TILE: u8 = 0x0c;
const TITLE_VERSION_TEXT_START_COLUMN: usize = 3;
const TITLE_VERSION_TEXT_COLUMNS: usize = 13;

#[derive(Clone, Copy)]
enum NativeTitleScroll {
    None,
    EntranceInterlaced(u8),
}

impl NativeTitleScroll {
    fn at_scanline(self, y: usize) -> i16 {
        match self {
            Self::None => 0,
            Self::EntranceInterlaced(scx) if y < 80 && y % 2 == 0 => i16::from(scx),
            Self::EntranceInterlaced(scx) if y < 80 => i16::from(0_u8.wrapping_sub(scx)),
            Self::EntranceInterlaced(_) => 0,
        }
    }
}

fn load_title_screen_frame(
    asset_root: &AssetRoot,
    title: &TitleMenu,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if matches!(title.source_phase(), VisibleTitlePhase::Teardown) {
        let mut image = Image::new(
            Extent3d {
                width: TITLE_SCREEN_WIDTH as u32,
                height: TITLE_SCREEN_HEIGHT as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![255; TITLE_SCREEN_WIDTH * TITLE_SCREEN_HEIGHT * 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        return Ok(SpriteFrame {
            handle: images.add(image),
            size: Vec2::new(TITLE_SCREEN_WIDTH as f32, TITLE_SCREEN_HEIGHT as f32),
        });
    }
    if let Some(path) = &title.static_title_image {
        return static_title::load(asset_root, path, images);
    }
    let title_root = asset_root.runtime_assets().join("gfx/title");
    let logo = crate::open_runtime_image(title_root.join("logo.png"))
        .context("decode native title logo PNG")?
        .to_rgba8();
    let suicune = crate::open_runtime_image(title_root.join("suicune.png"))
        .context("decode native title Suicune PNG")?
        .to_rgba8();
    let crystal = crate::open_runtime_image(title_root.join("crystal.png"))
        .context("decode native title crystal PNG")?
        .to_rgba8();
    let palette_bank = load_title_palette_bank(asset_root)?;
    let mut data = vec![0_u8; TITLE_SCREEN_WIDTH * TITLE_SCREEN_HEIGHT * 4];
    let mut priority_map = vec![0_u8; TITLE_SCREEN_WIDTH * TITLE_SCREEN_HEIGHT];
    for pixel in data.chunks_exact_mut(4) {
        pixel[3] = 255;
    }

    draw_native_title_background(
        &logo,
        &suicune,
        &palette_bank,
        title,
        &mut data,
        &mut priority_map,
    )?;
    if !matches!(title.source_phase(), VisibleTitlePhase::Entrance) {
        draw_native_title_version_window(&logo, &palette_bank, &mut data, &mut priority_map)?;
    }
    draw_native_title_crystal_sprites(&crystal, &palette_bank, title, &priority_map, &mut data)?;
    let mut image = Image::new(
        Extent3d {
            width: TITLE_SCREEN_WIDTH as u32,
            height: TITLE_SCREEN_HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(TITLE_SCREEN_WIDTH as f32, TITLE_SCREEN_HEIGHT as f32),
    })
}

fn draw_native_title_background(
    logo: &image::RgbaImage,
    suicune: &image::RgbaImage,
    palette_bank: &[Palette],
    title: &TitleMenu,
    target: &mut [u8],
    priority_map: &mut [u8],
) -> Result<()> {
    let background_scroll = if matches!(title.source_phase(), VisibleTitlePhase::Entrance) {
        NativeTitleScroll::EntranceInterlaced(title.source_scx())
    } else {
        NativeTitleScroll::None
    };
    // SuicuneFrameIterator stores the exact pre-increment wSuicuneFrame value
    // in the presentation machine before selecting its source frame.
    let suicune_frame_index = native_title_suicune_frame_index(
        title.source_suicune_frame(),
        title.suicune_selector_mask,
        title.suicune_selector_shift_left,
        title.suicune_selector_swap_nibbles,
    );
    let suicune_frame_start = *title
        .suicune_frames
        .get(suicune_frame_index)
        .with_context(|| {
            format!(
                "title Suicune selector produced frame {suicune_frame_index} outside {} exported frames",
                title.suicune_frames.len()
            )
        })?;
    for row in 0..6 {
        for col in 0..8 {
            let tile_id = suicune_frame_start.wrapping_add((row * 16 + col) as u8);
            let tile_index = if tile_id >= 0x80 {
                usize::from(tile_id - 0x80)
            } else {
                usize::from(tile_id) + 0x80
            };
            blit_native_title_tile(
                suicune,
                tile_index,
                palette_bank
                    .first()
                    .context("title palette bank missing BG palette 0")?,
                false,
                (6 + col) * SOURCE_TILE_SIZE,
                (TITLE_SUICUNE_ASM_Y_TILE + row) * SOURCE_TILE_SIZE - TITLE_BG_SCY,
                background_scroll,
                target,
                Some(priority_map),
            );
        }
    }

    for row in 0..TITLE_LOGO_ROWS {
        for col in 0..TITLE_LOGO_COLS {
            let tile_index = row * TITLE_LOGO_COLS + col;
            let palette_index = title_logo_palette_index(row + 3, col);
            let palette = palette_bank
                .get(palette_index)
                .with_context(|| format!("title palette {palette_index} missing"))?;
            blit_native_title_tile(
                logo,
                tile_index,
                palette,
                true,
                col * SOURCE_TILE_SIZE,
                (TITLE_LOGO_ASM_Y_TILE + row) * SOURCE_TILE_SIZE - TITLE_BG_SCY,
                background_scroll,
                target,
                Some(priority_map),
            );
        }
    }
    Ok(())
}

fn native_title_suicune_frame_index(
    source_counter: u8,
    mask: u8,
    shift_left: u8,
    swap_nibbles: bool,
) -> usize {
    let mut selector = (source_counter & mask).wrapping_shl(u32::from(shift_left));
    if swap_nibbles {
        selector = selector.rotate_left(4);
    }
    usize::from(selector)
}

fn title_logo_palette_index(tile_row: usize, tile_col: usize) -> usize {
    match tile_row {
        3 | 4 => 2,
        5 => 3,
        6 => 4,
        7 => 5,
        8 => 6,
        9 if (5..16).contains(&tile_col) => 1,
        9 => 6,
        _ => 0,
    }
}

fn draw_native_title_version_window(
    logo: &image::RgbaImage,
    palette_bank: &[Palette],
    target: &mut [u8],
    priority_map: &mut [u8],
) -> Result<()> {
    let palette = palette_bank
        .get(7)
        .context("title palette bank missing version window palette 7")?;
    for col in 0..TITLE_VERSION_TEXT_COLUMNS {
        let tile_id = TITLE_VERSION_TEXT_START_TILE.wrapping_add(col as u8);
        let tile_index = if tile_id >= 0x80 {
            usize::from(tile_id - 0x80)
        } else {
            usize::from(tile_id) + 0x80
        };
        blit_native_title_tile(
            logo,
            tile_index,
            palette,
            true,
            (TITLE_VERSION_TEXT_START_COLUMN + col) * SOURCE_TILE_SIZE,
            TITLE_VERSION_WINDOW_Y,
            NativeTitleScroll::None,
            target,
            Some(priority_map),
        );
    }
    Ok(())
}

fn draw_native_title_crystal_sprites(
    crystal: &image::RgbaImage,
    palette_bank: &[Palette],
    title: &TitleMenu,
    priority_map: &[u8],
    target: &mut [u8],
) -> Result<()> {
    let palette = palette_bank
        .get(8)
        .context("title palette bank missing OBJ palette 0")?;
    let oam_y = u8::try_from(
        title
            .presentation_machine
            .memory
            .get(&title.crystal_oam_target)
            .copied()
            .context("title crystal OAM Y was not initialized")?,
    )
    .context("title crystal OAM Y exceeds one byte")?;
    let base_y = i16::from(i8::from_ne_bytes([oam_y])) - 16;
    blit_native_title_image_with_priority(
        crystal,
        palette,
        true,
        56,
        base_y,
        0,
        priority_map,
        target,
    );
    Ok(())
}

fn blit_native_title_tile(
    source: &image::RgbaImage,
    tile_index: usize,
    palette: &Palette,
    transparent_zero: bool,
    dest_x: usize,
    dest_y: usize,
    scroll: NativeTitleScroll,
    target: &mut [u8],
    mut priority_map: Option<&mut [u8]>,
) {
    let tiles_per_row = (source.width() as usize / SOURCE_TILE_SIZE).max(1);
    let source_x = (tile_index % tiles_per_row) * SOURCE_TILE_SIZE;
    let source_y = (tile_index / tiles_per_row) * SOURCE_TILE_SIZE;
    for row in 0..SOURCE_TILE_SIZE {
        let draw_y = dest_y + row;
        if draw_y >= TITLE_SCREEN_HEIGHT {
            continue;
        }
        for col in 0..SOURCE_TILE_SIZE {
            let sx = source_x + col;
            let sy = source_y + row;
            if sx >= source.width() as usize || sy >= source.height() as usize {
                continue;
            }
            let source_pixel = source.get_pixel(sx as u32, sy as u32);
            if source_pixel[3] == 0 {
                continue;
            }
            let palette_index = palette_index_from_gray(source_pixel[0]);
            if transparent_zero && palette_index == 0 {
                continue;
            }
            let draw_x = (dest_x as i16 + col as i16 - scroll.at_scanline(draw_y))
                .rem_euclid(TITLE_SCREEN_WIDTH as i16) as usize;
            let [red, green, blue] = palette[palette_index];
            let offset = (draw_y * TITLE_SCREEN_WIDTH + draw_x) * 4;
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
            if let Some(map) = priority_map.as_deref_mut() {
                map[draw_y * TITLE_SCREEN_WIDTH + draw_x] = palette_index as u8;
            }
        }
    }
}

fn blit_native_title_image_with_priority(
    source: &image::RgbaImage,
    palette: &Palette,
    transparent_zero: bool,
    dest_x: i16,
    dest_y: i16,
    scroll_x: i16,
    priority_map: &[u8],
    target: &mut [u8],
) {
    for row in 0..source.height() as i16 {
        let draw_y = dest_y + row;
        if draw_y < 0 || draw_y >= TITLE_SCREEN_HEIGHT as i16 {
            continue;
        }
        for col in 0..source.width() as i16 {
            let source_pixel = source.get_pixel(col as u32, row as u32);
            if source_pixel[3] == 0 {
                continue;
            }
            let palette_index = palette_index_from_gray(source_pixel[0]);
            if transparent_zero && palette_index == 0 {
                continue;
            }
            let draw_x = (dest_x + col - scroll_x).rem_euclid(TITLE_SCREEN_WIDTH as i16) as usize;
            let priority_offset = draw_y as usize * TITLE_SCREEN_WIDTH + draw_x;
            if priority_map.get(priority_offset).copied().unwrap_or(0) != 0 {
                continue;
            }
            let [red, green, blue] = palette[palette_index];
            let offset = priority_offset * 4;
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn title_asset_path(asset_root: &AssetRoot, asset_id: &str) -> PathBuf {
    let runtime_assets = asset_root.runtime_assets();
    match asset_id {
        "copyright" => runtime_assets.join("gfx/splash/copyright.png"),
        other => runtime_assets
            .join("gfx/title")
            .join(format!("{other}.png")),
    }
}

fn load_title_palette_bank(asset_root: &AssetRoot) -> Result<Vec<Palette>> {
    let palette_path = asset_root.runtime_assets().join("gfx/title/title.pal");
    let content = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read title palette {}", palette_path.display()))?;
    let palettes = parse_palette_file(&content, None)?;
    if palettes.is_empty() {
        anyhow::bail!(
            "title palette {} produced no palettes",
            palette_path.display()
        );
    }
    Ok(palettes)
}

fn pokemon_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    pokemon_animation_frame_for_art(rendered_art, asset_root, species_id, side, shiny, 0, images)
}

fn pokemon_animation_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
    frame: u16,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let key = PokemonArtKey {
        species_id: normalize_pokemon_asset_id(species_id),
        side,
        shiny,
        frame,
    };
    if !rendered_art.pokemon_cache.contains_key(&key) {
        #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
        let result = rendered_art.battle_models.sheet(asset_root, &key.species_id, side)
            .and_then(|sheet| pokemon_sheet_frame(&sheet, asset_root, shiny, frame, images));
        #[cfg(not(all(feature = "voxel-view", not(target_arch = "wasm32"))))]
        let result = load_pokemon_animation_frame(asset_root, &key.species_id, side, shiny, frame, images);
        match result {
            Ok(frame) => {
                rendered_art.pokemon_errors.remove(&key);
                #[cfg(feature = "voxel-view")]
                rendered_art.portraits.register(&frame, &key.species_id, side, shiny);
                rendered_art.pokemon_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .pokemon_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.pokemon_cache.get(&key).cloned()
}

fn pokemon_art_error(
    rendered_art: &RenderedTilesetArt,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
) -> String {
    let key = PokemonArtKey {
        species_id: normalize_pokemon_asset_id(species_id),
        side,
        shiny,
        frame: 0,
    };
    rendered_art
        .pokemon_errors
        .get(&key)
        .cloned()
        .unwrap_or_else(|| "unknown Pokemon art load error".to_string())
}

fn oak_intro_sprite_frame(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    oak_intro: &VisibleOakIntroSequence,
    trainer: &crate::RuntimeTrainerSnapshot,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let sprite = oak_intro.current_sprite.as_deref()?;
    if sprite == "PLAYER" && trainer.player_appearance.is_some() {
        let id = player_creator::portrait_id(
            rendered_art,
            images,
            trainer.player_appearance,
            trainer.player_gender == PLAYER_GENDER_FEMALE,
            false,
        );
        return rendered_art
            .intro_cache
            .get(&IntroArtKey {
                asset_id: id.into(),
            })
            .cloned();
    }
    match sprite {
        sprite if matches!(sprite, "OAK" | "PLAYER") || sprite.starts_with("battle-trainer:") => {
            // An introduction and the later battle share the same cache entry.
            let id = oak_intro_intro_asset_id(sprite, trainer);
            match northstar_cast::battle_frame(rendered_art, asset_root, &id, images) {
                Ok(frame) => {
                    rendered_art
                        .intro_errors
                        .remove(&IntroArtKey { asset_id: id });
                    Some(frame)
                }
                Err(error) => {
                    rendered_art
                        .intro_errors
                        .insert(IntroArtKey { asset_id: id }, error.to_string());
                    None
                }
            }
        }
        species => pokemon_frame_for_art(
            rendered_art,
            asset_root,
            species,
            PokemonSpriteSide::Front,
            false,
            images,
        ),
    }
}

fn oak_intro_art_error(
    rendered_art: &RenderedTilesetArt,
    oak_intro: &VisibleOakIntroSequence,
    trainer: &crate::RuntimeTrainerSnapshot,
) -> String {
    let Some(sprite) = oak_intro.current_sprite.as_deref() else {
        return "no Oak intro sprite is active".to_string();
    };
    if !matches!(sprite, "OAK" | "PLAYER") && !sprite.starts_with("battle-trainer:") {
        return pokemon_art_error(rendered_art, sprite, PokemonSpriteSide::Front, false);
    }
    let key = IntroArtKey {
        asset_id: oak_intro_intro_asset_id(sprite, trainer),
    };
    rendered_art
        .intro_errors
        .get(&key)
        .cloned()
        .unwrap_or_else(|| "unknown Oak intro art load error".to_string())
}

fn oak_intro_intro_asset_id(sprite: &str, trainer: &crate::RuntimeTrainerSnapshot) -> String {
    match sprite {
        "OAK" => "trainer:oak".to_string(),
        "PLAYER" if trainer.player_gender == PLAYER_GENDER_FEMALE => "player:kris".to_string(),
        "PLAYER" => "player:chris".to_string(),
        other if other.starts_with("battle-trainer:") => other.to_string(),
        other => other.to_ascii_lowercase(),
    }
}

fn load_oak_intro_frame(
    asset_root: &AssetRoot,
    asset_id: &str,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if let Some(frame) = northstar_cast::portrait(asset_root, asset_id, images)? {
        return Ok(frame);
    }
    let (source, palette) = load_portrait_source(asset_root, asset_id)?;
    Ok(upload_palette_portrait(asset_id, source, &palette, images))
}

fn load_portrait_source(
    asset_root: &AssetRoot,
    asset_id: &str,
) -> Result<(image::RgbaImage, Palette)> {
    let (image_path, palette_path, player_palette) = oak_intro_asset_paths(asset_root, asset_id)?;
    let source = crate::open_runtime_image(&image_path)
        .with_context(|| format!("decode portrait PNG {}", image_path.display()))?
        .into_rgba8();
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 {
        anyhow::bail!(
            "portrait asset {asset_id} has invalid dimensions {}x{}",
            width,
            height
        );
    }
    let palette = if player_palette {
        load_oak_intro_player_palette(&palette_path)?
    } else {
        load_gbcpal_palette(&palette_path)?
    };
    Ok((source, palette))
}

fn upload_palette_portrait(
    asset_id: &str,
    mut source: image::RgbaImage,
    palette: &Palette,
    images: &mut Assets<Image>,
) -> SpriteFrame {
    let battle_stem = asset_id
        .strip_prefix("battle-trainer:")
        .or_else(|| asset_id.strip_prefix("battle-player:"));
    // Trainer PNGs use their authored RGB palette, player backpics grayscale.
    for pixel in source.pixels_mut() {
        let index = pokemon_palette_index(pixel, palette);
        pixel.0[..3].copy_from_slice(&palette[index]);
    }
    // Four-ink portraits use the same white for the backdrop and details
    // inside the outline. An explicit mask always takes precedence.
    if let Some(stem) = battle_stem
        && source.pixels().all(|pixel| pixel[3] == 255)
    {
        let pixels = source.as_raw().as_chunks::<4>().0;
        let background = crystal_assets::sprite_mask::trainer_background(
            source.width() as usize,
            source.height() as usize,
            stem,
            |i| pixels[i][..3] == palette[0],
        );
        for (pixel, clear) in source.pixels_mut().zip(background) {
            if clear {
                pixel[3] = 0;
            }
        }
    }
    northstar_cast::upload(source, 1.0, images)
}

fn oak_intro_asset_paths(
    asset_root: &AssetRoot,
    asset_id: &str,
) -> Result<(PathBuf, PathBuf, bool)> {
    let runtime_assets = asset_root.runtime_assets();
    if let Some(stem) = asset_id.strip_prefix("battle-trainer:") {
        if stem.is_empty() {
            anyhow::bail!("battle trainer asset id has no trainer sprite stem");
        }
        return Ok((
            runtime_assets.join(format!("gfx/trainers/{stem}.png")),
            runtime_assets.join(format!("gfx/trainers/{stem}.gbcpal")),
            false,
        ));
    }
    if let Some(stem) = asset_id.strip_prefix("battle-player:") {
        if matches!(stem, "dude" | "dude_female") {
            return Ok((
                runtime_assets.join("gfx/battle/dude.png"),
                runtime_assets.join(if stem == "dude_female" {
                    "gfx/trainers/falkner.gbcpal"
                } else {
                    "gfx/trainers/cal.gbcpal"
                }),
                true,
            ));
        }
        let palette = match stem {
            "kris_back" => "falkner",
            "chris_back" => "cal",
            other => anyhow::bail!("unknown battle player backpic stem {other}"),
        };
        return Ok((
            runtime_assets.join(format!("gfx/player/{stem}.png")),
            runtime_assets.join(format!("gfx/trainers/{palette}.gbcpal")),
            true,
        ));
    }
    Ok(match asset_id {
        "trainer:oak" => (
            runtime_assets.join("gfx/trainers/oak.png"),
            runtime_assets.join("gfx/trainers/oak.gbcpal"),
            false,
        ),
        "player:chris" => (
            runtime_assets.join("gfx/player/chris.png"),
            runtime_assets.join("gfx/trainers/cal.gbcpal"),
            true,
        ),
        "player:kris" => (
            runtime_assets.join("gfx/player/kris.png"),
            runtime_assets.join("gfx/trainers/falkner.gbcpal"),
            true,
        ),
        other => anyhow::bail!("unknown Oak intro asset id {other}"),
    })
}

fn load_oak_intro_player_palette(path: &Path) -> Result<Palette> {
    let trainer_palette = load_gbcpal_palette(path)?;
    Ok([
        [255, 255, 255],
        trainer_palette[1],
        trainer_palette[2],
        [0, 0, 0],
    ])
}

fn load_pokemon_frame(
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    load_pokemon_animation_frame(asset_root, species_id, side, shiny, 0, images)
}

fn load_pokemon_animation_frame(
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
    frame: u16,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let sheet = decode_pokemon_sheet(asset_root, species_id, side)?;
    pokemon_sheet_frame(&sheet, asset_root, shiny, frame, images)
}

struct PokemonSheet {
    species: String,
    side: PokemonSpriteSide,
    source: image::RgbaImage,
    normal: Palette,
    shiny: std::sync::OnceLock<Palette>,
}

impl PokemonSheet {
    fn shiny_palette(&self, root: &AssetRoot) -> Result<Palette> {
        if let Some(palette) = self.shiny.get() {
            return Ok(*palette);
        }
        let palette = load_pokemon_palette(root, &self.species, self.side, true)?;
        let _ = self.shiny.set(palette);
        Ok(palette)
    }
}

fn decode_pokemon_sheet(
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
) -> Result<PokemonSheet> {
    #[cfg(feature = "voxel-view")]
    let _trace = crystal_voxel_view::loading_trace::span("battle.decode_sheet", || {
        serde_json::json!({"species":species_id, "side":format!("{side:?}")})
    });
    let species_id = normalize_pokemon_asset_id(species_id);
    let image_species = if species_id == "unown" {
        "unown_a"
    } else {
        &species_id
    };
    let image_path = pokemon_asset_path(asset_root, image_species, side, "png");
    let source = crate::open_runtime_image(&image_path)
        .with_context(|| format!("decode Pokemon sprite PNG {}", image_path.display()))?
        .to_rgba8();
    let normal = load_pokemon_palette(asset_root, &species_id, side, false)?;
    Ok(PokemonSheet { species: species_id, side, source, normal, shiny: Default::default() })
}

fn pokemon_sheet_frame(
    sheet: &PokemonSheet,
    asset_root: &AssetRoot,
    shiny: bool,
    frame: u16,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let species_id = sheet.species.as_str();
    let side = sheet.side;
    let source = &sheet.source;
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 {
        anyhow::bail!(
            "Pokemon sprite {} {:?} has invalid dimensions {}x{}",
            species_id,
            side,
            width,
            height
        );
    }
    let frame_width = width as usize;
    let frame_height = width.min(height) as usize;
    let source_y = usize::from(frame) * frame_height;
    if source_y + frame_height > height as usize {
        anyhow::bail!(
            "Pokemon sprite {} {:?} animation frame {} exceeds {} source frames",
            species_id,
            side,
            frame,
            height as usize / frame_height
        );
    }
    // Exported Pokemon PNGs are already colourized with the normal species
    // palette. Resolve their pixels against that palette before applying the
    // requested normal/shiny palette; inferring indices from only the red
    // channel turns colours such as Chikorita's dark green into black.
    let source_palette = sheet.normal;
    let palette = if shiny {
        sheet.shiny_palette(asset_root)?
    } else {
        source_palette
    };
    let mut data = vec![0_u8; frame_width * frame_height * 4];
    copy_pokemon_frame_rgba(
        source,
        species_id,
        side,
        source_y,
        &source_palette,
        &palette,
        &mut data,
    );
    let mut image = Image::new(
        Extent3d {
            width,
            height: frame_height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(frame_width as f32, frame_height as f32),
    })
}

fn pokemon_asset_path(
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    extension: &str,
) -> PathBuf {
    let sprite_name = match side {
        PokemonSpriteSide::Front => "front",
        PokemonSpriteSide::Back => "back",
    };
    asset_root
        .runtime_assets()
        .join("gfx/pokemon")
        .join(species_id)
        .join(format!("{sprite_name}.{extension}"))
}

fn load_pokemon_palette(
    asset_root: &AssetRoot,
    species_id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
) -> Result<Palette> {
    if shiny {
        let species_id = if species_id.starts_with("unown_") {
            "unown"
        } else {
            species_id
        };
        let palette_path = asset_root
            .runtime_assets()
            .join("gfx/pokemon")
            .join(species_id)
            .join("shiny.pal");
        let content = crate::read_runtime_asset_to_string(&palette_path)
            .with_context(|| format!("read shiny Pokemon palette {}", palette_path.display()))?;
        // PokemonPalettes stores two colors; LoadPalette_White_Col1_Col2_Black
        // supplies the endpoints. These are not four-color palette files.
        let mut colors = Vec::new();
        for raw_line in content.lines() {
            let line = raw_line
                .split_once(';')
                .map_or(raw_line, |(line, _)| line)
                .trim();
            if line.starts_with("RGB") {
                let values = parse_rgb_values(line)?;
                anyhow::ensure!(values.len() == 3, "invalid Pokemon palette line {line:?}");
                colors.push(rgb_triplet_to_u8(&values)?);
            }
        }
        anyhow::ensure!(
            colors.len() == 2,
            "Pokemon palette {} must contain two colors",
            palette_path.display()
        );
        return Ok([[255, 255, 255], colors[0], colors[1], [0, 0, 0]]);
    }
    let side_palette_path = pokemon_asset_path(asset_root, species_id, side, "gbcpal");
    if crate::runtime_asset_exists(&side_palette_path) {
        return load_pokemon_gbcpal(&side_palette_path);
    }
    let normal_palette_path = asset_root
        .runtime_assets()
        .join("gfx/pokemon")
        .join(species_id)
        .join("normal.gbcpal");
    load_pokemon_gbcpal(&normal_palette_path)
}

fn load_pokemon_gbcpal(path: &Path) -> Result<Palette> {
    load_gbcpal_palette(path)
}

fn load_gbcpal_palette(path: &Path) -> Result<Palette> {
    let bytes = crate::read_runtime_asset(path)
        .with_context(|| format!("read GBC palette {}", path.display()))?;
    if bytes.len() < 8 {
        anyhow::bail!(
            "GBC palette {} has {} bytes; expected at least 8",
            path.display(),
            bytes.len()
        );
    }
    let mut colors = [[0_u8; 3]; 4];
    for index in 0..4 {
        let offset = index * 2;
        let value = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
        colors[index] = gbc_color_to_rgb(value);
    }
    Ok(colors)
}

fn gbc_color_to_rgb(value: u16) -> [u8; 3] {
    let red = (value & 0x1f) as u8;
    let green = ((value >> 5) & 0x1f) as u8;
    let blue = ((value >> 10) & 0x1f) as u8;
    [
        normalize_palette_component(red),
        normalize_palette_component(green),
        normalize_palette_component(blue),
    ]
}

fn copy_pokemon_frame_rgba(
    source: &image::RgbaImage,
    species: &str,
    side: PokemonSpriteSide,
    source_y: usize,
    source_palette: &Palette,
    palette: &Palette,
    target: &mut [u8],
) {
    use crystal_assets::sprite_mask;

    let width = source.width() as usize;
    let height = width.min(source.height() as usize);
    let start = source_y * width;
    let pixels = &source.as_raw().as_chunks::<4>().0[start..start + width * height];
    let mut indices: Vec<_> = pixels
        .iter()
        .map(|pixel| pokemon_palette_index(&image::Rgba(*pixel), source_palette))
        .collect();
    // A frame with its own alpha channel already distinguishes paper from
    // white markings. Key only fully opaque frames, before shiny recoloring.
    let clear = pixels
        .iter()
        .all(|pixel| pixel[3] == 255)
        .then(|| match side {
            PokemonSpriteSide::Front => {
                let mut mask =
                    sprite_mask::background(width, height, Some(species), |i| indices[i] == 0);
                sprite_mask::finish_portrait(species, &mut indices, [0, 1, 2, 3], Some(&mut mask));
                mask
            }
            PokemonSpriteSide::Back => {
                sprite_mask::back_portrait(width, height, species, &mut indices, [0, 1, 2, 3])
            }
        });
    for (i, pixel) in target.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if clear.as_ref().is_some_and(|mask| mask[i]) || pixels[i][3] == 0 {
            *pixel = [0; 4];
        } else {
            pixel[..3].copy_from_slice(&palette[indices[i]]);
            pixel[3] = pixels[i][3];
        }
    }
}

fn pokemon_palette_index(pixel: &image::Rgba<u8>, source_palette: &Palette) -> usize {
    let rgb = [pixel[0], pixel[1], pixel[2]];
    if let Some(index) = source_palette.iter().position(|colour| *colour == rgb) {
        return index;
    }
    match pixel[0] {
        0xff => 0,
        0xaa => 1,
        0x55 => 2,
        0x00 => 3,
        value => palette_index_from_gray(value),
    }
}

fn normalize_pokemon_asset_id(species_id: &str) -> String {
    // Bundled species directories retain the canonical ID's underscores.
    // Accept hyphenated callers without changing canonical names such as MR__MIME.
    species_id.trim().to_ascii_lowercase().replace('-', "_")
}

fn copy_source_image_rgba(
    source: &image::RgbaImage,
    width: usize,
    height: usize,
    palette: &Palette,
    transparent_zero: bool,
    target: &mut [u8],
) {
    for row in 0..height {
        for col in 0..width {
            let source_pixel = source.get_pixel(col as u32, row as u32);
            let offset = (row * width + col) * 4;
            if source_pixel[3] == 0 {
                target[offset + 3] = 0;
                continue;
            }
            let palette_index = palette_index_from_gray(source_pixel[0]);
            if transparent_zero && palette_index == 0 {
                target[offset + 3] = 0;
                continue;
            }
            let [red, green, blue] = palette[palette_index];
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn town_map_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    region: &str,
    player_gender: u8,
    tile_palettes: &[String],
    pokegear_tile_palettes: &[String],
    standalone: bool,
    unlocked_mask: u8,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    let region = if region.eq_ignore_ascii_case("KANTO") {
        "kanto"
    } else if region.eq_ignore_ascii_case("MINNESOTA") {
        "minnesota"
    } else {
        "johto"
    };
    let key = (
        format!(
            "{}:{region}:{unlocked_mask}",
            if standalone { "standalone" } else { "pokegear" }
        ),
        player_gender,
    );
    if !rendered_art.town_map_cache.contains_key(&key)
        && !rendered_art.town_map_errors.contains_key(&key)
    {
        match load_town_map_frame(
            asset_root,
            region,
            player_gender,
            tile_palettes,
            pokegear_tile_palettes,
            standalone,
            unlocked_mask,
            images,
        ) {
            Ok(frame) => {
                rendered_art.town_map_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .town_map_errors
                    .insert(key.clone(), format!("{error:#}"));
            }
        }
    }
    rendered_art.town_map_cache.get(&key).cloned()
}

fn load_town_map_frame(
    asset_root: &AssetRoot,
    region: &str,
    player_gender: u8,
    tile_palettes: &[String],
    pokegear_tile_palettes: &[String],
    standalone: bool,
    unlocked_mask: u8,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    load_town_map_frame_with_nests(
        asset_root,
        region,
        player_gender,
        tile_palettes,
        pokegear_tile_palettes,
        standalone,
        unlocked_mask,
        false,
        images,
    )
}

fn load_town_map_frame_with_nests(
    asset_root: &AssetRoot,
    region: &str,
    player_gender: u8,
    tile_palettes: &[String],
    pokegear_tile_palettes: &[String],
    standalone: bool,
    unlocked_mask: u8,
    nests: bool,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    const WIDTH_TILES: usize = 20;
    const HEIGHT_TILES: usize = 18;
    const TILE_PIXELS: usize = 8;
    let root = asset_root.runtime_assets().join("gfx/pokegear");
    let source_path = root.join("town_map.png");
    let source = crate::open_runtime_image(&source_path)
        .with_context(|| format!("decode Town Map tiles {}", source_path.display()))?
        .to_rgba8();
    anyhow::ensure!(
        source.width() == 128 && source.height() == 24,
        "Town Map tiles {} have dimensions {}x{}, expected 128x24",
        source_path.display(),
        source.width(),
        source.height()
    );
    anyhow::ensure!(
        tile_palettes.len() >= 48,
        "Town Map palette map has {} entries, expected at least 48",
        tile_palettes.len()
    );
    anyhow::ensure!(
        pokegear_tile_palettes.len() >= 5,
        "Pokégear palette map has {} entries, expected at least 5",
        pokegear_tile_palettes.len()
    );
    let palette_path = root.join(if player_gender == 0 {
        "pokegear.pal"
    } else {
        "pokegear_f.pal"
    });
    let palette_source = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read Town Map palette {}", palette_path.display()))?;
    let palettes = parse_palette_file(&palette_source, None)?;
    anyhow::ensure!(palettes.len() >= 6, "Town Map palette bank is incomplete");
    let tilemap_path = root.join(format!("{region}.bin"));
    let mut tilemap = if region == "minnesota" {
        minnesota_town_map::tilemap()
    } else {
        crate::read_runtime_asset(&tilemap_path)
            .with_context(|| format!("read Town Map tilemap {}", tilemap_path.display()))?
    };
    if tilemap.last() == Some(&0xff) {
        tilemap.pop();
    }
    anyhow::ensure!(
        tilemap.len() == WIDTH_TILES * HEIGHT_TILES,
        "Town Map tilemap {} has {} tiles, expected {}",
        tilemap_path.display(),
        tilemap.len(),
        WIDTH_TILES * HEIGHT_TILES
    );
    if nests {
        tilemap[WIDTH_TILES] = 0x06;
        tilemap[WIDTH_TILES + 1..2 * WIDTH_TILES - 1].fill(0x07);
        tilemap[2 * WIDTH_TILES - 1] = 0x17;
    } else if standalone {
        apply_standalone_town_map_frame(&mut tilemap);
    } else {
        // InitPokegearTilemap.Map replaces the third row with a border,
        // then Pokegear_FinishTilemap installs the unlocked card tabs.
        tilemap[2 * WIDTH_TILES] = 0x06;
        tilemap[2 * WIDTH_TILES + 1..3 * WIDTH_TILES - 1].fill(0x07);
        tilemap[3 * WIDTH_TILES - 1] = 0x17;
        apply_pokegear_card_tabs(&mut tilemap, unlocked_mask);
    }
    let pokegear_path = root.join("pokegear.png");
    let pokegear = crate::open_runtime_image(&pokegear_path)
        .with_context(|| format!("decode Pokégear tiles {}", pokegear_path.display()))?
        .to_rgba8();
    let width = WIDTH_TILES * TILE_PIXELS;
    let height = HEIGHT_TILES * TILE_PIXELS;
    let mut data = vec![0_u8; width * height * 4];
    for (map_index, tile_id) in tilemap.into_iter().enumerate() {
        let (sheet, tile, token) = if tile_id < 0x30 {
            (
                &source,
                usize::from(tile_id),
                &tile_palettes[usize::from(tile_id)],
            )
        } else if tile_id < 0x60 {
            let tile = usize::from(tile_id - 0x30);
            (
                &pokegear,
                tile,
                pokegear_tile_palettes
                    .get(tile)
                    .with_context(|| format!("missing Pokégear palette for tile {tile_id:#x}"))?,
            )
        } else {
            anyhow::bail!("Town Map tile id {tile_id:#x} has no compiled tile art");
        };
        let palette = &palettes[pokegear_palette_index(token)?];
        pokegear_blit_paletted_tile(
            sheet,
            tile,
            palette,
            (map_index % WIDTH_TILES) * TILE_PIXELS,
            (map_index / WIDTH_TILES) * TILE_PIXELS,
            width,
            &mut data,
        )?;
    }

    if !nests {
        // PokegearMap_UpdateLandmarkName owns a 12x2 tile panel at (8, 0).
        // The regional .bin contains the map underneath that panel; leaving it
        // intact makes the label collide with the map art. Clear the panel and
        // restore its map-pin tile exactly as the TypeScript/ASM composition does.
        let panel_colour = palettes[0][0];
        for row in 0..(2 * TILE_PIXELS) {
            for col in (8 * TILE_PIXELS)..width {
                let offset = (row * width + col) * 4;
                data[offset..offset + 3].copy_from_slice(&panel_colour);
                data[offset + 3] = 255;
            }
        }
        const MAP_LABEL_ICON_TILE: usize = 4; // VRAM tile $34 after PokegearGFX loads at $30.
        let icon_palette = match pokegear_tile_palettes[MAP_LABEL_ICON_TILE].as_str() {
            "BORDER" => 0,
            "EARTH" => 1,
            "MOUNTAIN" => 2,
            "CITY" => 3,
            "POI" => 4,
            "POI_MTN" => 5,
            token => anyhow::bail!("unknown Pokégear palette token {token}"),
        };
        let icon_x = (MAP_LABEL_ICON_TILE % 16) * TILE_PIXELS;
        let icon_y = (MAP_LABEL_ICON_TILE / 16) * TILE_PIXELS;
        for row in 0..TILE_PIXELS {
            for col in 0..TILE_PIXELS {
                let pixel = pokegear.get_pixel((icon_x + col) as u32, (icon_y + row) as u32);
                let colour = palettes[icon_palette][palette_index_from_gray(pixel[0])];
                let offset = (row * width + 8 * TILE_PIXELS + col) * 4;
                data[offset..offset + 3].copy_from_slice(&colour);
                data[offset + 3] = 255;
            }
        }
    } else {
        for pixel in data[..width * TILE_PIXELS * 4].chunks_exact_mut(4) {
            pixel[..3].copy_from_slice(&palettes[0][0]);
            pixel[3] = 255;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn apply_pokegear_card_tabs(tilemap: &mut [u8], unlocked_mask: u8) {
    // Pokegear_FinishTilemap uses $4f for missing cards, not font-space $7f.
    for row in 0..2 {
        tilemap[row * 20..row * 20 + 8].fill(0x4f);
    }
    for (bit, x, base) in [(0, 0, 0x46_u8), (1, 2, 0x40), (2, 4, 0x44), (3, 6, 0x42)] {
        if bit != 0 && unlocked_mask & (1 << bit) == 0 {
            continue;
        }
        tilemap[x] = base;
        tilemap[x + 1] = base + 1;
        tilemap[20 + x] = base + 0x10;
        tilemap[20 + x + 1] = base + 0x11;
    }
}

fn apply_standalone_town_map_frame(tilemap: &mut [u8]) {
    const WIDTH_TILES: usize = 20;
    tilemap[0] = 0x06;
    tilemap[1..7].fill(0x07);
    tilemap[7] = 0x17;
    tilemap[WIDTH_TILES + 7] = 0x16;
    tilemap[2 * WIDTH_TILES + 7] = 0x26;
    tilemap[2 * WIDTH_TILES + 8..2 * WIDTH_TILES + 19].fill(0x07);
    tilemap[2 * WIDTH_TILES + 19] = 0x17;
}

fn pokegear_card_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    page: PokegearPage,
    player_gender: u8,
    unlocked_mask: u8,
    phone_service: bool,
    town_tile_palettes: &[String],
    pokegear_tile_palettes: &[String],
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    let card = match page {
        PokegearPage::Clock => "clock",
        PokegearPage::Phone => "phone",
        PokegearPage::Radio => "radio",
        PokegearPage::Map => anyhow::bail!("Town Map uses its regional tilemap renderer"),
    };
    let key = (
        format!("{card}:{unlocked_mask:02x}:{}", u8::from(phone_service)),
        player_gender,
    );
    if !rendered_art.town_map_cache.contains_key(&key)
        && !rendered_art.town_map_errors.contains_key(&key)
    {
        match load_pokegear_card_frame(
            asset_root,
            page,
            player_gender,
            unlocked_mask,
            phone_service,
            town_tile_palettes,
            pokegear_tile_palettes,
            images,
        ) {
            Ok(frame) => {
                rendered_art.town_map_cache.insert(key.clone(), frame);
            }
            Err(error) => {
                rendered_art
                    .town_map_errors
                    .insert(key.clone(), format!("{error:#}"));
            }
        }
    }
    if let Some(error) = rendered_art.town_map_errors.get(&key) {
        anyhow::bail!("{error}");
    }
    rendered_art
        .town_map_cache
        .get(&key)
        .cloned()
        .with_context(|| format!("Pokégear card {key:?} has no rendered frame"))
}

fn decode_pokegear_card_tilemap(source: &[u8]) -> Result<Vec<u8>> {
    const TILE_COUNT: usize = 20 * 18;
    let mut tilemap = vec![0x4f; TILE_COUNT];
    let mut source_index = 0;
    let mut target_index: usize = 0;
    let mut terminated = false;
    while source_index < source.len() {
        let tile = source[source_index];
        source_index += 1;
        if tile == 0xff {
            terminated = true;
            break;
        }
        let count = *source
            .get(source_index)
            .context("Pokégear RLE stream ends before its run count")?;
        source_index += 1;
        let end = target_index
            .checked_add(usize::from(count))
            .context("Pokégear RLE run length overflow")?;
        anyhow::ensure!(
            end <= TILE_COUNT,
            "Pokégear RLE stream expands beyond the 20x18 tilemap"
        );
        tilemap[target_index..end].fill(tile);
        target_index = end;
    }
    anyhow::ensure!(terminated, "Pokégear RLE stream has no terminator");
    Ok(tilemap)
}

fn pokegear_palette_index(token: &str) -> Result<usize> {
    match token {
        "BORDER" => Ok(0),
        "EARTH" => Ok(1),
        "MOUNTAIN" => Ok(2),
        "CITY" => Ok(3),
        "POI" => Ok(4),
        "POI_MTN" => Ok(5),
        _ => anyhow::bail!("unknown Pokégear palette token {token}"),
    }
}

fn load_pokegear_card_frame(
    asset_root: &AssetRoot,
    page: PokegearPage,
    player_gender: u8,
    unlocked_mask: u8,
    phone_service: bool,
    town_tile_palettes: &[String],
    pokegear_tile_palettes: &[String],
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    const WIDTH_TILES: usize = 20;
    const HEIGHT_TILES: usize = 18;
    const TILE_PIXELS: usize = 8;
    let card = match page {
        PokegearPage::Clock => "clock",
        PokegearPage::Phone => "phone",
        PokegearPage::Radio => "radio",
        PokegearPage::Map => anyhow::bail!("Town Map uses its regional tilemap renderer"),
    };
    anyhow::ensure!(
        town_tile_palettes.len() >= 48,
        "Town Map palette map is incomplete"
    );
    anyhow::ensure!(
        pokegear_tile_palettes.len() >= 48,
        "Pokégear palette map is incomplete"
    );
    let root = asset_root.runtime_assets().join("gfx/pokegear");
    let town = crate::open_runtime_image(root.join("town_map.png"))
        .context("decode Town Map tile bank for Pokégear")?
        .to_rgba8();
    let pokegear = crate::open_runtime_image(root.join("pokegear.png"))
        .context("decode Pokégear tile bank")?
        .to_rgba8();
    anyhow::ensure!(
        town.width() == 128 && town.height() == 24,
        "Town Map tile bank dimensions changed"
    );
    anyhow::ensure!(
        pokegear.width() == 128 && pokegear.height() == 24,
        "Pokégear tile bank dimensions changed"
    );
    let palette_path = root.join(if player_gender == 0 {
        "pokegear.pal"
    } else {
        "pokegear_f.pal"
    });
    let palettes = parse_palette_file(
        &crate::read_runtime_asset_to_string(&palette_path)
            .with_context(|| format!("read Pokégear palette {}", palette_path.display()))?,
        None,
    )?;
    anyhow::ensure!(palettes.len() >= 6, "Pokégear palette bank is incomplete");
    let rle_path = root.join(format!("{card}.tilemap.rle"));
    let mut tilemap = decode_pokegear_card_tilemap(
        &crate::read_runtime_asset(&rle_path)
            .with_context(|| format!("read Pokégear tilemap {}", rle_path.display()))?,
    )?;

    apply_pokegear_card_tabs(&mut tilemap, unlocked_mask);
    if page == PokegearPage::Phone {
        tilemap[WIDTH_TILES + 17] = 0x3c;
        tilemap[WIDTH_TILES + 18] = 0x3d;
        tilemap[2 * WIDTH_TILES + 17] = 0x3e;
        tilemap[2 * WIDTH_TILES + 18] = if phone_service { 0x3f } else { 0x4f };
    }

    if page == PokegearPage::Radio {
        // NoRadioName clears the station-name window after the RLE card loads.
        for row in 8..11 {
            tilemap[row * WIDTH_TILES + 1..row * WIDTH_TILES + 19].fill(0x7f);
        }
    }

    let width = WIDTH_TILES * TILE_PIXELS;
    let height = HEIGHT_TILES * TILE_PIXELS;
    let mut data = vec![0_u8; width * height * 4];
    for (map_index, tile_id) in tilemap.into_iter().enumerate() {
        let target_x = (map_index % WIDTH_TILES) * TILE_PIXELS;
        let target_y = (map_index / WIDTH_TILES) * TILE_PIXELS;
        if tile_id == 0x7f {
            pokegear_fill_rect(
                &mut data,
                width,
                target_x,
                target_y,
                TILE_PIXELS,
                TILE_PIXELS,
                palettes[0][0],
            );
            continue;
        }
        let (source, tile, token) = if tile_id < 0x30 {
            (
                &town,
                usize::from(tile_id),
                &town_tile_palettes[usize::from(tile_id)],
            )
        } else if tile_id < 0x60 {
            let tile = usize::from(tile_id - 0x30);
            (&pokegear, tile, &pokegear_tile_palettes[tile])
        } else {
            anyhow::bail!("Pokégear card tile id ${tile_id:02x} has no compiled tile art");
        };
        let palette = &palettes[pokegear_palette_index(token)?];
        pokegear_blit_paletted_tile(source, tile, palette, target_x, target_y, width, &mut data)?;
    }

    let frame_source =
        crate::open_runtime_image(asset_root.runtime_assets().join("gfx/frames/1.png"))
            .context("decode Pokégear textbox frame")?
            .to_rgba8();
    draw_pokegear_textbox(&frame_source, &palettes[0], width, &mut data)?;

    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    Ok(SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32),
    })
}

fn pokegear_fill_rect(
    target: &mut [u8],
    target_width: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    colour: [u8; 3],
) {
    for row in y..y + height {
        for col in x..x + width {
            let offset = (row * target_width + col) * 4;
            target[offset..offset + 3].copy_from_slice(&colour);
            target[offset + 3] = 255;
        }
    }
}

fn pokegear_blit_paletted_tile(
    source: &image::RgbaImage,
    tile: usize,
    palette: &Palette,
    target_x: usize,
    target_y: usize,
    target_width: usize,
    target: &mut [u8],
) -> Result<()> {
    const TILE_PIXELS: usize = 8;
    let columns = source.width() as usize / TILE_PIXELS;
    let source_x = tile % columns * TILE_PIXELS;
    let source_y = tile / columns * TILE_PIXELS;
    anyhow::ensure!(
        source_y + TILE_PIXELS <= source.height() as usize,
        "Pokégear tile {tile} is outside its source sheet"
    );
    for row in 0..TILE_PIXELS {
        for col in 0..TILE_PIXELS {
            let pixel = source.get_pixel((source_x + col) as u32, (source_y + row) as u32);
            let colour = palette[palette_index_from_gray(pixel[0])];
            let offset = ((target_y + row) * target_width + target_x + col) * 4;
            target[offset..offset + 3].copy_from_slice(&colour);
            target[offset + 3] = 255;
        }
    }
    Ok(())
}

fn draw_pokegear_textbox(
    source: &image::RgbaImage,
    palette: &Palette,
    target_width: usize,
    target: &mut [u8],
) -> Result<()> {
    anyhow::ensure!(
        source.width() == 24 && source.height() == 16,
        "Pokégear textbox frame must be 24x16"
    );
    let top = 12;
    pokegear_fill_rect(
        target,
        target_width,
        8,
        (top + 1) * 8,
        18 * 8,
        4 * 8,
        palette[0],
    );
    for x in 0..20 {
        let tile = if x == 0 {
            0
        } else if x == 19 {
            2
        } else {
            1
        };
        pokegear_blit_paletted_tile(source, tile, palette, x * 8, top * 8, target_width, target)?;
        let tile = if x == 0 {
            4
        } else if x == 19 {
            5
        } else {
            1
        };
        pokegear_blit_paletted_tile(source, tile, palette, x * 8, 17 * 8, target_width, target)?;
    }
    for y in 13..17 {
        pokegear_blit_paletted_tile(source, 3, palette, 0, y * 8, target_width, target)?;
        pokegear_blit_paletted_tile(source, 3, palette, 19 * 8, y * 8, target_width, target)?;
    }
    Ok(())
}

fn cached_sprite_art<'a>(
    rendered_art: &'a mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    sprite_id: &str,
    palette_id: u8,
    time_of_day: &str,
    images: &mut Assets<Image>,
) -> Option<&'a SpriteArt> {
    let key = SpriteArtKey {
        sprite_id: sprite_id.to_string(),
        palette_id: palette_id & 0x7,
        time_of_day: normalize_tileset_time_of_day(time_of_day),
    };
    if !rendered_art.sprite_cache.contains_key(&key) {
        match load_sprite_art(
            asset_root,
            &key.sprite_id,
            key.palette_id,
            &key.time_of_day,
            images,
        ) {
            Ok(art) => {
                rendered_art.sprite_errors.remove(&key);
                rendered_art.sprite_cache.insert(key.clone(), art);
            }
            Err(error) => {
                rendered_art
                    .sprite_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.sprite_cache.get(&key)
}

fn load_sprite_art(
    asset_root: &AssetRoot,
    sprite_id: &str,
    palette_id: u8,
    time_of_day: &str,
    images: &mut Assets<Image>,
) -> Result<SpriteArt> {
    if let Some(art) = northstar_cast::field(asset_root, sprite_id, images)? {
        return Ok(art);
    }
    if let Some(art) = pokemon_overworld_art::load(asset_root, sprite_id, images)? {
        return Ok(art);
    }
    let sprite_path = sprite_asset_path(asset_root, sprite_id);
    let mut source = crate::open_runtime_image(&sprite_path)
        .with_context(|| format!("decode overworld sprite PNG {}", sprite_path.display()))?
        .to_rgba8();
    let (width, height) = source.dimensions();
    if width == 0 || height == 0 || height % width != 0 {
        anyhow::bail!(
            "overworld sprite {} has invalid frame sheet dimensions {}x{}",
            sprite_id,
            width,
            height
        );
    }
    let frame_size = width as usize;
    let frame_count = (height / width) as usize;
    let authored_palette_path = sprite_path.with_extension("gbcpal");
    let canoe_rider = matches!(sprite_id, "mn_canoe_chris" | "mn_canoe_kris");
    let palette = if sprite_id.starts_with("mn_")
        && !canoe_rider
        && crate::runtime_asset_exists(&authored_palette_path)
    {
        load_gbcpal_palette(&authored_palette_path)?
    } else {
        let palette_bank = load_npc_sprite_palette_bank(asset_root, time_of_day)?;
        *palette_bank
            .get(usize::from(palette_id & 0x7))
            .context("requested NPC sprite palette is missing")?
    };
    if let Some(art) = northstar_cast::revised_field(sprite_id, &mut source, &palette, images) {
        return Ok(art);
    }
    let effective_frame_count = if is_padded_static_sprite_sheet(&source, frame_size, frame_count) {
        1
    } else {
        frame_count
    };
    if canoe_rider && effective_frame_count == 6 {
        return Ok(moving_sprite_art(|frame, mirror| {
            create_sprite_frame_inner(&source, frame_size, frame, &palette, mirror, images, true)
        }));
    }
    map_sprite_sheet_frames(
        sprite_id,
        &source,
        frame_size,
        effective_frame_count,
        &palette,
        images,
    )
}

fn sprite_asset_path(asset_root: &AssetRoot, sprite_id: &str) -> PathBuf {
    let runtime_assets = asset_root.runtime_assets();
    if let Some(icon_id) = sprite_id.strip_prefix("icon_") {
        runtime_assets
            .join("gfx/icons")
            .join(format!("{icon_id}.png"))
    } else {
        runtime_assets
            .join("gfx/sprites")
            .join(format!("{sprite_id}.png"))
    }
}

fn emote_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    emote_id: &str,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    if !rendered_art.emote_cache.contains_key(emote_id)
        && !rendered_art.emote_errors.contains_key(emote_id)
    {
        let asset_name = match emote_id {
            "EMOTE_BOLT" => "bolt",
            "EMOTE_FISH" => "fish",
            "EMOTE_HAPPY" => "happy",
            "EMOTE_HEART" => "heart",
            "EMOTE_QUESTION" => "question",
            "EMOTE_SAD" => "sad",
            "EMOTE_SHOCK" => "shock",
            "EMOTE_SLEEP" => "sleep",
            other => {
                rendered_art
                    .emote_errors
                    .insert(other.to_string(), format!("unknown emote id {other}"));
                return None;
            }
        };
        let path = asset_root
            .runtime_assets()
            .join("gfx/emotes")
            .join(format!("{asset_name}.png"));
        let loaded = (|| -> Result<SpriteFrame> {
            let mut source = crate::open_runtime_image(&path)
                .with_context(|| format!("decode emote PNG {}", path.display()))?
                .to_rgba8();
            let (width, height) = source.dimensions();
            if width == 0 || height == 0 {
                anyhow::bail!("emote PNG {} is empty", path.display());
            }
            // Match TypeScript's EmoteSurfaceCache: the color in the source
            // image's top-left pixel is the sprite background, not visible
            // art. The checked-in 2-bit PNGs are opaque, so uploading them
            // directly produces a large white square around every emote.
            let background = *source.get_pixel(0, 0);
            if background[3] != 0 {
                for pixel in source.pixels_mut() {
                    if *pixel == background {
                        pixel[3] = 0;
                    }
                }
            }
            let mut image = Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                source.into_raw(),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            image.sampler = ImageSampler::nearest();
            Ok(SpriteFrame {
                handle: images.add(image),
                size: Vec2::new(width as f32 * 4.0, height as f32 * 4.0),
            })
        })();
        match loaded {
            Ok(frame) => {
                rendered_art.emote_cache.insert(emote_id.to_string(), frame);
            }
            Err(error) => {
                rendered_art
                    .emote_errors
                    .insert(emote_id.to_string(), error.to_string());
            }
        }
    }
    rendered_art.emote_cache.get(emote_id).cloned()
}

fn ledge_shadow_frame_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Option<SpriteFrame> {
    if rendered_art.ledge_shadow.is_none() && rendered_art.ledge_shadow_error.is_none() {
        let path = asset_root.runtime_assets().join("gfx/overworld/shadow.png");
        let loaded = (|| -> Result<SpriteFrame> {
            let source = crate::open_runtime_image(&path)
                .with_context(|| format!("decode ledge shadow PNG {}", path.display()))?
                .to_rgba8();
            let (width, height) = source.dimensions();
            if width as usize != SOURCE_TILE_SIZE || height as usize != SOURCE_TILE_SIZE {
                anyhow::bail!(
                    "ledge shadow PNG {} is {}x{}, expected one {}x{} source tile",
                    path.display(),
                    width,
                    height,
                    SOURCE_TILE_SIZE,
                    SOURCE_TILE_SIZE,
                );
            }
            // FacingShadow places tile $fc at x=0 and an X-flipped copy at
            // x=8. Preserve the complete two-piece OAM footprint.
            let second_piece_x = width;
            let combined_width = width
                .checked_add(second_piece_x)
                .context("ledge shadow combined width overflow")?;
            let mut base = image::RgbaImage::new(width, height);
            for y in 0..height {
                for x in 0..width {
                    let pixel = source.get_pixel(width - 1 - x, height - 1 - y);
                    let transparent = pixel[0] > 240 && pixel[1] > 240 && pixel[2] > 240;
                    base.put_pixel(
                        x,
                        y,
                        image::Rgba([
                            pixel[0],
                            pixel[1],
                            pixel[2],
                            if transparent { 0 } else { 255 },
                        ]),
                    );
                }
            }
            let mut combined = image::RgbaImage::new(combined_width, height);
            for y in 0..height {
                for x in 0..width {
                    let flipped = *base.get_pixel(width - 1 - x, y);
                    if flipped[3] != 0 {
                        combined.put_pixel(x, y, flipped);
                    }
                    let pixel = *base.get_pixel(x, y);
                    if pixel[3] != 0 {
                        combined.put_pixel(x + second_piece_x, y, pixel);
                    }
                }
            }
            let mut image = Image::new(
                Extent3d {
                    width: combined_width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                combined.into_raw(),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            image.sampler = ImageSampler::nearest();
            Ok(SpriteFrame {
                handle: images.add(image),
                size: Vec2::new(combined_width as f32 * 4.0, height as f32 * 4.0),
            })
        })();
        match loaded {
            Ok(frame) => rendered_art.ledge_shadow = Some(frame),
            Err(error) => rendered_art.ledge_shadow_error = Some(error.to_string()),
        }
    }
    rendered_art.ledge_shadow.clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GrassRustleOamPiece {
    x: u32,
    y: u32,
    flip_x: bool,
}

impl GrassRustleOamPiece {
    const fn new(x: u32, y: u32, flip_x: bool) -> Self {
        Self { x, y, flip_x }
    }
}

const GRASS_RUSTLE_CANVAS_SOURCE_SIZE: UVec2 = UVec2::new(18, 9);
const GRASS_RUSTLE_OAM_LAYOUTS: [[GrassRustleOamPiece; 2]; 2] = [
    [
        GrassRustleOamPiece::new(1, 0, false),
        GrassRustleOamPiece::new(9, 0, true),
    ],
    [
        GrassRustleOamPiece::new(0, 1, false),
        GrassRustleOamPiece::new(10, 1, true),
    ],
];

fn grass_rustle_art_key(tileset_id: &str, time_of_day: &str) -> (String, String) {
    let style = match tileset_id {
        "mn_prairie_kanto" | "mn_prairie_headwaters" => tileset_id,
        _ => winter_render_behavior::grass_cache_style(tileset_id).unwrap_or("native"),
    };
    (style.to_owned(), normalize_tileset_time_of_day(time_of_day))
}

fn grass_rustle_frames_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    tileset_id: &str,
    time_of_day: &str,
    images: &mut Assets<Image>,
) -> Option<[SpriteFrame; 2]> {
    let key = grass_rustle_art_key(tileset_id, time_of_day);
    if !rendered_art.grass_rustle_cache.contains_key(&key)
        && !rendered_art.grass_rustle_errors.contains_key(&key)
    {
        let path = asset_root
            .runtime_assets()
            .join("gfx/overworld/grass_rustle.png");
        let loaded = (|| -> Result<[SpriteFrame; 2]> {
            let source = crate::open_runtime_image(&path)
                .with_context(|| format!("decode grass rustle PNG {}", path.display()))?
                .to_rgba8();
            let (width, height) = source.dimensions();
            if width as usize != SOURCE_TILE_SIZE || height as usize != SOURCE_TILE_SIZE {
                anyhow::bail!(
                    "grass rustle PNG {} is {}x{}, expected one {}x{} source tile",
                    path.display(),
                    width,
                    height,
                    SOURCE_TILE_SIZE,
                    SOURCE_TILE_SIZE,
                );
            }
            let background = *source.get_pixel(0, 0);
            let palette = if let Some(palette) =
                winter_render_behavior::grass_palette(asset_root, tileset_id, &key.1)?
            {
                palette
            } else {
                let (palette_bank, palette_index) = if key.0 == "native" {
                    (load_npc_sprite_palette_bank(asset_root, &key.1)?, 6)
                } else {
                    (
                        load_tileset_palette_bank(asset_root, tileset_id, &key.1)?
                            .context("prairie grass rustle has no background palette bank")?,
                        7,
                    )
                };
                *palette_bank
                    .get(palette_index)
                    .context("grass rustle palette bank lacks its authored palette")?
            };
            let build = |layout: [GrassRustleOamPiece; 2],
                         images: &mut Assets<Image>|
             -> SpriteFrame {
                let canvas_width = GRASS_RUSTLE_CANVAS_SOURCE_SIZE.x;
                let canvas_height = GRASS_RUSTLE_CANVAS_SOURCE_SIZE.y;
                let mut pixels = vec![0; canvas_width as usize * canvas_height as usize * 4];
                for piece in layout {
                    for y in 0..height {
                        for x in 0..width {
                            let source_x = if piece.flip_x { width - 1 - x } else { x };
                            let pixel = source.get_pixel(source_x, y);
                            if *pixel == background {
                                continue;
                            }
                            let target_x = piece.x + x;
                            let target_y = piece.y + y;
                            let offset =
                                (target_y as usize * canvas_width as usize + target_x as usize) * 4;
                            let color = palette[palette_index_from_gray(pixel[0])];
                            pixels[offset] = color[0];
                            pixels[offset + 1] = color[1];
                            pixels[offset + 2] = color[2];
                            pixels[offset + 3] = 255;
                        }
                    }
                }
                let mut image = Image::new(
                    Extent3d {
                        width: canvas_width,
                        height: canvas_height,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    pixels,
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::default(),
                );
                image.sampler = ImageSampler::nearest();
                SpriteFrame {
                    handle: images.add(image),
                    size: Vec2::new(canvas_width as f32 * 4.0, canvas_height as f32 * 4.0),
                }
            };
            Ok([
                build(GRASS_RUSTLE_OAM_LAYOUTS[0], images),
                build(GRASS_RUSTLE_OAM_LAYOUTS[1], images),
            ])
        })();
        match loaded {
            Ok(frames) => {
                rendered_art.grass_rustle_cache.insert(key.clone(), frames);
            }
            Err(error) => {
                rendered_art
                    .grass_rustle_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.grass_rustle_cache.get(&key).cloned()
}

fn boulder_dust_frames_for_art(
    rendered_art: &mut RenderedTilesetArt,
    asset_root: &AssetRoot,
    time_of_day: &str,
    images: &mut Assets<Image>,
) -> Option<[SpriteFrame; 2]> {
    let key = normalize_tileset_time_of_day(time_of_day);
    if !rendered_art.boulder_dust_cache.contains_key(&key)
        && !rendered_art.boulder_dust_errors.contains_key(&key)
    {
        let path = asset_root
            .runtime_assets()
            .join("gfx/overworld/boulder_dust.png");
        let loaded = (|| -> Result<[SpriteFrame; 2]> {
            let source = crate::open_runtime_image(&path)
                .with_context(|| format!("decode boulder dust PNG {}", path.display()))?
                .to_rgba8();
            let (width, height) = source.dimensions();
            if width != 8 || height != 16 {
                anyhow::bail!(
                    "boulder dust PNG {} must be 8x16, found {width}x{height}",
                    path.display()
                );
            }
            let background = *source.get_pixel(0, 0);
            let palette_bank = load_npc_sprite_palette_bank(asset_root, &key)?;
            let palette = palette_bank
                .get(5)
                .context("boulder dust palette bank has no PAL_OW_EMOTE palette 5")?;
            let build = |tile: u32, images: &mut Assets<Image>| -> SpriteFrame {
                let mut pixels = vec![0; 16 * 16 * 4];
                for y in 0..16_u32 {
                    for x in 0..16_u32 {
                        let pixel = source.get_pixel(x % 8, tile * 8 + y % 8);
                        if *pixel == background {
                            continue;
                        }
                        let offset = (y as usize * 16 + x as usize) * 4;
                        let color = palette[palette_index_from_gray(pixel[0])];
                        pixels[offset] = color[0];
                        pixels[offset + 1] = color[1];
                        pixels[offset + 2] = color[2];
                        pixels[offset + 3] = 255;
                    }
                }
                let mut image = Image::new(
                    Extent3d {
                        width: 16,
                        height: 16,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    pixels,
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::default(),
                );
                image.sampler = ImageSampler::nearest();
                SpriteFrame {
                    handle: images.add(image),
                    size: Vec2::splat(64.0),
                }
            };
            Ok([build(0, images), build(1, images)])
        })();
        match loaded {
            Ok(frames) => {
                rendered_art.boulder_dust_cache.insert(key.clone(), frames);
            }
            Err(error) => {
                rendered_art
                    .boulder_dust_errors
                    .insert(key.clone(), error.to_string());
            }
        }
    }
    rendered_art.boulder_dust_cache.get(&key).cloned()
}

fn resolve_visible_object_sprite_asset_id(
    asset_root: &AssetRoot,
    sprite: &str,
    variable_sprites: &BTreeMap<String, String>,
    menu_icons: &BTreeMap<String, String>,
) -> String {
    let requested = variable_sprites
        .get(sprite)
        .map(String::as_str)
        .unwrap_or(sprite);
    let normalized = requested
        .trim()
        .to_ascii_lowercase()
        .strip_prefix("sprite_")
        .unwrap_or(requested.trim())
        .to_ascii_lowercase();
    if menu_icons.contains_key(&normalized.to_ascii_uppercase())
        && let Some(custom) = pokemon_overworld_art::sprite_id_if_present(asset_root, &normalized)
    {
        return custom;
    }
    let mut candidates = vec![normalized.replace('-', "_")];
    if candidates[0] == "pokeball" {
        candidates.push("poke_ball".to_string());
    }
    // The TS renderer resolves species-only object sprites through menu
    // icons.  Keep the same useful path for Rust packs that contain the
    // corresponding icon asset.
    candidates.push(format!("icon_{normalized}"));
    if let Some(icon_token) = menu_icons.get(&normalized.to_ascii_uppercase()) {
        let icon = icon_token.trim().to_ascii_lowercase();
        if !icon.is_empty() {
            candidates.push(if icon.starts_with("icon_") {
                icon
            } else {
                format!("icon_{icon}")
            });
        }
    }
    candidates
        .into_iter()
        .find(|candidate| crate::runtime_asset_exists(sprite_asset_path(asset_root, candidate)))
        .unwrap_or_else(|| normalized.replace('-', "_"))
}

/// Preserve named NPC identities verified against the pack's dialogue and cries.
/// Their sprite names can refer to shared icon art. Keep these exceptions at the
/// publisher boundary: the model renderer must not guess from generic art.
fn visible_map_object_model_source_from_data(
    data: &crystal_assets::GameDataSet,
    map: &str,
    object: &crate::core::map::ObjectEvent,
    visible_sprite: &str,
    bitmap_source: &str,
    variable_sprites: &BTreeMap<String, String>,
    menu_icons: &BTreeMap<String, String>,
) -> String {
    let trainer_class = data
        .maps
        .get(map)
        .and_then(|module| module.trainer_scripts.get(&object.script))
        .map(|trainer| trainer.trainer_class.as_str());
    if let Some(source) = shared_swimmer_model_source(
        object,
        visible_sprite,
        bitmap_source,
        variable_sprites,
        trainer_class,
    ) {
        return source.into();
    }
    visible_map_object_model_source_id(
        map,
        object,
        visible_sprite,
        bitmap_source,
        variable_sprites,
        menu_icons,
    )
}

fn shared_swimmer_model_source(
    object: &crate::core::map::ObjectEvent,
    visible_sprite: &str,
    bitmap_source: &str,
    variable_sprites: &BTreeMap<String, String>,
    trainer_class: Option<&str>,
) -> Option<&'static str> {
    // The Olivine rival scene later assigns this shared token to male
    // swimmers. A fresh location preview can still carry its initial rival
    // bitmap. The compiled trainer header proves who occupies the water;
    // neither the classic image nor the script's variable state is changed.
    (trainer_class == Some("SWIMMERM")
        && object.object_type == "OBJECTTYPE_TRAINER"
        && object.sprite == "SPRITE_OLIVINE_RIVAL"
        && visible_sprite == object.sprite
        && bitmap_source == "rival"
        && variable_sprites
            .get(visible_sprite)
            .is_some_and(|s| s == "SPRITE_RIVAL"))
    .then_some("swimmer_guy")
}

fn visible_map_object_model_source_id(
    map: &str,
    object: &crate::core::map::ObjectEvent,
    visible_sprite: &str,
    bitmap_source: &str,
    variable_sprites: &BTreeMap<String, String>,
    menu_icons: &BTreeMap<String, String>,
) -> String {
    // These authored NPCs reuse species-named menu-icon art, but their text
    // and cry identify different Pokemon. Preserve the bitmap and resolve identity here,
    // with the same replacement guards as Amphy below.
    let named_pokemon = match (
        map,
        object.object_identifier.as_deref(),
        object.script.as_str(),
    ) {
        ("CopycatsHouse2F", Some("COPYCATSHOUSE2F_DODRIO"), "CopycatsDodrio") => {
            Some(("DODRIO", "SPRITE_MOLTRES", "moltres"))
        }
        ("MrFujisHouse", Some("MRFUJISHOUSE_PIDGEY"), "MrFujisPidgey") => {
            Some(("PIDGEY", "SPRITE_MOLTRES", "moltres"))
        }
        ("Route28SteelWingHouse", Some("ROUTE28STEELWINGHOUSE_FEAROW"), "CelebritysFearow") => {
            Some(("FEAROW", "SPRITE_MOLTRES", "moltres"))
        }
        ("MrFujisHouse", Some("MRFUJISHOUSE_PSYDUCK"), "MrFujisPsyduck") => {
            Some(("PSYDUCK", "SPRITE_RHYDON", "rhydon"))
        }
        ("MrFujisHouse", Some("MRFUJISHOUSE_NIDORINO"), "MrFujisNidorino") => {
            Some(("NIDORINO", "SPRITE_GROWLITHE", "growlithe"))
        }
        ("CharcoalKiln", Some("CHARCOALKILN_MOLTRES"), "CharcoalKilnFarfetchd") => {
            Some(("FARFETCH_D", "SPRITE_MOLTRES", "moltres"))
        }
        ("TeamRocketBaseB3F", Some("TEAMROCKETBASEB3F_MOLTRES"), "RocketBaseMurkrow") => {
            Some(("MURKROW", "SPRITE_MOLTRES", "moltres"))
        }
        ("ViridianNicknameSpeechHouse", Some("VIRIDIANNICKNAMESPEECHHOUSE_SPEARY"), "Speary") => {
            Some(("SPEAROW", "SPRITE_MOLTRES", "moltres"))
        }
        ("ViridianNicknameSpeechHouse", Some("VIRIDIANNICKNAMESPEECHHOUSE_RATTEY"), "Rattey") => {
            Some(("RATTATA", "SPRITE_GROWLITHE", "growlithe"))
        }
        (
            "PewterNidoranSpeechHouse",
            Some("PEWTERNIDORANSPEECHHOUSE_NIDORAN_M"),
            "PewterNidoran",
        ) => Some(("NIDORAN_M", "SPRITE_GROWLITHE", "growlithe")),
        ("NationalPark", Some("NATIONALPARK_PERSIAN"), "NationalParkPersian") => {
            Some(("PERSIAN", "SPRITE_GROWLITHE", "growlithe"))
        }
        ("RadioTower4F", Some("RADIOTOWER4F_GROWLITHE"), "RadioTowerMeowth") => {
            Some(("MEOWTH", "SPRITE_GROWLITHE", "growlithe"))
        }
        ("VermilionCity", Some("VERMILIONCITY_BIG_SNORLAX"), "VermilionSnorlax") => {
            Some(("SNORLAX", "SPRITE_BIG_SNORLAX", "big_snorlax"))
        }
        ("CeladonMansion1F", Some("CELADONMANSION1F_GROWLITHE1"), "CeladonMansion1FMeowth") => {
            Some(("MEOWTH", "SPRITE_GROWLITHE", "growlithe"))
        }
        ("CeladonMansion1F", Some("CELADONMANSION1F_GROWLITHE2"), "CeladonMansion1FNidoranF") => {
            Some(("NIDORAN_F", "SPRITE_GROWLITHE", "growlithe"))
        }
        (
            "CeruleanTradeSpeechHouse",
            Some("CERULEANTRADESPEECHHOUSE_RHYDON"),
            "CeruleanTradeSpeechHouseRhydonScript",
        ) => Some(("KANGASKHAN", "SPRITE_RHYDON", "rhydon")),
        _ => None,
    };
    if let Some((species, sprite, bitmap)) = named_pokemon {
        if object.object_type == "OBJECTTYPE_SCRIPT"
            && object.sprite == sprite
            && visible_sprite == sprite
            && (bitmap_source == bitmap
                || menu_icons
                    .get(sprite.strip_prefix("SPRITE_").unwrap_or(sprite))
                    .is_some_and(|icon| icon.to_ascii_lowercase() == bitmap_source))
            && !variable_sprites.contains_key(visible_sprite)
            && menu_icons.contains_key(species)
        {
            return format!("species:{species}:{bitmap_source}");
        }
    }
    // A replaced sprite wins over the named source identity. Do not turn a
    // modded actor, a different shared monster, or an icon into Ampharos.
    if map == "OlivineLighthouse6F"
        && object.object_identifier.as_deref() == Some("OLIVINELIGHTHOUSE6F_MONSTER")
        && object.script == "OlivineLighthouseAmphy"
        && object.object_type == "OBJECTTYPE_SCRIPT"
        && object.sprite == "SPRITE_MONSTER"
        && visible_sprite == "SPRITE_MONSTER"
        && bitmap_source == "monster"
        && !variable_sprites.contains_key(visible_sprite)
        && menu_icons.contains_key("AMPHAROS")
    {
        return format!("species:AMPHAROS:{bitmap_source}");
    }
    visible_object_model_source_id(
        map,
        &object.sprite,
        visible_sprite,
        bitmap_source,
        variable_sprites,
        menu_icons,
    )
}

/// The pack's named lake object starts a BATTLETYPE_FORCESHINY Gyarados.
/// Guard its exact source identity and red palette; a replaced sprite or
/// another Gyarados keeps its own appearance. No map-wide color inference.
fn visible_map_object_model_palette(
    root: &AssetRoot,
    map: &str,
    object: &crate::core::map::ObjectEvent,
    visible_sprite: &str,
    source_id: &str,
    variable_sprites: &BTreeMap<String, String>,
) -> Result<Option<crystal_render_api::VisualPokemonModelPalette>> {
    #[cfg(feature = "voxel-view")]
    if let Some((species, art)) = source_id
        .strip_prefix("species:")
        .or_else(|| source_id.strip_prefix("display:"))
        .and_then(|id| id.split_once(':'))
        && prepare_regional_species(root, species)
    {
        // The shared rig already carries its normal pack pigments.
        if !art.ends_with(":shiny") {
            return Ok(None);
        }
        let token = species.to_ascii_lowercase();
        return Ok(Some(crystal_render_api::VisualPokemonModelPalette {
            normal: load_pokemon_palette(root, &token, PokemonSpriteSide::Front, false)?,
            appearance: load_pokemon_palette(root, &token, PokemonSpriteSide::Front, true)?,
        }));
    }
    if map != "LakeOfRage"
        || object.object_identifier.as_deref() != Some("LAKEOFRAGE_GYARADOS")
        || object.script != "RedGyarados"
        || object.event_flag != "EVENT_LAKE_OF_RAGE_RED_GYARADOS"
        || object.object_type != "OBJECTTYPE_SCRIPT"
        || object.sprite != "SPRITE_GYARADOS"
        || visible_sprite != "SPRITE_GYARADOS"
        || object.pal != 8
        // Species-only packs resolve this same authored actor through its
        // native menu icon. That bitmap fallback must retain shiny identity.
        || !matches!(source_id,"species:GYARADOS:gyarados"|"species:GYARADOS:icon_gyarados")
        || variable_sprites.contains_key(visible_sprite)
    {
        return Ok(None);
    }
    Ok(Some(crystal_render_api::VisualPokemonModelPalette {
        normal: load_pokemon_palette(root, "gyarados", PokemonSpriteSide::Front, false)?,
        appearance: load_pokemon_palette(root, "gyarados", PokemonSpriteSide::Front, true)?,
    }))
}

/// Render-only identity of the currently visible appearance. Variable and
/// daycare resolution has already happened; no hidden/original actor identity
/// is consulted. The bitmap source remains available for normal card fallback.
fn visible_object_model_source_id(
    map: &str,
    original_sprite: &str,
    visible_sprite: &str,
    bitmap_source: &str,
    variable_sprites: &BTreeMap<String, String>,
    menu_icons: &BTreeMap<String, String>,
) -> String {
    let requested = variable_sprites
        .get(visible_sprite)
        .map(String::as_str)
        .unwrap_or(visible_sprite);
    let normalized = requested.trim().to_ascii_uppercase();
    let species = normalized.strip_prefix("SPRITE_").unwrap_or(&normalized);
    let doll_slot = map == "PlayersHouse2F"
        && matches!(
            original_sprite,
            "SPRITE_DOLL_1" | "SPRITE_DOLL_2" | "SPRITE_BIG_DOLL"
        );
    let surfing_doll = doll_slot
        && matches!(original_sprite, "SPRITE_DOLL_1" | "SPRITE_DOLL_2")
        && species == "SURFING_PIKACHU"
        && bitmap_source == "surfing_pikachu";
    let species = if surfing_doll { "PIKACHU" } else { species };
    let species = if doll_slot && original_sprite == "SPRITE_BIG_DOLL" {
        species.strip_prefix("BIG_").unwrap_or(species)
    } else {
        species
    };
    // The original decoration catalog calls the STARYU doll SPRITE_STARMIE.
    // This exception belongs only to the two bedroom doll slots. A visible
    // Starmie elsewhere remains Starmie, including Day Care and variable NPCs.
    let species = if map == "PlayersHouse2F"
        && matches!(original_sprite, "SPRITE_DOLL_1" | "SPRITE_DOLL_2")
        && species == "STARMIE"
    {
        "STARYU"
    } else {
        species
    };
    if menu_icons.contains_key(species) {
        let role = if doll_slot { "display" } else { "species" };
        format!("{role}:{species}:{bitmap_source}")
    } else {
        bitmap_source.to_string()
    }
}

fn object_sprite_is_animated(spritemovedata: &str) -> bool {
    matches!(
        spritemovedata,
        "SPRITEMOVEDATA_PATROL_CLOCKWISE"
            | "SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW"
            | "SPRITEMOVEDATA_WALK_LEFT_RIGHT"
            | "SPRITEMOVEDATA_WALK_UP_DOWN"
            | "SPRITEMOVEDATA_WANDER"
            | "SPRITEMOVEDATA_SWIM_WANDER"
            | "SPRITEMOVEDATA_SPINCLOCKWISE"
            | "SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE"
            | "SPRITEMOVEDATA_SPINRANDOM_SLOW"
            | "SPRITEMOVEDATA_SPINRANDOM_FAST"
    )
}

fn resolve_visible_object_palette(
    sprite: &str,
    palette_override: u8,
    defaults: &BTreeMap<String, i64>,
) -> u8 {
    if palette_override != 0 {
        return palette_override & 0x7;
    }
    let normalized = sprite.trim().to_ascii_uppercase();
    defaults
        .get(sprite)
        .or_else(|| defaults.get(&normalized))
        .copied()
        .and_then(|palette| u8::try_from(palette).ok())
        .unwrap_or(0)
        & 0x7
}

fn load_npc_sprite_palette_bank(asset_root: &AssetRoot, time_of_day: &str) -> Result<Vec<Palette>> {
    let palette_path = asset_root
        .runtime_assets()
        .join("gfx/overworld/npc_sprites.pal");
    let content = crate::read_runtime_asset_to_string(&palette_path)
        .with_context(|| format!("read NPC sprite palette {}", palette_path.display()))?;
    parse_npc_sprite_palette_bank(&content, time_of_day)
        .with_context(|| format!("read NPC sprite palettes {}", palette_path.display()))
}

fn parse_npc_sprite_palette_bank(content: &str, time_of_day: &str) -> Result<Vec<Palette>> {
    let normalized = normalize_tileset_time_of_day(time_of_day);
    // The renderer's indoor art mode uses the PALETTE_DAY object bank;
    // indoor is not a fifth wTimeOfDayPal value.
    let group = if normalized == "indoor" {
        "day"
    } else {
        normalized.as_str()
    };
    // LoadMapPals indexes exactly eight palettes by wTimeOfDayPal.
    // A missing bank is invalid data, not permission to change the time.
    let palettes = parse_palette_file(content, Some(group))?;
    anyhow::ensure!(
        palettes.len() == 8,
        "NPC sprite palette group {group} requires eight source palettes, got {}",
        palettes.len()
    );
    Ok(palettes)
}

fn create_sprite_frame(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_index: usize,
    palette: &Palette,
    mirror_x: bool,
    images: &mut Assets<Image>,
) -> SpriteFrame {
    create_sprite_frame_inner(
        source,
        frame_size,
        frame_index,
        palette,
        mirror_x,
        images,
        false,
    )
}

fn create_sprite_frame_inner(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_index: usize,
    palette: &Palette,
    mirror_x: bool,
    images: &mut Assets<Image>,
    keep_color: bool,
) -> SpriteFrame {
    let mut data = vec![0_u8; frame_size * frame_size * 4];
    copy_source_sprite_rgba(
        source,
        frame_size,
        frame_index,
        palette,
        mirror_x,
        &mut data,
    );
    if keep_color {
        for row in 0..frame_size {
            for col in 0..frame_size {
                let source_col = if mirror_x { frame_size - 1 - col } else { col };
                let pixel =
                    source.get_pixel(source_col as u32, (frame_index * frame_size + row) as u32);
                if pixel[3] != 0 && pixel[0] != pixel[1] {
                    let offset = (row * frame_size + col) * 4;
                    data[offset..offset + 4].copy_from_slice(&pixel.0);
                }
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: frame_size as u32,
            height: frame_size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    SpriteFrame {
        handle: images.add(image),
        size: Vec2::splat(frame_size as f32 * (TILE_SIZE / SOURCE_TILE_SIZE as f32)),
    }
}

fn copy_source_sprite_rgba(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_index: usize,
    palette: &Palette,
    mirror_x: bool,
    target: &mut [u8],
) {
    let mut palette_indices = vec![0usize; frame_size * frame_size];
    let mut source_opaque = vec![false; frame_size * frame_size];
    for row in 0..frame_size {
        for col in 0..frame_size {
            let source_col = if mirror_x { frame_size - 1 - col } else { col };
            let source_pixel =
                source.get_pixel(source_col as u32, (frame_index * frame_size + row) as u32);
            let index = row * frame_size + col;
            source_opaque[index] = source_pixel[3] != 0;
            palette_indices[index] = match source_pixel[0] {
                0xff => 0,
                0xaa => 1,
                0x55 => 2,
                0x00 => 3,
                value => palette_index_from_gray(value),
            };
        }
    }

    // Match the TypeScript renderer: only background pixels connected to the
    // frame border are transparent. White pixels enclosed by a character are
    // real artwork (coats, eyes, highlights) and must remain opaque.
    let background_index = palette_indices[0];
    let mut transparent = vec![false; frame_size * frame_size];
    let mut pending = VecDeque::new();
    macro_rules! enqueue {
        ($row:expr, $col:expr) => {{
            let row = $row;
            let col = $col;
            let index = row * frame_size + col;
            if source_opaque[index]
                && palette_indices[index] == background_index
                && !transparent[index]
            {
                transparent[index] = true;
                pending.push_back((row, col));
            }
        }};
    }
    for col in 0..frame_size {
        enqueue!(0, col);
        enqueue!(frame_size - 1, col);
    }
    for row in 1..frame_size.saturating_sub(1) {
        enqueue!(row, 0);
        enqueue!(row, frame_size - 1);
    }
    while let Some((row, col)) = pending.pop_front() {
        if row > 0 {
            enqueue!(row - 1, col);
        }
        if row + 1 < frame_size {
            enqueue!(row + 1, col);
        }
        if col > 0 {
            enqueue!(row, col - 1);
        }
        if col + 1 < frame_size {
            enqueue!(row, col + 1);
        }
    }

    for row in 0..frame_size {
        for col in 0..frame_size {
            let index = row * frame_size + col;
            let offset = index * 4;
            if !source_opaque[index] || transparent[index] {
                target[offset + 3] = 0;
                continue;
            }
            let [red, green, blue] = palette[palette_indices[index]];
            target[offset] = red;
            target[offset + 1] = green;
            target[offset + 2] = blue;
            target[offset + 3] = 255;
        }
    }
}

fn is_padded_static_sprite_sheet(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_count: usize,
) -> bool {
    frame_count > 1
        && !source_sprite_frame_is_uniform(source, frame_size, 0)
        && (1..frame_count)
            .all(|frame_index| source_sprite_frame_is_uniform(source, frame_size, frame_index))
}

fn source_sprite_frame_is_uniform(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_index: usize,
) -> bool {
    let first = *source.get_pixel(0, (frame_index * frame_size) as u32);
    for row in 0..frame_size {
        for col in 0..frame_size {
            if *source.get_pixel(col as u32, (frame_index * frame_size + row) as u32) != first {
                return false;
            }
        }
    }
    true
}

fn map_sprite_sheet_frames(
    sprite_id: &str,
    source: &image::RgbaImage,
    frame_size: usize,
    frame_count: usize,
    palette: &Palette,
    images: &mut Assets<Image>,
) -> Result<SpriteArt> {
    match frame_count {
        6 => Ok(moving_sprite_art(|frame, mirror| {
            create_sprite_frame(source, frame_size, frame, palette, mirror, images)
        })),
        3 => Ok(SpriteArt {
            down: static_overworld_direction(source, frame_size, 0, palette, false, images),
            up: static_overworld_direction(source, frame_size, 1, palette, false, images),
            left: static_overworld_direction(source, frame_size, 2, palette, false, images),
            right: static_overworld_direction(source, frame_size, 2, palette, true, images),
        }),
        2 => Ok(SpriteArt {
            down: static_overworld_direction(source, frame_size, 0, palette, false, images),
            up: static_overworld_direction(source, frame_size, 1, palette, false, images),
            left: static_overworld_direction(source, frame_size, 0, palette, false, images),
            right: static_overworld_direction(source, frame_size, 0, palette, true, images),
        }),
        1 => Ok(SpriteArt {
            down: static_overworld_direction(source, frame_size, 0, palette, false, images),
            up: static_overworld_direction(source, frame_size, 0, palette, false, images),
            left: static_overworld_direction(source, frame_size, 0, palette, false, images),
            right: static_overworld_direction(source, frame_size, 0, palette, true, images),
        }),
        count => anyhow::bail!(
            "overworld sprite {} has unsupported frame count {}",
            sprite_id,
            count
        ),
    }
}

fn moving_sprite_art(mut frame: impl FnMut(usize, bool) -> SpriteFrame) -> SpriteArt {
    let mut direction = |index, mirror| OverworldDirectionArt {
        standing: frame(index, mirror),
        walking: Some(frame(index + 3, mirror)),
        alternate_walking: None,
    };
    SpriteArt {
        down: direction(0, false),
        up: direction(1, false),
        left: direction(2, false),
        right: direction(2, true),
    }
}

fn static_overworld_direction(
    source: &image::RgbaImage,
    frame_size: usize,
    frame_index: usize,
    palette: &Palette,
    mirror_x: bool,
    images: &mut Assets<Image>,
) -> OverworldDirectionArt {
    OverworldDirectionArt {
        standing: create_sprite_frame(source, frame_size, frame_index, palette, mirror_x, images),
        walking: None,
        alternate_walking: None,
    }
}

fn normalize_tileset_time_of_day(value: &str) -> String {
    let normalized = value.to_ascii_lowercase();
    match normalized.as_str() {
        "morning" | "morn" => "morn".to_string(),
        "night" | "nite" => "nite".to_string(),
        "darkness" | "dark" => "dark".to_string(),
        "indoors" | "indoor" => "indoor".to_string(),
        "" => "day".to_string(),
        _ => normalized,
    }
}

fn parse_palette_file(content: &str, group_filter: Option<&str>) -> Result<Vec<Palette>> {
    let mut current_group = "default".to_string();
    let mut palettes = Vec::new();
    let mut pending: Vec<[u8; 3]> = Vec::new();
    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with(';') && !trimmed.to_ascii_uppercase().contains("RGB") {
            current_group = trimmed
                .trim_start_matches(';')
                .trim()
                .to_ascii_lowercase()
                .replace(' ', "_");
            pending.clear();
            continue;
        }
        let line = raw_line.split(';').next().unwrap_or("").trim();
        if !line.to_ascii_uppercase().starts_with("RGB") {
            continue;
        }
        if let Some(group) = group_filter {
            if current_group != group {
                continue;
            }
        }
        let values = parse_rgb_values(line)?;
        match values.len() {
            3 => {
                pending.push(rgb_triplet_to_u8(&values[0..3])?);
                if pending.len() == 4 {
                    palettes.push([pending[0], pending[1], pending[2], pending[3]]);
                    pending.clear();
                }
            }
            12 => palettes.push([
                rgb_triplet_to_u8(&values[0..3])?,
                rgb_triplet_to_u8(&values[3..6])?,
                rgb_triplet_to_u8(&values[6..9])?,
                rgb_triplet_to_u8(&values[9..12])?,
            ]),
            count if count % 3 == 0 => {
                for chunk in values.chunks(3) {
                    pending.push(rgb_triplet_to_u8(chunk)?);
                    if pending.len() == 4 {
                        palettes.push([pending[0], pending[1], pending[2], pending[3]]);
                        pending.clear();
                    }
                }
            }
            _ => anyhow::bail!("malformed RGB palette line '{line}'"),
        }
    }
    Ok(palettes)
}

fn pokemon_asset_id_for_dvs(species_id: &str, dvs: Dv) -> String {
    if species_id.eq_ignore_ascii_case("UNOWN") {
        format!("unown_{}", char::from(b'a' + dvs.unown_letter() - 1))
    } else {
        normalize_pokemon_asset_id(species_id)
    }
}

#[cfg(test)]
mod visible_species_source_tests {
    use super::*;
    #[test]
    fn visible_identity_uses_current_replacement_and_keeps_card_art_source() {
        let icons = BTreeMap::from([
            ("MAGIKARP".into(), "ICON_FISH".into()),
            ("GENGAR".into(), "ICON_GHOST".into()),
            ("STARMIE".into(), "ICON_STARYU".into()),
            ("STARYU".into(), "ICON_STARYU".into()),
        ]);
        let mut variables = BTreeMap::from([("SPRITE_COPYCAT".into(), "SPRITE_MAGIKARP".into())]);
        assert_eq!(
            visible_object_model_source_id(
                "CopycatsHouse2F",
                "SPRITE_COPYCAT",
                "SPRITE_COPYCAT",
                "icon_fish",
                &variables,
                &icons
            ),
            "species:MAGIKARP:icon_fish"
        );
        variables.insert("SPRITE_COPYCAT".into(), "SPRITE_GENGAR".into());
        assert_eq!(
            visible_object_model_source_id(
                "CopycatsHouse2F",
                "SPRITE_COPYCAT",
                "SPRITE_COPYCAT",
                "icon_ghost",
                &variables,
                &icons
            ),
            "species:GENGAR:icon_ghost"
        );
        variables.insert("SPRITE_COPYCAT".into(), "SPRITE_LASS".into());
        assert_eq!(
            visible_object_model_source_id(
                "CopycatsHouse2F",
                "SPRITE_COPYCAT",
                "SPRITE_COPYCAT",
                "lass",
                &variables,
                &icons
            ),
            "lass"
        );
        assert_eq!(
            visible_object_model_source_id(
                "DayCare",
                "SPRITE_DAY_CARE_MON_1",
                "MAGIKARP",
                "icon_fish",
                &variables,
                &icons
            ),
            "species:MAGIKARP:icon_fish"
        );
        // A generic shared icon conveys no exact species and stays generic.
        assert_eq!(
            visible_object_model_source_id(
                "Route30",
                "SPRITE_MONSTER",
                "SPRITE_MONSTER",
                "monster",
                &variables,
                &icons
            ),
            "monster"
        );
    }
    #[test]
    fn doll_slots_publish_inert_species_models_and_doll_labels() {
        let icons = BTreeMap::from([
            ("LAPRAS".into(), "ICON_LAPRAS".into()),
            ("SNORLAX".into(), "ICON_SNORLAX".into()),
            ("ONIX".into(), "ICON_SERPENT".into()),
            ("BLASTOISE".into(), "ICON_SQUIRTLE".into()),
        ]);
        for (slot, sprite, art, species) in [
            (
                "SPRITE_BIG_DOLL",
                "SPRITE_BIG_LAPRAS",
                "big_lapras",
                "LAPRAS",
            ),
            (
                "SPRITE_BIG_DOLL",
                "SPRITE_BIG_SNORLAX",
                "big_snorlax",
                "SNORLAX",
            ),
            ("SPRITE_BIG_DOLL", "SPRITE_BIG_ONIX", "big_onix", "ONIX"),
            (
                "SPRITE_DOLL_1",
                "SPRITE_BLASTOISE",
                "icon_squirtle",
                "BLASTOISE",
            ),
        ] {
            let variables = BTreeMap::from([(slot.into(), sprite.into())]);
            let source = visible_object_model_source_id(
                "PlayersHouse2F",
                slot,
                slot,
                art,
                &variables,
                &icons,
            );
            assert_eq!(source, format!("display:{species}:{art}"));
            assert_eq!(
                resolved_object_species_label(&source),
                Some(format!("{species} DOLL"))
            );
        }
        assert_eq!(
            visible_object_model_source_id(
                "DayCare",
                "SPRITE_LAPRAS",
                "SPRITE_LAPRAS",
                "icon_lapras",
                &BTreeMap::new(),
                &icons
            ),
            "species:LAPRAS:icon_lapras"
        );
    }

    #[test]
    fn surfing_pikachu_identity_is_scoped_to_bedroom_ornaments() {
        let icons = BTreeMap::from([("PIKACHU".into(), "ICON_PIKACHU".into())]);
        for slot in ["SPRITE_DOLL_1", "SPRITE_DOLL_2"] {
            let variables = BTreeMap::from([(slot.into(), "SPRITE_SURFING_PIKACHU".into())]);
            let source = visible_object_model_source_id(
                "PlayersHouse2F",
                slot,
                slot,
                "surfing_pikachu",
                &variables,
                &icons,
            );
            assert_eq!(source, "display:PIKACHU:surfing_pikachu");
            assert_eq!(
                resolved_object_species_label(&source),
                Some("SURFING PIKACHU DOLL".into())
            );
            assert_eq!(
                visible_object_model_source_id(
                    "DayCare",
                    slot,
                    slot,
                    "surfing_pikachu",
                    &variables,
                    &icons
                ),
                "surfing_pikachu"
            );
        }
        assert_eq!(
            visible_object_model_source_id(
                "PlayersHouse2F",
                "SPRITE_SURFING_PIKACHU",
                "SPRITE_SURFING_PIKACHU",
                "surfing_pikachu",
                &BTreeMap::new(),
                &icons
            ),
            "surfing_pikachu"
        );
        assert_eq!(
            visible_object_model_source_id(
                "PlayersHouse2F",
                "SPRITE_DOLL_1",
                "SPRITE_SURFING_PIKACHU",
                "unknown_art",
                &BTreeMap::new(),
                &icons
            ),
            "unknown_art"
        );
    }

    #[test]
    fn compiled_catalog_publishes_all_30_live_actor_decoration_sources() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root");
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("content-packs/core-modular.browser.crystalpack"))
            .canonicalize()
            .expect("external decoration test pack");
        let assets = AssetRoot::new(root);
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack)
            .expect("verified external decoration test pack");
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)
            .expect("desktop decoration runtime");
        let catalog = &runtime.data().decorations.decorations;
        assert_eq!(catalog.len(), 45);
        let icons = &runtime.data().menu_icons;
        let mut count = 0;
        for decoration in catalog.iter().filter(|d| d.sprite.starts_with("SPRITE_")) {
            let slot = match decoration.category {
                crystal_assets::DecorationCategory::GameConsole => "SPRITE_CONSOLE",
                crystal_assets::DecorationCategory::BigDoll => "SPRITE_BIG_DOLL",
                crystal_assets::DecorationCategory::Ornament => "SPRITE_DOLL_1",
                _ => unreachable!("tile decorations cannot be actor sprites"),
            };
            let variables = BTreeMap::from([(slot.into(), decoration.sprite.clone())]);
            let bitmap = resolve_visible_object_sprite_asset_id(&assets, slot, &variables, icons);
            let model = visible_object_model_source_id(
                "PlayersHouse2F",
                slot,
                slot,
                &bitmap,
                &variables,
                icons,
            );
            assert!(!model.contains(slot), "unresolved {}", decoration.id);
            let requested = decoration.sprite.strip_prefix("SPRITE_").unwrap();
            let requested = requested.strip_prefix("BIG_").unwrap_or(requested);
            if requested == "SURFING_PIKACHU" {
                assert_eq!(model, "display:PIKACHU:surfing_pikachu");
                assert_eq!(
                    resolved_object_species_label(&model),
                    Some("SURFING PIKACHU DOLL".into())
                );
            } else if icons.contains_key(requested) {
                let species = if decoration.id == "DECO_STARYU_DOLL" {
                    "STARYU"
                } else {
                    requested
                };
                assert_eq!(
                    model,
                    format!("display:{species}:{bitmap}"),
                    "{}",
                    decoration.id
                );
            } else {
                assert_eq!(model, bitmap, "{}", decoration.id);
            }
            count += 1;
        }
        assert_eq!(count, 30);
    }
    #[test]
    fn catalog_staryu_alias_is_limited_to_the_current_bedroom_doll_slots() {
        let icons = BTreeMap::from([
            ("STARMIE".into(), "ICON_STARYU".into()),
            ("STARYU".into(), "ICON_STARYU".into()),
        ]);
        for slot in ["SPRITE_DOLL_1", "SPRITE_DOLL_2"] {
            let variables = BTreeMap::from([(slot.into(), "SPRITE_STARMIE".into())]);
            assert_eq!(
                visible_object_model_source_id(
                    "PlayersHouse2F",
                    slot,
                    slot,
                    "icon_staryu",
                    &variables,
                    &icons
                ),
                "display:STARYU:icon_staryu"
            );
            assert_eq!(
                visible_object_model_source_id(
                    "DayCare",
                    slot,
                    slot,
                    "icon_staryu",
                    &variables,
                    &icons
                ),
                "species:STARMIE:icon_staryu"
            );
        }
    }
}

#[cfg(test)]
mod named_object_species_source_tests {
    use super::*;

    fn amphy() -> crate::core::map::ObjectEvent {
        crate::core::map::ObjectEvent {
            sprite: "SPRITE_MONSTER".into(),
            sprite_has_facings: true,
            x: 9,
            y: 8,
            spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
            move_range_x: 0,
            move_range_y: 0,
            hram_x: -1,
            hram_y: -1,
            pal: 11,
            object_type: "OBJECTTYPE_SCRIPT".into(),
            radius: 0,
            script: "OlivineLighthouseAmphy".into(),
            label: None,
            event_flag: "-1".into(),
            object_identifier: Some("OLIVINELIGHTHOUSE6F_MONSTER".into()),
            sightline_direction_override: None,
        }
    }

    #[test]
    fn shared_rival_art_needs_a_compiled_male_swimmer_role_before_adaptation() {
        let mut object = amphy();
        object.sprite = "SPRITE_OLIVINE_RIVAL".into();
        object.object_type = "OBJECTTYPE_TRAINER".into();
        let variables = BTreeMap::from([("SPRITE_OLIVINE_RIVAL".into(), "SPRITE_RIVAL".into())]);
        let before = (object.clone(), variables.clone());
        assert_eq!(
            shared_swimmer_model_source(
                &object,
                &object.sprite,
                "rival",
                &variables,
                Some("SWIMMERM")
            ),
            Some("swimmer_guy")
        );
        for role in [None, Some("RIVAL1"), Some("SWIMMERF"), Some("LASS")] {
            assert_eq!(
                shared_swimmer_model_source(&object, &object.sprite, "rival", &variables, role),
                None
            );
        }
        for replacement in ["SPRITE_ROCKET", "SPRITE_SWIMMER_GUY"] {
            let replaced = BTreeMap::from([("SPRITE_OLIVINE_RIVAL".into(), replacement.into())]);
            assert_eq!(
                shared_swimmer_model_source(
                    &object,
                    &object.sprite,
                    "rival",
                    &replaced,
                    Some("SWIMMERM")
                ),
                None
            );
        }
        assert_eq!(
            shared_swimmer_model_source(
                &object,
                "SPRITE_LASS",
                "lass",
                &variables,
                Some("SWIMMERM")
            ),
            None
        );
        assert_eq!(
            shared_swimmer_model_source(
                &object,
                &object.sprite,
                "swimmer_guy",
                &variables,
                Some("SWIMMERM")
            ),
            None
        );
        let mut other = object.clone();
        other.sprite = "SPRITE_RIVAL".into();
        assert_eq!(
            shared_swimmer_model_source(
                &other,
                &other.sprite,
                "rival",
                &variables,
                Some("SWIMMERM")
            ),
            None
        );
        other = object.clone();
        other.object_type = "OBJECTTYPE_SCRIPT".into();
        assert_eq!(
            shared_swimmer_model_source(
                &other,
                &other.sprite,
                "rival",
                &variables,
                Some("SWIMMERM")
            ),
            None
        );
        assert_eq!(
            (object, variables),
            before,
            "model identity cannot mutate source art or variable state"
        );
    }

    #[test]
    fn vermilion_snorlax_is_living_but_its_bedroom_doll_is_a_display() {
        let mut object = amphy();
        object.sprite = "SPRITE_BIG_SNORLAX".into();
        object.script = "VermilionSnorlax".into();
        object.object_identifier = Some("VERMILIONCITY_BIG_SNORLAX".into());
        let icons = BTreeMap::from([("SNORLAX".into(), "ICON_SNORLAX".into())]);
        let source = visible_map_object_model_source_id(
            "VermilionCity",
            &object,
            &object.sprite,
            "big_snorlax",
            &BTreeMap::new(),
            &icons,
        );
        assert_eq!(source, "species:SNORLAX:big_snorlax");
        assert_eq!(resolved_object_scene_label(&object, &source), "SNORLAX");
        assert_eq!(
            field_object_prompt_for_source(&object, &source),
            "A SNORLAX"
        );
        let variables = BTreeMap::from([("SPRITE_BIG_DOLL".into(), "SPRITE_BIG_SNORLAX".into())]);
        let doll = visible_object_model_source_id(
            "PlayersHouse2F",
            "SPRITE_BIG_DOLL",
            "SPRITE_BIG_DOLL",
            "big_snorlax",
            &variables,
            &icons,
        );
        assert_eq!(doll, "display:SNORLAX:big_snorlax");
        assert_eq!(resolved_object_scene_label(&object, &doll), "SNORLAX DOLL");
        object.script = "OtherObject".into();
        assert_eq!(
            visible_map_object_model_source_id(
                "VermilionCity",
                &object,
                &object.sprite,
                "big_snorlax",
                &BTreeMap::new(),
                &icons
            ),
            "big_snorlax"
        );
    }

    #[test]
    fn amphy_identity_requires_its_exact_map_object_script_and_visible_art() {
        let icons = BTreeMap::from([("AMPHAROS".into(), "ICON_MONSTER".into())]);
        let variables = BTreeMap::new();
        let object = amphy();
        let before = object.clone();
        let source = |map, object: &crate::core::map::ObjectEvent, visible, art| {
            visible_map_object_model_source_id(map, object, visible, art, &variables, &icons)
        };
        assert_eq!(
            source("OlivineLighthouse6F", &object, "SPRITE_MONSTER", "monster"),
            "species:AMPHAROS:monster"
        );
        assert_eq!(
            resolved_object_scene_label(&object, "species:AMPHAROS:monster"),
            "AMPHAROS"
        );
        assert_eq!(
            resolved_object_scene_label(&object, "monster"),
            object_scene_label(&object)
        );
        assert_eq!(
            object, before,
            "presentation must not change the source object"
        );
        assert_eq!(
            source("Route30", &object, "SPRITE_MONSTER", "monster"),
            "monster"
        );
        assert_eq!(
            source(
                "OlivineLighthouse6F",
                &object,
                "SPRITE_MONSTER",
                "icon_monster"
            ),
            "icon_monster"
        );
        assert_eq!(
            source("OlivineLighthouse6F", &object, "SPRITE_LASS", "lass"),
            "lass"
        );
        for changed in 0..4 {
            let mut other = object.clone();
            match changed {
                0 => other.object_identifier = None,
                1 => other.script = "OtherMonsterScript".into(),
                2 => other.object_type = "OBJECTTYPE_ITEMBALL".into(),
                3 => other.sprite = "SPRITE_COPYCAT".into(),
                _ => unreachable!(),
            }
            assert_eq!(
                source("OlivineLighthouse6F", &other, "SPRITE_MONSTER", "monster"),
                "monster",
                "changed identity field {changed}"
            );
        }
        assert_eq!(
            visible_map_object_model_source_id(
                "OlivineLighthouse6F",
                &object,
                "SPRITE_MONSTER",
                "monster",
                &variables,
                &BTreeMap::new()
            ),
            "monster"
        );
    }

    #[test]
    fn amphy_current_variable_sprite_wins_over_named_identity() {
        let object = amphy();
        let icons = BTreeMap::from([
            ("AMPHAROS".into(), "ICON_MONSTER".into()),
            ("GENGAR".into(), "ICON_GHOST".into()),
        ]);
        for (replacement, bitmap, expected) in [
            ("SPRITE_GENGAR", "icon_ghost", "species:GENGAR:icon_ghost"),
            ("SPRITE_LASS", "lass", "lass"),
            ("SPRITE_MONSTER", "monster", "monster"),
        ] {
            let variables = BTreeMap::from([("SPRITE_MONSTER".into(), replacement.into())]);
            assert_eq!(
                visible_map_object_model_source_id(
                    "OlivineLighthouse6F",
                    &object,
                    "SPRITE_MONSTER",
                    bitmap,
                    &variables,
                    &icons
                ),
                expected
            );
            let label = resolved_object_scene_label(&object, expected);
            if replacement == "SPRITE_GENGAR" {
                assert_eq!(label, "GENGAR");
                assert_eq!(
                    field_object_prompt_for_source(&object, expected),
                    "A GENGAR"
                );
            } else {
                assert_eq!(label, object_scene_label(&object));
            }
        }
    }
}

#[cfg(test)]
mod compiled_amphy_identity_tests {
    use super::*;

    #[test]
    fn compiled_vermilion_snorlax_keeps_species_identity_and_source_object() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("content-packs/core-modular.browser.crystalpack"));
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap();
        let runtime =
            CrystalRuntime::from_loaded_compiled_pack(&AssetRoot::new(root), loaded).unwrap();
        let map = &runtime.data().maps["VermilionCity"];
        let object = map
            .objects
            .iter()
            .find(|o| o.object_identifier.as_deref() == Some("VERMILIONCITY_BIG_SNORLAX"))
            .unwrap();
        assert_eq!(object.script, "VermilionSnorlax");
        assert_eq!(object.sprite, "SPRITE_BIG_SNORLAX");
        assert!(map.scripted_wild_battles.iter().any(|battle| {
            battle.source_script.starts_with("VermilionSnorlax")
                && battle.request.species == "SNORLAX"
        }));
        let before = object.clone();
        let source = visible_map_object_model_source_id(
            "VermilionCity",
            object,
            &object.sprite,
            "big_snorlax",
            &BTreeMap::new(),
            &runtime.data().menu_icons,
        );
        assert_eq!(source, "species:SNORLAX:big_snorlax");
        assert_eq!(resolved_object_scene_label(object, &source), "SNORLAX");
        assert_eq!(object, &before);
    }

    #[test]
    fn compiled_named_pokemon_match_dialogue_and_cry_instead_of_shared_icon_art() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("content-packs/core-modular.browser.crystalpack"));
        let assets = AssetRoot::new(root);
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap();
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded).unwrap();
        let assets = runtime.materialize_runtime_files().unwrap();
        let variables = BTreeMap::new();
        let icons = &runtime.data().menu_icons;
        for (map_name, identifier, script, text, species) in [
            (
                "CopycatsHouse2F",
                "COPYCATSHOUSE2F_DODRIO",
                "CopycatsDodrio",
                "CopycatsDodrioText1",
                "DODRIO",
            ),
            (
                "MrFujisHouse",
                "MRFUJISHOUSE_PSYDUCK",
                "MrFujisPsyduck",
                "MrFujisPsyduckText",
                "PSYDUCK",
            ),
            (
                "MrFujisHouse",
                "MRFUJISHOUSE_NIDORINO",
                "MrFujisNidorino",
                "MrFujisNidorinoText",
                "NIDORINO",
            ),
            (
                "MrFujisHouse",
                "MRFUJISHOUSE_PIDGEY",
                "MrFujisPidgey",
                "MrFujisPidgeyText",
                "PIDGEY",
            ),
            (
                "Route28SteelWingHouse",
                "ROUTE28STEELWINGHOUSE_FEAROW",
                "CelebritysFearow",
                "CelebritysFearowText",
                "FEAROW",
            ),
            (
                "CharcoalKiln",
                "CHARCOALKILN_MOLTRES",
                "CharcoalKilnFarfetchd",
                "FarfetchdText",
                "FARFETCH_D",
            ),
            (
                "TeamRocketBaseB3F",
                "TEAMROCKETBASEB3F_MOLTRES",
                "RocketBaseMurkrow",
                "RocketBaseMurkrowText",
                "MURKROW",
            ),
            (
                "ViridianNicknameSpeechHouse",
                "VIRIDIANNICKNAMESPEECHHOUSE_SPEARY",
                "Speary",
                "SpearyText",
                "SPEAROW",
            ),
            (
                "ViridianNicknameSpeechHouse",
                "VIRIDIANNICKNAMESPEECHHOUSE_RATTEY",
                "Rattey",
                "RatteyText",
                "RATTATA",
            ),
            (
                "PewterNidoranSpeechHouse",
                "PEWTERNIDORANSPEECHHOUSE_NIDORAN_M",
                "PewterNidoran",
                "PewterNidoranText",
                "NIDORAN_M",
            ),
            (
                "NationalPark",
                "NATIONALPARK_PERSIAN",
                "NationalParkPersian",
                "NationalParkPersianText",
                "PERSIAN",
            ),
            (
                "RadioTower4F",
                "RADIOTOWER4F_GROWLITHE",
                "RadioTowerMeowth",
                "RadioTowerMeowthText",
                "MEOWTH",
            ),
            (
                "CeladonMansion1F",
                "CELADONMANSION1F_GROWLITHE1",
                "CeladonMansion1FMeowth",
                "CeladonMansion1FMeowthText",
                "MEOWTH",
            ),
            (
                "CeladonMansion1F",
                "CELADONMANSION1F_GROWLITHE2",
                "CeladonMansion1FNidoranF",
                "CeladonMansion1FNidoranFText",
                "NIDORAN_F",
            ),
            (
                "CeruleanTradeSpeechHouse",
                "CERULEANTRADESPEECHHOUSE_RHYDON",
                "CeruleanTradeSpeechHouseRhydonScript",
                "CeruleanTradeSpeechHouseRhydonText",
                "KANGASKHAN",
            ),
        ] {
            let map = &runtime.data().maps[map_name];
            let object = map
                .objects
                .iter()
                .find(|o| o.object_identifier.as_deref() == Some(identifier))
                .unwrap();
            assert_eq!(object.script, script);
            let cries: Vec<_> = map
                .script_audio_commands
                .iter()
                .filter(|c| c.source_script == script && c.command == "cry")
                .collect();
            if species == "MURKROW" {
                assert!(cries.is_empty());
            } else {
                assert!(cries.iter().any(|c| c.audio_id.as_deref() == Some(species)));
            }
            assert!(
                map.script_text_commands
                    .iter()
                    .any(|c| c.source_script == script
                        && c.command == "writetext"
                        && c.text_label.as_deref() == Some(text))
            );
            let body = runtime
                .data()
                .script_text_body_for_map(map_name, text)
                .unwrap();
            let text_name = match species {
                "FARFETCH_D" => "FARFETCH'D",
                "NIDORAN_M" | "NIDORAN_F" => "NIDORAN",
                "SPEAROW" => "SPEARY",
                "RATTATA" => "RATTEY",
                other => other,
            };
            assert!(
                body.commands
                    .iter()
                    .flat_map(|c| &c.args)
                    .any(|arg| arg.contains(&format!("{text_name}:")))
            );
            let bitmap =
                resolve_visible_object_sprite_asset_id(&assets, &object.sprite, &variables, icons);
            let original_species = object.sprite.strip_prefix("SPRITE_").unwrap();
            assert_eq!(bitmap, icons[original_species].to_ascii_lowercase());
            let original_model = format!("species:{original_species}:{bitmap}");
            let resolved = visible_map_object_model_source_id(
                map_name,
                object,
                &object.sprite,
                &bitmap,
                &variables,
                icons,
            );
            let display = crate::core::models::pokemon_species_display_name(species);
            assert_eq!(resolved_object_scene_label(object, &resolved), display);
            assert_eq!(
                field_object_prompt_for_source(object, &resolved),
                format!("A {display}")
            );
            let before = object.clone();
            assert_eq!(
                visible_map_object_model_source_id(
                    map_name,
                    object,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons
                ),
                format!("species:{species}:{bitmap}")
            );
            assert_eq!(object, &before);
            let replacement = BTreeMap::from([(object.sprite.clone(), object.sprite.clone())]);
            assert_eq!(
                visible_map_object_model_source_id(
                    map_name,
                    object,
                    &object.sprite,
                    &bitmap,
                    &replacement,
                    icons
                ),
                original_model
            );
            let mut changed = object.clone();
            changed.script = "UnrelatedBird".into();
            assert_eq!(
                visible_map_object_model_source_id(
                    map_name,
                    &changed,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons
                ),
                original_model
            );
        }
        let mut changed = Vec::new();
        for (map_name, map) in &runtime.data().maps {
            for object in map.objects.iter().filter(|o| {
                matches!(
                    o.sprite.as_str(),
                    "SPRITE_MOLTRES" | "SPRITE_RHYDON" | "SPRITE_GROWLITHE"
                )
            }) {
                let bitmap = resolve_visible_object_sprite_asset_id(
                    &assets,
                    &object.sprite,
                    &variables,
                    icons,
                );
                let generic = visible_object_model_source_id(
                    map_name,
                    &object.sprite,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons,
                );
                let named = visible_map_object_model_source_id(
                    map_name,
                    object,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons,
                );
                if named != generic {
                    changed.push((map_name.as_str(), object.script.as_str()));
                }
            }
        }
        let mut expected = vec![
            (
                "CeruleanTradeSpeechHouse",
                "CeruleanTradeSpeechHouseRhydonScript",
            ),
            ("CopycatsHouse2F", "CopycatsDodrio"),
            ("MrFujisHouse", "MrFujisPsyduck"),
            ("MrFujisHouse", "MrFujisNidorino"),
            ("MrFujisHouse", "MrFujisPidgey"),
            ("Route28SteelWingHouse", "CelebritysFearow"),
            ("CharcoalKiln", "CharcoalKilnFarfetchd"),
            ("TeamRocketBaseB3F", "RocketBaseMurkrow"),
            ("ViridianNicknameSpeechHouse", "Speary"),
            ("ViridianNicknameSpeechHouse", "Rattey"),
            ("PewterNidoranSpeechHouse", "PewterNidoran"),
            ("NationalPark", "NationalParkPersian"),
            ("RadioTower4F", "RadioTowerMeowth"),
            ("CeladonMansion1F", "CeladonMansion1FMeowth"),
            ("CeladonMansion1F", "CeladonMansion1FNidoranF"),
        ];
        changed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(changed, expected);
    }

    #[test]
    fn compiled_amphy_script_confirms_species_and_only_its_object_is_reidentified() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root");
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("content-packs/core-modular.browser.crystalpack"))
            .canonicalize()
            .expect("external Amphy identity test pack");
        let assets = AssetRoot::new(root);
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack)
            .expect("verified external Amphy identity test pack");
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)
            .expect("desktop Amphy identity runtime");
        let map = &runtime.data().maps["OlivineLighthouse6F"];
        let object = map
            .objects
            .iter()
            .find(|object| {
                object.object_identifier.as_deref() == Some("OLIVINELIGHTHOUSE6F_MONSTER")
            })
            .expect("source Amphy object");
        assert_eq!(object.script, "OlivineLighthouseAmphy");
        assert_eq!((object.x, object.y), (9, 8));
        assert_eq!(object.spritemovedata, "SPRITEMOVEDATA_STANDING_DOWN");
        assert_eq!(object.event_flag, "-1");
        let sick_cry_species = map
            .script_variable_commands
            .iter()
            .find(|command| {
                command.source_script == object.script
                    && command.command == "setval"
                    && command.value_tokens == ["AMPHAROS"]
            })
            .expect("Amphy's compiled sick cry selects Ampharos");
        assert!(
            map.script_runtime_commands
                .iter()
                .any(|command| command.source_script == object.script
                    && command.command == "special"
                    && command.args == ["PlaySlowCry"]
                    && command.command_index == sick_cry_species.command_index + 1)
        );
        assert!(
            map.script_audio_commands
                .iter()
                .any(
                    |command| command.source_script == ".HealthyNow@OlivineLighthouseAmphy"
                        && command.command == "cry"
                        && command.audio_id.as_deref() == Some("AMPHAROS")
                )
        );

        let variables = BTreeMap::new();
        let icons = &runtime.data().menu_icons;
        let mut changed = Vec::new();
        for (map_name, map) in &runtime.data().maps {
            for object in map
                .objects
                .iter()
                .filter(|object| object.sprite == "SPRITE_MONSTER")
            {
                let before = object.clone();
                let bitmap = resolve_visible_object_sprite_asset_id(
                    &assets,
                    &object.sprite,
                    &variables,
                    icons,
                );
                let generic = visible_object_model_source_id(
                    map_name,
                    &object.sprite,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons,
                );
                let named = visible_map_object_model_source_id(
                    map_name,
                    object,
                    &object.sprite,
                    &bitmap,
                    &variables,
                    icons,
                );
                assert_eq!(object, &before, "render identity changed source state");
                if named != generic {
                    assert_eq!(generic, "monster");
                    assert_eq!(named, "species:AMPHAROS:monster");
                    changed.push((map_name.as_str(), object.script.as_str()));
                }
            }
        }
        assert_eq!(changed, [("OlivineLighthouse6F", "OlivineLighthouseAmphy")]);
    }
}
