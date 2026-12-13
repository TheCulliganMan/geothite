//! Both world views use the pack's original block addresses for scenery.
use std::collections::BTreeMap;

use crystal_runtime::CrystalRuntime;

pub(super) fn active(runtime: &CrystalRuntime) -> bool {
    runtime
        .pack_identity()
        .runtime_modpack_id
        .split('+')
        .any(|id| id == "northstar-mothlight-v1")
}

/// Newer sheets carry a checked address for each painted block. Older
/// editions without the table keep their existing render paths.
pub(super) fn bindings(
    runtime: &CrystalRuntime,
    name: &str,
) -> Option<(String, BTreeMap<u16, u16>)> {
    // Four Calls can be installed directly on the gyms release. Its forest,
    // water and hearth paintings share this one sheet's native collisions.
    let boundary = name == "mn_boundary_safari"
        && runtime
            .pack_identity()
            .runtime_modpack_id
            .split('+')
            .any(|id| id == crystal_assets::boundary_calls::MANIFEST);
    if !boundary && !active(runtime) {
        return None;
    }
    let path = format!("data/tilesets/{name}_repaint.json");
    serde_json::from_slice(runtime.runtime_file(&path)?).ok()
}
