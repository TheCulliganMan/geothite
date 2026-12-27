//! Read-only native battle mesh lookahead. The actual battle publisher still
//! owns every rig, source picture, pose and transition. A worker may fill the
//! same immutable regional slot earlier; it never advances the game.
use super::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use std::collections::{HashSet, VecDeque};

// Regional skins are process-lifetime OnceLocks. Limit speculative additions
// across the entire game process, not per-map (which would decode all 225).
// Actual field/battle actors remain on their existing demand path.
const MAX_SPECULATIVE_SKINS: usize = 12;
#[derive(Default)]
pub(super) struct Lookahead {
    revision: Option<u64>,
    plan: VecDeque<String>,
    attempted: HashSet<String>,
    worker: Option<Task<bool>>,
}

fn candidates(snapshot: &RuntimeShellSnapshot, runtime: &BevyRuntimeShell) -> VecDeque<String> {
    let mut out = VecDeque::new();
    let mut add = |id: &str| {
        if crystal_voxel_view::is_regional_species(id)
            && !crystal_voxel_view::regional_species_prepared(id)
            && !out.iter().any(|old| old == id)
        {
            out.push_back(id.to_owned());
        }
    };
    // Current active foe, if a real battle already exists, then lead/party.
    // The original synchronous path remains available when time is too short.
    if let Some(battle) = snapshot.battle.as_ref() {
        add(&battle.enemy_pokemon.species.id);
    }
    if let Some(lead) = snapshot.party.slots.first() {
        add(&lead.pokemon.species.id);
    }
    if snapshot.battle.is_some() {
        for slot in snapshot.party.slots.iter().skip(1).take(5) {
            add(&slot.pokemon.species.id);
        }
        return out;
    }
    let data = runtime.shell.runtime().data();
    // Prefer the actual lead of the nearest, unbeaten ordinary trainer on
    // this map. Do not scan trainer lists or warm all the roster's opponents.
    if let Some(map) = snapshot
        .maps
        .iter()
        .find(|m| m.map_name == snapshot.overworld.map_name)
    {
        let here = snapshot.overworld.tile;
        let closest = map
            .objects
            .iter()
            .filter(|o| o.object_type == "OBJECTTYPE_TRAINER")
            .filter_map(|o| {
                let p = object_tile_position_checked(o)?;
                let distance = (i32::from(p.x) - i32::from(here.x)).abs()
                    + (i32::from(p.y) - i32::from(here.y)).abs();
                if distance > 5 {
                    return None;
                }
                let req = data
                    .scripted_trainer_battle_request(&map.map_name, &o.script, 0)
                    .ok()?;
                if snapshot
                    .progression
                    .active_event_flags
                    .contains(&req.event_flag)
                {
                    return None;
                }
                let lead = &data.trainers.get(&req.trainer_id)?.party.first()?.species;
                Some((distance, lead))
            })
            .min_by_key(|(distance, _)| *distance);
        if let Some((_, lead)) = closest {
            add(lead);
        }
    }
    for slot in snapshot.party.slots.iter().skip(1).take(5) {
        add(&slot.pokemon.species.id);
    }
    // Only the two common current-time slots of the local, actual encounter
    // method are speculative. Never make an encounter roll or predict RNG.
    if let Some(wild) = data.wild_encounters.get(&snapshot.overworld.map_name) {
        let table = if matches!(
            snapshot.overworld.mode,
            MovementMode::Surf | MovementMode::SurfPika
        ) {
            wild.water.as_ref()
        } else {
            wild.zone_at(snapshot.overworld.tile.x, snapshot.overworld.tile.y)
                .map(|z| &z.grass)
                .or(wild.grass.as_ref())
        };
        if let Some(table) = table {
            use crystal_core::world::encounters::TimeOfDay;
            let slots = match snapshot.progression.time.time_of_day {
                TimeOfDay::Morning => &table.morning,
                TimeOfDay::Day => &table.day,
                TimeOfDay::Night => &table.night,
            };
            for slot in slots.iter().take(2) {
                add(&slot.species);
            }
        }
    }
    out
}

pub(super) fn run(
    settings: Res<crystal_voxel_view::VoxelViewSettings>,
    runtime: Res<BevyRuntimeShell>,
    mut warm: Local<Lookahead>,
) {
    if let Some(worker) = warm.worker.as_mut() {
        if future::block_on(future::poll_once(worker)).is_none() {
            return;
        }
        warm.worker = None;
    }
    if !settings.enabled || warm.attempted.len() >= MAX_SPECULATIVE_SKINS {
        return;
    }
    let Some((revision, snapshot)) = runtime.cached_snapshot.as_ref() else {
        return;
    };
    if *revision != runtime.snapshot_revision {
        return;
    }
    if warm.revision != Some(*revision) {
        warm.plan = candidates(snapshot, &runtime);
        warm.revision = Some(*revision);
    }
    let Some(id) = warm.plan.pop_front() else {
        return;
    };
    if crystal_voxel_view::regional_species_prepared(&id) || !warm.attempted.insert(id.clone()) {
        return;
    }
    // One native worker at a time; retain ownership of the verified mounted
    // asset root. No device/mesh upload, no blocking frame-thread polling.
    let root = runtime.asset_root.clone();
    warm.worker = Some(AsyncComputeTaskPool::get().spawn(async move {
        let _trace = crystal_voxel_view::loading_trace::span(
            "battle.species_prewarm",
            || serde_json::json!({"species":id.as_str()}),
        );
        super::prepare_regional_species(&root, &id)
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speculative_skin_budget_is_process_bounded_and_far_below_roster() {
        assert!(MAX_SPECULATIVE_SKINS >= 6 && MAX_SPECULATIVE_SKINS <= 16);
        assert!(Lookahead::default().attempted.is_empty());
    }
}
