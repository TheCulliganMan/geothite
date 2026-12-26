//! Art for expanded, existing landmark interiors, indexed by native room blocks.
use super::{Collection, Interior};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub(crate) struct LandmarkPlan {
    pub map: String,
    pub bank: String,
    pub old_width: u16,
    pub height: u16,
    pub width: u16,
    pub old_blocks: Vec<u16>,
    pub blocks: Vec<u16>,
    palette: String,
    floor: [String; 2],
    rows: Vec<String>,
    pub signs: Vec<Sign>,
}
#[derive(Deserialize)]
pub(crate) struct Sign {
    pub at: [u16; 2],
    pub pages: Vec<Vec<String>>,
}
pub(crate) static PLANS: LazyLock<Vec<LandmarkPlan>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../planning/minnesota/towns/landmark-districts.json"
    ))
    .expect("landmark district room plans")
});
pub(super) fn plan(map: &str) -> Option<&'static LandmarkPlan> {
    PLANS.iter().find(|p| p.map == map)
}
impl LandmarkPlan {
    pub(super) fn project(
        &self,
        art: &'static Collection,
        tileset: &str,
        width: usize,
        blocks: &[u16],
    ) -> Result<Option<Interior>> {
        if tileset != self.bank || width != usize::from(self.width) || blocks != self.blocks {
            return Ok(None);
        }
        ensure!(
            self.rows.len() == usize::from(self.height) * 2
                && blocks.len() == width * usize::from(self.height),
            "landmark dimensions {}",
            self.map
        );
        let mut cells = Vec::with_capacity(blocks.len() * 4);
        for (y, row) in self.rows.iter().enumerate() {
            ensure!(
                row.split_ascii_whitespace().count() == width * 2,
                "landmark row width {}",
                self.map
            );
            for (x, raw) in row.split_ascii_whitespace().enumerate() {
                let name = match raw {
                    "." => self.floor[(x + y) % 2].as_str(),
                    _ => raw.strip_prefix('.').unwrap_or(raw),
                };
                let block = blocks[y / 2 * width + x / 2];
                cells.push(Some(
                    art.cell(name, block, &self.palette)
                        .with_context(|| format!("missing {name} in {}", self.map))?,
                ));
            }
        }
        Ok(Some(Interior { sheet: None, cells }))
    }
}
