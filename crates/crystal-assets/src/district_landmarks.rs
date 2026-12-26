//! Expand existing landmarks without moving any old event or walkable tile.
use crate::GameDataSet;
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::timber_interiors::district_landmarks::PLANS;
use crate::trainer_rematches::command as op;
use anyhow::{Context, Result, ensure};
use serde_json::json;

impl GameDataSet {
    pub fn materialize_district_landmarks(&mut self) -> Result<()> {
        for plan in PLANS.iter() {
            let Some(mut room) = self.maps.get(&plan.map).cloned() else {
                continue;
            };
            if room.attributes.tileset_name != plan.bank
                || room.attributes.width != plan.old_width
                || room.attributes.height != plan.height
                || room.blocks != plan.old_blocks
            {
                continue;
            }
            let ow = usize::from(plan.old_width);
            let nw = usize::from(plan.width);
            let h = usize::from(plan.height);
            ensure!(
                ow < nw
                    && plan.old_blocks.len() == ow * h
                    && plan.blocks.len() == nw * h
                    && room.script_block_changes.is_empty(),
                "landmark source size or scripted blocks {}",
                plan.map
            );
            let tiles = &self.tilesets[&plan.bank].collision;
            for y in 0..h {
                for x in 0..ow {
                    let a = plan.old_blocks[y * ow + x];
                    let b = plan.blocks[y * nw + x];
                    if a != b {
                        ensure!(
                            tiles
                                .get(&format!("{a:02x}"))
                                .is_some_and(|c| c.as_slice() == ["WALL"; 4])
                                && tiles
                                    .get(&format!("{b:02x}"))
                                    .is_some_and(|c| c.as_slice() == ["FLOOR"; 4]),
                            "landmark old movement at {x},{y} in {}",
                            plan.map
                        );
                    }
                }
            }
            let mut rows: Vec<_> = room
                .map_event_section_commands
                .iter()
                .map(|r| json!({"command":r.command,"args":r.args}))
                .collect();
            let index = rows
                .iter()
                .position(|r| r["command"] == "def_object_events")
                .context("landmark object section")?;
            let mut signs = Vec::new();
            for (n, sign) in plan.signs.iter().enumerate() {
                let [x, y] = sign.at;
                ensure!(
                    usize::from(x) >= ow * 2 && usize::from(x) < nw * 2 && usize::from(y) < h * 2,
                    "landmark annex sign outside new wing {}",
                    plan.map
                );
                let label = format!("{}LandmarkRead{n}", plan.map);
                let text_label = format!("{label}Text");
                ensure!(
                    !room.scripts.contains_key(&label) && !room.scripts.contains_key(&text_label),
                    "landmark script collision"
                );
                room.scripts
                    .insert(label.clone(), json!([op("jumptext", &[&text_label])]));
                room.scripts.insert(
                    text_label,
                    compile(
                        &sign
                            .pages
                            .iter()
                            .cloned()
                            .map(|lines| AuthoredDialoguePage { lines })
                            .collect::<Vec<_>>(),
                    )?,
                );
                signs.push(op(
                    "bg_event",
                    &[&x.to_string(), &y.to_string(), "BGEVENT_READ", &label],
                ));
            }
            rows.splice(index..index, signs);
            room.attributes.width = plan.width;
            room.blocks = plan.blocks.clone();
            let constant = room
                .attributes
                .map_constant
                .clone()
                .context("landmark map constant")?;
            self.runtime_map_metadata
                .get_mut(&constant)
                .context("landmark metadata")?
                .width = plan.width;
            self.map_dimensions
                .insert(constant, json!({"width":plan.width,"height":plan.height}));
            self.map_attributes
                .insert(plan.map.clone(), room.attributes.clone());
            self.publish_street(room, rows)?;
        }
        Ok(())
    }
}
