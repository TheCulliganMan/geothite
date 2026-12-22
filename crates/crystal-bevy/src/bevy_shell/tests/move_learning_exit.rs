//! Exercise move choices from an isolated wild battle through the field reload.

use std::path::PathBuf;

use anyhow::Result;
use bevy::prelude::{
    App, Assets, ButtonInput, Image, KeyCode, Mut, Sprite, Transform, With, World,
};
use crystal_core::input::GameButton;
use crystal_core::state::BattleMemory;
use crystal_core::systems::experience::calculate_experience;

use super::super::{
    BattleCommandMarker, BevyRuntimeShell, FieldCommandMarker, RenderedTilesetArt,
    RenderedViewport, VisibleShellController, VisibleWalkWarpPhase, claim_visible_battle_rewards,
    mark_runtime_snapshot_dirty, visible_battle_message_is_complete,
};
use super::{keepsakes_tactics, press_key_for_runtime_hotkey_app as press, winona};

pub(super) fn wild_move_reward(
    species: &str,
    level: u8,
    shared: bool,
) -> Result<VisibleShellController> {
    named_wild_move_reward(species, level, shared, None)
}

pub(super) fn named_wild_move_reward(
    species: &str,
    level: u8,
    shared: bool,
    nickname: Option<&str>,
) -> Result<VisibleShellController> {
    let mut controller = wild_learners(species, level, shared, nickname, 0)?;
    claim_visible_battle_rewards(&mut controller.shell)?;
    Ok(controller)
}

fn wild_learners(
    species: &str,
    level: u8,
    shared: bool,
    nickname: Option<&str>,
    foe_hp: u16,
) -> Result<VisibleShellController> {
    let (root, runtime) = winona::load();
    let moves = ["TACKLE", "LEER", "GROWL", "QUICK_ATTACK"];
    // Use the pack's early encounter table, including its experience award.
    let map = "MnR01C00R00";
    let foe = runtime.data().wild_encounters[map]
        .grass
        .as_ref()
        .expect("Route 1 grass")
        .day
        .iter()
        .min_by_key(|slot| slot.level)
        .expect("daytime opponent");
    let mut controller = keepsakes_tactics::regional_matchup(
        &root,
        &runtime,
        (species, level - 1),
        &moves,
        (map, &foe.species, foe.level, "TACKLE"),
    )?;
    controller.press(GameButton::B)?;
    // Start at the knockout. Let the real reward handler create the pending
    // move, retain the old battle scene and defer the map callbacks.
    let state = controller.shell.shell.session_mut().state_mut();
    let lead = state.storage.party.pokemon[0].as_mut().expect("learner");
    lead.experience =
        calculate_experience(runtime.growth_rates(), &lead.species.growth_rate, level)? - 1;
    if let Some(name) = nickname {
        name.clone_into(&mut lead.nickname);
    }
    if shared {
        // The same move at the same level must still prompt separately for each slot.
        lead.nickname = "PINE".into();
        let mut partner = lead.clone();
        partner.nickname = "OAK".into();
        partner.turns_in_battle = 0;
        assert!(state.storage.party.add_pokemon(partner));
    }
    state.sync_party_from_storage();
    let BattleMemory::Wild {
        enemy_party,
        enemy_pokemon,
        ..
    } = &mut state.battle
    else {
        panic!("expected an isolated wild encounter");
    };
    enemy_pokemon.hp = foe_hp;
    enemy_party[0].hp = foe_hp;
    mark_runtime_snapshot_dirty(&mut controller.shell);
    Ok(controller)
}

/// Check the composited paper, excluding its title, border and blinking arrow.
fn check_reward_ink(app: &mut App, name: &str) -> Result<()> {
    let frame = super::render_live_battle_canvas_for_test(app.world_mut(), name);
    let ink = frame.enumerate_pixels().any(|(x, y, pixel)| {
        (32..576).contains(&x) && (448..544).contains(&y) && pixel.0 == [0, 0, 0, 255]
    });
    if let Some(dir) = std::env::var_os("POKEGEAR_PC_RENDER_DIR") {
        std::fs::create_dir_all(&dir)?;
        frame.save(PathBuf::from(dir).join(format!("shared-{name}.png")))?;
    }
    assert!(ink, "blank battle narration at {name}");
    Ok(())
}

fn read_reward_page(app: &mut App, name: &str, prefix: &str) -> Result<()> {
    use super::super::{battle_message_page, visible_battle_message_text};

    let s = shell(app);
    let message = s.battle_messages.front().expect("reward narration").clone();
    let reveal = s.battle_text_reveal.as_ref().expect("first visible frame");
    let page = battle_message_page(&message, reveal.page_index);
    assert!(page.starts_with(prefix), "{name} expected {prefix:?}, got {page:?}");
    check_reward_ink(app, &format!("{name}-open"))?;
    for _ in 0..180 {
        let s = shell(app);
        if visible_battle_message_is_complete(s, &message) {
            break;
        }
        let printed = visible_battle_message_text(s, &message);
        if printed.chars().count() + 1 == page.chars().count() {
            // A on the last letter accelerates it. The complete page still
            // needs a separate press, including when another learner is queued.
            press(app, KeyCode::KeyZ);
            break;
        }
        app.update();
    }
    assert_eq!(visible_battle_message_text(shell(app), &message), page, "{name}");
    check_reward_ink(app, name)?;
    press(app, KeyCode::KeyZ);
    Ok(())
}

fn resolve_shared_offers(app: &mut App, index: usize, name: &str) -> Result<()> {
    for (offer, id) in ["DEFENSE_CURL", "AQUA_JET"].into_iter().enumerate() {
        let tag = format!("{name}-{id}");
        let title = id.replace('_', " ");
        for (part, text) in [
            ("intro", format!("{name} is\ntrying to learn")),
            ("move", format!("{title}.")),
            ("full", format!("But {name}\ncan't learn more")),
            ("limit", "than four moves.".to_owned()),
        ] {
            read_reward_page(app, &format!("{tag}-{part}"), &text)?;
        }
        let pending = shell(app).shell.snapshot()?.pending_move_learn.expect("offer");
        assert_eq!(pending.party_index, index);
        assert_eq!(pending.learned_move.name, id);
        check_move_text(app, &tag);
        press(app, KeyCode::KeyZ);
        check_move_text(app, &format!("{tag}-choice"));
        if offer == index {
            press(app, KeyCode::KeyZ);
            move_frame(app, &format!("{tag}-list"));
            press(app, KeyCode::KeyZ);
            for (step, text) in [
                ("forgot", format!("{name} forgot\nTACKLE.")),
                ("and", "And…".to_owned()),
                ("learned", format!("{name} learned\n{title}!")),
            ] {
                for _ in 0..90 {
                    if shell(app).visible_special_text_pause_frames.is_none() {
                        break;
                    }
                    app.update();
                }
                let page = shell(app).special_boundary.as_ref().expect("lesson result");
                assert_eq!(page.details.join(" "), text);
                check_move_text(app, &format!("{tag}-{step}"));
                // A+B on the same update must not dismiss the next page.
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::KeyX);
                press(app, KeyCode::KeyZ);
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset(KeyCode::KeyX);
            }
        } else {
            press(app, KeyCode::KeyX);
            check_move_text(app, &format!("{tag}-stop"));
            press(app, KeyCode::KeyZ);
            read_reward_page(app, &format!("{tag}-decline"), &format!("{name}\ndid not learn"))?;
            read_reward_page(app, &format!("{tag}-declined"), &format!("{title}."))?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn shared_exp_keeps_each_learner_visible() -> Result<()> {
    use super::super::{visible_battle_command_animation_active, visible_battle_hp_tween_active};

    // Use the graphical input and printer clocks from the finishing Tackle
    // through the final lesson. The text controller settles these intervening frames.
    let controller = wild_learners("BIRCHIT", 9, true, None, 1)?;
    let mut app = wild_battle_app(controller.shell);
    press(&mut app, KeyCode::KeyZ);
    press(&mut app, KeyCode::KeyZ);
    let mut saw_hp = false;
    for _ in 0..600 {
        let s = shell(&app);
        saw_hp |= s.battle_hp_tween.as_ref().is_some_and(visible_battle_hp_tween_active);
        if !visible_battle_command_animation_active(s)
            && let Some(message) = s.battle_messages.front()
            && visible_battle_message_is_complete(s, message)
        {
            let faint = message.contains("fainted!");
            press(&mut app, KeyCode::KeyZ);
            if faint {
                break;
            }
        } else {
            app.update();
        }
    }
    assert!(saw_hp);
    for (index, name) in ["PINE", "OAK"].into_iter().enumerate() {
        read_reward_page(&mut app, &format!("{name}-xp"), &format!("{name} gained\n"))?;
        if index == 0 {
            check_reward_ink(&mut app, "exp-bar")?;
            assert!(shell(&app).battle_exp_tween.as_ref().is_some_and(|t| t.started));
        }
        for _ in 0..180 {
            let s = shell(&app);
            if !s.battle_exp_tween.as_ref().is_some_and(|t| t.started) {
                break;
            }
            assert!(s.battle_text_reveal.is_none());
            app.update();
        }
        read_reward_page(&mut app, &format!("{name}-level"), &format!("{name} grew to\nlevel 9!"))?;
        for _ in 0..240 {
            let s = shell(&app);
            let stats = s.battle_level_stats.front().expect("level card");
            assert_eq!(stats.nickname, name);
            assert!(s.battle_text_reveal.is_none(), "printing behind a level card");
            if stats.active && stats.frames_before_input == 0 {
                break;
            }
            app.update();
        }
        press(&mut app, KeyCode::KeyZ);
        resolve_shared_offers(&mut app, index, name)?;
    }
    let s = shell(&app);
    assert!(s.battle_messages.is_empty() && s.after_move.is_empty());
    let snapshot = s.shell.snapshot()?;
    assert!(snapshot.pending_move_learn.is_none());
    assert_eq!(snapshot.party.slots[0].pokemon.moves[0].name, "DEFENSE_CURL");
    assert_eq!(snapshot.party.slots[1].pokemon.moves[0].name, "AQUA_JET");
    assert_eq!(s.visible_walk_warp_phase, Some(VisibleWalkWarpPhase::MapReloadFadeIn));
    check_field_and_input(&mut app, "shared-return.png")
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn shared_exp_finishes_each_move_before_the_next_level_up() -> Result<()> {
    use crystal_core::input::GameButton::{A, B};

    let mut controller = wild_move_reward("BIRCHIT", 9, true)?;
    controller.wait_frames(1)?;
    for (index, name) in ["PINE", "OAK"].into_iter().enumerate() {
        for (offer, move_id) in ["DEFENSE_CURL", "AQUA_JET"].into_iter().enumerate() {
            let mut saw_stats = false;
            let mut saw_intro = false;
            for _ in 0..24 {
                let shell = &controller.shell;
                if let Some(stats) = shell.battle_level_stats.front().filter(|s| s.active) {
                    assert_eq!(stats.nickname, name, "level-up interrupted a move choice");
                    assert!(!saw_stats);
                    saw_stats = true;
                } else if let Some(message) = shell.battle_messages.front() {
                    if message.contains(name) && message.contains(&move_id.replace('_', " ")) {
                        saw_intro = true;
                    }
                } else {
                    break;
                }
                controller.press(A)?;
            }
            assert_eq!(saw_stats, offer == 0, "stats for {name} before {move_id}");
            assert!(saw_intro, "missing announcement for {name} and {move_id}");
            let pending = controller.snapshot()?.pending_move_learn.expect("choice");
            assert_eq!(pending.party_index, index);
            assert_eq!(pending.learned_move.name, move_id);
            let replace = offer == index;
            controller.press(A)?;
            controller.press(if replace { A } else { B })?;
            controller.press(A)?;
            if replace {
                for _ in 0..8 {
                    let result = controller.shell.move_learn_result.as_ref().expect("result");
                    assert_eq!(result.party_index, index);
                    assert!(controller.shell.battle_messages.is_empty());
                    let page = controller
                        .shell
                        .special_boundary
                        .as_ref()
                        .expect("result page");
                    if page.label == "LearnedMoveText" {
                        assert!(page.details.join(" ").contains(name));
                        break;
                    }
                    controller.press(A)?;
                }
                controller.press(A)?;
                assert!(controller.shell.move_learn_result.is_none());
            } else {
                let message = controller.shell.battle_messages.front().expect("decline");
                assert!(
                    message.contains(name) && message.contains("did not learn"),
                    "{message}"
                );
                for _ in super::super::battle_message_pages(message) {
                    controller.press(A)?;
                }
            }
        }
    }
    let snapshot = controller.snapshot()?;
    assert!(snapshot.pending_move_learn.is_none());
    assert!(controller.shell.battle_message_scene.is_none());
    assert_eq!(
        snapshot.party.slots[0].pokemon.moves[0].name,
        "DEFENSE_CURL"
    );
    assert_eq!(snapshot.party.slots[1].pokemon.moves[0].name, "AQUA_JET");
    Ok(())
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn wild_victory_restores_the_field_after_replacing_or_declining_a_move() -> Result<()> {
    for (choice, capture) in [
        (KeyCode::KeyZ, "move-learn-field-return.png"),
        (KeyCode::KeyX, "move-decline-field-return.png"),
    ] {
        let mut controller = wild_move_reward("BIRCHIT", 9, false)?;
        for _ in 0..24 {
            if controller.shell.battle_messages.is_empty()
                && controller.shell.battle_level_stats.is_empty()
            {
                break;
            }
            controller.press(GameButton::A)?;
        }
        let queued = controller
            .shell
            .shell
            .session()
            .state()
            .pending_move_learn_queue
            .len();
        let mut app = reward_app(controller.shell)?;
        for remaining in (0..=queued).rev() {
            resolve_move(&mut app, choice, remaining)?;
        }
        check_field_and_input(&mut app, capture)?;
    }
    Ok(())
}

fn resolve_move(app: &mut App, choice: KeyCode, remaining: usize) -> Result<()> {
    let before = shell(app).shell.snapshot()?;
    let incoming = before
        .pending_move_learn
        .expect("pending choice")
        .learned_move;
    let intro = move_frame(app, "intro");
    press(app, KeyCode::KeyZ);
    let decision = move_frame(app, "decision");
    assert!(decision != intro);
    press(app, choice);
    let expected = if choice == KeyCode::KeyZ {
        let list = move_frame(app, "list");
        press(app, KeyCode::ArrowDown);
        assert!(move_frame(app, "select") != list);
        press(app, KeyCode::ArrowUp);
        assert!(move_frame(app, "list") == list);
        &incoming.name
    } else {
        assert!(move_frame(app, "stop") != decision);
        &before.party.slots[0].pokemon.moves[0].name
    };
    press(app, KeyCode::KeyZ);
    let snapshot = shell(app).shell.snapshot()?;
    assert_eq!(snapshot.pending_move_learn.is_some(), remaining != 0);
    assert_eq!(&snapshot.party.slots[0].pokemon.moves[0].name, expected);
    eprintln!(
        "After {:?} for {}, first move is {} and {remaining} choices remain",
        choice, incoming.name, expected
    );
    acknowledge_results(app, remaining);
    Ok(())
}

fn shell(app: &App) -> &BevyRuntimeShell {
    app.world().resource::<BevyRuntimeShell>()
}

fn move_frame(app: &mut App, name: &str) -> Vec<u8> {
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None, "{name}");
    if let Some(page) = &shell.special_boundary {
        let lines = super::super::visible_special_boundary_entries(shell);
        assert_eq!(lines, page.details);
        assert!(lines.iter().all(|line| !line.contains(&page.label)));
    }
    // The old result mistakenly emitted a tiny command window over the field.
    assert!(
        world
            .query_filtered::<(), With<FieldCommandMarker>>()
            .iter(world)
            .next()
            .is_none()
    );
    let texture = world
        .resource::<RenderedTilesetArt>()
        .battle_panels
        .move_learning
        .clone()
        .expect("move screen");
    let mut sprites = world.query_filtered::<(&Sprite, &Transform), With<BattleCommandMarker>>();
    let (_, panel) = sprites
        .iter(world)
        .find(|(sprite, _)| sprite.image == texture)
        .expect("visible move screen");
    assert!(
        sprites
            .iter(world)
            .any(|(_, t)| t.translation.z > panel.translation.z),
        "missing learner"
    );
    let image = world
        .resource::<Assets<Image>>()
        .get(&texture)
        .expect("move pixels");
    assert_eq!((image.width(), image.height()), (160, 144));
    let pixels = image.data.clone().expect("RGBA");
    assert!(pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    super::save_live_battle_canvas_for_test(world, &format!("move-learn-{name}.png"));
    pixels
}

fn reward_app(shell: BevyRuntimeShell) -> Result<App> {
    assert!(shell.battle_messages.is_empty() && shell.battle_level_stats.is_empty());
    let snapshot = shell.shell.snapshot()?;
    assert!(snapshot.battle.is_none() && snapshot.pending_move_learn.is_some());
    let scene = shell
        .battle_message_scene
        .as_ref()
        .expect("retained victory");
    assert!(scene.battle.is_some() && shell.pending_plain_battle_map_reload);
    Ok(wild_battle_app(shell))
}

fn wild_battle_app(shell: BevyRuntimeShell) -> App {
    let mut app = super::menu_render_test_app(shell);
    #[cfg(feature = "voxel-view")]
    {
        use crystal_render_api::{VisualPokemonDimensions, VisualSurfRider, VisualWorldFrame};
        use crystal_voxel_view::VoxelViewSettings;

        app.init_resource::<VisualWorldFrame>()
            .init_resource::<VisualPokemonDimensions>()
            .init_resource::<VisualSurfRider>()
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..Default::default()
            });
        super::super::install_world_actor_publication(&mut app);
    }
    app.update();
    app.update();
    app
}

fn acknowledge_results(app: &mut App, remaining: usize) {
    let mut saw_outcome = false;
    let mut last_page = None;
    // A second offer now prints its own introduction after this result.
    for _ in 0..600 {
        let shell = shell(app);
        assert_eq!(shell.last_error, None);
        if shell.visible_walk_warp_phase == Some(VisibleWalkWarpPhase::MapReloadFadeIn) {
            assert_eq!(remaining, 0, "battle exited with another choice queued");
            assert!(
                saw_outcome,
                "map reloaded before the result was acknowledged"
            );
            return;
        }
        assert!(shell.pending_plain_battle_map_reload && shell.battle_message_scene.is_some());
        if remaining > 0 && shell.special_boundary.is_none() && shell.battle_messages.is_empty() {
            assert!(saw_outcome && shell.move_learn_result.is_none());
            return;
        }
        let ready = if let Some(page) = &shell.special_boundary {
            saw_outcome |= page.label == "LearnedMoveText";
            shell.visible_special_text_pause_frames.is_none()
        } else {
            let message = shell
                .battle_messages
                .front()
                .expect("declined move narration");
            let complete = visible_battle_message_is_complete(shell, message);
            saw_outcome |= complete;
            complete
        };
        if let Some(page) = &shell.special_boundary
            && last_page.as_ref() != Some(&page.label)
        {
            last_page = Some(page.label.clone());
            let name = match page.label.as_str() {
                "Text_1_2_and_Poof" => "count",
                "MoveForgotPoofText" => "poof",
                "MoveForgotText" => "forgot",
                "LearnedMoveText" => "learned",
                other => panic!("unexpected page {other}"),
            };
            move_frame(app, name);
        }
        if ready {
            press(app, KeyCode::KeyZ);
        } else {
            app.update();
        }
    }
    panic!("final move result did not start the battle map reload");
}

fn check_field_and_input(app: &mut App, capture: &str) -> Result<()> {
    for _ in 0..16 {
        app.update();
    }
    let world = app.world_mut();
    let runtime = world.resource::<BevyRuntimeShell>();
    assert_eq!(runtime.last_error, None);
    assert!(runtime.special_boundary.is_none() && runtime.battle_message_scene.is_none());
    assert!(!runtime.pending_plain_battle_map_reload);
    assert!(runtime.visible_walk_warp_phase.is_none() && runtime.screen_fade.is_none());
    let before = runtime.shell.snapshot()?.overworld;
    let viewport = world.resource::<RenderedViewport>();
    assert_eq!(viewport.map_name.as_ref(), Some(&before.map_name));
    assert_eq!(viewport.tile, Some(before.tile));
    #[cfg(feature = "fullscreen-scaling")]
    assert!(!super::super::fullscreen_modal_active(runtime, viewport));
    #[cfg(feature = "voxel-view")]
    {
        use crystal_render_api::{VisualActorId, VisualWorldFrame};

        let frame = world.resource::<VisualWorldFrame>();
        assert!(frame.active && frame.map_id.as_ref() == before.map_name);
        assert!(frame.actors.iter().any(|a| a.id == VisualActorId::Player));
        eprintln!(
            "3D world active on {} with player at {:?}",
            before.map_name, before.tile
        );
        world
            .resource_mut::<crystal_voxel_view::VoxelViewSettings>()
            .enabled = false;
        app.update();
        app.update();
    }
    let world = app.world_mut();
    assert!(
        world
            .query_filtered::<(), With<BattleCommandMarker>>()
            .iter(world)
            .next()
            .is_none()
    );
    let surfaces = super::retained_map_surface_pair(world);
    super::assert_base_map_surface_is_fully_opaque(world, &surfaces);
    save_field(world, capture)?;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowLeft);
    for _ in 0..16 {
        app.update();
        if shell(app).player_walk_frame_ticks > 0 {
            break;
        }
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(KeyCode::ArrowLeft);
    for _ in 0..16 {
        app.update();
    }
    let after = shell(app).shell.snapshot()?.overworld;
    assert_eq!(after.map_name, before.map_name);
    assert_eq!(
        after.tile.x,
        before.tile.x - 1,
        "field input must move the player"
    );
    save_field(app.world_mut(), &capture.replace("return", "step"))?;
    press(app, KeyCode::Enter);
    assert!(shell(app).start_menu_cursor.is_some());
    eprintln!("Start opened after walking to {:?}", after.tile);
    save_field(app.world_mut(), &capture.replace("return", "start"))?;
    Ok(())
}

fn save_field(world: &mut World, name: &str) -> Result<()> {
    let canvas = world.resource_scope(|world: &mut World, images: Mut<Assets<Image>>| {
        super::pokemon_overworld_context_canvas_scaled(world, &images, 1)
    });
    // A detached player and a small command window can still leave most
    // of this image black. Check the composited field, including its edges.
    for row in [canvas.height() / 4, canvas.height() * 3 / 4] {
        let visible = canvas
            .rows()
            .nth(row as usize)
            .expect("field row")
            .filter(|pixel| pixel[3] > 0 && pixel.0[..3] != [0; 3])
            .count();
        assert!(visible > canvas.width() as usize / 2, "{name} row {row}");
    }
    if let Some(directory) = std::env::var_os("POKEGEAR_PC_RENDER_DIR") {
        std::fs::create_dir_all(&directory)?;
        canvas.save(PathBuf::from(directory).join(name))?;
    }
    Ok(())
}

// Reconstruct the reported pre-balance encounter directly. Only this fixture
// keeps the old levels, independent of the current Club challenge settings.
fn inez_turn() -> Result<VisibleShellController> {
    use crystal_core::battle::start::{
        TrainerBattleStartStatus, activate_trainer_battle_start_status,
        trainer_battle_start_from_trainer,
    };
    use crystal_core::battle::turn::BattleAction;
    use crystal_core::models::{Dv, LearnedMove};

    const CLUB: &str = "MnMinneapolisBattleClub";
    const COACH: &str = "MN_MP_CLUB_COACH_INEZ";
    let (root, runtime) = winona::load();
    let data = runtime.data();
    let mut c = super::interior_life::fixture_at_tile(&root, &runtime, CLUB, (4, 5));
    let state = c.shell.shell.session_mut().state_mut();
    // The isolated spawn skips the map-entry callback used by automatic sharing.
    state.scenes.current_map_name = CLUB.into();
    let learned = |id: &str| LearnedMove {
        name: id.into(),
        current_pp: data.moves[id].pp,
        pp_ups: 0,
    };
    for (species, level, nickname) in [
        ("PORTABEAU", 20, "PIERRE"),
        ("BIRCHIT", 17, "DRIPPY"),
        ("PINIT", 12, "PINIT"),
    ] {
        let mut mon = data.create_pokemon(species, level, Dv::default())?;
        mon.original_trainer_id = state.player_id;
        mon.nickname = nickname.into();
        if species == "PINIT" {
            mon.item = Some("EXP_SHARE".into());
            mon.experience =
                calculate_experience(runtime.growth_rates(), &mon.species.growth_rate, 13)? - 1;
            mon.moves = ["TACKLE", "GROWTH", "ABSORB", "EMBER"]
                .map(learned)
                .to_vec();
        } else {
            mon.moves = vec![learned("AQUA_JET"), learned("BITE")];
        }
        assert!(state.storage.party.add_pokemon(mon));
    }
    state.sync_party_from_storage();
    let request = data.scripted_trainer_battle_request(CLUB, COACH, 0)?;
    let mut trainer = data.trainers.get(COACH).expect("Inez").clone();
    for member in &mut trainer.party {
        member.level = 23;
    }
    let mut start = trainer_battle_start_from_trainer(
        &trainer,
        &data.pokemon,
        &data.learnsets,
        &data.moves,
        &data.growth_rates,
        request,
    )?;
    assert_eq!(start.enemy_party[0].species.id, "SODCALF");
    assert_eq!(start.enemy_party[1].species.id, "VANECHICK");
    start.enemy_party[0].hp = 1;
    start.enemy_pokemon.hp = 1;
    activate_trainer_battle_start_status(
        state,
        &TrainerBattleStartStatus::Started(start),
        &data.items,
    )?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    // Both players pick the first move and confirm its target. The real
    // doubles resolver owns the faint, shared award and pending choice.
    for _ in 0..4 {
        super::super::double_battle::choose(&mut c.shell, BattleAction::Move { slot: 0 })?;
    }
    let state = c.shell.shell.session().state();
    let learner = state.storage.party.pokemon[2].as_ref().expect("Pinit");
    let BattleMemory::Trainer { enemy_party, .. } = &state.battle else {
        panic!("expected an active battle with Inez");
    };
    eprintln!(
        "Inez HP {:?}, credited {:?}, Pinit L{} EXP {}. Messages {:?}",
        enemy_party.iter().map(|p| p.hp).collect::<Vec<_>>(),
        state.battle_rewarded_enemy_party_indices,
        learner.level,
        learner.experience,
        c.shell.battle_messages
    );
    assert_eq!(enemy_party[0].hp, 0);
    assert!(enemy_party[1].hp > 0);
    assert!(state.battle_rewarded_enemy_party_indices.contains(&0));
    assert!(state.pending_move_learn.is_some(), "no shared award at knockout");
    c.wait_frames(1)?;
    let mut stats = 0;
    for _ in 0..64 {
        if c.shell.battle_messages.is_empty() && c.shell.battle_level_stats.is_empty() {
            break;
        }
        if let Some(page) = c
            .shell
            .battle_level_stats
            .front()
            .filter(|page| page.active)
        {
            assert_eq!(page.nickname, "PINIT");
            stats += 1;
        }
        c.press(GameButton::A)?;
    }
    let snapshot = c.shell.shell.snapshot()?;
    let pending = snapshot.pending_move_learn.expect("bench learner");
    assert_eq!(pending.party_index, 2);
    assert_eq!(pending.learned_move.name, "PIN_MISSILE");
    assert_eq!(stats, 1);
    assert_eq!(snapshot.party.slots[2].pokemon.level, 13);
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .pending_move_learn_queue
            .is_empty()
    );
    Ok(c)
}

fn inez_click(app: &mut App, x: f32, y: f32) {
    use bevy::prelude::{MouseButton, Vec2, Window};
    use bevy::window::{PrimaryWindow, WindowResolution};

    let mut window = Window {
        focused: true,
        resolution: WindowResolution::new(160, 144).with_scale_factor_override(1.0),
        ..Default::default()
    };
    window.set_cursor_position(Some(Vec2::new(x, y)));
    let id = app.world_mut().spawn((window, PrimaryWindow)).id();
    app.init_resource::<ButtonInput<MouseButton>>();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset(MouseButton::Left);
    app.world_mut().despawn(id);
}

fn check_move_text(app: &mut App, name: &str) {
    let pixels = move_frame(app, name);
    // Exclude the paper border, the footer buttons and the Yes/No column.
    let glyphs = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(i, pixel)| {
            (10..108).contains(&(i % 160))
                && (83..119).contains(&(i / 160))
                && pixel[..3] == super::super::battle_panel::NIGHT
        })
        .count();
    assert!(glyphs > 15, "blank move-learning textbox at {name}");
}

#[test]
#[ignore = "requires an external Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn inez_shared_exp() -> Result<()> {
    for (path, replacement) in [
        ("replace", Some(0)),
        ("decline", None),
        #[cfg(all(
            feature = "standalone",
            not(feature = "voxel-view"),
            not(target_arch = "wasm32")
        ))]
        ("mouse", Some(1)),
    ] {
        let c = inez_turn()?;
        let before = c.shell.shell.snapshot()?;
        let mut app = super::menu_render_test_app(c.shell);
        app.update();
        app.update();
        check_move_text(&mut app, &format!("inez-{path}-intro"));
        press(&mut app, KeyCode::KeyZ);
        check_move_text(&mut app, &format!("inez-{path}-prompt"));
        if path == "mouse" {
            inez_click(&mut app, 137., 90.);
        } else {
            press(
                &mut app,
                if replacement.is_some() {
                    KeyCode::KeyZ
                } else {
                    KeyCode::KeyX
                },
            );
        }
        if replacement.is_some() {
            assert!(shell(&app).move_learn_forget_menu_open);
            move_frame(&mut app, &format!("inez-{path}-list"));
        } else {
            check_move_text(&mut app, "inez-stop");
        }
        if path == "mouse" {
            inez_click(&mut app, 55., 95.);
        } else {
            press(&mut app, KeyCode::KeyZ);
        }
        let mut outcome = false;
        for _ in 0..600 {
            let s = shell(&app);
            assert_eq!(s.last_error, None);
            assert!(!s.pending_plain_battle_map_reload);
            if let Some(page) = &s.special_boundary {
                let label = page.label.clone();
                assert!(!page.details.join(" ").trim().is_empty());
                if s.visible_special_text_pause_frames.is_some() {
                    app.update();
                    continue;
                }
                outcome |= label == "LearnedMoveText";
                check_move_text(&mut app, &format!("inez-{path}-{label}"));
            } else if let Some(message) = s.battle_messages.front() {
                assert!(!message.trim().is_empty());
                if !visible_battle_message_is_complete(s, message) {
                    app.update();
                    continue;
                }
                outcome |= message.contains("did not learn");
                super::save_live_battle_canvas_for_test(app.world_mut(), "inez-declined.png");
            } else if s.battle_action_cursor.is_some() && s.move_learn_result.is_none() {
                break;
            } else {
                app.update();
                continue;
            }
            press(&mut app, KeyCode::KeyZ);
        }
        let s = shell(&app);
        assert!(
            outcome && s.battle_action_cursor.is_some(),
            "missing result or command"
        );
        let after = s.shell.snapshot()?;
        let battle = after.battle.expect("battle continues");
        assert!(battle.is_double && battle.enemy_pokemon.hp > 0);
        assert_eq!(battle.enemy_pokemon.species.id, "VANECHICK");
        assert_eq!(battle.enemy_party[0].hp, 0);
        assert!(after.pending_move_learn.is_none() && s.move_learn_result.is_none());
        let state = s.shell.session().state();
        assert!(state.pending_move_learn_queue.is_empty());
        assert_eq!(
            state.battle_rewarded_enemy_party_indices,
            std::collections::BTreeSet::from([0])
        );
        for (start, end) in before.party.slots.iter().zip(&after.party.slots) {
            assert_eq!(start.pokemon.experience, end.pokemon.experience);
        }
        let learner = &after.party.slots[2].pokemon;
        assert_eq!(
            learner.moves.iter().position(|m| m.name == "PIN_MISSILE"),
            replacement
        );
        eprintln!(
            "Inez {path}: Pinit L13 EXP {}, Vanechick HP {}",
            learner.experience, battle.enemy_pokemon.hp
        );
        super::save_live_battle_canvas_for_test(
            app.world_mut(),
            &format!("inez-{path}-resumed.png"),
        );
        press(&mut app, KeyCode::KeyZ);
        assert!(shell(&app).battle_move_cursor.is_some(), "FIGHT must work");
    }
    Ok(())
}
