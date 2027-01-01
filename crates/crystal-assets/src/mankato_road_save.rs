//! Continue saves made before the north road stopped giving out an item.

use crystal_core::state::GameState;
use crystal_core::state::ScriptControlRuntimeKind::{Call, Continue, End, Jump};

use crate::GameDataSet;

const CITY: &str = "MnMankato";
const ROAD: &str = "MnPrairieRoadGift";
const AFTER: &str = "MnN2SouthGiftAfterDeparture";
const ORIGINAL: &str = "MnN2SouthPrairieGiftOriginal";
const NOTE: &str = "MnPrairieRoadNote";
const CLOSE: &str = "MnPrairieRoadClose";
const END: &str = "MnPrairieRoadEnd";

impl GameDataSet {
    fn retired_mankato_road(&self) -> bool {
        self.maps.get(CITY).is_some_and(|room| {
            room.scripts.contains_key("MnWayGardenCoachText") && !room.scripts.contains_key(ROAD)
        })
    }

    // The old script was the only declaration. Keep its receipt in saved
    // flag memory without exposing it as a live script flag.
    pub(crate) fn is_mankato_road_receipt(&self, flag: &str) -> bool {
        flag == "EVENT_MN_PRAIRIE_ROAD_POTION" && self.retired_mankato_road()
    }

    /// Retire the old note and its continuation before validating a checkpoint.
    /// Leave inventory, badges, and any in-progress convoy scene intact.
    pub fn restore_mankato_road(&self, state: &mut GameState) {
        if !self.retired_mankato_road() {
            return;
        }
        let script = &mut state.script_runtime;
        // The old gate called the convoy and returned solely to give the item.
        script.call_stack.retain(|frame| {
            !(frame.origin_map_name == CITY
                && frame.source_script == AFTER
                && frame.next_command_index == 1)
        });
        if let Some(next) = &mut script.next_script
            && next.origin_map_name == CITY
        {
            match next.script.as_str() {
                ROAD if self.maps[CITY].scripts.contains_key("MnN2SouthMankatoGate") => {
                    next.script = "MnN2SouthMankatoGate".into();
                }
                AFTER => next.script = "MnN2SouthMankatoEntry".into(),
                ROAD | ORIGINAL | CLOSE | END => script.next_script = None,
                _ => {}
            }
        }
        if script.active_text_label.as_deref() == Some(NOTE) {
            script.active_text_label = None;
            script.text_window_open = false;
        }
        if script.pending_text_label.as_deref() == Some(NOTE) {
            script.pending_text_label = None;
        }
        if script.pending_text_wait.as_ref().is_some_and(|wait| {
            matches!(wait.source_script.as_str(), ROAD | ORIGINAL)
                && wait.command_index == 6
                && wait.command == "waitbutton"
        }) {
            script.pending_text_wait = None;
        }
        // Completed commands can remain in presentation history after leaving town.
        script.text_events.retain(|event| {
            let source = event.source_script.as_str();
            let label = event.text_label.as_deref();
            !matches!(
                (source, event.command_index, event.command.as_str(), label),
                (ROAD | ORIGINAL, 4, "opentext", None)
                    | (ROAD | ORIGINAL, 5, "writetext", Some(NOTE))
                    | (ROAD | ORIGINAL, 6, "waitbutton", None)
                    | (ROAD | ORIGINAL, 10, "closetext", None)
                    | (CLOSE, 0, "closetext", None)
            )
        });
        if script.script_ended.as_ref().is_some_and(|end| {
            !end.callback
                && !end.just_battled_guard
                && road_end(&end.source_script, end.command_index)
        }) {
            script.script_ended = None;
        }
        script.control_events.retain(|event| {
            let source = event.source_script.as_str();
            let index = event.command_index;
            let target = event.target_script.as_deref();
            if event.kind == End && target.is_none() {
                return !road_end(source, index);
            }
            !matches!(
                (source, index, event.kind, target),
                (ROAD | ORIGINAL, 1 | 3 | 8, Continue, None)
                    | (ROAD | ORIGINAL, 1 | 3, Jump, Some(END))
                    | (ROAD | ORIGINAL, 8, Jump, Some(CLOSE))
                    | (ROAD, 1, Jump, Some(ORIGINAL))
                    | (ROAD, 3, Jump, Some(AFTER))
                    | (ROAD, 4, Jump, Some("MnN2SouthPushBack"))
                    | (AFTER, 0, Call, Some("MnN2SouthMankatoEntry"))
                    | (AFTER, 1, Jump, Some(ORIGINAL))
            )
        });
    }
}

fn road_end(source: &str, index: usize) -> bool {
    matches!(
        (source, index),
        (ROAD | ORIGINAL, 11) | (CLOSE, 1) | (END, 0)
    )
}
