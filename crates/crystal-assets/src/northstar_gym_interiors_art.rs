//! Continuous native panels that span adjacent gym quadrants. Only the
//! graphics change. Each room keeps its private bank and every block number.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::northstar_gym_art::{self, Sheet};
use crate::{CompiledGamePack, MapModule};

const SOURCE: &str = include_str!("../../../planning/minnesota/gyms/interior-art.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Interior {
    palette: [String; 8],
    panels: Vec<Panel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Panel {
    name: String,
    // Hex block id to destination quadrants, in reading order on the panel.
    targets: BTreeMap<String, Vec<usize>>,
    footing: Vec<String>,
    inks: Vec<u8>,
    rows: Vec<String>,
}

impl Panel {
    fn paint(&self, sheet: &mut Sheet) -> Result<Vec<[u8; 4]>> {
        let width = self.rows.first().context("empty gym panel")?.len();
        ensure!(
            matches!(width, 16 | 32)
                && matches!(self.rows.len(), 16 | 32)
                && self
                    .rows
                    .iter()
                    .all(|row| row.is_ascii() && row.len() == width)
                && self.inks.len() == width * self.rows.len() / 256
                && self.footing.len() == self.inks.len()
                && !self.targets.is_empty(),
            "incomplete gym panel"
        );
        let mut quadrants = Vec::new();
        for (q, &ink) in self.inks.iter().enumerate() {
            let x = q * 16 % width;
            let y = q * 16 / width * 16;
            let rows = std::array::from_fn(|dy| &self.rows[y + dy][x..x + 16]);
            quadrants.push(sheet.panel_quadrant(ink, rows)?);
        }
        Ok(quadrants)
    }
}

/// Install after the three trial stations. Rejects a moved fixture, an
/// overlapping panel or a panel that would cover a different kind of tile.
pub(crate) fn install(pack: &mut CompiledGamePack, room: &MapModule, slot: usize) -> Result<()> {
    let mut interiors: BTreeMap<String, Interior> = serde_json::from_str(SOURCE)?;
    let interior = interiors.remove(&room.id).context("gym interior")?;
    let bank = &room.attributes.tileset_name;
    let expected = if slot == 6 {
        "mn_gym_6".to_string()
    } else {
        format!("mn_gym_{slot}_spotlight")
    };
    ensure!(*bank == expected, "unexpected gym bank {bank}");
    let mut layout = pack
        .runtime_files
        .get(&format!("data/tilesets/{bank}_metatiles.bin"))
        .context("gym metatiles")?
        .clone();
    let mut sheet = Sheet::resume(pack, bank, &layout)?;
    let collision = &pack.data.tilesets[bank].collision;
    let mut occupied = BTreeSet::new();
    for panel in interior.panels {
        let art = panel
            .paint(&mut sheet)
            .with_context(|| panel.name.clone())?;
        for (key, targets) in panel.targets {
            let block = usize::from_str_radix(&key, 16)?;
            let permission = collision.get(&key).context("panel block")?;
            ensure!(
                block * 16 + 16 <= layout.len() && targets.len() == art.len(),
                "invalid target for {}",
                panel.name
            );
            for (i, q) in targets.into_iter().enumerate() {
                ensure!(
                    q < 4
                        && occupied.insert((block, q))
                        && permission.get(q) == Some(&panel.footing[i]),
                    "occupied or incompatible {} at {key}/{q}",
                    panel.name
                );
                let offset = block * 16 + q / 2 * 8 + q % 2 * 2;
                layout[offset..offset + 2].copy_from_slice(&art[i][..2]);
                layout[offset + 4..offset + 6].copy_from_slice(&art[i][2..]);
            }
        }
    }
    pack.runtime_files.insert(
        format!("gfx/tilesets/{bank}.pal"),
        northstar_gym_art::palette_source(&interior.palette)?,
    );
    sheet.write(pack, room, layout)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use anyhow::Result;

    use super::{Interior, SOURCE, Sheet};
    use crate::northstar_gym_art;
    use crate::northstar_gym_design::MAPS;

    #[test]
    fn interior_panels_have_unique_targets_and_contiguous_quadrants() -> Result<()> {
        let interiors: BTreeMap<String, Interior> = serde_json::from_str(SOURCE)?;
        assert_eq!(interiors.len(), MAPS.len());
        for map in MAPS {
            let interior = &interiors[map];
            northstar_gym_art::palette_source(&interior.palette)?;
            let mut targets = BTreeSet::new();
            let mut sheet = Sheet::default();
            let mut next = 0;
            for panel in &interior.panels {
                let quadrants = panel.paint(&mut sheet)?;
                for (key, positions) in &panel.targets {
                    let block = u8::from_str_radix(key, 16)?;
                    assert_eq!(positions.len(), quadrants.len(), "{map}/{}", panel.name);
                    for &q in positions {
                        assert!(q < 4 && targets.insert((block, q)), "{map}/{key}/{q}");
                    }
                }
                for part in quadrants {
                    assert_eq!(part, [next, next + 1, next + 2, next + 3]);
                    next += 4;
                }
            }
            assert!(!targets.is_empty(), "{map} has no interior panels");
        }
        Ok(())
    }
}
