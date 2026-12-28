//! Gate 5 admission is attached to the actual native warp, not to an
//! optional approach square that a player can miss or bypass after Continue.
use anyhow::{Context, Result, ensure};
use crystal_core::state::GameState;
use crystal_core::world::session::{CoordEventTrigger, WarpTrigger};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::GameDataSet;
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::command as c;

const CITY: &str = "MnStPaul";
const FAIR: &str = "MN_STATE_FAIRGROUNDS";
pub(crate) const PAID: &str = "EVENT_MN_FAIR_ADMISSION_PAID";
const EAST: &str = "MnFairAdmissionEast";
const WEST: &str = "MnFairAdmissionWest";

fn text(lines: &[&str]) -> Result<Value> {
    compile(&lines.chunks(2).map(|p| AuthoredDialoguePage {
        lines: p.iter().map(|v| (*v).to_string()).collect(),
    }).collect::<Vec<_>>())
}

fn programs() -> Result<BTreeMap<String, Value>> {
    let mut scripts = BTreeMap::new();
    for (label, lines) in [
        ("MnFairAdmissionOfferText", &["STATE FAIR GATE 5", "Admission: 100", "POKEDOLLARS.", "Reusable ticket.", "Buy a ticket?"][..]),
        ("MnFairAdmissionPaidText", &["Ticket purchased!", "100 POKEDOLLARS", "received. Keep it", "for future visits."][..]),
        ("MnFairAdmissionPoorText", &["You need 100", "POKEDOLLARS.", "Return when you", "have enough."][..]),
        ("MnFairAdmissionNoText", &["No problem.", "See you another", "time!"][..]),
    ] { scripts.insert(label.into(), text(lines).with_context(|| format!("Fair admission text {label}"))?); }
    for (label, x) in [(WEST, "92"), (EAST, "93")] {
        let pass = format!("{label}Pass");
        scripts.insert(label.into(), Value::Array(vec![
            c("checkevent", &[PAID]), c("iftrue", &[&pass]),
            c("opentext", &[]), c("writetext", &["MnFairAdmissionOfferText"]),
            c("yesorno", &[]), c("iffalse", &["MnFairAdmissionNo"]),
            c("checkmoney", &["YOUR_MONEY", "100"]),
            c("ifequal", &["HAVE_LESS", "MnFairAdmissionPoor"]),
            c("takemoney", &["YOUR_MONEY", "100"]), c("setevent", &[PAID]),
            c("writetext", &["MnFairAdmissionPaidText"]), c("waitbutton", &[]),
            c("closetext", &[]), c("sjump", &[&pass]),
        ]));
        scripts.insert(pass, Value::Array(vec![c("warp", &[FAIR, x, "69"]), c("end", &[])]));
    }
    for (label, line) in [("MnFairAdmissionNo", "MnFairAdmissionNoText"), ("MnFairAdmissionPoor", "MnFairAdmissionPoorText")] {
        scripts.insert(label.into(), Value::Array(vec![
            c("writetext", &[line]), c("waitbutton", &[]), c("closetext", &[]),
            c("applymovement", &["PLAYER", "MnFairAdmissionStepBack"]), c("end", &[]),
        ]));
    }
    scripts.insert("MnFairAdmissionStepBack".into(), Value::Array(vec![c("step", &["DOWN"]), c("step_end", &[])]));
    Ok(scripts)
}

impl GameDataSet {
    /// Opt in only for the open-roads Gate 5 edition. Old woodland editions
    /// lack this entrance; no unrelated gate or authored story is altered.
    pub fn materialize_fair_admission(&mut self) -> Result<()> {
        if self.fair_gate_landing().is_none() { return Ok(()); }
        let mut room = self.maps[CITY].clone();
        if room.scripts.contains_key(WEST) { return Ok(()); }
        for (index, x, target) in [(80, 28, 8), (82, 29, 10)] {
            ensure!(room.events.warps.get(index).is_some_and(|w| w.x == x && w.y == 1 && w.target_map == FAIR && w.target_warp_id == target), "Fair admission lane changed");
        }
        let changes = programs()?;
        ensure!(changes.keys().all(|k| !room.scripts.contains_key(k) && !self.map_scripts.contains_key(k)), "Fair admission label already occupied");
        let constants = &mut self.story_event_script_constants;
        if !constants.global.contains_key(PAID) {
            let last = constants.global.iter().chain(constants.maps.values().flatten())
                .filter(|(k, _)| k.starts_with("EVENT_"))
                .map(|(_, &value)| value).max().context("Fair admission event capacity")?;
            let next = last.checked_add(1).context("Fair admission event capacity")?;
            ensure!(u16::try_from(next).is_ok(), "Fair admission event capacity");
            constants.global.insert(PAID.into(), next);
        }
        for (key, value) in &changes { room.scripts.insert(key.clone(), value.clone()); }
        macro_rules! add { ($field:ident, $parser:ident) => { room.$field.extend(crate::$parser(CITY, &changes)?); }; }
        room.script_control_commands.extend(crate::parse_script_control_commands(CITY, &room.scripts)?.into_iter().filter(|r| changes.contains_key(&r.source_script)));
        add!(script_economy_commands, parse_script_economy_commands);
        add!(script_flag_commands, parse_script_flag_commands);
        add!(script_text_commands, parse_script_text_commands);
        add!(script_runtime_commands, parse_script_runtime_commands);
        room.script_map_commands.extend(crate::parse_script_map_commands(CITY, &changes, &self.map_name_by_constant_from_attributes()?)?);
        let objects = crate::parse_script_object_commands(CITY, &changes)?;
        room.script_movements.extend(crate::parse_script_movements(CITY, &room.scripts, &objects)?);
        room.script_object_commands.extend(objects);
        room.script_text_bodies.extend(crate::parse_script_text_bodies(CITY, &changes)?);
        let a = &room.attributes;
        crate::insert_compiled_map_split_payloads(&mut self.map_scripts, &mut self.npcs, CITY,
            a.map_scripts_label.as_deref().context("Fair gate scripts")?,
            a.map_events_label.as_deref().context("Fair gate events")?, &room)?;
        self.maps.insert(CITY.into(), room);
        Ok(())
    }

    /// Intercept just the two checked outdoor entry warp events before the
    /// movement engine performs their transition. The receipt is save-backed.
    pub(crate) fn fair_admission_prompt(&self, state: &GameState, trigger: &WarpTrigger) -> Result<Option<CoordEventTrigger>> {
        if trigger.map_name != CITY || trigger.warp.target_map != FAIR ||
            !self.maps.get(CITY).is_some_and(|m| m.scripts.contains_key(WEST)) ||
            state.flags.is_event_flag_set(PAID)? { return Ok(None); }
        let label = match (trigger.warp.x, trigger.warp.y, trigger.warp.target_warp_id) {
            (28, 1, 8) => WEST,
            (29, 1, 10) => EAST,
            _ => return Ok(None),
        };
        Ok(Some(CoordEventTrigger { map_name: CITY.into(), tile: trigger.tile, scene_id: "-1".into(), script_name: label.into() }))
    }

    /// Existing saves already inside the fair are honored. This is also safe
    /// on an internal recovery or scripted transfer; never debit an old save.
    pub(crate) fn honor_existing_fair_guest(&self, state: &mut GameState, map: &str) -> Result<()> {
        if crate::fair_recovery::inside(map) && self.maps.get(CITY).is_some_and(|m| m.scripts.contains_key(WEST)) {
            if !state.flags.is_event_flag_set(PAID)? { state.flags.set_event_flag(PAID, true)?; }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admission_dialogue_fits_native_pages_and_explains_price_and_reuse() -> Result<()> {
        let scripts = programs()?;
        for label in ["MnFairAdmissionOfferText", "MnFairAdmissionPaidText", "MnFairAdmissionPoorText", "MnFairAdmissionNoText"] {
            let body = scripts[label].as_array().context("admission dialogue commands")?;
            assert_eq!(body.last().context("dialogue end")?["command"], "done");
        }
        let offer = scripts["MnFairAdmissionOfferText"].to_string();
        assert!(offer.contains("Admission: 100") && offer.contains("Reusable ticket.") && offer.contains("Buy a ticket?"));
        Ok(())
    }

    #[test]
    fn both_gates_check_funds_before_one_saved_receipt_and_keep_lane() -> Result<()> {
        let scripts = programs()?;
        for (label, x) in [(WEST, "92"), (EAST, "93")] {
            let rows = scripts[label].as_array().unwrap();
            let at = |command: &str| rows.iter().position(|v| v["command"] == command).unwrap();
            assert!(at("checkevent") < at("yesorno") && at("checkmoney") < at("takemoney") && at("takemoney") < at("setevent"));
            assert_eq!(rows[at("takemoney")], c("takemoney", &["YOUR_MONEY", "100"]));
            assert_eq!(rows[at("setevent")], c("setevent", &[PAID]));
            assert_eq!(scripts[&format!("{label}Pass")][0], c("warp", &[FAIR, x, "69"]));
        }
        Ok(())
    }
}
