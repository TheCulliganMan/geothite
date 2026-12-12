//! Enter each undefeated trainer's lane on foot or by sliding from dry ground.
use crystal_core::input::GameButton::{self, Down, Left, Right, Up};
use crystal_core::models::Dv;
use crystal_core::state::{BattleMemory, OverworldMemory};
use crystal_core::world::map::{Direction, TilePosition};

use super::super::{
    mark_runtime_snapshot_dirty, render_visible_script_text_body, visible_rival_name,
};
use super::badge_trails::load;
use super::gym_puzzles::puzzle_gyms;
use super::interior_life::fixture;

struct Approach {
    from: (i16, i16),
    step: GameButton,
    flags: &'static [&'static str],
    distance: usize,
}

const fn approach(from: (i16, i16), step: GameButton, flags: &'static [&'static str]) -> Approach {
    Approach {
        from,
        step,
        flags,
        distance: 1,
    }
}

const SOUTH_HEDGE: &str = "EVENT_MN_GYM_7_CUT_SOUTH_HEDGE_PRUNED";
const LIVRA: &str = "EVENT_MN_GYM_8_TRAINER_1_DEFEATED";
const BEACON: &str = "EVENT_MN_GYM_8_BEACON";

// In badge order, then the map's numbered trainer order. St Paul's students
// each have an independently accessible wing. Bemidji's third student and
// Duluth's third student guard optional routes but still initiate on sight.
const GYMS: [(&str, &[Approach]); 8] = [
    (
        "MnRochesterGym",
        &[
            approach((13, 15), Up, &[]),
            approach((14, 8), Up, &["EVENT_MN_GYM_1_TRAINER_1_DEFEATED"]),
        ],
    ),
    (
        "MnMankatoGym",
        &[
            approach((4, 16), Left, &[]),
            approach((12, 9), Up, &["EVENT_MN_GYM_2_TRAINER_1_DEFEATED"]),
        ],
    ),
    (
        "MnMinneapolisGym",
        &[
            approach((2, 16), Up, &[]),
            approach(
                (7, 8),
                Right,
                &[
                    "EVENT_MN_GYM_3_TRAINER_1_DEFEATED",
                    "EVENT_MN_GYM_3_V2_WEST_BRIDGE_OPEN",
                    "EVENT_MN_GYM_3_V2_WEST_FEED_ON",
                ],
            ),
        ],
    ),
    (
        "MnStPaulGym",
        &[approach((2, 8), Right, &[]), approach((26, 7), Left, &[])],
    ),
    (
        "MnStCloudGym",
        &[
            approach((5, 12), Up, &[]),
            approach(
                (12, 7),
                Up,
                &[
                    "EVENT_MN_GYM_5_TRAINER_1_DEFEATED",
                    "EVENT_MN_GYM_5_V2_LOWER_TILE_A",
                    "EVENT_MN_GYM_5_V2_LOWER_TILE_B",
                    "EVENT_MN_GYM_5_V2_RELAY_EAST",
                    "EVENT_MN_GYM_5_V2_UPPER_TILE_A",
                    "EVENT_MN_GYM_5_V2_UPPER_TILE_B",
                ],
            ),
        ],
    ),
    (
        "MnBrainerdGym",
        &[approach((7, 8), Left, &[]), approach((11, 6), Up, &[])],
    ),
    (
        "MnBemidjiGym",
        &[
            approach((3, 11), Right, &[SOUTH_HEDGE]),
            approach(
                (7, 5),
                Right,
                &[
                    SOUTH_HEDGE,
                    "EVENT_MN_GYM_7_CUT_NORTH_HEDGE_PRUNED",
                    "EVENT_MN_GYM_7_TRAINER_3_DEFEATED",
                    "EVENT_MN_GYM_7_V2_BRAMBLE_LINK_OPEN",
                ],
            ),
            approach((3, 9), Up, &[SOUTH_HEDGE]),
        ],
    ),
    (
        "MnDuluthGym",
        &[
            approach((2, 11), Right, &[]),
            approach((5, 7), Up, &[LIVRA, "EVENT_MN_GYM_8_TRAINER_3_DEFEATED"]),
            approach((4, 7), Left, &[LIVRA]),
        ],
    ),
];

// Cross the outermost square of each revised lane. The two ice approaches
// begin four squares away, so they must interrupt an actual forced slide.
const PUZZLE_COURSES: [&[Approach]; 8] = [
    &[
        approach((16, 14), Left, &[]),
        approach(
            (14, 8),
            Up,
            &["EVENT_MN_GYM_1_TRAINER_1_DEFEATED", "EVENT_MN_GYM_1_CLOCK"],
        ),
    ],
    &[
        approach((6, 17), Up, &[]),
        approach((10, 9), Up, &["EVENT_MN_GYM_2_TRAINER_1_DEFEATED"]),
    ],
    &[
        approach((5, 17), Up, &[]),
        approach(
            (5, 8),
            Right,
            &[
                "EVENT_MN_GYM_3_TRAINER_1_DEFEATED",
                "EVENT_MN_GYM_3_V2_WEST_FEED_ON",
            ],
        ),
    ],
    &[approach((7, 8), Down, &[]), approach((24, 5), Right, &[])],
    &[
        approach((7, 10), Down, &[]),
        approach(
            (12, 7),
            Up,
            &[
                "EVENT_MN_GYM_5_TRAINER_1_DEFEATED",
                "EVENT_MN_GYM_5_V2_RELAY_EAST",
            ],
        ),
    ],
    &[approach((8, 8), Left, &[]), approach((13, 10), Up, &[])],
    &[
        approach((3, 11), Right, &[SOUTH_HEDGE]),
        approach((5, 5), Up, &["EVENT_MN_GYM_7_CUT_NORTH_HEDGE_PRUNED"]),
        approach(
            (4, 9),
            Up,
            &[SOUTH_HEDGE, "EVENT_MN_GYM_7_TRAINER_1_DEFEATED"],
        ),
    ],
    &[
        Approach {
            distance: 4,
            ..approach((3, 16), Up, &[])
        },
        Approach {
            distance: 4,
            ..approach((10, 6), Left, &[LIVRA, BEACON])
        },
        approach(
            (5, 7),
            Left,
            &[LIVRA, BEACON, "EVENT_MN_GYM_8_TRAINER_2_DEFEATED"],
        ),
    ],
];

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires the selected MN_BADGE_TRAILS_PACK"]
fn gym_trainer_alert_follows_the_visible_object_only_during_shock() {
    use bevy::prelude::KeyCode;
    use crystal_render_api::VisualActorId;
    use crystal_voxel_view::{EmoteTarget, VoxelViewSettings};

    use super::super::{BevyRuntimeShell, VisibleObjectSprite, companion_emote};
    use super::{menu_render_test_app, press_key_for_runtime_hotkey_app};

    let (root, runtime) = load();
    let mut controller = fixture(&root, &runtime, "MnRochesterGym", (13, 15));
    let partner = runtime
        .data()
        .create_pokemon("CROOKIT", 15, Dv::default())
        .expect("partner");
    let (state, world) = controller
        .shell
        .shell
        .session_mut()
        .state_and_overworld_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    world.set_player_facing(Direction::Up);
    state.overworld = OverworldMemory::from_snapshot(&world.snapshot());
    mark_runtime_snapshot_dirty(&mut controller.shell);
    let mut app = menu_render_test_app(controller.shell);
    companion_emote::install(&mut app);
    app.update();
    app.update();
    press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowUp);
    for _ in 0..32 {
        if app
            .world()
            .resource::<BevyRuntimeShell>()
            .pending_trainer_sight
            .is_some()
        {
            break;
        }
        app.update();
    }
    let world = app.world_mut();
    let id = world
        .query::<&VisibleObjectSprite>()
        .iter(world)
        .find(|o| o.object_identifier.as_deref() == Some("MN_GYM_1_TRAINER_1"))
        .expect("visible Tavel")
        .object_index;
    assert_eq!(
        world.query::<&EmoteTarget>().iter(world).count(),
        0,
        "classic uses its own sprite"
    );
    app.insert_resource(VoxelViewSettings {
        enabled: true,
        ..Default::default()
    });
    app.update();
    let world = app.world_mut();
    let target = world
        .query::<&EmoteTarget>()
        .single(world)
        .expect("one 3D alert")
        .0;
    assert_eq!(
        target,
        VisualActorId::Object(u32::try_from(id).expect("trainer index"))
    );
    for _ in 0..32 {
        app.update();
    }
    let world = app.world_mut();
    assert!(
        world
            .resource::<BevyRuntimeShell>()
            .visible_overworld_emote
            .is_none()
    );
    assert_eq!(
        world.query::<&EmoteTarget>().iter(world).count(),
        0,
        "alert ends before dialogue"
    );
}

#[test]
#[ignore = "requires the selected MN_BADGE_TRAILS_PACK"]
fn badge_trails_all_eighteen_trainers_challenge_on_sight() {
    let (root, runtime) = load();
    let puzzles = puzzle_gyms(&runtime);
    let data = runtime.data();
    for (gym, (map, cases)) in GYMS.into_iter().enumerate() {
        let cases = if puzzles { PUZZLE_COURSES[gym] } else { cases };
        let students = &data.maps[map].trainer_scripts;
        assert_eq!(students.len(), cases.len(), "{map} sight-test coverage");
        for (number, case) in cases.iter().enumerate() {
            let id = format!("MN_GYM_{}_TRAINER_{}", gym + 1, number + 1);
            let binding = &students[&id];
            assert_eq!(binding.trainer_id, id, "{map} changed this binding");
            let mut c = fixture(&root, &runtime, map, case.from);
            let facing = match case.step {
                Up => Direction::Up,
                Down => Direction::Down,
                Left => Direction::Left,
                Right => Direction::Right,
                _ => unreachable!("fixture must be a walking input"),
            };
            {
                let (state, overworld) = c.shell.shell.session_mut().state_and_overworld_mut();
                for flag in case.flags {
                    state
                        .flags
                        .set_event_flag(flag, true)
                        .expect("gym progress flag");
                }
                data.apply_map_setup_callbacks(state, overworld, map, "MAPSETUP_DOOR")
                    .expect("install earned bridges, relay settings and cut hedges");
                if puzzles && id == "MN_GYM_7_TRAINER_3" {
                    // The first keeper already walked south to meet us.
                    overworld
                        .set_object_runtime_tile("MN_GYM_7_TRAINER_1", TilePosition::new(4, 10))
                        .expect("Moslen's position after the challenge");
                }
                overworld.set_player_facing(facing);
                state.overworld = OverworldMemory::from_snapshot(&overworld.snapshot());
                let partner = data
                    .create_pokemon("CROOKIT", 15, Dv::default())
                    .expect("regional partner");
                assert!(state.storage.party.add_pokemon(partner));
                assert_eq!(state.storage.party.filled_slots(), 1);
                state.sync_party_from_storage();
                assert!(
                    !state
                        .flags
                        .is_event_flag_set(&binding.event_flag)
                        .expect("trainer flag")
                );
                assert!(
                    overworld
                        .check_trainer_sight_checked_with_filter(|o| o.script == id)
                        .expect("pre-step sight")
                        .is_none(),
                    "{id}: starting inside the trainer's lane"
                );
            }
            mark_runtime_snapshot_dirty(&mut c.shell);
            // The door callback can queue map music. Give the normal presentation
            // clock a neutral frame to release it before polling the held direction.
            c.wait_frames(2)
                .expect("settle map entry and release the joypad");
            let start = TilePosition::new(case.from.0, case.from.1);
            let dest = (0..case.distance).fold(start, |at, _| at.moved(facing));
            let mut approach_frames = Vec::new();
            for _ in 0..(8 + 16 * (case.distance - 1)) {
                if c.shell.shell.session().overworld().player.tile == start {
                    c.press(case.step).expect("walk into the trainer's line");
                } else {
                    c.wait_frames(1).expect("continue the slide without input");
                }
                let frame = c.shell.shell.last_frame().expect("approach frame");
                approach_frames.push((
                    frame.input_mask,
                    frame.snapshot.clone(),
                    frame.movement.clone(),
                ));
                if frame.trainer_sight.is_some() || frame.snapshot.tile == dest {
                    break;
                }
            }
            let step = c
                .shell
                .shell
                .last_frame()
                .expect("directional movement frame");
            let sight = step.trainer_sight.as_ref().unwrap_or_else(|| {
                let session = c.shell.shell.session();
                let script = &session.state().script_runtime;
                panic!(
                    "{id}: no automatic sight. Frames {approach_frames:?}. \
                    Menu {:?}, text {:?}, queued {:?}, map events {:?}, audio {:?}, field {:?}",
                    script.active_menu,
                    script.pending_text_label,
                    script.next_script,
                    script.map_events,
                    script.audio_events,
                    c.shell.field_notice
                )
            });
            assert!(step.interaction.is_none(), "{id}: no A was pressed");
            assert_eq!(sight.script, id);
            assert_eq!(sight.player_tile, dest, "{id} sight occurs on entry");
            if puzzles {
                let actor = data.maps[map]
                    .objects
                    .iter()
                    .find(|o| o.script == id)
                    .expect("trainer");
                let distance =
                    dest.x.abs_diff(sight.target_tile.x) + dest.y.abs_diff(sight.target_tile.y);
                assert_eq!(distance, actor.radius, "{id} trigger at full range");
                let world = c.shell.shell.session().overworld();
                let stop = world
                    .object_runtime_tile_by_id(&id)
                    .expect("approached trainer");
                assert_ne!(sight.target_tile, stop, "{id} must walk up");
                assert_eq!(
                    stop,
                    dest.moved(world.player.facing),
                    "{id} stopped face-to-face"
                );
            }
            let intro = c
                .shell
                .pending_trainer_intro
                .as_ref()
                .expect("sight must open the trainer's challenge without a button");
            assert_eq!(intro.origin_map_name, map);
            assert_eq!(intro.source_script, id);
            let snapshot = c.snapshot().expect("trainer seen dialogue");
            assert!(
                snapshot.battle.is_none() && snapshot.ui.pending_yes_no.is_none(),
                "{id}"
            );
            let expected_text = render_visible_script_text_body(
                data.script_text_body_for_map(map, &binding.seen_text)
                    .expect("authored challenge"),
                &snapshot.script_events.named_buffers,
                &snapshot.trainer.player_name,
                visible_rival_name(&snapshot),
                snapshot.progression.time.day_of_week,
            );
            assert!(!expected_text.is_empty(), "{id} missing seen dialogue");
            assert_eq!(
                c.shell.field_notice.as_deref(),
                Some(expected_text.as_str()),
                "{id}"
            );
            for _ in 0..16 {
                if c.shell.shell.has_active_battle() {
                    break;
                }
                assert!(
                    c.shell.pending_trainer_intro.is_some(),
                    "{id}: A may only advance seen dialogue"
                );
                c.press(GameButton::A).expect("advance challenge dialogue");
            }
            let state = c.shell.shell.session().state();
            let BattleMemory::Trainer {
                trainer_id,
                source_script,
                event_flag,
                seen_text,
                enemy_party,
                ..
            } = &state.battle
            else {
                panic!("{id}: the authored trainer battle did not start");
            };
            assert_eq!(trainer_id, &id);
            assert_eq!(source_script, &id);
            assert_eq!(event_flag, &binding.event_flag);
            assert_eq!(seen_text, &binding.seen_text);
            assert!(
                !state
                    .flags
                    .is_event_flag_set(event_flag)
                    .expect("unresolved battle flag")
            );
            let authored = &data.trainers.get(&id).expect("native team").party;
            assert_eq!(enemy_party.len(), authored.len(), "{id} team size");
            for (actual, original) in enemy_party.iter().zip(authored) {
                assert_eq!(actual.species.id, original.species, "{id} species");
                assert_eq!(actual.level, original.level, "{id} level");
            }
        }
    }
}
