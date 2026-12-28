//! Four local post-title receipt boundaries. Prior victories and a full
//! ordinary pocket are explicit fixture inputs; grants, refusal, retry,
//! interruption and repeat visits are all actual production input.
use super::super::{VisibleShellController, mark_runtime_snapshot_dirty};
use super::interior_life::{collision, fixture, fixture_at_tile};
use super::northstar_ice_lair::{choice, event, page, talk, walk};
use super::winona::{at, continued, finish, finish_dialogue, load, press};
use anyhow::{Context, Result};
use crystal_assets::AssetRoot;
use crystal_core::{
    input::GameButton::{self, *},
    models::{
        Dv,
        bag::ITEM_POCKET_CAPACITY,
        item::{ITEM_POCKET_ITEM, is_mail_item_id},
    },
};
use crystal_runtime::CrystalRuntime;

const CHAMP: &str = "EVENT_MN_LEAGUE_CHAMPION";
const GROVE: &str = "EVENT_MN_SURVEY_GROVE";
const TALE: &str = "EVENT_MN_SURVEY_TALE";

struct Prize {
    map: &'static str,
    actor: &'static str,
    item: &'static str,
    count: u16,
    flag: &'static str,
    prior: &'static [&'static str],
    full: &'static str,
    given: &'static str,
    watch: bool,
}
const PRIZES: [Prize; 4] = [
    Prize {
        map: "MnChampionAnnex",
        actor: "MnCupPrize",
        item: "SCOPE_LENS",
        count: 1,
        flag: "EVENT_MN_CUP_PRIZE",
        prior: &[
            CHAMP,
            "EVENT_MN_CUP_VAREL",
            "EVENT_MN_CUP_BRANNIC",
            "EVENT_MN_CUP_NOREK",
            "EVENT_MN_CUP_REED",
        ],
        full: "MnCupPrizeFullText",
        given: "MnCupPrizeGivenText",
        watch: false,
    },
    Prize {
        map: "MnChampionSurvey",
        actor: "MnCupSurveyPrize",
        item: "PP_UP",
        count: 3,
        flag: "EVENT_MN_SURVEY_PRIZE",
        prior: &[CHAMP, GROVE, TALE],
        full: "MnCupSurveyPrizeFullText",
        given: "MnCupSurveyPrizeGivenText",
        watch: false,
    },
    Prize {
        map: "MnChampionSurvey",
        actor: "MnCupSurveyCurator",
        item: "LEFTOVERS",
        count: 1,
        flag: "EVENT_MN_CUP_FIELD_ROWE_GIFT",
        prior: &[CHAMP, GROVE, TALE, "EVENT_MN_CUP_FIELD_ROWE_WON"],
        full: "MnFieldRowePrizeFullText",
        given: "MnFieldRowePrizeGivenText",
        watch: false,
    },
    Prize {
        map: "MnStillrootGrove",
        actor: "MnWatchGroveAnja",
        item: "LUCKY_EGG",
        count: 1,
        flag: "EVENT_MN_WATCH_GIFT",
        prior: &[
            CHAMP,
            "EVENT_MN_WATCH_BRIEF",
            "EVENT_MN_WATCH_DOCK",
            "EVENT_MN_WATCH_NET",
            "EVENT_MN_WATCH_FISH",
            "EVENT_MN_WATCH_FEN",
            "EVENT_MN_WATCH_NORTH",
            "EVENT_MN_WATCH_EAST",
            "EVENT_MN_WATCH_BIRD",
            "EVENT_MN_WATCH_GROVE",
            "EVENT_MN_WATCH_SOREN",
            "EVENT_MN_WATCH_RESCUED",
            "EVENT_MN_WATCH_DONE",
        ],
        full: "MnWatchFullText",
        given: "MnWatchPrizeGivenText",
        watch: true,
    },
];

fn setup_flags(c: &mut VisibleShellController, r: &CrystalRuntime, p: &Prize) -> Result<()> {
    let s = c.shell.shell.session_mut().state_mut();
    for &f in p.prior {
        s.flags.set_event_flag(f, true)?;
    }
    // One synthetic ordinary partner keeps the local save representative.
    assert!(
        s.storage
            .party
            .add_pokemon(r.data().create_pokemon("POUCHID", 35, Dv::default())?)
    );
    s.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(())
}
fn setup(
    root: &AssetRoot,
    r: &CrystalRuntime,
    p: &Prize,
) -> Result<(VisibleShellController, GameButton)> {
    if p.watch {
        // Anja is correctly callback-hidden before the rescue. Seed the
        // prior local receipts outside the grove, then enter normally.
        let mut c = fixture_at_tile(root, r, "MnR08C00R00", (58, 22));
        setup_flags(&mut c, r, p)?;
        talk(&mut c, Up);
        choice(&mut c, true);
        finish(&mut c);
        at(&mut c, p.map, (16, 28));
        walk(&mut c, r, (16, 25));
        assert!(
            c.snapshot()?
                .visible_objects
                .iter()
                .any(|o| o.object_identifier.as_deref() == Some(p.actor))
        );
        return Ok((c, Left));
    }
    let room = &r.data().maps[p.map];
    let actor = room
        .objects
        .iter()
        .find(|a| a.script == p.actor)
        .context("native prize actor")?;
    let (x, y) = (actor.x as i16, actor.y as i16);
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
        let mut c = fixture(root, r, p.map, point);
        setup_flags(&mut c, r, p)?;
        press(&mut c, face);
        if c.shell
            .shell
            .current_overworld_interaction_checked()?
            .is_some_and(|i| i.script == p.actor)
        {
            return Ok((c, face));
        }
    }
    anyhow::bail!("no actual prize approach {}/{}", p.map, p.actor);
}
fn stop(c: &mut VisibleShellController, watch: bool) {
    if watch {
        finish_dialogue(c, true);
        if c.snapshot()
            .expect("Watch return option")
            .ui
            .pending_yes_no
            .is_some()
        {
            choice(c, false);
            finish(c);
        }
    } else {
        finish(c);
    }
}
fn quantity(c: &VisibleShellController, r: &CrystalRuntime, p: &Prize) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items[p.item])
}
#[test]
#[ignore = "requires current Champion Cup rooms and native post-title prize"]
fn champion_cup_prize_clue_and_two_south_doors_reach_the_actual_clerk() -> Result<()> {
    let (root,r)=load();
    let final_room=&r.data().maps["MnChampionFinal"];
    let words=final_room.script_text_bodies["MnCupReedWin"].commands.iter()
        .filter(|op|["text","line","para"].contains(&op.command.as_str()))
        .flat_map(|op|op.args.iter().map(|arg|arg.trim_matches('"')))
        .collect::<Vec<_>>().join(" ");
    for clue in ["south door here","south door of the TRIAL HALL",
        "east side of the ANNEX","SCOPE LENS"] {
        assert!(words.contains(clue),"missing {clue}: {words}");
    }
    assert!(final_room.scripts["MnCupReedReady"].as_array().context("actual final battle")?
        .iter().any(|op|op["command"]=="jumptext"&&op["args"][0]=="MnCupReedWin"));
    let mut c=fixture(&root,&r,"MnChampionFinal",(13,18));
    let prize=&PRIZES[0];
    setup_flags(&mut c,&r,prize)?;
    assert_eq!(quantity(&c,&r,prize),0);
    assert!(!event(&c,prize.flag));
    super::winona::travel(&mut c,Down,"MnChampionTrials",(13,2));
    walk(&mut c,&r,(13,18));
    super::winona::travel(&mut c,Down,"MnChampionAnnex",(13,2));
    assert!(!event(&c,prize.flag));
    let actor=r.data().maps[prize.map].objects.iter().find(|o|o.script==prize.actor)
        .context("actual east prize clerk")?;
    assert_eq!((actor.x,actor.y),(20,12));
    walk(&mut c,&r,(20,13));
    talk(&mut c,Up);
    page(&mut c,prize.given);
    assert!(event(&c,prize.flag));
    assert_eq!(quantity(&c,&r,prize),1);
    finish(&mut c);
    talk(&mut c,Up);
    finish(&mut c);
    assert_eq!(quantity(&c,&r,prize),1);
    Ok(())
}

#[test]
#[ignore = "requires integrated Northstar pack, four local prize fixtures and real save Continue; no campaign replay"]
fn postgame_prizes_full_bag_retry_atomic_first_receipt_and_continue() -> Result<()> {
    let (root, r) = load();
    for p in &PRIZES {
        let (mut c, face) = setup(&root, &r, p)?;
        let item = &r.data().items[p.item];
        assert_eq!(item.pocket, ITEM_POCKET_ITEM);
        assert!(!event(&c, p.flag));
        // Full pocket, explicitly excluding the reward, so no available
        // stack slot can accept any of the four native reward amounts.
        let bag = &mut c.shell.shell.session_mut().state_mut().bag;
        bag.items.clear();
        for (id, other) in r
            .data()
            .items
            .iter()
            .filter(|(id, i)| {
                i.pocket == ITEM_POCKET_ITEM && id.as_str() != p.item && !is_mail_item_id(id)
            })
            .take(ITEM_POCKET_CAPACITY)
        {
            assert!(
                bag.add_item(other, 1)
                    .unwrap_or_else(|e| panic!("fixture item {id}: {e}"))
            );
        }
        assert_eq!(bag.items.len(), ITEM_POCKET_CAPACITY);
        let full = bag.clone();
        mark_runtime_snapshot_dirty(&mut c.shell);
        talk(&mut c, face);
        page(&mut c, p.full);
        finish(&mut c);
        assert_eq!(c.shell.shell.session().state().bag, full);
        assert_eq!(quantity(&c, &r, p), 0);
        assert!(!event(&c, p.flag));
        // Capacity change only; real retry performs the grant.
        let bag = &mut c.shell.shell.session_mut().state_mut().bag;
        let drop = bag.items.keys().next().context("full item pocket")?.clone();
        assert!(
            bag.remove_item(&r.data().items[&drop], 1)
                .expect("fixture frees one ordinary pocket slot")
        );
        mark_runtime_snapshot_dirty(&mut c.shell);
        assert_eq!(quantity(&c, &r, p), 0);

        talk(&mut c, face);
        let mut reached = false;
        for _ in 0..96 {
            // Observe each native input boundary. Item and flag must either
            // both be absent or both present, never the historical verbose
            // field notice with an uncommitted claim receipt.
            let q = quantity(&c, &r, p);
            assert_eq!(
                q == p.count,
                event(&c, p.flag),
                "{} grant/receipt atomic boundary",
                p.item
            );
            assert!(q == 0 || q == p.count);
            let s = c.snapshot()?;
            if s.ui.text.as_ref().is_some_and(|t| t.label == p.given) {
                assert_eq!(q, p.count);
                assert!(event(&c, p.flag));
                reached = true;
                break;
            }
            press(&mut c, A);
        }
        assert!(reached, "{} explicit first receipt absent", p.item);
        // Save ON the confirmation page, exactly where verbosegiveitem
        // formerly yielded before setevent. A real Continue retains both.
        c = continued(c, &root, &r, &format!("atomic-postgame-{}-receipt", p.item));
        assert_eq!(quantity(&c, &r, p), p.count);
        assert!(event(&c, p.flag));
        stop(&mut c, p.watch);
        c = continued(c, &root, &r, &format!("atomic-postgame-{}-done", p.item));
        talk(&mut c, face);
        stop(&mut c, p.watch);
        assert_eq!(quantity(&c, &r, p), p.count, "{} repeated gift", p.item);
        assert!(event(&c, p.flag));
    }
    Ok(())
}
