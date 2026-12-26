use anyhow::Result;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_runtime::CrystalRuntime;
use serde_json::json;
use std::{fs, path::PathBuf};
fn main()->Result<()> {
 let pack = PathBuf::from(std::env::var("MN_BADGE_TRAILS_PACK")?);
 let root=AssetRoot::new(pack.parent().unwrap());
 let rt=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(&pack)?)?;
 let data=rt.data();
 let mut rooms=serde_json::Map::new();
 for (id,m) in data.maps.iter().filter(|(id,_)|id.starts_with("Mn")) {
 let t=&data.tilesets[&m.attributes.tileset_name];
 rooms.insert(id.clone(), json!({"bank":m.attributes.tileset_name,"width":m.attributes.width,"height":m.attributes.height,"blocks":m.blocks,"warps":m.events.warps,"bg":m.events.bg_events,"coords":m.events.coord_events,"objects":m.objects,"collision":t.collision,"scriptBlocks":m.script_block_changes,"connections":m.attributes.connections}));
 }
 fs::write("target/interior-geometry.json",serde_json::to_vec(&rooms)?)?; Ok(())
}
