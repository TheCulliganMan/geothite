//! Independent checkpoint fixtures, never a full campaign traversal.
use super::north_shore_story::choice;
use super::{controller, finish, interact, load, press};
use crystal_core::input::GameButton;
use serde_json::json;

#[test]
#[ignore = "requires published Minnesota compiled pack"]
fn route_pacing_aid_is_native() {
    let (root, r, _) = load();
    let target = "MnR07C00R01";
    // Direct isolated fresh entry: one HP team, decline then accept field aid.
    let mut c = controller(
        &root,
        &r,
        &json!({"id":"MnR07C00R01","arrival_core":[15,30],"slot":5}),
        true,
    );
    for yes in [false, true] {
        interact(&mut c, &r, (14, 30));
        choice(&mut c, yes);
        finish(&mut c);
        let p = c.snapshot().expect("field aid result").party.slots[0]
            .pokemon
            .clone();
        assert_eq!(p.hp, if yes { p.max_hp } else { 1 });
        assert_eq!(
            c.snapshot().expect("aid stays on map").overworld.map_name,
            target
        );
    }
}

#[path = "../../guide_geometry.rs"]
mod geometry;

/// Dump the exact same directed movement and sight samples the public Guide
/// uses, restricted to numbered routes. No saves or game time are advanced.
#[test]
#[ignore = "requires CRYSTAL_GYM_TEST_PACK and NORTHSTAR_PACING_METADATA"]
fn route_pacing_native_geometry_receipt() -> anyhow::Result<()> {
    let (_, r, _) = load();
    let path = std::path::PathBuf::from(std::env::var("NORTHSTAR_PACING_METADATA")?);
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(
        repo.join("web-client/explorer/manifest.json"),
    )?)?;
    // The checked-in golden is the 2603 native Guide grid/actor receipt,
    // not the regressed candidate. Keep all 53 original route sections and
    // every old trainer's full sight area, not merely its displayed range.
    use sha2::{Digest, Sha256};
    let golden: serde_json::Value = serde_json::from_slice(&std::fs::read(
        repo.join("planning/minnesota/routes/2026122603-pressure-baseline.json"),
    )?)?;
    let mut rows = std::collections::BTreeMap::new();
    for view in manifest["maps"].as_array().expect("Guide views") {
        let id = view["id"].as_str().expect("Guide view");
        if !id
            .strip_prefix("route-")
            .is_some_and(|s| s.parse::<u8>().is_ok())
        {
            continue;
        }
        for section in view["sections"].as_array().expect("sections") {
            let name = section["map"].as_str().expect("native map");
            let map = &r.data().maps[name];
            let sampled = geometry::room(r.data(), name)?;
            let actors: Vec<_> = map.objects.iter().map(|o| {
                let trainer = map.trainer_scripts.get(&o.script);
                json!({"script":o.script,"x":o.x,"y":o.y,"kind":o.object_type,
                       "radius":o.radius,"flag":o.event_flag,"trainer":trainer.map(|t|&t.trainer_id),
                       "defeatFlag":trainer.map(|t|&t.event_flag)})
            }).collect();
            assert_eq!(actors.len(), sampled["actors"].as_array().unwrap().len());
            let old = &golden[name];
            assert!(old.is_object(), "missing original pressure receipt {name}");
            let encoded = sampled["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r.as_str().unwrap())
                .collect::<String>();
            let hash = format!("{:x}", Sha256::digest(encoded.as_bytes()));
            assert_eq!(
                old["rowsSha256"], hash,
                "collision/directional lane changed on {name}"
            );
            let mut trainers = Vec::new();
            for (o, a) in map
                .objects
                .iter()
                .zip(sampled["actors"].as_array().unwrap())
            {
                if o.object_type != "OBJECTTYPE_TRAINER" {
                    continue;
                }
                let mut ray: Vec<[i16; 2]> = serde_json::from_value(a["sight"].clone())?;
                ray.sort();
                trainers.push(json!({"script":o.script,"x":o.x,"y":o.y,"range":o.radius,
                    "movement":o.spritemovedata,"override":o.sightline_direction_override,"sight":ray}));
            }
            trainers.sort_by(|a, b| a["script"].as_str().cmp(&b["script"].as_str()));
            assert_eq!(
                old["trainers"],
                json!(trainers),
                "original trainer pressure changed on {name}"
            );
            let record = json!({"view":id,"x":section["x"],"y":section["y"],
                "map":name,"geometry":sampled,"objects":actors,
                "warps":map.events.warps,"coordEvents":map.events.coord_events});
            assert!(rows.insert(name.to_owned(), record).is_none());
        }
    }
    assert_eq!(
        rows.len(),
        golden.as_object().unwrap().len(),
        "all original numbered sections retained"
    );
    let receipt = json!({"packContent":r.pack_identity().content_hash,
                         "maps":rows});
    std::fs::write(path, serde_json::to_vec(&receipt)?)?;
    Ok(())
}

#[test]
#[ignore = "requires published Minnesota compiled pack"]
fn route_pacing_original_bridge_trainer_starts_unavoidable_battle() {
    let (root, r, _) = load();
    let mut c = controller(
        &root,
        &r,
        &json!({"id":"MnR07C00R00","arrival_core":[43,37],"slot":6}),
        false,
    );
    // The northern bridge mouth, not A-button interaction. Movement into the
    // original required sightline must open the original trainer encounter.
    for _ in 0..8 {
        press(&mut c, GameButton::Right);
        if c.snapshot().expect("bridge challenge").ui.text.is_some()
            || c.snapshot().expect("native battle").battle.is_some()
        {
            break;
        }
    }
    for _ in 0..96 {
        let s = c.snapshot().expect("bridge challenge");
        if let Some(battle) = s.battle {
            assert!(
                matches!(battle.kind, crystal_runtime::RuntimeBattleKind::Trainer {ref trainer_id,..} if trainer_id=="MN_R07_T10")
            );
            return;
        }
        press(&mut c, GameButton::A);
    }
    panic!("original bridge sightline did not start the native trainer challenge");
}

#[test]
#[ignore = "requires published Minnesota compiled pack"]
fn route_complexity_ridge_landing_only_migrates_new_tree_footprints() -> anyhow::Result<()> {
    use crystal_core::state::{GameState, OverworldMemory};
    use crystal_core::world::{
        collision::{PlayerTraversalState, can_enter_tile},
        map::{Direction, TilePosition},
        movement::MovementMode,
    };
    let (_, runtime, _) = load();
    let data = runtime.data();
    for (id, x, y) in [("MnR08C00R00", 44, 37), ("MnR10C00R00", 30, 20)] {
        let original = TilePosition::new(x, y);
        let mut state = GameState::reset_wram_for_new_game();
        state.overworld = OverworldMemory::Active {
            map_name: id.into(),
            tile: original,
            facing: Direction::Up,
            mode: MovementMode::Normal,
        };
        data.restore_route_complexity_ridge_landing(&mut state);
        let (_, landing, facing, _) = state.overworld.snapshot_identity().unwrap();
        assert_ne!(landing, original);
        assert_eq!(facing, Direction::Up);
        assert!(original.x.abs_diff(landing.x) + original.y.abs_diff(landing.y) <= 8);
        let session = data.overworld_session(id, landing, state.frame_counter)?;
        assert!(can_enter_tile(
            &session.map,
            &session.tileset,
            landing,
            Direction::Up,
            PlayerTraversalState::Walk,
        ));
        // Idempotent on the next Continue, and does not destroy a legitimate
        // saved position after an old footprint was repaired.
        data.restore_route_complexity_ridge_landing(&mut state);
        assert_eq!(state.overworld.snapshot_identity().unwrap().1, landing);
    }
    Ok(())
}
