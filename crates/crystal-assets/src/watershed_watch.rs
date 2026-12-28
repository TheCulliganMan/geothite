//! A real second-act field campaign. All new event IDs are allocated after the
//! shipped trainer receipts; existing hunts and Cup remain independently open.
use crate::runtime_script_authoring::{callback, command as c, refresh_event_section, text};
use crate::{GameDataSet, MapModule, TrainerPortraitOverrides};
use anyhow::{Context, Result, ensure};
use crystal_core::{
    map::{CoordEvent, ObjectEvent},
    models::trainer::TrainerPartyPokemon,
};
use serde_json::Value;

const CHAMP: &str = "EVENT_MN_LEAGUE_CHAMPION";
const BRIEF: &str = "EVENT_MN_WATCH_BRIEF";
const DOCK: &str = "EVENT_MN_WATCH_DOCK";
const NET: &str = "EVENT_MN_WATCH_NET";
const FISH: &str = "EVENT_MN_WATCH_FISH";
const FEN: &str = "EVENT_MN_WATCH_FEN";
const NORTH: &str = "EVENT_MN_WATCH_NORTH";
const EAST: &str = "EVENT_MN_WATCH_EAST";
const BIRD: &str = "EVENT_MN_WATCH_BIRD";
const GROVE: &str = "EVENT_MN_WATCH_GROVE";
const WON: &str = "EVENT_MN_WATCH_SOREN";
const RESCUED: &str = "EVENT_MN_WATCH_RESCUED";
const DONE: &str = "EVENT_MN_WATCH_DONE";
const GIFT: &str = "EVENT_MN_WATCH_GIFT";
const FLAGS: [&str; 13] = [
    BRIEF, DOCK, NET, FISH, FEN, NORTH, EAST, BIRD, GROVE, WON, RESCUED, DONE, GIFT,
];
const CLINIC: &str = "MnElyPokecenter1F";
const DOCK_MAP: &str = "MnBoundaryWaters";
const FEN_MAP: &str = "MnLayeredFen";
const GROVE_MAP: &str = "MnStillrootGrove";
const GUIDE: &str = "MnWatchElyAnja";
const DOCK_ANJA: &str = "MnWatchDockAnja";
const FEN_ANJA: &str = "MnWatchFenAnja";
const GROVE_ANJA: &str = "MnWatchGroveAnja";
const FISH_ACTOR: &str = "MnWatchBarbelisk";
const NET_ACTOR: &str = "MnWatchNet";
const NORTH_ACTOR: &str = "MnWatchNorthMarker";
const EAST_ACTOR: &str = "MnWatchEastMarker";
const FEN_BIRD: &str = "MnWatchFenLoobit";
const COLLECTOR: &str = "MnWatchSoren";
const GROVE_BIRD: &str = "MnWatchGroveLoobit";
const TRAINER: &str = "MN_WATCH_SOREN";

fn put(room: &mut MapModule, label: &str, rows: Vec<Value>) {
    room.scripts.insert(label.to_owned(), Value::Array(rows));
}
fn talk(room: &mut MapModule, label: &str, lines: &[&str]) {
    let body = format!("{label}Text");
    text(room, &body, lines);
    put(room, label, vec![c("jumptext", &[&body])]);
}
fn say(label: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[label]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}
fn guarded(flag: &str, yes: bool, other: &str) -> Vec<Value> {
    vec![
        c("checkevent", &[flag]),
        c(if yes { "iffalse" } else { "iftrue" }, &[other]),
    ]
}
fn close() -> Vec<Value> {
    vec![c("closetext", &[]), c("end", &[])]
}
fn available(data: &GameDataSet, room: &MapModule, x: u16, y: u16) -> bool {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let Some(block) = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))
    else {
        return false;
    };
    let Some(roles) = data
        .tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|t| t.collision.get(&format!("{block:02x}")))
    else {
        return false;
    };
    roles
        .get(usize::from(y % 2 * 2 + x % 2))
        .is_some_and(|r| r == "FLOOR")
        && !room.objects.iter().any(|a| a.x == x && a.y == y)
        && !room.events.warps.iter().any(|a| a.x == x && a.y == y)
        && !room
            .events
            .coord_events
            .iter()
            .any(|a| a.x == x && a.y == y)
        && !room.events.bg_events.iter().any(|a| a.x == x && a.y == y)
}
fn actor(
    data: &GameDataSet,
    room: &mut MapModule,
    label: &str,
    sprite: &str,
    x: u16,
    y: u16,
    visible: &[(&str, bool)],
) -> Result<()> {
    ensure!(
        available(data, room, x, y),
        "Watch actor anchor {} {label} {x},{y}",
        room.id
    );
    ensure!(
        room.objects.len() < crystal_core::world::object_capacity::MAX_MAP_OBJECTS,
        "Watch actor cap"
    );
    room.objects.push(ObjectEvent {
        sprite: sprite.into(),
        sprite_has_facings: sprite != "SPRITE_POKE_BALL",
        x,
        y,
        spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: label.into(),
        label: Some(label.into()),
        event_flag: "-1".into(),
        object_identifier: Some(label.into()),
        sightline_direction_override: None,
    });
    let show = format!("{label}Visibility");
    let hide = format!("{label}Hidden");
    let mut rows = guarded(CHAMP, true, &hide);
    for &(f, b) in visible {
        rows.extend(guarded(f, b, &hide));
    }
    rows.extend([c("appear", &[label]), c("endcallback", &[])]);
    put(room, &show, rows);
    put(
        room,
        &hide,
        vec![c("disappear", &[label]), c("endcallback", &[])],
    );
    callback(room, "MAPCALLBACK_OBJECTS", &show);
    Ok(())
}
fn entry(data: &GameDataSet, room: &mut MapModule, label: &str, x: u16, y: u16) -> Result<()> {
    ensure!(
        available(data, room, x, y),
        "Watch trigger anchor {} {x},{y}",
        room.id
    );
    room.events.coord_events.push(CoordEvent {
        x,
        y,
        scene_id: "-1".into(),
        script_name: label.into(),
    });
    Ok(())
}
// Show a creature taking a real step on the native field, then leaving the
// encounter. Choose the alternate dry step if the player is on the first lane.
fn release_anim(
    room: &mut MapModule,
    label: &str,
    actor: &str,
    species: &str,
    flag: &str,
    left_x: u16,
    alternate: &str,
    text_label: &str,
) {
    let other = format!("{label}Alt");
    let done = format!("{label}Finish");
    let left = format!("{label}LeftMove");
    let alt = format!("{label}AltMove");
    put(room, &left, vec![c("step", &["LEFT"]), c("step_end", &[])]);
    put(
        room,
        &alt,
        vec![c("step", &[alternate]), c("step_end", &[])],
    );
    put(
        room,
        label,
        vec![
            c("cry", &[species]),
            c("readvar", &["VAR_XCOORD"]),
            c("ifequal", &[&left_x.to_string(), &other]),
            c("applymovement", &[actor, &left]),
            c("sjump", &[&done]),
        ],
    );
    put(
        room,
        &other,
        vec![c("applymovement", &[actor, &alt]), c("sjump", &[&done])],
    );
    put(
        room,
        &done,
        vec![
            c("setevent", &[flag]),
            c("disappear", &[actor]),
            c("jumptext", &[text_label]),
        ],
    );
}
fn offer(room: &mut MapModule, label: &str, lines: &[&str], constant: &str, x: u16, y: u16) {
    let t = format!("{label}Text");
    let no = format!("{label}No");
    text(room, &t, lines);
    put(
        room,
        label,
        vec![
            c("opentext", &[]),
            c("writetext", &[&t]),
            c("yesorno", &[]),
            c("iffalse", &[&no]),
            c("closetext", &[]),
            c("warp", &[constant, &x.to_string(), &y.to_string()]),
            c("end", &[]),
        ],
    );
    put(room, &no, close());
}
fn edit(
    data: &mut GameDataSet,
    id: &str,
    f: impl FnOnce(&GameDataSet, &mut MapModule) -> Result<()>,
) -> Result<()> {
    let mut room = data
        .maps
        .get(id)
        .with_context(|| format!("Watch map {id}"))?
        .clone();
    f(data, &mut room)?;
    refresh_event_section(&mut room);
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        id,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("Watch scripts")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("Watch events")?,
        &room,
    )?;
    data.maps.remove(id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(id)?;
    rebuilt.blocks = room.blocks;
    rebuilt.attributes = room.attributes;
    data.maps.insert(id.into(), rebuilt);
    Ok(())
}
fn clinic(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    actor(data, room, GUIDE, "SPRITE_SCIENTIST", 5, 4, &[])?;
    put(room, "MnWatchEnd", vec![c("end", &[])]);
    text(
        room,
        "MnWatchBriefText",
        &[
            "ANJA: Champion! The lakes are full again, but our surveys found some Pokemon still caught in abandoned gear.",
            "You brought the water back. Help us bring its wildlife home. We're starting at the Boundary Waters west dock.",
            "I have a field crew ready to leave. Talk to me for a ride or come by the shore yourself.",
        ],
    );
    let mut auto = guarded(CHAMP, true, "MnWatchEnd");
    auto.extend(guarded(BRIEF, false, "MnWatchEnd"));
    auto.extend([
        c("appear", &[GUIDE]),
        c("setlasttalked", &[GUIDE]),
        c("showemote", &["EMOTE_SHOCK", GUIDE, "12"]),
    ]);
    auto.extend(say("MnWatchBriefText"));
    auto.extend([c("setevent", &[BRIEF]), c("end", &[])]);
    put(room, "MnWatchClinicArrival", auto);
    for x in [3, 4] {
        entry(data, room, "MnWatchClinicArrival", x, 6)?;
    }
    put(
        room,
        GUIDE,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[CHAMP]),
            c("iffalse", &["MnWatchEnd"]),
            c("checkevent", &[BRIEF]),
            c("iffalse", &["MnWatchClinicArrival"]),
            c("checkevent", &[BIRD]),
            c("iftrue", &["MnWatchRideGrove"]),
            c("checkevent", &[FISH]),
            c("iftrue", &["MnWatchRideFen"]),
            c("sjump", &["MnWatchRideDock"]),
        ],
    );
    offer(
        room,
        "MnWatchRideDock",
        &["First stop: west dock. Ride with our survey crew?"],
        "MN_BOUNDARY_WATERS",
        17,
        17,
    );
    offer(
        room,
        "MnWatchRideFen",
        &["The crew has a car for Bemidji's Layered Fen. Head there now?"],
        "MN_LAYERED_FEN",
        38,
        16,
    );
    offer(
        room,
        "MnWatchRideGrove",
        &["The forest crew is heading to Stillroot Grove. Need a lift?"],
        "MN_STILLROOT_GROVE",
        16,
        28,
    );
    Ok(())
}
fn dock(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    actor(data, room, DOCK_ANJA, "SPRITE_SCIENTIST", 18, 17, &[])?;
    actor(
        data,
        room,
        NET_ACTOR,
        "SPRITE_POKE_BALL",
        16,
        17,
        &[(DOCK, true), (NET, false)],
    )?;
    actor(
        data,
        room,
        FISH_ACTOR,
        "SPRITE_BARBELISK",
        14,
        16,
        &[(DOCK, true), (FISH, false)],
    )?;
    text(
        room,
        "MnWatchDockText",
        &[
            "ANJA: Look! BARBELISK is pinned against the shore by an old survey net.",
            "The line is tied to the orange anchor just west of me. Untie that first, then go to BARBELISK by the water. No battle needed.",
        ],
    );
    put(
        room,
        DOCK_ANJA,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[FISH]),
            c("iftrue", &["MnWatchDockTrip"]),
            c("checkevent", &[DOCK]),
            c("iftrue", &["MnWatchDockHint"]),
            c("sjump", &["MnWatchDockStart"]),
        ],
    );
    let mut start = say("MnWatchDockText");
    start.extend([
        c("setevent", &[BRIEF]),
        c("setevent", &[DOCK]),
        c("appear", &[NET_ACTOR]),
        c("appear", &[FISH_ACTOR]),
        c("end", &[]),
    ]);
    put(room, "MnWatchDockStart", start);
    put(
        room,
        "MnWatchDockHint",
        vec![c("jumptext", &["MnWatchDockText"])],
    );
    put(
        room,
        NET_ACTOR,
        vec![
            c("opentext", &[]),
            c("writetext", &["MnWatchNetPrompt"]),
            c("yesorno", &[]),
            c("iffalse", &["MnWatchDockNo"]),
            c("closetext", &[]),
            c("setevent", &[NET]),
            c("disappear", &[NET_ACTOR]),
            c("jumptext", &["MnWatchNetDoneText"]),
        ],
    );
    text(
        room,
        "MnWatchNetPrompt",
        &["The rope is tight. Open the knot?"],
    );
    talk(
        room,
        "MnWatchNetDone",
        &["The anchor slips free. Now the trapped fish can move!"],
    );
    put(room, "MnWatchDockNo", close());
    put(
        room,
        FISH_ACTOR,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[NET]),
            c("iffalse", &["MnWatchFishWait"]),
            c("sjump", &["MnWatchFishSwim"]),
        ],
    );
    release_anim(
        room,
        "MnWatchFishSwim",
        FISH_ACTOR,
        "BARBELISK",
        FISH,
        13,
        "DOWN",
        "MnWatchFishFreeText",
    );
    talk(
        room,
        "MnWatchFishWait",
        &["The fish struggles. Its net is still tied. The anchor is just east of here."],
    );
    talk(
        room,
        "MnWatchFishFree",
        &[
            "BARBELISK twists free and splashes into the lake!",
            "ANJA: Well done! Meet me at the dock. Our next station is the Layered Fen near BEMIDJI.",
        ],
    );
    offer(
        room,
        "MnWatchDockTrip",
        &["One rescue done. Our Bemidji field crew is ready. Ride to the Layered Fen?"],
        "MN_LAYERED_FEN",
        38,
        16,
    );
    Ok(())
}
fn fen(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    actor(
        data,
        room,
        FEN_ANJA,
        "SPRITE_SCIENTIST",
        38,
        17,
        &[(FISH, true)],
    )?;
    actor(
        data,
        room,
        NORTH_ACTOR,
        "SPRITE_POKE_BALL",
        29,
        14,
        &[(FEN, true), (NORTH, false)],
    )?;
    actor(
        data,
        room,
        EAST_ACTOR,
        "SPRITE_POKE_BALL",
        35,
        17,
        &[(FEN, true), (EAST, false)],
    )?;
    actor(
        data,
        room,
        FEN_BIRD,
        "SPRITE_LOOBIT",
        33,
        15,
        &[(NORTH, true), (EAST, true), (BIRD, false)],
    )?;
    text(
        room,
        "MnWatchFenText",
        &[
            "ANJA: Two marker cords cut across the nesting lane. One is just west of me by the east pool. The other is farther northwest on the north rib.",
            "Follow the dry paths. Face each marker and press A. Say YES to remove its cord. Then a LOOBIT can return to the clearing between them.",
        ],
    );
    put(
        room,
        FEN_ANJA,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[BIRD]),
            c("iftrue", &["MnWatchFenTrip"]),
            c("checkevent", &[FEN]),
            c("iftrue", &["MnWatchFenHint"]),
            c("sjump", &["MnWatchFenStart"]),
        ],
    );
    let mut start = say("MnWatchFenText");
    start.extend([
        c("setevent", &[FEN]),
        c("appear", &[NORTH_ACTOR]),
        c("appear", &[EAST_ACTOR]),
        c("end", &[]),
    ]);
    put(room, "MnWatchFenStart", start);
    put(
        room,
        "MnWatchFenHint",
        vec![c("jumptext", &["MnWatchFenText"])],
    );
    for (label, flag, other, place) in [
        (NORTH_ACTOR, NORTH, EAST, "NORTH RIB"),
        (EAST_ACTOR, EAST, NORTH, "EAST POOL"),
    ] {
        let t = format!("{label}Text");
        let ready = format!("{label}Ready");
        text(
            room,
            &t,
            &[&format!("{place}: Remove this old marker cord?")],
        );
        put(
            room,
            label,
            vec![
                c("opentext", &[]),
                c("writetext", &[&t]),
                c("yesorno", &[]),
                c("iffalse", &["MnWatchFenNo"]),
                c("closetext", &[]),
                c("setevent", &[flag]),
                c("disappear", &[label]),
                c("checkevent", &[other]),
                c("iftrue", &[&ready]),
                c("jumptext", &["MnWatchFenOneText"]),
            ],
        );
        put(
            room,
            &ready,
            vec![
                c("appear", &[FEN_BIRD]),
                c("cry", &["LOOBIT"]),
                c("jumptext", &["MnWatchFenBothText"]),
            ],
        );
    }
    put(room, "MnWatchFenNo", close());
    talk(
        room,
        "MnWatchFenOne",
        &["The cord is gone. One marker remains."],
    );
    talk(
        room,
        "MnWatchFenBoth",
        &["Both cords are gone! A LOOBIT lands between the two marker sites. Approach it from the east and press A."],
    );
    put(
        room,
        FEN_BIRD,
        vec![c("faceplayer", &[]), c("sjump", &["MnWatchFenFly"])],
    );
    release_anim(
        room,
        "MnWatchFenFly",
        FEN_BIRD,
        "LOOBIT",
        BIRD,
        32,
        "RIGHT",
        "MnWatchFenFreeText",
    );
    talk(
        room,
        "MnWatchFenFree",
        &[
            "LOOBIT chirps and flies over the restored lane. Its nest is safe!",
            "ANJA: Two sites are clear. A collector set more nets at Stillroot Grove. Come back to me at the east entrance; the crew can take us there.",
        ],
    );
    offer(
        room,
        "MnWatchFenTrip",
        &["Our trail crew can take us to the mouth of Stillroot Grove. Ready to leave?"],
        "MN_STILLROOT_GROVE",
        16,
        28,
    );
    Ok(())
}
fn grove(data: &GameDataSet, room: &mut MapModule, class: &str) -> Result<()> {
    actor(
        data,
        room,
        GROVE_ANJA,
        "SPRITE_SCIENTIST",
        15,
        25,
        &[(BIRD, true)],
    )?;
    actor(
        data,
        room,
        COLLECTOR,
        "SPRITE_MN_VAR_FOSSIL_RESEARCHER",
        19,
        18,
        &[(BIRD, true)],
    )?;
    actor(
        data,
        room,
        GROVE_BIRD,
        "SPRITE_LOOBIT",
        19,
        20,
        &[(BIRD, true), (RESCUED, false)],
    )?;
    text(
        room,
        "MnWatchGroveText",
        &[
            "ANJA: Stay on the trail. Soren set a snare near the pool. That little LOOBIT is caught.",
            "He wouldn't take the ranger's word. Maybe he'll listen to a champion. Find SOREN to the north.",
        ],
    );
    text(
        room,
        "MnWatchGroveEndText",
        &[
            "ANJA: Every nest and channel we cleared will be watched by the local teams.",
            "Your League record shows your strength. Our new Watershed Watch records what you did with it. Thank you, STEWARD!",
            "You can visit any of our old stations whenever you like. Take this gift for training new partners.",
        ],
    );
    put(
        room,
        GROVE_ANJA,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[DONE]),
            c("iftrue", &["MnWatchPrize"]),
            c("checkevent", &[RESCUED]),
            c("iftrue", &["MnWatchGroveEnd"]),
            c("checkevent", &[GROVE]),
            c("iftrue", &["MnWatchGroveHint"]),
            c("sjump", &["MnWatchGroveStart"]),
        ],
    );
    let mut start = say("MnWatchGroveText");
    start.extend([c("setevent", &[GROVE]), c("end", &[])]);
    put(room, "MnWatchGroveStart", start);
    put(
        room,
        "MnWatchGroveHint",
        vec![c("jumptext", &["MnWatchGroveText"])],
    );
    text(
        room,
        "MnWatchSorenOffer",
        &[
            "SOREN: I was trying to find a rare partner. If I leave this bird, what was all that travel for?",
            "You're the champion? Show me what a good team looks like. If you win, the net comes down. Ready?",
        ],
    );
    text(
        room,
        "MnWatchSorenVictor",
        &[
            "SOREN: I see now. Your partners chose to fight alongside you. I won't keep a wild Pokemon tied up.",
            "The snare is open. Please let LOOBIT out, and tell Anja I'm taking my gear off these trails.",
        ],
    );
    text(
        room,
        "MnWatchSorenLoss",
        &["SOREN: Rest up. The bird will be safe until you return."],
    );
    put(
        room,
        COLLECTOR,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[WON]),
            c("iftrue", &["MnWatchSorenAfter"]),
            c("setevent", &[GROVE]),
            c("opentext", &[]),
            c("writetext", &["MnWatchSorenOffer"]),
            c("yesorno", &[]),
            c("iffalse", &["MnWatchGroveNo"]),
            c("closetext", &[]),
            c("winlosstext", &["MnWatchSorenVictor", "MnWatchSorenLoss"]),
            c("loadtrainer", &[class, TRAINER]),
            c("startbattle", &[]),
            c("reloadmapafterbattle", &[]),
            c("setevent", &[WON]),
            c("jumptext", &["MnWatchSorenVictor"]),
        ],
    );
    put(room, "MnWatchGroveNo", close());
    put(
        room,
        "MnWatchSorenAfter",
        vec![c("jumptext", &["MnWatchSorenVictor"])],
    );
    put(
        room,
        GROVE_BIRD,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[WON]),
            c("iffalse", &["MnWatchGroveBirdWait"]),
            c("sjump", &["MnWatchGroveFly"]),
        ],
    );
    release_anim(
        room,
        "MnWatchGroveFly",
        GROVE_BIRD,
        "LOOBIT",
        RESCUED,
        18,
        "RIGHT",
        "MnWatchGroveBirdFreeText",
    );
    talk(
        room,
        "MnWatchGroveBirdWait",
        &["The snare is shut. SOREN is just north of the bird."],
    );
    talk(
        room,
        "MnWatchGroveBirdFree",
        &[
            "LOOBIT is free! Its call echoes through the old grove. You hear an answering call in the woods.",
            "Return to ANJA to finish the Watch.",
        ],
    );
    let mut finish = say("MnWatchGroveEndText");
    finish.extend([c("setevent", &[DONE]), c("sjump", &["MnWatchPrize"])]);
    put(room, "MnWatchGroveEnd", finish);
    put(
        room,
        "MnWatchPrize",
        vec![
            c("checkevent", &[GIFT]),
            c("iftrue", &["MnWatchReturnEly"]),
            // Commit the successful grant and saved claim before showing
            // the first receipt. Preserve the old command offsets.
            c("giveitem", &["LUCKY_EGG", "1"]),
            c("iffalse", &["MnWatchFull"]),
            c("setevent", &[GIFT]),
            c("sjump", &["MnWatchPrizeGiven"]),
        ],
    );
    text(room, "MnWatchPrizeGivenText", &["You received a LUCKY EGG!"]);
    let mut given = say("MnWatchPrizeGivenText");
    given.push(c("sjump", &["MnWatchReturnEly"]));
    put(room, "MnWatchPrizeGiven", given);
    talk(
        room,
        "MnWatchFull",
        &["Your bag is full. Your Steward record is safe. Come back for your gift anytime."],
    );
    offer(
        room,
        "MnWatchReturnEly",
        &["The Watershed Watch is complete! Need a ride back to ELY CENTER?"],
        "MN_ELY_POKECENTER_1F",
        3,
        5,
    );
    Ok(())
}
fn register(data: &mut GameDataSet, portraits: &mut TrainerPortraitOverrides) -> Result<String> {
    let base = "MN_R11_T14";
    let mut t = data
        .trainers
        .get(base)
        .context("Watch trainer template")?
        .clone();
    let dvs = t.party.first().context("Watch DVs")?.dvs;
    let class = t.trainer_class.clone();
    let next = data
        .trainers
        .trainers
        .values()
        .filter(|t| t.trainer_class == class)
        .filter_map(|t| data.story_event_script_constants.global.get(&t.trainer_id))
        .copied()
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .context("Watch trainer id")?;
    t.trainer_id = TRAINER.into();
    t.name = "SOREN".into();
    t.win_quote.clear();
    t.lose_quote.clear();
    t.items.clear();
    t.party = [("CROOKVEIL", 52), ("RIMEGUARD", 54), ("GLOAMOWL", 55)]
        .into_iter()
        .map(|(s, level)| {
            let p = data.create_pokemon(s, level, dvs)?;
            Ok(TrainerPartyPokemon {
                species: s.into(),
                level,
                item: None,
                moves: p.moves,
                dvs,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    data.trainers.insert(t)?;
    data.story_event_script_constants
        .global
        .insert(TRAINER.into(), next);
    portraits.inherit(&data.trainers, TRAINER, base);
    Ok(class)
}
impl GameDataSet {
    /// Must be invoked after the 2603 trainer receipt declarations, and before
    /// runtime map catalog snapshots. No old event or map IDs are rewritten.
    pub fn materialize_watershed_watch(
        &mut self,
        portraits: &mut TrainerPortraitOverrides,
    ) -> Result<()> {
        if !self.maps.contains_key(GROVE_MAP)
            || !self.maps.contains_key(FEN_MAP)
            || !self.story_event_script_constants.global.contains_key(CHAMP)
        {
            return Ok(());
        }
        if self.story_event_script_constants.global.contains_key(BRIEF) {
            return Ok(());
        }
        let m = &mut self.story_event_script_constants;
        let mut n = m
            .global
            .iter()
            .chain(m.maps.values().flatten())
            .filter(|(k, _)| k.starts_with("EVENT_"))
            .filter_map(|(_, v)| u16::try_from(*v).ok())
            .max()
            .context("Watch event floor")?;
        for f in FLAGS {
            n = n.checked_add(1).context("Watch flag capacity")?;
            ensure!(
                m.global.insert(f.into(), i64::from(n)).is_none(),
                "Watch flag duplicate {f}"
            );
        }
        let class = register(self, portraits)?;
        edit(self, "MnLeagueHallOfFame", |_, r| {
            // Keep every existing Hall-of-Fame line. Add an actual final page
            // to the original recorder text rather than supplanting the honor.
            let mut previous = r
                .scripts
                .remove("MnElyRecordText")
                .and_then(|v| v.as_array().cloned())
                .context("Hall recorder text")?;
            ensure!(
                previous.pop() == Some(c("done", &[])),
                "Hall text terminator"
            );
            text(
                r,
                "MnWatchHallLead",
                &[
                    "After the ceremony, surveyor ANJA is waiting at ELY CENTER. She has a new challenge for our champion.",
                ],
            );
            let mut lead = r
                .scripts
                .remove("MnWatchHallLead")
                .and_then(|v| v.as_array().cloned())
                .context("Watch Hall lead")?;
            lead[0]["command"] = Value::String("para".into());
            previous.extend(lead);
            put(r, "MnElyRecordText", previous);
            Ok(())
        })?;
        edit(self, CLINIC, clinic)?;
        edit(self, DOCK_MAP, dock)?;
        edit(self, FEN_MAP, fen)?;
        edit(self, GROVE_MAP, |d, r| grove(d, r, &class))?;
        Ok(())
    }
}
