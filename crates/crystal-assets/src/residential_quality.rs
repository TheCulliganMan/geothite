//! Curated residential floor plans. Only the exact reviewed regional geometry
//! is eligible; existing room addresses, object IDs and events are immutable.
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;

use crate::GameDataSet;

#[derive(Deserialize)]
pub(crate) struct Plan {
    pub(crate) id: String,
    pub(crate) bank: String,
    pub(crate) old_width: u16,
    pub(crate) width: u16,
    pub(crate) height: u16,
    pub(crate) old: Vec<u16>,
    pub(crate) blocks: Vec<u16>,
    pub(crate) draw: Vec<Option<String>>,
}

pub(crate) static PLANS: LazyLock<Vec<Plan>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/1227-homes-quality/plans.json"
    ))
    .expect("authored residential room revisions")
});

pub(crate) fn plan(map: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|plan| plan.id == map)
}

impl GameDataSet {
    /// Install reviewed residential architecture before loading a saved game.
    /// Never move an old coordinate or touch a dynamic/connected map. The
    /// retained tile, warp indices, actors, scripts and object-memory addresses
    /// are the same on the enlarged maps as they were in the prior release.
    ///
    /// # Errors
    /// Rejects invalid dimensions, unknown blocks and changes to old
    /// non-wall addresses.
    pub fn materialize_residential_quality(&mut self) -> Result<()> {
        for plan in PLANS.iter() {
            let Some(mut room) = self.maps.get(&plan.id).cloned() else {
                continue;
            };
            if room.attributes.tileset_name != plan.bank
                || room.attributes.width != plan.old_width
                || room.attributes.height != plan.height
                || room.blocks != plan.old
            {
                continue;
            }
            let old_width = usize::from(plan.old_width);
            let width = usize::from(plan.width);
            let height = usize::from(plan.height);
            ensure!(
                old_width <= width
                    && plan.old.len() == old_width * height
                    && plan.blocks.len() == width * height
                    && plan.draw.len() == width * height * 4,
                "residential plan dimensions {}", plan.id
            );
            if width == old_width {
                ensure!(plan.blocks == plan.old, "residential geometry changed without expansion");
                continue;
            }
            ensure!(
                room.attributes.connections.is_empty() && room.script_block_changes.is_empty(),
                "cannot resize dynamic or connected residence {}", plan.id
            );
            let tile_bank = &self.tilesets[&plan.bank].collision;
            let collision = |x: usize, y: usize, blocks: &[u16], width: usize| -> Result<&str> {
                let block = blocks[y / 2 * width + x / 2];
                tile_bank
                    .get(&format!("{block:02x}"))
                    .and_then(|quadrants| quadrants.get(y % 2 * 2 + x % 2))
                    .map(String::as_str)
                    .context("residential collision")
            };
            for y in 0..height * 2 {
                for x in 0..old_width * 2 {
                    let a = collision(x, y, &plan.old, old_width)?;
                    let b = collision(x, y, &plan.blocks, width)?;
                    if a != b {
                        ensure!(
                            x / 2 == old_width - 1 && a == "WALL" && b == "FLOOR"
                                && plan.draw[y * width * 2 + x].is_some()
                                && !room.events.warps.iter().any(|e| (usize::from(e.x), usize::from(e.y)) == (x, y))
                                && !room.events.bg_events.iter().any(|e| (usize::from(e.x), usize::from(e.y)) == (x, y))
                                && !room.events.coord_events.iter().any(|e| (usize::from(e.x), usize::from(e.y)) == (x, y))
                                && !room.objects.iter().any(|e| (usize::from(e.x), usize::from(e.y)) == (x, y)),
                            "residential old address or event changed {} ({x},{y})", plan.id
                        );
                    }
                }
            }
            for y in 0..height * 2 {
                for x in old_width * 2..width * 2 {
                    ensure!(
                        collision(x, y, &plan.blocks, width).is_ok()
                            && plan.draw[y * width * 2 + x].is_some(),
                        "unpainted new residential coordinate {} ({x},{y})", plan.id
                    );
                }
            }
            let constant = room.attributes.map_constant.clone().context("residential map constant")?;
            let label = room.attributes.blocks_label.clone().context("residential block label")?;
            let metadata = self.runtime_map_metadata.get_mut(&constant).context("residential metadata")?;
            metadata.width = plan.width;
            self.map_dimensions.insert(constant, json!({"width":plan.width,"height":plan.height}));
            room.attributes.width = plan.width;
            room.blocks.clone_from(&plan.blocks);
            self.map_attributes.insert(plan.id.clone(), room.attributes.clone());
            let bytes = room.blocks.iter().map(|block| u8::try_from(*block))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            self.map_blocks.insert(label, crate::encode_base64_bytes(&bytes));
            // No event recompile or roster rewrite: both coordinate and actor
            // names remain exactly as they were in the preceding build.
            self.maps.insert(plan.id.clone(), room);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn residential_plans_have_unique_ids_and_exact_native_extents() {
        let mut ids = BTreeSet::new();
        for p in PLANS.iter() {
            assert!(ids.insert(p.id.clone()));
            assert_eq!(p.old.len(), usize::from(p.old_width) * usize::from(p.height));
            assert_eq!(p.blocks.len(), usize::from(p.width) * usize::from(p.height));
            assert_eq!(p.draw.len(), p.blocks.len() * 4);
            assert!(p.draw.iter().any(Option::is_some));
            if p.width == p.old_width { assert_eq!(p.old, p.blocks); }
        }
        assert_eq!(ids, BTreeSet::from(["MnDuluthHillGardenHouse".to_owned()]));
    }
}

