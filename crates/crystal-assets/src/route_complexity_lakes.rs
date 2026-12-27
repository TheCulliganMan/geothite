//! Longer, readable shoreline and northwoods trail bends on the actual native
//! metatiles. No shoreline, water, door, seam, sight ray, event or actor moves.
//! The old mandatory encounters remain mandatory in both walking directions.
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::state::{GameState, OverworldMemory};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Close,
    Open,
    Paint,
}
struct Patch(&'static str, u16, u16, u16, u16, Kind);
const PATCHES: &[Patch] = &[
    Patch("MnR17C00R00", 16, 8, 0x3c, 0x4c, Kind::Close),
    Patch("MnR17C00R00", 18, 8, 0x3c, 0x67, Kind::Close),
    Patch("MnR17C00R00", 18, 9, 0x3c, 0x66, Kind::Close),
    Patch("MnR17C00R01", 9, 12, 0x3c, 0x68, Kind::Close),
    Patch("MnR17C00R01", 10, 12, 0x3c, 0x63, Kind::Close),
    Patch("MnR17C00R02", 15, 4, 0x01, 0x4b, Kind::Close),
    Patch("MnR17C00R02", 16, 4, 0x01, 0x47, Kind::Close),
    Patch("MnR17C00R02", 17, 4, 0x01, 0x4c, Kind::Close),
    Patch("MnR17C00R02", 19, 4, 0x01, 0x46, Kind::Close),
    Patch("MnR17C00R02", 20, 4, 0x37, 0x4b, Kind::Close),
    Patch("MnR17C00R01", 7, 14, 0x68, 0x3c, Kind::Open),
    Patch("MnR17C00R01", 8, 14, 0x5f, 0x3c, Kind::Open),
    Patch("MnR18C00R00", 6, 1, 0x02, 0xc8, Kind::Close),
    Patch("MnR18C00R00", 6, 2, 0x03, 0xca, Kind::Close),
    Patch("MnR18C00R00", 6, 3, 0xc0, 0xce, Kind::Close),
    Patch("MnR18C00R00", 6, 4, 0x02, 0xcb, Kind::Close),
    Patch("MnR18C00R00", 6, 5, 0xc6, 0xcf, Kind::Close),
    Patch("MnR18C00R00", 6, 6, 0xc3, 0xc5, Kind::Close),
    Patch("MnR18C00R00", 6, 7, 0xc3, 0xc8, Kind::Close),
    Patch("MnR18C00R00", 6, 8, 0xc3, 0xca, Kind::Close),
    Patch("MnR18C00R00", 6, 9, 0xc6, 0xce, Kind::Close),
    Patch("MnR18C00R00", 7, 4, 0xc2, 0xc8, Kind::Close),
    Patch("MnR18C00R00", 7, 5, 0xc4, 0xca, Kind::Close),
    Patch("MnR18C00R00", 21, 5, 0xc4, 0xca, Kind::Close),
    Patch("MnR18C00R00", 21, 6, 0xc3, 0xce, Kind::Close),
    Patch("MnR18C00R00", 21, 7, 0xc4, 0xcb, Kind::Close),
    Patch("MnR18C00R00", 21, 8, 0xc3, 0xcf, Kind::Close),
    Patch("MnR18C00R00", 22, 6, 0xc6, 0xc5, Kind::Close),
    Patch("MnR18C00R00", 22, 7, 0xc6, 0xc8, Kind::Close),
    Patch("MnR18C00R00", 24, 2, 0x02, 0xca, Kind::Close),
    Patch("MnR18C00R00", 24, 3, 0xc1, 0xce, Kind::Close),
    Patch("MnR18C00R00", 24, 4, 0xc1, 0xcb, Kind::Close),
    Patch("MnR18C00R00", 24, 5, 0xc0, 0xcf, Kind::Close),
    Patch("MnR18C01R00", 2, 2, 0x02, 0xca, Kind::Close),
    Patch("MnR18C01R00", 2, 3, 0x02, 0xce, Kind::Close),
    Patch("MnR18C01R00", 2, 4, 0xc3, 0xcb, Kind::Close),
    Patch("MnR18C01R00", 2, 5, 0xc7, 0xcf, Kind::Close),
    Patch("MnR18C01R00", 2, 6, 0xc2, 0xc5, Kind::Close),
    Patch("MnR18C01R00", 2, 7, 0xc1, 0xc8, Kind::Close),
    Patch("MnR18C01R00", 3, 1, 0x02, 0xcb, Kind::Close),
    Patch("MnR18C01R00", 3, 2, 0x02, 0xcf, Kind::Close),
    Patch("MnR18C01R00", 1, 6, 0xc2, 0xce, Kind::Close),
    Patch("MnR18C00R00", 5, 6, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 5, 7, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 5, 8, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 5, 9, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 6, 10, 0xc6, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 7, 10, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 8, 10, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 9, 7, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 9, 8, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 10, 7, 0x04, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 10, 8, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 11, 7, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 12, 7, 0xc3, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 13, 6, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 15, 7, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 19, 3, 0xc6, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 19, 4, 0x02, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 24, 6, 0xc3, 0x01, Kind::Paint),
    Patch("MnR18C00R00", 31, 8, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C01R00", 0, 8, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C01R00", 1, 8, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C01R00", 2, 8, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C01R00", 4, 8, 0xc0, 0x01, Kind::Paint),
    Patch("MnR18C01R00", 6, 8, 0x02, 0x01, Kind::Paint),
];

fn collision_for<'a>(data: &'a GameDataSet, room: &MapModule, block: u16) -> Result<&'a [String]> {
    data.tilesets
        .get(&room.attributes.tileset_name)
        .and_then(|t| t.collision.get(&format!("{block:02x}")))
        .map(Vec::as_slice)
        .context("lake route native metatile collision")
}
fn at(data: &GameDataSet, room: &MapModule, x: u16, y: u16) -> Option<String> {
    if x >= room.attributes.width * 2 || y >= room.attributes.height * 2 {
        return None;
    }
    let b = room
        .blocks
        .get(usize::from(y / 2) * usize::from(room.attributes.width) + usize::from(x / 2))?;
    collision_for(data, room, *b)
        .ok()?
        .get(usize::from(y % 2 * 2 + x % 2))
        .cloned()
}
fn occupied(room: &MapModule, x: u16, y: u16) -> bool {
    room.objects.iter().any(|a| (a.x, a.y) == (x, y))
        || room.events.warps.iter().any(|a| (a.x, a.y) == (x, y))
        || room.events.bg_events.iter().any(|a| (a.x, a.y) == (x, y))
        || room
            .events
            .coord_events
            .iter()
            .any(|a| (a.x, a.y) == (x, y))
}
impl GameDataSet {
    /// Route 18's oak/pine shelterbelts weave the former straight shore road
    /// around the headland. Route 17's north trail and marsh portage run
    /// around natural groves, with actual existing paths retained at each end.
    pub fn materialize_route_complexity_lakes(&mut self) -> Result<()> {
        let maps = PATCHES.iter().map(|p| p.0).collect::<BTreeSet<_>>();
        for map in maps {
            let mut room = self.maps.get(map).with_context(|| map.to_owned())?.clone();
            let bank = match map {
                "MnR17C00R00" | "MnR17C00R01" => "mn_winter_border_pines",
                "MnR17C00R02" => "mn_winter_border_pines_south",
                "MnR18C00R00" | "MnR18C01R00" => "mn_r18_shore",
                _ => unreachable!("only explicit lake route patches"),
            };
            ensure!(
                room.attributes.tileset_name == bank,
                "lake route tileset changed: {map}"
            );
            for p in PATCHES.iter().filter(|p| p.0 == map) {
                let Patch(_, x, y, old, new, kind) = *p;
                ensure!(
                    x < room.attributes.width
                        && y < room.attributes.height
                        && (kind == Kind::Paint
                            || (x > 0
                                && y > 0
                                && x + 1 < room.attributes.width
                                && y + 1 < room.attributes.height)),
                    "lake route edge/seam protected {map}:{x},{y}"
                );
                let i = usize::from(y) * usize::from(room.attributes.width) + usize::from(x);
                if room.blocks[i] == new {
                    continue;
                }
                let installed = room.blocks[i];
                let before = collision_for(self, &room, installed)?;
                let expected = collision_for(self, &room, old)?;
                // Late Routes mints native trail variants from the installed
                // art on these four sites. The same geometry is the exact
                // preimage even when the allocated metatile ID is different.
                let late_trail_variant = matches!(
                    (map, x, y),
                    ("MnR17C00R00", 18, 8 | 9) | ("MnR17C00R01", 9, 12) | ("MnR17C00R02", 16, 4)
                ) && kind == Kind::Close
                    && before == expected;
                ensure!(
                    installed == old || late_trail_variant,
                    "lake route preimage {map}:{x},{y}: expected {old:02x} {expected:?}, installed {installed:02x} {before:?}"
                );
                let after = collision_for(self, &room, new)?;
                let land = |s: &String| matches!(s.as_str(), "FLOOR" | "TALL_GRASS");
                match kind {
                    Kind::Close => ensure!(
                        before.iter().all(land) && after.iter().all(|s| s == "WALL"),
                        "lake land-only grove"
                    ),
                    Kind::Open => ensure!(
                        before.iter().all(|s| s == "WALL") && after.iter().all(|s| s == "FLOOR"),
                        "lake portage opening"
                    ),
                    Kind::Paint => ensure!(
                        before == after && before.iter().all(|s| s == "FLOOR"),
                        "path art does not change movement"
                    ),
                }
                for dx in 0..2 {
                    for dy in 0..2 {
                        ensure!(
                            !occupied(&room, x * 2 + dx, y * 2 + dy),
                            "protected lake route event {map}:{x},{y}"
                        );
                    }
                }
                room.blocks[i] = new;
            }
            let label = room
                .attributes
                .blocks_label
                .as_ref()
                .context("route block label")?
                .clone();
            let bytes = room
                .blocks
                .iter()
                .copied()
                .map(u8::try_from)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(label, encode_base64_bytes(&bytes));
            self.maps.insert(map.into(), room);
        }
        Ok(())
    }

    /// Only a prior checkpoint standing inside one of the exact new groves
    /// needs relocation. Retain facing, map, partner state, bag, quest flags,
    /// encounter history and battle memory; choose the nearest ordinary
    /// public ground, never a door/actor/edge or a different route.
    pub fn restore_route_complexity_lakes_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        let Some(room) = self.maps.get(map_name.as_str()) else {
            return;
        };
        let (Ok(x), Ok(y)) = (u16::try_from(tile.x), u16::try_from(tile.y)) else {
            return;
        };
        let Some(_) = PATCHES.iter().find(|p| {
            p.0 == map_name.as_str()
                && p.5 == Kind::Close
                && x / 2 == p.1
                && y / 2 == p.2
                && room
                    .blocks
                    .get(usize::from(p.2) * usize::from(room.attributes.width) + usize::from(p.1))
                    == Some(&p.4)
        }) else {
            return;
        };
        let mut best = None;
        for yy in y.saturating_sub(8)..=(y + 8).min(room.attributes.height * 2 - 2) {
            for xx in x.saturating_sub(8)..=(x + 8).min(room.attributes.width * 2 - 2) {
                if xx == 0 || yy == 0 || occupied(room, xx, yy) {
                    continue;
                }
                if !at(self, room, xx, yy)
                    .is_some_and(|s| matches!(s.as_str(), "FLOOR" | "TALL_GRASS"))
                {
                    continue;
                }
                let key = (xx.abs_diff(x) + yy.abs_diff(y), yy, xx);
                if best.is_none_or(|previous| key < previous) {
                    best = Some(key);
                }
            }
        }
        if let Some((_, yy, xx)) = best {
            tile.x = xx as i16;
            tile.y = yy as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::world::{
        map::{Direction, TilePosition},
        movement::MovementMode,
    };

    #[test]
    #[ignore = "requires CRYSTAL_CINEMATIC_STORY_PACK"]
    fn lake_route_complexity_preserves_native_geometry_events_and_legacy_landings() -> Result<()> {
        let pack = crate::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("verified regional pack")?,
        )?;
        let mut data = pack.data().clone();
        data.materialize_mille_lacs_continuity()?;
        let original = data.maps.clone();
        data.materialize_route_complexity_lakes()?;
        let maps = PATCHES.iter().map(|p| p.0).collect::<BTreeSet<_>>();
        for name in maps {
            let old = &original[name];
            let new = &data.maps[name];
            assert_eq!(old.attributes, new.attributes);
            assert_eq!(old.objects, new.objects);
            assert_eq!(old.events, new.events);
            assert_eq!(old.scripts, new.scripts);
            for (i, (a, b)) in old.blocks.iter().zip(&new.blocks).enumerate() {
                if a == b {
                    continue;
                }
                let x = (i % usize::from(new.attributes.width)) as u16;
                let y = (i / usize::from(new.attributes.width)) as u16;
                assert!(PATCHES.iter().any(|p| p.0 == name
                    && p.1 == x
                    && p.2 == y
                    && p.3 == *a
                    && p.4 == *b));
            }
        }
        assert_eq!(data.maps["MnMilleLacs"], original["MnMilleLacs"]);
        for p in PATCHES.iter().filter(|p| p.5 == Kind::Close) {
            for dx in 0..2 {
                for dy in 0..2 {
                    let x = p.1 * 2 + dx;
                    let y = p.2 * 2 + dy;
                    let mut state = GameState::default();
                    state.overworld = OverworldMemory::Active {
                        map_name: p.0.into(),
                        tile: TilePosition::new(x as i16, y as i16),
                        facing: Direction::Down,
                        mode: MovementMode::Normal,
                    };
                    let before = state.clone();
                    data.restore_route_complexity_lakes_landing(&mut state);
                    let (map, tile, facing, mode) = state.overworld.snapshot_identity().unwrap();
                    assert_eq!(map, p.0);
                    assert_eq!(facing, Direction::Down);
                    assert_eq!(mode, MovementMode::Normal);
                    assert!(
                        at(&data, &data.maps[map], tile.x as u16, tile.y as u16)
                            .is_some_and(|s| matches!(s.as_str(), "FLOOR" | "TALL_GRASS"))
                    );
                    assert!(!occupied(&data.maps[map], tile.x as u16, tile.y as u16));
                    assert_eq!(state.flags, before.flags);
                    assert_eq!(state.bag, before.bag);
                    assert_eq!(state.storage, before.storage);
                    let continued = state.clone();
                    data.restore_route_complexity_lakes_landing(&mut state);
                    assert_eq!(state.overworld, continued.overworld);
                }
            }
        }
        Ok(())
    }
}
