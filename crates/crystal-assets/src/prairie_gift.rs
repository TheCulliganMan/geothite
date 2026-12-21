use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::map::CoordEvent;
use serde_json::json;

use crate::GameDataSet;
use crate::trainer_rematches::command as c;

const ROAD: &str = "MnMankato";
const CLAIMED: &str = "EVENT_MN_PRAIRIE_ROAD_POTION";
const GIFT: &str = "MnPrairieRoadGift";
const NOTE: &str = "MnPrairieRoadNote";
const CLOSE: &str = "MnPrairieRoadClose";
const END: &str = "MnPrairieRoadEnd";

impl GameDataSet {
    pub(super) fn materialize_prairie_gift(&mut self) -> Result<()> {
        let Some(room) = self.maps.get_mut(ROAD) else {
            return Ok(());
        };
        // Only the public road has two clear lanes at the former checkpoint.
        if !room.scripts.contains_key("MnWayGardenCoachText")
            || room.scripts.contains_key(GIFT)
            || room
                .events
                .coord_events
                .iter()
                .any(|e| e.y == 1 && matches!(e.x, 24 | 25))
        {
            return Ok(());
        }
        let scripts = BTreeMap::from([
            (
                GIFT.to_owned(),
                json!([
                    c("checkflag", &["ENGINE_HIVEBADGE"]),
                    c("iffalse", &[END]),
                    c("checkevent", &[CLAIMED]),
                    c("iftrue", &[END]),
                    c("opentext", &[]),
                    c("writetext", &[NOTE]),
                    c("waitbutton", &[]),
                    c("verbosegiveitem", &["SUPER_POTION", "1"]),
                    c("iffalse", &[CLOSE]),
                    c("setevent", &[CLAIMED]),
                    c("closetext", &[]),
                    c("end", &[]),
                ]),
            ),
            (
                NOTE.to_owned(),
                json!([
                    c("text", &["\"For the road!\""]),
                    c("line", &["\"- TORVEN\""]),
                    c("done", &[]),
                ]),
            ),
            (
                CLOSE.to_owned(),
                json!([c("closetext", &[]), c("end", &[])]),
            ),
            (END.to_owned(), json!([c("end", &[])])),
        ]);
        room.script_flag_commands
            .extend(crate::parse_script_flag_commands(ROAD, &scripts)?);
        room.script_item_grants
            .extend(crate::parse_script_item_grants(ROAD, &scripts)?);
        room.script_text_commands
            .extend(crate::parse_script_text_commands(ROAD, &scripts)?);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(ROAD, &scripts)?);
        room.script_control_commands
            .extend(crate::parse_script_control_commands(ROAD, &scripts)?);
        room.script_runtime_commands
            .extend(crate::parse_script_runtime_commands(ROAD, &scripts)?);
        for x in [24, 25] {
            room.events.coord_events.push(CoordEvent {
                x,
                y: 1,
                scene_id: "-1".into(),
                script_name: GIFT.into(),
            });
        }
        self.map_scripts.extend(scripts.clone());
        room.scripts.extend(scripts);
        Ok(())
    }
}
