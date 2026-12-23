//! Exercise the actual split warp lookup without a campaign or a player save.
use anyhow::{Context, Result};
use crystal_core::state::GameState;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::StepOptions;
use crystal_core::world::session::OverworldSession;

use super::{CAFE, DRINKS, HOMES, TOWN};
use crate::{MapModule, read_verified_compiled_game_pack, timber_interiors};

#[test]
#[ignore = "requires Headwaters in MN_BADGE_TRAILS_PACK"]
fn brainerd_sidewalks_and_both_exit_lanes() -> Result<()> {
    let mut data = read_verified_compiled_game_pack(std::env::var("MN_BADGE_TRAILS_PACK")?)?.data;
    let original = data.maps[TOWN].events.clone();
    data.materialize_minnesota_talk()?;
    let state = GameState::reset_wram_for_new_game();
    let city = &data.maps[TOWN];
    assert_eq!(city.events.warps.len(), 10 + 2 * HOMES.len());
    assert_eq!(&city.events.warps[..10], original.warps.as_slice());
    assert_eq!(city.events.bg_events, original.bg_events);
    assert_eq!(city.events.coord_events, original.coord_events);
    let at = |room: &MapModule, tile| -> Result<OverworldSession> {
        Ok(OverworldSession::with_events_and_objects(
            data.overworld_map(&room.id)?,
            room.events.clone(),
            room.objects.clone(),
            data.tileset_collision(&room.attributes.tileset_name)?,
            tile,
        ))
    };
    let walk = StepOptions {
        force_step_after_turn: true,
        ..StepOptions::default()
    };
    for (i, home) in HOMES.iter().enumerate() {
        let (x, y) = home.door;
        let sidewalk = TilePosition::new(i16::try_from(x)?, i16::try_from(y + 1)?);
        let mut outside = at(city, sidewalk)?;
        assert!(outside.check_warp_checked()?.is_none());
        let trigger = outside
            .step_and_check_warp_checked(Direction::Up, walk)?
            .warp
            .context("door is blocked")?;
        let entry = data.resolve_warp_transition(&trigger)?;
        assert_eq!(entry.destination.map_name, home.name);
        assert_eq!(entry.destination.tile, TilePosition::new(4, 5));
        let start = data.player_warp_arrival(&state, &entry)?;
        assert_eq!(start.tile, TilePosition::new(4, 7));
        assert_eq!(start.facing, Direction::Up);
        let room = &data.maps[home.name];
        assert_eq!(
            data.runtime_map_metadata[home.constant].map_id,
            6 + i as u16
        );
        assert!(room.trainer_scripts.is_empty() && room.scripted_trainer_battles.is_empty());
        assert!(room.scripts.contains_key(&room.objects[0].script));
        assert!(room.scripts.contains_key(&room.events.bg_events[0].script));
        let art = timber_interiors::resolve(home.name, "house", 5, &room.blocks, &[])?
            .context("missing Brainerd room art")?;
        assert_eq!(art.cells.iter().flatten().count(), 80);
        for lane in [4, 5] {
            let mut inside = at(room, TilePosition::new(lane, 6))?;
            inside.step_checked(Direction::Down, walk)?;
            inside.step_checked(Direction::Down, StepOptions::default())?;
            let exit = inside
                .check_warp_checked()?
                .context("exit mat did not activate")?;
            let back = data.resolve_warp_transition(&exit)?;
            assert_eq!(back.destination.map_name, TOWN);
            assert_eq!(back.destination.tile, sidewalk);
        }
    }
    let cafe = &data.maps[CAFE];
    let mut customer = at(cafe, TilePosition::new(8, 3))?;
    customer.player.facing = Direction::Up;
    let order = customer
        .check_interaction_checked(1)?
        .context("unreachable cafe register")?;
    assert_eq!(order.script, cafe.objects[0].script);
    assert_eq!(cafe.script_shop_commands[0].mart_id, DRINKS);
    Ok(())
}
