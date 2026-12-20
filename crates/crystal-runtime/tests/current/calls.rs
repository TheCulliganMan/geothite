//! There is only one decision on the clinic line. The shelter needs none.
use super::{
    Answer::{Back, Menu},
    earned, place, scene, shell,
};
use anyhow::Result;

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn any_single_answer_gets_iver_out_and_keeps_the_right_memory() -> Result<()> {
    let mut shell = shell()?;
    let clinic = "MnRochesterPokecenter1F";
    // The earlier Current archives have their own ending. Trails and its
    // descendants share the revised interruption on all four input paths.
    let runtime = shell.runtime();
    if runtime
        .modpack()
        .id()
        .split('+')
        .any(|id| id == crystal_assets::northstar_friend::TRAILS)
    {
        let ending = &runtime.data().maps[clinic].script_text_bodies["MnLifeCutText"];
        let lines = ending
            .commands
            .iter()
            .filter_map(|op| op.args.first())
            .map(|line| line.trim_matches('"'))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(lines.contains("ELLIS: IVER's out!"));
        assert!(lines.contains("VOSS: ELLIS! Don't count IVER!"));
        assert!(lines.contains("Find JO, ELLIS's partner. Ask if ELLIS made it home."));
    }
    for (answer, end) in [
        (Menu(0, "SHOUT IVER!"), "MnLifeFoundText"),
        (Menu(1, "WHISTLE TWICE"), "MnLifeEchoText"),
        (Menu(2, "LET IVY TALK"), "MnLifeAssistText"),
        (Back, "MnLifeAssistText"),
    ] {
        place(
            &mut shell,
            clinic,
            &["EVENT_MN_STARTER_RECEIVED", "EVENT_MN_R01_PARCEL_RECEIVED"],
        )?;
        let pages = scene(&mut shell, clinic, "MN_ROCHESTER_RECIPIENT", &[answer])?;
        assert!(pages.iter().any(|p| p == end));
        assert!(pages.iter().any(|p| p == "MnLifeCutText"));
        assert!(earned(&shell, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL")?);
        assert_eq!(
            earned(&shell, "EVENT_MN_CALLED_IVER")?,
            end == "MnLifeFoundText"
        );
        assert_eq!(
            earned(&shell, "EVENT_MN_WHISTLED_TO_IVER")?,
            end == "MnLifeEchoText"
        );
        let repeat = scene(&mut shell, clinic, "MN_ROCHESTER_RECIPIENT", &[])?;
        assert!(!repeat.iter().any(|p| p == "MnLifeCutText"));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn the_assistant_opens_the_hatch_after_hale_and_can_finish_an_older_save() -> Result<()> {
    let mut shell = shell()?;
    let shelter = "MnBoundaryWatersSurveyShelter";
    const RADIO: &str = "MN_BOUNDARY_SURVEY_RECEIVER";
    const OPEN: &str = "EVENT_MN_ARC_LINK_SENT";
    place(&mut shell, shelter, &["EVENT_MN_LIGHTHOUSE_SIGNAL"])?;
    scene(&mut shell, shelter, RADIO, &[])?;
    assert!(!earned(&shell, OPEN)?);
    for script in [
        "MnBoundarySurveyChiefAfter",
        "MN_BOUNDARY_SURVEY_ASSISTANT",
        RADIO,
    ] {
        place(
            &mut shell,
            shelter,
            &[
                "EVENT_MN_LIGHTHOUSE_SIGNAL",
                "EVENT_MN_SURVEY_CHIEF_DEFEATED",
            ],
        )?;
        let pages = scene(&mut shell, shelter, script, &[])?;
        assert!(pages.iter().any(|p| p == "MnArcLinkText"));
        assert!(earned(&shell, OPEN)?);
        assert_eq!(shell.session().overworld().map.metatile_at(6, 4), Some(10));
        assert_eq!(
            scene(&mut shell, shelter, RADIO, &[])?,
            ["MnArcLinkAfterText"]
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn finn_repeats_the_next_control_and_ivy_catches_a_mistimed_pull() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnBoundaryIntake";
    place(&mut shell, map, &["EVENT_MN_VERDIGRIM_DRILL_STOPPED"])?;
    for speaker in ["MnArcIntakeStop", "MnArcFinalAfter"] {
        assert_eq!(
            scene(&mut shell, map, speaker, &[])?,
            ["MnFlowFinnOutletText"]
        );
    }
    super::set(&mut shell, "EVENT_MN_VERDIGRIM_OUTLET_CLOSED")?;
    for speaker in ["MnArcIntakeStop", "MnVerdigrimOutlet", "MnArcFinalAfter"] {
        assert_eq!(
            scene(&mut shell, map, speaker, &[])?,
            ["MnFlowFinnBypassText"]
        );
    }
    let tug = Menu(0, "PULL THE ROPE");
    let wait = Menu(1, "WAIT");
    for (memory, answers, response) in [
        ("EVENT_MN_CALLED_IVER", vec![tug], "MnLifeLiftText"),
        (
            "EVENT_MN_WHISTLED_TO_IVER",
            vec![tug, wait],
            "MnLifeAgainText",
        ),
        (
            "EVENT_MN_WHISTLED_TO_IVER",
            vec![wait, tug],
            "MnLifeHaulText",
        ),
    ] {
        place(&mut shell, map, &[memory])?;
        let pages = scene(&mut shell, map, "MnLifeRope", &answers)?;
        assert!(pages.iter().any(|page| page == response));
        assert_eq!(
            pages.last().expect("Iver reaches the steps"),
            "MnLifeHaulText"
        );
    }
    place(&mut shell, map, &[])?;
    let help = scene(&mut shell, map, "MnLifeRope", &[Back])?;
    assert_eq!(help.last().expect("Ivy helps Iver"), "MnLifeHelpText");
    Ok(())
}
