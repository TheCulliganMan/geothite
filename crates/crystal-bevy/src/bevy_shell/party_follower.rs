//! The walking partner retraces the trainer's last square of travel. All
//! history belongs to the renderer, outside map objects and scripted escorts.

mod ledge;
#[cfg(feature = "voxel-view")]
mod passage;

use std::collections::VecDeque;
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::{
    Assets, Commands, Entity, Image, Local, Query, Res, ResMut, Sprite, Transform, Vec2,
    Visibility, With, Without,
};
use crystal_assets::minnesota_small_sprite::FieldPose;
use crystal_core::models::pokemon::Pokemon;
use crystal_core::world::collision::{is_permission_passable, is_warp_permission, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_core::world::session::ConnectionTransition;
use crystal_render_api::VisualGroundGait;
#[cfg(feature = "voxel-view")]
use crystal_render_api::{VisualActor, VisualActorId, VisualCompanionHop, VisualPokemonModelPalette};
use crystal_runtime::{
    RuntimeMapCatalogSnapshot, RuntimeShellSnapshot, RuntimeTilesetCatalogSnapshot,
};

use super::{
    BevyRuntimeShell, PlayerMarker, PlayfieldBridgeTile, PlayfieldPriorityTile, PlayfieldTile,
    RENDER_TILES_PER_RUNTIME_TILE, RenderedViewport, RuntimeTickTimer, SpriteFrame, TILE_SIZE,
    VisibleObjectSprite, bridge_source_overlay, overworld_entity_depth, pokemon_overworld_art,
    retained_field_fullscreen_active, visible_movement_progress_with_subframe,
    visible_non_overworld_screen_active, visible_pokemon_is_shiny,
};

const STEP: f32 = TILE_SIZE * RENDER_TILES_PER_RUNTIME_TILE as f32;
const OBJECT_CLEARANCE: f32 = 0.65;

#[cfg(feature = "voxel-view")]
pub(super) use crystal_render_api::VisualCompanion as Companion;

#[cfg(not(feature = "voxel-view"))]
#[derive(bevy::prelude::Component)]
pub(super) struct Companion {}

#[derive(Default)]
pub(super) struct State {
    trail: Trail,
    crossing: Option<ledge::Crossing>,
    lead: Option<Lead>,
    #[cfg(feature = "voxel-view")]
    airborne: Option<Hop>,
    #[cfg(feature = "voxel-view")]
    passage: passage::Passage,
    #[cfg(feature = "voxel-view")]
    quiet_since: Option<u64>,
}

struct Lead {
    species: String,
    shiny: bool,
    frames: Option<[[SpriteFrame; 3]; 4]>,
    #[cfg(feature = "voxel-view")]
    source: Arc<str>,
    #[cfg(feature = "voxel-view")]
    palette: Option<VisualPokemonModelPalette>,
}

impl Lead {
    fn load(shell: &BevyRuntimeShell, mon: &Pokemon, images: &mut Assets<Image>) -> Self {
        let species = &mon.species.id;
        let shiny = visible_pokemon_is_shiny(mon);
        // Region is already gated by the trail. The installed species bank,
        // not membership in the curated Dex, decides whether this partner walks.
        let frames = pokemon_overworld_art::follower_frames(&shell.asset_root, mon, images)
            .ok()
            .flatten();
        #[cfg(feature = "voxel-view")]
        let token = species.to_ascii_lowercase();
        #[cfg(feature = "voxel-view")]
        if frames.is_some() {
            super::prepare_regional_species(&shell.asset_root, species);
        }
        Self {
            species: species.clone(),
            shiny,
            frames,
            #[cfg(feature = "voxel-view")]
            source: format!(
                "species:{species}:pokemon_overworld:{token}:{}",
                if shiny { "shiny" } else { "normal" },
            )
            .into(),
            #[cfg(feature = "voxel-view")]
            palette: shiny.then(|| shiny_palette(shell, &token)).flatten(),
        }
    }
}

#[cfg(feature = "voxel-view")]
pub(super) fn shiny_palette(shell: &BevyRuntimeShell, token: &str) -> Option<VisualPokemonModelPalette> {
    use super::{PokemonSpriteSide, load_pokemon_palette};

    let palette = |shiny| {
        load_pokemon_palette(&shell.asset_root, token, PokemonSpriteSide::Front, shiny).ok()
    };
    Some(VisualPokemonModelPalette {
        normal: palette(false)?,
        appearance: palette(true)?,
    })
}

#[derive(Default)]
struct Trail {
    map: String,
    previous: Option<PreviousRoute>,
    // Positions in walking squares with +Y north, independent of scrolling.
    points: VecDeque<Vec2>,
    last_origin: Option<TilePosition>,
    resting: Option<Pose>,
    stride: f32,
}

// A connection can outlive both its input frame and the presentation cache.
// Keep only the departing map's live blocks and the shared tileset catalog.
pub(super) struct Crossing {
    step: ConnectionTransition,
    grid_departure: Option<TilePosition>,
    source: Arc<RuntimeMapCatalogSnapshot>,
    sheets: Arc<Vec<RuntimeTilesetCatalogSnapshot>>,
}

impl Crossing {
    pub(super) fn capture(
        step: &ConnectionTransition,
        before: &RuntimeShellSnapshot,
        continuous: bool,
    ) -> Option<Self> {
        if !step.destination.map_name.starts_with("Mn")
            || before.overworld.map_name != step.trigger.map_name
            || before.overworld.mode != MovementMode::Normal
        {
            return None;
        }
        let source = before
            .maps
            .iter()
            .find(|map| map.map_name == step.trigger.map_name)?;
        Some(Self {
            step: step.clone(),
            grid_departure: (!continuous).then_some(before.overworld.tile),
            source: Arc::clone(source),
            sheets: Arc::clone(&before.tilesets),
        })
    }

    pub(super) fn at_landing(&self, tile: TilePosition) -> bool {
        self.step.destination.tile == tile
    }
}

struct PreviousRoute {
    name: String,
    origin: Vec2,
}

impl PreviousRoute {
    fn local_tile(&self, tile: TilePosition) -> TilePosition {
        tile_at(position(tile) - self.origin)
    }

    fn permission(&self, crossing: &Crossing, tile: TilePosition) -> Option<u8> {
        let map = &crossing.source;
        if map.map_name != self.name {
            return None;
        }
        let tileset = crossing
            .sheets
            .iter()
            .find(|tileset| tileset.tileset_id == map.attributes.tileset_name)?;
        let token = super::map_tile_collision_token(map, tileset, self.local_tile(tile))?;
        crystal_assets::resolve_collision_token(token).ok()
    }
}

#[derive(Clone, Copy)]
struct Pose {
    point: Vec2,
    // Only the sprite bank and tile permissions need a cardinal direction.
    facing: Vec2,
    frame: FieldPose,
}

impl Pose {
    fn picture<'a>(&self, lead: &'a Lead, orbit: usize) -> Option<&'a SpriteFrame> {
        // The camera turns in Down, Left, Up, Right order. Native
        // field banks store Down, Up, Left, Right.
        let facing = match direction(self.facing) {
            Direction::Down => 0,
            Direction::Left => 1,
            Direction::Up => 2,
            Direction::Right => 3,
        };
        let side = [0, 2, 1, 3][(facing + orbit) % 4];
        Some(&lead.frames.as_ref()?[side][self.frame.index()])
    }
}

fn position(tile: TilePosition) -> Vec2 {
    Vec2::new(f32::from(tile.x), -f32::from(tile.y))
}

fn tile_at(point: Vec2) -> TilePosition {
    TilePosition::new(point.x.round() as i16, -point.y.round() as i16)
}

fn direction(delta: Vec2) -> Direction {
    if delta.x.abs() > delta.y.abs() {
        if delta.x > 0. {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if delta.y > 0. {
        Direction::Up
    } else {
        Direction::Down
    }
}

impl Trail {
    fn reset(&mut self) {
        self.resting = None;
        self.previous = None;
        self.points.clear();
        self.last_origin = None;
        self.stride = 0.;
    }

    fn enter_map(
        &mut self,
        map: &str,
        connection: Option<&ConnectionTransition>,
        grid_departure: Option<TilePosition>,
    ) {
        if self.map == map {
            return;
        }
        self.resting = None;
        if let Some(connection) = connection.filter(|step| {
            step.trigger.map_name == self.map && step.destination.map_name == map
        }) {
            // The last displayed frame may still be short of the edge and
            // arrival callbacks can finish before the next draw. Preserve the
            // exact corner for grid movement without snapping fractional walks.
            if let Some(from) = grid_departure {
                self.record(position(from));
            }
            // The trigger and destination name the same square. Move the entire
            // path into the new coordinates, including turns and fractional steps.
            let origin = position(connection.destination.tile) - position(connection.trigger.tile);
            for point in &mut self.points {
                *point += origin;
            }
            self.previous = Some(PreviousRoute {
                name: std::mem::take(&mut self.map),
                origin,
            });
            // The renderer already supplies the new step's origin in this map.
            self.last_origin = None;
        } else {
            self.reset();
        }
        map.clone_into(&mut self.map);
    }

    fn record(&mut self, point: Vec2) -> bool {
        let Some(&last) = self.points.back() else {
            self.points.push_back(point);
            return false;
        };
        let delta = point - last;
        let distance = delta.length();
        if distance > 1.01 {
            // A discontinuity is a warp, never a route across intervening walls.
            self.reset();
            self.points.push_back(point);
            return false;
        }
        if distance < 0.0001 {
            return false;
        }
        // Keep both segments at a reversal. The modeled partner can step
        // aside without changing the trail that the two views share.
        if self.points.len() >= 2 {
            let previous = last - self.points[self.points.len() - 2];
            if delta.dot(previous) > 0. && delta.perp_dot(previous) == 0. {
                self.points.pop_back();
            }
        }
        self.points.push_back(point);
        self.stride = (self.stride + distance) % 2.;
        true
    }

    fn follow(&mut self, point: Vec2, from: Option<TilePosition>) -> Option<Pose> {
        // No new player step means no new partner placement. In particular,
        // removing a pickup, paging through its receipt and turning in place
        // do not move the partner. Still recheck live terrain and actors below.
        if from.is_none()
            && self.points.back() == Some(&point)
            && let Some(pose) = self.resting
        {
            self.last_origin = None;
            return Some(pose);
        }
        let moving = self.extend(point, from);
        self.behind(1., moving)
    }

    fn extend(&mut self, point: Vec2, from: Option<TilePosition>) -> bool {
        self.resting = None;
        // Include the exact committed corner when the display skipped the
        // landing frame between two consecutive grid steps.
        if from != self.last_origin
            && let Some(start) = from.map(position)
            && point.distance(start) <= 1.01
        {
            self.record(start);
        }
        self.last_origin = from;
        self.record(point) || from.is_some()
    }

    fn behind(&mut self, mut behind: f32, moving: bool) -> Option<Pose> {
        // Walk the polyline backwards. A right-angle turn therefore happens
        // at the square the trainer turned on, even at fractional 3D speeds.
        for end in (1..self.points.len()).rev() {
            let delta = self.points[end] - self.points[end - 1];
            let length = delta.length();
            if behind > length + 0.0001 {
                behind -= length;
                continue;
            }
            let point = self.points[end] - delta * (behind / length).min(1.);
            self.points.drain(..end - 1);
            let frame = if moving {
                FieldPose::travel(self.stride.fract(), self.stride >= 1.0)
            } else {
                FieldPose::Rest
            };
            let facing = delta / length;
            self.resting = Some(Pose { point, facing, frame: FieldPose::Rest });
            return Some(Pose { point, facing, frame });
        }
        None
    }
}

type Ground = (
    With<PlayfieldTile>,
    Without<PlayfieldPriorityTile>,
    Without<PlayfieldBridgeTile>,
    Without<Companion>,
);

/// One four-frame action on the partner's existing 110 ms sprite clock.
/// The sprite keeps its two height levels. The model follows a parabola
/// over exactly the same interval and can land during the next step.
#[derive(Clone, Copy)]
struct Hop {
    peak: f32,
    landing_ms: u64,
}

impl Hop {
    const FRAME_MS: u64 = 110;
    const DURATION_MS: u64 = 4 * Self::FRAME_MS;

    fn sample(tick: u64, now: u64, peak: f32) -> Option<Self> {
        // The first beat is a planted anticipation. It leaves the two
        // classic four-frame hops at ticks 3–6 and 9–12 unchanged.
        let first = match tick {
            2..=6 => 2,
            8..=12 => 8,
            _ => return None,
        };
        let age = (tick - first) * Self::FRAME_MS + now % Self::FRAME_MS;
        Some(Self { peak, landing_ms: now + Self::FRAME_MS + Self::DURATION_MS - age })
    }

    fn sprite(self, now: u64) -> f32 {
        let remaining = self.landing_ms.saturating_sub(now);
        match remaining.saturating_sub(1) / Self::FRAME_MS {
            1 | 2 => self.peak,
            0 | 3 if remaining > 0 => self.peak * 0.5,
            _ => 0.,
        }
    }

    #[cfg(feature = "voxel-view")]
    fn flight(
        active: &mut Option<Self>,
        cue: Option<Self>,
        previous: u64,
        now: u64,
    ) -> Option<VisualCompanionHop> {
        // Take the weight before leaving the ground. Do not start a
        // jump if the trainer interrupted that preparation, or join a
        // hop at its apex when the trainer stops.
        if let Some(next) = cue {
            let remaining = next.landing_ms.saturating_sub(now);
            if remaining > Self::DURATION_MS {
                let phase = 1. - remaining as f32 / Self::DURATION_MS as f32;
                return (next.peak > 0.).then_some(VisualCompanionHop {
                    phase,
                    peak: STEP * next.peak,
                    ledge_span: None,
                });
            }
            // The first sprite beat spans 110 ms. Arriving near its end
            // used to bring a resting partner straight to 3/4 height.
            // Start only on the render that crossed takeoff.
            let since_takeoff = Self::DURATION_MS - remaining;
            if since_takeoff < Self::FRAME_MS && since_takeoff <= now.saturating_sub(previous) {
                *active = Some(next);
            }
        }
        let hop = (*active)?;
        let recovery = if hop.peak > 0. { Self::FRAME_MS } else { 0 };
        if now >= hop.landing_ms + recovery {
            *active = None;
            return None;
        }
        let elapsed = (now + Self::DURATION_MS).saturating_sub(hop.landing_ms);
        let phase = elapsed as f32 / Self::DURATION_MS as f32;
        Some(VisualCompanionHop { phase, peak: STEP * hop.peak, ledge_span: None })
    }
}

// A stationary partner can look around, turn toward a nearby resident or
// hop. The path point, travel direction and blocked tiles remain authoritative.
fn idle(
    pose: &mut Pose,
    trainer: Vec2,
    mon: &Pokemon,
    shell: &BevyRuntimeShell,
    map: &str,
    ms: u64,
) -> Option<Hop> {
    use crystal_core::northstar::weather::Sky;
    use crystal_core::northstar::{day, partner_id};

    use super::outings::camp::habits::{Habit, signature, temperament};

    let state = shell.shell.session().state();
    let habit = signature(&mon.species.id).0;
    let sky = Sky::at(&state.time, map);
    let temperament = temperament(mon);
    let memory = state.northstar.partners.get(&partner_id(mon));
    let today = day(&state.time);
    let favorite = memory.is_some_and(|m| m.last_game == today || m.last_walk == today);
    let interval = if favorite { 42 } else { 53 + temperament as u64 * 4 };
    let tick = (ms / Hop::FRAME_MS + mon.species.int_id as u64 * 7) % interval;
    if tick >= 17 {
        return None;
    }
    let happy = mon.happiness > 175 || favorite;
    let lively = matches!(habit, Habit::Dance | Habit::Play)
        || happy
        || sky.weather.wet() && habit == Habit::Swim
        || sky.night() && habit == Habit::Glow;
    if tick < 6 && happy {
        pose.facing = (trainer - pose.point).try_normalize().unwrap_or(pose.facing);
    } else if matches!(habit, Habit::Sing | Habit::Glow) && sky.night() {
        pose.facing = Vec2::Y;
    } else if tick < 12 {
        pose.facing = if temperament % 2 == 0 { Vec2::NEG_X } else { Vec2::X };
    }
    let peak = if lively {
        0.11
    } else if habit == Habit::Dig {
        -0.04
    } else {
        return None;
    };
    Hop::sample(tick, ms, peak)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Presence {
    Walk,
    Hidden,
    Reset,
}

// Only ownership of the visible field matters. A script, text window or
// interaction record says nothing about whether the player is still on foot.
fn presence(on_foot: bool, field_visible: bool, exclusive: bool) -> Presence {
    if !on_foot {
        Presence::Reset
    } else if !field_visible || exclusive {
        Presence::Hidden
    } else {
        Presence::Walk
    }
}

fn field_presence(
    shell: &BevyRuntimeShell,
    view: &RenderedViewport,
    arriving: bool,
    follow_ledge: bool,
) -> Presence {
    let world = shell.shell.session().overworld();
    let snapshot = shell.cached_snapshot.as_ref().map(|(_, snapshot)| snapshot);
    let on_foot = world.map.name.starts_with("Mn")
        && !view.title_active
        && world.player.mode == MovementMode::Normal
        && world.following.is_none()
        && shell.visible_player_sprite_y_offset == 0
        && shell.pending_overworld_warp_scene.is_none()
        && shell.player_canoe_shore_step.is_none()
        && (shell.visible_ledge_jump.is_none() || follow_ledge)
        && shell.visible_fly_animation.is_none()
        && shell.visible_blackout_phase.is_none()
        && shell.visible_continue_screen.is_none()
        && !shell.new_game_pre_overworld;
    let field_visible = view.map_name.as_deref() == Some(world.map.name.as_str())
        && !visible_non_overworld_screen_active(shell)
        && !retained_field_fullscreen_active(shell)
        && !shell.shell.has_active_battle()
        && shell.visible_battle_transition.is_none()
        && shell.visible_evolution.is_none()
        && shell.visible_walk_warp_phase.is_none()
        && shell.screen_fade.is_none();
    let exclusive = shell.visible_script_movement_scene.is_some()
        || (!arriving && shell.pending_scene_script.is_some())
        || shell.visible_fishing_animation.is_some()
        || snapshot.is_some_and(|view| {
            view.overworld_player_hidden || super::northstar_rescue::stages_partner(view)
        });
    match shell.visible_script_movement.as_ref() {
        Some(step) if step.object_id == "PLAYER" => Presence::Reset,
        step => presence(on_foot, field_visible, exclusive || step.is_some()),
    }
}

#[derive(SystemParam)]
pub(super) struct Scene<'w, 's> {
    shell: Res<'w, BevyRuntimeShell>,
    time: Res<'w, bevy::prelude::Time>,
    timer: Option<Res<'w, RuntimeTickTimer>>,
    view: Res<'w, RenderedViewport>,
    ground: Query<'w, 's, &'static Visibility, Ground>,
    players: Query<
        'w,
        's,
        (&'static Transform, &'static Sprite, &'static Visibility),
        (With<PlayerMarker>, Without<Companion>),
    >,
    objects: Query<
        'w,
        's,
        (&'static Transform, &'static Visibility),
        (With<VisibleObjectSprite>, Without<Companion>),
    >,
    #[cfg(feature = "voxel-view")]
    settings: Option<Res<'w, crystal_voxel_view::VoxelViewSettings>>,
}

struct Drawing {
    companion: Companion,
    transform: Transform,
    sprite: Sprite,
}

impl Scene<'_, '_> {
    fn drawing(&self, state: &mut State, images: &mut Assets<Image>) -> Option<Drawing> {
        let shell = &*self.shell;
        let view = &*self.view;
        let world = shell.shell.session().overworld();
        let map = &world.map.name;
        let crossing = shell
            .party_crossing
            .as_ref()
            .filter(|crossing| crossing.step.destination.map_name == *map);
        let arriving = crossing.is_some_and(|crossing| crossing.at_landing(world.player.tile));
        let reduced = super::northstar_opening::prefers_reduced_motion();
        #[cfg(feature = "voxel-view")]
        let follow_ledge = !reduced && self.settings.as_ref().is_some_and(|s| s.enabled);
        #[cfg(not(feature = "voxel-view"))]
        let follow_ledge = false;
        let policy = field_presence(shell, view, arriving, follow_ledge);
        if !follow_ledge || state.trail.map != *map || policy == Presence::Reset {
            state.crossing = None;
        }
        if policy == Presence::Reset {
            state.trail.reset();
            return None;
        }
        state.trail.enter_map(
            map,
            crossing.map(|crossing| &crossing.step),
            crossing.and_then(|crossing| crossing.grid_departure),
        );
        if policy == Presence::Hidden {
            return None;
        }
        let (left, top) = view.viewport_origin?;
        let ground_visibility = self.ground.single().ok()?;
        let (trainer, sprite, visibility) = self.players.single().ok()?;
        if *visibility == Visibility::Hidden || *ground_visibility == Visibility::Hidden {
            return None;
        }
        // Follow the same interpolated step as the trainer. A newly composed
        // viewport can change its origin and scroll transform independently.
        // Neither should ever add a segment to the walking trail.
        let from = shell.player_walk_from.filter(|_| shell.player_walk_frame_ticks > 0);
        let target = position(world.player.tile);
        let jump = shell.visible_ledge_jump;
        let subframe = self.timer.as_ref().map_or(0., |timer| timer.presentation_subframe());
        let offset = jump.map_or_else(
            || shell.natural_movement.presented_displacement(
                map, world.player.tile, self.timer.as_deref(),
            ),
            |step| step.ground_offset(subframe),
        );
        let here = if let Some(step) = jump {
            position(step.from).lerp(position(step.to), step.progress(0.)) + offset / STEP
        } else if let Some(start) = from {
            let progress = visible_movement_progress_with_subframe(
                shell.player_walk_frame_ticks,
                shell.player_walk_total_ticks,
                subframe,
            );
            position(start).lerp(target, progress) + offset / STEP
        } else {
            target + offset / STEP
        };
        let mut pose = state.follow(here, from, jump, self.time.delta_secs())?;
        // Only the two supports are walkable. Never sample the middle
        // of an authorized jump as a new standing tile.
        let support = state.crossing.as_ref().and_then(ledge::Crossing::landing);
        let tile = tile_at(support.unwrap_or(pose.point));
        let traversal = MovementMode::Normal.traversal_state();
        // A trainer can stop at the boundary with the partner still on the
        // previous route. Use the exact live blocks from before the step.
        let permission = sample_collision(&world.map, &world.tileset, tile)
            .map(|cell| cell.permission)
            .or_else(|| state.trail.previous.as_ref()?.permission(crossing?, tile))?;
        let center = trainer.translation.truncate() + offset + (pose.point - here) * STEP
            - Vec2::Y * super::visible_ledge_jump_y_offset(jump);
        let contact = center + (support.unwrap_or(pose.point) - pose.point) * STEP;
        if is_warp_permission(permission)
            || !is_permission_passable(permission, direction(pose.facing), traversal)
            || self.objects.iter().any(|(actor, visibility)| {
                *visibility != Visibility::Hidden
                    && actor.translation.truncate().distance(contact) < STEP * OBJECT_CLEARANCE
            })
        {
            return None;
        }
        let party = &shell.shell.session().state().storage.party;
        let mon = party
            .pokemon
            .iter()
            .flatten()
            .find(|mon| mon.hp > 0 && !mon.is_egg && mon.species.id != "EGG")?;
        if state.lead.as_ref().is_none_or(|lead| {
            lead.species != mon.species.id || lead.shiny != visible_pokemon_is_shiny(mon)
        }) {
            state.lead = Some(Lead::load(shell, mon, images));
            #[cfg(feature = "voxel-view")]
            {
                state.airborne = None;
            }
        }
        let lead = state.lead.as_ref()?;
        #[cfg(feature = "voxel-view")]
        let (aside, heading) = if follow_ledge && support.is_none() && jump.is_none() {
            let nearby = self.objects.iter().filter_map(|(actor, visibility)| {
                (*visibility != Visibility::Hidden)
                    .then(|| (actor.translation.truncate() - center) / STEP)
            });
            state.passage.step(pose, here, nearby)
        } else {
            state.passage = passage::Passage::default();
            (Vec2::ZERO, pose.facing)
        };
        let now = self.time.elapsed().as_millis() as u64;
        // Free movement keeps its final offset when the trainer stops between
        // tile centers. A planted stride frame alone can also occur mid-walk.
        let resting = from.is_none()
            && pose.frame == FieldPose::Rest
            && matches!(
                shell.natural_movement.gait(map, world.player.tile),
                None | Some(VisualGroundGait::Standing)
            );
        let quiet = resting && !reduced && state.crossing.as_ref().is_none_or(ledge::Crossing::settled);
        // The model may still be facing into a corner when movement ends.
        // Let its neck and body settle before a fresh idle can turn it away.
        #[cfg(feature = "voxel-view")]
        let quiet = if quiet && follow_ledge {
            now.saturating_sub(*state.quiet_since.get_or_insert(now)) >= 420
        } else {
            state.quiet_since = None;
            quiet
        };
        let hop = if quiet {
            idle(&mut pose, here, mon, shell, map, now)
        } else {
            None
        };
        let sprite_center = center + Vec2::Y * hop.map_or(0., |beat| beat.sprite(now) * STEP);
        #[cfg(feature = "voxel-view")]
        let orbit = self.settings.as_ref().filter(|s| s.enabled).map_or(0, |s| {
            (s.camera.rotation_step / 2.).round().rem_euclid(4.) as usize
        });
        #[cfg(not(feature = "voxel-view"))]
        let orbit = 0;
        let picture = pose.picture(lead, orbit)?;
        let size = sprite.custom_size.unwrap_or(picture.size);
        let depth = bridge_source_overlay::actor_depth(
            overworld_entity_depth(tile, None, (left, top)),
            view.bridge_scene,
            traversal,
        );
        let follower = Companion {
            #[cfg(feature = "voxel-view")]
            hop: if reduced {
                state.airborne = None;
                None
            } else if let Some(leap) = state.crossing.as_ref().and_then(ledge::Crossing::cue) {
                state.airborne = None;
                Some(leap)
            } else {
                let previous = self.time.elapsed().saturating_sub(self.time.delta());
                Hop::flight(&mut state.airborne, hop, previous.as_millis() as u64, now)
            },
            #[cfg(feature = "voxel-view")]
            actor: VisualActor {
                // Current objects use u16 slots and neighbors set bit 31.
                id: VisualActorId::Object(1 << 16),
                source_id: Arc::clone(&lead.source),
                model_palette: lead.palette,
                texture: picture.handle.clone(),
                center: center + aside * STEP,
                size,
                flip_x: false,
                above_priority: false,
                facing: Some(if aside == Vec2::ZERO { pose.facing } else { heading }),
            },
        };
        Some(Drawing {
            companion: follower,
            transform: Transform::from_translation(sprite_center.extend(depth)),
            sprite: Sprite {
                image: picture.handle.clone(),
                custom_size: Some(size),
                ..Default::default()
            },
        })
    }
}

pub(super) fn draw(
    mut commands: Commands,
    scene: Scene,
    mut followers: Query<(Entity, &mut Companion, &mut Transform, &mut Sprite)>,
    mut images: ResMut<Assets<Image>>,
    mut state: Local<State>,
) {
    let Some(next) = scene.drawing(&mut state, &mut images) else {
        #[cfg(feature = "voxel-view")]
        {
            state.airborne = None;
            state.passage = passage::Passage::default();
            state.quiet_since = None;
        }
        for (entity, ..) in &mut followers {
            commands.entity(entity).despawn();
        }
        return;
    };
    if let Ok((_, mut follower, mut transform, mut sprite)) = followers.single_mut() {
        *follower = next.companion;
        if transform.translation != next.transform.translation {
            *transform = next.transform;
        }
        if sprite.image != next.sprite.image || sprite.custom_size != next.sprite.custom_size {
            *sprite = next.sprite;
        }
    } else {
        commands.spawn((next.companion, next.transform, next.sprite));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec2;
    use crystal_core::map::MapConnection;
    use crystal_core::world::map::TilePosition;
    use crystal_core::world::session::{
        ConnectionDestination, ConnectionTransition, ConnectionTrigger,
    };

    use super::{Presence, Trail, presence, tile_at};

    #[cfg(feature = "voxel-view")]
    #[test]
    fn idle_hop_keeps_the_sprite_frames_and_lands_during_a_step() {
        use super::{Hop, STEP};

        for first in [3, 9] {
            let mut active = None;
            let start = first * Hop::FRAME_MS;
            let before = start - Hop::FRAME_MS / 2;
            let preload = Hop::sample(first - 1, before, 1.).expect("anticipation");
            assert_eq!(preload.sprite(before), 0.);
            let load = Hop::flight(&mut active, Some(preload), before - 16, before)
                .expect("preparation");
            assert!(load.phase < 0. && load.lift() == 0.);
            assert!(Hop::flight(&mut active, None, before, start).is_none());
            for (i, level) in [0.5, 1., 1., 0.5].into_iter().enumerate() {
                let now = start + i as u64 * Hop::FRAME_MS;
                let cue = Hop::sample(first + i as u64, now, 1.).expect("hop frame");
                assert_eq!(cue.sprite(now), level);
                let arriving = (i == 0).then_some(cue);
                let flight = Hop::flight(&mut active, arriving, now - 16, now).expect("in flight");
                assert_eq!(flight.lift(), STEP * [0., 0.75, 1., 0.75][i]);
            }
            let end = start + Hop::DURATION_MS;
            let land = Hop::flight(&mut active, None, end - 16, end).expect("touchdown");
            assert_eq!((land.phase, land.lift()), (1., 0.));
            assert!(Hop::flight(&mut active, None, end, end + Hop::FRAME_MS).is_none());
            assert!(active.is_none());
            let late = Hop::sample(first, start + 97, 1.);
            assert!(Hop::flight(&mut active, late, start + 81, start + 97).is_none());
            let peak = start + 2 * Hop::FRAME_MS;
            let late = Hop::sample(first + 2, peak, 1.);
            assert!(Hop::flight(&mut active, late, peak - 16, peak).is_none());
        }
    }

    #[test]
    fn field_visibility_owns_the_partner() {
        for visible in [false, true] {
            for exclusive in [false, true] {
                assert_eq!(presence(false, visible, exclusive), Presence::Reset);
            }
        }
        assert_eq!(presence(true, false, true), Presence::Hidden);
        assert_eq!(presence(true, false, false), Presence::Hidden);
        assert_eq!(presence(true, true, true), Presence::Hidden);
        assert_eq!(presence(true, true, false), Presence::Walk);
    }

    #[test]
    fn diagonal_trail_keeps_its_heading_when_stopped_between_tiles() {
        let mut trail = Trail::default();
        trail.record(Vec2::ZERO);
        trail.record(Vec2::new(0.5, 0.5));
        let stop = Vec2::new(0.875, 0.875);
        let moving = trail.follow(stop, None).expect("one tile of diagonal travel");
        let resting = trail.follow(stop, None).expect("partner remains on the trail");
        assert!(moving.facing.distance(Vec2::ONE.normalize()) < 0.0001);
        assert_eq!(resting.facing, moving.facing);
        assert_eq!(resting.point, moving.point);
        assert!((resting.point.distance(stop) - 1.).abs() < 0.0001);
    }

    #[test]
    fn stationary_receipt_keeps_the_corner_until_the_next_step() {
        let mut trail = Trail::default();
        let here = Vec2::new(8., -5.);
        let before = trail.follow(here, Some(TilePosition::new(7, 5))).expect("approach");
        for _ in 0..8 {
            let waiting = trail.follow(here, None).expect("field still visible");
            assert_eq!(waiting.point, before.point);
            assert_eq!(waiting.facing, before.facing);
        }
        let next = trail.follow(Vec2::new(8., -6.), None).expect("leave on foot");
        assert_eq!(next.point, here);
        trail.reset();
        assert!(trail.follow(here, None).is_none());
    }

    fn crossing(
        direction: &str,
        trigger: TilePosition,
        landing: TilePosition,
    ) -> ConnectionTransition {
        ConnectionTransition {
            trigger: ConnectionTrigger {
                map_name: "MnA".into(),
                tile: trigger,
                connection: MapConnection {
                    direction: direction.into(),
                    target_map: "MnB".into(),
                    offset: 2,
                },
            },
            destination: ConnectionDestination {
                map_name: "MnB".into(),
                tile: landing,
            },
        }
    }

    #[test]
    fn grid_turn_and_stop_keep_the_partner_on_the_departure_route() {
        let east = crossing("east", TilePosition::new(8, 6), TilePosition::new(0, 2));
        let mut trail = Trail::default();
        trail.enter_map("MnA", None, None);
        // The last frame before the turn was a quarter square short of landing.
        let _ = trail.follow(Vec2::new(7., -5.75), Some(TilePosition::new(7, 5)));
        trail.enter_map("MnB", Some(&east), Some(TilePosition::new(7, 6)));
        let pose = trail
            .follow(Vec2::new(-0.75, -2.), Some(TilePosition::new(-1, 2)))
            .expect("partner follows the turn");
        assert_eq!(pose.point, Vec2::new(-1., -1.25));
        assert_eq!(pose.facing, Vec2::NEG_Y);

        trail.enter_map("MnB", None, None);
        let stopped = trail
            .follow(Vec2::new(0., -2.), None)
            .expect("partner at edge");
        let previous = trail.previous.as_ref().expect("departure route");
        assert_eq!(previous.name, "MnA");
        assert_eq!(
            previous.local_tile(tile_at(stopped.point)),
            TilePosition::new(7, 6)
        );
        let next = trail
            .follow(Vec2::new(1., -2.), None)
            .expect("partner crosses");
        assert_eq!(next.point, Vec2::new(0., -2.));
    }

    #[test]
    fn delayed_grid_draw_keeps_the_last_square_even_without_a_walk_origin() {
        let east = crossing("east", TilePosition::new(8, 6), TilePosition::new(0, 2));
        let mut trail = Trail::default();
        trail.enter_map("MnA", None, None);
        let _ = trail.follow(Vec2::new(6.75, -6.), Some(TilePosition::new(6, 6)));
        trail.enter_map("MnB", Some(&east), Some(TilePosition::new(7, 6)));
        let pose = trail
            .follow(Vec2::new(0., -2.), None)
            .expect("partner after arrival");
        assert_eq!(pose.point, Vec2::new(-1., -2.));
        assert_eq!(pose.facing, Vec2::X);
    }

    #[test]
    fn continuous_crossing_preserves_fractional_motion_but_a_warp_clears_it() {
        let north = crossing("north", TilePosition::new(6, -1), TilePosition::new(2, 7));
        let mut trail = Trail::default();
        trail.enter_map("MnA", None, None);
        trail.record(Vec2::new(6.125, -0.5));
        trail.record(Vec2::new(6.125, 0.5));
        trail.enter_map("MnB", Some(&north), None);
        let pose = trail
            .follow(Vec2::new(2.125, -7.375), None)
            .expect("continuous step");
        assert_eq!(pose.point, Vec2::new(2.125, -8.375));
        assert_eq!(pose.facing, Vec2::Y);

        trail.enter_map("MnC", None, None);
        assert!(trail.previous.is_none());
        assert!(trail.follow(Vec2::new(2.125, -7.), None).is_none());
    }
}
