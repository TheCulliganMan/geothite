//! Field studies at the university, the old mill and the island landing.
mod garden;
mod lake;
mod mill;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{choice, dialogue, put};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule, northstar_lair_authoring as events};

const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    garden::install(pack, pages)?;
    mill::install(pack, pages)?;
    lake::install(pack, pages)
}

// Add the new landmarks only in unused woods. No existing road, save position,
// doorway, patch of encounter grass or part of a water crossing is replaced.
fn clearing(room: &mut MapModule, x: usize, y: usize, rows: &[&[u16]]) -> Result<()> {
    let width = usize::from(room.attributes.width);
    for (dy, row) in rows.iter().enumerate() {
        ensure!(x + row.len() < width, "clearing meets the map edge");
        let start = (y + dy) * width + x;
        let area = room
            .blocks
            .get_mut(start..start + row.len())
            .context("forest clearing")?;
        ensure!(
            area.iter().all(|b| *b == 5),
            "occupied {} clearing at {x},{}",
            room.id,
            y + dy
        );
        area.copy_from_slice(row);
    }
    Ok(())
}

fn answer(room: &mut MapModule, label: &str, text: &str) -> Result<()> {
    put(
        room,
        label,
        vec![
            c("writetext", &[text]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )
}

// The discovery survives a full Pack. Only successful delivery consumes the
// gift, so a repeat visit never has to replay the puzzle or its closing scene.
pub(super) fn gift(room: &mut MapModule, label: &str, item: &str, receipt: &str) -> Result<()> {
    let full = format!("{label}Full");
    put(
        room,
        label,
        vec![
            c("giveitem", &[item, "1"]),
            c("iffalse", &[&full]),
            c("setevent", &[receipt]),
            c("jumptext", &[&format!("{label}Text")]),
        ],
    )?;
    put(room, &full, vec![c("jumptext", &[&format!("{full}Text")])])
}

fn observation(room: &mut MapModule, label: &str, flag: &str) -> Result<()> {
    put(
        room,
        label,
        vec![
            c("setevent", &[flag]),
            c("jumptext", &[&format!("{label}Text")]),
        ],
    )
}

#[cfg(test)]
mod tests;
