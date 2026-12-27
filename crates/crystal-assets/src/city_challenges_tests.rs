use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_core::battle::start::TrainerBattleStartStatus;
use crystal_core::models::Dv;
use crystal_core::state::{BattleMemory, GameState};
use crystal_core::systems::script_control::{ScriptControlAction, resolve_script_control_command};
use crystal_core::systems::script_text::apply_script_text_command;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldInteractionTarget;

use super::{CLUB, DAIRY, FAIR, RING, invitation};
use crate::{
    RuntimeMapTrainerInteractionOutcome, RuntimeMutationCommand, RuntimePendingYesNoResolutionCommand,
    read_verified_compiled_game_pack,
};

/// The one explicitly Surf-gated city trainer has a native two-tile island
/// landing, not a fabricated dry shore. Establish the legal field-move
/// capability at the mainland bank reached from the existing town entrance;
/// then actually run native movement across the water and dismount.
fn leech_island_dry_approaches(
    pack: &crate::CompiledGamePack,
    mainland: &BTreeSet<[u16; 2]>,
    exits: &[[u16; 2]],
) -> Result<BTreeSet<[u16; 2]>> {
    use crystal_core::models::LearnedMove;
    use crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS;
    use crystal_core::world::movement::{
        MovementMode, StepOptions, StepOutcome, attempt_step_with_occupied_tiles,
    };
    const LAKE: &str = "MnLeechLake";
    let data = &pack.data;
    let room = &data.maps[LAKE];
    let bank = TilePosition::new(31, 29);
    let landing = TilePosition::new(46, 30);
    assert!(
        mainland.contains(&[31, 29]),
        "Surf bank must be reachable from a real town entry"
    );
    assert!(
        !mainland.contains(&[46, 30]) && !mainland.contains(&[52, 30]),
        "island trainer must remain inaccessible without Surf"
    );
    let mut session = data.overworld_session(LAKE, bank, 0)?;
    session.player.facing = Direction::Right;
    let mut state = GameState::reset_wram_for_new_game();
    let mut swimmer = data.create_pokemon("VOYAGEAR", 60, Dv::default())?;
    assert!(
        swimmer
            .species
            .tmhm_learnset
            .iter()
            .any(|name| name == "SURF")
    );
    swimmer.moves = vec![LearnedMove {
        name: "SURF".into(),
        current_pp: data.moves["SURF"].pp,
        pp_ups: 0,
    }];
    assert!(state.storage.party.add_pokemon(swimmer));
    state.sync_party_from_storage();
    let rule = &data.field_moves.surf.badge;
    assert_eq!(rule.region, "johto");
    let mut denied = session.player.clone();
    assert!(
        data.apply_surf_field_move(
            &state,
            &state.storage,
            &session.map,
            &session.tileset,
            &mut denied,
            0,
        )
        .is_err(),
        "island field move requires the actual badge"
    );
    assert_eq!(denied.tile, bank);
    assert_eq!(denied.mode, MovementMode::Normal);
    // Declared isolated earned-badge checkpoint, not a campaign or a
    // relaxation of the production field-move prerequisite.
    state.badges.johto[rule.index] = true;
    state
        .flags
        .set_engine_flag(BADGE_ENGINE_FLAGS[rule.index], true)?;
    let launched = data.apply_surf_field_move(
        &state,
        &state.storage,
        &session.map,
        &session.tileset,
        &mut session.player,
        0,
    )?;
    assert_eq!(launched.to_tile, TilePosition::new(32, 29));
    assert_eq!(session.player.tile, launched.to_tile);
    assert_eq!(session.player.mode, MovementMode::Surf);
    let occupied = session.occupied_tiles_checked()?;
    let options = StepOptions {
        force_step_after_turn: true,
        ..Default::default()
    };
    // The same actual bank/dock as the dedicated Leech island input fixture:
    // reach the western open-water landing, avoiding every active object.
    let steps = (33..=45)
        .map(|x| (Direction::Right, TilePosition::new(x, 29)))
        .chain([
            (Direction::Down, TilePosition::new(45, 30)),
            (Direction::Right, landing),
        ]);
    for (direction, to) in steps {
        let outcome = attempt_step_with_occupied_tiles(
            &mut session.player,
            direction,
            &session.map,
            &session.tileset,
            options,
            &occupied,
        );
        assert!(
            matches!(outcome, StepOutcome::Moved { to: actual, .. } if actual == to),
            "native Surf crossing blocked at {to:?}: {outcome:?}"
        );
        assert_eq!(session.player.tile, to);
        assert_eq!(
            session.player.mode,
            if to == landing {
                MovementMode::Normal
            } else {
                MovementMode::Surf
            }
        );
    }
    // Only after the actual dismount do we search ordinary walking tiles;
    // no free mount or water-to-land teleport is granted to the other cast.
    let reached =
        crate::northstar_cave_geometry::resting_tiles_avoiding(pack, room, [46, 30], false, exits)?;
    assert!(
        reached.contains(&[52, 30]),
        "native island trainer approach must be reachable on foot"
    );
    Ok(reached)
}
#[test]
#[ignore = "requires the Headwaters pack in CRYSTAL_FAIR_TEST_PACK"]
fn city_consent_and_fair_lanes() -> Result<()> {
    let mut pack = read_verified_compiled_game_pack(std::env::var("CRYSTAL_FAIR_TEST_PACK")?)?;
    let data = &mut pack.data;
    let unchanged = [
        "MnStPaulGym",
        "MnMinneapolisGym",
        "MnIceCargoBasement",
        "MnMississippiConfluenceC01R00",
    ]
    .map(|map| (map, data.maps[map].objects.clone()));
    const PARK: &str = "MnR04C00R00";
    let park_before = data.maps[PARK].objects.clone();
    let park_events_before = data.maps[PARK].map_event_section_commands.clone();
    let josie = data.maps["MnDuluth"].scripted_trainer_battles.clone();
    data.materialize_minnesota_talk()?;
    data.materialize_st_paul_fair_gate()?;
    for (map, actors) in unchanged {
        assert_eq!(actors, data.maps[map].objects, "{map}");
    }
    assert_eq!(josie, data.maps["MnDuluth"].scripted_trainer_battles);
    // River Park is intentionally augmented by rose_walk during talk
    // materialization. Preserve its original slots/events, and allow only
    // the four authored garden visitors to be appended.
    let park = &data.maps[PARK];
    assert!(park.objects.starts_with(&park_before), "River Park original actors changed");
    assert!(park.map_event_section_commands.starts_with(&park_events_before),
        "River Park original event rows changed");
    let expected_visitors = [
        ("MN_R04_T03", "LIN", 14, 20, "UP", [14, 19]),
        ("MN_R04_T04", "BEA", 8, 15, "LEFT", [7, 15]),
        ("MN_R04_T05", "ROY", 35, 11, "UP", [35, 10]),
        ("MN_R04_T06", "NELS", 40, 16, "DOWN", [40, 17]),
    ];
    let expected_new: Vec<_> = expected_visitors.iter()
        .filter(|(id, ..)| !park_before.iter().any(|actor| actor.script == *id))
        .map(|(id, ..)| *id)
        .collect();
    assert_eq!(park.objects[park_before.len()..].iter().map(|actor| actor.script.as_str())
        .collect::<Vec<_>>(), expected_new);

    // A static native movement graph, not a campaign run: the actual
    // garden challenge approaches must be reachable without Surf.
    let mut reachable = crate::northstar_cave_geometry::resting_tiles(
        &pack, &pack.data.maps[PARK], [0, 18], false)?;
    reachable.extend(crate::northstar_cave_geometry::resting_tiles(
        &pack, &pack.data.maps[PARK], [55, 18], false)?);
    let data = &pack.data;
    let park = &data.maps[PARK];
    for (id, name, x, y, direction, approach) in expected_visitors {
        let actor = park.objects.iter().find(|actor| actor.script == id).context(id)?;
        assert_eq!(park.objects.iter().filter(|actor| actor.script == id).count(), 1);
        assert_eq!((actor.x, actor.y, actor.radius), (x, y, 2), "{id}");
        assert_eq!(actor.object_type, "OBJECTTYPE_TRAINER");
        assert_eq!(actor.object_identifier.as_deref(), Some(id));
        assert_eq!(actor.sightline_direction_override.as_deref(), Some(direction));
        let row = park.map_event_section_commands.iter().find(|row| {
            row.command == "object_event" && row.args.get(11).is_some_and(|script| script == id)
        }).context(id)?;
        assert_eq!(row.args[9], "OBJECTTYPE_TRAINER");
        assert_eq!(row.args[10], "2");
        let request = &park.trainer_scripts[id];
        let flag = format!("EVENT_MN_R04_TRAINER_{}", &id[id.len() - 2..]);
        assert_eq!(request.trainer_id, id);
        assert_eq!(request.event_flag, flag);
        assert_eq!(data.trainers.get(id).context(id)?.name, name);
        assert!(reachable.contains(&approach), "{id} unreachable from Route 4 entrances");
        let mut visitor_state = GameState::reset_wram_for_new_game();
        // Isolate this visitor's ray from other still-present trainers.
        for (other, request) in &park.trainer_scripts {
            if other != id {
                visitor_state.flags.set_event_flag(&request.event_flag, true)?;
            }
        }
        let lead = data.create_pokemon("BIRCHIT", 12, Dv::default())?;
        assert!(visitor_state.storage.party.add_pokemon(lead));
        visitor_state.sync_party_from_storage();
        let session = data.overworld_session(PARK,
            TilePosition::new(approach[0] as i16, approach[1] as i16), 0)?;
        let sight = data.check_trainer_sight_after_step(&visitor_state, &session)?;
        assert_eq!(sight.as_ref().map(|hit| hit.script.as_str()), Some(id), "{id}");
        let result = data.resolve_map_trainer_interaction(
            &mut visitor_state, PARK, PARK, id, 0, false)?;
        let RuntimeMapTrainerInteractionOutcome::BattleStarted(
            TrainerBattleStartStatus::Started(battle),
        ) = result else {
            anyhow::bail!("garden visitor battle failed: {id}");
        };
        assert_eq!(battle.trainer_id, id);
        assert_eq!(battle.event_flag, flag);
    }
    let state = GameState::reset_wram_for_new_game();
    for (map, x, y, expected) in [
        ("MnStPaul", 20, 29, None),
        ("MnStPaul", 70, 61, None),
        ("MnStPaulFairBreederBarn", 9, 8, None),
        ("MnStPaulAnglerHouse", 8, 7, None),
        ("MnDuluth", 30, 75, None),
        ("MnDuluthMaritimeCoop3F", 7, 5, None),
        ("MnR04C00R00", 18, 18, Some("MN_R04_T01")),
        ("MnMississippiConfluenceC01R00", 13, 4, Some("MN_RIVER_CONFLUENCE_FISHER")),
    ] {
        let session = data.overworld_session(map, TilePosition::new(x, y), 0)?;
        let sight = data.check_trainer_sight_after_step(&state, &session)?;
        assert_eq!(sight.as_ref().map(|hit| hit.script.as_str()), expected, "{map}");
    }
    let ids = BTreeSet::new();
    let mut greetings = BTreeSet::new();
    for (map, count) in [
        ("MnStPaul", 2),
        ("MnStPaulFairBreederBarn", 1),
        ("MnStPaulEastWorkshop", 1),
        ("MnStPaulLowertownExchange3F", 1),
        ("MnStPaulSummitExhibitionClub", 1),
        ("MnStPaulAnglerHouse", 1),
        ("MnStPaulWestsideArena", 1),
        ("MnMinneapolis", 18),
        ("MnDuluth", 3),
        ("MnDuluthQuarryPractice", 1),
        ("MnDuluthTrainingAnnex", 1),
        ("MnDuluthMaritimeCoop3F", 2),
        ("MnDuluthBoatClub1F", 1),
        ("MnGrandRapids", 1),
        ("MnInternationalFalls", 1),
        ("MnLeechLake", 2),
        (CLUB, 4),
    ] {
        let room = &data.maps[map];
        assert_eq!(room.trainer_scripts.len(), count);
        // Seed the static movement graph only with actual incoming compiled
        // warp destinations (not arbitrary floor squares). For interiors this
        // includes the safe stair arrival, never a shelf beneath the trainer.
        let constant = room.attributes.map_constant.as_deref();
        let incoming_to_room = |w: &crystal_core::map::WarpEvent| {
            w.target_map == map
                || constant == Some(w.target_map.as_str())
                || constant == Some(w.target_map_constant.as_str())
        };
        let mut entrances = BTreeSet::new();
        for (source_id, source) in &data.maps {
            if source_id == map { continue; }
            for w in source.events.warps.iter().filter(|w| incoming_to_room(w)) {
                if let Some(arrival) = room.events.warps.iter()
                    .find(|a| i16::try_from(a.index).ok() == Some(w.target_warp_id))
                {
                    let tile = TilePosition::new(arrival.x.try_into()?, arrival.y.try_into()?);
                    if data.overworld_session(map, tile, 0).is_ok() {
                        entrances.insert([arrival.x, arrival.y]);
                    }
                }
            }
        }
        assert!(!entrances.is_empty(), "{map}: no walkable native incoming warp");
        // Do not walk across another exit's trigger as though it were floor
        // on the local map. Safe self anchors are not exit triggers.
        let exits: Vec<_> = room.events.warps.iter()
            .filter(|w| !incoming_to_room(w))
            .map(|w| [w.x, w.y])
            .collect();
        let mut reachable = BTreeSet::new();
        for entry in entrances {
            if !reachable.contains(&entry) {
                reachable.extend(crate::northstar_cave_geometry::resting_tiles_avoiding(
                    &pack, room, entry, false, &exits,
                )?);
            }
        }
        let island = if map == "MnLeechLake" {
            Some(leech_island_dry_approaches(&pack, &reachable, &exits)?)
        } else {
            None
        };
        for (id, request) in &room.trainer_scripts {
            let naturalist = map == "MnLeechLake" && id == "MN_EXTRA_LEECH_ISLAND_NATURALIST";
            let accessible = if naturalist {
                island.as_ref().context("proved native island landing")?
            } else {
                &reachable
            };
            let (index, actor) = room.objects.iter().enumerate()
                .find(|(_, o)| &o.script == id).context("trainer object")?;
            assert_eq!(actor.radius, 0);
            let row = room.map_event_section_commands.iter().find(|row| {
                row.command == "object_event" && row.args.get(11) == Some(id)
            }).context("town trainer event row")?;
            assert_eq!(row.args[10], "0", "{id}");
            let tile = TilePosition::new(actor.x.try_into()?, actor.y.try_into()?);
            // Test the real facing interaction from a reachable walking tile,
            // including a legal native shop-counter interaction if needed.
            // No synthetic object event or assumed approach direction.
            let mut approach = None;
            for (outward, facing) in [
                (Direction::Down, Direction::Up),
                (Direction::Up, Direction::Down),
                (Direction::Left, Direction::Right),
                (Direction::Right, Direction::Left),
            ] {
                let mut player_tile = tile;
                for _ in 0..2 {
                    player_tile = player_tile.moved(outward);
                    let (Ok(x), Ok(y)) = (u16::try_from(player_tile.x), u16::try_from(player_tile.y)) else { continue };
                    if !accessible.contains(&[x, y])
                        || (naturalist && [x, y] != [52, 30])
                        || room.objects.iter().any(|o| (o.x, o.y) == (x, y))
                    {
                        continue;
                    }
                    let Ok(mut session) = data.overworld_session(map, player_tile, 0) else { continue; };
                    session.player.facing = facing;
                    let Some(hit) = session.check_interaction_checked(1)? else { continue; };
                    if hit.script == *id && hit.target_tile == tile
                        && matches!(&hit.target, OverworldInteractionTarget::Object {
                            object_index, object_identifier, object_type,
                        } if usize::from(*object_index) == index + 1
                           && object_identifier == &actor.object_identifier
                           && object_type == &actor.object_type)
                    {
                        approach = Some((session, hit));
                        break;
                    }
                }
                if approach.is_some() { break; }
            }
            let (mut session, hit) = approach
                .with_context(|| format!("{map}/{id}: no reachable native trainer interaction at {tile:?}"))?;
            let mut state = GameState::reset_wram_for_new_game();
            if id == super::COACH {
                let needs_pair = data.resolve_overworld_interaction_dispatch(&state, &hit)?
                    .context("coach requires two partners")?;
                assert_eq!(needs_pair.script, super::PAIR);
                for species in ["BIRCHIT", "PINIT"] {
                    let partner = data.create_pokemon(species, 12, Dv::default())?;
                    assert!(state.storage.party.add_pokemon(partner));
                }
                state.sync_party_from_storage();
            }
            let ask = data.resolve_overworld_interaction_dispatch(&state, &hit)?
                .context("trainer conversation")?.script;
            assert_eq!(ask, invitation(id));
            let label = room.scripts[&ask][2]["args"][0].as_str().context("greeting")?;
            // Compare the displayed words across all rooms, ignoring script
            // labels, capitalization and the placement of line/page breaks.
            let words = room.script_text_bodies[label]
                .commands
                .iter()
                .flat_map(|command| &command.args)
                .flat_map(|arg| arg.trim_matches('"').split_ascii_whitespace())
                .map(str::to_ascii_lowercase)
                .collect::<Vec<_>>();
            assert!(!words.is_empty() && greetings.insert(words), "{map}/{id}");
            let prompt = room.script_text_commands.iter().find(|cmd| {
                cmd.source_script == ask && cmd.command == "yesorno"
            }).context("battle question")?;
            let branch = room.script_control_commands.iter().find(|cmd| {
                cmd.source_script == ask && cmd.command == "iffalse"
            }).context("decline branch")?;
            for accepted in [false, true] {
                apply_script_text_command(&mut state, prompt.clone(), &ids)?;
                data.apply_runtime_mutation_command(
                    &mut state, &mut session,
                    RuntimeMutationCommand::ResolvePendingYesNo(
                        RuntimePendingYesNoResolutionCommand { accepted },
                    ),
                    &ids, &ids, &ids,
                )?;
                let action = resolve_script_control_command(&state, branch.clone(), &BTreeMap::new())?;
                if accepted {
                    assert!(matches!(action, ScriptControlAction::Continue { .. }));
                    let target = room.script_control_commands.iter()
                        .find(|cmd| cmd.source_script == ask && cmd.command == "sjump")
                        .and_then(|cmd| cmd.resolved_target_script.as_deref())
                        .context("accepted trainer target")?;
                    assert_eq!(target, id);
                    if matches!(map, "MnStPaul" | "MnStPaulFairBreederBarn") {
                        let mut accepted = state.clone();
                        let lead = data.create_pokemon("BIRCHIT", 12, Dv::default())?;
                        assert!(accepted.storage.party.add_pokemon(lead));
                        accepted.sync_party_from_storage();
                        // Town consent must lead to the exact same native
                        // battle as the original trainer-table request. The
                        // effective lineup may be revised by authored battle
                        // quality/local ecology, without mutating its stored
                        // trainer record.
                        let stored = data.trainers.get(id).context("street team")?.clone();
                        let direct = data.trainer_battle_start(
                            &accepted, data.scripted_trainer_battle_request(map, id, 0)?,
                        )?;
                        let TrainerBattleStartStatus::Started(expected) = direct else {
                            anyhow::bail!("native original trainer request failed for {id}");
                        };
                        let result = data.resolve_map_trainer_interaction(
                            &mut accepted, map, map, target, 0, false,
                        )?;
                        let RuntimeMapTrainerInteractionOutcome::BattleStarted(
                            TrainerBattleStartStatus::Started(battle),
                        ) = result else {
                            anyhow::bail!("no accepted battle for {id}");
                        };
                        assert_eq!(battle.trainer_id, *id);
                        assert_eq!(battle.event_flag, request.event_flag);
                        // Exact full battle equality: all party slots,
                        // species/levels/moves/stats, AI, reward and callback,
                        // not merely the same trainer ID.
                        assert_eq!(battle, expected, "{map}/{id}: consent changed native battle");
                        assert_eq!(data.trainers.get(id), Some(&stored), "{id}: stored trainer changed");
                        data.validate_saved_trainer_enemy_party_for_player(
                            &stored, &battle.enemy_party, &battle.enemy_pokemon, target,
                            &accepted.storage.party,
                        ).with_context(|| format!("validate complete native town team {map}/{id}"))?;
                    }
                } else {
                    let ScriptControlAction::Jump { target_script, .. } = action else {
                        anyhow::bail!("decline fell through to battle");
                    };
                    assert_eq!(room.scripts[&target_script], serde_json::json!([
                        {"command":"closetext","args":[]}, {"command":"end","args":[]}
                    ]));
                    assert!(matches!(state.battle, BattleMemory::Inactive));
                    assert!(!state.flags.is_event_flag_set(&request.event_flag)?);
                }
            }
            state.flags.set_event_flag(&request.event_flag, true)?;
            let repeat = data.resolve_overworld_interaction_dispatch(&state, &hit)?
                .context("post-battle conversation")?;
            assert_eq!(repeat.script, *id);
            assert!(matches!(
                data.resolve_map_trainer_interaction(&mut state, map, map, id, 0, true)?,
                RuntimeMapTrainerInteractionOutcome::AlreadyDefeated { callback }
                    if callback == request.callback
            ));
        }
    }

    assert_eq!(greetings.len(), 42);
    let sight = |x, y| -> Result<Option<String>> {
        let session = data.overworld_session(FAIR, TilePosition::new(x, y), 0)?;
        Ok(data.check_trainer_sight_after_step(&state, &session)?.map(|hit| hit.script))
    };
    for y in 64..=69 {
        for x in 92..=93 {
            assert!(sight(x, y)?.is_none(), "unsafe Fair arrival at {x},{y}");
        }
    }
    for y in 62..=69 {
        assert_eq!(sight(89, y)?.as_deref(), Some(DAIRY));
    }
    for x in 90..=92 {
        assert_eq!(sight(x, 60)?.as_deref(), Some(RING));
    }
    // In actual play ordinary Minnesota trainers turn and get an eight
    // tile minimum. The plaza posts must remain fixed despite the actor
    // facing state changing. Prove the former failure square and the
    // intended battle lane on the very same loaded session.
    for (id, direction, radius) in [(DAIRY, "DOWN", 8), (RING, "LEFT", 4)] {
        let actor = data.maps[FAIR].objects.iter().find(|o| o.script == id).context(id)?;
        assert_eq!(actor.radius, radius);
        assert_eq!(actor.sightline_direction_override.as_deref(), Some(direction));
    }
    let mut gate = data.overworld_session(FAIR, TilePosition::new(93, 68), 0)?;
    gate.object_facings.insert(RING.into(), Direction::Down);
    assert!(data.check_trainer_sight_after_step(&state, &gate)?.is_none());
    let mut intended = data.overworld_session(FAIR, TilePosition::new(91, 60), 0)?;
    intended.object_facings.insert(RING.into(), Direction::Down);
    assert_eq!(data.check_trainer_sight_after_step(&state, &intended)?.as_ref().map(|hit| hit.script.as_str()), Some(RING));
    let mut beaten = state;
    for id in [DAIRY, RING] {
        beaten.flags.set_event_flag(&data.maps[FAIR].trainer_scripts[id].event_flag, true)?;
    }
    for tile in [TilePosition::new(89, 64), TilePosition::new(90, 60)] {
        let session = data.overworld_session(FAIR, tile, 0)?;
        assert!(data.check_trainer_sight_after_step(&beaten, &session)?.is_none());
    }
    Ok(())
}
