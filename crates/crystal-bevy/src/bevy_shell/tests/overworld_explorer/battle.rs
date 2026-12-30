//! Match one displayed Route 5 team to the first live battle before any turn.

use anyhow::{Context, Result, ensure};
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::world::map::Direction;
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};
use serde_json::{Value, json};

use super::interior_life;
use crate::bevy_shell::mark_runtime_snapshot_dirty;

pub(super) fn first_battle(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    index: &Value,
) -> Result<Value> {
    const ID: &str = "MN_R05_T02";
    let card = index["posts"]
        .as_array()
        .context("guide posts")?
        .iter()
        .find(|p| p["id"] == ID && p["view"] == "route-5")
        .context("Route 5 trainer")?;
    let map = card["section"].as_str().context("section")?;
    let room = &runtime.data().maps[map];
    let actor = room.objects.iter().find(|a| a.script == ID).context("actor")?;
    let (x, y) = (i16::try_from(actor.x)?, i16::try_from(actor.y)?);
    let (at, facing) = [
        ((x + 1, y), Direction::Left),
        ((x - 1, y), Direction::Right),
        ((x, y - 1), Direction::Down),
        ((x, y + 1), Direction::Up),
    ]
    .into_iter()
    .find(|&(p, _)| {
        interior_life::collision(runtime, room, p) == Some("FLOOR")
            && !room.objects.iter().any(|a| (a.x as i16, a.y as i16) == p)
            && !room.events.warps.iter().any(|w| (w.x as i16, w.y as i16) == p)
            && !room.events.coord_events.iter().any(|e| (e.x as i16, e.y as i16) == p)
    })
    .context("clear trainer approach")?;
    let mut c = interior_life::fixture_at_tile(root, runtime, map, at);
    {
        let (state, world) = c.shell.shell.session_mut().state_and_overworld_mut();
        state.storage.party.pokemon[0] = Some(runtime.data().create_pokemon("KINDLIT", 20, Dv::default())?);
        state.sync_party_from_storage();
        world.set_player_facing(facing);
        runtime.data().commit_overworld_snapshot(state, world, SpawnMemoryUpdate::Preserve);
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let initial = c.snapshot()?;
    let pos = initial.visible_object_runtime_tiles.get(ID).context("visible trainer")?;
    ensure!((pos.x, pos.y) == (x, y) && card["local"] == json!([x, y]));
    for presses in 0..100 {
        let Some(battle) = c.snapshot()?.battle else {
            c.press(GameButton::A)?;
            continue;
        };
        let RuntimeBattleKind::Trainer { trainer_id, trainer_class, trainer_name, .. } = &battle.kind else {
            anyhow::bail!("unexpected encounter by Route 5 trainer");
        };
        let team: Vec<_> = battle.enemy_party.iter().map(|p| {
            json!({"species": p.species.id, "low": p.level, "high": p.level})
        }).collect();
        let portrait = battle.trainer_portrait.as_deref().context("trainer portrait")?;
        ensure!(
            trainer_id == ID && card["classId"] == *trainer_class && card["name"] == *trainer_name
                && card["portrait"] == portrait
                && card["teams"][0]["kind"] == "first"
                && card["teams"][0]["members"] == json!(team)
                && battle.player_turns_taken == 0 && battle.enemy_turns_taken == 0,
            "Route 5 first battle and guide differ"
        );
        return Ok(json!({
            "id": ID, "trainer": trainer_name, "class": trainer_class, "section": map,
            "local": [x, y], "mapTile": [card["x"], card["y"]], "approach": at,
            "controller": "VisibleShellController", "aPresses": presses, "turns": [0, 0],
            "portrait": portrait, "activeTeam": team, "card": card["teams"][0],
            "guideSource": index["source"], "packSha256": index["packSha256"],
            "contentSha256": index["contentSha256"], "rawSha256": index["rawSha256"],
        }));
    }
    anyhow::bail!("Route 5 trainer did not enter battle")
}
