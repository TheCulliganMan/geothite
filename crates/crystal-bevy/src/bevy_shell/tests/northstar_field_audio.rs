//! Isolated field actions using compiled Minnesota scripts and the Bevy audio pump.

use anyhow::{Context, Result};
use bevy::prelude::{App, Update};
use crystal_assets::ModpackAudioKind;
use crystal_core::models::{Dv, ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};

use super::super::{
    BevyRuntimeShell, FieldPackPocket, arm_visible_active_script_cursor,
    execute_visible_active_script_step, give_selected_held_item, open_visible_field_pack_pocket,
    northstar_field_audio::JosieHeal, play_pending_audio, queue_visible_current_music,
    queue_visible_shell_sound_effect, take_selected_held_item,
    use_selected_party_item_on,
};
use super::{interior_life, winona};

const STATION: &str = "MnWinonaFieldStation";
const MARAIS: &str = "MnGrandMaraisFieldStation";

fn fixture(map: &str, tile: (i16, i16)) -> BevyRuntimeShell {
    let (root, runtime) = winona::load();
    let mut shell = interior_life::fixture(&root, &runtime, map, tile).shell;
    shell.pending_audio.clear();
    shell.audio_source_cache.clear();
    shell
}

fn wounded_party(shell: &mut BevyRuntimeShell) -> Result<()> {
    for id in ["POUCHID", "KINDLIT"] {
        let mut partner = shell
            .shell
            .runtime()
            .data()
            .create_pokemon(id, 10, Dv::default())?;
        partner.hp = 1;
        assert!(
            shell
                .shell
                .session_mut()
                .state_mut()
                .storage
                .party
                .add_pokemon(partner)
        );
    }
    shell
        .shell
        .session_mut()
        .state_mut()
        .sync_party_from_storage();
    Ok(())
}

fn step(shell: &mut BevyRuntimeShell, label: &str, command: &str) -> Result<()> {
    let index = shell
        .shell
        .runtime()
        .compiled_script_commands(label)?
        .iter()
        .position(|row| {
            row["command"] == command && (command != "special" || row["args"][0] == "HealParty")
        })
        .with_context(|| format!("{label} has no {command}"))?;
    arm_visible_active_script_cursor(shell, label, index);
    execute_visible_active_script_step(shell)
}

fn sounds(shell: &BevyRuntimeShell) -> Vec<&str> {
    shell
        .pending_audio
        .iter()
        .map(|cue| cue.audio_id.as_str())
        .collect()
}

fn capture_heal(shell: &BevyRuntimeShell, label: &str) {
    let (key, audio) = shell
        .audio_source_cache
        .iter()
        .find(|(key, _)| key.audio_id == "MUSIC_HEAL" && !key.looped)
        .expect("missing one-shot Center PCM");
    let frames = audio.samples.len() / usize::from(audio.format.channels);
    let hash = super::super::bevy_audio_fnv1a32(audio.bytes.as_ref());
    assert!(audio.loop_range.is_none());
    println!("{label} -> {} {frames} frames, no loop, fnv1a {hash:08x}", key.audio_id);
    if let Some(dir) = std::env::var_os("MN_HEAL_DIR") {
        let path = std::path::PathBuf::from(dir).join(format!("{label}.wav"));
        crystal_audio::wav::write_canonical_wav(&path, &audio.samples)
            .expect("write healing receipt");
        assert_eq!((frames, hash), (49_839, 0x9a74_62f5));
    }
}

fn assert_playback(shell: BevyRuntimeShell, label: &str, ids: &[&str]) {
    let mut app = App::new();
    app.insert_resource(shell)
        .add_systems(Update, play_pending_audio);
    for (i, id) in ids.iter().enumerate() {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(sounds(shell), ids[i + 1..]);
        if *id == "SFX_FULL_HEAL" {
            capture_heal(shell, label);
        } else {
            assert!(
                shell
                    .audio_source_cache
                    .keys()
                    .any(|key| key.audio_id == *id && !key.looped),
                "no one-shot PCM for {id}"
            );
        }
        // No device clock runs in this test. The following sound must stay
        // pending until playback has actually finished.
        if i + 1 < ids.len() {
            app.update();
            let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
            assert_eq!(sounds(&shell), ids[i + 1..]);
            shell.active_transient_kind = None;
            shell.transient_audio_playing = false;
        }
    }
    let distinct = ids.iter().collect::<std::collections::BTreeSet<_>>();
    super::assert_audio_cache_contains_non_silent_pcm(app.world(), distinct.len());
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn rival_heal_sounds_once_for_the_whole_party_and_leaves_music_alone() -> Result<()> {
    let mut shell = fixture(STATION, (2, 8));
    wounded_party(&mut shell)?;
    let music = shell.active_music.clone();
    step(&mut shell, "MnNSEReedEncounter", "special")?;
    let snapshot = shell.shell.snapshot()?;
    assert_eq!(snapshot.party.slots.len(), 2);
    assert!(
        snapshot
            .party
            .slots
            .iter()
            .all(|slot| slot.pokemon.hp == slot.pokemon.max_hp)
    );
    assert_eq!(sounds(&shell), ["SFX_FULL_HEAL"]);
    assert_eq!(shell.active_music, music);
    assert!(!shell.heal_music_active && !shell.visible_wait_sfx_boundary);
    step(&mut shell, "MnNSEReedEncounter", "special")?;
    assert_eq!(sounds(&shell), ["SFX_FULL_HEAL"], "no new recovery");
    queue_visible_shell_sound_effect(&mut shell, "SFX_ITEM")?;
    assert_playback(shell, "Reed", &["SFX_FULL_HEAL", "SFX_ITEM"]);
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_josie_heal_music() -> Result<()> {
    let (root, runtime) = winona::load();
    for stop in &crystal_assets::northstar_friend::STOPS[2..] {
        let label = format!("MnJosie{}Victory", stop.name);
        let (map, actor) = runtime
            .data()
            .maps
            .iter()
            .find_map(|(name, room)| {
                room.objects.iter()
                    .find(|actor| actor.object_identifier.as_deref() == Some(stop.actor))
                    .map(|actor| (name, actor))
            })
            .with_context(|| format!("missing {}", stop.actor))?;
        let tile = (actor.x as i16, actor.y as i16 + 1);
        let mut shell = interior_life::fixture_at_tile(&root, &runtime, map, tile).shell;
        shell.pending_audio.clear();
        wounded_party(&mut shell)?;
        step(&mut shell, &label, "special")?;
        let snapshot = shell.shell.snapshot()?;
        assert_eq!(snapshot.party.slots.len(), 2);
        assert!(snapshot.party.slots.iter().all(|slot| slot.pokemon.hp == slot.pokemon.max_hp));
        queue_visible_current_music(&mut shell)?;
        assert_eq!(sounds(&shell), ["MUSIC_HEAL"]);
        let command = &shell.pending_audio[0];
        assert_eq!(command.kind, ModpackAudioKind::Music);
        assert!(!command.looped && !shell.heal_music_active && !shell.visible_wait_sfx_boundary);
        let mut app = App::new();
        app.insert_resource(shell).add_systems(Update, play_pending_audio);
        app.update();
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        capture_heal(&shell, &label);
        let (_, audio) = shell.audio_source_cache.iter()
            .find(|(key, _)| key.audio_id == "MUSIC_HEAL")
            .context("missing Center jingle")?;
        assert!(audio.loop_range.is_none() && audio.samples.iter().any(|&sample| sample != 0));
        let frames = audio.samples.len() / usize::from(audio.format.channels);
        assert!(matches!(shell.josie_heal, Some(JosieHeal::PlayingUntil(_))));
        queue_visible_current_music(&mut shell)?;
        assert_eq!(shell.active_music.as_deref(), Some("MUSIC_HEAL"));
        // Advance only the presentation deadline. The fixture has no device.
        shell.josie_heal = Some(JosieHeal::PlayingUntil(bevy::platform::time::Instant::now()));
        shell.shell.session_mut().state_mut().script_runtime.active_text_label = None;
        queue_visible_current_music(&mut shell)?;
        let route = shell.shell.current_music_id().context("missing route music")?;
        assert_eq!(shell.active_music.as_deref(), Some(route));
        assert!(shell.josie_heal.is_none());
        println!("{map} {label} -> Music MUSIC_HEAL {frames} frames -> {route}");
    }
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn clinic_leaves_the_healing_sound_to_the_machine() -> Result<()> {
    let mut shell = fixture("MnRochesterPokecenter1F", (3, 3));
    wounded_party(&mut shell)?;
    step(&mut shell, ".ok@PokecenterNurseScript", "special")?;
    let snapshot = shell.shell.snapshot()?;
    assert!(snapshot.party.slots[0].pokemon.hp > 1);
    assert!(sounds(&shell).is_empty());
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn plain_gifts_only_sound_on_success_and_preserve_authored_receipts() -> Result<()> {
    let mut shell = fixture(MARAIS, (5, 4));
    let filler = shell.shell.runtime().data().item("HARD_STONE")?.clone();
    let bag = &mut shell.shell.session_mut().state_mut().bag;
    for _ in 0..ITEM_POCKET_CAPACITY {
        assert!(
            bag.add_item(&filler, MAX_ITEM_STACK)
                .expect("fill one item slot")
        );
    }
    step(&mut shell, "MnMaraisTravelMedicine", "giveitem")?;
    assert!(sounds(&shell).is_empty());
    assert!(shell.pending_item_notification.is_none());
    shell.shell.session_mut().state_mut().bag.items.clear();
    step(&mut shell, "MnMaraisTravelMedicine", "giveitem")?;
    assert_eq!(shell.pending_item_notification.as_deref(), Some("POTION"));
    assert_eq!(sounds(&shell), ["SFX_ITEM"]);
    assert!(!shell.visible_wait_sfx_boundary);
    // The standard item fanfare already outranks a dialogue click.
    shell.active_transient_kind = Some(ModpackAudioKind::SoundEffect);
    shell.current_sfx_priority = shell
        .shell
        .runtime()
        .audio()
        .require_sound_effect_priority("SFX_READ_TEXT_2")?;
    assert_playback(shell, "Item", &["SFX_ITEM"]);
    for (map, tile, label) in [
        (STATION, (2, 8), "MnWSupplies"),
        ("MnRochesterFossilLab", (3, 5), "MnLabSecondLens"),
    ] {
        let mut shell = fixture(map, tile);
        step(&mut shell, label, "giveitem")?;
        assert!(shell.pending_item_notification.is_some());
        assert!(sounds(&shell).is_empty(), "{label} has an authored receipt");
    }
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn tm_reward_survives_the_dialogue_click() -> Result<()> {
    for click_first in [true, false] {
        let mut shell = fixture("MnRochesterGym", (13, 15));
        if click_first {
            queue_visible_shell_sound_effect(&mut shell, "SFX_READ_TEXT_2")?;
        }
        step(&mut shell, "MnRochesterGymLeaderReward", "giveitem")?;
        if !click_first {
            queue_visible_shell_sound_effect(&mut shell, "SFX_READ_TEXT_2")?;
        }
        assert_playback(shell, "TM", &["SFX_READ_TEXT_2", "SFX_GET_TM"]);
    }
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn gift_partner_gets_one_fanfare_even_with_a_nickname_prompt() -> Result<()> {
    let mut shell = fixture(MARAIS, (5, 4));
    step(&mut shell, "MnMaraisPartnerGift", "givepoke")?;
    assert_eq!(sounds(&shell), ["SFX_CAUGHT_MON"]);
    assert!(shell.pending_name_choice.is_some());
    assert_playback(shell, "Pokemon", &["SFX_CAUGHT_MON"]);
    let mut shell = fixture(STATION, (2, 8));
    step(&mut shell, "MN_W_CHIKORITA", "givepoke")?;
    assert!(shell.pending_name_choice.is_some());
    assert!(sounds(&shell).is_empty(), "starter has a later fanfare");
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn potion_and_held_item_transfers_follow_successful_mutations() -> Result<()> {
    let mut shell = fixture(STATION, (2, 8));
    wounded_party(&mut shell)?;
    shell.shell.add_bag_item("POTION", 1)?;
    open_visible_field_pack_pocket(&mut shell, FieldPackPocket::Items)?;
    use_selected_party_item_on(&mut shell, 0)?;
    assert_eq!(sounds(&shell), ["SFX_FULL_HEAL"]);
    shell.field_notice = None;
    shell.shell.add_bag_item("BERRY", 1)?;
    open_visible_field_pack_pocket(&mut shell, FieldPackPocket::Items)?;
    shell.party_held_item_give_target = Some(0);
    give_selected_held_item(&mut shell)?;
    assert_eq!(sounds(&shell), ["SFX_FULL_HEAL", "SFX_SWITCH_POCKETS"]);
    shell.field_notice = None;
    take_selected_held_item(&mut shell)?;
    assert_playback(
        shell,
        "Potion",
        &["SFX_FULL_HEAL", "SFX_SWITCH_POCKETS", "SFX_SWITCH_POCKETS"],
    );
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn clinic_machine_timing() -> Result<()> {
    use super::super::queue_battle_intro_cry;
    use bevy::prelude::{IntoScheduleConfigs, KeyCode, Res, ResMut, Resource};

    #[derive(Default, Resource)]
    struct MachineCues(Vec<(u16, String)>);

    fn record(shell: Res<BevyRuntimeShell>, mut cues: ResMut<MachineCues>) {
        if let Some(machine) = &shell.visible_heal_machine {
            for cue in &shell.pending_audio {
                assert!(!cue.looped);
                cues.0.push((machine.frame, cue.audio_id.clone()));
            }
        }
    }

    let mut shell = fixture("MnRochesterPokecenter1F", (3, 3));
    wounded_party(&mut shell)?;
    let music = shell
        .shell
        .current_music_id()
        .context("clinic music")?
        .to_owned();
    let mut app = super::integrated_shell_test_app(shell);
    app.init_resource::<MachineCues>().add_systems(
        Update,
        record
            .after(queue_battle_intro_cry)
            .before(play_pending_audio),
    );
    let mut started = None;
    for tick in 0..900 {
        if tick == 2 {
            super::press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowUp);
        } else if started.is_none() && tick % 12 == 6 {
            super::press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        } else {
            app.update();
        }
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
        if shell.visible_heal_machine.is_some() {
            started.get_or_insert(tick);
        }
        let Some(start) = started else { continue };
        match tick - start {
            0..=59 => assert_eq!(shell.active_music.as_deref(), Some("MUSIC_NONE")),
            // The jingle must survive closing the machine and the following
            // pause 30 (60 display frames), until RestartMapMusic.
            60..=200 => assert_eq!(shell.active_music.as_deref(), Some("MUSIC_HEAL")),
            _ => {
                capture_heal(shell, "Center");
                assert!(!shell.heal_music_active);
                assert_eq!(shell.active_music.as_deref(), Some(music.as_str()));
                let ball = "SFX_SECOND_PART_OF_ITEMFINDER".to_owned();
                assert_eq!(
                    app.world().resource::<MachineCues>().0,
                    [(0, ball.clone()), (30, ball), (60, "MUSIC_HEAL".to_owned())]
                );
                return Ok(());
            }
        }
    }
    anyhow::bail!("nurse did not complete the healing sequence")
}

#[test]
#[ignore = "requires a Minnesota pack in CRYSTAL_WINONA_TEST_PACK"]
fn battle_recovery_uses_one_center_jingle() -> Result<()> {
    use super::super::{queue_visible_battle_sound_effect, queue_visible_item_recovery_animation};
    use crystal_core::battle::turn::BattleSide;

    let mut shell = fixture(STATION, (2, 8));
    let snapshot = shell.shell.snapshot()?;
    queue_visible_item_recovery_animation(&mut shell, &snapshot, "Recovered!", BattleSide::Player);
    let animation = shell.visible_move_animations.pop_back().context("missing RECOVER animation")?;
    assert_eq!(animation.sound_events.len(), 1);
    let (frame, sound) = &animation.sound_events[0];
    println!("{} {frame}/{} {}", animation.animation_label, animation.total_frames, sound.id);
    queue_visible_battle_sound_effect(&mut shell, sound, animation.player_move)?;
    assert_eq!(sounds(&shell), ["SFX_FULL_HEAL"]);
    assert!(shell.pending_audio[0].battle_sound.is_some());
    assert_playback(shell, "Battle", &["SFX_FULL_HEAL"]);
    Ok(())
}
