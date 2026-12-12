//! Distinctive workplaces and residences on the existing Northstar street doors.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, LoadedCompiledGamePack, MapModule};
use crate::{authored_town_geometry, northstar_cave_overhaul};

#[path = "northstar_everyday/art.rs"]
mod art;

const PLANS: [&str; 4] = [
    include_str!("../../../planning/minnesota/revisions/everyday-v01/city.json"),
    include_str!("../../../planning/minnesota/revisions/everyday-v01/stalls.json"),
    include_str!("../../../planning/minnesota/revisions/everyday-v01/outfitters.json"),
    include_str!("../../../planning/minnesota/revisions/everyday-v01/neighbors.json"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    source: String,
    palette: String,
    before: Vec<String>,
    after: Vec<String>,
    paint: BTreeMap<String, [String; 4]>,
}

fn plans() -> Result<BTreeMap<String, Plan>> {
    let mut plans = BTreeMap::new();
    for file in PLANS {
        let rooms: BTreeMap<String, Plan> = serde_json::from_str(file)?;
        for (name, plan) in rooms {
            ensure!(
                name.starts_with("Mn")
                    && !name.ends_with("Mart")
                    && matches!(
                        plan.source.as_str(),
                        "house" | "traditional_house" | "game_corner" | "mart"
                    )
                    && plans.insert(name.clone(), plan).is_none(),
                "unexpected or repeated interior {name}"
            );
        }
    }
    Ok(plans)
}

fn blocks(rows: &[String], width: u16, height: u16) -> Result<Vec<u16>> {
    ensure!(rows.len() == usize::from(height), "room height changed");
    let mut result = Vec::new();
    for row in rows {
        let cells = row.split_ascii_whitespace();
        ensure!(
            cells.clone().count() == usize::from(width),
            "room width changed"
        );
        for cell in cells {
            result.push(u16::from(u8::from_str_radix(cell, 16)?));
        }
    }
    Ok(result)
}

/// Builds a separate, local Northstar edition with the authored floor plans.
///
/// Each private sheet keeps the original house or shop block addresses for
/// the 3D furniture models. No scripts, warps, actors or inventories change.
/// Old saves can be standing inside new furniture, so this edition starts
/// in a separate save namespace without importing checkpoints.
///
/// # Errors
/// Rejects stale room geometry, invalid art, inaccessible events or services,
/// duplicate layouts and invalid compiled content.
pub fn build_northstar_everyday(parent: &LoadedCompiledGamePack) -> Result<CompiledGamePack> {
    let drawings = art::Drawings::load()?;
    let mut pack = parent.pack().clone();
    let mut layouts = BTreeSet::new();
    for (name, plan) in plans()? {
        let old = parent
            .pack()
            .data
            .maps
            .get(&name)
            .context("missing interior")?;
        install(&mut pack, old, &plan, &drawings).with_context(|| format!("refitting {name}"))?;
        let new = &pack.data.maps[&name];
        let shape =
            validate(&pack, old, new, &plan.source).with_context(|| format!("checking {name}"))?;
        ensure!(
            layouts.insert((new.attributes.width, shape)),
            "duplicate layout in {name}"
        );
    }
    pack.report.manifests.push("northstar-everyday-v1".into());
    pack.runtime_files
        .remove("data/northstar-save-compatibility.json");
    pack.identity = crate::derive_compiled_game_pack_identity_from_manifest(
        pack.format_version,
        &pack.data,
        &pack.audio_manifest,
        &pack.runtime_files,
        &pack.report,
    )?;
    crate::verify_compiled_game_pack_for_runtime(&pack)?;
    Ok(pack)
}

fn install(
    pack: &mut CompiledGamePack,
    old: &MapModule,
    plan: &Plan,
    drawings: &art::Drawings,
) -> Result<()> {
    let a = &old.attributes;
    let before = blocks(&plan.before, a.width, a.height)?;
    let after = blocks(&plan.after, a.width, a.height)?;
    let family = if plan.source == "mart" {
        "mn_shop".to_owned()
    } else {
        format!("mn_home_{}", plan.source)
    };
    let local = old
        .id
        .strip_prefix("Mn")
        .context("regional room")?
        .to_ascii_lowercase();
    let painted = format!("{family}_{local}");
    ensure!(
        a.environment.as_deref() == Some("INDOOR")
            && a.connections.is_empty()
            && old.script_block_changes.is_empty()
            && old.script_movements.is_empty()
            && old.events.coord_events.is_empty()
            && old.blocks.len() == before.len(),
        "room has scripted geometry or movement"
    );
    let original = pack
        .data
        .tilesets
        .get(&plan.source)
        .context("source sheet")?;
    if a.tileset_name == painted {
        // The room-art edition splits individual drawings. All four collision
        // quadrants must still match the original plan at each address.
        let current = pack.data.tilesets.get(&painted).context("painted sheet")?;
        for (id, base) in old.blocks.iter().zip(&before) {
            let cells = original
                .collision
                .get(&format!("{base:02x}"))
                .context("base block")?;
            ensure!(
                current.collision.get(&format!("{id:02x}")) == Some(cells),
                "stale painted room"
            );
        }
    } else {
        ensure!(
            a.tileset_name == plan.source && old.blocks == before,
            "stale room"
        );
    }

    let keys = after
        .iter()
        .copied()
        .chain([u16::from(a.border_block)])
        .map(|b| format!("{b:02x}"))
        .collect::<BTreeSet<_>>();
    ensure!(
        keys.iter().eq(plan.paint.keys()),
        "incomplete room or border drawing"
    );
    let bank = format!("{family}_everyday_{local}");
    drawings.install(pack, plan, &bank)?;

    // Keep the compiled split payloads in sync without rebuilding any script
    // labels shared with other maps.
    let label = a.blocks_label.as_ref().context("room blocks label")?;
    ensure!(
        !pack.data.maps.values().any(|other| {
            other.id != old.id && other.attributes.blocks_label.as_ref() == Some(label)
        }),
        "shared room blocks"
    );
    let bytes = after
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    *pack
        .data
        .map_blocks
        .get_mut(label)
        .context("encoded blocks")? = crate::encode_base64_bytes(&bytes);
    let map = pack.data.maps.get_mut(&old.id).context("compiled room")?;
    map.blocks = after;
    map.attributes.tileset_name.clone_from(&bank);
    pack.data
        .map_attributes
        .get_mut(&old.id)
        .context("compiled attributes")?
        .tileset_name = bank;
    northstar_cave_overhaul::validate_native_art(pack, &pack.data.maps[&old.id])
}

fn adjacent([x, y]: [u16; 2]) -> impl Iterator<Item = [u16; 2]> {
    [
        x.checked_sub(1).map(|x| [x, y]),
        y.checked_sub(1).map(|y| [x, y]),
        Some([x + 1, y]),
        Some([x, y + 1]),
    ]
    .into_iter()
    .flatten()
}

// Older doors arrive on a carpet. Some newer doors point to a separate
// interior landing. In both cases the return must be just outside the door.
fn validate_door(
    pack: &CompiledGamePack,
    room: &MapModule,
    exterior: &str,
    return_index: u16,
    reachable: &BTreeSet<[u16; 2]>,
) -> Result<()> {
    let street = pack
        .data
        .maps
        .values()
        .find(|m| m.attributes.map_constant.as_deref() == Some(exterior))
        .context("missing street")?;
    let outside = street
        .events
        .warps
        .iter()
        .find(|w| w.index == return_index)
        .context("missing street landing")?;
    let position = [outside.x, outside.y];
    ensure!(
        authored_town_geometry::kind(pack, street, position)? == "FLOOR"
            && !street.objects.iter().any(|o| [o.x, o.y] == position),
        "blocked street landing"
    );
    let constant = room
        .attributes
        .map_constant
        .as_deref()
        .context("room constant")?;
    let door = street
        .events
        .warps
        .iter()
        .find(|w| {
            w.target_map_constant == constant
                && w.x == outside.x
                && w.y.checked_add(1) == Some(outside.y)
        })
        .context("missing entrance above landing")?;
    ensure!(
        authored_town_geometry::kind(pack, street, [door.x, door.y])? == "DOOR",
        "missing door collision"
    );
    let index = u16::try_from(door.target_warp_id)?;
    ensure!(
        room.events
            .warps
            .iter()
            .any(|w| w.index == index && reachable.contains(&[w.x, w.y])),
        "entrance misses the reachable room"
    );
    Ok(())
}

fn validate(
    pack: &CompiledGamePack,
    old: &MapModule,
    map: &MapModule,
    source: &str,
) -> Result<Vec<String>> {
    let kind = |p| authored_town_geometry::kind(pack, map, p);
    let previous = |p| authored_town_geometry::kind(pack, old, p);
    let door = map.events.warps.first().context("missing return warp")?;
    let start = [door.x, door.y.checked_sub(1).context("missing doorstep")?];
    let occupied: BTreeSet<_> = map.objects.iter().map(|o| [o.x, o.y]).collect();
    ensure!(occupied.len() == map.objects.len(), "overlapping actors");
    ensure!(
        kind(start)? == "FLOOR" && !occupied.contains(&start),
        "blocked doorstep"
    );
    let reachable = authored_town_geometry::reachable(pack, map, start, false)?;
    let earlier = authored_town_geometry::reachable(pack, old, start, false)?;
    let free = |p| reachable.contains(&p) && kind(p).ok() == Some("FLOOR");
    let mut shape = Vec::new();
    let mut changed = false;
    for y in 0..map.attributes.height * 2 {
        for x in 0..map.attributes.width * 2 {
            let p = [x, y];
            let from = previous(p)?;
            let to = kind(p)?;
            shape.push(to.to_owned());
            changed |= (from == "FLOOR") != (to == "FLOOR");
            if to == "FLOOR" {
                ensure!(occupied.contains(&p) || free(p), "isolated floor {p:?}");
            }
            // The copied grandstand had a continuous one-way drop above
            // the keyboard. The rehearsal stage has level side aisles.
            if map.id == "MnMinneapolisMusicRoom" && y == 3 && from == "HOP_DOWN" {
                ensure!(to == "FLOOR", "blocked rehearsal stage");
            } else if !matches!(from, "FLOOR" | "WALL" | "MART_SHELF" | "COUNTER") {
                ensure!(from == to, "lost {from} at {p:?}");
                if adjacent(p).any(|q| earlier.contains(&q)) {
                    ensure!(adjacent(p).any(free), "blocked {from} at {p:?}");
                }
            }
        }
    }
    ensure!(changed, "same furniture footprint");
    for warp in &map.events.warps {
        let p = [warp.x, warp.y];
        ensure!(
            kind(p)? == previous(p)? && reachable.contains(&p),
            "blocked warp {p:?}"
        );
        if kind(p)? == "WARP_CARPET_DOWN" {
            ensure!(
                warp.y > 0 && free([warp.x, warp.y - 1]),
                "blocked exit {p:?}"
            );
            validate_door(
                pack,
                map,
                &warp.target_map_constant,
                u16::try_from(warp.target_warp_id)?,
                &reachable,
            )?;
        }
    }
    for event in &map.events.bg_events {
        let p = [event.x, event.y];
        ensure!(
            previous(p)? == kind(p)? && adjacent(p).any(free),
            "blocked sign {p:?}"
        );
    }
    for (index, actor) in map.objects.iter().enumerate() {
        let p = [actor.x, actor.y];
        ensure!(kind(p)? == "FLOOR", "furniture under {}", actor.script);
        if index == 0 && map.id == "MnMinneapolisCommunityKitchen" {
            ensure!(
                p == [7, 3] && kind([6, 3])? == "COUNTER" && free([5, 3]),
                "lost kitchen service"
            );
        } else if index == 0
            && (source == "mart"
                || matches!(
                    map.id.as_str(),
                    "MnMinneapolisToolWorkshop"
                        | "MnMinneapolisArrivalInfo"
                        | "MnMinneapolisCouriersDesk"
                ))
        {
            ensure!(
                kind([actor.x + 1, actor.y])? == "COUNTER" && free([actor.x + 2, actor.y]),
                "lost counter interaction with {}",
                actor.script
            );
        } else {
            ensure!(adjacent(p).any(free), "cannot approach {}", actor.script);
        }
    }
    if matches!(
        map.id.as_str(),
        "MnMinneapolisToolWorkshop" | "MnMinneapolisMillForemanHome" | "MnMinneapolisArrivalInfo"
    ) {
        ensure!(
            free([2, 5]) && occupied.contains(&[2, 4]),
            "lost direct host approach"
        );
    }
    if map.id == "MnMinneapolisGrainExchange" {
        ensure!(
            occupied.contains(&[7, 5]) && kind([8, 5])? == "COUNTER" && free([9, 5]),
            "lost clerk window"
        );
    }
    Ok(shape)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use anyhow::{Context, Result};

    use super::{build_northstar_everyday, plans};

    #[test]
    #[ignore = "requires an external Northstar parent in CRYSTAL_EVERYDAY_PARENT"]
    fn everyday_interiors_preserve_events_services_and_other_maps() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("CRYSTAL_EVERYDAY_PARENT").context("parent")?);
        let parent = crate::read_loaded_verified_compiled_game_pack(&path)?;
        let original = parent.pack();
        let updated = build_northstar_everyday(&parent)?;
        let plans = plans()?;
        assert_ne!(
            original.runtime_modpack_id()?,
            updated.runtime_modpack_id()?
        );
        assert_eq!(original.audio_manifest, updated.audio_manifest);
        assert_eq!(original.data.maps.len(), updated.data.maps.len());
        assert_eq!(original.data.map_scripts, updated.data.map_scripts);
        assert_eq!(original.data.npcs, updated.data.npcs);
        for (id, old) in &original.data.maps {
            let new = &updated.data.maps[id];
            if !plans.contains_key(id) {
                assert_eq!(old, new, "unrelated map {id}");
                continue;
            }
            let mut expected = old.clone();
            expected.blocks.clone_from(&new.blocks);
            expected
                .attributes
                .tileset_name
                .clone_from(&new.attributes.tileset_name);
            assert_eq!(&expected, new, "changed scripts, warps or actors in {id}");
            assert_eq!(updated.data.map_attributes[id], new.attributes);
        }
        Ok(())
    }
}
