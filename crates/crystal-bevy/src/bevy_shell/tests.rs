include!("tests/shell_basics.rs");
include!("tests/player_creator.rs");
#[path = "tests/afterglow_games.rs"]
mod afterglow_games;
#[path = "tests/afterglow_story.rs"]
mod afterglow_story;
#[path = "tests/badge_trails.rs"]
mod badge_trails;
#[cfg(all(feature = "fullscreen-scaling", not(target_arch = "wasm32")))]
#[path = "tests/rochester_crossing.rs"]
mod rochester_crossing;
#[path = "tests/paired_crossings.rs"]
mod paired_crossings;
#[path = "tests/beacon_hall.rs"]
mod beacon_hall;
#[path = "tests/beacon_rescues.rs"]
mod beacon_rescues;
#[path = "tests/beacon_trainer.rs"]
mod beacon_trainer;
#[path = "tests/brainerd_guide.rs"]
mod brainerd_guide;
#[cfg(feature = "fullscreen-scaling")]
#[path = "tests/browser_lcd.rs"]
mod browser_lcd;
#[path = "tests/cave_escape_trip.rs"]
mod cave_escape_trip;
#[path = "tests/dialogue_cast.rs"]
mod dialogue_cast;
#[path = "tests/dialogue_clock_presentation.rs"]
mod dialogue_clock_presentation;
#[path = "tests/dialogue_native_transitions.rs"]
mod dialogue_native_transitions;
#[path = "tests/dialogue_overhaul.rs"]
mod dialogue_overhaul;
#[path = "tests/dialogue_save_prompt.rs"]
mod dialogue_save_prompt;
#[path = "tests/dialogue_scene_fixtures.rs"]
mod dialogue_scene_fixtures;
#[path = "tests/echoes_journal.rs"]
mod echoes_journal;
#[path = "tests/echoes_story.rs"]
mod echoes_story;
#[path = "tests/echoes_trail.rs"]
mod echoes_trail;
#[path = "tests/ely_registration.rs"]
mod ely_registration;
#[path = "tests/ely_shift.rs"]
mod ely_shift;
#[path = "tests/soudan.rs"]
mod soudan;
#[path = "tests/league_lobby.rs"]
mod league_lobby_receipts;
#[path = "tests/grand_marais_partner_retry.rs"]
mod grand_marais_partner_retry;
#[path = "tests/grandstand.rs"]
mod grandstand;
#[path = "tests/gym_badge_sight.rs"]
mod gym_badge_sight;
#[path = "tests/gym_walk_beach.rs"]
mod gym_walk_beach;
#[path = "tests/gym_walk_garden.rs"]
mod gym_walk_garden;
#[path = "tests/gym_walk_relays.rs"]
mod gym_walk_relays;
#[path = "tests/gym_walk_stairs.rs"]
mod gym_walk_stairs;
#[path = "tests/gym_walk_wading_art.rs"]
mod gym_walk_wading_art;
#[path = "tests/incisor_gallery_traces.rs"]
mod incisor_gallery_traces;
#[path = "tests/keepsakes_phone.rs"]
mod keepsakes_phone;
#[path = "tests/talk_receipts.rs"]
mod talk_receipts;
#[path = "tests/keepsakes_story.rs"]
mod keepsakes_story;
#[path = "tests/keepsakes_tactics.rs"]
mod keepsakes_tactics;
#[path = "tests/league_return_trip.rs"]
mod league_return_trip;
#[path = "tests/mankato_terrace_pond.rs"]
mod mankato_terrace_pond;
#[path = "tests/minnesota_badges.rs"]
mod minnesota_badges;
#[path = "tests/minnesota_castorock.rs"]
mod minnesota_castorock;
#[path = "tests/minnesota_fossils.rs"]
mod minnesota_fossils;
#[path = "tests/minnesota_research_access.rs"]
mod minnesota_research_access;
#[path = "tests/minnesota_starter_return.rs"]
mod minnesota_starter_return;
#[path = "tests/minnesota_store_dialogue.rs"]
mod minnesota_store_dialogue;
#[path = "tests/move_learning_evolution.rs"]
mod move_learning_evolution;
#[path = "tests/move_learning_exit.rs"]
mod move_learning_exit;
#[path = "tests/northstar_evolution_scene.rs"]
mod northstar_evolution_scene;
#[path = "tests/native_city_ports.rs"]
mod native_city_ports;
#[path = "tests/northstar_dex.rs"]
mod northstar_dex;
#[path = "tests/northstar_gear.rs"]
mod northstar_gear;
#[path = "tests/northstar_pc.rs"]
mod northstar_pc;
#[path = "tests/northstar_shop.rs"]
mod northstar_shop;
#[path = "tests/northstar_stats.rs"]
mod northstar_stats;
#[path = "tests/polish_cut.rs"]
mod polish_cut;

#[path = "tests/brainerd_lakeside_loop.rs"]
mod brainerd_lakeside_loop;

#[path = "tests/r16_seed_bank.rs"]
mod r16_seed_bank;

#[cfg(feature = "voxel-view")]
#[path = "tests/idle_publication.rs"]
mod idle_publication;
#[path = "tests/northstar_3d_actor_parity.rs"]
mod northstar_3d_actor_parity;
#[cfg(feature = "fullscreen-scaling")]
#[path = "tests/indoor_camera.rs"]
mod indoor_camera;
#[path = "tests/northstar_dispatch_course.rs"]
mod northstar_dispatch_course;
#[cfg(feature = "fullscreen-scaling")]
#[path = "tests/overworld_explorer.rs"]
mod overworld_explorer;
#[path = "tests/exploration_quality.rs"]
mod exploration_quality;
#[cfg(all(feature = "fullscreen-scaling", not(feature = "voxel-view")))]
#[path = "tests/stillroot_views.rs"]
mod stillroot_views;

#[path = "tests/regional_snow.rs"]
mod regional_snow;
#[cfg(all(feature = "fullscreen-scaling", not(feature = "voxel-view")))]
#[path = "tests/neighborhood_homes.rs"]
mod neighborhood_homes;
#[path = "tests/r02_working_farmyard.rs"]
mod r02_working_farmyard;
include!("tests/multiplayer_rendering.rs");
include!("tests/overworld_rendering.rs");
include!("tests/pokemon_overworld_context.rs");
include!("tests/pokemon_overworld_batch.rs");
include!("tests/pokemon_party_sprites.rs");
include!("tests/character_source.rs");
include!("tests/full_guide_overview.rs");
include!("tests/tile_animation_provenance.rs");
include!("tests/intro_title_rendering.rs");
include!("tests/title_flow.rs");
include!("tests/runtime_surfaces.rs");
include!("tests/new_game_flow.rs");
include!("tests/integrated_menus.rs");
include!("tests/audio_and_battle_ui.rs");
include!("tests/menu_and_input.rs");
include!("tests/story_progression.rs");
include!("tests/quests.rs");
include!("tests/art_text_and_determinism.rs");
include!("tests/battle_render_regressions.rs");
include!("tests/battle_origin.rs");
include!("tests/encounter_anchor.rs");
include!("tests/battle_origin_fishing.rs");
include!("tests/fishing_anchor.rs");
include!("tests/walking_anchor.rs");
include!("tests/continuous_encounter_witness.rs");
include!("tests/kanto_interior_states.rs");
include!("tests/surf_anchor.rs");
#[cfg(feature = "location-tester")]
include!("tests/surf_mount.rs");
include!("tests/walking_encounter_eligibility.rs");
include!("tests/trainer_anchor.rs");
#[path = "tests/trainer_sight_partner.rs"]
mod trainer_sight_partner;
include!("tests/scripted_trainer_anchor.rs");
include!("tests/fishing_presentation.rs");
include!("tests/battle_timeline_clock.rs");
include!("tests/battle_capture_palettes.rs");
include!("tests/capture_ball_art.rs");
include!("tests/battle_oam_layers.rs");
include!("tests/minnesota_signature_animations.rs");
include!("tests/northstar_battles.rs");
include!("tests/northwoods_signature_controller.rs");
include!("tests/northwoods_starter_signatures.rs");
include!("tests/northwoods_fairy_controller.rs");
include!("tests/northwoods_starter_battle_backs.rs");
include!("tests/northwoods_sticky_progression.rs");
include!("tests/battle_sliding_intro.rs");
include!("tests/shop_rendering.rs");
#[path = "tests/minnesota_tmhm.rs"]
mod minnesota_tmhm;
#[path = "tests/shop_tm_sale.rs"]
mod shop_tm_sale;
include!("tests/all_pokemon.rs");
include!("tests/trainer_rematches.rs");
include!("tests/heal_machine_rendering.rs");
include!("tests/town_map_rendering.rs");

#[test]
fn flygon_observation_reports_pack_exits_and_inventory_without_mutating_game() {
    let shell = core_modular_title_shell_for_test();
    let before = shell.shell.session().state().clone();
    let observed = super::webmcp_observation(&shell, None).unwrap();
    let snapshot = shell.shell.snapshot().unwrap();
    let module = shell
        .runtime
        .data()
        .map_module(&snapshot.overworld.map_name)
        .unwrap();
    assert_eq!(
        observed["map_info"]["curriculum_exits"]
            .as_array()
            .unwrap()
            .len(),
        module.events.warps.len() + module.attributes.connections.len()
    );
    for warp in &module.events.warps {
        assert!(
            observed["map_info"]["curriculum_exits"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["target"] == warp.target_map && e["x"] == warp.x && e["y"] == warp.y)
        );
    }
    assert_eq!(
        observed["reward_state"]["items"].as_array().unwrap().len(),
        snapshot.bag.items.len() + snapshot.bag.balls.len()
    );
    assert_eq!(shell.shell.session().state(), &before);
}

#[test]
fn flygon_observation_reports_real_battle_health_and_foreground_menu() {
    let mut controller = VisibleShellController {
        shell: route36_battle_shell_for_render_regression(),
    };
    for _ in 0..64 {
        let v = super::webmcp_observation(&controller.shell, None).unwrap();
        if v["observe"]["menus"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["surface"] == "commands")
        {
            let snapshot = controller.snapshot().unwrap();
            let battle = snapshot.battle.as_ref().unwrap();
            assert_eq!(
                v["reward_state"]["battle"]["enemy_max_hp"],
                battle.enemy_pokemon.max_hp
            );
            assert_eq!(
                v["reward_state"]["battle"]["active_player"],
                serde_json::json!(battle.active_player_party_index)
            );
            assert!(v["observe"]["battle"].as_str().unwrap().contains("Wild"));
            return;
        }
        controller.press(GameButton::A).unwrap();
    }
    panic!("real battle did not expose its command menu");
}

#[test]
fn flygon_observation_exposes_moms_authored_weekday_choice() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let assets = AssetRoot::new(repo);
    let runtime = workspace_desktop_runtime(&assets);
    let mut controller = VisibleShellController::new_game(assets, runtime, "CHRIS", None).unwrap();
    for (button, count) in [
        (GameButton::Right, 4),
        (GameButton::Up, 3),
        (GameButton::Down, 4),
    ] {
        for _ in 0..count {
            let before = controller.snapshot().unwrap().overworld;
            for _ in 0..4 {
                controller.press(button).unwrap();
                let after = controller.snapshot().unwrap().overworld;
                if before.map_name != after.map_name || before.tile != after.tile {
                    break;
                }
            }
        }
    }
    for _ in 0..96 {
        if controller.shell.pending_day_of_week.is_some() {
            let v = super::webmcp_observation(&controller.shell, None).unwrap();
            assert!(
                v["observe"]["menus"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|m| m["kind"] == "weekday"),
                "a real weekday choice must not be encoded as confirmation-only dialogue"
            );
            return;
        }
        controller.press(GameButton::A).unwrap();
    }
    panic!("Mom's weekday choice was not reached");
}

#[test]
fn script_earthquake_shakes_then_sleeps_for_both_low_six_bit_counters() {
    let mut earthquake = super::VisibleEarthquake::from_script(84, 20, 20);
    assert_eq!(earthquake.intensity, 2);
    assert_eq!(earthquake.frames_remaining, 40);
    assert_eq!(earthquake.shake_frames_remaining, 20);

    earthquake.advance(20);
    assert_eq!(earthquake.frames_remaining, 20);
    assert_eq!(earthquake.shake_frames_remaining, 0);

    earthquake.advance(20);
    assert_eq!(earthquake.frames_remaining, 0);

    let wrapped = super::VisibleEarthquake::from_script(0, 256, 256);
    assert_eq!(wrapped.frames_remaining, 512);
    assert_eq!(wrapped.shake_frames_remaining, 256);
}

#[test]
fn overworld_screen_shake_uses_the_vertical_source_counter_sequence() {
    let mut earthquake = super::VisibleEarthquake::from_script(84, 20, 20);

    assert_eq!(
        super::visible_earthquake_camera_offset(Some(earthquake)),
        (0.0, 8.0),
        "remaining counter 19 applies -2 to SCY, which projects to +8 in Bevy's upward Y axis"
    );
    earthquake.advance(1);
    assert_eq!(
        super::visible_earthquake_camera_offset(Some(earthquake)),
        (0.0, -8.0),
        "remaining counter 18 applies +2 to SCY"
    );
    earthquake.advance(18);
    assert_eq!(earthquake.shake_frames_remaining, 1);
    assert_eq!(
        super::visible_earthquake_camera_offset(Some(earthquake)),
        (0.0, 0.0),
        "StepFunction_ScreenShake restores the baseline before deleting on its final update"
    );
    earthquake.advance(1);
    assert_eq!(earthquake.shake_frames_remaining, 0);
    assert_eq!(
        super::visible_earthquake_camera_offset(Some(earthquake)),
        (0.0, 0.0),
        "the generated step_sleep phase must not continue shaking"
    );
}

#[test]
fn poison_step_uses_four_opaque_bg_palette_frames_then_one_restored_frame() {
    let poison = [230.0 / 255.0, 173.0 / 255.0, 1.0, 1.0];
    for frames_remaining in [5, 4, 3, 2] {
        assert_eq!(
            super::visible_poison_bg_palette_rgba(frames_remaining),
            Some(poison),
            "LoadPoisonBGPals keeps every CGB background color at the poison color"
        );
    }
    assert_eq!(
        super::visible_poison_bg_palette_rgba(1),
        None,
        "the trailing DelayFrame runs after _UpdateTimePals restores the map palette"
    );
    assert_eq!(super::visible_poison_bg_palette_rgba(0), None);
}

#[test]
fn egg_hatch_wobble_uses_exact_asm_pairs_and_crack_boundaries() {
    assert_eq!(visible_egg_wobble_x(0), -2);
    assert_eq!(visible_egg_wobble_x(2), -2);
    assert_eq!(visible_egg_wobble_x(3), 2);
    assert_eq!(visible_egg_wobble_x(5), 2);
    assert_eq!(visible_egg_wobble_x(6), 0);
    assert_eq!(visible_egg_wobble_x(21), 0);
    assert_eq!(visible_egg_wobble_x(22), -2);
    assert_eq!(visible_egg_wobble_x(343), 0);
    assert_eq!(
        (0..344)
            .filter(|frame| visible_egg_crack_at(*frame))
            .collect::<Vec<_>>(),
        vec![50, 124, 222]
    );
}

include!("tests/webmcp.rs");

// Optional visual-reference files are read only by the tests that use them.
// Their absence must not prevent unrelated gameplay regressions from compiling.
fn external_oracle_fixture_bytes(name: &str) -> Vec<u8> {
    let root = std::env::var_os("GEOTHITE_ORACLE_FIXTURES")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tools/asm-oracle/fixtures")
        });
    let path = root.join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("Visual reference {} unavailable ({error}); set GEOTHITE_ORACLE_FIXTURES to the reference directory", path.display()))
}
fn external_oracle_fixture_text(name: &str) -> String {
    String::from_utf8(external_oracle_fixture_bytes(name)).expect("UTF-8 visual reference")
}

include!("tests/runtime_frontend_smoke.rs");
#[path = "tests/controller_snapshots.rs"]
mod controller_snapshots;
#[path = "tests/grand_marais_rewards.rs"]
mod grand_marais_rewards;
#[path = "tests/minneapolis_falls.rs"]
mod minneapolis_falls;
#[path = "tests/minneapolis_falls_animation_native.rs"]
mod minneapolis_falls_animation_native;
#[path = "tests/north_shore.rs"]
mod north_shore;
#[path = "tests/north_shore_expansion.rs"]
mod north_shore_expansion;
#[path = "tests/north_shore_passing_width.rs"]
mod north_shore_passing_width;
#[cfg(feature = "voxel-view")]
include!("tests/immersive_battle.rs");
#[cfg(feature = "voxel-view")]
include!("tests/queued_source_scene.rs");

#[cfg(feature = "location-tester")]
include!("tests/day_cycle.rs");

#[cfg(all(feature = "location-tester", feature = "voxel-view"))]
include!("tests/native_terrace_regions.rs");

#[cfg(all(feature = "location-tester", feature = "voxel-view"))]
include!("tests/summit_backdrop.rs");

include!("tests/shared_yes_no_layout.rs");

include!("tests/pc_yes_no_timing.rs");

#[path = "tests/gunflint_art.rs"]
mod gunflint_art;

#[path = "tests/authored_route_fixture.rs"]
mod authored_route_fixture;
#[path = "tests/compact_gunflint.rs"]
mod compact_gunflint;
#[path = "tests/gunflint.rs"]
mod gunflint;
#[path = "tests/inland_winter.rs"]
mod inland_winter;

#[path = "tests/league_approach.rs"]
mod league_approach;

#[path = "tests/border_pines.rs"]
mod border_pines;
#[path = "tests/boundary_basecamp_connections.rs"]
mod boundary_basecamp_connections;
#[path = "tests/boundary_basecamp_story.rs"]
mod boundary_basecamp_story;
#[path = "tests/cave_quality.rs"]
mod cave_quality;
#[path = "tests/city_refinement.rs"]
mod city_refinement;
#[path = "tests/compact_interior_stories.rs"]
mod compact_interior_stories;
#[path = "tests/detroit_lakes.rs"]
mod detroit_lakes;
#[path = "tests/detroit_pier.rs"]
mod detroit_pier;
#[path = "tests/earned_rod_visits.rs"]
mod earned_rod_visits;
#[path = "tests/earned_route_machines.rs"]
mod earned_route_machines;
#[path = "tests/grand_rapids.rs"]
mod grand_rapids;
#[path = "tests/grand_rapids_depot_quay.rs"]
mod grand_rapids_depot_quay;
#[path = "tests/haulage_rock.rs"]
mod haulage_rock;
#[path = "tests/held_picnic.rs"]
mod held_picnic;
#[path = "tests/interior_layouts.rs"]
mod interior_layouts;
#[path = "tests/interior_life.rs"]
mod interior_life;
#[cfg(feature = "voxel-view")]
#[path = "tests/park_effective_native.rs"]
mod park_effective_native;
#[path = "tests/world_city_south.rs"]
mod world_city_south;
#[path = "tests/northstar_fly_handoff.rs"]
mod northstar_fly_handoff;
#[path = "tests/first_hour.rs"]
mod first_hour;

/// Offscreen art only. No movement, conversations, save files or campaign input.
#[test]
#[ignore = "needs CRYSTAL_INTERIOR_PACK and CRYSTAL_OUTINGS_ART"]
fn outings_art() -> anyhow::Result<()> {
    let (_, runtime, _) = interior_life::load();
    let root = runtime.materialize_runtime_files()?;
    if std::env::var_os("CRYSTAL_CABIN_ART").is_some() {
        let mut fixture = interior_life::fixture_at_tile(&root, &runtime, "MnRyansHouse", (5, 3));
        ryans_house::entrance(&mut fixture)?;
        return super::outings::previews::paint(&mut fixture.shell);
    }
    let mut fixture = interior_life::fixture_at_tile(&root, &runtime, "MnMinneapolisCornerHome", (2, 8));
    super::outings::previews::paint(&mut fixture.shell)
}
#[path = "tests/international_falls.rs"]
mod international_falls;
#[path = "tests/international_falls_windbreak.rs"]
mod international_falls_windbreak;
#[path = "tests/iron_range.rs"]
mod iron_range;
#[path = "tests/iron_range_descent.rs"]
mod iron_range_descent;
#[path = "tests/iron_range_story.rs"]
mod iron_range_story;
#[path = "tests/iron_sump.rs"]
mod iron_sump;
#[path = "tests/iron_ventilation.rs"]
mod iron_ventilation;
#[path = "tests/leech_lake.rs"]
mod leech_lake;
#[path = "tests/mille_lacs_park.rs"]
mod mille_lacs_park;
#[path = "tests/mille_lacs_shore.rs"]
mod mille_lacs_shore;
#[path = "tests/minnesota_fishing_rods.rs"]
mod minnesota_fishing_rods;
#[path = "tests/minnesota_gyms.rs"]
mod minnesota_gyms;
#[path = "tests/rescue_routes.rs"]
mod rescue_routes;
#[path = "tests/ice_broadcast.rs"]
mod ice_broadcast;
#[path = "tests/boundary_works.rs"]
mod boundary_works;
#[path = "tests/ice_broadcast_fly.rs"]
mod ice_broadcast_fly;
#[path = "tests/ice_broadcast_crew.rs"]
mod ice_broadcast_crew;
#[path = "tests/minnesota_hm_progression.rs"]
mod minnesota_hm_progression;
#[path = "tests/moorhead.rs"]
mod moorhead;
#[path = "tests/moorhead_press.rs"]
mod moorhead_press;
#[path = "tests/northern_lakes.rs"]
mod northern_lakes;
#[path = "tests/pine_country.rs"]
mod pine_country;
#[path = "tests/prairie_forest_link.rs"]
mod prairie_forest_link;
#[path = "tests/r01_hollows.rs"]
mod r01_hollows;
#[path = "tests/r03_bank_cave.rs"]
mod r03_bank_cave;
#[path = "tests/r05_rockcut.rs"]
mod r05_rockcut;
#[path = "tests/r09_mine.rs"]
mod r09_mine;
#[path = "tests/r10_gallery.rs"]
mod r10_gallery;
#[path = "tests/r12_shelter.rs"]
mod r12_shelter;
#[path = "tests/r13_refuge.rs"]
mod r13_refuge;
#[path = "tests/r17_loop.rs"]
mod r17_loop;
#[path = "tests/r17_tor_cave.rs"]
mod r17_tor_cave;
#[path = "tests/r20_cleft.rs"]
mod r20_cleft;
#[path = "tests/red_river_prairie.rs"]
mod red_river_prairie;
#[path = "tests/route_quality_r08.rs"]
mod route_quality_r08;
#[path = "tests/route_quality_r18.rs"]
mod route_quality_r18;
#[path = "tests/route_quality_r19.rs"]
mod route_quality_r19;
#[path = "tests/shore_gate.rs"]
mod shore_gate;
#[path = "tests/voyageurs_border_loop.rs"]
mod voyageurs_border_loop;
#[path = "tests/voyageurs_ice.rs"]
mod voyageurs_ice;
#[path = "tests/winona_station.rs"]
mod winona_station;
#[path = "tests/winter_sections.rs"]
mod winter_sections;

#[path = "tests/central_lakes.rs"]
mod central_lakes;
#[path = "tests/central_lakes_journey.rs"]
mod central_lakes_journey;
#[path = "tests/driftless.rs"]
mod driftless;
#[path = "tests/headwaters.rs"]
mod headwaters;
#[path = "tests/headwaters_art.rs"]
mod headwaters_art;

#[path = "tests/prairie_farm.rs"]
mod prairie_farm;

#[path = "tests/prairie_farm_journey.rs"]
mod prairie_farm_journey;

#[path = "tests/river_valley.rs"]
mod river_valley;

#[path = "tests/river_valley_journey.rs"]
mod river_valley_journey;

#[path = "tests/twin_cities.rs"]
mod twin_cities;

#[path = "tests/battle_pack_navigation.rs"]
mod battle_pack_navigation;
#[path = "tests/bemidji_city.rs"]
mod bemidji_city;
#[path = "tests/brainerd_city.rs"]
mod brainerd_city;
#[path = "tests/courier_story.rs"]
mod courier_story;
#[path = "tests/duluth_city.rs"]
mod duluth_city;
#[path = "tests/duluth_connections.rs"]
mod duluth_connections;
#[path = "tests/duluth_story.rs"]
mod duluth_story;
#[path = "tests/minneapolis.rs"]
mod minneapolis;
#[path = "tests/northstar_coherence.rs"]
mod northstar_coherence;
#[path = "tests/northstar_dialogue.rs"]
mod northstar_dialogue;
#[path = "tests/northstar_drill_lair.rs"]
mod northstar_drill_lair;
#[path = "tests/northstar_earned_gyms.rs"]
mod northstar_earned_gyms;
#[path = "tests/northstar_field_audio.rs"]
mod northstar_field_audio;
#[path = "tests/northstar_pc_directory.rs"]
mod northstar_pc_directory;
#[path = "tests/northstar_friend.rs"]
mod northstar_friend;
#[path = "tests/northstar_route_budget.rs"]
mod northstar_route_budget;
#[path = "tests/northstar_ice_balance.rs"]
mod northstar_ice_balance;
#[path = "tests/northstar_ice_headquarters.rs"]
mod northstar_ice_headquarters;
#[path = "tests/northstar_ice_lair.rs"]
mod northstar_ice_lair;
#[path = "tests/northstar_iron_workings.rs"]
mod northstar_iron_workings;
#[path = "tests/northstar_rival_arc.rs"]
mod northstar_rival_arc;
#[path = "tests/northstar_story_bridges.rs"]
mod northstar_story_bridges;
#[path = "tests/northstar_story_events.rs"]
mod northstar_story_events;
#[path = "tests/npc_walks.rs"]
mod npc_walks;
#[path = "tests/prairie_grass_rustle.rs"]
mod prairie_grass_rustle;
#[path = "tests/prairie_story.rs"]
mod prairie_story;
#[path = "tests/rochester.rs"]
mod rochester;
#[path = "tests/rochester_care_green.rs"]
mod rochester_care_green;
#[path = "tests/rochester_earned.rs"]
mod rochester_earned;
#[path = "tests/ryans_house.rs"]
mod ryans_house;
#[path = "tests/twin_cities_journey.rs"]
mod twin_cities_journey;
#[path = "tests/winona.rs"]
mod winona;

#[path = "tests/river_bluffs.rs"]
mod river_bluffs;

#[path = "tests/river_bluffs_journey.rs"]
mod river_bluffs_journey;

#[path = "tests/boundary_safari_expansion.rs"]
mod boundary_safari_expansion;
#[path = "tests/boundary_waters.rs"]
mod boundary_waters;
#[path = "tests/cut_gated_routes.rs"]
mod cut_gated_routes;
#[path = "tests/root_beer_lady.rs"]
mod root_beer_lady;
#[path = "tests/safari_expedition.rs"]
mod safari_expedition;

#[path = "tests/bridge_overlay_rendering.rs"]
mod bridge_overlay_rendering;

#[cfg(feature = "voxel-view")]
#[path = "tests/city_exteriors.rs"]
mod city_exteriors;

#[path = "tests/iron_approach_cache.rs"]
mod iron_approach_cache;
#[path = "tests/iron_crosscut.rs"]
mod iron_crosscut;
#[path = "tests/league_cast.rs"]
mod league_cast;
#[path = "tests/minneapolis_citywide_cycling.rs"]
mod minneapolis_citywide_cycling;
#[path = "tests/minnesota_trainers.rs"]
mod minnesota_trainers;
#[path = "tests/original_ranger.rs"]
mod original_ranger;

#[path = "tests/ely_pine_knolls.rs"]
mod ely_pine_knolls;
#[path = "tests/ely_shore_pass.rs"]
mod ely_shore_pass;
#[path = "tests/split_rock_clinic.rs"]
mod split_rock_clinic;
#[path = "tests/staples_station.rs"]
mod staples_station;

#[path = "tests/northstar_ancient_swamp.rs"]
mod northstar_ancient_swamp;

#[path = "tests/legendary_master_ball.rs"]
mod legendary_master_ball;
#[path = "tests/northstar_progression_rewards.rs"]
mod northstar_progression_rewards;
#[path = "tests/northstar_research_share.rs"]
mod northstar_research_share;

#[path = "tests/pokedex_habitats.rs"]
mod pokedex_habitats;

#[path = "tests/minnesota_habitats.rs"]
mod minnesota_habitats;

#[path = "tests/canoe.rs"]
mod canoe;
#[path = "tests/shore_watch_bank_walk.rs"]
mod shore_watch_bank_walk;
#[path = "tests/shore_watch_canoe.rs"]
mod shore_watch_canoe;

#[path = "tests/central_lakes_grass.rs"]
mod central_lakes_grass;

#[path = "tests/verdigrim_scene.rs"]
mod verdigrim_scene;

#[path = "tests/league_entrance_alignment.rs"]
mod league_entrance_alignment;

#[path = "tests/city_note_mimics.rs"]
mod city_note_mimics;

#[path = "tests/boundary_cabin_cast.rs"]
mod boundary_cabin_cast;
#[path = "tests/devils_kettle.rs"]
mod devils_kettle;
#[path = "tests/flarkindle_discovery.rs"]
mod flarkindle_discovery;
#[path = "tests/icemyth_discovery.rs"]
mod icemyth_discovery;
#[path = "tests/kensigard_discovery.rs"]
mod kensigard_discovery;
#[path = "tests/minnesota_field_use.rs"]
mod minnesota_field_use;
#[path = "tests/northwoods_discovery.rs"]
mod northwoods_discovery;
#[path = "tests/pepin_discovery.rs"]
mod pepin_discovery;
#[path = "tests/strandrak_discovery.rs"]
mod strandrak_discovery;

#[path = "tests/minnesota_awarded_rods.rs"]
mod minnesota_awarded_rods;

#[path = "tests/r10_exploration.rs"]
mod r10_exploration;

#[path = "tests/r20_winding.rs"]
mod r20_winding;

#[path = "tests/ice_turns.rs"]
mod ice_turns;

#[path = "tests/iron_pump_gallery.rs"]
mod iron_pump_gallery;

#[path = "tests/game_corner.rs"]
mod game_corner;

#[path = "tests/grand_rapids_riverfront.rs"]
mod grand_rapids_riverfront;
#[path = "tests/gunflint_spring_shelter.rs"]
mod gunflint_spring_shelter;
#[path = "tests/iron_drill_core.rs"]
mod iron_drill_core;

#[path = "tests/r19_detroit_gate.rs"]
mod r19_detroit_gate;

include!("tests/northstar_title.rs");
include!("tests/northstar_name.rs");

#[path = "tests/minnesota_daycares.rs"]
mod minnesota_daycares;

#[path = "tests/dialogue_public_roads.rs"]
mod dialogue_public_roads;

#[path = "tests/r05_wooded_terraces.rs"]
mod r05_wooded_terraces;

#[path = "tests/r06_pine_fork.rs"]
mod r06_pine_fork;

#[path = "tests/minnesota_ambient_dialogue.rs"]
mod minnesota_ambient_dialogue;

#[path = "tests/northstar_driftless_passage.rs"]
mod northstar_driftless_passage;

#[path = "tests/cinematic_optional.rs"]
mod cinematic_optional;
#[path = "tests/watershed_watch.rs"]
mod watershed_watch;

#[path = "tests/champion_field_expedition.rs"]
mod champion_field_expedition;

#[path = "tests/postgame_atomic_prizes.rs"]
mod postgame_atomic_prizes;

#[path = "tests/cinematic_north.rs"]
mod cinematic_north;

#[path = "tests/cinematic_late.rs"]
mod cinematic_late;

#[path = "tests/quality_optional_towns.rs"]
mod quality_optional_towns;

#[path = "tests/world_quests_north.rs"]
mod world_quests_north;

#[path = "tests/route19_forest_study.rs"]
mod route19_forest_study;

#[path = "tests/world_city_north.rs"]
mod world_city_north;

#[path = "tests/route_graph_gates.rs"]
mod route_graph_gates;

#[path = "tests/route13_boulder_walk.rs"]
mod route13_boulder_walk;

#[path = "tests/route6_pool_lure.rs"]
mod route6_pool_lure;

#[path = "tests/route17_pine_cache.rs"]
mod route17_pine_cache;

#[path = "tests/mille_seam.rs"]
mod mille_seam;

#[path = "tests/tile_usage_ledger.rs"]
mod tile_usage_ledger;
