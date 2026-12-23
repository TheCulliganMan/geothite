//! Minneapolis rooms on the installed Headwaters sheets.
//!
//! Reuse complete metatiles from each existing bank. New space opens beyond the old vestibule,
//! keeping every saved coordinate, actor, return mat and script address.
//! No changes to a tileset's shared collision table are necessary.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{Collection, Interior, PublicRoom};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};
use serde_json::{Value, json};

const MILL_CLINIC: &str = "MnMinneapolisMillPokecenter1F";

impl Collection {
    // The mill gets its own plan over the same working machine, counter
    // and PC. It is materialized after the installed maps are loaded.
    pub(super) fn foyer(&self, name: &str) -> Option<&PublicRoom> {
        self.public.get(match name {
            MILL_CLINIC => "MnMinneapolisPokecenter1F",
            _ => name,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    bank: String,
    palette: String,
    #[serde(default)]
    installed: Vec<Vec<u16>>,
    // Grand landmarks may extend south of the old entrance vestibule.
    #[serde(default)]
    deep: bool,
    #[serde(default)]
    visitors: Vec<Visitor>,
    blocks: Vec<Vec<u16>>,
    drawing: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Visitor {
    tile: [u16; 2],
    sprite: String,
    script: String,
    lines: Vec<String>,
}

fn visitors(map: &mut MapModule, plans: &[Visitor]) -> Result<BTreeMap<String, Value>> {
    let mut scripts = BTreeMap::new();
    if plans.is_empty() {
        return Ok(scripts);
    }
    let actor = map.objects.first().context("landmark actor model")?.clone();
    let event = map
        .map_event_section_commands
        .iter()
        .find(|e| e.command == "object_event" && e.args.len() == 13)
        .context("landmark event model")?
        .clone();
    for plan in plans {
        let [x, y] = plan.tile;
        ensure!(
            !map.objects.iter().any(|a| a.x == x && a.y == y)
                && !map.events.warps.iter().any(|a| a.x == x && a.y == y)
                && !map.events.bg_events.iter().any(|a| a.x == x && a.y == y)
                && !map.events.coord_events.iter().any(|a| a.x == x && a.y == y)
                && !map.scripts.contains_key(&plan.script),
            "landmark visitor conflicts with an existing event"
        );
        let label = format!("{}Text", plan.script);
        scripts.insert(
            plan.script.clone(),
            json!([command("jumptextfaceplayer", &[&label])]),
        );
        let mut words = Vec::new();
        for (i, line) in plan.lines.iter().enumerate() {
            ensure!(
                !line.is_empty() && line.chars().count() <= 18 && !line.contains('"'),
                "landmark text width"
            );
            let code = if i == 0 {
                "text"
            } else if i % 2 == 0 {
                "para"
            } else {
                "line"
            };
            words.push(command(code, &[&format!("\"{line}\"")]));
        }
        words.push(command("done", &[]));
        scripts.insert(label, Value::Array(words));
        let mut npc = actor.clone();
        npc.x = x;
        npc.y = y;
        npc.sprite = plan.sprite.clone();
        npc.script = plan.script.clone();
        npc.object_identifier = Some(plan.script.clone());
        npc.spritemovedata = "SPRITEMOVEDATA_STANDING_DOWN".into();
        npc.move_range_x = 0;
        npc.move_range_y = 0;
        npc.radius = 0;
        npc.label = None;
        npc.object_type = "OBJECTTYPE_SCRIPT".into();
        npc.hram_x = -1;
        npc.hram_y = -1;
        npc.event_flag = "-1".into();
        npc.sightline_direction_override = None;
        let mut row = event.clone();
        row.args = vec![
            x.to_string(),
            y.to_string(),
            npc.sprite.clone(),
            npc.spritemovedata.clone(),
            "0".into(),
            "0".into(),
            "-1".into(),
            "-1".into(),
            npc.pal.to_string(),
            "OBJECTTYPE_SCRIPT".into(),
            "0".into(),
            npc.script.clone(),
            "-1".into(),
        ];
        row.command_index = map.map_event_section_commands.len();
        map.objects.push(npc);
        map.map_event_section_commands.push(row);
    }
    map.script_object_commands
        .extend(crate::parse_script_object_commands(&map.id, &scripts)?);
    map.script_text_commands
        .extend(crate::parse_script_text_commands(&map.id, &scripts)?);
    map.script_text_bodies
        .extend(crate::parse_script_text_bodies(&map.id, &scripts)?);
    map.script_runtime_commands
        .extend(crate::parse_script_runtime_commands(&map.id, &scripts)?);
    map.script_control_commands
        .extend(crate::parse_script_control_commands(&map.id, &scripts)?);
    map.scripts.extend(scripts.clone());
    Ok(scripts)
}

impl Plan {
    // The three shops slide whole shelf blocks along the same row. Keep the
    // native merchandise interaction on the same face of each display.
    fn moved_shelf(&self, y: usize, id: u16) -> bool {
        if !matches!(
            self.bank.as_str(),
            "mn_shop_minneapolissouthmarket"
                | "mn_shop_minneapolissupplycoop"
                | "mn_shop_minneapolisgardenshop"
        ) {
            return false;
        }
        let old = &self.installed[y];
        let new = &self.blocks[y];
        old.iter().filter(|&&block| block == id).count() == 1
            && new.iter().filter(|&&block| block == id).count() == 1
            && old
                .iter()
                .zip(new)
                .any(|(&from, &to)| from == id && to != id)
    }

    fn matches(rows: &[Vec<u16>], width: usize, blocks: &[u16]) -> bool {
        rows.first().is_some_and(|row| row.len() == width)
            && rows.iter().flatten().copied().eq(blocks.iter().copied())
    }

    pub(super) fn fits(&self, bank: &str, width: usize, blocks: &[u16]) -> bool {
        self.bank == bank && Self::matches(&self.blocks, width, blocks)
    }

    pub(super) fn project(
        &'static self,
        art: &'static Collection,
        name: &str,
        mut interior: Option<Interior>,
    ) -> Option<Interior> {
        let stride = self.blocks[0].len() * 2;
        if art.foyer(name).is_some() && interior.is_none() && !self.deep {
            return None;
        }
        let home = art.rooms.get(name);
        let room = interior.get_or_insert_with(|| Interior {
            sheet: home.map(|room| room.sheet_id(name)),
            cells: vec![None; stride * self.drawing.len()],
        });
        for (y, row) in self.drawing.iter().enumerate() {
            for (x, tile) in row.split_ascii_whitespace().enumerate() {
                // The public plan owns the original foyer, including its services.
                if tile == "." {
                    continue;
                }
                let (palette, tile) = tile.split_once(':').unwrap_or((&self.palette, tile));
                let mut block = self.blocks[y / 2][x / 2];
                if let Some(home) = home {
                    // Private split IDs address drawings, not additional shapes.
                    let first = if home.source == "house" { 65 } else { 64 };
                    if block >= first {
                        let detail = home.details.get(usize::from(block - first))?;
                        block = u16::from_str_radix(&detail.2, 16).ok()?;
                    }
                }
                let cell = &mut room.cells[y * stride + x];
                if name == MILL_CLINIC {
                    if let Some(existing) = cell {
                        existing.set_classic(art, tile, palette)?;
                    } else {
                        *cell = Some(art.classic_cell(tile, block, palette)?);
                    }
                } else {
                    *cell = Some(art.cell(tile, block, palette)?);
                }
            }
        }
        interior
    }
}

pub(super) fn load(art: &Collection) -> Result<BTreeMap<String, Plan>> {
    let plans: BTreeMap<String, Plan> = serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/rooms-v01/minneapolis.json"
    ))?;
    for (name, plan) in &plans {
        let width = plan.blocks.first().context("empty Minneapolis room")?.len();
        let height = plan.blocks.len();
        let original = plan.installed.first().map_or(width, Vec::len);
        ensure!(
            (name.starts_with("MnMinneapolis") || name == "MnStPaulCapitolHall")
                && art.palettes.contains_key(&plan.palette)
                && original > 0
                && original <= width
                && (plan.installed.is_empty()
                    || plan.installed.len() == height
                    || (plan.deep && plan.installed.len() < height))
                && plan.installed.iter().all(|row| row.len() == original)
                && plan.blocks.iter().all(|row| row.len() == width)
                && plan.drawing.len() == height * 2,
            "invalid Minneapolis plan for {name}"
        );
        for row in &plan.drawing {
            ensure!(
                row.split_ascii_whitespace().count() == width * 2
                    && row.split_ascii_whitespace().all(|tile| {
                        {
                            let (palette, tile) =
                                tile.split_once(':').unwrap_or((&plan.palette, tile));
                            art.palettes.contains_key(palette) && art.tiles.contains_key(tile)
                        }
                        || (tile == "." && art.foyer(name).is_some())
                    }),
                "invalid furniture in {name} row {row}"
            );
        }
    }
    Ok(plans)
}

pub(super) fn install(data: &mut GameDataSet, art: &Collection) -> Result<()> {
    for (name, plan) in &art.minneapolis {
        let Some(map) = data.maps.get_mut(name) else {
            continue;
        };
        let width = usize::from(map.attributes.width);
        if plan.installed.is_empty()
            || map.attributes.tileset_name != plan.bank
            || usize::from(map.attributes.height) != plan.installed.len()
            || !Plan::matches(&plan.installed, width, &map.blocks)
            || !map.script_block_changes.is_empty()
            || !map.attributes.connections.is_empty()
        {
            continue;
        }
        // Refuse a replacement bank that moves a fixture onto old floor,
        // changes a service or introduces a warp in a new bay.
        let bank = data
            .tilesets
            .get(&plan.bank)
            .context("Minneapolis tileset")?;
        let allowed = plan.blocks.iter().enumerate().all(|(y, row)| {
            row.iter().enumerate().all(|(x, id)| {
                let Some(next) = bank.collision.get(&format!("{id:02x}")) else {
                    return false;
                };
                let Some(old) = plan.installed.get(y).and_then(|r| r.get(x)) else {
                    return next.len() == 4
                        && next.iter().all(|cell| {
                            matches!(cell.as_str(), "WALL" | "FLOOR")
                                || (cell == "MART_SHELF" && plan.moved_shelf(y, *id))
                        });
                };
                let Some(previous) = bank.collision.get(&format!("{old:02x}")) else {
                    return false;
                };
                // The two ends of the stage apron formerly dropped into a
                // one-way ledge. Keep the center drop behind the keyboard.
                let stage_end = name == "MnMinneapolisMusicRoom" && y == 1 && matches!(x, 0 | 5);
                previous.len() == 4
                    && next.len() == 4
                    && previous.iter().zip(next).all(|(a, b)| {
                        a == b
                            || (a == "WALL" && b == "MART_SHELF" && plan.moved_shelf(y, *id))
                            || (b == "FLOOR"
                                && (a == "WALL"
                                    || (stage_end && a == "HOP_DOWN")
                                    || (a == "MART_SHELF" && plan.moved_shelf(y, *old))))
                    })
            })
        });
        if !allowed {
            continue;
        }
        for visitor in &plan.visitors {
            let [x, y] = visitor.tile.map(usize::from);
            let id = plan
                .blocks
                .get(y / 2)
                .and_then(|r| r.get(x / 2))
                .context("landmark visitor outside map")?;
            ensure!(
                bank.collision[&format!("{id:02x}")][y % 2 * 2 + x % 2] == "FLOOR",
                "landmark visitor must stand on floor"
            );
        }
        let width = u16::try_from(plan.blocks[0].len())?;
        let height = u16::try_from(plan.blocks.len())?;
        let bytes = plan
            .blocks
            .iter()
            .flatten()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        map.blocks = bytes.iter().copied().map(u16::from).collect();
        map.attributes.width = width;
        map.attributes.height = height;
        let additions = visitors(map, &plan.visitors)?;
        data.map_scripts.extend(additions);
        if let Some(attributes) = data.map_attributes.get_mut(name) {
            attributes.width = width;
            attributes.height = height;
        }
        if let Some(label) = &map.attributes.blocks_label {
            data.map_blocks
                .insert(label.clone(), crate::encode_base64_bytes(&bytes));
        }
        if let Some(constant) = &map.attributes.map_constant {
            if let Some(size) = data.map_dimensions.get_mut(constant) {
                size["width"] = width.into();
                size["height"] = height.into();
            }
            if let Some(meta) = data.runtime_map_metadata.get_mut(constant) {
                meta.width = width;
                meta.height = height;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod landmark_tests {
    use super::*;

    #[test]
    fn grand_landmark_plans_are_complete_and_keep_the_original_addresses() -> Result<()> {
        let art = super::super::drawings()?;
        for (name, w, h) in [
            ("MnMinneapolisGrainExchange", 13, 8),
            ("MnMinneapolisFoundryMuseum", 12, 8),
            ("MnMinneapolisCommunityLibrary", 13, 9),
            ("MnStPaulCapitolHall", 15, 9),
        ] {
            let plan = &art.minneapolis[name];
            assert!(plan.deep);
            assert_eq!(plan.blocks.len(), h);
            assert_eq!(plan.blocks[0].len(), w);
            assert_eq!(plan.visitors.len(), 2);
            for visitor in &plan.visitors {
                assert!(visitor.lines.iter().all(|line| line.chars().count() <= 18));
                let [x, y] = visitor.tile.map(usize::from);
                assert!(x / 2 >= plan.installed[0].len() || y / 2 >= plan.installed.len());
            }
        }
        Ok(())
    }
}
