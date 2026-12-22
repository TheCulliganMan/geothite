//! Check the player-facing promise at Casey's replacement boundary.
use bevy::prelude::{ButtonInput, KeyCode};
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton::{A, Down};
use crystal_core::models::Dv;
use crystal_core::state::{BattleMemory, BattleStyle};
use crystal_runtime::CrystalRuntime;

use super::super::{
    VisibleShellController, advance_visible_battle_animation_frame, advance_visible_battle_text_frames,
    apply_visible_runtime_controls, battle_message_page, claim_visible_battle_rewards,
    mark_runtime_snapshot_dirty, prepare_visible_battle_entry, press_visible_a_button,
    reset_visible_battle_presentation, restore_visible_loaded_runtime_state, run_bevy_action,
    stage_visible_battle_messages, visible_battle_animation_owns_frame,
    visible_battle_message_is_complete, visible_battle_message_text,
    visible_message_is_player_send_out,
};
use super::badge_trails::load;
use super::interior_life::fixture;
use super::winona::press;

const ROOM: &str = "MnLeagueChampion";

fn casey_battle(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    style: BattleStyle,
) -> VisibleShellController {
    let mut c = fixture(root, runtime, ROOM, (5, 8));
    let state = c.shell.shell.session_mut().state_mut();
    state.options.battle_style = style;
    for species in ["CYPRIELLE", "PYROPINE"] {
        let member = runtime
            .data()
            .create_pokemon(species, 48, Dv::default())
            .expect("regional League partner");
        assert!(state.storage.party.add_pokemon(member));
    }
    state.sync_party_from_storage();
    let entry = runtime.data().maps[ROOM]
        .scripted_trainer_battles
        .iter()
        .find(|b| b.request.trainer_id == "MN_CHAMPION")
        .expect("Casey's real party");
    c.shell
        .shell
        .start_scripted_trainer_battle(ROOM, &entry.source_script, entry.startbattle_command_index)
        .expect("begin Casey's battle");
    c
}

fn first_knockout(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    style: BattleStyle,
) -> VisibleShellController {
    let mut c = casey_battle(root, runtime, style);
    // Start at the first faint. The reward, message, decision and both
    // replacements then run through the production controller.
    let state = c.shell.shell.session_mut().state_mut();
    let BattleMemory::Trainer {
        enemy_party,
        enemy_pokemon,
        ..
    } = &mut state.battle
    else {
        panic!("Casey must be active");
    };
    assert_eq!(enemy_pokemon.species.id, "BEETYNAMO");
    enemy_party[0].hp = 0;
    enemy_pokemon.hp = 0;
    if let Some(combat) = &mut state.script_runtime.active_battle_combat {
        combat.enemy.hp = 0;
        combat.enemy_party[0].hp = 0;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    claim_visible_battle_rewards(&mut c.shell).expect("award XP before replacement");
    c
}

fn offered(c: &mut VisibleShellController) -> String {
    let mut named = None;
    for _ in 0..64 {
        if let Some(message) = c.shell.battle_messages.front() {
            if let Some((_, name)) = message.split_once("is about to use\n") {
                named = Some(name.trim_end_matches('.').to_owned());
            }
            press(c, A);
        } else {
            let menu = c
                .snapshot()
                .expect("visible prompt")
                .ui
                .menu
                .expect("Shift menu");
            assert!(
                menu.layout
                    .vertical_menus
                    .iter()
                    .flat_map(|m| &m.options)
                    .any(|line| line.contains("change <PKMN>"))
            );
            return named.expect("Casey must name the opponent before the decision");
        }
    }
    panic!("did not reach Casey's Shift decision")
}

fn decide(mut c: VisibleShellController, change: bool) -> String {
    let named = offered(&mut c);
    if change {
        press(&mut c, A);
        let selected = c
            .shell
            .battle_switch_cursor
            .as_ref()
            .expect("choose a partner")
            .option_index;
        if selected == 0 {
            press(&mut c, Down);
        }
        assert_eq!(
            c.shell
                .battle_switch_cursor
                .as_ref()
                .expect("reserve selected")
                .option_index,
            1
        );
        run_bevy_action(&mut c.shell, press_visible_a_button);
        let announcement = c.shell.battle_messages.front().expect("replacement");
        assert_eq!(visible_battle_message_text(&c.shell, announcement), "CASEY");
        let recall = c.shell.visible_move_animations.front().expect("recall");
        assert_eq!(c.shell.battle_messages[1], recall.trigger_message);
        assert!(visible_message_is_player_send_out(&c.shell.battle_messages[2]));
    } else {
        press(&mut c, Down);
        assert_eq!(
            c.shell
                .battle_shift_prompt_cursor
                .as_ref()
                .expect("No")
                .option_index,
            1
        );
        // Inspect the host frame before the controller settles the printer.
        run_bevy_action(&mut c.shell, press_visible_a_button);
        let announcement = c.shell.battle_messages.front().expect("replacement");
        assert_eq!(visible_battle_message_text(&c.shell, announcement), "CASEY");
    }
    for _ in 0..48 {
        let s = c.snapshot().expect("trainer battle after Shift");
        let b = s.battle.expect("Casey's remaining team");
        if b.enemy_pokemon.hp > 0
            && c.shell.battle_messages.is_empty()
            && c.shell.battle_action_cursor.is_some()
        {
            assert_eq!(
                b.enemy_pokemon.nickname, named,
                "the announced opponent must actually appear"
            );
            assert_eq!(b.active_player_party_index, Some(usize::from(change)));
            press(&mut c, A);
            assert!(
                c.shell.battle_move_cursor.is_some(),
                "FIGHT must open moves"
            );
            return named;
        }
        assert!(
            !c.shell.battle_messages.is_empty(),
            "missing replacement message or battle menu"
        );
        press(&mut c, A);
    }
    panic!("send-out never returned to the battle menu")
}

#[test]
#[ignore = "requires the installed Ely League in MN_BADGE_TRAILS_PACK"]
fn ely_shift_names_the_actual_opponent_on_both_answers() {
    let (root, runtime) = load();
    let challenger = || first_knockout(&root, &runtime, BattleStyle::Shift);
    let mut c = challenger();
    let battle = c
        .snapshot()
        .expect("rewarded knockout")
        .battle
        .expect("Casey");
    let first = &battle.enemy_party[1];
    let slot = battle
        .pending_trainer_replacement
        .expect("Casey's choice before Shift");
    let selected = &battle.enemy_party[slot];
    assert_eq!(first.species.id, "CHOIRBOG");
    assert_eq!(selected.species.id, "MUSKETUNGE");
    assert_eq!(decide(c, false), selected.nickname);
    assert_eq!(decide(challenger(), true), selected.nickname);
}

#[test]
#[ignore = "requires the installed Ely League in MN_BADGE_TRAILS_PACK"]
fn ely_shift_continue_keeps_the_offer_without_paying_experience_twice() {
    let (root, runtime) = load();
    let mut original = first_knockout(&root, &runtime, BattleStyle::Shift);
    let promised = offered(&mut original);
    let before = original
        .snapshot()
        .expect("awarded knockout at the Yes/No question");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = super::authored_route_fixture::reached_save_path(&format!(
        "ely-shift-{}-{stamp}.crystalsave",
        std::process::id()
    ));
    original.save(&path).expect("save at the Shift decision");
    let mut resumed = VisibleShellController::load_save(root, runtime, path.clone(), None)
        .expect("Continue at Shift");
    super::authored_route_fixture::cleanup_reached_save(&path);
    let after = resumed.snapshot().expect("continued Casey battle");
    assert_eq!(after.party, before.party);
    assert_eq!(after.bag, before.bag);
    assert_eq!(
        after
            .battle
            .as_ref()
            .expect("continued battle")
            .rewarded_enemy_party_indices,
        vec![0]
    );
    assert_eq!(decide(resumed, true), promised);
}

#[test]
#[ignore = "requires the installed Ely League in MN_BADGE_TRAILS_PACK"]
fn ely_set_style_resumes_a_paid_knockout_without_a_blind_confirmation() {
    let (root, runtime) = load();
    let mut c = first_knockout(&root, &runtime, BattleStyle::Set);
    let paid = c.shell.shell.snapshot().expect("rewarded knockout");
    assert_eq!(paid.battle.as_ref().expect("battle").enemy_pokemon.hp, 0);
    // Continue keeps the core battle, but has no previous printer or XP clock.
    reset_visible_battle_presentation(&mut c.shell);
    restore_visible_loaded_runtime_state(&mut c.shell, "continue").expect("resume battle");
    let announcement = c.shell.battle_messages.front().expect("replacement without A");
    assert_eq!(visible_battle_message_text(&c.shell, announcement), "CASEY");
    let resumed = c.shell.shell.snapshot().expect("next opponent");
    assert_eq!(resumed.party, paid.party);
    assert!(resumed.battle.expect("battle").enemy_pokemon.hp > 0);
}

#[test]
#[ignore = "requires the installed Ely League in MN_BADGE_TRAILS_PACK"]
fn switch_prints_recall_and_send_out_without_a_blind_press_or_held_skip() {
    use crystal_core::battle::turn::{BattleEvent, BattleSide};

    let (root, runtime) = load();
    let mut c = casey_battle(&root, &runtime, BattleStyle::Shift);
    let shell = &mut c.shell;
    prepare_visible_battle_entry(shell).expect("prepare battle");
    shell.visible_battle_transition = None;
    shell.battle_entry_messages_remaining = 0;
    shell.battle_messages.clear();
    let scene = shell.shell.snapshot().expect("active team");
    stage_visible_battle_messages(
        shell,
        &scene,
        &[BattleEvent::Switched {
            side: BattleSide::Player,
            party_index: 1,
        }],
    );
    let recall = shell.battle_messages[0].clone();
    let send_out = shell.battle_messages[1].clone();
    assert_eq!(visible_battle_message_text(shell, &recall), "CYPRIELLE,");
    advance_visible_battle_text_frames(shell, &scene, false, 240);
    assert!(visible_battle_message_is_complete(shell, &recall));
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::KeyZ);
    apply_visible_runtime_controls(&keys, shell, true);
    keys.clear_just_pressed(KeyCode::KeyZ);
    assert!(shell.visible_move_animations.front().expect("recall").started);
    assert_eq!(
        shell.battle_retained_text.join("\n"),
        battle_message_page(&recall, 0)
    );
    for _ in 0..240 {
        if !visible_battle_animation_owns_frame(shell) {
            break;
        }
        advance_visible_battle_animation_frame(shell).expect("recall tick");
        apply_visible_runtime_controls(&keys, shell, true);
    }
    assert!(!visible_battle_animation_owns_frame(shell));
    assert_eq!(visible_battle_message_text(shell, &send_out), "Go!");
    advance_visible_battle_text_frames(shell, &scene, true, 120);
    apply_visible_runtime_controls(&keys, shell, true);
    assert_eq!(shell.battle_messages.front(), Some(&send_out));
    assert!(visible_battle_message_is_complete(shell, &send_out));
    keys.release(KeyCode::KeyZ);
    keys.press(KeyCode::KeyZ);
    apply_visible_runtime_controls(&keys, shell, true);
    assert!(shell.visible_send_out_animation.is_some());
}
