//! Install Minnesota-only character art without changing classes or parties.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde_json::json;

use crate::{
    CompiledGamePack, LoadedCompiledGamePack, MapModule, TRAINER_PORTRAIT_OVERRIDES_PATH,
    TrainerPortraitOverrides, minnesota_native_npc, minnesota_trainer_art,
    northstar_journey_revision,
};

const KEEPSAKES: [(&str, &str); 2] = [
    (
        "f4b3bbc3b451154a7361fe32f3829b6025ae9d91541385c8fdbce4b34041c583",
        "c692079fe22b516afe71424914b11eaf518ccb6ed6107d2902d64cf7dd494640",
    ),
    (
        "7b236778d5c0a09d944e176475e6fbc6f5cd32564275bc52c091cb1edf903e72",
        "9fd25d570876ab444f53ec3f7f891309cb6e87fc211dec1cd66711b249c77c2c",
    ),
];

const PROFESSOR: &str = "mn_prof_tamarack";
const CAST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../planning/minnesota/npcs/northstar-v01/cast"
);

/// Builds the raw and hosted trainer editions, carrying forward Keepsakes saves.
///
/// # Errors
/// Rejects different parents, missing or inconsistent art, incomplete trainer
/// coverage, and differences between the independently updated hosted editions.
pub fn build_northstar_trainers_revision(
    raw_parent: &LoadedCompiledGamePack,
    hosted_parent: &LoadedCompiledGamePack,
) -> Result<[CompiledGamePack; 2]> {
    northstar_journey_revision::build_pair(
        raw_parent,
        hosted_parent,
        KEEPSAKES,
        16,
        "northstar-trainers-v1",
        |pack| install(pack).map(drop),
    )
}

// Keep the cyclists' existing tokens and give Casey a private field sprite.
pub(super) fn field_name(portrait: &str) -> &str {
    match portrait {
        "mn_portrait_city_cyclist_f" => "mn_city_cyclist_f",
        "mn_portrait_city_cyclist_m" => "mn_city_cyclist_m",
        "mn_portrait_champion" => "mn_casey",
        _ => portrait,
    }
}

fn sprite_token(portrait: &str) -> String {
    format!("SPRITE_{}", field_name(portrait).to_ascii_uppercase())
}

fn compile_character(portrait: &str) -> Result<BTreeMap<String, Vec<u8>>> {
    ensure!(
        portrait.starts_with("mn_")
            && portrait
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_'),
        "expected a Minnesota portrait, got {portrait}"
    );
    let path = Path::new(CAST).join(format!("{portrait}.json"));
    let source = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let art = minnesota_native_npc::compile(&source, None).with_context(|| portrait.to_owned())?;
    ensure!(
        art.contains_key(&format!("gfx/trainers/{portrait}.png")),
        "wrong identity for {portrait}"
    );
    Ok(art)
}

/// Installs four-ink fallbacks and returns the resolved cast, including Tamarack.
pub(super) fn install(pack: &mut CompiledGamePack) -> Result<BTreeSet<String>> {
    let mut bindings =
        TrainerPortraitOverrides::from_runtime_files(&pack.runtime_files, &pack.data.trainers)?;
    // The commuters originally shared Camper and Picnicker class art.
    for number in 1..=18 {
        let id = format!("MN_EXTRA_MPLS_CYCLE_{number:02}");
        let entry = bindings.trainers.get_mut(&id).with_context(|| id.clone())?;
        entry.portrait = match entry.portrait.as_str() {
            "mn_portrait_camper" => "mn_portrait_city_cyclist_m",
            "mn_portrait_picnicker" => "mn_portrait_city_cyclist_f",
            _ => anyhow::bail!("unexpected cyclist portrait for {id}"),
        }
        .into();
    }
    let mut cast = BTreeSet::from([PROFESSOR.to_owned()]);
    let mut trainers = BTreeMap::new();
    for (id, trainer) in &pack.data.trainers.trainers {
        let portrait = bindings.resolve(id, &trainer.trainer_class);
        if id.starts_with("MN_") {
            trainers.insert(id.clone(), sprite_token(&portrait));
            cast.insert(portrait);
        } else {
            ensure!(!portrait.starts_with("mn_"), "shared portrait on {id}");
        }
    }
    ensure!(
        trainers.len() == 337 && cast.len() == 51,
        "incomplete Minnesota cast"
    );
    for portrait in &cast {
        for (path, bytes) in compile_character(portrait)? {
            let path = if path.starts_with("gfx/sprites/") {
                path.replace(portrait, field_name(portrait))
            } else {
                path
            };
            if path.ends_with(".gbcpal") {
                ensure!(
                    pack.runtime_files
                        .get(&path)
                        .is_none_or(|old| old == &bytes),
                    "palette drift at {path}"
                );
            } else {
                ensure!(
                    pack.runtime_files.get(&path) != Some(&bytes),
                    "unchanged art at {path}"
                );
            }
            pack.runtime_files.insert(path, bytes);
        }
        pack.data
            .sprite_palette_defaults
            .entry(sprite_token(portrait))
            .or_insert(0);
    }
    pack.runtime_files
        .insert(TRAINER_PORTRAIT_OVERRIDES_PATH.into(), bindings.to_json()?);
    bind_fields(pack, &trainers)?;
    Ok(cast)
}

fn bind_fields(pack: &mut CompiledGamePack, trainers: &BTreeMap<String, String>) -> Result<()> {
    let mut count = 0;
    let mut referenced = BTreeSet::new();
    for room in pack
        .data
        .maps
        .values_mut()
        .filter(|room| room.id.starts_with("Mn"))
    {
        let mut edits = Vec::new();
        for actor in &room.objects {
            // Leaders, Elite Four and Reed already have dedicated field banks.
            // Casey starts her battle in a separate script. The foreman also
            // appears in a second, dialogue-only scene after his battle.
            let trainer = match actor.script.as_str() {
                "MnLeagueChampionChallenge" => Some("MN_CHAMPION"),
                "MN_VERDIGRIM_FOREMAN" => Some("MN_LODE_FOREMAN"),
                _ => room
                    .trainer_scripts
                    .get(&actor.script)
                    .or_else(|| {
                        room.scripted_trainer_battles
                            .iter()
                            .find(|battle| battle.source_script == actor.script)
                            .map(|battle| &battle.request)
                    })
                    .map(|request| request.trainer_id.as_str()),
            };
            if let Some(id) = trainer {
                let sprite = trainers
                    .get(id)
                    .with_context(|| format!("unknown trainer {id}"))?;
                if *sprite != actor.sprite {
                    edits.push((actor.script.clone(), [actor.x, actor.y], sprite));
                }
            }
        }
        for (script, tile, sprite) in &edits {
            rebind(room, script, *tile, sprite)?;
        }
        if !edits.is_empty() {
            let events = room
                .attributes
                .map_events_label
                .as_ref()
                .context("map events label")?;
            let commands = room
                .map_event_section_commands
                .iter()
                .map(|row| json!({"command": row.command, "args": row.args}))
                .collect();
            pack.data
                .map_scripts
                .insert(events.clone(), serde_json::Value::Array(commands));
            pack.data
                .npcs
                .insert(room.id.clone(), serde_json::to_value(&room.objects)?);
        }
        for actor in &room.objects {
            if actor.sprite.starts_with("SPRITE_MN_") && actor.sprite != "SPRITE_MN_CANOE_RACK" {
                referenced.insert(actor.sprite.clone());
                count += 1;
            }
        }
    }
    let mut expected: BTreeSet<_> = trainers.values().cloned().collect();
    expected.insert(sprite_token(PROFESSOR));
    ensure!(
        count == 333 && expected == referenced,
        "missing regional field actors"
    );
    Ok(())
}

fn rebind(room: &mut MapModule, script: &str, tile: [u16; 2], sprite: &str) -> Result<()> {
    let actor = room
        .objects
        .iter_mut()
        .find(|actor| actor.script == script && [actor.x, actor.y] == tile)
        .context("field actor")?;
    ensure!(actor.sprite_has_facings, "static trainer {script}");
    let [x, y] = tile.map(|value| value.to_string());
    let mut matches = room.map_event_section_commands.iter_mut().filter(|row| {
        row.command == "object_event"
            && row.args.get(11).is_some_and(|label| label == script)
            && row.args[0] == x
            && row.args[1] == y
    });
    let event = matches
        .next()
        .with_context(|| format!("event for {script}"))?;
    ensure!(
        matches.next().is_none() && event.args[2] == actor.sprite,
        "ambiguous or stale {script}"
    );
    actor.sprite = sprite.into();
    event.args[2] = sprite.into();
    // R10's original room script predates its added trainers. Only its typed
    // event section and split payload include them. Keep that raw subset intact.
    let has_source = room
        .attributes
        .map_events_label
        .as_ref()
        .and_then(|label| room.scripts.get(label))
        .and_then(serde_json::Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row["command"] == "object_event" && row["args"][11] == script)
        });
    if has_source {
        minnesota_trainer_art::rebind_actor_event_source(room, script, tile, sprite)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;

    use anyhow::{Context, Result};

    use super::{CAST, compile_character, sprite_token};

    #[test]
    fn northstar_trainers_have_distinct_complete_native_banks() -> Result<()> {
        let mut tokens = BTreeSet::new();
        let mut portraits = BTreeSet::new();
        let mut poses = BTreeSet::new();
        for entry in fs::read_dir(CAST)? {
            let path = entry?.path();
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .context("character name")?;
            let art = compile_character(name)?;
            assert!(
                tokens.insert(sprite_token(name)),
                "duplicate field token {name}"
            );
            let portrait = &art[&format!("gfx/trainers/{name}.2bpp")];
            assert!(
                portraits.insert(portrait.clone()),
                "duplicate portrait {name}"
            );
            let (frames, remainder) = art[&format!("gfx/sprites/{name}.2bpp")].as_chunks::<64>();
            assert!(remainder.is_empty());
            assert_eq!(frames.len(), 6);
            for pose in frames {
                assert!(poses.insert(*pose), "duplicate pose {name}");
            }
        }
        assert_eq!((portraits.len(), poses.len()), (51, 306));
        Ok(())
    }
}
