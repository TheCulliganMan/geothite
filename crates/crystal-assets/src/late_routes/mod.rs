//! Give the two long northern roads a legible trail network and destinations.
//! The signed regional sheet and all existing connection mouths stay in place.
mod dungeons;
mod trails;

use crate::{GameDataSet, native_tile_png};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

const BORDER: &str = "mn_winter_border_pines";
const SOUTH: &str = "mn_winter_border_pines_south";
const SHORE: &str = "mn_winter_north_shore";

impl GameDataSet {
    /// Install trail art after the original geographic and story layers.
    pub fn materialize_late_routes(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        if !self
            .maps
            .get("MnR17C00R00")
            .is_some_and(|m| m.attributes.tileset_name == BORDER)
            || !self
                .maps
                .get("MnR13C00R01")
                .is_some_and(|m| m.attributes.tileset_name == SHORE)
        {
            return Ok(());
        }

        let donor = files[&format!("gfx/tilesets/{SHORE}.2bpp")][6 * 16..7 * 16].to_vec();
        let palette = self.tilesets[SHORE].palette_map[6];
        for bank in [BORDER, SOUTH] {
            let key = format!("data/tilesets/{bank}_metatiles.bin");
            let art = files.get(&key).context("Border Pines metatiles")?;
            ensure!(
                !art.contains(&6),
                "Route 17 trail source slot already occupied"
            );
            let bank_data = self.tilesets.get_mut(bank).context("Border Pines bank")?;
            let glyphs = files
                .get_mut(&format!("gfx/tilesets/{bank}.2bpp"))
                .context("Border Pines glyphs")?;
            glyphs[6 * 16..7 * 16].copy_from_slice(&donor);
            let png = native_tile_png::from_2bpp(glyphs)?;
            files.insert(format!("gfx/tilesets/{bank}.png"), png);
            bank_data.palette_map[6] = palette;
            files.insert(
                format!("data/tilesets/{bank}_palette_map.json"),
                serde_json::to_vec(&bank_data.palette_map)?,
            );
        }
        for &(name, sites) in trails::TRAILS {
            let room = self
                .maps
                .get_mut(name)
                .with_context(|| format!("missing {name}"))?;
            let bank = room.attributes.tileset_name.clone();
            let width = usize::from(room.attributes.width);
            let height = usize::from(room.attributes.height);
            ensure!(
                width == 32
                    && sites
                        .iter()
                        .all(|&(x, y, mask)| x < width && y < height && mask > 0 && mask < 16),
                "late route geometry changed"
            );
            let bank_data = self
                .tilesets
                .get_mut(&bank)
                .context("trail collision bank")?;
            let collision = &mut bank_data.collision;
            let art = files
                .get_mut(&format!("data/tilesets/{bank}_metatiles.bin"))
                .context("trail layout")?;
            // Reuse complete native variants, not numerical block aliases.
            // Each new art recipe carries the original per-quadrant geometry
            // and collision, except for the explicitly cleared walking lane.
            let mut variants: BTreeMap<(Vec<u8>, Vec<String>), u16> = art
                .chunks_exact(16)
                .enumerate()
                .filter_map(|(id, glyphs)| {
                    let row = collision.get(&format!("{id:02x}"))?;
                    Some(((glyphs.to_vec(), row.clone()), id as u16))
                })
                .collect();
            let clearings: &[(usize, usize)] = if name == "MnR17C00R00" {
                &[(20, 14), (20, 15), (20, 16), (22, 11)]
            } else {
                &[]
            };
            let current = room.blocks.clone();
            for &(x, y, mask) in sites {
                let index = y * width + x;
                let original = current[index];
                let clearing = clearings.contains(&(x, y));
                if clearing {
                    ensure!(
                        collision[&format!("{original:02x}")]
                            .iter()
                            .all(|v| v == "WALL"),
                        "dry ridge clearing was not a full forest cell"
                    );
                }
                let id = if clearing { 0x3c } else { original };
                let start = usize::from(id) * 16;
                let mut drawing = art[start..start + 16].to_vec();
                let mut row = collision[&format!("{id:02x}")].clone();
                for q in 0..4 {
                    if mask & (1 << q) == 0 {
                        continue;
                    }
                    let px = u16::try_from(2 * x + q % 2)?;
                    let py = u16::try_from(2 * y + q / 2)?;
                    // Keep the exact native object/sign/warp footing. A
                    // sign's adjacent lane is still drawn through the
                    // neighbouring floor quadrant instead of a 32px gap.
                    if room.objects.iter().any(|e| (e.x, e.y) == (px, py))
                        || room.events.bg_events.iter().any(|e| (e.x, e.y) == (px, py))
                        || room.events.warps.iter().any(|e| (e.x, e.y) == (px, py))
                    {
                        continue;
                    }
                    ensure!(
                        matches!(row[q].as_str(), "FLOOR" | "TALL_GRASS"),
                        "trail quadrant blocked on {name} ({px},{py})"
                    );
                    row[q] = "FLOOR".to_owned();
                    let start = q / 2 * 8 + q % 2 * 2;
                    for offset in [0, 1, 4, 5] {
                        drawing[start + offset] = 6;
                    }
                }
                let recipe = (drawing, row);
                let block = if let Some(&block) = variants.get(&recipe) {
                    block
                } else {
                    let next = u8::try_from(art.len() / 16).context("late trail art capacity")?;
                    art.extend_from_slice(&recipe.0);
                    ensure!(
                        collision
                            .insert(format!("{next:02x}"), recipe.1.clone())
                            .is_none(),
                        "trail variant occupied"
                    );
                    variants.insert(recipe, u16::from(next));
                    u16::from(next)
                };
                room.blocks[index] = block;
            }
            // Approach-facing trainers catch the actual trail instead of
            // standing in disconnected scenery. Keep original teams/flags.
            let post = match name {
                "MnR13C00R00" => Some(("MN_R13_T01", 28, 27, "RIGHT")),
                "MnR17C00R01" => Some(("MN_R17_T02", 21, 43, "RIGHT")),
                _ => None,
            };
            if let Some((script, x, y, facing)) = post {
                let index = usize::from(y / 2) * width + usize::from(x / 2);
                let block = room.blocks[index];
                let quadrant = usize::from(y % 2) * 2 + usize::from(x % 2);
                ensure!(
                    collision[&format!("{block:02x}")][quadrant] == "FLOOR",
                    "trainer trail post off floor"
                );
                ensure!(
                    !room
                        .objects
                        .iter()
                        .any(|a| a.script != script && a.x == x && a.y == y)
                        && !room.events.warps.iter().any(|w| w.x == x && w.y == y),
                    "trainer trail post occupied"
                );
                if let Some(actor) = room.objects.iter_mut().find(|a| a.script == script) {
                    actor.x = x;
                    actor.y = y;
                    actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{facing}");
                    actor.sightline_direction_override = Some(facing.into());
                    actor.radius = 4;
                }
                crate::runtime_script_authoring::refresh_event_section(room);
            }
            files.insert(
                format!("data/tilesets/{bank}.json"),
                serde_json::to_vec(collision)?,
            );
            self.publish_approach(name)?;
        }
        // Direction signs point at the actual dry route instead of telling a
        // player to find a path that was never drawn.
        for (label, pages) in [
            (
                "MN_R17_SIGN_01Text",
                &["BORDER PINES", "North to the FALLS", "Follow gravel."][..],
            ),
            (
                "MN_R17_SIGN_02Text",
                &["SEDGE TRAIL", "North: ranger hut", "West: berry bank"],
            ),
            (
                "MN_R17_SIGN_03Text",
                &["MARSH CROSSING", "Stay on dry banks.", "Ice may thaw."],
            ),
            (
                "MN_R17_SIGN_06Text",
                &["OLD PINES ROOST", "North: old pines", "East: dry ridge"],
            ),
            (
                "MN_R17_FOREST_JUNCTIONText",
                &["GRANITE DEN: WEST", "RANGER HUT: EAST", "North via ridge."],
            ),
            (
                "MN_R13_SIGN_04Text",
                &["CEDAR SHELTER", "Heal with HARPER.", "Explore below."],
            ),
        ] {
            let mut body = Vec::new();
            for (i, line) in pages.iter().enumerate() {
                body.push(crate::runtime_script_authoring::command(
                    if i == 0 {
                        "text"
                    } else if i % 2 == 1 {
                        "line"
                    } else {
                        "para"
                    },
                    &[&format!("\"{line}\"")],
                ));
            }
            body.push(crate::runtime_script_authoring::command("done", &[]));
            if self.map_scripts.contains_key(label) {
                self.map_scripts
                    .insert(label.to_owned(), serde_json::Value::Array(body));
            }
        }
        if let Some(serde_json::Value::Array(body)) = self.map_scripts.get_mut("MN_R17_SIGN_05Text")
        {
            if body.last().is_some_and(|c| c["command"] == "done") {
                let end = body.pop().expect("sign terminator");
                body.extend([
                    crate::runtime_script_authoring::command("para", &["\"New ladder to\""]),
                    crate::runtime_script_authoring::command("line", &["\"the deep survey.\""]),
                    end,
                ]);
            }
        }
        // Reassemble changed dialogues in the installed map closures.
        for &(name, _) in trails::TRAILS {
            self.maps.remove(name);
            let revised = self.assemble_map_module_from_compiled_payloads(name)?;
            self.maps.insert(name.to_owned(), revised);
        }
        self.materialize_late_dungeons()?;
        Ok(())
    }
}
