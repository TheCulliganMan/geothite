//! Each discovery is permanent even when the item pocket is full.

use anyhow::{Context, Result, ensure};
use crystal_core::models::bag::{Bag, ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};
use crystal_runtime::RuntimeGameShell;

use super::Answer::{Back, Menu, YesNo};
use super::{Answer, earned, place, scene, set, shell, shell_for};

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

struct Gift {
    item: &'static str,
    receipt: &'static str,
    grant: &'static str,
    repeat: &'static str,
}

fn retry_gift(
    shell: &mut RuntimeGameShell,
    map: &str,
    source: &str,
    answers: &[Answer],
    gift: Gift,
) -> Result<()> {
    let potion = shell.runtime().data().item("POTION")?;
    let mut bag = Bag::default();
    let count = u16::try_from(ITEM_POCKET_CAPACITY)? * MAX_ITEM_STACK;
    ensure!(bag.add_item(potion, count).map_err(anyhow::Error::msg)?);
    shell.session_mut().state_mut().bag = bag;
    let pages = scene(shell, map, source, answers)?;
    assert_eq!(
        pages.last().context("full pocket")?,
        &format!("{}FullText", gift.grant)
    );
    assert!(!earned(shell, gift.receipt)?);
    let mut bag = shell.session().state().bag.clone();
    let potion = shell.runtime().data().item("POTION")?;
    ensure!(
        bag.remove_item(potion, MAX_ITEM_STACK)
            .map_err(anyhow::Error::msg)?
    );
    shell.session_mut().state_mut().bag = bag;
    // No second answer, announcement or animation should be required.
    assert_eq!(
        scene(shell, map, source, &[])?,
        [format!("{}Text", gift.grant)]
    );
    assert!(earned(shell, gift.receipt)?);
    assert_eq!(scene(shell, map, source, &[])?, [gift.repeat]);
    let item = shell.runtime().data().item(gift.item)?;
    assert_eq!(shell.session().state().bag.quantity(item), 1);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_lake_prizes_wait_for_space_and_keep_the_original_receipts() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let lake = "MnLeechLake";
    place(
        &mut shell,
        lake,
        &["EVENT_MN_LOON_NORTH", "EVENT_MN_LOON_ISLAND"],
    )?;
    retry_gift(
        &mut shell,
        lake,
        "MnLoonListener",
        &[Menu(1, "ONE AND AN ECHO")],
        Gift {
            item: "BRIGHTPOWDER",
            receipt: "EVENT_MN_LOON_CHARM",
            grant: "MnLoonCharm",
            repeat: "MnLoonTogetherText",
        },
    )?;
    let lake = "MnMilleLacs";
    place(
        &mut shell,
        lake,
        &[
            "EVENT_MN_LAKE_DERBY",
            "EVENT_MN_LAKE_KEYPOUT",
            "EVENT_MN_LAKE_CRAPPELLER",
        ],
    )?;
    retry_gift(
        &mut shell,
        lake,
        "MnLakeJudge",
        &[],
        Gift {
            item: "FOCUS_BAND",
            receipt: "EVENT_MN_LAKE_PRIZE",
            grant: "MnLakeAward",
            repeat: "MnLakeLowText",
        },
    )
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_fisher_names_only_missing_carvings_and_reveals_dads_notes() -> Result<()> {
    const ITASCA: &str = "EVENT_MN_CANOE_ITASCA";
    const MILLE: &str = "EVENT_MN_CANOE_MILLE";
    const LENS: &str = "EVENT_MN_CANOE_LENS";
    const PIER: &str = "MnBemidji";
    const FISHER: &str = "MN_BEMIDJI_PIER_FISHERFieldHM";
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    for (flags, page) in [
        (&[][..], "MnCanoeFindBothText"),
        (&[ITASCA], "MnCanoeFindMilleText"),
        (&[MILLE], "MnCanoeFindItascaText"),
        (&[ITASCA, MILLE], "MnCanoeLensText"),
    ] {
        place(&mut shell, PIER, flags)?;
        let mut bag = Bag::default();
        ensure!(
            bag.add_item(shell.runtime().data().item("HM_WHIRLPOOL")?, 1)
                .map_err(anyhow::Error::msg)?
        );
        shell.session_mut().state_mut().bag = bag;
        assert_eq!(scene(&mut shell, PIER, FISHER, &[])?, [page]);
        assert_eq!(earned(&shell, LENS)?, flags.len() == 2);
    }
    assert_eq!(scene(&mut shell, PIER, FISHER, &[])?, ["MnCanoeHomeText"]);
    let lens = shell.runtime().data().item("SCOPE_LENS")?;
    assert_eq!(shell.session().state().bag.quantity(lens), 1);
    for (map, rock) in [
        ("MnLakeItasca", "MnCanoeItasca"),
        ("MnMilleLacs", "MnCanoeMille"),
    ] {
        place(&mut shell, map, &[ITASCA, MILLE])?;
        let pages = scene(&mut shell, map, rock, &[])?;
        assert_eq!(pages.last(), Some(&format!("{rock}BothText")));
        set(&mut shell, LENS)?;
        let pages = scene(&mut shell, map, rock, &[])?;
        assert_eq!(pages.last(), Some(&format!("{rock}DoneText")));
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn the_judge_accepts_either_first_catch_and_awards_each_prize_once() -> Result<()> {
    const STARTED: &str = "EVENT_MN_LAKE_DERBY";
    const KEY: &str = "EVENT_MN_LAKE_KEYPOUT";
    const CRAPPIE: &str = "EVENT_MN_LAKE_CRAPPELLER";
    const PRIZE: &str = "EVENT_MN_LAKE_PRIZE";
    let mut shell = shell()?;
    let map = "MnMilleLacs";
    let judge = "MnLakeJudge";
    // The authored Beacon edition explicitly replaces MYSTIC_WATER with a
    // FOCUS_BAND. Detect it by its independent actual canoe landmark, never by
    // whatever item the grant happens to award.
    let (first_item, other_item, first_words, night_words) = {
        let data = shell.runtime().data();
        let room = &data.maps[map];
        let beacon = room.events.bg_events.iter().any(|e| e.script == "MnCanoeMille");
        let (item, other, words) = if beacon {
            assert!(room.scripts.contains_key("MnCanoeMilleBoth"));
            assert_eq!(data.items["FOCUS_BAND"].held_effect, "HELD_FOCUS_BAND");
            ("FOCUS_BAND", "MYSTIC_WATER", "FOCUS BAND")
        } else {
            assert!(!room.scripts.contains_key("MnCanoeMille"));
            ("MYSTIC_WATER", "FOCUS_BAND", "MYSTIC WATER")
        };
        assert_eq!(room.scripts["MnLakeAward"][0]["command"], "giveitem");
        assert_eq!(room.scripts["MnLakeAward"][0]["args"], serde_json::json!([item, "1"]));
        assert_eq!(room.scripts["MnLakeNightPrize"][0]["args"], serde_json::json!(["KINGS_ROCK", "1"]));
        let night = if room.scripts.contains_key("MnN2OptionalMilleMeetText") {
            vec!["night here with", "SUPER ROD", "marked ice holes", "No catch needed", "ROUTE 6 house by the east-bank pier"]
        } else {
            vec!["night in this lake", "SUPER ROD"]
        };
        (item, other, words, night)
    };
    let visible_text = |shell: &RuntimeGameShell, label: &str| {
        shell.runtime().data().maps[map].script_text_bodies[label].commands.iter()
            .filter(|op| ["text", "line", "para", "cont"].contains(&op.command.as_str()))
            .flat_map(|op| op.args.iter().map(|arg| arg.trim_matches('"')))
            .collect::<Vec<_>>().join(" ")
    };
    for label in ["MnLakeAwardText", "MnLakeAwardFullText"] {
        assert!(visible_text(&shell, label).contains(first_words), "{label}");
    }
    for label in ["MnLakeNightPrizeText", "MnLakeNightPrizeFullText"] {
        assert!(visible_text(&shell, label).contains("KING'S ROCK"), "{label}");
    }
    for words in night_words {
        assert!(visible_text(&shell, "MnLakeNightText").contains(words), "{words}");
    }
    place(&mut shell, map, &[])?;
    scene(&mut shell, map, judge, &[YesNo(false)])?;
    assert!(!earned(&shell, STARTED)?);
    scene(&mut shell, map, judge, &[YesNo(true)])?;
    assert!(earned(&shell, STARTED)?);
    assert_eq!(scene(&mut shell, map, judge, &[])?, ["MnLakeBothText"]);
    for (caught, text) in [(KEY, "MnLakeCrappieText"), (CRAPPIE, "MnLakeKeyText")] {
        place(&mut shell, map, &[STARTED, caught])?;
        assert_eq!(scene(&mut shell, map, judge, &[])?, [text]);
        assert!(!earned(&shell, PRIZE)?);
    }
    set(&mut shell, KEY)?;
    retry_gift(
        &mut shell,
        map,
        judge,
        &[],
        Gift {
            item: first_item,
            receipt: PRIZE,
            grant: "MnLakeAward",
            repeat: "MnLakeLowText",
        },
    )?;
    let other = shell.runtime().data().item(other_item)?;
    assert_eq!(shell.session().state().bag.quantity(other), 0);
    set(&mut shell, RESTORED)?;
    assert_eq!(scene(&mut shell, map, judge, &[])?, ["MnLakeNightText"]);
    set(&mut shell, "EVENT_MN_LAKE_LATCHUSK")?;
    retry_gift(
        &mut shell,
        map,
        judge,
        &[],
        Gift {
            item: "KINGS_ROCK",
            receipt: "EVENT_MN_LAKE_RIBBON",
            grant: "MnLakeNightPrize",
            repeat: "MnLakeWinnerText",
        },
    )?;
    assert!(earned(&shell, PRIZE)?);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn prairie_study_and_planting_persist_separately_from_their_gifts() -> Result<()> {
    let mut shell = shell()?;
    let lab = "MnMankatoPrairieLab";
    let tutor = "MnPrairieTutor";
    place(&mut shell, lab, &[])?;
    assert_eq!(scene(&mut shell, lab, tutor, &[])?, ["MnPrairieWestText"]);
    scene(&mut shell, lab, "MnPrairieSand", &[])?;
    assert_eq!(scene(&mut shell, lab, tutor, &[])?, ["MnPrairieEastText"]);
    scene(&mut shell, lab, "MnPrairieMud", &[])?;
    scene(&mut shell, lab, tutor, &[YesNo(false)])?;
    let study = "EVENT_MN_PRAIRIE_STUDY";
    assert!(!earned(&shell, study)?);
    retry_gift(
        &mut shell,
        lab,
        tutor,
        &[YesNo(true)],
        Gift {
            item: "MIRACLE_SEED",
            receipt: "EVENT_MN_PRAIRIE_SEED",
            grant: "MnPrairieSeed",
            repeat: "MnPrairieReturnText",
        },
    )?;
    assert!(earned(&shell, study)?);

    let town = "MnMankato";
    let beds = "MnPrairieBeds";
    place(&mut shell, town, &[study])?;
    assert_eq!(scene(&mut shell, town, beds, &[])?, ["MnPrairieWaitText"]);
    set(&mut shell, RESTORED)?;
    let bloom = "EVENT_MN_PRAIRIE_BLOOM";
    for answer in [Back, Menu(2, "LATER"), Menu(0, "PRAIRIE CLOVER")] {
        scene(&mut shell, town, beds, &[answer])?;
        assert!(!earned(&shell, bloom)?);
    }
    retry_gift(
        &mut shell,
        town,
        beds,
        &[Menu(1, "MARSH MARIGOLD")],
        Gift {
            item: "SUN_STONE",
            receipt: "EVENT_MN_PRAIRIE_STONE",
            grant: "MnPrairieStone",
            repeat: "MnPrairieViewText",
        },
    )?;
    assert!(earned(&shell, bloom)?);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn the_listener_waits_for_both_calls_and_lets_the_player_change_their_answer() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnLeechLake";
    let listener = "MnLoonListener";
    let found = "EVENT_MN_LOON_RETURN";
    // Independent native Beacon landmark establishes the prize edition.
    // The original returning-current pack awarded Mystic Water; Beacon
    // explicitly substituted BrightPowder without replacing the receipt.
    let data = shell.runtime().data();
    let beacon=data.maps["MnMilleLacs"].events.bg_events.iter().any(|e|e.script=="MnCanoeMille");
    let prize = if beacon {
        assert_eq!(data.items["BRIGHTPOWDER"].held_effect,"HELD_BRIGHTPOWDER");
        "BRIGHTPOWDER"
    } else {
        "MYSTIC_WATER"
    };
    assert_eq!(data.maps[map].scripts["MnLoonCharm"][0]["args"],serde_json::json!([prize,"1"]));
    place(&mut shell, map, &[])?;
    assert_eq!(scene(&mut shell, map, listener, &[])?, ["MnLoonNorthText"]);
    scene(&mut shell, map, "MN_LOON_INLET", &[])?;
    assert_eq!(scene(&mut shell, map, listener, &[])?, ["MnLoonIslandText"]);
    scene(&mut shell, map, "MnLoonEcho", &[])?;
    for answer in [Back, Menu(0, "TWO LOOBIT"), Menu(2, "LISTEN AGAIN")] {
        scene(&mut shell, map, listener, &[answer])?;
        assert!(!earned(&shell, found)?);
    }
    retry_gift(
        &mut shell,
        map,
        listener,
        &[Menu(1, "ONE AND AN ECHO")],
        Gift {
            item: prize,
            receipt: "EVENT_MN_LOON_CHARM",
            grant: "MnLoonCharm",
            repeat: "MnLoonTogetherText",
        },
    )?;
    assert!(earned(&shell, found)?);
    assert_eq!(
        scene(&mut shell, map, "MnLoonEcho", &[])?,
        ["MnLoonEchoReplyText"]
    );
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CURRENT_TARGET"]
fn mill_chase_does_not_repeat_and_finn_can_ring_the_bell_on_return() -> Result<()> {
    let mut shell = shell()?;
    let map = "MnGrandRapids";
    let miri = "MnMillMiri";
    let bell = "EVENT_MN_MILL_BELL";
    let home = "EVENT_MN_MILL_HOME";
    place(&mut shell, map, &[])?;
    scene(&mut shell, map, "MnMillActors", &[])?;
    scene(&mut shell, map, "MnMillSack", &[])?;
    assert_eq!(scene(&mut shell, map, miri, &[])?, ["MnMillWestText"]);
    scene(&mut shell, map, "MnMillRope", &[])?;
    for answer in [Back, Menu(0, "WATER WHEEL"), Menu(2, "NIGHT SHIFT")] {
        scene(&mut shell, map, miri, &[answer])?;
        assert!(!earned(&shell, bell)?);
    }
    retry_gift(
        &mut shell,
        map,
        miri,
        &[Menu(1, "OATLET")],
        Gift {
            item: "METAL_COAT",
            receipt: "EVENT_MN_MILL_COAT",
            grant: "MnMillCoat",
            repeat: "MnMillAfterText",
        },
    )?;
    assert!(earned(&shell, bell)?);
    set(&mut shell, RESTORED)?;
    scene(&mut shell, map, "MnMillActors", &[])?;
    assert_eq!(scene(&mut shell, map, miri, &[])?, ["MnMillHomeHintText"]);
    let finn = "MN_MILL_FINN";
    scene(&mut shell, map, finn, &[YesNo(false)])?;
    assert!(!earned(&shell, home)?);
    scene(&mut shell, map, finn, &[YesNo(true)])?;
    assert!(earned(&shell, home)?);
    assert_eq!(scene(&mut shell, map, finn, &[])?, ["MnMillSupperText"]);
    Ok(())
}
