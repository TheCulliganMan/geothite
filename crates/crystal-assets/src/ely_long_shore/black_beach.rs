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

// Metatile x, y, original block, replacement. The beach wraps around the
// grass saddle and mushroom cache. The outcrop at the tip faces the lake
// across the eastern connection, with a walkable shelf just below it.
const COVE: &[(u16, u16, u16, u16)] = &[
    (24, 6, 0xdd, 0x01),
    (23, 7, 0xbd, 0x01),
    (24, 7, 0x02, 0x01),
    (25, 7, 0xdd, 0x01),
    (26, 7, 0x95, 0x01),
    (23, 8, 0x9d, 0x01),
    (24, 8, 0x02, 0x01),
    (25, 8, 0xa8, 0x45),
    (26, 8, 0xde, 0x01),
    (27, 8, 0x96, 0x01),
    (28, 8, 0xbe, 0x01),
    (23, 9, 0xe7, 0x01),
    (24, 9, 0xe6, 0x01),
    (25, 9, 0xe5, 0x01),
    (28, 9, 0x02, 0x01),
    (29, 9, 0x02, 0x01),
    (30, 9, 0x96, 0x01),
    (31, 9, 0xe4, 0x0a),
    (28, 10, 0xe6, 0x01),
    (29, 10, 0x02, 0x01),
    (30, 10, 0xaf, 0x01),
    (31, 10, 0xdd, 0x01),
    (27, 11, 0xdf, 0x01),
    (28, 11, 0xde, 0x01),
    (29, 11, 0xdc, 0x01),
    (27, 12, 0xdd, 0x01),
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
        || room.blocks[index(26, 9)] != 0xeb
        || room.blocks[index(27, 9)] != 0x03
        || room.blocks[index(27, 10)] != 0xbf
        || room.scripts.contains_key(SIGN)
        || room.scripts.contains_key(TEXT)
    {
        return Ok(());
    }

    // Open only the original bank and join the dry trail through it. No
    // water is filled, including the Surf lane around the eastern tip.
    let mut beach = room.clone();
    for &(x, y, before, after) in COVE {
        let i = index(x, y);
        if room.blocks[i] != before
            || room
                .script_block_changes
                .iter()
                .any(|c| (c.x / 2, c.y / 2) == (x, y))
        {
            return Ok(());
        }
        beach.blocks[i] = after;
        let old_surface = match before {
            0x02 | 0xe5..=0xe7 => "FLOOR",
            _ => "WALL",
        };
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let tile = [2 * x + dx, 2 * y + dy];
            let surface = if tile == BOARD || after == 0x0a {
                "WALL"
            } else {
                "FLOOR"
            };
            if occupied(room, tile)
                || kind(data, room, tile) != Some(old_surface)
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
