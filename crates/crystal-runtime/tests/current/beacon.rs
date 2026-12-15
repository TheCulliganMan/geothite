//! Each scene starts independently. No travel or player saves.
#[path = "beacon/field.rs"]
mod field;

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use crystal_core::models::bag::{ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};
use crystal_core::world::map::TilePosition;
use crystal_runtime::RuntimeGameShell;
use serde_json::Value;

use super::Answer::{Back, Menu, RingToss, YesNo};
use super::{earned, place, place_at, scene, shell_for};

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn every_revised_page_reaches_the_runtime_printer_in_order() -> Result<()> {
    let shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let story: Value =
        serde_json::from_str(include_str!("../../../../planning/minnesota/story.json"))?;
    let gyms: Value = serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/fieldwork-v07/gyms.json"
    ))?;
    let mut seen = BTreeSet::new();
    for section in [
        &story["beacon_dialogue"],
        &story["beacon_ice_evidence"],
        &story["beacon_places"],
        &story["beacon_trails"],
        &story["beacon_fair"],
        &story["grandstand_dialogue"],
        &gyms["dialogue"],
    ] {
        for (map, entries) in section.as_object().context("dialogue maps")? {
            let room = &shell.runtime().data().maps[map];
            let labels: BTreeMap<String, Vec<Vec<String>>> =
                serde_json::from_value(entries.clone())?;
            for (label, pages) in labels {
                ensure!(seen.insert((map, label.clone())), "duplicate {map}/{label}");
                let mut commands = room.script_text_bodies[&label].commands.iter();
                for (page, lines) in pages.iter().enumerate() {
                    for (row, line) in lines.iter().enumerate() {
                        let expected = match (page, row) {
                            (0, 0) => "text",
                            (_, 0) => "para",
                            _ => "line",
                        };
                        let op = commands.next().context("missing line")?;
                        assert_eq!(op.command, expected, "{map}/{label}");
                        if let Some(prefix) = line.strip_suffix("{name}") {
                            assert_eq!((page, row), (0, 0), "{map}/{label}");
                            let first = if prefix.is_empty() { "@" } else { prefix };
                            assert_eq!(op.args, [format!("\"{first}\"")], "{map}/{label}");
                            let name = commands.next().context("missing partner name")?;
                            assert_eq!(name.command, "text_ram");
                            if label.ends_with("ChooseText") {
                                assert_eq!(name.args, ["VAR_MN_HELP_PREVIEW"]);
                                continue;
                            }
                            let action = ["Cell", "Bank", "Ladder", "Rope"]
                                .into_iter()
                                .find(|part| label.contains(part))
                                .context("unknown partner scene")?;
                            assert_eq!(
                                name.args,
                                [format!("VAR_MN_PARTNER_{}", action.to_uppercase())]
                            );
                        } else {
                            assert_eq!(op.args, [format!("\"{line}\"")], "{map}/{label}");
                        }
                    }
                }
                let end = commands.next().context("unterminated text")?;
                ensure!(
                    matches!(end.command.as_str(), "done" | "prompt") && commands.next().is_none(),
                    "{map}/{label}"
                );
            }
        }
    }
    Ok(())
}

fn partner(shell: &mut RuntimeGameShell, species: &str, hp: bool, egg: bool) -> Result<()> {
    let mut mon = shell
        .runtime()
        .data()
        .create_pokemon(species, 15, Default::default())?;
    mon.is_egg = egg;
    if !hp {
        mon.hp = 0;
    }
    let state = shell.session_mut().state_mut();
    ensure!(state.storage.party.add_pokemon(mon));
    state.sync_party_from_storage();
    Ok(())
}

#[test]
#[ignore = "requires the paired Beacon build in CRYSTAL_BEACON_TARGET"]
fn bank_observation_uses_the_first_fit_partner_or_the_manual_route() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnLakeItasca";
    for (lead, accept, branch) in [
        (Some("POUCHID"), true, "Grass"),
        (Some("BOREALYNX"), true, "Fire"),
        (Some("BIRCHIT"), true, "Water"),
        (Some("CROOKIT"), true, "Call"),
        (Some("KINDLIT"), false, "Alone"),
        (None, true, "Rest"),
    ] {
        place(&mut shell, map, &[])?;
        partner(&mut shell, "KINDLIT", false, false)?;
        partner(&mut shell, "LOOBIT", true, true)?;
        if let Some(id) = lead {
            partner(&mut shell, id, true, false)?;
        }
        let labels = scene(
            &mut shell,
            map,
            "MN_ITASCA_MARKER",
            &[Menu(1, "CHECK THE BANK"), YesNo(accept)],
        )?;
        assert!(
            labels.contains(&format!("MnAssistBank{branch}Text")),
            "{labels:?}"
        );
        assert!(earned(&shell, "EVENT_MN_HEADWATERS_READING")?);
        assert_eq!(
            earned(&shell, "EVENT_MN_PARTNER_BANK")?,
            accept && lead.is_some()
        );
        assert!(!earned(&shell, "EVENT_MN_SURVEY_PROVEN")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn rescue_notes_keep_the_helpers_name_after_a_party_change() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnLakeItasca";
    place(&mut shell, map, &[])?;
    partner(&mut shell, "BIRCHIT", true, false)?;
    partner(&mut shell, "PIPULSE", true, false)?;
    let state = shell.session_mut().state_mut();
    state.storage.party.pokemon[1]
        .as_mut()
        .context("lead")?
        .nickname = "FIREFLY".into();
    state.sync_party_from_storage();
    let pages = scene(
        &mut shell,
        map,
        "MN_ITASCA_MARKER",
        &[
            Menu(1, "CHECK THE BANK"),
            YesNo(true),
            Menu(1, "NEXT PARTNER"),
            Menu(0, "SEND"),
        ],
    )?;
    assert!(pages.iter().any(|p| p == "MnAssistBankElectricText"));
    assert_eq!(
        shell.session().state().script_runtime.variables["VAR_MN_HELP_SLOT"],
        "1"
    );
    assert_eq!(
        shell.session().state().storage.party.pokemon[0]
            .as_ref()
            .context("lead")?
            .species
            .id,
        "BIRCHIT"
    );
    let state = shell.session_mut().state_mut();
    state.storage.party.pokemon.swap(0, 1);
    state.sync_party_from_storage();
    let memory = &state.script_runtime;
    assert_eq!(memory.named_buffers["VAR_MN_PARTNER_BANK"], "FIREFLY");
    let hall = &shell.runtime().data().maps["MnLeagueHallOfFame"];
    let note = &hall.script_text_bodies["MnHonorBankText"];
    let key = &note.commands[1].args[0];
    assert_eq!(
        shell.session().state().script_runtime.named_buffers[key],
        "FIREFLY"
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn officer_recalls_help_at_the_bank_without_signing_the_report() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnBemidji";
    for helped in [true, false] {
        let mut flags = vec!["EVENT_MN_HEADWATERS_READING"];
        if helped {
            flags.push("EVENT_MN_PARTNER_BANK");
        }
        place(&mut shell, map, &flags)?;
        let pages = scene(&mut shell, map, "MN_BEMIDJI_OFFICER", &[Back])?;
        assert_eq!(pages.iter().any(|page| page == "MnBankWitnessText"), helped);
        assert!(!earned(&shell, "EVENT_MN_HEADWATERS_REPORT")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn dispatch_still_requires_both_locks_and_delivers_the_sketch_once() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnMinneapolisDispatchOffice";
    let powered_down = "EVENT_MN_ICE_HOLDING_POWER_OFF";
    let defeated = "EVENT_MN_ICE_ENFORCER_DEFEATED";
    for flags in [[powered_down], [defeated]] {
        place(&mut shell, map, &flags)?;
        scene(&mut shell, map, "MnMPCellLatch", &[])?;
        assert!(!earned(&shell, "EVENT_MN_DISPATCH_NOTE")?);
    }
    for help in [true, false] {
        place(&mut shell, map, &[powered_down, defeated])?;
        partner(&mut shell, "BIRCHIT", true, false)?;
        scene(&mut shell, map, "MnMPCellLatch", &[YesNo(false)])?;
        assert!(!earned(&shell, "EVENT_MN_ICE_CAPTIVE_RESCUED")?);
        let pages = scene(
            &mut shell,
            map,
            "MnMPCellLatch",
            &[YesNo(true), YesNo(help)],
        )?;
        assert!(
            pages.contains(&"MnFlowEllisAtDeskText".to_owned()),
            "{pages:?}"
        );
        assert!(earned(&shell, "EVENT_MN_DISPATCH_NOTE")?);
        assert!(earned(&shell, "EVENT_MN_ICE_CAPTIVE_RESCUED")?);
        assert_eq!(earned(&shell, "EVENT_MN_PARTNER_CELL")?, help);
        let repeat = scene(&mut shell, map, "MnMPCellLatch", &[])?;
        assert!(repeat.contains(&"MnMPCellAlreadyText".to_owned()));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn mine_knocks_allow_retry_cancel_and_a_partner_without_skipping_finn() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnIronDrillCore";
    for (answer, assist) in [
        (Menu(2, "ASK PARTNER"), true),
        (Menu(0, "TWO KNOCKS"), false),
        (Back, false),
    ] {
        place(
            &mut shell,
            map,
            &[
                "EVENT_MN_DRILL_FEED_ISOLATED",
                "EVENT_MN_REED_MINE_DEFEATED",
                "EVENT_MN_DRILL_TEST_WITNESSED",
            ],
        )?;
        partner(&mut shell, "POUCHID", true, false)?;
        let pages = scene(
            &mut shell,
            map,
            "MnNDrillStop",
            &[YesNo(true), Menu(1, "STEADY TICK"), answer, YesNo(false)],
        )?;
        assert!(pages.contains(&"MnFindPumpText".to_owned()));
        assert!(pages.contains(&"MnNDrillCrewReadyText".to_owned()));
        assert_eq!(earned(&shell, "EVENT_MN_PARTNER_LADDER")?, assist);
        assert!(earned(&shell, "EVENT_MN_DRILL_STOPPED")?);
        assert!(!earned(&shell, "EVENT_MN_MINE_INSTRUMENT_RECOVERED")?);
        scene(&mut shell, map, "MN_NDRILL_FINN", &[YesNo(true)])?;
        assert!(earned(&shell, "EVENT_MN_MINE_INSTRUMENT_RECOVERED")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn rope_help_keeps_the_whistle_and_boot_decisions_independent() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnBoundaryIntake";
    for (flag, choice, page) in [
        (
            "EVENT_MN_WHISTLED_TO_IVER",
            Menu(1, "WAIT"),
            "MnLifeReadyText",
        ),
        (
            "EVENT_MN_CALLED_IVER",
            Menu(1, "LIFT THE STEP"),
            "MnLifeLiftText",
        ),
    ] {
        place(&mut shell, map, &[flag])?;
        partner(&mut shell, "BIRCHIT", true, false)?;
        let mut answers = vec![YesNo(true), choice];
        if flag == "EVENT_MN_WHISTLED_TO_IVER" {
            answers.push(Menu(0, "PULL THE ROPE"));
        }
        let pages = scene(&mut shell, map, "MnLifeRope", &answers)?;
        assert!(pages.iter().any(|label| label == page), "{pages:?}");
        assert!(earned(&shell, "EVENT_MN_PARTNER_ROPE")?);
        for event in ["EVENT_MN_KETTLURK_RELEASED", "EVENT_MN_SURVEY_RESTORED"] {
            assert!(!earned(&shell, event)?);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn bypass_credits_the_rescue_and_only_restores_water_after_the_crew_leaves() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnBoundaryIntake";
    for help in [false, true] {
        place(
            &mut shell,
            map,
            &[
                "EVENT_MN_VERDIGRIM_COUNTER_CURRENT",
                "EVENT_MN_REED_BOUNDARY_DEFEATED",
                "EVENT_MN_VERDIGRIM_DRILL_STOPPED",
                "EVENT_MN_VERDIGRIM_OUTLET_CLOSED",
                "EVENT_MN_PARTNER_LADDER",
                "EVENT_MN_ROLL_DECIDED",
            ],
        )?;
        partner(&mut shell, "POUCHID", true, false)?;
        scene(&mut shell, map, "MnVerdigrimBypass", &[YesNo(false)])?;
        assert!(!earned(&shell, "EVENT_MN_SURVEY_RESTORED")?);
        let pages = scene(
            &mut shell,
            map,
            "MnVerdigrimBypass",
            &[YesNo(true), YesNo(help), Menu(2, "ASK IVY")],
        )?;
        assert_eq!(pages.iter().any(|label| label == "MnCrewRopeText"), help);
        let mut lines = pages.iter();
        for expected in [
            "MnArcIntakeEscapeText",
            "MnLifeHelpText",
            "MnBlueStairsNumbersText",
            "MnArcIntakeCrewText",
            "MnCrewLadderText",
            "MnArcIntakeDoneText",
        ] {
            assert!(
                lines.any(|label| label == expected),
                "{expected}: {pages:?}"
            );
        }
        assert!(earned(&shell, "EVENT_MN_KETTLURK_RELEASED")?);
        assert!(earned(&shell, "EVENT_MN_SURVEY_RESTORED")?);
        assert_eq!(earned(&shell, "EVENT_MN_PARTNER_ROPE")?, help);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn hall_reads_every_earned_note_once_in_rescue_order() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnLeagueHallOfFame";
    let notes = [
        ("EVENT_MN_PARTNER_CELL", "MnHonorCellText"),
        ("EVENT_MN_PARTNER_BANK", "MnHonorBankText"),
        ("EVENT_MN_PARTNER_LADDER", "MnHonorLadderText"),
        ("EVENT_MN_PARTNER_ROPE", "MnHonorRopeText"),
    ];
    for mask in 0..16 {
        let (mut flags, mut expected): (Vec<_>, Vec<_>) = notes
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, note)| (mask & (1 << i) != 0).then_some(note))
            .unzip();
        flags.push("EVENT_MN_LEAGUE_RUN_ACTIVE");
        expected.push("MnElyRecordText");
        place(&mut shell, map, &flags)?;
        partner(&mut shell, "BIRCHIT", true, false)?;
        shell
            .session_mut()
            .state_mut()
            .script_runtime
            .memory
            .insert("wMnLeagueRun".into(), "5".into());
        let pages = scene(&mut shell, map, "MnElyRecordVictory", &[])?;
        assert_eq!(pages, expected, "{flags:?}");
        assert!(earned(&shell, "EVENT_MN_LEAGUE_CHAMPION")?);
        assert!(!earned(&shell, "EVENT_MN_LEAGUE_RUN_ACTIVE")?);
        assert_eq!(shell.session().state().hall_of_fame.entries.len(), 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn fair_stamps_require_a_correct_choice_and_survive_a_return_visit() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    for (map, desk, stamp, answers, hints) in [
        (
            "MnFairBarn",
            "MnFairBarnVolunteer",
            "EVENT_MN_FAIR_BARN_STAMP",
            &[Menu(0, "BRUSH TAIL"), Menu(1, "BRUSH NECK")][..],
            &["MnBrushHintText"][..],
        ),
        (
            "MnFairDairy",
            "MnFairDairyDemonstrator",
            "EVENT_MN_FAIR_DAIRY_STAMP",
            &[Menu(1, "WARM TRAY"), Menu(0, "CHILL TRAY")],
            &["MnTrayHintText"],
        ),
        (
            "MnStateFairgrounds",
            "MnFairMidwayHost",
            "EVENT_MN_FAIR_MIDWAY_STAMP",
            &[
                Menu(1, "ICE"),
                Menu(2, "BUTTER"),
                Menu(0, "BUTTERMUSE"),
                Menu(1, "OATLET"),
            ],
            &["MnFairQuizHintText", "MnFairWhoHintText"],
        ),
    ] {
        place(&mut shell, map, &[])?;
        scene(&mut shell, map, desk, &[answers[0], Back])?;
        assert!(!earned(&shell, stamp)?);
        if answers.len() == 4 {
            scene(&mut shell, map, desk, &[answers[1], Back])?;
            assert!(!earned(&shell, stamp)?);
        }
        let pages = scene(&mut shell, map, desk, answers)?;
        for hint in hints {
            assert!(pages.iter().any(|p| p == hint), "{desk}: {pages:?}");
        }
        assert!(earned(&shell, stamp)?);
        scene(&mut shell, map, desk, &[])?;
        assert!(earned(&shell, stamp)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn ring_toss_allows_retries_and_holds_one_prize_for_a_full_bag() -> Result<()> {
    const MAP: &str = "MnStateFairgrounds";
    const HOST: &str = "MnFairGameHost";
    const WON: &str = "EVENT_MN_FAIR_GAME_PRIZE";
    const PENDING: &str = "EVENT_MN_FAIR_GAME_PENDING";
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    place_at(&mut shell, MAP, TilePosition::new(17, 26), &[])?;
    for answers in [&[YesNo(false)][..], &[YesNo(true), RingToss(false)]] {
        assert_eq!(
            scene(&mut shell, MAP, HOST, answers)?,
            ["MnFairGameInviteText", "MnFairGameEndText"]
        );
        assert!(!earned(&shell, WON)? && !earned(&shell, PENDING)?);
    }
    let win = [YesNo(true), RingToss(true)];
    let count = u16::try_from(ITEM_POCKET_CAPACITY)? * MAX_ITEM_STACK;
    shell.add_bag_item("POTION", count)?;
    assert_eq!(
        shell.session().state().bag.items.len(),
        ITEM_POCKET_CAPACITY
    );
    assert_eq!(
        scene(&mut shell, MAP, HOST, &win)?,
        ["MnFairGameInviteText", "MnFairGameBagText"]
    );
    assert!(!earned(&shell, WON)? && earned(&shell, PENDING)?);
    shell.remove_bag_item("POTION", MAX_ITEM_STACK)?;
    assert_eq!(scene(&mut shell, MAP, HOST, &[])?, ["MnFairGameWinText"]);
    assert!(earned(&shell, WON)? && !earned(&shell, PENDING)?);
    assert_eq!(
        scene(&mut shell, MAP, HOST, &win)?,
        ["MnFairGameRepeatText", "MnFairPracticeWinText"]
    );
    assert!(earned(&shell, WON)? && !earned(&shell, PENDING)?);
    let item = shell.runtime().data().item("FAIR_CORN_STICK")?;
    assert_eq!(shell.session().state().bag.quantity(item), 1);

    place_at(&mut shell, MAP, TilePosition::new(17, 26), &[])?;
    assert_eq!(
        scene(&mut shell, MAP, HOST, &win)?,
        ["MnFairGameInviteText", "MnFairGameWinText"]
    );
    assert!(earned(&shell, WON)? && !earned(&shell, PENDING)?);
    let item = shell.runtime().data().item("FAIR_CORN_STICK")?;
    assert_eq!(shell.session().state().bag.quantity(item), 1);
    Ok(())
}
