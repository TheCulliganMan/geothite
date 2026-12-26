//! Restore the Fair's playable attractions to the current Basin edition without
//! replacing the verified external archive or disturbing the existing passport.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::command as c;
use crate::runtime_script_authoring::{choice, put};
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
            return Ok(());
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

fn text(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    let pages = lines
        .chunks(2)
        .map(|pair| AuthoredDialoguePage {
            lines: pair.iter().map(|line| (*line).to_string()).collect(),
        })
        .collect::<Vec<_>>();
    room.scripts.insert(
        label.into(),
        compile(&pages).with_context(|| label.to_owned())?,
    );
    Ok(())
}

fn say(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    text(room, &format!("{label}Text"), lines)?;
    put(
        room,
        label,
        vec![c("jumptextfaceplayer", &[&format!("{label}Text")])],
    )
}

fn finish(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    text(room, &format!("{label}Text"), lines)?;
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
    // The entrance, posted directory and attraction staff tell the same story.
    // Current 2307 comes from St. Paul Gate 5, not the retired Route 5 crossing.
    text(
        room,
        "MnFairWelcomeText",
        &[
            "STATE FAIR!",
            "Get your JOURNAL.",
            "UP for our map.",
            "DOWN for games.",
            "CORN ROAST: NE",
            "HAY SLIDE: SW",
            "GIANT WHEEL: NW",
            "CROP ART: north",
            "Three old stamps",
            "earn a RARE CANDY.",
            "Try the show ring",
            "and all the games",
            "for a BLUE RIBBON.",
            "Prize desk: SW.",
        ],
    )?;
    text(
        room,
        "MnFairWelcomeVisit0Text",
        &[
            "Back again? Try",
            "the BLUE RIBBON!",
            "JOURNAL: UP map,",
            "DOWN for games.",
            "All three games",
            "and the big show",
            "make a fair photo.",
            "Visit the girl",
            "with a red balloon",
            "on the west lawn.",
        ],
    )?;
    text(
        room,
        "MnFairGroundsMapText",
        &[
            "STATE FAIR",
            "Grandstand NW",
            "Food row NE",
            "Crop art north",
            "Barn SW  Dairy SE",
            "Gate 5 to ST.PAUL",
            "JOURNAL: passport",
            "UP map, DOWN games",
        ],
    )?;
    text(
        room,
        "MnFairMidwaySignText",
        &[
            "MIGHTY MIDWAY",
            "Wheel path north.",
            "Open your JOURNAL.",
            "DOWN for the ride!",
            "West booth: quiz.",
            "East: ring toss.",
            "The prize clerk",
            "is in the SW.",
        ],
    )?;
    text(
        room,
        "MnFairBarnSignText",
        &[
            "LIVESTOCK BARN",
            "Entrance west.",
            "Meet the handler",
            "inside for stamp.",
            "HAY SLIDE game:",
            "JOURNAL, DOWN.",
            "Show ring east.",
            "Meet ELI & JAMIE.",
        ],
    )?;
    text(
        room,
        "MnFairPavilionSignText",
        &[
            "FOOD PAVILION",
            "Fresh sweet corn!",
            "Roast nine ears.",
            "JOURNAL, DOWN.",
            "Held snacks work",
            "below half HP.",
            "Milk and lemonade:",
            "use from PACK.",
        ],
    )?;
    // Named locals and an always-present sign announce each activity. Keep
    // their shop scripts and unrelated visit/defeat replies in place.
    for (label, lines) in [
        (
            "MnFairMazeGuest052Text",
            &[
                "Nine ears to roast",
                "at the corn stand.",
                "One handle turns",
                "its neighbors too.",
                "JOURNAL, DOWN.",
                "Give it a try!",
            ][..],
        ),
        (
            "MnFairBarnExplorerText",
            &[
                "OATLET slides to",
                "her hay bales.",
                "Try HAY SLIDE in",
                "your JOURNAL here.",
            ][..],
        ),
        (
            "MnFairMazeGuest070Text",
            &[
                "The wheel is up",
                "the little lane.",
                "Open JOURNAL there",
                "to take pictures.",
            ][..],
        ),
        (
            "MnFairMazeGuest147Text",
            &[
                "Got a passport?",
                "JOURNAL, DOWN.",
                "Win the games and",
                "lead the big show.",
                "Then find the girl",
                "with a red balloon",
                "on the west lawn.",
            ][..],
        ),
    ] {
        if room.scripts.contains_key(label) {
            text(room, label, lines)?;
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
    text(
        room,
        "MnFestivalFamilyAskText",
        &[
            "Three ribbons AND",
            "the last note!",
            "Dad has the timer.",
            "Get in our photo?",
        ],
    )?;
    // The existing photo album uses this stable dialogue label for the reveal.
    text(
        room,
        "MnGlowPhotoText",
        &[
            "Ten seconds!",
            "Nine... OATLET!",
            "Come back here!",
            "CLICK!",
            "Nobody was ready.",
            "Everybody smiled.",
        ],
    )?;
    text(
        room,
        "MnFestivalFamilyDoneText",
        &[
            "One for our fridge",
            "and one for you.",
            "It's in your",
            "PHOTO ALBUM.",
            "See you next year!",
        ],
    )?;
    finish(
        room,
        "MnFestivalFamilyLater",
        &["I'll keep the red", "balloon up."],
    )?;
    say(
        room,
        "MnFestivalFamilyAgain",
        &["At school I showed", "them our picture."],
    )?;

    // Visitors respond to the specific event they actually watched. Preserve
    // every original conversation as the before-state instead of hiding it.
    for (who, flag, after, lines) in [
        (
            "MnFairMazeGuest052",
            ROAST,
            "MnGlowRoast",
            &["Nine golden ears!", "The butter is out."][..],
        ),
        (
            "MnFairBarnExplorer",
            HERD,
            "MnGlowHerd",
            &["OATLET got every", "bale. Nice work!"][..],
        ),
        (
            "MnFairMazeGuest070",
            SKY,
            "MnGlowSky",
            &["You got our photo!", "I'm waving below."][..],
        ),
        (
            "MnFairMazeGuest147",
            FAMILY,
            "MnFestivalGateCheer",
            &["What a fair!", "Keep that photo."][..],
        ),
    ] {
        if !room.scripts.contains_key(who) {
            continue;
        }
        let fallback = format!("{after}Old");
        preserve(room, who, &fallback)?;
        say(room, after, lines)?;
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
    text(
        room,
        "MnFestivalCropInviteText",
        &[
            "CROP ART judging!",
            "See the seed mats",
            "north of my stall.",
            "One's made from",
            "yellow corn, the",
            "other blue flax.",
            "Name the pictures",
            "from west to east?",
        ],
    )?;
    text(
        room,
        "MnFestivalCropAText",
        &["WEST panel:", "What grows tall?"],
    )?;
    text(
        room,
        "MnFestivalCropBText",
        &["EAST panel:", "What's swimming?"],
    )?;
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
    for (label, question, hint) in [
        (
            "MnFestivalCropAHint",
            "MnFestivalCropA",
            &["Look for the long", "ear and its husk."][..],
        ),
        (
            "MnFestivalCropBHint",
            "MnFestivalCropB",
            &["Look for the fins", "and a tail."][..],
        ),
    ] {
        text(room, &format!("{label}Text"), hint)?;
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
    text(
        room,
        "MnFestivalCropDoneText",
        &[
            "Two good grades!",
            "We used seed art",
            "to honor our farms",
            "and ten thousand",
            "lakes. PIPCORN",
            "loves the corn!",
            "CINDERFIN loves",
            "the lake picture.",
            "Show the prize",
            "clerk in the SW.",
        ],
    )?;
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
    finish(
        room,
        "MnFestivalCropEnd",
        &["See both mats,", "then come back."],
    )?;
    say(
        room,
        "MnFestivalCropRepeat",
        &["CROP ART: two", "excellent grades!"],
    )?;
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
    for (label, lines) in [
        (
            "MnFestivalNeedCrop",
            &[
                "BLUE RIBBON tour!",
                "First, crop art.",
                "Find the judge at",
                "the north booths.",
            ][..],
        ),
        (
            "MnFestivalNeedToss",
            &["Next: ring toss", "at the midway NW.", "Win the corn!"][..],
        ),
        (
            "MnFestivalNeedRoast",
            &["Try the corn roast", "in food row NE.", "JOURNAL: DOWN."][..],
        ),
        (
            "MnFestivalNeedHay",
            &["Try the hay slide", "by the barn SW.", "JOURNAL: DOWN."][..],
        ),
        (
            "MnFestivalNeedWheel",
            &["Take three photos", "on the wheel NW.", "JOURNAL: DOWN."][..],
        ),
        (
            "MnFestivalNeedRing",
            &[
                "Visit the SW show",
                "ring. Beat both",
                "ELI and JAMIE in",
                "trainer battles.",
            ][..],
        ),
        (
            "MnFestivalNeedShow",
            &[
                "One last stop:",
                "the GRANDSTAND.",
                "Lead THE LAST NOTE",
                "for the audience.",
            ][..],
        ),
        (
            "MnFestivalBlueFull",
            &["You earned it!", "Make room for a", "PP UP and return."][..],
        ),
        (
            "MnFestivalBlueAward",
            &[
                "A BLUE RIBBON!",
                "What a full day!",
                "Here's a PP UP.",
                "A move you love",
                "can go a little",
                "farther now.",
            ][..],
        ),
    ] {
        finish(room, label, lines)?;
    }
    say(
        room,
        "MnFestivalBlueRepeat",
        &["Blue ribbon champ!", "Come back anytime!"],
    )?;
    Ok(())
}
