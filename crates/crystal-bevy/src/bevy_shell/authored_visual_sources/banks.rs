//! Immutable donor matches and water masks, shared for one loaded pack.

use std::collections::HashMap;
use std::sync::{Arc, RwLock, Weak};

use crystal_assets::GameDataSet;
use crystal_runtime::CrystalRuntime;

use super::regional_drawings::{self, Drawing};

struct Block {
    tileset: Arc<str>,
    block: u16,
    glyphs: [u8; 16],
}

#[derive(Clone)]
pub(super) struct Sheet {
    blocks: Arc<[Option<Block>]>,
    pub(super) water: Arc<[[bool; 4]]>,
}

impl Sheet {
    pub(super) fn new(drawings: Vec<Option<Drawing<'_>>>, water: Vec<[bool; 4]>) -> Self {
        // Only the caller's sheet name and its handful of donors need storage.
        let mut names = HashMap::new();
        let blocks = drawings.into_iter().map(|drawing| {
            drawing.map(|art| Block {
                tileset: Arc::clone(names.entry(art.tileset).or_insert_with(|| Arc::from(art.tileset))),
                block: art.block,
                glyphs: art.glyphs,
            })
        }).collect();
        Self { blocks, water: water.into() }
    }

    pub(super) fn drawing(&self, block: u16) -> Option<Drawing<'_>> {
        let art = self.blocks.get(usize::from(block))?.as_ref()?;
        Some(Drawing { tileset: &art.tileset, block: art.block, glyphs: art.glyphs })
    }

    fn resolve(runtime: &CrystalRuntime, name: &str, marais_only: bool) -> Option<Self> {
        let drawings = regional_drawings::resolve(runtime, name, marais_only)?;
        let mut water = Vec::new();
        if name.starts_with("mn_") && let Some(sheet) = runtime.data().tilesets.get(name) {
            water.resize(drawings.len(), [false; 4]);
            for (key, cells) in &sheet.collision {
                if let Ok(index) = usize::from_str_radix(key, 16)
                    && let Some(mask) = water.get_mut(index)
                {
                    *mask = std::array::from_fn(|i| cells.get(i).is_some_and(|v| v == "WATER"));
                }
            }
        }
        Some(Self::new(drawings, water))
    }
}

struct Entry {
    data: Weak<GameDataSet>,
    sheet: Option<Sheet>,
}

#[derive(Default)]
pub(in crate::bevy_shell) struct DrawingCache {
    variants: [RwLock<HashMap<String, Entry>>; 2],
}

impl DrawingCache {
    pub(super) fn resolve(
        &self,
        runtime: &CrystalRuntime,
        name: &str,
        marais_only: bool,
    ) -> Option<Sheet> {
        // Only the Marais shoreline has different donors in a shared domain.
        let reef = marais_only && name == "mn_marais_shore";
        let variant = &self.variants[usize::from(reef)];
        if let Ok(entries) = variant.try_read()
            && let Some(entry) = entries.get(name)
            && std::ptr::eq(entry.data.as_ptr(), runtime.data())
        {
            return entry.sheet.clone();
        }
        // Never hold a lock during donor matching or wait on a cold worker.
        // A pack switch cannot reuse matches from the old data allocation.
        #[cfg(feature = "voxel-view")]
        let _trace = crystal_voxel_view::loading_trace::span("world.resolve_drawings", || {
            serde_json::json!({"asset": name, "kind": if reef { "reef" } else { "standard" }})
        });
        let sheet = Sheet::resolve(runtime, name, reef);
        if let Ok(mut entries) = variant.try_write() {
            entries.insert(name.to_owned(), Entry {
                data: Arc::downgrade(&runtime.shared_data()),
                sheet: sheet.clone(),
            });
        }
        sheet
    }
}
