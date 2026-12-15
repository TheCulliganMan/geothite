//! The university greenhouse and its outdoor prairie and marsh beds.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::super::script;
use super::{RESTORED, answer, choice, clearing, dialogue, events, gift, observation, put};
use crate::grand_marais_modpack::authoring::{self, command as c};
use crate::{CompiledGamePack, MapModule};

const TOWN: &str = "MnMankato";
const LAB: &str = "MnMankatoPrairieLab";
const LAB_ID: &str = "MN_MANKATO_PRAIRIE_LAB";
const DRY: &str = "EVENT_MN_PRAIRIE_SAND";
const WET: &str = "EVENT_MN_PRAIRIE_MUD";
const STUDY: &str = "EVENT_MN_PRAIRIE_STUDY";
const SEED: &str = "EVENT_MN_PRAIRIE_SEED";
const BLOOM: &str = "EVENT_MN_PRAIRIE_BLOOM";
const STONE: &str = "EVENT_MN_PRAIRIE_STONE";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    for flag in [DRY, WET, STUDY, SEED, BLOOM, STONE] {
        events::flag(pack, flag)?;
    }
    let town = pack.data.maps.get_mut(TOWN).context(TOWN)?;
    dialogue(town, pages)?;
    ensure!(
        town.attributes.tileset_name == "johto" && town.events.warps.len() == 6,
        "Mankato porch"
    );
    // Door, notice, two open lanes leading to the notebook, and a patch
    // of exposed soil below the potting bench. The old pond stays untouched.
    clearing(
        town,
        7,
        12,
        &[
            &[0x08, 0x09, 5, 5, 1],
            &[0x1a, 0x11, 0x45, 2, 2],
            &[1, 1, 1, 1, 1],
            &[4, 2, 0x45, 2, 2, 1],
            &[5, 2, 2, 2, 2],
        ],
    )?;
    authoring::warp(town, (15, 27), LAB_ID, 3);
    authoring::warp(town, (15, 28), "MN_MANKATO", 8);
    events::read(town, [18, 26], "MnPrairieNotice");
    events::read(town, [18, 30], "MnPrairieBeds");
    put(
        town,
        "MnPrairieNotice",
        vec![c("jumptext", &["MnPrairieNoticeText"])],
    )?;
    let reply = script(town, "MN_MK_GARDENERJourneyAftermath")?;
    reply.splice(
        0..0,
        [c("checkevent", &[BLOOM]), c("iftrue", &["MnPrairieThanks"])],
    );
    put(
        town,
        "MnPrairieThanks",
        vec![c("jumptextfaceplayer", &["MnPrairieGardenerText"])],
    )?;
    beds(town)?;
    laboratory(pack, pages)
}

fn laboratory(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    let mut room = authoring::blank(pack, "MnMinneapolisGreenhouse", LAB, LAB_ID)?;
    authoring::blocks(
        &mut room,
        6,
        6,
        "
        0e 32 16 41 16 41
        30 0f 42 2f 0f 31
        2c 2e 2d 0f 2e 2c
        06 0f 0f 0f 0f 07
        06 2d 0f 0f 2d 07
        06 0f 0b 43 0f 44",
    )?;
    for at in [(4, 11), (5, 11)] {
        authoring::warp(&mut room, at, "MN_MANKATO", 8);
    }
    authoring::warp(&mut room, (4, 10), LAB_ID, 3);
    dialogue(&mut room, pages)?;
    events::actor(
        pack,
        &mut room,
        "MnPrairieTutor",
        "SPRITE_SCIENTIST",
        [5, 5],
    )?;
    for x in [2, 3, 8, 9] {
        events::read(
            &mut room,
            [x, 8],
            if x < 4 {
                "MnPrairieSand"
            } else {
                "MnPrairieMud"
            },
        );
    }
    observation(&mut room, "MnPrairieSand", DRY)?;
    observation(&mut room, "MnPrairieMud", WET)?;
    for x in [4, 5] {
        events::read(&mut room, [x, 4], "MnPrairiePress");
    }
    put(
        &mut room,
        "MnPrairiePress",
        vec![c("jumptext", &["MnPrairiePressText"])],
    )?;
    put(
        &mut room,
        "MnPrairieTutor",
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[SEED]),
            c("iftrue", &["MnPrairieReturn"]),
            c("checkevent", &[STUDY]),
            c("iftrue", &["MnPrairieSeed"]),
            c("checkevent", &[DRY]),
            c("iffalse", &["MnPrairieWest"]),
            c("checkevent", &[WET]),
            c("iffalse", &["MnPrairieEast"]),
            c("opentext", &[]),
            c("writetext", &["MnPrairieTestText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnPrairieTryAgain"]),
            c("writetext", &["MnPrairieResultText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[STUDY]),
            c("sjump", &["MnPrairieSeed"]),
        ],
    )?;
    put(
        &mut room,
        "MnPrairieReturn",
        vec![
            c("checkevent", &[BLOOM]),
            c("iftrue", &["MnPrairieGraduation"]),
            c("checkevent", &[RESTORED]),
            c("iftrue", &["MnPrairieReady"]),
            c("jumptext", &["MnPrairieReturnText"]),
        ],
    )?;
    for label in [
        "MnPrairieGraduation",
        "MnPrairieReady",
        "MnPrairieWest",
        "MnPrairieEast",
    ] {
        put(
            &mut room,
            label,
            vec![c("jumptext", &[&format!("{label}Text")])],
        )?;
    }
    answer(&mut room, "MnPrairieTryAgain", "MnPrairieTryAgainText")?;
    gift(&mut room, "MnPrairieSeed", "MIRACLE_SEED", SEED)?;
    let manifest = "northstar-current-v1";
    events::publish_interior(pack, room, TOWN, [4, 10], manifest.into())?;
    ensure!(
        pack.report.manifests.pop().as_deref() == Some(manifest),
        "lab manifest"
    );
    pack.report.maps = pack.data.maps.len();
    Ok(())
}

fn beds(room: &mut MapModule) -> Result<()> {
    events::callback(room, "MAPCALLBACK_TILES", "MnPrairieDitch");
    put(
        room,
        "MnPrairieDitch",
        vec![
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnPrairieEnd"]),
            c("changeblock", &["20", "30", "84"]),
            c("changeblock", &["22", "30", "85"]),
            c("changeblock", &["20", "32", "88"]),
            c("changeblock", &["22", "32", "89"]),
            c("checkevent", &[BLOOM]),
            c("iffalse", &["MnPrairieEnd"]),
            c("scall", &["MnPrairiePlant"]),
            c("endcallback", &[]),
        ],
    )?;
    put(room, "MnPrairieEnd", vec![c("endcallback", &[])])?;
    put(
        room,
        "MnPrairiePlant",
        vec![
            c("changeblock", &["16", "30", "4"]),
            c("changeblock", &["16", "32", "4"]),
            c("changeblock", &["18", "32", "4"]),
            c("changeblock", &["20", "26", "4"]),
            c("changeblock", &["22", "26", "4"]),
            c("end", &[]),
        ],
    )?;
    put(
        room,
        "MnPrairieBeds",
        vec![
            c("checkevent", &[STONE]),
            c("iftrue", &["MnPrairieView"]),
            c("checkevent", &[BLOOM]),
            c("iftrue", &["MnPrairieStone"]),
            c("checkevent", &[STUDY]),
            c("iffalse", &["MnPrairieInvite"]),
            c("checkevent", &[RESTORED]),
            c("iffalse", &["MnPrairieWait"]),
            c("opentext", &[]),
            c("sjump", &["MnPrairiePick"]),
        ],
    )?;
    for label in ["MnPrairieView", "MnPrairieInvite", "MnPrairieWait"] {
        put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    choice(
        room,
        "MnPrairiePick",
        "MnPrairiePickText",
        &[
            ("PRAIRIE CLOVER", "MnPrairieHigh"),
            ("MARSH MARIGOLD", "MnPrairieLow"),
            ("LATER", "MnPrairieLeave"),
        ],
        "MnPrairieLeave",
    )?;
    answer(room, "MnPrairieHigh", "MnPrairieHighText")?;
    answer(room, "MnPrairieLeave", "MnPrairieLeaveText")?;
    put(
        room,
        "MnPrairieLow",
        vec![
            c("writetext", &["MnPrairieLowText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[BLOOM]),
            c("scall", &["MnPrairiePlant"]),
            c("sjump", &["MnPrairieStone"]),
        ],
    )?;
    gift(room, "MnPrairieStone", "SUN_STONE", STONE)
}
