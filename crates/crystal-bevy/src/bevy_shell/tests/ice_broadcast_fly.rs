//! Isolated clinic exits register visits. The two flights use the earned
//! machine, native party actions, destination list and landing scripts.
use anyhow::Result;
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton::{A, Down, Start};
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::{
    PartyAction, PartyFieldMove, RuntimeBadgeRegion, StartMenuOption, VisibleShellController,
    active_fly_destinations, mark_runtime_snapshot_dirty, visible_party_actions,
    visible_start_menu_options,
};
use super::northstar_ice_lair::{event, save};
use super::winona::{at, finish, press};
use super::{interior_life, minneapolis, minnesota_hm_progression, r10_gallery};

const NORTH: &str = "ENGINE_FLYPOINT_MN_GRAND_MARAIS";
const SOUTH: &str = "ENGINE_FLYPOINT_MN_ST_PAUL";
const ALERT: &str = "EVENT_MN_RADIO_ICE_ALERT";
const CLEAR: &str = "EVENT_MN_RADIO_ICE_CLEAR";

fn visit(
    root: &AssetRoot,
    r: &CrystalRuntime,
    prior: VisibleShellController,
    clinic: &str,
    flag: &str,
) -> Result<VisibleShellController> {
    let mut c = interior_life::fixture(root, r, clinic, (3, 6));
    // Only the checkpoint location changes. Neither town flag is assigned
    // by the fixture. Its outdoor NEWMAP callback must earn the visit.
    let before = prior.shell.shell.session().state();
    let state = c.shell.shell.session_mut().state_mut();
    state.flags.clone_from(&before.flags);
    state.badges.clone_from(&before.badges);
    state.bag.clone_from(&before.bag);
    state.storage.party.clone_from(&before.storage.party);
    state.sync_party_from_storage();
    assert!(!state.flags.is_engine_flag_set(flag)?);
    mark_runtime_snapshot_dirty(&mut c.shell);
    interior_life::walk(&mut c, r, (3, 7));
    finish(&mut c);
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .flags
            .is_engine_flag_set(flag)?
    );
    assert!(!event(&c, ALERT));
    Ok(c)
}

fn fly(
    mut c: VisibleShellController,
    flag: &str,
    map: &str,
    tile: (i16, i16),
    label: &str,
    alarm: bool,
) -> Result<VisibleShellController> {
    press(&mut c, Start);
    for _ in 0..16 {
        let s = c.snapshot()?;
        let index = c
            .shell
            .start_menu_cursor
            .as_ref()
            .expect("Start")
            .option_index;
        if visible_start_menu_options(&c.shell, &s)[index] == StartMenuOption::Pokemon {
            break;
        }
        press(&mut c, Down);
    }
    press(&mut c, A);
    press(&mut c, A);
    for _ in 0..16 {
        let s = c.snapshot()?;
        let index = c
            .shell
            .party_action_cursor
            .as_ref()
            .expect("Loobit")
            .option_index;
        let actions = visible_party_actions(&s, &c.shell).expect("party actions");
        if actions[index] == PartyAction::FieldMove(PartyFieldMove::Fly) {
            break;
        }
        press(&mut c, Down);
    }
    press(&mut c, A);
    for _ in 0..32 {
        let s = c.snapshot()?;
        let options = active_fly_destinations(&s, &c.shell.shell).expect("visited towns");
        let selected = c.shell.fly_cursor.as_ref().expect("Fly").option_index;
        if options[selected].flypoint_flag == flag {
            break;
        }
        press(&mut c, Down);
    }
    let s = c.snapshot()?;
    let options = active_fly_destinations(&s, &c.shell.shell).expect("destination list");
    let selected = c
        .shell
        .fly_cursor
        .as_ref()
        .expect("selected flight")
        .option_index;
    assert_eq!(options[selected].flypoint_flag, flag);
    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", &format!("fly-{label}-map"))?;
    press(&mut c, A);
    assert!(c.shell.visible_fly_animation.is_some());
    let mut heard = false;
    for _ in 0..256 {
        c.wait_frames(16)?;
        let s = c.snapshot()?;
        if s.ui.text_window_open {
            if s.ui.text.as_ref().is_some_and(|text| {
                matches!(
                    text.label.as_str(),
                    "MnRadioAlarmText" | "MnN2LateMaraisAlarmText"
                )
            }) {
                assert!(alarm, "unexpected repeat alarm on {label}");
                if !heard {
                    c.wait_frames(128)?;
                    c = minneapolis::capture(c, "CRYSTAL_RADIO_ART", "fly-alarm")?;
                }
                heard = true;
            }
            press(&mut c, A);
        } else if s.overworld.map_name == map
            && c.shell.visible_fly_animation.is_none()
            && !c.has_pending_script_work()
        {
            break;
        }
    }
    assert!(c.shell.visible_fly_animation.is_none() && !c.has_pending_script_work());
    at(&mut c, map, tile);
    assert_eq!(heard, alarm, "{label} arrival");
    assert!(event(&c, ALERT) && !event(&c, CLEAR));
    eprintln!("Fly landed {map} {tile:?}, {flag}, alarm={heard}");
    minneapolis::capture(c, "CRYSTAL_RADIO_ART", &format!("fly-{label}"))
}

#[test]
#[ignore = "requires Basin and isolated event saves"]
fn ice_broadcast_fly_wind_badge_visits_round_trip_and_single_alarm() -> Result<()> {
    let (root, r, _) = interior_life::load();
    let guide = r.data().maps["MnStCloud"]
        .objects
        .iter()
        .find(|o| o.script == "MN_ST_CLOUD_DEPOT_GUIDEFieldHM")
        .expect("St. Cloud Fly guide");
    let target = (guide.x as i16, guide.y as i16);
    let mut c = interior_life::fixture(&root, &r, "MnStCloud", (target.0, target.1 + 1));
    let bird = r.data().create_pokemon("LOOBIT", 23, Dv::default())?;
    assert!(bird.species.tmhm_learnset.iter().any(|m| m == "FLY"));
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(bird));
    state.sync_party_from_storage();
    for index in 0..4 {
        c.shell
            .shell
            .award_badge(RuntimeBadgeRegion::Johto, index)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let hm = &r.data().items["HM_FLY"];
    let denied = minnesota_hm_progression::talk(&mut c, target);
    assert!(denied.contains("WIND") && denied.contains("BADGE"));
    assert_eq!(c.shell.shell.session().state().bag.quantity(hm), 0);
    c.shell.shell.award_badge(RuntimeBadgeRegion::Johto, 4)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    minnesota_hm_progression::talk(&mut c, target);
    assert_eq!(c.shell.shell.session().state().bag.quantity(hm), 1);
    minnesota_hm_progression::talk(&mut c, target);
    let state = c.shell.shell.session_mut().state_mut();
    r.data()
        .use_bag_tmhm_on_party_pokemon(state, "HM_FLY", 0, Some(0))?;
    assert_eq!(state.bag.quantity(hm), 1);
    mark_runtime_snapshot_dirty(&mut c.shell);
    r10_gallery::settle(&mut c, "Wind Badge Fly lesson");
    assert!(
        c.snapshot()?.party.slots[0]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == "FLY")
    );

    // An early northern visit unlocks travel without triggering the radio.
    c = visit(&root, &r, c, "MnGrandMaraisPokecenter", NORTH)?;
    at(&mut c, "MnGrandMarais", (15, 10));
    c = visit(&root, &r, c, "MnStPaulPokecenter1F", SOUTH)?;
    at(&mut c, "MnStPaul", (13, 42));
    for index in 5..7 {
        c.shell
            .shell
            .award_badge(RuntimeBadgeRegion::Johto, index)?;
    }
    let state = c.shell.shell.session_mut().state_mut();
    state
        .flags
        .set_event_flag("EVENT_MN_LIGHTHOUSE_SIGNAL", true)?;
    assert!(state.flags.is_engine_flag_set(NORTH)? && state.flags.is_engine_flag_set(SOUTH)?);
    mark_runtime_snapshot_dirty(&mut c.shell);
    assert!(!event(&c, ALERT));
    c = fly(c, NORTH, "MnGrandMarais", (6, 8), "marais", true)?;
    c = save(&mut c, &root, &r, "radio-fly-north");
    c = fly(c, SOUTH, "MnStPaul", (6, 48), "st-paul", false)?;
    c = save(&mut c, &root, &r, "radio-fly-south");
    c = fly(c, NORTH, "MnGrandMarais", (6, 8), "return", false)?;
    assert_eq!(c.shell.shell.session().state().bag.quantity(hm), 1);
    Ok(())
}
