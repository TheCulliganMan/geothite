//! Pull the false tape off the air, patch through the lake, then go live.
//! Each lit deck is persistent so leaving to heal never erases a partial take.
use super::{
    BELL, CLEAR, FEED, FIRST, GUARD, SECOND, Scripts, TECH, TUNED, op, put, say, unless, when,
};

pub(super) fn install(s: &mut Scripts) {
    put(
        s,
        "MnRadioLineDoors",
        [
            op("checkevent", &[FEED]),
            op("iffalse", &["MnRadioDone"]),
            op("changeblock", &["10", "4", "1"]),
            op("changeblock", &["14", "8", "1"]),
            op("endcallback", &[]),
        ],
    );
    put(
        s,
        "MnRadioPanel",
        [
            op("checkevent", &[FEED]),
            op("iffalse", &["MnRadioFeedFirst"]),
            op("jumptext", &["MnRadioPanelOpenText"]),
        ],
    );
    for (deck, x, flag, previous, text) in [
        ("MnRadioMiddle", "8", FIRST, None, "MnRadioMiddleText"),
        (
            "MnRadioRight",
            "12",
            SECOND,
            Some(FIRST),
            "MnRadioRightText",
        ),
        ("MnRadioLeft", "4", TUNED, Some(SECOND), "MnRadioLeftText"),
    ] {
        let mut steps = Vec::new();
        steps.extend(unless(TECH, "MnRadioLocked"));
        steps.extend(when(FEED, "MnRadioRecorded"));
        steps.extend(when(flag, "MnRadioLit"));
        if let Some(prior) = previous {
            steps.extend(unless(prior, "MnRadioReset"));
        }
        steps.extend([
            op("setevent", &[flag]),
            op("changeblock", &[x, "4", "2"]),
            op("refreshmap", &[]),
            op("jumptext", &[text]),
        ]);
        put(s, deck, steps);
    }
    let mut reset = Vec::new();
    let mut resume = Vec::new();
    for (x, flag) in [("8", FIRST), ("12", SECOND), ("4", TUNED)] {
        reset.extend([op("clearevent", &[flag]), op("changeblock", &[x, "4", "3"])]);
        resume.extend(unless(flag, "MnRadioDone"));
        resume.push(op("changeblock", &[x, "4", "2"]));
    }
    reset.extend([op("refreshmap", &[]), op("jumptext", &["MnRadioResetText"])]);
    put(s, "MnRadioReset", reset);
    resume.extend(unless(FEED, "MnRadioDone"));
    resume.extend([op("changeblock", &["14", "2", "4"]), op("endcallback", &[])]);
    put(s, "MnRadioDials", resume);
    for id in [
        "MnRadioLocked",
        "MnRadioRecorded",
        "MnRadioLit",
        "MnRadioOrder",
        "MnRadioUnready",
        "MnRadioQuietMic",
    ] {
        put(s, id, [op("jumptext", &[&format!("{id}Text")])]);
    }
    let mut master = Vec::new();
    master.extend(when(FEED, "MnRadioRecorded"));
    master.extend(unless(GUARD, "MnRadioGuardFirst"));
    master.extend(unless(TECH, "MnRadioLocked"));
    master.extend(unless(TUNED, "MnRadioOrder"));
    master.extend([
        op("opentext", &[]),
        op("writetext", &["MnRadioMasterText"]),
        op("yesorno", &[]),
        op("iffalse", &["MnRadioStay"]),
        op("closetext", &[]),
        op("setevent", &[FEED]),
        op("changeblock", &["14", "2", "4"]),
        op("refreshmap", &[]),
        op("jumptext", &["MnRadioPatchText"]),
    ]);
    put(s, "MnRadioMaster", master);

    put(
        s,
        "MnRadioTowerLights",
        [
            op("checkevent", &[CLEAR]),
            op("iffalse", &["MnRadioDone"]),
            op("scall", &["MnRadioLights"]),
            op("endcallback", &[]),
        ],
    );
    put(
        s,
        "MnRadioLights",
        [
            op("changeblock", &["8", "0", "35"]),
            op("changeblock", &["8", "2", "34"]),
            op("changeblock", &["8", "4", "5"]),
            op("changeblock", &["6", "4", "6"]),
            op("changeblock", &["10", "4", "6"]),
            op("end", &[]),
        ],
    );
    let mut mic = Vec::new();
    mic.extend(when(CLEAR, "MnRadioQuietMic"));
    mic.extend(unless(FEED, "MnRadioFeedFirst"));
    mic.extend(unless(BELL, "MnRadioUnready"));
    mic.extend([
        op("opentext", &[]),
        op("writetext", &["MnRadioMicText"]),
        op("yesorno", &[]),
        op("iffalse", &["MnRadioStay"]),
        op("closetext", &[]),
        op("scall", &["MnRadioLights"]),
        op("refreshmap", &[]),
    ]);
    mic.extend(say("MnRadioLiveText"));
    mic.extend([
        op("setevent", &[CLEAR]),
        op("jumptext", &["MnRadioReturnText"]),
    ]);
    put(s, "MnRadioMic", mic);
}
