//! Inspect the installed maps and the native pickup path without a player save.
use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::northstar::berries::Berry;
use crystal_core::random::ReplayDivider;
use crystal_core::state::GameState;
use crystal_core::systems::field_items::{FieldItemPickupOutcome, pickup_script_field_item};

use crate::CrystalRuntime;

#[test]
#[ignore = "requires the external Minnesota game pack in CRYSTAL_BATTLES_PACK"]
fn every_route_has_several_independent_daily_harvests() -> Result<()> {
    let file = std::env::var_os("CRYSTAL_BATTLES_PACK").context("CRYSTAL_BATTLES_PACK")?;
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(file)?;
    let root = AssetRoot::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    let data = runtime.data();
    let mut identities = BTreeSet::new();
    let mut varieties = BTreeSet::new();
    for route in 1..=20 {
        let prefix = format!("MnR{route:02}C");
        let mut count = 0;
        for (name, room) in data.maps.iter().filter(|(id, _)| id.starts_with(&prefix)) {
            for tree in room
                .objects
                .iter()
                .filter(|o| o.script.starts_with("MnPick_"))
            {
                count += 1;
                let id = tree.object_identifier.as_deref().context("tree identity")?;
                assert!(identities.insert(id), "shared daily flag on {name}");
                assert_eq!(tree.event_flag, "-1");
                let pickup = data.script_field_pickup(name, &tree.script, 0)?;
                assert_eq!(pickup.fruit_tree_id.as_deref(), Some(id));
                let item = data.fruit_trees.0[id].as_str();
                assert!(Berry::from_item(item).is_some());
                varieties.insert(item);
            }
        }
        assert!(count >= 6, "Route {route} has only {count} working sites");
    }
    assert_eq!(varieties.len(), Berry::ALL.len());

    let pick = |state: &mut GameState, label: &str| {
        let script = data
            .script_field_pickup("MnR01C00R00", label, 0)
            .expect("roadside tree");
        pickup_script_field_item(state, &data.items, &data.fruit_trees, script.clone())
            .expect("native fruit script")
    };
    let mut state = GameState::default();
    state.kenji_break_timer = 2;
    let first = "MnPick_R01C00R00_53_25";
    let next = "MnPick_R01C00R00_51_28";
    for (script, position) in [(first, (49, 19)), (next, (56, 16))] {
        let tree = data.maps["MnR01C00R00"]
            .objects
            .iter()
            .find(|tree| tree.script == script)
            .context("missing relocated tree")?;
        assert_eq!((tree.x, tree.y), position);
    }
    assert!(matches!(
        pick(&mut state, first),
        FieldItemPickupOutcome::Collected { .. }
    ));
    let retired = "FRUITTREE_MN_R01C00R00_12_13_COLLECTED";
    state.flags.event_flags.insert(retired.into(), true);
    data.restore_route_berry_landing(&mut state)?;
    assert!(!state.flags.event_flags.contains_key(retired));
    assert!(matches!(
        pick(&mut state, first),
        FieldItemPickupOutcome::AlreadyCollected { .. }
    ));
    assert!(matches!(
        pick(&mut state, next),
        FieldItemPickupOutcome::Collected { .. }
    ));
    assert_eq!(state.bag.items["MN_THIMBLEBERRY"], 2);
    assert_eq!(state.bag.items["MN_HASKAP"], 2);
    state
        .apply_daily_reset(&mut ReplayDivider::new([]))
        .expect("daily reset");
    assert!(matches!(
        pick(&mut state, first),
        FieldItemPickupOutcome::Collected { .. }
    ));
    assert_eq!(state.bag.items["MN_THIMBLEBERRY"], 4);

    let haskap = &data.items["MN_HASKAP"];
    state.bag.items.insert("MN_HASKAP".into(), 98);
    assert!(matches!(
        pick(&mut state, next),
        FieldItemPickupOutcome::Collected { quantity: 1, .. }
    ));
    assert!(matches!(pick(&mut state, next), FieldItemPickupOutcome::BagFull { .. }));
    assert!(state.bag.remove_item(haskap, 2).expect("make space"));
    assert!(matches!(
        pick(&mut state, next),
        FieldItemPickupOutcome::Collected { quantity: 1, .. }
    ));
    assert_eq!(state.bag.quantity(haskap), 98);
    assert!(matches!(pick(&mut state, next), FieldItemPickupOutcome::AlreadyCollected { .. }));
    Ok(())
}
