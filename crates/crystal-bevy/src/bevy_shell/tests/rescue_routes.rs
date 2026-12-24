//! Local Shores checkpoints. Only production controller input crosses a road
//! or opens a conversation. No leader battle or campaign traversal is needed.
use crystal_core::input::GameButton::{Left, Right};

use super::super::{RuntimeBadgeRegion, VisibleShellController, mark_runtime_snapshot_dirty};
use super::northstar_ice_lair::event;
use super::{
    authored_route_fixture, interior_life, minneapolis, minnesota_gyms, r10_gallery, winona,
};

const ELLIS: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const WATER: &str = "EVENT_MN_SURVEY_RESTORED";
const CAPTURE: &str = "CRYSTAL_RESCUE_CAPTURE";

fn earned(c: &mut VisibleShellController, flag: &str) {
    let state = c.shell.shell.session_mut().state_mut();
    state
        .flags
        .set_event_flag(flag, true)
        .expect("fixture progress");
    mark_runtime_snapshot_dirty(&mut c.shell);
}

fn page(c: &mut VisibleShellController, expected: &str) {
    c.wait_frames(128).expect("reveal first page");
    let view = c.snapshot().expect("rescue notice");
    assert!(
        view.battle.is_none() && view.ui.text_window_open,
        "{expected}"
    );
    assert_eq!(view.ui.text.expect("visible text").label, expected);
}

fn road_clear(c: &mut VisibleShellController, map: &str, x: i16, y: i16) {
    c.wait_frames(16).expect("release the step");
    winona::at(c, map, (x, y));
    let view = c.snapshot().expect("road input");
    assert!(view.battle.is_none() && !view.ui.text_window_open);
    assert!(!c.has_pending_script_work());
    assert_eq!(c.shell.shell.session().state().badges.johto, [false; 8]);
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn rescue_routes_both_lanes_retreat_on_continue_and_allow_returns() -> anyhow::Result<()> {
    let (root, runtime, _) = interior_life::load();
    for (route, map, x, top, release) in [
        (4, "MnR04C00R00", 54, 18, ELLIS),
        (9, "MnR09C01R00", 62, 24, "EVENT_MN_DRILL_STOPPED"),
    ] {
        let notice = format!("MnRescueEast{route}Text");
        for y in [top, top + 1] {
            let mut c = interior_life::fixture(&root, &runtime, map, (x + 1, y));
            let west = |c: &mut VisibleShellController| {
                for column in [x, x - 1] {
                    winona::travel(c, Left, map, (column, y));
                    road_clear(c, map, column, y);
                }
            };
            west(&mut c);
            winona::travel(&mut c, Right, map, (x, y));
            page(&mut c, &notice);
            let name = format!("road-{route}-{y}");
            if y == top {
                c = minneapolis::capture(c, CAPTURE, &name)?;
            }

            // Save while the refusal is still on screen. Both controllers
            // must execute the pending step back exactly once.
            let path = authored_route_fixture::reached_save_path(&format!(
                "{name}-{}.crystalsave",
                std::process::id()
            ));
            c.save(&path)?;
            let mut resumed = VisibleShellController::load_save(
                root.clone(),
                runtime.clone(),
                path.clone(),
                None,
            )?;
            authored_route_fixture::cleanup_reached_save(&path);
            for active in [&mut c, &mut resumed] {
                winona::at(active, map, (x, y));
                page(active, &notice);
                r10_gallery::settle(active, &notice);
                road_clear(active, map, x - 1, y);
                assert!(!event(active, release));
            }

            earned(&mut resumed, release);
            for column in [x, x + 1] {
                winona::travel(&mut resumed, Right, map, (column, y));
                road_clear(&mut resumed, map, column, y);
            }
            west(&mut resumed);
            assert!(event(&resumed, release));
        }
    }
    Ok(())
}

struct Gym {
    slot: usize,
    city: &'static str,
    sign: &'static str,
    leads: &'static [(&'static str, &'static str)],
}

const GYMS: &[Gym] = &[
    Gym {
        slot: 3,
        city: "MnMinneapolis",
        sign: "MN_MP_GYM_SIGN",
        leads: &[(ELLIS, "MnRescueDispatchText")],
    },
    Gym {
        slot: 5,
        city: "MnStCloud",
        sign: "MN_ST_CLOUD_GYM",
        leads: &[
            (ELLIS, "MnRescueRadioText"),
            ("EVENT_MN_COURIER_DEFEATED", "MnRescueDepotText"),
            ("EVENT_MN_REED_STPAUL_DEFEATED", "MnRescueMinaText"),
            ("EVENT_MN_DEEP_BORE_MANIFEST_READ", "MnRescueDateText"),
            ("EVENT_MN_REED_WORKER_RELEASED", "MnRescueStationText"),
        ],
    },
    Gym {
        slot: 8,
        city: "MnDuluth",
        sign: "MnDuluth_GYM_SIGN",
        leads: &[
            (REPORT, "MnRescueReportText"),
            ("EVENT_MN_MINE_INSTRUMENT_RECOVERED", "MnRescueMineText"),
            ("EVENT_MN_DEPOT_CLEARED", "MnRescueMeterText"),
            ("EVENT_MN_LIGHTHOUSE_SIGNAL", "MnRescueHarborText"),
            (WATER, "MnRescueBoatsText"),
        ],
    },
];

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn rescue_routes_gym_boards_follow_the_first_missing_lead() -> anyhow::Result<()> {
    let (root, runtime, _) = interior_life::load();
    for gym in GYMS {
        let board = runtime.data().maps[gym.city]
            .events
            .bg_events
            .iter()
            .find(|e| e.script == gym.sign)
            .expect("installed Gym sign");
        let stand = (board.x as i16, board.y as i16 + 1);
        let mut c = interior_life::fixture(&root, &runtime, gym.city, stand);
        for &(flag, label) in gym.leads {
            minnesota_gyms::interact(&mut c, &runtime, (board.x, board.y));
            page(&mut c, label);
            if gym.leads.last().expect("local emergency").0 == flag {
                c = minneapolis::capture(c, CAPTURE, &format!("sign-{}", gym.slot))?;
            }
            r10_gallery::settle(&mut c, label);
            assert!(!event(&c, flag));
            earned(&mut c, flag);
        }
        minnesota_gyms::interact(&mut c, &runtime, (board.x, board.y));
        page(&mut c, &format!("{}Text", gym.sign));
        assert_eq!(c.shell.shell.session().state().badges.johto, [false; 8]);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn rescue_routes_leaders_keep_their_courts_and_earned_rewards() {
    let (root, runtime, _) = interior_life::load();
    for gym in GYMS {
        let map = format!("{}Gym", gym.city);
        let leader = runtime.data().maps[&map]
            .objects
            .iter()
            .find(|actor| actor.script == format!("{map}Leader"))
            .expect("installed Gym leader");
        let stand = (leader.x as i16, leader.y as i16 + 1);
        let prefix = format!("EVENT_MN_GYM_{}", gym.slot);
        let won = format!("{prefix}_DEFEATED");
        let gift = format!("{prefix}_TM_RECEIVED");
        let court = format!("{prefix}_COURT_OPEN");
        let visit = |wins: usize| {
            let mut c = interior_life::fixture(&root, &runtime, &map, stand);
            for index in 0..wins {
                c.shell
                    .shell
                    .award_badge(RuntimeBadgeRegion::Johto, index)
                    .expect("prior win");
            }
            c
        };
        let talk = |c: &mut VisibleShellController, label: &str| {
            let badges = c.shell.shell.session().state().badges.clone();
            minnesota_gyms::interact(c, &runtime, (leader.x, leader.y));
            page(c, label);
            assert_eq!(c.shell.shell.session().state().badges, badges);
        };

        // A returning winner can still pick up the TM before any new rescue.
        let mut old = visit(gym.slot);
        earned(&mut old, &won);
        talk(&mut old, &format!("{map}LeaderGiftText"));
        assert!(event(&old, &gift));

        let mut c = visit(gym.slot - 1);
        // CheckTeam rebuilds the court from wins and both mill switches.
        let trainers = if gym.slot == 8 { 3 } else { 2 };
        for number in 1..=trainers {
            earned(&mut c, &format!("{prefix}_TRAINER_{number}_DEFEATED"));
        }
        if gym.slot == 3 {
            for bank in ["WEST", "EAST"] {
                earned(&mut c, &format!("{prefix}_V2_{bank}_FEED_ON"));
            }
        }
        let (last, earlier) = gym.leads.split_last().expect("local emergency");
        for &(flag, _) in earlier {
            earned(&mut c, flag);
        }
        talk(&mut c, last.1);
        assert!(event(&c, &court));
        r10_gallery::settle(&mut c, last.1);
        assert!(!event(&c, last.0));
        if gym.slot != 8 {
            // Signed reports from an older release can lack witness flags.
            // They never replace the local course, nor grant a rescue.
            let mut legacy = visit(gym.slot - 1);
            legacy.shell.shell.session_mut().state_mut().flags =
                c.shell.shell.session().state().flags.clone();
            earned(&mut legacy, REPORT);
            talk(&mut legacy, &format!("{map}LeaderSeenText"));
            assert!(!event(&legacy, last.0));
        }
        earned(&mut c, last.0);
        talk(&mut c, &format!("{map}LeaderSeenText"));
        assert!(!event(&c, &won) && !event(&c, &gift));
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn rescue_routes_journal_tracks_the_actual_leader_aces() {
    let (root, runtime, _) = interior_life::load();
    let mut c = interior_life::fixture(&root, &runtime, "MnStCloud", (24, 7));
    for (slot, expected) in [6, 10, 22, 24, 30, 32, 38, 42].into_iter().enumerate() {
        let levels = c
            .snapshot()
            .expect("snapshot")
            .opening_levels
            .expect("Shores");
        assert_eq!(levels.leader, Some(expected));
        c.shell
            .shell
            .award_badge(RuntimeBadgeRegion::Johto, slot)
            .expect("prior badge");
        mark_runtime_snapshot_dirty(&mut c.shell);
    }
    assert_eq!(
        c.snapshot()
            .expect("all badges")
            .opening_levels
            .expect("Shores")
            .leader,
        None
    );
}

// Exercise the other five badges from the leader's actual tile, as if a
// visitor had already reached the court by another route. Winning the local
// battles can't substitute for the earlier badge or the field assignment.
#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK with Shores"]
fn rescue_routes_other_courts_still_check_the_previous_leg() {
    let (root, runtime, _) = interior_life::load();
    for (slot, city) in [
        (1, "Rochester"),
        (2, "Mankato"),
        (4, "StPaul"),
        (6, "Brainerd"),
        (7, "Bemidji"),
    ] {
        let map = format!("Mn{city}Gym");
        let leader = runtime.data().maps[&map]
            .objects
            .iter()
            .find(|o| o.script == format!("{map}Leader"))
            .expect("court leader");
        let tile = (leader.x, leader.y);
        let mut c =
            interior_life::fixture(&root, &runtime, &map, (tile.0 as i16, tile.1 as i16 + 1));
        for index in 1..=if slot == 7 { 3 } else { 2 } {
            earned(
                &mut c,
                &format!("EVENT_MN_GYM_{slot}_TRAINER_{index}_DEFEATED"),
            );
        }
        let denied = format!("{map}RequirementsText");
        minnesota_gyms::interact(&mut c, &runtime, tile);
        page(&mut c, &denied);
        r10_gallery::settle(&mut c, &denied);
        if slot == 1 {
            earned(&mut c, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL");
            earned(&mut c, "EVENT_MN_JOSIE_BLUFF_WON");
        } else {
            for index in 0..slot - 1 {
                c.shell
                    .shell
                    .award_badge(RuntimeBadgeRegion::Johto, index)
                    .expect("prior win");
            }
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        if slot == 7 && runtime.data().maps.contains_key("MnIceLineRoom") {
            // Reaching Itasca early, collecting the report and opening the
            // whole court still cannot substitute for the on-air correction.
            earned(&mut c, REPORT);
            earned(&mut c, "EVENT_MN_RADIO_ICE_BELL");
            minnesota_gyms::interact(&mut c, &runtime, tile);
            page(&mut c, "MnRescueBroadcastText");
            r10_gallery::settle(&mut c, "shelter");
            earned(&mut c, "EVENT_MN_RADIO_ICE_CLEAR");
        }
        minnesota_gyms::interact(&mut c, &runtime, tile);
        let ready = format!("{map}LeaderSeenText");
        page(
            &mut c,
            if slot == 1 {
                "MnJosieGymPassedText"
            } else {
                &ready
            },
        );
        assert!(!event(&c, &format!("EVENT_MN_GYM_{slot}_DEFEATED")));
    }
}
