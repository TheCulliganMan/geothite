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
    landing(s);
    sluice(s);
    pumps::install(s);
    channels::install(s);
}

// A floor directory reports only the next unfinished job. The sign and
// landscape explain where to look; players still have to find their way.
fn directory(s: &mut Scripts, label: &str, initial: &str, cases: &[(&str, &str)]) {
    let mut steps = Vec::new();
    for (index, &(flag, text)) in cases.iter().enumerate() {
        let branch = format!("{label}{index}");
        steps.extend(when(flag, &branch));
        put(s, &branch, [op("jumptext", &[text])]);
    }
    steps.push(op("jumptext", &[initial]));
    put(s, label, steps);
}

fn landing(s: &mut Scripts) {
    // An old save one step off the original Intake stair may predate its
    // scene. Open the return walk before the object callbacks place guards.
    let west = op("changeblock", &["32", "50", "1"]);
    let dam = op("changeblock", &["6", "2", "2"]);
    let mut back = bypass("MnBasinReady");
    back.extend(when(FOREMAN, "MnBasinReady"));
    back.extend(unless("EVENT_MN_ARC_LINK_SENT", "MnBasinReady"));
    back.extend([
        op("readvar", &["VAR_XCOORD"]),
        op("ifnotequal", &["71", "MnBasinReady"]),
        op("readvar", &["VAR_YCOORD"]),
        op("ifnotequal", &["4", "MnBasinReady"]),
        op("setevent", &["EVENT_MN_BASIN_BACKSTAIR"]),
        op("endcallback", &[]),
    ]);
    put(s, "MnBasinReturnLanding", back);

    let mut tiles = bypass("MnBasinAllGates");
    tiles.extend(when(EVAC, "MnBasinAllGates"));
    tiles.extend(when(RESCUE, "MnBasinBothGates"));
    tiles.extend(unless(WORKER, "MnBasinReady"));
    tiles.extend([west.clone(), op("endcallback", &[])]);
    put(s, "MnBasinLiftTiles", tiles);
    put(
        s,
        "MnBasinBothGates",
        [west.clone(), dam.clone(), op("endcallback", &[])],
    );
    let mut open = vec![
        west.clone(),
        dam,
        op("changeblock", &["42", "2", "3"]),
        op("changeblock", &["78", "2", "4"]),
    ];
    for y in (32..=40).step_by(2) {
        open.push(op("changeblock", &["42", &y.to_string(), "7"]));
    }
    for x in (58..=64).step_by(2) {
        open.push(op("changeblock", &[&x.to_string(), "48", "7"]));
    }
    open.push(op("endcallback", &[]));
    put(s, "MnBasinAllGates", open);
    let mut label = bypass("MnBasinIdle");
    label.extend(when(WORKER, "MnBasinIdle"));
    label.push(op("jumptext", &["MnBasinWestGateText"]));
    put(s, "MnBasinWestGate", label);
    directory(
        s,
        "MnBasinFreightPlan",
        "MnBasinFreightPlanText",
        &[
            ("EVENT_MN_SURVEY_RESTORED", "MnBasinWorksSafeText"),
            ("EVENT_MN_INTAKE_FIRST_SEEN", "MnBasinIntakeReadyText"),
            ("EVENT_MN_BASIN_BACKSTAIR", "MnBasinIntakeReadyText"),
            (FOREMAN, "MnBasinIntakeReadyText"),
            (LAKE, "MnBasinMotorReadyText"),
            (EVAC, "MnBasinCrossingReadyText"),
            (RESCUE, "MnBasinReservoirReadyText"),
            (DIVERTED, "MnBasinNetReadyText"),
            (WORKER, "MnBasinSluiceReadyText"),
            (GUARD, "MnBasinWorkerReadyText"),
        ],
    );
    put(s, "MnBasinCrates", [op("jumptext", &["MnBasinCratesText"])]);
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
    worker.extend(unless(GUARD, "MnBasinWorkerBlocked"));
    worker.extend([
        op("setevent", &[WORKER]),
        west,
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinWorkerText"]),
    ]);
    put(s, "MN_BASIN_WORKER", worker);
    put(
        s,
        "MnBasinWorkerBlocked",
        [op("jumptext", &["MnBasinWorkerBlockedText"])],
    );
    let mut again = when(DIVERTED, "MnBasinWorkerNet").to_vec();
    again.push(op("sjump", &["MnBasinWorkerWheel"]));
    put(s, "MnBasinWorkerAgain", again);
    for branch in [
        "MnBasinWorkerWheel",
        "MnBasinWorkerNet",
        "MnBasinWorkerSafe",
    ] {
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
fn divert() -> Vec<Value> {
    let mut tiles = vec![
        op("changeblock", &["14", "8", "5"]),
        op("changeblock", &["26", "38", "7"]),
    ];
    for x in ["16", "18"] {
        for y in ["22", "24", "26"] {
            tiles.push(op("changeblock", &[x, y, "6"]));
        }
    }
    tiles
}

fn sluice(s: &mut Scripts) {
    let screen = [
        op("changeblock", &["16", "28", "6"]),
        op("changeblock", &["18", "28", "6"]),
    ];
    let mut callback = bypass("MnBasinOutflow");
    callback.extend(when(RESCUE, "MnBasinOutflow"));
    callback.extend(unless(DIVERTED, "MnBasinReady"));
    callback.extend(divert());
    callback.push(op("endcallback", &[]));
    put(s, "MnBasinSluiceTiles", callback);
    let mut clear = divert();
    clear.extend(screen.clone());
    clear.push(op("endcallback", &[]));
    put(s, "MnBasinOutflow", clear);

    let mut wheel = bypass("MnBasinQuiet");
    wheel.extend(when(DIVERTED, "MnBasinQuiet"));
    wheel.extend(unless(WORKER, "MnBasinWestGate"));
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
    fish.extend(screen);
    fish.extend([
        op("changeblock", &["6", "2", "2"]),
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
    let mut swim = ["UP", "UP", "LEFT", "LEFT", "LEFT", "UP"]
        .map(|direction| op("step", &[direction]))
        .to_vec();
    swim.push(op("step_end", &[]));
    put(s, "MnBasinSwim", swim);
}
