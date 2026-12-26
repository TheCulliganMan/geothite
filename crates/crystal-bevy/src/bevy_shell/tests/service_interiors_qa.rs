//! Service revision acceptance: actual loaded runtime and production Guide
//! exporter, then production controller input and disposable saves.
use anyhow::{Context, Result, ensure};
use crystal_core::{input::GameButton, models::Dv, world::map::TilePosition};
use serde_json::Value;
use std::{
    collections::{BTreeSet, VecDeque},
    path::PathBuf,
};

use super::super::super::mark_runtime_snapshot_dirty;
use super::super::{r10_gallery, winona};
use super::{badge_trails, interior_life, review_views};

const PLANS: &str =
    include_str!("../../../../../planning/minnesota/revisions/1227-service-interiors/plans.json");
const BASELINE: &str = include_str!("fixtures/service-interiors-2602-events.json");
const VIEWS: &[&str] = &[
    "room-mnminneapolismart",
    "room-mnelymart",
    "room-mnduluthmart",
    "room-mnbemidjimart",
    "room-mnrochesterpokecenter1f",
    "room-mnelypokecenter1f",
    "room-mngrandmaraispokecenter",
    "room-mnminneapolispokecenter1f",
    "room-mnminneapolisbookbinder",
    "room-mnminneapolisprintshop",
    "room-mnstcloudstoneworks",
    "room-mnminneapoliscouriersdesk",
    "room-mnwinonastation",
    "room-mnitascagatehouse",
    "room-mnbrainerdrangerstation",
    "room-mngrandmaraisfieldstation",
];

type Point = (usize, usize);
fn array_u16(value: &Value) -> Vec<u16> {
    serde_json::from_value(value.clone()).expect("authored service blocks")
}

fn floor_flood<F: Fn(Point) -> bool>(
    width: usize,
    height: usize,
    warps: &Value,
    floor: F,
) -> BTreeSet<Point> {
    let neighbors = |(x, y): Point| {
        [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ]
    };
    let inside = |(x, y): Point| x < width && y < height;
    let mut queue = VecDeque::new();
    let mut seen = BTreeSet::new();
    for warp in warps.as_array().expect("baseline warps") {
        let p = (
            warp["x"].as_u64().unwrap() as usize,
            warp["y"].as_u64().unwrap() as usize,
        );
        for q in std::iter::once(p).chain(neighbors(p)) {
            if inside(q) && floor(q) && seen.insert(q) {
                queue.push_back(q);
            }
        }
    }
    while let Some(p) = queue.pop_front() {
        for q in neighbors(p) {
            if inside(q) && floor(q) && seen.insert(q) {
                queue.push_back(q);
            }
        }
    }
    seen
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and NORTHSTAR_SERVICE_QA_DIR"]
fn service_interior_qa_geometry_and_native_guide() -> Result<()> {
    let (root, runtime) = badge_trails::load();
    let plans: Vec<Value> = serde_json::from_str(PLANS)?;
    let old_events: Value = serde_json::from_str(BASELINE)?;
    let mut changed = 0;
    let mut expanded = 0;
    for p in &plans {
        let id = p["id"].as_str().context("service map id")?;
        let ow = p["old_width"].as_u64().unwrap() as usize;
        let nw = p["width"].as_u64().unwrap() as usize;
        let h = p["height"].as_u64().unwrap() as usize;
        let old = array_u16(&p["old"]);
        let expected = array_u16(&p["blocks"]);
        let room = runtime
            .data()
            .maps
            .get(id)
            .with_context(|| format!("missing service map {id}"))?;
        ensure!(
            usize::from(room.attributes.width) == nw
                && usize::from(room.attributes.height) == h
                && room.blocks == expected,
            "{id} runtime layout does not match service plan"
        );
        ensure!(
            room.attributes.tileset_name == p["bank"].as_str().unwrap(),
            "{id} bank"
        );
        let base = &old_events[id];
        ensure!(
            serde_json::to_value(&room.events.warps)? == base["warps"],
            "{id} old warp addresses"
        );
        ensure!(
            serde_json::to_value(&room.objects)? == base["objects"],
            "{id} old object IDs/addresses"
        );
        ensure!(
            serde_json::to_value(&room.events.coord_events)? == base["coords"],
            "{id} old event coordinates"
        );
        ensure!(
            serde_json::to_value(&room.script_block_changes)? == base["scriptBlocks"],
            "{id} script-driven block coordinate/stride changed"
        );
        let bg = serde_json::to_value(&room.events.bg_events)?;
        let actual_bg = bg.as_array().context("runtime signs")?;
        let original_bg = base["bg"].as_array().context("original signs")?;
        ensure!(
            actual_bg.starts_with(original_bg),
            "{id} changed existing signs"
        );
        ensure!(
            actual_bg.len() == original_bg.len() + p["notes"].as_array().unwrap().len(),
            "{id} missing new fixture note"
        );
        if nw == ow {
            ensure!(expected == old, "{id} fixed stride");
        } else {
            expanded += 1;
        }
        let collisions = &runtime.data().tilesets[&room.attributes.tileset_name].collision;
        let collision = |(x, y): Point, w: usize, b: &[u16]| -> &str {
            let q = b[y / 2 * w + x / 2];
            collisions[&format!("{q:02x}")][y % 2 * 2 + x % 2].as_str()
        };
        for y in 0..2 * h {
            for x in 0..2 * ow {
                let a = collision((x, y), ow, &old);
                let b = collision((x, y), nw, &expected);
                if a != b {
                    ensure!(
                        x / 2 == ow - 1 && matches!(a, "WALL" | "MART_SHELF") && b == "FLOOR",
                        "{id} displaced old walkable cell {x},{y}"
                    );
                    changed += 1;
                }
            }
        }
        let before = floor_flood(2 * ow, 2 * h, &base["warps"], |q| {
            collision(q, ow, &old) == "FLOOR"
        });
        let after = floor_flood(2 * nw, 2 * h, &base["warps"], |q| {
            collision(q, nw, &expected) == "FLOOR"
        });
        ensure!(before.is_subset(&after), "{id} lost warp path");
        for y in 0..h * 2 {
            for x in ow * 2..nw * 2 {
                if collision((x, y), nw, &expected) == "FLOOR" {
                    ensure!(
                        after.contains(&(x, y)),
                        "{id} unreachable new floor {x},{y}"
                    );
                }
            }
        }
        let layout = format!(
            "data/tilesets/{}_metatiles.bin",
            room.attributes.tileset_name
        );
        let art = crystal_assets::timber_interiors::resolve(
            id,
            &room.attributes.tileset_name,
            nw,
            &room.blocks,
            runtime
                .runtime_file(&layout)
                .context("installed metatile file")?,
        )?
        .with_context(|| format!("{id} service art did not project"))?;
        ensure!(art.cells.len() == 4 * nw * h, "{id} drawing stride");
        for (i, draw) in p["draw"].as_array().unwrap().iter().enumerate() {
            if let Some(name) = draw.as_str() {
                let cell = art.cells[i]
                    .as_ref()
                    .with_context(|| format!("{id} no drawing for cell {i}"))?;
                if !name.starts_with('@') {
                    ensure!(
                        cell.name == name.split('|').next().unwrap(),
                        "{id} art mismatch cell {i}"
                    );
                }
                for glyph in cell.glyphs() {
                    ensure!(
                        glyph.indices.iter().all(|v| *v <= 3)
                            && glyph.colors.iter().all(|v| *v <= 31),
                        "{id} nonnative pixel"
                    );
                }
            }
        }
    }
    ensure!(
        plans.len() == 51 && expanded == 41 && changed == 10,
        "unexpected service revision coverage"
    );
    let out = PathBuf::from(std::env::var("NORTHSTAR_SERVICE_QA_DIR")?);
    review_views(&root, &runtime, &out, VIEWS)?;
    for slug in VIEWS {
        for period in ["day", "night"] {
            let path = out
                .join("guide")
                .join(format!("{slug}-preview-{period}.png"));
            ensure!(
                path.is_file(),
                "native Guide receipt missing {}",
                path.display()
            );
        }
    }
    eprintln!(
        "51 runtime service rooms, 41 reachable expansions, 10 safe old collision changes; 32 native Guide previews"
    );
    Ok(())
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK and optional disposable NORTHSTAR_SERVICE_2602_SAVE"]
fn service_interior_qa_native_interactions_and_save() -> Result<()> {
    let (root, r) = badge_trails::load();
    // Counter remains interactable at the same position, with a real purchase.
    let mut c = interior_life::fixture(&root, &r, "MnBemidjiMart", (3, 3));
    let item = &r.data().items["HYPER_POTION"];
    let price = u32::from(item.price);
    let initial = c.shell.shell.session().state().bag.quantity(item);
    c.shell.shell.session_mut().state_mut().money = 3 * price;
    mark_runtime_snapshot_dirty(&mut c.shell);
    winona::press(&mut c, GameButton::Left);
    for _ in 0..10 {
        winona::press(&mut c, GameButton::A);
        if c.snapshot()?.pending_shop.is_some() {
            break;
        }
    }
    ensure!(
        c.snapshot()?
            .pending_shop
            .context("old clerk counter")?
            .inventory[1]
            == "HYPER_POTION"
    );
    for b in [
        GameButton::A,
        GameButton::A,
        GameButton::Down,
        GameButton::A,
        GameButton::A,
        GameButton::A,
    ] {
        winona::press(&mut c, b);
    }
    ensure!(
        c.shell.shell.session().state().money == 2 * price
            && c.shell.shell.session().state().bag.quantity(item) == initial + 1,
        "purchase did not deliver medicine/cash"
    );

    // Real nurse interaction heals a damaged partner; original counter is intact.
    let mut c = interior_life::fixture(&root, &r, "MnElyPokecenter1F", (3, 3));
    c.shell.shell.add_party_pokemon(
        "BIRCHIT",
        5,
        None,
        None,
        "CHRIS",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    let (hp, pp) = {
        let state = c.shell.shell.session_mut().state_mut();
        let mon = state.storage.party.pokemon[0]
            .as_mut()
            .context("healing fixture partner")?;
        mon.hp = 1;
        mon.moves[0].current_pp = 0;
        let result = (mon.max_hp, r.data().moves[&mon.moves[0].name].pp);
        state.sync_party_from_storage();
        result
    };
    winona::press(&mut c, GameButton::Up);
    let mut saw = false;
    for _ in 0..128 {
        saw |= c.snapshot()?.ui.text_window_open;
        let mon = c.shell.shell.session().state().storage.party.pokemon[0]
            .as_ref()
            .unwrap();
        if (mon.hp, mon.moves[0].current_pp) == (hp, pp) {
            break;
        }
        winona::press(&mut c, GameButton::A);
    }
    let mon = c.shell.shell.session().state().storage.party.pokemon[0]
        .as_ref()
        .unwrap();
    ensure!(
        saw && (mon.hp, mon.moves[0].current_pp) == (hp, pp),
        "healing service lost"
    );
    r10_gallery::settle(&mut c, "after native healing");
    // Actual avatar walks to the new equipment display, reads it and re-enters
    // an idle save at the exact new movement address.
    let plan: Vec<Value> = serde_json::from_str(PLANS)?;
    let p = plan
        .iter()
        .find(|p| p["id"] == "MnElyPokecenter1F")
        .context("clinic plan")?;
    let note = &p["notes"][0];
    let x = note["at"][0].as_u64().unwrap() as i16;
    let y = note["at"][1].as_u64().unwrap() as i16;
    interior_life::walk(&mut c, &r, (x, y + 1));
    let words = interior_life::talk(&mut c, (x, y));
    ensure!(
        words.contains("Warming station"),
        "actual equipment note unavailable: {words}"
    );
    let mut c = r10_gallery::continue_save(root.clone(), r.clone(), &mut c);
    ensure!(
        c.snapshot()?.overworld.tile == TilePosition::new(x, y + 1),
        "new service bay Continue changed coordinates"
    );

    // Rail register still reads and sets its existing story event.
    let mut rail = interior_life::fixture(&root, &r, "MnWinonaStation", (5, 11));
    let text = interior_life::talk(&mut rail, (5, 10));
    ensure!(
        text.contains("WINONA MAIL LOG") && text.contains("Mailbag intact"),
        "station story sign broken: {text}"
    );
    ensure!(
        rail.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_WINONA_DEPOT_LOG_READ")?
    );
    // Optional pre-existing 2602 fixture is never overwritten.
    if let Some(path) = std::env::var_os("NORTHSTAR_SERVICE_2602_SAVE") {
        let mut loaded = super::super::super::VisibleShellController::load_save(
            root.clone(),
            r.clone(),
            PathBuf::from(path),
            None,
        )?;
        let before = loaded.snapshot()?;
        ensure!(
            plan.iter()
                .any(|p| p["id"].as_str() == Some(before.overworld.map_name.as_str())),
            "legacy fixture not in service room"
        );
        let mut continued = r10_gallery::continue_save(root, r, &mut loaded);
        let after = continued.snapshot()?;
        ensure!(
            before.overworld.map_name == after.overworld.map_name
                && before.overworld.tile == after.overworld.tile,
            "legacy service save moved"
        );
    }
    Ok(())
}
