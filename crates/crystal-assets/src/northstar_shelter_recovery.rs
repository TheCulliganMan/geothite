//! Let the Boundary Waters medic serve as a recovery point during the rescue.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, RuntimeSpawnPoint, authored_town_publication};

const ROOM: &str = "MnBoundaryWatersSurveyShelter";
const CONSTANT: &str = "MN_BOUNDARY_WATERS_SURVEY_SHELTER";
const MEDIC: &str = "MN_BOUNDARY_SURVEY_MEDIC";
const RECOVERY_TILE: [u16; 2] = [3, 6];

/// Registers recovery after the player accepts the medic's team care.
///
/// Returns an error if the shelter's medic, floor or services have drifted.
pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let mut room = pack.data.maps.get(ROOM).context(ROOM)?.clone();
    let warps: Vec<_> = room.events.warps.iter().map(|w| [w.x, w.y]).collect();
    ensure!(
        room.attributes.map_constant.as_deref() == Some(CONSTANT)
            && kind(pack, &room, RECOVERY_TILE)? == "FLOOR"
            && !warps.contains(&RECOVERY_TILE)
            && room.events.coord_events.is_empty()
            && room
                .objects
                .iter()
                .all(|actor| [actor.x, actor.y] != RECOVERY_TILE)
            && room
                .objects
                .iter()
                .any(|actor| actor.script == MEDIC && [actor.x, actor.y] == [3, 7]),
        "expected an empty floor by the shelter medic"
    );
    let reachable = crate::northstar_cave_geometry::resting_tiles_avoiding(
        pack,
        &room,
        RECOVERY_TILE,
        false,
        &warps,
    )?;
    ensure!(
        [[9, 10], [12, 4], [11, 7]]
            .iter()
            .all(|at| reachable.contains(at)),
        "shelter recovery needs a clear route to the exit, radio and intake hatch"
    );
    ensure!(
        pack.data
            .runtime_spawn_points
            .values()
            .all(|spawn| spawn.map_constant != CONSTANT),
        "shelter recovery already registered"
    );
    let metadata = pack
        .data
        .runtime_map_metadata
        .get(CONSTANT)
        .context(CONSTANT)?;
    let identifier = pack
        .data
        .runtime_spawn_points
        .values()
        .map(|spawn| spawn.identifier)
        .max()
        .and_then(|last| last.checked_add(1))
        .context("free shelter recovery identifier")?;
    let [x, y] = RECOVERY_TILE.map(i16::try_from);
    let (x, y) = (x?, y?);
    let spawn = RuntimeSpawnPoint {
        identifier,
        map_constant: CONSTANT.into(),
        map_name: ROOM.into(),
        group_name: metadata.group_name.clone(),
        group_id: i16::try_from(metadata.group_id)?,
        map_id: i16::try_from(metadata.map_id)?,
        tile_x: x,
        tile_y: y,
        metatile_x: x / 2,
        metatile_y: y / 2,
        subtile_x: x % 2,
        subtile_y: y % 2,
    };
    let care = room
        .scripts
        .get_mut(MEDIC)
        .and_then(Value::as_array_mut)
        .context("shelter medic care")?;
    let heal_party = command("special", &["HealParty"]);
    let after_heal = care
        .iter()
        .position(|row| row == &heal_party)
        .context("shelter medic team heal")?
        + 1;
    ensure!(
        care[after_heal..] == [command("closetext", &[]), command("end", &[])],
        "expected the original finish to the shelter medic service"
    );
    care.insert(after_heal, command("blackoutmod", &[CONSTANT]));
    room.script_runtime_commands = crate::parse_script_runtime_commands(ROOM, &room.scripts)?;
    room.script_text_commands = crate::parse_script_text_commands(ROOM, &room.scripts)?;
    room.script_control_commands = crate::parse_script_control_commands(ROOM, &room.scripts)?;
    authored_town_publication::replace(pack, room)?;
    pack.data
        .runtime_spawn_points
        .insert(identifier.to_string(), spawn);
    Ok(())
}
