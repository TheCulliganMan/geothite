//! Fixed sightlines across each gym's approaches. Trainers use their normal
//! encounter scripts and walk to the square immediately before the challenger.

use anyhow::{Context, Result, ensure};
use crystal_core::world::map::Direction::{self, Down, Left, Right, Up};

use crate::MapModule;
use crate::northstar_gym_design::MAPS;

// In badge order, then native trainer number. The last square may be ice in
// Duluth. All intervening squares must be dry even after the badge opens up
// the return course, because a defeated trainer can still be standing there.
const LANES: [&[(Direction, u16)]; 8] = [
    &[(Right, 4), (Left, 2)],             // Rochester court and east stair
    &[(Right, 4), (Left, 3)],             // Quarry entrance and upper landing
    &[(Right, 3), (Left, 4)],             // Breaker galleries
    &[(Right, 4), (Up, 4)],               // Archives and workshop
    &[(Right, 3), (Left, 2)],             // Airworks fan banks
    &[(Right, 3), (Down, 4)],             // West shore and east spit
    &[(Down, 2), (Left, 3), (Right, 2)],  // Hedge clearings and optional link
    &[(Down, 2), (Right, 2), (Right, 2)], // West ice, east ice and side stop
];

/// Sets the native trainer objects before the room's event rows are rebuilt.
///
/// Returns an error for an unexpected room, actor or battle binding.
pub(super) fn install(room: &mut MapModule, slot: usize) -> Result<()> {
    let index = slot.checked_sub(1).context("gym numbers start at one")?;
    let lanes = LANES.get(index).context("unknown gym")?;
    ensure!(
        room.id == MAPS[index] && room.trainer_scripts.len() == lanes.len(),
        "unexpected gym trainer roster in {}",
        room.id
    );
    for (i, &(direction, radius)) in lanes.iter().enumerate() {
        let id = format!("MN_GYM_{slot}_TRAINER_{}", i + 1);
        let actor = room
            .objects
            .iter_mut()
            .find(|o| o.script == id)
            .with_context(|| format!("missing trainer {id}"))?;
        ensure!(
            actor.object_identifier.as_deref() == Some(id.as_str())
                && actor.object_type == "OBJECTTYPE_TRAINER"
                && actor.sprite_has_facings
                && room.trainer_scripts.get(&id).is_some_and(|battle| {
                    battle.trainer_id == id && battle.event_flag == format!("EVENT_{id}_DEFEATED")
                }),
            "invalid sight encounter for {id}"
        );
        // Lenvi's old post inside the notch beside the console could only
        // see the adjacent wall-side tile. Watch the entrance to both aisles.
        if id == "MN_GYM_3_TRAINER_1" {
            (actor.x, actor.y) = (2, 16);
        }
        let facing = crate::direction_script_token(direction);
        actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{facing}");
        actor.sightline_direction_override = Some(facing.into());
        actor.radius = radius;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result, ensure};
    use crystal_core::world::session::object_tile_position_checked;

    use super::{LANES, MAPS};

    #[test]
    #[ignore = "requires a compiled Puzzle Gyms edition in MN_PUZZLE_GYMS_PACK"]
    fn puzzle_gyms_sight_covers_every_lane_once() -> Result<()> {
        let path = std::env::var_os("MN_PUZZLE_GYMS_PACK").context("Puzzle Gyms pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let data = pack.data();
        let music = pack.audio_manifest.music.keys().cloned().collect();
        for (gym, (map, lanes)) in MAPS.into_iter().zip(LANES).enumerate() {
            let room = &data.maps[map];
            ensure!(room.trainer_scripts.len() == lanes.len(), "{map} roster");
            for (i, &(direction, radius)) in lanes.iter().enumerate() {
                let id = format!("MN_GYM_{}_TRAINER_{}", gym + 1, i + 1);
                let actor = room
                    .objects
                    .iter()
                    .find(|o| o.script == id)
                    .context("trainer")?;
                let facing = crate::direction_script_token(direction);
                ensure!(
                    actor.spritemovedata == format!("SPRITEMOVEDATA_STANDING_{facing}")
                        && actor.sightline_direction_override.as_deref() == Some(facing)
                        && actor.radius == radius
                        && radius >= 2,
                    "{id} lost its visible approach"
                );
                let mut tile = object_tile_position_checked(actor).context("trainer position")?;
                let flag = &room.trainer_scripts[&id].event_flag;
                for _ in 0..radius {
                    tile = tile.moved(direction);
                    let (mut state, session) =
                        data.start_overworld_session_at_runtime_tile(map, tile, &music)?;
                    let sight = data.check_trainer_sight_after_step(&state, &session)?;
                    ensure!(
                        sight.is_some_and(|s| s.script == id),
                        "{id} missed {tile:?}"
                    );
                    state.flags.set_event_flag(flag, true)?;
                    let repeat = data.check_trainer_sight_after_step(&state, &session)?;
                    ensure!(repeat.is_none(), "{id} challenged again at {tile:?}");
                }
            }
        }
        Ok(())
    }
}
