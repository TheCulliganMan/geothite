//! Exact effective native map/block/glyph export for an offline tile ledger.
//! CPU asset loading only. No window, GPU, gameplay, saves, or deployment.
use super::super::load_tileset_art;
use anyhow::{Context, Result, ensure};
use bevy::{asset::Assets, image::Image};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[test]
#[ignore = "requires CRYSTAL_GYM_TEST_PACK and NORTHSTAR_NATIVE_TILE_LEDGER path"]
fn northstar_effective_native_tile_ledger() -> Result<()> {
    let (_, runtime, _) = super::minnesota_gyms::load();
    let root = runtime.materialize_runtime_files()?;
    let mut maps = BTreeMap::new();
    let mut outdoor_banks = BTreeSet::new();
    for (name, m) in &runtime.data().maps {
        ensure!(
            m.blocks.len() == usize::from(m.attributes.width) * usize::from(m.attributes.height),
            "{name} block dimensions"
        );
        let env = m.attributes.environment.as_deref().unwrap_or("");
        if matches!(env, "ROUTE" | "TOWN" | "FOREST" | "WATER") {
            outdoor_banks.insert(m.attributes.tileset_name.clone());
        }
        maps.insert(name,json!({"bank":m.attributes.tileset_name,"border":m.attributes.border_block,"environment":env,"width":m.attributes.width,"height":m.attributes.height,"blocks":m.blocks,"connections":m.attributes.connections}));
    }
    let mut banks = BTreeMap::new();
    for bank in outdoor_banks {
        let sheet = runtime
            .data()
            .tilesets
            .get(&bank)
            .with_context(|| format!("{bank} collision bank"))?;
        let bytes = |key: &str| runtime.runtime_file(key).map(|v| v.to_vec());
        let layout = bytes(&format!("data/tilesets/{bank}_metatiles.bin"))
            .with_context(|| format!("{bank} native layout"))?;
        let pixels = bytes(&format!("gfx/tilesets/{bank}.2bpp"));
        let file_json = |suffix: &str| -> Result<Option<Value>> {
            bytes(&format!("data/tilesets/{bank}_{suffix}.json"))
                .map(|b| serde_json::from_slice(&b).with_context(|| format!("{bank} {suffix}")))
                .transpose()
        };
        let mut images = Assets::<Image>::default();
        let art = load_tileset_art(&root, &bank, "day", &sheet.palette_map, &mut images)
            .with_context(|| format!("{bank} effective native visual loader"))?;
        ensure!(
            art.metatile_layout == layout,
            "{bank} loaded visual layout differs from archive"
        );
        let animations:BTreeMap<_,_>=art.animated_tiles.iter().map(|(id,a)|(*id,json!({"frameCount":a.frames.len(),"frameTicks":a.frame_ticks,"phaseOffset":a.phase_offset,"restless":a.requires_forest_restless,"caveWaterComposite":a.cave_water_composite,"additionalSchedule":a.additional_schedule}))).collect();
        let day:Vec<_>=art.transition_tiles.iter().map(|t|json!({"indices":t.indices.to_vec(),"palette":t.palette,"priorityFromRow":t.priority_from_row})).collect();
        banks.insert(bank.clone(),json!({"collision":sheet.collision,"paletteMap":sheet.palette_map,"layout":layout,"glyphBitplanes":pixels,"repaint":file_json("repaint")?,"foregrounds":file_json("foregrounds")?,"backgrounds":file_json("backgrounds")?,"animations":animations,"effectiveDayTiles":day}));
    }
    let report = json!({"schema":1,"packContent":runtime.pack_identity().content_hash,"scope":"Effective materialized runtime data; all maps, all outdoor-bank native CPU day tile loader and animated glyph registrations. Not final per-map compositor coverage.","maps":maps,"banks":banks});
    std::fs::write(
        std::env::var("NORTHSTAR_NATIVE_TILE_LEDGER")?,
        serde_json::to_vec(&report)?,
    )?;
    Ok(())
}
