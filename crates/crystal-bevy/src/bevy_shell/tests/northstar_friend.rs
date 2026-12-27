//! Isolated Josie encounters. Each fixture starts on one map beside one stop.

use crystal_assets::northstar_friend::{PRACTICE, STOPS};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};

use super::super::{
    BevyShellConfig, BevyShellStart, StartMenuOption, VisibleShellController, battle_music_id,
    clear_pending_music_commands, complete_visible_smoke_player_name_if_needed,
    initialize_bevy_runtime_shell, josie_dialogue, mark_runtime_snapshot_dirty,
    pending_music_command_is, queue_visible_current_music, visible_start_menu_options,
    visible_trainer_card_entries,
};
use super::interior_life;
use super::northstar_ice_lair::{choice, event, page, talk};
use super::rochester_earned::try_battle;
use super::winona::{at, finish, load, press, travel};

const CHOICES: [(&str, &str); 3] = [
    ("EVENT_MN_WINONA_CHIKORITA", "KINDLIT"),
    ("EVENT_MN_WINONA_CYNDAQUIL", "BIRCHIT"),
    ("EVENT_MN_WINONA_TOTODILE", "POUCHID"),
];
const SEEN: &str = "EVENT_MN_JOSIE_FARM_SEEN";

enum Party {
    Trained,
    Exhausted,
}

fn fixture(
    stop: usize,
    original_choice: &str,
    flags: &[&str],
    party: Party,
) -> (CrystalRuntime, VisibleShellController) {
    let (root, runtime) = load();
    let (map, actor) = runtime
        .data()
        .maps
        .iter()
        .find_map(|(map, room)| {
            room.objects
                .iter()
                .find(|o| o.object_identifier.as_deref() == Some(STOPS[stop].actor))
                .map(|actor| (map, actor))
        })
        .expect("installed friend stop");
    // The introduction is triggered by a real westbound step. All other
    // fixtures face the photographer from the adjacent tile to the south.
    let shell = initialize_bevy_runtime_shell(
        root,
        runtime.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: runtime.title_new_game_spawn_identifier().expect("HOME"),
            map_name: map.clone(),
            tile_x: actor.x as i16 + i16::from(stop == 0),
            tile_y: actor.y as i16 + 1,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("isolated Josie fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let (state, room) = c.shell.shell.session_mut().state_and_overworld_mut();
    for flag in [
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_R01_PARCEL_RECEIVED",
        original_choice,
    ]
    .into_iter()
    .chain(STOPS[..stop].iter().map(|stop| stop.done))
    .chain(flags.iter().copied())
    {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("fixture flag");
    }
    // Keep the same lead and the same collected partners for all choices.
    // The trainer must use the original gift flag even after other gifts.
    let (team, level): (&[&str], u8) = match party {
        Party::Trained => (&["NIBBIN", "BIRCHIT", "KINDLIT", "POUCHID"], 10),
        Party::Exhausted => (&["KINDLIT"], 5),
    };
    for species in team {
        let mut partner = runtime
            .data()
            .create_pokemon(species, level, Dv::default())
            .expect("regional partner");
        if matches!(party, Party::Exhausted) {
            partner.hp = 1;
        }
        assert!(state.storage.party.add_pokemon(partner));
    }
    state.sync_party_from_storage();
    state.last_spawn_map_constant = Some("MN_ROCHESTER_POKECENTER_1F".into());
    runtime
        .data()
        .apply_map_setup_callbacks(state, room, map, "MAPSETUP_WARP")
        .expect("resolve the stop from prior progress");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(1).expect("fixture ready");
    assert!(visible(&mut c, stop));
    (runtime, c)
}

pub(super) fn farm_challenger() -> VisibleShellController {
    fixture(2, CHOICES[0].0, &PRACTICE, Party::Trained).1
}

fn visible(c: &mut VisibleShellController, stop: usize) -> bool {
    c.snapshot()
        .expect("current map")
        .visible_objects
        .iter()
        .any(|actor| actor.object_identifier.as_deref() == Some(STOPS[stop].actor))
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn josie_music_matches_her_stops_and_all_starter_variants() {
    let (_, runtime) = load();
    let data = runtime.data();
    let battle = if runtime.audio().contains_music("MUSIC_MN_FRIEND_BATTLE") {
        "MUSIC_MN_FRIEND_BATTLE"
    } else {
        "MUSIC_MN_SPARK_PLUG"
    };
    for (index, stop) in STOPS.iter().enumerate() {
        let map = data
            .maps
            .values()
            .find(|room| room.scripts.contains_key(stop.actor))
            .expect("Josie's stop");
        let prefix = format!("MnJosie{}", stop.name);
        let lines = map
            .script_text_commands
            .iter()
            .filter_map(|line| line.text_label.as_deref())
            .filter(|label| label.starts_with(&prefix));
        assert!(lines.clone().next().is_some(), "{prefix}");
        for label in lines {
            assert!(josie_dialogue(map, label), "{label}");
        }
        if index < 2 {
            continue;
        }
        for (_, partner) in CHOICES {
            let id = format!("MN_JOSIE_{}_{partner}", stop.name.to_ascii_uppercase());
            let trainer = &data.trainers.trainers[&id];
            assert_eq!(
                data.minnesota_trainer_theme(&map.id, &trainer.trainer_class, &id),
                Some(battle),
                "{id}"
            );
            assert_eq!(
                data.minnesota_trainer_theme("Route29", &trainer.trainer_class, &id),
                None
            );
        }
    }
    for (map, label) in [
        ("MnRochester", "MnJosieSignText"),
        ("MnRochesterGym", "MnJosieGymPassedText"),
        ("MnRochesterGym", "MnJosieGymTrailText"),
    ] {
        assert!(!josie_dialogue(&data.maps[map], label));
    }
}

#[test]
#[ignore = "requires the scored friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn josie_music_continues_through_the_offer_and_changes_on_acceptance() -> anyhow::Result<()> {
    let (_, mut c) = fixture(2, CHOICES[0].0, &PRACTICE, Party::Trained);
    let route = c.shell.shell.current_music_id().map(str::to_owned);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnJosieFarmSeenText");
    queue_visible_current_music(&mut c.shell)?;
    assert_eq!(c.shell.active_music.as_deref(), Some("MUSIC_MN_FRIEND"));
    clear_pending_music_commands(&mut c.shell.pending_audio);
    page(&mut c, "MnJosieFarmOfferText");
    queue_visible_current_music(&mut c.shell)?;
    assert_eq!(c.shell.active_music.as_deref(), Some("MUSIC_MN_FRIEND"));
    assert!(!pending_music_command_is(
        &c.shell.pending_audio,
        "MUSIC_MN_FRIEND"
    ));
    choice(&mut c, false);
    page(&mut c, "MnJosieFarmDeclineText");
    queue_visible_current_music(&mut c.shell)?;
    assert_eq!(c.shell.active_music.as_deref(), Some("MUSIC_MN_FRIEND"));
    finish(&mut c);
    queue_visible_current_music(&mut c.shell)?;
    assert_eq!(c.shell.active_music, route);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnJosieFarmOfferText");
    queue_visible_current_music(&mut c.shell)?;
    assert_eq!(c.shell.active_music.as_deref(), Some("MUSIC_MN_FRIEND"));
    accept(&mut c, 2, "KINDLIT", "KINDLIT");
    let snapshot = c.snapshot()?;
    assert_eq!(
        battle_music_id(&c.shell, &snapshot)?.as_deref(),
        Some("MUSIC_MN_FRIEND_BATTLE")
    );
    Ok(())
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn trail_photograph_names_the_counter_choice_and_farm_visit_is_recorded() {
    for (flag, counter) in CHOICES {
        let (_, mut c) = fixture(0, flag, &[], Party::Trained);
        assert!(!visible(&mut c, 2));
        let before = c.snapshot().expect("before photo").overworld.tile;
        for _ in 0..4 {
            press(&mut c, GameButton::Left);
            if c.snapshot().expect("trail step").overworld.tile != before {
                break;
            }
        }
        page(&mut c, "MnJosieTrailHelloText");
        page(&mut c, &format!("MnJosieTrail{counter}Text"));
        page(&mut c, "MnJosieTrailPlanText");
        assert!(!event(&c, STOPS[0].done));
        finish(&mut c);
        assert!(event(&c, STOPS[0].done));
        assert!(!event(&c, STOPS[1].done));
        // Current Northstar intentionally keeps Josie on the same map so a
        // player can ask for directions again before leaving. The real map
        // callback removes her from the old stop only on the next visit.
        let followup = c.shell.shell.runtime().data().maps["MnR01C00R00"]
            .scripts
            .contains_key("MnJosieNextTrail");
        if followup {
            assert!(visible(&mut c, 0), "same-visit direction retry");
            talk(&mut c, GameButton::Up);
            page(&mut c, "MnJosieNextTrailText");
            finish(&mut c);
            assert!(!event(&c, STOPS[1].done));
            travel(&mut c, GameButton::Right, "MnWinona", (4, 18));
            finish(&mut c);
            travel(&mut c, GameButton::Left, "MnR01C00R00", (63, 24));
            finish(&mut c);
        }
        assert!(!visible(&mut c, 0) && !event(&c, STOPS[1].done));
    }
    let (r, mut c) = fixture(1, CHOICES[0].0, &[], Party::Trained);
    talk(&mut c, GameButton::Up);
    page(&mut c, "MnJosieNelsonVisitText");
    assert!(!event(&c, STOPS[1].done));
    finish(&mut c);
    assert!(event(&c, STOPS[1].done));
    assert!(!event(&c, STOPS[2].done));
    if r.data().maps["MnR01Farmhouse"]
        .scripts
        .contains_key("MnJosieNextNelson")
    {
        assert!(visible(&mut c, 1), "same-visit voucher directions");
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnJosieNextNelsonText");
        finish(&mut c);
        assert!(!event(&c, STOPS[2].done));
        super::rochester_earned::leave_service_room(&mut c, &r, "MnR01C00R00");
        let route = &r.data().maps["MnR01C00R00"];
        let door = route
            .events
            .warps
            .iter()
            .find(|w| {
                interior_life::target_name(&r, &w.target_map_constant) == "MnR01Farmhouse"
                    && interior_life::collision(&r, route, (w.x as i16, w.y as i16)) == Some("DOOR")
            })
            .expect("native farmhouse door");
        interior_life::walk(&mut c, &r, (door.x as i16, door.y as i16 + 1));
        super::winona::enter_room(&mut c, GameButton::Up, "MnR01Farmhouse");
        finish(&mut c);
    }
    assert!(!visible(&mut c, 1) && !event(&c, STOPS[2].done));
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn bluff_needs_two_distinct_route_wins() {
    for flags in [&[][..], &PRACTICE[0..1], &PRACTICE[1..2], &PRACTICE[2..3]] {
        let (_, mut c) = fixture(2, CHOICES[0].0, flags, Party::Trained);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnJosieFarmPracticeText");
        finish(&mut c);
        assert!(!event(&c, SEEN) && !event(&c, STOPS[2].done));
        assert!(visible(&mut c, 2));
    }
}

fn accept(c: &mut VisibleShellController, stop: usize, counter: &str, ace: &str) -> String {
    let completed = event(c, STOPS[stop].done);
    choice(c, true);
    let id = format!(
        "MN_JOSIE_{}_{counter}",
        STOPS[stop].name.to_ascii_uppercase()
    );
    let battle = c
        .snapshot()
        .expect("accepted photo battle")
        .battle
        .expect("trainer battle");
    assert!(matches!(&battle.kind, RuntimeBattleKind::Trainer {
        trainer_class, trainer_id, trainer_name, ..
    } if trainer_class == "MN_TRAIL_PHOTOGRAPHER" && trainer_id == &id && trainer_name == "JOSIE"));
    let expected = if stop <= 3 { 2 } else { stop.min(6) };
    assert_eq!(battle.enemy_party.len(), expected);
    assert_eq!(battle.enemy_party.last().expect("ace").species.id, ace);
    assert_eq!(event(c, STOPS[stop].done), completed);
    id
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn any_pair_allows_decline_retry_and_earned_win_with_the_original_counter() {
    for (i, (flag, counter)) in CHOICES.into_iter().enumerate() {
        let wins = [PRACTICE[i], PRACTICE[(i + 1) % PRACTICE.len()]];
        let (runtime, mut c) = fixture(2, flag, &wins, Party::Trained);
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnJosieFarmSeenText");
        choice(&mut c, false);
        page(&mut c, "MnJosieFarmDeclineText");
        finish(&mut c);
        assert!(event(&c, SEEN) && visible(&mut c, 2));
        assert!(!event(&c, STOPS[2].done));
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnJosieFarmOfferText");
        let trainer = accept(&mut c, 2, counter, counter);
        assert!(try_battle(&mut c, &runtime, &trainer, STOPS[2].done));
        assert!(!visible(&mut c, 2));
        assert!(event(&c, STOPS[2].done) && !event(&c, STOPS[3].done));
        assert!(!event(&c, "EVENT_MN_GYM_1_DEFEATED"));
        let after = c.snapshot().expect("field test completed");
        assert!(
            after
                .party
                .slots
                .iter()
                .all(|slot| slot.pokemon.hp == slot.pokemon.max_hp)
        );
    }
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn bluff_whiteout_keeps_the_route_wins_and_leaves_the_test_unfinished() {
    let (runtime, mut c) = fixture(2, CHOICES[1].0, &PRACTICE, Party::Exhausted);
    talk(&mut c, GameButton::Up);
    let trainer = accept(&mut c, 2, "BIRCHIT", "BIRCHIT");
    assert!(!try_battle(&mut c, &runtime, &trainer, STOPS[2].done));
    assert_eq!(
        c.snapshot().expect("whiteout").overworld.map_name,
        "MnRochesterPokecenter1F"
    );
    assert!(event(&c, SEEN) && !event(&c, STOPS[2].done));
    assert!(PRACTICE.iter().all(|flag| event(&c, flag)));
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn later_stops_respect_local_milestones_and_evolution_timing() {
    for (stop, ace) in [
        (3, "BIRCHIT"),
        (4, "PORTABEAU"),
        (5, "VOYAGEAR"),
        (6, "VOYAGEAR"),
        (7, "VOYAGEAR"),
    ] {
        let visit = &STOPS[stop];
        let (_, mut early) = fixture(stop, CHOICES[1].0, &[], Party::Trained);
        talk(&mut early, GameButton::Up);
        page(&mut early, &format!("MnJosie{}WaitText", visit.name));
        finish(&mut early);
        assert!(!event(&early, visit.done));
        let (_, mut ready) = fixture(
            stop,
            CHOICES[1].0,
            &[visit.milestone.expect("milestone")],
            Party::Trained,
        );
        talk(&mut ready, GameButton::Up);
        accept(&mut ready, stop, "BIRCHIT", ace);
    }
    let home = &STOPS[7];
    let (_, mut rematch) = fixture(
        7,
        CHOICES[1].0,
        &[
            home.milestone.expect("champion"),
            home.done,
            "EVENT_MN_JOSIE_HOME_SEEN",
        ],
        Party::Trained,
    );
    talk(&mut rematch, GameButton::Up);
    page(&mut rematch, "MnJosieHomeAgainText");
    accept(&mut rematch, 7, "BIRCHIT", "VOYAGEAR");
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn rochester_entry_checks_the_field_test_before_trainer_sight() {
    let (root, runtime) = load();
    for (progress, badge, refusal) in [
        (0, false, Some("MnJosieGymTrailText")),
        (1, false, Some("MnJosieGymNelsonText")),
        (2, false, Some("MnJosieGymBluffText")),
        (3, false, None),
        (0, true, None),
    ] {
        let mut c = interior_life::fixture(&root, &runtime, "MnRochester", (26, 18));
        let state = c.shell.shell.session_mut().state_mut();
        state.badges.johto[0] = badge;
        state
            .flags
            .set_event_flag("EVENT_MN_GYM_1_DEFEATED", badge)
            .expect("prior badge");
        state
            .flags
            .set_event_flag("EVENT_MN_DELIVERED_ROCHESTER_PARCEL", true)
            .expect("prior delivery");
        for stop in &STOPS[..progress] {
            state
                .flags
                .set_event_flag(stop.done, true)
                .expect("field test progress");
        }
        let partner = runtime
            .data()
            .create_pokemon("KINDLIT", 5, Dv::default())
            .expect("partner");
        assert!(state.storage.party.add_pokemon(partner));
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
        travel(&mut c, GameButton::Up, "MnRochesterGym", (12, 16));
        if let Some(label) = refusal {
            page(&mut c, label);
            finish(&mut c);
            at(&mut c, "MnRochester", (26, 18));
            travel(&mut c, GameButton::Down, "MnRochester", (26, 19));
        } else {
            c.wait_frames(24).expect("check admission");
            at(&mut c, "MnRochesterGym", (12, 16));
            assert!(!c.has_pending_script_work());
        }
        assert_eq!(event(&c, "EVENT_MN_GYM_1_DEFEATED"), badge);
        assert!(c.snapshot().expect("entry").battle.is_none());
    }
}

#[test]
#[ignore = "requires the external friend edition in CRYSTAL_WINONA_TEST_PACK"]
fn journal_opens_the_earned_print_and_tracks_practice() {
    use GameButton::{A, B, Down, Right, Start};
    // The trail page shows Josie's assignment once Ivy has the envelope.
    let (_, mut c) = fixture(
        2,
        CHOICES[1].0,
        &[PRACTICE[1], "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"],
        Party::Trained,
    );
    press(&mut c, Start);
    let initial = c.snapshot().expect("Start");
    let index = visible_start_menu_options(&c.shell, &initial)
        .iter()
        .position(|o| *o == StartMenuOption::Journal)
        .expect("journal option");
    for _ in 0..index {
        press(&mut c, Down);
    }
    for (button, needle) in [
        (A, "1 OF 2 WINS"),
        (Right, "+ LENA"),
        (Down, "RIVER SHELLS"),
        (Down, "UNDEVELOPED"),
        (Right, "GYM CIRCUIT"),
    ] {
        press(&mut c, button);
        let lines = visible_trainer_card_entries(&c.snapshot().expect("journal"), &c.shell);
        assert!(
            lines.iter().any(|l| l.contains(needle)),
            "{needle} missing in {lines:?}"
        );
    }
    press(&mut c, B);
    assert!(!c.shell.trainer_card_open);
    assert_eq!(
        c.snapshot().expect("closed album").overworld.tile,
        initial.overworld.tile
    );
}
