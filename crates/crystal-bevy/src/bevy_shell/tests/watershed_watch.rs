//! Focused post-title native verification, never a full campaign. The principal
//! test opens the actual earned 2603 Hall-of-Fame Continue save read-only, then
//! earns every new Watch event via ordinary input and crew transport.
use super::super::VisibleShellController;
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::winona::{at, continued, finish, load, press};
use anyhow::Result;
use crystal_core::input::GameButton::{self, *};
use crystal_runtime::CrystalRuntime;

const CHAMP: &str = "EVENT_MN_LEAGUE_CHAMPION";
const BRIEF: &str = "EVENT_MN_WATCH_BRIEF";
const DOCK: &str = "EVENT_MN_WATCH_DOCK";
const NET: &str = "EVENT_MN_WATCH_NET";
const FISH: &str = "EVENT_MN_WATCH_FISH";
const FEN: &str = "EVENT_MN_WATCH_FEN";
const NORTH: &str = "EVENT_MN_WATCH_NORTH";
const EAST: &str = "EVENT_MN_WATCH_EAST";
const BIRD: &str = "EVENT_MN_WATCH_BIRD";
const GROVE: &str = "EVENT_MN_WATCH_GROVE";
const WON: &str = "EVENT_MN_WATCH_SOREN";
const RESCUED: &str = "EVENT_MN_WATCH_RESCUED";
const DONE: &str = "EVENT_MN_WATCH_DONE";
const GIFT: &str = "EVENT_MN_WATCH_GIFT";
const CLINIC: &str = "MnElyPokecenter1F";
const DOCK_MAP: &str = "MnBoundaryWaters";
const FEN_MAP: &str = "MnLayeredFen";
const GROVE_MAP: &str = "MnStillrootGrove";
const WATCH: [&str; 13] = [
    BRIEF, DOCK, NET, FISH, FEN, NORTH, EAST, BIRD, GROVE, WON, RESCUED, DONE, GIFT,
];

fn capture(c: VisibleShellController, label: &str) -> Result<VisibleShellController> {
    super::minneapolis::capture(c, "NORTHSTAR_WATCH_ART", label)
}
fn step(c: &mut VisibleShellController, button: GameButton, map: &str, target: (i16, i16)) {
    for _ in 0..8 {
        press(c, button);
        let s = c.snapshot().expect("native Watch step");
        if (s.overworld.tile.x, s.overworld.tile.y) == target {
            break;
        }
    }
    at(c, map, target);
}
fn move_talk(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    stand: (i16, i16),
    direction: GameButton,
) {
    walk(c, r, stand);
    talk(c, direction);
}

#[test]
#[ignore = "requires 2603 pack and genuine earned Hall-of-Fame save in CRYSTAL_WATCH_POSTGAME_SAVE"]
fn watershed_watch_earned_rescues_battle_reward_and_continue() -> Result<()> {
    let (root, r) = load();
    let input = std::path::PathBuf::from(
        std::env::var_os("CRYSTAL_WATCH_POSTGAME_SAVE")
            .expect("genuine Hall of Fame Continue save"),
    );
    let original = std::fs::read(&input)?;
    let mut c = VisibleShellController::load_save(root.clone(), r.clone(), input.clone(), None)?;
    assert!(event(&c, CHAMP));
    assert_eq!(c.shell.shell.session().state().hall_of_fame.count, 1);
    for f in WATCH {
        assert!(
            !event(&c, f),
            "existing Champion must not receive new flags on load: {f}"
        );
    }
    let before = c.shell.shell.session().state().hall_of_fame.clone();
    at(&mut c, CLINIC, (3, 5));
    step(&mut c, Down, CLINIC, (3, 6));
    page(&mut c, "MnWatchBriefText");
    c = capture(c, "watch-01-ely-champion-brief")?;
    finish(&mut c);
    assert!(event(&c, BRIEF));
    super::rochester_earned::heal_party(&mut c, &r);
    move_talk(&mut c, &r, (5, 5), Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(
        !event(&c, DOCK),
        "declining crew transport must not grant a rescue"
    );
    move_talk(&mut c, &r, (5, 5), Up);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, DOCK_MAP, (17, 17));
    talk(&mut c, Right);
    page(&mut c, "MnWatchDockText");
    c = capture(c, "watch-02-boundary-net-brief")?;
    finish(&mut c);
    assert!(event(&c, DOCK));
    // Try the fish first, then decline and accept the net pickup.
    move_talk(&mut c, &r, (15, 16), Left);
    page(&mut c, "MnWatchFishWaitText");
    finish(&mut c);
    assert!(!event(&c, FISH));
    move_talk(&mut c, &r, (17, 17), Left);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, NET));
    assert!(c.shell.shell.session().state().bag.key_items.get("SURVEY_NET").is_none());
    move_talk(&mut c, &r, (17, 17), Left);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, NET));
    c = continued(c, &root, &r, "watch-net");
    assert_eq!(c.shell.shell.session().state().bag.key_items.get("SURVEY_NET"), Some(&1));
    move_talk(&mut c, &r, (15, 16), Left);
    page(&mut c, "MnWatchFishFreeText");
    c = capture(c, "watch-03-barbelisk-freed")?;
    finish(&mut c);
    assert!(event(&c, FISH));
    c = continued(c, &root, &r, "watch-fish");
    move_talk(&mut c, &r, (17, 17), Right);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, FEN_MAP, (38, 16));
    for (script,pos) in [
        ("MnWatchFenAnja",(38,17)),("MnWatchEastMarker",(35,17)),
        ("MnWatchNorthMarker",(29,14)),("MnWatchFenLoobit",(33,15)),
    ] {
        assert!(r.data().maps[FEN_MAP].objects.iter().any(|o|o.script==script && (o.x,o.y)==pos));
    }
    talk(&mut c, Down);
    page(&mut c, "MnWatchFenText");
    c = capture(c, "watch-04-fen-nesting-lane")?;
    super::winona::cinematic_read(&mut c,"MnWatchFenText",
        &["green flag", "just west of me", "east pool", "red one's northwest"]);
    assert!(event(&c, FEN));
    assert!(!event(&c,EAST) && !event(&c,NORTH) && !event(&c,BIRD));
    // Independent order: east first, north second. No progress merely entering.
    move_talk(&mut c, &r, (35, 16), Down);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, EAST) && !event(&c, NORTH) && !event(&c, BIRD));
    assert_eq!(c.shell.shell.session().state().bag.key_items.get("EAST_CORD"), Some(&1));
    assert!(c.shell.shell.session().state().bag.key_items.get("NORTH_CORD").is_none());
    move_talk(&mut c, &r, (29, 15), Up);
    choice(&mut c, true);
    page(&mut c, "MnWatchFenBothText");
    c = capture(c, "watch-05-both-markers")?;
    super::winona::cinematic_read(&mut c,"MnWatchFenBothText",
        &["KEY ITEMS", "LOOBIT landed in the clearing", "from the east"]);
    assert!(event(&c, NORTH) && !event(&c,BIRD));
    c = continued(c, &root, &r, "watch-both-markers");
    for key in ["SURVEY_NET", "NORTH_CORD", "EAST_CORD"] {
        assert_eq!(c.shell.shell.session().state().bag.key_items.get(key), Some(&1));
    }
    move_talk(&mut c, &r, (34, 15), Left);
    page(&mut c, "MnWatchFenFreeText");
    c = capture(c, "watch-06-loobit-safe")?;
    super::winona::cinematic_read(&mut c,"MnWatchFenFreeText",
        &["STILLROOT GROVE", "east entrance", "ride to the grove"]);
    assert!(event(&c, BIRD));
    move_talk(&mut c, &r, (38, 16), Down);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, GROVE_MAP, (16, 28));
    move_talk(&mut c, &r, (16, 25), Left);
    page(&mut c, "MnWatchGroveText");
    finish(&mut c);
    assert!(event(&c, GROVE));
    move_talk(&mut c, &r, (20, 20), Left);
    page(&mut c, "MnWatchGroveBirdWaitText");
    finish(&mut c);
    assert!(!event(&c, RESCUED));
    move_talk(&mut c, &r, (18, 18), Right);
    page(&mut c, "MnWatchSorenOffer");
    c = capture(c, "watch-07-collector-challenge")?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, WON));
    move_talk(&mut c, &r, (18, 18), Right);
    choice(&mut c, true);
    assert!(
        super::rochester_earned::try_battle(&mut c, &r, "MN_WATCH_SOREN", WON),
        "actual carried party must win Soren"
    );
    finish(&mut c);
    assert!(event(&c, WON));
    c = continued(c, &root, &r, "watch-soren-won");
    move_talk(&mut c, &r, (20, 20), Left);
    page(&mut c, "MnWatchGroveBirdFreeText");
    c = capture(c, "watch-08-grove-rescue")?;
    finish(&mut c);
    assert!(event(&c, RESCUED));
    let item = &r.data().items["LUCKY_EGG"];
    let quantity = c.shell.shell.session().state().bag.quantity(item);
    move_talk(&mut c, &r, (16, 25), Left);
    page(&mut c, "MnWatchGroveEndText");
    c = capture(c, "watch-09-watershed-steward")?;
    super::winona::finish_dialogue(&mut c, true); // choose return transport explicitly
    if c.snapshot()?.ui.pending_yes_no.is_some() {
        choice(&mut c, false);
        finish(&mut c);
    }
    assert!(event(&c, DONE));
    for key in ["SURVEY_NET", "NORTH_CORD", "EAST_CORD"] {
        assert!(c.shell.shell.session().state().bag.key_items.get(key).is_none());
    }
    assert!(
        event(&c, GIFT),
        "genuine earned bag must accept prize or retry after freeing slot"
    );
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        quantity + 1
    );
    c = continued(c, &root, &r, "watch-steward-complete");
    move_talk(&mut c, &r, (16, 25), Left);
    choice(&mut c, false);
    finish(&mut c);
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(item),
        quantity + 1,
        "reward cannot duplicate"
    );
    move_talk(&mut c, &r, (16, 25), Left);
    choice(&mut c, true);
    finish(&mut c);
    at(&mut c, CLINIC, (3, 5));
    assert!(WATCH.iter().all(|f| event(&c, f)));
    assert!(event(&c, CHAMP));
    assert_eq!(
        c.shell.shell.session().state().hall_of_fame,
        before,
        "Watch cannot alter Hall record"
    );
    c = continued(c, &root, &r, "watch-return-ely");
    assert!(WATCH.iter().all(|f| event(&c, f)));
    assert_eq!(
        std::fs::read(&input)?,
        original,
        "real earned evidence must not be rewritten"
    );
    Ok(())
}

#[test]
#[ignore = "requires current Northstar external pack"]
fn watershed_watch_pre_title_gates_and_legacy_ids() -> Result<()> {
    let (root, r) = load();
    let mut c = super::interior_life::fixture(&root, &r, CLINIC, (3, 5));
    step(&mut c, Down, CLINIC, (3, 6));
    finish(&mut c);
    assert!(WATCH.iter().all(|f| !event(&c, f)));
    // Existing original title and four receipt declarations retain preceding IDs.
    let constants = &r.data().story_event_script_constants.global;
    assert!(constants[BRIEF] > constants["EVENT_MN_R04_TRAINER_06"]);
    assert!(constants[BRIEF] > constants["EVENT_MN_N2_HOME_FINALE_SEEN"]);
    assert_eq!(
        WATCH
            .iter()
            .map(|f| constants[*f])
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        WATCH.len()
    );
    let grove = &r.data().maps[GROVE_MAP];
    assert!(grove.scripts.contains_key("MnAncientCheckTracks"));
    assert!(grove.scripts.contains_key("MnCupGroveRight"));
    assert!(
        r.data().maps["MnChampionAnnex"]
            .scripts
            .contains_key("MnCupEnterTrials")
    );
    Ok(())
}
