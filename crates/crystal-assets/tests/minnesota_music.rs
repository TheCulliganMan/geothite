//! Check the published themes against a local parent without starting the game.
use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::ModpackAudioKind;
use crystal_audio::synth::{self, SourceAudioClock, SynthContext};
use crystal_core::state::GameState;
use crystal_core::world::movement::MovementMode;

#[test]
#[ignore = "requires CRYSTAL_MN_MUSIC_BASE, CRYSTAL_MN_MUSIC_PACK and CRYSTAL_MN_CRY_WAV_DIR"]
fn themes_loop_in_time_and_only_replace_their_map_cues() -> Result<()> {
    let base =
        crystal_assets::read_verified_compiled_game_pack(std::env::var("CRYSTAL_MN_MUSIC_BASE")?)?;
    let pack =
        crystal_assets::read_verified_compiled_game_pack(std::env::var("CRYSTAL_MN_MUSIC_PACK")?)?;
    let directory = PathBuf::from(std::env::var("CRYSTAL_MN_CRY_WAV_DIR")?);
    let music = pack
        .data()
        .audio
        .iter()
        .filter(|asset| asset.kind == ModpackAudioKind::Music)
        .map(|asset| asset.id.clone())
        .collect::<BTreeSet<_>>();
    let mut expected = base.data().clone();
    let album = std::fs::read(directory.join("wildrice-suite.wav"))?;
    let mut remaining = &album[44..];
    for (name, id, bars, subdivisions, speed) in [
        ("MnWinona", "MUSIC_MN_SCREEN_DOOR", 32, 16, 6),
        ("MnR01C00R00", "MUSIC_MN_GRASS_STAINS", 24, 16, 8),
        ("MnRochester", "MUSIC_MN_WINDOWS_AT_DAWN", 32, 12, 11),
        ("MnStPaul", "MUSIC_MN_CAPITOL_STEPS", 40, 16, 7),
        ("MnIronHaulage", "MUSIC_MN_THIRD_SHIFT", 40, 12, 6),
        ("MnGrandMarais", "MUSIC_MN_FIVE_SKIPS", 32, 10, 12),
        ("MnLeagueChampion", "MUSIC_MN_CROWN_OF_WINTER", 40, 16, 8),
        ("MnStateFairgrounds", "MUSIC_MN_MIDWAY", 32, 16, 6),
        ("MnLakeItasca", "MUSIC_MN_FIRST_MILE", 24, 12, 10),
        ("MnDuluth", "MUSIC_MN_LIFT_BRIDGE", 24, 12, 9),
        ("MnBoundaryWaters", "MUSIC_MN_NORTHWIND", 24, 12, 8),
        ("MnMinneapolis", "MUSIC_MN_GREEN_LINE", 24, 16, 6),
    ] {
        let mut state = GameState::reset_wram_for_new_game();
        for (mode, cue) in [
            (MovementMode::Normal, id),
            (MovementMode::Surf, "MUSIC_SURF"),
            (MovementMode::Normal, id),
        ] {
            pack.data()
                .sync_current_map_music(&mut state, name, mode, &music)?;
            assert_eq!(state.script_runtime.current_music.as_deref(), Some(cue));
        }
        let asset = pack
            .data()
            .audio
            .iter()
            .find(|a| a.id == id)
            .context("theme")?;
        let program =
            synth::decode_midi(&asset.midi_program.as_ref().context("program")?.midi_base64)?;
        let timing = synth::source_channel_timing(&program)?;
        assert_eq!(timing.looping_channels, [1, 2, 3, 4]);
        let frames = (bars + 1) * subdivisions * speed;
        assert!(timing.channel_frames.values().all(|n| *n == frames));
        let mut clock = SourceAudioClock::new()?;
        clock.play(&program)?;
        for _ in 0..=frames {
            clock.update_vblank()?;
        }
        assert_eq!(
            clock
                .channels()
                .iter()
                .filter(|s| s.flags1 & 1 != 0)
                .count(),
            4
        );
        let rendered = synth::render(&program, SynthContext::cartridge()?)?;
        let start = rendered.loop_samples[&1].div_ceil(2);
        let pcm = rendered.downsample();
        let end = pcm.len() / 2;
        assert_eq!(
            (asset.loop_start_sample, asset.loop_end_sample),
            (Some(start), Some(end))
        );
        assert!(
            rendered
                .loop_samples
                .values()
                .all(|n| n.abs_diff(start * 2) <= 2)
        );
        assert!(rendered.channel_nonzero.values().all(|n| *n > 0));
        assert!(pcm.iter().all(|s| s.unsigned_abs() < 32767));
        for channel in 0..2 {
            assert!(
                pcm[start * 2 + channel].abs_diff(pcm[(end - 1) * 2 + channel]) < 3000,
                "{id} has a large loop discontinuity"
            );
        }
        let wav = std::fs::read(directory.join(format!("{id}.wav")))?;
        if id != "MUSIC_MN_SCREEN_DOOR" {
            let (pause, next) = remaining.split_at(22050 * 4);
            assert!(pause.iter().all(|byte| *byte == 0));
            remaining = next;
        }
        remaining = remaining
            .strip_prefix(&wav[44..])
            .with_context(|| format!("album audio differs for {id}"))?;
        assert!(
            wav[44..]
                .iter()
                .copied()
                .eq(pcm.iter().flat_map(|s| s.to_le_bytes()))
        );
        expected.maps.get_mut(name).context("map")?.attributes.music = Some(id.into());
        if let Some(attributes) = expected.map_attributes.get_mut(name) {
            attributes.music = Some(id.into());
        }
        if let Some(previous) = expected.audio.iter_mut().find(|a| a.id == id) {
            *previous = asset.clone();
        } else {
            expected.audio.push(asset.clone());
        }
    }
    assert!(remaining.is_empty(), "unexpected trailing album audio");
    assert!(&expected == pack.data(), "unrelated game data changed");
    assert!(base.runtime_files() == pack.runtime_files());
    assert!(base.compiled_audio() == pack.compiled_audio());
    assert!(
        crystal_assets::build_minnesota_music(&pack)? == pack,
        "not idempotent"
    );
    Ok(())
}
