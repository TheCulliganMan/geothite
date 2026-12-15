//! Casey's training stops and the invitation in Ely.

use anyhow::Result;

use super::{
    Answer::{Back, Menu, YesNo},
    earned, place, scene, set, shell,
};

const HILL: &str = "EVENT_MN_CASEY_HILL";
const LAP: &str = "EVENT_MN_CASEY_RAN_BACK";
const PIER: &str = "EVENT_MN_CASEY_PIER";
const HORN: &str = "EVENT_MN_CASEY_HORN";
const FOUR: &str = "EVENT_MN_GYM_4_DEFEATED";
const SEVEN: &str = "EVENT_MN_GYM_7_DEFEATED";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn practice_only_counts_after_the_run_and_a_later_visit_retires_both_actors() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnMankato";
    let casey = "MN_CASEY_HILL";
    let callback = "MnCaseyHillVisitors";
    for (answer, back) in [
        (Back, false),
        (Menu(0, "CALL THE TIME"), false),
        (Menu(1, "CALL HIM BACK"), true),
    ] {
        place(&mut shell, map, &[])?;
        scene(&mut shell, map, callback, &[])?;
        scene(&mut shell, map, casey, &[YesNo(false)])?;
        assert!(!earned(&shell, HILL)?);
        let pages = scene(&mut shell, map, casey, &[YesNo(true), answer])?;
        assert!(pages.iter().any(|p| p == "MnCaseyRaceEndText"));
        assert!(earned(&shell, HILL)?);
        assert_eq!(earned(&shell, LAP)?, back);
        assert_eq!(scene(&mut shell, map, casey, &[])?, ["MnCaseyRestText"]);
        scene(&mut shell, map, callback, &[])?;
        let hidden = &shell.session().overworld().hidden_object_identifiers;
        assert!(hidden.contains(casey) && hidden.contains("MN_CASEY_GREYTAG"));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn the_pier_can_be_a_first_meeting_and_the_horn_needs_a_working_light() -> Result<()> {
    let mut shell = shell()?;
    let pier = "MnBrainerd";
    let casey = "MN_CASEY_PIER";
    for first in [true, false] {
        let flags: &[&str] = if first { &[FOUR] } else { &[FOUR, HILL] };
        place(&mut shell, pier, flags)?;
        scene(&mut shell, pier, "MnCaseyPierVisitors", &[])?;
        let pages = scene(&mut shell, pier, casey, &[Menu(0, "PULL IT TIGHT"), Back])?;
        assert!(pages.iter().any(|p| p == "MnCaseyTautText"));
        assert_eq!(pages.iter().any(|p| p == "MnCaseyRememberText"), !first);
        assert!(!earned(&shell, PIER)?);
        scene(&mut shell, pier, casey, &[Menu(1, "LEAVE SLACK")])?;
        assert!(earned(&shell, PIER)?);
        assert_eq!(scene(&mut shell, pier, casey, &[])?, ["MnCaseyTiedText"]);
    }
    let harbor = "MnGrandMarais";
    let casey = "MN_CASEY_HARBOR";
    place(&mut shell, harbor, &[SEVEN])?;
    scene(&mut shell, harbor, "MnCaseyHarborVisitors", &[])?;
    assert_eq!(scene(&mut shell, harbor, casey, &[])?, ["MnCaseyFogText"]);
    set(&mut shell, "EVENT_MN_GRAND_MARAIS_SIGNAL")?;
    scene(&mut shell, harbor, casey, &[YesNo(false)])?;
    assert!(!earned(&shell, HORN)?);
    scene(&mut shell, harbor, casey, &[YesNo(true)])?;
    assert!(earned(&shell, HORN)?);
    assert_eq!(scene(&mut shell, harbor, casey, &[])?, ["MnCaseyHomeText"]);
    assert_eq!(
        scene(&mut shell, harbor, "MnGrandMaraisHarborChild", &[])?,
        ["MnCaseyChildText"]
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn casey_only_visits_one_training_stop_and_ely_waits_for_the_title() -> Result<()> {
    let mut shell = shell()?;
    let stops = [
        ("MnMankato", "MnCaseyHillVisitors", "MN_CASEY_HILL"),
        ("MnBrainerd", "MnCaseyPierVisitors", "MN_CASEY_PIER"),
        ("MnGrandMarais", "MnCaseyHarborVisitors", "MN_CASEY_HARBOR"),
        ("MnEly", "MnElyPodium", "MN_ELY_CASEY"),
    ];
    for (flags, visible) in [
        (&[][..], Some("MnMankato")),
        (&[FOUR][..], Some("MnBrainerd")),
        (&[FOUR, SEVEN][..], Some("MnGrandMarais")),
        (&[FOUR, SEVEN, HORN][..], None),
        (&[RESTORED][..], None),
        (&[TITLE, RESTORED][..], Some("MnEly")),
    ] {
        for (map, label, actor) in stops {
            place(&mut shell, map, flags)?;
            scene(&mut shell, map, label, &[])?;
            let hidden = &shell.session().overworld().hidden_object_identifiers;
            assert_eq!(
                !hidden.contains(actor),
                Some(map) == visible,
                "{flags:?} {map}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn ely_replays_the_chosen_dedication_and_the_crowd_remembers() -> Result<()> {
    const CHEER: &str = "EVENT_MN_ELY_CHEER";
    const CREW: &str = "EVENT_MN_ELY_CREW";
    const HOME: &str = "EVENT_MN_ELY_HOME";
    let mut shell = shell()?;
    let map = "MnEly";
    let casey = "MN_ELY_CASEY";
    for (index, (title, text)) in [
        ("MY TEAM", "MnElyTeamLapText"),
        ("THE CREW", "MnElyCrewLapText"),
        ("HOME", "MnElyHomeLapText"),
    ]
    .into_iter()
    .enumerate()
    {
        place(&mut shell, map, &[RESTORED, TITLE])?;
        for label in ["MnElyGrandstand", "MnElyPodium"] {
            scene(&mut shell, map, label, &[])?;
        }
        scene(&mut shell, map, casey, &[Back])?;
        assert!(!earned(&shell, CHEER)?);
        assert_eq!(
            scene(&mut shell, map, "MN_ELY_NELL", &[])?,
            ["MnElyNellText"]
        );
        let pages = scene(&mut shell, map, casey, &[Menu(index, title)])?;
        assert!(pages.iter().any(|p| p == text));
        assert!(earned(&shell, CHEER)?);
        assert_eq!(earned(&shell, CREW)?, index == 1);
        assert_eq!(earned(&shell, HOME)?, index == 2);
        assert_eq!(
            scene(&mut shell, map, casey, &[])?,
            [text, "MnElyOvationText"]
        );
        assert_eq!(
            scene(&mut shell, map, "MN_ELY_NELL", &[])?,
            ["MnElyNellAfterText"]
        );
    }
    Ok(())
}
