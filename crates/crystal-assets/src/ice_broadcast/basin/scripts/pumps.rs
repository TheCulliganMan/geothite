//! One map now holds both switch bays, the drawdown bridge and the quay.
//! Restore from the furthest receipt backwards, without granting anything
//! to a traveller arriving on the old side of the intake.
use serde_json::Value;

use super::{EVAC, Scripts, WATCH, ask, bypass, directory, op, put, unless, when};

const ISOLATED: &str = "EVENT_MN_BASIN_ISOLATED";
const POWER: &str = "EVENT_MN_BASIN_POWER";
const DRAINED: &str = "EVENT_MN_BASIN_DRAINED";
const PONTOON: &str = "EVENT_MN_BASIN_PONTOON";

fn block(x: u16, y: u16, id: &str) -> Value {
    op("changeblock", &[&x.to_string(), &y.to_string(), id])
}

fn lower() -> Vec<Value> {
    let mut changes = vec![block(34, 20, "3")];
    for x in (36..=52).step_by(2) {
        changes.push(block(x, 22, "1"));
    }
    // The cascade next to the control drains through the exposed grating.
    for x in [36, 38, 40] {
        for y in [16, 18, 20] {
            changes.push(block(x, y, "8"));
        }
    }
    changes
}

fn bridge() -> Vec<Value> {
    let mut changes = vec![block(74, 40, "3")];
    for y in (12..=18).step_by(2) {
        changes.push(block(56, y, "4"));
    }
    changes
}

fn lights() -> [Value; 2] {
    [block(32, 34, "2"), block(8, 24, "3")]
}

pub(super) fn install(s: &mut Scripts) {
    restore(s);
    breakers(s);
    for id in [
        "Powered",
        "Dry",
        "Afloat",
        "PilotSafe",
        "DrainCold",
        "WinchFlooded",
        "PilotWaiting",
        "SwitchLocked",
        "AlreadyCut",
    ] {
        put(
            s,
            &format!("MnBasin{id}"),
            [op("jumptext", &[&format!("MnBasin{id}Text")])],
        );
    }
    directory(
        s,
        "MnBasinReservoirPlan",
        "MnBasinReservoirPlanText",
        &[
            ("EVENT_MN_SURVEY_RESTORED", "MnBasinWorksSafeText"),
            (EVAC, "MnBasinPilotSafeText"),
            (PONTOON, "MnBasinAfloatText"),
            (DRAINED, "MnBasinDryText"),
            (POWER, "MnBasinPoweredText"),
            (ISOLATED, "MnBasinAlreadyCutText"),
            (WATCH, "MnBasinSwitchOrderText"),
        ],
    );
    // The named signs around the dam repeat the same current work order.
    for label in [
        "MnBasinSwitchNotice",
        "MnBasinDamNotice",
        "MnBasinDockNotice",
    ] {
        put(s, label, [op("sjump", &["MnBasinReservoirPlan"])]);
    }
    for (name, needed, flag, repeat, blocked, done, changes) in [
        (
            "Drain",
            POWER,
            DRAINED,
            "MnBasinDry",
            "MnBasinDrainCold",
            "MnBasinDrainedText",
            lower(),
        ),
        (
            "Winch",
            DRAINED,
            PONTOON,
            "MnBasinAfloat",
            "MnBasinWinchFlooded",
            "MnBasinFloatedText",
            bridge(),
        ),
    ] {
        let mut steps = bypass(repeat);
        steps.extend(when(flag, repeat));
        steps.extend(unless(needed, blocked));
        steps.extend(ask(&format!("MnBasin{name}Text")));
        steps.extend(changes);
        steps.extend([
            op("setevent", &[flag]),
            op("refreshmap", &[]),
            op("jumptext", &[done]),
        ]);
        put(s, &format!("MnBasin{name}"), steps);
    }
    let mut pilot = vec![op("faceplayer", &[])];
    pilot.extend(bypass("MnBasinPilotSafe"));
    pilot.extend(when(EVAC, "MnBasinPilotSafe"));
    pilot.extend(unless(PONTOON, "MnBasinPilotWaiting"));
    pilot.extend([
        op("setevent", &[EVAC]),
        block(78, 2, "5"),
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinPilotText"]),
    ]);
    put(s, "MN_BASIN_PILOT", pilot);
}

fn restore(s: &mut Scripts) {
    let mut callback = bypass("MnBasinDockOpen");
    callback.extend(when(EVAC, "MnBasinDockOpen"));
    callback.extend(when(PONTOON, "MnBasinPontoonUp"));
    callback.extend(when(DRAINED, "MnBasinLow"));
    callback.extend(when(POWER, "MnBasinLit"));
    callback.extend(unless(ISOLATED, "MnBasinReady"));
    callback.extend([block(32, 34, "2"), op("endcallback", &[])]);
    put(s, "MnBasinCisternTiles", callback);
    put(
        s,
        "MnBasinDockOpen",
        [block(78, 2, "5"), op("sjump", &["MnBasinPontoonUp"])],
    );
    let mut raised = bridge();
    raised.push(op("sjump", &["MnBasinLow"]));
    put(s, "MnBasinPontoonUp", raised);
    let mut drained = lower();
    drained.push(op("sjump", &["MnBasinLit"]));
    put(s, "MnBasinLow", drained);
    let mut lit = lights().to_vec();
    lit.push(op("endcallback", &[]));
    put(s, "MnBasinLit", lit);
}

fn breakers(s: &mut Scripts) {
    let mut cut = bypass("MnBasinPowered");
    cut.extend(when(POWER, "MnBasinPowered"));
    cut.extend(unless(WATCH, "MnBasinSwitchLocked"));
    let mut start = cut.clone();
    // A second A press at CUT just reads the existing state. Only
    // trying to START before CUT faults the relay.
    cut.extend(when(ISOLATED, "MnBasinAlreadyCut"));
    cut.extend([
        op("setevent", &[ISOLATED]),
        block(32, 34, "2"),
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinCutText"]),
    ]);
    put(s, "MnBasinCut", cut);
    start.extend(unless(ISOLATED, "MnBasinTrip"));
    start.extend(lights());
    start.extend([
        op("setevent", &[POWER]),
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinStartText"]),
    ]);
    put(s, "MnBasinStart", start);
    put(
        s,
        "MnBasinTrip",
        [
            op("clearevent", &[ISOLATED]),
            block(32, 34, "6"),
            op("refreshmap", &[]),
            op("jumptext", &["MnBasinOverloadText"]),
        ],
    );
}
