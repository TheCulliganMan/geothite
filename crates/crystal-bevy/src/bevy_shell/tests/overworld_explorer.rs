//! Export native, stationary terrain for the website without a window or save.

#[path = "service_interiors_qa.rs"]
mod service_interiors_qa;
#[path = "native_tile_inventory.rs"]
mod native_tile_inventory;
#[path = "route4_roadside_signs.rs"]
mod route4_roadside_signs;
#[path = "guide_actors.rs"]
mod actors;
#[path = "guide_cast.rs"]
mod cast;
#[path = "../../guide_catalog.rs"]
mod guide_catalog;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, ClearColor, Handle, Image, PostUpdate};
use crystal_assets::AssetRoot;
use crystal_core::systems::time::{GameDate, TimeState};
use crystal_core::world::map::TilePosition;
use crystal_runtime::CrystalRuntime;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, RgbaImage, imageops};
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
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_CAST_DIR"]
fn export_cast() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_CAST_DIR")?);
    fs::create_dir_all(&out)?;
    let (root, runtime) = badge_trails::load();
    cast::export(&root, &runtime, &out)?;
    if let Ok(views) = env::var("NORTHSTAR_CAST_VIEWS") {
        review_views(&root, &runtime, &out, &views.split(',').collect::<Vec<_>>())?;
    }
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK, NORTHSTAR_MAP_DIR and NORTHSTAR_MAP_SOURCE"]
fn export_maps() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_MAP_DIR")?);
    let pack = PathBuf::from(env::var("MN_BADGE_TRAILS_PACK")?);
    let source = env::var("NORTHSTAR_MAP_SOURCE")?;
    ensure!(source.len() == 40 && source.bytes().all(|b| b.is_ascii_hexdigit()));
    let only = env::var("NORTHSTAR_MAP_ONLY").ok();
    // A targeted retry must keep the generated rooms and build receipts from
    // this export. Full releases always rebuild from the authored composites.
    let input = if only.is_some() && out.join("manifest.json").is_file() {
        out.join("manifest.json")
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web-client/explorer/manifest.json")
    };
    let mut manifest: Value = serde_json::from_slice(&fs::read(input)?)?;
    fs::create_dir_all(&out)?;
    let (root, runtime) = badge_trails::load();
    if only.is_none() { extend_world(&mut manifest, &runtime)?; }
    let catalog = guide_catalog::fingerprint(&runtime, &manifest)?;
    let capture = &mut manifest["capture"];
    ensure!(
        only.is_none() || capture["catalogSha256"] == catalog,
        "runtime map catalog changed; regenerate the complete Guide"
    );
    capture["catalogSha256"] = json!(catalog);
    let pack_hash = digest(&pack)?;
    ensure!(
        only.is_none() || (capture["source"] == source && capture["packSha256"] == pack_hash),
        "a different renderer or pack requires a full export"
    );
    if capture["packSha256"] != pack_hash {
        for field in ["hostedVersion", "hostedEdition", "contentSha256"] {
            capture
                .as_object_mut()
                .context("capture metadata")?
                .remove(field);
        }
    }
    if only.is_none() {
        capture["builds"] = json!({});
        capture
            .as_object_mut()
            .context("capture metadata")?
            .remove("toolchain");
    }
    let release: Value = serde_json::from_slice(&fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/northstar-release.json"))?)?;
    ensure!(release["hosted"] == pack_hash, "capture requires the release's hosted pack");
    capture["hostedEdition"] = release["edition"].clone();
    capture["hostedVersion"] = release["version"].clone();
    capture["contentSha256"] = release["content"].clone();
    capture["source"] = json!(source);
    capture["sourceUrl"] = json!(format!(
        "https://github.com/TheCulliganMan/geothite/tree/{source}"
    ));
    capture["pack"] = json!(pack.file_name().and_then(|name| name.to_str()));
    capture["packSha256"] = json!(pack_hash);
    let (green, snow) = preview_dates()?;
    capture["date"] = json!(format!("{:04}-{:02}-{:02}", green.year, green.month, green.day));
    capture["weather"] = json!("Green and snow-covered previews sampled from the same regional RTC; neither overrides game weather.");
    ensure!(only.is_none() || capture["terrainAddressing"] == "sha256"
        && capture["terrainDates"] == json!({"green":green,"snow":snow}),
        "weather preview scheme changed; regenerate the complete Guide");
    capture["terrainDates"] = json!({"green":green,"snow":snow});
    capture["terrainAddressing"] = json!("sha256");
    capture["hours"] = json!({"day": 12, "night": 22});
    capture["tilePixels"] = json!(STEP);
    capture["actorLayers"] = json!({
        "schema":1,
        "state":"Fixed clock and map-entry visibility. Hidden previews are inspector-only.",
        "bounds":"View pixels [left, top, width, height] at native scale",
        "source":"VisibleObjectSprite, in native depth order. No player or screen UI."
    });
    capture["trainerMotion"] = actors::trainer_motion(&runtime, &out)?;
    let executable = digest(&env::current_exe()?)?;
    let build = &executable[..12];
    capture["builds"][build] = json!({
        "source": source,
        "exporterSha256": digest(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bevy_shell/tests/overworld_explorer.rs"))?,
        "actorExporterSha256": digest(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bevy_shell/tests/guide_actors.rs"))?,
        "executableSha256": executable,
    });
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
        export_view(&root, &runtime, &out, &slug, entry)?;
    }
    // Directional pose rectangles are shared by every inspector. Keep the
    // mobile bootstrap small even before transport compression.
    fs::write(out.join("manifest.json"), serde_json::to_vec(&manifest)?)?;
    Ok(())
}

/// All samples share the native regional front model. A single winter date
/// remains snowy at morning, noon and night; connected rooms never mix dates.
fn preview_dates() -> Result<(GameDate, GameDate)> {
    let green = GameDate::new(2026, 7, 1);
    let mut time = TimeState::default();
    for year in 2026..=2055 {
        for day in 1..=28 {
            let date = GameDate::new(year, 1, day);
            if [7, 12, 22].into_iter().all(|hour| {
                time.update_server_datetime(date, hour, 0, 0);
                crate::bevy_shell::outdoor_weather_policy::snow_cover(&time)
            }) {
                return Ok((green, date));
            }
        }
    }
    anyhow::bail!("No coherent winter front for Guide snapshots")
}

/// Content-addressed image paths prevent old browser/CDN art from attaching
/// to a newer manifest after a room's runtime dimensions change.
fn address_image(out: &Path, file: &str, hash: &str) -> Result<String> {
    let name = file.strip_suffix(".png").context("PNG name")?;
    let target = format!("{name}-{hash}.png");
    let destination = out.join(&target);
    if destination.exists() {
        ensure!(digest(&destination)? == hash);
        fs::remove_file(out.join(file))?;
    } else {
        fs::rename(out.join(file), destination)?;
    }
    Ok(target)
}

fn export_view(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    out: &Path,
    slug: &str,
    entry: &mut Value,
) -> Result<()> {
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
    let (green, snow) = preview_dates()?;
    let outdoor = sections.iter().any(|s| {
        let environment = runtime.data().maps[&s.map].attributes.environment.as_deref();
        s.map.starts_with("Mn") && matches!(environment, Some("TOWN" | "ROUTE" | "FOREST"))
    });
    entry["snowPreview"] = json!(outdoor);
    entry["permanentWinter"] = json!(sections.iter().all(|s| s.map == "MnStillrootGrove"));
    let mut samples = vec![("day", 12, green), ("night", 22, green)];
    if outdoor {
        samples.extend([("snow-day", 12, snow), ("snow-night", 22, snow)]);
    }
    for (period, hour, date) in samples {
        let mut layer = actors::Layer::new(width, height);
        let file = format!("{slug}-{period}.png");
        let path = out.join(&file);
        let mut canvas = RgbaImage::new((width * STEP) as u32, (height * STEP) as u32);
        for section in &sections {
            let pixels = section.render(root, runtime, date, hour, &mut layer)?;
            imageops::replace(
                &mut canvas,
                &pixels,
                i64::from(section.x * STEP),
                i64::from(section.y * STEP),
            );
        }
        write_png(&path, canvas)?;
        eprintln!("{file} {} × {}", width * STEP, height * STEP);
        let hash = digest(&path)?;
        let addressed = address_image(out, &file, &hash)?;
        entry[period] = json!({"file": addressed, "sha256": hash});
        let mut actors = layer.publish(out, slug, period)?;
        for (key, digest_key) in [("file", "sha256"), ("atlas", "atlasSha256")] {
            if let Some(file) = actors[key].as_str() {
                let addressed = address_image(out, file, actors[digest_key].as_str().context("actor hash")?)?;
                actors[key] = json!(addressed);
            }
        }
        entry["actors"][period] = actors;
    }
    Ok(())
}

/// Capture only the two public League views, using the same terrain, actor
/// layers and time samples as the website. No release manifest is published.
pub(super) fn league_views(root: &AssetRoot, runtime: &CrystalRuntime, dir: &Path) -> Result<()> {
    review_views(root, runtime, dir, &["ely", "room-mnleaguelobby"])
}

/// Audit every winter-capable outdoor view through the native runtime,
/// in green and snow at day and night, before approving the seasonal art.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_SNOW_QUALITY_DIR"]
fn winter_quality_native_review() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_SNOW_QUALITY_DIR")?);
    let (root, runtime) = badge_trails::load();
    const VIEWS: &[&str] = &[
        "st-paul",
        "route-1",
        "route-2",
        "route-3",
        "route-4",
        "route-5",
        "route-6",
        "route-7",
        "route-8",
        "route-9",
        "route-10",
        "route-11",
        "route-12",
        "route-13",
        "route-14",
        "route-15",
        "route-16",
        "route-17",
        "route-18",
        "route-19",
        "route-20",
        "bemidji",
        "bemidji-layered-fen",
        "bemidji-northwoods",
        "bemidji-tall-tale-trail",
        "boundary-preserve",
        "boundary-waters",
        "brainerd",
        "detroit-lakes",
        "detroit-lakes-approach",
        "devils-kettle",
        "duluth",
        "ely",
        "ely-shore-pass",
        "fairgrounds",
        "former-shores",
        "grand-marais",
        "grand-rapids",
        "international-falls",
        "lake-itasca",
        "leech-lake",
        "lower-woods",
        "mankato",
        "marais-cedar-approach",
        "mille-lacs",
        "minneapolis",
        "mississippi-confluence",
        "moorhead",
        "prairie-field-margin",
        "preserve-pine-entry",
        "rainy-river-icefields",
        "rochester",
        "st-cloud",
        "staples-rail-junction",
        "upstream-woods",
        "winona",
        "winona-river-mouth",
        "room-mnstillrootgrove",
    ];
    if let Ok(views) = env::var("NORTHSTAR_SNOW_QUALITY_VIEWS") {
        review_views(&root, &runtime, &out, &views.split(',').collect::<Vec<_>>())
    } else {
        review_views(&root, &runtime, &out, VIEWS)
    }
}

/// The complete native Fen waterline must become frost-coated stone, not
/// an amber summer rim around a frozen lake. Test the same stationary
/// compositor used by the published Guide, both climates at both clocks.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn layered_fen_native_winter_bank_keeps_real_shore_and_clear_weather_palette() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnLayeredFen";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(20,13),"original Fen dimensions");
    let section=Section{map:name.into(),x:0,y:0,width:40,height:26};
    let drawing=include_str!("../../../../../planning/minnesota/revisions/fen-waterline-v01/fen-shore.txt");
    let marks=drawing.lines().enumerate().flat_map(|(y,row)|row.bytes().enumerate()
        .filter_map(move |(x,m)| b"nesw7913ABCD".contains(&m).then_some((x as u32,y as u32))))
        .collect::<Vec<_>>();
    ensure!(marks.len()==240,"same native authored shoreline");
    let old_blocks=map.blocks.clone();
    let mut old_counts=[0usize;2];
    for (period,date,hour,frozen) in [
        ("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true),
    ] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let legacy=if hour==12 {
            [[82,57,57],[173,107,66],[222,165,82],[255,222,148]]
        } else {
            [[0,0,0],[66,33,41],[99,74,123],[123,115,198]]
        };
        let mut count=0;
        for &(x,y) in &marks {
            for row in y*8..y*8+8 {
                for col in x*8..x*8+8 {
                    if legacy.iter().any(|rgb| pixels.get_pixel(col,row).0[..3]==*rgb) {count+=1;}
                }
            }
        }
        eprintln!("{period}: original warm shoreline pixels={count}/{}", marks.len()*64);
        let i=usize::from(hour!=12);
        if frozen {
            // The pre-fix native frame contained >12,000 of these exact
            // summer inks on this verified shoreline; none should survive
            // except minor overlay/crossing pixels not owned by the bank.
            ensure!(count*10 < old_counts[i],"snow shoreline retains summer amber inks");
        } else {
            ensure!(count > 12_000,"clear-weather Fen bank artwork changed");
            old_counts[i]=count;
        }
        if let Some(path)=env::var_os("NORTHSTAR_FEN_WINTER_PROOF_DIR") {
            let path=PathBuf::from(path);
            fs::create_dir_all(&path)?;
            write_png(&path.join(format!("fen-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==old_blocks,"visual polish changed native map");
    Ok(())
}

/// The raw source bridge has exactly 7,464 pale lawn pixels in all
/// weather variants. Render through the real layered native compositor,
/// not a fabricated frame, and prove the authored stone and snow deck
/// occupy the exact original 96x96 footprint without changing traversal.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route3_native_north_bridge_has_seasonal_stone_deck() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR03C00R00";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(24,24),"native river extent");
    ensure!(map.attributes.tileset_name=="mn_outdoor_headwaters_stairs","native bridge bank");
    let blocks=map.blocks.clone();
    for y in 1..=3 {
        ensure!(&blocks[y*24+9..y*24+12]==[0x83,0x84,0x85],"native bridge row");
    }
    let collision=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    for (block,roles) in [("83",["BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK"]),
        ("84",["BRIDGE_EW_DECK";4]),
        ("85",["BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL"])] {
        ensure!(collision[block].iter().map(String::as_str).eq(roles),"original Surf/Foot bridge tokens");
    }
    let section=Section{map:name.into(),x:0,y:0,width:48,height:48};
    for (period,date,hour,frozen) in [
        ("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true),
    ] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let legacy=if hour==12 {[222,255,222]}else{[123,115,198]};
        let tint=|ink:u32| {let [_,r,g,b]=ink.to_be_bytes();if hour==12 {[r,g,b]}else{[r/2,g/2+g/16,b/2+b/4+26]}};
        let mut old=0usize;
        let mut dressed=0usize;
        let mut accents=std::collections::BTreeSet::new();
        for y in 32..128 {
            for x in 288..384 {
                let value=pixels.get_pixel(x,y).0;
                if value[..3]==legacy {old+=1;}
                let ink=super::super::minnesota_field_ink::valley_craft(x as i32-288,y as i32-32,frozen);
                if value[..3]==tint(ink) {dressed+=1;accents.insert(ink);}
                ensure!(value[3]==255,"bridge mask lost opaque deck/rail");
            }
        }
        eprintln!("{period}: old lawn pixels={old}; exact dressed bridge pixels={dressed}; distinct ink={}",accents.len());
        ensure!(old<100,"pale summer lawn still on bridge");
        ensure!(dressed>8600 && accents.len()>=12,"real beveled stone/parapet art missing");
        if let Some(path)=env::var_os("NORTHSTAR_R03_BRIDGE_PROOF_DIR") {
            let path=PathBuf::from(path);
            fs::create_dir_all(&path)?;
            write_png(&path.join(format!("route3-bridge-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==blocks,"visual polish changed bridge blocks");
    Ok(())
}

/// The short south Route 5 bridge is an independent native course.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route5_native_short_bridge_snow_replaces_only_legacy_lawn_and_iron() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR05C00R02";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(32,8),"actual short bridge extent");
    ensure!(map.attributes.tileset_name=="mn_headwaters","actual short bridge bank");
    let blocks=map.blocks.clone();
    ensure!(&blocks[6*32+10..6*32+13]==[0x83,0x84,0x85],"actual short bridge course");
    let collision=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    let mounted=runtime.materialize_runtime_files()?;
    let layout=fs::read(mounted.runtime_assets().join("data/tilesets/mn_headwaters_metatiles.bin"))?;
    for (block,glyphs,roles) in [
        (0x83,[74,6,6,6,74,6,6,6,74,6,6,6,74,6,6,6],["BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK"]),
        (0x84,[6;16],["BRIDGE_EW_DECK";4]),
        (0x85,[6,6,6,74,6,6,6,74,6,6,6,74,6,6,6,74],["BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL"]),
    ] {
        ensure!(&layout[block*16..block*16+16]==&glyphs,"original native glyph course");
        ensure!(collision[&format!("{block:02x}")].iter().map(String::as_str).eq(roles),"original bridge collision");
    }
    let section=Section{map:name.into(),x:0,y:0,width:64,height:16};
    for (date,hour,frost) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let legacy=if hour==12 {[222,255,222]}else{[123,115,198]};
        let powder=if hour==12 {[213,228,239]}else{[106,128,204]};
        let mut old=0;let mut coated=0;
        for y in 192..224 {for x in 320..416 {
            let rgb=pixels.get_pixel(x,y).0;
            ensure!(rgb[3]==255,"exact bridge layer remained opaque");
            if rgb[..3]==legacy {old+=1;}
            if rgb[..3]==powder {coated+=1;}
        }}
        if frost {ensure!(old==0 && coated>=2400,"actual short bridge powder missing: {old} {coated}");}
        else {ensure!(old>=2400,"clear bridge was incorrectly altered");}
    }
    ensure!(runtime.data().maps[name].blocks==blocks,"visual polish mutated source");
    Ok(())
}

/// The two authentic dry diagonal Route 18 masks must follow the real
/// neighboring lake phase; they are not traversable water or fishing holes.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route18_native_diagonal_shore_masks_freeze_without_changing_floor() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR18C00R00";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(32,44),"native west shore extent");
    ensure!(map.attributes.tileset_name=="mn_r18_shore","native west shore bank");
    let blocks=map.blocks.clone();
    ensure!(blocks[16*32+28]==0xa0&&blocks[17*32+28]==0xa3,"exact original diagonal course");
    let collision=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    ensure!(collision["a0"].iter().map(String::as_str).eq(["WATER","WATER","WATER","FLOOR"]));
    ensure!(collision["a3"].iter().map(String::as_str).eq(["FLOOR";4]));
    let mounted=runtime.materialize_runtime_files()?;
    let layout=fs::read(mounted.runtime_assets().join("data/tilesets/mn_r18_shore_metatiles.bin"))?;
    ensure!(&layout[0xa0*16..0xa0*16+16]==[20,20,20,20,20,20,105,106,20,105,107,6,105,108,6,6]);
    ensure!(&layout[0xa3*16..0xa3*16+16]==[107,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6]);
    let section=Section{map:name.into(),x:0,y:0,width:64,height:88};
    for (date,hour,frost) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let old_ground=if hour==12 {[222,255,222]}else{[123,115,198]};
        let old_water=if hour==12 {[49,148,222]}else{[24,24,82]};
        let mut grass=0;let mut liquid=0;
        for (gx,gy) in [(114,66),(112,68)] {for y in 0..8 {for x in 0..8 {
            let c=pixels.get_pixel(gx*8+x,gy*8+y).0;
            if c[..3]==old_ground{grass+=1;}
            if c[..3]==old_water{liquid+=1;}
            ensure!(c[3]==255,"diagonal mask altered opacity");
        }}}
        if frost {ensure!(grass==0&&liquid==0,"summer shoreline remains inside frozen basin {grass} {liquid}");}
        else {ensure!(grass==56&&liquid>50,"warm animated shoreline changed {grass} {liquid}");}
    }
    ensure!(runtime.data().maps[name].blocks==blocks,"season art altered native roles");
    Ok(())
}

/// The actual 0f native Route2 Guide exposed fourteen unfrosted fieldstone
/// crowns; bridge-pier copies are excluded from this native art regression.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route2_native_fieldstone_crowns_collect_powder_and_preserve_clear() -> Result<()> {
    let(root,runtime)=badge_trails::load();
    let(green,snow)=preview_dates()?;
    let name="MnR02C00R00";let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(30,22));
    let blocks=map.blocks.clone();
    let section=Section{map:name.into(),x:0,y:0,width:60,height:44};
    let stone_sites=[(4,6,0x40),(7,6,0x41),(23,6,0x13),(23,9,0x13),(11,19,0x13)];
    let mask=[
        b"0000033300033111003110000310000003100000030110000300011103100000",
        b"3300000011330000001130000000130000001300001103001100030000001300",
        b"0321100003222111032222110322221102322211002332110002233300000222",
        b"0011230011222300122223001222230012223200123320003322000022000000",
    ];
    for (date,hour,frost) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)]{
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let original=if hour==12{[[255,247,206],[214,189,148],[148,123,107],[74,57,66]]}
            else{[[165,156,214],[123,115,173],[82,74,132],[33,33,66]]};
        let snowy=if hour==12{[[213,228,239],[236,247,254]]}else{[[101,112,204],[112,121,216]]};
        let mut crowns=0;
        for (bx,by,block) in stone_sites {
            ensure!(blocks[by*30+bx]==block);
            let anchors:&[(usize,usize)]=match block {0x40=>&[(0,0)],0x41=>&[(0,16)],0x13=>&[(0,0),(16,0),(0,16),(16,16)],_=>unreachable!()};
            for &(dx,dy)in anchors{
                let mut cap_pixels=0;
                for y in 0..16 {for x in 0..16{
                    let ink=(mask[y/8*2+x/8][y%8*8+x%8]-b'0')as usize;
                    let c=pixels.get_pixel((bx*32+dx+x)as u32,(by*32+dy+y)as u32).0;
                    if !frost||ink==3||ink==2 {ensure!(c[..3]==original[ink],"stone ink changed outside original crown");}
                    if frost&&c[..3]==snowy[1]{cap_pixels+=1;}
                }}
                if frost{ensure!(cap_pixels>24,"native stone crown still bare");}
                crowns+=1;
            }
        }
        ensure!(crowns==14);
    }
    ensure!(runtime.data().maps[name].blocks==blocks);
    Ok(())
}

/// Route 3's southern ornamental water garden is fenced, isolated from
/// the actual northern river, and must visually freeze without rod access.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route3_south_native_ornamental_pool_freezes_but_separate_river_stays_open() -> Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::world::{collision::permissions,map::TilePosition};
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR03C00R01";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(21,8));
    ensure!(map.attributes.tileset_name=="mn_headwaters");
    let blocks=map.blocks.clone();
    let raw=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    let mut count=[0,0];
    for y in 0..16 {for x in 0..42 {
        let b=blocks[y/2*21+x/2];
        let role=&raw[&format!("{b:02x}")][y%2*2+x%2];
        let p=TilePosition::new(x as i16,y as i16);
        if role=="WATER"{
            let pond=winter_water::standing_basin(name,p);count[usize::from(!pond)]+=1;
            ensure!(winter_water::effective_permission(name,Phase::Frozen,p,42,16,permissions::WATER)
                ==if pond{permissions::WALL}else{permissions::WATER});
            ensure!(winter_water::effective_permission(name,Phase::Open,p,42,16,permissions::WATER)==permissions::WATER);
            ensure!(!winter_water::ice_hole(name,p,42,16)&&winter_water::ice_shack_origin(name,p).is_none());
        }
    }}
    ensure!(count==[38,44],"exact ornamental pond/flow footprint");
    let section=Section{map:name.into(),x:0,y:0,width:42,height:16};
    for (date,hour,frost) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let liquid=if hour==12 {[49,148,222]}else{[24,24,82]};
        let count_liquid=|gx:u32,gy:u32| (0..16).flat_map(|y|(0..16).map(move|x|(x,y)))
            .filter(|&(x,y)|pixels.get_pixel(gx*16+x,gy*16+y).0[..3]==liquid).count();
        ensure!(count_liquid(25,1)>40,"separate northern river didn't remain liquid");
        if frost {ensure!(count_liquid(31,12)==0,"enclosed ornamental pool still visibly liquid");}
        else {ensure!(count_liquid(31,12)>40,"warm original ornamental pool changed");}
        // All forty original ring glyphs retain the exact original mask.
        // Verify rendered RGB across the complete masked ring, not just the
        // frozen pond's center: old daylight was still entirely blue.
        let expected=match (frost,hour) {
            (true,12)=>[[187,222,237],[177,207,224],[140,178,201],[77,119,155]],
            (true,_)=>[[91,119,163],[82,112,155],[66,95,136],[42,70,114]],
            (false,12)=>[[115,198,247],[90,189,239],[49,148,222],[41,66,132]],
            _=>[[123,115,198],[41,41,140],[24,24,82],[0,0,0]],
        };
        let mask=b"0022222220023322222300322230013222301003220311032220333022220020";
        let mut rings=0;
        for bx in 14usize..18 {
            let glyphs=match blocks[7*21+bx]{
                0x38=>[88,88,20,20,88,88,20,20,88,88,88,88,88,88,88,88],
                0x39=>[20,20,20,20,20,20,20,20,88,88,88,88,88,88,88,88],
                0x3a=>[20,20,88,88,20,20,88,88,88,88,88,88,88,88,88,88],
                _=>anyhow::bail!("native ornamental ring recipe changed"),
            };
            for (i,&glyph) in glyphs.iter().enumerate(){if glyph!=88{continue;}
                let x=(bx*4+i%4)*8;let y=(28+i/4)*8;
                for (j,&ink) in mask.iter().enumerate(){
                    ensure!(pixels.get_pixel((x+j%8)as u32,(y+j/8)as u32).0[..3]==expected[(ink-b'0')as usize],
                        "ornamental ring pigment differs at {x},{y}, hour {hour}, frost {frost}");
                }
                rings+=1;
            }
        }
        ensure!(rings==40,"expected all original ornamental ring glyphs");
    }
    ensure!(runtime.data().maps[name].blocks==blocks);
    Ok(())
}

/// Actual valley stone banks use solid BUOY quadrants, not ice. Their
/// original amber stone pigment must be winter-integrated without tinting
/// the adjacent open river, timber walls, or any bridge source.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route3_native_buoy_shore_uses_snow_granite_but_open_river() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR03C00R00";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(24,24),"actual valley map");
    ensure!(map.attributes.tileset_name=="mn_outdoor_headwaters_stairs","actual valley bank");
    let original=map.blocks.clone();
    let bank=&runtime.data().tilesets[&map.attributes.tileset_name];
    let mounted=runtime.materialize_runtime_files()?;
    let layout=fs::read(mounted.runtime_assets().join("data/tilesets/mn_outdoor_headwaters_stairs_metatiles.bin"))?;
    let mut rock=Vec::new();
    let mut water=Vec::new();
    let mut timber=Vec::new();
    for y in 0..96 {for x in 0..96 {
        let block=original[(y/4*24+x/4) as usize];
        let g=layout[block as usize*16+(y%4*4+x%4) as usize];
        let role=&bank.collision[&format!("{block:02x}")][(y%4/2*2+x%4/2) as usize];
        if (0x89..=0x8f).contains(&block) {
            if matches!(g,0x3b|0x3d|0x4c|0x5c|0x5d) {
                ensure!(role=="BUOY" && bank.palette_map[g as usize]&7==5,"source stone donor");
                rock.push((x*8,y*8));
            } else if g==0x14 && role=="WATER" { water.push((x*8,y*8)); }
        }
        if matches!(block,0x81|0x82) && matches!(g,0x20|0x30) && role=="WALL" {
            timber.push((x*8,y*8));
        }
    }}
    ensure!(rock.len()==65 && !water.is_empty() && !timber.is_empty(),"exact 65 native bank glyphs");
    let section=Section{map:name.into(),x:0,y:0,width:48,height:48};
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let summer=if hour==12 {[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}
            else {[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let tint=|[r,g,b]:[u8;3]| {
            if hour==12 {[r,g,b]}else{
                let [r,g,b]=[r,g,b].map(u16::from);
                [(r*9/20+6) as u8,(g*9/20+10) as u8,((b*12+r*3)/20+29) as u8]
            }
        };
        let cold=[[233,245,249],[184,205,215],[125,148,164],[64,84,102],
            [215,229,235],[168,190,202],[113,137,153],[59,80,99],
            [223,237,244],[178,196,207],[122,145,160]].map(tint);
        let count=|coords:&[(u32,u32)],palette:&[[u8;3]]| -> usize {
            coords.iter().map(|&(x,y)|{
                (y..y+8).map(|yy|(x..x+8).filter(|&xx|palette.iter().any(|rgb|pixels.get_pixel(xx,yy).0[..3]==*rgb)).count()).sum::<usize>()
            }).sum()
        };
        let amber=count(&rock,&summer);
        let snow_ink=count(&rock,&cold);
        eprintln!("{period}: exposed bank amber={amber}, frost={snow_ink}; river leakage={}",count(&water,&cold));
        if frozen {
            ensure!(amber<64 && snow_ink>4000,"winter bank remains amber or missing");
        } else {ensure!(amber>4000 && snow_ink<64,"summer source stone changed");}
        ensure!(count(&water,&cold)==0,"paint leaked to real flowing river");
        // The native round posts have amber index-zero backing in the
        // clear seasons; winter now replaces only that backing and tip cap.
        // Exposed wood and outline inks remain exactly the same.
        ensure!(count(&timber,&summer[1..])>timber.len()*20,"authored wood/outline changed");
        if frozen {
            ensure!(count(&timber,&[tint([221,235,245])])>timber.len()*20,"round post backing still amber in snow");
        } else {ensure!(count(&timber,&summer)>timber.len()*48,"clear timber source changed");}
        if let Some(path)=env::var_os("NORTHSTAR_R03_SHORE_PROOF_DIR") {
            let path=PathBuf::from(path);fs::create_dir_all(&path)?;
            write_png(&path.join(format!("route3-shore-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==original,"shore artist changed native blocks");
    Ok(())
}

/// Native Mankato's pond promenade is the original full-floor timber
/// district, not a bridge or ice. Its winter art should retain actual
/// exposed wood under continuous snow and preserve every native boundary.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn mankato_native_pond_boardwalk_has_real_snow_and_exposed_timber() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnMankato";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(24,18),"native town extent");
    ensure!(map.events.warps.get(8).is_some_and(|w|w.target_map=="MN_MANKATO_STONE_HOUSE"),"native district map");
    let blocks=map.blocks.clone();
    let warps=map.events.warps.clone();
    let objects=map.objects.clone();
    let bank=&runtime.data().tilesets[&map.attributes.tileset_name];
    let mut floors=Vec::new();
    for y in 0..36u32 {for x in 0..48u32 {
        if !((28..=31).contains(&x)&&(32..=33).contains(&y)
            || (30..=31).contains(&x)&&(24..=31).contains(&y)
            || (32..=41).contains(&x)&&(30..=31).contains(&y)
            || (42..=43).contains(&x)&&(22..=31).contains(&y)
            || (36..=39).contains(&x)&&(12..=13).contains(&y)) {continue;}
        let b=blocks[(y/2*24+x/2) as usize];
        if matches!(b,0x01|0x02|0x04|0x71|0xfe|0xff) {
            ensure!(bank.collision[&format!("{b:02x}")][(y%2*2+x%2) as usize]=="FLOOR","real walking board donor");
            floors.push((x*16,y*16));
        }
    }}
    ensure!(floors.len()==64,"64 authentic native floor cells after city expansion");
    let section=Section{map:name.into(),x:0,y:0,width:48,height:36};
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let tint=|[r,g,b]:[u8;3]| {
            if hour==12 {[r,g,b]}else{
                let [r,g,b]=[r,g,b].map(u16::from);
                [(r*9/20+6) as u8,(g*9/20+10) as u8,((b*12+r*3)/20+29) as u8]
            }
        };
        let palette=if frozen {[[239,248,251],[199,217,226],[169,151,129],[97,105,113]]}
            else {[[246,211,153],[223,172,116],[193,132,87],[134,89,75]]};
        let p=palette.map(tint);
        let mut counts=[0usize;4];
        for &(x,y) in &floors {for yy in y..y+16 {for xx in x..x+16 {
            let pixel=pixels.get_pixel(xx,yy).0;
            if let Some(i)=p.iter().position(|v|pixel[..3]==*v) {counts[i]+=1;}
        }}}
        eprintln!("{period}: native boardwalk visible wood/snow ink {counts:?}");
        ensure!(counts.iter().sum::<usize>()>13_000,"real visible native boardwalk artwork missing");
        if frozen {
            ensure!(counts[0]+counts[1]>10_000 && counts[2]>900 && counts[3]>150,
                "snow must retain real exposed wood and joint shading");
            // Actual upper and lower pond interiors cannot inherit the
            // warm weathered board color anywhere in these source cells.
            for (x,y) in [(37*16,9*16),(36*16,26*16)] {
                for yy in y..y+16 {for xx in x..x+16 {
                    ensure!(pixels.get_pixel(xx,yy).0[..3]!=p[2],"board pigment spilled into pond");
                }}
            }
        }
        if let Some(path)=env::var_os("NORTHSTAR_MANKATO_BOARDWALK_PROOF_DIR") {
            let path=PathBuf::from(path);fs::create_dir_all(&path)?;
            write_png(&path.join(format!("mankato-boardwalk-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==blocks && runtime.data().maps[name].events.warps==warps
        && runtime.data().maps[name].objects==objects,"changed original map, door or actor");
    Ok(())
}

/// Native Route 16 has two real timber crossings, the narrow one split
/// across the section boundary. Only the 32-pixel board surface is now
/// snowy; the original open river and raw traversal roles are preserved.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route16_native_timber_bridges_keep_water_and_seasonal_boards() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let west="MnR16C00R00";
    let east="MnR16C01R00";
    let maps=&runtime.data().maps;
    let blocks=[maps[west].blocks.clone(),maps[east].blocks.clone()];
    ensure!((maps[west].attributes.width,maps[west].attributes.height)==(32,24),"west prairie extent");
    ensure!((maps[east].attributes.width,maps[east].attributes.height)==(16,24),"east prairie extent");
    let roles=&runtime.data().tilesets["mn_prairie_headwaters"].collision;
    ensure!(roles["ca"].iter().map(String::as_str).eq(["BRIDGE_NS_RAIL","BRIDGE_NS_RAIL","BRIDGE_NS_DECK","BRIDGE_NS_DECK"]),"top source bridge role");
    ensure!(roles["cb"].iter().map(String::as_str).eq(["BRIDGE_NS_DECK","BRIDGE_NS_DECK","BRIDGE_NS_RAIL","BRIDGE_NS_RAIL"]),"bottom source bridge role");
    let regions=[(west,64,vec![(160,368,256,0),(992,464,32,0)]),(east,32,vec![(0,464,32,32)])];
    for (i,(name,width,boxes)) in regions.into_iter().enumerate() {
        let section=Section{map:name.into(),x:0,y:0,width,height:48};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
            ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);
            let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let tint=|ink:u32| {let [_,r,g,b]=ink.to_be_bytes();if hour==12 {[r,g,b]}else{[r/2,g/2+g/16,b/2+b/4+26]}};
            for &(left,top,w,carry) in &boxes {
                let mut dressed=0usize;
                let mut accents=std::collections::BTreeSet::new();
                for y in top..top+32 {for x in left..left+w {
                    let ink=super::super::minnesota_field_ink::prairie_craft((x-left) as i32+carry,(y-top) as i32,frozen);
                    if pixels.get_pixel(x,y).0[..3]==tint(ink) {dressed+=1;accents.insert(ink);}
                }}
                eprintln!("{name} {period} {left},{top}: exact timber craft={dressed}; distinct ink={}",accents.len());
                ensure!(dressed>(w*28) as usize && accents.len()>=12,"native timber craft missing or seam phase wrong");
                // Native water does not inherit any of the exact dark wood,
                // iron nail or dressed pale beam inks from the bridge.
                let board_only=[0x3b4244,0x59483d,0x5c6163,if frozen {0xe8f3f7}else{0xe3b87d}].map(tint);
                for y in top-16..top {
                    for x in left..left+w {
                        ensure!(!board_only.iter().any(|rgb|pixels.get_pixel(x,y).0[..3]==*rgb),"timber craft spilled into river");
                    }
                }
            }
            if let Some(path)=env::var_os("NORTHSTAR_R16_BRIDGE_PROOF_DIR") {
                let path=PathBuf::from(path);
                fs::create_dir_all(&path)?;
                write_png(&path.join(format!("{name}-{period}.png")),pixels)?;
            }
        }
        ensure!(runtime.data().maps[name].blocks==blocks[i],"original prairie bridge blocks changed");
    }
    Ok(())
}

/// The original native field overlay restamped narrow vertical lines even in
/// winter. The full rendered Guide must now show coherent drift art on the
/// same exact floor blocks, without changing summer or field geometry.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route16_native_winter_stubble_has_buried_rows_and_unchanged_clear_fields() -> Result<()> {
    let (root, runtime) = badge_trails::load();
    let (green, snow) = preview_dates()?;
    let roles = &runtime.data().tilesets["mn_prairie_headwaters"].collision;
    ensure!(roles["83"].iter().map(String::as_str).eq(["FLOOR";4]), "stubble cannot be encounter grass");
    for id in ["84","e6","e7","e8"] {
        ensure!(roles[id].iter().map(String::as_str).eq(["TALL_GRASS";4]),
            "authentic wheat encounter role changed: {id}");
    }
    let mut dark_straw = [0usize;2];
    for (name, width) in [("MnR16C00R00",64),("MnR16C01R00",32)] {
        let map = &runtime.data().maps[name];
        let blocks = map.blocks.clone();
        let w = usize::from(map.attributes.width);
        ensure!(w*2 == width as usize && map.attributes.height == 24, "native field extent");
        let field: Vec<_> = blocks.iter().enumerate().filter_map(|(i,&id)| {
            (id == 0x83).then_some(((i%w) as u32*32,(i/w) as u32*32))
        }).collect();
        ensure!(field.len() >= 12, "native field mask unexpectedly absent in {name}");
        let crops: Vec<_> = blocks.iter().enumerate().filter_map(|(i,&id)| {
            matches!(id,0x84 | 0xe6..=0xe8).then_some(((i%w) as u32*32,(i/w) as u32*32))
        }).collect();
        ensure!(crops.len()>=50,"native wheat field unexpectedly missing");
        let section = Section { map:name.into(), x:0,y:0,width,height:48 };
        let total = field.len()*32*32;
        for (label,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
            ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors = actors::Layer::new(section.width, section.height);
            let pixels = section.render(&root,&runtime,date,hour,&mut actors)?;
            let palette = minnesota_field_ink::red_river_winter_palette(if hour==12 {"day"} else {"nite"})
                .context("authenticated winter field palette")?;
            // Real existing 674 native clear field median pigments, not a
            // new fallback color. Retain that exact legacy floor treatment.
            let clear: [u8;3] = if hour==12 {[232,195,126]} else {[109,107,109]};
            let mut counts = [0usize;4];
            let mut summer = 0usize;
            for &(left,top) in &field {
                for y in top..top+32 {
                    for x in left..left+32 {
                        let color = &pixels.get_pixel(x,y).0[..3];
                        for (i,ink) in palette.iter().enumerate() {
                            counts[i] += usize::from(color==ink.as_slice());
                        }
                        summer += usize::from(color==clear.as_slice());
                    }
                }
            }
            eprintln!("{name} {label}: {} field blocks, winter ink={counts:?}, original clear ink={summer}",field.len());
            if frozen {
                let mut seed_colors = BTreeMap::<[u8;3],usize>::new();
                for &(left,top) in &crops {
                    for y in top..top+32 {
                        for x in left..left+32 {
                            let [r,g,b,_]=pixels.get_pixel(x,y).0;
                            let seed = if hour==12 {
                                (150..=185).contains(&r) && (140..=180).contains(&g)
                                    && (115..=160).contains(&b) && r>b.saturating_add(8)
                            } else {
                                (70..=95).contains(&r) && (70..=95).contains(&g)
                                    && (115..=150).contains(&b)
                            };
                            if seed { *seed_colors.entry([r,g,b]).or_default()+=1; }
                        }
                    }
                }
                let stable_seed_inks=seed_colors.values().filter(|&&n|n>=64).count();
                eprintln!("{name} {label}: {} authentic crop blocks, {stable_seed_inks} recurrent wheat pigments", crops.len());
                ensure!(stable_seed_inks>=5, "snow dust must vary on the actual wheat, not only the bare fields");
            }
            if frozen {
                ensure!(counts[0] > total/3 && counts[1] > total/100,
                    "actual final terrain did not retain the new winter drift palette");
                ensure!(counts[1] < total/2 && counts[3] < total/40,
                    "snow must dominate, not an exposed stubble grid");
                dark_straw[usize::from(hour!=12)] += counts[3];
            } else {
                ensure!(summer > total/5, "original clear field treatment changed");
                ensure!(counts[1]+counts[2]+counts[3] < total/100,
                    "winter-only pattern leaked into clear fields");
            }
            if let Some(path) = env::var_os("NORTHSTAR_R16_WINTER_FIELD_PROOF_DIR") {
                let path=PathBuf::from(path);
                fs::create_dir_all(&path)?;
                write_png(&path.join(format!("{name}-{label}.png")),pixels)?;
            }
        }
        ensure!(runtime.data().maps[name].blocks==blocks, "original field geometry changed");
    }
    ensure!(dark_straw.iter().all(|&n|n>0), "sparse exposed straw must be visible day and night");
    Ok(())
}
/// The native Cedar Approach drawing used to retain 4,035 clear-weather
/// cedar/stone/tread pixels, identically in winter. This uses the same
/// source compositor as the published Guide in four actual RTC conditions.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn cedar_approach_native_trail_respects_snow_without_freezing_waterfall() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnMaraisCedarApproach";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(25,12),"native Cedar Approach extent");
    let old_blocks=map.blocks.clone();
    let warps=map.events.warps.clone();
    for x in [12,13] {
        ensure!(warps.iter().any(|w| w.x==x&&w.y==4&&w.target_map=="MN_DEVILS_KETTLE"),"preserve native Kettle entrance lanes");
    }
    let collision=&runtime.data().tilesets[&map.attributes.tileset_name].collision;
    for y in 0..5 {
        for x in 4..9 {
            let expected=if x==6&&y>=2||x==7&&y==4 {"FLOOR"}else{"WALL"};
            let block=old_blocks[y*25+x];
            ensure!(collision[&format!("{block:02x}")].iter().all(|role|role==expected),"native guarded cliff/tread role");
        }
    }
    let section=Section{map:name.into(),x:0,y:0,width:50,height:24};
    let mut water_counts=[0usize;2];
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let clock=if hour==12 {"day"}else{"nite"};
        let tint=|ink:u32| {
            let [_,r,g,b]=ink.to_be_bytes();
            super::super::place_pixels::pigment([r,g,b],clock)
        };
        let summer=[0x9cc978,0x367e57,0xb2c675,0x618153,0xffedbd,0xe1d1ad,0xc6b897].map(tint);
        let winter=[0xdaeaf1,0x8ebdc7,0xe1eff5,0xa5c9d8,0xeaf5f9,0xd9e9f1,0xc4d9e4].map(tint);
        let water=[0xe2fcf4,0x5caed6,0x9cddec,0xc7edf2].map(tint);
        let count=|pal:&[[u8;3]]| (0..160).map(|y|
            (128..288).filter(|&x|pal.iter().any(|rgb|pixels.get_pixel(x,y).0[..3]==*rgb)).count()).sum::<usize>();
        let clear_count=count(&summer);
        let snow_count=count(&winter);
        let water_count=count(&water);
        eprintln!("{period}: native Cedar summer {clear_count}, snow {snow_count}, flowing water {water_count}");
        let i=usize::from(hour!=12);
        if frozen {
            ensure!(clear_count<100 && snow_count>3900,"clear cedar/tread palette remains on snowy cliff");
            ensure!(water_count==water_counts[i],"original blue/white waterfall changed in snow");
        } else {
            ensure!(clear_count>3900,"clear-weather Cedar artwork changed");
            ensure!(water_count>700,"native blue/white waterfall missing");
            water_counts[i]=water_count;
        }
        if let Some(path)=env::var_os("NORTHSTAR_CEDAR_WINTER_PROOF_DIR") {
            let path=PathBuf::from(path);
            fs::create_dir_all(&path)?;
            write_png(&path.join(format!("cedar-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==old_blocks,"changed native Cedar blocks");
    ensure!(runtime.data().maps[name].events.warps==warps,"changed native Kettle entrances");
    Ok(())
}

/// Exact current native city Guide: freeze only the two named standing
/// basins in all four image conditions; preserve the running Mississippi.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn minneapolis_native_ponds_render_ice_and_rod_holes_not_river() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let section=Section{map:"MnMinneapolis".into(),x:0,y:0,width:80,height:64};
    let map=&runtime.data().maps["MnMinneapolis"];
    ensure!((map.attributes.width,map.attributes.height)==(40,32),"native city extent");
    let old_blocks=map.blocks.clone();
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),
        ("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let ice=if hour==12 {[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]}
            else {[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]};
        let hole=if hour==12 {[34,113,178]} else {[26,55,98]};
        let count=|(x,y):(u32,u32),pal:&[[u8;3]]| (y*16..y*16+16).map(|v|
            (x*16..x*16+16).filter(|&u|pal.iter().any(|rgb|pixels.get_pixel(u,v).0[..3]==*rgb)).count()).sum::<usize>();
        for p in [(10,40),(23,60)] { // verified full water glyphs 0x14
            let n=count(p,&ice);
            eprintln!("{period} pond {p:?} ice pixels={n}");
            ensure!(if frozen {n>200}else{n<16},"pond surface inconsistent with actual climate");
        }
        for p in [(34,30),(34,8)] { // actual central river and its waterfall
            ensure!(count(p,&ice)<16,"flowing river or waterfall painted frozen");
        }
        if frozen {
            for p in [(5,36),(15,41),(23,58)] {
                ensure!(count(p,&[hole])>20,"visible blue fishing opening missing at {p:?}");
            }
        }
        if let Some(path)=env::var_os("NORTHSTAR_MINNEAPOLIS_POND_PROOF_DIR") {
            let path=PathBuf::from(path);
            fs::create_dir_all(&path)?;
            write_png(&path.join(format!("minneapolis-ponds-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps["MnMinneapolis"].blocks==old_blocks,"visual season changed native city geometry");
    Ok(())
}

/// Render selected views and their actual links, without creating release artifacts.
pub(super) fn review_views(root: &AssetRoot, runtime: &CrystalRuntime, dir: &Path, slugs: &[&str]) -> Result<()> {
    let out = dir.join("guide");
    fs::create_dir_all(&out)?;
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web-client/explorer/manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(input)?)?;
    extend_world(&mut manifest, runtime)?;
    let entries = manifest["maps"].as_array_mut().context("guide views")?;
    entries.retain(|v| v["id"].as_str().is_some_and(|id| slugs.contains(&id)));
    for &slug in slugs {
        // An isolated room render may target a different region from the
        // public guide. Resolve only the requested map in the loaded pack.
        if !entries.iter().any(|v| v["id"] == slug)
            && let Some(key) = slug.strip_prefix("room-")
            && let Some((map, room)) = runtime.data().maps.iter().find(|(name, _)| {
                name.replace('_', "-").eq_ignore_ascii_case(key)
            })
        {
            let width = room.attributes.width * 2;
            let height = room.attributes.height * 2;
            entries.push(json!({
                "id": slug, "name": map, "width": width, "height": height,
                "sections": [{"map": map, "x": 0, "y": 0, "width": width, "height": height}],
                "landmarks": [], "exits": [], "generatedRoom": true
            }));
        }
        let view = entries.iter_mut().find(|v| v["id"] == slug).with_context(|| format!("Guide view {slug}"))?;
        export_view(root, runtime, &out, slug, view)?;
        let navigation = json!({
            "name": view["name"], "sections": view["sections"],
            "exits": view["exits"], "landmarks": view["landmarks"],
        });
        fs::write(out.join(format!("{slug}-navigation.json")), serde_json::to_vec_pretty(&navigation)?)?;
        for hour in ["day", "night", "snow-day", "snow-night"].into_iter().filter(|hour| view[*hour].is_object()) {
            let terrain = view[hour]["file"].as_str().context("Guide terrain")?;
            let mut preview = image::open(out.join(terrain))?.to_rgba8();
            // A hidden encounter has an audit pose but no visible actor layer.
            let layer = &view["actors"][hour];
            if let Some(actors) = layer["file"].as_str() {
                let people = image::open(out.join(actors))?.to_rgba8();
                imageops::overlay(&mut preview, &people, 0, 0);
            } else {
                ensure!(layer["visible"] == 0, "missing visible actors for {slug}");
            }
            write_png(&out.join(format!("{slug}-preview-{hour}.png")), preview)?;
        }
    }
    let catalog = guide_catalog::fingerprint(runtime, &manifest)?;
    fs::write(out.join("review-catalog.json"), serde_json::to_vec(&json!({
        "views": manifest["maps"], "reviewCatalogSha256": catalog
    }))?)?;
    Ok(())
}

/// Augment authored outdoor composites with every runtime-linked room. The
/// generated entries are rebuilt from scratch rather than manually curated.
fn extend_world(manifest: &mut Value, runtime: &CrystalRuntime) -> Result<()> {
    route4_roadside_signs::project_guide_signs(manifest, runtime)?;
    let data = runtime.data();
    let entries = manifest["maps"].as_array_mut().context("maps")?;
    entries.retain(|m| m["generatedRoom"] != true);
    let mut views = BTreeMap::<String,(String,u64,u64)>::new();
    let mut included = BTreeSet::new();
    for view in entries.iter_mut() {
        let id = view["id"].as_str().context("view id")?.to_owned();
        if let Some(exits) = view["exits"].as_array_mut() {
            exits.retain(|e| e["generatedWarp"] != true);
        }
        for s in view["sections"].as_array_mut().context("sections")? {
            let name = s["map"].as_str().context("map")?.to_owned();
            // Layout owns the composite origin. Runtime overlays own the extent.
            let room = data.maps.get(&name).with_context(|| format!("missing map {name}"))?;
            s["width"] = json!(u32::from(room.attributes.width) * 2);
            s["height"] = json!(u32::from(room.attributes.height) * 2);
            included.insert(name.clone());
            ensure!(views.insert(name,(id.clone(),s["x"].as_u64().context("x")?,s["y"].as_u64().context("y")?)).is_none(), "map section appears in multiple views");
        }
    }
    included.extend(data.maps.keys().filter(|id|id.starts_with("Mn")).cloned());
    let mut pending:Vec<_> = included.iter().cloned().collect();
    // Follow authored static transitions; unresolved dynamic targets are kept
    // as explicit audit entries rather than invented destinations.
    while let Some(id) = pending.pop() {
        let room = data.maps.get(&id).context("runtime map")?;
        let targets = room.events.warps.iter().map(|w|w.target_map.as_str())
            .chain(room.attributes.connections.iter().map(|c|c.target_map.as_str()))
            .chain(room.script_map_commands.iter().filter_map(|w|w.target_map.as_deref()));
        for target in targets {
            let actual = data.maps.get_key_value(target).map(|(k,_)|k)
                .or_else(|| data.maps.iter().find(|(_,m)|m.attributes.map_constant.as_deref()==Some(target)).map(|(k,_)|k));
            if let Some(name)=actual {
                if included.insert(name.clone()) { pending.push(name.clone()); }
            } else {
                // Static destinations must resolve. A runtime-selected destination
                // is recorded separately instead of fabricating a room.
                ensure!(matches!(target, "LAST_MAP" | "MAP_NONE" | "0" | "MAP_DYNAMIC"), "unmapped transition from {id} to {target}");
            }
        }
    }
    for name in included {
        if views.contains_key(&name) { continue; }
        let room = &data.maps[&name];
        let id = format!("room-{}",name.to_ascii_lowercase().replace('_',"-"));
        ensure!(!entries.iter().any(|v|v["id"]==id),"duplicate generated view {id}");
        let width = room.attributes.width*2;
        let height = room.attributes.height*2;
        let mut title = String::new();
        let caption = match name.as_str() {
            "MnBoundaryVisitorCenter" => "BoundaryWatersVisitorCenter",
            _ => name.strip_prefix("Mn").unwrap_or(&name),
        };
        for ch in caption.chars() {
            if ch.is_ascii_uppercase() && !title.is_empty() {title.push(' ');}
            title.push(ch);
        }
        let title = match name.as_str() {
            "MnSuperiorIceCave1F" => "Superior Ice Cave 1F - Shelter",
            "MnSuperiorIceCaveB1F" => "Superior Ice Cave B1 - Blue Ice",
            "MnBoundaryWatersSurveyShelter" => "Cedar Tackle",
            "MnDuluthOreDeck" => "North Bell Deck",
            "MnDuluthOreBridge" => "North Bell Wheelhouse",
            "MnDuluthOreMess" => "North Bell Crew Mess",
            "MnDuluthOreHold" => "North Bell Ore Hold",
            "MnDuluthManorHall" => "Haunted Mansion Hall",
            "MnDuluthManorGallery" => "Haunted Mansion Gallery",
            "MnDuluthManorAttic" => "Haunted Mansion Attic",
            "MnR13CaveB1F" => "Cedar Shelter B1 · Aquifer",
            "MnR10CaveB1F" => "Taconite Gallery B1 · Signals",
            "MnR17CaveB1F" => "Granite Den B1 · Survey",
            "MnR17CaveB2F" => "Granite Den B2 · Frost Vault",
            "MnR20CaveB1F" => "Rainy Cleft B1 · Ice Lens",
            _ => match crystal_assets::organization_room_name(&name) {
                Some(alias) => alias,
                None => title.as_str(),
            },
        };
        entries.push(json!({"id":id,"generatedRoom":true,"name":title,"group":"Interiors and other rooms",
            "width":width,"height":height,"landmarks":[],"exits":[],
            "sections":[{"map":name,"x":0,"y":0,"width":width,"height":height}],
            "url":format!("/#maps?map={id}")}));
        views.insert(name,(id,0,0));
    }
    for view in entries.iter_mut() {
        let id = view["id"].as_str().context("view")?.to_owned();
        if matches!(id.as_str(), "room-mnsuperioricecave1f" | "room-mnsuperioricecaveb1f") {
            view["note"] = json!("Optional Split Rock discovery. The cliff opens only during snow or flurries; dry return remains open even when the weather clears.");
        }
        if id == "room-mnitascagatehouse" {
            view["note"] = json!("Walk west through either lane to Lake Itasca or east to Route 14 and Bemidji.");
        }
        if id == "room-mngrandmaraisshoregate" {
            view["note"] = json!("Walk west for the Devil’s Kettle steps and Route 12. The east door leads back toward Grand Marais.");
        }
        // Gate 5 has two distinct arrival squares. Publish the same numbered
        // warp targets the engine uses, so each pin focuses its own landing.
        let fair_gate = match id.as_str() {
            "st-paul" => Some(("MnStPaul", "MnStateFairgrounds", "north", "Fairgrounds")),
            "fairgrounds" => Some(("MnStateFairgrounds", "MnStPaul", "south", "St. Paul")),
            _ => None,
        };
        if let Some((source, target, direction, destination)) = fair_gate {
            let (to, left, top) = &views[target];
            let (_, x, y) = &views[source];
            let room = &data.maps[target];
            let exits = view["exits"].as_array_mut().context("Gate 5 exits")?;
            exits.retain(|e| e["to"] != to.as_str());
            for warp in &data.maps[source].events.warps {
                if room.attributes.map_constant.as_deref() != Some(warp.target_map_constant.as_str()) {
                    continue;
                }
                let index = usize::try_from(warp.target_warp_id)?
                    .checked_sub(1)
                    .context("Gate 5 destination is one-based")?;
                let landing = room.events.warps.get(index).context("Gate 5 landing")?;
                exits.push(json!({
                    "name":format!("Gate 5 · {destination}"), "dir":direction, "to":to,
                    "x":x + u64::from(warp.x), "y":y + u64::from(warp.y),
                    "toX":left + u64::from(landing.x), "toY":top + u64::from(landing.y)
                }));
            }
        }
        if id == "room-mnboundaryvisitorcenter" {
            let hall = &data.maps["MnBoundaryVisitorCenter"];
            let mut places = Vec::new();
            for actor in &hall.objects {
                let label = match actor.script.as_str() {
                    "MnBoundaryVisitorNurse" => "Free healing",
                    "MnBoundaryWelcome" => "Trail information",
                    "MnBoundaryVisitorClerk" => "Supplies",
                    _ => continue,
                };
                places.push(json!({"name":label,"x":actor.x,"y":actor.y + 1}));
            }
            for display in &hall.events.bg_events {
                let label = match display.script.as_str() {
                    "MnBoundaryLakeChart" => "Lake chart",
                    "MnBoundaryCanoeRack" => "Canoe rack",
                    _ => continue,
                };
                places.push(json!({"name":label,"x":display.x,"y":display.y}));
            }
            view["landmarks"] = json!(places);
            view["note"] = json!("The center lies just north of Ely. Follow the trail north to basecamp, or turn east at the fork for Grand Marais.");
        }
        if matches!(id.as_str(), "mankato" | "duluth") {
            let city = if id == "duluth" { "MnDuluth" } else { "MnMankato" };
            let landmarks = view["landmarks"].as_array_mut().context("city landmarks")?;
            // A full export discovers the homes and every reciprocal door below.
            // Use the installed entrances for public labels as well.
            for door in &data.maps[city].events.warps {
                let name = match door.target_map.as_str() {
                    "MN_DULUTH_ORE_DECK" => "North Bell ore ship",
                    "MN_DULUTH_MANOR_HALL" => "Haunted mansion",
                    "MN_MANKATO_PRAIRIE_LAB" => "Prairie greenhouse",
                    "MN_MANKATO_CAMPUS_HALL" => "Campus geology hall",
                    "MN_MANKATO_PRESS" => "Print shop",
                    "MN_MANKATO_BAKERY" => "Bakery",
                    "MN_MANKATO_BOAT_HOUSE" => "Canoe workshop",
                    _ => continue,
                };
                if !landmarks.iter().any(|pin| pin["name"] == name) {
                    landmarks.push(json!({"name":name, "x":door.x, "y":door.y}));
                }
            }
        }
        let mut doors = Vec::new();
        let mut controls = Vec::new();
        let mut subtitle = None;
        for section in view["sections"].as_array().context("sections")? {
            let name=section["map"].as_str().context("map")?;
            let (_,x,y)=&views[name];
            let room = &data.maps[name];
            match name {
                "MnDepotSorting" | "MnDepotExchange" | "MnDepotVault"
                | "MnDepotYard" | "MnDepotRings" | "MnDepotUplink"
                | "MnIceLineRoom" | "MnIceStudio" | "MnIceTransmitter" => {
                    subtitle = Some("St. Paul · Below Union Depot");
                }
                "MnBoundaryWatersSurveyShelter" => subtitle = Some("Boundary Waters"),
                "MnBoundaryLanding" => subtitle = Some("Boundary Waters · B1"),
                "MnBoundaryReservoir" => subtitle = Some("Boundary Waters · B2"),
                "MnBoundaryCrossing" => subtitle = Some("Boundary Waters · B3"),
                "MnBoundaryIntake" => subtitle = Some("Boundary Waters · B4"),
                _ => {}
            }
            for event in &room.events.bg_events {
                let label = match event.script.as_str() {
                    "MnRadioPanel" => "Line panel",
                    "MnRadioBreaker" => "Power breaker",
                    "MnRadioDirectory" => "Sorting directory",
                    "MnRadioAid" => "First aid",
                    "MnRadioVaultGate" => "Pass gate",
                    "MnRadioParcel" => "Parcel",
                    "MnRadioShunt" => "Yard switch",
                    "MnRadioStudioDoor" => "West stair notice",
                    "MnRadioLeft" => "Left switch",
                    "MnRadioMiddle" => "Middle switch",
                    "MnRadioRight" => "Right switch",
                    "MnRadioMaster" => "Master recorder",
                    "MnRadioMic" => "Microphone",
                    // The rack itself is already pinned by the stair warp.
                    "MN_BOUNDARY_SURVEY_SUPPLIES" => "Supply counter",
                    "MnCedarKit" => "First aid",
                    "MN_BOUNDARY_SURVEY_RECEIVER" => "Radio",
                    "MnBasinValve" => "Sluice valve",
                    "MnBasinFreightPlan" if event.y > 60 => "Landing entry plan",
                    "MnBasinFreightPlan" => "Freight plan",
                    "MnBasinCrates" => "Cargo crates",
                    "MnBasinWestGate" => "West gate",
                    // The two interlocks covering stairheads already have exit pins.
                    "MnBasinInterlock" if !room.events.warps.iter().any(|warp| {
                        warp.y / 2 == event.y / 2 && warp.x / 2 == event.x / 2
                    }) => "Interlock",
                    "MnBasinReservoirPlan" => "Reservoir entry plan",
                    "MnBasinSwitchNotice" => "Switch bay notice",
                    "MnBasinDamNotice" => "Dam notice",
                    "MnBasinDockNotice" => "Dock notice",
                    "MnBasinCut" => "East isolation (E CUT)",
                    "MnBasinStart" => "West start (W START)",
                    "MnBasinDrain" => "Reservoir drain",
                    "MnBasinWinch" => "Pontoon winch",
                    "MnBasinForkPlan" => "Channel plan",
                    "MnBasinFloatWest" => "West gauge",
                    "MnBasinFloatEast" => "East gauge",
                    "MnBasinWestNotice" => "West notice",
                    "MnBasinEastNotice" => "East notice",
                    "MnBasinWest" => "Brass wheel",
                    "MnBasinEast" => "Fish ladder",
                    "MnBasinKit" => "First aid kit",
                    // The map width in blocks is half the event grid width.
                    "MnBasinKeeperNote" if event.x < room.attributes.width => "Keeper’s note · West",
                    "MnBasinKeeperNote" => "Keeper’s note · East",
                    "MnBasinGap" => "Sunken walkway",
                    "MnBasinDiagram" => "Lock diagram",
                    "MnBasinReedbed" => "Reeds switch",
                    "MnBasinLake" => "Lake switch",
                    _ => continue,
                };
                if controls.iter().any(|pin: &Value| pin["name"] == label) {
                    continue;
                }
                controls.push(json!({
                    "name": label, "x": x + u64::from(event.x), "y": y + u64::from(event.y)
                }));
            }
            let target_view = |target: &str| views.get(target).or_else(|| data.maps.iter()
                .find(|(_,m)|m.attributes.map_constant.as_deref()==Some(target))
                .and_then(|(key,_)|views.get(key)));
            for warp in &room.events.warps {
                // Both Ely halls use floor anchors to receive arrivals.
                // Only doors and south carpets take a visitor out.
                if (matches!(name, "MnLeagueLobby" | "MnBoundaryVisitorCenter")
                    || (name == "MnR13C00R02" && warp.target_map_constant == "MN_BOUNDARY_VISITOR_CENTER")
                    || (name == "MnEly" && warp.target_map_constant == "MN_LEAGUE_LOBBY"))
                    && interior_life::collision(runtime, room, (warp.x as i16, warp.y as i16))
                        == Some("FLOOR")
                {
                    continue;
                }
                let target = target_view(&warp.target_map).or_else(|| target_view(&warp.target_map_constant));
                let Some((to,left,top))=target else {
                    ensure!(matches!(warp.target_map.as_str(), "LAST_MAP" | "MAP_NONE" | "0" | "MAP_DYNAMIC"),
                        "no view for door from {name} to {}", warp.target_map);
                    continue;
                };
                if *to==id { continue; }
                let mut door = json!({"dir":"gate","to":to,"x":x+u64::from(warp.x),"y":y+u64::from(warp.y),"generatedWarp":true});
                match guide_catalog::guide_warp(data, room, warp)? {
                    guide_catalog::GateWarp::Other => {}
                    guide_catalog::GateWarp::ArrivalOnly => continue,
                    guide_catalog::GateWarp::Exit { direction, landing, walk_trigger } => {
                        door["dir"] = json!(direction);
                        door["toX"] = json!(left + u64::try_from(landing.x)?);
                        door["toY"] = json!(top + u64::try_from(landing.y)?);
                        if let Some(index) = walk_trigger {
                            door["walkTrigger"] = json!(index);
                        }
                    }
                }
                // Multiple pads link the same floors. The target index
                // distinguishes the separate wings and their return pads.
                let label = match (name, warp.target_map_constant.as_str(), warp.target_warp_id) {
                    ("MnR11C00R02", "MN_SUPERIOR_ICE_CAVE_1F", _) => "Superior Ice Cave - snow or flurries only",
                    ("MnSuperiorIceCave1F", "MN_R11_C00R02", _) => "Always-open dry exit",
                    ("MnSuperiorIceCave1F", "MN_SUPERIOR_ICE_CAVE_B1F", _) => "Down to blue ice",
                    ("MnSuperiorIceCaveB1F", "MN_SUPERIOR_ICE_CAVE_1F", _) => "Up to shelter",
                    ("MnStPaulUnionDepot", "MN_DEPOT_SORTING", _) => "West stairs · After the alert",
                    ("MnDepotSorting", "MN_DEPOT_EXCHANGE", 4) => "A · West exchange",
                    ("MnDepotExchange", "MN_DEPOT_SORTING", 6) => "A · Sorting annex",
                    ("MnDepotSorting", "MN_DEPOT_VAULT", 6) => "B · East vault",
                    ("MnDepotVault", "MN_DEPOT_SORTING", 8) => "B · Sorting annex",
                    ("MnDepotSorting", "MN_DEPOT_EXCHANGE", 8) => "C · East exchange",
                    ("MnDepotExchange", "MN_DEPOT_SORTING", 10) => "C · Sorting floor",
                    ("MnDepotSorting", "MN_DEPOT_VAULT", 8) => "D · West vault",
                    ("MnDepotVault", "MN_DEPOT_SORTING", 12) => "D · Sorting floor",
                    ("MnDepotRings", "MN_DEPOT_UPLINK", _) => "East uplink",
                    ("MnDepotYard", "MN_DEPOT_UPLINK", _) => "West uplink",
                    ("MnBoundaryWaters", "MN_BOUNDARY_WATERS_SURVEY_SHELTER", _) => "Cedar Tackle",
                    ("MnBoundaryWatersSurveyShelter", "MN_BOUNDARY_LANDING", _) => "Paddle rack",
                    ("MnBoundaryLanding", "MN_BOUNDARY_WATERS_SURVEY_SHELTER", _) => "Cedar Tackle",
                    ("MnBoundaryLanding", "MN_BOUNDARY_RESERVOIR", 2) => "B2 · Reservoir",
                    ("MnBoundaryLanding", "MN_BOUNDARY_RESERVOIR", 4) => "B2 · Reservoir shortcut",
                    ("MnBoundaryReservoir", "MN_BOUNDARY_LANDING", 4) => "B1 · Landing",
                    ("MnBoundaryReservoir", "MN_BOUNDARY_LANDING", 6) => "B1 · Landing shortcut",
                    ("MnBoundaryLanding", "MN_BOUNDARY_CROSSING", _) => "B3 · Crossing",
                    ("MnBoundaryCrossing", "MN_BOUNDARY_LANDING", _) => "B1 · Landing",
                    ("MnBoundaryLanding", "MN_BOUNDARY_INTAKE", _) => "B4 · Intake",
                    ("MnBoundaryIntake", "MN_BOUNDARY_LANDING", _) => "B1 · Landing",
                    _ => "",
                };
                if name == "MnR11C00R02" && warp.target_map_constant == "MN_SUPERIOR_ICE_CAVE_1F" {
                    door["weatherCondition"] = json!("snowing");
                }
                if !label.is_empty() {
                    door["name"] = json!(label);
                }
                doors.push(door);
            }
            // Native map seams use an offset in metatiles; the displayed map
            // uses runtime tiles. Choose the midpoint of the overlapping lane.
            for edge in &room.attributes.connections {
                let (to,_,_) = target_view(&edge.target_map).with_context(|| format!("missing seam from {name} to {}", edge.target_map))?;
                if *to == id { continue; }
                let target = data.maps.get(&edge.target_map).or_else(||data.maps.values().find(|m|m.attributes.map_constant.as_deref()==Some(edge.target_map.as_str()))).context("seam map")?;
                let (width,height) = (i32::from(room.attributes.width)*2,i32::from(room.attributes.height)*2);
                let north_south = matches!(edge.direction.as_str(),"north"|"south");
                let source_len = if north_south {width} else {height};
                let target_len = i32::from(if north_south {target.attributes.width} else {target.attributes.height})*2;
                let first = (edge.offset*2).max(0);
                let last = (edge.offset*2+target_len-1).min(source_len-1);
                ensure!(first <= last, "non-overlapping seam from {name} to {}",edge.target_map);
                let lane = (first+last)/2;
                let (sx,sy) = match edge.direction.as_str() {
                    "north"=>(lane,0), "south"=>(lane,height-1), "west"=>(0,lane), "east"=>(width-1,lane),
                    _=>anyhow::bail!("unknown connection direction {}",edge.direction)
                };
                doors.push(json!({"dir":edge.direction,"to":to,"x":x+sx as u64,"y":y+sy as u64,"generatedWarp":true}));
            }
        }
        if let Some(text) = subtitle {
            view["subtitle"] = json!(text);
        }
        if !controls.is_empty() {
            view["landmarks"].as_array_mut().context("room controls")?.extend(controls);
        }
        let exits=view["exits"].as_array_mut().context("exits")?;
        for door in doors {
            // A boundary seam needs one pin. Directional doors have a separate
            // landing per lane, so only merge pins on the same trigger tile.
            let seam = door["dir"] != "gate" && door["toX"].is_null();
            if !exits.iter().any(|e| {
                e["to"] == door["to"] && ((seam && e["dir"] == door["dir"])
                    || (e["x"] == door["x"] && e["y"] == door["y"]))
            }) {
                exits.push(door);
            }
        }
    }
    // The old published manifest is the catalog template, not current art.
    // Project the actual walking lanes and sign locations from the installed maps.
    arrowhead_pins(runtime, entries, &views)?;
    league_services(runtime, entries, &views)?;
    stillroot_trail(runtime, entries, &views)?;
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK; catalog-only, no screenshot/export"]
fn arrowhead_guide_pins_follow_actual_widened_ports() -> Result<()> {
    let (_, runtime) = badge_trails::load();
    let input =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web-client/explorer/manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(input)?)?;
    extend_world(&mut manifest, &runtime)?;
    let views = manifest["maps"].as_array().context("Guide views")?;
    let pass = views
        .iter()
        .find(|v| v["id"] == "ely-shore-pass")
        .context("Ely pass view")?;
    assert_eq!(pass["sections"][0]["width"], 78);
    assert_eq!(pass["sections"][0]["height"], 76);
    for (from, to, dir, x, y, tx, ty) in [
        ("ely-shore-pass", "ely", "west", 0, 14, 39, 14),
        ("ely", "ely-shore-pass", "east", 39, 14, 0, 14),
        ("ely-shore-pass", "route-11", "east", 77, 10, 0, 126),
        ("route-11", "ely-shore-pass", "west", 0, 126, 77, 10),
        ("boundary-waters", "route-12", "east", 127, 24, 0, 28),
        ("route-12", "boundary-waters", "west", 0, 28, 127, 24),
        ("route-13", "route-12", "east", 127, 4, 0, 56),
        ("route-12", "route-13", "west", 0, 56, 127, 4),
    ] {
        let v = views
            .iter()
            .find(|v| v["id"] == from)
            .context("Guide seam view")?;
        let matches = v["exits"]
            .as_array()
            .context("exits")?
            .iter()
            .filter(|e| e["to"] == to && e["dir"] == dir)
            .collect::<Vec<_>>();
        assert_eq!(matches.len(), 1);
        let p = matches[0];
        assert_eq!(
            (
                p["x"].as_u64(),
                p["y"].as_u64(),
                p["toX"].as_u64(),
                p["toY"].as_u64()
            ),
            (Some(x), Some(y), Some(tx), Some(ty))
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ARROWHEAD_REVIEW"]
fn render_arrowhead() -> Result<()> {
    let (root, runtime) = badge_trails::load();
    let out = PathBuf::from(env::var("NORTHSTAR_ARROWHEAD_REVIEW")?);
    for (id, start, goals) in [
        (
            "MnElyShorePass",
            (0, 14),
            &[
                (77, 10),
                (77, 11),
                (6, 65),
                (9, 14),
                (9, 57),
                (20, 4),
                (66, 70),
            ][..],
        ),
        ("MnElyShorePass", (0, 15), &[(77, 10), (77, 11)]),
        (
            "MnBoundaryWaters",
            (63, 24),
            &[(127, 24), (127, 25), (114, 8)],
        ),
        (
            "MnR13C00R00",
            (63, 4),
            &[(127, 4), (127, 5), (92, 47), (93, 47), (70, 28)],
        ),
        (
            "MnR13C00R01",
            (50, 30),
            &[(92, 0), (93, 0), (88, 47), (89, 47), (120, 36)],
        ),
        ("MnR13C00R02", (56, 18), &[(88, 0), (89, 0), (118, 22)]),
    ] {
        check_arrowhead_walk(&runtime, id, start, goals)?;
    }
    review_views(
        &root,
        &runtime,
        &out,
        &["ely-shore-pass", "boundary-waters", "route-13"],
    )
}

// Compare the overview's lanes with actual directed, on-foot movement. This
// samples static terrain and starting positions without opening a game session.
fn check_arrowhead_walk(
    runtime: &CrystalRuntime,
    id: &str,
    start: (i16, i16),
    goals: &[(i16, i16)],
) -> Result<()> {
    use crystal_core::world::map::Direction;
    use crystal_core::world::movement::{
        PlayerMovementState, StepOptions, StepOutcome, attempt_step,
    };
    use std::collections::VecDeque;

    let data = runtime.data();
    let room = &data.maps[id];
    let map = data.overworld_map(id)?;
    let tiles = data.tileset_collision(&room.attributes.tileset_name)?;
    let occupied: BTreeSet<_> = room
        .objects
        .iter()
        .map(|o| (o.x as i16, o.y as i16))
        .collect();
    let mut distances = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    let options = StepOptions {
        force_step_after_turn: true,
        ..StepOptions::default()
    };
    while let Some((x, y)) = queue.pop_front() {
        for dir in [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ] {
            let mut player = PlayerMovementState::new(TilePosition::new(x, y));
            let StepOutcome::Moved { to, .. } =
                attempt_step(&mut player, dir, &map, &tiles, options)
            else {
                continue;
            };
            let dest = (to.x, to.y);
            if !(0..room.attributes.width as i16 * 2).contains(&to.x)
                || !(0..room.attributes.height as i16 * 2).contains(&to.y)
                || occupied.contains(&dest)
                || distances.contains_key(&dest)
            {
                continue;
            }
            distances.insert(dest, distances[&(x, y)] + 1);
            queue.push_back(dest);
        }
    }
    for visitor in &room.objects {
        if !matches!(
            visitor.script.as_str(),
            "MnPassSketcher"
                | "MnSlipPaddler"
                | "MnTorSurveyor"
                | "MnLongLakeWatcher"
                | "MnTwinPondsScout"
        ) {
            continue;
        }
        let x = i16::try_from(visitor.x)?;
        let y = i16::try_from(visitor.y)?;
        ensure!(
            [(x + 1, y), (x - 1, y), (x, y - 1), (x, y + 1)]
                .iter()
                .any(|tile| distances.contains_key(tile)),
            "{id} cannot walk up to {}",
            visitor.script
        );
    }
    for goal in goals {
        let steps = distances
            .get(goal)
            .with_context(|| format!("{id} disconnected {start:?} to {goal:?}"))?;
        eprintln!("{id} {start:?} to {goal:?}: {steps} dry steps");
        if id == "MnElyShorePass" && goal.0 == 77 {
            ensure!(*steps >= 140, "shortened pass");
        }
    }
    Ok(())
}

fn arrowhead_pins(
    runtime: &CrystalRuntime,
    entries: &mut [Value],
    views: &BTreeMap<String, (String, u64, u64)>,
) -> Result<()> {
    let data = runtime.data();
    if !data.maps.contains_key("MnElyShorePass") {
        return Ok(());
    }
    for (west, east) in [
        ("MnEly", "MnElyShorePass"),
        ("MnElyShorePass", "MnR11C00R02"),
        ("MnBoundaryWaters", "MnR12C00R00"),
        ("MnR13C00R00", "MnR12C00R01"),
    ] {
        let a = &data.maps[west];
        let b = &data.maps[east];
        let edge = a
            .attributes
            .connections
            .iter()
            .find(|c| c.target_map == east && c.direction == "east")
            .with_context(|| format!("missing east exit from {west}"))?;
        ensure!(
            b.attributes
                .connections
                .iter()
                .any(|c| c.target_map == west && c.direction == "west" && c.offset == -edge.offset),
            "missing reciprocal connection to {west}"
        );
        let x = i16::try_from(a.attributes.width * 2 - 1)?;
        let delta = i16::try_from(edge.offset * 2)?;
        let mut lanes = Vec::new();
        for y in 0..i16::try_from(a.attributes.height * 2)? {
            let ty = y - delta;
            if (0..i16::try_from(b.attributes.height * 2)?).contains(&ty)
                && interior_life::collision(runtime, a, (x, y)) == Some("FLOOR")
                && interior_life::collision(runtime, b, (0, ty)) == Some("FLOOR")
            {
                lanes.push((y, ty));
            }
        }
        ensure!(
            lanes.len() == 2 && lanes[1].0 == lanes[0].0 + 1,
            "expected two real walking lanes between {west} and {east}: {lanes:?}"
        );
        let (y, ty) = lanes[0];
        for (from, to, dir, at, landing) in [
            (west, east, "east", (x, y), (0, ty)),
            (east, west, "west", (0, ty), (x, y)),
        ] {
            let (id, left, top) = &views[from];
            let (target, tx, ty) = &views[to];
            let view = entries
                .iter_mut()
                .find(|v| v["id"] == id.as_str())
                .context("trail view")?;
            let exits = view["exits"].as_array_mut().context("trail exits")?;
            exits.retain(|e| !(e["dir"] == dir && e["to"] == target.as_str()));
            exits.push(json!({"dir":dir, "to":target,
                "x":left + u64::try_from(at.0)?, "y":top + u64::try_from(at.1)?,
                "toX":tx + u64::try_from(landing.0)?, "toY":ty + u64::try_from(landing.1)?}));
        }
    }

    for name in [
        "MnElyShorePass",
        "MnBoundaryWaters",
        "MnR13C00R00",
        "MnR13C00R01",
        "MnR13C00R02",
    ] {
        let (id, x, y) = &views[name];
        let view = entries
            .iter_mut()
            .find(|v| v["id"] == id.as_str())
            .context("trail view")?;
        if name == "MnElyShorePass" {
            view["subtitle"] = json!("From Ely to the North Shore");
        }
        let places = view["landmarks"]
            .as_array_mut()
            .context("trail landmarks")?;
        for sign in &data.maps[name].events.bg_events {
            let label = match sign.script.as_str() {
                "MnPassFork" => "West inlet trail",
                "MnPassGranite" => "Granite Point",
                "MnPassDivide" => "Two Lakes Fork",
                "MnPassEast" => "Split Rock trail",
                "MnIslandPortage" => "Island Portage",
                "MnIslandSlip" => "Canoe landing",
                "MnIslandEast" => "Gunflint trailhead",
                "MnTorEast" => "Wind Tor",
                "MnTorLoop" => "East Ridge",
                "MnTorGunflint" => "Gunflint spur",
                "MnLongLakePortage" => "Long Lake portage",
                "MnEastPondTrail" => "Twin Ponds",
                _ => continue,
            };
            places.retain(|pin| pin["name"] != label);
            places
                .push(json!({"name":label, "x":x + u64::from(sign.x), "y":y + u64::from(sign.y)}));
        }
    }
    Ok(())
}

// Both ends use scripts. Pin the actual trigger and landing rather than
// inventing a walkable door on the Route 8 approach.
fn stillroot_trail(
    runtime: &CrystalRuntime,
    entries: &mut [Value],
    views: &BTreeMap<String, (String, u64, u64)>,
) -> Result<()> {
    const ROUTE: &str = "MnR08C00R00";
    const GROVE: &str = "MnStillrootGrove";
    let data = runtime.data();
    if !data.maps.contains_key(GROVE) {
        return Ok(());
    }
    let champion = data.maps[ROUTE]
        .script_flag_commands
        .iter()
        .find(|c| {
            c.source_script == "MnStillrootTrail"
                && c.command == "checkevent"
                && c.flag_id == "EVENT_MN_LEAGUE_CHAMPION"
        })
        .context("Stillroot trail League gate")?;
    for (from, target, script, label) in [
        (ROUTE, GROVE, "MnStillrootTrail", "Birch thicket · After the League"),
        (GROVE, ROUTE, "MnStillrootExit", "Route 8 · Birch Bank"),
    ] {
        let room = &data.maps[from];
        let (id, left, top) = &views[from];
        let (to, dest_left, dest_top) = &views[target];
        let view = entries
            .iter_mut()
            .find(|v| v["id"] == id.as_str())
            .context("trail view")?;
        let constant = data.maps[target].attributes.map_constant.as_deref();
        let warp = room
            .script_map_commands
            .iter()
            .find(|c| {
                c.source_script == script
                    && matches!(c.command.as_str(), "warp" | "warpfacing")
                    && c.target_map.as_deref()
                        .is_some_and(|map| map == target || Some(map) == constant)
            })
            .context("Stillroot trail landing")?;
        let to_x = dest_left + u64::from(warp.x.context("trail landing x")?);
        let to_y = dest_top + u64::from(warp.y.context("trail landing y")?);
        if from == GROVE {
            view["requires"] = json!(champion.flag_id);
            view["postgame"] = json!(true);
            view["subtitle"] = json!("After the League · Route 8");
            view["note"] = json!(
                "Win the League in Ely, then slip between the saplings northeast of Birch Bank on \
                 Route 8. Inspect the log, footprint and moss. Follow the south trail back."
            );
            let clues = view["landmarks"].as_array_mut().context("grove clues")?;
            for event in &room.events.bg_events {
                let name = match event.script.as_str() {
                    "MnAncientClue0" => "Fallen timber",
                    "MnAncientClue1" => "Footprint",
                    "MnAncientClue2" => "Mossy stone",
                    _ => continue,
                };
                clues.push(json!({
                    "name": name, "x": left + u64::from(event.x), "y": top + u64::from(event.y)
                }));
            }
        }
        let interactions = room.events.bg_events.iter()
            .filter(|e| e.script == script)
            .map(|e| (e.x, e.y));
        let steps = room.events.coord_events.iter()
            .filter(|e| e.script_name == script)
            .map(|e| (e.x, e.y));
        let exits = view["exits"].as_array_mut().context("trail exits")?;
        let count = exits.len();
        for (x, y) in interactions.chain(steps) {
            let mut path = json!({
                "name": label, "dir": "path", "room": from, "script": script,
                "x": left + u64::from(x), "y": top + u64::from(y),
                "to": to, "toRoom": target, "toX": to_x, "toY": to_y
            });
            if from == ROUTE {
                path["requires"] = json!(champion.flag_id);
            }
            exits.push(path);
        }
        ensure!(exits.len() > count, "missing Stillroot trail trigger {script}");
    }
    Ok(())
}

// The registrar is a scripted handoff, not a walk-through warp. Read
// the destination and service positions from the same room as the camera.
fn league_services(
    runtime: &CrystalRuntime,
    entries: &mut [Value],
    views: &BTreeMap<String, (String, u64, u64)>,
) -> Result<()> {
    let data = runtime.data();
    let Some(room) = data.maps.get("MnLeagueLobby") else {
        return Ok(());
    };
    if !room.objects.iter().any(|o| o.script == "MnLeagueNurse") {
        return Ok(());
    }
    let (id, x, y) = &views["MnLeagueLobby"];
    let lobby = entries.iter_mut().find(|m| m["id"] == id.as_str()).context("League view")?;
    lobby["name"] = json!("Ely League Lobby");
    lobby["note"] = json!("Heal on the left and shop on the right. Register at the north doors or the desk beside them. Returning here ends your run.");
    let pc = room.events.bg_events.iter().find(|e| e.script == "MnLeaguePC").context("League PC")?;
    let mut places = vec![json!({"name": "PC", "x": x + u64::from(pc.x), "y": y + u64::from(pc.y)})];
    for actor in &room.objects {
        let label = match actor.script.as_str() {
            "MnLeagueNurse" => "Pokémon Center",
            "MnLeagueClerk" => "Poké Mart",
            "MnElyRegister" => "Elite Four registration",
            _ => continue,
        };
        let mut point = json!({"name": label, "x": x + u64::from(actor.x), "y": y + u64::from(actor.y) + 1});
        if actor.script != "MnElyRegister" {
            places.push(point);
            continue;
        }
        let gate = room.script_map_commands.iter()
            .find(|c| c.source_script == actor.script && c.command == "warpfacing")
            .context("League registration warp")?;
        let target = gate.target_map.as_deref().context("League chamber")?;
        let (to, left, top) = views.get(target).or_else(|| {
            data.maps.iter().find(|(_, m)| m.attributes.map_constant.as_deref() == Some(target))
                .and_then(|(key, _)| views.get(key))
        }).context("first chamber view")?;
        point["dir"] = json!("path");
        point["to"] = json!(to);
        point["toX"] = json!(left + u64::from(gate.x.context("chamber x")?));
        point["toY"] = json!(top + u64::from(gate.y.context("chamber y")?));
        let exits = lobby["exits"].as_array_mut().context("League exits")?;
        for door in room.events.bg_events.iter().filter(|e| e.script == actor.script) {
            let mut leaf = point.clone();
            leaf["name"] = json!("Elite Four doors");
            leaf["dir"] = json!("gate");
            leaf["generatedWarp"] = json!(true);
            leaf["x"] = json!(x + u64::from(door.x));
            leaf["y"] = json!(y + u64::from(door.y));
            exits.push(leaf);
        }
        exits.push(point);
    }
    lobby["landmarks"] = json!(places);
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
    fn render(&self, root: &AssetRoot, runtime: &CrystalRuntime, date: GameDate, hour: u8, layer: &mut actors::Layer) -> Result<RgbaImage> {
        let name = &self.map;
        let map = runtime.data().maps.get(name).context("missing map")?;
        let width = i32::from(map.attributes.width) * 2;
        let height = i32::from(map.attributes.height) * 2;
        ensure!(
            (width, height) == (self.width, self.height),
            "stale dimensions for {name}"
        );
        let mut canvas = RgbaImage::new((width * STEP) as u32, (height * STEP) as u32);
        // Fullscreen retains 58 Ã— 57 walk tiles. Take disjoint interiors of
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
                let (frame, x, y) = frame(root, runtime, name, at, date, hour,
                    (row == 0 && col == 0).then_some((self, &mut *layer)))?;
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

/// Enter through the gate when a field fixture needs an active expedition.
pub(super) fn field_fixture(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    name: &str,
    start: (i16, i16),
) -> Result<crate::bevy_shell::VisibleShellController> {
    Ok(if let Some(zone) = runtime
        .data()
        .safari_zone
        .as_ref()
        .filter(|zone| zone.maps.contains_key(name))
    {
        // The preserve requires an active expedition even for a stationary
        // snapshot. Use normal admission in this throwaway session.
        let gate = &zone.return_to;
        let mut c = interior_life::fixture_at_tile(
            root,
            runtime,
            &gate.map_name,
            (gate.tile.x, gate.tile.y),
        );
        crate::bevy_shell::preserve_preview::enter(&mut c.shell.shell, runtime, name, start)?;
        mark_runtime_snapshot_dirty(&mut c.shell);
        c
    } else {
        interior_life::fixture_at_tile(root, runtime, name, start)
    })
}

/// Snapshot map entry at the selected hour. A normal in-place clock tick
/// deliberately retains people who were already on camera.
pub(super) fn refresh_street_roster(c: &mut super::super::VisibleShellController) {
    let session = c.shell.shell.session_mut();
    let flags = session.state().flags.clone();
    let fresh = session.overworld().clone().with_event_flag_memory(&flags);
    *session.overworld_mut() = fresh;
    mark_runtime_snapshot_dirty(&mut c.shell);
}

fn guide_camera(world: &mut crystal_core::world::session::OverworldSession, tile: TilePosition) {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::world::{collision::sample_raw_collision, movement::MovementMode};
    world.player.tile = tile;
    if winter_water::seasonal_water_map(&world.map.name) {
        // A dry camera teleported over warm water is not a walking player.
        // Avoid triggering the native safe-thaw protection while exporting.
        let water = sample_raw_collision(&world.map, &world.tileset, tile)
            .is_some_and(|s| winter_water::seasonal_raw_at(&world.map.name, tile, s.permission));
        world.player.mode = if water && world.map.seasonal_water == Phase::Open {
            MovementMode::Surf
        } else {
            MovementMode::Normal
        };
    }
}

fn frame(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    name: &str,
    at: TilePosition,
    date: GameDate,
    hour: u8,
    actors: Option<(&Section, &mut actors::Layer)>,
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
                && !map.events.warps.iter().any(|w| (w.x as i16,w.y as i16)==p)
                && !map.events.coord_events.iter().any(|e| (e.x as i16,e.y as i16)==p)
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
        .or_else(|| (0..rows).flat_map(|y|(0..cols).map(move |x|(x,y)))
            .find(|&(x,y)| runtime.data().overworld_session(name, TilePosition::new(x,y),0).is_ok()))
        .with_context(|| format!("no camera anchor on {name}"))?;
    let mut fixture = field_fixture(root, runtime, name, start)?;
    // The read-only Guide shows the accessible winter lake, after the native
    // Surf badge unlocks ice walking. No flag is written to a player's save.
    if crystal_core::northstar::winter_water::seasonal_water_map(name) {
        let req = &runtime.data().field_moves.surf.badge;
        let state = fixture.shell.shell.session_mut().state_mut();
        let badges = if req.region.eq_ignore_ascii_case("kanto") {
            &mut state.badges.kanto
        } else {
            &mut state.badges.johto
        };
        if let Some(badge) = badges.get_mut(req.index) { *badge = true; }
    }
    fixture
        .shell
        .shell
        .update_clock_from_datetime(date, hour, 0, 0)?;
    {
        let world = fixture.shell.shell.session_mut().overworld_mut();
        if crystal_core::northstar::winter_water::seasonal_water_map(name) {
            let mut clock = TimeState::default();
            clock.update_server_datetime(date, hour, 0, 0);
            use crystal_core::northstar::winter_water::{self, Phase};
            world.map.seasonal_water = if winter_water::snow_cover(&clock) {
                Phase::Frozen
            } else {
                Phase::Open
            };
        }
        guide_camera(world, at);
    }
    if map.objects.iter().any(|actor| {
        actor.hram_y != -1 && (actor.script.starts_with("MN_NEIGHBOR_")
            || actor.script.starts_with("MN_RC_") || actor.script.starts_with("MN_W_"))
    }) {
        refresh_street_roster(&mut fixture);
    } else {
        mark_runtime_snapshot_dirty(&mut fixture.shell);
    }
    let mut app = menu_render_test_app(fixture.shell);
    // Export the complete 2D surface, including the edges of each crop.
    // A native 3D camera skips those offscreen roof and canopy overlays.
    #[cfg(feature = "voxel-view")]
    app.insert_resource(crystal_voxel_view::VoxelViewSettings {
        enabled: false,
        ..Default::default()
    });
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
    if let Some((section, layer)) = actors {
        layer.collect(section, &mut app, &map.objects)?;
    }
    Ok((base, origin(x), origin(y)))
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_entrances() -> Result<()> {
    use crate::bevy_shell::tests::interior_life::fixture_at_tile;
    use crystal_core::input::GameButton;
    let (root, runtime) = badge_trails::load();
    let data = runtime.data();
    ensure!(data.maps["MnDuluth"].events.warps.len() == 96);
    for pair in data.maps["MnDuluth"].events.warps[76..].chunks_exact(2) {
        let start = TilePosition::new(pair[1].x as i16, pair[1].y as i16);
        let mut c = fixture_at_tile(&root, &runtime, "MnDuluth", (start.x, start.y));
        for _ in 0..2 {
            c.press(GameButton::Up).expect("Duluth door input");
            c.wait_frames(24).expect("Duluth door input");
            if c.snapshot().expect("Duluth door state").overworld.map_name != "MnDuluth" {
                break;
            }
        }
        let s = c.snapshot().expect("Duluth door input");
        let name = &s.overworld.map_name;
        ensure!(
            name.starts_with("MnDuluth") && name != "MnDuluth",
            "no entry {start:?} {:?}",
            s.overworld.tile
        );
        let room = &data.maps[name];
        let mat = &room.events.warps[0];
        ensure!(
            s.overworld.tile == TilePosition::new(mat.x as i16, mat.y as i16),
            "entry {name} {:?}",
            s.overworld.tile
        );
        for (i, exit) in room.events.warps[..2].iter().enumerate() {
            if i == 1 {
                c = fixture_at_tile(&root, &runtime, name, (exit.x as i16, exit.y as i16));
            }
            for _ in 0..2 {
                c.press(GameButton::Down).expect("Duluth door input");
                c.wait_frames(24).expect("Duluth door input");
                if c.snapshot().expect("Duluth door state").overworld.map_name == "MnDuluth" {
                    break;
                }
            }
            let back = c.snapshot().expect("Duluth door input");
            ensure!(
                back.overworld.tile == start && back.overworld.map_name == "MnDuluth",
                "back {name} {i} {:?} {:?}",
                back.overworld.map_name,
                back.overworld.tile
            );
        }
        println!(
            "{name} Up to entry mat, Down on both carpets to {},{}",
            start.x, start.y
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ROOM_QUALITY_DIR"]
fn review_quality_interiors() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_ROOM_QUALITY_DIR")?);
    fs::create_dir_all(&out)?;
    let (root, runtime) = badge_trails::load();
    let plans:Vec<Value> = serde_json::from_str(include_str!("../../../../../planning/minnesota/revisions/1227-interior-quality/plans.json"))?;
    let data=runtime.data();
    let mut audit=Vec::new();
    for p in &plans {
        let id=p["id"].as_str().context("room ID")?;
        let m=&data.maps[id];
        let width=u16::try_from(p["width"].as_u64().context("room width")?)?;
        let old_width=u16::try_from(p["old_width"].as_u64().context("old width")?)?;
        let old_height=u16::try_from(p["old_height"].as_u64().context("old height")?)?; let height=u16::try_from(p["height"].as_u64().context("height")?)?;
        let old:Vec<u16>=serde_json::from_value(p["old"].clone())?;
        let blocks:Vec<u16>=serde_json::from_value(p["blocks"].clone())?;
        ensure!(m.blocks==blocks && m.attributes.width==width && m.attributes.height==height,"runtime room missing {id}");
        let tile_data=&data.tilesets[&m.attributes.tileset_name].collision;
        let collision=|x:u16,y:u16, map:&[u16],w:u16| -> Result<&str> {
            let b=map[(usize::from(y)/2*usize::from(w))+usize::from(x)/2];
            Ok(tile_data[&format!("{b:02x}")][usize::from(y%2*2+x%2)].as_str())
        };
        let mut retained=0;
        let mut opened=0;
        let mut free=BTreeSet::new();
        for y in 0..height*2 {
            for x in 0..width*2 {
                let c=collision(x,y,&blocks,width)?;
                if x<old_width*2 && y<old_height*2 {
                    let a=collision(x,y,&old,old_width)?;
                    if a=="FLOOR" { ensure!(c==a,"blocked old walk tile {id} {x},{y}"); retained+=1; }
                    if a!=c { ensure!(a=="WALL" && c=="FLOOR" && (x/2==old_width-1 || y/2==old_height-1));opened+=1; }
                }
                if c=="FLOOR" && !m.objects.iter().any(|a| a.x==x && a.y==y) { free.insert((x,y)); }
            }
        }
        let adjacent=|(x,y):(u16,u16)| [(x.wrapping_sub(1),y),(x+1,y),(x,y.wrapping_sub(1)),(x,y+1)];
        let mut visited=BTreeSet::new();
        let mut queue=Vec::new();
        for w in &m.events.warps {
            for at in adjacent((w.x,w.y)).into_iter().chain([(w.x,w.y)]) {
                if free.contains(&at) && visited.insert(at) { queue.push(at); }
            }
        }
        while let Some(t)=queue.pop() {
            for a in adjacent(t) {
                if free.contains(&a) && visited.insert(a) { queue.push(a); }
            }
        }
        let wing=free.iter().filter(|(x,y)| *x>=old_width*2 || *y>=old_height*2).count();
        ensure!(wing>0 && free.iter().filter(|(x,y)| *x>=old_width*2 || *y>=old_height*2).all(|t|visited.contains(t)),"unreachable new floor {id}");
        for (n,note) in p["notes"].as_array().context("notes")?.iter().enumerate() {
            let at: [u16;2] = serde_json::from_value(note["at"].clone())?;
            ensure!(visited.contains(&(at[0],at[1]+1)),"blocked readable display {id}");
            let label=format!("{id}InteriorDisplay{n}");
            ensure!(m.events.bg_events.iter().any(|b|[b.x,b.y]==at && b.script==label),"new display missing {id}");
            ensure!(m.script_text_bodies.contains_key(&format!("{label}Text")),"display dialogue not compiled {id}");
        }
        let interior=crystal_assets::timber_interiors::resolve(id,&m.attributes.tileset_name,usize::from(width),&blocks,&[])?.context("quality room art")?;
        ensure!(interior.cells.len()==usize::from(width*height)*4 && interior.cells.iter().enumerate().all(|(n,c)| (n%(usize::from(width)*2)<usize::from(old_width)*2 && n/(usize::from(width)*2)<usize::from(old_height)*2) || c.is_some()),"unpainted new room {id}");
        for cell in interior.cells.into_iter().flatten() { let _=cell.glyphs(); }
        audit.push(json!({"room":id,"oldHeight":old_height*2,"oldWidth":old_width*2,"width":width*2,"height":height*2,"preservedFloorTiles":retained,"openedWallTiles":opened,"reachableNewFloorTiles":wing,"warps":m.events.warps.len(),"actors":m.objects.len()}));
    }
    fs::write(out.join("runtime-architecture-audit.json"),serde_json::to_vec_pretty(&audit)?)?;
    let slugs=if let Ok(selected)=env::var("NORTHSTAR_ROOM_QUALITY_VIEWS") { selected.split(',').map(str::to_owned).collect::<Vec<_>>() } else {plans.iter().map(|p|format!("room-{}",p["id"].as_str().unwrap().to_ascii_lowercase())).collect()};
    review_views(&root,&runtime,&out,&slugs.iter().map(String::as_str).collect::<Vec<_>>())?;
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_LIGHTHOUSE_REVIEW_DIR"]
fn lighthouse_six_native_room_review() -> Result<()> {
    let (root, runtime) = badge_trails::load();
    let out = PathBuf::from(env::var("NORTHSTAR_LIGHTHOUSE_REVIEW_DIR")?);
    review_views(&root, &runtime, &out, &[
        "room-mngrandmaraislighthouse",
        "room-mngrandmaraislighthousequarters",
        "room-mngrandmaraislighthouselantern",
        "room-mnr11splitrocklighthouse",
        "room-mnr11splitrocklighthousequarters",
        "room-mnr11splitrocklighthouselantern",
    ])?;
    Ok(())
}
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK, disposable test save only"]
fn public_rooms_actual_exhibit_and_resident() -> Result<()> {
    let (root, runtime) = badge_trails::load();
    // Exercise both horizontal and vertical expansions through real player input.
    for (room, start, note, visitor, label) in [
        ("MnDuluthBoatClub1F", (8, 9), (16, 3), (22, 4), "Slip launches"),
        ("MnDuluthReadingHall2F", (3, 4), (2, 13), (10, 14), "Study room"),
    ] {
        let mut c = interior_life::fixture(&root, &runtime, room, start);
        interior_life::walk(&mut c, &runtime, (note.0, note.1 + 1));
        let text = interior_life::talk(&mut c, note);
        ensure!(text.contains(label) || text.contains(&format!("{room}InteriorDisplay0Text")), "{room}: {text}");
        let candidates = [(visitor.0,visitor.1 + 1),(visitor.0 - 1,visitor.1),(visitor.0 + 1,visitor.1),(visitor.0,visitor.1 - 1)];
        let m=&runtime.data().maps[room];
        let approach=*candidates.iter().find(|&&p| interior_life::collision(&runtime,m,p)==Some("FLOOR") && !m.objects.iter().any(|a| (a.x as i16,a.y as i16)==p)).context("resident approach")?;
        interior_life::walk(&mut c, &runtime, approach);
        let text = interior_life::talk(&mut c, visitor);
        ensure!(text.contains(&format!("{room}InteriorVisitorText")), "{room}: {text}");
        let mut c=super::r10_gallery::continue_save(root.clone(),runtime.clone(),&mut c);
        ensure!(c.snapshot()?.overworld.map_name==room && (c.snapshot()?.overworld.tile.x,c.snapshot()?.overworld.tile.y)==approach,"Continue failed for {room}");
        interior_life::walk(&mut c, &runtime, start);
    }
    Ok(())
}
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_MANOR_REVIEW_DIR"]
fn duluth_manor_native_room_review() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let out=PathBuf::from(env::var("NORTHSTAR_MANOR_REVIEW_DIR")?);
    review_views(&root,&runtime,&out,&[
        "room-mnduluthmanorhall","room-mnduluthmanorgallery","room-mnduluthmanorattic"
    ])?;
    Ok(())
}

/// Regression for the visible 2603 grass/Guide clipping defects. Fixtures only
/// place a stationary camera in the affected map, never advance the campaign.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ART_PROOF_DIR"]
fn regional_actor_occlusion_native_and_guide_review() -> Result<()> {
    use crate::bevy_shell::{VisibleObjectSprite, minnesota_grass_priority};
    use bevy::prelude::{Sprite, Transform, Visibility, With};
    let out = PathBuf::from(env::var("NORTHSTAR_ART_PROOF_DIR")?);
    fs::create_dir_all(&out)?;
    let (root, runtime) = badge_trails::load();
    let (green, snow) = preview_dates()?;
    for (name, slot, period, date, hour, grass) in [
        ("MnR01C00R00", 11usize, "day", green, 12, true),
        ("MnR01C00R00", 11, "snow-night", snow, 22, true),
        ("MnR10C00R00", 11, "day", green, 12, true),
        ("MnR20C01R00", 7, "day", green, 12, true),
        ("MnR16C01R00", 2, "day", green, 12, false),
    ] {
        let map = &runtime.data().maps[name];
        let object = &map.objects[slot - 1];
        let tile = TilePosition::new(object.x as i16, object.y as i16);
        let id = format!("{name}:object:{slot}");
        let slug = format!("{}-{slot}", name.to_lowercase());
        let section = Section { map: name.into(), x: 0, y: 0,
            width: i32::from(map.attributes.width) * 2,
            height: i32::from(map.attributes.height) * 2 };
        let mut layer = actors::Layer::new(section.width, section.height);
        let (terrain, ox, oy) = frame(&root, &runtime, name, tile, date, hour,
            Some((&section, &mut layer)))?;
        let info = layer.publish(&out, &slug, period)?;
        let stamp = info["sprites"].as_array().context("Guide sprites")?.iter()
            .find(|value| value["id"] == id).context("affected actor must be visible")?;
        let bounds: [u32;4] = serde_json::from_value(stamp["bounds"].clone())?;
        let facing = stamp["facing"].as_str().context("facing")?;
        let pose: [u32;4] = serde_json::from_value(stamp["frames"][facing][0].clone())?;
        let actors = image::open(out.join(info["file"].as_str().context("actor file")?))?.to_rgba8();
        let atlas = image::open(out.join(info["atlas"].as_str().context("pose file")?))?.to_rgba8();
        let count = |im: &RgbaImage, b: [u32;4]| imageops::crop_imm(im,b[0],b[1],b[2],b[3]).to_image().pixels().filter(|p| p[3] != 0).count();
        let visible = count(&actors,bounds);
        let complete = count(&atlas,pose);
        eprintln!("{id} {period} visible={visible}/{complete}");
        ensure!(visible * 100 >= complete * if grass { 75 } else { 90 }, "clipped actor {id}: {visible}/{complete}");
        let mut composite = terrain;
        imageops::overlay(&mut composite, &actors, -i64::from(ox), -i64::from(oy));
        let sx = (bounds[0] as i32 - ox - 32).max(0) as u32;
        let sy = (bounds[1] as i32 - oy - 32).max(0) as u32;
        write_png(&out.join(format!("{slug}-{period}-guide.png")),imageops::crop_imm(&composite,sx,sy,80.min(composite.width()-sx),80.min(composite.height()-sy)).to_image())?;
        let anchor = (1..=3).flat_map(|r| [(tile.x-r,tile.y),(tile.x+r,tile.y),(tile.x,tile.y-r),(tile.x,tile.y+r)])
            .find(|&p| interior_life::collision(&runtime,map,p)==Some("FLOOR") && !map.objects.iter().any(|o| (o.x as i16,o.y as i16)==p))
            .context("nearby camera floor")?;
        let mut fixture = field_fixture(&root,&runtime,name,anchor)?;
        fixture.shell.shell.update_clock_from_datetime(date,hour,0,0)?;
        mark_runtime_snapshot_dirty(&mut fixture.shell);
        let mut app = menu_render_test_app(fixture.shell);
        app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample { date,hour,minute:0,second:0 }));
        app.update(); app.update();
        let world = app.world_mut();
        if grass {
            let (image, position) = world.query::<(&VisibleObjectSprite,&Sprite,&Transform,&Visibility)>().iter(world)
                .find(|(a,_,_,v)| a.source_id.starts_with("mn_var_") && a.object_identifier == object.object_identifier && **v != Visibility::Hidden)
                .map(|(a,s,t,_)| { assert!(minnesota_grass_priority::regional_person(a,s)); (s.image.clone(),t.translation) })
                .context("native affected trainer")?;
            ensure!(world.query_filtered::<(&Sprite,&Transform),With<minnesota_grass_priority::ForegroundPiece>>().iter(world)
                .any(|(s,t)| s.image == image && (t.translation.x-position.x).abs() <= 32.0 && (t.translation.y-position.y).abs() <=32.0), "native renderer must restore head above blades: {id}");
        }
        let images = world.remove_resource::<Assets<Image>>().context("native assets")?;
        let lcd = super::pokemon_overworld_context_canvas_scaled(world,&images,4);
        lcd.save(out.join(format!("{slug}-{period}-lcd.png")))?;
    }
    // Native seasonal water snapshots from the actual Rainy river basin.
    // The thaw should have the same painted wave vocabulary as other lakes;
    // the snow view retains the native ice-crack artwork and fishing holes.
    for (period,date,hour) in [("day",green,12),("night",green,22),("snow-day",snow,12),("snow-night",snow,22)] {
        let (terrain,ox,oy) = frame(&root,&runtime,"MnRainyRiverIcefields",TilePosition::new(31,23),date,hour,None)?;
        let (sx,sy) = ((8*16-ox).max(0) as u32,(5*16-oy).max(0) as u32);
        write_png(&out.join(format!("rainy-{period}-native.png")),imageops::crop_imm(&terrain,sx,sy,700.min(terrain.width()-sx),620.min(terrain.height()-sy)).to_image())?;
    }
    Ok(())
}

/// The old International Falls preview put perennial bright-blue ski grooves
/// across the municipal lawn. Native block 7 is a normal FLOOR (not ICE).
/// The authentic winter artwork must only be visible with live snow cover;
/// all four source metatiles and walk permissions remain unchanged.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_ART_PROOF_DIR"]
fn international_falls_actual_ski_stripe_is_lawn_in_thaw_and_snow_in_winter() -> Result<()> {
    let out=PathBuf::from(env::var("NORTHSTAR_ART_PROOF_DIR")?);
    fs::create_dir_all(&out)?;
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    const MAP:&str="MnInternationalFalls";
    let map=&runtime.data().maps[MAP];
    assert_eq!(map.attributes.tileset_name,"mn_international_falls");
    let width=usize::from(map.attributes.width);
    for x in 11..15 {
        assert_eq!(map.blocks[7*width+x],7,"original authored ski stripe must survive");
        for yy in 14..=15 {
            for xx in (x*2)..(x*2+2) {
                assert_eq!(interior_life::collision(&runtime,map,(xx as i16,yy)),Some("FLOOR"));
            }
        }
    }
    let mut crops=Vec::new();
    for (period,date,hour) in [("day",green,12),("night",green,22),("snow-day",snow,12),("snow-night",snow,22)] {
        let (terrain,ox,oy)=frame(&root,&runtime,MAP,TilePosition::new(26,14),date,hour,None)?;
        let left=u32::try_from(22*16-ox)?;
        let top=u32::try_from(14*16-oy)?;
        ensure!(left+8*16<=terrain.width() && top+2*16<=terrain.height(),"complete authentic stripe crop");
        let crop=imageops::crop_imm(&terrain,left,top,8*16,2*16).to_image();
        assert!(crop.pixels().all(|p| p[3]>=254));
        let count=|pred:fn(u8,u8,u8)->bool| crop.pixels().filter(|p|pred(p[0],p[1],p[2])).count();
        let turf=count(|r,g,b| i16::from(g)-i16::from(r)>8 && i16::from(g)-i16::from(b)>8);
        let frost=count(|r,g,b| r>=145 && g>=165 && b>=170 && b>=r);
        eprintln!("{MAP} {period}: actual ski stripe turf={turf}, frost={frost}");
        if period=="day" { ensure!(turf>2048 && frost<128,"summer must show actual green lawn, not old ski ice"); }
        if period=="snow-day" { ensure!(frost>2048 && turf<128,"winter must retain pale snow and ski grooves"); }
        write_png(&out.join(format!("falls-ski-stripe-{period}.png")),crop.clone())?;
        let sx=left.saturating_sub(32);let sy=top.saturating_sub(32);
        write_png(&out.join(format!("falls-civic-{period}.png")),imageops::crop_imm(&terrain,sx,sy,192.min(terrain.width()-sx),96.min(terrain.height()-sy)).to_image())?;
        crops.push(crop);
    }
    assert_ne!(crops[0],crops[2],"day season must affect the actual source stripe");
    assert_ne!(crops[1],crops[3],"night season must affect the actual source stripe");
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_LIGHTHOUSE_REVIEW_DIR"]
fn split_rock_actual_fresnel_lens_exhibit_and_existing_stairs() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let out=PathBuf::from(env::var("NORTHSTAR_LIGHTHOUSE_REVIEW_DIR")?);
    fs::create_dir_all(&out)?;
    const QUARTERS:&str="MnR11SplitRockLighthouseQuarters";
    const LANTERN:&str="MnR11SplitRockLighthouseLantern";
    let map=&runtime.data().maps[LANTERN];
    assert!(map.events.bg_events.iter().any(|e|(e.x,e.y)==(7,7) && e.script=="MnR11SplitRockFresnelExhibit"));
    assert!(map.events.bg_events.iter().any(|e|(e.x,e.y)==(11,1) && e.script=="MnR11SplitRockLighthouseSignalPanel"));
    assert!(map.events.bg_events.iter().any(|e|(e.x,e.y)==(12,8) && e.script=="MnR11SplitRockLighthouseTelescope"));
    // Compiled map events keep the exact map constant in BOTH raw fields.
    // Prove the genuine indexed reciprocal stair through native collision
    // and the runtime resolver, not a comparison to the display map name.
    for (from,at,to,target,arrival,index) in [
        (LANTERN,(2,2),QUARTERS,"MN_R11_SPLIT_ROCK_LIGHTHOUSE_QUARTERS",(12,2),2),
        (QUARTERS,(12,2),LANTERN,"MN_R11_SPLIT_ROCK_LIGHTHOUSE_LANTERN",(2,2),1),
    ] {
        let mut world=runtime.data().overworld_session(from,
            crystal_core::world::map::TilePosition::new(at.0,at.1),0)?;
        world.player.facing=crystal_core::world::map::Direction::Up;
        let trigger=world.check_warp_checked()?.context("actual active lighthouse stair")?;
        assert_eq!(trigger.warp.target_map_constant,target);
        assert_eq!(trigger.warp.target_map,target);
        assert_eq!(trigger.warp.target_warp_id,index);
        let destination=runtime.data().resolve_warp_transition(&trigger)?.destination;
        assert_eq!(destination.map_name,to);
        assert_eq!((destination.tile.x,destination.tile.y),arrival);
    }
    for (x,y) in [(2,10),(3,11),(12,2),(13,3),(12,10),(13,11),(1,8),(14,7)] {
        assert_ne!(interior_life::collision(&runtime,map,(x,y)),Some("FLOOR"),"original blocked service fixtures");
    }
    for y in 4..8 {for x in 6..10 {
        assert_ne!(interior_life::collision(&runtime,map,(x,y)),Some("FLOOR"),"original blocked optic footprint");
    }}
    assert_eq!(interior_life::collision(&runtime,map,(7,8)),Some("FLOOR"));
    let mut c=interior_life::fixture(&root,&runtime,QUARTERS,(12,3));
    super::winona::enter_room(&mut c,crystal_core::input::GameButton::Up,LANTERN);
    interior_life::walk(&mut c,&runtime,(7,8));
    c=super::minneapolis::capture(c,"NORTHSTAR_LIGHTHOUSE_REVIEW_DIR","split-rock-fresnel-gallery")?;
    let before=c.shell.shell.session().state().flags.clone();
    super::northstar_ice_lair::talk(&mut c,crystal_core::input::GameButton::Up);
    super::northstar_ice_lair::page(&mut c,"MnR11SplitRockFresnelExhibitText");
    c=super::minneapolis::capture(c,"NORTHSTAR_LIGHTHOUSE_REVIEW_DIR","split-rock-fresnel-read")?;
    super::winona::cinematic_read(&mut c,"MnR11SplitRockFresnelExhibitText", &["FRESNEL OPTIC","thin beam.","clockwork"]);
    assert_eq!(c.shell.shell.session().state().flags,before,"optional optics display grants no flag or gate");
    interior_life::walk(&mut c,&runtime,(2,3));
    super::winona::enter_room(&mut c,crystal_core::input::GameButton::Up,QUARTERS);
    review_views(&root,&runtime,&out,&["room-mnr11splitrocklighthouselantern"])?;
    Ok(())
}

/// The genuine former shore has custom shell relief between old native
/// granite faces. Winter should not leave an orange stripe on each ridge.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn former_shores_native_shell_ridges_keep_winter_rock_and_warm_clues() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnFormerShores";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(18,14),"actual former shores");
    ensure!(map.attributes.tileset_name=="mn_prairie_headwaters","native strandlines bank");
    let original=map.blocks.clone();
    let bank=&runtime.data().tilesets[&map.attributes.tileset_name];
    let mounted=runtime.materialize_runtime_files()?;
    let layout=fs::read(mounted.runtime_assets().join("data/tilesets/mn_prairie_headwaters_metatiles.bin"))?;
    let mut rock=Vec::new();let mut shells=Vec::new();let mut water=Vec::new();
    let mask=include_str!("../../../../../planning/minnesota/discoveries/former-shores-v01/winter-strandlines.txt");
    for (y,row) in mask.lines().enumerate() { for (x,mark) in row.bytes().enumerate() {
        let block=original[y/4*18+x/4];
        let g=layout[block as usize*16+y%4*4+x%4];
        let role=&bank.collision[&format!("{block:02x}")][y%4/2*2+x%4/2];
        if mark==b'.' {if role=="WATER" {water.push((x as u32*8,y as u32*8));} continue;}
        let expected=match mark { b'['=>0x2b,b':'=>0x2c,b']'=>0x2d,b'>'=>0x3d,b'('=>0x4b,b'='=>0x4c,b')'=>0x4d,
            c @ b'a'..=b'm'=>0xc0+(c-b'a'),_=>unreachable!()};
        ensure!(g==expected && bank.palette_map[g as usize]&7==5,"exact native shell/stone donor at {x},{y}");
        ensure!(matches!(role.as_str(),"FLOOR"|"WALL"|"UP_WALL"|"TALL_GRASS"),"no water or new permissions");
        let pos=(x as u32*8,y as u32*8);
        rock.push(pos);
        if matches!(g,0xc1..=0xc4|0xc9..=0xcc) {shells.push(pos);}
    }}
    ensure!(rock.len()==208 && shells.len()==8 && !water.is_empty(),"exact 208 source glyphs including eight fossil relief glyphs");
    // Authored discovery warps store catalog constants in both target
    // fields before resolution, not their CamelCase room IDs. Check both
    // reciprocal native door anchors and their actual destination indices.
    let basin=&runtime.data().maps["MnInnerBasin"];
    ensure!(basin.attributes.map_constant.as_deref()==Some("MN_INNER_BASIN")
        && map.attributes.map_constant.as_deref()==Some("MN_FORMER_SHORES"),"original discovery room identity");
    let door=|warps:&[crystal_core::map::WarpEvent],at:(u16,u16),target:&str|{
        warps.iter().any(|w|(w.x,w.y)==at
            && w.target_map_constant==target && w.target_warp_id==2)
    };
    ensure!(door(&map.events.warps,(18,23),"MN_INNER_BASIN") && door(&map.events.warps,(18,24),"MN_FORMER_SHORES")
        && door(&basin.events.warps,(5,27),"MN_FORMER_SHORES") && door(&basin.events.warps,(4,27),"MN_INNER_BASIN"),"reviewed discovery passage and reciprocal arrival anchors");
    // The reviewed cave release translated the Inner Basin doorway +2,+2;
    // its actual published cave arrival is (4,27). Keep both exact index-2
    // destination anchors and reciprocal gate links, not merely a map-name match.
    ensure!(map.events.warps.iter().any(|w|w.index==2&&(w.x,w.y)==(18,24))
        && basin.events.warps.iter().any(|w|w.index==2&&(w.x,w.y)==(4,27)),"reviewed destination anchor indices");
    let section=Section{map:name.into(),x:0,y:0,width:36,height:28};
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let summer=if hour==12 {[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}
            else {[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let tint=|[r,g,b]:[u8;3]| if hour==12 {[r,g,b]}else{
            let [r,g,b]=[r,g,b].map(u16::from);
            [(r*9/20+6) as u8,(g*9/20+10) as u8,((b*12+r*3)/20+29) as u8]
        };
        let shell=[[250,238,210],[187,192,190],[135,149,155],[73,91,107]].map(tint);
        let cold=[[233,246,250],[205,222,230],[137,157,170],[82,104,125],
            [217,231,236],[173,188,198],[119,142,159],[73,91,108],
            [250,238,210],[187,192,190],[135,149,155],[73,91,107]].map(tint);
        let count=|coords:&[(u32,u32)],palette:&[[u8;3]]| -> usize {
            coords.iter().map(|&(x,y)|(y..y+8).map(|yy|(x..x+8).filter(|&xx|
                palette.iter().any(|rgb|pixels.get_pixel(xx,yy).0[..3]==*rgb)).count()).sum::<usize>()).sum()
        };
        let amber=count(&rock,&summer);let frost=count(&rock,&cold);let fossils=count(&shells,&shell);
        eprintln!("{period}: strandline native warm={amber}, frost={frost}, fossil={fossils}");
        if frozen {ensure!(amber<700 && frost>11500 && fossils>470,"winter stripe persists or shell relief lost");}
        else {ensure!(amber>12500 && fossils<16,"clear season source changed");}
        ensure!(count(&water,&shell)==0,"shell pigments leaked into real fishable swale");
        if let Some(path)=env::var_os("NORTHSTAR_FORMER_SHORE_PROOF_DIR") {
            let path=PathBuf::from(path);fs::create_dir_all(&path)?;
            write_png(&path.join(format!("former-shore-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==original,"winter palette changed native geometry");
    Ok(())
}

/// The two former machinery displays must now be real orchard/woodland
/// using their own existing fully blocked crown blocks, in all four clock
/// and seasonal combinations, not empty invisible collision or yard paint.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route2_restored_woods_show_native_crowns_without_changing_footprints() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR02C00R00";
    let map=&runtime.data().maps[name];
    ensure!((map.attributes.width,map.attributes.height)==(30,22),"native Prairie map extent");
    let original=map.blocks.clone();
    let plots=[
        (12,0,8,4,&[0x95u16,0x98,0x95,0x95,0x98,0x95,0x94,0x93][..]),
        (54,22,6,6,&[0x95u16,0x86,0x93,0x96,0x98,0x95,0x93,0x96,0x93][..]),
    ];
    for (x,y,w,h,blocks) in plots {
        for v in y..y+h {for u in x..x+w {
            let native=map.blocks[(v/2*30+u/2) as usize];
            ensure!(native==blocks[((v-y)/2*(w/2)+(u-x)/2) as usize],"native crown block changed {u},{v}");
            ensure!(interior_life::collision(&runtime,map,(u,v))==Some("WALL"),"restored woodland wall {u},{v}");
        }}
    }
    let section=Section{map:name.into(),x:0,y:0,width:60,height:44};
    for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);
        let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        for (x,y,w,h,_) in plots {
            let left=x as u32*16;let top=y as u32*16;let width=w as u32*16;let height=h as u32*16;
            let wood=imageops::crop_imm(&pixels,left,top,width,height).to_image();
            let total=wood.width()*wood.height();
            if hour==12 {
                let yard=wood.pixels().filter(|p|p.0[..3]==[231,191,115]).count();
                let vehicle=wood.pixels().filter(|p|p.0[..3]==[221,61,72]||p.0[..3]==[37,135,121]).count();
                let foliage=wood.pixels().filter(|p|{
                    let [r,g,b,_]=p.0.map(u16::from);
                    if frozen {b>r+8&&g>=r} else {g>r+12&&g>b+10}
                }).count();
                ensure!(yard<80 && vehicle<30,"former machinery overlay still visible");
                let percent=if frozen {55}else{25};
                ensure!(foliage>(total as usize)*percent/100,
                    "{period} restored crown did not visibly cover the blocked plot: {foliage}/{total}");
            }
            let unique=wood.pixels().map(|p|p.0).collect::<std::collections::HashSet<_>>();
            ensure!(unique.len()>=4,"{period} restored woods are blank");
        }
        if let Some(path)=env::var_os("NORTHSTAR_RESTORED_WOODS_PROOF_DIR") {
            let path=PathBuf::from(path);fs::create_dir_all(&path)?;
            write_png(&path.join(format!("route2-restored-woods-{period}.png")),pixels)?;
        }
    }
    ensure!(runtime.data().maps[name].blocks==original,"visual retirement changed map source geometry");
    Ok(())
}

/// Native post-family receipt in every outdoor bank alias on the real
/// installed pack. The legacy brown backing must disappear during snow;
/// neither the timber art nor bridge rails receive a new collision role.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_round_boundary_posts_keep_wood_and_use_real_snow_backing() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let banks=[("MnR02C00R00","mn_prairie_kanto",0x0e,0x55,true),
        ("MnR03C00R01","mn_headwaters",0x20,0x30,true),
        ("MnR03C00R00","mn_outdoor_headwaters_stairs",0x20,0x30,true),
        ("MnR06C00R01","mn_headwaters",0x20,0x30,true),
        ("MnR07C00R00","mn_outdoor_headwaters_stairs",0x20,0x30,true),
        ("MnR07C00R01","mn_headwaters",0x20,0x30,true),
        ("MnStPaul","kanto_glacier_rail",0x0e,0x55,false),
        ("MnR14C00R00","mn_itasca_thaw",0x20,0x30,false),
        ("MnR20C00R00","mn_winter_tamarack",0x20,0x30,false),
        ("MnR20C01R00","mn_tamarack_thaw",0x20,0x30,false),
        ("MnR09C00R00","mn_winter_iron_range",0x20,0x30,false),
        ("MnR16C01R00","mn_prairie_headwaters",0x20,0x30,true)];
    let top=[0,0,0,0,24,24,36,36,66,66,102,102,122,94,114,78];
    let bottom=[114,78,114,78,114,78,114,78,114,78,52,110,24,60,0,24];
    let mut roles=std::collections::BTreeSet::new();
    for (name,bank_id,a,b,legacy) in banks {
        let map=&runtime.data().maps[name];
        ensure!(map.attributes.tileset_name==bank_id,"actual source bank {name}");
        let original=map.blocks.clone();let bank=&runtime.data().tilesets[bank_id];
        let layout=runtime.runtime_file(&format!("data/tilesets/{bank_id}_metatiles.bin")).context("native post recipes")?;
        let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank_id}.2bpp")).context("native post pixels")?;
        for (glyph,indices) in [(a,top),(b,bottom)] {
            let slot=if bank.palette_map[glyph]&8==0 {glyph}else{(glyph&127)+gfx.len()/32};
            ensure!(bank.palette_map[glyph]&7==5 && gfx.get(slot*16..slot*16+16)==Some(indices.as_slice()),"exact native round post ink {bank_id}");
        }
        let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let mut posts=Vec::new();let mut rails=0;
        for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let upper=block as usize*16+(y%4/2)*8+x%4;
            if layout[upper]!=a as u8 || layout[upper+4]!=b as u8 {continue;}
            let role=&bank.collision[&format!("{block:02x}")][y%4/2*2+x%4/2];
            roles.insert(role.clone());
            if role=="WALL" {posts.push((x as u32*8,y as u32*8));}
            else if role=="BRIDGE_EW_RAIL" {rails+=1;}
        }}
        ensure!(!posts.is_empty(),"actual native wall posts {bank_id}");
        if bank_id=="kanto_glacier_rail" {ensure!(rails>0,"existing bridge rail alias must remain excluded");}
        // The other five banks already have effective detailed winter
        // drawing ownership (native mask differs from this stock source).
        // Inspect actual original source in all nine banks, then every
        // confirmed legacy-output map in each real weather/clock phase.
        if !legacy {continue;}
        let section=Section{map:name.into(),x:0,y:0,width:(w*2) as i32,height:(h*2) as i32};
        let mut baseline_wood=[0usize;2];
        for (phase,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);
            let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let warm=if hour==12 {[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}
                else {[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
            let back=if bank_id=="mn_prairie_headwaters" {[236,247,254]}else{[221,235,245]};
            let [r,g,b]=back.map(u16::from);
            let snow_back=if hour==12 {back}else{[(r*9/20+6) as u8,(g*9/20+10) as u8,((b*12+r*3)/20+29) as u8]};
            let count=|palette:&[[u8;3]]| -> usize {posts.iter().map(|&(x,y)|
                (y..y+8).map(|yy|(x..x+8).filter(|&xx|palette.iter().any(|rgb|pixels.get_pixel(xx,yy).0[..3]==*rgb)).count()).sum::<usize>()).sum()};
            let wood=count(&warm[1..]);let legacy_back=count(&warm[..1]);let new_back=count(&[snow_back]);
            let i=usize::from(hour==22);
            if !frozen {baseline_wood[i]=wood;ensure!(legacy_back>posts.len()*20,"clear backing changed {name}");}
            else {
                ensure!(new_back>posts.len()*20,"legacy round post backing persisted {name}");
                ensure!(wood.abs_diff(baseline_wood[i])<=posts.len()*3,"authentic post wood changed {name}");
            }
            eprintln!("{bank_id} {phase} glyphs={} wood={wood} original_back={legacy_back} snow_back={new_back}",posts.len());
            if let Some(path)=env::var_os("NORTHSTAR_WOOD_POST_PROOF_DIR") {
                let path=PathBuf::from(path);fs::create_dir_all(&path)?;
                write_png(&path.join(format!("{name}-{phase}.png")),pixels)?;
            }
        }
        ensure!(runtime.data().maps[name].blocks==original,"native post geometry changed");
    }
    ensure!(roles.contains("WALL") && roles.contains("BRIDGE_EW_RAIL"),"real role contrast");
    Ok(())
}

/// Genuine city floor cells accumulate powder near real blocked curbs only.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn twin_cities_native_plowed_streets_accumulate_snow_only_near_real_curbs() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,bank,powder) in [("MnMinneapolis","mn_minneapolis_city",[236_u8,247,252]),
        ("MnStPaul","kanto_glacier_rail",[226_u8,237,243])] {
        let map=&runtime.data().maps[name];assert_eq!(map.attributes.tileset_name,bank);
        let original=map.blocks.clone();let (w,h)=(i16::try_from(map.attributes.width*2)?,i16::try_from(map.attributes.height*2)?);
        let mut edges=Vec::new();let mut doors=Vec::new();
        for y in 0..h {for x in 0..w {
            if interior_life::collision(&runtime,map,(x,y))!=Some("FLOOR") {continue;}
            let roles=[(x-1,y),(x+1,y),(x,y-1),(x,y+1)].map(|p|interior_life::collision(&runtime,map,p));
            if roles.contains(&Some("DOOR")){doors.push((x,y));continue;}
            let sides=roles.map(|r|matches!(r,Some("WALL"|"UP_WALL"|"DOWN_WALL")));
            if sides.iter().any(|&on|on) {edges.push((x,y,sides));}
        }}
        ensure!(edges.len()>100 && !doors.is_empty(),"actual curb and door geometry");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(w),height:i32::from(h)};
        for (phase,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let [r,g,b]=powder.map(u16::from);let ink=if hour==12 {powder}else{[(r*9/20+6) as u8,(g*9/20+10) as u8,((b*12+r*3)/20+29) as u8]};
            let mut snow_edge=0usize;let mut snow_core=0usize;let mut exposed_core=0usize;
            for &(x,y,sides) in &edges {for v in 0_u32..16 {for u in 0_u32..16 {
                let nearest=[u,15-u,v,15-v].into_iter().zip(sides).filter_map(|(d,on)|on.then_some(d)).min().unwrap();
                let pixel=pixels.get_pixel(x as u32*16+u,y as u32*16+v).0;
                if nearest<=5 && pixel[..3]==ink {snow_edge+=1;}
                if nearest>=6 {if pixel[..3]==ink {snow_core+=1;}else{exposed_core+=1;}}
            }}}
            let door_snow=doors.iter().map(|&(x,y)| (0..16).map(|v|(0..16).filter(|&u|
                pixels.get_pixel(x as u32*16+u,y as u32*16+v).0[..3]==ink).count()).sum::<usize>()).sum::<usize>();
            eprintln!("{name} {phase}: curb powder={snow_edge}, core highlights={snow_core}, clear core={exposed_core}, door powder={door_snow}");
            if frozen {
                ensure!(snow_edge>1500 && exposed_core>10000,"real urban edge snow and traveled core missing");
                ensure!(snow_edge>snow_core*2,"powder covered existing plowed street cores");
                ensure!(door_snow<200,"snow repaint crossed real door landings");
            } else {ensure!(snow_edge<100,"clear weather received new curb snow");}
            if let Some(path)=env::var_os("NORTHSTAR_CITY_PLOW_PROOF_DIR") {
                let path=PathBuf::from(path);fs::create_dir_all(&path)?;write_png(&path.join(format!("{name}-{phase}.png")),pixels)?;
            }
        }
        ensure!(runtime.data().maps[name].blocks==original,"city art changed terrain blocks");
    }
    Ok(())
}

/// The largest original repeated snow meadow glyph receives coherent floor
/// drift phases across real native towns; tall-grass and road roles retain
/// their original renderer and the source atlas/collision stay unmodified.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_snow_meadow_drift_keeps_original_floor_and_encounter_roles() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    // Each geographic material is checked using a real landmark where the
    // verified prior actual Guide showed a high-frequency legacy snow floor.
    let examples=[("MnStCloud",[[236,247,254],[249,253,255],[219,234,245],[199,222,239]]),
        ("MnBrainerd",[[236,247,254],[248,252,255],[212,232,244],[184,210,231]]),
        ("MnDuluth",[[236,247,254],[245,251,254],[211,230,241],[177,201,221]]),
        ("MnMankato",[[236,247,254],[251,253,252],[220,232,237],[195,210,219]])];
    for (name,colors) in examples {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let bank=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native lawn recipe")?;
        ensure!(layout.get(32..48)==Some(&[5;16]) && bank.palette_map[5]&7==2,"original neutral meadow donor {name}");
        let mut floor=Vec::new();let mut grass=Vec::new();let mut roads=Vec::new();
        for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let glyph=layout[block as usize*16+y%4*4+x%4];
            let role=bank.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();
            let pos=(x as u32*8,y as u32*8);
            match (glyph,role){(5,"FLOOR")=>floor.push(pos),(5,"TALL_GRASS")=>grass.push(pos),(6,"FLOOR")=>roads.push(pos),_=>{}}
        }}
        ensure!(floor.len()>300 && !roads.is_empty(),"actual meadow and native walking path {name}");
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for (phase,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let tint=|c:[u8;3]|if hour==12 {c}else {let [r,g,b]=c.map(u16::from);[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};let palette=colors.map(tint);
            let mut painted=0usize;let mut variants=std::collections::BTreeSet::new();let mut novel=0usize;
            for &(x,y) in &floor {
                let patch:Vec<[u8;3]>=(y..y+8).flat_map(|v|(x..x+8).map(|u| {let a=pixels.get_pixel(u,v).0;[a[0],a[1],a[2]]}).collect::<Vec<_>>()).collect();
                let count=patch.iter().filter(|c|palette[1..].contains(c)).count();
                if count>0 && patch.iter().all(|c|palette.contains(c)) {painted+=1;novel+=count;variants.insert(patch);}
            }
            let protected=|coords:&[(u32,u32)]|->usize{coords.iter().map(|&(x,y)|(y..y+8).map(|v|(x..x+8).filter(|&u|palette[1..].iter().any(|rgb|pixels.get_pixel(u,v).0[..3]==*rgb)).count()).sum::<usize>()).sum()};
            eprintln!("{name} {phase}: authentic meadow glyphs={painted}, new drift pixels={novel}, distinct composed motifs={}, protected grass={}, protected path={}",variants.len(),protected(&grass),protected(&roads));
            if frozen {ensure!(painted>100 && novel>1000 && variants.len()>30,"native floor remained the old repeated meadow glyph {name}");
                ensure!(protected(&grass)<64 && protected(&roads)<64,"snow artist crossed actual tall-grass or road role");}
            else {ensure!(painted<16,"clear season accidentally received new drift palette");}
            if let Some(path)=env::var_os("NORTHSTAR_SNOW_MEADOW_PROOF_DIR") {let path=PathBuf::from(path);fs::create_dir_all(&path)?;write_png(&path.join(format!("{name}-{phase}.png")),pixels)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"snow meadow changed native terrain/encounter roles");
    }
    Ok(())
}

/// Deep native winter atlas phases are authenticated in all 19 actual
/// banks. The real northern floor gets continuous snow while the original
/// tree-foot shadow, encounter grass and walking-path art retain ownership.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_private_winter_meadow_varies_on_open_floor_not_deep_edges_or_grass() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let recipe=[0xe0,0xe1,0xe0,0xe0,0xe1,0xe0,0xe1,0xe1,0xe0,0xe1,0xe1,0xe1,0xe2,0xe1,0xe1,0xe0];
    let aliases=[("mn_headwaters_thaw",0x87),("mn_iron_descent_thaw",0x87),("mn_itasca_thaw",0x87),("mn_tamarack_thaw",0x87),
        ("mn_outdoor_winter_stairs",0x83),("mn_winter_north_shore",0x83),("mn_winter_bemidji",2),("mn_winter_bemidji_northwoods",2),
        ("mn_winter_grand_rapids",2),("mn_winter_headwaters",2),("mn_winter_headwaters_stairs",2),("mn_winter_iron_descent",2),
        ("mn_winter_iron_range",2),("mn_winter_itasca_trail",2),("mn_winter_tamarack",2),("mn_winter_border_pines",1),
        ("mn_winter_border_pines_south",1),("mn_winter_gunflint",0x3c),("mn_winter_outdoor",0x3c)];
    for (bank,b) in aliases {
        let ts=&runtime.data().tilesets[bank];let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("actual private meadow bank")?;
        ensure!(ts.palette_map.get(224..227)==Some(&[11,11,11]) && (layout.get(b*16..b*16+16)==Some(recipe.as_slice())
            || (bank=="mn_winter_border_pines" && layout.get(0x3c*16..0x3d*16)==Some(recipe.as_slice()))),"exact private source alias {bank}");
    }
    let pine=[[236,247,254],[248,252,255],[224,239,249],[210,228,242]];
    let shore=[[236,247,254],[245,251,254],[223,238,247],[206,224,237]];
    for (name,colors) in [("MnR09C00R00",pine),("MnR12C00R00",shore),("MnR17C00R00",pine),("MnRainyRiverIcefields",pine)] {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("actual snow layout")?;
        let mut floor=Vec::new();let mut grass=Vec::new();
        for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let g=layout[block as usize*16+y%4*4+x%4];
            if !matches!(g,0xe0..=0xe2) {continue;}
            let role=ts.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();
            let pos=(x as u32*8,y as u32*8);if role=="FLOOR" {floor.push(pos);}else if role=="TALL_GRASS" {grass.push(pos);}
        }}
        ensure!(floor.len()>200,"native private floor {name}");
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for (phase,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let tint=|c:[u8;3]|if hour==12 {c}else {let [r,g,b]=c.map(u16::from);[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};let palette=colors.map(tint);
            let mut variants=std::collections::BTreeSet::new();let mut transformed=0usize;
            let patch=|x:u32,y:u32|->Vec<[u8;3]>{(y..y+8).flat_map(|v|(x..x+8).map(|u|{let p=pixels.get_pixel(u,v).0;[p[0],p[1],p[2]]}).collect::<Vec<_>>()).collect()};
            for &(x,y) in &floor {
                let art=patch(x,y);if art.iter().all(|c|palette.contains(c)) && art.iter().any(|c|palette[1..].contains(c)) {transformed+=1;variants.insert(art);}
            }
            let deep=floor.iter().map(|&(x,y)|patch(x,y).into_iter().filter(|&c|c==tint([181,210,233])).count()).sum::<usize>();
            let protected=grass.iter().map(|&(x,y)|patch(x,y).into_iter().filter(|c|palette[1..].contains(c)).count()).sum::<usize>();
            eprintln!("{name} {phase}: private meadow variants={} transformed={transformed}, original deep edge={deep}, protected grass={protected}",variants.len());
            if frozen {ensure!(transformed>80 && variants.len()>20,"native private winter floor stayed flat {name}");ensure!(deep>20,"original deep tree-foot shadow lost {name}");ensure!(protected<64,"snow meadow crossed encounter role");}
            else {ensure!(transformed<16,"clear season received private meadow drift");}
            if let Some(path)=env::var_os("NORTHSTAR_PRIVATE_SNOW_PROOF_DIR") {let path=PathBuf::from(path);fs::create_dir_all(&path)?;write_png(&path.join(format!("{name}-{phase}.png")),pixels)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native private snow artist changed terrain");
    }
    Ok(())
}

/// Four genuine northern environments use the original meadow/encounter
/// topology, but source-space index drawings vary by geography and clock.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn northern_floor_native_moss_litter_lichen_sedge_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    for (name,id) in [("MnR09C00R00",0x02),("MnR12C00R00",0x3c),("MnR17C00R00",0x3c),("MnR20C01R00",0x87)] {
        let m=&runtime.data().maps[name];
        let before=m.blocks.clone();
        let width=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        ensure!(roles[&format!("{id:02x}")].iter().map(String::as_str).eq(["FLOOR";4]),"preserve the actual northern meadow collision");
        let fields:Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|(b==id).then_some(((i%width*32)as u32,(i/width*32)as u32))).collect();
        ensure!(fields.len()>=12,"source meadow absent in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);
            let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let time=if hour==12 {"day"}else{"nite"};
            let mut expected=0usize;let mut total=0usize;let mut feature=0usize;let mut feature_match=0usize;
            for &(left,top) in &fields {
                // Well inside every authentic full-FLOOR block, not the old
                // donor transition at its edges or another layer's silhouette.
                for y in top+8..top+24 {for x in left+8..left+24 {
                    let color=&pixels.get_pixel(x,y).0[..3];
                    let ink=minnesota_field_ink::northern_floor_proof_colors(name,x as i32,y as i32,time).context("native meadow proof colors")?;
                    let matched=ink.iter().any(|p|p.as_slice()==color);
                    total+=1;expected+=usize::from(matched);
                    // Authored non-base ink is essential; a plain tint or an
                    // unchanged repeating donor cannot pass on flat pixels.
                    let base=if hour==12 {[[165,222,115],[177,230,139]]} else {[[80,109,122],[85,113,138]]};
                    if !ink.iter().any(|p|base.contains(p)) {feature+=1;feature_match+=usize::from(matched);}
                }}
            }
            eprintln!("{name} {period}: {expected}/{total} exact native source-space inks; features {feature_match}/{feature}");
            if frozen {ensure!(expected<total/8,"clear-only northern texture leaked into snow");}
            else {ensure!(expected>total*3/4 && feature>total/100 && feature_match>feature/2,"source-space texture missing in actual final map");}
            if let Some(dir)=env::var_os("NORTHSTAR_NORTHERN_FLOOR_PROOF_DIR") {
                let path=PathBuf::from(dir);fs::create_dir_all(&path)?;
                write_png(&path.join(format!("{name}-{period}.png")),pixels)?;
            }
        }
        assert_eq!(runtime.data().maps[name].blocks,before);
    }
    Ok(())
}

/// Private northern lawn donors include full ground and mixed dry quadrants;
/// none may spill into encounter grass, walls or the winter art.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn private_meadow_native_new_floor_and_mixed_verges_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let meadow=[0xe0,0xe1,0xe0,0xe0,0xe1,0xe0,0xe1,0xe1,0xe0,0xe1,0xe1,0xe1,0xe2,0xe1,0xe1,0xe0];
    for (name,full) in [("MnR20C00R00",true),("MnRainyRiverIcefields",true),("MnR09C00R00",false),("MnR12C00R00",false),("MnR17C00R00",false),("MnBemidji",true),("MnBemidjiNorthwoods",false)] {
        let m=&runtime.data().maps[name];
        let original=m.blocks.clone();
        let w=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("private meadow native layout")?;
        let mut fields=Vec::new();
        for (i,&b) in m.blocks.iter().enumerate() {
            let Some(g)=layout.get(usize::from(b)*16..(usize::from(b)+1)*16) else {continue};
            let r=&roles[&format!("{b:02x}")];
            let exact=g==meadow && r.iter().map(String::as_str).eq(["FLOOR";4]);
            if exact!=full {continue;}
            let (left,top)=(i%w*32,i/w*32);
            for q in 0..4 {
                let a=(q/2)*8+(q%2)*2;
                if r[q]!="FLOOR" || ![a,a+1,a+4,a+5].into_iter().all(|j|matches!(g[j],0xe0..=0xe2)){continue;}
                for j in [a,a+1,a+4,a+5]{
                    fields.push(((left+j%4*8)as u32,(top+j/4*8)as u32));
                }
            }
        }
        ensure!(fields.len()>=12,"native private meadow source absent in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);
            let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};
            let(mut matched,mut total)=(0usize,0usize);
            for &(left,top) in &fields{
                for y in top+2..top+6{for x in left+2..left+6{
                    let colors=minnesota_field_ink::northern_floor_proof_colors(name,x as i32,y as i32,clock).context("private meadow native proof colors")?;
                    total+=1;
                    matched+=usize::from(colors.iter().any(|c|c.as_slice()==&pixels.get_pixel(x,y).0[..3]));
                }}
            }
            eprintln!("{name} {period}: {matched}/{total} native source-space inks");
            if frozen {ensure!(matched<total/4,"clear private meadow ink leaked into snow");}
            else {ensure!(matched>total/2,"private meadow authentic floor lost native authored ink");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRIVATE_MEADOW_PROOF_DIR"){
                let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;
                write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;
            }
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}
/// Native clear sand now carries genuinely varying fine grain while snow,
/// encounter grass, bridge decks and road movement remain the native sources.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_trails_native_surface_has_geographic_grain_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnR11C00R02","MnR14C00R00","MnR19C00R00","MnBoundaryWaters","MnGrandMarais"] {
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native path layout")?;
        let fields:Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|{
            (roles[&format!("{b:02x}")].iter().map(String::as_str).eq(["FLOOR";4])&&layout.get(usize::from(b)*16..(usize::from(b)+1)*16).is_some_and(|g|g==[6;16])).then_some(((i%w*32)as u32,(i/w*32)as u32))
        }).collect();
        ensure!(fields.len()>=12,"actual compact path floor missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let (mut total,mut matching,mut feature,mut drawn)=(0usize,0usize,0usize,0usize);
            for &(left,top) in &fields {for y in top+8..top+24{for x in left+8..left+24{
                let (ink,expected)=minnesota_field_ink::regional_trail_proof_ink(name,x as i32,y as i32,clock).context("path native ink")?;
                let hits=expected.iter().any(|c|c.as_slice()==&pixels.get_pixel(x,y).0[..3]);
                total+=1;matching+=usize::from(hits);if ink!=0{feature+=1;drawn+=usize::from(hits);}
            }}}
            eprintln!("{name} {period}: path exact inks {matching}/{total}; true drawn grain {drawn}/{feature}");
            if frozen{ensure!(matching<total/3,"clear dirt drawing leaked into snow");}
            else{ensure!(matching>total*3/4&&feature>total/100&&drawn>feature/2,"missing true region-specific path grain");}
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_TRAIL_PROOF_DIR") {let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// City streets use the exact original compact path donor, not the existing
/// Duluth flagstones, waterfront piers, rails, planted grass or winter roads.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_city_paths_preserve_duluth_flags_and_vary_in_four_climates()->Result<()>{
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    for(name,bank)in [("MnDuluth","mn_duluth_expanded"),("MnBrainerd","mn_outdoor_johto_stairs"),("MnDetroitLakes","mn_detroit_lakes_glacier_rail")]{
        let m=&runtime.data().maps[name];let old=m.blocks.clone();let w=usize::from(m.attributes.width);
        ensure!(m.attributes.tileset_name==bank,"actual city trail source bank");
        let roles=&runtime.data().tilesets[bank].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("city trail native layout")?;
        let fields:Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|{
            (roles[&format!("{b:02x}")].iter().map(String::as_str).eq(["FLOOR";4])&&layout.get(usize::from(b)*16..(usize::from(b)+1)*16).is_some_and(|g|g==[6;16])).then_some(((i%w*32)as u32,(i/w*32)as u32))
        }).collect();
        ensure!(fields.len()>20,"actual city floor road cells");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut layer=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut layer)?;
            let time=if hour==12{"day"}else{"nite"};let(mut n,mut hits,mut marks,mut drawn)=(0usize,0usize,0usize,0usize);
            let(mut reserved,mut reserved_ordinary)=(0usize,0usize);
            for &(left,top)in &fields{for y in top+8..top+24{for x in left+8..left+24{
                let(ink,expected)=minnesota_field_ink::regional_trail_proof_ink(name,x as i32,y as i32,time).context("city path proof")?;
                let hit=expected.iter().any(|c|c.as_slice()==&pixels.get_pixel(x,y).0[..3]);
                if name=="MnDuluth"&&super::super::place_pixels::duluth_path_reserved((x/8)as i32,(y/8)as i32){reserved+=1;reserved_ordinary+=usize::from(hit);continue;}
                n+=1;hits+=usize::from(hit);if ink!=0{marks+=1;drawn+=usize::from(hit);}
            }}}
            eprintln!("{name} {period}: {hits}/{n} authentic ordinary trail, {drawn}/{marks} real grain, {reserved_ordinary}/{reserved} reserved authored course");
            if frozen{ensure!(hits<n/3,"clear city path leaked into snow");}else{ensure!(hits>n*2/3&&marks>n/100&&drawn>marks/2,"native city path surface absent");}
            if name=="MnDuluth"{ensure!(reserved>1000&&reserved_ordinary<reserved/4,"authored Duluth flagstone was lost");}
            if let Some(dir)=env::var_os("NORTHSTAR_CITY_TRAIL_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,old);
    }
    Ok(())
}

/// Unpaved fair pedestrian lanes keep their natural dirt material, without
/// repainting any existing native district, queue, mosaic or waymark.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn fair_unpaved_lanes_native_traffic_grain_preserves_paved_districts()->Result<()>{
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnStateFairgrounds";let bank="mn_state_fair_native";let m=&runtime.data().maps[name];let old=m.blocks.clone();
    ensure!((m.attributes.width,m.attributes.height)==(48,36)&&m.attributes.tileset_name==bank,"actual fair source");
    let roles=&runtime.data().tilesets[bank].collision;
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("fair native path layout")?;
    let mut paths=Vec::new();
    for(i,&b)in old.iter().enumerate(){let gs=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let rs=&roles[&format!("{b:02x}")];
        for q in 0..4{let a=q/2*8+q%2*2;if rs[q]!="FLOOR"||![a,a+1,a+4,a+5].into_iter().all(|v|gs[v]==6){continue;}
            let x=(i%48*2+q%2)as i32;let y=(i/48*2+q/2)as i32;
            let p=crystal_render_api::fair_surface::paving(x,y,b);
            let special=crystal_render_api::fair_surface::preserve_special(x,y)||crystal_render_api::fair_surface::queue(x,y).is_some();
            if !special{paths.push((x*16,y*16,p.is_some()));}
        }
    }
    ensure!(paths.iter().filter(|r|!r.2).count()>100&&paths.iter().filter(|r|r.2).count()>100,"actual paved and unpaved paths");
    let section=Section{map:name.into(),x:0,y:0,width:96,height:72};
    for(period,date,hour,frozen)in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
        let mut layer=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut layer)?;
        let time=if hour==12{"day"}else{"nite"};let(mut n,mut hits,mut marks,mut drawn,mut paving,mut paving_ordinary)=(0usize,0usize,0usize,0usize,0usize,0usize);
        for &(left,top,paved)in &paths{for y in top+3..top+13{for x in left+3..left+13{
            let(ink,expected)=minnesota_field_ink::regional_trail_proof_ink(name,x,y,time).context("fair traffic grain proof")?;
            let hit=expected.iter().any(|c|c.as_slice()==&pixels.get_pixel(x as u32,y as u32).0[..3]);
            if paved{paving+=1;paving_ordinary+=usize::from(hit);continue;}
            n+=1;hits+=usize::from(hit);if ink!=0{marks+=1;drawn+=usize::from(hit);}
        }}}
        eprintln!("{name} {period}: native dirt {hits}/{n}, actual traffic grain {drawn}/{marks}, protected paving ordinary-pigment {paving_ordinary}/{paving}");
        if frozen{ensure!(hits<n/3,"fair summer dirt leaked into snow");}else{ensure!(hits>n*2/3&&marks>n/100&&drawn>marks/2,"native fair dirt is missing");}
        ensure!(paving_ordinary<paving/4,"fair district paving replaced with dirt");
        if let Some(dir)=env::var_os("NORTHSTAR_FAIR_FALLBACK_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
    }
    assert_eq!(runtime.data().maps[name].blocks,old);Ok(())
}

/// Native compact trails copied to private thaw bank addresses are still
/// eligible only as exact FLOOR cells (never cliffs, grass or deck art).
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_private_trail_aliases_native_grain_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    for (name,glyph) in [("MnR10C00R00",0xec),("MnR14C00R00",0xf0),("MnR20C01R00",0xec),("MnMaraisCedarApproach",0x01),("MnEly",0x39)] {
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("private trail raw layout")?;
        let mut fields=Vec::new();
        for (i,&b) in m.blocks.iter().enumerate() {
            let Some(g)=layout.get(usize::from(b)*16..(usize::from(b)+1)*16) else {continue};
            let (left,top)=(i%w*32,i/w*32);
            for q in 0..4 {
                let a=q/2*8+q%2*2;
                if roles[&format!("{b:02x}")][q]!="FLOOR" || ![a,a+1,a+4,a+5].into_iter().all(|j|g[j]==glyph){continue;}
                fields.push(((left+q%2*16)as u32,(top+q/2*16)as u32));
            }
        }
        ensure!(fields.len()>=8,"private path donor alias absent on {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);
            let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let(mut total,mut hits,mut feature,mut drawn)=(0usize,0usize,0usize,0usize);
            for &(left,top) in &fields {for y in top+4..top+12{for x in left+4..left+12{
                let (ink,colors)=minnesota_field_ink::regional_trail_proof_ink(name,x as i32,y as i32,clock).context("private path proof")?;
                let yes=colors.iter().any(|c|c.as_slice()==&pixels.get_pixel(x,y).0[..3]);
                total+=1;hits+=usize::from(yes);if ink!=0{feature+=1;drawn+=usize::from(yes);}
            }}}
            eprintln!("{name} {period}: private trail exact inks {hits}/{total}; features {drawn}/{feature}");
            if frozen {ensure!(hits<total/3,"clear private trail leaked into snow");}
            else {ensure!(hits>total*3/4 && feature>total/100 && drawn>feature/2,"native private trail lost authored grain");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRIVATE_TRAIL_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Native golden standing crops must not become lawn or a fixed repeated
/// checker; only their source holes and encounter collision stay identical.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn standing_crop_native_harvest_variety_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnFieldMargin","MnR16C00R00","MnR16C01R00"] {
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native crop layout")?;
        let mut fields=Vec::new();
        for (i,&b) in m.blocks.iter().enumerate(){
            let Some(g)=layout.get(usize::from(b)*16..(usize::from(b)+1)*16)else{continue};
            if !matches!(b,0x84|0xe6..=0xe8) || !roles[&format!("{b:02x}")].iter().map(String::as_str).eq(["TALL_GRASS";4]) || !g.iter().all(|&v|matches!(v,0x35|0x5b)){continue;}
            // Interior of each metatile: unambiguously not at a field edge.
            for j in [5,6,9,10]{fields.push((g[j],(i%w*4+j%4) as i32,(i/w*4+j/4) as i32));}
        }
        ensure!(fields.len()>=8,"original private standing grain absent on {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};
            let(mut total,mut hits)=(0usize,0usize);
            for &(g,x,y) in &fields {
                let (ink,palette)=minnesota_field_ink::regional_crop_native_proof(name,g,x,y,clock).context("standing grain native proof")?;
                for (j,&v) in ink.iter().enumerate(){if v!=0{
                    total+=1;hits+=usize::from(palette[usize::from(v)].as_slice()==&pixels.get_pixel((x*8+j as i32%8)as u32,(y*8+j as i32/8)as u32).0[..3]);
                }}
            }
            eprintln!("{name} {period}: authentic golden foreground {hits}/{total}");
            if frozen{ensure!(hits<total/4,"clear standing crop artist leaked into winter");}else{ensure!(hits>total/2,"native standing golden crop variety missing");}
            if let Some(dir)=env::var_os("NORTHSTAR_STANDING_CROP_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Broad authentic stock lawn: geographically distinct connected pigment
/// drawings on real Guide maps, not a blanket recolor or encounter change.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_meadow_native_lawn_variation_preserves_all_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnR11C00R02","MnBoundaryWaters","MnDetroitLakesApproach","MnMississippiLowerWoodsC00R00","MnEly"] {
        let donor=if name=="MnEly"{0x2c}else{5};
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);
        let env=m.attributes.environment.as_deref().context("actual native outdoor environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native lawn layout")?;
        let fields:Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|{
            (roles[&format!("{b:02x}")].iter().map(String::as_str).eq(["FLOOR";4])&&layout.get(usize::from(b)*16..(usize::from(b)+1)*16).is_some_and(|g|g==[donor;16])).then_some(((i%w*32)as u32,(i/w*32)as u32))
        }).collect();
        ensure!(fields.len()>=12,"actual legacy open lawn floor missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for (period,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let (mut total,mut matching,mut feature,mut drawn)=(0usize,0usize,0usize,0usize);
            for &(left,top) in &fields{for y in top+8..top+24{for x in left+8..left+24{
                let (ink,expected)=minnesota_field_ink::regional_meadow_proof_ink(name,env,x as i32,y as i32,clock).context("regional lawn native proof inset")?;
                let yes=expected.iter().any(|c|c.as_slice()==&pixels.get_pixel(x,y).0[..3]);
                total+=1;matching+=usize::from(yes);if ink!=0{feature+=1;drawn+=usize::from(yes);}
            }}}
            eprintln!("{name} {period}: exact native lawn pixels {matching}/{total}; true attached detail {drawn}/{feature}");
            if frozen{ensure!(matching<total/3,"clear generic lawn drawing leaked into snow");}
            else{ensure!(matching>total*3/4 && feature>total/100&&drawn>feature/2,"actual map lost authored lawn variation");}
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_MEADOW_PROOF_DIR") {let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// New native trees depict distinct original whole crowns on the exact old
/// full-wall forest sections. Neither grass nor interaction trees are edited.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_canopies_native_species_and_layering_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnR11C00R02","MnDetroitLakesApproach","MnMississippiLowerWoodsC00R00","MnBoundaryWaters","MnMaraisCedarApproach","MnBemidji","MnBemidjiNorthwoods","MnEly"] {
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("native outdoor canopy environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native canopy layout")?;
        let forest:Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|{
            let g=layout.get(usize::from(b)*16..(usize::from(b)+1)*16)?;
            minnesota_field_ink::regional_canopy_proof_source(&m.attributes.tileset_name,&roles[&format!("{b:02x}")],g).then_some(((i%w*32)as u32,(i/w*32)as u32))
        }).collect();ensure!(forest.len()>=20,"actual complete canopy sections missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let palette=minnesota_field_ink::regional_canopy_proof_palette(name,env,clock).context("native canopy pigment")?;
            let (mut total,mut matching,mut dark,mut foliage)=(0usize,0usize,0usize,0usize);let mut patches=std::collections::BTreeSet::new();
            for &(left,top)in &forest{let mut pattern=Vec::new();for y in top+4..top+28{for x in left+4..left+28{
                let color=&pixels.get_pixel(x,y).0[..3];total+=1;
                if let Some(i)=palette[1..].iter().position(|p|p.as_slice()==color){matching+=1;dark+=usize::from(i==2);foliage+=usize::from(i<2);pattern.push(i as u8+1);}else{pattern.push(0);}
            }}patches.insert(pattern);}
            eprintln!("{name} {period}: actual authored canopy colors={matching}/{total}; distinct crown textures {}; dark trunk {dark}, foliage {foliage}",patches.len());
            if frozen{ensure!(matching<total/8,"green whole-crown palette leaked into native winter canopy");}
            else{ensure!(matching>total/2&&dark>total/10&&foliage>total/5&&patches.len()>12,"new native crowns absent, wrong palette or repeated flat tree");}
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_CANOPY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Authentic packed native winter paths are not copied snow meadow or ice.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_packed_winter_trails_keep_real_paths_and_distinct_geographic_snow() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let examples=[("MnStCloud",[[213,228,239],[235,244,250],[196,214,229],[176,198,216]]),
        ("MnBrainerd",[[213,228,239],[232,244,251],[193,212,230],[170,191,212]]),
        ("MnDuluth",[[210,225,235],[232,242,248],[184,204,219],[158,179,198]]),
        ("MnR02C00R00",[[214,226,232],[236,244,247],[197,211,218],[174,192,201]]),
        ("MnR16C00R00",[[214,226,232],[236,244,247],[197,211,218],[174,192,201]])];
    for (bank,g) in [("mn_headwaters_thaw",236u8),("mn_iron_descent_thaw",236),("mn_tamarack_thaw",236),("mn_itasca_thaw",240)] {
        let ts=&runtime.data().tilesets[bank];let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("native private trail source")?;
        ensure!(ts.palette_map[g as usize]==8 && layout.get(134*16..135*16)==Some(&[g;16]),"private packed trail donor {bank}");
    }
    for (name,colors) in examples {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let bank=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native trail source")?;
        let donors=[6u8,57,65,1,236,240].into_iter().filter(|&g|bank.palette_map.get(g as usize).is_some_and(|p|p&7==0) && layout.chunks_exact(16).any(|m|m==[g;16])).collect::<Vec<_>>();
        // Prairie Farm Road uses the authenticated 0x39 Kanto trail, not the
        // ordinary Johto glyph 06. Sample the real exposed east bridge approach
        // rather than letting a map-wide color count pass on another road.
        if name=="MnR02C00R00" {
            ensure!((w,h)==(30,22)&&map.attributes.tileset_name=="mn_prairie_kanto",
                "actual Prairie Farm Road source and extent");
            ensure!(donors.contains(&0x39)&&layout.get(0x31*16..0x32*16)==Some(&[0x39;16])
                && bank.collision["31"].iter().map(String::as_str).eq(["FLOOR";4]),
                "native packed Prairie road donor");
            let tiles=runtime.runtime_file("gfx/tilesets/mn_prairie_kanto.2bpp").context("authentic Prairie trail pixels")?;
            ensure!(tiles.get(0x39*16..0x3a*16)==Some(&[0,0,0x41,0,8,0,0,0,0x80,0,1,0,0,0,0x40,0]),
                "exact six-fleck Prairie trail preimage");
            for (x,y) in [(18,12),(19,12)] {
                ensure!(original[y*w+x]==0x31,"exposed Prairie road changed at {x},{y}");
            }
            ensure!(original[11*w+18]==0x01
                && bank.collision["01"].iter().map(String::as_str).eq(["FLOOR";4])
                && layout.get(0x01*16..0x02*16)==Some(&[0x23,0x23,0x23,0x23,0x39,0x23,0x23,0x23,0x23,0x23,0x23,0x23,0x23,0x23,0x39,0x23]),
                "actual softer Prairie shoulder north of road (36,24)");
            // Both measured walk cells are genuine unreserved open floor.
            for (x,y) in [(36,24),(38,24)] {
                ensure!(!map.objects.iter().any(|o|(o.x,o.y)==(x,y))
                    && !map.events.warps.iter().any(|e|(e.x,e.y)==(x,y))
                    && !map.events.bg_events.iter().any(|e|(e.x,e.y)==(x,y))
                    && !map.events.coord_events.iter().any(|e|(e.x,e.y)==(x,y)),
                    "reserved Prairie proof point {x},{y}");
            }
        }
        if name=="MnR16C00R00" {
            ensure!((w,h)==(32,24)&&map.attributes.tileset_name=="mn_prairie_headwaters",
                "actual Red River road bank and extent");
            ensure!(donors.contains(&6)&&layout.get(16..32)==Some(&[6;16])
                && bank.collision["01"].iter().map(String::as_str).eq(["FLOOR";4]),
                "authentic Red River repeated dry road source");
            let tiles=runtime.runtime_file("gfx/tilesets/mn_prairie_headwaters.2bpp").context("authentic Red River trail pixels")?;
            ensure!(tiles.get(6*16..7*16)==Some(&[0,0,0x41,0,8,0,0,0,0x80,0,1,0,0,0,0x40,0]),
                "exact six-fleck Red River trail preimage");
        }
        let mut floor=Vec::new();let mut protected=Vec::new();let mut red_river_core=Vec::new();
        for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let glyph=layout[block as usize*16+y%4*4+x%4];
            let role=bank.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();let pos=(x as u32*8,y as u32*8);
            if donors.contains(&glyph) && role=="FLOOR" {floor.push(pos);}
            if donors.contains(&glyph) && role!="FLOOR" {protected.push(pos);}
            if name=="MnR16C00R00" && block==1 && glyph==6 && role=="FLOOR" {red_river_core.push(pos);}
        }}
        ensure!(floor.len()>100,"actual native path {name}");
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for (phase,date,hour,frozen) in [("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)] {
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let tint=|c:[u8;3]|if hour==12 {c}else {let [r,g,b]=c.map(u16::from);[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};let palette=colors.map(tint);
            let patch=|x:u32,y:u32|->Vec<[u8;3]>{(y..y+8).flat_map(|v|(x..x+8).map(|u|{let p=pixels.get_pixel(u,v).0;[p[0],p[1],p[2]]}).collect::<Vec<_>>()).collect()};
            let mut variants=std::collections::BTreeSet::new();let mut painted=0;
            let is_packed=|art:&[[u8;3]]|art.iter().all(|c|palette.contains(c)) && art.iter().any(|c|palette[1..].contains(c));
            for &(x,y) in &floor {let art=patch(x,y);if is_packed(&art){painted+=1;variants.insert(art);}}
            let leakage=protected.iter().filter(|&&(x,y)|is_packed(&patch(x,y))).count();
            eprintln!("{name} {phase}: packed native FLOOR glyphs={painted}, variants={}, nonfloor packed={leakage}",variants.len());
            if let Some(path)=env::var_os("NORTHSTAR_PACKED_TRAIL_PROOF_DIR") {let path=PathBuf::from(path);fs::create_dir_all(&path)?;write_png(&path.join(format!("{name}-{phase}.png")),pixels.clone())?;}
            if frozen {ensure!(painted>40 && variants.len()>20,"native path stayed repeated {name}");ensure!(leakage<4,"packed path crossed native traversal role");}
            else {ensure!(painted<8,"clear season received winter path {name}");}
            if name=="MnR16C00R00" {
                ensure!(red_river_core.len()>100,"authentic Red River road interior absent");
                let core=red_river_core.iter().filter(|&&(x,y)|is_packed(&patch(x,y))).count();
                eprintln!("{name} {phase}: exact Red River repeated road packed {core}/{}",red_river_core.len());
                if frozen {ensure!(core>40,"authentic Red River road core stayed flat");}
                else {ensure!(core<8,"Red River road received winter ink in warm season");}
            }
            if name=="MnR02C00R00" {
                // Read the real road's 8px interior at (38,24), and the
                // north-facing 16px dust lip at (36,24) against native
                // non-trail FLOOR (36,23). The source palette's packed base,
                // pale shoulder and quieter core must survive both clocks.
                let center=patch(38*16+4,24*16+4);
                let shoulder:Vec<[u8;3]>=(36*16..37*16).map(|x|{
                    let p=pixels.get_pixel(x,24*16).0;[p[0],p[1],p[2]]
                }).collect();
                let base=center.iter().filter(|&&c|c==palette[0]).count();
                let edge=shoulder.iter().filter(|&&c|c==palette[1]).count();
                let packed_center=center.iter().filter(|c|palette.contains(c)).count();
                eprintln!("{name} {phase}: exact Prairie core base {base}/64, packed {packed_center}/64, shoulder cap {edge}/16");
                if frozen {
                    ensure!(packed_center>=48&&base>=24&&edge>=8,
                        "actual exposed Prairie lane lost packed snow or soft shoulder in {phase}");
                } else {
                    ensure!(packed_center<16&&edge<4,
                        "actual Prairie lane received winter palette in {phase}");
                }
            }

        }
        ensure!(runtime.data().maps[name].blocks==original,"packed winter trail changed native terrain {name}");
    }
    Ok(())
}

/// The relocated modern crown's seven logical IDs must be painted only
/// on authentic full WALL crown quadrants, not a house or rail crossing.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn modern_packed_crowns_native_staples_rochester_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let allowed=[0xca,0xcb,0xcc,0xd1,0xd2,0xe1,0xe2];
    for name in ["MnStaplesRailJunction","MnRochester"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("packed canopy env")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("modern packed canopy source")?;
        let mut patches=Vec::new();
        for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];
            if r[0]=="FLOOR"&&r[1]=="FLOOR"&&r[2..].iter().all(|v|v=="WALL"){continue;}
            for q in 0..4{let j=q/2*8+q%2*2;if r[q]=="WALL"&&[j,j+1,j+4,j+5].into_iter().all(|k|allowed.contains(&g[k])){patches.push(((i%w*32+q%2*16)as u32,(i/w*32+q/2*16)as u32));}}
        }
        ensure!(patches.len()>40,"actual modern packed tree sections missing");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let palette=minnesota_field_ink::regional_canopy_proof_palette(name,env,clock).context("packed crown pigment")?;
            let(mut hits,mut total)=(0usize,0usize);let mut distinct=std::collections::BTreeSet::new();
            for &(left,top)in &patches {let mut pattern=Vec::new();for y in top+3..top+13{for x in left+3..left+13{let c=&pixels.get_pixel(x,y).0[..3];let p=palette[1..].iter().position(|v|v.as_slice()==c);total+=1;hits+=usize::from(p.is_some());pattern.push(p);}}distinct.insert(pattern);}
            eprintln!("{name} {period}: actual packed crown inks {hits}/{total}, {} distinct patches",distinct.len());
            if frozen{ensure!(hits<total/8,"clear crowns leaked into snow");}else{ensure!(hits>total/2&&distinct.len()>10,"packed canopy wasn't varied natively");}
            if let Some(dir)=env::var_os("NORTHSTAR_MODERN_PACKED_CROWNS_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// High-use private late thaw banks have three original woodland families
/// each. Check their actual WALL quadrants rather than numeric aliases alone.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn late_thaw_crowns_native_itasca_tamarack_in_four_climates()->Result<()>{
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    for name in ["MnR14C00R00","MnR14C00R01","MnR20C01R00","MnR20C01R01","MnRainyRiverIcefields"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("late native forest env")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("late native forest layout")?;
        let allowed=|g|if name=="MnRainyRiverIcefields"{matches!(g,0xd1..=0xdf|0xfe)}else if name.starts_with("MnR14"){matches!(g,0x79..=0x7e|0xc9..=0xdf|0xe6..=0xeb)}else{matches!(g,0x6c..=0x71|0xc1..=0xdf|0xe6..=0xeb)};
        let mut patches=Vec::new();
        for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];
            if r[0]=="FLOOR"&&r[1]=="FLOOR"&&r[2..].iter().all(|v|v=="WALL"){continue;}
            for q in 0..4{let j=q/2*8+q%2*2;if r[q]=="WALL"&&[j,j+1,j+4,j+5].into_iter().all(|k|allowed(g[k])){patches.push(((i%w*32+q%2*16)as u32,(i/w*32+q/2*16)as u32));}}
        }
        ensure!(patches.len()>100,"late native dry wall canopy absent");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let time=if hour==12{"day"}else{"nite"};let palette=minnesota_field_ink::regional_canopy_proof_palette(name,env,time).context("late native crown palette")?;
            let(mut total,mut hits,mut dark)=(0usize,0usize,0usize);let mut distinct=std::collections::BTreeSet::new();
            for &(left,top)in &patches {let mut pattern=Vec::new();for y in top+3..top+13{for x in left+3..left+13{let c=&pixels.get_pixel(x,y).0[..3];let p=palette[1..].iter().position(|v|v.as_slice()==c);total+=1;hits+=usize::from(p.is_some());dark+=usize::from(p==Some(2));pattern.push(p);}}distinct.insert(pattern);}
            eprintln!("{name} {period}: late native crown palette {hits}/{total}, {dark} dark understory, {} distinct",distinct.len());
            if frozen{ensure!(hits<total/8,"clear late canopy leaked into winter");}else{ensure!(hits>total/2&&dark>total/20&&distinct.len()>20,"native late canopy absent or flat");}
            if let Some(dir)=env::var_os("NORTHSTAR_LATE_THAW_CROWNS_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Actual native 04 encounter blades receive genuine internal ink variation
/// with the exact archived alpha silhouette, original movement and priority.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_grass_native_blade_ink_preserves_mask_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    const SOURCE:[u8;64]=[0,0,0,0,0,0,0,0,0,2,0,0,0,2,0,0,2,0,2,0,2,0,2,0,2,1,1,2,1,1,2,0,0,2,1,2,1,2,0,0,0,2,2,1,2,2,0,0,1,1,2,2,2,1,1,0,0,1,1,2,1,1,0,0];
    for name in ["MnR04C00R00","MnR11C00R02","MnBoundaryWaters","MnDetroitLakesApproach"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("grass source environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native grass layout")?;
        let mut patches=Vec::new();for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];for j in 0..16{if g[j]==4&&r[j/8*2+(j%4)/2]=="TALL_GRASS"{patches.push(((i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}}}
        ensure!(patches.len()>=30,"authentic generic grass source missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let(mut total,mut matched,mut changed,mut changed_matched)=(0usize,0usize,0usize,0usize);
            for &(gx,gy)in &patches{let(indices,palette)=minnesota_field_ink::regional_grass_native_proof(name,env,gx,gy,clock).context("native grass ink target")?;
                for(i,(&expected,&old))in indices.iter().zip(&SOURCE).enumerate(){assert_eq!(expected==0,old==0,"priority alpha silhouette changed");if expected==0{continue;}
                    let (x,y)=((gx*8+(i%8)as i32)as u32,(gy*8+(i/8)as i32)as u32);
                    let color=&pixels.get_pixel(x,y).0[..3];let ok=palette[usize::from(expected-1)].as_slice()==color;
                    total+=1;matched+=usize::from(ok);if old!=expected{changed+=1;changed_matched+=usize::from(ok);}
                }
            }
            eprintln!("{name} {period}: true native encounter blade pixels {matched}/{total}; altered internal index hits {changed_matched}/{changed}, zero mask identical");
            if frozen{ensure!(matched<total/8,"clear grass ink leaked into snow");}
            else{ensure!(matched>total*3/4&&changed>total/100&&changed_matched>changed/2,"actual native encounter grass still has stock blade ink or lost the foreground");}
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_GRASS_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// The previously repetitive Duluth terrace exposes authentic floor rock.
/// Its native movement/blocks remain unchanged and winter has its own art.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_gravel_native_duluth_shelves_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnDuluth";let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("gravel source environment")?;
    let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native gravel layout")?;
    let mut patches=Vec::new();for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];for j in 0..16{if g[j]==0x3c && r[j/8*2+(j%4)/2]=="FLOOR"{patches.push(((i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}}}
    ensure!(patches.len()>100,"authentic exposed terrace lost");
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
    const SOURCE:[u8;64]=[1,1,1,0,1,0,1,1,1,2,0,1,0,1,1,2,1,0,1,0,1,1,1,1,1,1,0,1,1,1,1,1,2,1,1,1,1,2,1,2,1,1,1,1,2,1,2,1,1,1,1,1,1,2,1,2,1,2,1,1,1,1,1,1];
    for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let palette=if hour==12{[[239,198,115],[222,165,82],[198,140,74]]}else{[[247,214,156],[206,165,107],[181,132,82]]};
        let(mut total,mut changed_hits,mut changed)=(0usize,0usize,0usize);
        for &(gx,gy)in &patches{let indices=minnesota_field_ink::regional_gravel_native_proof(name,env,gx,gy);for(i,(&expected,&old))in indices.iter().zip(&SOURCE).enumerate(){if expected==old{continue;}changed+=1;
            let (x,y)=((gx*8+(i%8)as i32)as u32,(gy*8+(i/8)as i32)as u32);let color=&pixels.get_pixel(x,y).0[..3];if palette.iter().any(|v|v.as_slice()==color){total+=1;}if palette[usize::from(expected)].as_slice()==color{changed_hits+=1;}
        }}
        eprintln!("{name} {period}: source-shape changed grain {changed_hits}/{changed}, native rock pigment hits {total}");
        if !frozen && hour==12{ensure!(changed_hits>changed/2,"native dry terrace still repeats stock 3c texture");}
        if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_GRAVEL_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
    }
    assert_eq!(runtime.data().maps[name].blocks,original);Ok(())
}

/// The original horizontal picket's baked green/amber backing is seasonal
/// ground, not its wooden/metal rails. Inspect the actual native four moods.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_picket_fences_keep_structural_ink_and_clear_the_summer_backdrop_in_snow() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let top="0033300003000300030003000322230033222333000111002222222233333333".as_bytes();
    let bottom="0311230003112300031123000311230002313200002222202222222200002222".as_bytes();
    let vertical="0300032003000302032223200312230203022320030323220323232203233322".as_bytes();
    let recipe=[0x5a,0x5a,0x5a,0x5a,0x59,0x59,0x59,0x59,6,6,6,6,6,6,6,6];
    let turns=[[90,90,90,90,74,89,89,89,74,6,6,6,74,6,6,6],[90,90,90,90,89,89,89,74,6,6,6,74,6,6,6,74],
        [74,6,6,6,74,6,6,6,74,6,6,6,74,6,6,6],[6,6,6,74,6,6,6,74,6,6,6,74,6,6,6,74],
        [74,6,6,6,74,6,6,6,90,90,90,90,89,89,89,89],[6,6,6,74,6,6,6,74,90,90,90,90,89,89,89,89]];
    let warm=[[255,247,206],[214,189,148],[148,123,107],[74,57,66]];
    let green_old=[[222,255,222],[173,173,173],[107,107,107],[57,57,57]];
    let warm_night=[[165,156,214],[123,115,173],[82,74,132],[33,33,66]];
    let green_night=[[123,115,198],[90,90,156],[57,57,99],[0,0,0]];
    for name in ["MnR01C00R00","MnMinneapolis","MnDuluth","MnR20C01R00"] {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native picket recipe")?;
        ensure!(layout.get(0x410..0x420)==Some(recipe.as_slice()) && ts.palette_map.get(0x59..0x5b)==Some(&[0,0]),"native fence source {name}");
        let mut cells=Vec::new();for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let at=block as usize*16;let upper=y%4/2*8+x%4;
            let pair=(layout[at+upper],layout[at+upper+4]);let glyph=layout[at+y%4*4+x%4];let turn=turns.iter().any(|r|r.as_slice()==&layout[at..at+16]);
            let (shape,kind)=if glyph==0x4a && turn && ts.palette_map.get(0x4a)==Some(&0) && layout.get(0x440..0x450)==Some(turns[2].as_slice()) {(vertical,2)}
                else if glyph==0x5a && y%2==0 && (pair==(0x5a,0x59)||turn&&pair==(0x5a,0x4a)) {(top,0)}
                else if glyph==0x59 && y%2==1 && pair==(0x5a,0x59) {(bottom,1)} else {continue;};
            let role=ts.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();if role=="WALL" {cells.push((x as u32*8,y as u32*8,shape,kind));}
        }}
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22] {
            let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
            let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let old=if hour==12{[warm,green_old]}else{[warm_night,green_night]};let mut verified=0;let mut side=0;
            let tint=|c:[u8;3]|if hour==12 {c}else {let [r,g,b]=c.map(u16::from);[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
            for &(x,y,shape,row) in &cells {
                let clear_matches=old.iter().any(|pal|(0..64).all(|i|clear.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]==pal[(shape[i]-b'0')as usize]));
                if !clear_matches {continue;}
                let backing=tint(if row==0{[232,245,250]}else{[216,231,241]});
                ensure!((0..64).all(|i|{
                    let px=frozen.get_pixel(x+i as u32%8,y+i as u32/8).0;
                    if shape[i]==b'0'{px[..3]==backing}else{px[..3]==clear.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]}
                }),"native fence backing or rail ink mismatch {name} ({x},{y}) hour={hour}");verified+=1;if row==2{side+=1;}
            }
            if matches!(name,"MnR01C00R00"|"MnDuluth"){ensure!(side>0,"native vertical fence is untested {name}");}
            ensure!(verified>0,"never exercised actual warm/green fence {name} hour={hour}");
            eprintln!("{name} hour={hour}: exact native fence glyphs verified {verified}");
            if let Some(dir)=env::var_os("NORTHSTAR_PICKET_FENCE_PROOF_DIR") {let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native fence geometry changed {name}");
    }
    Ok(())
}

/// The actual two pump chambers' existing basalt cliff metatiles carry
/// continuous wet layers and retain every protected dark contour in winter.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn basin_cliff_native_walls_have_distinct_wet_stone_without_terrain_changes()->Result<()>{
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let mounted=runtime.materialize_runtime_files()?;
    for (name,side,face,start,w,h) in [("MnBoundaryCrossing",0x31,0x32,0xe1,50,40),("MnBoundaryLanding",0x28,0x29,0xac,44,36)]{
        let m=&runtime.data().maps[name];let old=m.blocks.clone();
        ensure!((m.attributes.width,m.attributes.height)==(w,h),"native basin room bounds");
        let layout=fs::read(mounted.runtime_assets().join(format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)))?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let mut sites=Vec::new();
        for (i,&b) in old.iter().enumerate(){if b!=side&&b!=face{continue;}
            ensure!(roles[&format!("{b:02x}")].iter().all(|r|r=="WALL"),"original basin cliff collision");
            for q in 0..16{let g=layout[usize::from(b)*16+q];ensure!((start..start+6).contains(&g),"original native cliff donor");
                let x=(i%usize::from(w)*4+q%4)as i32;let y=(i/usize::from(w)*4+q/4)as i32;
                sites.push((g,x,y));}
        }
        ensure!(sites.len()>3000,"original native cliff placements");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(w)*2,height:i32::from(h)*2};
        for(period,date,hour)in[("day",green,12),("night",green,22),("snow-day",snow,12),("snow-night",snow,22)]{
            let mut layer=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut layer)?;
            let(mut hits,mut n)=(0usize,0usize);let mut colors=std::collections::BTreeSet::new();
            for &(g,x,y) in &sites{let (ink,pal)=minnesota_field_ink::basin_cliff_proof(name,g,x,y).context("authenticated basin cliff pigment")?;
                for(i,&v)in ink.iter().enumerate(){if !matches!(v,1|2){continue;}let wanted=pal[usize::from(v-1)];n+=1;
                    let c=&pixels.get_pixel((x*8+(i%8)as i32)as u32,(y*8+(i/8)as i32)as u32).0[..3];if c==wanted.as_slice(){hits+=1;colors.insert(wanted);}}
            }
            eprintln!("{name} {period}: {hits}/{n} native slate face pixels, {} distinct pigments",colors.len());
            ensure!(hits>n*3/4&&colors.len()>20,"basin slate not visible or wall palette flat");
            if let Some(dir)=env::var_os("NORTHSTAR_BASIN_CLIFF_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,old);
    }
    Ok(())
}

/// Native Shield rock faces acquire authentic uninterrupted interior
/// weathering on dry WALL, without touching water or the original outlines.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn boundary_shield_native_dry_rock_face_weathering_in_four_climates()->Result<()>{
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    for name in ["MnBoundarySafariC00R00","MnBoundarySafariC01R00","MnBoundarySafariC00R01","MnBoundarySafariC01R01"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("native Shield cliff layout")?;
        let mut patches=Vec::new();
        for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];for j in 0..16{
            if r[j/8*2+(j%4)/2]=="WALL"&&matches!(g[j],0x2b..=0x2d|0x3b..=0x3d|0x4b..=0x4d){patches.push((g[j],(i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}
        }}
        ensure!(patches.len()>100,"native Shield dry rock source missing");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let(mut total,mut hits)=(0usize,0usize);
            for &(g,x,y)in &patches{
                let time=if hour==12{"day"}else{"nite"};
                let(old,ink,palette)=minnesota_field_ink::boundary_rock_face_proof(name,g,x,y,time).context("native Shield weathering source")?;
                for(j,(&a,&b))in ink.iter().zip(&old).enumerate(){
                    assert_eq!(a==0,b==0);assert_eq!(a==3,b==3);
                    if a!=b{total+=1;hits+=usize::from(palette[usize::from(a-1)].as_slice()==&pixels.get_pixel((x*8+j as i32%8)as u32,(y*8+j as i32/8)as u32).0[..3]);}
                }
            }
            eprintln!("{name} {period}: actual shield weathering {hits}/{total}");
            if frozen{ensure!(hits<total/2,"clear dry Shield weathering leaked into winter");}else{ensure!(total>100&&hits>total/2,"native Shield weathering absent");}
            if let Some(dir)=env::var_os("NORTHSTAR_BOUNDARY_SHIELD_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Native approach paint is confined to dry floor; the real bridge's own
/// surface remains independently rendered and the source collision unchanged.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn bridge_approaches_native_dry_sills_and_climate_proof() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let mut actual_day=0;let mut actual_snow=0;
    for (name,cells) in [("MnR03C00R00",&[(20,1,0,1),(21,1,0,1)][..]),("MnR05C00R02",&[(21,11,0,1),(22,11,0,1),(22,14,0,-1),(23,14,0,-1)][..]),("MnR16C00R00",&[(9,23,1,0),(9,24,1,0),(26,23,-1,0),(26,24,-1,0),(61,29,1,0),(61,30,1,0)][..]),("MnR16C01R00",&[(2,29,-1,0),(2,30,-1,0)][..])]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            if hour==12 {let mut hits=0;for &(x,y,dx,dy) in cells{for j in 0..16{let px=x*16+if dx==1{15}else if dx==-1{0}else{j};let py=y*16+if dy==1{15}else if dy==-1{0}else{j};if px>=0&&py>=0&&px<pixels.width() as i32&&py<pixels.height() as i32 && pixels.get_pixel(px as u32,py as u32).0[..3]==[160,135,104]{hits+=1;}}}if frozen{actual_snow+=hits}else{actual_day+=hits;}eprintln!("{name} {period} true dry edge sill hits {hits}");}
            if let Some(dir)=env::var_os("NORTHSTAR_BRIDGE_APPROACH_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    ensure!(actual_day>=32,"native bridge approach never reached real floor raster");ensure!(actual_snow<actual_day/4,"dry landing ink leaked into frozen preview");Ok(())
}

/// The authentic Route18 fishing pier's wood is coated coherently with its
/// old winter rails without repainting a separate native bridge or water.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route18_native_fishing_pier_has_coherent_winter_planks_and_native_seams() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnR18C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native R18 pier layout")?;
    let dock=[159,159,159,159,157,158,157,158,195,195,195,195,159,159,159,159];let edge=[20,20,20,20,20,20,20,20,159,159,159,159,157,158,157,158];
    ensure!(map.attributes.tileset_name=="mn_r18_shore" && layout.get(0x880..0x890)==Some(dock.as_slice()) && layout.get(0x890..0x8a0)==Some(edge.as_slice()),"actual native fishing pier donor");
    let a="2111111331211213211111132112111321111113211111232111121321111113".as_bytes();let b="2111111321121113211111132122111321111113211112132111111331111213".as_bytes();
    let mut boards=Vec::new();let mut bridges=Vec::new();for y in 0..h*4 {for x in 0..w*4 {let block=original[y/4*w+x/4];let g=layout[block as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();
        if matches!(g,157|158) && matches!(block,0x88|0x89) && role=="FLOOR" {boards.push((x as u32*8,y as u32*8,if g==157{a}else{b}));}
        if matches!(g,157|158) && role=="BRIDGE_NS_DECK" {bridges.push((x as u32*8,y as u32*8));}
    }}
    ensure!(boards.len()>=50,"actual native pier face");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {let mut actors=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut actors)?;let mut actors=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut actors)?;
        let tint=|[r,g,b]:[u8;3]| {if hour==12 {[r,g,b]}else {let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]}};
        let powder=tint([224,238,246]);let old=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let wood=if hour==12{[[211,198,172],[164,148,140],[88,89,103]]}else{[[98,95,168],[73,67,117],[29,36,75]]};let mut motifs=std::collections::BTreeSet::new();let mut snowy=0;let mut grain=0;let mut owned=0;
        for &(x,y,shape) in &boards {if !(0..64).all(|i|clear.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]==old[(shape[i]-b'0')as usize]){continue;}owned+=1;let mut m=Vec::new();
            for i in 0..64 {let p=frozen.get_pixel(x+i as u32%8,y+i as u32/8).0;let ink=(shape[i]-b'0')as usize;
                if ink>=2 {assert_eq!(p[..3],wood[ink-1],"native board join/grain changed");grain+=1;}
                else if p[..3]==powder {snowy+=1;} else {assert_eq!(p[..3],wood[0]);}
                m.push([p[0],p[1],p[2]]);
            }motifs.insert(m);
        }
        let unrelated=bridges.iter().map(|&(x,y)|(0..64).filter(|&i|frozen.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]==powder).count()).sum::<usize>();
        ensure!(owned>40 && motifs.len()>20 && snowy>600 && grain>800 && unrelated==0,"native pier snow/bridge separation hour={hour}, owned={owned}, motifs={}, snow={snowy}, grain={grain}, leaked={unrelated}",motifs.len());
        if let Some(dir)=env::var_os("NORTHSTAR_R18_PIER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native pier collision changed");Ok(())
}

/// Route18's decorative half-water BUOY shoreline must visually join
/// actual frozen water; it must never acquire an ice traversal role.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route18_native_buoy_bank_matches_the_frozen_lake_without_changing_roles() -> Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{TilePosition,OverworldMapData}};
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnR18C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native BUOY shoreline source")?;
    let recipe=[61,20,20,20,61,20,20,20,61,20,20,20,61,20,20,20];ensure!(map.attributes.tileset_name=="mn_r18_shore"&& layout.get(0x8a0..0x8b0)==Some(recipe.as_slice()) && ts.collision["8a"]==["BUOY","WATER","BUOY","WATER"],"actual native shore recipe");
    let raw_map=OverworldMapData::from_attributes(name,&map.attributes,original.clone());let collision=runtime.data().tileset_collision(&map.attributes.tileset_name)?;
    let mut cells=Vec::new();for y in 0..h*4 {for x in 0..w*4 {if original[y/4*w+x/4]!=0x8a||x%4>=2{continue;}let p=TilePosition::new((x/2)as i16,(y/2)as i16);let near=TilePosition::new(p.x+1,p.y);if winter_water::ice_hole(name,near,(w*2)as u16,(h*2)as u16){continue;}assert!(winter_water::seasonal_raw_at(name,near,permissions::WATER));
        let buoy=sample_raw_collision(&raw_map,&collision,p).context("actual BUOY collision")?.permission;
        assert_ne!(buoy,permissions::WATER);assert_ne!(buoy,permissions::FLOOR);
        for phase in [Phase::Open,Phase::Frozen,Phase::FrozenLocked]{assert_eq!(winter_water::effective_permission(name,phase,p,(w*2)as u16,(h*2)as u16,buoy),buoy);}
        cells.push((x as u32*8,y as u32*8,x%4==0));
    }}
    ensure!(cells.len()>=16,"native original BUOY shore occurrences");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    let pattern="2020212212021212122021221222022111212121121212211221212222121212".as_bytes();
    for hour in [12,22] {let mut actors=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut actors)?;let mut actors=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut actors)?;
        let tint=|[r,g,b]:[u8;3]| {if hour==12 {[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]}};
        let rock=[[154,164,185],[109,123,154],[62,73,103]].map(tint);let ice=if hour==12{[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]}else{[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]};let warm=if hour==12{[[222,165,82],[173,107,66],[82,57,57]]}else{[[99,74,123],[66,33,41],[0,0,0]]};let mut stones=0;let mut waters=0;
        for &(x,y,stone) in &cells {if stone {if !(0..64).all(|i|clear.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]==warm[(pattern[i]-b'0')as usize]){continue;}
                ensure!((0..64).all(|i|frozen.get_pixel(x+i as u32%8,y+i as u32/8).0[..3]==rock[(pattern[i]-b'0')as usize]),"native stone face texture changed {x},{y}");stones+=1;
            } else {ensure!((0..64).all(|i|ice.iter().any(|c|frozen.get_pixel(x+i%8,y+i/8).0[..3]==*c)),"liquid strip remains alongside frozen lake {x},{y}");ensure!((0..8).all(|i|frozen.get_pixel(x,y+i).0[..3]==ice[1]),"frost edge missing on original BUOY");waters+=1;}}
        ensure!(stones>=8&&waters>=8,"native BUOY proof must exercise real stone/water {stones}/{waters}");
        if let Some(dir)=env::var_os("NORTHSTAR_R18_BUOY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"seasonal shore must not change native block");Ok(())
}

/// Same real geological palette for exposed cliff cap, cheek and stairs,
/// rather than a foreign yellow metatile on grey basalt or granite.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_stair_landings_native_geology_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for(name,cells) in [("MnR11C00R01",&[(24,5),(36,43)][..]),("MnR11C00R03",&[(38,29)][..]),("MnR13C00R00",&[(47,25)][..]),("MnR10C00R00",&[(33,13),(11,21)][..])]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let time=if hour==12{"day"}else{"nite"};let palette=super::super::place_pixels::regional_stair_palette(name,frozen,time).context("native regional geological stair palette")?;
            for &(x,y) in cells{let mut hits=0;let mut bins=[0usize;4];for v in 0..16{for u in 0..16{let color=&pixels.get_pixel((x*16+u)as u32,(y*16+v)as u32).0[..3];if let Some(i)=palette.iter().position(|p|p.as_slice()==color){hits+=1;bins[i]+=1;}}}eprintln!("{name} {period} native stair ({x},{y}): {hits}/256 matching regional stone, tread bins {bins:?}");
                // Actual source proofs for all four conditions are exported;
                // weather policy may select local permanent terrain in some
                // climates, but the clear stair always uses its local geology.
                if !frozen&&hour==12{ensure!(hits>180&&bins.iter().filter(|&&n|n>10).count()>=3,"stair lost geological identity or readable tread silhouette");}
            }
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_STAIR_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// The exact eight southern Route8 thaw-bank flower beds used to retain
/// summer night petals while the same flowers were already dormant by day.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route8_native_snow_night_flowers_are_dormant() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,bank,w,h,sites,min_hits,min_exact,min_one) in [
        ("MnR08C00R01","mn_headwaters_thaw",32,24,&[(5,18),(9,18),(11,18),(1,19),(2,19),(9,19),(10,19),(11,19)][..],2000,31,25),
        ("MnR10C01R00","mn_iron_descent_thaw",16,20,&[(1,1),(12,1),(1,5),(4,5),(12,5)][..],1192,18,15),
        ("MnR14C00R00","mn_itasca_thaw",32,24,&[(13,2),(14,2),(5,12),(6,12),(3,14),(13,20)][..],1513,19,59),
        ("MnR14C00R01","mn_itasca_thaw",32,8,&[(12,1),(11,5),(12,5)][..],765,11,61),
        ("MnR20C01R01","mn_tamarack_thaw",32,8,&[(21,1),(22,4)][..],504,6,59),
    ] {
    let m=&runtime.data().maps[name];
    assert_eq!(m.attributes.tileset_name,bank);
    assert_eq!((m.attributes.width,m.attributes.height),(w,h));
    let width=usize::from(w);
    let actual: Vec<_>=m.blocks.iter().enumerate().filter_map(|(i,&b)|(b==4).then_some((i%width,i/width))).collect();
    assert_eq!(actual,sites);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Route8 flower recipe")?;
    assert_eq!(&layout[64..80],&[5,5,5,5,5,3,5,3,3,5,3,5,5,5,5,5]);
    assert!(runtime.data().tilesets[&m.attributes.tileset_name].collision["04"].iter().all(|v|v=="FLOOR"));
    let source=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Route8 flower mask")?;
    let mask=[0xa2,0x0c,0x4d,0x12,0x92,0x2d,0x12,0x6d,0x4c,0xb2,0x41,0xbc,0xb2,0x48,0x45,0x30];
    assert_eq!(&source[48..64],&mask);
    let dormant=[[236u8,247,254],[220,230,227],[161,150,126],[91,115,126]];
    let night=dormant.map(|[r,g,b]|{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]});
    let clear_night=[[123,115,198],[115,57,140],[107,0,66],[0,0,0]];
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(w)*2,height:i32::from(h)*2};
    for (date,hour,expected) in [(green,22,clear_night),(snow,22,night)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let mut total=0;let mut exact=0;
        for &(bx,by) in sites {for j in [5,7,8,10] {
            let mut hits=0;
            for y in 0..8 {for x in 0..8 {
                let i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                let actual=&pixels.get_pixel((bx*32+(j%4)*8+x)as u32,(by*32+(j/4)*8+y)as u32).0[..3];
                if actual==expected[i as usize] { hits+=1; }
                if expected==night { ensure!(actual[0]<=actual[2],"summer-red ink at {bx},{by} glyph {j}"); }
            }}
            ensure!(hits>=min_one,"native flower source changed at {bx},{by} glyph {j}: {hits}");
            total+=hits;exact+=usize::from(hits==64);
        }}
        // Existing adjacent canopies shadow one Route8 and two Route10
        // glyphs. Every other native mask was complete in the verified capture.
        ensure!(total>=min_hits&&exact>=min_exact,"{name} native flower coverage {total}, {exact} complete");
        if (name.starts_with("MnR14")||name=="MnR20C01R01")&&expected==night {
            // Every Itasca and Tamarack snow-night glyph is fully visible in the actual
            // native scene (no canopy shadows), so verify every source pixel.
            assert_eq!(total,sites.len()*4*64);assert_eq!(exact,sites.len()*4);
        }
    }
    }
    Ok(())
}

/// Six actual Gunflint cap glyphs: two exposed grass/floor plots, four
/// pine understory WALL plots. Native clear inks and all source roles stay.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn gunflint_native_six_mushrooms_keep_red_undersides_beneath_snow() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnR12C00R00";
    let m=&runtime.data().maps[name];let bank="mn_winter_gunflint";assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Gunflint mushroom recipes")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Gunflint native mushroom cap")?;
    let bytes=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0xc5*16..0xc6*16],&bytes);
    let sites=[(15,7,0x5e,8,"WALL",true),(4,11,0x61,8,"WALL",true),(9,13,0x61,8,"WALL",true),(1,15,0x63,8,"TALL_GRASS",false),(2,15,0x64,0,"FLOOR",false),(28,19,0x69,10,"WALL",true)];
    let night=|p:[[u8;3];4]|p.map(|[r,g,b]|{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]});
    let section=Section{map:name.into(),x:0,y:0,width:64,height:48};
    for (date,hour,frozen) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        for (bx,by,b,j,role,wall) in sites {
            assert_eq!(m.blocks[by*32+bx],b);assert_eq!(layout[b as usize*16+j],0xc5);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|v|v==role));
            let ground=if frozen{[236,247,254]}else{[181,239,132]};
            let mut p=if wall{let p=[ground,[251,141,89],[179,56,64],ground];if hour==22{night(p)}else{p}}
              else if hour==22{[[123,115,198],[141,90,119],[114,34,63],[62,19,54]]}
              else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
            if frozen&&!wall {let q=[[236,247,254],[195,224,239],[78,137,145],[35,72,94]];let q=if hour==22{night(q)}else{q};p[0]=q[0];p[3]=q[3];}
            let mut exact=0;
            for y in 0..8 {for x in 0..8 {
                let mut i=((bytes[y*2]>>(7-x))&1)|(((bytes[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+(j%4)*8+x)as u32,(by*32+(j/4)*8+y)as u32).0[..3];
                if actual==p[i as usize] {exact+=1;}
            }}
            assert_eq!(exact,64,"Gunflint native mushroom {bx},{by} {hour} snow={frozen}");
        }
    }
    Ok(())
}

/// The two lower scree glyphs of the dynamically generated Route13 upper
/// path recipe must gather powder too, while the native path is untouched.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn route13_native_generated_trail_retains_snowy_scree_lower_glyphs() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnR13C00R02";let bank="mn_winter_north_shore";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("generated scree trail recipe")?;
    let roles=&runtime.data().tilesets[bank].collision;
    for x in [24,25] {let b=m.blocks[10*32+x];let off=usize::from(b)*16;
        assert_eq!(&layout[off..off+16],&[6,6,6,6,6,6,6,6,224,225,225,225,226,225,225,223]);
        assert!(roles[&format!("{b:02x}")].iter().all(|v|v=="FLOOR"));
    }
    let section=Section{map:name.into(),x:0,y:0,width:64,height:32};
    let mask=*b"0000000000000000001200000212000000220010000002200000000000000000";
    let day=[[222,255,222],[173,173,173],[107,107,107],[57,57,57]];
    let night=[[123,115,198],[90,90,156],[57,57,99],[0,0,0]];
    let frost=[[236u8,247,254],[222,238,245],[129,148,162],[57,73,91]];
    let frost_night=frost.map(|[r,g,b]|{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]});
    for (date,hour,palette) in [(green,12,day),(green,22,night),(snow,12,frost),(snow,22,frost_night)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        for x in [24,25]{for i in 0..64{
            let actual=&pixels.get_pixel((x*32+24+i%8)as u32,(10*32+24+i/8)as u32).0[..3];
            assert_eq!(actual,palette[usize::from(mask[i]-b'0')],"native lower scree {x} at {hour} pixel {i}");
        }}
    }
    Ok(())
}

/// Three authentic private Shiner mushroom caps use the original Johto
/// ink and shape, but require explicit winter ownership at their native EB.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn shiner_native_three_mushrooms_gain_powder_and_keep_red_undersides() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnR15C00R00";let bank="mn_shiner_narrows";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Shiner native cap recipe")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Shiner native cap mask")?;
    let mask=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0xeb*16..0xec*16],&mask);let sites=[(8,4,0xc5),(2,10,0xcd),(14,12,0xd1)];
    let section=Section{map:name.into(),x:0,y:0,width:64,height:36};
    for (date,hour,frozen) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let mut p=if hour==22{[[123,115,198],[173,140,160],[125,78,109],[24,41,82]]}else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
        if frozen{(p[0],p[3])=if hour==22{([150,177,212],[21,42,90])}else{([236,247,254],[35,72,94])};}
        for (bx,by,b) in sites {
            assert_eq!(m.blocks[by*32+bx],b);assert_eq!(layout[usize::from(b)*16+8],0xeb);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|r|r=="WALL"));
            for y in 0..8 {for x in 0..8 {
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+x)as u32,(by*32+16+y)as u32).0[..3];
                assert_eq!(actual,p[i as usize],"Shiner cap ({bx},{by}) snow={frozen} hour={hour} glyph ({x},{y})");
            }}
        }
    }
    Ok(())
}

/// The frozen Mille Lacs west edge retains its exact navigation float chain,
/// not a glaring liquid-blue stripe inside the seasonal pressure ice.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn route18_native_frozen_west_buoy_chain_preserves_ring_masks() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnR18C00R00";let bank="mn_r18_shore";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Mille Lacs buoy recipes")?;
    let roles=&runtime.data().tilesets[bank].collision;
    let mut sites=Vec::new();for y in 20..24 {let b=m.blocks[y*32];let off=usize::from(b)*16;
        let (expected,recipe,collision)=if y==20{(0x30,[88,88,88,88,88,88,88,88,88,88,20,20,88,88,20,20],["BUOY","BUOY","BUOY","WATER"])}else{(0x34,[88,88,20,20,88,88,20,20,88,88,20,20,88,88,20,20],["BUOY","WATER","BUOY","WATER"])};
        assert_eq!(b,expected);assert_eq!(&layout[off..off+16],&recipe);assert!(roles[&format!("{b:02x}")].iter().map(String::as_str).eq(collision));
        for(i,&g)in recipe.iter().enumerate(){if g==88{sites.push((i%4*8,y*32+i/4*8));}}
    }
    assert_eq!(sites.len(),36);
    let mask=*b"0022222220023322222300322230013222301003220311032220333022220020";
    let day=[[115,198,247],[90,189,239],[49,148,222],[41,66,132]];let night=[[123,115,198],[41,41,140],[24,24,82],[0,0,0]];
    let frost=[[187,222,237],[177,207,224],[140,178,201],[77,119,155]];let frost_night=[[91,119,163],[82,112,155],[66,95,136],[42,70,114]];
    let section=Section{map:name.into(),x:0,y:0,width:64,height:88};
    for(date,hour,palette)in[(green,12,day),(green,22,night),(snow,12,frost),(snow,22,frost_night)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        for &(x,y) in &sites {for i in 0..64{assert_eq!(&pixels.get_pixel((x+i%8)as u32,(y+i/8)as u32).0[..3],&palette[usize::from(mask[i]-b'0')],"native west float {x},{y}, hour={hour}, pixel={i}");}}
    }
    Ok(())
}

/// Itasca's authored bridge is dry deck in the middle, with four real
/// surrounding WATER squares (16 glyphs) in the frozen basin. The old
/// summer stepping-stone decoration must not hide their native ice phase.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn itasca_native_crossing_exposed_water_uses_live_ice_without_changing_deck() -> Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{OverworldMapData,TilePosition}};
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnLakeItasca";let m=&runtime.data().maps[name];let bank="mn_headwaters";
    assert_eq!((m.attributes.width,m.attributes.height),(24,24));assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("native Itasca bridge")?;
    for (y,b,recipe) in [(12,0x91,[61,20,20,59,61,20,20,59,159,159,159,159,157,158,157,158]),(13,0x92,[195,195,195,195,159,159,159,159,61,20,20,59,61,20,20,59])] {
        assert_eq!(m.blocks[y*24+11],b);assert_eq!(&layout[usize::from(b)*16..usize::from(b)*16+16],&recipe);
    }
    let raw=OverworldMapData::from_attributes(name,&m.attributes,m.blocks.clone());let collision=runtime.data().tileset_collision(bank)?;
    for y in 24..28{for x in 22..24 {
        let q=TilePosition::new(x,y);let role=sample_raw_collision(&raw,&collision,q).unwrap().permission;
        if y==24||y==27{
            assert_eq!(role,permissions::WATER);assert!(winter_water::seasonal_raw_at(name,q,role));assert!(!winter_water::ice_hole(name,q,48,48));
            assert_eq!(winter_water::effective_permission(name,Phase::Open,q,48,48,role),permissions::WATER);
            assert_eq!(winter_water::effective_permission(name,Phase::Frozen,q,48,48,role),permissions::FLOOR);
            assert_eq!(winter_water::effective_permission(name,Phase::FrozenLocked,q,48,48,role),permissions::WALL);
        }else{
            assert_eq!(role,crystal_core::world::bridge::NORTH_SOUTH_DECK);
            for phase in [Phase::Open,Phase::Frozen,Phase::FrozenLocked]{assert_eq!(winter_water::effective_permission(name,phase,q,48,48,role),role);}
        }
    }}
    // The original outer bank at x21/24 is real FLOOR, while both
    // longitudinal neighbors are the same liquid channel or bridge deck.
    // The final LCD therefore adds legitimate contact shadow + gravel rim.
    for y in 23..=28 {for x in 21..=24 {
        let q=TilePosition::new(x,y);
        let expected=if x==21||x==24{permissions::FLOOR}
            else if matches!(y,25|26){crystal_core::world::bridge::NORTH_SOUTH_DECK}else{permissions::WATER};
        assert_eq!(sample_raw_collision(&raw,&collision,q).unwrap().permission,expected);
    }}
    assert_eq!(&layout[0x35*16..0x36*16],&[0x14;16]);
    assert_eq!(&layout[0x54*16..0x54*16+4],&[0x5c,0x4c,0x4c,0x4c]);
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("native Itasca bank relief")?;
    let mask=[0x5c,0xe2,0x78,0x3c,0x48,0x3c,0x97,0x7c,0x4b,0xbc,0xae,0x7d,0x5e,0xff,0xf9,0xe7];
    assert_eq!(&gfx[0x4c*16..0x4d*16],&mask);
    let rock=std::array::from_fn(|i|((mask[i/8*2]>>(7-i%8))&1)|(((mask[i/8*2+1]>>(7-i%8))&1)<<1));
    assert_eq!(super::super::minnesota_field_ink::lake_ice_chart(name),[0,0]);
    let section=Section{map:name.into(),x:0,y:0,width:48,height:48};
    for(date,hour,frozen)in[(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)]{
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;assert_eq!(pixels.dimensions(),(768,768));
        let ice=if hour==22{[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]}else{[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]};
        let shallows=if hour==22{[[19,69,128],[28,82,141],[39,95,145],[57,106,151]]}else{[[49,145,172],[73,173,192],[101,201,199],[146,223,207]]};
        for y in [384,432] {
            let mut iced=0;let mut warm=0;
            for dy in 0..16{for x in 352..384 {
                let rgb=&pixels.get_pixel(x,y+dy).0[..3];iced+=usize::from(ice.iter().any(|p|rgb==p));warm+=usize::from(shallows.iter().any(|p|rgb==p));
            }}
            if frozen{
                let mut expected_iced=0;
                for sy in y/8..y/8+2 {for sx in 44..48 {
                    let expected=super::super::floor_light::itasca_frozen_bridge_end_proof(sx as i32,sy as i32,hour==22,&rock);
                    for(i,&p)in expected.iter().enumerate(){
                        let at=(sx*8+(i%8)as u32,sy*8+(i/8)as u32);
                        assert_eq!(pixels.get_pixel(at.0,at.1).0[..3],p,"composed native frozen bridge edge {:?}, hour={hour}",at);
                        expected_iced+=usize::from(ice.contains(&p));
                    }
                }}
                assert_eq!(iced,expected_iced);
                // Confirm true interior pressure ice, not a uniform bank.
                assert!(expected_iced>=390&&expected_iced<512);
                assert_eq!(warm,0);
            }
            else{assert!(warm>=300,"original clear stepping-stone paint on strip {y}, hour={hour}: {warm}");}
        }
        // Existing bridge deck remains dimensional timber (snow on planks),
        // not repainted with the seasonal pressure ice field from its ends.
        let deck=(400..432).flat_map(|y|(352..384).map(move|x|(x,y))).filter(|&(x,y)|ice.iter().any(|v|pixels.get_pixel(x,y).0[..3]==*v)).count();
        assert!(deck<50,"native bridge must preserve timber deck independently");
    }Ok(())
}

/// The actual northern Route19 clear forest has nine original red 7f caps.
/// Unlike the southern transformed grove, these visible source shapes remain
/// in both climates and should gather powder only on their upper surfaces.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn route19_native_northern_nine_mushrooms_collect_powder() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnR19C00R00";let bank="mn_outdoor_johto_stairs";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Route19 native cap recipe")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Route19 native cap mask")?;
    let mask=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0x7f*16..0x80*16],&mask);
    let sites=[(24,4,0xab,8),(25,4,0xa9,8),(25,4,0xa9,10),(29,5,0xaa,8),(22,7,0xae,8),(22,7,0xae,10),(26,8,0xaa,8),(22,9,0xaa,8),(7,17,0xa8,10)];
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
    for (date,hour,frozen) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let mut p=if hour==22{[[123,115,198],[173,140,160],[125,78,109],[24,41,82]]}else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
        if frozen{(p[0],p[3])=if hour==22{([150,177,212],[21,42,90])}else{([236,247,254],[35,72,94])};}
        for (bx,by,b,j) in sites {
            assert_eq!(m.blocks[by*usize::from(m.attributes.width)+bx],b);assert_eq!(layout[usize::from(b)*16+j],0x7f);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|r|r=="WALL"));
            for y in 0..8 {for x in 0..8 {
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+j%4*8+x)as u32,(by*32+j/4*8+y)as u32).0[..3];
                assert_eq!(actual,p[i as usize],"Route19 cap ({bx},{by}) snow={frozen} hour={hour} glyph ({x},{y})");
            }}
        }
    }
    Ok(())
}

#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn mille_lacs_native_fourteen_caps_keep_observatory_lamp_and_powder() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnMilleLacs";let bank="mn_headwaters";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Mille Lacs native cap recipe")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Mille Lacs native cap mask")?;
    let mask=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0xe7*16..0xe8*16],&mask);
    let sites=[(11,3,0xb2,8),(5,4,0xb1,8),(5,4,0xb1,10),(5,5,0xb2,8),(1,7,0xb7,8),(1,7,0xb7,10),(3,9,0xb1,8),(3,9,0xb1,10),(4,11,0xb7,8),(4,11,0xb7,10),(2,12,0xb2,8),(2,15,0xb2,8),(3,17,0xb1,8),(3,17,0xb1,10)];
    assert_eq!(runtime.data().tilesets[bank].palette_map[0xe7],8);
    assert_eq!(m.blocks[3*usize::from(m.attributes.width)+8],0xa4);
    assert_eq!(layout[0xb1*16+8],0xe7);assert_eq!(layout[0xb1*16+10],0xe7);
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
    for (date,hour,frozen) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let mut p=if hour==22{[[123,115,198],[173,140,160],[125,78,109],[24,41,82]]}else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
        if frozen{(p[0],p[3])=if hour==22{([150,177,212],[21,42,90])}else{([236,247,254],[35,72,94])};}
        for (bx,by,b,j) in sites {
            assert_eq!(m.blocks[by*usize::from(m.attributes.width)+bx],b);assert_eq!(layout[usize::from(b)*16+j],0xe7);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|r|r=="WALL"));
            for y in 0..8 {for x in 0..8 {
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+j%4*8+x)as u32,(by*32+j/4*8+y)as u32).0[..3];
                let mut expected=p[i as usize];
                // Civic right-hand lantern: exact pool(346,114,12,12,GOLD,110).
                // Preserve the original dithered pool on every snowy pixel.
                if hour==22&&(bx,by,j)==(11,3,8){
                    let dx=x as i32+6;let dy=y as i32-2;
                    let radius=12i32.pow(4);let d=(dx*12).pow(2)+(dy*12).pow(2);
                    if d<radius{
                        let weight=((radius-d)*110/radius+16*((dx^dy)&1))/16*16;
                        for(c,lamp)in expected.iter_mut().zip([255,191,83]){
                            *c=(i32::from(*c)+(lamp-i32::from(*c))*weight/256)as u8;
                        }
                    }
                }
                assert_eq!(actual,expected,"Mille Lacs cap ({bx},{by}) snow={frozen} hour={hour} glyph ({x},{y})");
            }}
        }
    }
    Ok(())
}

/// The native Brainerd forest exposes nine caps; four raw donor glyphs
/// are hidden behind authored buildings and must stay their real roofs.

#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn former_shores_native_two_mushrooms_keep_clear_and_collect_powder() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnFormerShores";let bank="mn_prairie_headwaters";let m=&runtime.data().maps[name];assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Former Shores native cap recipe")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Former Shores native cap mask")?;
    let mask=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0xee*16..0xef*16],&mask);
    let sites=[(6,0,0xd6,8),(3,9,0xd6,8)];
    assert_eq!(&layout[0xd6*16..0xd7*16],&[254,253,254,253,250,249,250,249,238,237,246,245,236,235,242,241]);
    assert_eq!(runtime.data().tilesets[bank].palette_map[0xee],8);
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
    for (date,hour,frozen) in [(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        let mut p=if hour==22{[[123,115,198],[173,140,160],[125,78,109],[24,41,82]]}else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
        if frozen{(p[0],p[3])=if hour==22{([150,177,212],[21,42,90])}else{([236,247,254],[35,72,94])};}
        for (bx,by,b,j) in sites {
            assert_eq!(m.blocks[by*usize::from(m.attributes.width)+bx],b);assert_eq!(layout[usize::from(b)*16+j],0xee);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|r|r=="WALL"));
            for y in 0..8 {for x in 0..8 {
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+j%4*8+x)as u32,(by*32+j/4*8+y)as u32).0[..3];
                assert_eq!(actual,p[i as usize],"Former Shores cap ({bx},{by}) snow={frozen} hour={hour} glyph ({x},{y})");
            }}
        }
    }
    Ok(())
}

/// The native Brainerd forest exposes nine caps; four raw donor glyphs
/// are hidden behind authored buildings and must stay their real roofs.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn brainerd_native_nine_visible_mushrooms_keep_summer_and_winter_caps() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnBrainerd";let bank="mn_outdoor_johto_stairs";let m=&runtime.data().maps[name];
    assert_eq!((m.attributes.width,m.attributes.height),(32,24));assert_eq!(m.attributes.tileset_name,bank);
    let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("Brainerd native cap recipe")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{bank}.2bpp")).context("Brainerd native cap mask")?;
    let mask=[0xff,0xff,0xff,0xff,0xff,0xe7,0xeb,0xc7,0xd3,0xef,0xef,0xfc,0xfd,0xb8,0xba,0xfd];
    assert_eq!(&gfx[0x7f*16..0x80*16],&mask);
    let sites=[(18,3,0xaa,8),(14,15,0xaa,8),(20,21,0xaa,8),(6,4,0xab,8),(2,6,0xa9,8),(2,6,0xa9,10),(18,22,0xa9,8),(18,22,0xa9,10),(8,8,0xa8,10)];
    // The hosted preimage contains four cap donor glyphs, but the
    // materialized streets intentionally pave row5/x6..15 and install
    // the Quilt House at [18..=19,16]. Preserve their visible real art.
    let hidden=[(9,5,0x01,0xa9,8),(9,5,0x01,0xa9,10),(19,16,0x98,0xae,8),(19,16,0x98,0xae,10)];
    let section=Section{map:name.into(),x:0,y:0,width:64,height:48};
    for(date,hour,frozen)in[(green,12,false),(green,22,false),(snow,12,true),(snow,22,true)]{
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
        assert_eq!(pixels.dimensions(),(1024,768));
        let mut p=if hour==22{[[123,115,198],[173,140,160],[125,78,109],[24,41,82]]}else{[[222,255,222],[255,199,133],[205,76,71],[112,43,60]]};
        if frozen{(p[0],p[3])=if hour==22{([150,177,212],[21,42,90])}else{([236,247,254],[35,72,94])};}
        let mut exact=0;
        for(bx,by,b,j)in sites {
            assert_eq!(m.blocks[by*32+bx],b);assert_eq!(layout[usize::from(b)*16+j],0x7f);
            assert!(runtime.data().tilesets[bank].collision[&format!("{b:02x}")].iter().all(|r|r=="WALL"));
            for y in 0..8{for x in 0..8 {
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+j%4*8+x)as u32,(by*32+j/4*8+y)as u32).0[..3];
                if actual==p[i as usize]{exact+=1;}else{
                    // Exact existing clear-night decor overlap in the SW corner.
                    assert!(!frozen&&hour==22&&(bx,by,j)==(18,22,8)&&[(0,6),(0,7),(1,7)].contains(&(x,y)),"Brainerd cap {bx},{by},{j} {x},{y} snow={frozen} hour={hour}");
                }
            }}
        }
        assert!(exact>=if !frozen&&hour==22{573}else{576});
        for(bx,by,installed,donor,j)in hidden {
            assert_eq!(m.blocks[by*32+bx],installed);
            assert_eq!(layout[(donor as usize)*16+j],0x7f);
            assert!(runtime.data().tilesets[bank].collision[&format!("{installed:02x}")].iter()
                .all(|r|r==if installed==0x01{"FLOOR"}else{"WALL"}));
            let mut exact=0;
            for y in 0..8{for x in 0..8{
                let mut i=((mask[y*2]>>(7-x))&1)|(((mask[y*2+1]>>(7-x))&1)<<1);
                if frozen&&i==1&&[(3,2),(4,2),(2,3),(6,5),(7,5),(1,6),(5,6)].contains(&(x,y)){i=0;}
                let actual=&pixels.get_pixel((bx*32+j%4*8+x)as u32,(by*32+j/4*8+y)as u32).0[..3];
                if actual==p[i as usize]{exact+=1;}
            }}assert!(exact<8,"original building donor became a visible mushroom");
        }
    }
    Ok(())
}

/// A single source stone foreground glyph of the upper Fen pond shares
/// its movement square with a HEADBUTT_TREE. Frost its real visible stone
/// without modifying any native tree role or the visible green season.
#[test]
#[ignore="requires MN_BADGE_TRAILS_PACK"]
fn fen_native_headbutt_bank_stone_gathers_snow_without_role_change() -> Result<()> {
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;let name="MnLayeredFen";let m=&runtime.data().maps[name];
    assert_eq!((m.attributes.width,m.attributes.height),(20,13));assert_eq!(m.attributes.tileset_name,"johto");
    assert_eq!(m.blocks[6*20+6],0xc2);
    let layout=runtime.runtime_file("data/tilesets/johto_metatiles.bin").context("Fen native tree bank")?;
    assert_eq!(&layout[0xc2*16..0xc3*16],&[117,224,30,31,5,226,62,63,30,31,30,31,62,63,62,63]);
    assert!(runtime.data().tilesets["johto"].collision["c2"].iter().all(|r|r=="HEADBUTT_TREE"));
    let mask=*b"3101122330000033130003332133323212232331013233200133321033321000";
    let day=[[255,222,148],[222,165,82],[173,107,66],[82,57,57]];let night=[[123,115,198],[99,74,123],[66,33,41],[0,0,0]];
    let frost=[[232u8,246,252],[194,204,210],[120,140,158],[64,83,109]];
    let frost_night=frost.map(|[r,g,b]|{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]});
    let section=Section{map:name.into(),x:0,y:0,width:40,height:26};
    for(date,hour,palette)in[(green,12,day),(green,22,night),(snow,12,frost),(snow,22,frost_night)] {
        let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;assert_eq!(pixels.dimensions(),(640,416));
        for i in 0..64{assert_eq!(&pixels.get_pixel(192+i as u32%8,192+i as u32/8).0[..3],&palette[usize::from(mask[i]-b'0')],"native Fen stone pixel {i} hour={hour}");}
    }
    Ok(())
}

/// Native animated flower beds remain FLOOR with their original composited
/// transparent backing, but actual route regions no longer all grow red roses.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_flowers_native_distinct_route_beds_and_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    const BED:[u8;16]=[5,5,5,5,5,3,5,3,3,5,3,5,5,5,5,5];
    let mut regional=std::collections::BTreeSet::new();
    for name in ["MnR01C00R00","MnR11C00R01","MnR16C01R00","MnStaplesRailJunction","MnRochester"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let e=m.attributes.environment.as_deref().context("flower bed environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("flower bed layout")?;
        let mut patches=Vec::new();for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];if g==BED&&r.iter().all(|v|v=="FLOOR"){for j in [5,7,8,10]{patches.push(((i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}}}
        ensure!(patches.len()>=4,"authenticated flower beds missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let time=if hour==12{"day"}else{"nite"};let mut hits=0;let mut accent=0;
            for &(gx,gy)in &patches{let p=minnesota_field_ink::regional_flower_native_proof(name,e,gx,gy,time).context("flower palette")?;if !frozen&&hour==12{regional.insert(p);}for i in 0..64{let c=&pixels.get_pixel((gx*8+i%8)as u32,(gy*8+i/8)as u32).0[..3];if let Some(index)=p.iter().position(|v|v.as_slice()==c){hits+=1;accent+=usize::from(index==2);}}}
            eprintln!("{name} {period}: {hits}/{} native local petal pixels, {accent} interior accents",patches.len()*64);
            if !frozen&&hour==12{ensure!(hits>patches.len()*16,"native floor bed is still the identical stock rose color");}
            if frozen{ensure!(hits<patches.len()*8,"dry petal pigment leaked into winter");}
            if let Some(dir)=env::var_os("NORTHSTAR_REGIONAL_FLOWER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    assert!(regional.len()>=3);Ok(())
}

/// Private seasonal banks packed authentic flower beds into green palette
/// donor addresses. The native thaw blooms should now be visible but never
/// affect the original movement, collision, or frozen ground.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn private_flower_beds_native_thaw_blooms_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,lawn,flower) in [("MnR08C00R00",0xe4,0xe5),("MnR09C01R01",0xea,0xeb),("MnR10C00R00",0xe4,0xe5),("MnR14C00R00",0xe4,0xe5),("MnR20C00R01",0xe4,0xe5)]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let e=m.attributes.environment.as_deref().context("private bed environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("private flower layout")?;
        let bed=[lawn,lawn,lawn,lawn,lawn,flower,lawn,flower,flower,lawn,flower,lawn,lawn,lawn,lawn,lawn];
        let mut patches=Vec::new();
        for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];if g==bed&&r.iter().all(|v|v=="FLOOR"){for j in [5,7,8,10]{patches.push(((i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}}}
        ensure!(patches.len()>=4,"native private bed missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let time=if hour==12{"day"}else{"nite"};let (mut hits,mut accent)=(0usize,0usize);
            for &(gx,gy)in &patches{
                let p=minnesota_field_ink::regional_flower_native_proof(name,e,gx,gy,time).context("private bloom pigment")?;
                for i in 0..64 {let c=&pixels.get_pixel((gx*8+i%8)as u32,(gy*8+i/8)as u32).0[..3];if let Some(index)=p.iter().position(|v|v.as_slice()==c){hits+=1;accent+=usize::from(index==2);}}
            }
            eprintln!("{name} {period}: native local private blooms {hits}/{}; accents {accent}",patches.len()*64);
            if frozen{ensure!(hits<patches.len()*8,"thaw private blossom color leaked into snow");}
            else {ensure!(hits>patches.len()*25&&accent>0,"private bloom remains camouflaged green");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRIVATE_FLOWER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Private winter-bank forests keep their own actual source families. Thawed
/// crowns use geographic species, not generic source snow shapes; snow art
/// and original WALL / interaction geometry remain independent.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_private_canopies_native_thaw_species_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnR09C00R00","MnR12C00R00","MnR17C00R00","MnR20C00R00"] {
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("native private canopy environment")?;
        let bank=&m.attributes.tileset_name;let roles=&runtime.data().tilesets[bank].collision;let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("native private canopy layout")?;
        let mut forest=Vec::new();for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];if r.iter().map(String::as_str).eq(["WALL";4])&&(0..4).all(|q|{let a=q/2*8+q%2*2;minnesota_field_ink::regional_private_canopy_proof(bank,[g[a],g[a+1],g[a+4],g[a+5]])}){forest.push(((i%w*32)as u32,(i/w*32)as u32));}}
        ensure!(forest.len()>=8,"actual private source forest sections missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let palette=minnesota_field_ink::regional_canopy_proof_palette(name,env,clock).context("native clear crown pigment")?;
            let(mut total,mut hits)=(0usize,0usize);let mut patterns=std::collections::BTreeSet::new();for &(left,top)in &forest{let mut p=Vec::new();for y in top+4..top+28{for x in left+4..left+28{let color=&pixels.get_pixel(x,y).0[..3];total+=1;if let Some(i)=palette[1..].iter().position(|a|a.as_slice()==color){hits+=1;p.push(i+1)}else{p.push(0)}}}patterns.insert(p);}
            eprintln!("{name} {period}: actual private clear canopy pigments {hits}/{total}, distinct patterns {}",patterns.len());
            if !frozen&&hour==12{ensure!(hits>total/3&&patterns.len()>5,"actual private native source failed regional crown binding");}if frozen{ensure!(hits<total/8,"private clear crown pigment leaked into winter");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRIVATE_CANOPY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Connected Mille Lacs/Route18 native dry stone has one coherent winter
/// material, and its shared dock planks retain fishing paths and seams.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn mille_lacs_native_dry_rim_and_shared_pier_have_matching_winter_material() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,blocks) in [("MnR18C00R00",vec![0x9d,0x9e,0x9f,0xa1,0xa8]),("MnR18C01R00",vec![0xad,0xae,0xaf,0xb0,0xb1,0xb2]),("MnMilleLacs",vec![0x96,0x97,0x98,0x99,0x9b,0x9c,0x9e,0x9f])] {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native lake rim source")?;
        let mut rims=Vec::new();let mut planks=Vec::new();let mut water=Vec::new();for y in 0..h*4 {for x in 0..w*4 {
            let block=original[y/4*w+x/4];let g=layout[block as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{block:02x}")][y%4/2*2+x%4/2].as_str();let pos=(x as u32*8,y as u32*8);
            if blocks.contains(&block)&&matches!(g,0x2b..=0x2d|0x3b..=0x3d|0x4b..=0x4d|0x5c|0x5d)&&ts.palette_map[g as usize]==5 {if role=="FLOOR"{rims.push((pos.0,pos.1,g));}else if role=="WATER"{water.push(pos);}}
            if name=="MnMilleLacs"&&block==0x88&&matches!(g,157|158)&&role=="FLOOR" {planks.push(pos);}
        }}
        ensure!(rims.len()>8,"actual native dry rim {name}");if name=="MnMilleLacs"{ensure!(planks.len()>=32,"actual shared native dock");}
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22] {let mut actors=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut actors)?;let mut actors=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut actors)?;
            let tint=|[r,g,b]:[u8;3]|if hour==12 {[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
            let original_pal=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
            let cap=[[232,246,252],[205,222,230],[137,157,170],[82,104,125]].map(tint);let face=[[221,235,242],[182,198,209],[123,145,160],[68,88,108]].map(tint);let mut stone=0;
            for &(x,y,g) in &rims {let pal=if matches!(g,0x2b..=0x2d|0x5c|0x5d){cap}else{face};let mut indices=Vec::new();for i in 0..64 {let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(k)=original_pal.iter().position(|c|p[..3]==*c){indices.push(k);}else{break;}}
                if indices.len()!=64 {continue;}let authentic=(0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==pal[indices[i as usize]]);if authentic{stone+=1;}
            }
            let powder=tint([224,238,246]);let mut docked=0;for &(x,y)in &planks{if (0..64).any(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==powder){docked+=1;}}
            ensure!(stone>5,"native warm dry stone was not coherently coated {name} {hour}, exact shape count={stone}");if name=="MnMilleLacs"{ensure!(docked>18,"shared fishing pier did not get powder {docked}");}
            ensure!(water.iter().all(|&(x,y)|!(0..64).all(|i|cap.iter().chain(face.iter()).any(|c|frozen.get_pixel(x+i%8,y+i/8).0[..3]==*c))),"dry rim overwrote actual lake water {name}");
            if let Some(dir)=env::var_os("NORTHSTAR_MILLE_RIM_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native dry rim changed collision {name}");
    }Ok(())
}

/// The late-game Boundary Waters' original lake pier and survey deck both
/// use authentic winter wood while retaining the original native joints.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn boundary_waters_native_fishing_pier_and_survey_boardwalk_have_real_winter_wood() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnBoundaryWaters";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Boundary Waters pier source")?;
    let blocks=[0x85,0x86,0xc8,0xc9,0xcc,0xce,0xcf,0xea];ensure!(map.attributes.tileset_name=="mn_boundary_safari"&&ts.palette_map.get(0xc8..0xd2)==Some(&[13;10]),"native ten-piece deck palette");
    let mut board=Vec::new();let mut protected=Vec::new();for y in 0..h*4 {for x in 0..w*4 {let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2].as_str();let xy=(x as u32*8,y as u32*8);
        if blocks.contains(&b)&&matches!(g,0xc8..=0xd1){if role=="FLOOR"{board.push(xy);}else {protected.push(xy);}}
    }}
    ensure!(board.len()>=150,"actual original lake and boardwalk deck area");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {let mut actors=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut actors)?;let mut actors=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut actors)?;
        let old=if hour==12 {[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let new=if hour==12 {[[224,238,246],[211,198,172],[164,148,140],[88,89,103]]}else{[[106,117,210],[98,95,168],[73,67,117],[29,36,75]]};
        let mut changed=0;let mut snowy=0;let mut main=0;let mut survey=0;let mut variants=std::collections::BTreeSet::new();
        for &(x,y) in &board {let mut indices=Vec::new();let mut art=Vec::new();for i in 0..64 {let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(k)=old.iter().position(|c|p[..3]==*c){indices.push(k);}else{break;}let p=frozen.get_pixel(x+i%8,y+i/8).0;art.push([p[0],p[1],p[2]]);}
            if indices.len()!=64||!art.iter().all(|c|new.contains(c)){continue;}if art.iter().any(|&c|c==new[0]){snowy+=1;if x<520{main+=1;}else{survey+=1;}}
            for i in 0..64 {if indices[i]>=2 {assert_eq!(art[i],new[indices[i]],"winter pier dark join or timber grain lost");}else {assert!(art[i]==new[0]||art[i]==new[1]);}}
            changed+=1;variants.insert(art);
        }
        let leaked=protected.iter().filter(|&&(x,y)|(0..64).any(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==new[0])).count();
        ensure!(changed>80&&snowy>70&&main>20&&survey>20&&variants.len()>40&&leaked==0,"Boundary Waters native winter deck hour={hour}, changed={changed}, snowy={snowy}, lake={main}, survey={survey}, motifs={}, nonfloor leakage={leaked}",variants.len());
        if let Some(dir)=env::var_os("NORTHSTAR_BOUNDARY_PIER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native pier role/footprint changed");Ok(())
}

/// The private seasonal banks relocate the exact historic encounter-blade
/// indices rather than defining a new collision or animated shape. Native
/// clear previews must use local blade ink even at these private addresses.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn regional_private_grass_native_thaw_blades_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    const SOURCE:[u8;64]=[0,0,0,0,0,0,0,0,0,2,0,0,0,2,0,0,2,0,2,0,2,0,2,0,2,1,1,2,1,1,2,0,0,2,1,2,1,2,0,0,0,2,2,1,2,2,0,0,1,1,2,2,2,1,1,0,0,1,1,2,1,1,0,0];
    const RUSH:[u8;64]=[0,0,0,0,0,0,0,0,0,2,0,0,0,2,0,0,2,0,2,0,2,0,2,0,2,1,1,2,1,1,2,0,0,2,1,1,2,1,2,0,1,2,1,1,2,1,2,1,1,1,2,1,2,2,1,1,0,1,1,2,2,1,1,0];
    for name in ["MnR09C00R00","MnR12C00R00","MnR17C00R00","MnR20C00R00","MnR15C00R00"]{
        let original_mask=if name=="MnR15C00R00"{&RUSH}else{&SOURCE};
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let e=m.attributes.environment.as_deref().context("private blade environment")?;let bank=&m.attributes.tileset_name;
        let roles=&runtime.data().tilesets[bank].collision;let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).context("private blade layout")?;
        let mut patches=Vec::new();for(i,&b)in m.blocks.iter().enumerate(){let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];for j in 0..16{if minnesota_field_ink::regional_private_grass_glyph_proof(bank,g[j])&&r[j/8*2+(j%4)/2]=="TALL_GRASS"{patches.push(((i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}}}
        ensure!(patches.len()>20,"authenticated private encounter blades missing in {name}");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let clock=if hour==12{"day"}else{"nite"};let(mut total,mut hits,mut accent)=(0usize,0usize,0usize);
            for &(gx,gy) in &patches{let(indices,palette)=minnesota_field_ink::regional_grass_native_proof(name,e,gx,gy,clock).context("private blade native ink proof")?;for(i,(&a,&b))in indices.iter().zip(original_mask).enumerate(){assert_eq!(a==0,b==0);if a==0{continue;}let color=&pixels.get_pixel((gx*8+(i%8)as i32)as u32,(gy*8+(i/8)as i32)as u32).0[..3];total+=1;if palette[usize::from(a-1)].as_slice()==color{hits+=1;accent+=usize::from(a!=b);}}}
            eprintln!("{name} {period}: {hits}/{total} private native blade pixels, {accent} actual new internal ink hits");
            if !frozen&&hour==12{ensure!(hits>total/2&&accent>total/100,"regional ink did not reach actual private encounter blades");}if frozen{ensure!(hits<total/8,"clear private grass leaked into snow");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRIVATE_GRASS_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}

/// Original late-route cliff lips and stair-side abutments are visible
/// stone, not an extra stair, hop, wall, tree, or walking rule.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn native_mixed_ledge_and_stair_rock_matches_winter_cliff_without_changing_treads() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,blocks,min) in [("MnR19C00R00",vec![0x56,0x80,0xd3],15),("MnBrainerd",vec![0x80],4),("MnR07C00R01",vec![0x75],4),("MnDetroitLakesApproach",vec![0x56],4),("MnLakeItasca",vec![0x56],4),("MnMississippiLowerWoodsC01R01",vec![0x56],4),("MnMississippiConfluenceC02R00",vec![0x56],3),("MnPreservePineEntry",vec![0x56],4)] {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native mixed ledge source")?;
        let mut stones=Vec::new();let mut other=Vec::new();for y in 0..h*4{for x in 0..w*4{let b=original[y/4*w+x/4];if !blocks.contains(&b){continue;}let g=layout[b as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2].as_str();let p=(x as u32*8,y as u32*8);
            if matches!(g,0x3d|0x4c|0x4d)&&role=="WALL"&&ts.palette_map[g as usize]==5 {stones.push(p);}else{other.push(p);}
        }}
        ensure!(stones.len()>=min,"original native mixed ledge rock {name}");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22]{let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};let old=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};let rock=[[205,215,213],[166,178,185],[123,138,150],[76,101,122]].map(tint);
            let mut matching=0;for &(x,y)in &stones{let mut shape=Vec::new();for i in 0..64{let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(k)=old.iter().position(|c|p[..3]==*c){shape.push(k);}else{break;}}
                if shape.len()!=64{continue;}if (0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==rock[shape[i as usize]]){matching+=1;}}
            ensure!(matching>=min.min(stones.len()),"native stair/ledge summer rock remains {name} hour={hour}, verified={matching}");
            ensure!(other.iter().all(|&(x,y)|!(0..64).all(|i|rock.iter().any(|c|frozen.get_pixel(x+i%8,y+i/8).0[..3]==*c))),"native tread or grass got ledge material {name}");
            if let Some(dir)=env::var_os("NORTHSTAR_MIXED_LEDGE_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native ledge altered movement geometry {name}");
    }Ok(())
}

/// Duluth's terraced streets retain the original physical cliff corners
/// and native stair steps, but no longer switch to summer ochre at a join.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_native_terrace_corners_and_stair_abutments_match_surrounding_winter_stone() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnDuluth";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Duluth terrace source")?;
    let blocks=[0x6a,0x6b,0x8d,0x8e,0x8f,0x90];ensure!(map.attributes.tileset_name=="mn_duluth_expanded" && ts.palette_map[0xa4]==13 && ts.palette_map[0xa5]==8 && ts.palette_map[0xa6]==8,"actual separate stair/rock source palette");
    let mut stone=Vec::new();let mut treads=Vec::new();for y in 0..h*4 {for x in 0..w*4 {let b=original[y/4*w+x/4];if !blocks.contains(&b){continue;}
        let g=layout[b as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2].as_str();let p=(x as u32*8,y as u32*8);
        if matches!(g,0x2b..=0x2d|0x3b|0x3d|0xa4|0xa7|0xa8)&&matches!(role,"WALL"|"UP_WALL"){stone.push((p.0,p.1,g));}
        if matches!(g,0xa5|0xa6)&&role=="FLOOR"{treads.push(p);}
    }}
    ensure!(stone.len()>=130&&treads.len()>30,"actual native Duluth terrace/stairs");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
        let old=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};let cap=[[232,246,252],[205,222,230],[137,157,170],[82,104,125]].map(tint);let face=[[197,205,204],[166,168,165],[126,133,137],[73,91,108]].map(tint);let mut corners=0;let mut abutments=0;
        for &(x,y,g) in &stone {let pal=if matches!(g,0x2b..=0x2d){cap}else{face};let mut indices=Vec::new();for i in 0..64 {let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(k)=old.iter().position(|c|p[..3]==*c){indices.push(k);}else{break;}}
            if indices.len()!=64 {continue;}if (0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==pal[indices[i as usize]]) {if matches!(g,0xa4|0xa7|0xa8){abutments+=1;}else{corners+=1;}}}
        ensure!(corners>75&&abutments>30,"actual native corner/stair summer stone remains hour={hour}, corners={corners}, abutments={abutments}");
        ensure!(treads.iter().all(|&(x,y)|!(0..64).all(|i|cap.iter().chain(face.iter()).any(|c|frozen.get_pixel(x+i%8,y+i/8).0[..3]==*c))),"winter granite replaced actual stair tread");
        if let Some(dir)=env::var_os("NORTHSTAR_DULUTH_TERRACE_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native terrace/stairs collision changed");Ok(())
}

/// Two specific ancient beach ridge and farming branch terrains retain their
/// original physical geometry while exposing native stratified/clod grain.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn prairie_geology_native_ancient_shores_and_field_furrows_in_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for name in ["MnFormerShores","MnFieldMargin"]{
        let m=&runtime.data().maps[name];let original=m.blocks.clone();let w=usize::from(m.attributes.width);let env=m.attributes.environment.as_deref().context("prairie source environment")?;
        let roles=&runtime.data().tilesets[&m.attributes.tileset_name].collision;
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",m.attributes.tileset_name)).context("prairie source layout")?;
        let mut patches=Vec::new();
        for(i,&b)in m.blocks.iter().enumerate(){
            let g=&layout[usize::from(b)*16..(usize::from(b)+1)*16];let r=&roles[&format!("{b:02x}")];
            for j in 0..16 {
                let role=r[j/8*2+(j%4)/2].as_str();
                let eligible=if name=="MnFormerShores"{matches!(b,0x8f..=0xd4)&&g[j]==0x3c&&matches!(role,"FLOOR"|"UP_WALL")}else{matches!(b,0xfa..=0xfc)&&matches!(g[j],0x3c|0x60)&&role=="FLOOR"};
                if eligible{patches.push((g[j],(i%w*4+j%4)as i32,(i/w*4+j/4)as i32));}
            }
        }
        ensure!(patches.len()>100,"native geological branch source lost");
        let section=Section{map:name.into(),x:0,y:0,width:i32::from(m.attributes.width)*2,height:i32::from(m.attributes.height)*2};
        const ROCK:&[u8;64]=b"1110101112010112101011111101111121111212111121211111121212111111";
        const FIELD:&[u8;64]=b"1111111111112111111111111211111111111111111111211111111111111111";
        for(period,date,hour,frozen)in[("day",green,12,false),("night",green,22,false),("snow-day",snow,12,true),("snow-night",snow,22,true)]{
            let mut actors=actors::Layer::new(section.width,section.height);let pixels=section.render(&root,&runtime,date,hour,&mut actors)?;
            let palette=if hour==22{[[123,115,198],[99,74,123],[66,33,41]]}else if name=="MnFieldMargin"{[[239,198,115],[222,165,82],[173,107,66]]}else{[[239,198,115],[222,165,82],[198,140,74]]};
            let(mut changed,mut hits)=(0usize,0usize);
            for &(g,x,y) in &patches{
                let indices=minnesota_field_ink::regional_gravel_native_proof(name,env,x,y);
                let old=if g==0x60{FIELD}else{ROCK};
                for(j,(&want,&was))in indices.iter().zip(old).enumerate(){if want!=was-b'0'{
                    changed+=1;hits+=usize::from(palette[usize::from(want)].as_slice()==&pixels.get_pixel((x*8+j as i32%8)as u32,(y*8+j as i32/8)as u32).0[..3]);
                }}
            }
            eprintln!("{name} {period}: changed authored sediment/furrow grains {hits}/{changed}");
            if frozen{ensure!(hits<changed/2,"clear geological art leaked into frozen ground");}else{ensure!(changed>100&&hits>changed*2/3,"native sediment/furrow grain missing");}
            if let Some(dir)=env::var_os("NORTHSTAR_PRAIRIE_GEOLOGY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-{period}.png")),pixels)?;}
        }
        assert_eq!(runtime.data().maps[name].blocks,original);
    }
    Ok(())
}



/// Route15's native public fishing dock, stone rim, and the tiny dry
/// backing aliases match the frozen lake. The covered bridge is separate.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn shiner_route15_native_fishing_pier_and_stone_rim_have_coherent_winter_ground() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnR15C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Shiner source")?;
    ensure!(map.attributes.tileset_name=="mn_shiner_narrows"&&ts.collision["47"]==["HOP_RIGHT","WALL","HOP_RIGHT","WALL"]&&ts.collision["8d"]==["FLOOR";4],"authentic original Shiner geometry");
    let mut cells=Vec::new();let mut covered=Vec::new();for y in 0..h*4{for x in 0..w*4{let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2].as_str();let p=(x as u32*8,y as u32*8);
        let kind=if matches!(b,0x07|0x47|0x5b)&&matches!(g,0x24|0x34|0x37)&&role=="WALL"{Some(0)}else if matches!(b,0x8b..=0x8d)&&matches!(g,0x60..=0x67|0x6e|0x6f)&&role=="FLOOR"{Some(1)}else if(b==0x47&&g==0x0d&&role=="WALL")||(b==0x8d&&g==0x23&&role=="FLOOR"){Some(2)}else{None};
        if let Some(k)=kind{cells.push((p.0,p.1,k));}if matches!(g,0x60..=0x67|0x6e|0x6f)&&role=="BRIDGE_NS_DECK"{covered.push(p);}
    }}
    ensure!(cells.len()>=80&&!covered.is_empty(),"actual native exposed pier and separate covered bridge");let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22]{let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
        let warm=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};let pale=if hour==12{[[255,247,206],[214,189,148],[148,123,107],[74,57,66]]}else{[[165,156,214],[123,115,173],[82,74,132],[33,33,66]]};let stone=[[219,236,242],[174,195,201],[117,142,151],[56,86,105]].map(tint);let backing=[[213,228,239],[177,201,222],[152,181,208],[79,107,138]].map(tint);let timber=if hour==12{[[224,238,246],[211,198,172],[164,148,140],[88,89,103]]}else{[[106,117,210],[98,95,168],[73,67,117],[29,36,75]]};let mut counts=[0;3];
        for &(x,y,k)in &cells{let pal=if k==2{pale}else{warm};let target=match k{0=>stone,1=>timber,_=>backing};let mut indices=Vec::new();for i in 0..64{let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(q)=pal.iter().position(|c|p[..3]==*c){indices.push(q);}else{break;}}
            if indices.len()!=64{continue;}let matched=(0..64).all(|i|{let px=frozen.get_pixel(x+i%8,y+i/8).0;let q=indices[i as usize];if k==1&&q==1{px[..3]==target[0]||px[..3]==target[1]}else{px[..3]==target[q]}});if matched{counts[k]+=1;}
        }
        ensure!(counts[0]>=24&&counts[1]>=32&&counts[2]>=16,"actual native Route15 seasonal mismatch hour={hour}, verified {counts:?}");
        ensure!(covered.iter().all(|&(x,y)|!(0..64).all(|i|timber.iter().any(|c|frozen.get_pixel(x+i%8,y+i/8).0[..3]==*c))),"exposed fishing pier artist leaked into covered bridge deck");
        if let Some(dir)=env::var_os("NORTHSTAR_SHINER_WINTER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Shiner collision changed");Ok(())
}

/// The original Route15 bridge has a covered gallery. Exposed roof tin,
/// ventilator cap, two windward thresholds and the near railing tops collect
/// snow; every sheltered floor, support, brace and red railing face remains dry.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn shiner_native_covered_bridge_roof_collects_snow_without_changing_gallery() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnR15C00R00";
    let map=&runtime.data().maps[name];
    let original=map.blocks.clone();
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    ensure!(map.attributes.tileset_name=="mn_shiner_narrows","native Shiner bank");
    for y in 25..31 {for x in 38..46 {
        let b=original[y/2*usize::from(map.attributes.width)+x/2];
        let role=&ts.collision[&format!("{b:02x}")][(y%2)*2+x%2];
        ensure!(role==if y==25||y==30{"BRIDGE_NS_RAIL"}else{"BRIDGE_NS_DECK"},"native covered bridge role {x},{y}");
    }}
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(map.attributes.width)*2,height:i32::from(map.attributes.height)*2};
    for hour in [12,22] {
        let mut a=actors::Layer::new(section.width,section.height);
        let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);
        let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{[r/2,g/2+g/16,b/2+b/4+26]};
        let sample=|im:&image::RgbaImage,x:u32,y:u32|im.get_pixel(608+x,400+y).0;
        ensure!(sample(&clear,8,2)[..3]==tint([49,83,105]),"clear tin altered hour {hour}");
        ensure!(sample(&frozen,8,2)[..3]==tint([243,250,254]),"snow not accumulated on exposed tin hour {hour}");
        ensure!(sample(&clear,65,4)[..3]==tint([49,83,105]),"clear ventilator cap altered");
        ensure!(sample(&frozen,65,4)[..3]==tint([240,249,252]),"snow cap missing");
        let mut changes=0;
        for y in 0..16 {for x in 0..128 {if sample(&clear,x,y)!=sample(&frozen,x,y){changes+=1;}}}
        ensure!(changes>=1300,"native snow roof changed only {changes} opaque pixels");
        // The authored snow pass now permits narrow outdoor threshold drift
        // and two exposed double-line near railing caps, neither of which is
        // the sheltered floor. Assert their EXACT colours and painter masks;
        // every other pixel remains byte-identical (not a tolerance or crop).
        let mut exposed=[0usize;2];let mut dry=0usize;
        let supports=[1u32,32,63,94,124];
        for y in 56u32..96 {for x in 0u32..128 {
            let edge=x.min(127-x);let drift=4+(y*7+y/5)%7;
            let support=supports.iter().any(|&u|(u..u+4).contains(&x));
            let brace=supports.iter().any(|&u|{let k=x.abs_diff(u+1);k<13&&(69+k..=72+k).contains(&y)});
            let bolt=x>=2&&(x-2)%8==0&&(72..=73).contains(&y);
            let cap=match y {
                78=>Some(([255,229,174],[233,246,251])),
                79 if !support=>Some(([166,104,68],[168,196,208])),
                91 if !support=>Some(([255,197,119],[220,235,241])),
                92 if !support=>Some(([166,104,68],[145,170,184])),
                _=>None,
            };
            let threshold=if (56..=76).contains(&y)&&edge<drift&&!support&&!brace&&!bolt {
                let sun=edge<9||(x+y/2)%32<17;
                let grain=(y+3*x+x/8*29)%41;
                let old=match (x%8,grain,sun) {
                    (0,_,_)=>[97,47,50],(1,0..=28,true)=>[255,197,119],
                    (2..=5,0..=3,_)=>[136,80,57],(_,_,true)=>[232,160,100],
                    (1,_,false)=>[207,133,82],_=>[166,104,68],
                };
                let new=if x%8==0{[147,169,182]}else if edge==drift-1{[198,220,229]}else{[229,242,247]};
                Some((old,new))
            }else{None};
            if let Some((old,new))=cap.or(threshold) {
                exposed[usize::from(cap.is_none())]+=1;
                let old=if hour==22&&old==[255,229,174]{[255,205,107]}else{tint(old)};
                ensure!(sample(&clear,x,y)[..3]==old,"native exposed bridge clear ink ({x},{y}) hour {hour}");
                ensure!(sample(&frozen,x,y)[..3]==tint(new),"native exposed bridge snow ink ({x},{y}) hour {hour}");
                ensure!(sample(&clear,x,y)!=sample(&frozen,x,y),"native exposed bridge did not accumulate snow");
            }else{
                dry+=1;
                ensure!(sample(&clear,x,y)==sample(&frozen,x,y),"sheltered gallery/timberwork changed ({x},{y}) hour {hour}");
            }
        }}
        ensure!(exposed==[452,147]&&dry==4521,"exact exposed/sheltered gallery footprint {exposed:?}/{dry}");
        if let Some(dir)=env::var_os("NORTHSTAR_SHINER_ROOF_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Shiner traversal changed");
    Ok(())
}

/// The Detroit Lakes pier tip and edge already use the native cool timber
/// palette. Verify only the actual warm middle-board family accumulates
/// winter powder, preserving the dry bank approach and fishing water roles.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn detroit_lakes_native_pier_middle_matches_snowy_tip_without_water_changes() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnDetroitLakes";
    let map=&runtime.data().maps[name];
    let original=map.blocks.clone();
    let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Detroit pier")?;
    let gfx=runtime.runtime_file(&format!("gfx/tilesets/{}.2bpp",map.attributes.tileset_name)).context("native Detroit pier plank glyph")?;
    let recipe=[212,212,212,212,208,209,210,211,216,217,216,217,210,211,208,209];
    ensure!(map.attributes.tileset_name=="mn_detroit_lakes_glacier_rail"&&layout[0x8b*16..0x8c*16]==recipe&&ts.collision["8b"]==["FLOOR";4],"authentic Detroit exposed timber");
    let mut sites=Vec::new();
    for y in 0..h*4 {for x in 0..w*4 {
        if original[y/4*w+x/4]!=0x8b{continue;}
        if matches!(recipe[y%4*4+x%4],0xd0..=0xd3|0xd8|0xd9){sites.push((x as u32*8,y as u32*8));}
    }}
    ensure!(sites.len()==60,"native middle timber footprint {:?}",sites.len());
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {
        let mut a=actors::Layer::new(section.width,section.height);
        let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);
        let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let warm=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let winter=if hour==12{[[224,238,246],[211,198,172],[164,148,140],[88,89,103]]}else{[[106,117,210],[98,95,168],[73,67,117],[29,36,75]]};
        let mut clear_count=0;let mut winter_count=0;let mut powder=0;let mut local=[0;5];
        for &(x,y) in &sites{
            assert_eq!(y/32,14);assert!((9..=13).contains(&(x/32)));
            let glyph=usize::from(recipe[((y%32)/8*4+(x%32)/8)as usize]);
            let bits=&gfx[glyph*16..glyph*16+16];
            let mut c=0;let mut s=0;let mut face=0usize;let mut caps=0usize;
            for n in 0..64 {let p=clear.get_pixel(x+n%8,y+n/8).0;let f=frozen.get_pixel(x+n%8,y+n/8).0;
                c+=usize::from(warm.iter().any(|ink|p[..3]==*ink));
                s+=usize::from(winter.iter().any(|ink|f[..3]==*ink));
                let row=(n/8*2)as usize;let shift=7-n%8;
                let ink=((bits[row]>>shift)&1)|(((bits[row+1]>>shift)&1)<<1);
                if ink==1{face+=1;if f[..3]==winter[0]{caps+=1;}}
                if ink>=2{assert_eq!(f[..3],winter[ink as usize],"native dark joins {x},{y},{n}");}
                powder+=usize::from(f[..3]==winter[0]);
            }
            assert!(caps>=(face*2).div_ceil(5),"Detroit actual local plank powder {x},{y}: {caps}/{face}");
            local[(x/32-9)as usize]+=caps;
            clear_count+=usize::from(c==64);winter_count+=usize::from(s==64);
        }
        assert!(local.iter().all(|&n|n>=150),"each authentic Detroit deck block is snowy: {local:?}");
        ensure!(clear_count>=32&&winter_count>=56&&powder>1000,"Detroit real pier phase hour={hour}: {clear_count}, {winter_count}, {powder}");
        if let Some(dir)=env::var_os("NORTHSTAR_DETROIT_PIER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Detroit roles/terrain changed");
    Ok(())
}

/// Authored harbor lighthouse keeps the red daymark/door and working
/// lantern while snow accumulates on the exposed roof slopes.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn grand_marais_native_lighthouse_snow_is_on_roof_not_signal_window() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnGrandMarais";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(map.attributes.width)*2,height:i32::from(map.attributes.height)*2};
    for hour in [12,22] {
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let sample=|img:&RgbaImage,x:u32,y:u32|img.get_pixel(224+x,288+y).0;
        let ink=if hour==12{[246,255,251]}else{[96,121,179]};
        for (x,y) in [(32,16),(24,119)]{ensure!(sample(&frozen,x,y)[..3]==ink&&sample(&clear,x,y)!=sample(&frozen,x,y),"native lighthouse roof weather at {x},{y}, hour={hour}");}
        for (x,y) in [(32,35),(32,80),(24,125)]{ensure!(sample(&clear,x,y)==sample(&frozen,x,y),"native lighthouse signal/daymark changed ({x},{y})");}
        if let Some(dir)=env::var_os("NORTHSTAR_BEACON_WINTER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native lighthouse traversal changed");
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn grand_marais_native_pebbles_keep_shore_detail_without_amber_snow_squares() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnGrandMarais";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Marais pebble source")?;
    ensure!(map.attributes.tileset_name=="mn_marais_shore","native shore source");
    let mut sites=Vec::new();for y in 0..h*4{for x in 0..w*4{
        let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
        if matches!(b,0x8a..=0x8d|0xb3)&&matches!(g,0xd8..=0xdb)&&role=="FLOOR"&&ts.palette_map[g as usize]==8{sites.push((x as u32*8,y as u32*8));}
    }}
    ensure!(sites.len()==35,"native Marais authored pebble footprint");
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22]{
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let warm=if hour==12{[[255,247,206],[214,189,148],[148,123,107],[74,57,66]]}else{[[165,156,214],[123,115,173],[82,74,132],[33,33,66]]};
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
        let powder=[[226,240,251],[188,190,184],[137,153,160],[73,97,116]].map(tint);
        let mut count=0;for &(x,y)in &sites{
            let mut indices=Vec::new();for i in 0..64{let p=clear.get_pixel(x+i%8,y+i/8).0;
                if let Some(n)=warm.iter().position(|c|p[..3]==*c){indices.push(n);}else{break;}}
            if indices.len()!=64{continue;}
            if (0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==powder[indices[i as usize]]){count+=1;}
        }
        ensure!(count>=28,"actual Marais pebble source winter receipt {count}, hour={hour}");
        if let Some(dir)=env::var_os("NORTHSTAR_MARAIS_ROCK_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Marais pebble terrain changed");
    Ok(())
}

/// The weather station's native copper hip roof is exposed, not glass.
/// Snow follows the actual metal slope without covering the clock, doorway,
/// lower copper skirt, or changing the existing building plot.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn international_falls_native_weather_station_roof_has_real_winter_accumulation() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnInternationalFalls";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    ensure!(map.events.warps.iter().any(|w|w.x==37&&w.y==9&&w.target_map=="MN_FALLS_WEATHER_STATION"),"actual weather station warp");
    let section=Section{map:name.into(),x:0,y:0,width:i32::from(map.attributes.width)*2,height:i32::from(map.attributes.height)*2};
    for hour in [12,22]{
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let pixel=|img:&RgbaImage,x:u32,y:u32|img.get_pixel(544+x,64+y).0;
        let copper=if hour==12{[65,185,179]}else{[25,88,132]};
        let powder=if hour==12{[246,255,251]}else{[96,121,179]};
        for (x,y) in [(35,25),(40,30),(30,40)]{
            ensure!(pixel(&clear,x,y)[..3]==copper&&pixel(&frozen,x,y)[..3]==powder,"actual native exposed hip roof ({x},{y}) hour={hour}");
        }
        ensure!(pixel(&frozen,20,55)==pixel(&clear,20,55)&&pixel(&clear,20,55)[..3]==copper,"lower copper skirt should remain exposed");
        for (x,y) in [(72,20),(72,63)]{ensure!(pixel(&clear,x,y)==pixel(&frozen,x,y),"clock tower detail changed");}
        let mut count=0;for y in 16..49{for x in 18..55{if pixel(&clear,x,y)!=pixel(&frozen,x,y){count+=1;}}}
        ensure!(count>=800,"actual visible station roof accumulation {count}");
        if let Some(dir)=env::var_os("NORTHSTAR_HIP_ROOF_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Falls weather station collision changed");
    Ok(())
}

/// Leech Lake shares the native headwaters fishing pier board pair with
/// Mille Lacs. The exposed dock and hatchery boardwalk should both receive
/// winter wood without changing the established fishing/walking roles.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn leech_lake_native_fishing_pier_and_hatchery_boardwalk_share_winter_material() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let name="MnLeechLake";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Leech pier source")?;
    let recipe=[159,159,159,159,157,158,157,158,195,195,195,195,159,159,159,159];
    ensure!(map.attributes.tileset_name=="mn_headwaters"&&layout[0x880..0x890]==recipe&&ts.collision["88"]==["FLOOR";4],"authentic Leech lake timber recipe");
    let mut dock=Vec::new();let mut hatchery=Vec::new();
    for (y,xs) in [(41,68..84),(29,36..48)] {for x in xs {
        let block=original[y/4*w+x/4];let glyph=layout[block as usize*16+y%4*4+x%4];
        ensure!(block==0x88&&matches!(glyph,157|158)&&ts.palette_map[glyph as usize]==13,"Leech actual native board site {x},{y}");
        if y==41 {dock.push((x as u32*8,y as u32*8));} else {hatchery.push((x as u32*8,y as u32*8));}
    }}
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let warm=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let winter=if hour==12{[[224,238,246],[211,198,172],[164,148,140],[88,89,103]]}else{[[106,117,210],[98,95,168],[73,67,117],[29,36,75]]};
        let mut powder=0;let mut dry=0;let mut boards=0;
        for &(x,y)in &dock{
            if (0..64).all(|n|warm.iter().any(|ink|clear.get_pixel(x+n%8,y+n/8).0[..3]==*ink)){dry+=1;}
            if (0..64).all(|n|winter.iter().any(|ink|frozen.get_pixel(x+n%8,y+n/8).0[..3]==*ink)){boards+=1;}
            powder+=(0..64).filter(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==winter[0]).count();
        }
        let mut hatchery_readable=0;let mut local=[0;3];
        for &(x,y) in &hatchery {
            // The exact three public FLOOR blocks are the north-city materializer's
            // 0x88 forecourt. The other waterfront pier is not part of this mask.
            assert_eq!(y,232);assert!((288..384).contains(&x));
            let caps=(0..64).filter(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==winter[0]).count();
            let grain=(0..64).filter(|n|winter[2..].iter().any(|ink|frozen.get_pixel(x+n%8,y+n/8).0[..3]==*ink)).count();
            // The hatchery's existing cast shadow covers some source face
            // pixels. Even those actual foreground glyphs retain a visible
            // thin snow deposit and the original darker timber structure.
            ensure!(caps>=10&&grain>=12,"Leech hatchery board {x},{y}: {caps} visible powder and {grain} wood grain, hour={hour}");
            local[(x/32-9)as usize]+=caps;hatchery_readable+=1;
        }
        ensure!(local.iter().all(|&n|n>=50),"each authentic public hatchery deck panel must show snow: {local:?}");
        ensure!(dry>=15&&boards==16&&powder>=400&&hatchery_readable==12,"native Leech winter receipt {dry},{boards},{powder},{hatchery_readable}, hour={hour}");
        if let Some(dir)=env::var_os("NORTHSTAR_LEECH_PIER_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"winter dock changed native traversal");
    Ok(())
}

/// Rainy River's original boundary float chain remains an authentic BUOY
/// role in every climate. Frost the entire chain in snow so it no longer
/// appears as a conspicuous open-water strip surrounding solid ice.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn rainy_river_native_buoy_chain_matches_frozen_basin_without_changing_collision() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let indices=b"0022222220023322222300322230013222301003220311032220333022220020".map(|v|v-b'0');
    for (name,expected) in [("MnR20C00R00",116),("MnR20C00R01",48),("MnR20C01R00",136),("MnR20C01R01",32)]{
        let map=&runtime.data().maps[name];let original=map.blocks.clone();
        let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("Rainy buoy source")?;
        let mut sites=Vec::new();
        for y in 0..h*4{for x in 0..w*4{
            let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
            if role=="BUOY"&&matches!(g,0x58|0xed){
                ensure!((g==0x58&&ts.palette_map[g as usize]==3)||(g==0xed&&ts.palette_map[g as usize]==11),"authentic indexed BUOY bank");
                sites.push((x as u32*8,y as u32*8));
            }
        }}
        ensure!(sites.len()==expected,"native {name} complete buoy chain size {}",sites.len());
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22]{
            let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
            let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let winter=if hour==12{[[187,222,237],[177,207,224],[140,178,201],[77,119,155]]}else{[[91,119,163],[82,112,155],[66,95,136],[42,70,114]]};
            let mut verified=0;for &(x,y)in &sites{
                if (0..64).all(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==winter[indices[n as usize]as usize]){verified+=1;}
                ensure!((0..64).any(|n|clear.get_pixel(x+n%8,y+n/8).0!=frozen.get_pixel(x+n%8,y+n/8).0),"native open BUOY must retain its distinct color");
            }
            ensure!(verified==expected,"native {name} full frozen buoy chain {verified}/{expected}, hour={hour}");
            if let Some(dir)=env::var_os("NORTHSTAR_RAINY_BUOY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native BUOY terrain changed");
    }
    Ok(())
}

/// The native buoy chain surrounds real seasonal lakes, not the open
/// Minneapolis river. Preserve its boundary role and visible rings while
/// matching lake ice in the winter day and night palettes.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn town_native_buoy_chains_match_frozen_lakes_without_changing_roles() -> Result<()> {
    let (root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let indices=b"0022222220023322222300322230013222301003220311032220333022220020".map(|v|v-b'0');
    for (name,expected) in [("MnBemidji",156),("MnDetroitLakes",164),("MnLakeItasca",8),("MnLeechLake",16),("MnMilleLacs",8)]{
        let map=&runtime.data().maps[name];let original=map.blocks.clone();
        let(w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native town lake buoy source")?;
        let mut sites=Vec::new();
        for y in 0..h*4{for x in 0..w*4{
            let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
            if role=="BUOY"&&g==0x58{ensure!(ts.palette_map[g as usize]==3,"native buoy pigment source");sites.push((x as u32*8,y as u32*8));}
        }}
        ensure!(sites.len()==expected,"native {name} chain footprint {}",sites.len());
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22]{
            let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
            let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let winter=if hour==12{[[187,222,237],[177,207,224],[140,178,201],[77,119,155]]}else{[[91,119,163],[82,112,155],[66,95,136],[42,70,114]]};
            let mut verified=0;for &(x,y)in &sites{
                if (0..64).all(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==winter[indices[n as usize]as usize]){verified+=1;}
                ensure!((0..64).any(|n|clear.get_pixel(x+n%8,y+n/8).0!=frozen.get_pixel(x+n%8,y+n/8).0),"open lake BUOY must retain distinct pigment");
            }
            ensure!(verified==expected,"native {name} seasonal buoy chain {verified}/{expected} hour={hour}");
            if let Some(dir)=env::var_os("NORTHSTAR_TOWN_BUOY_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native town BUOY collision changed");
    }
    Ok(())
}

/// The River Park's dormant rose beds already have genuine snow. Their
/// original raised brick frames must have frosted caps too, keeping every
/// authored wall/flower/footpath and original brick mask.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route4_native_parterre_rims_match_winter_promenade_without_changing_wall() -> Result<()> {
    let (root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnR04C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let(w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native park parterre rim source")?;
    ensure!(map.attributes.tileset_name=="mn_river_park","native River Park source");
    let mut sites=Vec::new();for y in 0..h*4{for x in 0..w*4{
        let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
        if matches!(b,0x1c|0x1d|0x1e|0x20|0x22|0x24|0x25|0x26)&&matches!(g,0x37..=0x39|0x47|0x49|0x57..=0x59)&&role=="WALL"&&ts.palette_map[g as usize]==5{sites.push((x as u32*8,y as u32*8));}
    }}
    ensure!(sites.len()==124,"native parterre exact footprint");
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22]{
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let warm=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
        let powder=[[236,247,254],[207,213,208],[176,150,127],[92,87,92]].map(tint);
        let mut verified=0;for &(x,y)in &sites{
            let mut indices=Vec::new();for i in 0..64{let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(n)=warm.iter().position(|c|p[..3]==*c){indices.push(n);}else{break;}}
            if indices.len()==64&&(0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==powder[indices[i as usize]]){verified+=1;}
        }
        ensure!(verified==124,"native park winter rim shape {verified}/124 hour={hour}");
        if let Some(dir)=env::var_os("NORTHSTAR_PARK_RIM_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native park wall/terrain changed");
    Ok(())
}

/// Rounded native timber bollards next to the River Park pools retain their
/// exact wood and dark joins, but no ochre summer rectangle behind each
/// pair. Distinct from the functional pool's FREEZE/ROD/WATER roles.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route4_native_pool_bollards_gain_snow_backing_without_affecting_pool_roles() -> Result<()> {
    let (root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    let name="MnR04C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let(w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native park pool bollards")?;
    let mut sites=Vec::new();for y in 0..h*4{for x in 0..w*4{
        let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
        if matches!(b,0x40|0x43|0x46|0x47)&&matches!(g,0x23|0x24|0x33|0x34)&&role=="WALL"&&ts.palette_map[g as usize]==5{sites.push((x as u32*8,y as u32*8));}
    }}
    ensure!(sites.len()==80,"actual native pool bollard footprint");
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22]{
        let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
        let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
        let warm=if hour==12{[[255,222,148],[222,165,82],[173,107,66],[82,57,57]]}else{[[123,115,198],[99,74,123],[66,33,41],[0,0,0]]};
        let tint=|[r,g,b]:[u8;3]|if hour==12{[r,g,b]}else{let(r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]};
        let powder=[[232,244,250],[206,189,160],[150,120,103],[84,78,87]].map(tint);
        let mut verified=0;for &(x,y)in &sites{
            let mut indices=Vec::new();for i in 0..64{let p=clear.get_pixel(x+i%8,y+i/8).0;if let Some(n)=warm.iter().position(|c|p[..3]==*c){indices.push(n);}else{break;}}
            if indices.len()==64&&(0..64).all(|i|frozen.get_pixel(x+i%8,y+i/8).0[..3]==powder[indices[i as usize]]){verified+=1;}
        }
        ensure!(verified>=70,"native winter pool bollard shape {verified}, hour={hour}");
        if let Some(dir)=env::var_os("NORTHSTAR_PARK_BOLLARD_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native pool role changed");
    Ok(())
}

/// The two former legacy-slip outdoor Route17 ponds are genuinely seasonal
/// in the native world. Their winter surface should join the same sparse
/// pressure-fracture field as nearby frozen WATER, never change permissions
/// or overwrite the existing rod hole or the summer thaw.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route17_native_seasonal_ice_ponds_match_adjacent_frozen_lakes_and_preserve_holes() -> Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::world::{collision::permissions,map::TilePosition};
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    for (name,total,nonhole) in [("MnR17C00R00",496,496),("MnR17C00R01",256,252)]{
        let map=&runtime.data().maps[name];let original=map.blocks.clone();
        let(w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Route17 old ice")?;
        ensure!(map.attributes.tileset_name=="mn_winter_border_pines","authentic old outdoor ice bank");
        let mut sites=Vec::new();let mut holes=Vec::new();let mut new_holes=0;let mut shacks=0;
        for y in 0..h*4{for x in 0..w*4{
            let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
            if role!="ICE" {continue;}
            ensure!(matches!(b,0x3e|0x76|0x77|0x7a|0x7e)&&matches!(g,0xe4|0xe5)&&ts.palette_map[g as usize]==11,"actual native legacy outdoor ice recipe");
            let p=TilePosition::new((x/2)as i16,(y/2)as i16);
            let raw=permissions::ICE;let mw=(w*2)as u16;let mh=(h*2)as u16;
            ensure!(winter_water::seasonal_raw_at(name,p,raw),"legacy authored ice is genuinely seasonal");
            ensure!(winter_water::effective_permission(name,Phase::Open,p,mw,mh,raw)==permissions::WATER,"actual thaw remains water");
            let is_hole=winter_water::ice_hole(name,p,mw,mh);
            let shack=winter_water::ice_shack_origin(name,p).is_some();
            let expected=if is_hole{permissions::WATER}else if shack{permissions::WALL}else{permissions::FLOOR};
            ensure!(winter_water::effective_permission(name,Phase::Frozen,p,mw,mh,raw)==expected&&winter_water::effective_permission(name,Phase::FrozenLocked,p,mw,mh,raw)==expected,"outdoor ice and existing rod hole permissions");
            if shack {shacks+=1;} else if is_hole{if winter_water::interior_ice_holes(name).contains(&(p.x,p.y)){new_holes+=1;}holes.push((x as u32*8,y as u32*8));}else{sites.push((x as u32*8,y as u32*8));}
        }}
        ensure!(sites.len()+new_holes+shacks==nonhole&&sites.len()+holes.len()+shacks==total,"actual native old seasonal ice footprint");
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22]{
            let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
            let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let ice=if hour==12{[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]}else{[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]};
            let open=if hour==12{[49,145,208]}else{[42,88,143]};
            let deep_hole=if hour==12{[34,113,178]}else{[26,55,98]};
            let mut verified=0;let mut water_pixels=0;let mut fractures=0;
            for &(x,y)in &sites{
                if (0..64).all(|n|ice.iter().any(|ink|frozen.get_pixel(x+n%8,y+n/8).0[..3]==*ink)){verified+=1;}
                water_pixels+=(0..64).filter(|n|clear.get_pixel(x+n%8,y+n/8).0[..3]==open).count();
                fractures+=(0..64).filter(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==ice[2]).count();
            }
            ensure!(verified==sites.len()&&water_pixels>sites.len()*64*70/100&&fractures>100,"actual {name} ice/thaw receipt {verified}/{nonhole}, water={water_pixels}, cracks={fractures}, hour={hour}");
            if !holes.is_empty(){ensure!(holes.iter().any(|&(x,y)|(0..64).any(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==deep_hole)),"existing deep water rod hole changed");}
            if let Some(dir)=env::var_os("NORTHSTAR_R17_ICE_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native outdoor ice terrain changed");
    }
    Ok(())
}


/// Actual native legacy outdoor ice on Gunflint, North Shore and Rainy River
/// shares the winter pressure-fracture field, retaining every rod hole and thaw.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn late_northern_native_legacy_ice_matches_frozen_lakes_and_preserves_holes() -> Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::world::{collision::permissions,map::TilePosition};
    let(root,runtime)=badge_trails::load();let(green,snow)=preview_dates()?;
    for (name,bank,total,nonhole) in [("MnR12C00R00","mn_winter_gunflint",440,440),("MnR13C00R00","mn_outdoor_winter_stairs",64,60),("MnR13C00R01","mn_winter_north_shore",12,12),("MnRainyRiverIcefields","mn_winter_outdoor",2768,2760)]{
        let map=&runtime.data().maps[name];let original=map.blocks.clone();
        let(w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
        let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native northern legacy ice")?;
        ensure!(map.attributes.tileset_name==bank,"authentic old outdoor ice bank");
        let mut sites=Vec::new();let mut holes=Vec::new();let mut new_holes=0;let mut shacks=0;
        for y in 0..h*4{for x in 0..w*4{
            let b=original[y/4*w+x/4];let g=layout[b as usize*16+y%4*4+x%4];let role=&ts.collision[&format!("{b:02x}")][y%4/2*2+x%4/2];
            if role!="ICE" {continue;}
            ensure!(matches!(g,0xe4|0xe5)&&ts.palette_map[g as usize]==11,"actual native legacy outdoor ice recipe");
            let p=TilePosition::new((x/2)as i16,(y/2)as i16);
            let raw=permissions::ICE;let mw=(w*2)as u16;let mh=(h*2)as u16;
            ensure!(winter_water::seasonal_raw_at(name,p,raw),"legacy authored ice is genuinely seasonal");
            ensure!(winter_water::effective_permission(name,Phase::Open,p,mw,mh,raw)==permissions::WATER,"actual thaw remains water");
            let is_hole=winter_water::ice_hole(name,p,mw,mh);
            let shack=winter_water::ice_shack_origin(name,p).is_some();
            let expected=if is_hole{permissions::WATER}else if shack{permissions::WALL}else{permissions::FLOOR};
            ensure!(winter_water::effective_permission(name,Phase::Frozen,p,mw,mh,raw)==expected&&winter_water::effective_permission(name,Phase::FrozenLocked,p,mw,mh,raw)==expected,"outdoor ice and existing rod hole permissions");
            if shack {shacks+=1;} else if is_hole{if winter_water::interior_ice_holes(name).contains(&(p.x,p.y)){new_holes+=1;}holes.push((x as u32*8,y as u32*8));}else{sites.push((x as u32*8,y as u32*8));}
        }}
        ensure!(sites.len()+new_holes+shacks==nonhole&&sites.len()+holes.len()+shacks==total,"actual native old seasonal ice footprint");
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22]{
            let mut a=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut a)?;
            let mut a=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut a)?;
            let ice=if hour==12{[[187,222,237],[218,241,248],[131,179,207],[73,133,172]]}else{[[91,119,163],[118,145,185],[61,91,137],[42,70,114]]};
            let open=if hour==12{[49,145,208]}else{[42,88,143]};
            let deep_hole=if hour==12{[34,113,178]}else{[26,55,98]};
            let mut verified=0;let mut water_pixels=0;let mut fractures=0;
            for &(x,y)in &sites{
                if (0..64).all(|n|ice.iter().any(|ink|frozen.get_pixel(x+n%8,y+n/8).0[..3]==*ink)){verified+=1;}
                water_pixels+=(0..64).filter(|n|clear.get_pixel(x+n%8,y+n/8).0[..3]==open).count();
                fractures+=(0..64).filter(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==ice[2]).count();
            }
            let expected_visible=if name=="MnRainyRiverIcefields"{sites.len()*85/100}else{sites.len()};
            ensure!(verified>=expected_visible&&water_pixels>sites.len()*64*65/100&&(fractures>0||sites.len()<64),"actual {name} ice/thaw receipt {verified}/{nonhole}, water={water_pixels}, cracks={fractures}, hour={hour}");
            if !holes.is_empty(){ensure!(holes.iter().any(|&(x,y)|(0..64).any(|n|frozen.get_pixel(x+n%8,y+n/8).0[..3]==deep_hole)),"existing deep water rod hole changed");}
            if let Some(dir)=env::var_os("NORTHSTAR_LATE_NORTHERN_ICE_PROOF_DIR"){let dir=PathBuf::from(dir);fs::create_dir_all(&dir)?;write_png(&dir.join(format!("{name}-green-{hour}.png")),clear)?;write_png(&dir.join(format!("{name}-snow-{hour}.png")),frozen)?;}
        }
        ensure!(runtime.data().maps[name].blocks==original,"native outdoor ice terrain changed");
    }
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK; targeted cave entry and return only"]
fn superior_ice_cave_snow_gate_native_roundtrip() -> Result<()> {
    use crystal_assets::superior_ice_cave as cave;
    use crystal_core::state::GameState;
    use crystal_core::world::{collision::{PlayerTraversalState, sample_collision, permissions}, map::Direction, movement::StepOptions};
    let (_,r)=badge_trails::load();
    let data=r.data();
    let (green,snow)=preview_dates()?;
    let mut state=GameState::default();
    for date in [green,snow] {
        state.time.update_server_datetime(date,12,0,0);
        let mut world=data.overworld_session_for_traversal_with_state(
            cave::EXTERIOR,TilePosition::new(26,22),0,PlayerTraversalState::Walk,Some(&state))?;
        let gate=sample_collision(&world.map,&world.tileset, TilePosition::new(26,21)).context("gate collision")?.permission;
        let step=world.step_and_check_warp_checked(Direction::Up,StepOptions {force_step_after_turn:true,..Default::default()})?;
        if date==green {
            ensure!(gate==permissions::WALL && step.warp.is_none(),"clear weather blocks cave");
        } else {
            ensure!(gate==permissions::CAVE,"falling snow opens cave");
            let tr=data.resolve_warp_transition(&step.warp.context("actual cave entry")?)?;
            ensure!(tr.destination.map_name==cave::ONE && tr.destination.tile==TilePosition::new(3,16));
        }
    }
    // Thaw during an excursion. Every ladder still works and the return
    // arrival is a dry, legal floor, not a snowfall-dependent cave tile.
    state.time.update_server_datetime(green,12,0,0);
    for (source,x,y,direction,destination,tx,ty) in [
        (cave::ONE,25,4,Direction::Down,cave::TWO,3,4),
        (cave::TWO,3,4,Direction::Up,cave::ONE,25,4),
        (cave::ONE,3,16,Direction::Down,cave::EXTERIOR,26,22),
    ] {
        let mut world=data.overworld_session_for_traversal_with_state(
            source,TilePosition::new(x,y),0,PlayerTraversalState::Walk,Some(&state))?;
        let tr=data.resolve_warp_transition(&world.step_and_check_warp_checked(direction,StepOptions {force_step_after_turn:true,..Default::default()})?.warp.context("native ladder")?)?;
        ensure!(tr.destination.map_name==destination && tr.destination.tile==TilePosition::new(tx,ty));
        data.overworld_session_for_traversal_with_state(destination,tr.destination.tile,0,PlayerTraversalState::Walk,Some(&state))?;
    }
    let mut dry_snow=false;
    for day in 1..=28 {
        for hour in 0..24 {
            state.time.update_server_datetime(GameDate::new(snow.year,1,day),hour,0,0);
            let sky=crystal_core::northstar::weather::Sky::at(&state.time,cave::EXTERIOR);
            if sky.depth>0 && !sky.weather.snowing() {
                dry_snow=true;
                ensure!(cave::gate_block(&state.time)==cave::CLOSED);
            }
        }
    }
    ensure!(dry_snow,"snow cover does not by itself open the cave");
    for map in [cave::ONE,cave::TWO] {
        ensure!(data.wild_encounters[map].grass.as_ref().context("cave habitat")?.day.len()==7);
    }
    ensure!(data.maps[cave::TWO].script_field_pickups.iter().any(|p|p.item_id.as_deref()==Some("NEVERMELTICE")));
    Ok(())
}


#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK; targeted native Superior cave clue and reward"]
fn superior_ice_cave_visible_plaque_leads_to_real_hidden_frost_cache() -> Result<()> {
    use crystal_assets::superior_ice_cave as cave;
    use crystal_core::input::GameButton::{A, Down, Left};
    use super::winona::{press, finish};

    let (root, r) = badge_trails::load();
    let data = r.data();
    let one = &data.maps[cave::ONE];
    let two = &data.maps[cave::TWO];
    // These are authentic collision-identical wall glyphs. The former
    // mark was an invisible read event on a walkable floor tile.
    assert_eq!(one.blocks[7 * 14], 0x4c, "visible ice_path native wall plaque");
    assert_eq!(&two.blocks[9 * 14 + 11..9 * 14 + 13], &[0x49, 0x49]);
    assert_eq!(interior_life::collision(&r, one, (1, 15)), Some("WALL"));
    assert_eq!(interior_life::collision(&r, one, (2, 15)), Some("FLOOR"));
    assert_eq!(interior_life::collision(&r, two, (24, 18)), Some("WALL"));
    assert_eq!(interior_life::collision(&r, two, (24, 17)), Some("FLOOR"));

    let mut plaque = interior_life::fixture_at_tile(&root, &r, cave::ONE, (2,15));
    press(&mut plaque, Left);
    assert_eq!(plaque.shell.shell.current_overworld_interaction_checked()?.as_ref()
        .map(|i| i.script.as_str()), Some("MnSuperiorCaveTrailMark"));
    press(&mut plaque, A);
    super::winona::cinematic_read(&mut plaque, "MnSuperiorCaveTrailMarkText",
        &["East ladder", "lower cave", "Southwest ladder", "twin frost drips", "southeast wall"]);
    finish(&mut plaque);

    // Local native lower-cave checkpoint: no receipt or prize is seeded.
    let mut cache = interior_life::fixture_at_tile(&root, &r, cave::TWO, (24,17));
    let flag = "EVENT_MN_SUPERIOR_ICE_CAVE_REWARD";
    let item = &data.items["NEVERMELTICE"];
    let qty = |c: &super::super::VisibleShellController|
        c.shell.shell.session().state().bag.quantity(item);
    let before = qty(&cache);
    assert!(!super::northstar_ice_lair::event(&cache, flag));
    press(&mut cache, Down);
    assert_eq!(cache.shell.shell.current_overworld_interaction_checked()?.as_ref()
        .map(|i| i.script.as_str()), Some("MnSuperiorCaveCrystalCache"));
    press(&mut cache, A);
    finish(&mut cache);
    assert!(super::northstar_ice_lair::event(&cache, flag));
    assert_eq!(qty(&cache), before + 1);
    press(&mut cache, A);
    finish(&mut cache);
    assert_eq!(qty(&cache), before + 1, "one native reward only");
    Ok(())
}

/// Exact 624 native Route7 post crowns and public pier in both lightings.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route7_native_exposed_posts_and_public_pier_take_real_snow() -> Result<()> {
    use crystal_core::northstar::winter_scenery::{NorthTimber,north_timber_source};
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnR07C00R00";let map=&runtime.data().maps[name];let original=map.blocks.clone();
    let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native pier/post layout")?;
    let mut sources=Vec::new();let mut counts=[0;3];
    for y in 0..h*4 {for x in 0..w*4 {
        let block=original[y/4*w+x/4];let glyph=layout[usize::from(block)*16+y%4*4+x%4];
        let Some(role)=north_timber_source(name,&map.attributes.tileset_name,x as i32,y as i32,block,glyph.into()) else{continue;};
        let expected=if role==NorthTimber::Pier{"FLOOR"}else{"WALL"};
        ensure!(ts.collision[&format!("{block:02x}")][y%4/2*2+x%4/2]==expected,"native timber collision preimage");
        counts[match role {NorthTimber::PostCap=>0,NorthTimber::PostBody=>1,NorthTimber::Pier=>2}]+=1;
        sources.push((x as u32*8,y as u32*8,role));
    }}
    ensure!(counts==[80,80,80],"native exact timber ownership: {counts:?}");
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {
        let mut layer=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut layer)?;
        let mut layer=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut layer)?;
        let tint=|[r,g,b]:[u8;3]| {if hour==12{[r,g,b]}else{let (r,g,b)=(u16::from(r),u16::from(g),u16::from(b));[(r*9/20+6)as u8,(g*9/20+10)as u8,((b*12+r*3)/20+29)as u8]}};
        let mut changed=[0;3];let mut cold=[0;3];let mut cold_clear=[0;3];
        for &(x,y,role) in &sources {let (j,ink)=match role{NorthTimber::PostCap=>(0,tint([236,249,252])),NorthTimber::PostBody=>(1,tint([192,170,146])),NorthTimber::Pier=>(2,tint([242,249,252]))};
            for i in 0..64 {let a=clear.get_pixel(x+i%8,y+i/8);let b=frozen.get_pixel(x+i%8,y+i/8);changed[j]+=usize::from(a!=b);cold[j]+=usize::from(b.0[..3]==ink);cold_clear[j]+=usize::from(a.0[..3]==ink);}
        }
        ensure!(cold[0]>500 && cold[1]>200 && cold[2]>800 && changed.iter().all(|x|*x>700) && cold_clear==[0;3],"actual timber powder and grain hour={hour} changed={changed:?} snow={cold:?} clear={cold_clear:?}");
    }
    ensure!(runtime.data().maps[name].blocks==original,"native timber paint altered geometry");Ok(())
}

/// St Cloud and Winona are genuine river shelf mazes. A pixel rim may
/// distinguish their open current but cannot repaint the walkable centre.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn stcloud_winona_native_river_current_has_fractured_ice_fringe() -> Result<()> {
    use crystal_core::{northstar::winter_water as winter,world::map::TilePosition};
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    for (name,expected) in [("MnStCloud",75usize),("MnWinona",19)] {
        let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let ts=&runtime.data().tilesets[&map.attributes.tileset_name];let water=|a:i32,b:i32| {if !(0..(w*2)as i32).contains(&a)||!(0..(h*2)as i32).contains(&b){return false;}
            let (x,y)=(a as usize,b as usize);let block=original[y/2*w+x/2];ts.collision[&format!("{block:02x}")][y%2*2+x%2]=="WATER"};
        let frozen=|x:i32,y:i32|winter::river_ice_at(name,TilePosition::new(x as i16,y as i16));
        let mut edges=Vec::new();for y in 0..(h*2)as i32 {for x in 0..(w*2)as i32 {if !water(x,y)||!frozen(x,y){continue;}
            let current=|a,b|water(a,b)&&!frozen(a,b);
            let sides=[current(x,y-1),current(x+1,y),current(x,y+1),current(x-1,y)];if sides.iter().any(|v|*v){edges.push((x,y,sides));}
        }}
        ensure!(edges.len()==expected,"actual raw native river edge counts {name}: {}",edges.len());
        let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
        for hour in [12,22] {
            let mut layer=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut layer)?;
            let mut layer=actors::Layer::new(section.width,section.height);let snowed=section.render(&root,&runtime,snow,hour,&mut layer)?;
            let deep=if hour==12{[73,133,172]}else{[42,70,114]};let base=if hour==12{[187,222,237]}else{[91,119,163]};
            let mut dark=0;let mut clear_dark=0;let mut centre=0;let mut walked=0;
            for &(x,y,sides) in &edges {for u in 0..16u32 {for v in 0..16u32 {
                let p=(x as u32*16+u,y as u32*16+v);let pix=snowed.get_pixel(p.0,p.1).0;
                let d=[v,15-u,15-v,u];let distance=(0..4).filter(|&s|sides[s]).map(|s|d[s]).min().unwrap();
                if distance<6 {dark+=usize::from(pix[..3]==deep);clear_dark+=usize::from(clear.get_pixel(p.0,p.1).0[..3]==deep);}
                if (6..10).contains(&u)&&(6..10).contains(&v) {centre+=usize::from(pix[..3]==base);walked+=1;}
            }}}
            ensure!(dark>edges.len()*8 && clear_dark==0 && centre>walked/2,"river edge source, ice centre and thaw {name} hour={hour}: dark={dark}, clear={clear_dark}, centre={centre}/{walked}");
        }
        ensure!(runtime.data().maps[name].blocks==original,"river art must not change maze geometry");
    }
    Ok(())
}

/// Regress the actual final place-pixel overlay rather than only the lower
/// palette artist: in 624 all 70 native basalt rim blocks rendered summer.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn devils_kettle_native_outer_rock_rim_is_snowy_but_falls_stay_live() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnDevilsKettle";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let layout=runtime.runtime_file(&format!("data/tilesets/{}_metatiles.bin",map.attributes.tileset_name)).context("native Kettle bedrock layout")?;
    ensure!(map.attributes.tileset_name=="mn_north_shore" && layout[0xa0..0xb0]==[43,44,44,45,59,60,60,61,59,60,60,61,75,76,76,77] && ts.collision["0a"]==["WALL","WALL","WALL","WALL"],"authentic Kettle rock donor");
    let blocks=original.iter().enumerate().filter(|(_,id)|**id==0x0a).map(|(i,_)|((i%w)as u32*32,(i/w)as u32*32)).collect::<Vec<_>>();
    ensure!(blocks.len()==70,"exact native outer basalt placement");
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {
        let mut layer=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut layer)?;
        let mut layer=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut layer)?;
        let tint=|rgb:[u8;3]| {let gain=if hour==12{[255,255,255]}else{[119,146,195]};std::array::from_fn::<u8,3,_>(|i|((u16::from(rgb[i])*gain[i]+127)/255)as u8)};
        let white=[tint([228,240,243]),tint([214,230,233])];let dark=[tint([80,93,101]),tint([103,124,134])];let mut powder=0;let mut mineral=0;let mut changed=0;
        for &(a,b) in &blocks {for y in b..b+32 {for x in a..a+32 {let p=clear.get_pixel(x,y).0;let q=frozen.get_pixel(x,y).0;powder+=usize::from(white.iter().any(|c|q[..3]==*c));mineral+=usize::from(dark.iter().any(|c|q[..3]==*c));changed+=usize::from(p!=q);}}}
        ensure!(powder>700&&mineral>3000&&changed>40000,"native Kettle deposited snow + deep rock hour={hour} snow={powder} mineral={mineral} changed={changed}");
        for &(x,y) in &[(160,128),(256,128),(160,188)] {ensure!(clear.get_pixel(x,y)==frozen.get_pixel(x,y),"real water column/pothole ink changed {x},{y}");}
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Kettle warp and bedrock traversal not touched");Ok(())
}

/// The real Mothlight plaza's 3 planter boxes, 2 benches and shore gate
/// were bare on the live 624 winter export, even with snowy surrounding firs.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn cedar_approach_native_furniture_and_shore_gate_match_winter_lodge() -> Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;
    let name="MnMaraisCedarApproach";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
    let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let sites=[(11,5,0xa9),(12,5,0xaa),(18,5,0xa9),(18,6,0xaa),(18,7,0xa9)];
    for (x,y,b) in sites {ensure!(original[y*w+x]==b&&ts.collision[&format!("{b:02x}")]==["WALL","WALL","WALL","WALL"],"native Cedar plaza receipt");}
    for (x,y,b) in [(9,7,0x0e),(12,7,0x0b)]{ensure!(original[y*w+x]==b,"native two-way movement warp receipt");}
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {
        let mut layer=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut layer)?;
        let mut layer=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut layer)?;
        for (x,y,b) in sites {let (a,c)=(x as u32*32,y as u32*32);let mut changed=0;
            for v in if b==0xa9{c+16..c+32}else{c..c+32}{for u in a..a+32{changed+=usize::from(clear.get_pixel(u,v)!=frozen.get_pixel(u,v));}}
            ensure!(changed>250,"native furniture cold surface missing {x},{y} at {hour}");
        }
        let (x,y)=(18*16u32,12*16u32);let mut roof=0;for dy in 4..21 {for dx in 32..96 {roof+=usize::from(clear.get_pixel(x+dx,y+dy)!=frozen.get_pixel(x+dx,y+dy));}}
        ensure!(roof>400,"native ShoreGate top roof stayed bare, hour {hour}");
        for (dx,dy) in [(21,39),(106,55),(50,38),(67,47)] {ensure!(clear.get_pixel(x+dx,y+dy)==frozen.get_pixel(x+dx,y+dy),"native gate rug/counter ink changed at {dx},{dy}");}
        ensure!(clear.get_pixel(748,200)==frozen.get_pixel(748,200),"open Superior must not acquire ice");
    }
    ensure!(runtime.data().maps[name].blocks==original,"native Marais map changed");Ok(())
}

/// All 21 native small counter roof rows and the six blocked picnic tables
/// were bare in the real 624 Jan export; seating leaves the lower path open.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn fair_native_counter_roof_crest_and_picnics_are_snowy_without_repainting_labels()->Result<()> {
    let (root,runtime)=badge_trails::load();let (green,snow)=preview_dates()?;let name="MnStateFairgrounds";let map=&runtime.data().maps[name];let original=map.blocks.clone();let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));let ts=&runtime.data().tilesets[&map.attributes.tileset_name];
    let kiosks=[(24,7,"BERRIES"),(34,7,"WATER"),(56,21,"LEMON"),(64,21,"MILK"),(72,21,"CROPS"),(80,21,"BAKE"),(8,23,"QUIZ"),(16,23,"RINGS"),(24,23,"BALLS"),(32,23,"PRIZES"),(6,37,"GEAR"),(14,37,"FEED"),(54,39,"HERBS"),(62,39,"CRAFT"),(70,39,"APPLE"),(78,39,"BLOOMS"),(6,57,"SNACKS"),(14,57,"HONEY"),(78,57,"AID"),(86,57,"GARDEN"),(20,63,"RIBBON")];
    let tables=[(58,28),(64,28),(70,28),(56,32),(64,32),(72,32)];
    for (x,y) in tables {ensure!(original[y/2*w+x/2]==0x86&&ts.collision["86"]==["WALL","WALL","FLOOR","FLOOR"],"native table blocked/walkable footprint");}
    for (x,y,_) in kiosks {ensure!(original[(y+1)/2*w+x/2]==0x80&&original[(y+1)/2*w+x/2+1]==0x81,"native signed counter preimage");}
    let section=Section{map:name.into(),x:0,y:0,width:(w*2)as i32,height:(h*2)as i32};
    for hour in [12,22] {let mut layer=actors::Layer::new(section.width,section.height);let clear=section.render(&root,&runtime,green,hour,&mut layer)?;
        let mut layer=actors::Layer::new(section.width,section.height);let frozen=section.render(&root,&runtime,snow,hour,&mut layer)?;
        let crest=if hour==12{[233,246,249]}else{[110,120,213]};
        for (x,y,label) in kiosks {let (x,y)=(x as u32*16,y as u32*16);let mut n=0;
            for v in y+1..y+3 {for u in x+1..x+63 {n+=usize::from(frozen.get_pixel(u,v).0[..3]==crest);}}
            ensure!(n>65,"native fair booth still bare {x},{y} {hour}: {n}");
            let sign_w=label.len()as u32*6+4;let left=x+(64-sign_w)/2;for v in y+5..y+11 {for u in left+1..left+sign_w-1 {ensure!(clear.get_pixel(u,v)==frozen.get_pixel(u,v),"native label changed at {u},{v}");}}
        }
        // Four long authored pavilion roofs: Food Hall, Midway, Sprout
        // Guild and Crafts. Snow stays above their colored illuminated names.
        for (x,y,span) in [(54,8,32),(28,14,16),(36,60,12),(52,60,14)] {
            let (x,y)=(x*16u32,y*16u32);let mut changed=0;
            for v in y+2..y+11 {for u in x+5..x+span*16-5{changed+=usize::from(clear.get_pixel(u,v)!=frozen.get_pixel(u,v));}}
            ensure!(changed>100,"native long Fair roof stayed summer {x},{y}, hour={hour}");
        }
        for (x,y) in tables {let (x,y)=(x as u32*16,y as u32*16);let mut changed=0;
            for v in y..y+16 {for u in x..x+32 {changed+=usize::from(clear.get_pixel(u,v)!=frozen.get_pixel(u,v));}}
            ensure!(changed>250,"fair court table stays summer {x},{y}");
        }
    }
    ensure!(runtime.data().maps[name].blocks==original,"native fair changed geometry");Ok(())
}

/// The two actual map-owner camera charts must render the same native terrain
/// in the band north of the former red-tractor site. Four clocks; no save.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn route2_rochester_native_shared_seam_four_climates() -> Result<()> {
    let (root,runtime)=badge_trails::load();
    let (green,snow)=preview_dates()?;
    let a=&runtime.data().maps["MnR02C00R00"];
    let b=&runtime.data().maps["MnRochester"];
    ensure!((a.attributes.width,a.attributes.height)==(30,22));
    ensure!((b.attributes.width,b.attributes.height)==(20,16));
    // The common world chart is Route2 movement coordinates. Rochester's
    // native connection origin is (+60,-4) movement cells.
    let origin=(54*STEP,20*STEP); let extent=(10*STEP,8*STEP);
    for (tag,date,hour) in [("clear-day",green,12),("clear-night",green,22),("snow-day",snow,12),("snow-night",snow,22)] {
        let (left,ox,oy)=frame(&root,&runtime,"MnR02C00R00",TilePosition::new(56,25),date,hour,None)?;
        let (right,rx,ry)=frame(&root,&runtime,"MnRochester",TilePosition::new(2,29),date,hour,None)?;
        let crop=|image:&RgbaImage,x:i32,y:i32|->Result<RgbaImage> {
            let (sx,sy)=(origin.0-x,origin.1-y);
            ensure!(sx>=0&&sy>=0&&sx+extent.0<=image.width()as i32&&sy+extent.1<=image.height()as i32,"native seam crop outside camera viewport: {tag}: {sx},{sy}");
            Ok(imageops::crop_imm(image,sx as u32,sy as u32,extent.0 as u32,extent.1 as u32).to_image())
        };
        let left=crop(&left,ox,oy)?;
        let right=crop(&right,rx+60*STEP,ry-4*STEP)?;
        if let Some(out)=env::var_os("NORTHSTAR_SEAM_PROOF_DIR") {
            let out=PathBuf::from(out);fs::create_dir_all(&out)?;
            write_png(&out.join(format!("route-owner-{tag}.png")),left.clone())?;
            write_png(&out.join(format!("rochester-owner-{tag}.png")),right.clone())?;
        }
        // Compare actual terrain pixels on the four consecutive native wall
        // squares closest to the boundary. Exclude a remote map's outer band
        // and effects elsewhere; the same world glyph should agree in color.
        let mut compared=0usize;let mut mismatch=0usize;
        for y in 21..27 {for x in 58..62 {
            let (map,local)=if x<60{(a,(x,y))}else{(b,(x-60,y+4))};
            ensure!(interior_life::collision(&runtime,map,local)==Some("WALL"),"unexpected non-forest native role {x},{y}");
            for v in 0..STEP {for u in 0..STEP {
                let xx=((x-54)as i32*STEP+u)as u32;let yy=((y-20)as i32*STEP+v)as u32;
                let p=left.get_pixel(xx,yy).0;let q=right.get_pixel(xx,yy).0;
                compared+=1;
                if p[..3].iter().zip(q[..3].iter()).any(|(p,q)|p.abs_diff(*q)>1){mismatch+=1;}
            }}
        }}
        eprintln!("{tag}: {mismatch}/{compared} native cross-owner woodland pixels disagree");
        ensure!(mismatch*100<=compared*5,"{tag} native seam disagrees between actual camera owners: {mismatch}/{compared}");
    }
    Ok(())
}
