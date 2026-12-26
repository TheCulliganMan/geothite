use std::collections::BTreeMap;

use crate::GameDataSet;
use anyhow::{Context, Result, ensure};

const SHINER: &str = "mn_shiner_narrows";
const PRAIRIE: &str = "mn_prairie_headwaters";
const R15: &str = "MnR15C00R00";
const R16_W: &str = "MnR16C00R00";
const R16_E: &str = "MnR16C01R00";

impl GameDataSet {
    /// A native-art pass on the two lake/prairie routes. All four movement
    /// quadrants, authored event coordinates and map dimensions stay intact.
    pub fn materialize_lake_prairie_polish(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<()> {
        if self
            .maps
            .get(R15)
            .is_some_and(|m| m.attributes.tileset_name == SHINER)
        {
            self.finish_shiner_shore(files)?;
        }
        for name in [R16_W, R16_E] {
            if self
                .maps
                .get(name)
                .is_some_and(|m| m.attributes.tileset_name == PRAIRIE)
            {
                self.finish_prairie_fields(name)?;
            }
        }
        Ok(())
    }

    fn finish_shiner_shore(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        let map = self.maps.get_mut(R15).context("Shiner Narrows map")?;
        if (map.attributes.width, map.attributes.height) != (32, 18) {
            return Ok(());
        }
        let bank = self
            .tilesets
            .get_mut(SHINER)
            .context("Shiner Narrows tileset")?;
        let art = files
            .get_mut(&format!("data/tilesets/{SHINER}_metatiles.bin"))
            .context("Shiner Narrows blocks")?;
        // This bank belongs solely to Route 15. The released original's
        // pale water glyphs form rectangular foam rings and isolated stubs.
        // Keep the actual timber, wildlife, and dock pixels. Repaint only
        // smooth-water cells using the local animated deep-water ink.
        if art.len() != 235 * 16
            || !art[0x97 * 16..0x98 * 16]
                .iter()
                .all(|g| (0x90..=0x93).contains(g))
        {
            return Ok(());
        }
        let water: [u8; 16] = art[0x97 * 16..0x98 * 16].try_into()?;
        let original = map.blocks.clone();
        let is_aquatic = |id: u16| {
            matches!(id, 0x8b..=0x8d)
                || bank
                    .collision
                    .get(&format!("{id:02x}"))
                    .is_some_and(|row| row.iter().all(|c| c == "WATER" || c.starts_with("BRIDGE_")))
        };
        let mut masks = BTreeMap::new();
        for (i, &id) in original.iter().enumerate() {
            if !matches!(id, 0x93..=0xa1 | 0xa9 | 0xb2..=0xb7)
                || !bank
                    .collision
                    .get(&format!("{id:02x}"))
                    .is_some_and(|row| row.iter().all(|c| c == "WATER"))
            {
                continue;
            }
            let (x, y) = (i % 32, i / 32);
            let neighbors = [
                y.checked_sub(1).map(|v| v * 32 + x),
                (x < 31).then_some(i + 1),
                (y < 17).then_some(i + 32),
                x.checked_sub(1).map(|_| i - 1),
            ];
            let mask = neighbors.iter().enumerate().fold(0u8, |mask, (side, n)| {
                mask | (u8::from(n.is_some_and(|j| !is_aquatic(original[j]))) << side)
            });
            let block = if mask == 0 {
                0x97
            } else if let Some(id) = masks.get(&mask) {
                *id
            } else {
                // Land-facing faces use the native narrow shore glyphs,
                // continuously along each land edge, rather than blue foam
                // inside the river. Preserve full water traversal.
                let mut draw = water;
                for row in 0..4 {
                    for col in 0..4 {
                        let glyph = if (row == 0 && mask & 1 != 0) || (row == 3 && mask & 4 != 0) {
                            Some(0x33)
                        } else if col == 0 && mask & 8 != 0 {
                            Some(0x33)
                        } else if col == 3 && mask & 2 != 0 {
                            Some(0x54)
                        } else {
                            None
                        };
                        if let Some(g) = glyph {
                            draw[row * 4 + col] = g;
                        }
                    }
                }
                let new = u8::try_from(235 + masks.len())?;
                masks.insert(mask, u16::from(new));
                art.extend(draw);
                u16::from(new)
            };
            map.blocks[i] = block;
        }
        drop(is_aquatic);
        for id in masks.values() {
            ensure!(
                bank.collision
                    .insert(format!("{id:02x}"), vec!["WATER".to_owned(); 4])
                    .is_none(),
                "new Shiner shore collision ID occupied"
            );
        }
        // A bridge's reed/foam band must not erase the actual truss silhouette.
        for id in 0xabusize..=0xb1 {
            let start = id * 16;
            for (j, glyph) in art[start..start + 16].iter_mut().enumerate() {
                if (0x94..=0x9f).contains(glyph) {
                    *glyph = water[j];
                }
            }
        }
        files.insert(
            format!("data/tilesets/{SHINER}.json"),
            serde_json::to_vec(&bank.collision)?,
        );
        // Deliberate green banks/clearings, not an all-sand route. The
        // continuous sand ribbon through the pier, cabin entrance and dam
        // remains unaltered. Leave rail, decorations and all event sites.
        for (x0, x1, y0, y1) in [
            (1, 4, 4, 4),
            (1, 2, 6, 10),
            (7, 9, 3, 5),
            (10, 11, 3, 5),
            (22, 24, 3, 3),
            (22, 24, 4, 6),
            (22, 24, 8, 10),
            (25, 27, 8, 9),
            (24, 25, 10, 11),
            (15, 17, 13, 13),
            (15, 16, 15, 15),
            (25, 26, 13, 15),
        ] {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let i = y * 32 + x;
                    if map.blocks[i] == 1 {
                        ensure!(
                            bank.collision["01"] == bank.collision["0a"],
                            "Shiner lawn changes collision"
                        );
                        map.blocks[i] = 0x0a;
                    }
                }
            }
        }
        self.publish_approach(R15)
    }

    fn finish_prairie_fields(&mut self, name: &str) -> Result<()> {
        let room = self.maps.get_mut(name).context("Prairie room")?;
        let width = usize::from(room.attributes.width);
        let height = usize::from(room.attributes.height);
        if height != 24 || width != if name == R16_W { 32 } else { 16 } {
            return Ok(());
        }
        let collision = &self.tilesets[PRAIRIE].collision;
        for (i, block) in room.blocks.iter_mut().enumerate() {
            let (x, y) = (i % width, i / width);
            if x == 0 || x + 1 == width || y == 0 || y + 1 == height {
                continue;
            }
            // Coherent golden field parcels with green riverbanks and a
            // broad strip around the cross-river road; no encounter cells
            // are added, removed or moved.
            let field = if name == R16_W {
                (16..=27).contains(&x) && (2..=12).contains(&y)
                    || (14..=27).contains(&x) && (16..=22).contains(&y)
                    || (1..=4).contains(&x) && (15..=19).contains(&y)
                    || (27..=30).contains(&x) && (9..=12).contains(&y)
            } else {
                (1..=4).contains(&x) && (5..=12).contains(&y)
                    || (9..=10).contains(&x) && (9..=13).contains(&y)
                    || (11..=14).contains(&x) && (2..=8).contains(&y)
                    || (2..=8).contains(&x) && (17..=21).contains(&y)
                    || (11..=14).contains(&x) && (17..=21).contains(&y)
            };
            let old = *block;
            let new = if matches!(*block, 0x84 | 0xe6..=0xe8) {
                if field {
                    // Alternate crop rows coherently rather than individual
                    // noisy tile variants.
                    if y % 2 == 0 { 0x84 } else { 0xe6 }
                } else {
                    0x03
                }
            } else if *block == 0x83 && !field {
                2
            } else {
                *block
            };
            if new != old {
                ensure!(
                    collision[&format!("{old:02x}")] == collision[&format!("{new:02x}")],
                    "Prairie field changes collision"
                );
                *block = new;
            }
        }
        self.publish_approach(name)
    }
}
