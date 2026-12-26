//! Give the two long northern roads a legible trail network and destinations.
//! The signed regional sheet and all existing connection mouths stay in place.
mod dungeons;
mod trails;

use super::street_homes;
use crate::{GameDataSet, native_tile_png};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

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
            let start = art.len() / 16;
            ensure!(start + 16 <= 256, "Route 17 trail block capacity");
            let bank_data = self.tilesets.get_mut(bank).context("Border Pines bank")?;
            let glyphs = files
                .get_mut(&format!("gfx/tilesets/{bank}.2bpp"))
                .context("Border Pines glyphs")?;
            glyphs[6 * 16..7 * 16].copy_from_slice(&donor);
            let png = native_tile_png::from_2bpp(glyphs)?;
            files.insert(format!("gfx/tilesets/{bank}.png"), png);
            let art = files.get_mut(&key).context("Border Pines metatiles")?;
            bank_data.palette_map[6] = palette;
            // Two-subtile gravel tread; continuous branches follow the
            // authored junctions. A grass verge softens the silhouette
            // while all four movement quadrants remain walkable.
            for mask in 0u8..16 {
                let mut drawing = [
                    224, 225, 224, 224, 225, 224, 225, 225, 224, 225, 225, 225, 226, 225, 225, 224,
                ];
                for y in 0..4 {
                    for x in 0..4 {
                        if ((1..=2).contains(&x) && (1..=2).contains(&y))
                            || ((1..=2).contains(&x)
                                && ((y == 0 && mask & 1 != 0) || (y == 3 && mask & 4 != 0)))
                            || ((1..=2).contains(&y)
                                && ((x == 3 && mask & 2 != 0) || (x == 0 && mask & 8 != 0)))
                        {
                            drawing[y * 4 + x] = 6;
                        }
                    }
                }
                art.extend(drawing);
                let id = start + usize::from(mask);
                ensure!(
                    bank_data
                        .collision
                        .insert(format!("{id:02x}"), vec!["FLOOR".to_owned(); 4])
                        .is_none(),
                    "occupied trail block"
                );
            }
            files.insert(
                format!("data/tilesets/{bank}.json"),
                serde_json::to_vec(&bank_data.collision)?,
            );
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
            let bank = room.attributes.tileset_name.as_str();
            let width = usize::from(room.attributes.width);
            let height = usize::from(room.attributes.height);
            ensure!(
                width == 32 && sites.iter().all(|&(x, y)| x < width && y < height),
                "late route geometry changed"
            );
            let collision = &self.tilesets[bank].collision;
            let trail_start = files[&format!("data/tilesets/{bank}_metatiles.bin")].len() / 16 - 16;
            let path: BTreeSet<_> = sites.iter().copied().collect();
            let clearings: &[(usize, usize)] = if name == "MnR17C00R00" {
                &[(20, 14), (20, 15), (20, 16), (22, 11)]
            } else {
                &[]
            };
            let current = room.blocks.clone();
            for &(x, y) in sites {
                let index = y * width + x;
                let id = current[index];
                let row = &collision[&format!("{id:02x}")];
                let clearing = clearings.contains(&(x, y));
                if clearing {
                    ensure!(
                        row.iter().all(|v| v == "WALL"),
                        "dry ridge clearing was not a full forest cell"
                    );
                } else if !row.iter().all(|v| v == "FLOOR") {
                    continue;
                }
                // Retain all signs, landmark footprints, hidden items and
                // trainers' original movement surfaces.
                if room
                    .events
                    .bg_events
                    .iter()
                    .any(|e| (usize::from(e.x / 2), usize::from(e.y / 2)) == (x, y))
                    || room
                        .events
                        .warps
                        .iter()
                        .any(|e| (usize::from(e.x / 2), usize::from(e.y / 2)) == (x, y))
                {
                    continue;
                }
                let use_bank = matches!(bank, BORDER | SOUTH);
                if !use_bank {
                    // R13 has a native sand block. Branch trails use that
                    // existing sheet rather than changing winter palette.
                    if id == 0x83 {
                        room.blocks[index] = 1;
                    }
                    continue;
                }
                let mask = u8::from(y == 0 || path.contains(&(x, y - 1)))
                    | (u8::from(path.contains(&(x + 1, y))) << 1)
                    | (u8::from(y + 1 == height || path.contains(&(x, y + 1))) << 2)
                    | (u8::from(x > 0 && path.contains(&(x - 1, y))) << 3);
                room.blocks[index] = u16::try_from(trail_start + usize::from(mask))?;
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
