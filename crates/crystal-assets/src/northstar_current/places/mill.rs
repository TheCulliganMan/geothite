//! The ghost bell on the two old mill runs and Finn's return home.
mod landmarks;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{RESTORED, answer, choice, clearing, dialogue, events, gift, observation, put};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule};

const TOWN: &str = "MnGrandRapids";
const WEST: &str = "EVENT_MN_MILL_WEST";
const EAST: &str = "EVENT_MN_MILL_EAST";
const BELL: &str = "EVENT_MN_MILL_BELL";
const GIFT: &str = "EVENT_MN_MILL_COAT";
const HOME: &str = "EVENT_MN_MILL_HOME";
const FINN: &str = "MN_MILL_FINN";
const OATLET: &str = "MN_MILL_OATLET";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for flag in [WEST, EAST, BELL, GIFT, HOME] {
        events::flag(pack, flag)?;
    }
    let mut town = pack.data.maps.get(TOWN).context(TOWN)?.clone();
    ensure!(
        town.attributes.tileset_name == "mn_winter_grand_rapids",
        "mill tiles"
    );
    dialogue(&mut town, pages)?;
    let [bell, flour] = landmarks::install(pack)?;
    clearing(&mut town, 2, 5, &[&[bell]])?;
    clearing(&mut town, 21, 5, &[&[flour]])?;
    clearing(&mut town, 9, 11, &[&[2]])?;
    events::read(&mut town, [4, 10], "MnMillRope");
    events::read(&mut town, [42, 10], "MnMillSack");
    events::actor(pack, &mut town, "MnMillMiri", "SPRITE_GRANNY", [18, 22])?;
    events::actor(pack, &mut town, FINN, "SPRITE_FISHER", [5, 10])?;
    events::actor(pack, &mut town, OATLET, "SPRITE_OATLET", [43, 10])?;
    for kind in ["MAPCALLBACK_OBJECTS", "MAPCALLBACK_SPRITES"] {
        events::callback(&mut town, kind, "MnMillActors");
    }
    // Finn follows the crew to the intake. He returns only once everyone
    // is out. Never use the depot receipt as his sprite visibility flag.
    put(
        &mut town,
        "MnMillActors",
        vec![
            c("disappear", &[FINN]),
            c("disappear", &[OATLET]),
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnMillCheckTracks"]),
            c("appear", &[FINN]),
            c("sjump", &["MnMillCheckTracks"]),
        ],
    )?;
    put(
        &mut town,
        "MnMillCheckTracks",
        vec![
            c("checkevent", &[BELL]),
            c("iffalse", &["MnMillEnd"]),
            c("appear", &[OATLET]),
            c("endcallback", &[]),
        ],
    )?;
    put(&mut town, "MnMillEnd", vec![c("endcallback", &[])])?;
    put(
        &mut town,
        OATLET,
        vec![
            c("cry", &["OATLET"]),
            c("waitsfx", &[]),
            c("jumptext", &["MnMillOatletText"]),
        ],
    )?;
    observation(&mut town, "MnMillRope", WEST)?;
    observation(&mut town, "MnMillSack", EAST)?;
    mystery(&mut town)?;
    homecoming(&mut town)?;
    pack.data.maps.insert(TOWN.into(), town);
    Ok(())
}

fn mystery(town: &mut MapModule) -> Result<()> {
    put(
        town,
        "MnMillMiri",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[GIFT]),
            c("iftrue", &["MnMillAfter"]),
            c("checkevent", &[BELL]),
            c("iftrue", &["MnMillCoat"]),
            c("checkevent", &[WEST]),
            c("iffalse", &["MnMillWest"]),
            c("checkevent", &[EAST]),
            c("iffalse", &["MnMillEast"]),
            c("opentext", &[]),
            c("sjump", &["MnMillAsk"]),
        ],
    )?;
    put(
        town,
        "MnMillAfter",
        vec![
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnMillAlarm"]),
            c("checkevent", &[HOME]),
            c("iftrue", &["MnMillAlarm"]),
            c("jumptext", &["MnMillHomeHintText"]),
        ],
    )?;
    put(
        town,
        "MnMillAlarm",
        vec![c("jumptext", &["MnMillAfterText"])],
    )?;
    for label in ["MnMillWest", "MnMillEast"] {
        put(town, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    choice(
        town,
        "MnMillAsk",
        "MnMillAskText",
        &[
            ("WATER WHEEL", "MnMillIce"),
            ("OATLET", "MnMillRinger"),
            ("NIGHT SHIFT", "MnMillShift"),
        ],
        "MnMillLater",
    )?;
    for label in ["MnMillIce", "MnMillShift", "MnMillLater"] {
        answer(town, label, &format!("{label}Text"))?;
    }
    // Start the hidden actor beneath the bell. Its entire visible run follows
    // the two snow trails and the unobstructed first lane south of the depot.
    // Miri's three possible conversation positions are all north of row 24.
    let mut dash = vec![c("big_step", &["DOWN"]); 13];
    dash.extend(vec![c("big_step", &["RIGHT"]); 39]);
    dash.extend(vec![c("big_step", &["UP"]); 14]);
    dash.extend([c("turn_head", &["DOWN"]), c("step_end", &[])]);
    put(town, "MnMillDash", dash)?;
    put(
        town,
        "MnMillRinger",
        vec![
            c("writetext", &["MnMillRingerText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("cry", &["OATLET"]),
            c("waitsfx", &[]),
            c("playsound", &["SFX_HEAL_BELL"]),
            c("waitsfx", &[]),
            c("moveobject", &[OATLET, "4", "11"]),
            c("appear", &[OATLET]),
            c("applymovement", &[OATLET, "MnMillDash"]),
            c("setevent", &[BELL]),
            c("opentext", &[]),
            c("writetext", &["MnMillDashText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("sjump", &["MnMillCoat"]),
        ],
    )?;
    gift(town, "MnMillCoat", "METAL_COAT", GIFT)
}

fn homecoming(town: &mut MapModule) -> Result<()> {
    put(
        town,
        FINN,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[HOME]),
            c("iftrue", &["MnMillSupper"]),
            c("checkevent", &[BELL]),
            c("iffalse", &["MnMillWonder"]),
            c("opentext", &[]),
            c("writetext", &["MnMillHomeText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnMillWait"]),
            c("closetext", &[]),
            c("turnobject", &[FINN, "LEFT"]),
            c("playsound", &["SFX_HEAL_BELL"]),
            c("waitsfx", &[]),
            c("opentext", &[]),
            c("writetext", &["MnMillFirstText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("playsound", &["SFX_HEAL_BELL"]),
            c("waitsfx", &[]),
            c("setevent", &[HOME]),
            c("jumptext", &["MnMillRingText"]),
        ],
    )?;
    answer(town, "MnMillWait", "MnMillWaitText")?;
    for label in ["MnMillSupper", "MnMillWonder"] {
        put(town, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    Ok(())
}
