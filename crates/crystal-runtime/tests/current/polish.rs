//! Isolated native event scripts. Each room starts with independent flags.

use anyhow::Result;
use crystal_core::world::map::TilePosition;

use super::Answer::{Back, Menu};
use super::{earned, place, place_at, scene, set, shell_for};

const TARGET: &str = "CRYSTAL_POLISH_TARGET";

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn either_capitol_order_and_the_garden_preserve_the_optional_match() -> Result<()> {
    let mut shell = shell_for(TARGET)?;
    let archive = "EVENT_MN_GYM_4_TRAINER_1_DEFEATED";
    let workshop = "EVENT_MN_GYM_4_TRAINER_2_DEFEATED";
    for (slot, room, tile, wall, required, skipped, choices) in [
        (
            4,
            "MnStPaulGym",
            (4, 5),
            "Moon",
            &[workshop][..],
            archive,
            &[Menu(1, "FOUR LIFTS")][..],
        ),
        (
            4,
            "MnStPaulGym",
            (28, 6),
            "Star",
            &[archive],
            workshop,
            &[Menu(2, "RIGHT RAIL")],
        ),
        (
            7,
            "MnBemidjiGym",
            (2, 15),
            "Sun",
            &[
                "EVENT_MN_GYM_7_TRAINER_1_DEFEATED",
                "EVENT_MN_GYM_7_TRAINER_2_DEFEATED",
            ],
            "EVENT_MN_GYM_7_TRAINER_3_DEFEATED",
            &[Menu(1, "FEEL THE SOIL"), Menu(0, "DRAIN THE POT")],
        ),
    ] {
        let at = TilePosition::new(tile.0, tile.1);
        let sign = format!("{room}{wall}");
        let open = format!("EVENT_MN_GYM_{slot}_COURT_OPEN");
        let refresh = format!("{room}RefreshGates");
        place_at(&mut shell, room, at, &[])?;
        scene(&mut shell, room, &sign, &[])?;
        assert!(!earned(&shell, &open)?);
        place_at(&mut shell, room, at, required)?;
        scene(&mut shell, room, &refresh, &[])?;
        scene(&mut shell, room, &sign, &[Back])?;
        assert!(!earned(&shell, &open)?);
        let miss = match wall {
            "Moon" => Menu(0, "THREE LIFTS"),
            "Star" => Menu(0, "LEFT RAIL"),
            _ => Menu(0, "WATER IT"),
        };
        scene(&mut shell, room, &sign, &[miss])?;
        assert!(!earned(&shell, &open)?);
        scene(&mut shell, room, &sign, choices)?;
        assert!(earned(&shell, &open)?);
        scene(&mut shell, room, &refresh, &[])?;
        assert!(earned(&shell, &open)?);
        assert!(!earned(&shell, skipped)?);
        assert!(!earned(&shell, &format!("EVENT_MN_GYM_{slot}_DEFEATED"))?);
        if slot == 4 {
            assert_eq!(
                earned(&shell, "EVENT_MN_GYM_4_WORKSHOP_FIRST")?,
                wall == "Moon"
            );
            assert!(earned(&shell, "EVENT_MN_GYM_4_V2_GRILLE_OPEN")?);
        } else {
            assert!(!earned(&shell, "EVENT_MN_GYM_7_V2_BRAMBLE_LINK_OPEN")?);
        }
        // The all-battle route is still valid with no lesson credit.
        place_at(&mut shell, room, at, required)?;
        set(&mut shell, skipped)?;
        scene(&mut shell, room, &refresh, &[])?;
        assert!(earned(&shell, &open)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn either_shore_and_a_returned_float_open_the_ford() -> Result<()> {
    let mut shell = shell_for(TARGET)?;
    let room = "MnBrainerdGym";
    let open = "EVENT_MN_GYM_6_COURT_OPEN";
    let west = "EVENT_MN_GYM_6_TRAINER_1_DEFEATED";
    let east = "EVENT_MN_GYM_6_TRAINER_2_DEFEATED";
    for (won, skipped) in [(west, east), (east, west)] {
        place_at(&mut shell, room, TilePosition::new(4, 4), &[])?;
        scene(&mut shell, room, "MnFloatWest", &[])?;
        assert!(!earned(&shell, "EVENT_MN_GYM_6_WEST_CALL")?);
        set(&mut shell, won)?;
        scene(&mut shell, room, "MnFloatWest", &[])?;
        scene(&mut shell, room, "MnFloatEast", &[Back])?;
        assert!(!earned(&shell, open)?);
        scene(&mut shell, room, "MnFloatEast", &[Menu(1, "DING TAP TAP")])?;
        assert!(earned(&shell, open)?);
        assert!(earned(&shell, "EVENT_MN_GYM_6_MAGNET")?);
        assert!(!earned(&shell, skipped)?);
        assert!(!earned(&shell, "EVENT_MN_GYM_6_DEFEATED")?);
        scene(&mut shell, room, "MnBrainerdGymRefreshGates", &[])?;
        assert!(earned(&shell, open)?);
        place_at(&mut shell, room, TilePosition::new(8, 12), &[west, east])?;
        scene(&mut shell, room, "MnBrainerdGymRefreshGates", &[])?;
        assert!(earned(&shell, open)?);
        assert!(!earned(&shell, "EVENT_MN_GYM_6_FLOAT_FOUND")?);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn each_clue_is_optional_and_jo_responds_once_without_awarding_the_sketch() -> Result<()> {
    let mut shell = shell_for(TARGET)?;
    let rescued = "EVENT_MN_ICE_CAPTIVE_RESCUED";
    let home = "MnMinneapolisDispatcherHouse";
    let jo = "MN_MP_DISPATCHER_PARTNER";
    let shared = "EVENT_MN_ICE_CLUES_SHARED";
    let mut found = Vec::new();
    for (room, x, y, clue) in [
        ("MnIceCargoBasement", 12, 16, "Cargo"),
        ("MnIceOperations", 8, 10, "Operations"),
        ("MnIceRecords", 10, 16, "Records"),
        ("MnIceMaintenance", 6, 10, "Maintenance"),
        ("MnIceTransfer", 10, 12, "Transfer"),
        ("MnIceRelayFloor", 12, 10, "Relay"),
    ] {
        place_at(&mut shell, room, TilePosition::new(x, y), &[])?;
        let label = format!("MnIceEvidence{clue}");
        let pages = scene(&mut shell, room, &label, &[])?;
        assert!(pages.contains(&format!("{label}Text")));
        let flag = format!("EVENT_MN_ICE_CLUE_{}", clue.to_ascii_uppercase());
        assert!(earned(&shell, &flag)?);
        assert!(!earned(&shell, rescued)?);
        found.push(flag);
    }
    place(&mut shell, home, &[&found[0]])?;
    let waiting = scene(&mut shell, home, jo, &[])?;
    assert!(!waiting.iter().any(|p| p == "MnJoCargoText"));
    set(&mut shell, rescued)?;
    let first = scene(&mut shell, home, jo, &[])?;
    assert!(first.iter().any(|p| p == "MnJoCargoText"));
    assert!(!earned(&shell, shared)?);
    for flag in &found[1..] {
        set(&mut shell, flag)?;
    }
    let pages = scene(&mut shell, home, jo, &[])?;
    assert!(!pages.iter().any(|p| p == "MnJoCargoText"));
    assert!(pages.iter().any(|p| p == "MnJoCallsText"));
    assert!(earned(&shell, shared)?);
    assert!(!earned(&shell, "EVENT_MN_DISPATCH_NOTE")?);
    let later = scene(&mut shell, home, jo, &[])?;
    assert_eq!(later, ["MnSurveyJoSketchText"]);
    Ok(())
}
