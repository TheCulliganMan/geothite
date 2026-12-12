//! Static checks on the compiled Ely streets and League rooms, including both gate states.

use std::collections::BTreeSet;

use anyhow::{Result, ensure};

use crate::{CompiledGamePack, MapModule, authored_town_geometry as geometry};

/// Checks that the redesign preserves saved positions and each room's interactions.
///
/// Returns an error if a lane, gate or approach is broken, or if new floor is
/// disconnected. The original collision records must still be present in `pack`.
pub(crate) fn validate(
    pack: &CompiledGamePack,
    before: &MapModule,
    room: &MapModule,
) -> Result<()> {
    // Reuse this private copy to apply the two possible callback results below.
    let mut probe = before.clone();
    probe
        .attributes
        .tileset_name
        .clone_from(&room.attributes.tileset_name);
    probe.blocks.clone_from(&room.blocks);
    let name = room.id.as_str();
    let width = room.attributes.width;
    let height = room.attributes.height;
    ensure!(
        probe == *room
            && room.blocks.len() == before.blocks.len()
            && room.blocks.len() == usize::from(width) * usize::from(height),
        "{name} changed beyond its tileset and block drawing"
    );

    let (entry, approaches): (_, &[[u16; 2]]) = match name {
        // Both road connections, Fly, ranger, Eino, skier, challenger and supply.
        "MnEly" => (
            [24, 0],
            &[
                [25, 0],
                [39, 14],
                [39, 15],
                [24, 4],
                [19, 21],
                [21, 4],
                [33, 10],
                [29, 17],
                [34, 5],
            ],
        ),
        "MnLeagueLobby" => {
            ensure!(
                geometry::kind(pack, room, [5, 3])? == "COUNTER",
                "Ely register counter"
            );
            ([1, 4], &[[5, 4]])
        }
        "MnLeagueHallOfFame" => ([4, 12], &[[5, 6], [3, 9], [4, 11], [5, 11]]),
        "MnLeagueChampion" => ([4, 22], &[[5, 8], [4, 4]]),
        "MnLeagueRoom1" | "MnLeagueRoom2" | "MnLeagueRoom3" | "MnLeagueRoom4" => {
            ([4, 16], &[[5, 8], [4, 4]])
        }
        _ => anyhow::bail!("unexpected Ely map {name}"),
    };
    ensure!(
        geometry::kind(pack, room, entry)? == "FLOOR"
            && !room.objects.iter().any(|actor| [actor.x, actor.y] == entry),
        "{name} blocked arrival at {entry:?}"
    );
    let reached = geometry::reachable(pack, room, entry, false)?;
    // The registrar's side of the counter and some original scenery are
    // inaccessible by design. Only a newly opened square must join the path.
    for y in 0..height * 2 {
        for x in 0..width * 2 {
            let tile = [x, y];
            let old = geometry::kind(pack, before, tile)?;
            let new = geometry::kind(pack, room, tile)?;
            if old == new {
                continue;
            }
            ensure!(
                old == "WALL" && new == "FLOOR",
                "{name} changed saved footing at {tile:?} from {old} to {new}"
            );
            ensure!(
                name != "MnEly" || (x > 0 && y > 0 && x + 1 < width * 2 && y + 1 < height * 2),
                "new unconnected Ely exit at {tile:?}"
            );
            ensure!(
                reached.contains(&tile),
                "{name} isolated new floor at {tile:?}"
            );
        }
    }
    let readings = room
        .events
        .bg_events
        .iter()
        .map(|event| [event.x, event.y + 1]);
    for tile in approaches.iter().copied().chain(readings) {
        ensure!(
            reached.contains(&tile) && geometry::kind(pack, room, tile)? == "FLOOR",
            "{name} blocked approach at {tile:?}"
        );
    }

    if matches!(name, "MnEly" | "MnLeagueLobby" | "MnLeagueHallOfFame") {
        return check_lanes(pack, room, &reached, None);
    }
    check_gate(pack, &mut probe, entry)
}

// An active carpet or door needs a reachable approach on the correct side.
// Passive return warps are ordinary floor and must also be reachable.
fn check_lanes(
    pack: &CompiledGamePack,
    room: &MapModule,
    reached: &BTreeSet<[u16; 2]>,
    closed_row: Option<u16>,
) -> Result<()> {
    for warp in &room.events.warps {
        let [x, y] = [warp.x, warp.y];
        let approach = match geometry::kind(pack, room, [x, y])? {
            "WALL" if closed_row == Some(y) && matches!(x, 4 | 5) => continue,
            "DOOR" | "LADDER" => [x, y + 1],
            "WARP_CARPET_DOWN" => [x, y - 1],
            "WARP_CARPET_LEFT" => [x + 1, y],
            "WARP_CARPET_RIGHT" => [x - 1, y],
            "FLOOR" => [x, y],
            other => anyhow::bail!("{} warp {} on {other}", room.id, warp.index),
        };
        ensure!(
            reached.contains(&[x, y])
                && reached.contains(&approach)
                && geometry::kind(pack, room, approach)? == "FLOOR",
            "{} cannot use warp {} from {approach:?}",
            room.id,
            warp.index
        );
    }
    Ok(())
}

// The scripted block replaces the drawn gate on entry, including after a save.
fn check_gate(pack: &CompiledGamePack, room: &mut MapModule, entry: [u16; 2]) -> Result<()> {
    let (y, threshold, closed, open) = if room.id == "MnLeagueChampion" {
        (0, 1, 0x0a, 0x0b)
    } else {
        (2, 2, 0x22, 0x16)
    };
    let changes = room
        .script_block_changes
        .iter()
        .map(|change| (change.x, change.y, change.block_id))
        .collect::<BTreeSet<_>>();
    ensure!(
        changes == BTreeSet::from([(4, y, closed), (4, y, open)]),
        "{} unexpected gate commands",
        room.id
    );
    let index = usize::from(y / 2) * usize::from(room.attributes.width) + 2;
    // Casey's decorative arch is a different block from the closed door.
    // Both must keep the same footing before and after the callback.
    let collision = &pack.data.tilesets[&room.attributes.tileset_name].collision;
    ensure!(
        collision.get(&format!("{:02x}", room.blocks[index]))
            == collision.get(&format!("{closed:02x}")),
        "{} gate is open before registration",
        room.id
    );
    for (block, kind) in [(closed, "WALL"), (open, "LADDER")] {
        room.blocks[index] = block;
        let reached = geometry::reachable(pack, room, entry, false)?;
        check_lanes(pack, room, &reached, (block == closed).then_some(threshold))?;
        for x in [4, 5] {
            let gate = [x, threshold];
            ensure!(
                geometry::kind(pack, room, gate)? == kind
                    && reached.contains(&gate) == (block == open)
                    && room
                        .events
                        .warps
                        .iter()
                        .any(|warp| [warp.x, warp.y] == gate),
                "{} invalid {kind} gate at {gate:?}",
                room.id
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};

    #[test]
    #[ignore = "requires the Northstar Gyms parent in MN_ELY_LODGE_PACK"]
    fn ely_lodge_checks_detect_islands_and_lost_standing_squares() -> Result<()> {
        let path = std::env::var_os("MN_ELY_LODGE_PACK").context("MN_ELY_LODGE_PACK")?;
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        let maps = &pack.data().maps;
        for name in [
            "MnEly",
            "MnLeagueLobby",
            "MnLeagueRoom1",
            "MnLeagueRoom2",
            "MnLeagueRoom3",
            "MnLeagueRoom4",
            "MnLeagueChampion",
            "MnLeagueHallOfFame",
        ] {
            let room = &maps[name];
            super::validate(&pack, room, room)?;
        }
        let town = &maps["MnEly"];
        let mut edited = town.clone();
        let width = usize::from(town.attributes.width);
        let pine = width + 1;
        let path = 2 * width + 12;
        edited.blocks[pine] = town.blocks[path];
        let error = super::validate(&pack, town, &edited).expect_err("enclosed snow patch");
        assert!(error.to_string().contains("isolated new floor"), "{error}");
        edited.blocks[pine] = town.blocks[pine];
        edited.blocks[path] = town.blocks[pine];
        let error = super::validate(&pack, town, &edited).expect_err("tree on Fly landing");
        assert!(
            error.to_string().contains("changed saved footing"),
            "{error}"
        );
        let fern = &maps["MnLeagueRoom1"];
        let mut unlocked = fern.clone();
        unlocked.blocks[7] = fern.blocks[12];
        let error = super::validate(&pack, fern, &unlocked).expect_err("gate starts open");
        assert!(error.to_string().contains("gate is open"), "{error}");

        let original_rooms = [
            "MnLeagueRoom1",
            "MnLeagueRoom2",
            "MnLeagueRoom3",
            "MnLeagueRoom4",
        ]
        .map(|id| maps[id].clone());
        let source = pack.data().tilesets["elite_four_room"].clone();
        crate::ely_lodge::install(&mut pack)?;
        assert_eq!(source, pack.data().tilesets["elite_four_room"]);
        // The old alcoves beside the return carpet were sealed off. Check
        // both ends of the new approach with each opponent in place.
        let mut footprints = std::collections::BTreeSet::new();
        for before in original_rooms {
            let room = &pack.data().maps[&before.id];
            super::validate(&pack, &before, room)?;
            let floor = super::geometry::reachable(&pack, room, [4, 16], false)?;
            for tile in [[0, 17], [9, 17], [5, 8], [4, 4]] {
                assert!(floor.contains(&tile), "{} {tile:?}", room.id);
            }
            assert!(
                footprints.insert(floor),
                "{} repeated an arena layout",
                room.id
            );
        }
        Ok(())
    }
}
