//! Each bank has a separate float. Either can be raised first. Return
//! spans, bridge sections and the current in the locks follow the same
//! persistent flags as the player's choices.
use serde_json::Value;

use super::{EVAC, FOREMAN, LAKE, Scripts, ask, bypass, op, put, unless, when};
use crate::ice_broadcast::scripts::say;

const WEST: &str = "EVENT_MN_BASIN_WEST";
const EAST: &str = "EVENT_MN_BASIN_EAST";
const KEEPER: &str = "EVENT_MN_BASIN_KEEPER";
const REEDBED: &str = "EVENT_MN_BASIN_REEDBED";
const KIT: &str = "EVENT_MN_BASIN_KIT";
const READY: &str = "MnBasinReady";
const QUIET: &str = "MnBasinIdle";

// Save compatibility is local to the extension. A player who already
// defeated Rusk need not raise the lake again to reach the Intake.
fn past(target: &str) -> Vec<Value> {
    let mut steps = bypass(target);
    steps.extend(when(FOREMAN, target));
    steps
}

// Layout coordinates here are 32px blocks. The event VM uses 16px squares.
fn change(x: u8, y: u8, tile: &str) -> Value {
    op(
        "changeblock",
        &[&(2 * x).to_string(), &(2 * y).to_string(), tile],
    )
}

pub(super) fn install(s: &mut Scripts) {
    for name in [
        "WestNotice",
        "EastNotice",
        "Diagram",
        "MotorFlooded",
        "WestLow",
        "EastLow",
        "WestHigh",
        "EastHigh",
        "AllHigh",
        "ReedsFull",
        "LakeSafe",
        "School",
        "Silt",
        "BothFloats",
        "ReturnIntake",
        "WorksSafe",
    ] {
        let label = format!("MnBasin{name}");
        put(s, &label, [op("jumptext", &[&format!("{label}Text")])]);
    }
    let mut plan = when("EVENT_MN_SURVEY_RESTORED", "MnBasinWorksSafe").to_vec();
    plan.extend(past("MnBasinReturnIntake"));
    plan.extend(when(LAKE, "MnBasinLakeSafe"));
    plan.extend(when(REEDBED, "MnBasinReedsFull"));
    plan.extend(when(KEEPER, "MnBasinDiagram"));
    plan.extend(when(WEST, "MnBasinCheckEast"));
    plan.extend(when(EAST, "MnBasinWestNotice"));
    plan.push(op("jumptext", &["MnBasinForkPlanText"]));
    put(s, "MnBasinForkPlan", plan);
    let mut check_east = when(EAST, "MnBasinBothFloats").to_vec();
    check_east.push(op("sjump", &["MnBasinEastNotice"]));
    put(s, "MnBasinCheckEast", check_east);
    for (side, flag) in [("West", WEST), ("East", EAST)] {
        let full = format!("MnBasin{side}High");
        let mut check = past("MnBasinAllHigh");
        check.extend(when(flag, &full));
        check.push(op("jumptext", &[&format!("MnBasin{side}LowText")]));
        put(s, &format!("MnBasinFloat{side}"), check);
    }

    let mut note = past(QUIET);
    note.extend(when(KEEPER, "MnBasinDiagram"));
    note.push(op("jumptext", &["MnBasinKeeperNoteText"]));
    put(s, "MnBasinKeeperNote", note);
    let mut silt = past(QUIET);
    silt.extend(when(REEDBED, QUIET));
    silt.push(op("sjump", &["MnBasinSilt"]));
    put(s, "MnBasinGap", silt);

    // Both approaches are visible from the landing. Lift only the
    // completed half, so a lone float never gives access to Vale.
    let mut entry = past("MnBasinForkBoth");
    entry.extend(when(WEST, "MnBasinForkWest"));
    entry.extend(when(EAST, "MnBasinForkEast"));
    entry.push(op("endcallback", &[]));
    put(s, "MnBasinForkTiles", entry);
    let mut left = when(EAST, "MnBasinForkBoth").to_vec();
    left.extend(fork_half(true));
    left.push(op("endcallback", &[]));
    put(s, "MnBasinForkWest", left);
    let mut right = fork_half(false);
    right.push(op("endcallback", &[]));
    put(s, "MnBasinForkEast", right);
    let mut both = fork_half(true);
    both.extend(fork_half(false));
    both.push(op("endcallback", &[]));
    put(s, "MnBasinForkBoth", both);
    for (name, flag, west) in [("West", WEST, true), ("East", EAST, false)] {
        let mut choice = past("MnBasinAllHigh");
        choice.extend(when(flag, &format!("MnBasin{name}High")));
        choice.extend(unless(EVAC, "MnBasinInterlock"));
        choice.extend(ask(&format!("MnBasin{name}Text")));
        choice.extend(fork_half(west));
        choice.extend([op("setevent", &[flag]), op("refreshmap", &[])]);
        if !west {
            choice.push(op("disappear", &["MN_BASIN_SCHOOL"]));
        }
        choice.push(op("jumptext", &[&format!("MnBasin{name}DoneText")]));
        put(s, &format!("MnBasin{name}"), choice);
    }
    put(s, "MN_BASIN_SCHOOL", [op("sjump", &["MnBasinSchool"])]);
    hide(s, "MnBasinFallsFish", "MN_BASIN_SCHOOL", EAST);

    // This crate is only a detour. A full bag must leave the medicine here.
    put(
        s,
        "MnBasinKit",
        [
            op("checkevent", &[KIT]),
            op("iftrue", &["MnRadioEmptyBox"]),
            op("opentext", &[]),
            op("verbosegiveitem", &["HYPER_POTION", "1"]),
            op("iffalse", &["MnRadioBagFull"]),
            op("setevent", &[KIT]),
            op("closetext", &[]),
            op("end", &[]),
        ],
    );
    locks(s);
}

fn hide(s: &mut Scripts, label: &str, actor: &str, won: &str) {
    let hidden = format!("{label}Gone");
    let mut check = past(&hidden);
    check.extend(unless(won, READY));
    check.push(op("sjump", &[&hidden]));
    put(s, label, check);
    put(
        s,
        &hidden,
        [op("disappear", &[actor]), op("endcallback", &[])],
    );
}

fn fork_half(west: bool) -> Vec<Value> {
    let (column, walkway, gauge, part) = if west {
        (13, 22..=27, 23, 25..=28)
    } else {
        (35, 21..=28, 25, 21..=24)
    };
    let mut tiles = vec![change(gauge, 29, "9")];
    tiles.extend(part.map(|y| change(24, y, "1")));
    tiles.extend(walkway.map(|y| change(column, y, "1")));
    if west {
        tiles.push(change(12, 19, "6"));
    } else {
        tiles.push(change(36, 18, "7"));
        tiles.extend((37..=39).map(|x| change(x, 18, "8")));
        tiles.extend((19..=25).map(|y| change(39, y, "8")));
    }
    tiles
}

fn gates() -> [Value; 2] {
    [change(19, 17, "1"), change(29, 17, "1")]
}

fn beds() -> Vec<Value> {
    let mut tiles = vec![change(20, 4, "2")];
    tiles.extend((30..=32).map(|x| change(x, 12, "1")));
    // A meandering strip of open water between the two beds.
    for (y, gap) in [
        (7, 23),
        (8, 24),
        (9, 24),
        (11, 25),
        (12, 24),
        (13, 23),
        (15, 24),
    ] {
        tiles.extend((22..=26).map(|x| change(x, y, if x == gap { "4" } else { "5" })));
    }
    tiles
}

fn lake() -> Vec<Value> {
    let mut tiles = vec![change(28, 5, "3")];
    for y in [10, 14] {
        tiles.extend((22..=26).map(|x| change(x, y, "4")));
    }
    tiles
}

fn locks(s: &mut Scripts) {
    hide(s, "MnBasinLockPost", "MN_BASIN_KEEPER", KEEPER);
    let mut post = past(QUIET);
    post.extend(when(KEEPER, QUIET));
    post.extend(unless(WEST, "MnBasinWestLow"));
    post.extend(unless(EAST, "MnBasinEastLow"));
    post.push(op("faceplayer", &[]));
    post.extend(say("MnBasinKeeperSeenText"));
    post.extend([
        op(
            "winlosstext",
            &["MnBasinKeeperWonText", "MnBasinKeeperLostText"],
        ),
        op("loadtrainer", &["GRUNTM", "MN_BASIN_KEEPER"]),
        op("startbattle", &[]),
        op("reloadmapafterbattle", &[]),
        op("setevent", &[KEEPER]),
        op("disappear", &["MN_BASIN_KEEPER"]),
    ]);
    post.extend(gates());
    post.push(op("refreshmap", &[]));
    post.push(op("jumptext", &["MnBasinKeeperAfterText"]));
    put(s, "MN_BASIN_KEEPER", post);

    let mut entry = past("MnBasinLakeOpen");
    entry.extend(when(LAKE, "MnBasinLakeOpen"));
    entry.extend(when(REEDBED, "MnBasinBedOpen"));
    entry.extend(unless(KEEPER, READY));
    entry.extend(gates());
    entry.push(op("endcallback", &[]));
    put(s, "MnBasinLockTiles", entry);
    let mut clear = gates().to_vec();
    clear.extend(beds());
    put(
        s,
        "MnBasinBedOpen",
        clear.iter().cloned().chain([op("endcallback", &[])]),
    );
    clear.extend(lake());
    clear.push(op("endcallback", &[]));
    put(s, "MnBasinLakeOpen", clear);

    for (name, flag, repeat, tiles) in [
        ("Reedbed", REEDBED, "MnBasinReedsFull", beds()),
        ("Lake", LAKE, "MnBasinLakeSafe", lake()),
    ] {
        let mut action = past("MnBasinLakeSafe");
        action.extend(when(flag, repeat));
        action.extend(unless(KEEPER, "MnBasinKeeperNote"));
        if flag == LAKE {
            action.extend(unless(REEDBED, "MnBasinSilt"));
        }
        action.extend(ask(&format!("MnBasin{name}Text")));
        action.extend(tiles);
        action.extend([
            op("setevent", &[flag]),
            op("refreshmap", &[]),
            op("jumptext", &[&format!("MnBasin{name}DoneText")]),
        ]);
        put(s, &format!("MnBasin{name}"), action);
    }
}
