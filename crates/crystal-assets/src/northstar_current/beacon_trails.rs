//! The pier fisher's canoe trip, the Granite Den field study and Shore Watch.
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{dialogue, places::gift, put, script};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{
    CompiledGamePack, MapModule, authored_town_geometry as geometry,
    northstar_lair_authoring as native,
};

const ITASCA: &str = "EVENT_MN_CANOE_ITASCA";
const MILLE: &str = "EVENT_MN_CANOE_MILLE";
const LENS: &str = "EVENT_MN_CANOE_LENS";
const STUDY: &str = "EVENT_MN_GRANITE_STUDY";
const CLAW: &str = "EVENT_MN_GRANITE_CLAW";

pub(super) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let pages = &story["beacon_trails"];
    for id in pages.as_object().context("trail pages")?.keys() {
        dialogue(pack.data.maps.get_mut(id).context("trail stop")?, pages)?;
    }
    for event in [ITASCA, MILLE, LENS, STUDY, CLAW] {
        native::flag(pack, event)?;
    }
    cove(
        pack,
        "MnLakeItasca",
        [36, 4],
        "MnCanoeItasca",
        ITASCA,
        MILLE,
    )?;
    cove(pack, "MnMilleLacs", [42, 8], "MnCanoeMille", MILLE, ITASCA)?;
    lake_prizes(pack)?;
    let maps = &mut pack.data.maps;
    pier(maps.get_mut("MnBemidji").context("Bemidji pier")?)?;
    granite(maps.get_mut("MnR17Cave1F").context("Granite Den")?)?;
    ranger(maps.get_mut("MnR18C00R00").context("dock ranger")?)
}

// Keep each existing receipt and full-Pack branch. A previously collected
// prize stays collected when a Returning Current or Beacon save is imported.
fn lake_prizes(pack: &mut CompiledGamePack) -> Result<()> {
    for (id, label, prize, effect) in [
        (
            "MnLeechLake",
            "MnLoonCharm",
            "BRIGHTPOWDER",
            "HELD_BRIGHTPOWDER",
        ),
        (
            "MnMilleLacs",
            "MnLakeAward",
            "FOCUS_BAND",
            "HELD_FOCUS_BAND",
        ),
    ] {
        let item = pack.data.items.get(prize).context(prize)?;
        ensure!(
            item.held_effect == effect && (1..=255).contains(&item.parameter),
            "missing {prize} battle effect"
        );
        let room = pack.data.maps.get_mut(id).context(id)?;
        let grant = script(room, label)?.first_mut().context(label)?;
        ensure!(
            *grant == c("giveitem", &["MYSTIC_WATER", "1"]),
            "unexpected {id} prize"
        );
        *grant = c("giveitem", &[prize, "1"]);
    }
    Ok(())
}

// Open a pocket in previously solid rock, preserving every existing Surf
// position. Approach from below, clear the current, then face right to read.
fn cove(
    pack: &mut CompiledGamePack,
    id: &str,
    [x, y]: [u16; 2],
    name: &str,
    here: &str,
    other: &str,
) -> Result<()> {
    let room = pack.data.maps.get_mut(id).context("lake")?;
    let index = usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2);
    ensure!(
        room.attributes.tileset_name == "mn_headwaters"
            && room.blocks.get(index) == Some(&5)
            && room
                .events
                .bg_events
                .iter()
                .all(|e| [e.x, e.y] != [x + 1, y]),
        "occupied {id} cove"
    );
    room.blocks[index] = 7;
    native::read(room, [x + 1, y], name);
    let done = format!("{name}Done");
    let both = format!("{name}Both");
    let mut rows = native::say(&format!("{name}Text"));
    rows.extend([
        c("setevent", &[here]),
        c("checkevent", &[LENS]),
        c("iftrue", &[&done]),
        c("checkevent", &[other]),
        c("iftrue", &[&both]),
        c("jumptext", &[&format!("{name}NextText")]),
    ]);
    put(room, name, rows)?;
    // The fisher points out Dad's tiny notes only after hearing both lines.
    put(room, &done, vec![c("jumptext", &[&format!("{done}Text")])])?;
    put(room, &both, vec![c("jumptext", &[&format!("{both}Text")])])?;
    let lake = &pack.data.maps[id];
    for (at, expected) in [
        ([x, y], "WHIRLPOOL"),
        ([x, y + 1], "WATER"),
        ([x, y + 2], "WATER"),
        ([x + 1, y], "BUOY"),
        ([x + 1, y + 1], "BUOY"),
        ([x + 1, y - 1], "WALL"),
        ([x + 2, y], "WALL"),
    ] {
        ensure!(
            geometry::kind(pack, lake, at)? == expected,
            "{id} cove {at:?} expected {expected}"
        );
    }
    Ok(())
}

fn pier(room: &mut MapModule) -> Result<()> {
    // The original HM handoff returns here after awarding Whirlpool.
    let greeting = script(room, "MN_BEMIDJI_PIER_FISHER")?;
    greeting.splice(
        0..0,
        [
            c("checkevent", &[LENS]),
            c("iftrue", &["MnCanoeHome"]),
            c("checkitem", &["HM_WHIRLPOOL"]),
            c("iftrue", &["MnCanoeTrip"]),
        ],
    );
    put(
        room,
        "MnCanoeTrip",
        vec![
            c("checkevent", &[ITASCA]),
            c("iffalse", &["MnCanoeCheckMille"]),
            c("checkevent", &[MILLE]),
            c("iffalse", &["MnCanoeFindMille"]),
            c("sjump", &["MnCanoeLens"]),
        ],
    )?;
    put(
        room,
        "MnCanoeCheckMille",
        vec![
            c("checkevent", &[MILLE]),
            c("iftrue", &["MnCanoeFindItasca"]),
            c("sjump", &["MnCanoeFindBoth"]),
        ],
    )?;
    for label in [
        "MnCanoeFindBoth",
        "MnCanoeFindItasca",
        "MnCanoeFindMille",
        "MnCanoeHome",
    ] {
        put(
            room,
            label,
            vec![c("jumptextfaceplayer", &[&format!("{label}Text")])],
        )?;
    }
    gift(room, "MnCanoeLens", "SCOPE_LENS", LENS)
}

fn granite(room: &mut MapModule) -> Result<()> {
    // This is an optional, single-exit side cave. Its existing walk, loot
    // and way out remain available without Flash.
    ensure!(
        room.events.warps.len() == 1 && room.attributes.time_of_day.as_deref() == Some("nite"),
        "Granite Den entrance"
    );
    room.attributes.palette = Some("dark".into());
    room.attributes.time_of_day = Some("dark".into());
    *script(room, "MN_INTERIOR_R17_LICHEN_READER")? = vec![
        c("faceplayer", &[]),
        c("checkevent", &[CLAW]),
        c("iftrue", &["MnGraniteAfter"]),
        c("checkevent", &[STUDY]),
        c("iftrue", &["MnGraniteClaw"]),
        c("checkflag", &["STATUSFLAGS_FLASH"]),
        c("iffalse", &["MnGraniteDark"]),
        c("opentext", &[]),
        c("writetext", &["MN_INTERIOR_R17_LICHEN_READERInteriorText"]),
        c("yesorno", &[]),
        c("iffalse", &["MnGraniteAgain"]),
        c("closetext", &[]),
        c("setevent", &[STUDY]),
        c("sjump", &["MnGraniteClaw"]),
    ];
    put(
        room,
        "MnGraniteAgain",
        vec![
            c("writetext", &["MnGraniteAgainText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    for label in ["MnGraniteAfter", "MnGraniteDark"] {
        put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    gift(room, "MnGraniteClaw", "QUICK_CLAW", CLAW)
}

fn ranger(room: &mut MapModule) -> Result<()> {
    // Keypout never bites a Super Rod. Only a Good Rod owner should
    // receive Lure Balls in place of the rod.
    let rows = script(room, "MN_R18_DOCK_RANGER")?;
    let i = rows
        .iter()
        .position(|row| *row == c("checkitem", &["SUPER_ROD"]))
        .context("Shore Watch rod checks")?;
    ensure!(
        rows.get(i + 1) == Some(&c("iftrue", &["MN_R18_WatchHasRod"]))
            && rows.get(i + 2) == Some(&c("checkitem", &["GOOD_ROD"])),
        "unexpected Shore Watch reward"
    );
    rows.drain(i..i + 2);
    Ok(())
}
