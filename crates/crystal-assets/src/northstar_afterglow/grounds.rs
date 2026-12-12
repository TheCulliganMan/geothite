//! The walkable Fair. Each character in the plan is a two-by-two collision
//! tile block. Keep the inherited features legible in the plan and verify them
//! before changing any streets, so the streets cannot erase a door or counter.
use anyhow::{Result, bail, ensure};
use crystal_core::map::BackgroundEvent;

use super::add;
use crate::authored_town_geometry::{kind, reachable};
use crate::grand_marais_modpack::authoring::{command, refresh_event_section};
use crate::{CompiledGamePack, MapModule, northstar_cave_encounters};

const PLAN: &str = include_str!("../../../../planning/minnesota/zones/afterglow-fairgrounds.txt");
const GATE: [u16; 2] = [95, 64];
const WIDTH: usize = 48;
const HEIGHT: usize = 36;

// Star Garden and Lemonade Lookout occupy former pine beds. Their street
// furniture must never take away a walkable position from an imported save.
const SIGNS: [([u16; 2], &str); 2] = [([4, 10], "MnGlowGarden"), ([90, 10], "MnGlowLookout")];
const FINDS: [([u16; 2], &str, &str); 2] = [
    ([14, 4], "MN_FAIR_STAR_WISH", "STAR_PIECE"),
    ([92, 6], "MN_FAIR_LEMONADE_COOLER", "LEMONADE"),
];

fn block(mark: u8, old: u16) -> Result<u16> {
    let value = match mark {
        b'r' => 0x8e, // roast brick
        b'd' => 0x8f, // dairy diamonds
        b'h' => 0x90, // hay barn planks
        b'm' => 0x91, // midway checks
        b'c' => 0x92, // courtyard stone
        b'*' => 0x93, // North Star
        b'^' => 0x94,
        b'>' => 0x95,
        b'v' => 0x96,
        b'<' => 0x97,
        b's' => 0x98, // sand
        b'f' => 0x99, // flower beds
        b'!' => 0x45,
        b'=' => 0x71,
        b'p' => 0x85,
        b'b' => 0x86,
        b'w' => 0x87,
        b'#' if old == 5 => old,
        b'.' if old == 1 => old,
        b',' if old == 2 => old,
        b'~' if old == 3 => old,
        b'"' if old == 4 => old,
        b'D' if matches!(old, 0x16 | 0x28) => old,
        b'@' if matches!(old, 0x18..=0x1f | 0x22 | 0x23 | 0x29 | 0x40 | 0x42 | 0x88..=0x8d) => old,
        b'_' if matches!(old, 0x41 | 0x49) => old,
        b'|' if matches!(old, 0x44 | 0x46 | 0x48 | 0x4a) => old,
        b'[' if old == 0x80 => old,
        b']' if old == 0x81 => old,
        b'-' if old == 0x82 => old,
        _ => bail!(
            "unexpected Fair plan mark {} over {old:02x}",
            char::from(mark)
        ),
    };
    ensure!(
        old == value || old == 5 || (matches!(old, 1 | 2) && value >= 0x8e),
        "Fair layout would replace an existing feature"
    );
    Ok(value)
}

fn lay_out(room: &mut MapModule) -> Result<()> {
    ensure!(
        room.attributes.tileset_name == "mn_state_fair_native"
            && usize::from(room.attributes.width) == WIDTH
            && usize::from(room.attributes.height) == HEIGHT
            && room.blocks.len() == WIDTH * HEIGHT
            && PLAN.lines().count() == HEIGHT,
        "State Fair plan dimensions or tileset changed"
    );
    for (y, row) in PLAN.lines().enumerate() {
        ensure!(row.len() == WIDTH, "Fair plan width at row {y}");
        for (x, mark) in row.bytes().enumerate() {
            let cell = &mut room.blocks[y * WIDTH + x];
            let new = block(mark, *cell)?;
            if x == 0 || x == WIDTH - 1 || y == 0 || y == HEIGHT - 1 {
                ensure!(new == *cell, "the Route 5 boundary must stay intact");
            }
            *cell = new;
        }
    }
    Ok(())
}

pub(super) fn install(pack: &mut CompiledGamePack, room: &mut MapModule) -> Result<()> {
    let before = reachable(pack, room, GATE, false)?;
    lay_out(room)?;
    let after = reachable(pack, room, GATE, false)?;
    ensure!(before.is_subset(&after), "lost a Fair approach");
    ensure!(after.len() >= before.len() + 150, "missing garden paths");
    // Check every newly opened quarter, including the gaps behind the benches.
    let parent = &pack.data.maps[&room.id];
    for (i, &old) in parent.blocks.iter().enumerate() {
        if old != 5 || room.blocks[i] == old {
            continue;
        }
        let x = 2 * (i % WIDTH) as u16;
        let y = 2 * (i / WIDTH) as u16;
        for tile in [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]] {
            ensure!(
                kind(pack, room, tile)? == "WALL" || after.contains(&tile),
                "unreachable clearing at {tile:?}"
            );
        }
    }
    for (tile, label) in SIGNS {
        add(
            room,
            label,
            vec![command("jumptext", &[&format!("{label}Text")])],
        )?;
        room.events.bg_events.push(BackgroundEvent {
            x: tile[0],
            y: tile[1],
            event_type: "BGEVENT_READ".into(),
            script: label.into(),
        });
    }
    for (tile, label, item) in FINDS {
        northstar_cave_encounters::add_hidden_item(pack, room, label, item, tile)?;
    }
    for [x, y] in SIGNS.map(|s| s.0).into_iter().chain(FINDS.map(|f| f.0)) {
        ensure!(
            kind(pack, room, [x, y])? == "WALL" && after.contains(&[x, y + 1]),
            "Fair sign or find at {x},{y} has no southern approach"
        );
    }
    room.script_field_pickups =
        crate::parse_script_field_pickups(&room.id, &room.scripts, &room.objects)?;
    refresh_event_section(room);
    Ok(())
}
