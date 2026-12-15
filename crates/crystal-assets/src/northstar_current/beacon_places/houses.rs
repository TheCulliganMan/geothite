//! Keep each original private tileset. Its bench tops, display cases and
//! planters already have both native illustrations and 3D furniture models.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_town_geometry as geometry;
use crate::grand_marais_modpack::authoring;
use crate::northstar_current;
use crate::northstar_lair_authoring as events;
use crate::{CompiledGamePack, MapModule};

const PLANS: &str =
    include_str!("../../../../../planning/minnesota/revisions/beacon-v01/places.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    rows: [String; 4],
    pub(super) display: [u16; 2],
}

pub(super) fn plans() -> Result<BTreeMap<String, Plan>> {
    let rooms: BTreeMap<String, Plan> = serde_json::from_str(PLANS)?;
    ensure!(rooms.len() == 20, "incomplete Twin Cities room plans");
    Ok(rooms)
}

pub(super) fn install(pack: &mut CompiledGamePack, pages: &Value) -> Result<()> {
    let mut layouts = BTreeSet::new();
    for (id, plan) in plans()? {
        let old = pack.data.maps.get(&id).context("Twin Cities room")?;
        ensure!(
            old.attributes.tileset_name.starts_with("mn_home_house_")
                && (old.attributes.width, old.attributes.height) == (4, 4)
                && old.events.bg_events.is_empty()
                && old.events.coord_events.is_empty()
                && old.script_block_changes.is_empty(),
            "changed house template in {id}"
        );
        let mut room = old.clone();
        let width = plan.rows[0].split_whitespace().count();
        ensure!(
            width >= 4
                && plan
                    .rows
                    .iter()
                    .all(|row| row.split_whitespace().count() == width),
            "invalid layout in {id}"
        );
        authoring::blocks(&mut room, u16::try_from(width)?, 4, &plan.rows.join("\n"))?;
        // The private bank illustrates only the original block addresses.
        ensure!(
            room.blocks.iter().all(|b| old.blocks.contains(b)),
            "unpainted furniture in {id}"
        );
        for y in 0..8 {
            for x in 0..8 {
                let before = geometry::kind(pack, old, [x, y])?;
                let after = geometry::kind(pack, &room, [x, y])?;
                ensure!(
                    before == after || (before == "WALL" && after == "FLOOR"),
                    "{id} would displace a saved position or fixture at {x},{y}"
                );
            }
        }
        let label = format!("{id}Display");
        northstar_current::dialogue(&mut room, pages)?;
        events::read(&mut room, plan.display, &label);
        northstar_current::put(
            &mut room,
            &label,
            vec![authoring::command("jumptext", &[&format!("{label}Text")])],
        )?;
        let layout = verify(pack, &room, plan.display)?;
        ensure!(layouts.insert(layout), "repeated layout in {id}");
        pack.data.maps.insert(id, room);
    }
    Ok(())
}

// Include the physical routing, but ignore differences between drawings or
// types of furniture. Walk through neither residents nor the exit carpet.
pub(super) fn verify(
    pack: &CompiledGamePack,
    room: &MapModule,
    display: [u16; 2],
) -> Result<BTreeSet<[u16; 2]>> {
    let id = &room.id;
    let entry = room.events.warps.get(2).context("room arrival")?;
    let reached = geometry::reachable(pack, room, [entry.x, entry.y], false)?;
    let mut floor = BTreeSet::new();
    for y in 0..room.attributes.height * 2 {
        for x in 0..room.attributes.width * 2 {
            if geometry::kind(pack, room, [x, y])? == "FLOOR" {
                floor.insert([x, y]);
                ensure!(
                    reached.contains(&[x, y]) || room.objects.iter().any(|o| (o.x, o.y) == (x, y)),
                    "isolated floor in {id} at {x},{y}"
                );
            }
        }
    }
    let approachable = |[x, y]: [u16; 2]| {
        reached
            .iter()
            .any(|tile| floor.contains(tile) && tile[0].abs_diff(x) + tile[1].abs_diff(y) == 1)
    };
    ensure!(
        floor.contains(&[entry.x, entry.y])
            && room
                .events
                .warps
                .iter()
                .all(|w| reached.contains(&[w.x, w.y]))
            && room.objects.iter().all(|o| approachable([o.x, o.y]))
            && geometry::kind(pack, room, display)? == "WALL"
            && approachable(display),
        "lost exit, resident or display in {id}"
    );
    Ok(floor)
}
