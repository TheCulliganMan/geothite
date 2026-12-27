//! Private staging input for the read-only guide. Sample compiled terrain and
//! trainer sight at map setup without loading a save or advancing game time.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, northstar_friend};
use serde_json::{Value, json};

#[path = "../../src/guide_geometry.rs"]
mod guide_geometry;
use guide_geometry::room;

#[path = "atlas.rs"]
mod atlas;

pub(super) fn export(
    data: &GameDataSet,
    manifest: &Value,
    index: &Value,
    out: &Path,
) -> Result<()> {
    let mut rooms = BTreeMap::new();
    for view in manifest["maps"].as_array().context("views")? {
        for section in view["sections"].as_array().context("sections")? {
            let id = section["map"].as_str().context("room")?;
            let spatial = room(data, id).with_context(|| format!("reviewing {id}"))?;
            ensure!(rooms.insert(id, spatial).is_none(), "repeated room {id}");
        }
    }
    let mut catalog = BTreeMap::new();
    for post in index["posts"].as_array().context("trainers")? {
        for team in post["teams"].as_array().context("teams")? {
            let id = team["id"].as_str().context("party ID")?;
            let party = data
                .trainers
                .get(id)
                .context("party")?
                .party
                .iter()
                .map(|p| json!({"species":p.species,"level":p.level}))
                .collect::<Vec<_>>();
            catalog.insert(id, party);
        }
    }
    let stop = &northstar_friend::STOPS[2];
    let world = serde_json::from_slice(&fs::read(out.join("world-audit.json"))?)?;
    let review = json!({"atlas":atlas::previews(out, manifest, &world)?, "schema":1, "source":index["source"],"packSha256": index["packSha256"],
        "contentSha256":index["contentSha256"],"version":index["version"],"edition":index["edition"],
        "practice":{"flags":northstar_friend::PRACTICE,"actor":stop.actor,"completion":stop.done},
        "rooms": rooms,"catalog":catalog,
        "manifestSha256":super::hash(&out.join("manifest.json"))?,
        "trainersSha256":super::hash(&out.join("trainers.json"))?,
        "worldSha256":super::hash(&out.join("world-audit.json"))?});
    fs::write(out.join("review-input.json"), serde_json::to_vec(&review)?)?;
    Ok(())
}
