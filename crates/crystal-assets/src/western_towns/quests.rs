//! River Watch and Detroit's Lake Circuit are optional, repeatable local
//! reasons to travel west. Existing apricorn press, railroad, prairie
//! trainer prize, dry kit, first pier bite and Ice Beam unlock are untouched.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use serde_json::json;

use super::{Scripts, text};
use crate::runtime_script_authoring::{command as c, refresh_event_section};
use crate::{GameDataSet, MapModule};

const MOOR: &str = "MnMoorhead";
const DETROIT: &str = "MnDetroitLakes";
const STATION: &str = "MnDetroitLakesStation";
const RIVER_HOST: &str = "MN_MOORHEAD_RIVER_NEIGHBOR";
const PORTER: &str = "MN_DETROIT_STATION_PORTER";
const BEACH: &str = "MN_DETROIT_BEACH_WARDEN";
const ACTIVE: &str = "EVENT_MN_RED_RIVER_WATCH";
const NORTH: &str = "EVENT_MN_RED_RIVER_NORTH_READ";
const SOUTH: &str = "EVENT_MN_RED_RIVER_SOUTH_READ";
const DONE: &str = "EVENT_MN_RED_RIVER_WATCH_DONE";
const CYCLE: &str = "EVENT_MN_DETROIT_LAKE_CIRCUIT";
const BRIEF: &str = "EVENT_MN_DETROIT_CIRCUIT_BRIEF";
const CATCH: &str = "EVENT_MN_DETROIT_CIRCUIT_CATCH";
const WIN: &str = "EVENT_MN_DETROIT_CIRCUIT_WON";
const SHOP: &str = "MART_MN_RED_RIVER_FIELD_SUPPLIES";

pub(super) fn record_course_catch(state: &mut crystal_core::state::GameState) {
    // Do not reset or repurpose the original local catch bit. Lake trip
    // catches are credited only during a registered and briefed round.
    let flags = &mut state.flags.event_flags;
    if flags.get(CYCLE).copied().unwrap_or(false) && flags.get(BRIEF).copied().unwrap_or(false) {
        flags.insert(CATCH.into(), true);
    }
}

impl GameDataSet {
    /// Install the additional local services after the entire prior release's
    /// flag allocation. Only new flags are appended; every old actor and
    /// service script is preserved under its existing name or fallback.
    pub fn materialize_western_quests(&mut self) -> Result<()> {
        if self.saved_story_event_constant_declares_flag(ACTIVE) {
            return Ok(());
        }
        for it in [
            "SOFT_SAND",
            "MYSTIC_WATER",
            "LURE_BALL",
            "FRESH_WATER",
            "MAX_REPEL",
            "FULL_HEAL",
        ] {
            ensure!(self.items.contains_key(it), "western field supply {it}");
        }
        let constants = &mut self.story_event_script_constants;
        let mut used: BTreeSet<u16> = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(name, _)| name.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .collect();
        for flag in [ACTIVE, NORTH, SOUTH, DONE, CYCLE, BRIEF, CATCH, WIN] {
            ensure!(
                !constants.global.contains_key(flag)
                    && !constants.maps.values().any(|m| m.contains_key(flag)),
                "duplicate western flag {flag}"
            );
            let id = used
                .last()
                .copied()
                .unwrap_or_default()
                .checked_add(1)
                .or_else(|| (1..=u16::MAX).find(|id| !used.contains(id)))
                .context("western event capacity")?;
            used.insert(id);
            constants.global.insert(flag.into(), i64::from(id));
        }
        river(self)?;
        lake(self)
    }
}

fn close(s: &mut Scripts, label: &str, lines: &[&str]) -> Result<()> {
    let body = format!("{label}Text");
    text(s, &body, lines)?;
    s.insert(
        label.into(),
        json!([
            c("writetext", &[&body]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    Ok(())
}
fn preserve(data: &GameDataSet, map: &str, s: &mut Scripts, label: &str, old: &str) -> Result<()> {
    let room = data.maps.get(map).with_context(|| map.to_owned())?;
    ensure!(
        !room.scripts.contains_key(old),
        "occupied western fallback {old}"
    );
    s.insert(
        old.into(),
        room.scripts
            .get(label)
            .with_context(|| label.to_owned())?
            .clone(),
    );
    Ok(())
}
fn talking(s: &mut Scripts, label: &str, lines: &[&str], flag: &str) -> Result<()> {
    let body = format!("{label}Text");
    text(s, &body, lines)?;
    s.insert(
        label.into(),
        json!([
            c("opentext", &[]),
            c("writetext", &[&body]),
            c("waitbutton", &[]),
            c("setevent", &[flag]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    Ok(())
}

fn river(data: &mut GameDataSet) -> Result<()> {
    let mut s = Scripts::new();
    preserve(data, MOOR, &mut s, RIVER_HOST, "MnRiverWatchOld")?;
    text(
        &mut s,
        "MnRiverWatchOfferText",
        &[
            "The RED RIVER",
            "has a long memory.",
            "After the big",
            "flood, we watch",
            "the north gauge",
            "and south drain.",
            "Could you take",
            "a reading at each?",
        ],
    )?;
    text(
        &mut s,
        "MnRiverWatchAskText",
        &[
            "The north mark",
            "is below the bank.",
            "The south drain",
            "still backs up.",
            "Which gate should",
            "we open first?",
        ],
    )?;
    close(
        &mut s,
        "MnRiverWatchStart",
        &[
            "First, read the",
            "old flood mark.",
            "Then north staff,",
            "south drain.",
            "Meet me here",
            "when you're done.",
        ],
    )?;
    close(
        &mut s,
        "MnRiverNeedGauge",
        &[
            "Read the old",
            "flood mark first.",
            "It's by the river",
            "at the north end.",
        ],
    )?;
    close(
        &mut s,
        "MnRiverNeedNorth",
        &[
            "Find the NORTH",
            "gauge by the walk.",
            "Check its mark",
            "before the drain.",
        ],
    )?;
    close(
        &mut s,
        "MnRiverNeedSouth",
        &[
            "Read the SOUTH",
            "drain marker.",
            "It's at the end",
            "of the levee walk.",
        ],
    )?;
    close(
        &mut s,
        "MnRiverWrong",
        &[
            "The north bank",
            "is already clear.",
            "Read the south",
            "marker again.",
        ],
    )?;
    close(
        &mut s,
        "MnRiverFull",
        &["Your bag is full.", "Gift held for you."],
    )?;
    close(
        &mut s,
        "MnRiverDone",
        &[
            "The south outlet",
            "is open again!",
            "Bankmaw dug the",
            "silt away for us.",
            "SOFT SAND for",
            "your ground team.",
            "The supply cart",
            "is open to you.",
        ],
    )?;
    close(&mut s, "MnRiverDecline", &["Come back anytime."])?;
    text(
        &mut s,
        "MnRiverSupplyText",
        &[
            "The levee team",
            "stocks field kits.",
            "Take what you need",
            "for the road.",
        ],
    )?;
    text(
        &mut s,
        "MnRiverNorthText",
        &[
            "NORTH STAFF",
            "Current: low.",
            "Bank is clear.",
            "Gate stays shut.",
        ],
    )?;
    text(
        &mut s,
        "MnRiverSouthText",
        &[
            "SOUTH DRAIN",
            "Silt backs up",
            "the catch basin.",
            "River is low.",
            "Open south gate",
            "to clear the silt.",
        ],
    )?;
    talking(
        &mut s,
        "MnRiverNorth",
        &[
            "NORTH STAFF",
            "Current: low.",
            "Bank is clear.",
            "Gate stays shut.",
        ],
        NORTH,
    )?;
    talking(
        &mut s,
        "MnRiverSouth",
        &[
            "SOUTH DRAIN",
            "Silt backs up",
            "the catch basin.",
            "River is low.",
            "Open south gate",
            "to clear the silt.",
        ],
        SOUTH,
    )?;
    s.insert(
        RIVER_HOST.into(),
        json!([
            c("faceplayer", &[]),
            c("opentext", &[]),
            c("checkevent", &[DONE]),
            c("iftrue", &["MnRiverSupplies"]),
            c("checkevent", &[ACTIVE]),
            c("iftrue", &["MnRiverProgress"]),
            c("writetext", &["MnRiverWatchOfferText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnRiverOld"]),
            c("setevent", &[ACTIVE]),
            c("sjump", &["MnRiverWatchStart"])
        ]),
    );
    s.insert(
        "MnRiverOld".into(),
        json!([c("closetext", &[]), c("sjump", &["MnRiverWatchOld"])]),
    );
    s.insert(
        "MnRiverProgress".into(),
        json!([
            c("checkevent", &["EVENT_MN_MOORHEAD_GAUGE_READ"]),
            c("iffalse", &["MnRiverNeedGauge"]),
            c("checkevent", &[NORTH]),
            c("iffalse", &["MnRiverNeedNorth"]),
            c("checkevent", &[SOUTH]),
            c("iffalse", &["MnRiverNeedSouth"]),
            c("writetext", &["MnRiverWatchAskText"]),
            c("sjump", &["MnRiverGateChoice"])
        ]),
    );
    // Standard two-answer native menu; the clue explicitly gives the reason
    // NOT to open the northern gate. No random sequence or failure penalty.
    s.insert(
        "MnRiverGateChoiceHeader".into(),
        json!([
            c("db", &["MENU_BACKUP_TILES"]),
            c("menu_coords", &["0", "0", "18", "6"]),
            c("dw", &["MnRiverGateChoiceList"]),
            c("db", &["1"])
        ]),
    );
    s.insert(
        "MnRiverGateChoiceList".into(),
        json!([
            c("db", &["STATICMENU_CURSOR"]),
            c("db", &["2"]),
            c("db", &["\"North gate@\""]),
            c("db", &["\"South gate@\""])
        ]),
    );
    s.insert(
        "MnRiverGateChoice".into(),
        json!([
            c("loadmenu", &["MnRiverGateChoiceHeader"]),
            c("verticalmenu", &[]),
            c("closewindow", &[]),
            c("ifequal", &["1", "MnRiverWrong"]),
            c("ifequal", &["2", "MnRiverReward"]),
            c("sjump", &["MnRiverDecline"])
        ]),
    );
    s.insert(
        "MnRiverReward".into(),
        json!([
            c("giveitem", &["SOFT_SAND", "1"]),
            c("iffalse", &["MnRiverFull"]),
            c("setevent", &[DONE]),
            c("sjump", &["MnRiverDone"])
        ]),
    );
    s.insert(
        "MnRiverSupplies".into(),
        json!([
            c("writetext", &["MnRiverSupplyText"]),
            c("promptbutton", &[]),
            c("pokemart", &["MARTTYPE_STANDARD", SHOP]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    data.marts.0.insert(
        SHOP.into(),
        vec!["FRESH_WATER".into(), "MAX_REPEL".into(), "FULL_HEAL".into()],
    );
    data.install_town_scripts(MOOR, s)?;
    add_reading(data, MOOR, [12, 4], [14, 10], "MnRiverNorth")?;
    add_reading(data, MOOR, [12, 4], [12, 20], "MnRiverSouth")
}

fn cell<'a>(data: &'a GameDataSet, map: &MapModule, x: u16, y: u16) -> Option<&'a str> {
    if x / 2 >= map.attributes.width || y / 2 >= map.attributes.height {
        return None;
    }
    let b = map
        .blocks
        .get(usize::from(y / 2) * usize::from(map.attributes.width) + usize::from(x / 2))?;
    data.tilesets
        .get(&map.attributes.tileset_name)?
        .collision
        .get(&format!("{b:02x}"))?
        .get(usize::from(y % 2 * 2 + x % 2))
        .map(String::as_str)
}

// Copy the authentic native staff placard block on unoccupied floor, not
// an invisible text trigger on the walking path. It has a solid top-left
// reading face and three clear quadrants. The sign is the only new scenery.
fn add_reading(
    data: &mut GameDataSet,
    id: &str,
    sample: [u16; 2],
    at: [u16; 2],
    script: &str,
) -> Result<()> {
    let mut room = data.maps.get(id).with_context(|| id.to_owned())?.clone();
    let width = usize::from(room.attributes.width);
    for dx in 0..2 {
        for dy in 0..2 {
            let (x, y) = (at[0] + dx, at[1] + dy);
            ensure!(
                cell(data, &room, x, y) == Some("FLOOR")
                    && !room.objects.iter().any(|a| (a.x, a.y) == (x, y))
                    && !room.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
                    && !room
                        .events
                        .coord_events
                        .iter()
                        .any(|a| (a.x, a.y) == (x, y))
                    && !room.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y)),
                "unsafe western sign {at:?}"
            );
        }
    }
    ensure!(
        cell(data, &room, sample[0], sample[1]) == Some("WALL"),
        "sample reading sign"
    );
    let src = usize::from(sample[1] / 2) * width + usize::from(sample[0] / 2);
    let dst = usize::from(at[1] / 2) * width + usize::from(at[0] / 2);
    room.blocks[dst] = room.blocks[src];
    room.events.bg_events.push(BackgroundEvent {
        x: at[0],
        y: at[1],
        event_type: "BGEVENT_READ".into(),
        script: script.into(),
    });
    refresh_event_section(&mut room);
    let attrs = &room.attributes;
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        id,
        attrs
            .map_scripts_label
            .as_deref()
            .context("western scripts")?,
        attrs
            .map_events_label
            .as_deref()
            .context("western events")?,
        &room,
    )?;
    data.map_blocks.insert(
        attrs
            .blocks_label
            .as_ref()
            .context("western blocks")?
            .clone(),
        crate::encode_base64_bytes(
            &room
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?,
        ),
    );
    data.maps.insert(id.into(), room);
    Ok(())
}

fn lake(data: &mut GameDataSet) -> Result<()> {
    let mut s = Scripts::new();
    preserve(data, STATION, &mut s, PORTER, "MnCircuitPorterOld")?;
    text(
        &mut s,
        "MnCircuitOfferText",
        &[
            "You're at the",
            "LAKE CIRCUIT desk.",
            "This is the hub",
            "for local trips.",
            "Visit the beach",
            "warden for a brief",
            "Land a local fish,",
            "then return here.",
            "Enter the circuit?",
        ],
    )?;
    text(
        &mut s,
        "MnCircuitAgainText",
        &[
            "Back for a trip?",
            "Same lake circuit.",
            "Two LURE BALLS",
            "per new catch.",
            "Register again?",
        ],
    )?;
    close(
        &mut s,
        "MnCircuitStart",
        &[
            "You're on the list",
            "Go to CITY BEACH.",
            "Talk to the warden",
            "before casting.",
        ],
    )?;
    close(
        &mut s,
        "MnCircuitBriefNeed",
        &[
            "Get the briefing",
            "at CITY BEACH.",
            "Then land a fish",
            "in DETROIT LAKES.",
        ],
    )?;
    close(
        &mut s,
        "MnCircuitCatchNeed",
        &[
            "Still no catch?",
            "Try OLD ROD first.",
            "JIGLET takes a",
            "small lure here.",
        ],
    )?;
    close(
        &mut s,
        "MnCircuitFull",
        &["Your bag is full.", "Prize held."],
    )?;
    close(
        &mut s,
        "MnCircuitPrizeTextFirst",
        &[
            "First lake circuit",
            "MYSTIC WATER!",
            "It helps your",
            "water-type moves.",
            "Come back for",
            "a new lake trip.",
        ],
    )?;
    close(
        &mut s,
        "MnCircuitPrizeTextRepeat",
        &[
            "Welcome back!",
            "Two LURE BALLS",
            "for your next",
            "trip to the lake.",
        ],
    )?;
    s.insert(
        PORTER.into(),
        json!([
            c("faceplayer", &[]),
            c("opentext", &[]),
            c("checkevent", &[CYCLE]),
            c("iftrue", &["MnCircuitProgress"]),
            c("checkevent", &[WIN]),
            c("iftrue", &["MnCircuitAgain"]),
            c("writetext", &["MnCircuitOfferText"]),
            c("sjump", &["MnCircuitRegister"])
        ]),
    );
    s.insert(
        "MnCircuitAgain".into(),
        json!([
            c("writetext", &["MnCircuitAgainText"]),
            c("sjump", &["MnCircuitRegister"])
        ]),
    );
    s.insert(
        "MnCircuitRegister".into(),
        json!([
            c("yesorno", &[]),
            c("iffalse", &["MnCircuitOld"]),
            c("clearevent", &[BRIEF]),
            c("clearevent", &[CATCH]),
            c("setevent", &[CYCLE]),
            c("sjump", &["MnCircuitStart"])
        ]),
    );
    s.insert(
        "MnCircuitOld".into(),
        json!([c("closetext", &[]), c("sjump", &["MnCircuitPorterOld"])]),
    );
    s.insert(
        "MnCircuitProgress".into(),
        json!([
            c("checkevent", &[BRIEF]),
            c("iffalse", &["MnCircuitBriefNeed"]),
            c("checkevent", &[CATCH]),
            c("iffalse", &["MnCircuitCatchNeed"]),
            c("checkevent", &[WIN]),
            c("iftrue", &["MnCircuitRepeatReward"]),
            c("giveitem", &["MYSTIC_WATER", "1"]),
            c("iffalse", &["MnCircuitFull"]),
            c("setevent", &[WIN]),
            c("clearevent", &[CYCLE]),
            c("clearevent", &[BRIEF]),
            c("clearevent", &[CATCH]),
            c("sjump", &["MnCircuitPrizeTextFirst"])
        ]),
    );
    s.insert(
        "MnCircuitRepeatReward".into(),
        json!([
            c("giveitem", &["LURE_BALL", "2"]),
            c("iffalse", &["MnCircuitFull"]),
            c("clearevent", &[CYCLE]),
            c("clearevent", &[BRIEF]),
            c("clearevent", &[CATCH]),
            c("sjump", &["MnCircuitPrizeTextRepeat"])
        ]),
    );
    data.install_town_scripts(STATION, s)?;
    let mut s = Scripts::new();
    preserve(data, DETROIT, &mut s, BEACH, "MnCircuitBeachOld")?;
    text(
        &mut s,
        "MnCircuitBeachText",
        &[
            "LAKE CIRCUIT?",
            "Use the low beach.",
            "When the lake",
            "freezes, use the",
            "ice fishing holes.",
            "Land any fish.",
            "Release or battle,",
            "both count.",
        ],
    )?;
    text(
        &mut s,
        "MnCircuitBeachRepeatText",
        &[
            "You are briefed.",
            "Good luck fishing!",
            "Report back to",
            "the station porter",
        ],
    )?;
    s.insert(
        BEACH.into(),
        json!([
            c("checkevent", &[CYCLE]),
            c("iffalse", &["MnCircuitBeachOld"]),
            c("checkevent", &[BRIEF]),
            c("iftrue", &["MnCircuitBeachRepeat"]),
            c("opentext", &[]),
            c("writetext", &["MnCircuitBeachText"]),
            c("waitbutton", &[]),
            c("setevent", &[BRIEF]),
            c("closetext", &[]),
            c("end", &[])
        ]),
    );
    s.insert(
        "MnCircuitBeachRepeat".into(),
        json!([c("jumptextfaceplayer", &["MnCircuitBeachRepeatText"])]),
    );
    text(
        &mut s,
        "MN_DETROIT_STATION_SIGNText",
        &[
            "GLACIER STATION",
            "LAKE CIRCUIT",
            "Register with",
            "station porter.",
        ],
    )?;
    data.install_town_scripts(DETROIT, s)
}
