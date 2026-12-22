//! Isolated trainer-table encounters using the external Minnesota pack.

use std::env;

use anyhow::{Context, Result};
use crystal_core::battle::double_trainers;
use crystal_core::battle::doubles::{DoubleBattle, DoubleTarget};
use crystal_core::battle::turn::{BattleAction, BattleSide};
use crystal_core::models::Dv;
use crystal_core::random::ReplayDivider;
use crystal_core::state::GameState;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::{OverworldInteraction, OverworldInteractionTarget};

use crate::northstar_regional_roster::RegionalRoster;
use crate::{DoubleBattleInput, DoubleBattleUpdate};

const CLUB: &str = "MnMinneapolisBattleClub";
const COACH: &str = "MN_MP_CLUB_COACH_INEZ";

fn field(state: &GameState) -> &DoubleBattle {
    state
        .script_runtime
        .active_battle_combat
        .as_ref()
        .and_then(|combat| combat.doubles.as_deref())
        .expect("trainer-table double battle")
}

#[test]
#[ignore = "requires CRYSTAL_LAKECOUNTRY_PACK"]
fn coach_inez_accepts_two_targets_and_spends_pp_only_after_both_commands() -> Result<()> {
    use DoubleBattleInput::{Back, Choose, NextTarget, PreviousTarget};
    use DoubleBattleUpdate::{Commands, Resolved, Target};

    let pack = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKECOUNTRY_PACK")?)?;
    let data = pack.data();
    let mut state = GameState::reset_wram_for_new_game();
    let mut slots = [0; 2];
    for (index, species) in ["BANKWING", "RILLBOW"].into_iter().enumerate() {
        let mut mon = data.create_pokemon(species, 21, Dv::default())?;
        mon.original_trainer_id = state.player_id;
        slots[index] = mon
            .moves
            .iter()
            .position(|m| m.name == "QUICK_ATTACK")
            .context("both players should act before the coach")?;
        assert!(state.storage.party.add_pokemon(mon));
    }
    state.sync_party_from_storage();
    data.start_scripted_trainer_battle(&mut state, CLUB, CLUB, COACH, 0)?;
    let original = state.clone();
    assert!(state.battle_switch_party_indices().next().is_none());
    let mut divider = ReplayDivider::new((0..=255).cycle().take(4096));
    let mut press = |state: &mut GameState, input| -> Result<DoubleBattleUpdate> {
        let (next, update) = data.stage_double_battle_input(state, input, &mut divider)?;
        *state = next;
        Ok(update)
    };
    let [first, second] = slots.map(|slot| Choose(BattleAction::Move { slot }));

    assert_eq!(press(&mut state, first.clone())?, Target);
    assert_eq!(
        field(&state).target_cursor.map(|c| (c.move_slot, c.target)),
        Some((slots[0], DoubleTarget::Opponent))
    );
    press(&mut state, PreviousTarget)?;
    assert_eq!(
        field(&state).target_cursor.map(|c| c.target),
        Some(DoubleTarget::Partner)
    );
    press(&mut state, Back)?;
    assert_eq!(state, original, "cancel targeting");
    for cancel in [true, false] {
        assert_eq!(press(&mut state, first.clone())?, Target);
        assert_eq!(press(&mut state, NextTarget)?, Target);
        assert_eq!(
            field(&state).target_cursor.map(|c| c.target),
            Some(DoubleTarget::OtherOpponent)
        );
        assert_eq!(press(&mut state, first.clone())?, Commands);
        assert_eq!(state.battle_active_party_index, Some(1));
        assert_eq!(state.storage.party, original.storage.party);
        assert_eq!(state.random_state, original.random_state);
        if cancel {
            assert_eq!(press(&mut state, Back)?, Commands);
            assert_eq!(state, original, "undo the first partner's command");
        }
    }
    assert_eq!(press(&mut state, second.clone())?, Target);
    assert_eq!(
        field(&state).target_cursor.map(|c| (c.move_slot, c.target)),
        Some((slots[1], DoubleTarget::Opponent))
    );
    let Resolved { narration, .. } = press(&mut state, second)? else {
        anyhow::bail!("the second confirmation must resolve the round");
    };
    assert!(!narration.is_empty());
    assert!(divider.consumed() > 0);
    assert!(field(&state).queued.is_none());
    assert!(field(&state).target_cursor.is_none());
    let combat = state
        .script_runtime
        .active_battle_combat
        .as_ref()
        .context("round")?;
    assert!(combat.enemy.hp < combat.enemy.max_hp);
    let partner = combat.partner(BattleSide::Enemy).context("second target")?;
    assert!(partner.hp < partner.max_hp);
    for (index, slot) in slots.into_iter().enumerate() {
        let before = original.storage.party.pokemon[index]
            .as_ref()
            .context("before")?;
        let after = state.storage.party.pokemon[index]
            .as_ref()
            .context("after")?;
        assert_eq!(
            after.moves[slot].current_pp + 1,
            before.moves[slot].current_pp
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_LAKECOUNTRY_PACK"]
fn coach_inez_one_potion_cannot_pay_for_both_commands() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKECOUNTRY_PACK")?)?;
    let data = pack.data();
    let mut state = GameState::reset_wram_for_new_game();
    for species in ["BANKWING", "RILLBOW"] {
        let mut mon = data.create_pokemon(species, 21, Dv::default())?;
        mon.hp -= 5;
        assert!(state.storage.party.add_pokemon(mon));
    }
    state.sync_party_from_storage();
    let potion = &data.items["POTION"];
    assert!(state.bag.add_item(potion, 1).expect("space for a potion"));
    data.start_scripted_trainer_battle(&mut state, CLUB, CLUB, COACH, 0)?;
    let mut divider = ReplayDivider::new([]);
    let heal = |party_index| {
        DoubleBattleInput::Choose(BattleAction::PartyItem {
            item_id: "POTION".into(),
            party_index,
            move_slot: None,
        })
    };
    let (queued, update) = data.stage_double_battle_input(&state, heal(1), &mut divider)?;
    assert_eq!(update, DoubleBattleUpdate::Commands);
    assert_eq!(queued.bag.quantity(potion), 1);
    let (refused, update) = data.stage_double_battle_input(&queued, heal(0), &mut divider)?;
    assert!(matches!(update, DoubleBattleUpdate::ItemRefused { .. }));
    assert_eq!(refused, queued);
    let (cancelled, _) =
        data.stage_double_battle_input(&refused, DoubleBattleInput::Back, &mut divider)?;
    assert_eq!(cancelled, state);
    assert_eq!(divider.consumed(), 0);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_LAKECOUNTRY_PACK"]
fn double_rematches_need_two_healthy_partners_and_keep_regional_teams() -> Result<()> {
    let base = crate::read_verified_compiled_game_pack(env::var("CRYSTAL_LAKECOUNTRY_PACK")?)?;
    let mut pack = super::build_trainer_rematches_modpack(&base)?;
    pack.data.minnesota_trainer_scaling = true;
    pack.data.materialize_minnesota_talk()?;
    let data = pack.data();
    let roster = RegionalRoster::current()?;
    let mut count = 0;
    for room in data.maps.values() {
        for request in room.trainer_scripts.values() {
            if !double_trainers::is_double_trainer(&request.trainer_class, &request.trainer_id) {
                continue;
            }
            count += 1;
            let trainer = data
                .trainers
                .get(&request.trainer_id)
                .context("double trainer")?;
            let scaled = data.rematch_trainer_at_ace(trainer, 100)?;
            assert!(trainer.party.len() >= 2);
            assert_eq!(scaled.party.len(), trainer.party.len());
            for member in trainer.party.iter().chain(&scaled.party) {
                assert!(
                    roster.allowed.contains(&member.species),
                    "{}",
                    member.species
                );
            }
        }
    }
    assert_eq!(count, 8);

    let room = data.map_module(CLUB)?;
    let (index, coach) = room
        .objects
        .iter()
        .enumerate()
        .find(|(_, actor)| actor.script == COACH)
        .context("Inez's trainer object")?;
    let tile = TilePosition::new(coach.x.try_into()?, coach.y.try_into()?);
    let interaction = OverworldInteraction {
        map_name: CLUB.into(),
        player_tile: tile.moved(Direction::Down),
        facing: Direction::Up,
        target_tile: tile,
        script: coach.script.clone(),
        target: OverworldInteractionTarget::Object {
            object_index: index.try_into()?,
            object_identifier: coach.object_identifier.clone(),
            object_type: coach.object_type.clone(),
        },
    };
    let mut state = GameState::reset_wram_for_new_game();
    state
        .flags
        .set_event_flag(&room.trainer_scripts[COACH].event_flag, true)?;
    state.storage.party.pokemon[0] = Some(data.create_pokemon("KINDLIT", 50, Dv::default())?);
    let mut other = data.create_pokemon("BIRCHIT", 50, Dv::default())?;
    for (egg, hp) in [(true, other.hp), (false, 0), (false, other.hp)] {
        other.is_egg = egg;
        other.hp = hp;
        state.storage.party.pokemon[1] = Some(other.clone());
        state.sync_party_from_storage();
        let dispatch = data
            .resolve_overworld_interaction_dispatch(&state, &interaction)?
            .context("coach conversation")?;
        if egg || hp == 0 {
            assert_eq!(dispatch.script, COACH);
            continue;
        }
        let ask = &room.scripts[&dispatch.script];
        assert_eq!(ask[2]["args"][0], "MnInezExpert");
        assert_eq!(ask[3]["command"], "yesorno");
        let target = ask[6]["args"][0].as_str().context("accepted rematch")?;
        assert_eq!(target, super::talk_script_label(CLUB, COACH, COACH));
        let wrapper = &room.scripts[target];
        let script = wrapper[1]["args"][0].as_str().context("rematch script")?;
        data.start_scripted_trainer_battle(&mut state, CLUB, CLUB, script, 7)?;
        assert!(state.is_double_battle());
    }
    Ok(())
}
