//! Follow a Loobit's call across Leech Lake. The printed sound pattern
//! carries the same information when sound is off.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{answer, choice, clearing, dialogue, events, gift, put};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule};

const LAKE: &str = "MnLeechLake";
const NORTH: &str = "EVENT_MN_LOON_NORTH";
const ISLAND: &str = "EVENT_MN_LOON_ISLAND";
const RETURN: &str = "EVENT_MN_LOON_RETURN";
const GIFT: &str = "EVENT_MN_LOON_CHARM";
const BIRD: &str = "MN_LOON_INLET";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for flag in [NORTH, ISLAND, RETURN, GIFT] {
        events::flag(pack, flag)?;
    }
    let mut lake = pack.data.maps.get(LAKE).context(LAKE)?.clone();
    ensure!(
        lake.attributes.tileset_name == "mn_headwaters",
        "Leech shore bank"
    );
    dialogue(&mut lake, pages)?;
    // The inlet's only open side faces deep water. The second observation
    // is on the ridge above the one-way ledge, on the same side as the beach.
    clearing(&mut lake, 25, 2, &[&[0x02]])?;
    clearing(&mut lake, 25, 15, &[&[0x86]])?;
    clearing(&mut lake, 14, 8, &[&[0x02]])?;
    events::actor(pack, &mut lake, "MnLoonListener", "SPRITE_LASS", [28, 17])?;
    events::actor(pack, &mut lake, BIRD, "SPRITE_LOOBIT", [50, 5])?;
    for y in [30, 31] {
        for x in [50, 51] {
            events::read(&mut lake, [x, y], "MnLoonEcho");
        }
    }
    calls(&mut lake)?;
    listener(&mut lake)?;
    pack.data.maps.insert(LAKE.into(), lake);
    Ok(())
}

fn calls(lake: &mut MapModule) -> Result<()> {
    for (label, flag) in [(BIRD, NORTH), ("MnLoonEcho", ISLAND)] {
        let reply = format!("{label}Reply");
        put(
            lake,
            label,
            vec![
                c("cry", &["LOOBIT"]),
                c("waitsfx", &[]),
                c("checkevent", &[RETURN]),
                c("iftrue", &[&reply]),
                c("setevent", &[flag]),
                c("jumptext", &[&format!("{label}Text")]),
            ],
        )?;
        put(
            lake,
            &reply,
            vec![c("jumptext", &[&format!("{reply}Text")])],
        )?;
    }
    Ok(())
}

fn listener(lake: &mut MapModule) -> Result<()> {
    put(
        lake,
        "MnLoonListener",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[GIFT]),
            c("iftrue", &["MnLoonTogether"]),
            c("checkevent", &[RETURN]),
            c("iftrue", &["MnLoonCharm"]),
            c("checkevent", &[NORTH]),
            c("iffalse", &["MnLoonNorth"]),
            c("checkevent", &[ISLAND]),
            c("iffalse", &["MnLoonIsland"]),
            c("opentext", &[]),
            c("sjump", &["MnLoonCount"]),
        ],
    )?;
    for label in ["MnLoonNorth", "MnLoonIsland", "MnLoonTogether"] {
        put(lake, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    choice(
        lake,
        "MnLoonCount",
        "MnLoonCountText",
        &[
            ("TWO LOOBIT", "MnLoonTwo"),
            ("ONE AND AN ECHO", "MnLoonOne"),
            ("LISTEN AGAIN", "MnLoonLater"),
        ],
        "MnLoonLater",
    )?;
    answer(lake, "MnLoonLater", "MnLoonLaterText")?;
    answer(lake, "MnLoonTwo", "MnLoonTwoText")?;
    put(
        lake,
        "MnLoonOne",
        vec![
            c("writetext", &["MnLoonOneText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("turnobject", &["MnLoonListener", "RIGHT"]),
            c("cry", &["LOOBIT"]),
            c("waitsfx", &[]),
            c("faceplayer", &[]),
            c("setevent", &[RETURN]),
            c("sjump", &["MnLoonCharm"]),
        ],
    )?;
    gift(lake, "MnLoonCharm", "MYSTIC_WATER", GIFT)
}
