//! The investigation and its out-of-order returns.
use anyhow::{Context, Result, bail, ensure};

use super::{Answer, earned, place, scene, set, shell};

const OFFICER: &str = "MN_BEMIDJI_OFFICER";
const PROVEN: &str = "EVENT_MN_SURVEY_PROVEN";
const READING: &str = "EVENT_MN_HEADWATERS_READING";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const NOTEBOOK: &str = "EVENT_MN_PRAIRIE_NOTEBOOK";
const DATE: &str = "EVENT_MN_DEEP_BORE_MANIFEST_READ";
const SERA: &str = "EVENT_MN_REED_WORKER_RELEASED";
const EVIDENCE: [&str; 7] = [
    READING,
    RESCUED,
    "EVENT_MN_DISPATCH_NOTE",
    "EVENT_MN_COURIER_DEFEATED",
    "EVENT_MN_REED_STPAUL_DEFEATED",
    DATE,
    SERA,
];

const INK: Answer = Answer::Menu(1, "SAME INK BLOT");
const SEVEN: Answer = Answer::Menu(0, "SEVEN");
const HELP: Answer = Answer::Menu(2, "ASK OFFICER");

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn gauge_inspections_and_witnesses_each_supply_the_readings_once() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnLakeItasca";
    let marker = "MN_ITASCA_MARKER";
    place(&mut shell, map, &[])?;
    scene(&mut shell, map, marker, &[Answer::Back])?;
    assert!(!shell.session().state().flags.is_event_flag_set(READING)?);
    for (index, (choice, reply)) in [
        ("TUG THE POST", "MnSurveyPostText"),
        ("CHECK THE BANK", "MnSurveyBankText"),
        ("READ THE LOG", "MnSurveyLogText"),
    ]
    .into_iter()
    .enumerate()
    {
        let flags: &[&str] = if index == 0 {
            &[]
        } else {
            &["EVENT_MN_BRAINERD_REPORT"]
        };
        place(&mut shell, map, flags)?;
        let mut answers = vec![Answer::Menu(index, choice)];
        let reply = if choice == "CHECK THE BANK"
            && shell.runtime().data().maps[map]
                .scripts
                .contains_key("MnAssistBank")
        {
            // Beacon offers partner help. Decline to keep testing the manual observation.
            answers.push(Answer::YesNo(false));
            "MnAssistBankAloneText"
        } else {
            reply
        };
        let pages = scene(&mut shell, map, marker, &answers)?;
        assert!(pages.iter().any(|page| page == reply), "{pages:?}");
        assert!(shell.session().state().flags.is_event_flag_set(READING)?);
        assert_eq!(
            scene(&mut shell, map, marker, &[])?,
            ["MnItascaMarkerAfterText"]
        );
    }
    for witness in ["MN_ITASCA_OBSERVER", "MN_ITASCA_TRAIL_WALKER"] {
        place(&mut shell, map, &[])?;
        scene(&mut shell, map, witness, &[])?;
        assert!(shell.session().state().flags.is_event_flag_set(READING)?);
        assert!(!shell.session().state().flags.is_event_flag_set(REPORT)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn comparison_retries_bad_evidence_and_only_signs_after_proof() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnBemidji";
    place(&mut shell, map, &EVIDENCE)?;
    for choices in [&[Answer::Back][..], &[INK, Answer::Back]] {
        let labels = scene(&mut shell, map, OFFICER, choices)?;
        assert_eq!(labels.last().context("cancel")?, "MnSurveyLeaveText");
        for event in [PROVEN, REPORT] {
            assert!(!shell.session().state().flags.is_event_flag_set(event)?);
        }
    }
    let choices = [
        Answer::Menu(0, "SAME DATE"),
        INK,
        Answer::Menu(1, "SIX"),
        SEVEN,
    ];
    let labels = scene(&mut shell, map, OFFICER, &choices)?;
    for expected in [
        "MnSurveyDateText",
        "MnSurveySixText",
        "MnSurveySevenText",
        "MnSurveySignedText",
    ] {
        assert!(
            labels.iter().any(|label| label == expected),
            "{expected}: {labels:?}"
        );
    }
    for event in [PROVEN, REPORT] {
        assert!(shell.session().state().flags.is_event_flag_set(event)?);
    }
    assert_eq!(
        scene(&mut shell, map, OFFICER, &[])?,
        ["MnBemidjiReportAfterText"]
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn notebook_alternative_and_help_still_need_real_witnesses() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnBemidji";
    place(&mut shell, map, &[NOTEBOOK])?;
    let missing = scene(&mut shell, map, OFFICER, &[])?;
    assert_eq!(
        missing.last().context("Itasca")?,
        "MnBemidjiNeedReadingText"
    );
    place(&mut shell, map, &[NOTEBOOK, READING])?;
    let traced = scene(&mut shell, map, OFFICER, &[Answer::YesNo(true), SEVEN])?;
    assert!(
        traced
            .iter()
            .any(|text| text == "MnBemidjiNotebookMatchText")
    );
    assert_eq!(traced.last().context("dispatch")?, "MnSurveyEllisText");
    assert!(shell.session().state().flags.is_event_flag_set(PROVEN)?);
    assert!(!shell.session().state().flags.is_event_flag_set(REPORT)?);
    assert_eq!(scene(&mut shell, map, OFFICER, &[])?, ["MnSurveyEllisText"]);
    for (count, label) in [
        (1, "MnSurveyEllisText"),
        (2, "MnSurveySketchText"),
        (3, "MnSurveyCourierText"),
        (4, "MnSurveyReedText"),
        (5, "MnSurveyMinaText"),
        (6, "MnSurveySeraText"),
    ] {
        place(&mut shell, map, &EVIDENCE[..count])?;
        let pages = scene(&mut shell, map, OFFICER, &[HELP])?;
        assert_eq!(pages.last().context("witness")?, label);
        assert!(!shell.session().state().flags.is_event_flag_set(REPORT)?);
    }
    place(&mut shell, map, &EVIDENCE)?;
    scene(&mut shell, map, OFFICER, &[INK, HELP])?;
    assert!(shell.session().state().flags.is_event_flag_set(REPORT)?);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn early_comparison_can_finish_by_fax_in_either_order() -> Result<()> {
    let mut shell = shell()?;
    let mut flags = EVIDENCE[..5].to_vec();
    flags.extend([SERA, PROVEN]);
    let depot = "MnStPaulUnionDepot";
    place(&mut shell, depot, &flags)?;
    let mina = "MN_NSTP_MINA";
    scene(&mut shell, depot, mina, &[Answer::YesNo(false)])?;
    assert!(!shell.session().state().flags.is_event_flag_set(REPORT)?);
    let pages = scene(
        &mut shell,
        depot,
        mina,
        &[Answer::YesNo(true), Answer::YesNo(false)],
    )?;
    assert_eq!(
        pages.last().context("fax from Mina")?,
        "MnSurveyMinaSignsText"
    );
    for flag in [DATE, REPORT, "EVENT_MN_ROLL_DECIDED"] {
        assert!(shell.session().state().flags.is_event_flag_set(flag)?);
    }
    let mut flags = EVIDENCE[..6].to_vec();
    flags.push(PROVEN);
    let town = "MnStCloud";
    place(&mut shell, town, &flags)?;
    for callback in ["MnPublicRoadsStCloudOpen", "MnArcSCActors"] {
        scene(&mut shell, town, callback, &[])?;
    }
    scene(&mut shell, town, "MN_ARC_SC_SERA", &[Answer::YesNo(false)])?;
    assert!(!earned(&shell, REPORT)? && !earned(&shell, SERA)?);
    let pages = scene(&mut shell, town, "MnArcSCEntry24", &[Answer::YesNo(true)])?;
    assert_eq!(
        pages.last().context("fax from Sera")?,
        "MnSurveySeraSignsText"
    );
    assert!(earned(&shell, REPORT)? && earned(&shell, SERA)?);
    assert!(earned(&shell, "EVENT_MN_SERA_RADIO_SENT")?);
    assert!(earned(&shell, "EVENT_MN_SERA_RADIO_REPORTED")?);
    assert!(pages.iter().any(|page| page == "MnRefineSeraHeardText"));
    assert!(scene(&mut shell, town, "MnArcSCEntry24", &[])?.is_empty());
    assert!(
        shell
            .session()
            .overworld()
            .hidden_object_identifiers
            .contains("MN_ARC_SC_REED")
    );
    assert_eq!(
        scene(&mut shell, town, "MN_ARC_SC_SERA", &[])?,
        ["MnRefineSeraWaitingText"]
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn older_reports_stay_signed_but_ellis_must_be_home_for_the_tape() -> Result<()> {
    let mut shell = shell()?;
    place(&mut shell, "MnBemidji", &[REPORT])?;
    assert_eq!(
        scene(&mut shell, "MnBemidji", OFFICER, &[])?,
        ["MnBemidjiReportAfterText"]
    );
    for (map, script, missing, returned) in [
        (
            "MnBoundaryWatersSurveyShelter",
            "MN_BOUNDARY_SURVEY_RECEIVER",
            "MnSurveyMissingEllisText",
            "MnBoundarySurveyReceiverAlreadyText",
        ),
        (
            "MnMinneapolisDispatcherHouse",
            "MN_MP_DISPATCHER_PARTNER",
            "MN_MP_DISPATCHER_PARTNERText",
            "MnArcJoAfterText",
        ),
    ] {
        place(&mut shell, map, &[RESTORED])?;
        assert_eq!(scene(&mut shell, map, script, &[])?, [missing]);
        assert!(!shell.session().state().flags.is_event_flag_set(RESCUED)?);
        place(
            &mut shell,
            map,
            &[RESTORED, RESCUED, "EVENT_MN_DISPATCH_NOTE"],
        )?;
        assert_eq!(scene(&mut shell, map, script, &[])?, [returned]);
    }
    let home = "MnMinneapolisDispatcherHouse";
    place(&mut shell, home, &[RESTORED, RESCUED])?;
    scene(&mut shell, home, "MnMPHomePresence", &[])?;
    assert_eq!(
        scene(&mut shell, home, "MN_MP_DISPATCHER_PARTNER", &[])?,
        ["MnSurveyJoSketchText"]
    );
    let pages = scene(&mut shell, home, "MN_MP_RESCUED_DISPATCHER", &[])?;
    assert_eq!(pages, ["MnNICEEllisQuestText"]);
    assert!(
        shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_DISPATCH_NOTE")?
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn either_side_of_the_station_window_finishes_an_older_warning_once() -> Result<()> {
    const SENT: &str = "EVENT_MN_SERA_RADIO_SENT";
    const TOLD: &str = "EVENT_MN_SERA_RADIO_REPORTED";
    let mut shell = shell()?;
    for (map, speaker, first, reply, done) in [
        (
            "MnStCloudStation",
            "MN_ST_CLOUD_STATION_CLERK",
            "MnRefineRadioSentText",
            "MnRefineRadioRepeatText",
            "MnSurveyClerkDoneText",
        ),
        (
            "MnStCloud",
            "MN_ARC_SC_SERA",
            "MnRefineSeraHandoffText",
            "MnRefineSeraHeardText",
            "MnRefineSeraWaitingText",
        ),
    ] {
        for pending in [false, true] {
            place(&mut shell, map, &[SERA])?;
            if pending {
                set(&mut shell, SENT)?;
            }
            if map == "MnStCloud" {
                scene(&mut shell, map, "MnArcSCActors", &[])?;
            }
            let pages = scene(&mut shell, map, speaker, &[])?;
            assert_eq!(pages.iter().any(|page| page == first), !pending);
            assert_eq!(pages.last().context("Nell's reply")?, reply);
            assert!(earned(&shell, SENT)? && earned(&shell, TOLD)?);
            assert_eq!(scene(&mut shell, map, speaker, &[])?, [done]);
            assert!(!earned(&shell, REPORT)?);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn ellis_tracks_the_shipment_then_offers_a_recording_at_home() -> Result<()> {
    const TAPE: &str = "EVENT_MN_TAPE_DECIDED";
    const AIR: &str = "EVENT_MN_TAPE_AIRED";
    let mut shell = shell()?;
    let home = "MnMinneapolisDispatcherHouse";
    let ellis = "MN_MP_RESCUED_DISPATCHER";
    for (flags, page) in [
        (&EVIDENCE[..3], "MnNICEEllisAfterText"),
        (&EVIDENCE[..4], "MnSurveyEllisMinaText"),
        (&EVIDENCE[..6], "MnSurveyEllisDoneText"),
    ] {
        place(&mut shell, home, flags)?;
        scene(&mut shell, home, "MnMPHomePresence", &[])?;
        assert_eq!(scene(&mut shell, home, ellis, &[])?, [page]);
    }
    for air in [false, true] {
        place(
            &mut shell,
            home,
            &[RESCUED, "EVENT_MN_DISPATCH_NOTE", RESTORED],
        )?;
        scene(&mut shell, home, "MnMPHomePresence", &[])?;
        scene(&mut shell, home, ellis, &[Answer::YesNo(false)])?;
        assert!(!earned(&shell, TAPE)?);
        let pages = scene(
            &mut shell,
            home,
            ellis,
            &[Answer::YesNo(true), Answer::YesNo(air)],
        )?;
        assert!(pages.iter().any(|p| p == "MnBlueTapeAskAirText"));
        assert!(earned(&shell, TAPE)?);
        assert_eq!(earned(&shell, AIR)?, air);
        let reply = if air {
            "MnBlueJoAirText"
        } else {
            "MnBlueJoPrivateText"
        };
        assert_eq!(
            scene(&mut shell, home, "MN_MP_DISPATCHER_PARTNER", &[])?,
            [reply]
        );
        scene(&mut shell, home, ellis, &[Answer::YesNo(false)])?;
        assert_eq!(earned(&shell, AIR)?, air);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn visiting_ivy_after_dispatch_skips_the_interrupted_call_and_reeds_entrance() -> Result<()> {
    let mut shell = shell()?;
    let clinic = "MnRochesterPokecenter1F";
    let mut flags = vec![
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_R01_PARCEL_RECEIVED",
        "EVENT_MN_REED_JOINED_ICE",
    ];
    for expected in ["MnSurveyLateIvyText", "MnSurveyIvySafeText"] {
        place(&mut shell, clinic, &flags)?;
        let labels = scene(&mut shell, clinic, "MN_ROCHESTER_RECIPIENT", &[])?;
        assert_eq!(labels.first().context("chart")?, expected);
        assert!(
            shell
                .session()
                .state()
                .flags
                .is_event_flag_set("EVENT_MN_DELIVERED_ROCHESTER_PARCEL")?
        );
        assert!(scene(&mut shell, clinic, "MnNativeCenterReedEntry0", &[])?.is_empty());
        for flag in [
            "EVENT_MN_CALLED_IVER",
            "EVENT_MN_WHISTLED_TO_IVER",
            "EVENT_MN_REED_ROCHESTER_MET",
        ] {
            assert!(!shell.session().state().flags.is_event_flag_set(flag)?);
        }
        flags.push(RESCUED);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn reed_and_sera_walk_on_open_tiles_to_their_actual_exits() -> Result<()> {
    let mut shell = shell()?;
    let relay = "MnIceRelayFloor";
    let lock = "EVENT_MN_ICE_HOLDING_POWER_OFF";
    place(
        &mut shell,
        relay,
        &[
            "EVENT_MN_REED_RELAY_DEFEATED",
            "EVENT_MN_ICE_CARGO_FEED_OFF",
        ],
    )?;
    scene(&mut shell, relay, "MnNICEHolding", &[Answer::YesNo(false)])?;
    assert!(!earned(&shell, lock)?);
    scene(&mut shell, relay, "MnNICEHolding", &[Answer::YesNo(true)])?;
    assert!(earned(&shell, lock)?);
    assert!(!earned(&shell, "EVENT_MN_REED_STPAUL_MET")?);
    assert!(
        shell
            .session()
            .overworld()
            .hidden_object_identifiers
            .contains("MN_NICE_RELAY_REED")
    );
    assert_eq!(
        scene(&mut shell, relay, "MnNICEHolding", &[])?,
        ["MnNICEHoldingAfterText"]
    );
    let data = shell.runtime().data();
    let depot = "MnStPaulUnionDepot";
    let town = "MnStCloud";
    for (map, walk, (mut x, mut y), destination) in [
        (
            "MnIceRelayFloor",
            "MnSurveyRelayExit",
            (21u16, 4u16),
            (5, 14),
        ),
        (depot, "MnSurveyDepotExit", (22, 17), (17, 23)),
        (depot, "MnSurveyDepotAisle", (22, 17), (17, 23)),
        (town, "MnArcSCReedLeaves", (25, 4), (25, 0)),
        (town, "MnArcSeraLeaves", (24, 5), (38, 6)),
    ] {
        let room = &data.maps[map];
        let tileset = &data.tilesets[&room.attributes.tileset_name];
        let steps = room.scripts[walk].as_array().context("actor path")?;
        assert_eq!(steps.last().context("path end")?["command"], "step_end");
        for step in &steps[..steps.len() - 1] {
            match step["args"][0].as_str() {
                Some("UP") => y -= 1,
                Some("DOWN") => y += 1,
                Some("LEFT") => x -= 1,
                Some("RIGHT") => x += 1,
                _ => bail!("unexpected movement {walk}: {step}"),
            }
            if walk == "MnSurveyDepotAisle" {
                assert_ne!((x, y), (22, 18), "player in front of Reed");
            }
            let block = room.blocks[usize::from(y / 2 * room.attributes.width + x / 2)];
            let quadrant = usize::from(2 * (y % 2) + x % 2);
            let tile = &tileset.collision[&format!("{block:02x}")][quadrant];
            ensure!(
                matches!(tile.as_str(), "FLOOR" | "LADDER" | "WARP_CARPET_DOWN"),
                "{walk} at ({x}, {y}) crosses {tile}"
            );
        }
        assert_eq!((x, y), destination, "{walk}");
        if map != town {
            assert!(room.events.warps.iter().any(|w| (w.x, w.y) == destination));
        }
    }
    Ok(())
}
