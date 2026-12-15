//! Compare each town's compiled movement graph against the previous edition.
//! No player input, save or campaign setup is required.

use std::collections::{BTreeMap, BTreeSet};
use std::env;

use anyhow::{Context, Result};

use crate::authored_route_surface::{reachable_map_with_surf, walking_map_distances};
use crate::authored_town_geometry;
use crate::{CompiledGamePack, MapModule, read_verified_compiled_game_pack};

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V2 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_streets_keep_gates_approaches_and_return_paths() -> Result<()> {
    let old = read_verified_compiled_game_pack(env::var_os("CRYSTAL_BEACON_V2").context("v2")?)?;
    let new = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon target")?,
    )?;
    for (id, start) in [
        ("MnRochester", [20, 19]),
        ("MnMankato", [15, 28]),
        ("MnStCloud", [24, 14]),
        ("MnBrainerd", [32, 24]),
        ("MnGrandRapids", [21, 25]),
        ("MnInternationalFalls", [20, 19]),
        ("MnLakeItasca", [19, 22]),
        ("MnMilleLacs", [19, 22]),
    ] {
        let before = &old.data.maps[id];
        let after = &new.data.maps[id];
        assert_ne!(before.blocks, after.blocks, "{id}");
        assert_eq!(before.attributes, after.attributes, "{id} connections");
        let bank = &before.attributes.tileset_name;
        assert_eq!(
            old.data.tilesets[bank].collision, new.data.tilesets[bank].collision,
            "{id} terrain rules"
        );
        assert_eq!(before.events, after.events, "{id} warps and events");
        assert_eq!(before.objects, after.objects, "{id} actors");
        assert_eq!(
            before.script_block_changes, after.script_block_changes,
            "{id} callbacks"
        );
        assert_eq!(
            before.script_movements, after.script_movements,
            "{id} actor paths"
        );
        let actors = before.objects.iter().map(|o| [o.x, o.y]).collect();
        for occupied in [&actors, &BTreeSet::new()] {
            let land = walking_map_distances(&old, before, start, occupied)?;
            let revised = walking_map_distances(&new, after, start, occupied)?;
            assert!(
                land.keys().all(|p| revised.contains_key(p)),
                "{id} lost a walk"
            );
            let water = reachable_map_with_surf(&old, before, start, occupied)?;
            let revised_water = reachable_map_with_surf(&new, after, start, occupied)?;
            assert!(water.is_subset(&revised_water), "{id} lost a crossing");
            for point in revised_water.difference(&water) {
                // A new clearing must never open an old square behind a guard.
                assert_eq!(
                    authored_town_geometry::kind(&old, before, *point)?,
                    "WALL",
                    "{id} bypass {point:?}"
                );
            }
            for point in revised.keys().filter(|p| !land.contains_key(*p)) {
                assert_eq!(
                    authored_town_geometry::kind(&old, before, *point)?,
                    "WALL",
                    "{id} shortcut {point:?}"
                );
            }
            if occupied.is_empty() {
                check_clearings(&new, before, after, &revised)?;
            }
        }
    }
    Ok(())
}

fn check_clearings(
    pack: &CompiledGamePack,
    before: &MapModule,
    after: &MapModule,
    reachable: &BTreeMap<[u16; 2], u32>,
) -> Result<()> {
    for y in 0..after.attributes.height * 2 {
        for x in 0..after.attributes.width * 2 {
            let at = [x, y];
            let old = authored_town_geometry::kind(pack, before, at)?;
            let new = authored_town_geometry::kind(pack, after, at)?;
            if old != new {
                assert_eq!((old, new), ("WALL", "FLOOR"), "{} at {at:?}", after.id);
                assert!(
                    reachable.contains_key(&at),
                    "{} isolated at {at:?}",
                    after.id
                );
            }
        }
    }
    Ok(())
}
