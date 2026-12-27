//! Small native optional-route checkpoint, not a campaign playthrough.
use super::super::mark_runtime_snapshot_dirty;
use super::interior_life::fixture;
use super::northstar_ice_lair::{event, page, path};
use super::winona::{finish, load, press};
use anyhow::{Context, Result};
use crystal_assets::{RuntimeMapTrainerInteractionOutcome, route19_forest_study as q};
use crystal_core::{battle::start::TrainerBattleStartStatus, models::Dv,
    input::GameButton::{A, Left, Right, Up}, state::GameState};

#[test]
#[ignore = "requires integrated external Minnesota pack; local route checkpoint only"]
fn route19_forest_study_native_optional_ranger_and_existing_tm() -> Result<()> {
    let (root, runtime) = load();
    const MAP: &str = "MnR19C00R01";
    let data = runtime.data();
    let room = &data.maps[MAP];
    let ranger = room.objects.iter().find(|o| o.script == q::RANGER).context("forest Ranger")?;
    assert_eq!((ranger.x, ranger.y, ranger.radius), (50, 6, 2));
    assert_eq!(ranger.sightline_direction_override.as_deref(), Some("LEFT"));
    assert!(room.events.warps.iter().any(|w| (w.x,w.y) == (25,9)),
        "preserve native Detroit gate");
    assert_eq!(room.trainer_scripts[q::RANGER].event_flag, q::WON);

    let mut route = fixture(&root, &runtime, MAP, (25,5));
    // Main trunk is still short and directly reaches the gate approach.
    // The exploration branch has a real long detour from that same trunk.
    let gate = path(&mut route, &runtime, (25,7)).context("gate approach")?;
    assert_eq!(gate.len(), 2);
    let scout = path(&mut route, &runtime, (32,5)).context("field scout approach")?;
    let ranger_path = path(&mut route, &runtime, (49,6)).context("ranger approach")?;
    let cache_path = path(&mut route, &runtime, (38,7)).context("mushroom approach")?;
    assert!(scout.len() >= 7 && ranger_path.len() >= 24 && cache_path.len() >= 13);
    let mut guide = fixture(&root, &runtime, MAP, (32,5));
    press(&mut guide, Up);
    assert_eq!(guide.shell.shell.current_overworld_interaction_checked()?.context("native scout interaction")?.script, q::SCOUT);
    press(&mut guide, A);
    page(&mut guide, "MnR19ScoutText");
    finish(&mut guide);

    // Exact table battle: legal local species and real native defeat flag.
    // This fixture proves the battle starts without playing the full fight.
    let mut state = GameState::reset_wram_for_new_game();
    assert!(state.storage.party.add_pokemon(data.create_pokemon("BIRCHIT",30,Dv::default())?));
    state.sync_party_from_storage();
    let outcome = data.resolve_map_trainer_interaction(&mut state, MAP, MAP, q::RANGER, 0, false)?;
    let RuntimeMapTrainerInteractionOutcome::BattleStarted(TrainerBattleStartStatus::Started(battle)) = outcome
        else { anyhow::bail!("native ranger battle did not start"); };
    assert_eq!(battle.trainer_id, q::RANGER);
    assert_eq!(battle.event_flag, q::WON);
    assert_eq!(battle.enemy_party.iter().map(|p| p.species.id.as_str()).collect::<Vec<_>>(),
        ["CROWSCARE", "STEMBOLT", "PENDULOP"]);
    // A separate explicit victorious checkpoint checks the native callback
    // rather than forging the actual outcome of the preceding battle.
    let mut won = fixture(&root, &runtime, MAP, (49,6));
    won.shell.shell.session_mut().state_mut().flags.set_event_flag(q::WON, true)?;
    mark_runtime_snapshot_dirty(&mut won.shell);
    press(&mut won, Right);
    assert_eq!(won.shell.shell.current_overworld_interaction_checked()?.context("native ranger after")?.script, q::RANGER);
    press(&mut won, A);
    page(&mut won, "MnR19TovaTrailText");
    finish(&mut won);
    assert!(!event(&won, q::CACHE_FLAG), "trainer cannot grant or consume the hidden TM");

    // The historic TM is still collected by its physical mushroom event.
    let mut hidden = fixture(&root, &runtime, MAP, (38,7));
    let item = &data.items["TM_CURSE"];
    let before = hidden.shell.shell.session().state().bag.quantity(item);
    press(&mut hidden, Left);
    assert_eq!(hidden.shell.shell.current_overworld_interaction_checked()?.context("native hidden mushroom")?.script, q::CACHE);
    press(&mut hidden, A);
    finish(&mut hidden);
    assert!(event(&hidden, q::CACHE_FLAG));
    assert_eq!(hidden.shell.shell.session().state().bag.quantity(item), before+1);
    press(&mut hidden, A);
    finish(&mut hidden);
    assert_eq!(hidden.shell.shell.session().state().bag.quantity(item), before+1);
    Ok(())
}
