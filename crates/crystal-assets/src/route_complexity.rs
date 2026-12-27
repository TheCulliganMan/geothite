//! Crystal-inspired path rhythm while preserving existing encounter placement:
//! a northward ridge bend (R1), farm windbreak loop (R2), and planted river
//! promenade (R4). The exact original encounter rays stay untouched.
use crate::runtime_script_authoring::text;
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

struct Patch(
    &'static str,
    (u16, u16),
    (u16, u16),
    &'static str,
    &'static str,
);
// All coordinates are native metatiles. Original/donor collision signatures
// are the actual 2603 sampled quadrants, not guessed block numbers.
const PATCHES: &[Patch] = &[
    Patch("MnR01C00R00", (6, 8), (9, 10), "WWWW", "FFFF"),
    Patch("MnR01C00R00", (6, 9), (9, 10), "WWWW", "FFFF"),
    Patch("MnR01C00R00", (3, 12), (1, 0), "FFFF", "WWWW"),
    Patch("MnR01C00R00", (4, 6), (1, 0), "FFFF", "WWWW"),
    Patch("MnR01C00R00", (4, 7), (1, 0), "FFFF", "WWWW"),
    Patch("MnR01C00R00", (4, 8), (1, 0), "GGGG", "WWWW"),
    Patch("MnR01C00R00", (3, 5), (9, 10), "FFFF", "FFFF"),
    Patch("MnR01C00R00", (4, 5), (9, 10), "FFFF", "FFFF"),
    Patch("MnR01C00R00", (5, 5), (9, 10), "FFFF", "FFFF"),
    Patch("MnR01C00R00", (6, 5), (9, 10), "FFFF", "FFFF"),
    Patch("MnR02C00R00", (21, 17), (24, 17), "WWWW", "FFFF"),
    Patch("MnR02C00R00", (21, 18), (24, 17), "WWWW", "FFFF"),
    Patch("MnR02C00R00", (21, 19), (24, 17), "WWWW", "FFFF"),
    Patch("MnR02C00R00", (22, 17), (24, 17), "FWFW", "FFFF"),
    Patch("MnR02C00R00", (22, 18), (24, 17), "FWFW", "FFFF"),
    Patch("MnR02C00R00", (22, 19), (24, 17), "FWFW", "FFFF"),
    Patch("MnR02C00R00", (23, 19), (24, 17), "GGGG", "FFFF"),
    Patch("MnR02C00R00", (23, 13), (18, 0), "GGGG", "WWWW"),
    Patch("MnR02C00R00", (23, 14), (18, 0), "FFFF", "WWWW"),
    Patch("MnR02C00R00", (23, 15), (18, 0), "FFFF", "WWWW"),
    Patch("MnR02C00R00", (23, 16), (18, 0), "FFFF", "WWWW"),
    Patch("MnR02C00R00", (23, 17), (18, 0), "FFWF", "WWWW"),
    Patch("MnR02C00R00", (23, 18), (18, 0), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (2, 9), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (2, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (3, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (5, 8), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (6, 8), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (6, 7), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (22, 9), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (22, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (21, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (23, 7), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (23, 8), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (22, 7), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (25, 9), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (25, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (24, 10), (8, 3), "FFFF", "WWWW"),
    Patch("MnR04C00R00", (2, 8), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (3, 8), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (4, 8), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (20, 10), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (20, 11), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (21, 11), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (22, 11), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (23, 11), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (23, 10), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (24, 8), (23, 9), "FFFF", "FFFF"),
    Patch("MnR04C00R00", (25, 8), (23, 9), "FFFF", "FFFF"),
];
const SIGNS: &[(&str, &str, &[&str])] = &[
    (
        "MnR01C00R00",
        "MN_R01_SIGN_04Text",
        &[
            "ROCHESTER: WEST",
            "CLINIC IN TOWN",
            "East trail bends north around the bluff.",
        ],
    ),
    (
        "MnR02C00R00",
        "MN_R02_BANK_BOARDText",
        &[
            "NURSERY BANK",
            "Jump west only.",
            "East: take the windbreak lane past the shed.",
        ],
    ),
    (
        "MnR04C00R00",
        "MN_R04_WEST_SIGNText",
        &[
            "MINNEAPOLIS WEST",
            "ST PAUL: EAST",
            "Follow the garden walk to the bridge.",
        ],
    ),
    (
        "MnR04C00R00",
        "MN_R04_EAST_SIGNText",
        &[
            "ST PAUL EAST",
            "MINNEAPOLIS: WEST",
            "Follow the garden walk to the bridge.",
        ],
    ),
];
fn index(m: &MapModule, (x, y): (u16, u16)) -> Result<usize> {
    ensure!(
        x < m.attributes.width && y < m.attributes.height,
        "route complexion outside {}",
        m.id
    );
    Ok(usize::from(y) * usize::from(m.attributes.width) + usize::from(x))
}
fn signature(data: &GameDataSet, m: &MapModule, block: u16) -> Result<String> {
    let cells = data
        .tilesets
        .get(&m.attributes.tileset_name)
        .context("route bank")?
        .collision
        .get(&format!("{block:02x}"))
        .context("route collision")?;
    cells
        .iter()
        .map(|v| match v.as_str() {
            "FLOOR" => Ok('F'),
            "WALL" => Ok('W'),
            "TALL_GRASS" => Ok('G'),
            _ => anyhow::bail!("not a plain route terrain block: {v}"),
        })
        .collect()
}
fn free(m: &MapModule, x: u16, y: u16) -> bool {
    !m.objects.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.warps.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.bg_events.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.coord_events.iter().any(|o| (o.x, o.y) == (x, y))
}
impl GameDataSet {
    pub fn materialize_route_complexity(&mut self) -> Result<()> {
        let ids: BTreeSet<_> = PATCHES.iter().map(|p| p.0).collect();
        for id in ids {
            let mut m = self.maps.get(id).context("route complexity map")?.clone();
            let old = m.clone();
            for &Patch(_, at, donor, expect, new_type) in PATCHES.iter().filter(|p| p.0 == id) {
                let i = index(&old, at)?;
                let src = old.blocks[index(&old, donor)?];
                ensure!(
                    signature(self, &old, src)? == new_type,
                    "{id} donor {donor:?} collision changed"
                );
                ensure!(
                    signature(self, &old, old.blocks[i])? == expect,
                    "{id} original {at:?} collision changed"
                );
                for dx in 0..2 {
                    for dy in 0..2 {
                        ensure!(
                            free(&old, 2 * at.0 + dx, 2 * at.1 + dy),
                            "{id} protected event at {at:?}"
                        );
                    }
                }
                m.blocks[i] = src;
            }
            for &(_, label, lines) in SIGNS.iter().filter(|s| s.0 == id) {
                ensure!(
                    m.scripts.contains_key(label),
                    "missing route guidance {label}"
                );
                text(&mut m, label, lines);
            }
            // Actors, warps, callbacks and event indices remain byte-for-byte
            // identical to their native original; only the reviewed blocks and
            // four existing guidance texts change.
            let bytes = m
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(
                m.attributes.blocks_label.clone().context("route blocks")?,
                encode_base64_bytes(&bytes),
            );
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                id,
                m.attributes
                    .map_scripts_label
                    .as_deref()
                    .context("route scripts")?,
                m.attributes
                    .map_events_label
                    .as_deref()
                    .context("route events")?,
                &m,
            )?;
            self.maps.remove(id);
            let mut rebuilt = self.assemble_map_module_from_compiled_payloads(id)?;
            rebuilt.blocks = m.blocks;
            rebuilt.attributes = m.attributes;
            self.maps.insert(id.to_owned(), rebuilt);
        }
        Ok(())
    }

    /// Existing 2603 Continue states may stand on a newly planted bed. Do not
    /// move legal positions or touch battles/story flags. Prefer the previous
    /// side of the obstacle based on facing, then the nearest free floor.
    pub fn restore_route_complexity_position(&self, state: &mut crystal_core::state::GameState) {
        use crystal_core::{
            state::{BattleMemory, OverworldMemory},
            world::map::{Direction, TilePosition},
        };
        if !matches!(state.battle, BattleMemory::Inactive)
            || state.script_runtime.text_window_open
            || !state.script_runtime.call_stack.is_empty()
        {
            return;
        }
        let OverworldMemory::Active {
            map_name,
            tile,
            facing,
            ..
        } = &mut state.overworld
        else {
            return;
        };
        let Some(m) = self.maps.get(map_name) else {
            return;
        };
        let changed = PATCHES.iter().any(|p| {
            p.0 == map_name
                && p.4 == "WWWW"
                && i16::try_from(2 * (p.1).0).is_ok_and(|x| (x..=x + 1).contains(&tile.x))
                && i16::try_from(2 * (p.1).1).is_ok_and(|y| (y..=y + 1).contains(&tile.y))
        });
        if !changed {
            return;
        }
        let behind = match facing {
            Direction::Up => (0, 1),
            Direction::Down => (0, -1),
            Direction::Left => (1, 0),
            Direction::Right => (-1, 0),
        };
        let origin = *tile;
        for distance in 1i16..=6 {
            let mut candidates = Vec::new();
            for dx in -distance..=distance {
                let rem = distance - dx.abs();
                candidates.push((dx, rem));
                if rem != 0 {
                    candidates.push((dx, -rem));
                }
            }
            candidates.sort_by_key(|&(dx, dy)| -(dx * behind.0 + dy * behind.1));
            for (dx, dy) in candidates {
                let q = TilePosition::new(origin.x + dx, origin.y + dy);
                let Some((x, y)) = u16::try_from(q.x).ok().zip(u16::try_from(q.y).ok()) else {
                    continue;
                };
                let Ok(i) = index(m, (x / 2, y / 2)) else {
                    continue;
                };
                let Ok(sig) = signature(self, m, m.blocks[i]) else {
                    continue;
                };
                if sig.as_bytes().get(usize::from(2 * (y % 2) + x % 2)) != Some(&b'F')
                    || !free(m, x, y)
                {
                    continue;
                }
                if state
                    .map_object_overrides
                    .get(map_name)
                    .is_some_and(|memory| {
                        memory
                            .object_structs
                            .structs
                            .iter()
                            .any(|s| s.live_tile == q || s.last_tile == Some(q))
                    })
                {
                    continue;
                }
                *tile = q;
                return;
            }
        }
    }
}
