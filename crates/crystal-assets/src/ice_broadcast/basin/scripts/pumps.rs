//! Drains have no reset once the walkway is exposed. Only the unpowered
//! breaker pair trips on a bad input, with both stations still reachable.
use super::{EVAC, Scripts, WATCH, ask, bypass, op, put, unless, when};
use serde_json::Value;

const ISOLATED: &str = "EVENT_MN_BASIN_ISOLATED";
const POWER: &str = "EVENT_MN_BASIN_POWER";
const DRAINED: &str = "EVENT_MN_BASIN_DRAINED";
const PONTOON: &str = "EVENT_MN_BASIN_PONTOON";

fn block(x: u16, y: u16, id: &str) -> Value {
    op("changeblock", &[&x.to_string(), &y.to_string(), id])
}

fn lower() -> Vec<Value> {
    let mut changes = vec![block(14, 18, "2")];
    for x in (16..=32).step_by(2) {
        changes.push(block(x, 20, "1"));
    }
    for x in (16..=24).step_by(2) {
        changes.push(block(x, 24, "3"));
        changes.push(block(x, 26, "3"));
    }
    changes
}

fn bridge() -> Vec<Value> {
    let mut changes = vec![block(32, 22, "2")];
    for y in [14, 16, 18] {
        changes.push(block(8, y, "1"));
    }
    changes
}

fn lights() -> Vec<Value> {
    let mut changes = vec![block(32, 22, "2"), block(10, 6, "3")];
    for y in (14..=26).step_by(2) {
        changes.push(block(4, y, "1"));
    }
    changes
}

pub(super) fn install(s: &mut Scripts) {
    breakers(s);
    for id in ["Powered", "Dry", "Afloat", "PilotSafe", "DrainCold"] {
        put(
            s,
            &format!("MnBasin{id}"),
            [op("jumptext", &[&format!("MnBasin{id}Text")])],
        );
    }
    let mut cistern = bypass("MnBasinLow");
    cistern.extend(unless(DRAINED, "MnBasinReady"));
    cistern.push(op("sjump", &["MnBasinLow"]));
    put(s, "MnBasinCisternTiles", cistern);
    let mut low = lower();
    low.push(op("endcallback", &[]));
    put(s, "MnBasinLow", low);

    let mut dock = bypass("MnBasinDockOpen");
    dock.extend(when(EVAC, "MnBasinDockOpen"));
    dock.extend(unless(PONTOON, "MnBasinReady"));
    dock.extend(bridge());
    dock.push(op("endcallback", &[]));
    put(s, "MnBasinDocksTiles", dock);
    let mut open = bridge();
    open.extend([block(36, 2, "3"), op("endcallback", &[])]);
    put(s, "MnBasinDockOpen", open);

    for (name, needed, flag, repeat, done, changes) in [
        (
            "Drain",
            POWER,
            DRAINED,
            "MnBasinDry",
            "MnBasinDrainedText",
            lower(),
        ),
        (
            "Winch",
            DRAINED,
            PONTOON,
            "MnBasinAfloat",
            "MnBasinFloatedText",
            bridge(),
        ),
    ] {
        let mut steps = bypass(repeat);
        steps.extend(when(flag, repeat));
        steps.extend(unless(needed, "MnBasinDrainCold"));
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
    pilot.extend(unless(PONTOON, "MnBasinIdle"));
    pilot.extend([
        op("setevent", &[EVAC]),
        block(36, 2, "3"),
        op("refreshmap", &[]),
        op("jumptext", &["MnBasinPilotText"]),
    ]);
    put(s, "MN_BASIN_PILOT", pilot);
}

fn breakers(s: &mut Scripts) {
    let mut callback = bypass("MnBasinLit");
    callback.extend(when(POWER, "MnBasinLit"));
    callback.extend(unless(ISOLATED, "MnBasinReady"));
    callback.extend([block(32, 22, "2"), op("endcallback", &[])]);
    put(s, "MnBasinSubstationTiles", callback);
    let mut lit = lights();
    lit.push(op("endcallback", &[]));
    put(s, "MnBasinLit", lit);

    let mut cut = bypass("MnBasinPowered");
    cut.extend(when(POWER, "MnBasinPowered"));
    cut.extend(unless(WATCH, "MnBasinIdle"));
    let mut start = cut.clone();
    cut.extend(when(ISOLATED, "MnBasinTrip"));
    cut.extend([
        op("setevent", &[ISOLATED]),
        block(32, 22, "2"),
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
            block(32, 22, "19"),
            op("refreshmap", &[]),
            op("jumptext", &["MnBasinOverloadText"]),
        ],
    );
}
