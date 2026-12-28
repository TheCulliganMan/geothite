use anyhow::{Context, Result, ensure};
use crystal_core::map::{CoordEvent, ObjectEvent};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, put, refresh_event_section};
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

fn text(room: &mut MapModule, name: &str, lines: &[&str]) -> Result<()> {
    let pages = lines
        .chunks(2)
        .map(|line| AuthoredDialoguePage {
            lines: line.iter().map(|s| (*s).to_owned()).collect(),
        })
        .collect::<Vec<_>>();
    ensure!(
        !room.scripts.contains_key(name),
        "duplicate optional text {name}"
    );
    room.scripts.insert(name.into(), compile(&pages)?);
    Ok(())
}

fn speech(name: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[name]),
        c("waitbutton", &[]),
        c("closetext", &[]),
    ]
}

fn terminal(room: &mut MapModule, label: &str, lines: &[&str]) -> Result<()> {
    let body = format!("{label}Text");
    text(room, &body, lines)?;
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
    lines: &[&str],
) -> Result<()> {
    let prompt = format!("{label}Text");
    let yes = format!("{label}Accept");
    let no = format!("{label}Decline");
    text(room, &prompt, lines)?;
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
    text(
        room,
        "MnN2OptionalFairOfferText",
        &[
            "CHILD: OATLET!",
            "Come back!",
            "STEWARD: It got",
            "out of the ring.",
            "Could you help us",
            "guide it home?",
        ],
    )?;
    text(
        room,
        "MnN2OptionalFairRunText",
        &[
            "There it goes!",
            "Across the aisle!",
            "Follow us west!",
            "To the show ring.",
        ],
    )?;
    text(
        room,
        "MnN2OptionalFairReturnText",
        &[
            "Safe at last!",
            "Thanks, trainer.",
            "Here is the ring.",
            "Visit the judge.",
            "Barn, dairy and",
            "midway give stamps",
            "Come back for the",
            "BLUE RIBBON!",
        ],
    )?;
    terminal(
        room,
        "MnN2OptionalFairDecline",
        &["No worries. Meet", "me here if ready."],
    )?;
    terminal(
        room,
        "MnN2OptionalFairAfter",
        &["OATLET is safe.", "Try the fair games"],
    )?;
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
const MILLE_KID_LINES: &[&str] = &[
    "My first derby!", "Fish from the pier",
    "or marked holes", "when ice forms.",
    "DOT counts bites,", "not just catches.",
];
const MILLE_ENTRY_LINES: &[&str] = &[
    "ANGLER: See the", "lake over there?",
    "Fish jump in open", "water or wait down",
    "under ice. See?", "The local derby:",
    "Try a ROD off the", "pier or marked",
    "ice fishing hole.", "DOT is southeast",
    "by the long dock.", "DOT counts bites.",
    "Enter only if you", "want to fish.",
];
const MILLE_PIER_LINES: &[&str] = &[
    "DOT: Here we are!", "Fish from the pier",
    "or a marked hole.", "No catch needed.",
    "Want to try our", "local derby?",
];
const MILLE_NIGHT_LINES: &[&str] = &[
    "DOT: The intake", "crew is safe!",
    "Hook LATCHUSK at", "night here with",
    "a SUPER ROD.", "Use open water or",
    "marked ice holes.", "No catch needed.",
    "Need a rod? The", "ROUTE 6 house by",
    "the east-bank pier", "has a SUPER ROD.",
    "I'll give you my", "KING'S ROCK!",
];

fn mille(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let kid = "MnN2OptionalMilleKid";
    actor(room, kid, "SPRITE_YOUNGSTER", (5, 11))?;
    terminal(
        room,
        kid,
        MILLE_KID_LINES,
    )?;
    text(
        room,
        "MnN2OptionalMilleMeetText",
        MILLE_ENTRY_LINES,
    )?;
    // This is an existing shore judge text, not a new optional-scene ID.
    // Keep the duplicate guard for every genuinely new optional-script label.
    ensure!(room.scripts.remove("MnLakeNightText").is_some(),
        "actual derby night prize cue");
    text(room, "MnLakeNightText", MILLE_NIGHT_LINES)?;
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
        MILLE_PIER_LINES,
    )
}

fn detroit(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let guide = "MnN2OptionalDetroitRanger";
    actor(room, guide, "SPRITE_POKEFAN_M", (13, 21))?;
    terminal(
        room,
        guide,
        &[
            "Landing washed out",
            "in the last storm.",
            "The beach warden",
            "is west of me.",
            "Get a lake card",
            "at the STATION.",
            "The dock angler",
            "knows ICE BEAM.",
        ],
    )?;
    text(
        room,
        "MnN2OptionalDetroitText",
        &[
            "RANGER: Hold up!",
            "The landing washed",
            "out in a storm.",
            "We need volunteers",
            "for our patrol.",
            "Get a card at the",
            "STATION northwest.",
            "Then report to the",
            "beach warden.",
            "Want ICE BEAM?",
            "Ask the dock host",
            "at the south shore",
        ],
    )?;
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
        &[
            "WARDEN: This is",
            "our damaged shore.",
            "We record a catch",
            "on our lake patrol",
            "Hear the details?",
        ],
    )?;
    offer_at(
        room,
        "MnN2OptionalDetroitDock",
        DETROIT,
        DETROIT_DOCK,
        "MN_DETROIT_DOCK_ANGLER",
        &[(22, 29), (21, 28)],
        &[
            "ANGLER: See that",
            "landing? My line's",
            "out by the shore.",
            "Want to learn",
            "about ICE BEAM?",
        ],
    )
}

fn moor(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let worker = "MnN2OptionalMoorWorker";
    actor(room, worker, "SPRITE_POKEFAN_M", (28, 13))?;
    terminal(
        room,
        worker,
        &[
            "Our berry press",
            "is south of MART.",
            "Try a special BALL",
            "Prairie runners:",
            "LYLE, JUNE, FINCH.",
            "Report to the man",
            "between the shops.",
        ],
    )?;
    text(
        room,
        "MnN2OptionalMoorText",
        &[
            "WORKER: The cart!",
            "A crate broke.",
            "Berry shells went",
            "all over the road.",
            "Our local co-op",
            "has a berry press.",
            "It makes special",
            "BALLS from shells.",
            "South of the MART.",
            "We need runners:",
            "LYLE, JUNE, FINCH.",
            "Beat all three.",
            "The levee helper",
            "has your prize.",
        ],
    )?;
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
        &[
            "WORKER: The press!",
            "Berry shells in,",
            "special BALLS out.",
            "Try it yourself?",
        ],
    )
}

const FALLS_CIRCUIT_REGISTERED: &[&str] = &[
    "You are signed up!",
    "Finish your badges",
    "and get the DULUTH",
    "harbor signal.",
    "Then cross RAINY",
    "RIVER for the trip",
];
const FALLS_CIRCUIT_OFFER: &[&str] = &[
    "Register for an",
    "optional circuit?",
    "Once you have all",
    "eight badges and",
    "the harbor signal,",
    "cross RAINY RIVER",
    "to BOUNDARY WATERS",
    "Then return to our",
    "ranger at CENTER.",
];
const FALLS_CIRCUIT_WELCOME: &[&str] = &[
    "RANGER: A squall",
    "is coming!",
    "Don't cross the",
    "river on thin ice.",
    "WORKER: We have",
    "marked ice holes",
    "and a safe path.",
    "Visit the weather",
    "station northeast.",
    "We register an",
    "optional circuit.",
    "Entry: 7 badges.",
    "Cross: 8 badges",
    "and harbor signal",
];
const FALLS_CIRCUIT_RANGER: &[&str] = &[
    "Our ranger circuit",
    "is optional.",
    "Seven badges to",
    "register at the",
    "northeast lab.",
    "Cross with eight",
    "and the lighthouse",
    "signal at DULUTH.",
];
fn falls(room: &mut MapModule) -> Result<()> {
    welcome_base(room)?;
    let ranger = "MnN2OptionalFallsRanger";
    let worker = "MnN2OptionalFallsWeather";
    actor(room, ranger, "SPRITE_POKEFAN_M", (19, 23))?;
    actor(room, worker, "SPRITE_SCIENTIST", (21, 23))?;
    terminal(
        room,
        ranger,
        FALLS_CIRCUIT_RANGER,
    )?;
    terminal(
        room,
        worker,
        &[
            "Storm readings",
            "are at the county",
            "weather station.",
            "Follow the road",
            "northeast to it.",
        ],
    )?;
    text(
        room,
        "MnN2OptionalFallsText",
        FALLS_CIRCUIT_WELCOME,
    )?;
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
    text(
        room,
        "MnN2OptionalWeatherOffer",
        FALLS_CIRCUIT_OFFER,
    )?;
    terminal(
        room,
        "MnN2OptionalWeatherRegistered",
        FALLS_CIRCUIT_REGISTERED,
    )?;
    terminal(
        room,
        "MnN2OptionalWeatherBadge",
        &[
            "Seven badges are",
            "needed for entry.",
            "Ask me again then.",
        ],
    )?;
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

const STILLROOT_WARDEN_LINES: &[&str] = &[
    "Champion! See the", "frost tracks here?",
    "The grove is open.", "Read the old log,",
    "print and moss.", "Then decide what",
    "moved in the snow.",
];
const STILLROOT_ENTRY_LINES: &[&str] = &[
    "Frosted footprints", "cross the path.",
    "A worn log lies", "west of the pond.",
    "A footprint is", "in the clearing.",
    "Moss hangs east.", "Examine all three.",
    "Then decide what", "moved in the snow.",
    "If you are wrong,", "read a clue again.",
];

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
    text(
        room,
        "MnN2OptionalStillrootWardenText",
        STILLROOT_WARDEN_LINES,
    )?;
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
    text(
        room,
        "MnN2OptionalStillText",
        STILLROOT_ENTRY_LINES,
    )?;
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
    for (idx, flag, point, lines) in [
        (
            0,
            "EVENT_MN_ANCIENT_MIRE_TIMBER",
            (12, 17),
            vec!["A worn timber.", "Examine the log?"],
        ),
        (
            1,
            "EVENT_MN_ANCIENT_MIRE_FOOTPRINT",
            (15, 22),
            vec!["A frost print.", "Examine it?"],
        ),
        (
            2,
            "EVENT_MN_ANCIENT_MIRE_MOSS",
            (19, 15),
            vec!["Something glows.", "Look at the moss?"],
        ),
    ] {
        let label = format!("MnN2OptionalStillClue{idx}");
        let prompt = format!("{label}Text");
        let clue = format!("MnAncientClue{idx}");
        text(room, &prompt, &lines)?;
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

const KETTLE_ENTRY_LINES: &[&str] = &[
    "RANGER: A wake!",
    "The water is back.",
    "KETTLURK came up",
    "by the twin falls.",
    "Take the left cut",
    "between the rocks.",
    "Follow it north.",
    "Round the boulder.",
    "At the upper pool",
    "take the east lip.",
    "Stand by its horns",
    "and face west.",
    "Press A to meet.",
    "No WATERFALL is",
    "needed to meet it.",
    "You can leave it",
    "in peace, too.",
];

const KETTLE_RETURN_LINES: &[&str] = &[
    "RANGER: See that",
    "leaf with a hole?",
    "It came back from",
    "the twin falls!",
    "Walk left into the",
    "rock cut. Go north",
    "Round the boulder.",
    "Find the pool.",
    "From its east lip,",
    "face west. Press A",
    "If KETTLURK dives,",
    "go back to CEDAR",
    "APPROACH, then",
    "climb here again.",
    "You don't have to",
    "battle it at all.",
];

const KETTLE_WAKE_LINES: &[&str] = &[
    "A ripple spreads.",
    "KETTLURK was here.",
    "On the pool's east",
    "edge, face west.",
    "Press A to meet.",
];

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
    text(
        room,
        "MnN2OptionalKettleText",
        KETTLE_ENTRY_LINES,
    )?;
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
        terminal(room,"MnN2KettleRangerWaiting", &[
            "RANGER: The stream", "is flowing again.",
            "But that hollow", "wake hasn't come.",
            "Finish the rescue", "at the waterworks.",
        ])?;
        terminal(room,"MnN2KettleRangerQuiet", &[
            "RANGER: The leaf", "came back ashore.",
            "KETTLURK left the", "pool with you.",
            "There's no need", "to search here.",
        ])?;
        text(room,"MnN2KettleRangerReturnText", KETTLE_RETURN_LINES)?;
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
    text(
        room,
        "MnN2OptionalKettleWakeText",
        KETTLE_WAKE_LINES,
    )?;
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

// The four reviewed pages are intentionally available in runtime-only builds.
// The parity test below checks them against the authoring story source; do not
// embed the entire authoring story in desktop or WASM release binaries.
const DETROIT_OBSERVATION_CUES: &[(&str, &[&[&str]])] = &[
    (
        "MnDetroitNotesMissingText",
        &[
            &["RANGER: The wind", "fooled my map!"],
            &["Which way does", "the spring flow?"],
            &["Take the north", "gate to ROUTE 19."],
            &["Read three signs", "or ask the two"],
            &["walkers there."],
            &["Return here with", "all three findings"],
            &["for a MAX REPEL."],
            &["You still need:"],
        ],
    ),
    (
        "MnDetroitPineNoteText",
        &[
            &["PINES: Read the", "sign on the east"],
            &["road to ITASCA."],
            &["Or ask the walker", "north of flowers."],
        ],
    ),
    (
        "MnDetroitWetlandNoteText",
        &[
            &["POND: Read the", "sign northeast of"],
            &["the flower bend."],
            &["Or ask the walker", "north of flowers."],
            &["Which way do the", "pond grasses bend?"],
        ],
    ),
    (
        "MnDetroitPrairieNoteText",
        &[
            &["FLOWERS: Read the", "sign at the south"],
            &["flower bend."],
            &["Or ask the elder", "near that bend."],
        ],
    ),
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
    for &(label, lines) in DETROIT_OBSERVATION_CUES {
        ensure!(
            room.scripts.contains_key(label),
            "missing installed Detroit clue {label}"
        );
        let pages = lines
            .iter()
            .map(|page| AuthoredDialoguePage {
                lines: page.iter().map(|line| (*line).to_owned()).collect(),
            })
            .collect::<Vec<_>>();
        room.scripts.insert(label.into(), compile(&pages)?);
    }
    publish(data, room)
}

// On an already authored optional-scene parent, update only the text bodies
// and their cached parsed mirrors; none of the entry flags or interactions
// are changed. This is the same source that the fresh authoring path uses.
fn refresh_optional_travel_cues(data: &mut GameDataSet) -> Result<()> {
    for (map, updates) in [
        ("MnMilleLacs", &[("MnN2OptionalMilleKidText", MILLE_KID_LINES),
            ("MnN2OptionalMilleMeetText", MILLE_ENTRY_LINES),
            ("MnN2OptionalMillePierText", MILLE_PIER_LINES),
            ("MnLakeNightText", MILLE_NIGHT_LINES)][..]),
        ("MnInternationalFalls", &[("MnN2OptionalFallsText", FALLS_CIRCUIT_WELCOME),
            ("MnN2OptionalFallsRangerText", FALLS_CIRCUIT_RANGER)][..]),
        ("MnInternationalFallsWeatherStation", &[("MnN2OptionalWeatherOffer", FALLS_CIRCUIT_OFFER),
            ("MnN2OptionalWeatherRegisteredText", FALLS_CIRCUIT_REGISTERED)][..]),
        ("MnR08C00R00", &[("MnN2OptionalStillrootWardenText", STILLROOT_WARDEN_LINES)][..]),
        ("MnStillrootGrove", &[("MnN2OptionalStillText", STILLROOT_ENTRY_LINES)][..]),
        ("MnDevilsKettle", &[("MnN2OptionalKettleText", KETTLE_ENTRY_LINES),
            ("MnN2KettleRangerReturnText", KETTLE_RETURN_LINES),
            ("MnN2OptionalKettleWakeText", KETTLE_WAKE_LINES)][..]),
    ] {
        let Some(mut room) = data.maps.get(map).cloned() else { continue };
        let mut changed = false;
        for (label, lines) in updates {
            if let Some(previous) = room.scripts.remove(*label) {
                text(&mut room, label, lines)?;
                changed |= room.scripts.get(*label) != Some(&previous);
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
        let expected = MILLE_NIGHT_LINES.chunks(2).map(|pair| AuthoredDialoguePage {
            lines: pair.iter().map(|v| (*v).to_owned()).collect(),
        }).collect::<Vec<_>>();
        assert_eq!(room.scripts["MnLakeNightText"], compile(&expected)?);
        assert_eq!(room.scripts["MnLakeFinal"], Value::Array(original));
        assert_eq!(room.scripts["MnLakeJudge"], Value::Array(judge));
        assert_eq!(room.scripts["MnN2OptionalMillePierAccept"],
            Value::Array(vec![c("closetext", &[]), c("sjump", &["MnLakeJudge"])]));
        assert_eq!(room.objects.iter().filter(|a| a.script == "MnN2OptionalMilleKid").count(), 1);
        assert_eq!(room.events.coord_events.iter().filter(|e| e.script_name == "MnN2OptionalMilleEntry").count(), 4);
        assert!(text(&mut room, "MnN2OptionalMilleMeetText", MILLE_ENTRY_LINES).is_err());
        Ok(())
    }

    #[test]
    fn falls_optional_circuit_dialogue_has_distinct_registration_and_crossing_requirements() -> Result<()> {
        for lines in [FALLS_CIRCUIT_RANGER, FALLS_CIRCUIT_WELCOME, FALLS_CIRCUIT_OFFER, FALLS_CIRCUIT_REGISTERED] {
            let pages = lines.chunks(2).map(|pair| AuthoredDialoguePage {
                lines: pair.iter().map(|v| (*v).to_owned()).collect()
            }).collect::<Vec<_>>();
            compile(&pages)?;
        }
        let welcome = FALLS_CIRCUIT_WELCOME.join(" ");
        assert!(welcome.contains("optional circuit."));
        assert!(welcome.contains("Entry: 7 badges."));
        assert!(welcome.contains("Cross: 8 badges and harbor signal"));
        assert!(FALLS_CIRCUIT_OFFER.join(" ").contains("eight badges and the harbor signal"));
        Ok(())
    }

    #[test]
    fn kettle_clues_explain_actual_east_bank_interaction_and_retry() -> Result<()> {
        for lines in [KETTLE_ENTRY_LINES, KETTLE_RETURN_LINES, KETTLE_WAKE_LINES] {
            let pages = lines.chunks(2).map(|pair| AuthoredDialoguePage {
                lines: pair.iter().map(|v| (*v).to_owned()).collect()
            }).collect::<Vec<_>>();
            compile(&pages)?;
            let words = lines.join(" ");
            assert!(words.contains("east") && words.contains("face west") && words.contains("Press A"));
        }
        let entry = KETTLE_ENTRY_LINES.join(" ");
        let repeat = KETTLE_RETURN_LINES.join(" ");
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
        for &(label, lines) in DETROIT_OBSERVATION_CUES {
            let canonical = &story["dialogue_overhaul"]["texts"]
                ["MnDetroitLakesRangerCabin"][label];
            assert_eq!(&serde_json::to_value(lines).unwrap(), canonical, "{label}");
            let pages: Vec<AuthoredDialoguePage> =
                serde_json::from_value(canonical.clone()).expect("reviewed native pages");
            compile(&pages).expect("valid native pages");
        }
    }
}
