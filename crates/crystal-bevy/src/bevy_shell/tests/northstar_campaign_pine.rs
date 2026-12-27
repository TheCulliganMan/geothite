//! Continue the boosted party through Pine and the independent Itasca report.
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture::indoor_walk;
use super::super::brainerd_city::ranger_approach;
use super::super::native_city_ports::city_port;
use super::super::northstar_earned_gyms;
use super::super::rochester_earned::try_battle;
use super::super::winona::{at, continue_in_place, finish, load, press, travel};
use super::itasca_story::{
    acknowledge_marker, acknowledge_report, from_bemidji, marker, refusal,
    to_bemidji as from_itasca,
};
use super::leech_shore::{from_brainerd, to_bemidji};
use super::northstar_campaign_lake::lake;
use super::northstar_campaign_review::boost;
use super::{VisibleShellController, event, interact, learn_gym_cut_replacing, prune_hedge};

const CITY: &str = "MnBemidji";
const CLINIC: &str = "MnBemidjiPokecenter1F";
const GYM: &str = "MnBemidjiGym";
const PARK: &str = "MnLakeItasca";
const WON: &str = "EVENT_MN_GYM_7_DEFEATED";
const READING: &str = "EVENT_MN_HEADWATERS_READING";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
fn cinematic(r: &CrystalRuntime) -> bool {
    r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_ITASCA_WITNESSED")
}

fn later(c: &VisibleShellController) {
    for flag in [
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_MINE_INSTRUMENT_RECOVERED",
        "EVENT_MN_DEPOT_CLEARED",
        "EVENT_MN_LIGHTHOUSE_SIGNAL",
        "EVENT_MN_SURVEY_RESTORED",
    ] {
        assert!(!event(c, flag), "the headwaters cannot supply {flag}");
    }
}

fn arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_PINE_SAVE") else {
        return lake();
    };
    let (root, r) = load();
    let mut c =
        VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
            .expect("actual same-pack Lake or Pine checkpoint");
    c.set_runtime_journal_enabled(false);
    let won = event(&c, WON);
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, true, won, false]
    );
    match c
        .snapshot()
        .expect("actual northern checkpoint")
        .overworld
        .map_name
        .as_str()
    {
        "MnBrainerd" | "MnBrainerdPokecenter1F" => {}
        CITY if !won
            && event(&c, REPORT)
            && super::super::northstar_dialogue::timely_evidence(&r) =>
        {
            if !cinematic(&r) {
                at(&mut c, CITY, (21, 20));
            }
        }
        CITY if won => at(&mut c, CITY, (10, 10)),
        CITY => at(&mut c, CITY, (24, 46)),
        CLINIC => {}
        "MnLeechLake" => {}
        name if name.starts_with("MnR14") && event(&c, READING) => {}
        PARK if event(&c, READING)
            && (won || super::super::northstar_dialogue::timely_evidence(&r)) =>
        {
            if !cinematic(&r) {
                at(&mut c, PARK, (19, 22));
            }
        }
        GYM => {
            let snapshot = c.snapshot().expect("native gym checkpoint");
            assert!(
                snapshot.battle.is_none()
                    && snapshot.ui.text.is_none()
                    && snapshot.ui.menu.is_none()
            );
        }
        _ => panic!("expected the actual lake report, Bemidji arrival, gym, reading or recovery"),
    }
    for flag in [
        "EVENT_MN_ICE_CAPTIVE_RESCUED",
        "EVENT_MN_DISPATCH_NOTE",
        "EVENT_MN_DEEP_BORE_MANIFEST_READ",
        "EVENT_MN_BRAINERD_REPORT",
        "EVENT_MN_SURF_GIFT_RECEIVED",
        "EVENT_MN_GYM_6_DEFEATED",
    ] {
        assert!(event(&c, flag), "played prerequisite {flag}");
    }
    assert!(
        !event(&c, REPORT)
            || (super::super::northstar_dialogue::timely_evidence(&r) && event(&c, READING))
    );
    later(&c);
    (root, r, c)
}

fn pages(c: &mut VisibleShellController, expected: &[&str]) {
    let mut text = String::new();
    for _ in 0..32 {
        let Some(page) = c.snapshot().expect("witness page").ui.text else {
            break;
        };
        text.push_str(&page.asm_text.expect("native witness text"));
        text.push('\n');
        press(c, GameButton::A);
    }
    assert!(
        c.snapshot()
            .expect("witness releases input")
            .ui
            .text
            .is_none()
    );
    for part in expected {
        assert!(
            text.contains(part),
            "missing witness wording {part}: {text}"
        );
    }
}

fn witnesses(c: &mut VisibleShellController, r: &CrystalRuntime) {
    interact(c, r, (35, 21));
    pages(c, &["LODE", "nets", "empty"]);
    indoor_walk(c, r, (9, 36));
    travel(c, GameButton::Up, "MnLeechLakeFisherHouse", (5, 6));
    indoor_walk(c, r, (6, 4));
    press(c, GameButton::Up);
    press(c, GameButton::A);
    pages(c, &["ICE", "dates"]);
    indoor_walk(c, r, (5, 6));
    travel(c, GameButton::Down, "MnLeechLake", (9, 36));
    later(c);
    assert!(!event(c, READING) && !event(c, REPORT));
}

fn care(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let (door, _) = city_port(r, CITY, CLINIC);
    if c.snapshot().expect("Bemidji care").overworld.map_name == CITY {
        super::super::northstar_ice_lair::walk(c, r, door);
        super::super::winona::enter_room(c, GameButton::Up, CLINIC);
    }
    let money = c.shell.shell.session().state().money;
    super::super::rochester_earned::heal_party(c, r);
    assert_eq!(c.shell.shell.session().state().money, money);
    assert!(
        c.snapshot()
            .expect("native free care")
            .party
            .slots
            .iter()
            .all(|s| {
                s.pokemon.hp == s.pokemon.max_hp
                    && s.pokemon.status.is_none()
                    && s.pokemon
                        .moves
                        .iter()
                        .all(|m| m.current_pp == r.data().moves[&m.name].pp)
            })
    );
    super::super::rochester_earned::leave_service_room(c, r, CITY);
}

fn gym(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    if c.snapshot().expect("Pine approach").overworld.map_name != GYM {
        care(c, r);
        super::super::northstar_ice_lair::walk(c, r, (10, 10));
        northstar_earned_gyms::enter(c, 7);
    }
    if let Some(slot) = c
        .snapshot()
        .expect("choose a carried Pine partner")
        .party
        .slots
        .iter()
        .position(|slot| {
            slot.pokemon.species.type1 == "FIRE" || slot.pokemon.species.type2 == "FIRE"
        })
    {
        super::northstar_arc_campaign::switch_lead(c, slot);
    }
    if !c
        .snapshot()
        .expect("actual Cut knowledge")
        .party
        .slots
        .iter()
        .any(|p| p.pokemon.moves.iter().any(|m| m.name == "CUT"))
    {
        assert!(
            c.snapshot()
                .expect("legal Cut recipient")
                .party
                .slots
                .iter()
                .any(|p| p
                    .pokemon
                    .species
                    .tmhm_learnset
                    .iter()
                    .any(|name| name == "CUT"))
        );
        if c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["HM_CUT"])
            > 0
        {
            let slot = c
                .snapshot()
                .expect("actual Cut recipient")
                .party
                .slots
                .iter()
                .position(|p| p.pokemon.species.tmhm_learnset.iter().any(|m| m == "CUT"))
                .expect("actual legal Cut partner");
            super::northstar_campaign::learn_machine_on(c, r, "HM_CUT", "CUT", "SMOKESCREEN", slot);
        } else {
            learn_gym_cut_replacing(
                c,
                r,
                northstar_earned_gyms::guide(r, 7),
                Some("SMOKESCREEN"),
            );
        }
        assert!(
            c.snapshot()
                .expect("actual Cut lesson")
                .party
                .slots
                .iter()
                .any(|slot| slot.pokemon.moves.iter().any(|m| m.name == "CUT"))
        );
        continue_in_place(c, root, r, "campaign-pine-learned-cut");
    }
    for id in [
        "MN_GYM_7_TRAINER_1",
        "MN_GYM_7_TRAINER_3",
        "MN_GYM_7_TRAINER_2",
        "MN_GYM_7",
    ] {
        let flag = format!("EVENT_{id}_DEFEATED");
        if event(c, &flag) {
            continue;
        }
        let (tree, pruned) = match id {
            "MN_GYM_7_TRAINER_1" | "MN_GYM_7_TRAINER_3" => {
                ((3, 12), "EVENT_MN_GYM_7_CUT_SOUTH_HEDGE_PRUNED")
            }
            _ => ((7, 6), "EVENT_MN_GYM_7_CUT_NORTH_HEDGE_PRUNED"),
        };
        if !event(c, pruned) {
            prune_hedge(c, r, tree, (tree.0, tree.1 + 1), pruned);
        }
        if id == "MN_GYM_7" {
            for student in 1..=3 {
                assert!(event(
                    c,
                    &format!("EVENT_MN_GYM_7_TRAINER_{student}_DEFEATED")
                ));
            }
            assert!(event(c, "EVENT_MN_GYM_7_COURT_OPEN"));
        }
        interact(c, r, northstar_earned_gyms::opponent(r, 7, id));
        assert!(try_battle(c, r, id, &flag), "played Pine opponent {id}");
        continue_in_place(c, root, r, &format!("campaign-{id}-win"));
        if id != "MN_GYM_7" {
            northstar_earned_gyms::leave(c, r, 7, CITY, (10, 10));
            care(c, r);
            super::super::northstar_ice_lair::walk(c, r, (10, 10));
            northstar_earned_gyms::enter(c, 7);
        }
    }
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_GIGA_DRAIN"]),
        1
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["HM_CUT"]),
        if cinematic(r) {
            c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items["HM_CUT"])
                .min(1)
        } else {
            u16::from(event(c, "EVENT_MN_GYM_7_CUT_HM_RECEIVED"))
        },
        "a partner that learned Cut naturally need not collect the guide's HM"
    );
    northstar_earned_gyms::leave(c, r, 7, CITY, (10, 10));
    continue_in_place(c, root, r, "campaign-pine-city-return");
}

#[test]
#[ignore = "user-authorized boosted story review from an actual Lake or Pine save"]
fn northstar_campaign_boosted_pine_itasca_and_independent_report() {
    assert!(std::env::var_os("CRYSTAL_NORTHSTAR_REVIEW_LEVEL").is_some());
    let _ = pine();
}

#[test]
#[ignore = "requires CRYSTAL_NORTHSTAR_PINE_SAVE, actual earned Lake report lineage"]
fn northstar_campaign_earned_pine_itasca_and_independent_report() {
    super::northstar_campaign_review::require_unboosted();
    assert!(std::env::var_os("CRYSTAL_NORTHSTAR_PINE_SAVE").is_some());
    let _ = pine();
}

pub(super) fn pine() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, r, mut c) = arrival();
    boost(&mut c, &r);
    let departure = c.snapshot().expect("lake departure").overworld.map_name;
    if matches!(departure.as_str(), "MnBrainerd" | "MnBrainerdPokecenter1F") {
        if cinematic(&r) {
            super::northstar_campaign_lake::care(&mut c, &r);
            super::northstar_campaign_lake::supplies(&mut c, &r);
        }
        indoor_walk(&mut c, &r, (32, 4));
        from_brainerd(&mut c, &r);
        if cinematic(&r) {
            assert!(event(&c, "EVENT_MN_N2_LEECH_HANDOFF"));
        } else {
            witnesses(&mut c, &r);
        }
        continue_in_place(&mut c, &root, &r, "campaign-leech-handoff");
    }
    if c.snapshot().expect("Leech departure").overworld.map_name == "MnLeechLake" {
        to_bemidji(&mut c, &r);
        continue_in_place(&mut c, &root, &r, "campaign-bemidji-arrival");
    }
    if !event(&c, WON) {
        if c.snapshot().expect("continued approach").overworld.map_name == CLINIC {
            care(&mut c, &r);
        }
        if cinematic(&r) && !event(&c, REPORT) {
            if c.snapshot().expect("keeper approach").overworld.map_name == CITY {
                assert!(event(&c, "EVENT_MN_N2_ITASCA_REQUEST"));
                care(&mut c, &r);
                from_bemidji(&mut c, &r, 0);
                assert!(event(&c, "EVENT_MN_N2_ITASCA_WITNESSED"));
                continue_in_place(&mut c, &root, &r, "campaign-itasca-keeper-witness");
            }
            assert!(event(&c, READING));
            assert!(!event(&c, REPORT));
            from_itasca(&mut c, &r, 1);
            assert!(event(&c, REPORT));
            continue_in_place(&mut c, &root, &r, "campaign-witness-signed");
        } else if !cinematic(&r)
            && c.snapshot().expect("early park visit").overworld.map_name == CITY
            && !event(&c, "EVENT_MN_GYM_7_TRAINER_1_DEFEATED")
            && !event(&c, READING)
        {
            from_bemidji(&mut c, &r, 0);
            let timely = super::super::northstar_dialogue::timely_evidence(&r);
            if timely {
                acknowledge_marker(&mut c, &r);
            } else {
                marker(&mut c, &r);
                if r.data()
                    .story_event_script_constants
                    .global
                    .contains_key("EVENT_MN_TAMARACK_INTRO")
                {
                    super::super::northstar_dialogue::acknowledge(
                        &mut c,
                        "MS06",
                        "MnItascaMarkerBeforeText",
                        READING,
                    );
                } else {
                    assert!(
                        c.snapshot()
                            .expect("early marker refusal")
                            .ui
                            .text
                            .and_then(|t| t.asm_text)
                            .is_some_and(|text| text.contains("PINE"))
                    );
                }
            }
            finish(&mut c);
            assert_eq!(event(&c, READING), timely);
            assert!(!event(&c, REPORT));
            from_itasca(&mut c, &r, 1);
            if timely {
                acknowledge_report(&mut c, &r);
                continue_in_place(&mut c, &root, &r, "campaign-early-independent-report");
            }
        }
        gym(&mut c, &r, &root);
    } else if c
        .snapshot()
        .expect("won Pine checkpoint")
        .overworld
        .map_name
        == GYM
    {
        northstar_earned_gyms::leave(&mut c, &r, 7, CITY, (10, 10));
    }
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, true, true, true, true, true, false]
    );
    if !event(&c, READING) {
        from_bemidji(&mut c, &r, 0);
        acknowledge_marker(&mut c, &r);
        continue_in_place(&mut c, &root, &r, "campaign-itasca-reading");
    }
    if c.snapshot()
        .expect("actual reference return")
        .overworld
        .map_name
        == PARK
    {
        at(&mut c, PARK, (19, 22));
        from_itasca(&mut c, &r, 1);
    }
    if !event(&c, REPORT) {
        indoor_walk(&mut c, &r, (43, 25));
        refusal(
            &mut c,
            true,
            1,
            if r.data()
                .story_event_script_constants
                .global
                .contains_key("EVENT_MN_TAMARACK_INTRO")
            {
                "ITASCA"
            } else {
                "marker"
            },
        );
        acknowledge_report(&mut c, &r);
    } else {
        indoor_walk(&mut c, &r, (21, 20));
    }
    assert!(event(&c, READING) && event(&c, REPORT));
    later(&c);
    super::northstar_earned_services::bemidji(&mut c, &r, &root);
    continue_in_place(&mut c, &root, &r, "campaign-headwaters-report");
    (root, r, c)
}
