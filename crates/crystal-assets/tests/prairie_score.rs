//! Isolated music routing and preservation checks against the external Wild Rice pack.
#![cfg(feature = "pack-authoring")]

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_assets::modpack::GameDataSet;
use crystal_assets::{ModpackAudioKind, WILD_RICE_TUNES};
use crystal_audio::synth;
use crystal_core::state::GameState;
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::movement::MovementMode;

#[test]
#[ignore = "requires CRYSTAL_PRAIRIE_BASE and CRYSTAL_PRAIRIE_PACK"]
fn regional_score_preserves_the_donor_and_routes_live_cues() -> Result<()> {
    let base =
        crystal_assets::read_verified_compiled_game_pack(std::env::var("CRYSTAL_PRAIRIE_BASE")?)?;
    let pack =
        crystal_assets::read_verified_compiled_game_pack(std::env::var("CRYSTAL_PRAIRIE_PACK")?)?;
    let data = pack.data();
    let music = music_ids(data);
    let mut expected = base.data().clone();
    // Only the twelve original Minnesota scores may be reorchestrated in
    // place. Check against their actual written parts, including the clock.
    for tune in WILD_RICE_TUNES {
        let index = expected
            .audio
            .iter()
            .position(|a| a.id == tune.id)
            .with_context(|| format!("missing donor cue {}", tune.id))?;
        let installed = &data.audio[index];
        assert_eq!(installed.id, tune.id);
        assert_eq!(installed.kind, ModpackAudioKind::Music);
        let midi = installed
            .midi_program
            .as_ref()
            .context("missing regional MIDI")?;
        assert_eq!(
            midi.midi_base64,
            synth::encode_midi(&tune.program()?)?,
            "{}",
            tune.id
        );
        expected.audio[index] = installed.clone();
    }
    expected.runtime_title_screen.title_music = Some("MUSIC_MN_HEADWATERS".to_string());
    assert_eq!(
        data.runtime_title_screen.title_music,
        expected.runtime_title_screen.title_music
    );
    assert!(music.contains("MUSIC_MN_HEADWATERS"));
    assert!(
        data.audio.starts_with(&expected.audio),
        "an existing audio program changed"
    );
    let added = &data.audio[expected.audio.len()..];
    assert!(!added.is_empty());
    for asset in added {
        assert!(
            asset.kind == ModpackAudioKind::Music && asset.id.starts_with("MUSIC_MN_"),
            "unexpected addition {}",
            asset.id
        );
    }
    expected.audio.extend_from_slice(added);
    let mut roads = BTreeMap::new();
    for (name, map) in &mut expected.maps {
        if !name.starts_with("Mn") {
            assert_eq!(
                data.map_music(name)?,
                map.attributes.music.as_deref(),
                "{name}"
            );
            continue;
        }
        let cue = data
            .checked_map_music(name, &music)?
            .with_context(|| format!("{name} lacks music"))?;
        assert!(cue.starts_with("MUSIC_MN_"), "{name} uses {cue}");
        if let Some(road) = name.strip_prefix("MnR")
            && let Some((number, tile)) = road.split_once('C')
            && let Some((column, row)) = tile.split_once('R')
            && column.parse::<u8>().is_ok()
            && row.parse::<u8>().is_ok()
        {
            let number = number.parse::<u8>()?;
            let entry = roads.entry(number).or_insert_with(|| cue.clone());
            assert_eq!(entry, &cue, "music changes at {name}");
        }
        if let Some(attributes) = expected.map_attributes.get_mut(name) {
            attributes.music = Some(cue.clone());
        }
        map.attributes.music = Some(cue);
    }
    assert!(roads.keys().copied().eq(1..=20));
    let mut hashes = BTreeSet::new();
    for (number, cue) in &roads {
        let recording = data
            .audio
            .iter()
            .find(|asset| &asset.id == cue)
            .with_context(|| format!("missing Route {number} cue"))?;
        let hash = recording
            .payload_hash
            .as_deref()
            .context("missing route PCM hash")?;
        assert!(
            hashes.insert(hash),
            "Route {number} repeats another road’s audio"
        );
    }
    assert!(
        &expected == data,
        "game data changed outside the Minnesota soundtrack and its assignments"
    );
    assert!(
        base.runtime_files() == pack.runtime_files(),
        "runtime file changes"
    );
    assert!(
        base.compiled_audio() == pack.compiled_audio(),
        "compiled audio changes"
    );

    for (name, cue) in [
        ("MnWinona", "MUSIC_MN_PORCH_LIGHT"),
        ("MnWinonaFieldStation", "MUSIC_MN_FIELD_NOTES"),
        ("MnGrandMaraisFieldStation", "MUSIC_MN_FIELD_NOTES"),
        ("MnGrandMarais", "MUSIC_MN_ARTIST_POINT"),
        ("MnMaraisCedarApproach", "MUSIC_MN_ARTIST_POINT"),
        ("MnR11C00R00", "MUSIC_MN_ROUTE_11"),
        ("MnInternationalFalls", "MUSIC_MN_RIVER_LIGHTS"),
        ("MnStCloud", "MUSIC_MN_COTTONWOOD"),
        ("MnStCloudStation", "MUSIC_MN_GREEN_LINE"),
        ("MnRochester", "MUSIC_MN_WINDOWS_AT_DAWN"),
        ("MnBoundaryIntake", "MUSIC_MN_BLUE_SPARKS"),
        ("MnR01C00R00", "MUSIC_MN_KITE_STRING"),
        ("MnR02C00R00", "MUSIC_MN_GRASS_STAINS"),
        ("MnR04C00R00", "MUSIC_MN_ROUTE_04"),
        ("MnR13C00R00", "MUSIC_MN_ROUTE_13"),
        ("MnR16C00R00", "MUSIC_MN_ROUTE_16"),
        ("MnStPaulLowertownCafe", "MUSIC_MN_TUCK_IN"),
        ("MnBemidji", "MUSIC_MN_LAKE_STREET"),
        ("MnMinneapolis", "MUSIC_MN_AFTER_HOURS"),
        ("MnMinneapolisCornerHome", "MUSIC_MN_MIDWAY"),
        ("MnMinneapolisDispatchOffice", "MUSIC_MN_COLD_STORAGE"),
        ("MnMinneapolisDispatcherHouse", "MUSIC_MN_KITCHEN_WINDOW"),
        ("MnDuluth", "MUSIC_MN_BREAKWATER"),
        ("MnStPaul", "MUSIC_MN_CATHEDRAL_HILL"),
        ("MnStateFairgrounds", "MUSIC_MN_BLUE_RIBBON"),
        ("MnLeagueChampion", "MUSIC_MN_ONE_MORE_STEP"),
    ] {
        assert_eq!(data.map_music(name)?, Some(cue), "{name}");
    }

    let road = "MnR01C00R00";
    check_trainer_music(base.data(), data)?;
    check_movement_music(
        data,
        &music,
        road,
        "MUSIC_MN_FREEWHEEL",
        "MUSIC_MN_FOLLOWING_WAKES",
    )?;
    check_movement_music(
        base.data(),
        &music_ids(base.data()),
        road,
        "MUSIC_BICYCLE",
        "MUSIC_SURF",
    )?;
    check_movement_music(data, &music, "Route29", "MUSIC_BICYCLE", "MUSIC_SURF")?;
    for (time, cue) in [
        (TimeOfDay::Morning, "MUSIC_MN_TALL_GRASS"),
        (TimeOfDay::Day, "MUSIC_MN_TALL_GRASS"),
        (TimeOfDay::Night, "MUSIC_MN_OWL_HOUR"),
    ] {
        assert_eq!(data.wild_battle_music_for_map_time(road, time)?, cue);
        for name in ["Route29", "Route1"] {
            assert_eq!(
                data.wild_battle_music_for_map_time(name, time)?,
                base.data().wild_battle_music_for_map_time(name, time)?,
                "{name}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_HARBOR_PARENT, CRYSTAL_HARBOR_TARGET and CRYSTAL_PRAIRIE_PACK"]
fn harbor_preserves_wilds_and_matches_the_explorer() -> Result<()> {
    let read = |name| crystal_assets::read_verified_compiled_game_pack(std::env::var(name)?);
    let parent = read("CRYSTAL_HARBOR_PARENT")?;
    let target = read("CRYSTAL_HARBOR_TARGET")?;
    let reference = read("CRYSTAL_PRAIRIE_PACK")?;
    let data = target.data();
    let score = reference.data();
    let mut restored = data.clone();
    let mut active = BTreeSet::new();
    for species in data.minnesota_dex_numbers().into_keys() {
        let voice = &data.pokemon_cries[species];
        assert_eq!(voice, &score.pokemon_cries[species]);
        assert!(voice.cry.starts_with("CRY_MN_"));
        active.insert(voice.cry.as_str());
        restored
            .pokemon_cries
            .get_mut(species)
            .context("active cry")?
            .clone_from(&parent.data().pokemon_cries[species]);
    }
    assert_eq!(active.len(), 225);
    // Compare the complete program, PCM hash, frame count and loop points.
    let mut checked = BTreeSet::new();
    let mut originals = Vec::new();
    for asset in &data.audio {
        if asset.id.starts_with("MUSIC_MN_") || active.contains(asset.id.as_str()) {
            assert!(
                score.audio.contains(asset),
                "audio mismatch for {}",
                asset.id
            );
            assert!(checked.insert(&asset.id));
            if let Some(old) = parent.data().audio.iter().find(|a| a.id == asset.id) {
                originals.push(old.clone());
            }
        } else {
            originals.push(asset.clone());
        }
    }
    assert_eq!(checked.len(), 71 + 225);
    restored.audio = originals;
    for (name, map) in &mut restored.maps {
        if name.starts_with("Mn") {
            assert_eq!(data.map_music(name)?, score.map_music(name)?, "{name}");
            map.attributes
                .music
                .clone_from(&parent.data().maps[name].attributes.music);
            if let Some(attrs) = restored.map_attributes.get_mut(name) {
                attrs
                    .music
                    .clone_from(&parent.data().map_attributes[name].music);
            }
        }
    }
    assert_eq!(
        data.runtime_title_screen.title_music,
        score.runtime_title_screen.title_music
    );
    restored
        .runtime_title_screen
        .title_music
        .clone_from(&parent.data().runtime_title_screen.title_music);
    assert!(&restored == parent.data(), "non-audio game data changed");
    assert!(target.compiled_audio() == parent.compiled_audio());
    let files = target.runtime_files();
    assert_eq!(files.len(), parent.runtime_files().len());
    for (path, bytes) in parent.runtime_files() {
        if path != "data/northstar-save-compatibility.json" {
            assert!(files.get(path) == Some(bytes), "{path}");
        }
    }
    check_trainer_music(parent.data(), data)?;
    check_movement_music(
        data,
        &music_ids(data),
        "MnR01C00R00",
        "MUSIC_MN_FREEWHEEL",
        "MUSIC_MN_FOLLOWING_WAKES",
    )
}

fn music_ids(data: &GameDataSet) -> BTreeSet<String> {
    data.audio
        .iter()
        .filter(|asset| asset.kind == ModpackAudioKind::Music)
        .map(|asset| asset.id.clone())
        .collect()
}

fn check_movement_music(
    data: &GameDataSet,
    music: &BTreeSet<String>,
    map: &str,
    bike: &str,
    surf: &str,
) -> Result<()> {
    let background = data.map_music(map)?.context("missing overworld music")?;
    let mut state = GameState::reset_wram_for_new_game();
    for (mode, cue) in [
        (MovementMode::Normal, background),
        (MovementMode::Bike, bike),
        (MovementMode::Normal, background),
        (MovementMode::Surf, surf),
        (MovementMode::SurfPika, surf),
        (MovementMode::Skate, background),
    ] {
        data.sync_current_map_music(&mut state, map, mode, music)?;
        assert_eq!(
            state.script_runtime.current_music.as_deref(),
            Some(cue),
            "{map} {mode:?}"
        );
    }
    Ok(())
}

fn check_trainer_music(base: &GameDataSet, data: &GameDataSet) -> Result<()> {
    // Use the packed classes. A trainer's approach music does not establish
    // their battle theme, and the Elite Four also satisfy the leader predicate.
    for (id, cue) in [
        ("MN_GYM_3_TRAINER_1", "MUSIC_MN_SPARK_PLUG"),
        ("MN_ICE_ENFORCER", "MUSIC_MN_BLACK_ICE"),
        ("MN_LODE_CHIEF", "MUSIC_MN_BLACK_ICE"),
        ("MN_REED_WINONA", "MUSIC_MN_DARE_YOU_TWICE"),
        ("MN_GYM_1", "MUSIC_MN_NO_GROUND_GIVEN"),
        ("MN_GYM_8_REMATCH", "MUSIC_MN_NO_GROUND_GIVEN"),
        ("MN_LEAGUE_1", "MUSIC_MN_FOUR_FRONTS"),
        ("MN_LEAGUE_2", "MUSIC_MN_FOUR_FRONTS"),
        ("MN_LEAGUE_3", "MUSIC_MN_FOUR_FRONTS"),
        ("MN_LEAGUE_4", "MUSIC_MN_FOUR_FRONTS"),
        ("MN_CHAMPION", "MUSIC_MN_NORTH_STAR"),
    ] {
        let trainer = data
            .trainers
            .trainers
            .get(id)
            .with_context(|| format!("missing trainer {id}"))?;
        let class = &trainer.trainer_class;
        assert_eq!(
            data.minnesota_trainer_theme("MnWinona", class, id),
            Some(cue),
            "{id} ({class})"
        );
        assert_eq!(
            data.minnesota_trainer_theme("Route29", class, id),
            None,
            "{id}"
        );
        assert_eq!(
            base.minnesota_trainer_theme("MnWinona", class, id),
            None,
            "{id}"
        );
    }
    Ok(())
}
