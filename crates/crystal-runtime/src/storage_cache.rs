//! Share box projections across frames. Party and current box selection are live.

use crystal_core::models::PcBox;
use crystal_core::shared_vec::SharedVec;
use crystal_core::state::GameState;

use crate::{CrystalRuntime, RuntimePcBoxSnapshot, RuntimeStorageSnapshot};

#[derive(Debug)]
pub(super) struct CachedBoxes {
    source: SharedVec<PcBox>,
    boxes: SharedVec<RuntimePcBoxSnapshot>,
}

impl CrystalRuntime {
    pub(super) fn storage_snapshot(&self, state: &GameState) -> RuntimeStorageSnapshot {
        let _storage = crystal_core::profiling::Phase::start("snapshot.storage");
        let source = &state.storage.pc_boxes;
        let cache = &self.presentation_cache.boxes;
        let hit = cache.try_lock().ok().and_then(|entry| {
            entry.as_ref()
                .filter(|entry| entry.source.shares_storage(source))
                .map(|entry| entry.boxes.clone())
        });
        let boxes = hit.unwrap_or_else(|| {
            let _project = crystal_core::profiling::Phase::start("snapshot.rebuild_boxes");
            let boxes: SharedVec<_> = source.iter().enumerate()
                .map(RuntimePcBoxSnapshot::from_box)
                .collect();
            if let Ok(mut entry) = cache.try_lock() {
                *entry = Some(CachedBoxes { source: source.clone(), boxes: boxes.clone() });
            }
            boxes
        });
        RuntimeStorageSnapshot {
            current_pc_box: state.current_pc_box,
            party_count: state.storage.party.filled_slots(),
            boxes,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crystal_core::models::PcBox;
    use crystal_core::state::GameState;

    use crate::test_support;

    #[test]
    fn box_selection_reuses_records_and_box_edits_isolate_sessions() {
        let (path, _, runtime) =
            test_support::load_minimal_compiled_runtime("shared-storage-snapshots");
        let mut original = GameState::default();
        original.storage.pc_boxes = vec![PcBox::new(0), PcBox::new(1)].into();
        let first = runtime.storage_snapshot(&original);
        let mut staged = original.clone();
        staged.current_pc_box = 1;
        let selected = runtime.storage_snapshot(&staged);
        assert!(first.boxes.shares_storage(&selected.boxes));
        assert_eq!(selected.current_pc_box, 1);
        staged.storage.pc_boxes[0].name = "RIVER".to_owned();
        let changed = runtime.storage_snapshot(&staged);
        assert_eq!(changed.boxes[0].name, "RIVER");
        assert_eq!(first.boxes[0].name, "BOX1");
        assert_eq!(runtime.storage_snapshot(&original), first);
        fs::remove_dir_all(path).expect("remove shared storage fixture");
    }
}
