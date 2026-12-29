//! Busy fair hours and stationary spectator groups. The physical map is already
//! at the byte-sized 255-actor capacity. Extend the actual visitors' attendance
//! instead of inventing decorative or unreachable people.
use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use serde_json::json;

use crate::runtime_script_authoring::{refresh_event_section, scene_text};
use crate::{GameDataSet, MapModule};

// Retain early judging, matinee, evening and final-light guests at different
// hours. Families with young children go home before the late midway crowd.
const SHIFT_ONLY: &[u16] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 28, 48, 60, 66, 86, 88, 89, 97, 115, 141, 148,
];
const EARLY_HOME: &[u16] = &[
    10, 11, 16, 25, 26, 34, 40, 41, 42, 81, 83, 85, 99, 104, 109, 110, 111, 112, 124, 125,
];
type Placement = (u16, [u16; 2], [u16; 2], &'static str);

// Keep the original coordinates as validation witnesses; new stationary guests
// are grouped around real food queues, the wheel, picnic tables, the outside
// of the show ring, prize desk and the Gate 5 arrival plaza.
const PLACEMENTS: &[Placement] = &[
    (13, [30, 10], [9, 15], "UP"),
    (14, [33, 10], [5, 15], "UP"),
    (22, [63, 16], [74, 15], "UP"),
    (24, [75, 16], [82, 15], "UP"),
    (29, [30, 30], [83, 14], "LEFT"),
    (31, [39, 30], [61, 15], "UP"),
    (33, [42, 50], [30, 44], "DOWN"),
    (35, [48, 50], [33, 44], "DOWN"),
    (36, [51, 50], [36, 44], "DOWN"),
    (37, [60, 50], [62, 17], "UP"),
    (38, [63, 50], [86, 14], "UP"),
    (43, [48, 56], [37, 45], "LEFT"),
    (44, [51, 56], [76, 17], "LEFT"),
    (53, [69, 13], [70, 14], "UP"),
    (56, [78, 13], [80, 14], "UP"),
    (71, [15, 26], [8, 17], "UP"),
    (78, [68, 28], [58, 30], "RIGHT"),
    (100, [34, 43], [63, 29], "DOWN"),
    (101, [37, 43], [64, 30], "RIGHT"),
    (102, [40, 43], [70, 30], "LEFT"),
    (103, [43, 43], [74, 29], "DOWN"),
    (121, [36, 59], [29, 44], "DOWN"),
    (122, [39, 59], [34, 45], "DOWN"),
    (130, [15, 65], [22, 67], "UP"),
    (132, [24, 65], [24, 67], "UP"),
    (133, [27, 65], [25, 67], "LEFT"),
    (134, [30, 65], [28, 67], "LEFT"),
    (138, [30, 68], [82, 67], "UP"),
    (140, [48, 68], [84, 67], "UP"),
    (143, [70, 62], [86, 67], "LEFT"),
    (144, [73, 62], [87, 68], "UP"),
];

fn floor(data: &GameDataSet, room: &MapModule, [x, y]: [u16; 2]) -> bool {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return false;
    }
    let Some(&block) = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))
    else {
        return false;
    };
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|sheet| sheet.collision.get(&format!("{block:02x}")))
        .and_then(|c| c.get(usize::from(y % 2 * 2 + x % 2)))
        .is_some_and(|kind| kind == "FLOOR")
}

fn patrol_tiles(room: &MapModule) -> BTreeSet<[u16; 2]> {
    let mut patrol = BTreeSet::new();
    for guest in &room.objects {
        if !guest
            .spritemovedata
            .starts_with("SPRITEMOVEDATA_PATROL_CLOCKWISE")
        {
            continue;
        }
        let right = guest.x + guest.move_range_x;
        let bottom = guest.y + guest.move_range_y;
        for y in guest.y..=bottom {
            for x in guest.x..=right {
                if x == guest.x || x == right || y == guest.y || y == bottom {
                    patrol.insert([x, y]);
                }
            }
        }
    }
    patrol
}

pub(super) fn install(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    ensure!(
        room.objects.len() == usize::from(u8::MAX),
        "Fair actor capacity"
    );
    let mut scheduled = 0;
    for guest in &mut room.objects {
        let Some(number) = guest
            .script
            .strip_prefix("MnFairMazeGuest")
            .and_then(|id| id.parse::<u16>().ok())
        else {
            continue;
        };
        if guest.hram_x < 0 || guest.hram_y < 0 {
            continue;
        }
        ensure!(
            guest.object_type == "OBJECTTYPE_SCRIPT"
                && guest.event_flag == "-1"
                && (6..24).contains(&guest.hram_x)
                && guest.hram_x < guest.hram_y
                && guest.hram_y < 24,
            "Unexpected scheduled fair visitor {}",
            guest.script
        );
        scheduled += 1;
        if !SHIFT_ONLY.contains(&number) {
            guest.hram_x = 6;
            guest.hram_y = if EARLY_HOME.contains(&number) { 20 } else { 23 };
        }
    }
    ensure!(
        scheduled == 113,
        "Fair visitor schedule census: {scheduled}"
    );

    let patrol = patrol_tiles(room);
    let mut bodies = room
        .objects
        .iter()
        .map(|o| [o.x, o.y])
        .collect::<BTreeSet<_>>();
    ensure!(
        bodies.len() == room.objects.len() && bodies.iter().all(|&pos| floor(data, room, pos)),
        "Fair starting actor geometry"
    );
    let reserved = room
        .events
        .warps
        .iter()
        .map(|w| [w.x, w.y])
        .chain(room.events.coord_events.iter().map(|w| [w.x, w.y]))
        .chain(room.events.bg_events.iter().map(|w| [w.x, w.y]))
        .collect::<BTreeSet<_>>();
    for &(number, previous, next, direction) in PLACEMENTS {
        let id = format!("MnFairMazeGuest{number:03}");
        let text = format!("{id}Text");
        let visit = format!("{id}Visit0");
        let body = room
            .scripts
            .get(&id)
            .and_then(serde_json::Value::as_array)
            .with_context(|| format!("Fair visitor dialogue {id}"))?;
        ensure!(
            body.last() == Some(&json!({"command":"jumptextfaceplayer","args":[&text]}))
                && (body.len() == 1
                    || (body.len() == 3
                        && body[0]["command"] == "checkevent"
                        && body[1] == json!({"command":"iftrue","args":[&visit]}))),
            "Fair guest {id} must remain a resident, not an activity or trainer"
        );
        let has_visit = body.len() == 3;
        let index = room
            .objects
            .iter()
            .position(|actor| actor.script == id)
            .with_context(|| id.clone())?;
        let guest = &room.objects[index];
        ensure!(
            [guest.x, guest.y] == previous
                && guest.object_type == "OBJECTTYPE_SCRIPT"
                && guest.move_range_x == 0
                && guest.move_range_y == 0
                && guest.event_flag == "-1"
                && (guest.spritemovedata.starts_with("SPRITEMOVEDATA_STANDING_")
                    || guest.spritemovedata == "SPRITEMOVEDATA_SPINCLOCKWISE"),
            "Fair visitor moved or became a patrol: {id}"
        );
        ensure!(
            floor(data, room, next)
                && !reserved.contains(&next)
                && !patrol.contains(&next)
                && bodies.remove(&previous)
                && bodies.insert(next),
            "Invalid crowd position for {id} at {next:?}"
        );
        let guest = &mut room.objects[index];
        [guest.x, guest.y] = next;
        guest.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
        scene_text(room, &text)?;
        if has_visit {
            scene_text(room, &format!("{visit}Text"))?;
        }
    }
    ensure!(
        bodies.len() == usize::from(u8::MAX),
        "Fair crowded actor capacity"
    );
    refresh_event_section(room);
    Ok(())
}
