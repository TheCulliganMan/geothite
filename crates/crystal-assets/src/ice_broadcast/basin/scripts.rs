//! Receipts persist only after a win or an affirmative rescue. The original
//! Intake visit bypasses the new hazards without awarding their receipts.
use serde_json::Value;

use super::super::scripts::{Scripts, put, retired as bypass, unless, when};
use crate::trainer_rematches::command as op;

mod channels;
mod pumps;
const WATCH: &str = "EVENT_MN_BASIN_WATCH";
const EVAC: &str = "EVENT_MN_BASIN_EVAC";
const GUARD: &str = "EVENT_MN_BASIN_GUARD";
const WORKER: &str = "EVENT_MN_BASIN_WORKER";
const DIVERTED: &str = "EVENT_MN_BASIN_DIVERTED";
const RESCUE: &str = "EVENT_MN_BASIN_RESCUE";
const LAKE: &str = "EVENT_MN_BASIN_LAKE";
const FOREMAN: &str = "EVENT_MN_BASIN_FOREMAN";

fn ask(text: &str) -> [Value; 5] {
    [
        op("opentext", &[]),
        op("writetext", &[text]),
        op("yesorno", &[]),
        op("iffalse", &["MnBasinDecline"]),
        op("closetext", &[]),
    ]
}

pub(super) fn install(s: &mut Scripts) {
    put(s, "MnBasinDecline", [op("closetext", &[]), op("end", &[])]);
    put(s, "MnBasinIdle", [op("end", &[])]);
    put(s, "MnBasinReady", [op("endcallback", &[])]);
    for (room, actor, flag) in [
        ("Lift", "MN_BASIN_GUARD", GUARD),
        ("Sluice", "MN_BASIN_FISH", RESCUE),
        ("Substation", "MN_BASIN_WATCH", WATCH),
        ("Turbine", "MN_BASIN_FOREMAN", FOREMAN),
    ] {
        let clear = format!("MnBasin{room}Clear");
        let mut callback = bypass(&clear);
        // An older save on the original Intake landing might predate its
        // entry scene. Only that back stair can land here without a win.
        if flag == FOREMAN {
            callback.extend(when(FOREMAN, &clear));
            callback.extend(unless("EVENT_MN_ARC_LINK_SENT", "MnBasinReady"));
            callback.extend([
                op("readvar", &["VAR_XCOORD"]),
                op("ifnotequal", &["25", "MnBasinReady"]),
                op("readvar", &["VAR_YCOORD"]),
                op("ifnotequal", &["4", "MnBasinReady"]),
                op("setevent", &["EVENT_MN_BASIN_BACKSTAIR"]),
                op("sjump", &[&clear]),
            ]);
        }
        callback.extend(unless(flag, "MnBasinReady"));
        callback.push(op("sjump", &[&clear]));
        put(s, &format!("MnBasin{room}Objects"), callback);
        put(
            s,
            &clear,
            [op("disappear", &[actor]), op("endcallback", &[])],
        );
    }
    for (name, id, won) in [
        ("Guard", "MN_BASIN_GUARD", GUARD),
        ("Watch", "MN_BASIN_WATCH", WATCH),
        ("Foreman", "MN_BASIN_FOREMAN", FOREMAN),
    ] {
        let mut steps = vec![op("faceplayer", &[])];
        steps.extend(bypass("MnBasinIdle"));
        steps.extend(when(won, "MnBasinIdle"));
        if won == WATCH {
            steps.extend(unless(RESCUE, "MnBasinEastLocked"));
        } else if won == FOREMAN {
            steps.extend(unless(EVAC, "MnBasinInterlock"));
            steps.extend(unless(LAKE, "MnBasinMotorFlooded"));
        }
        steps.extend([
            op("opentext", &[]),
            op("writetext", &[&format!("MnBasin{name}SeenText")]),
            op("waitbutton", &[]),
            op("closetext", &[]),
            op(
                "winlosstext",
                &[
                    &format!("MnBasin{name}WonText"),
                    &format!("MnBasin{name}LostText"),
                ],
            ),
            op("loadtrainer", &["GRUNTM", id]),
            op("startbattle", &[]),
            op("reloadmapafterbattle", &[]),
            op("setevent", &[won]),
            op("disappear", &[id]),
            op("jumptext", &[&format!("MnBasin{name}AfterText")]),
        ]);
        put(s, id, steps);
    }
    lift(s);
    sluice(s);
    pumps::install(s);
    channels::install(s);
}

fn lift(s: &mut Scripts) {
    let west = op("changeblock", &["2", "6", "1"]);
    let east = op("changeblock", &["22", "6", "1"]);
    let mut tiles = bypass("MnBasinAllGates");
    tiles.extend(when(EVAC, "MnBasinAllGates"));
    tiles.extend(when(RESCUE, "MnBasinBothGates"));
    tiles.extend(unless(WORKER, "MnBasinReady"));
    tiles.extend([west.clone(), op("endcallback", &[])]);
    put(s, "MnBasinLiftTiles", tiles);
    put(
        s,
        "MnBasinBothGates",
        [west.clone(), east.clone(), op("endcallback", &[])],
    );
    put(
        s,
        "MnBasinAllGates",
        [
            west.clone(),
            east,
            op("changeblock", &["22", "2", "2"]),
            op("changeblock", &["24", "2", "3"]),
            op("endcallback", &[]),
        ],
    );
    let mut lock = bypass("MnBasinIdle");
    lock.extend(when(EVAC, "MnBasinIdle"));
    lock.push(op("jumptext", &["MnBasinMotorLockedText"]));
    put(s, "MnBasinInterlock", lock);
    let mut sign = bypass("MnBasinIdle");
    sign.extend(when(RESCUE, "MnBasinIdle"));
    sign.push(op("sjump", &["MnBasinEastLocked"]));
    put(s, "MnBasinEastGate", sign);
    put(
        s,
        "MnBasinEastLocked",
        [op("jumptext", &["MnBasinEastGateText"])],
    );

    let mut worker = vec![op("faceplayer", &[])];
    worker.extend(bypass("MnBasinWorkerSafe"));
    worker.extend(when(RESCUE, "MnBasinWorkerSafe"));
    worker.extend(when(WORKER, "MnBasinWorkerAgain"));
    worker.extend(unless(GUARD, "MnBasinIdle"));
    worker.extend([
        op("setevent", &[WORKER]),
        west,
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinWorkerText"]),
    ]);
    put(s, "MN_BASIN_WORKER", worker);
    for branch in ["MnBasinWorkerAgain", "MnBasinWorkerSafe"] {
        let mut heal = ask(&format!("{branch}Text")).to_vec();
        heal.extend([
            op("special", &["HealParty"]),
            op("jumptext", &["MnBasinRestedText"]),
        ]);
        put(s, branch, heal);
    }
}

// Match the sluice's reserved metatiles. Stop the falling sheets of water
// and restore the open channel independently of the captive's visibility.
fn divert() -> [Value; 5] {
    [
        op("changeblock", &["22", "4", "1"]),
        op("changeblock", &["8", "4", "2"]),
        op("changeblock", &["10", "4", "2"]),
        op("changeblock", &["8", "6", "3"]),
        op("changeblock", &["10", "6", "3"]),
    ]
}

fn sluice(s: &mut Scripts) {
    let screen = op("changeblock", &["8", "10", "3"]);
    let mut callback = bypass("MnBasinOutflow");
    callback.extend(when(RESCUE, "MnBasinOutflow"));
    callback.extend(unless(DIVERTED, "MnBasinReady"));
    callback.extend(divert());
    callback.push(op("endcallback", &[]));
    put(s, "MnBasinSluiceTiles", callback);
    let mut clear = divert().to_vec();
    clear.extend([screen.clone(), op("endcallback", &[])]);
    put(s, "MnBasinOutflow", clear);

    let mut wheel = bypass("MnBasinQuiet");
    wheel.extend(when(DIVERTED, "MnBasinQuiet"));
    wheel.extend(unless(WORKER, "MnBasinIdle"));
    wheel.extend(ask("MnBasinValveText"));
    wheel.extend(divert());
    wheel.extend([
        op("setevent", &[DIVERTED]),
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinValveDoneText"]),
    ]);
    put(s, "MnBasinValve", wheel);
    put(
        s,
        "MnBasinQuiet",
        [op("jumptext", &["MnBasinValveQuietText"])],
    );

    let mut fish = bypass("MnBasinIdle");
    fish.extend(when(RESCUE, "MnBasinIdle"));
    fish.extend(unless(DIVERTED, "MnBasinPinned"));
    fish.extend(ask("MnBasinFishFreeText"));
    fish.extend([
        screen,
        op("refreshmap", &[]),
        op("applymovement", &["MN_BASIN_FISH", "MnBasinSwim"]),
        op("disappear", &["MN_BASIN_FISH"]),
        op("setevent", &[RESCUE]),
        op("jumptext", &["MnBasinFishAwayText"]),
    ]);
    put(s, "MN_BASIN_FISH", fish);
    put(
        s,
        "MnBasinPinned",
        [op("jumptext", &["MnBasinFishPinnedText"])],
    );
    let mut swim = ["UP", "UP", "LEFT", "LEFT", "LEFT", "LEFT", "LEFT", "LEFT"]
        .map(|direction| op("step", &[direction]))
        .to_vec();
    swim.push(op("step_end", &[]));
    put(s, "MnBasinSwim", swim);
}
