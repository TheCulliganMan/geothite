//! Migrate the former narrow League corridor posts into the centered courts.
//! Warp indices, battle labels, persistent flags, and run win count stay live.
use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::state::{BattleMemory, GameState, OverworldMemory};
use crystal_core::world::collision::{self, PlayerTraversalState};
use crystal_core::world::map::{Direction, TilePosition};

// (map, authored metatile width/height, centered two-tile lane, old post,
// previous east-extension staging post). The exact current footprint and
// warp lane guard the migration against unrelated or custom maps.
const ROOMS: [(&str, u16, u16, u16, (u16,u16), (u16,u16)); 6] = [
    ("MnLeagueRoom1", 11, 9, 10, (5,7), (15,7)),
    ("MnLeagueRoom2", 11, 9, 10, (5,7), (16,8)),
    ("MnLeagueRoom3", 13, 9, 12, (5,7), (18,6)),
    ("MnLeagueRoom4", 13, 9, 12, (5,7), (17,7)),
    ("MnLeagueChampion", 13, 12, 12, (5,7), (15,7)),
    ("MnLeagueHallOfFame", 11, 7, 10, (5,5), (17,6)),
];

pub(super) fn restore(data: &GameDataSet, state: &mut GameState) -> Result<()> {
    let active = state.overworld.snapshot_identity().map(|(name, tile, _, mode)| {
        (name.to_owned(), tile, mode.traversal_state())
    });
    for (name, width, height, axis, old_post, previous_post) in ROOMS {
        let Some(map) = data.maps.get(name) else { continue };
        let arrival_y = height * 2 - 2;
        if (map.attributes.width, map.attributes.height) != (width,height)
            || !map.events.warps.iter().any(|w| w.x == axis && w.y == arrival_y)
        {
            continue;
        }
        let actor = map.objects.first().context("centered League challenge/recorder")?;
        let mut old_layout = false;
        // A previously opened door's stored position is a metatile coordinate,
        // not the walk-square coordinate of changeblock. Move its same value.
        if name != "MnLeagueHallOfFame" {
            let gate_y = if name == "MnLeagueChampion" { 0 } else { 1 };
            let valid = if gate_y == 0 { [0x0a,0x0b] } else { [0x22,0x16] };
            if let Some(blocks) = state.map_block_overrides.get_mut(name)
                && matches!(blocks.get(&(2,gate_y)), Some(value) if valid.contains(value))
                && let Some(block) = blocks.remove(&(2,gate_y))
            {
                blocks.entry((axis/2,gate_y)).or_insert(block);
                old_layout = true;
            }
        }
        let obsolete_post = state.map_object_overrides.get(name).is_some_and(|memory| {
            actor.object_identifier.as_ref()
                .and_then(|id| memory.objects.get(id))
                .is_some_and(|saved| [old_post, previous_post].contains(&(saved.x,saved.y)))
                || memory.object_structs.structs.iter().any(|slot| {
                    slot.map_object_index == 1
                        && [old_post, previous_post].into_iter().any(|(x,y)| {
                            slot.initial_tile == TilePosition::new(x as i16,y as i16)
                        })
                })
        });
        if obsolete_post {
            // Every object is a fixed challenge/recording post. Discard the
            // outdated viewport roster exactly as a fresh room entry would,
            // leaving flags, teams, battle and callback state untouched.
            state.map_object_overrides.remove(name);
            old_layout = true;
        }
        let Some((active_name, saved, traversal)) = &active else { continue };
        if active_name != name || *traversal != PlayerTraversalState::Walk { continue; }
        let landing = TilePosition::new((axis + 1) as i16, arrival_y as i16);
        let session = data.overworld_session(name, landing, state.frame_counter)?;
        let standable = collision::can_enter_tile(
            &session.map, &session.tileset, *saved, Direction::Up, PlayerTraversalState::Walk,
        ) && !map.objects.iter().any(|object| {
            crystal_core::world::session::object_tile_position_checked(object) == Some(*saved)
        });
        if old_layout || !standable {
            // A saved active trainer battle resumes by the existing script
            // label and at its new facing stance, rather than teleporting
            // the participant back to the door between battle and dialogue.
            let target = if matches!(&state.battle, BattleMemory::Trainer { .. }) {
                TilePosition::new(actor.x as i16, (actor.y + 1) as i16)
            } else { landing };
            if let OverworldMemory::Active {tile,facing,..} = &mut state.overworld {
                *tile = target;
                *facing = Direction::Up;
            }
            // If a positional roster survives the old landing without an
            // obsolete post, its previous-player-footing fence is stale.
            state.map_object_overrides.remove(name);
        }
    }
    Ok(())
}
