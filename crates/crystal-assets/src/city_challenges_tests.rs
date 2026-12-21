use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_core::state::{BattleMemory, GameState};
use crystal_core::systems::script_control::{ScriptControlAction, resolve_script_control_command};
use crystal_core::systems::script_text::apply_script_text_command;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};

use super::{CITY, CLUB, DAIRY, FAIR, RING, invitation};
use crate::{RuntimeMutationCommand, RuntimePendingYesNoResolutionCommand, read_verified_compiled_game_pack};

#[test]
#[ignore = "requires the Headwaters pack in CRYSTAL_FAIR_TEST_PACK"]
fn city_consent_and_fair_lanes() -> Result<()> {
    let pack = read_verified_compiled_game_pack(std::env::var("CRYSTAL_FAIR_TEST_PACK")?)?;
    let mut data = pack.data;
    let gym = data.maps["MnMinneapolisGym"].clone();
    data.materialize_city_challenges()?;
    assert_eq!(gym, data.maps["MnMinneapolisGym"]);
    let ids = BTreeSet::new();
    for (map, count) in [(CITY, 18), (CLUB, 4)] {
        let room = &data.maps[map];
        assert_eq!(room.trainer_scripts.len(), count);
        for (id, request) in &room.trainer_scripts {
            let (index, actor) = room.objects.iter().enumerate()
                .find(|(_, o)| &o.script == id).context("trainer object")?;
            assert_eq!(actor.radius, 0);
            let tile = TilePosition::new(actor.x.try_into()?, actor.y.try_into()?);
            let hit = OverworldInteraction {
                map_name: map.into(),
                player_tile: tile.moved(Direction::Down),
                facing: Direction::Up,
                target_tile: tile,
                script: id.clone(),
                target: OverworldInteractionTarget::Object {
                    object_index: (index + 1).try_into()?,
                    object_identifier: actor.object_identifier.clone(),
                    object_type: actor.object_type.clone(),
                },
            };
            let mut state = GameState::reset_wram_for_new_game();
            if id == super::COACH {
                let needs_pair = data.resolve_overworld_interaction_dispatch(&state, &hit)?
                    .context("coach requires two partners")?;
                assert_eq!(needs_pair.script, super::PAIR);
                for species in ["BIRCHIT", "PINIT"] {
                    let partner = data.create_pokemon(species, 12, crystal_core::models::Dv::default())?;
                    assert!(state.storage.party.add_pokemon(partner));
                }
                state.sync_party_from_storage();
            }
            let ask = data.resolve_overworld_interaction_dispatch(&state, &hit)?
                .context("trainer conversation")?.script;
            assert_eq!(ask, invitation(id));
            let prompt = room.script_text_commands.iter().find(|cmd| {
                cmd.source_script == ask && cmd.command == "yesorno"
            }).context("battle question")?;
            let branch = room.script_control_commands.iter().find(|cmd| {
                cmd.source_script == ask && cmd.command == "iffalse"
            }).context("decline branch")?;
            let mut session = data.overworld_session(map, tile, 0)?;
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
                    assert!(room.script_control_commands.iter().any(|cmd| {
                        cmd.source_script == ask && cmd.command == "sjump"
                            && cmd.resolved_target_script.as_deref() == Some(id.as_str())
                    }));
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
            assert_ne!(data.resolve_overworld_interaction_dispatch(&state, &hit)?
                .context("post-battle conversation")?.script, ask);
        }
    }

    let state = GameState::reset_wram_for_new_game();
    let sight = |x, y| -> Result<Option<String>> {
        let session = data.overworld_session(FAIR, TilePosition::new(x, y), 0)?;
        Ok(data.check_trainer_sight_after_step(&state, &session)?.map(|hit| hit.script))
    };
    for y in [64, 65] {
        for x in 90..=95 {
            assert!(sight(x, y)?.is_none(), "unsafe Fair arrival at {x},{y}");
        }
    }
    for y in 62..=69 {
        assert_eq!(sight(89, y)?.as_deref(), Some(DAIRY));
    }
    for x in 90..=92 {
        assert_eq!(sight(x, 60)?.as_deref(), Some(RING));
    }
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
