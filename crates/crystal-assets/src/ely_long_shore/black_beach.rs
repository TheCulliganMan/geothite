//! Silver Bay's Black Beach, on the north side of the Split Rock spur.

use super::{arrowhead::publish, kind, occupied};
use crate::GameDataSet;
use crate::runtime_script_authoring::{command, put, refresh_event_section, text};
use anyhow::Result;
use crystal_core::map::BackgroundEvent;

const MAP: &str = "MnR11C00R01";
const SIGN: &str = "MnR11BlackBeachSign";
const TEXT: &str = "MnR11BlackBeachSignText";
const BOARD: [u16; 2] = [50, 16];

// Metatile x, y, original block, new block. Leave the eastern rock and the
// grass saddle in place so the beach has just one approach from the spur.
const COVE: [(u16, u16, u16, u16); 5] = [
    (25, 7, 0xdd, 0x01),
    (26, 7, 0x95, 0x01),
    (25, 8, 0xa8, 0x45),
    (26, 8, 0xde, 0x01),
    (27, 8, 0x96, 0x01),
];

pub(super) fn open(data: &mut GameDataSet) -> Result<()> {
    let Some(room) = data.maps.get(MAP) else {
        return Ok(());
    };
    let index = |x: u16, y: u16| usize::from(y * 32 + x);
    if room.attributes.tileset_name != "mn_north_shore"
        || (room.attributes.width, room.attributes.height) != (32, 24)
        || room.blocks.len() != 32 * 24
        || room.blocks[index(27, 7)] != 0x58
        || room.blocks[index(28, 8)] != 0xbe
        || room.scripts.contains_key(SIGN)
        || room.scripts.contains_key(TEXT)
    {
        return Ok(());
    }

    // Only open the original solid bank. Skip the whole cove if another
    // pack has already used a block, event or script-controlled tile here.
    let mut beach = room.clone();
    for (x, y, before, after) in COVE {
        let i = index(x, y);
        if room.blocks[i] != before
            || room.script_block_changes.iter().any(|c| (c.x / 2, c.y / 2) == (x, y))
        {
            return Ok(());
        }
        beach.blocks[i] = after;
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let tile = [2 * x + dx, 2 * y + dy];
            let surface = if tile == BOARD { "WALL" } else { "FLOOR" };
            if occupied(room, tile)
                || kind(data, room, tile) != Some("WALL")
                || kind(data, &beach, tile) != Some(surface)
            {
                return Ok(());
            }
        }
    }

    text(
        &mut beach,
        TEXT,
        &[
            "BLACK BEACH",
            "SILVER BAY",
            "Look closely at",
            "the banded stones.",
            "If one blinks,",
            "blink back!",
        ],
    );
    put(&mut beach, SIGN, vec![command("jumptext", &[TEXT])])?;
    beach.events.bg_events.push(BackgroundEvent {
        x: BOARD[0],
        y: BOARD[1],
        event_type: "BGEVENT_READ".into(),
        script: SIGN.into(),
    });
    refresh_event_section(&mut beach);
    publish(data, &beach)
}
