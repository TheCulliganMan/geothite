use std::path::Path;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, GameDataSet};
use crystal_core::battle::capture::{
    NORTHSTAR_BALLS, SPECIALTY_BALLS, compute_hp_adjusted_catch_rate,
};
use crystal_core::models::Dv;
use crystal_core::random::ReplayDivider;
use crystal_core::state::BattleMemory;
use crystal_core::systems::shop;

use super::{minimal_capture_rules, runtime_ball_item};
use crate::{CrystalRuntime, northstar_balls};

#[test]
fn northstar_balls_extend_only_minnesota_ball_counters_once() -> Result<()> {
    let mut data = GameDataSet {
        capture_rules: minimal_capture_rules(),
        ..GameDataSet::default()
    };
    data.items
        .insert("POKE_BALL".into(), runtime_ball_item("POKE_BALL"));
    data.marts
        .0
        .insert("MART_MN_WINONA".into(), vec!["POKE_BALL".into()]);
    data.marts
        .0
        .insert("MART_AZALEA".into(), vec!["POKE_BALL".into()]);
    data.marts
        .0
        .insert("MART_MN_FOOD".into(), vec!["FRESH_WATER".into()]);
    let original = data.clone();
    northstar_balls::apply(&mut data);
    assert_eq!(data, original);

    data.story_event_script_constants
        .global
        .insert("MN_DEX_MEMBER_BIRCHIT".into(), 1);
    northstar_balls::apply(&mut data);
    assert_eq!(
        data.marts.0["MART_MN_WINONA"],
        ["POKE_BALL", "FROST_BALL", "MARSH_BALL", "STORM_BALL"]
    );
    assert_eq!(data.marts.0["MART_AZALEA"], ["POKE_BALL"]);
    assert_eq!(data.marts.0["MART_MN_FOOD"], ["FRESH_WATER"]);
    for (id, types) in NORTHSTAR_BALLS {
        let item = data.capture_ball_item(id)?;
        assert_eq!(item.name, id.replace('_', " "));
        assert!(item.name.len() < 12);
        assert_eq!(
            item.description,
            format!("3x catch rate for\n{}", types.join(" or "))
        );
        assert!(item.description.lines().all(|line| line.len() <= 18));
        assert_eq!(item.price, 1_000);
        let rule = &data.capture_rules.ball_rules[id];
        assert_eq!(
            (rule.multiplier_numerator, rule.multiplier_denominator),
            (3, 1)
        );
    }
    let installed = data.clone();
    northstar_balls::apply(&mut data);
    assert_eq!(data, installed);
    Ok(())
}

#[test]
fn later_balls_use_existing_counters_and_leave_their_first_slots_alone() -> Result<()> {
    let mut data = GameDataSet {
        capture_rules: minimal_capture_rules(),
        ..GameDataSet::default()
    };
    data.story_event_script_constants
        .global
        .insert("MN_DEX_MEMBER_BIRCHIT".into(), 1);
    for id in ["POKE_BALL", "LURE_BALL"] {
        let mut ball = runtime_ball_item(id);
        ball.battle_capture_ball = Some(true);
        data.items.insert(id.into(), ball);
    }
    let rule = data.capture_rules.ball_rules["POKE_BALL"].clone();
    data.capture_rules
        .ball_rules
        .insert("LURE_BALL".into(), rule);
    data.items.get_mut("LURE_BALL").expect("fishing ball").price = 0;
    for (counter, existing) in [
        ("MART_MN_WINONA", "POKE_BALL"),
        ("MART_MN_ROCHESTER", "POKE_BALL"),
        ("MART_MN_CEDAR_TACKLE", "LURE_BALL"),
        ("MART_MN_FALLS_CAFE", "FRESH_WATER"),
        ("MART_AZALEA", "POKE_BALL"),
    ] {
        data.marts.0.insert(counter.into(), vec![existing.into()]);
    }
    northstar_balls::stock_outfitters(&mut data);
    let marts = &data.marts.0;
    assert_eq!(marts.len(), 5);
    assert_eq!(
        marts["MART_MN_WINONA"],
        ["POKE_BALL", "LURE_BALL", "NET_BALL"]
    );
    assert_eq!(
        marts["MART_MN_ROCHESTER"],
        ["POKE_BALL", "QUICK_BALL", "REPEAT_BALL"]
    );
    assert_eq!(
        marts["MART_MN_CEDAR_TACKLE"],
        ["LURE_BALL", "NET_BALL", "DIVE_BALL"]
    );
    assert_eq!(marts["MART_MN_FALLS_CAFE"], ["FRESH_WATER"]);
    assert_eq!(marts["MART_AZALEA"], ["POKE_BALL"]);
    assert!(data.items["LURE_BALL"].price > 0);
    for ball in SPECIALTY_BALLS {
        let item = data.capture_ball_item(ball.id)?;
        assert!(item.battle_capture_ball == Some(true) && item.battle_usable && item.consumable);
        assert_eq!(item.price, 1_000);
        assert!(item.description.lines().all(|line| line.len() <= 18));
        let rule = &data.capture_rules.ball_rules[ball.id];
        assert_eq!(
            (rule.multiplier_numerator, rule.multiplier_denominator),
            ball.max_bonus
        );
    }
    let installed = data.clone();
    northstar_balls::stock_outfitters(&mut data);
    assert_eq!(data, installed);
    Ok(())
}

#[test]
#[ignore = "requires an external First Light Minnesota pack in MN_BALL_TEST_PACK"]
fn northstar_balls_bought_in_winona_are_saved_and_consumed_on_throw() -> Result<()> {
    let path = std::env::var_os("MN_BALL_TEST_PACK").context("MN_BALL_TEST_PACK")?;
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let pack_identity = loaded.pack_identity()?;
    let save_identity = loaded.save_modpack_identity()?;
    let root = AssetRoot::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    assert_eq!(runtime.pack_identity(), &pack_identity);
    assert_eq!(runtime.modpack(), &save_identity);
    let data = runtime.data();
    let mart = "MnWinonaMart";
    let clerk = data.maps[mart]
        .script_shop_commands
        .iter()
        .find(|command| command.mart_id == "MART_MN_WINONA")
        .context("Winona Mart clerk")?;
    let route = "MnR17C00R02";
    let grass = data.wild_encounters[route]
        .grass
        .as_ref()
        .context("route grass")?;
    // Use an initialized bag, including the pack's TM/HM slot count, so
    // validation covers the same inventory shape as a restored save.
    let fixture =
        runtime.start_overworld_session_at_runtime_tile(&root, "MnWinonaStation", 6, 11)?;
    for (id, species) in [
        ("FROST_BALL", "FLURRIT"),
        ("MARSH_BALL", "PITCHWICK"),
        ("STORM_BALL", "OWLETCH"),
    ] {
        let mut state = fixture.state().clone();
        let counter = data.open_script_shop(
            &mut state,
            mart,
            mart,
            &clerk.source_script,
            clerk.command_index,
        )?;
        assert!(counter.inventory.iter().any(|entry| entry == id));
        let item = data.capture_ball_item(id)?;
        assert_eq!(item.battle_capture_ball, Some(true));
        assert!(item.battle_usable && item.consumable && !item.field_usable);
        state.money = 999;
        assert!(!data.buy_shop_item(&mut state, id, 1)?.success);
        assert_eq!(state.money, 999);
        assert_eq!(state.bag.quantity(item), 0);
        state.money = 2_000;
        assert!(data.buy_shop_item(&mut state, id, 2)?.success);
        assert_eq!(state.money, 0);
        shop::close_active_shop(&mut state)?;
        state.bag = serde_json::from_slice(&serde_json::to_vec(&state.bag)?)?;
        data.validate_saved_bag_references(&state.bag)?;
        assert_eq!(state.bag.balls.get(id), Some(&2));

        let slot = grass
            .day
            .iter()
            .find(|slot| slot.species == species)
            .context("day encounter")?;
        let enemy = data.create_pokemon(species, slot.level, Dv::default())?;
        let expected_rate = compute_hp_adjusted_catch_rate(
            enemy.species.catch_rate.saturating_mul(3),
            enemy.hp,
            enemy.max_hp,
        );
        state.storage.party.pokemon[0] = Some(data.create_pokemon("BIRCHIT", 30, Dv::default())?);
        state.sync_party_from_storage();
        state.battle = BattleMemory::Wild {
            roaming_slot: None,
            battle_type: "BATTLETYPE_NORMAL".into(),
            battle_music: "MUSIC_MN_TALL_GRASS".into(),
            map_name: route.into(),
            enemy_pokemon: enemy.clone(),
            enemy_party: vec![enemy],
        };
        state.battle_active_party_index = Some(0);
        state.battle_active_enemy_party_index = Some(0);
        let mut divider = ReplayDivider::new([0; 256]);
        let outcome =
            data.throw_ball_at_active_battle_with_divider(&mut state, id, &mut divider)?;
        assert_eq!(outcome.ball_id.as_deref(), Some(id));
        assert_eq!(outcome.final_catch_rate, expected_rate);
        assert_eq!(state.bag.balls.get(id), Some(&1));
    }
    Ok(())
}
