//! Each bank has a separate float. Either can be raised first. Return
//! stairs, bridge sections and the current in the locks follow the same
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
        "ForkPlan",
        "WestNotice",
        "EastNotice",
        "KeeperNote",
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
    ] {
        let label = format!("MnBasin{name}");
        put(s, &label, [op("jumptext", &[&format!("{label}Text")])]);
    }
    for (side, flag) in [("West", WEST), ("East", EAST)] {
        let full = format!("MnBasin{side}High");
        let mut check = past("MnBasinAllHigh");
        check.extend(when(flag, &full));
        check.push(op("jumptext", &[&format!("MnBasin{side}LowText")]));
        put(s, &format!("MnBasinFloat{side}"), check);
    }

    // The middle stair and the two routes home are actual collision
    // changes. An untouched shortcut is a shutter on both floors.
    for (room, west, east) in [
        ("Fork", fork_half(true), fork_half(false)),
        ("Falls", falls_half(true), falls_half(false)),
    ] {
        let all = format!("MnBasin{room}Both");
        let first = format!("MnBasin{room}West");
        let second = format!("MnBasin{room}East");
        let mut on_entry = past(&all);
        on_entry.extend(when(WEST, &first));
        on_entry.extend(when(EAST, &second));
        on_entry.push(op("endcallback", &[]));
        put(s, &format!("MnBasin{room}Tiles"), on_entry);

        let mut left = when(EAST, &all).to_vec();
        left.extend_from_slice(&west);
        left.push(op("endcallback", &[]));
        put(s, &first, left);
        let mut both = west;
        both.extend_from_slice(&east);
        if room == "Fork" {
            both.push(change(12, 1, "3")); // LOCKS
        }
        both.push(op("endcallback", &[]));
        put(s, &all, both);
        put(s, &second, east.into_iter().chain([op("endcallback", &[])]));
    }
    for (name, flag, west) in [("West", WEST, true), ("East", EAST, false)] {
        let mut choice = past("MnBasinAllHigh");
        choice.extend(when(flag, &format!("MnBasin{name}High")));
        choice.extend(unless(EVAC, "MnBasinInterlock"));
        choice.extend(ask(&format!("MnBasin{name}Text")));
        choice.extend(falls_half(west));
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
    let (stair, gauge, part, high) = if west {
        (8, 11, 8..12, "4")
    } else {
        (16, 13, 4..8, "5")
    };
    let mut tiles = vec![change(stair, 7, "2"), change(gauge, 11, high)];
    tiles.extend(part.map(|y| change(12, y, "1")));
    tiles
}

fn falls_half(west: bool) -> Vec<Value> {
    if west {
        vec![change(19, 2, "1"), change(17, 5, "2")]
    } else {
        let mut tiles = vec![change(4, 2, "1"), change(6, 5, "3")];
        // Opening the fish ladder washes the blocked channel clear.
        tiles.extend((7..=9).map(|x| change(x, 5, "4")));
        tiles.extend((6..=14).map(|y| change(9, y, "5")));
        tiles
    }
}

fn gates() -> [Value; 2] {
    [change(4, 13, "1"), change(21, 13, "1")]
}

fn beds() -> Vec<Value> {
    let mut tiles = vec![change(9, 3, "2")];
    tiles.extend((17..=20).map(|x| change(x, 9, "1")));
    for y in [4, 5, 7, 8] {
        tiles.extend((11..=13).map(|x| change(x, y, "5")));
    }
    tiles
}

fn lake() -> Vec<Value> {
    let mut tiles = vec![change(17, 4, "3")];
    for y in [6, 9] {
        tiles.extend((11..=13).map(|x| change(x, y, "4")));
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
