//! Isolated music routing and preservation checks against external Minnesota packs.
#![cfg(feature = "pack-authoring")]

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_assets::modpack::GameDataSet;
use crystal_assets::northstar_friend::{BEACON_V5_PAIR, BEACON_V6_PAIR};
use crystal_assets::{
    MinnesotaTune, ModpackAudioAsset, ModpackAudioKind, WILD_RICE_TUNES, northstar_score,
};
use crystal_audio::synth::{self, Program};
use crystal_core::state::GameState;
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::movement::MovementMode;

#[allow(dead_code)]
#[path = "../examples/prairie_score/catalog.rs"]
mod catalog;

#[test]
#[ignore = "requires CRYSTAL_OVERTURE_PARENT and CRYSTAL_OVERTURE_TARGET"]
fn overture_only_changes_the_selected_music() -> Result<()> {
    let read = |key| crystal_assets::read_verified_compiled_game_pack(std::env::var(key)?);
    let parent = read("CRYSTAL_OVERTURE_PARENT")?;
    let target = read("CRYSTAL_OVERTURE_TARGET")?;
    let revisions = crystal_assets::music_revisions::listening_recordings(&target.data().audio)?;
    let mut restored = target.data().clone();
    let added = restored.audio.split_off(parent.data().audio.len());
    let mut hashes = BTreeSet::new();
    let album = catalog::tracks()
        .map(|t| t.cue)
        .chain(catalog::other_themes());
    let scores: BTreeMap<_, _> = album.map(|t| (t.id, t)).collect();
    for &id in crystal_assets::OVERTURE_ARRANGEMENTS {
        let index = parent
            .data()
            .audio
            .iter()
            .position(|a| a.id == id)
            .context("missing Halls cue")?;
        let original = &parent.data().audio[index];
        let asset = &mut restored.audio[index];
        assert_eq!(asset.id, id);
        assert_ne!(asset.payload_hash, original.payload_hash, "unchanged {id}");
        // Older Overture packs still contain the faster route recordings.
        // Keep their integrity checks and compare the audible version to the score.
        if let Some(current) = revisions.iter().find(|a| a.id == id) {
            let midi = asset
                .midi_program
                .as_ref()
                .context("missing Overture program")?;
            check_music_program(asset, &synth::decode_midi(&midi.midi_base64)?)?;
            check_scene_audio(current, scores[id])?;
        } else {
            check_scene_audio(asset, scores[id])?;
        }
        assert!(hashes.insert(asset.payload_hash.clone()), "repeated {id}");
        asset.clone_from(original);
    }
    assert!(&restored == parent.data(), "changed Halls data or audio");
    assert!(target.compiled_audio() == parent.compiled_audio());
    assert_eq!(target.runtime_files().len(), parent.runtime_files().len());
    for (name, bytes) in parent.runtime_files() {
        if name != "data/northstar-save-compatibility.json" {
            assert!(target.runtime_files().get(name) == Some(bytes), "{name}");
        }
    }
    assert_eq!(added.len(), northstar_score::TRAINER_THEMES.len());
    for (asset, tune) in added.iter().zip(northstar_score::TRAINER_THEMES) {
        assert_eq!(asset.id, tune.id);
        check_scene_audio(asset, tune)?;
        let start = asset
            .loop_start_sample
            .context("missing trainer music loop")?;
        let end = asset.loop_end_sample.context("missing trainer music end")?;
        assert!(start > 0 && start < end, "{}", tune.id);
        assert!(
            hashes.insert(asset.payload_hash.clone()),
            "repeated audio for {}",
            tune.id
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_V5 and CRYSTAL_BEACON_V6"]
fn beacon_only_replaces_the_three_trainer_battles() -> Result<()> {
    let read = |key| crystal_assets::read_verified_compiled_game_pack(std::env::var(key)?);
    let parent = read("CRYSTAL_BEACON_V5")?;
    let target = read("CRYSTAL_BEACON_V6")?;
    // The live scores have moved on. Pin the matching editions before rendering
    // the programs stored in v6, so the archive remains the source for that mix.
    let v5 = parent.identity()?.content_hash;
    let v6 = target.identity()?.content_hash;
    assert!(
        BEACON_V5_PAIR
            .into_iter()
            .zip(BEACON_V6_PAIR)
            .any(|((_, before), (_, after))| v5 == before && v6 == after),
        "expected matching Beacon v5 and v6 editions"
    );
    let mut restored = target.data().clone();
    for tune in [
        northstar_score::JACKRABBIT,
        northstar_score::WHITECAPS,
        northstar_score::SWITCHBACK,
    ] {
        let index = parent
            .data()
            .audio
            .iter()
            .position(|asset| asset.id == tune.id)
            .context("missing Beacon trainer theme")?;
        let original = &parent.data().audio[index];
        let asset = &mut restored.audio[index];
        assert_eq!(asset.id, tune.id);
        assert_ne!(asset.payload_hash, original.payload_hash, "{}", tune.id);
        let midi = asset.midi_program.as_ref().context("missing v6 program")?;
        check_music_program(asset, &synth::decode_midi(&midi.midi_base64)?)?;
        asset.clone_from(original);
    }
    assert!(&restored == parent.data(), "other Beacon data changed");
    assert!(target.compiled_audio() == parent.compiled_audio());
    assert!(target.runtime_files() == parent.runtime_files());
    Ok(())
}

#[test]
fn gym_leaders_accelerate_and_keep_four_voices_together() -> Result<()> {
    let tune = northstar_score::NO_GROUND_GIVEN;
    let steady = tune.frames_per_tick;
    let fast = catalog::tracks()
        .find(|track| track.cue.id == "MUSIC_MN_SPARK_PLUG")
        .context("missing Spark Plug")?
        .cue
        .frames_per_tick;
    assert_eq!((steady, fast), (6, 5));
    let program = tune.program()?;
    let timing = synth::source_channel_timing(&program)?;
    assert_eq!(timing.looping_channels, [1, 2, 3, 4]);
    // The opening has four bars. Each tempo change applies to all four parts,
    // then the clock resets for the next pass through the refrain.
    assert!(timing.channel_frames.values().all(|&n| n == 17_408));
    for channel in program
        .music_data
        .channels
        .values()
        .filter(|c| c.number != Some(4))
    {
        let speeds: Vec<_> = channel
            .commands
            .iter()
            .filter(|c| c.command == "speed")
            .map(|c| c.args[0].parse::<u8>())
            .collect::<Result<_, _>>()?;
        assert_eq!(
            speeds,
            [
                steady, fast, steady, fast, steady, fast, steady, fast, steady
            ]
        );
    }
    Ok(())
}

#[test]
fn trainer_battles_keep_a_steady_beat_through_the_loop() -> Result<()> {
    for (tune, ticks_per_beat) in [
        (northstar_score::JACKRABBIT, 4),
        (northstar_score::WHITECAPS, 3),
        (northstar_score::SWITCHBACK, 4),
    ] {
        // Whitecaps uses triplets. All three themes resolve in four beats.
        for line in tune.score.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            assert!(!line.starts_with("@speed"), "{}: {line}", tune.id);
            if let Some((_, drums)) = line.rsplit_once('|') {
                assert_eq!(
                    drums.trim().len(),
                    4 * ticks_per_beat,
                    "{}: {line}",
                    tune.id
                );
            }
        }
        // Count across bar lines. A short pickup is fine, but the old
        // Jackrabbit solo ran for 29 consecutive attacks at the shortest step.
        let program = tune.program()?;
        for (name, channel) in &program.music_data.channels {
            let mut run = 0;
            for command in &channel.commands {
                match command.command.as_str() {
                    "pitch_slide" | "pitch_sweep" | "sweep" => {
                        panic!("unexpected {} in {name}", command.command);
                    }
                    "note" if command.args[1] == "1" => run += 1,
                    "note" | "rest" => run = 0,
                    _ => continue,
                }
                assert!(run < 4, "unbroken run of single ticks in {name}");
            }
        }
        let render = synth::render(&program, synth::SynthContext::cartridge()?)?;
        let pcm = render.downsample();
        let start = render.loop_samples[&1].div_ceil(2);
        assert_clean_loop(&pcm, start, tune.id);
        assert_no_dropouts(&pcm, tune.id);
    }
    Ok(())
}

#[test]
fn screen_door_morning_carries_the_tune_between_phrases() -> Result<()> {
    let tune = WILD_RICE_TUNES
        .iter()
        .find(|t| t.id == "MUSIC_MN_SCREEN_DOOR")
        .context("missing home theme")?;
    let render = synth::render(&tune.program()?, synth::SynthContext::cartridge()?)?;
    let pcm = render.downsample();
    let start = render.loop_samples[&1].div_ceil(2);
    assert_eq!((start, pcm.len() / 2), (35_441, 1_169_552));
    for side in 0..2 {
        assert!(pcm[2 * start + side].abs_diff(pcm[pcm.len() - 2 + side]) < 1_000);
    }
    assert_no_dropouts(&pcm, tune.id);
    Ok(())
}

fn assert_no_dropouts(pcm: &[i16], id: &str) {
    let (windows, _) = pcm.as_chunks::<{ 2 * 441 }>();
    for side in 0..2 {
        // A resting pulse can leave a DC offset. Check the swing within
        // each 20 ms window so a held voltage cannot hide a dropout.
        for (index, window) in windows.iter().enumerate() {
            let samples = window[side..].iter().copied().step_by(2);
            let (low, high) =
                samples.fold((i16::MAX, i16::MIN), |(lo, hi), s| (lo.min(s), hi.max(s)));
            assert!(
                high.abs_diff(low) > 2_048,
                "dropout in {id} at {} ms",
                index * 20
            );
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_DAYBREAK_PARENT and CRYSTAL_DAYBREAK_TARGET"]
fn daybreak_changes_only_screen_door_morning_and_keeps_trainer_music() -> Result<()> {
    let read = |key| crystal_assets::read_verified_compiled_game_pack(std::env::var(key)?);
    let parent = read("CRYSTAL_DAYBREAK_PARENT")?;
    let target = read("CRYSTAL_DAYBREAK_TARGET")?;
    let data = target.data();
    let mut restored = data.clone();
    let tune = *WILD_RICE_TUNES
        .iter()
        .find(|t| t.id == "MUSIC_MN_SCREEN_DOOR")
        .context("missing home theme")?;
    let index = restored
        .audio
        .iter()
        .position(|a| a.id == tune.id)
        .context("missing Screen Door Morning")?;
    let original = &parent.data().audio[index];
    let asset = &mut restored.audio[index];
    assert_eq!(original.id, tune.id);
    assert_ne!(asset.payload_hash, original.payload_hash);
    assert_eq!(asset.loop_start_sample, original.loop_start_sample);
    assert_eq!(asset.loop_end_sample, original.loop_end_sample);
    assert_eq!(asset.pcm_frame_count, original.pcm_frame_count);
    check_scene_audio(asset, tune)?;
    asset.clone_from(original);
    assert!(
        &restored == parent.data(),
        "unexpected change outside Screen Door Morning"
    );
    assert!(target.compiled_audio() == parent.compiled_audio());
    assert_eq!(target.runtime_files().len(), parent.runtime_files().len());
    for (name, bytes) in parent.runtime_files() {
        if name != "data/northstar-save-compatibility.json" {
            assert!(target.runtime_files().get(name) == Some(bytes), "{name}");
        }
    }

    let leader_theme = northstar_score::NO_GROUND_GIVEN.id;
    let mut count = BTreeMap::new();
    for (id, trainer) in &data.trainers.trainers {
        if id.starts_with("MN_") {
            let cue = data
                .minnesota_trainer_theme("MnWinona", &trainer.trainer_class, id)
                .context("trainer missing music")?;
            assert_eq!(
                cue == leader_theme,
                trainer.trainer_class.starts_with("MN_LEADER_"),
                "unexpected Gym Leader routing for {id}: {cue}"
            );
            *count.entry(cue).or_insert(0usize) += 1;
        }
    }
    let spark = count["MUSIC_MN_SPARK_PLUG"];
    let leaders = count[leader_theme];
    assert_eq!(leaders, 16, "eight Gym Leaders and their rematches");
    let mut regular = spark;
    for tune in [
        northstar_score::WHITECAPS,
        northstar_score::JACKRABBIT,
        northstar_score::SWITCHBACK,
    ] {
        let plays = count[tune.id];
        assert!(plays > 0 && plays < spark, "{count:?}");
        regular += plays;
    }
    println!(
        "Regular trainers: {spark}/{regular} Spark Plug. Leader battles: {leaders}. All cues: {count:?}"
    );
    assert_eq!((spark, regular), (131, 274), "{count:?}");
    Ok(())
}

fn check_scene_audio(asset: &ModpackAudioAsset, tune: MinnesotaTune) -> Result<()> {
    assert_eq!(asset.id, tune.id);
    check_music_program(asset, &tune.program()?)
}

fn check_music_program(asset: &ModpackAudioAsset, program: &Program) -> Result<()> {
    let id = asset.id.as_str();
    assert_eq!(asset.kind, ModpackAudioKind::Music);
    assert_eq!(
        asset.midi_program.as_ref().context("scene")?.midi_base64,
        synth::encode_midi(program)?
    );
    let rendered = synth::render(program, synth::SynthContext::cartridge()?)?;
    let start = rendered
        .loop_samples
        .get(&1)
        .map(|sample| sample.div_ceil(2));
    let pcm = rendered.downsample();
    let hash = pcm
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .fold(2166136261u32, |h, byte| {
            (h ^ u32::from(byte)).wrapping_mul(16777619)
        });
    assert_eq!(asset.payload_hash, Some(format!("{hash:08x}")));
    assert_eq!(asset.pcm_frame_count, Some(pcm.len() / 2));
    assert_eq!(asset.loop_start_sample, start);
    assert_eq!(asset.loop_end_sample, start.map(|_| pcm.len() / 2));
    if id == northstar_score::NO_GROUND_GIVEN.id
        || crystal_assets::OVERTURE_ARRANGEMENTS.contains(&id)
        || northstar_score::TRAINER_THEMES.iter().any(|t| t.id == id)
    {
        let start = start.context("missing music loop")?;
        assert_clean_loop(&pcm, start, id);
    }
    println!("{id} {hash:08x} frames={} loop={start:?}", pcm.len() / 2);
    Ok(())
}

fn assert_clean_loop(pcm: &[i16], start: usize, id: &str) {
    assert!(start > 0 && start < pcm.len() / 2, "{id}");
    assert!(
        pcm.iter().all(|x| x.unsigned_abs() < 32767),
        "clipping in {id}"
    );
    for side in 0..2 {
        let step = pcm[2 * start + side].abs_diff(pcm[pcm.len() - 2 + side]);
        assert!(step < 3000, "loop step {step} in {id}");
    }
}

#[test]
#[ignore = "requires CRYSTAL_FIRST_LIGHT_PARENT and CRYSTAL_FIRST_LIGHT_TARGET"]
fn first_light_preserves_the_campaign_and_plays_every_opening() -> Result<()> {
    let load = |key| -> Result<_> {
        crystal_assets::read_verified_compiled_game_pack(std::env::var(key)?)
    };
    let parent = load("CRYSTAL_FIRST_LIGHT_PARENT")?;
    let target = load("CRYSTAL_FIRST_LIGHT_TARGET")?;
    let data = target.data();
    let mut expected = parent.data().clone();
    for map in [
        "MnGrandMarais",
        "MnMaraisCedarApproach",
        "MnGrandMaraisShoreGate",
    ] {
        assert_eq!(data.map_music(map)?, Some(northstar_score::GRAND_MARAIS.id));
        let id = Some(northstar_score::GRAND_MARAIS.id.to_owned());
        expected
            .maps
            .get_mut(map)
            .context("shore map")?
            .attributes
            .music
            .clone_from(&id);
        if let Some(row) = expected.map_attributes.get_mut(map) {
            row.music = id;
        }
    }
    assert_eq!(
        data.map_music("MnGrandMaraisLighthouse")?,
        Some("MUSIC_MN_ARTIST_POINT")
    );
    let protected = [
        "MUSIC_MN_NORTH_STAR",
        "MUSIC_MN_NO_GROUND_GIVEN",
        "MUSIC_MN_DARE_YOU_TWICE",
        "MUSIC_MN_BLACK_ICE",
        "MUSIC_MN_SPARK_PLUG",
        "MUSIC_MN_TALL_GRASS",
        "MUSIC_MN_OWL_HOUR",
        "MUSIC_MN_LEGENDARY",
        "MUSIC_MN_KEEPSAKES_OPENING",
        "MUSIC_MN_HEADWATERS",
        "MUSIC_MN_HEAL",
    ];
    for original in &expected.audio {
        if !original.id.starts_with("MUSIC_MN_") || protected.contains(&original.id.as_str()) {
            assert!(data.audio.contains(original), "changed {}", original.id);
        }
    }
    assert_eq!(data.audio.len(), expected.audio.len() + 3);
    expected.audio.clone_from(&data.audio);
    assert!(&expected == data, "unrelated game data changed");
    assert!(target.compiled_audio() == parent.compiled_audio());
    for (name, bytes) in parent.runtime_files() {
        if name != "data/northstar-save-compatibility.json" {
            assert!(target.runtime_files().get(name) == Some(bytes), "{name}");
        }
    }
    let mut heard = BTreeSet::new();
    for track in data.audio.iter().filter(|a| a.id.starts_with("MUSIC_MN_")) {
        let id = track.id.as_str();
        assert!(heard.insert(id));
        let frames = track.pcm_frame_count.context("missing frame count")?;
        let decoded = crystal_audio::pcm::decode_midi_pcm(
            &track
                .midi_program
                .as_ref()
                .context("missing music program")?
                .midi_base64,
            crystal_audio::AudioPcmFormat {
                sample_rate_hz: 22_050,
                channels: 2,
                bits_per_sample: 16,
            },
            frames * 4,
            track.payload_hash.as_deref().context("missing checksum")?,
            track.loop_start_sample,
            track.loop_end_sample,
        )?;
        assert_eq!(decoded.samples.len(), frames * 2, "{id}");
        // A pickup can start quietly. It still needs an audible event in its first beat.
        assert!(
            decoded
                .samples
                .iter()
                .take(11_024)
                .any(|x| x.unsigned_abs() > 500),
            "late start {id}"
        );
        if northstar_score::FINITE.iter().any(|(t, _)| t.id == id) {
            assert!(decoded.loop_range.is_none());
        } else {
            let (start, end) = decoded.loop_range.context("missing music loop")?;
            assert!(start > 0 && start < end && end == frames, "{id}");
        }
        if matches!(
            id,
            "MUSIC_MN_GRAND_MARAIS"
                | "MUSIC_MN_FRIEND"
                | "MUSIC_MN_FRIEND_BATTLE"
                | "MUSIC_MN_FOUR_FRONTS"
        ) {
            println!(
                "{id} {:?} {frames} {:?}",
                track.payload_hash, decoded.loop_range
            );
        }
    }
    assert_eq!(heard.len(), 83);
    for cue in [
        northstar_score::GRAND_MARAIS,
        northstar_score::FRIEND,
        northstar_score::FRIEND_BATTLE,
    ] {
        assert!(heard.contains(cue.id));
    }
    for (name, map) in &data.maps {
        if !name.starts_with("Mn") {
            continue;
        }
        assert!(
            heard.contains(data.map_music(name)?.context("missing map music")?),
            "{name}"
        );
        for battle in &map.scripted_trainer_battles {
            let id = &battle.request.trainer_id;
            if id.starts_with("MN_JOSIE_") {
                assert_eq!(
                    data.minnesota_trainer_theme(name, "MN_TRAIL_PHOTOGRAPHER", id),
                    Some(northstar_score::FRIEND_BATTLE.id)
                );
            }
        }
    }
    Ok(())
}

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
    let ice_out = data
        .audio
        .iter()
        .any(|a| a.id == northstar_score::PROFESSOR.id);
    if ice_out {
        restore_scene_music(&mut restored, parent.data())?;
    }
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
    // The historical pack stays intact. Compare its revised legendary
    // performance with the same score that the player and Explorer hear.
    let revisions = crystal_assets::music_revisions::listening_recordings(&data.audio)?;
    for asset in &data.audio {
        if asset.id.starts_with("MUSIC_MN_") || active.contains(asset.id.as_str()) {
            let scene = northstar_score::LOOPS
                .into_iter()
                .chain(northstar_score::FINITE.map(|entry| entry.0))
                .find(|tune| tune.id == asset.id);
            if let Some(tune) = scene {
                assert!(ice_out);
                let audible = revisions.iter().find(|a| a.id == asset.id).unwrap_or(asset);
                check_scene_audio(audible, tune)?;
                if tune.id == northstar_score::HEAL.id {
                    let old = parent
                        .data()
                        .audio
                        .iter()
                        .find(|a| a.id == "MUSIC_HEAL")
                        .context("healing")?;
                    assert_eq!(asset.pcm_frame_count, old.pcm_frame_count);
                }
            } else {
                assert!(
                    score.audio.contains(asset),
                    "audio mismatch for {}",
                    asset.id
                );
            }
            assert!(checked.insert(&asset.id));
            if let Some(old) = parent.data().audio.iter().find(|a| a.id == asset.id) {
                originals.push(old.clone());
            }
        } else {
            originals.push(asset.clone());
        }
    }
    assert_eq!(checked.len(), 71 + 225 + if ice_out { 9 } else { 0 });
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

// Undo exactly two references and their derived indices before comparing the
// entire data set. Don't mask other changes in either of these scripts.
fn restore_scene_music(data: &mut GameDataSet, base: &GameDataSet) -> Result<()> {
    let speech = data
        .runtime_title_screen
        .program
        .subprograms
        .iter_mut()
        .find(|s| s.id == "oak_speech")
        .and_then(|s| s.phases.iter_mut().find(|p| p.id == "speech"))
        .context("professor")?;
    let mut music = speech
        .operations
        .iter_mut()
        .filter(|op| op.op == "play_audio");
    let audio = music
        .next()
        .and_then(|op| op.fields.get_mut("audio"))
        .context("welcome music")?;
    assert_eq!(audio, "MUSIC_MN_PROFESSOR");
    assert!(music.next().is_none());
    *audio = "MUSIC_ROUTE_30".into();
    let map = "MnWinonaFieldStation";
    let label = "MnNSEReedEncounter";
    let station = data.maps.get_mut(map).context("station")?;
    let entrance = station
        .script_audio_commands
        .iter_mut()
        .find(|a| a.source_script == label && a.command == "playmusic")
        .context("Reed")?;
    assert_eq!(entrance.audio_id.as_deref(), Some("MUSIC_MN_REED"));
    entrance.audio_id = Some("MUSIC_RIVAL_ENCOUNTER".into());
    assert_eq!(station.scripts[label], data.map_scripts[label]);
    let arrival = station
        .scripts
        .get_mut(label)
        .context("entry")?
        .as_array_mut()
        .context("scene")?;
    assert_eq!(arrival[entrance.command_index]["args"][0], "MUSIC_MN_REED");
    assert!(
        arrival[entrance.command_index + 1..]
            .iter()
            .any(|row| row["command"] == "playmapmusic")
    );
    arrival[entrance.command_index]["args"][0] = "MUSIC_RIVAL_ENCOUNTER".into();
    data.map_scripts
        .get_mut(label)
        .context("split scene")?
        .clone_from(&base.map_scripts[label]);
    let rivals = data
        .trainers
        .trainers
        .iter()
        .filter(|(_, t)| t.trainer_class == "MN_RIVAL_REED");
    assert_eq!(rivals.clone().count(), 7);
    for (id, trainer) in rivals {
        assert_eq!(
            data.minnesota_trainer_theme(map, &trainer.trainer_class, id),
            Some("MUSIC_MN_DARE_YOU_TWICE")
        );
    }
    Ok(())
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
