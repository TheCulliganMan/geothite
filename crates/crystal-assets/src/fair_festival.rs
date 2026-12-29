//! Restore the Fair's playable attractions to the current Basin edition without
//! replacing the verified external archive or disturbing the existing passport.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::character_continuity::refresh_existing_scenes;
use crate::runtime_script_authoring::{choice, command as c, put, scene_text};
use crate::{GameDataSet, MapModule};

mod crowd;

const FAIR: &str = "MnStateFairgrounds";
const FAMILY: &str = "EVENT_MN_FAIR_FAMILY";
const CROP: &str = "EVENT_MN_FAIR_CROP_ART";
const RIBBON: &str = "EVENT_MN_FAIR_BLUE_RIBBON";
const ROAST: &str = "EVENT_MN_FAIR_ROAST";
const HERD: &str = "EVENT_MN_FAIR_HERD";
const SKY: &str = "EVENT_MN_FAIR_SKY";
const ENCORE: &str = "EVENT_MN_FAIR_ENCORE";
const PRIZE: &str = "EVENT_MN_FAIR_PRIZE_CLAIMED";
const TOSS: &str = "EVENT_MN_FAIR_GAME_PRIZE";
const RING: &str = "EVENT_MN_FAIR_RING_DEFEATED";
const JUNIOR: &str = "EVENT_MN_FAIR_JUNIOR_DEFEATED";
const FLAGS: [&str; 9] = [
    ROAST,
    HERD,
    SKY,
    "EVENT_MN_FAIR_ROAST_GOLD",
    "EVENT_MN_FAIR_HERD_GOLD",
    "EVENT_MN_FAIR_SKY_GOLD",
    FAMILY,
    CROP,
    RIBBON,
];

impl GameDataSet {
    /// Install the Fair festival on the current runtime map. Existing NPC slots,
    /// warps, passport rewards and pre-existing event indices are retained.
    ///
    /// # Errors
    /// Rejects missing speakers, invalid text or inability to register events.
    pub fn materialize_fair_festival(&mut self) -> Result<()> {
        let Some(before) = self.maps.get(FAIR) else {
            return Ok(());
        };
        if before.scripts.contains_key("MnFestivalCropA") {
            return refresh_existing_scenes(self, FAIR, |label| {
                label.starts_with("MnFestival")
                    || label.starts_with("MnFair")
                    || label.starts_with("MnGlow")
            });
        }
        let mut room = before.clone();
        for speaker in [
            "MnFairBalloonKid",
            "MnFairNorthVolunteer",
            "MnFairPrizeClerk",
        ] {
            ensure!(
                room.objects.iter().any(|actor| actor.script == speaker),
                "missing fair staff {speaker}"
            );
        }
        ensure!(self.items.contains_key("PP_UP"), "Fair blue ribbon item");
        let constants = &mut self.story_event_script_constants;
        // Append after every previously shipped runtime overlay. In particular
        // never renumber the earlier passport, Grandstand or Basin story flags.
        let mut last = constants
            .global
            .iter()
            .chain(constants.maps.values().flatten())
            .filter(|(key, _)| key.starts_with("EVENT_"))
            .map(|(_, &value)| value)
            .max()
            .context("regional event flags")?;
        for flag in FLAGS {
            if !constants.global.contains_key(flag)
                && !constants.maps.values().any(|map| map.contains_key(flag))
            {
                last = last.checked_add(1).context("fair event capacity")?;
                ensure!(u16::try_from(last).is_ok(), "fair event capacity");
                constants.global.insert(flag.into(), last);
            }
        }

        information(&mut room)?;
        photos(&mut room)?;
        crop_art(&mut room)?;
        blue_ribbon(&mut room)?;
        crowd::install(self, &mut room)?;

        let attrs = &room.attributes;
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            FAIR,
            attrs.map_scripts_label.as_deref().context("fair scripts")?,
            attrs.map_events_label.as_deref().context("fair events")?,
            &room,
        )?;
        // Reassemble the changed payload, not the cached original room.
        self.maps.remove(FAIR);
        let mut revised = self.assemble_map_module_from_compiled_payloads(FAIR)?;
        // Any earlier geometry overlay remains authoritative. We only edit
        // script bodies and stationary guest placements, not terrain, actor IDs, or warps.
        revised.blocks = room.blocks;
        self.maps.insert(FAIR.to_owned(), revised);
        Ok(())
    }
}

fn say(room: &mut MapModule, label: &str) -> Result<()> {
    scene_text(room, &format!("{label}Text"))?;
    put(
        room,
        label,
        vec![c("jumptextfaceplayer", &[&format!("{label}Text")])],
    )
}

fn finish(room: &mut MapModule, label: &str) -> Result<()> {
    scene_text(room, &format!("{label}Text"))?;
    put(
        room,
        label,
        vec![
            c("writetext", &[&format!("{label}Text")]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}

fn preserve(room: &mut MapModule, speaker: &str, fallback: &str) -> Result<()> {
    let prior = room
        .scripts
        .get(speaker)
        .cloned()
        .with_context(|| speaker.to_owned())?;
    ensure!(
        room.scripts.insert(fallback.into(), prior).is_none(),
        "occupied script {fallback}"
    );
    Ok(())
}

fn information(room: &mut MapModule) -> Result<()> {
    for label in [
        "MnFairWelcomeText",
        "MnFairWelcomeVisit0Text",
        "MnFairGroundsMapText",
        "MnFairMidwaySignText",
        "MnFairBarnSignText",
        "MnFairPavilionSignText",
    ] {
        scene_text(room, label)?;
    }
    // Older fairs may not have all four visitors.
    for label in [
        "MnFairMazeGuest052Text",
        "MnFairBarnExplorerText",
        "MnFairMazeGuest070Text",
        "MnFairMazeGuest147Text",
    ] {
        if room.scripts.contains_key(label) {
            scene_text(room, label)?;
        }
    }
    Ok(())
}

fn photos(room: &mut MapModule) -> Result<()> {
    let girl = "MnFairBalloonKid";
    preserve(room, girl, "MnFestivalBalloonOld")?;
    let mut rows = vec![c("faceplayer", &[])];
    for flag in [ROAST, HERD, SKY, ENCORE] {
        rows.extend([
            c("checkevent", &[flag]),
            c("iffalse", &["MnFestivalBalloonOld"]),
        ]);
    }
    rows.extend([
        c("checkevent", &[FAMILY]),
        c("iftrue", &["MnFestivalFamilyAgain"]),
        c("opentext", &[]),
        c("writetext", &["MnFestivalFamilyAskText"]),
        c("yesorno", &[]),
        c("iffalse", &["MnFestivalFamilyLater"]),
        c("playsound", &["SFX_GLASS_TING"]),
        c("writetext", &["MnGlowPhotoText"]),
        c("promptbutton", &[]),
        c("waitsfx", &[]),
        c("setevent", &[FAMILY]),
        c("writetext", &["MnFestivalFamilyDoneText"]),
        c("promptbutton", &[]),
        c("closetext", &[]),
        c("end", &[]),
    ]);
    room.scripts.insert(girl.into(), rows.into());
    scene_text(room, "MnFestivalFamilyAskText")?;
    scene_text(room, "MnGlowPhotoText")?;
    scene_text(room, "MnFestivalFamilyDoneText")?;
    finish(room, "MnFestivalFamilyLater")?;
    say(room, "MnFestivalFamilyAgain")?;

    // Visitors respond to the specific event they actually watched. Preserve
    // every original conversation as the before-state instead of hiding it.
    for (who, flag, after) in [
        ("MnFairMazeGuest052", ROAST, "MnGlowRoast"),
        ("MnFairBarnExplorer", HERD, "MnGlowHerd"),
        ("MnFairMazeGuest070", SKY, "MnGlowSky"),
        ("MnFairMazeGuest147", FAMILY, "MnFestivalGateCheer"),
    ] {
        if !room.scripts.contains_key(who) {
            continue;
        }
        let fallback = format!("{after}Old");
        preserve(room, who, &fallback)?;
        say(room, after)?;
        room.scripts.insert(
            who.into(),
            Value::Array(vec![
                c("faceplayer", &[]),
                c("checkevent", &[flag]),
                c("iftrue", &[after]),
                c("sjump", &[&fallback]),
            ]),
        );
    }
    Ok(())
}

fn crop_art(room: &mut MapModule) -> Result<()> {
    let host = "MnFairNorthVolunteer";
    room.scripts.insert(
        host.into(),
        Value::Array(vec![
            c("faceplayer", &[]),
            c("checkevent", &[CROP]),
            c("iftrue", &["MnFestivalCropRepeat"]),
            c("opentext", &[]),
            c("writetext", &["MnFestivalCropInviteText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnFestivalCropEnd"]),
            c("sjump", &["MnFestivalCropA"]),
        ]),
    );
    scene_text(room, "MnFestivalCropInviteText")?;
    scene_text(room, "MnFestivalCropAText")?;
    scene_text(room, "MnFestivalCropBText")?;
    choice(
        room,
        "MnFestivalCropA",
        "MnFestivalCropAText",
        &[
            ("APPLE", "MnFestivalCropAHint"),
            ("CORN", "MnFestivalCropB"),
            ("PINE", "MnFestivalCropAHint"),
        ],
        "MnFestivalCropEnd",
    )?;
    choice(
        room,
        "MnFestivalCropB",
        "MnFestivalCropBText",
        &[
            ("FISH", "MnFestivalCropDone"),
            ("OATLET", "MnFestivalCropBHint"),
            ("BEE", "MnFestivalCropBHint"),
        ],
        "MnFestivalCropEnd",
    )?;
    for (label, question) in [
        ("MnFestivalCropAHint", "MnFestivalCropA"),
        ("MnFestivalCropBHint", "MnFestivalCropB"),
    ] {
        scene_text(room, &format!("{label}Text"))?;
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("promptbutton", &[]),
                c("sjump", &[question]),
            ],
        )?;
    }
    scene_text(room, "MnFestivalCropDoneText")?;
    put(
        room,
        "MnFestivalCropDone",
        vec![
            c("setevent", &[CROP]),
            c("writetext", &["MnFestivalCropDoneText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    finish(room, "MnFestivalCropEnd")?;
    say(room, "MnFestivalCropRepeat")?;
    Ok(())
}

fn blue_ribbon(room: &mut MapModule) -> Result<()> {
    let clerk = "MnFairPrizeClerk";
    preserve(room, clerk, "MnFestivalPrizeOld")?;
    // The original three-stamp prize and its imported saves stay valid. An
    // optional second award now gives the whole visit a substantive finish.
    room.scripts.insert(
        clerk.into(),
        Value::Array(vec![
            c("faceplayer", &[]),
            c("checkevent", &[PRIZE]),
            c("iffalse", &["MnFestivalPrizeOld"]),
            c("checkevent", &[RIBBON]),
            c("iftrue", &["MnFestivalBlueRepeat"]),
            c("opentext", &[]),
            c("checkevent", &[CROP]),
            c("iffalse", &["MnFestivalNeedCrop"]),
            c("checkevent", &[TOSS]),
            c("iffalse", &["MnFestivalNeedToss"]),
            c("checkevent", &[ROAST]),
            c("iffalse", &["MnFestivalNeedRoast"]),
            c("checkevent", &[HERD]),
            c("iffalse", &["MnFestivalNeedHay"]),
            c("checkevent", &[SKY]),
            c("iffalse", &["MnFestivalNeedWheel"]),
            c("checkevent", &[RING]),
            c("iffalse", &["MnFestivalNeedRing"]),
            c("checkevent", &[JUNIOR]),
            c("iffalse", &["MnFestivalNeedRing"]),
            c("checkevent", &[ENCORE]),
            c("iffalse", &["MnFestivalNeedShow"]),
            c("giveitem", &["PP_UP", "1"]),
            c("iffalse", &["MnFestivalBlueFull"]),
            c("setevent", &[RIBBON]),
            c("sjump", &["MnFestivalBlueAward"]),
        ]),
    );
    for label in [
        "MnFestivalNeedCrop",
        "MnFestivalNeedToss",
        "MnFestivalNeedRoast",
        "MnFestivalNeedHay",
        "MnFestivalNeedWheel",
        "MnFestivalNeedRing",
        "MnFestivalNeedShow",
        "MnFestivalBlueFull",
        "MnFestivalBlueAward",
    ] {
        finish(room, label)?;
    }
    say(room, "MnFestivalBlueRepeat")?;
    Ok(())
}
