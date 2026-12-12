//! Puzzle-controlled floors. Each moving quadrant takes its permission and
//! its four glyphs together from the room's native tile bank.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command;
use crate::northstar_gym_art::Sheet;
use crate::{CompiledGamePack, MapModule};

fn variant(
    pack: &mut CompiledGamePack,
    room: &MapModule,
    sources: [(usize, usize); 4],
) -> Result<u16> {
    let bank = &room.attributes.tileset_name;
    let path = format!("data/tilesets/{bank}_metatiles.bin");
    let mut layout = pack.runtime_files[&path].clone();
    let sheet = Sheet::resume(pack, bank, &layout)?;
    let collision = &mut pack
        .data
        .tilesets
        .get_mut(bank)
        .context("Gym bank")?
        .collision;
    let index = u8::try_from(layout.len() / 16)?;
    let mut block = [0; 16];
    let mut footing = Vec::new();
    for (q, (source, part)) in sources.into_iter().enumerate() {
        let role = &collision[&format!("{source:02x}")][part];
        footing.push(role.clone());
        let offset = |slot: usize| slot / 2 * 8 + slot % 2 * 2;
        for row in [0, 4] {
            let from = source * 16 + offset(part) + row;
            let to = offset(q) + row;
            block[to..to + 2].copy_from_slice(&layout[from..from + 2]);
        }
    }
    ensure!(collision.insert(format!("{index:02x}"), footing).is_none());
    layout.extend(block);
    sheet.write(pack, room, layout)?;
    Ok(u16::from(index))
}

fn change(x: u16, y: u16, block: u16) -> Value {
    command(
        "changeblock",
        &[&x.to_string(), &y.to_string(), &block.to_string()],
    )
}

// These passages only open. Badge holders from older editions still have
// a way through when the new puzzle events are absent.
fn passage(room: &mut MapModule, slot: usize, switches: &[(u16, u16, u16, u16)]) -> Result<()> {
    let label = format!("{}PuzzlePassage", room.id);
    let open = format!("{label}Open");
    let mut shut = vec![
        command("checkevent", &[&format!("EVENT_MN_GYM_{slot}_COURT_OPEN")]),
        command("iftrue", &[&open]),
    ];
    let mut cleared = Vec::new();
    for &(x, y, closed, opened) in switches {
        let index = usize::from(y / 2 * room.attributes.width + x / 2);
        room.blocks[index] = closed;
        shut.push(change(x, y, closed));
        cleared.push(change(x, y, opened));
    }
    shut.push(command("end", &[]));
    cleared.push(command("end", &[]));
    let refresh = room
        .scripts
        .get_mut(&format!("{}RefreshGates", room.id))
        .and_then(Value::as_array_mut)
        .context("floor refresh")?;
    ensure!(refresh.last() == Some(&command("end", &[])));
    refresh.insert(refresh.len() - 1, command("scall", &[&label]));
    ensure!(room.scripts.insert(label, Value::Array(shut)).is_none());
    ensure!(room.scripts.insert(open, Value::Array(cleared)).is_none());
    Ok(())
}

pub(super) fn install(
    pack: &mut CompiledGamePack,
    room: &mut MapModule,
    slot: usize,
) -> Result<()> {
    match slot {
        // Drop the rail in front of the track to form a return lane.
        1 => passage(room, slot, &[(8, 6, 16, 19), (8, 8, 17, 1)]),
        6 => {
            // Keep the center channel deep until the cross-shore signal is
            // returned. Close the shallow neck behind the west buoy too.
            let west = variant(pack, room, [(34, 0), (37, 0), (34, 2), (34, 3)])?;
            let channel = variant(pack, room, [(37, 0), (34, 0), (35, 2), (35, 3)])?;
            passage(
                room,
                slot,
                &[
                    (4, 2, 23, 19),
                    (4, 6, west, 34),
                    (6, 6, channel, 35),
                    (8, 6, channel, 36),
                ],
            )
        }
        8 => {
            // Keep Livra's last approach square dry even after the west
            // return becomes a chute. The other three corners are unaltered.
            let landing = variant(pack, room, [(8, 0), (8, 1), (8, 2), (1, 3)])?;
            let victory = room
                .scripts
                .get_mut("MnDuluthGymV2Gate1Open")
                .and_then(Value::as_array_mut)
                .context("harbor return")?;
            ensure!(victory.get(1) == Some(&change(2, 10, 8)));
            victory[1] = change(2, 10, landing);
            // The final amber stop only rises when Tordel's court opens.
            passage(room, slot, &[(6, 8, 4, 8)])
        }
        _ => Ok(()),
    }
}
