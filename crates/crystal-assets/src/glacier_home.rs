//! Union Depot accepts a visit to Winona itself for the ride home.

use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::state::GameState;
use serde_json::json;

use crate::GameDataSet;
use crate::trainer_rematches::command as c;

const DEPOT: &str = "MnStPaulUnionDepot";
const TOWN: &str = "ENGINE_FLYPOINT_MN_WINONA";
const STATION: &str = "EVENT_MN_STATION_WINONA_VISITED";
const HOME: &str = "MnGlacierST_PAULHomeTicket";
const DONE: &str = "MnGlacierST_PAULHomeDone";
const RIDE: &str = "MnGlacierST_PAULRide4";

impl GameDataSet {
    /// Whether Union Depot accepts the player's town visit as a ticket to Winona.
    pub fn union_depot_accepts_town_visit(&self, state: &GameState) -> bool {
        self.map_scripts.contains_key(HOME) && state.flags.is_engine_flag_set(TOWN).unwrap_or(false)
    }

    pub(super) fn materialize_glacier_home(&mut self) -> Result<()> {
        let Some(room) = self.maps.get_mut(DEPOT) else {
            return Ok(());
        };
        // Only adapt the public service. Leave older shutdown checks and
        // custom routes alone unless the menu and booking both match.
        let Some(ride) = room.scripts.get(RIDE).and_then(|s| s.as_array()) else {
            return Ok(());
        };
        let visit = c("checkevent", &[STATION]);
        if !self.fly_destinations.contains_key(TOWN)
            || room.scripts.contains_key(HOME)
            || room.scripts.contains_key(DONE)
            || !ride.starts_with(&[visit.clone(), c("iffalse", &["MnGlacierST_PAULUnknown"])])
            || !ride.iter().any(|row| {
                row["command"] == "warpfacing" && row["args"][0] == "MN_WINONA_STATION"
            })
        {
            return Ok(());
        }

        // The first three stops produce eight possible menus before the
        // conductor checks the final destination, Winona.
        let mut changes = BTreeMap::new();
        for mask in 0..8 {
            let label = format!("MnGlacierST_PAULChoose3_{mask}");
            let mut choice = json!([
                visit,
                c("iftrue", &[&format!("MnGlacierST_PAULMenu{}", mask + 8)]),
                c("sjump", &[&format!("MnGlacierST_PAULMenu{mask}")]),
            ]);
            if room.scripts.get(&label) != Some(&choice) {
                return Ok(());
            }
            choice[0] = c("scall", &[HOME]);
            changes.insert(label, choice);
        }
        // Keep every existing continuation at its original command index.
        // The outdoor NEWMAP callback records the town even before learning
        // Fly. Only arrival in the hall should set the station visit event.
        let mut booking = room.scripts[RIDE].clone();
        booking[0] = c("scall", &[HOME]);
        changes.insert(RIDE.to_owned(), booking);
        changes.insert(
            HOME.to_owned(),
            json!([
                visit,
                c("iftrue", &[DONE]),
                c("checkflag", &[TOWN]),
                c("end", &[]),
            ]),
        );
        changes.insert(DONE.to_owned(), json!([c("end", &[])]));
        // Keep the existing resolved menu branches and boarding commands.
        // Only the nine calls at index zero and their subroutine are new.
        let flags = crate::parse_script_flag_commands(DEPOT, &changes)?;
        let controls = crate::parse_script_control_commands(DEPOT, &changes)?;
        room.script_flag_commands
            .retain(|cmd| !changes.contains_key(&cmd.source_script));
        room.script_flag_commands.extend(flags);
        room.script_control_commands.extend(controls.into_iter().filter(|cmd| {
            cmd.command_index == 0 || cmd.source_script == HOME
        }));
        self.map_scripts.extend(changes.clone());
        room.scripts.extend(changes);
        Ok(())
    }
}
