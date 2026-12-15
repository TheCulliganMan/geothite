//! One isolated FIGHT prompt on the regional roster. No campaign travel.
use std::path::PathBuf;

use anyhow::Result;
use bevy::prelude::App;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::battle::turn::{BattleSide, active_battle_combat_state, preview_battle_move};
use crystal_core::input::GameButton;
use crystal_core::models::{Dv, LearnedMove};
use crystal_core::state::BattleMemory;
use crystal_runtime::CrystalRuntime;

use super::super::{
    BevyRuntimeShell, VisibleShellController, keepsakes_enabled,
    keepsakes_tactics::{move_note, render},
    mark_runtime_snapshot_dirty, shell_render_key, sync_visible_battle_action_cursor,
    wrap_boot_text_for_box,
};
use super::interior_life::fixture;

fn fight() -> Result<VisibleShellController> {
    regional_fight(PathBuf::from(std::env::var("CRYSTAL_KEEPSAKES_PACK")?))
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn level_up_screen_shows_the_bench_recipient_in_both_views() -> Result<()> {
    use bevy::prelude::{Assets, Image, Sprite, Transform, With};
    use crystal_core::models::pokemon::CalculatedStats;
    use crystal_core::systems::experience::calculate_experience;

    use super::super::{BattleCommandMarker, RenderedTilesetArt, claim_visible_battle_rewards};
    use super::{battle_render_regression_app, save_live_battle_canvas_for_test};

    let mut controller = fight()?;
    controller.press(GameButton::B)?;
    let shell = &mut controller.shell;
    let mut partner = shell
        .runtime
        .data()
        .create_pokemon("BIRCHIT", 9, Dv::default())?;
    partner.experience = calculate_experience(
        shell.runtime.growth_rates(),
        &partner.species.growth_rate,
        10,
    )? - 1;
    let state = shell.shell.session_mut().state_mut();
    partner.original_trainer_id = state.player_id;
    let before = CalculatedStats::from(&partner);
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    let BattleMemory::Wild {
        enemy_party,
        enemy_pokemon,
        ..
    } = &mut state.battle
    else {
        panic!("expected a wild battle");
    };
    enemy_party[0].hp = 0;
    enemy_pokemon.hp = 0;
    mark_runtime_snapshot_dirty(shell);
    claim_visible_battle_rewards(shell)?;
    for _ in 0..24 {
        if controller
            .shell
            .battle_level_stats
            .front()
            .is_some_and(|s| s.active)
        {
            break;
        }
        controller.press(GameButton::A)?;
    }
    let snapshot = controller.snapshot()?;
    let recipient = &snapshot.party.slots[1].pokemon;
    let stats = controller
        .shell
        .battle_level_stats
        .front()
        .expect("bench level");
    assert!(stats.active && stats.frames_before_input == 0);
    assert_eq!(stats.nickname, recipient.nickname);
    assert_eq!(stats.frontpic, "birchit");
    assert_eq!(
        (stats.level_before, stats.level_after),
        (9, recipient.level)
    );
    assert_eq!(stats.before, before);
    assert_eq!(stats.after, CalculatedStats::from(recipient));
    let mut app = battle_render_regression_app(controller.shell);
    for modeled in [false, true]
        .into_iter()
        .take(if cfg!(feature = "voxel-view") { 2 } else { 1 })
    {
        #[cfg(feature = "voxel-view")]
        app.insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: modeled,
            ..Default::default()
        });
        app.update();
        let world = app.world_mut();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
        let art = world.resource::<RenderedTilesetArt>();
        assert_eq!(art.portraits.enabled, modeled);
        let texture = art.battle_panels.level_up.clone().expect("level panel");
        let image = world
            .resource::<Assets<Image>>()
            .get(&texture)
            .expect("pixels");
        assert_eq!((image.width(), image.height()), (160, 144));
        assert!(
            image
                .data
                .as_ref()
                .expect("RGBA")
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 255)
        );
        let mut sprites =
            world.query_filtered::<(&Sprite, &Transform), With<BattleCommandMarker>>();
        let (_, panel) = sprites
            .iter(world)
            .find(|(s, _)| s.image == texture)
            .expect("visible panel");
        assert!(
            sprites
                .iter(world)
                .any(|(_, t)| t.translation.z > panel.translation.z),
            "recipient portrait must be in front of the results"
        );
        let file = if modeled {
            "level-up-3d.png"
        } else {
            "level-up-classic.png"
        };
        save_live_battle_canvas_for_test(world, file);
    }
    pack_input(&mut app, &[GameButton::B])?;
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .battle_level_stats
            .is_empty()
    );
    Ok(())
}

pub(super) fn regional_fight(path: PathBuf) -> Result<VisibleShellController> {
    let root = AssetRoot::new(path.parent().expect("Keepsakes folder"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    regional_matchup(
        &root,
        &runtime,
        ("BOREALYNX", 40),
        &["ICE_BEAM", "THUNDERSHOCK", "GROWL", "TIP_UP_STRIKE"],
        ("MnMississippiConfluenceC02R00", "BURROWBILL", 26, "TACKLE"),
    )
}

pub(super) fn regional_matchup(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    (actor, level): (&str, u8),
    moves: &[&str],
    (map_name, target, target_level, reply): (&str, &str, u8, &str),
) -> Result<VisibleShellController> {
    let mut c = fixture(root, runtime, "MnWinonaStation", (6, 11));
    c.shell.shell.set_trainer_identity("CHRIS", 1)?;
    c.shell.shell.add_party_pokemon(
        actor,
        level,
        None,
        None,
        "CHRIS",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    let mut foe = runtime
        .data()
        .create_pokemon(target, target_level, Dv::from_non_hp(10, 10, 10, 10))
        .expect("regional target");
    let learned = |name: &str| LearnedMove {
        name: name.to_string(),
        current_pp: runtime.data().moves[name].pp,
        pp_ups: 0,
    };
    foe.moves = vec![learned(reply)];
    let state = c.shell.shell.session_mut().state_mut();
    let lead = state.storage.party.pokemon[0].as_mut().expect("lead");
    lead.moves = moves.iter().copied().map(learned).collect();
    lead.turns_in_battle = 1;
    state.sync_party_from_storage();
    state.battle_active_party_index = Some(0);
    state.battle_active_enemy_party_index = Some(0);
    state.battle = BattleMemory::Wild {
        battle_type: "BATTLETYPE_NORMAL".into(),
        battle_music: "MUSIC_JOHTO_WILD_BATTLE".into(),
        map_name: map_name.into(),
        roaming_slot: None,
        enemy_pokemon: foe.clone(),
        enemy_party: vec![foe],
    };
    mark_runtime_snapshot_dirty(&mut c.shell);
    sync_visible_battle_action_cursor(&mut c.shell);
    c.press(GameButton::A)?;
    assert!(c.shell.battle_move_cursor.is_some());
    Ok(c)
}

fn frame(c: &mut VisibleShellController, name: &str) -> Result<Vec<u8>> {
    let s = c.snapshot()?;
    let pixels = render(&s, &c.shell, s.battle.as_ref().unwrap())?;
    assert_eq!(pixels.len(), 160 * 112 * 4);
    for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
        assert_eq!(
            p[3],
            if i / 160 < 24 && i % 160 >= 96 {
                0
            } else {
                255
            }
        );
    }
    if let Some(dir) = std::env::var_os("CRYSTAL_KEEPSAKES_TACTICS_CAPTURE") {
        std::fs::create_dir_all(&dir)?;
        image::save_buffer(
            PathBuf::from(dir).join(format!("{name}.png")),
            &pixels,
            160,
            112,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(pixels)
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_compact_field_keeps_the_move_and_turn() -> Result<()> {
    use crystal_core::input::GameButton::{A, B, Down, Select, Start, Up};
    use crystal_core::models::Stat;

    use super::super::{keepsakes_tactics::View, visible_battle_move_entries};

    let mut c = fight()?;
    let state = c.shell.shell.session_mut().state_mut();
    let mut combat = active_battle_combat_state(state).expect("battle fixture");
    combat.player_reflect_turns = 3;
    combat.enemy_spikes = true;
    combat.enemy.stat_boosts.insert(Stat::Speed, -1);
    state.script_runtime.active_battle_combat = Some(combat);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.press(Down)?;
    let before = c.snapshot()?;
    let rng = c.shell.shell.session().state().random_state;
    let moves = frame(&mut c, "compact-moves")?;
    for close in [B, Start, A] {
        c.press(Start)?;
        assert_eq!(c.shell.battle_tactics, View::Field);
        let s = c.snapshot()?;
        let rows = visible_battle_move_entries(&s, &c.shell, s.battle.as_ref().expect("battle"));
        let labels = rows.join(" ");
        for label in ["Reflect 3", "Spikes true", "Speed -1", "B Back"] {
            assert!(labels.contains(label), "{labels}");
        }
        let field = frame(&mut c, "compact-field")?;
        assert_ne!(field, moves);
        c.press(Up)?;
        c.press(Select)?;
        assert!(c.shell.battle_move_swap_origin.is_none());
        assert_eq!(field, frame(&mut c, "compact-field")?);
        c.press(close)?;
        assert_eq!(c.shell.battle_tactics, View::List);
        assert_eq!(moves, frame(&mut c, "compact-moves")?);
        assert_eq!(before.battle, c.snapshot()?.battle);
        assert_eq!(before.competitive_battle, c.snapshot()?.competitive_battle);
        assert_eq!(rng, c.shell.shell.session().state().random_state);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_switch_preview_projects_entry_without_spending_a_turn() -> Result<()> {
    use crystal_core::input::GameButton::{A, B, Down, Right};

    use super::super::minnesota_battle_party::switch;
    use super::super::visible_battle_switch_entries;

    let mut c = fight()?;
    let mut partner = c
        .shell
        .runtime
        .data()
        .create_pokemon("BIRCHIT", 30, Dv::default())?;
    partner.moves = ["ICE_BEAM", "GROWL", "THUNDERSHOCK"]
        .map(|id| LearnedMove {
            name: id.into(),
            current_pp: 1,
            pp_ups: 0,
        })
        .into();
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    for key in [B, Right, A, Down] {
        c.press(key)?;
    }
    let before = c.snapshot()?;
    let rng = c.shell.shell.session().state().random_state;
    let battle = before.battle.as_ref().expect("switch prompt");
    assert!(switch::preview(&before, &c.shell, 0).is_none());
    assert!(switch::preview(&before, &c.shell, 2).is_none());
    let rows = visible_battle_switch_entries(&before, &c.shell, battle);
    for label in [
        "VS BURROWBILL",
        "WATER",
        "IN GROUND X1 FLYING X1",
        "OUT ICE BEAM X4",
    ] {
        assert!(
            rows.iter().any(|s| s == label),
            "missing {label} in {rows:?}"
        );
    }
    assert_eq!(before.battle, c.snapshot()?.battle);
    assert_eq!(before.party, c.snapshot()?.party);
    assert_eq!(rng, c.shell.shell.session().state().random_state);

    let state = c.shell.shell.session_mut().state_mut();
    let mut combat = active_battle_combat_state(state).expect("battle fixture");
    combat.player_party[1].moves[0].current_pp = 0;
    combat.player_party[1].hp = 1;
    state.script_runtime.active_battle_combat = Some(combat);
    let preview = switch::preview(&before, &c.shell, 1).expect("usable reserve");
    assert!(preview.coverage.ends_with(" X0"), "{}", preview.coverage);
    let state = c.shell.shell.session_mut().state_mut();
    state
        .script_runtime
        .active_battle_combat
        .as_mut()
        .expect("combat")
        .player_spikes = true;
    let preview = switch::preview(&before, &c.shell, 1).expect("hazard preview");
    assert!(preview.coverage.contains("SPIKES"));
    assert_eq!(c.shell.shell.session().state().random_state, rng);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_tactics_in_place_navigation_and_real_turn() -> Result<()> {
    let mut c = fight()?;
    let initial = c.snapshot()?;
    assert!(keepsakes_enabled(&initial));
    let view = initial.competitive_battle.as_ref().unwrap();
    assert_eq!(view.moves[0].effectiveness.numerator, 4);
    assert!(view.moves[0].stab);
    assert_eq!(view.moves[1].effectiveness.numerator, 0);
    assert!(view.moves[2].damage_on_hit.is_none());
    assert!(view.moves[3].priority > view.base_priority);
    let rng = c.shell.shell.session().state().random_state;
    let list = frame(&mut c, "fight-list")?;
    let key = shell_render_key(&c.shell);
    c.press(GameButton::Right)?;
    assert_eq!(
        c.shell.battle_tactics,
        super::super::keepsakes_tactics::View::Info
    );
    assert_ne!(key, shell_render_key(&c.shell));
    let ice = frame(&mut c, "fight-strong")?;
    assert_ne!(list, ice);
    c.press(GameButton::Right)?;
    assert_eq!(ice, frame(&mut c, "fight-strong")?);
    for name in [
        "fight-immune",
        "fight-status",
        "fight-priority",
        "fight-cancel",
    ] {
        c.press(GameButton::Down)?;
        assert_ne!(ice, frame(&mut c, name)?);
    }
    for _ in 0..4 {
        c.press(GameButton::Up)?;
    }
    c.press(GameButton::Left)?;
    assert_eq!(list, frame(&mut c, "fight-list")?);
    assert_eq!(initial.battle, c.snapshot()?.battle);
    assert_eq!(initial.competitive_battle, c.snapshot()?.competitive_battle);
    assert_eq!(rng, c.shell.shell.session().state().random_state);
    c.press(GameButton::Right)?;
    c.press(GameButton::Down)?;
    c.press(GameButton::Down)?;
    c.press(GameButton::A)?;
    let after = c.snapshot()?;
    let old_moves = &initial.battle.unwrap().player_moves;
    let new_moves = &after.battle.unwrap().player_moves;
    for (i, (old, new)) in old_moves.iter().zip(new_moves).enumerate() {
        assert_eq!(old.current_pp - new.current_pp, u8::from(i == 2));
    }
    assert_eq!(after.competitive_battle.unwrap().turn, view.turn + 1);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_tactics_notes_fit_entire_regional_move_catalog_and_reorder_works() -> Result<()> {
    let mut c = fight()?;
    c.press(GameButton::Right)?;
    let mut s = c.snapshot()?;
    let combat =
        active_battle_combat_state(c.shell.shell.session().state()).expect("active prompt");
    let data = c.shell.shell.runtime().data();
    assert!(s.moves.len() >= 270);
    // Project every catalog move into the same first slot. This reads the
    // engine's preview function without committing moves or spending any PP.
    for row in s.moves.iter() {
        let preview = preview_battle_move(
            &combat,
            BattleSide::Player,
            &data.moves[&row.move_id],
            &data.items,
            &data.move_priorities,
            &data.battle_stat_multipliers,
            &data.type_categories,
            &data.type_effectiveness,
            &data.weather_modifiers,
        )
        .expect("read-only battle projection");
        let note = move_note(row, &preview);
        let lines = wrap_boot_text_for_box(&note, 25, 3);
        assert_eq!(lines.join(" "), note, "{} note was clipped", row.move_id);
        assert!(lines.iter().all(|l| l.len() <= 25));
        s.competitive_battle.as_mut().unwrap().moves[0] = preview;
        s.battle.as_mut().unwrap().player_moves[0] = LearnedMove {
            name: row.move_id.clone(),
            current_pp: row.pp,
            pp_ups: 0,
        };
        render(&s, &c.shell, s.battle.as_ref().unwrap())?;
    }
    let mut snapshot = c.snapshot()?;
    let normal = render(&snapshot, &c.shell, snapshot.battle.as_ref().unwrap())?;
    snapshot.battle.as_mut().unwrap().player_disabled_move = Some("ICE_BEAM".into());
    let disabled = render(&snapshot, &c.shell, snapshot.battle.as_ref().unwrap())?;
    assert_ne!(normal, disabled);
    snapshot.battle.as_mut().unwrap().player_disabled_move = None;
    snapshot.battle.as_mut().unwrap().player_moves[0].current_pp = 0;
    let empty = render(&snapshot, &c.shell, snapshot.battle.as_ref().unwrap())?;
    assert_ne!(empty, normal);
    assert_ne!(empty, disabled);
    c.press(GameButton::Select)?;
    assert_eq!(c.shell.battle_move_swap_origin, Some(0));
    c.press(GameButton::Down)?;
    frame(&mut c, "fight-reorder")?;
    c.press(GameButton::Select)?;
    assert_eq!(c.shell.battle_move_swap_origin, None);
    let switched = c.snapshot()?;
    assert_eq!(
        switched.battle.unwrap().player_moves[0].name,
        "THUNDERSHOCK"
    );
    assert_eq!(switched.competitive_battle.unwrap().turn, 0);
    frame(&mut c, "fight-swapped")?;
    c.press(GameButton::B)?;
    assert!(c.shell.battle_move_cursor.is_none());
    Ok(())
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_move_board_restores_its_exact_crop_after_resizing() -> Result<()> {
    use bevy::prelude::{Assets, Image, Sprite};

    use super::super::{BevyRuntimeShell, minnesota_battle::wide};
    use super::{battle_render_regression_app, save_live_battle_canvas_for_test};
    for field in [false, true] {
        let mut controller = fight()?;
        if field {
            controller.press(GameButton::Right)?;
        }
        let before = controller.snapshot()?.battle;
        let mut app = battle_render_regression_app(controller.shell);
        app.update();
        let world = app.world_mut();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
        assert_eq!(before, shell.shell.snapshot()?.battle);
        let name = if field { "field" } else { "moves" };
        save_live_battle_canvas_for_test(world, &format!("minnesota-{name}.png"));
        let mut query = world.query::<(&Sprite, &wide::Adaptive)>();
        let (source, layout) = query
            .iter(world)
            .find(|(_, l)| l.is_move_board())
            .expect("move panel");
        let mut sprite = source.clone();
        layout.apply(&mut sprite, true);
        assert!(sprite.rect.is_none());
        let images = world.resource::<Assets<Image>>();
        let image = images.get(&sprite.image).expect("wide move panel");
        let pixels = image.data.as_ref().expect("move pixels");
        assert_eq!(pixels.len(), wide::MOVES_WIDTH * 88 * 4);
        // The two columns share a solid divider. Only the four chamfered
        // corners should reveal the arena, including on the field page.
        for (y, row) in pixels
            .as_chunks::<{ wide::MOVES_WIDTH * 4 }>()
            .0
            .iter()
            .enumerate()
        {
            let inset = [5, 3, 2, 1].get(y.min(87 - y)).copied().unwrap_or(0);
            for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
                let inside = (inset..wide::MOVES_WIDTH - inset).contains(&x);
                assert_eq!(pixel[3], if inside { 255 } else { 0 }, "at {x}, {y}");
            }
        }
        if let Some(dir) = std::env::var_os("CRYSTAL_KEEPSAKES_TACTICS_CAPTURE") {
            std::fs::create_dir_all(&dir)?;
            image::save_buffer(
                PathBuf::from(dir).join(format!("wide-{name}.png")),
                pixels,
                wide::MOVES_WIDTH as u32,
                88,
                image::ColorType::Rgba8,
            )?;
        }
        layout.apply(&mut sprite, false);
        assert_eq!(sprite.image, source.image);
        assert_eq!(sprite.rect, source.rect);
        assert_eq!(sprite.custom_size, source.custom_size);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_party_actions_use_the_live_team_and_hide_the_plates() -> Result<()> {
    use bevy::prelude::Sprite;

    use super::super::{BevyRuntimeShell, RenderedTilesetArt, minnesota_battle};
    use super::{battle_render_regression_app, save_live_battle_canvas_for_test};
    let mut c = fight()?;
    c.press(GameButton::B)?;
    let before = c.snapshot()?.battle;
    c.press(GameButton::Right)?;
    c.press(GameButton::A)?;
    assert!(c.shell.battle_switch_cursor.is_some());
    c.press(GameButton::A)?;
    assert!(c.shell.battle_party_action_cursor.is_some());
    assert_eq!(before, c.snapshot()?.battle);
    let mut app = battle_render_regression_app(c.shell);
    app.update();
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
    let panel = world
        .resource::<RenderedTilesetArt>()
        .battle_panels
        .party
        .clone()
        .expect("party texture");
    let mut sprites = world.query::<(&Sprite, Option<&minnesota_battle::Plate>)>();
    assert!(sprites.iter(world).all(|(_, plate)| plate.is_none()));
    assert!(sprites.iter(world).any(|(sprite, _)| sprite.image == panel));
    save_live_battle_canvas_for_test(world, "minnesota-party.png");
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_stats_retain_the_full_screen_until_party_selection() -> Result<()> {
    use super::super::{RenderedTilesetArt, webmcp_observation};
    use super::{
        assert_retained_fullscreen_surface, battle_render_regression_app,
        retained_fullscreen_surface, save_live_menu_lcd_for_test,
    };
    use crystal_core::input::GameButton::{A, B, Down, Right, Up};

    let mut c = fight()?;
    let partner = c
        .shell
        .runtime
        .data()
        .create_pokemon("KINDLIT", 25, Dv::default())?;
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    let before = c.snapshot()?.battle;
    let mut app = battle_render_regression_app(c.shell);
    pack_input(&mut app, &[B, Right, A])?;
    for modeled in [false, true]
        .into_iter()
        .take(if cfg!(feature = "voxel-view") { 2 } else { 1 })
    {
        #[cfg(feature = "voxel-view")]
        app.insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: modeled,
            ..Default::default()
        });
        pack_input(&mut app, &[A, Down, A])?;
        let lcd = retained_fullscreen_surface(app.world_mut());
        for (button, page, number, label) in [
            (None, 1, "№.006", "EXP POINTS"),
            (Some(Right), 2, "№.006", "TIP UP STRIKE"),
            (Some(A), 3, "№.006", "SPCL.ATK"),
            (Some(Down), 3, "№.004", "KINDLIT"),
        ] {
            if let Some(button) = button {
                pack_input(&mut app, &[button])?;
            }
            app.update();
            let world = app.world_mut();
            let shell = world.resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error, None);
            assert!(shell.battle_party_summary_open);
            assert_eq!(shell.party_summary_page, page);
            let observation = webmcp_observation(shell, None)?;
            let menu = &observation["observe"]["menus"][0];
            assert_eq!(menu["surface"], "party_stats");
            let rows = menu["entries"].as_array().expect("Stats rows");
            assert!(
                rows[0].as_str().expect("Stats header").starts_with(number),
                "{rows:?}"
            );
            assert!(
                rows.iter()
                    .any(|row| row.as_str().is_some_and(|s| s.contains(label))),
                "{rows:?}"
            );
            let view = if modeled { "3d" } else { "classic" };
            let name = format!("battle-stats-{view}-{}-{page}.png", shell.party_cursor);
            assert_eq!(
                world.resource::<RenderedTilesetArt>().portraits.enabled,
                modeled
            );
            assert_retained_fullscreen_surface(world, &lcd);
            save_live_menu_lcd_for_test(world, &name);
        }
        pack_input(&mut app, &[B])?;
        let world = app.world();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(!shell.battle_party_summary_open);
        assert!(shell.battle_party_action_cursor.is_none());
        let cursor = shell.battle_switch_cursor.as_ref().expect("party");
        assert_eq!(cursor.option_index, 1);
        assert_eq!(shell.shell.snapshot()?.battle, before);
        assert!(
            world
                .resource::<RenderedTilesetArt>()
                .presented_fullscreen_entity
                .is_none()
        );
        pack_input(&mut app, &[Up])?;
    }
    Ok(())
}

fn battle_pack_fixture() -> Result<App> {
    let mut c = fight()?;
    // A field-only item before Potion catches mismatches between the displayed
    // list and an incorrectly filtered list of usable battle items.
    let data = c.shell.runtime.data();
    let state = c.shell.shell.session_mut().state_mut();
    for (id, count) in [
        ("REPEL", 3),
        ("POTION", 2),
        ("SUPER_POTION", 1),
        ("ANTIDOTE", 1),
        ("AWAKENING", 1),
        ("FULL_HEAL", 1),
        ("ESCAPE_ROPE", 1),
        ("ETHER", 2),
        ("POKE_BALL", 12),
        ("GREAT_BALL", 4),
        ("BICYCLE", 1),
        ("TM_MUD_SLAP", 1),
        ("HM_CUT", 1),
    ] {
        assert!(
            state
                .bag
                .add_item(&data.items[id], count)
                .expect("fixture item"),
            "{id}"
        );
    }
    // Heal the second partner so the opponent's reply cannot mask the amount.
    let mut partner = data.create_pokemon("KINDLIT", 25, Dv::default())?;
    partner.hp -= 20;
    state.storage.party.pokemon[0].as_mut().expect("lead").moves[0].current_pp = 3;
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.press(GameButton::B)?;
    c.press(GameButton::Down)?;
    c.press(GameButton::A)?;
    assert_eq!(
        c.shell.bag_cursor.as_ref().expect("items").surface_id,
        "battle:bag-items"
    );
    let mut app = super::battle_render_regression_app(c.shell);
    app.update();
    Ok(app)
}

// Keep the same art cache and entities between controller inputs. A fresh
// renderer for each pocket would miss stale sprites and cursor redraws.
fn pack_input(app: &mut App, buttons: &[GameButton]) -> Result<()> {
    let mut c = VisibleShellController {
        shell: app
            .world_mut()
            .remove_resource::<BevyRuntimeShell>()
            .expect("battle shell"),
    };
    for &button in buttons {
        c.press(button)?;
    }
    // The renderer-neutral controller has no Bevy input system to request
    // a redraw. Keep the previous viewport and its real render key intact.
    mark_runtime_snapshot_dirty(&mut c.shell);
    app.insert_resource(c.shell);
    app.update();
    Ok(())
}

fn pack_frame(app: &mut App, name: &str) -> Vec<u8> {
    use bevy::prelude::{Assets, Image, Sprite, Transform, With};

    use super::super::{BattleCommandMarker, RenderedTilesetArt, minnesota_battle::Plate};

    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert!(shell.last_error.is_none(), "{name} {:?}", shell.last_error);
    let panels = &world.resource::<RenderedTilesetArt>().battle_panels;
    let texture = if shell.battle_pack_target_mode.is_some() && shell.party_move_cursor.is_some() {
        &panels.restore
    } else if shell.battle_pack_target_mode.is_some() {
        &panels.party
    } else {
        &panels.pack
    }
    .clone()
    .expect("active full-screen panel");
    let mut commands = world.query_filtered::<(&Sprite, &Transform), With<BattleCommandMarker>>();
    let (_, transform) = commands
        .iter(world)
        .find(|(sprite, _)| sprite.image == texture)
        .expect("panel texture must actually reach the battle scene");
    let panel_z = transform.translation.z;
    let mut plates = world.query_filtered::<&Transform, With<Plate>>();
    assert!(
        plates.iter(world).all(|t| t.translation.z < panel_z),
        "visible HUD on {name}"
    );
    let image = world
        .resource::<Assets<Image>>()
        .get(&texture)
        .expect("live texture");
    assert_eq!((image.width(), image.height()), (160, 144));
    let rgba = image.data.as_ref().expect("panel pixels").clone();
    assert!(
        rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255),
        "{name}"
    );
    super::save_live_battle_canvas_for_test(world, &format!("minnesota-pack-{name}.png"));
    rgba
}

fn field_frame(app: &mut App, name: &str) -> Vec<u8> {
    use super::super::RenderedTilesetArt;
    use bevy::prelude::{Assets, Image};

    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert!(shell.last_error.is_none(), "{name} {:?}", shell.last_error);
    let frame = world
        .resource::<RenderedTilesetArt>()
        .intro_presented_surface
        .as_ref()
        .expect("field Pack");
    let image = world
        .resource::<Assets<Image>>()
        .get(&frame.handle)
        .expect("live Pack texture");
    assert_eq!((image.width(), image.height()), (160, 144));
    let pixels = image.data.as_ref().expect("Pack pixels").clone();
    let mut overlays = world.query_filtered::<bevy::prelude::Entity, bevy::prelude::With<super::super::SceneDialogMarker>>();
    assert_eq!(overlays.iter(world).count(), 0, "extra window on {name}");
    super::save_live_menu_lcd_for_test(world, &format!("field-pack-{name}.png"));
    pixels
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK"]
fn minnesota_field_pack_matches_battle_and_shows_toss_before_removing_items() -> Result<()> {
    use super::super::{open_visible_field_pack, visible_field_pack_is_open};
    use GameButton::{A, Down, Left, Right, Up};

    let (root, runtime) = super::winona::load();
    let mut c = fixture(&root, &runtime, "MnWinonaHome1F", (8, 4));
    for (id, count) in [
        ("POTION", 15),
        ("REPEL", 3),
        ("SUPER_POTION", 1),
        ("ANTIDOTE", 1),
        ("AWAKENING", 1),
        ("FULL_HEAL", 1),
        ("ESCAPE_ROPE", 1),
        ("POKE_BALL", 12),
        ("GREAT_BALL", 4),
        ("BICYCLE", 1),
        ("TM_MUD_SLAP", 1),
        ("HM_CUT", 1),
    ] {
        c.shell.shell.add_bag_item(id, count)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    open_visible_field_pack(&mut c.shell)?;
    let mut app = super::menu_render_test_app(c.shell);
    app.update();
    let items = field_frame(&mut app, "items");
    let retained = super::retained_fullscreen_surface(app.world_mut());
    pack_input(&mut app, &[A])?;
    let actions = field_frame(&mut app, "actions");
    assert!(items != actions);
    pack_input(&mut app, &[Down, Down, A])?;
    let quantity = field_frame(&mut app, "quantity");
    assert!(quantity != items && quantity != actions);
    pack_input(&mut app, &[Right, Up])?;
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .pack_toss
            .as_ref()
            .expect("toss")
            .quantity,
        12
    );
    assert!(field_frame(&mut app, "twelve") != quantity);
    pack_input(&mut app, &[A])?;
    let confirm = field_frame(&mut app, "confirm");
    pack_input(&mut app, &[Down])?;
    assert!(field_frame(&mut app, "no") != confirm);
    pack_input(&mut app, &[A])?;
    assert!(field_frame(&mut app, "cancelled") == items);
    pack_input(&mut app, &[Down; 6])?;
    let scrolled = field_frame(&mut app, "scrolled");
    assert!(scrolled != items);
    pack_input(&mut app, &[Right])?;
    let balls = field_frame(&mut app, "balls");
    let mut battle = battle_pack_fixture()?;
    pack_input(&mut battle, &[Right])?;
    let in_battle = pack_frame(&mut battle, "balls-reference");
    // The battle skyline can occupy the gap below Cancel. The rest of
    // the frame, including ball art and controls, should match exactly.
    for y in (0..61).chain(89..144) {
        let row = 640 * y..640 * (y + 1);
        assert!(
            balls[row.clone()] == in_battle[row],
            "different Pack scanline {y}"
        );
    }
    for screen in ["keys", "machines", "returned"] {
        pack_input(&mut app, &[Right])?;
        let frame = field_frame(&mut app, screen);
        if screen == "returned" {
            assert!(frame == scrolled);
        }
        super::assert_retained_fullscreen_surface(app.world_mut(), &retained);
    }
    pack_input(&mut app, &[Left, Down, Down])?;
    field_frame(&mut app, "cancel");
    pack_input(&mut app, &[A])?;
    assert!(!visible_field_pack_is_open(
        app.world().resource::<BevyRuntimeShell>()
    ));
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_pack_preserves_rows_across_pockets_and_cancel() -> Result<()> {
    use super::super::{
        FieldPackPocket, active_visible_field_pack_pocket, minnesota_battle::Plate,
    };
    use GameButton::{A, B, Down, Left, Right};

    let mut app = battle_pack_fixture()?;
    let before = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()?;
    let items = pack_frame(&mut app, "items");
    pack_input(&mut app, &[Down; 6])?;
    let scrolled = pack_frame(&mut app, "scrolled");
    assert!(scrolled != items);
    let scroll = app
        .world()
        .resource::<BevyRuntimeShell>()
        .field_pack_scroll_positions[0];
    assert!(scroll > 0);
    let mut previous = scrolled.clone();
    for (pocket, name) in [
        (FieldPackPocket::Balls, "balls"),
        (FieldPackPocket::KeyItems, "keys"),
        (FieldPackPocket::TmHm, "machines"),
        (FieldPackPocket::Items, "returned"),
    ] {
        pack_input(&mut app, &[Right])?;
        assert_eq!(
            active_visible_field_pack_pocket(app.world().resource::<BevyRuntimeShell>()),
            pocket
        );
        let pixels = pack_frame(&mut app, name);
        assert!(previous != pixels, "{name} must redraw");
        previous = pixels;
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell
            .bag_cursor
            .as_ref()
            .expect("restored row")
            .option_index,
        6
    );
    assert_eq!(shell.field_pack_scroll_positions[0], scroll);
    assert!(
        previous == scrolled,
        "restore the selected item and description"
    );
    pack_input(&mut app, &[Left, Down, Down])?;
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .tmhm_cursor
            .as_ref()
            .expect("TM/HM")
            .option_index,
        2
    );
    pack_frame(&mut app, "cancel");
    pack_input(&mut app, &[A])?;
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(shell.tmhm_cursor.is_none() && shell.battle_action_cursor.is_some());
    pack_input(&mut app, &[A])?;
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .tmhm_cursor
            .is_some()
    );
    pack_input(&mut app, &[B])?;
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert!(shell.tmhm_cursor.is_none() && shell.battle_action_cursor.is_some());
    let after = shell.shell.snapshot()?;
    assert_eq!(before.bag, after.bag);
    assert_eq!(before.battle, after.battle);
    assert_eq!(world.query::<&Plate>().iter(world).count(), 2);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_pack_targets_a_partner_and_spends_one_potion() -> Result<()> {
    use super::super::{BattlePackTargetMode, selected_battle_bag_item_id};
    use GameButton::{A, B, Down};

    let mut app = battle_pack_fixture()?;
    pack_input(&mut app, &[Down])?;
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    assert_eq!(selected_battle_bag_item_id(&mut shell)?, "POTION");
    let before = shell.shell.snapshot()?;
    let medicine = pack_frame(&mut app, "potion");
    pack_input(&mut app, &[A])?;
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .field_pack_action_cursor
            .is_some()
    );
    let actions = pack_frame(&mut app, "actions");
    assert!(actions != medicine);
    pack_input(&mut app, &[Down])?;
    assert!(pack_frame(&mut app, "quit") != actions);
    pack_input(&mut app, &[A])?;
    assert!(pack_frame(&mut app, "after-quit") == medicine);
    pack_input(&mut app, &[A, B])?;
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .field_pack_action_cursor
            .is_none()
    );
    pack_input(&mut app, &[A, A])?;
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .battle_pack_target_mode,
        Some(BattlePackTargetMode::PartyPokemon)
    );
    pack_input(&mut app, &[B])?;
    assert!(pack_frame(&mut app, "after-back") == medicine);
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(before.bag, shell.shell.snapshot()?.bag);
    pack_input(&mut app, &[A, A, Down])?;
    assert_eq!(app.world().resource::<BevyRuntimeShell>().party_cursor, 1);
    let pixels = pack_frame(&mut app, "target");
    let mon = &before.party.slots[1].pokemon;
    let fill = super::super::battle_hud_hp_pixels(mon.hp, mon.max_hp);
    let stripe = 4 * (47 * 160 + 42 + usize::from(fill));
    assert_eq!(
        &pixels[stripe..stripe + 3],
        super::super::battle_panel::PAPER
    );
    let shown = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()?;
    assert_eq!(shown.party.slots[1].pokemon.hp, mon.hp);
    assert_eq!(shown.bag, before.bag);
    pack_input(&mut app, &[A])?;
    let shell = app.world().resource::<BevyRuntimeShell>();
    let after = shell.shell.snapshot()?;
    assert_eq!(
        after.party.slots[1].pokemon.hp,
        before.party.slots[1].pokemon.hp + 20
    );
    assert_eq!(
        shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&shell.runtime.data().items["POTION"]),
        1
    );
    assert!(shell.battle_pack_target_mode.is_none());
    assert!(!shell.battle_messages.is_empty());
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_pack_keeps_ether_after_field_items() -> Result<()> {
    use super::super::{BattlePackTargetMode, battle_panel, selected_battle_bag_item_id};
    use GameButton::{A, B, Down};

    let mut app = battle_pack_fixture()?;
    pack_input(&mut app, &[Down; 7])?;
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    assert_eq!(selected_battle_bag_item_id(&mut shell)?, "ETHER");
    let before = shell.shell.snapshot()?;
    let bag = pack_frame(&mut app, "ether");
    pack_input(&mut app, &[A, A, A])?;
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(
        shell.battle_pack_target_mode,
        Some(BattlePackTargetMode::PartyMove)
    );
    assert_eq!(
        shell
            .party_move_cursor
            .as_ref()
            .expect("moves")
            .option_index,
        0
    );
    let moves = pack_frame(&mut app, "restore");
    // Ice Beam has 3/10 PP. The first Ether should preview the capped gain
    // all the way to the last pair of columns of the 58-pixel gauge.
    let stripe = 4 * (39 * 160 + 150);
    assert_eq!(&moves[stripe..stripe + 3], battle_panel::PAPER);
    pack_input(&mut app, &[Down])?;
    let full = pack_frame(&mut app, "restore-full");
    let notice = 4 * (119 * 160 + 7);
    assert_eq!(&full[notice..notice + 3], battle_panel::CORAL);
    pack_input(&mut app, &[B])?;
    assert!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .party_move_cursor
            .is_none()
    );
    pack_frame(&mut app, "ether-party");
    pack_input(&mut app, &[B])?;
    assert!(bag == pack_frame(&mut app, "ether-return"));
    let shell = app.world().resource::<BevyRuntimeShell>();
    let after = shell.shell.snapshot()?;
    assert_eq!(after.bag, before.bag);
    assert_eq!(after.party.slots[0].pokemon.moves[0].current_pp, 3);
    pack_input(&mut app, &[A, A, A, A])?;
    let shell = app.world().resource::<BevyRuntimeShell>();
    let used = shell.shell.snapshot()?;
    assert_eq!(used.party.slots[0].pokemon.moves[0].current_pp, 10);
    assert_eq!(
        shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&shell.runtime.data().items["ETHER"]),
        1
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn minnesota_battle_panels_follow_the_visible_clock_and_restore_the_scenery() -> Result<()> {
    use bevy::prelude::{Assets, Image, Sprite, With};

    use super::super::{
        BevyRuntimeShell, RenderedTilesetArt, VisibleBattleHpTween, battle_panel, minnesota_battle,
    };
    use super::{battle_render_regression_app, save_live_battle_canvas_for_test};

    let mut controller = fight()?;
    controller.press(GameButton::B)?;
    assert!(controller.shell.battle_action_cursor.is_some());
    let before = controller.snapshot()?.battle;
    let mut app = battle_render_regression_app(controller.shell);
    app.update();
    let world = app.world_mut();
    let shell = world.resource::<BevyRuntimeShell>();
    assert!(shell.last_error.is_none(), "{:?}", shell.last_error);
    let mut plates = world.query_filtered::<&Sprite, With<minnesota_battle::Plate>>();
    assert_eq!(plates.iter(world).count(), 2);
    let slots = &world.resource::<RenderedTilesetArt>().battle_panels;
    let player = slots.sides[0].clone().expect("player plate");
    let enemy = slots.sides[1].clone().expect("enemy plate");
    let canvas = slots.canvas.clone().expect("Minnesota scene");
    let read = |images: &Assets<Image>,
                handle: bevy::asset::AssetId<Image>,
                width: usize,
                x: usize,
                y: usize| {
        let i: usize = (y * width + x) * 4;
        let pixels = images
            .get(handle)
            .expect("plate")
            .data
            .as_ref()
            .expect("pixels");
        [pixels[i], pixels[i + 1], pixels[i + 2]]
    };
    let images = world.resource::<Assets<Image>>();
    // Sample the fill below the highlight along the top of the gauge.
    assert_eq!(read(images, player.id(), 84, 20, 23), battle_panel::MINT);
    save_live_battle_canvas_for_test(world, "minnesota-commands.png");
    {
        let mut shell = world.resource_mut::<BevyRuntimeShell>();
        shell.battle_hp_tween = Some(VisibleBattleHpTween {
            player_hp: 1,
            player_target_hp: 0,
            player_max_hp: 100,
            player_pixels: 1,
            player_target_pixels: 0,
            player_frames_until_step: 1,
            enemy_pixels: 20,
            enemy_target_pixels: 18,
            enemy_frames_until_step: 1,
        });
        mark_runtime_snapshot_dirty(&mut shell);
    }
    app.update();
    let world = app.world_mut();
    let images = world.resource::<Assets<Image>>();
    assert_eq!(read(images, player.id(), 84, 19, 23), battle_panel::CORAL);
    assert_eq!(read(images, enemy.id(), 80, 19, 23), battle_panel::GOLD);
    assert_eq!(
        world.resource::<RenderedTilesetArt>().battle_panels.sides[0].as_ref(),
        Some(&player)
    );
    save_live_battle_canvas_for_test(world, "minnesota-damage.png");
    {
        let mut shell = world.resource_mut::<BevyRuntimeShell>();
        shell.battle_hp_tween = None;
        shell.battle_fainted_hud = [true, false];
        mark_runtime_snapshot_dirty(&mut shell);
    }
    app.update();
    let world = app.world_mut();
    let mut sprites = world.query::<&Sprite>();
    assert!(sprites.iter(world).any(
        |s| s.image == canvas && s.rect == Some(bevy::prelude::Rect::new(72., 56., 160., 96.))
    ));
    assert_eq!(
        before,
        world
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()?
            .battle
    );
    Ok(())
}
