//! Export maps and trainer cards from one native runtime without a window or save.

#[path = "overworld_explorer/battle.rs"]
mod battle;
#[path = "overworld_explorer/guide.rs"]
mod guide;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, ClearColor, Handle, Image, PostUpdate};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::systems::field_moves::CANOE_ITEM;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::systems::safari::ADMISSION_FEE;
use crystal_core::systems::time::GameDate;
use crystal_core::world::map::TilePosition;
use crystal_runtime::CrystalRuntime;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, RgbaImage, imageops};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{interior_life, menu_render_test_app};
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
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let input = repo.join("web-client/explorer/manifest.json");
    let release: Value =
        serde_json::from_slice(&fs::read(repo.join("tools/northstar-release.json"))?)?;
    let mut manifest: Value = serde_json::from_slice(&fs::read(input)?)?;
    fs::create_dir_all(&out)?;
    let root = AssetRoot::new(pack.parent().context("hosted pack directory")?);
    let loaded = read_loaded_verified_compiled_game_pack(&pack)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    // Keep both directions consistent with this runtime. An older pack can
    // still have only the Route 5 entrance, even with the same town names.
    for (view, map, to, target, x, y) in [
        ("st-paul", "MnStPaul", "fairgrounds", "MN_STATE_FAIRGROUNDS", 28, 1),
        ("fairgrounds", "MnStateFairgrounds", "st-paul", "MN_ST_PAUL", 92, 70),
    ] {
        let entries = manifest["maps"].as_array().context("map list")?;
        let entry = entries.iter().find(|m| m["id"] == view).context("gate map")?;
        let exit = entry["exits"].as_array().context("exits")?.iter().find(|e| e["to"] == to);
        let warps = &runtime.data().maps[map].events.warps;
        let lanes = (x..=x + 1).filter(|&lane| warps.iter().any(|w| {
            w.x == lane && w.y == y && w.target_map_constant == target
        })).count();
        ensure!(
            (lanes == 0 && exit.is_none())
                || (lanes == 2 && exit.is_some_and(|e| e["x"] == x && e["y"] == y)),
            "Gate 5 manifest and runtime differ on {view}"
        );
    }
    // Use the effective catalog. Installed map overlays can add posts and teams.
    let original = guide::pack_index(&manifest, runtime.data())?;
    let only = env::var("NORTHSTAR_MAP_ONLY").ok();
    let capture = &mut manifest["capture"];
    let pack_hash = digest(&pack)?;
    ensure!(
        only.is_none() || (capture["source"] == source && capture["packSha256"] == pack_hash),
        "a different renderer or pack requires a full export"
    );
    ensure!(
        release["guideSource"] == source
            && release["raw"] == release["desktop"]["raw"]
            && release["hosted"] == pack_hash
            && release["content"] == runtime.pack_identity().content_hash,
        "use the accepted game revision and hosted pack from the release plan"
    );
    capture["rawSha256"] = release["raw"].clone();
    capture["hostedVersion"] = release["version"].clone();
    capture["hostedEdition"] = release["edition"].clone();
    capture["contentSha256"] = release["content"].clone();
    if only.is_none() {
        capture["builds"] = json!({});
        capture
            .as_object_mut()
            .context("capture metadata")?
            .remove("toolchain");
    }
    capture["source"] = json!(source);
    capture["sourceUrl"] = json!(format!(
        "https://github.com/TheCulliganMan/geothite/tree/{source}"
    ));
    capture["pack"] = json!(pack.file_name().and_then(|name| name.to_str()));
    capture["packSha256"] = json!(pack_hash);
    capture["date"] = json!("2000-01-01");
    capture["hours"] = json!({"day": 12, "night": 22});
    capture["tilePixels"] = json!(STEP);
    let executable = digest(&env::current_exe()?)?;
    let build = &executable[..12];
    capture["builds"][build] = json!({
        "exporterSha256": digest(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bevy_shell/tests/overworld_explorer.rs"))?,
        "executableSha256": executable,
    });
    let index = guide::export(&runtime, original, &manifest, &release, &out)?;
    let sample = battle::first_battle(&root, &runtime, &index)?;
    fs::write(out.join("guide-owen.json"), serde_json::to_vec_pretty(&sample)?)?;
    let entries = manifest["maps"].as_array_mut().context("map list")?;
    if let Some(list) = &only {
        for id in list.split(',') {
            ensure!(entries.iter().any(|m| m["id"] == id), "unknown map {id}");
        }
    }
    for entry in entries {
        let slug = entry["id"].as_str().context("map slug")?.to_owned();
        ensure!(slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        if only
            .as_ref()
            .is_some_and(|list| !list.split(',').any(|id| id == slug))
        {
            continue;
        }
        entry["build"] = json!(build);
        let sections: Vec<Section> = serde_json::from_value(entry["sections"].clone())?;
        let width = sections
            .iter()
            .map(|s| s.x + s.width)
            .max()
            .context("map width")?;
        let height = sections
            .iter()
            .map(|s| s.y + s.height)
            .max()
            .context("map height")?;
        entry["width"] = json!(width);
        entry["height"] = json!(height);
        for (period, hour) in [("day", 12), ("night", 22)] {
            let file = format!("{slug}-{period}.png");
            let path = out.join(&file);
            let mut canvas = RgbaImage::new((width * STEP) as u32, (height * STEP) as u32);
            for section in &sections {
                let pixels = section.render(&root, &runtime, hour)?;
                imageops::replace(
                    &mut canvas,
                    &pixels,
                    i64::from(section.x * STEP),
                    i64::from(section.y * STEP),
                );
            }
            write_png(&path, canvas)?;
            eprintln!("{file} {} × {}", width * STEP, height * STEP);
            entry[period] = json!({"file": file, "sha256": digest(&path)?});
        }
    }
    fs::write(
        out.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}

// Keep uncovered space transparent at irregular boundaries such as Grand Marais.
fn write_png(path: &Path, canvas: RgbaImage) -> Result<()> {
    let encoder = PngEncoder::new_with_quality(
        fs::File::create(path)?,
        CompressionType::Best,
        FilterType::Adaptive,
    );
    if canvas.pixels().any(|pixel| pixel[3] == 0) {
        encoder.write_image(
            &canvas,
            canvas.width(),
            canvas.height(),
            image::ExtendedColorType::Rgba8,
        )?;
    } else {
        let rgb = image::DynamicImage::ImageRgba8(canvas).into_rgb8();
        encoder.write_image(
            &rgb,
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )?;
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct Section {
    map: String,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Section {
    fn render(&self, root: &AssetRoot, runtime: &CrystalRuntime, hour: u8) -> Result<RgbaImage> {
        let name = &self.map;
        let map = runtime.data().maps.get(name).context("missing map")?;
        let width = i32::from(map.attributes.width) * 2;
        let height = i32::from(map.attributes.height) * 2;
        ensure!(
            (width, height) == (self.width, self.height),
            "stale dimensions for {name}"
        );
        let mut canvas = RgbaImage::new((width * STEP) as u32, (height * STEP) as u32);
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
                let at =
                    TilePosition::new(((left + right) / 2) as i16, ((top + bottom) / 2) as i16);
                let (frame, x, y) = frame(root, runtime, name, at, hour)?;
                let sx = left * STEP - x;
                let sy = top * STEP - y;
                let w = (right - left) * STEP;
                let h = (bottom - top) * STEP;
                ensure!(
                    sx >= 0
                        && sy >= 0
                        && sx + w <= frame.width() as i32
                        && sy + h <= frame.height() as i32,
                    "incomplete coverage of {name} at {left},{top}"
                );
                let crop = imageops::crop_imm(&frame, sx as u32, sy as u32, w as u32, h as u32);
                imageops::replace(
                    &mut canvas,
                    &*crop,
                    i64::from(left * STEP),
                    i64::from(top * STEP),
                );
            }
        }
        // Blending a translucent eave over an opaque pixel can round alpha to 254.
        ensure!(
            canvas.pixels().all(|pixel| pixel[3] >= 254),
            "unpainted area in {name}"
        );
        Ok(canvas)
    }
}

fn frame(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    name: &str,
    at: TilePosition,
    hour: u8,
) -> Result<(RgbaImage, i32, i32)> {
    // Boot on a valid square or connection, including on water-only sections.
    // Reposition only this disposable fixture before its first presentation.
    let map = &runtime.data().maps[name];
    let cols = i16::try_from(map.attributes.width * 2)?;
    let rows = i16::try_from(map.attributes.height * 2)?;
    let points = (0..rows).flat_map(|y| (0..cols).map(move |x| (x, y)));
    let start = points
        .clone()
        .find(|&p| {
            interior_life::collision(runtime, map, p) == Some("FLOOR")
                && !map.objects.iter().any(|o| (o.x as i16, o.y as i16) == p)
        })
        .or_else(|| {
            points.into_iter().find(|&(x, y)| {
                (x == 0 || y == 0 || x == cols - 1 || y == rows - 1)
                    && runtime
                        .data()
                        .overworld_session(name, TilePosition::new(x, y), 0)
                        .is_ok()
            })
        })
        .with_context(|| format!("no camera anchor on {name}"))?;
    let mut fixture = if name.starts_with("MnBoundarySafari") {
        // The preserve requires an active expedition even for a stationary
        // snapshot. Use normal admission in this throwaway session.
        let data = runtime.data();
        let zone = data
            .safari_zone
            .as_ref()
            .context("preserve configuration")?;
        let gate = &zone.return_to;
        let mut c = interior_life::fixture_at_tile(
            root,
            runtime,
            &gate.map_name,
            (gate.tile.x, gate.tile.y),
        );
        let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
        state.money = ADMISSION_FEE;
        ensure!(
            state
                .bag
                .add_item(&data.items[CANOE_ITEM], 1)
                .map_err(anyhow::Error::msg)?
        );
        world.set_player_facing(gate.facing);
        data.commit_overworld_snapshot(state, world, SpawnMemoryUpdate::Preserve);
        let music = runtime.music_ids();
        data.admit_safari(state, world, true, &music)?;
        data.transition_overworld_session(
            state,
            world,
            name,
            TilePosition::new(start.0, start.1),
            SpawnMemoryUpdate::Preserve,
            &music,
        )?;
        c
    } else {
        interior_life::fixture_at_tile(root, runtime, name, start)
    };
    fixture
        .shell
        .shell
        .session_mut()
        .overworld_mut()
        .player
        .tile = at;
    let date = GameDate::new(2000, 1, 1);
    fixture
        .shell
        .shell
        .update_clock_from_datetime(date, hour, 0, 0)?;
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
    ensure!(
        shell.last_error.is_none(),
        "{name} {at:?} {:?}",
        shell.last_error
    );
    let view = world.resource::<RenderedViewport>();
    ensure!(
        view.map_name.as_deref() == Some(name),
        "wrong scene at {at:?}"
    );
    let (x, y) = view.viewport_origin.context("missing viewport")?;
    let origin = |v: i16| i32::from(v - CLASSIC_SCROLL_HALO_TILES) * SOURCE_TILE_SIZE as i32;
    let images = world.resource::<Assets<Image>>();
    let raster = |handle: &Handle<Image>| -> Result<RgbaImage> {
        let layer = images.get(handle).context("missing playfield surface")?;
        let data = layer.data.as_ref().context("missing CPU pixels")?;
        RgbaImage::from_raw(layer.width(), layer.height(), data.clone()).context("RGBA pixels")
    };
    let ground = raster(view.map_texture.as_ref().context("ground")?)?;
    let clear = world.resource::<ClearColor>().0.to_srgba();
    let channel = |v: f32| (v * 255.0).round() as u8;
    let color = image::Rgba([
        channel(clear.red),
        channel(clear.green),
        channel(clear.blue),
        255,
    ]);
    let mut base = RgbaImage::from_pixel(ground.width(), ground.height(), color);
    imageops::overlay(&mut base, &ground, 0, 0);
    if let Some(bridge) = &view.map_bridge_texture {
        imageops::overlay(&mut base, &raster(bridge)?, 0, 0);
    }
    let priority = raster(view.map_priority_texture.as_ref().context("priority")?)?;
    imageops::overlay(&mut base, &priority, 0, 0);
    Ok((base, origin(x), origin(y)))
}
