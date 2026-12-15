//! Read one display or visit one shore per fixture, without campaign progress.
use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::world::collision::{Terrain, describe_collision, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use serde_json::Value;

use super::{houses, shore};
use crate::authored_town_geometry as geometry;
use crate::{CompiledGamePack, read_verified_compiled_game_pack};

fn beacon() -> Result<CompiledGamePack> {
    read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon archive")?,
    )
}

#[test]
fn every_display_and_returning_partner_has_native_text() -> Result<()> {
    let source: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    let pages = &source["beacon_places"];
    for id in houses::plans()?.keys() {
        assert!(pages[id][format!("{id}DisplayText")].is_array(), "{id}");
    }
    for place in shore::SHORES {
        for &(partner, _) in place.visitors {
            let body = &pages[place.map][format!("MN_BEACON_{partner}Text")];
            assert!(
                body.to_string().contains(partner),
                "identify {partner} in text"
            );
        }
    }
    for room in pages.as_object().context("place dialogue")?.values() {
        for (label, lines) in room.as_object().context("pages")? {
            let pages: Vec<crate::authored_dialogue::AuthoredDialoguePage> =
                serde_json::from_value(lines.clone())?;
            crate::authored_dialogue::compile(&pages).with_context(|| label.clone())?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn old_house_positions_stay_safe_and_every_display_is_readable() -> Result<()> {
    let pack = beacon()?;
    let mut layouts = BTreeSet::new();
    for (id, plan) in houses::plans()? {
        let room = &pack.data.maps[&id];
        let floor = houses::verify(&pack, room, plan.display)?;
        // Original 8x8 rooms had a central table and two corner units.
        for y in 1..8 {
            for x in 0..8 {
                if matches!(
                    (x, y),
                    (0..=2 | 7, 1) | (3..=4, 3..=4) | (0 | 7, 6..=7) | (2 | 3, 7)
                ) {
                    continue;
                }
                assert!(floor.contains(&[x, y]), "{id} blocked old floor at {x},{y}");
            }
        }
        assert!(layouts.insert(floor), "{id} shares a layout");
        for x in [2, 3] {
            assert_eq!(geometry::kind(&pack, room, [x, 7])?, "WARP_CARPET_DOWN");
        }
        let [x, y] = plan.display;
        let target = TilePosition::new(x.try_into()?, y.try_into()?);
        let label = format!("{id}Display");
        let mut read = false;
        for direction in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            let (dx, dy) = direction.delta();
            let from = TilePosition::new(target.x - dx, target.y - dy);
            if !(0..i16::try_from(room.attributes.width * 2)?).contains(&from.x)
                || !(0..8).contains(&from.y)
            {
                continue;
            }
            let at = [u16::try_from(from.x)?, u16::try_from(from.y)?];
            if geometry::kind(&pack, room, at)? != "FLOOR"
                || room.objects.iter().any(|o| [o.x, o.y] == at)
            {
                continue;
            }
            let mut session = pack.data.overworld_session(&id, from, 0)?;
            session.player.facing = direction;
            let hit = session
                .check_interaction_checked(1)?
                .context("room display")?;
            assert_eq!(hit.script, label);
            assert!(
                room.script_text_bodies
                    .contains_key(&format!("{label}Text"))
            );
            read = true;
        }
        assert!(read, "no facing for {id}");
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn water_and_visible_visitors_return_together_on_entry_and_continue() -> Result<()> {
    let pack = beacon()?;
    let data = pack.data();
    for (map, species, x, y, facing) in [
        ("MnDuluth", "LAKERNAUT", 25, 71, Direction::Right),
        ("MnDuluth", "LOOBIT", 78, 56, Direction::Up),
        ("MnStCloud", "BIRCHIT", 22, 23, Direction::Left),
        ("MnGrandMarais", "YODELOON", 9, 18, Direction::Right),
    ] {
        let id = format!("MN_BEACON_{species}");
        let entry = TilePosition::new(x, y);
        for restored in [false, true] {
            let mut state = GameState::reset_wram_for_new_game();
            state.flags.set_event_flag(shore::RESTORED, restored)?;
            let mut session = data.overworld_session(map, entry, 0)?;
            for setup in ["MAPSETUP_WARP", "MAPSETUP_SUBMENU", "MAPSETUP_CONTINUE"] {
                data.apply_map_setup_callbacks(&mut state, &mut session, map, setup)?;
                session.player.facing = facing;
                let visitor = session
                    .objects
                    .iter()
                    .find(|o| o.script == id)
                    .context("shore partner")?;
                assert_eq!(session.is_object_visible(visitor), restored, "{id} {setup}");
                let found = session.check_interaction_checked(1)?;
                assert_eq!(
                    found.is_some_and(|hit| hit.script == id),
                    restored,
                    "{id} {setup}"
                );
                let sample = sample_collision(&session.map, &session.tileset, entry.moved(facing))
                    .context("shore water")?;
                assert_eq!(
                    describe_collision(sample.permission).terrain,
                    if restored {
                        Terrain::Water
                    } else {
                        Terrain::Wall
                    }
                );
                assert_eq!(session.player.tile, entry);
                assert_eq!(state.flags.is_event_flag_set(shore::RESTORED)?, restored);
            }
        }
    }
    Ok(())
}
