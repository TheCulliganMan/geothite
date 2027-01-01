//! Optional city paper with stable, seed-selected native wild disguises.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;

#[cfg(any(test, feature = "pack-authoring"))]
use crate::CompiledGamePack;
use crate::minnesota_talk::street_homes;
use crate::route_hidden_items_south::free_floor;
use crate::runtime_script_authoring::{self as scripts, command as c};
use crate::{GameDataSet, MapModule};

#[cfg(any(test, feature = "pack-authoring"))]
const MANIFEST: &str = "minnesota-city-note-mimics-v1";
const SOURCE: &str = include_str!("../../../planning/minnesota/city-note-mimics.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Notes {
    schema_version: u8,
    seed: u64,
    mimic_numerator: usize,
    mimic_denominator: usize,
    cities: Vec<City>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct City {
    map: String,
    code: String,
    entry: [u16; 2],
    notes: Vec<[u16; 2]>,
    encounters: Vec<Encounter>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Encounter {
    species: String,
    level: u8,
    scale_level: bool,
}

#[cfg(test)]
use crate::minnesota_runtime_policy::preserves_city_note_level as preserves_authored_level;

fn selected_notes(source: &Notes, city: &City) -> BTreeSet<usize> {
    let mut ranked = (0..city.notes.len())
        .map(|index| {
            let digest = Sha256::digest(format!(
                "city-note-v1/{}/{}/{}",
                source.seed, city.map, index
            ));
            (digest, index)
        })
        .collect::<Vec<_>>();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .take(city.notes.len() * source.mimic_numerator / source.mimic_denominator)
        .map(|(_, index)| index)
        .collect()
}

fn validate(source: &Notes) -> Result<()> {
    ensure!(
        source.schema_version == 1
            && source.mimic_denominator > 0
            && source.mimic_denominator <= 100
            && source.mimic_numerator > 0
            && source.mimic_numerator <= 100
            && source.mimic_numerator * 2 < source.mimic_denominator,
        "city notes require a strict minority of mimics"
    );
    let mut maps = BTreeSet::new();
    let mut codes = BTreeSet::new();
    for city in &source.cities {
        ensure!(
            matches!(city.map.as_str(), "MnMinneapolis" | "MnStPaul" | "MnDuluth")
                && maps.insert(&city.map)
                && codes.insert(&city.code)
                && !city.code.is_empty()
                && city.code.bytes().all(|b| b.is_ascii_uppercase()),
            "unique supported city/code required"
        );
        let count = city.notes.len() * source.mimic_numerator / source.mimic_denominator;
        ensure!(
            city.notes.len() <= 12
                && !city.encounters.is_empty()
                && count >= city.encounters.len()
                && count > 0,
            "each city must retain its encounter choices and ordinary notes"
        );
        ensure!(
            city.encounters
                .iter()
                .any(|e| e.species == "JOTLET" && !e.scale_level),
            "every city needs a genuinely low-level basic-form slot"
        );
        for encounter in &city.encounters {
            let minimum = match encounter.species.as_str() {
                "JOTLET" => 1,
                "MEMOFOLD" => 24,
                "RECALLISK" => 44,
                _ => anyhow::bail!("only the existing Jotlet family may mimic notes"),
            };
            ensure!(
                (minimum..=60).contains(&encounter.level),
                "invalid family level"
            );
            ensure!(
                encounter.scale_level || (encounter.species == "JOTLET" && encounter.level <= 12),
                "native-level refuge must remain a low-level Jotlet"
            );
        }
    }
    ensure!(!source.cities.is_empty(), "at least one city required");
    Ok(())
}

impl GameDataSet {
    /// Append walkable papers after the Twin Cities streets and all existing
    /// event identifiers are final. Already published notes retain their scripts.
    ///
    /// # Errors
    /// Returns an error for invalid notes, conflicting identities or scripts
    /// that cannot be installed on the current maps.
    pub fn materialize_city_notes(&mut self) -> Result<()> {
        let source: Notes = serde_json::from_str(SOURCE)?;
        validate(&source)?;
        for city in &source.cities {
            if !matches!(city.map.as_str(), "MnMinneapolis" | "MnStPaul") {
                continue;
            }
            let Some(room) = self.maps.get(&city.map) else {
                continue;
            };
            if room
                .objects
                .iter()
                .any(|o| o.script.starts_with("MnCityNote"))
            {
                continue;
            }
            for encounter in &city.encounters {
                ensure!(
                    self.pokemon.contains_key(&encounter.species)
                        && self
                            .minnesota_dex_members()
                            .any(|id| id == encounter.species),
                    "inactive city note species {}",
                    encounter.species
                );
            }
            install_city(self, &source, city, Installation::Runtime)?;
        }
        Ok(())
    }
}

#[derive(PartialEq)]
enum Installation {
    Runtime,
    #[cfg(any(test, feature = "pack-authoring"))]
    Publication,
}

fn install_city(
    data: &mut GameDataSet,
    source: &Notes,
    city: &City,
    mode: Installation,
) -> Result<()> {
    let room = data.maps.get(&city.map).context("installed city")?;
    ensure!(
        room.attributes.environment.as_deref() == Some("TOWN"),
        "outdoor city required"
    );
    ensure!(
        room.objects.len() + city.notes.len() <= MAX_MAP_OBJECTS,
        "city object capacity"
    );
    let selected = selected_notes(source, city);
    let mut encounters = city.encounters.iter().cycle();
    let mut tiles = BTreeSet::new();
    let mut papers = Vec::new();
    for (index, &[x, y]) in city.notes.iter().enumerate() {
        let encounter = if selected.contains(&index) {
            encounters.next()
        } else {
            None
        };
        ensure!(
            [x, y] != city.entry && tiles.insert((x, y)),
            "duplicate note or entry"
        );
        if !free_floor(data, room, (x, y)) {
            // An edited city may already use this square. Consume its slot
            // above so the remaining papers keep their original disguises.
            ensure!(
                mode == Installation::Runtime,
                "occupied note in {} at ({x}, {y})",
                city.map
            );
            continue;
        }
        let id = format!("MN_CITY_NOTE_{}_{:02}", city.code, index + 1);
        let label = format!("MnCityNote{}{:02}", city.code, index + 1);
        ensure!(
            !room
                .objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(&id))
                && !room.scripts.contains_key(&label)
                && data
                    .map_scripts
                    .range(label.clone()..)
                    .next()
                    .is_none_or(|(k, _)| !k.starts_with(&label)),
            "occupied note identity {id}"
        );
        let (mut paper, _) = street_homes::resident(&label, "SPRITE_PAPER", (x, y), "DOWN");
        paper.sprite_has_facings = false;
        paper.spritemovedata = "SPRITEMOVEDATA_STILL".into();
        paper.event_flag = if encounter.is_some() {
            format!("EVENT_{id}_REVEALED")
        } else if city.map != "MnDuluth" {
            format!("EVENT_{id}_RECYCLED")
        } else {
            "-1".into()
        };
        paper.object_identifier = Some(id);
        papers.push((index, paper, encounter));
    }
    let constants = &mut data.story_event_script_constants;
    let mut last = constants
        .global
        .iter()
        .chain(constants.maps.values().flatten())
        .filter(|(key, _)| key.starts_with("EVENT_"))
        .filter_map(|(_, value)| u16::try_from(*value).ok())
        .max()
        .context("city event IDs")?;
    for (_, paper, _) in &papers {
        let flag = &paper.event_flag;
        if flag != "-1" {
            last = last.checked_add(1).context("city event capacity")?;
            ensure!(
                !constants
                    .maps
                    .values()
                    .any(|local| local.contains_key(flag))
                    && constants
                        .global
                        .insert(flag.clone(), i64::from(last))
                        .is_none(),
                "occupied {flag}"
            );
        }
    }
    crate::world_quests_north::edit(data, &city.map, |room| {
        for (index, paper, encounter) in papers {
            let label = &paper.script;
            let id = paper
                .object_identifier
                .as_deref()
                .context("paper identity")?;
            if let Some(encounter) = encounter {
                install_mimic(room, label, id, &paper.event_flag, encounter)?;
            } else {
                install_reminder(room, label, id, &paper.event_flag, index)?;
            }
            room.objects.push(paper);
        }
        scripts::refresh_event_section(room);
        Ok(())
    })
}

fn install_reminder(
    map: &mut MapModule,
    label: &str,
    id: &str,
    flag: &str,
    index: usize,
) -> Result<()> {
    let text = format!("{label}Text");
    if scripts::scene_dialogue().contains_key(&text) {
        scripts::scene_text(map, &text)?;
    } else {
        // Duluth and custom seeds retain the pack's generic reminders.
        let reminders = [
            "Call home tonight.",
            "Return that book.",
            "Water the fern.",
            "Bring spare mitts.",
        ];
        scripts::text(
            map,
            &text,
            &["A loose reminder.", reminders[index % reminders.len()]],
        );
    }
    if flag == "-1" {
        return scripts::put(map, label, vec![c("jumptext", &[&text])]);
    }
    let recycled = format!("{label}Recycled");
    map.scripts.insert(
        recycled.clone(),
        scripts::scene_pages("MnLooseNoteRecycled")?,
    );
    let mut rows = scripts::say(&text);
    rows.extend([
        c("setevent", &[flag]),
        c("disappear", &[id]),
        c("jumptext", &[&recycled]),
    ]);
    scripts::put(map, label, rows)
}

/// Publish the same fixed paper discoveries in an offline city pack.
///
/// # Errors
/// Rejects unsupported/occupied cities or identities, unsafe placements,
/// non-active family species, duplicate publication, invalid native scripts,
/// or invalid resulting pack data. The borrowed parent is unchanged on error.
#[cfg(any(test, feature = "pack-authoring"))]
pub fn build_city_note_mimics(base: &CompiledGamePack, source: &str) -> Result<CompiledGamePack> {
    crate::verify_compiled_game_pack_for_runtime(base)?;
    ensure!(
        !base.report.manifests.iter().any(|m| m == MANIFEST),
        "city notes already installed"
    );
    let source: Notes = serde_json::from_str(source)?;
    validate(&source)?;
    let policy = crate::authored_regional_approach::policy()?;
    let mut pack = base.clone();
    for city in &source.cities {
        let map = pack.data.maps.get(&city.map).context("installed city")?;
        let before = city_reachable(&pack, map, city.entry)?;
        let tiles = city.notes.iter().copied().collect::<BTreeSet<_>>();
        ensure!(tiles.is_subset(&before), "unreachable note in {}", city.map);
        for encounter in &city.encounters {
            ensure!(
                policy.target(&pack, &encounter.species, Some(encounter.level))?
                    == encounter.species,
                "active regional family member required"
            );
        }
        install_city(&mut pack.data, &source, city, Installation::Publication)?;
        let after = city_reachable(&pack, &pack.data.maps[&city.map], city.entry)?;
        ensure!(
            before.difference(&after).all(|tile| tiles.contains(tile)),
            "notes must not block city travel: {}",
            city.map
        );
    }
    pack.report.manifests.push(MANIFEST.into());
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(&pack)?;
    Ok(pack)
}

// Use native numeric bridge/ledge permissions rather than a FLOOR-only flood.
#[cfg(any(test, feature = "pack-authoring"))]
fn city_reachable(
    pack: &CompiledGamePack,
    map: &MapModule,
    entry: [u16; 2],
) -> Result<BTreeSet<[u16; 2]>> {
    let occupied = map.objects.iter().map(|o| [o.x, o.y]).collect();
    Ok(
        crate::authored_route_surface::walking_map_distances(pack, map, entry, &occupied)?
            .into_keys()
            .collect(),
    )
}

fn install_mimic(
    map: &mut MapModule,
    label: &str,
    id: &str,
    flag: &str,
    encounter: &Encounter,
) -> Result<()> {
    let battle = format!(
        "{label}{}",
        if encounter.scale_level {
            "Challenge"
        } else {
            "Native"
        }
    );
    let text = format!("{label}RevealText");
    let empty = format!("{label}NoParty");
    let end = format!("{label}End");
    map.scripts
        .insert(text.clone(), scripts::scene_pages("MnLooseNoteReveal")?);
    map.scripts.insert(
        format!("{empty}Text"),
        scripts::scene_pages("MnLooseNoteEmpty")?,
    );
    map.scripts.insert(
        empty.clone(),
        json!([c("jumptext", &[&format!("{empty}Text")])]),
    );
    map.scripts.insert(end.clone(), json!([c("end", &[])]));
    // Like the Agatot stones, a wild note stays available after an escape.
    // The standalone Duluth edition retains its original reveal timing.
    let retry = map.id != "MnDuluth";
    let mut reveal = vec![
        c("checkevent", &[flag]),
        c("iftrue", &[&end]),
        c("readvar", &["VAR_PARTYCOUNT"]),
        c("ifequal", &["0", &empty]),
    ];
    reveal.extend(scripts::say(&text));
    let mut fight = vec![
        c("loadvar", &["VAR_BATTLETYPE", "BATTLETYPE_NORMAL"]),
        c(
            "loadwildmon",
            &[&encounter.species, &encounter.level.to_string()],
        ),
        c("startbattle", &[]),
        c("reloadmapafterbattle", &[]),
    ];
    let remove = [c("setevent", &[flag]), c("disappear", &[id])];
    if retry {
        fight.push(c("ifequal", &["2", &end]));
        fight.extend(remove);
    } else {
        reveal.extend(remove);
    }
    reveal.push(c("sjump", &[&battle]));
    fight.push(c("end", &[]));
    scripts::put(map, label, reveal)?;
    scripts::put(map, &battle, fight)
}

#[cfg(test)]
#[path = "city_note_mimics_tests.rs"]
mod tests;
