//! Export native, stationary terrain for the website without a window or save.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image, PostUpdate};
use crystal_assets::{AssetRoot, MapModule};
use crystal_core::systems::time::GameDate;
use crystal_runtime::CrystalRuntime;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, RgbImage, RgbaImage, imageops};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{badge_trails, interior_life, menu_render_test_app};
use crate::bevy_shell::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, NativeRtcSource, RENDER_TILES_PER_RUNTIME_TILE,
    RenderedViewport, RuntimeRtcSample, SOURCE_TILE_SIZE, mark_runtime_snapshot_dirty,
    minnesota_field_ink,
};

const STEP: i32 = SOURCE_TILE_SIZE as i32 * RENDER_TILES_PER_RUNTIME_TILE as i32;

fn digest(path: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK, NORTHSTAR_MAP_DIR and NORTHSTAR_MAP_SOURCE"]
fn export_maps() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_MAP_DIR")?);
    let pack = PathBuf::from(env::var("MN_BADGE_TRAILS_PACK")?);
    let source = env::var("NORTHSTAR_MAP_SOURCE")?;
    ensure!(source.len() == 40 && source.bytes().all(|b| b.is_ascii_hexdigit()));
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web-client/explorer/manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(input)?)?;
    fs::create_dir_all(&out)?;
    let (root, runtime) = badge_trails::load();
    manifest["capture"] = json!({
        "source": source,
        "build": "crystal-bevy native 2D, test profile, fullscreen-scaling, standalone",
        "executableSha256": digest(&env::current_exe()?)?,
        "pack": pack.file_name().and_then(|name| name.to_str()),
        "packSha256": digest(&pack)?,
        "date": "2000-01-01",
        "hours": {"day": 12, "night": 22},
        "tilePixels": STEP,
        "origin": "Top left, zero-based walk tiles, north up",
        "layers": "Native ground, bridge and priority textures after two fixed updates. No actor sprites or UI.",
        "weather": "Fixed game clock and frame-zero surface effects. No screen precipitation overlay."
    });
    for entry in manifest["maps"].as_array_mut().context("map list")? {
        let name = entry["map"].as_str().context("pack map")?.to_owned();
        let slug = entry["id"].as_str().context("map slug")?.to_owned();
        ensure!(slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        let map = runtime.data().maps.get(&name).context("missing map")?;
        let width = i32::from(map.attributes.width) * 2;
        let height = i32::from(map.attributes.height) * 2;
        entry["width"] = json!(width);
        entry["height"] = json!(height);
        for (period, hour) in [("day", 12), ("night", 22)] {
            let mut canvas = RgbImage::new((width * STEP) as u32, (height * STEP) as u32);
            // Fullscreen retains 58 × 57 walk tiles. Take disjoint interiors of
            // overlapping windows so roof and canopy footprints have a margin.
            let cols = (width + 31) / 32;
            let rows = (height + 31) / 32;
            for row in 0..rows {
                for col in 0..cols {
                    let left = col * width / cols;
                    let top = row * height / rows;
                    let right = (col + 1) * width / cols;
                    let bottom = (row + 1) * height / rows;
                    let at = nearest_floor(&runtime, map, (left + right) / 2, (top + bottom) / 2)?;
                    let (frame, x, y) = frame(&root, &runtime, &name, at, hour)?;
                    let sx = left * STEP - x;
                    let sy = top * STEP - y;
                    let w = (right - left) * STEP;
                    let h = (bottom - top) * STEP;
                    ensure!(
                        sx >= 0 && sy >= 0 && sx + w <= frame.width() as i32
                            && sy + h <= frame.height() as i32,
                        "incomplete coverage of {name} at {left},{top}"
                    );
                    for dy in 0..h {
                        for dx in 0..w {
                            let pixel = frame.get_pixel((sx + dx) as u32, (sy + dy) as u32);
                            let [r, g, b, alpha] = pixel.0;
                            ensure!(alpha == 255, "transparent ground in {name}");
                            canvas.put_pixel(
                                (left * STEP + dx) as u32,
                                (top * STEP + dy) as u32,
                                image::Rgb([r, g, b]),
                            );
                        }
                    }
                }
            }
            let file = format!("{slug}-{period}.png");
            let path = out.join(&file);
            let encoder = PngEncoder::new_with_quality(
                fs::File::create(&path)?,
                CompressionType::Best,
                FilterType::Adaptive,
            );
            encoder.write_image(&canvas, canvas.width(), canvas.height(), image::ExtendedColorType::Rgb8)?;
            entry[period] = json!({"file": file, "sha256": digest(&path)?});
            eprintln!("{file} {} × {}", canvas.width(), canvas.height());
        }
    }
    fs::write(out.join("manifest.json"), serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

fn nearest_floor(runtime: &CrystalRuntime, map: &MapModule, x: i32, y: i32) -> Result<(i16, i16)> {
    let width = i16::try_from(map.attributes.width * 2)?;
    let height = i16::try_from(map.attributes.height * 2)?;
    (0..height)
        .flat_map(|row| (0..width).map(move |col| (col, row)))
        .filter(|&at| interior_life::collision(runtime, map, at) == Some("FLOOR"))
        .filter(|&at| !map.objects.iter().any(|o| (o.x as i16, o.y as i16) == at))
        .min_by_key(|&(col, row)| (i32::from(col) - x).abs().max((i32::from(row) - y).abs()))
        .context("no safe camera position")
}

fn frame(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    name: &str,
    at: (i16, i16),
    hour: u8,
) -> Result<(RgbaImage, i32, i32)> {
    let mut fixture = interior_life::fixture_at_tile(root, runtime, name, at);
    let date = GameDate::new(2000, 1, 1);
    fixture.shell.shell.update_clock_from_datetime(date, hour, 0, 0)?;
    mark_runtime_snapshot_dirty(&mut fixture.shell);
    let mut app = menu_render_test_app(fixture.shell);
    app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
        date,
        hour,
        minute: 0,
        second: 0,
    }));
    app.add_systems(PostUpdate, minnesota_field_ink::animate);
    app.update();
    app.update();
    let world = app.world();
    let shell = world.resource::<BevyRuntimeShell>();
    ensure!(shell.last_error.is_none(), "{name} {at:?} {:?}", shell.last_error);
    let view = world.resource::<RenderedViewport>();
    ensure!(view.map_name.as_deref() == Some(name), "wrong scene at {at:?}");
    let (x, y) = view.viewport_origin.context("missing viewport")?;
    let origin = |v: i16| i32::from(v - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
    let images = world.resource::<Assets<Image>>();
    let raster = |handle: &bevy::prelude::Handle<Image>| -> Result<RgbaImage> {
        let layer = images.get(handle).context("missing playfield surface")?;
        let data = layer.data.as_ref().context("missing CPU pixels")?;
        RgbaImage::from_raw(layer.width(), layer.height(), data.clone()).context("RGBA pixels")
    };
    let mut base = raster(view.map_texture.as_ref().context("ground")?)?;
    if let Some(bridge) = &view.map_bridge_texture {
        imageops::overlay(&mut base, &raster(bridge)?, 0, 0);
    }
    let priority = raster(view.map_priority_texture.as_ref().context("priority")?)?;
    imageops::overlay(&mut base, &priority, 0, 0);
    Ok((base, origin(x), origin(y)))
}
