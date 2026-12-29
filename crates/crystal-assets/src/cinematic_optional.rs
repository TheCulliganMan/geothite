use anyhow::{Context, Result, ensure};
use crystal_core::map::{CoordEvent, ObjectEvent};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::runtime_script_authoring::{
    command as c, put, refresh_event_section, scene_dialogue, scene_text,
};
use crate::{GameDataSet, MapModule};

const FAIR: &str = "EVENT_MN_N2_FAIR_WELCOME";
const CHASE: &str = "EVENT_MN_N2_FAIR_CHASE";
const REUNION: &str = "EVENT_MN_N2_FAIR_REUNION";
const MILLE_PIER: &str = "EVENT_MN_N2_MILLE_PIER";
const MILLE: &str = "EVENT_MN_N2_MILLE_WELCOME";
const DETROIT_PATROL: &str = "EVENT_MN_N2_DETROIT_PATROL";
const DETROIT_DOCK: &str = "EVENT_MN_N2_DETROIT_DOCK";
const DETROIT: &str = "EVENT_MN_N2_DETROIT_WELCOME";
const MOOR_PRESS: &str = "EVENT_MN_N2_MOORHEAD_PRESS";
const MOOR: &str = "EVENT_MN_N2_MOORHEAD_WELCOME";
const FALLS: &str = "EVENT_MN_N2_FALLS_WELCOME";
const STILL: &str = "EVENT_MN_N2_STILLROOT_WELCOME";
const WAKE: &str = "EVENT_MN_N2_KETTLE_WAKE";
const KETTLE: &str = "EVENT_MN_N2_KETTLE_WELCOME";
const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const END: &str = "MnN2OptionalEnd";

fn text(room: &mut MapModule, name: &str) -> Result<()> {
    ensure!(
        !room.scripts.contains_key(name),
        "duplicate optional text {name}"
    );
    scene_text(room, name)
}

fn speech(name: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[name]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}

fn terminal(room: &mut MapModule, label: &str) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body)?;
    put(room, label, vec![c("jumptext", &[&body])])
}

fn pos(room: &MapModule, x: u16, y: u16) -> Result<()> {
    ensure!(
        x < room.attributes.width * 2
            && y < room.attributes.height * 2
            && !room.objects.iter().any(|a| a.x == x && a.y == y)
            && !room.events.warps.iter().any(|a| a.x == x && a.y == y)
            && !room.events.bg_events.iter().any(|a| a.x == x && a.y == y)
            && !room
                .events
                .coord_events
                .iter()
                .any(|a| a.x == x && a.y == y),
        "occupied optional anchor {} {x},{y}",
        room.id
    );
    Ok(())
}

fn coord(room: &mut MapModule, label: &str, points: &[(u16, u16)]) -> Result<()> {
    for &(x, y) in points {
        pos(room, x, y)?;
        room.events.coord_events.push(CoordEvent {
            x,
            y,
            scene_id: "-1".into(),
            script_name: label.into(),
        });
    }
    Ok(())
}

fn actor(room: &mut MapModule, label: &str, sprite: &str, at: (u16, u16)) -> Result<()> {
    pos(room, at.0, at.1)?;
    ensure!(
        room.objects.len() < crystal_core::world::object_capacity::MAX_MAP_OBJECTS,
        "optional actor cap"
    );
    room.objects.push(ObjectEvent {
        sprite: sprite.into(),
        sprite_has_facings: true,
        x: at.0,
        y: at.1,
        spritemovedata: "SPRITEMOVEDATA_STANDING_DOWN".into(),
        move_range_x: 0,
        move_range_y: 0,
        hram_x: -1,
        hram_y: -1,
        pal: 0,
        object_type: "OBJECTTYPE_SCRIPT".into(),
        radius: 0,
        script: label.into(),
        label: None,
        event_flag: "-1".into(),
        object_identifier: Some(label.into()),
        sightline_direction_override: None,
    });
    Ok(())
}

fn scene(room: &mut MapModule, label: &str, flag: &str, mut body: Vec<Value>) -> Result<()> {
    let mut rows = vec![c("checkevent", &[flag]), c("iftrue", &[END])];
    rows.append(&mut body);
    rows.extend([c("setevent", &[flag]), c("end", &[])]);
    put(room, label, rows)
}

fn movement(room: &mut MapModule, label: &str, dirs: &[&str]) -> Result<()> {
    let mut rows = dirs.iter().map(|d| c("step", &[d])).collect::<Vec<_>>();
    rows.push(c("step_end", &[]));
    put(room, label, rows)
}

// The actual host or machine is one tile away. Accepting this prompt invokes
// its existing native program, not a duplicate reward or invented quest flag.
fn offer_at(
    room: &mut MapModule,
    label: &str,
    arrival: &str,
    seen: &str,
    host: &str,
    tiles: &[(u16, u16)],
) -> Result<()> {
    let prompt = format!("{label}Text");
    let yes = format!("{label}Accept");
    let no = format!("{label}Decline");
    text(room, &prompt)?;
    ensure!(
        room.scripts.contains_key(host),
        "missing local activity {host}"
    );
    put(
        room,
        label,
        vec![
            c("checkevent", &[arrival]),
            c("iffalse", &[END]),
            c("checkevent", &[seen]),
            c("iftrue", &[END]),
            c("setevent", &[seen]),
            c("opentext", &[]),
            c("writetext", &[&prompt]),
            c("yesorno", &[]),
            c("iffalse", &[&no]),
            c("sjump", &[&yes]),
        ],
    )?;
    put(room, &yes, vec![c("closetext", &[]), c("sjump", &[host])])?;
    put(room, &no, vec![c("closetext", &[]), c("end", &[])])?;
    coord(room, label, tiles)
}
fn welcome_base(room: &mut MapModule) -> Result<()> {
    put(room, END, vec![c("end", &[])])
}

fn publish(data: &mut GameDataSet, mut room: MapModule) -> Result<()> {
    refresh_event_section(&mut room);
    let id = room.id.clone();
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        room.attributes
            .map_scripts_label
            .as_deref()
            .context("optional map scripts")?,
        room.attributes
            .map_events_label
            .as_deref()
            .context("optional map events")?,
        &room,
    )?;
    data.maps.remove(&id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(&id)?;
    rebuilt.blocks = room.blocks;
    rebuilt.attributes = room.attributes;
    data.maps.insert(id, rebuilt);
    Ok(())
}

fn fair(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    // The fair already uses all 255 actor slots. Reuse two incidental guests.
    let steward = "MnFairMazeGuest148";
    let child = "MnFairMazeGuest145";
    // Leave the fixed Dairy sightline x=89 clear. These are adjacent native
    // plaza floor positions, preserving both actors and the entrance scene.
    pos(room, 88, 64)?;
    for (id, x, y, sprite) in [
        (steward, 91, 65, "SPRITE_POKEFAN_F"),
        (child, 88, 64, "SPRITE_YOUNGSTER"),
    ] {
        let actor = room
            .objects
            .iter_mut()
            .find(|a| a.script == id)
            .with_context(|| id.to_owned())?;
        actor.x = x;
        actor.y = y;
        actor.sprite = sprite.into();
        actor.hram_x = -1;
        actor.hram_y = -1;
        actor.move_range_x = 0;
        actor.move_range_y = 0;
        actor.spritemovedata = "SPRITEMOVEDATA_STANDING_DOWN".into();
        actor.object_identifier = Some(id.into());
    }
    let animal = "MnFairExhibit01";
    let oat = room
        .objects
        .iter_mut()
        .find(|a| a.script == animal)
        .context("fair OATLET")?;
    ensure!((oat.x, oat.y) == (27, 48), "show-ring OATLET has moved");
    oat.object_identifier = Some(animal.into());
    let offers = "MnN2OptionalFairOffer";
    text(room, "MnN2OptionalFairOfferText")?;
    text(room, "MnN2OptionalFairRunText")?;
    text(room, "MnN2OptionalFairReturnText")?;
    terminal(room, "MnN2OptionalFairDecline")?;
    terminal(room, "MnN2OptionalFairAfter")?;
    put(
        room,
        "MnN2OptionalFairNo",
        vec![
            c("closetext", &[]),
            c("sjump", &["MnN2OptionalFairDecline"]),
        ],
    )?;
    movement(room, "MnN2OptionalFairOatRun", &["LEFT", "LEFT", "LEFT"])?;
    movement(room, "MnN2OptionalFairFollow", &["LEFT", "DOWN"])?;
    let mut intro = vec![
        c("checkevent", &[FAIR]),
        c("iftrue", &[END]),
        c("sjump", &[offers]),
    ];
    put(room, "MnN2OptionalFairEntry", std::mem::take(&mut intro))?;
    coord(
        room,
        "MnN2OptionalFairEntry",
        &[(92, 68), (93, 68), (91, 69)],
    )?;
    put(
        room,
        offers,
        vec![
            c("checkevent", &[REUNION]),
            c("iftrue", &["MnN2OptionalFairAfter"]),
            c("setevent", &[FAIR]),
            c("turnobject", &[steward, "DOWN"]),
            c("opentext", &[]),
            c("writetext", &["MnN2OptionalFairOfferText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnN2OptionalFairNo"]),
            c("closetext", &[]),
            c("disappear", &[steward]),
            c("moveobject", &[steward, "91", "65"]),
            c("appear", &[steward]),
            // The ring exhibit is normally outside the loaded actor window.
            // moveobject alone only changes map memory; reload before walking.
            c("disappear", &[animal]),
            c("moveobject", &[animal, "91", "66"]),
            c("appear", &[animal]),
            c("applymovement", &[animal, "MnN2OptionalFairOatRun"]),
            c("applymovement", &[steward, "MnN2OptionalFairFollow"]),
            c("opentext", &[]),
            c("writetext", &["MnN2OptionalFairRunText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("setevent", &[CHASE]),
            c("end", &[]),
        ],
    )?;
    movement(room, "MnN2OptionalFairOatHome", &["RIGHT", "UP"])?;
    movement(room, "MnN2OptionalFairStewardHome", &["DOWN", "DOWN"])?;
    put(
        room,
        "MnN2OptionalFairReunion",
        vec![
            c("checkevent", &[CHASE]),
            c("iffalse", &[END]),
            c("checkevent", &[REUNION]),
            c("iftrue", &[END]),
            c("disappear", &[animal]),
            c("moveobject", &[animal, "26", "49"]),
            c("appear", &[animal]),
            c("disappear", &[steward]),
            c("moveobject", &[steward, "29", "47"]),
            c("appear", &[steward]),
            c("applymovement", &[animal, "MnN2OptionalFairOatHome"]),
            c("applymovement", &[steward, "MnN2OptionalFairStewardHome"]),
            c("setevent", &[REUNION]),
            c("jumptext", &["MnN2OptionalFairReturnText"]),
        ],
    )?;
    coord(
        room,
        "MnN2OptionalFairReunion",
        &[(27, 50), (28, 50), (29, 50)],
    )?;
    // These slots used to provide ordinary after-event flavor. Keep their full
    // authored branches, including the Grandstand encore commentary.
    for (id, old) in [
        (steward, "MnN2OptionalFairStewardOld"),
        (child, "MnN2OptionalFairChildOld"),
    ] {
        let legacy = room.scripts.get(id).context("fair guest legacy")?.clone();
        room.scripts.insert(old.into(), legacy);
        room.scripts.insert(
            id.into(),
            serde_json::json!([
                c("faceplayer", &[]),
                c("checkevent", &[REUNION]),
                c("iftrue", &[old]),
                c("sjump", &[offers])
            ]),
        );
    }
    Ok(())
}

// A previous baked pack may already contain the introduction and its flags.
// Repair only its exact old actors/program, rather than re-allocating flags or
// replacing an independently authored Fair scene.
fn repair_baked_fair_lane(data: &mut GameDataSet) -> Result<()> {
    const MAP: &str = "MnStateFairgrounds";
    const CHILD: &str = "MnFairMazeGuest145";
    const FOLLOW: &str = "MnN2OptionalFairFollow";
    let Some(mut room) = data.maps.get(MAP).cloned() else { return Ok(()) };
    let old = Value::Array(vec![c("step", &["LEFT"]), c("step", &["LEFT"]), c("step_end", &[])]);
    let new = Value::Array(vec![c("step", &["LEFT"]), c("step", &["DOWN"]), c("step_end", &[])]);
    if room.scripts.get(FOLLOW) != Some(&old) { return Ok(()) }
    let Some(index) = room.objects.iter().position(|a| a.script == CHILD && a.object_identifier.as_deref() == Some(CHILD) && (a.x, a.y) == (89, 64)) else { return Ok(()) };
    pos(&room, 88, 64)?;
    room.objects[index].x = 88;
    room.scripts.insert(FOLLOW.into(), new);
    publish(data, room)
}
// Baked candidates may already contain the optional flags. Reload only the
// exact authored casts, preserving their native movement and all receipts.
fn repair_baked_fair_cast(data: &mut GameDataSet) -> Result<()> {
    const MAP:&str="MnStateFairgrounds";
    const ANIMAL:&str="MnFairExhibit01";
    const STEWARD:&str="MnFairMazeGuest148";
    let Some(mut room)=data.maps.get(MAP).cloned() else{return Ok(())};
    if ![(ANIMAL,27,48),(STEWARD,91,65)].iter().all(|&(id,x,y)|room.objects.iter().any(|a|
        a.object_identifier.as_deref()==Some(id) && a.script==id && (a.x,a.y)==(x,y) && a.event_flag=="-1"))
    {return Ok(())}
    let mut changed=false;
    for (label,first,second,walk_a,walk_b) in [
        ("MnN2OptionalFairOffer",(STEWARD,"91","65"),(ANIMAL,"91","66"),
            (ANIMAL,"MnN2OptionalFairOatRun"),(STEWARD,"MnN2OptionalFairFollow")),
        ("MnN2OptionalFairReunion",(ANIMAL,"26","49"),(STEWARD,"29","47"),
            (ANIMAL,"MnN2OptionalFairOatHome"),(STEWARD,"MnN2OptionalFairStewardHome")),
    ] {
        let Some(rows)=room.scripts.get_mut(label).and_then(Value::as_array_mut) else{continue};
        let move_a=c("moveobject", &[first.0,first.1,first.2]);
        let move_b=c("moveobject", &[second.0,second.1,second.2]);
        let step_a=c("applymovement", &[walk_a.0,walk_a.1]);
        let step_b=c("applymovement", &[walk_b.0,walk_b.1]);
        let preimage=[move_a.clone(),move_b.clone(),step_a.clone(),step_b.clone()];
        if let Some(at)=rows.windows(preimage.len()).position(|w|w==preimage) {
            rows.splice(at..at+preimage.len(),[
                c("disappear", &[first.0]),move_a,c("appear", &[first.0]),
                c("disappear", &[second.0]),move_b,c("appear", &[second.0]),step_a,step_b]);
            changed=true;
        }
    }
    if changed {publish(data,room)?;}
    Ok(())
}
fn mille(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let kid = "MnN2OptionalMilleKid";
    actor(room, kid, "SPRITE_YOUNGSTER", (5, 11))?;
    terminal(room, kid)?;
    text(room, "MnN2OptionalMilleMeetText")?;
    // This is an existing shore judge text, not a new optional-scene ID.
    // Keep the duplicate guard for every genuinely new optional-script label.
    ensure!(room.scripts.remove("MnLakeNightText").is_some(),
        "actual derby night prize cue");
    text(room, "MnLakeNightText")?;
    movement(room, "MnN2OptionalMilleWalk", &["RIGHT", "RIGHT"])?;
    let mut body = vec![c("turnobject", &[kid, "DOWN"])];
    body.extend(speech("MnN2OptionalMilleMeetText"));
    body.extend([c("applymovement", &[kid, "MnN2OptionalMilleWalk"])]);
    scene(room, "MnN2OptionalMilleEntry", MILLE, body)?;
    coord(
        room,
        "MnN2OptionalMilleEntry",
        &[(1, 12), (1, 13), (3, 12), (3, 13)],
    )?;
    offer_at(
        room,
        "MnN2OptionalMillePier",
        MILLE,
        MILLE_PIER,
        "MnLakeJudge",
        &[(21, 23), (20, 22), (22, 22)],
    )
}

fn detroit(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let guide = "MnN2OptionalDetroitRanger";
    actor(room, guide, "SPRITE_POKEFAN_M", (13, 21))?;
    terminal(room, guide)?;
    text(room, "MnN2OptionalDetroitText")?;
    // A safe local actor approaches each arrival, then returns to the beach road.
    for (suffix, tiles, stage_pos, dirs) in [
        (
            "West",
            vec![(1, 18), (1, 19), (3, 18), (3, 19)],
            (4, 18),
            vec!["RIGHT", "RIGHT"],
        ),
        (
            "East",
            vec![(46, 18), (46, 19), (44, 18), (44, 19)],
            (43, 18),
            vec!["LEFT", "LEFT"],
        ),
        (
            "North",
            vec![(24, 5), (25, 5), (26, 5), (24, 6), (25, 6)],
            (27, 5),
            vec!["RIGHT", "RIGHT"],
        ),
    ] {
        let script = format!("MnN2OptionalDetroit{suffix}");
        let walk = format!("{script}Walk");
        movement(room, &walk, &dirs)?;
        let mut rows = vec![
            c(
                "moveobject",
                &[guide, &stage_pos.0.to_string(), &stage_pos.1.to_string()],
            ),
            c("turnobject", &[guide, "DOWN"]),
        ];
        rows.extend(speech("MnN2OptionalDetroitText"));
        rows.extend([
            c("applymovement", &[guide, &walk]),
            c("moveobject", &[guide, "13", "21"]),
        ]);
        scene(room, &script, DETROIT, rows)?;
        coord(room, &script, &tiles)?;
    }
    offer_at(
        room,
        "MnN2OptionalDetroitPatrol",
        DETROIT,
        DETROIT_PATROL,
        "MN_DETROIT_BEACH_WARDEN",
        &[(9, 21), (8, 20)],
    )?;
    offer_at(
        room,
        "MnN2OptionalDetroitDock",
        DETROIT,
        DETROIT_DOCK,
        "MN_DETROIT_DOCK_ANGLER",
        &[(22, 29), (21, 28)],
    )
}

fn moor(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let worker = "MnN2OptionalMoorWorker";
    actor(room, worker, "SPRITE_POKEFAN_M", (28, 13))?;
    terminal(room, worker)?;
    text(room, "MnN2OptionalMoorText")?;
    movement(room, "MnN2OptionalMoorWalk", &["LEFT", "LEFT", "LEFT"])?;
    let mut rows = speech("MnN2OptionalMoorText");
    rows.extend([c("applymovement", &[worker, "MnN2OptionalMoorWalk"])]);
    scene(room, "MnN2OptionalMoorEntry", MOOR, rows)?;
    coord(room, "MnN2OptionalMoorEntry", &[(30, 12), (30, 13)])?;
    offer_at(
        room,
        "MnN2OptionalMoorPress",
        MOOR,
        MOOR_PRESS,
        "MN_MOORHEAD_COMMUNITY_STARTS",
        &[(22, 15), (21, 16)],
    )
}

fn falls(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let ranger = "MnN2OptionalFallsRanger";
    let worker = "MnN2OptionalFallsWeather";
    actor(room, ranger, "SPRITE_POKEFAN_M", (19, 23))?;
    actor(room, worker, "SPRITE_SCIENTIST", (21, 23))?;
    terminal(room, ranger)?;
    terminal(room, worker)?;
    text(room, "MnN2OptionalFallsText")?;
    movement(room, "MnN2OptionalFallsWalk", &["UP", "UP", "UP"])?;
    let mut rows = speech("MnN2OptionalFallsText");
    rows.extend([c("applymovement", &[worker, "MnN2OptionalFallsWalk"])]);
    scene(room, "MnN2OptionalFallsEntry", FALLS, rows)?;
    coord(room, "MnN2OptionalFallsEntry", &[(20, 25), (21, 25)])
}

fn weather(room: &mut MapModule) -> Result<()> {
    let host = "MnInternationalFallsWeatherStationTalk0";
    let old = room
        .scripts
        .get(host)
        .context("existing weather station worker")?
        .clone();
    room.scripts.insert("MnN2OptionalWeatherOld".into(), old);
    text(room, "MnN2OptionalWeatherOffer")?;
    terminal(room, "MnN2OptionalWeatherRegistered")?;
    terminal(room, "MnN2OptionalWeatherBadge")?;
    put(
        room,
        "MnN2OptionalWeatherAccept",
        vec![
            c("closetext", &[]),
            c("setevent", &["EVENT_MN_BORDER_REPORT"]),
            c("jumptext", &["MnN2OptionalWeatherRegisteredText"]),
        ],
    )?;
    room.scripts.insert(
        host.into(),
        serde_json::json!([
            c("faceplayer", &[]),
            c("checkevent", &["EVENT_MN_BORDER_REPORT"]),
            c("iftrue", &["MnN2OptionalWeatherOld"]),
            c("checkflag", &["ENGINE_GLACIERBADGE"]),
            c("iffalse", &["MnN2OptionalWeatherBadge"]),
            c("opentext", &[]),
            c("writetext", &["MnN2OptionalWeatherOffer"]),
            c("yesorno", &[]),
            c("iftrue", &["MnN2OptionalWeatherAccept"]),
            c("closetext", &[]),
            c("sjump", &["MnN2OptionalWeatherOld"])
        ]),
    );
    Ok(())
}

fn still_road(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let warden = "MnN2OptionalStillrootWarden";
    actor(room, warden, "SPRITE_POKEFAN_M", (57, 22))?;
    put(
        room,
        warden,
        vec![
            c("faceplayer", &[]),
            c("checkevent", &[TITLE]),
            c("iffalse", &[END]),
            c("jumptext", &["MnN2OptionalStillrootWardenText"]),
        ],
    )?;
    text(room, "MnN2OptionalStillrootWardenText")?;
    put(
        room,
        "MnN2OptionalStillrootObjects",
        vec![
            c("checkevent", &[TITLE]),
            c("iffalse", &["MnN2OptionalStillrootHide"]),
            c("appear", &[warden]),
            c("endcallback", &[]),
        ],
    )?;
    put(
        room,
        "MnN2OptionalStillrootHide",
        vec![c("disappear", &[warden]), c("endcallback", &[])],
    )?;
    crate::runtime_script_authoring::callback(
        room,
        "MAPCALLBACK_OBJECTS",
        "MnN2OptionalStillrootObjects",
    );
    Ok(())
}

fn still_grove(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    text(room, "MnN2OptionalStillText")?;
    let mut rows = vec![c("checkevent", &[TITLE]), c("iffalse", &[END])];
    rows.extend(speech("MnN2OptionalStillText"));
    scene(room, "MnN2OptionalStillEntry", STILL, rows)?;
    coord(room, "MnN2OptionalStillEntry", &[(16, 27), (17, 27)])?;
    put(
        room,
        "MnN2OptionalStillNo",
        vec![c("closetext", &[]), c("end", &[])],
    )?;
    // Never grant observations on mere arrival. Each prompt is freely declined.
    for (idx, flag, point) in [
        (0, "EVENT_MN_ANCIENT_MIRE_TIMBER", (12, 17)),
        (1, "EVENT_MN_ANCIENT_MIRE_FOOTPRINT", (15, 22)),
        (2, "EVENT_MN_ANCIENT_MIRE_MOSS", (19, 15)),
    ] {
        let label = format!("MnN2OptionalStillClue{idx}");
        let prompt = format!("{label}Text");
        let clue = format!("MnAncientClue{idx}");
        text(room, &prompt)?;
        put(
            room,
            &label,
            vec![
                c("checkevent", &[TITLE]),
                c("iffalse", &[END]),
                c("checkevent", &[flag]),
                c("iftrue", &[END]),
                c("opentext", &[]),
                c("writetext", &[&prompt]),
                c("yesorno", &[]),
                c("iffalse", &["MnN2OptionalStillNo"]),
                c("closetext", &[]),
                c("sjump", &[&clue]),
            ],
        )?;
        coord(room, &label, &[point])?;
    }
    Ok(())
}

const KETTLE_ENTRY_SCRIPT: &str = "MnN2OptionalKettleEntry";

/// The two old arrival anchors missed the west half of the real four-wide
/// entrance neck. A player could take one harmless step left from the landing
/// and bypass the ranger altogether. Only widen the same presentation event;
/// the restored/released/caught guards and its original completion flag stay.
fn complete_kettle_entry_lane(room: &mut MapModule) -> Result<bool> {
    ensure!(
        (room.attributes.width, room.attributes.height) == (20, 18)
            && room.attributes.tileset_name == "mn_north_shore"
            && room.blocks.get(15 * 20 + 14) == Some(&0x01)
            && room.events.warps.iter().any(|w| (w.x, w.y) == (28, 32) && w.target_map == "MN_MARAIS_CEDAR_APPROACH")
            && room.events.warps.iter().any(|w| (w.x, w.y) == (28, 33) && w.target_map == "MN_MARAIS_CEDAR_APPROACH")
            && room.scripts.contains_key(KETTLE_ENTRY_SCRIPT),
        "native Kettle entrance neck and return stairs changed"
    );
    let mut existing = room.events.coord_events.iter()
        .filter(|event| event.script_name == KETTLE_ENTRY_SCRIPT)
        .map(|event| (event.x, event.y, event.scene_id.as_str()))
        .collect::<Vec<_>>();
    existing.sort_unstable();
    if existing == [(28, 31, "-1"), (29, 31, "-1"), (30, 31, "-1"), (31, 31, "-1")] {
        return Ok(false);
    }
    ensure!(
        existing == [(30, 31, "-1"), (31, 31, "-1")],
        "unexpected native Kettle arrival anchors: {existing:?}"
    );
    coord(room, KETTLE_ENTRY_SCRIPT, &[(28, 31), (29, 31)])?;
    Ok(true)
}

fn repair_baked_kettle_lane(data: &mut GameDataSet) -> Result<()> {
    let mut room = data.maps.get("MnDevilsKettle").context("existing Kettle entrance")?.clone();
    if complete_kettle_entry_lane(&mut room)? {
        publish(data, room)?;
    }
    Ok(())
}

fn kettle(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    text(room, "MnN2OptionalKettleText")?;
    let keeper_script = "MnDevilsKettleRanger";
    let actor = room
        .objects
        .iter_mut()
        .find(|a| a.script == keeper_script)
        .context("keeper")?;
    let keeper = actor
        .object_identifier
        .as_deref()
        .context("keeper identity")?
        .to_owned();
    // The repeat ranger was keyed only to restored water. In a real caught
    // state (or a partial older rescue) he still told players to search the
    // empty pool. Match the existing actor callback's three story receipts;
    // this is a clue only, not an extra access condition or encounter trigger.
    let ranger = room.scripts.get_mut(keeper_script)
        .and_then(Value::as_array_mut).context("Kettle ranger clue")?;
    let old = vec![
        c("faceplayer", &[]),
        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
        c("iffalse", &["MnKettleRangerBefore"]),
        c("jumptext", &["MnDevilsKettleRangerText"]),
    ];
    if *ranger == old {
        *ranger = vec![
            c("faceplayer", &[]),
            c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            c("iffalse", &["MnKettleRangerBefore"]),
            c("checkevent", &["EVENT_MN_KETTLURK_RELEASED"]),
            c("iffalse", &["MnN2KettleRangerWaiting"]),
            c("checkevent", &["EVENT_MN_DEVILS_KETTLE_CAUGHT"]),
            c("iftrue", &["MnN2KettleRangerQuiet"]),
            c("jumptext", &["MnN2KettleRangerReturnText"]),
        ];
        terminal(room, "MnN2KettleRangerWaiting")?;
        terminal(room, "MnN2KettleRangerQuiet")?;
        text(room, "MnN2KettleRangerReturnText")?;
    }
    movement(room, "MnN2OptionalKettleMeet", &["DOWN", "DOWN", "DOWN"])?;
    let mut rows = vec![
        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
        c("iffalse", &[END]),
        c("checkevent", &["EVENT_MN_KETTLURK_RELEASED"]),
        c("iffalse", &[END]),
        c("checkevent", &["EVENT_MN_DEVILS_KETTLE_CAUGHT"]),
        c("iftrue", &[END]),
        c("applymovement", &[&keeper, "MnN2OptionalKettleMeet"]),
    ];
    rows.extend(speech("MnN2OptionalKettleText"));
    movement(room, "MnN2OptionalKettleReturn", &["UP", "UP", "UP"])?;
    rows.push(c("applymovement", &[&keeper, "MnN2OptionalKettleReturn"]));
    scene(room, KETTLE_ENTRY_SCRIPT, KETTLE, rows)?;
    coord(room, KETTLE_ENTRY_SCRIPT, &[(30, 31), (31, 31)])?;
    complete_kettle_entry_lane(room)?;
    let animal = "MN_DEVILS_KETTLURK";
    movement(room, "MnN2OptionalKettleRipple", &["LEFT", "RIGHT"])?;
    text(room, "MnN2OptionalKettleWakeText")?;
    let mut reveal = vec![
        c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
        c("iffalse", &[END]),
        c("checkevent", &["EVENT_MN_KETTLURK_RELEASED"]),
        c("iffalse", &[END]),
        c("checkevent", &["EVENT_MN_DEVILS_KETTLE_CAUGHT"]),
        c("iftrue", &[END]),
        c("applymovement", &[animal, "MnN2OptionalKettleRipple"]),
    ];
    reveal.extend(speech("MnN2OptionalKettleWakeText"));
    scene(room, "MnN2OptionalKettleWake", WAKE, reveal)?;
    coord(
        room,
        "MnN2OptionalKettleWake",
        &[(19, 13), (20, 13), (21, 13)],
    )
}

const DETROIT_OBSERVATION_CUES: &[&str] = &[
    "MnDetroitNotesMissingText",
    "MnDetroitPineNoteText",
    "MnDetroitWetlandNoteText",
    "MnDetroitPrairieNoteText",
];

// The hosted pack can already contain the observation-loop manifest and
// older dialogue payloads. Refresh the canonical reviewed directions at actual
// runtime materialization, not only when rebuilding that old manifest from raw.
fn refresh_detroit_observation_cues(data: &mut GameDataSet) -> Result<()> {
    const CABIN: &str = "MnDetroitLakesRangerCabin";
    let Some(mut room) = data.maps.get(CABIN).cloned() else { return Ok(()); };
    // Only installed three-stop observations are eligible. Preserve all quest
    // branches, signs, walkers, receipt conditions and existing reward logic.
    if !room.scripts.contains_key("MnDetroitCheckPrairie")
        || !room.scripts.contains_key("MnDetroitCheckWetland")
        || !room.scripts.contains_key("MnDetroitCheckPine")
    {
        return Ok(());
    }
    for &label in DETROIT_OBSERVATION_CUES {
        ensure!(
            room.scripts.contains_key(label),
            "missing installed Detroit clue {label}"
        );
        scene_text(&mut room, label)?;
    }
    publish(data, room)
}

// On an already authored optional-scene parent, update only the text bodies
// and their cached parsed mirrors; none of the entry flags or interactions
// are changed. This is the same source that the fresh authoring path uses.
fn refresh_optional_travel_cues(data: &mut GameDataSet) -> Result<()> {
    for map in [
        "MnStateFairgrounds",
        "MnMilleLacs",
        "MnDetroitLakes",
        "MnMoorhead",
        "MnInternationalFalls",
        "MnInternationalFallsWeatherStation",
        "MnR08C00R00",
        "MnStillrootGrove",
        "MnDevilsKettle",
    ] {
        let Some(mut room) = data.maps.get(map).cloned() else { continue };
        let mut changed = false;
        for (label, old) in &mut room.scripts {
            if (label.starts_with("MnN2Optional")
                || label.starts_with("MnN2KettleRanger")
                || label == "MnLakeNightText")
                && let Some(pages) = scene_dialogue().get(label)
                && old != pages
            {
                old.clone_from(pages);
                changed = true;
            }
        }
        if changed {
            publish(data, room)?;
        }
    }
    Ok(())
}

impl GameDataSet {
    /// Optional cinematic arrivals only. None of these presentation flags are
    /// consumed by the main storyline. Preserve original quest/capture flags.
    pub fn materialize_cinematic_optional(
        &mut self,
        _files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        refresh_detroit_observation_cues(self)?;
        let flags = [
            FAIR,
            CHASE,
            REUNION,
            MILLE,
            MILLE_PIER,
            DETROIT,
            DETROIT_PATROL,
            DETROIT_DOCK,
            MOOR,
            MOOR_PRESS,
            FALLS,
            STILL,
            KETTLE,
            WAKE,
        ];
        if flags
            .iter()
            .all(|f| self.saved_story_event_constant_declares_flag(f))
        {
            repair_baked_fair_lane(self)?;
            repair_baked_kettle_lane(self)?;
            refresh_optional_travel_cues(self)?;
            return repair_baked_fair_cast(self);
        }
        let mut next = self
            .story_event_script_constants
            .global
            .iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(name, _)| name.starts_with("EVENT_"))
            .map(|(_, v)| *v)
            .max()
            .context("event IDs")?;
        for flag in flags {
            ensure!(
                !self.saved_story_event_constant_declares_flag(flag),
                "duplicate optional event {flag}"
            );
            next = next.checked_add(1).context("optional event capacity")?;
            ensure!(u16::try_from(next).is_ok(), "optional event capacity");
            self.story_event_script_constants
                .global
                .insert(flag.into(), next);
        }
        for (name, author) in [
            (
                "MnStateFairgrounds",
                fair as fn(&mut MapModule) -> Result<()>,
            ),
            ("MnMilleLacs", mille),
            ("MnDetroitLakes", detroit),
            ("MnMoorhead", moor),
            ("MnInternationalFalls", falls),
            ("MnInternationalFallsWeatherStation", weather),
            ("MnR08C00R00", still_road),
            ("MnStillrootGrove", still_grove),
            ("MnDevilsKettle", kettle),
        ] {
            let mut room = self
                .maps
                .get(name)
                .with_context(|| format!("optional scene {name}"))?
                .clone();
            author(&mut room).with_context(|| format!("author optional scene {name}"))?;
            publish(self, room)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authored_dialogue::{AuthoredDialoguePage, compile};
    use crate::runtime_script_authoring::{scene_pages, scene_words};

    #[test]
    fn fresh_mille_optional_authoring_replaces_the_native_night_text_once() -> Result<()> {
        let mut room = MapModule {
            id: "MnMilleLacs".into(),
            attributes: crystal_core::map::MapAttributes {
                tileset_name: "johto".to_string(),
                border_block: 0,
                width: 24,
                height: 20,
                connections: vec![],
                time_of_day: None,
                phone_service: 0,
                phone_flag: false,
                environment: Some("route".to_string()),
                location: Some("johto".to_string()),
                music: None,
                palette: None,
                fishing_group: None,
                map_constant: Some("MN_MILLE_LACS".into()),
                map_group_constant: None,
                blocks_label: None,
                map_scripts_label: None,
                map_events_label: None,
                connection_flags: None,
            },
            scripts: Default::default(),
            trainer_scripts: BTreeMap::new(),
            scripted_trainer_battles: Vec::new(),
            scripted_wild_battles: Vec::new(),
            script_item_grants: Vec::new(),
            script_item_checks: Vec::new(),
            script_item_takes: Vec::new(),
            script_economy_commands: Vec::new(),
            gift_pokemon_scripts: Vec::new(),
            script_flag_commands: Vec::new(),
            script_scene_commands: Vec::new(),
            script_audio_commands: Vec::new(),
            script_block_changes: Vec::new(),
            script_object_commands: Vec::new(),
            script_movements: Vec::new(),
            script_map_commands: Vec::new(),
            script_text_commands: Vec::new(),
            script_text_bodies: BTreeMap::new(),
            script_menu_definitions: BTreeMap::new(),
            script_vertical_menus: BTreeMap::new(),
            script_elevators: BTreeMap::new(),
            script_variable_commands: Vec::new(),
            script_control_commands: Vec::new(),
            script_field_pickups: Vec::new(),
            script_shop_commands: Vec::new(),
            script_phone_commands: Vec::new(),
            script_runtime_commands: Vec::new(),
            script_swarm_commands: Vec::new(),
            map_script_section_commands: Vec::new(),
            map_event_section_commands: Vec::new(),
            scenes: crystal_core::map::MapSceneTable::default(),
            events: crystal_core::map::MapEvents::default(),
            objects: Vec::new(),
            blocks: vec![1; 24 * 20],
        };
        // These are the established shore judge's programs, not optional-scene
        // labels. The fresh authoring path must accept their existing text.
        let canonical: Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/story.json"
        ))?;
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(
            canonical["current_shores"]["MnMilleLacs"]["MnLakeNightText"].clone()
        )?;
        room.scripts.insert("MnLakeNightText".into(), compile(&pages)?);
        let original = vec![
            c("checkevent", &["EVENT_MN_SURVEY_RESTORED"]),
            c("iffalse", &["MnLakeLow"]),
            c("checkevent", &["EVENT_MN_LAKE_LATCHUSK"]),
            c("iftrue", &["MnLakeNightPrize"]),
            c("jumptext", &["MnLakeNightText"]),
        ];
        put(&mut room, "MnLakeFinal", original.clone())?;
        let judge = vec![
            c("faceplayer", &[]),
            c("checkevent", &["EVENT_MN_LAKE_RIBBON"]),
            c("iftrue", &["MnLakeWinner"]),
            c("checkevent", &["EVENT_MN_LAKE_PRIZE"]),
            c("iftrue", &["MnLakeFinal"]),
            c("checkevent", &["EVENT_MN_LAKE_DERBY"]),
            c("iftrue", &["MnLakeStatus"]),
            c("opentext", &[]),
            c("writetext", &["MnLakeStartText"]),
            c("yesorno", &[]),
            c("iffalse", &["MnLakeLater"]),
            c("setevent", &["EVENT_MN_LAKE_DERBY"]),
            c("closetext", &[]),
            c("sjump", &["MnLakeBoth"]),
        ];
        put(&mut room, "MnLakeJudge", judge.clone())?;
        mille(&mut room)?;
        let expected: Vec<AuthoredDialoguePage> =
            serde_json::from_value(canonical["scene_dialogue"]["MnLakeNightText"].clone())?;
        assert_eq!(room.scripts["MnLakeNightText"], compile(&expected)?);
        assert_eq!(room.scripts["MnLakeFinal"], Value::Array(original));
        assert_eq!(room.scripts["MnLakeJudge"], Value::Array(judge));
        assert_eq!(room.scripts["MnN2OptionalMillePierAccept"],
            Value::Array(vec![c("closetext", &[]), c("sjump", &["MnLakeJudge"])]));
        assert_eq!(room.objects.iter().filter(|a| a.script == "MnN2OptionalMilleKid").count(), 1);
        assert_eq!(room.events.coord_events.iter().filter(|e| e.script_name == "MnN2OptionalMilleEntry").count(), 4);
        assert!(text(&mut room, "MnN2OptionalMilleMeetText").is_err());
        Ok(())
    }

    #[test]
    fn optional_scene_catalog_covers_every_expanded_native_body() -> Result<()> {
        // Actual fresh authoring calls terminal/offer_at with script IDs and
        // appends Text, whereas the weather offer has a literal body name.
        // Check all concrete labels, including dynamic Stillroot observations
        // and the existing night-prize and Detroit dialogue refreshed at boot.
        let direct = [
            "MnN2OptionalFairOfferText", "MnN2OptionalFairRunText",
            "MnN2OptionalFairReturnText", "MnN2OptionalMilleMeetText",
            "MnLakeNightText", "MnN2OptionalDetroitText", "MnN2OptionalMoorText",
            "MnN2OptionalFallsText", "MnN2OptionalWeatherOffer",
            "MnN2OptionalStillrootWardenText", "MnN2OptionalStillText",
            "MnN2OptionalKettleText", "MnN2KettleRangerReturnText",
            "MnN2OptionalKettleWakeText",
        ];
        let generated = [
            "MnN2OptionalFairDecline", "MnN2OptionalFairAfter",
            "MnN2OptionalMilleKid", "MnN2OptionalMillePier",
            "MnN2OptionalDetroitRanger", "MnN2OptionalDetroitPatrol",
            "MnN2OptionalDetroitDock", "MnN2OptionalMoorWorker",
            "MnN2OptionalMoorPress", "MnN2OptionalFallsRanger",
            "MnN2OptionalFallsWeather", "MnN2OptionalWeatherRegistered",
            "MnN2OptionalWeatherBadge", "MnN2OptionalStillClue0",
            "MnN2OptionalStillClue1", "MnN2OptionalStillClue2",
            "MnN2KettleRangerWaiting", "MnN2KettleRangerQuiet",
        ].map(|label| format!("{label}Text"));
        let mut labels = direct.iter().copied()
            .chain(generated.iter().map(String::as_str))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(labels.len(), 32);
        labels.extend(DETROIT_OBSERVATION_CUES.iter().copied());
        for label in labels {
            assert!(!scene_words(label)?.is_empty(), "{label}");
        }
        assert!(scene_words("MnN2OptionalWeatherRegisteredText")?.contains("eight badges"));
        assert!(scene_words("MnN2OptionalWeatherBadgeText")?.contains("Seven badges"));
        assert!(!scene_dialogue().contains_key("MnN2OptionalWeatherRegistered"));
        assert!(!scene_dialogue().contains_key("MnN2OptionalWeatherBadge"));
        Ok(())
    }

    #[test]
    fn falls_optional_circuit_dialogue_has_distinct_registration_and_crossing_requirements() -> Result<()> {
        for label in [
            "MnN2OptionalFallsRangerText",
            "MnN2OptionalFallsText",
            "MnN2OptionalWeatherOffer",
            "MnN2OptionalWeatherRegisteredText",
        ] {
            assert!(!scene_words(label)?.is_empty());
        }
        let welcome = scene_words("MnN2OptionalFallsText")?;
        assert!(welcome.contains("optional circuit."));
        assert!(welcome.contains("Entry: 7 badges."));
        assert!(welcome.contains("Cross: 8 badges and harbor signal"));
        assert!(scene_words("MnN2OptionalWeatherOffer")?.contains("eight badges and the harbor signal"));
        Ok(())
    }

    #[test]
    fn kettle_clues_explain_actual_east_bank_interaction_and_retry() -> Result<()> {
        for label in ["MnN2OptionalKettleText", "MnN2KettleRangerReturnText", "MnN2OptionalKettleWakeText"] {
            let words = scene_words(label)?;
            assert!(words.contains("east") && words.contains("face west") && words.contains("Press A"));
        }
        let entry = scene_words("MnN2OptionalKettleText")?;
        let repeat = scene_words("MnN2KettleRangerReturnText")?;
        assert!(entry.contains("Take the left cut between the rocks.") && entry.contains("Follow it north.") && entry.contains("Round the boulder.") && entry.contains("No WATERFALL is needed"));
        assert!(repeat.contains("Walk left into the rock cut. Go north") && repeat.contains("Round the boulder.") && repeat.contains("go back to CEDAR APPROACH"));
        Ok(())
    }

    #[test]
    fn runtime_detroit_observation_cues_match_canonical_story() {
        let story: Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/story.json"
        ))
        .expect("canonical Minnesota story");
        for &label in DETROIT_OBSERVATION_CUES {
            let canonical = &story["dialogue_overhaul"]["texts"]
                ["MnDetroitLakesRangerCabin"][label];
            let pages: Vec<AuthoredDialoguePage> =
                serde_json::from_value(canonical.clone()).expect("reviewed native pages");
            assert_eq!(
                scene_pages(label).expect("runtime directions"),
                compile(&pages).expect("valid native pages"),
                "{label}"
            );
        }
    }
}
