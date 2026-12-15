//! Field notes, optional solutions and the six pieces of Dispatch evidence.

use std::collections::BTreeSet;

use crystal_assets::northstar_friend::POLISH;

use super::super::minnesota_atlas_routes::Stop;
use super::{Entry, Landscape, Section, note_at};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Destination {
    Town(&'static str),
    Road(usize),
}

impl Destination {
    pub(super) fn cursor(self, stops: &[Stop]) -> Option<usize> {
        stops
            .iter()
            .find(|stop| match self {
                Self::Town(name) => {
                    stop.route.is_none() && stop.landmark.name == name.replace('.', "")
                }
                Self::Road(n) => stop.route == Some(n),
            })
            .map(|stop| stop.cursor)
    }
}

pub(super) fn enabled(pack: &str) -> bool {
    pack.split('+').any(|id| id == POLISH)
}

pub(super) const CLUES: [(&str, &str, &str); 6] = [
    ("CARGO", "CARGO", "18 CALLS WENT UNANSWERED."),
    ("OPERATIONS", "OPERATIONS", "VOSS SENT JO TO STATION."),
    ("RECORDS", "RECORDS", "THE ADDRESS WAS CUT OUT."),
    ("MAINTENANCE", "MAINTENANCE", "12 BADGES. SAME NUMBER."),
    ("TRANSFER", "TRANSFER", "TESS ASKED AFTER ELLIS."),
    ("RELAY", "RELAY", "NO MEDIC WAS SENT."),
];

pub(super) fn evidence(flags: &BTreeSet<String>, index: usize) -> Entry {
    let marks = CLUES.map(|(id, ..)| flags.contains(&format!("EVENT_MN_ICE_CLUE_{id}")));
    let found = marks.iter().filter(|&&seen| seen).count();
    let (_, room, clue) = CLUES[index];
    let text = if marks[index] {
        clue
    } else {
        "NOT YET INSPECTED."
    };
    let pending = CLUES
        .iter()
        .zip(marks)
        .any(|((id, ..), seen)| seen && !flags.contains(&format!("EVENT_MN_ICE_TOLD_{id}")));
    let next = if flags.contains("EVENT_MN_ICE_CLUES_SHARED") {
        "JO HAS ALL SIX CLUES."
    } else if flags.contains("EVENT_MN_ICE_CAPTIVE_RESCUED") && pending {
        "TELL JO WHAT YOU FOUND."
    } else if found > 0 && !pending {
        "LOOK FOR MORE CLUES."
    } else {
        "CHECK DESKS AND MACHINES."
    };
    let mut page = note_at(
        Destination::Town("MINNEAPOLIS"),
        Landscape::City,
        &format!("DISPATCH  {found}/6 FOUND"),
        [room, text, "MINNEAPOLIS", next],
    );
    page.section = Section::Evidence(index);
    page.marks = marks.to_vec();
    page
}

// Preserve the room-specific walkthrough for the final reveal. The first
// two levels give only the objective and a clue the player can investigate.
pub(super) fn hints(page: &mut Entry, flags: &BTreeSet<String>, section: Section) {
    if page.hint.is_none() {
        return;
    }
    let level = match section {
        Section::Hint(n) => n.min(2),
        _ => 0,
    };
    page.hint = Some(level);
    if level == 2 {
        return;
    }
    let has = |event: &str| flags.contains(event);
    let (goal, clue) = if page.destination == Some(Destination::Road(9)) {
        let haul = has("EVENT_MN_IRON_HAUL_PRESSURE_OFF");
        let vent = has("EVENT_MN_IRON_VENT_PRESSURE_OFF");
        if has("EVENT_MN_DRILL_FEED_ISOLATED") {
            ("STOP THE DRILL.", "LOOK FOR THE CORE PANEL.")
        } else if haul && vent {
            ("CUT THE DRILL FEED.", "FOLLOW THE RED PIPE.")
        } else if haul {
            ("CLOSE THE VENT VALVE.", "TRY THE SHAFT IN HAULAGE.")
        } else if vent {
            ("CLOSE THE HAUL VALVE.", "CHECK THE VENT SHAFT.")
        } else {
            ("CLOSE BOTH MINE VALVES.", "LOOK IN THE VENT ROOM.")
        }
    } else if page.destination == Some(Destination::Town("BOUNDARY WATERS")) {
        if has("EVENT_MN_VERDIGRIM_OUTLET_CLOSED") {
            ("RESTORE CLEAN FLOW.", "FOLLOW THE CLEAN PIPE.")
        } else if has("EVENT_MN_VERDIGRIM_DRILL_STOPPED") {
            ("SEAL THE DIRTY OUTLET.", "TRACE THE SUMP PIPE.")
        } else {
            ("STOP THE PUMP DRIVE.", "LOOK FOR THE MOTOR.")
        }
    } else if !has("EVENT_MN_ICE_ENFORCER_DEFEATED") {
        ("FIND ELLIS AT DISPATCH.", "VOSS GUARDS THE CELL.")
    } else if has("EVENT_MN_ICE_HOLDING_POWER_OFF") {
        ("GET ELLIS OUT.", "CHECK THE CELL LATCH.")
    } else if !has("EVENT_MN_ICE_CARGO_FEED_OFF") {
        ("REACH THE RELAY FLOOR.", "CHECK THE CARGO BREAKER.")
    } else if !has("EVENT_MN_ICE_HQ_CARD_RECEIVED") {
        ("FIND ADA'S CARD KEY.", "MATCH THE PAD LETTERS.")
    } else {
        ("CUT POWER TO CELL LOCK.", "CHECK THE RELAY FLOOR.")
    };
    page.body = [
        goal,
        if level == 1 { clue } else { "" },
        "",
        if level == 0 {
            "DOWN FOR A CLUE."
        } else {
            "DOWN FOR EXACT STEPS."
        },
    ]
    .map(str::to_owned);
}
