//! Keep 2305 street IDs stable, but stagger who is out together.
//! Some neighbors have a second, indoor destination during the day.
use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::world::encounters::TimeOfDay;

use super::{Neighbor, Neighborhood};
use crate::GameDataSet;

const MORNING: i16 = 1;
pub(super) const DAY: i16 = 2;
const NIGHT: i16 = 4;

pub(crate) fn mask(id: &str) -> i16 {
    match id {
        "MN_W_COMMUTER"
        | "MN_W_RAIL_KID"
        | "MN_RC_FOSSIL_KID"
        | "MN_RC_RUNNER"
        | "MN_RC_TIMEKEEPER"
        | "MN_NEIGHBOR_BEMIDJI_BOW"
        | "MN_NEIGHBOR_BEMIDJI_LOGS"
        | "MN_NEIGHBOR_BEMIDJI_PICKER"
        | "MN_NEIGHBOR_MANKATO_INK"
        | "MN_NEIGHBOR_MANKATO_STITCH"
        | "MN_NEIGHBOR_LEECH_LAKE_SPELL"
        | "MN_NEIGHBOR_RAPIDS_MEDIC"
        | "MN_NEIGHBOR_MOORHEAD_SOWING"
        | "MN_NEIGHBOR_MOORHEAD_RAFT"
        | "MN_NEIGHBOR_FALLS_GROCER"
        | "MN_W_BOATMAN"
        | "MN_RC_RESEARCHER" => MORNING,
        "MN_W_BERRY_KID"
        | "MN_W_KITE_KID"
        | "MN_RC_DRUMMER"
        | "MN_RC_BALL_KID"
        | "MN_RC_PICNIC_FAN"
        | "MN_NEIGHBOR_BEMIDJI_SAPLING"
        | "MN_NEIGHBOR_BEMIDJI_FORT"
        | "MN_NEIGHBOR_MANKATO_RICE"
        | "MN_NEIGHBOR_LEECH_LAKE_CAST"
        | "MN_NEIGHBOR_RAPIDS_PAIL"
        | "MN_NEIGHBOR_RAPIDS_BELL"
        | "MN_NEIGHBOR_MOORHEAD_SPIN"
        | "MN_NEIGHBOR_MOORHEAD_PRIZE"
        | "MN_NEIGHBOR_FALLS_TRACKS"
        | "MN_RC_POND_WATCH"
        | "MN_W_TREE_FAN" => DAY,
        "MN_RC_HEART_FAN"
        | "MN_NEIGHBOR_MANKATO_FLUFF"
        | "MN_NEIGHBOR_LEECH_LAKE_PATCH"
        | "MN_NEIGHBOR_RAPIDS_NAILS" => MORNING | DAY,
        "MN_W_DOCK_FAN"
        | "MN_W_SILK_FAN"
        | "MN_W_MART_FAN"
        | "MN_RC_CLINIC_VISITOR"
        | "MN_RC_WINDOW_FAN"
        | "MN_RC_DANCER"
        | "MN_RC_STREAM_FAN"
        | "MN_NEIGHBOR_BEMIDJI_BIRDER"
        | "MN_NEIGHBOR_BEMIDJI_CAST"
        | "MN_NEIGHBOR_BEMIDJI_HONEY"
        | "MN_NEIGHBOR_MANKATO_STOMP"
        | "MN_NEIGHBOR_LEECH_LAKE_FLIP"
        | "MN_NEIGHBOR_LEECH_LAKE_ECHO"
        | "MN_NEIGHBOR_RAPIDS_FURNACE"
        | "MN_NEIGHBOR_RAPIDS_SPARK"
        | "MN_NEIGHBOR_RAPIDS_LINES"
        | "MN_NEIGHBOR_MOORHEAD_SPOUT"
        | "MN_NEIGHBOR_MOORHEAD_NURSERY"
        | "MN_NEIGHBOR_FALLS_BEARD"
        | "MN_NEIGHBOR_FALLS_KNITTER" => NIGHT,
        _ => -1,
    }
}

pub(crate) fn is_scheduled(actor: &crystal_core::map::ObjectEvent, time: TimeOfDay) -> bool {
    if mask(&actor.script) == -1 {
        return true;
    }
    let period = match time {
        TimeOfDay::Morning => MORNING,
        TimeOfDay::Day => DAY,
        TimeOfDay::Night => NIGHT,
    };
    actor.hram_y & period != 0
}

impl GameDataSet {
    pub(super) fn install_day_visits(&mut self) -> Result<()> {
        let mut rooms = BTreeMap::new();
        let mut lines = BTreeMap::new();
        // The original script selects the local portrait as well as the text.
        // New indoor records are appended, never inserted ahead of a host.
        for (street, script, room, size, at, facing) in [
            (
                "MnWinona",
                "MN_W_COMMUTER",
                "MnWinonaStation",
                [20, 18],
                (7, 14),
                "RIGHT",
            ),
            (
                "MnWinona",
                "MN_W_MART_FAN",
                "MnWinonaMart",
                [12, 8],
                (5, 2),
                "DOWN",
            ),
            (
                "MnRochester",
                "MN_RC_FOSSIL_KID",
                "MnRochesterFossilLab",
                [10, 10],
                (2, 6),
                "RIGHT",
            ),
            (
                "MnMankato",
                "MN_NEIGHBOR_MANKATO_INK",
                "MnMankatoPress",
                [14, 8],
                (10, 4),
                "LEFT",
            ),
        ] {
            let Some(town) = self.maps.get(street) else {
                continue;
            };
            let Some(actor) = town.objects.iter().find(|o| o.script == script) else {
                continue;
            };
            let Some(text) = town.scripts.get(&format!("{script}Text")) else {
                continue;
            };
            lines.insert(format!("{script}Text"), text.clone());
            rooms.insert(
                room.into(),
                Neighborhood {
                    size,
                    people: vec![Neighbor {
                        id: script.into(),
                        sprite: actor.sprite.clone(),
                        at,
                        motion: facing.into(),
                        day_visit: true,
                    }],
                },
            );
        }
        self.install_neighbors(rooms, lines)
    }
}
