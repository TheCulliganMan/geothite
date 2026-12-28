//! Local optional post-title field expedition, never a complete campaign.
//! Earlier legendary sighting receipts are explicitly synthetic; native
//! survey choices, fight, and prize are subsequently earned through input.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{collision, fixture};
use super::minneapolis::capture;
use super::northstar_ice_lair::{choice, event, page, talk};
use super::winona::{continued, finish, load, press};
use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::{
    input::GameButton::{self, *},
    models::Dv,
};
use crystal_runtime::CrystalRuntime;

const MAP: &str = "MnChampionSurvey";
const CURATOR: &str = "MnCupSurveyCurator";
const CHAMP: &str = "EVENT_MN_LEAGUE_CHAMPION";
const GROVE: &str = "EVENT_MN_SURVEY_GROVE";
const TALE: &str = "EVENT_MN_SURVEY_TALE";
const WON: &str = "EVENT_MN_CUP_FIELD_ROWE_WON";
const GIFT: &str = "EVENT_MN_CUP_FIELD_ROWE_GIFT";
const SIGHT: [&str; 3] = [
    "EVENT_MN_ANCIENT_MIRE_TRACKS_READ",
    "EVENT_MN_TALL_TALE_OX_REVEALED",
    "EVENT_MN_TALL_TALE_CAMP_KEEPER_REVEALED",
];
const CAUGHT: [&str; 3] = [
    "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT",
    "EVENT_MN_TALL_TALE_BABEHEMOTH_CAUGHT",
    "EVENT_MN_TALL_TALE_BUNJANT_CAUGHT",
];

fn seed(c: &mut VisibleShellController, flags: &[&str]) -> Result<()> {
    for f in flags {
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(f, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(())
}
fn beside(
    root: &AssetRoot,
    r: &CrystalRuntime,
    flags: &[&str],
) -> Result<(VisibleShellController, GameButton)> {
    let room = &r.data().maps[MAP];
    let a = room
        .objects
        .iter()
        .find(|a| a.script == CURATOR)
        .context("curator field actor")?;
    let (x, y) = (a.x as i16, a.y as i16);
    for (point, face) in [
        ((x, y + 1), Up),
        ((x - 1, y), Right),
        ((x + 1, y), Left),
        ((x, y - 1), Down),
    ] {
        if collision(r, room, point) != Some("FLOOR")
            || room
                .objects
                .iter()
                .any(|a| (a.x as i16, a.y as i16) == point)
        {
            continue;
        }
        let mut c = fixture(root, r, MAP, point);
        seed(&mut c, flags)?;
        press(&mut c, face);
        if c.shell
            .shell
            .current_overworld_interaction_checked()?
            .is_some_and(|i| i.script == CURATOR)
        {
            return Ok((c, face));
        }
    }
    anyhow::bail!("no visible native curator approach");
}
fn select(c: &mut VisibleShellController, index: usize) -> Result<()> {
    for _ in 0..100 {
        if c.snapshot()?
            .ui
            .menu
            .as_ref()
            .is_some_and(|m| m.window_open)
        {
            for _ in 0..index {
                press(c, Down);
            }
            press(c, A);
            return Ok(());
        }
        press(c, A);
    }
    anyhow::bail!("native survey menu never opened");
}
fn art(c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    capture(c, "NORTHSTAR_FIELD_EXPEDITION_ART", label)
}
#[test]
#[ignore = "requires current Northstar Champion expedition rooms; native local return path"]
fn field_expedition_return_uses_lobby_challenger_and_annex_east_desk() -> Result<()> {
    let (root,r)=load();
    for (map,label,pos) in [
        ("MnLeagueLobby","MnLeagueChallenger",(20,13)),
        ("MnChampionAnnex","MnCupFieldDesk",(22,6)),
        (MAP,CURATOR,(14,6)),
    ] {
        let actor=r.data().maps[map].objects.iter().find(|o|o.script==label).context("real return contact")?;
        assert_eq!((actor.x,actor.y),pos);
    }
    let mut c=fixture(&root,&r,"MnLeagueLobby",(20,14));
    seed(&mut c,&[CHAMP])?;
    talk(&mut c,Up);
    page(&mut c,"MnCupLobbyOffer");
    choice(&mut c,true);
    finish(&mut c);
    super::winona::at(&mut c,"MnChampionAnnex",(13,18));
    super::northstar_ice_lair::walk(&mut c,&r,(22,7));
    talk(&mut c,Up);
    page(&mut c,"MnCupFieldOffer");
    choice(&mut c,true);
    finish(&mut c);
    super::winona::at(&mut c,MAP,(13,18));
    super::northstar_ice_lair::walk(&mut c,&r,(14,7));
    talk(&mut c,Up);
    super::winona::cinematic_read(&mut c,"MnCupSurveyIntro",
        &["LEAGUE lobby","southeast challenger","ANNEX","east desk","FIELD STATION"]);
    assert!(!event(&c,GROVE) && !event(&c,TALE) && !event(&c,WON));
    Ok(())
}

#[test]
#[ignore = "requires integrated Northstar pack; synthetic local prior legendary sightings, no campaign replay"]
fn postgame_survey_observation_reports_and_native_rowe_battle() -> Result<()> {
    let (root, r) = load();
    let constants = &r.data().story_event_script_constants.global;
    assert!(constants[WON] > constants["EVENT_MN_WQN_LIGHT_MARAIS"]);
    assert!(constants[GIFT] > constants[WON]);
    let (mut c, face) = beside(&root, &r, &[])?;
    talk(&mut c, face);
    page(&mut c, "MnFieldBeforeTitleText");
    finish(&mut c);
    assert!(!event(&c, WON));
    let (mut c, face) = beside(&root, &r, &[CHAMP])?;
    talk(&mut c, face);
    page(&mut c, "MnCupSurveyIntro");
    c = art(c, "survey-01-visible-field-lead")?;
    super::winona::cinematic_read(&mut c, "MnCupSurveyIntro",
        &["Route 8", "STILLROOT GROVE", "VERGLOOM", "No catch needed", "LEAGUE lobby", "southeast challenger", "ANNEX", "east desk", "FIELD STATION"]);
    assert!(!event(&c, GROVE));
    seed(&mut c, &[SIGHT[0]])?;
    talk(&mut c, face);
    select(&mut c, 1)?;
    page(&mut c, "MnCupSurveyWrong");
    finish(&mut c);
    assert!(!event(&c, GROVE));
    talk(&mut c, face);
    select(&mut c, 0)?;
    page(&mut c, "MnCupSurveyTaleIntro");
    super::winona::cinematic_read(&mut c,"MnCupSurveyTaleIntro",
        &["TALL TALE TRAIL","No catch needed","LEAGUE lobby","challenger","ANNEX","east desk","FIELD STATION"]);
    assert!(event(&c, GROVE) && !event(&c, TALE));
    seed(&mut c, &[SIGHT[1]])?;
    talk(&mut c, face);
    page(&mut c, "MnCupSurveyTaleIntro");
    finish(&mut c);
    assert!(
        !event(&c, TALE),
        "one guardian sighting is not a finished field report"
    );
    seed(&mut c, &[SIGHT[2]])?;
    talk(&mut c, face);
    select(&mut c, 1)?;
    page(&mut c, "MnCupSurveyDone");
    c = art(c, "survey-02-three-sightings-submitted")?;
    super::winona::cinematic_read(&mut c, "MnCupSurveyDone",
        &["Three rare POKEMON", "two trails", "PP UP", "If you want one more challenge"]);
    assert!(event(&c, TALE));
    assert!(CAUGHT.iter().all(|f| !event(&c, f)));
    // A valid post-title fixture has all eight real badges, not just the
    // Champion event receipt. Badge 8 permits traded partners at any
    // level, and the earlier badges also grant their native battle boosts.
    c.shell.shell.session_mut().state_mut().badges.johto = [true; 8];
    mark_runtime_snapshot_dirty(&mut c.shell);
    c = continued(c, &root, &r, "field-survey-reports");
    assert_eq!(c.shell.shell.session().state().badges.johto, [true; 8]);
    let player_id = c.shell.shell.session().state().player_id;
    // Explicitly synthetic high-level native legal party isolates the new
    // encounter and reward mechanics, not the difficulty tuning.
    for s in [
        "CONTRAKETT",
        "VOYAGEAR",
        "VERNACAPE",
        "MUSKETUNGE",
        "OBELURK",
    ] {
        c.shell.shell.add_party_pokemon(
            s,
            85,
            None,
            None,
            "CHRIS",
            player_id,
            Dv::from_non_hp(13, 13, 13, 13),
        )?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let initial_party = c.snapshot()?.party;
    for slot in &initial_party.slots {
        for learned in &slot.pokemon.moves {
            let native = &r.data().moves[&learned.name];
            assert!(!matches!(native.effect.as_str(),
                "BATON_PASS" | "METRONOME" | "MIRROR_MOVE" | "SLEEP_TALK" | "ASSIST"),
                "legal field fixture cannot use a called/switch move: {}", learned.name);
        }
    }
    let item = &r.data().items["LEFTOVERS"];
    let before = c.shell.shell.session().state().bag.quantity(item);
    talk(&mut c, face);
    page(&mut c, "MnFieldRoweOffer");
    c = art(c, "survey-03-rowe-battle-offer")?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, WON));
    talk(&mut c, face);
    choice(&mut c, true);
    assert!(
        super::rochester_earned::try_battle(&mut c, &r, "MN_CUP_FIELD_ROWE", WON),
        "actual trainer battle victory"
    );
    finish(&mut c);
    assert!(event(&c, WON) && !event(&c, GIFT));
    talk(&mut c, face);
    finish(&mut c);
    assert!(event(&c, GIFT));
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    c = continued(c, &root, &r, "field-survey-reward");
    talk(&mut c, face);
    page(&mut c, "MnFieldRowePrizeDoneText");
    c = art(c, "survey-04-keeper-finale")?;
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        before + 1
    );
    assert!(CAUGHT.iter().all(|f| !event(&c, f)));
    Ok(())
}
#[test]
#[ignore = "requires integrated Northstar pack; local legacy report checkpoint"]
fn postgame_survey_legacy_captures_still_report_and_existing_prize_unchanged() -> Result<()> {
    let (root, r) = load();
    let (mut c, face) = beside(&root, &r, &[CHAMP, CAUGHT[0], CAUGHT[1], CAUGHT[2]])?;
    talk(&mut c, face);
    select(&mut c, 0)?;
    finish(&mut c);
    talk(&mut c, face);
    select(&mut c, 1)?;
    finish(&mut c);
    assert!(event(&c, GROVE) && event(&c, TALE) && !event(&c, WON));
    assert!(SIGHT.iter().all(|f| !event(&c, f)));
    let room = &r.data().maps[MAP];
    let clerk = &room.scripts["MnCupSurveyPrizePrize"];
    assert!(
        clerk
            .as_array()
            .unwrap()
            .iter()
            .any(|op| op["command"] == "giveitem"
                && op["args"][0] == "PP_UP"
                && op["args"][1] == "3")
    );
    Ok(())
}
