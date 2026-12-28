//! Exhaustive read-only tile usage witness from the installed runtime, not a
//! rendered-map sampling heuristic. Bank images are base native artwork before
//! map-specific room/field painters; those must be audited separately.
use super::{badge_trails, extend_world};
use crate::bevy_shell::{load_tileset_art, resolve_tileset_tile_index};
use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image};
use image::{RgbaImage, imageops};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::{env, fs, path::PathBuf};

#[derive(Clone, Copy, Default)]
struct Usage {
    all: u64,
    guide: u64,
    dynamic: u64,
    border: u64,
}
impl Usage {
    fn value(self) -> Value {
        json!({"all_runtime_static":self.all,"guide_static":self.guide,
            "script_change_refs":self.dynamic,"map_border_refs":self.border})
    }
    fn add(&mut self, rhs: Self) {
        self.all += rhs.all;
        self.guide += rhs.guide;
        self.dynamic += rhs.dynamic;
        self.border += rhs.border;
    }
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK, NORTHSTAR_MAP_SOURCE, NORTHSTAR_TILE_INVENTORY_DIR"]
fn export_complete_native_tile_inventory() -> Result<()> {
    let out = PathBuf::from(env::var("NORTHSTAR_TILE_INVENTORY_DIR")?);
    ensure!(!out.exists(), "choose a new inventory directory");
    fs::create_dir_all(&out)?;
    let pack = PathBuf::from(env::var("MN_BADGE_TRAILS_PACK")?);
    let source = env::var("NORTHSTAR_MAP_SOURCE")?;
    ensure!(source.len() == 40 && source.bytes().all(|b| b.is_ascii_hexdigit()));
    let (_archive_root, runtime) = badge_trails::load();
    // Use the exact effective runtime mount; installed archive directories
    // do not contain the unpacked native bitmap/layout assets.
    let root = runtime.materialize_runtime_files()?;
    let data = runtime.data();
    let template =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web-client/explorer/manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(template)?)?;
    extend_world(&mut manifest, &runtime)?;
    let views = manifest["maps"].as_array().context("guide views")?;
    let mut map_views = BTreeMap::<String, String>::new();
    for view in views {
        let id = view["id"].as_str().context("view id")?;
        for section in view["sections"].as_array().context("guide sections")? {
            let name = section["map"].as_str().context("section map")?;
            ensure!(
                map_views.insert(name.to_owned(), id.to_owned()).is_none(),
                "duplicate guide map {name}"
            );
        }
    }
    let mut counts = BTreeMap::<String, BTreeMap<u16, Usage>>::new();
    let mut maps = BTreeMap::<String, Value>::new();
    for (name, map) in &data.maps {
        let bank = &map.attributes.tileset_name;
        let visible = map_views.get(name);
        let mut local = BTreeMap::<u16, u64>::new();
        for &block in &map.blocks {
            *local.entry(block).or_default() += 1;
            let u = counts
                .entry(bank.clone())
                .or_default()
                .entry(block)
                .or_default();
            u.all += 1;
            if visible.is_some() {
                u.guide += 1;
            }
        }
        for change in &map.script_block_changes {
            counts
                .entry(bank.clone())
                .or_default()
                .entry(change.block_id)
                .or_default()
                .dynamic += 1;
        }
        counts
            .entry(bank.clone())
            .or_default()
            .entry(u16::from(map.attributes.border_block))
            .or_default()
            .border += 1;
        ensure!(
            map.blocks.len()
                == usize::from(map.attributes.width) * usize::from(map.attributes.height),
            "invalid map block grid {name}"
        );
        maps.insert(name.clone(),json!({"guide_view":visible,"bank":bank,
            "width":map.attributes.width,"height":map.attributes.height,"environment":map.attributes.environment,
            "blocks":map.blocks,"static_usage":local,"scripted_blocks":map.script_block_changes,
            "border_block":map.attributes.border_block}));
    }
    for bank in counts.keys() {
        ensure!(
            data.tilesets.contains_key(bank),
            "runtime missing declared tile bank {bank}"
        );
    }
    let mut banks = BTreeMap::<String, Value>::new();
    let mut errors = Vec::<String>::new();
    let assets = root.runtime_assets();
    let mut active_count = 0usize;
    let mut guide_metatiles = 0u64;
    for (bank, definition) in &data.tilesets {
        ensure!(
            bank.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
            "unexpected bank id"
        );
        let used = counts.get(bank).cloned().unwrap_or_default();
        let active = used.values().any(|u| u.guide > 0);
        if active {
            active_count += 1;
        }
        let result: Result<Value> = (|| {
            let metatile_path = assets
                .join("data/tilesets")
                .join(format!("{bank}_metatiles.bin"));
            let image_path = assets.join("gfx/tilesets").join(format!("{bank}.png"));
            let raw = crate::read_runtime_asset(&image_path)?;
            let sheet = crate::open_runtime_image(&image_path)?.to_rgba8();
            let layout = crate::read_runtime_asset(&metatile_path)?;
            ensure!(
                !layout.is_empty() && layout.len() % 16 == 0,
                "invalid native layout"
            );
            ensure!(
                sheet.width() > 0
                    && sheet.height() > 0
                    && sheet.width() % 8 == 0
                    && sheet.height() % 8 == 0,
                "invalid source bank bitmap"
            );
            let cols = sheet.width() / 8;
            let source_count = (cols * (sheet.height() / 8)) as usize;
            let glyph_count = source_count.max(definition.palette_map.len());
            ensure!(glyph_count > 0, "empty native source bank");
            let mut glyph_usage = vec![Usage::default(); glyph_count];
            let mut blocks = Vec::new();
            for (id, glyphs) in layout.chunks_exact(16).enumerate() {
                let usage = used.get(&(id as u16)).copied().unwrap_or_default();
                guide_metatiles += usage.guide;
                for &glyph in glyphs {
                    let u = glyph_usage.get_mut(usize::from(glyph)).with_context(|| {
                        format!("layout glyph {glyph} exceeds native bank {bank}")
                    })?;
                    u.add(usage);
                }
                blocks.push(json!({"id":id,"glyphs":glyphs,"usage":usage.value()}));
            }
            for (&block, u) in &used {
                ensure!(
                    usize::from(block) < blocks.len() || u.guide == 0,
                    "guide block 0x{block:02x} missing from {bank}"
                );
            }
            let mut glyphs = Vec::new();
            for (i, &usage) in glyph_usage.iter().enumerate() {
                let v = definition.palette_map.get(i).copied().unwrap_or(0);
                let physical = resolve_tileset_tile_index(source_count, i, (v >> 3) & 1);
                ensure!(
                    physical < source_count,
                    "source glyph resolution outside native bank"
                );
                let cell = imageops::crop_imm(
                    &sheet,
                    (physical as u32 % cols) * 8,
                    (physical as u32 / cols) * 8,
                    8,
                    8,
                )
                .to_image();
                let distinct = cell
                    .pixels()
                    .map(|px| px.0)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len();
                glyphs.push(json!({"id":i,"source_index":physical,"palette_byte":v,
                    "raw_rgba_sha256":sha(cell.as_raw()),"raw_distinct_colors":distinct,
                    "raw_fully_transparent":cell.pixels().all(|p|p[3]==0),"usage":usage.value()}));
            }
            let mut physical_glyphs = Vec::new();
            for i in 0..source_count {
                let cell =
                    imageops::crop_imm(&sheet, (i as u32 % cols) * 8, (i as u32 / cols) * 8, 8, 8)
                        .to_image();
                let logical_ids = glyphs
                    .iter()
                    .filter(|g| g["source_index"].as_u64() == Some(i as u64))
                    .map(|g| g["id"].clone())
                    .collect::<Vec<_>>();
                physical_glyphs.push(json!({"index":i,"raw_rgba_sha256":sha(cell.as_raw()),
                    "logical_ids":logical_ids,"raw_fully_transparent":cell.pixels().all(|p|p[3]==0)}));
            }
            let raw_preview = format!("{bank}-raw-source.png");
            sheet.save(out.join(&raw_preview))?;
            let mut previews = BTreeMap::new();
            // Base bank clock art, including actual native RGB555 choices.
            // Actual seasonal and location-specific render is in the Guide.
            for period in ["day", "night"] {
                let mut images = Assets::<Image>::default();
                let art =
                    load_tileset_art(&root, bank, period, &definition.palette_map, &mut images)?;
                ensure!(
                    art.metatile_layout.as_slice() == layout.as_slice(),
                    "renderer layout drift"
                );
                ensure!(
                    art.tile_handles.len() == glyph_count,
                    "renderer glyph count drift"
                );
                let mut atlas = RgbaImage::new(128, (((glyph_count + 15) / 16) * 8) as u32);
                for (i, handle) in art.tile_handles.iter().enumerate() {
                    let image = images.get(handle).context("base native texture missing")?;
                    let pixels = image.data.as_ref().context("missing CPU base tile")?;
                    let cell = RgbaImage::from_raw(8, 8, pixels.clone())
                        .context("bad base native RGBA tile")?;
                    imageops::replace(
                        &mut atlas,
                        &cell,
                        ((i % 16) * 8) as i64,
                        ((i / 16) * 8) as i64,
                    );
                    glyphs[i][format!("{period}_rgba_sha256")] = json!(sha(cell.as_raw()));
                    glyphs[i][format!("{period}_color_indices")] =
                        json!(&art.transition_tiles[i].indices[..]);
                    glyphs[i][format!("{period}_animated")] =
                        json!(art.animated_tiles.contains_key(&i));
                }
                let file = format!("{bank}-{period}-base.png");
                atlas.save(out.join(&file))?;
                previews.insert(
                    period,
                    json!({"file":file,"sha256":sha(&fs::read(out.join(&file))?)}),
                );
            }
            Ok(
                json!({"active_in_guide":active,"source_png_sha256":sha(&raw),"layout_sha256":sha(&layout),
                "source_pixel_dimensions":[sheet.width(),sheet.height()],"source_glyphs":source_count,
                "logical_glyphs":glyphs,"physical_glyphs":physical_glyphs,"raw_preview":{"file":raw_preview,"sha256":sha(&fs::read(out.join(&raw_preview))?)},"metatiles":blocks,"collision":definition.collision,
                "palette_map":definition.palette_map,"base_bank_previews":previews,
                "out_of_layout_inactive_refs":used.keys().filter(|b|usize::from(**b)>=layout.len()/16).collect::<Vec<_>>()}),
            )
        })();
        match result {
            Ok(v) => {
                banks.insert(bank.clone(), v);
            }
            Err(error) => {
                if active {
                    errors.push(format!("{bank}: {error:#}"));
                }
                banks.insert(bank.clone(),json!({"active_in_guide":active,"error":format!("{error:#}"),
                    "declared_collision":definition.collision,"palette_map":definition.palette_map,
                    "used_metatiles":used.iter().map(|(id,u)|json!({"id":id,"usage":u.value()})).collect::<Vec<_>>()}));
            }
        }
    }
    let inventory = json!({"schema":1,"source":source,"pack_sha256":sha(&fs::read(pack)?),
        "executable_sha256":sha(&fs::read(env::current_exe()?)?),
        "summary":{"guide_views":views.len(),"guide_sections":map_views.len(),"all_runtime_maps":maps.len(),
            "declared_banks":banks.len(),"active_guide_banks":active_count,"guide_static_metatiles":guide_metatiles,
            "active_bank_errors":errors},
        "scope":"Every declared bank/glyph/metatile, effective runtime map block grids and scripts. Base native bank art only; location-specific overlays, actor art and seasonal map compositing require independent owner and actual Guide audits.",
        "guide_map_views":map_views,"maps":maps,"banks":banks});
    fs::write(
        out.join("native-tile-inventory.json"),
        serde_json::to_vec_pretty(&inventory)?,
    )?;
    ensure!(
        errors.is_empty(),
        "active tile bank audit errors: {errors:?}"
    );
    Ok(())
}
