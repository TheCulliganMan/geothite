//! Share unchanged pack maps while preserving authoritative block writes.

use std::collections::BTreeMap;
use std::sync::Arc;

use crystal_assets::superior_ice_cave;
use crystal_core::shared_vec::SharedVec;
use crystal_core::state::GameState;
use crystal_core::world::map::OverworldMapData;

use crate::{CrystalRuntime, RuntimeMapCatalogSnapshot};

type Maps = SharedVec<Arc<RuntimeMapCatalogSnapshot>>;

#[derive(Debug)]
pub(super) struct CachedMaps {
    base: Maps,
    maps: Maps,
    active: usize,
    gate: u16,
    overrides: BTreeMap<String, BTreeMap<(u16, u16), u16>>,
}

impl CrystalRuntime {
    pub(super) fn map_catalog_snapshot(
        &self,
        active_map: &OverworldMapData,
        state: &GameState,
    ) -> Maps {
        let mut phase = crystal_core::profiling::Phase::start("snapshot.maps");
        let gate = superior_ice_cave::gate_block(&state.time);
        let cache = &self.presentation_cache.maps;
        if let Ok(entry) = cache.try_lock()
            && let Some(saved) = entry.as_ref()
            && saved.base.shares_storage(&self.map_catalog)
            && saved.gate == gate
            && saved.maps[saved.active].map_name == active_map.name
            && saved.maps[saved.active].blocks == active_map.metatile_ids
            && saved.overrides == state.map_block_overrides
        {
            return saved.maps.clone();
        }

        // Walk the pack only on a change. Detach the vector only when some
        // map actually differs. Never mutate a previously published snapshot.
        phase.next("snapshot.rebuild_maps");
        let mut maps = self.map_catalog.clone();
        let mut active = None;
        for (index, base) in self.map_catalog.iter().enumerate() {
            let name = base.map_name.as_str();
            if name == active_map.name {
                // A callback may restore the live map before clearing its
                // persisted overrides. Live blocks always win.
                active = Some(index);
                if base.blocks != active_map.metatile_ids {
                    Arc::make_mut(&mut maps[index]).blocks.clone_from(&active_map.metatile_ids);
                }
                continue;
            }
            let gate_index = superior_ice_cave::gate_index(
                name, base.attributes.width, base.attributes.height, &base.events.warps,
            );
            let overrides = state.map_block_overrides.get(name);
            if overrides.is_none() && gate_index.is_none_or(|i| base.blocks[i] == gate) {
                continue;
            }
            let mut blocks = base.blocks.clone();
            if let Some(overrides) = overrides {
                for (&(x, y), &block) in overrides {
                    blocks[usize::from(y) * usize::from(base.attributes.width) + usize::from(x)] = block;
                }
            }
            if let Some(i) = gate_index {
                blocks[i] = gate;
            }
            if blocks != base.blocks {
                Arc::make_mut(&mut maps[index]).blocks = blocks;
            }
        }
        if let Some(active) = active
            && let Ok(mut entry) = cache.try_lock()
        {
            *entry = Some(CachedMaps {
                base: self.map_catalog.clone(),
                maps: maps.clone(),
                active,
                gate,
                overrides: state.map_block_overrides.clone(),
            });
        }
        maps
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::Arc;

    use crystal_core::state::GameState;
    use crystal_core::world::map::OverworldMapData;

    use crate::test_support;

    #[test]
    fn map_snapshots_share_originals_and_isolate_live_and_neighbor_writes() {
        let (path, _, mut runtime) =
            test_support::load_minimal_compiled_runtime("shared-map-snapshots");
        let base = Arc::clone(&runtime.map_catalog[0]);
        let mut neighbor = (*base).clone();
        neighbor.map_name = "Neighbor".to_string();
        let neighbor = Arc::new(neighbor);
        runtime.map_catalog = vec![Arc::clone(&base), Arc::clone(&neighbor)].into();
        let mut active = OverworldMapData {
            seasonal_water: Default::default(),
            name: base.map_name.clone(),
            width: base.attributes.width,
            height: base.attributes.height,
            border_block: u16::from(base.attributes.border_block),
            connections: base.attributes.connections.clone(),
            metatile_ids: base.blocks.clone(),
        };
        let mut state = GameState::default();
        let original = runtime.map_catalog_snapshot(&active, &state);
        assert!(Arc::ptr_eq(&original[0], &base));
        assert!(Arc::ptr_eq(&original[1], &neighbor));

        active.metatile_ids[0] = 1;
        state
            .map_block_overrides
            .insert(neighbor.map_name.clone(), BTreeMap::from([((0, 0), 2)]));
        let changed = runtime.map_catalog_snapshot(&active, &state);
        let repeated = runtime.clone().map_catalog_snapshot(&active, &state);
        assert!(changed.shares_storage(&repeated));
        assert_eq!(changed[0].blocks[0], 1);
        assert_eq!(changed[1].blocks[0], 2);
        assert!(!Arc::ptr_eq(&changed[0], &base));
        assert!(!Arc::ptr_eq(&changed[1], &neighbor));
        assert_eq!(original[0].blocks, base.blocks);
        assert_eq!(original[1].blocks, neighbor.blocks);
        assert_eq!(base.blocks[0], 0);
        assert_eq!(neighbor.blocks[0], 0);

        // A callback can restore the live map before its persisted overrides
        // are rewritten. Rendering must continue to use the live map.
        active.metatile_ids.clone_from(&base.blocks);
        state
            .map_block_overrides
            .insert(base.map_name.clone(), BTreeMap::from([((0, 0), 3)]));
        let restored = runtime.map_catalog_snapshot(&active, &state);
        assert!(Arc::ptr_eq(&restored[0], &base));
        assert_eq!(restored[1].blocks[0], 2);
        state.map_block_overrides.remove("Neighbor");
        let cleared = runtime.map_catalog_snapshot(&active, &state);
        assert!(Arc::ptr_eq(&cleared[1], &neighbor));
        assert_eq!(restored[1].blocks[0], 2);
        assert_eq!(changed[0].blocks[0], 1);
        fs::remove_dir_all(path).expect("remove shared map fixture");
    }
}
