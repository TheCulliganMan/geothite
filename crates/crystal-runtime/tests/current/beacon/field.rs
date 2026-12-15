//! Each exercise uses an independent checkpoint and the actual compiled room.
use anyhow::{Context, Result};
use crystal_core::models::bag::{ITEM_POCKET_CAPACITY, MAX_ITEM_STACK};
use crystal_core::world::map::TilePosition;

use super::super::Answer::{Back, Menu, YesNo};
use super::super::{earned, place, place_at, scene, set, shell_for};
use super::partner;

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn the_first_capitol_vote_survives_the_second_and_leaves_old_wins_alone() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnStPaulGym";
    let archive = "EVENT_MN_GYM_4_TRAINER_1_DEFEATED";
    let workshop = "EVENT_MN_GYM_4_TRAINER_2_DEFEATED";
    let first = "EVENT_MN_GYM_4_WORKSHOP_FIRST";
    for (flags, expected) in [
        (&[archive][..], false),
        (&[workshop], true),
        (&[archive, workshop], false),
    ] {
        place_at(&mut shell, map, TilePosition::new(14, 16), flags)?;
        scene(&mut shell, map, "MnStPaulGymRefreshGates", &[])?;
        assert_eq!(earned(&shell, first)?, expected);
        set(&mut shell, archive)?;
        set(&mut shell, workshop)?;
        scene(&mut shell, map, "MnStPaulGymRefreshGates", &[])?;
        assert_eq!(earned(&shell, first)?, expected);
        assert!(!earned(&shell, "EVENT_MN_GYM_4_DEFEATED")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn comparing_the_reports_keeps_hints_optional_and_still_needs_witnesses() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnBemidji";
    let ink = Menu(1, "SAME INK BLOT");
    for (answers, help) in [
        (&[ink, Menu(0, "SEVEN")][..], false),
        (
            &[Menu(0, "SAME DATE"), ink, Menu(1, "SIX"), Menu(0, "SEVEN")],
            false,
        ),
        (&[Menu(2, "ASK OFFICER")], true),
    ] {
        place(&mut shell, map, &["EVENT_MN_HEADWATERS_READING"])?;
        let pages = scene(&mut shell, map, "MN_BEMIDJI_OFFICER", answers)?;
        assert_eq!(pages.iter().any(|s| s == "MnSurveyHelpText"), help);
        assert!(earned(&shell, "EVENT_MN_SURVEY_PROVEN")?);
        assert!(!earned(&shell, "EVENT_MN_HEADWATERS_REPORT")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn helper_preview_wraps_skips_ineligible_slots_and_can_be_declined() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnLakeItasca";
    for cancel in [Back, Menu(2, "GO ALONE")] {
        place(&mut shell, map, &[])?;
        partner(&mut shell, "BIRCHIT", true, false)?;
        partner(&mut shell, "PIPULSE", false, false)?;
        partner(&mut shell, "LOOBIT", true, true)?;
        partner(&mut shell, "BIRCHIT", true, false)?;
        let next = Menu(1, "NEXT PARTNER");
        let pages = scene(
            &mut shell,
            map,
            "MN_ITASCA_MARKER",
            &[Menu(1, "CHECK THE BANK"), YesNo(true), next, next, cancel],
        )?;
        assert!(pages.iter().any(|s| s == "MnAssistBankAloneText"));
        let memory = &shell.session().state().script_runtime;
        assert_eq!(memory.named_buffers["VAR_MN_HELP_PREVIEW"], "1 BIRCHIT");
        assert!(!memory.named_buffers.contains_key("VAR_MN_PARTNER_BANK"));
        assert!(!earned(&shell, "EVENT_MN_PARTNER_BANK")?);
        assert!(earned(&shell, "EVENT_MN_HEADWATERS_READING")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn meter_is_optional_and_the_handoff_can_be_declined() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnGrandRapidsSurveyDepot";
    for (choices, expected, done) in [
        (&[YesNo(false)][..], "MnGrandRapidsDepotDeclinedText", false),
        (
            &[
                YesNo(true),
                Menu(0, "DAWN AND DUSK"),
                Menu(1, "DAWN AND NOON"),
            ],
            "MnMeterMatchText",
            true,
        ),
        (
            &[YesNo(true), Menu(2, "ASK THE TECH")],
            "MnMeterShowText",
            true,
        ),
        (&[YesNo(true), Back], "MnMeterShowText", true),
    ] {
        place_at(
            &mut shell,
            map,
            TilePosition::new(11, 10),
            &[
                "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
                "EVENT_MN_MINE_INSTRUMENT_RECOVERED",
            ],
        )?;
        let pages = scene(&mut shell, map, "MN_DEPOT_RECIPIENT", choices)?;
        assert!(pages.iter().any(|s| s == expected), "{pages:?}");
        assert_eq!(earned(&shell, "EVENT_MN_DEPOT_CLEARED")?, done);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn studio_coop_and_builder_offer_real_choices_and_allow_talking() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    for (room, actor, x, y, choices, flag) in [
        (
            "MnMinneapolisArtsStudio",
            "MN_MP_ARTSSTUDIO_HOST",
            2,
            5,
            &[Menu(0, "COPPER SUN")][..],
            "EVENT_MN_ENCORE_SUN",
        ),
        (
            "MnMinneapolisArtsStudio",
            "MN_MP_ARTSSTUDIO_HOST",
            2,
            5,
            &[Menu(1, "GRAY RIVER")],
            "EVENT_MN_ENCORE_POSTER",
        ),
        (
            "MnStPaulBoatCoop",
            "MN_SPX_BOATCOOP_HOST",
            5,
            4,
            &[Menu(0, "TRACE THE NAME")],
            "EVENT_MN_COOP_RUBBING",
        ),
        (
            "MnDuluthBoatBuilder",
            "MN_DL_INTERIOR_BOAT_APPRENTICE",
            10,
            6,
            &[Menu(0, "BEND IT DRY"), Menu(1, "STEAM IT")],
            "EVENT_MN_CEDAR_RIB",
        ),
    ] {
        place_at(&mut shell, room, TilePosition::new(x, y), &[])?;
        let talk = scene(&mut shell, room, actor, &[Back])?;
        assert!(!earned(&shell, flag)?);
        scene(&mut shell, room, actor, choices)?;
        assert!(earned(&shell, flag)?);
        let after = scene(&mut shell, room, actor, &[])?;
        assert!(
            !after.is_empty() && talk.ends_with(&after),
            "{room} lost the original conversation"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn neighborhood_puzzles_retry_and_hold_one_prize_for_a_full_pack() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    for (room, actor, x, y, flags, answers, prize, scene_name) in [
        (
            "MnMinneapolisMusicRoom",
            "MN_MP_MUSICROOM_HOST",
            5,
            5,
            &["EVENT_MN_ENCORE_POSTER", "EVENT_MN_ENCORE_SUN"][..],
            [Menu(1, "LOW HIGH LOW"), Menu(0, "HIGH LOW HIGH")],
            "MYSTERYBERRY",
            "MnEncore",
        ),
        (
            "MnMinneapolisMusicRoom",
            "MN_MP_MUSICROOM_HOST",
            5,
            5,
            &["EVENT_MN_ENCORE_POSTER"],
            [Menu(0, "HIGH LOW HIGH"), Menu(1, "LOW HIGH LOW")],
            "MYSTERYBERRY",
            "MnEncore",
        ),
        (
            "MnStPaulCapitolLibrary",
            "MN_SPX_CAPITOLLIBRARY_HOST",
            5,
            4,
            &["EVENT_MN_COOP_RUBBING"],
            [Menu(0, "MIRROR"), Menu(1, "MINNOW")],
            "ETHER",
            "MnBook",
        ),
        (
            "MnDuluthHarborHouse",
            "MnDuluthHarborHouse_MN_DULUTH_HARBOR_HOST",
            1,
            4,
            &["EVENT_MN_CEDAR_RIB"],
            [Menu(0, "WEST SLIP"), Menu(1, "PUBLIC PIER")],
            "MAX_REPEL",
            "MnLaunch",
        ),
    ] {
        let tile = TilePosition::new(x, y);
        place_at(&mut shell, room, tile, &[])?;
        assert!(
            scene(&mut shell, room, actor, &[])?
                .iter()
                .any(|s| s == &format!("{scene_name}TipText"))
        );
        place_at(&mut shell, room, tile, flags)?;
        shell.add_bag_item(
            "POTION",
            u16::try_from(ITEM_POCKET_CAPACITY)? * MAX_ITEM_STACK,
        )?;
        let pages = scene(&mut shell, room, actor, &answers)?;
        assert!(pages.iter().any(|s| s == &format!("{scene_name}RetryText")));
        assert_eq!(
            pages.last().context("no prize")?,
            &format!("{scene_name}GiftFullText")
        );
        shell.remove_bag_item("POTION", MAX_ITEM_STACK)?;
        assert_eq!(
            scene(&mut shell, room, actor, &[])?,
            [format!("{scene_name}GiftText")]
        );
        scene(&mut shell, room, actor, &[])?;
        let item = shell.runtime().data().item(prize)?;
        assert_eq!(shell.session().state().bag.quantity(item), 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn both_buoy_orders_accept_a_retry_and_give_one_magnet() -> Result<()> {
    let mut shell = shell_for("CRYSTAL_BEACON_TARGET")?;
    let map = "MnBrainerdGym";
    for (first, last) in [
        ("MnFloatWest", "MnFloatEast"),
        ("MnFloatEast", "MnFloatWest"),
    ] {
        place_at(
            &mut shell,
            map,
            TilePosition::new(8, 12),
            &[
                "EVENT_MN_GYM_6_TRAINER_1_DEFEATED",
                "EVENT_MN_GYM_6_TRAINER_2_DEFEATED",
            ],
        )?;
        scene(&mut shell, map, first, &[])?;
        scene(&mut shell, map, last, &[Menu(0, "TAP TAP DING")])?;
        assert!(!earned(&shell, "EVENT_MN_GYM_6_FLOAT_FOUND")?);
        scene(&mut shell, map, first, &[Back])?;
        scene(&mut shell, map, last, &[Menu(1, "DING TAP TAP")])?;
        assert!(earned(&shell, "EVENT_MN_GYM_6_MAGNET")?);
        scene(&mut shell, map, first, &[])?;
        let item = shell.runtime().data().item("MAGNET")?;
        assert_eq!(shell.session().state().bag.quantity(item), 1);
    }
    Ok(())
}
