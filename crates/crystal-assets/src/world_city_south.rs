//! Five walkable public southern district buildings. The reviewed native
//! forest parcels are deliberately wall-only: no existing path is narrowed,
//! no old warp/flag/object is moved, and every new door has a dry approach.
use super::{blocks, cell, install_room, occupied, warp};
use crate::timber_interiors::northern_towns::{DistrictRoom, SOUTH_ROOMS};
use crate::{GameDataSet, MapModule};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

fn terrain<'a>(data: &'a GameDataSet, city: &MapModule, x: u16, y: u16) -> Result<&'a str> {
    ensure!(
        x < city.attributes.width * 2 && y < city.attributes.height * 2,
        "southern parcel outside map"
    );
    let index = usize::from(y / 2) * usize::from(city.attributes.width) + usize::from(x / 2);
    let block = city.blocks[index];
    data.tilesets[&city.attributes.tileset_name]
        .collision
        .get(&format!("{block:02x}"))
        .and_then(|v| v.get(usize::from(y % 2 * 2 + x % 2)))
        .map(String::as_str)
        .context("southern parcel collision")
}
fn validate(data: &GameDataSet, city: &MapModule, plan: &DistrictRoom) -> Result<()> {
    let [x, y] = plan.door;
    let left = x.checked_sub(plan.offset).context("facade left")?;
    let top = (y + 1).checked_sub(plan.depth).context("facade top")?;
    ensure!(
        left % 2 == 0
            && top % 2 == 0
            && x % 2 == 1
            && y % 2 == 1
            && (plan.frontage, plan.depth, plan.offset) == (6, 4, 3),
        "southern facade dimensions"
    );
    for ty in top..=y {
        for tx in left..left + plan.frontage {
            ensure!(
                terrain(data, city, tx, ty)? == "WALL" && !occupied(city, tx, ty),
                "{} protected facade tile ({tx},{ty})",
                plan.name
            );
            ensure!(
                !city.objects.iter().any(|o| o.radius > 0
                    && o.x.abs_diff(tx) <= o.radius
                    && o.y.abs_diff(ty) <= o.radius),
                "{} trainer radius at ({tx},{ty})",
                plan.name
            );
        }
    }
    // This street remains exactly as it was. Append only one passive return
    // address and protect both walking columns, even during patrols.
    for ty in y + 1..=y + 2 {
        for tx in x - 1..=x {
            ensure!(
                terrain(data, city, tx, ty)? == "FLOOR" && !occupied(city, tx, ty),
                "{} blocked approach ({tx},{ty})",
                plan.name
            );
        }
    }
    let constant = city
        .attributes
        .map_constant
        .as_deref()
        .context("city constant")?;
    ensure!(
        !data
            .runtime_spawn_points
            .values()
            .any(|s| s.map_constant == constant
                && (left as i16..(left + plan.frontage) as i16).contains(&s.tile_x)
                && (top as i16..=y as i16).contains(&s.tile_y)),
        "{} overlaps prior landing",
        plan.name
    );
    Ok(())
}
fn fill(data: &GameDataSet, city: &mut MapModule, plan: &DistrictRoom) -> Result<()> {
    let [x, y] = plan.door;
    let left = x - plan.offset;
    let top = y + 1 - plan.depth;
    // St Paul uses the native Kanto-derived collision bank; every other
    // southern city uses the corresponding Johto wall/door quartet.
    let (roof, wall, door) = if city.id == "MnStPaul" {
        (0x09, 0x11, 0x02)
    } else {
        (0x08, 0x11, 0x1a)
    };
    for ty in top / 2..=y / 2 {
        for tx in left / 2..(left + plan.frontage) / 2 {
            cell(city, tx, ty, if ty == top / 2 { roof } else { wall });
        }
    }
    cell(city, x / 2, y / 2, door);
    for ty in top..=y {
        for tx in left..left + plan.frontage {
            ensure!(
                terrain(data, city, tx, ty)? == if (tx, ty) == (x, y) { "DOOR" } else { "WALL" },
                "{} exact facade mask",
                plan.name
            );
        }
    }
    Ok(())
}
impl GameDataSet {
    pub fn materialize_world_city_south(&mut self) -> Result<()> {
        for plan in SOUTH_ROOMS.iter() {
            if self.maps.contains_key(&plan.name) {
                continue;
            }
            let mut city = self
                .maps
                .get(&plan.town)
                .with_context(|| format!("southern city {}", plan.town))?
                .clone();
            let annex = plan.name == "MnMinneapolisFlowExchange";
            let [x, y] = plan.door;
            let (return_x, return_y) = if annex {
                // The Pulse Lab keeps every original test station/actor. Its
                // former west wall has a visible left carpet leading to the
                // new demonstration wing; the dry aisle receives the return.
                ensure!(
                    city.id == "MnMinneapolisPulseLab"
                        && (x, y) == (0, 5)
                        && terrain(self, &city, x, y)? == "WARP_CARPET_LEFT"
                        && terrain(self, &city, x + 1, y)? == "FLOOR"
                        && !occupied(&city, x, y)
                        && !occupied(&city, x + 1, y),
                    "Pulse Lab annex threshold occupied"
                );
                (x + 1, y)
            } else {
                validate(self, &city, plan)?;
                fill(self, &mut city, plan)?;
                (x, y + 1)
            };
            let constant = city
                .attributes
                .map_constant
                .as_deref()
                .context("city map constant")?
                .to_owned();
            let sidewalk = u16::try_from(city.events.warps.len())?
                .checked_add(2)
                .context("warp capacity")?;
            let mut rows: Vec<_> = city
                .map_event_section_commands
                .iter()
                .map(|r| serde_json::json!({"command":r.command,"args":r.args}))
                .collect();
            let at = rows
                .iter()
                .position(|r| r["command"] == "def_coord_events")
                .context("city warp section")?;
            rows.splice(
                at..at,
                [
                    warp(x, y, &plan.constant, 3),
                    warp(return_x, return_y, &constant, sidewalk),
                ],
            );
            install_room(self, &city, plan, sidewalk)?;
            let payload = Value::Array(rows);
            let id = city.id.clone();
            let event_label = city
                .attributes
                .map_events_label
                .clone()
                .context("city event label")?;
            let block_label = city
                .attributes
                .blocks_label
                .clone()
                .context("city block label")?;
            let previous = city.events.clone();
            city.map_event_section_commands =
                crate::parse_map_event_section_commands(&id, &event_label, &payload)?;
            city.events = crate::parse_map_events(&id, &payload)?;
            ensure!(
                city.events.warps.starts_with(&previous.warps)
                    && city.events.coord_events == previous.coord_events
                    && city.events.bg_events == previous.bg_events,
                "{} changed old event order",
                plan.name
            );
            // Do not recompile the city scripts: runtime cinematic, Fly and
            // side-quest overlays have independently authored typed commands.
            self.map_blocks.insert(block_label, blocks(&city.blocks)?);
            self.map_scripts.insert(event_label, payload);
            self.maps.insert(id, city);
        }
        Ok(())
    }
}
