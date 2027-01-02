//! Read-only native battle mesh lookahead. The actual battle publisher still
//! owns every rig, source picture, pose and transition. A worker may fill the
//! same immutable regional slot earlier; it never advances the game.
use super::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use crystal_core::world::encounters::{EncounterSlotChance, EncounterSurface, WildEncounter};
use crystal_voxel_view::{BattleMeshPrefetch, BattleWorkers};
use std::collections::{HashSet, VecDeque};

// Regional skins are process-lifetime OnceLocks. Limit speculative additions
// across the entire game process, not per-map (which would decode all 225).
// Actual field/battle actors remain on their existing demand path.
const MAX_SPECULATIVE_SKINS: usize = 12;
const MAX_SHEETS: usize = 24;
const MAX_SHEET_BYTES: usize = 8 * 1024 * 1024;

fn prepare_picture(root: &AssetRoot, id: &str, side: PokemonSpriteSide) -> Result<PokemonSheet> {
    let sheet = decode_pokemon_sheet(root, id, side)?;
    // The modeled palette uses both colors even for an ordinary encounter.
    // Leave a failed read uncached so the live loader reports the real error.
    if crystal_voxel_view::is_regional_species(id) {
        let _ = sheet.shiny_palette(root);
    }
    Ok(sheet)
}

/// One demand job for the exact, already-committed lineup. This stays independent
/// of the speculative budget, even after a long walk through many different maps.
#[derive(Default)]
pub(super) struct Entry {
    origin: std::sync::Weak<BattlePresentationOrigin>,
    lineup: [Option<String>; 4],
    // A published regional skin can still be computing visibility and floor
    // bounds. Only skip the job after the full model warmup has returned.
    warmed: HashSet<String>,
    workers: Vec<Task<Vec<String>>>,
    pictures: Option<Task<Vec<PokemonSheet>>>,
    sheets: VecDeque<Arc<PokemonSheet>>,
    sheet_bytes: usize,
}

impl Entry {
    fn cached(&self, species: &str, side: PokemonSpriteSide) -> Option<usize> {
        self.sheets.iter().position(|sheet| sheet.side == side && sheet.species == species)
    }

    fn retain(&mut self, sheet: Arc<PokemonSheet>) {
        let bytes = sheet.source.as_raw().len();
        if bytes > MAX_SHEET_BYTES || self.cached(&sheet.species, sheet.side).is_some() {
            return;
        }
        while self.sheets.len() >= MAX_SHEETS || self.sheet_bytes + bytes > MAX_SHEET_BYTES {
            let Some(old) = self.sheets.pop_front() else { break };
            self.sheet_bytes -= old.source.as_raw().len();
        }
        self.sheet_bytes += bytes;
        self.sheets.push_back(sheet);
    }

    /// Keep normal source pixels shared across distinct animation frames and
    /// palettes. This cache lives with the current mounted pack's other art.
    pub(super) fn sheet(
        &mut self,
        root: &AssetRoot,
        species: &str,
        side: PokemonSpriteSide,
    ) -> Result<Arc<PokemonSheet>> {
        if let Some(index) = self.cached(species, side) {
            let sheet = self.sheets.remove(index).expect("cached sheet index");
            self.sheets.push_back(sheet.clone());
            return Ok(sheet);
        }
        let _trace = crystal_voxel_view::loading_trace::span("battle.cold_sheet", || {
            serde_json::json!({"species":species,"side":format!("{side:?}")})
        });
        let sheet = Arc::new(decode_pokemon_sheet(root, species, side)?);
        self.retain(sheet.clone());
        Ok(sheet)
    }

    /// Wake extraction once even when the controller is holding the last cel.
    pub(super) fn completed(&mut self) -> bool {
        let mut ready = false;
        if let Some(worker) = &mut self.pictures
            && let Some(sheets) = future::block_on(future::poll_once(worker))
        {
            self.pictures = None;
            for sheet in sheets {
                self.retain(Arc::new(sheet));
            }
            ready = true;
        }
        let pending = !self.workers.is_empty();
        self.workers.retain_mut(|task| {
            let Some(models) = future::block_on(future::poll_once(task)) else {
                return true;
            };
            self.warmed.extend(models);
            false
        });
        ready || (pending && self.workers.is_empty())
    }

    pub(super) fn pictures_pending(&self, shell: &BevyRuntimeShell) -> bool {
        self.pictures.is_some() && shell.battle_origin.active.as_ref()
            .is_some_and(|origin| self.origin.ptr_eq(&Arc::downgrade(origin)))
    }

    fn missing_models(&self) -> Vec<&str> {
        let mut missing = Vec::new();
        for id in self.lineup.iter().flatten() {
            if !self.warmed.contains(id) && !missing.contains(&id.as_str()) {
                missing.push(id.as_str());
            }
        }
        missing
    }

    fn start(
        &mut self,
        root: &AssetRoot,
        origin: &Arc<BattlePresentationOrigin>,
        ids: [Option<&str>; 4],
        pool: BattleWorkers,
    ) {
        let origin = Arc::downgrade(origin);
        if self.origin.ptr_eq(&origin) && self.lineup.each_ref().map(|id| id.as_deref()) == ids {
            return;
        }
        self.workers.clear();
        self.origin = origin;
        self.lineup = ids.map(|id| id.map(str::to_owned));
        let missing = self.missing_models();
        if missing.is_empty() {
            return;
        }
        // Limit demand concurrency even on large desktops. With one worker,
        // preserve the same deterministic order without a nested task wait.
        let limit = pool.lineup_parallelism();
        let per_job = missing.len().div_ceil(limit);
        let jobs = missing.chunks(per_job).map(|chunk| {
            let mut lineup: Vec<String> = chunk.iter().map(|id| (*id).to_owned()).collect();
            let root = root.clone();
            pool.spawn("models", move || {
                let _trace = crystal_voxel_view::loading_trace::span(
                    "battle.prepare_models",
                    || serde_json::json!({"lineup":lineup}),
                );
                lineup.retain(|id| {
                    let regional = super::prepare_regional_species(&root, id);
                    crystal_voxel_view::prewarm_battle_model(id);
                    regional
                });
                lineup
            })
        });
        self.workers = jobs.collect();
    }

    // The confirmed scene can precede visible extraction by a walking landing.
    // Start immediately. The renderer checks the final presented IDs again,
    // including forms, Transform and replacements, before consuming any job.
    fn confirmed(&mut self, shell: &BevyRuntimeShell) {
        let Some(origin) = shell.battle_origin.active.as_ref() else { return };
        if self.origin.ptr_eq(&Arc::downgrade(origin)) { return; }
        let Some(snapshot) = shell.battle_message_scene.as_ref() else { return };
        let Some(battle) = snapshot.battle.as_ref() else { return };
        let Some(pool) = BattleWorkers::get() else { return };
        let ally = |slot| snapshot.party.slots.iter()
            .find(|member| Some(member.index) == slot).map(|member| &member.pokemon);
        let members = [
            ally(battle.active_player_party_index),
            Some(&battle.enemy_pokemon),
            ally(battle.player_partner_index),
            battle.enemy_partner_index.and_then(|i| battle.enemy_party.get(i)),
        ];
        let mut missing = Vec::new();
        for (slot, member) in members.iter().enumerate() {
            let Some(mon) = member else { continue };
            let side = if slot % 2 == 0 { PokemonSpriteSide::Back } else { PokemonSpriteSide::Front };
            let name = pokemon_asset_id_for_dvs(&mon.species.id, mon.dvs);
            if self.cached(&name, side).is_none() && !missing.contains(&(name.clone(), side)) {
                missing.push((name, side));
            }
        }
        self.pictures = (!missing.is_empty()).then(|| {
            let root = shell.asset_root.clone();
            pool.spawn("pictures", move || {
                let _trace = crystal_voxel_view::loading_trace::span(
                    "battle.prepare_pictures", || serde_json::json!({}),
                );
                // A failed speculative read leaves normal demand loading and
                // its original asset error intact. Never cache a substitute.
                missing.into_iter().filter_map(|(name, side)| {
                    prepare_picture(&root, &name, side).ok()
                }).collect()
            })
        });
        let ids = members.map(|mon| mon.map(|mon| {
            if mon.species.id.eq_ignore_ascii_case("UNOWN") {
                pokemon_asset_id_for_dvs(&mon.species.id, mon.dvs).to_ascii_uppercase()
            } else {
                mon.species.id.clone()
            }
        }));
        self.start(&shell.asset_root, origin, ids.each_ref().map(|id| id.as_deref()), pool);
    }

    pub(super) fn prepare(&mut self, shell: &BevyRuntimeShell, frame: &mut VisualBattleFrame) {
        let ids: [Option<&str>; 4] =
            std::array::from_fn(|slot| frame.actor(slot).map(VisualBattleBattler::model_id));
        let asynchronous = frame.preparing && !frame.use_source_scene;
        if asynchronous
            && let Some(origin) = &shell.battle_origin.active
            && let Some(pool) = BattleWorkers::get()
        {
            self.start(&shell.asset_root, origin, ids, pool);
            // A missing asset is a completed attempt too. The source image is
            // already in the packet and remains available for the normal fallback.
            frame.models_pending = !self.workers.is_empty();
            return;
        }
        // Restored battles and mid-turn substitutions have no hidden entry.
        for id in ids.into_iter().flatten() {
            super::prepare_regional_species(&shell.asset_root, id);
        }
    }
}

struct TrainerLead {
    trainer_id: String,
    party_peak: u8,
    species: String,
}

struct Prediction {
    species: String,
    side: PokemonSpriteSide,
    worker: Task<Option<String>>,
    picture: Option<Arc<std::sync::OnceLock<Arc<PokemonSheet>>>>,
}

fn prediction_limit(map: &str, workers: usize) -> usize {
    if map.starts_with("Mn") && workers >= 4 { 2 } else { 1 }
}

#[derive(Default)]
pub(super) struct Lookahead {
    revision: Option<u64>,
    trainer: Option<TrainerLead>,
    trainer_job: Option<Task<TrainerLead>>,
    plan: VecDeque<(String, PokemonSpriteSide)>,
    attempted: HashSet<String>,
    mesh_attempts: HashSet<String>,
    mesh_candidates: usize,
    predictions: Vec<Prediction>,
    next_plan: f64,
}

impl Lookahead {
    fn poll(&mut self, entry: &mut Entry) {
        self.predictions.retain_mut(|job| {
            let done = future::block_on(future::poll_once(&mut job.worker));
            // A later prediction can finish first. Publish each picture as
            // soon as it arrives, even while its mesh is still being built.
            if let Some(sheet) = job.picture.as_ref().and_then(|slot| slot.get()).cloned() {
                entry.retain(sheet);
                job.picture = None;
            }
            let Some(model) = done else { return true };
            if let Some(id) = model {
                entry.warmed.insert(id);
            }
            false
        });
    }

    fn dispatch(
        &mut self,
        root: &AssetRoot,
        entry: &Entry,
        prefetch: Option<&BattleMeshPrefetch>,
        limit: usize,
    ) {
        while self.predictions.len() < limit {
            let Some((id, side)) = self.plan.pop_front() else { break };
            let candidate = self.mesh_candidates > 0;
            self.mesh_candidates = self.mesh_candidates.saturating_sub(1);
            let normalized = normalize_pokemon_asset_id(&id);
            let sheet = entry.cached(&normalized, side).is_none()
                && !self.predictions.iter().any(|job| job.species == normalized && job.side == side);
            let regional = crystal_voxel_view::is_regional_species(&id);
            let prepared = regional && crystal_voxel_view::regional_species_prepared(&id);
            let skin = regional && !prepared && self.attempted.len() < MAX_SPECULATIVE_SKINS
                && self.attempted.insert(id.clone());
            let bake = candidate && (prepared || skin) && self.mesh_attempts.insert(id.clone());
            if !skin && !sheet && !bake {
                continue;
            }
            let root = root.clone();
            let prefetch = prefetch.filter(|_| bake).cloned();
            let picture = sheet.then(|| Arc::new(std::sync::OnceLock::new()));
            let slot = picture.clone();
            let worker = AsyncComputeTaskPool::get().spawn(async move {
                let _trace = crystal_voxel_view::loading_trace::span(
                    "battle.species_prewarm",
                    || serde_json::json!({"species": id.as_str(), "side": format!("{side:?}")}),
                );
                if let Some(slot) = slot
                    && let Ok(decoded) = prepare_picture(&root, &id, side)
                {
                    let _ = slot.set(Arc::new(decoded));
                }
                if (skin || bake) && super::prepare_regional_species(&root, &id) {
                    crystal_voxel_view::prewarm_battle_model(&id);
                    if let Some(prefetch) = prefetch {
                        prefetch.prepare(&id);
                    }
                    return Some(id);
                }
                None
            });
            self.predictions.push(Prediction { species: normalized, side, worker, picture });
        }
    }
}

// Adjacent slots can be different levels of one species. Combine their
// actual share of the table before spending a mesh slot. No encounter roll
// or gameplay RNG is needed to read the cumulative thresholds.
fn likely_opponents<'a>(
    slots: &'a [WildEncounter],
    chances: &[EncounterSlotChance],
) -> Vec<(&'a str, u8)> {
    let mut weights: Vec<(&str, u8)> = Vec::with_capacity(slots.len());
    let mut previous = 0;
    for chance in chances {
        let Some(slot) = slots.get(chance.slot) else { continue };
        let weight = chance.threshold.saturating_sub(previous);
        if weight == 0 {
            continue;
        }
        previous = chance.threshold;
        if let Some((_, total)) = weights.iter_mut().find(|(id, _)| *id == slot.species.as_str()) {
            *total += weight;
        } else {
            weights.push((slot.species.as_str(), weight));
        }
    }
    weights.sort_by_key(|&(_, weight)| std::cmp::Reverse(weight));
    weights
}

fn candidates(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    warm: &mut Lookahead,
) -> VecDeque<(String, PokemonSpriteSide)> {
    use PokemonSpriteSide::{Back, Front};
    let mut out = VecDeque::new();
    let mut add = |id: &str, side| {
        if !out.iter().any(|(old, view)| old == id && *view == side) {
            out.push_back((id.to_owned(), side));
        }
    };
    // Current active foe, if a real battle already exists, then lead/party.
    // The original synchronous path remains available when time is too short.
    if let Some(battle) = snapshot.battle.as_ref() {
        add(&battle.enemy_pokemon.species.id, Front);
    }
    if let Some(lead) = snapshot.party.slots.first() {
        add(&lead.pokemon.species.id, Back);
    }
    if let Some(battle) = &snapshot.battle {
        // These are actual trainer bench slots. Never generate a future team.
        for enemy in battle.enemy_party.iter().take(6) {
            add(&enemy.species.id, Front);
        }
        for slot in snapshot.party.slots.iter().skip(1).take(5) {
            add(&slot.pokemon.species.id, Back);
        }
        return out;
    }
    let data = runtime.shell.runtime().data();
    let mut wild_budget = BattleMeshPrefetch::MAX_MODELS - 1;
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
                Some((distance, req, lead))
            })
            .min_by_key(|(distance, _, _)| *distance);
        if let Some((_, request, authored)) = closest {
            wild_budget -= 1;
            if request.trainer_id.starts_with("MN_") {
                // Minnesota may replace the authored lead with a local catch.
                // Resolve only the closest team, off-thread, before allocating
                // one of the four speculative mesh slots to its lead.
                let party = &runtime.shell.session().state().storage.party;
                let peak = party
                    .pokemon
                    .iter()
                    .flatten()
                    .filter(|mon| !mon.is_egg)
                    .map(|mon| mon.level)
                    .max()
                    .unwrap_or_default();
                if let Some(hint) = &warm.trainer
                    && hint.trainer_id == request.trainer_id
                    && hint.party_peak == peak
                {
                    add(&hint.species, Front);
                } else {
                    let data = runtime.shell.runtime().shared_data();
                    let party = party.clone();
                    let fallback = authored.clone();
                    warm.trainer_job = Some(AsyncComputeTaskPool::get().spawn(async move {
                        let _trace = crystal_voxel_view::loading_trace::span(
                            "battle.preview_trainer",
                            || serde_json::json!({"trainer": request.trainer_id}),
                        );
                        let species = data
                            .minnesota_trainer_lead_hint(&request, &party)
                            .unwrap_or(fallback);
                        TrainerLead {
                            trainer_id: request.trainer_id,
                            party_peak: peak,
                            species,
                        }
                    }));
                    // The player's lead can start while the trainer team is
                    // being resolved. Leave the remaining mesh slots open.
                    return out;
                }
            } else {
                add(authored, Front);
            }
        }
    }
    // Fill the remaining slots with current-time local wild candidates.
    if let Some(wild) = data.wild_encounters.get(&snapshot.overworld.map_name) {
        let (surface, table) = if matches!(
            snapshot.overworld.mode,
            MovementMode::Surf | MovementMode::SurfPika
        ) {
            (EncounterSurface::Water, wild.water.as_ref())
        } else {
            let grass = wild.zone_at(snapshot.overworld.tile.x, snapshot.overworld.tile.y)
                .map(|z| &z.grass)
                .or(wild.grass.as_ref());
            (EncounterSurface::Grass, grass)
        };
        if let Some(table) = table {
            use crystal_core::world::encounters::TimeOfDay;
            let slots = match snapshot.progression.time.time_of_day {
                TimeOfDay::Morning => &table.morning,
                TimeOfDay::Day => &table.day,
                TimeOfDay::Night => &table.night,
            };
            if snapshot.overworld.map_name.starts_with("Mn")
                && let Ok(chances) = data.encounter_slot_tables.table_for_surface(surface)
            {
                for (species, _) in likely_opponents(slots, chances).into_iter().take(wild_budget) {
                    add(species, Front);
                }
            } else {
                for slot in slots.iter().take(2) {
                    add(&slot.species, Front);
                }
            }
        }
    }
    for slot in snapshot.party.slots.iter().skip(1).take(5) {
        add(&slot.pokemon.species.id, Back);
    }
    out
}

pub(super) fn run(
    settings: Res<crystal_voxel_view::VoxelViewSettings>,
    runtime: Res<BevyRuntimeShell>,
    view: Option<Res<crystal_voxel_view::VoxelViewStatus>>,
    time: Res<Time<bevy::time::Real>>,
    mut art: ResMut<RenderedTilesetArt>,
    mut warm: Local<Lookahead>,
    prefetch: Option<Res<BattleMeshPrefetch>>,
) {
    if !warm.predictions.is_empty() {
        warm.poll(&mut art.battle_models);
    }
    if settings.enabled && runtime.visible_battle_transition.is_some() {
        art.battle_models.confirmed(&runtime);
        warm.trainer_job = None;
        // Single-use CPU buffers are consumed at reveal. Allow the next
        // field plan to replenish them, without expanding the skin budget.
        warm.mesh_attempts.clear();
        warm.mesh_candidates = 0;
        warm.plan.clear();
        warm.next_plan = 0.;
        warm.revision = None;
    }
    if !settings.enabled || runtime.visible_battle_transition.is_some()
        || view.is_some_and(|v| v.scene_held || v.terrain_pending || v.warming_field || v.models_pending)
    {
        return;
    }
    if let Some(job) = &mut warm.trainer_job {
        let Some(lead) = future::block_on(future::poll_once(job)) else {
            return;
        };
        warm.trainer_job = None;
        warm.trainer = Some(lead);
        warm.revision = None;
        warm.next_plan = 0.;
    }
    let Some((revision, snapshot)) = runtime.cached_snapshot.as_ref() else {
        return;
    };
    if *revision != runtime.snapshot_revision {
        return;
    }
    let limit = prediction_limit(&snapshot.overworld.map_name, AsyncComputeTaskPool::get().thread_num());
    if warm.predictions.len() >= limit {
        return;
    }
    let now = time.elapsed_secs_f64();
    if warm.revision != Some(*revision) && now >= warm.next_plan {
        let plan = candidates(snapshot, &runtime, &mut warm);
        let count = if snapshot.battle.is_none() && prefetch.is_some() {
            BattleMeshPrefetch::MAX_MODELS
        } else {
            0
        };
        warm.mesh_attempts.retain(|id| plan.iter().take(count).any(|(name, _)| name == id));
        if count != 0 && snapshot.overworld.map_name.starts_with("Mn")
            && let Some(cache) = prefetch.as_deref()
        {
            cache.prioritize(plan.iter().take(count).map(|(id, _)| id.as_str()));
        }
        warm.mesh_candidates = count;
        warm.plan = plan;
        warm.revision = Some(*revision);
        warm.next_plan = now + 0.25;
    }
    warm.dispatch(&runtime.asset_root, &art.battle_models, prefetch.as_deref(), limit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wild_priority_combines_levels_and_preserves_ties() {
        let slots = ["OATLET", "NIBBIN", "NIBBIN", "TESSLARV"].map(|species| WildEncounter {
            species: species.into(),
            level: 5,
        });
        let chances = [25, 50, 75, 100].into_iter().enumerate()
            .map(|(slot, threshold)| EncounterSlotChance { threshold, slot })
            .collect::<Vec<_>>();
        assert_eq!(
            likely_opponents(&slots, &chances),
            [("NIBBIN", 50), ("OATLET", 25), ("TESSLARV", 25)]
        );
    }

    fn sheet(name: &str, side: PokemonSpriteSide) -> Arc<PokemonSheet> {
        Arc::new(PokemonSheet {
            species: name.to_owned(),
            side,
            normal: [[0; 3]; 4],
            shiny: Default::default(),
            source: image::RgbaImage::new(8, 8),
        })
    }

    #[test]
    fn decoded_picture_is_published_without_waiting_for_a_mesh_result() {
        let pool = bevy::tasks::TaskPoolBuilder::new().num_threads(1).build();
        let picture = sheet("one", PokemonSpriteSide::Front);
        let pending = |name: &str, picture| Prediction {
            species: name.to_owned(),
            side: PokemonSpriteSide::Front,
            worker: pool.spawn(std::future::pending()),
            picture: Some(Arc::new(picture)),
        };
        let mut warm = Lookahead {
            predictions: vec![
                pending("two", std::sync::OnceLock::new()),
                pending("one", std::sync::OnceLock::from(picture.clone())),
            ],
            ..Default::default()
        };
        let mut entry = Entry::default();
        warm.poll(&mut entry);
        assert!(warm.predictions[0].picture.is_some());
        assert!(warm.predictions[1].picture.is_none());
        assert!(Arc::ptr_eq(&entry.sheets[0], &picture));
    }

    #[test]
    fn only_fully_warmed_models_skip_confirmed_work() {
        let mut entry = Entry {
            lineup: [Some("BIRCHIT"), Some("NIBBIN"), None, Some("NIBBIN")]
                .map(|id| id.map(str::to_owned)),
            ..Default::default()
        };
        entry.warmed.insert("BIRCHIT".to_owned());
        assert_eq!(entry.missing_models(), ["NIBBIN"]);
        entry.warmed.insert("NIBBIN".to_owned());
        assert!(entry.missing_models().is_empty());
        entry.lineup[1] = Some("OATLET".to_owned());
        assert_eq!(entry.missing_models(), ["OATLET"]);
    }

    #[test]
    fn speculation_preserves_room_for_other_jobs() {
        assert_eq!(prediction_limit("MnRoute16", 1), 1);
        assert_eq!(prediction_limit("MnRoute16", 3), 1);
        assert_eq!(prediction_limit("MnRoute16", 4), 2);
        assert_eq!(prediction_limit("MnRoute16", 32), 2);
        assert_eq!(prediction_limit("Route29", 8), 1);
    }

    #[test]
    fn sheet_cache_keeps_front_and_back_separate_and_evicts_oldest() {
        let mut entry = Entry::default();
        entry.retain(sheet("one", PokemonSpriteSide::Front));
        entry.retain(sheet("one", PokemonSpriteSide::Back));
        entry.retain(sheet("one", PokemonSpriteSide::Back));
        assert_eq!(entry.sheet_bytes, 2 * 8 * 8 * 4);
        for index in 0..MAX_SHEETS - 1 {
            entry.retain(sheet(&index.to_string(), PokemonSpriteSide::Front));
        }
        assert!(entry.cached("one", PokemonSpriteSide::Front).is_none());
        assert!(entry.cached("one", PokemonSpriteSide::Back).is_some());
        assert_eq!(entry.sheets.len(), MAX_SHEETS);
    }

    #[test]
    fn speculative_skin_budget_is_process_bounded_and_far_below_roster() {
        assert!(MAX_SPECULATIVE_SKINS >= 6 && MAX_SPECULATIVE_SKINS <= 16);
        assert!(Lookahead::default().attempted.is_empty());
    }
}
