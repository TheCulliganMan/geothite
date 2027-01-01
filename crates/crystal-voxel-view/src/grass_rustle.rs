//! Sweep grounded actors through existing blades without rebuilding terrain.
use std::collections::VecDeque;
use std::sync::Arc;

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use crystal_render_api::{
    VisualActor, VisualActorId, VisualEffectId, VisualGroundGait, VisualPlayerTraversal,
    VisualWorldFrame, WorldRenderSet,
};

use crate::{
    ReducedMotion, SOURCE_TILE_HEIGHT, TerrainRevisionCache, VoxelMaterial, VoxelViewStatus,
    footing, grass, new_bark_actors, sync_voxel_view,
};

// Shared vertex budget. A lone walker can use the entire history.
const SEGMENTS: usize = 8;
const MAX_SPAN: f32 = 0.068;
const RECOVERY: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType, PartialEq)]
pub(super) struct GrassTrail {
    /// World XZ minimum and maximum, padded for the outermost moving blades.
    pub bounds: Vec4,
    /// Newest footprint of each actor first, followed by older sweeps.
    segments: [Vec4; SEGMENTS],
    /// Signed pressure at both ends, inverse radius and ground elevation.
    pub response: [Vec4; SEGMENTS],
}

impl GrassTrail {
    pub(super) fn active(&self) -> bool {
        self.bounds != Vec4::ZERO
    }
}

#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType, PartialEq)]
pub(super) struct GrassUniform {
    pub trail: GrassTrail,
    /// X: zero selects native height; retained battles remove LCD display zoom.
    /// Y: blossom animation clock, shared by forward and shadow vertex passes.
    pub height_scale: Vec4,
    /// Shared map-space anchor, inverse tile scale and quantized local wind magnitude.
    pub wind: Vec4,
    /// World X/Z, contact radius and presence of a player actually on water.
    pub wake: Vec4,
    /// X powers machinery (-1 for the repaired but stationary mill),
    /// Y permits aquarium swimming, Z is optic speed.
    /// W holds the damp rope and CUT receipt in bits 0 and 1.
    /// A negative value keeps the fittings still.
    pub motion: Vec4,
    /// Seasonal leaf ink by species. Alpha encodes spring or fall strength.
    pub canopy: [Vec4; 8],
}

/// Same anchored field as the lighting plane, but the last component
/// carries local wind response, not a second clock or a gameplay state.
pub(super) fn outdoor_wind(
    mut plane: Vec4,
    weather: Option<&crystal_render_api::VisualOutdoorWeather>,
    snow: bool,
) -> Vec4 {
    use crystal_render_api::VisualSkyFront::*;
    if plane.w <= 0.0 {
        return plane;
    }
    let front = weather.and_then(|w| w.front).unwrap_or(Clear);
    let natural = match front {
        Clear | Mist | Aurora => 0.78,
        Rain => 1.06,
        Wind => 1.38,
        Storm => 1.47,
        Snow => 0.86,
        Flurries => 1.13,
    };
    let precipitation = weather.and_then(|w| w.intensity).unwrap_or(Vec2::ZERO);
    // Quantize the tiny climate changes, so weather cannot invalidate every
    // cloned terrain material on each frame of an animated shower.
    let breeze =
        (natural + 0.14 * precipitation.max_element().clamp(0., 1.)) * if snow { 0.88 } else { 1. };
    plane.w = (breeze.clamp(0.5, 1.55) * 16.).round() / 16.;
    plane
}

struct Stroke {
    from: Vec2,
    to: Vec2,
    ground: f32,
    radius: f32,
    span: f32,
    age: f32,
}

impl Stroke {
    // Hold briefly under the foot, spring just past upright, then settle with
    // zero velocity. A new step never restarts the previous patch's clock.
    fn pressure(age: f32) -> f32 {
        let t = ((age - 0.04) / (RECOVERY - 0.04)).clamp(0.0, 1.0);
        (1.0 - t).powi(2) * (1.5 * std::f32::consts::PI * t).cos()
    }
}

/// Field position and terrain height before cosmetic pose offsets.
pub(super) struct GroundContact {
    id: VisualActorId,
    source: Arc<str>,
    foot: Vec2,
    ground: f32,
}

impl GroundContact {
    pub(super) fn new(actor: &VisualActor, foot: Vec2, ground: f32) -> Self {
        Self {
            id: actor.id,
            source: Arc::clone(&actor.source_id),
            foot,
            ground,
        }
    }
}

struct ActorPath {
    id: VisualActorId,
    source: Arc<str>,
    last: Option<Vec2>,
    seen: bool,
    card: bool,
    strokes: VecDeque<Stroke>,
}

#[derive(Resource, Default)]
struct Rustle {
    map: Arc<str>,
    tile_size: Vec2,
    paths: Vec<ActorPath>,
}

pub(super) fn is_rustle(actor: &VisualActor) -> bool {
    actor.id == VisualActorId::Effect(VisualEffectId::GrassRustle)
}

pub(super) fn retained_height_scale(tile_height: f32) -> Vec4 {
    Vec4::new(SOURCE_TILE_HEIGHT / tile_height, 0.0, 0.0, 0.0)
}

/// Retain the exact terrain finish on a material owned only by rooted grass.
/// A walking spring must not invalidate buildings, trees or actors.
pub(super) fn material(
    cached: &mut Option<Handle<VoxelMaterial>>,
    source: &Handle<VoxelMaterial>,
    materials: &mut Assets<VoxelMaterial>,
) -> Handle<VoxelMaterial> {
    let material = materials
        .get(source)
        .expect("published solid terrain material")
        .clone();
    if let Some(handle) = cached {
        *materials
            .get_mut(&*handle)
            .expect("retained grass material") = material;
        return handle.clone();
    }
    let handle = materials.add(material);
    *cached = Some(handle.clone());
    handle
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<Rustle>().add_systems(
        Update,
        sync.after(sync_voxel_view)
            .after(new_bark_actors::sync)
            .in_set(WorldRenderSet::RenderSync),
    );
}

/// Test the same authored cells as the blade mesher. Include the shoulder of
/// the patch so blades start to part before a foot crosses a tile boundary.
fn near_grass(frame: &VisualWorldFrame, foot: Vec2) -> bool {
    let Some(cell) = footing::tile_at_visual_point(frame, foot) else {
        return false;
    };
    let low = cell.saturating_sub(UVec2::splat(2));
    let high = cell
        .saturating_add(UVec2::splat(2))
        .min(frame.grid_size - UVec2::ONE);
    (low.y..=high.y).any(|y| {
        (low.x..=high.x).any(|x| {
            new_bark_actors::source_at(frame, UVec2::new(x, y))
                .is_some_and(|source| grass::grass_shape(source).is_some())
        })
    })
}

impl ActorPath {
    fn record(&mut self, stroke: Stroke) {
        // Coalesce short straight subframes, but keep a corner at its actual
        // location. Never stretch a segment across a pause or a ledge.
        if let Some(head) = self.strokes.front_mut()
            && head.to == stroke.from
            && head.span + head.age <= MAX_SPAN
            && head.radius == stroke.radius
            && head.ground == stroke.ground
        {
            let a = head.to - head.from;
            let b = stroke.to - stroke.from;
            if a.dot(b) > 0.95 * a.length() * b.length() {
                head.to = stroke.to;
                head.span += head.age;
                head.age = 0.0;
                return;
            }
        }
        if self.strokes.len() == SEGMENTS {
            self.strokes.pop_back();
        }
        self.strokes.push_front(stroke);
    }

    fn sample(
        &mut self,
        frame: &VisualWorldFrame,
        contact: &GroundContact,
        traversal: Option<&VisualPlayerTraversal>,
        origin: Vec2,
        dt: f32,
    ) {
        self.seen = true;
        let point = contact.foot * Vec2::new(1.0, -1.0) - origin;
        let unit = frame.tile_size.min_element();
        let from = self.last.replace(point).unwrap_or(point);
        let distance = point.distance(from);
        let player = self.id == VisualActorId::Player;
        let card = player && frame.actors.iter().any(is_rustle);
        let onset = card && !self.card;
        self.card = card;
        if !distance.is_finite() || distance > 2.5 * unit {
            self.strokes.clear();
            return;
        }
        // Continuous walking can have neither a discrete step nor a rustle
        // card. Keep a single stationary impulse for a published landing.
        let moving = distance > 0.001 * unit;
        if !moving && (!onset || self.strokes.front().is_some_and(|s| s.age < MAX_SPAN)) {
            return;
        }
        if !card && !near_grass(frame, contact.foot) {
            return;
        }
        let running = player && traversal.and_then(|t| t.gait) == Some(VisualGroundGait::Running);
        self.record(Stroke {
            from,
            to: point,
            ground: contact.ground,
            radius: unit * if running { 1.48 } else { 1.25 },
            span: if moving { dt.min(MAX_SPAN) } else { 0.0 },
            age: 0.0,
        });
    }
}

impl Rustle {
    fn advance(
        &mut self,
        frame: &VisualWorldFrame,
        active: bool,
        traversal: Option<&VisualPlayerTraversal>,
        heights: &[f32],
        contacts: &[GroundContact],
        dt: f32,
    ) -> GrassTrail {
        if !active || !frame.active || frame.tile_size.min_element() <= 0.0 {
            self.paths.clear();
            return GrassTrail::default();
        }
        if self.map != frame.map_id || self.tile_size != frame.tile_size {
            *self = Self {
                map: Arc::clone(&frame.map_id),
                tile_size: frame.tile_size,
                ..default()
            };
        }
        for path in &mut self.paths {
            path.seen = false;
            for stroke in &mut path.strokes {
                stroke.age += dt;
            }
            path.strokes.retain(|s| s.age < RECOVERY);
        }

        // Store source coordinates, including the grid's half extent so a
        // viewport resize or a new terrain crop causes no apparent travel.
        let center = frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5;
        let origin = frame.center * Vec2::new(1.0, -1.0) - center * frame.tile_size;
        let traversal = traversal.filter(|t| t.map_id == frame.map_id);
        let airborne = traversal.and_then(|t| t.step).is_some_and(|s| s.ledge_jump);
        let player = frame
            .actors
            .iter()
            .find(|a| a.id == VisualActorId::Player)
            .filter(|p| {
                !airborne && !new_bark_actors::is_surf_avatar(p) && !new_bark_actors::is_canoe(p)
            })
            .and_then(|actor| {
                let foot = footing::actor_ground_point(frame, actor);
                let ground = footing::resolved_footing_height(frame, foot, heights)?;
                Some(GroundContact::new(actor, foot, ground))
            });
        for contact in player.iter().chain(contacts) {
            let index = self
                .paths
                .iter()
                .position(|path| path.id == contact.id && path.source == contact.source)
                .unwrap_or_else(|| {
                    self.paths.push(ActorPath {
                        id: contact.id,
                        source: Arc::clone(&contact.source),
                        last: None,
                        seen: false,
                        card: false,
                        strokes: VecDeque::new(),
                    });
                    self.paths.len() - 1
                });
            self.paths[index].sample(frame, contact, traversal, origin, dt);
        }
        // Let the disturbed patch settle, but never connect a returning
        // actor to its position before a jump, disappearance or slot change.
        self.paths.retain_mut(|path| {
            if !path.seen {
                path.last = None;
                path.card = false;
            }
            path.seen || !path.strokes.is_empty()
        });
        if self.paths.iter().filter(|p| !p.strokes.is_empty()).count() > SEGMENTS {
            // In a crowd, keep the player and the closest fresh contacts.
            let view = frame.view_center * Vec2::new(1.0, -1.0) - origin;
            self.paths.sort_by_key(|path| {
                let head = path.strokes.front();
                (
                    path.id != VisualActorId::Player,
                    head.is_none_or(|s| s.age > 0.0),
                    head.map_or(u32::MAX, |s| s.to.distance_squared(view) as u32),
                )
            });
        }
        self.trail(origin)
    }

    fn trail(&self, origin: Vec2) -> GrassTrail {
        let mut trail = GrassTrail::default();
        let mut low = Vec2::INFINITY;
        let mut high = Vec2::NEG_INFINITY;
        let mut i = 0;
        // Share the uniform across walkers. A long straight run must not
        // crowd out the first step of a second actor in another patch.
        'history: for depth in 0..SEGMENTS {
            let start = i;
            for path in &self.paths {
                let Some(stroke) = path.strokes.get(depth) else {
                    continue;
                };
                let oldest = path.strokes.back().expect("path has a stroke");
                let attack = ((oldest.age + oldest.span) / 0.04).min(1.0);
                let from = stroke.from + origin;
                let to = stroke.to + origin;
                low = low.min(from.min(to) - stroke.radius);
                high = high.max(from.max(to) + stroke.radius);
                trail.segments[i] = Vec4::new(from.x, from.y, to.x, to.y);
                trail.response[i] = Vec4::new(
                    attack * Stroke::pressure(stroke.age + stroke.span),
                    attack * Stroke::pressure(stroke.age),
                    stroke.radius.recip(),
                    stroke.ground,
                );
                i += 1;
                if i == SEGMENTS {
                    break 'history;
                }
            }
            if i == start {
                break;
            }
        }
        if i > 0 {
            trail.bounds = Vec4::new(low.x, low.y, high.x, high.y);
        }
        trail
    }
}

fn set_trail(
    materials: &mut Assets<VoxelMaterial>,
    handle: &Handle<VoxelMaterial>,
    trail: GrassTrail,
) {
    if materials
        .get(handle)
        .is_some_and(|m| m.extension.grass_rustle.trail != trail)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.extension.grass_rustle.trail = trail;
    }
}

fn sync(
    frame: Res<VisualWorldFrame>,
    actors: Option<Res<new_bark_actors::ModeledActors>>,
    status: Res<VoxelViewStatus>,
    traversal: Option<Res<VisualPlayerTraversal>>,
    reduced: Option<Res<ReducedMotion>>,
    time: Res<Time>,
    mut rustle: ResMut<Rustle>,
    cache: Res<TerrainRevisionCache>,
    mut materials: ResMut<Assets<VoxelMaterial>>,
    mut previous_material: Local<Option<Handle<VoxelMaterial>>>,
) {
    let next = rustle.advance(
        &frame,
        status.active && !reduced.is_some_and(|r| r.0),
        traversal.as_deref(),
        &cache.footing_heights,
        actors
            .as_deref()
            .map_or(&[], |a| a.grass_contacts.as_slice()),
        time.delta_secs(),
    );
    if previous_material.as_ref() != cache.grass_material.as_ref() {
        // A promoted destination retains the old material. Settle it once
        // so hidden grass cannot keep the shadow-culling guard active.
        if let Some(handle) = previous_material.take() {
            set_trail(&mut materials, &handle, GrassTrail::default());
        }
        *previous_material = cache.grass_material.clone();
    }
    if let Some(handle) = cache.grass_material.as_ref() {
        set_trail(&mut materials, handle, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{solid_terrain_material, voxel_material};
    use crystal_render_api::{VisualTile, VisualTileSource, VisualTraversalStep};

    #[test]
    fn weather_wind_changes_strength_not_registration_and_honors_reduced_motion() {
        let plane = Vec4::new(24., 13., 0.125, 1.);
        let storm = crystal_render_api::VisualOutdoorWeather {
            front: Some(crystal_render_api::VisualSkyFront::Storm),
            intensity: Some(Vec2::X),
            ..Default::default()
        };
        let calm = outdoor_wind(plane, None, false);
        let gust = outdoor_wind(plane, Some(&storm), false);
        assert_eq!(calm.truncate(), plane.truncate());
        assert_eq!(gust.truncate(), plane.truncate());
        assert!(gust.w > calm.w && gust.w <= 1.5625);
        assert!(outdoor_wind(plane, Some(&storm), true).w < gust.w);
        let reduced = Vec4::new(24., 13., 0.125, 0.);
        assert_eq!(outdoor_wind(reduced, Some(&storm), false), reduced);
    }
    fn frame() -> VisualWorldFrame {
        let player = VisualActor {
            id: VisualActorId::Player,
            source_id: "player".into(),
            model_palette: None,
            texture: default(),
            center: Vec2::new(12.0, 24.0),
            size: Vec2::splat(16.0),
            flip_x: false,
            above_priority: false,
            facing: None,
        };
        let mut effect = player.clone();
        effect.id = VisualActorId::Effect(VisualEffectId::GrassRustle);
        VisualWorldFrame {
            active: true,
            map_id: "Route29".into(),
            tile_size: Vec2::splat(8.0),
            actors: vec![player, effect],
            ..default()
        }
    }
    #[test]
    fn battle_height_normalization_survives_overworld_rustle_reset() {
        let mut app = App::new();
        app.init_resource::<VisualWorldFrame>()
            .init_resource::<VoxelViewStatus>()
            .init_resource::<Time>()
            .init_resource::<Rustle>()
            .init_resource::<TerrainRevisionCache>()
            .init_resource::<Assets<VoxelMaterial>>()
            .add_systems(Update, sync);
        let mut material = voxel_material(StandardMaterial::default());
        material.extension.grass_rustle.trail.bounds = Vec4::ONE;
        material.extension.grass_rustle.height_scale = retained_height_scale(64.0);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(material);
        app.world_mut()
            .resource_mut::<TerrainRevisionCache>()
            .grass_material = Some(handle.clone());
        app.update();
        let materials = app.world().resource::<Assets<VoxelMaterial>>();
        let grass = materials.get(&handle).unwrap().extension.grass_rustle;
        assert_eq!(grass.trail, GrassTrail::default());
        assert_eq!(grass.height_scale.x, 0.125);
    }

    #[test]
    fn reduced_motion_settles_an_active_trail_immediately() {
        let mut app = App::new();
        let mut materials = Assets::<VoxelMaterial>::default();
        let grass = materials.add(solid_terrain_material());
        app.insert_resource(frame())
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .insert_resource(TerrainRevisionCache {
                grass_material: Some(grass.clone()),
                ..default()
            })
            .insert_resource(materials)
            .init_resource::<Time>()
            .init_resource::<Rustle>()
            .add_systems(Update, sync);
        let active = |app: &App| {
            app.world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&grass)
                .expect("registered grass material")
                .extension
                .grass_rustle
                .trail
                .active()
        };
        app.update();
        assert!(active(&app));
        app.insert_resource(ReducedMotion(true));
        app.update();
        assert!(!active(&app));
    }

    #[test]
    fn walking_spring_never_modifies_static_actor_or_flower_materials() {
        use bevy::asset::{AssetEvent, AssetPlugin};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<VoxelMaterial>();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        let (source, grass, actor, flower) = {
            let mut materials = app.world_mut().resource_mut::<Assets<VoxelMaterial>>();
            let source = materials.add(solid_terrain_material());
            let grass = material(&mut None, &source, &mut materials);
            let actor = materials.add(solid_terrain_material());
            let flower = materials.add(solid_terrain_material());
            (source, grass, actor, flower)
        };
        app.insert_resource(frame())
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .insert_resource(TerrainRevisionCache {
                solid_material: Some(source.clone()),
                grass_material: Some(grass.clone()),
                animated_solid_material: Some(flower.clone()),
                ..default()
            })
            .init_resource::<Rustle>()
            .add_systems(Update, sync);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<VoxelMaterial>>>()
            .clear();
        let mut modified = 0;
        let mut positive = false;
        let mut rebound = false;
        for _ in 0..64 {
            app.update();
            let events = app
                .world_mut()
                .resource_mut::<Messages<AssetEvent<VoxelMaterial>>>()
                .drain()
                .collect::<Vec<_>>();
            modified += usize::from(events.iter().any(|e| e.is_modified(&grass)));
            for handle in [&source, &actor, &flower] {
                assert!(
                    !events.iter().any(|e| e.is_modified(handle)),
                    "walking must not invalidate a non-grass material"
                );
            }
            let materials = app.world().resource::<Assets<VoxelMaterial>>();
            let trail = &materials.get(&grass).unwrap().extension.grass_rustle.trail;
            positive |= trail.response[0].y > 0.0;
            rebound |= trail.response[0].y < 0.0;
            for handle in [&source, &actor, &flower] {
                assert_eq!(
                    materials
                        .get(handle)
                        .unwrap()
                        .extension
                        .grass_rustle
                        .trail,
                    GrassTrail::default()
                );
            }
        }
        assert!(modified > 5 && positive && rebound);
        assert_eq!(
            app.world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&grass)
                .unwrap()
                .extension
                .grass_rustle
                .trail,
            GrassTrail::default()
        );
    }

    #[test]
    fn destination_handoff_settles_previous_grass_without_touching_static_finish() {
        use bevy::asset::{AssetEvent, AssetPlugin};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<VoxelMaterial>();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 60.),
        ));
        let (source, grass, destination) = {
            let mut materials = app.world_mut().resource_mut::<Assets<VoxelMaterial>>();
            let source = materials.add(solid_terrain_material());
            let grass = material(&mut None, &source, &mut materials);
            let destination = material(&mut None, &source, &mut materials);
            (source, grass, destination)
        };
        app.insert_resource(frame())
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .insert_resource(TerrainRevisionCache {
                grass_material: Some(grass.clone()),
                ..default()
            })
            .init_resource::<Rustle>()
            .add_systems(Update, sync);
        app.update();
        app.update();
        assert!(
            app.world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&grass)
                .unwrap()
                .extension
                .grass_rustle
                .trail
                .response[0]
                .y
                > 0.0
        );
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<VoxelMaterial>>>()
            .clear();
        app.world_mut()
            .resource_mut::<TerrainRevisionCache>()
            .grass_material = Some(destination.clone());
        app.update();
        let materials = app.world().resource::<Assets<VoxelMaterial>>();
        assert_eq!(
            materials
                .get(&grass)
                .unwrap()
                .extension
                .grass_rustle
                .trail,
            GrassTrail::default()
        );
        assert!(
            materials
                .get(&destination)
                .unwrap()
                .extension
                .grass_rustle
                .trail
                .response[0]
                .y
                > 0.0
        );
        let events = app
            .world_mut()
            .resource_mut::<Messages<AssetEvent<VoxelMaterial>>>()
            .drain()
            .collect::<Vec<_>>();
        assert!(events.iter().any(|e| e.is_modified(&grass)));
        assert!(!events.iter().any(|e| e.is_modified(&source)));
        app.update();
        let events = app
            .world_mut()
            .resource_mut::<Messages<AssetEvent<VoxelMaterial>>>()
            .drain()
            .collect::<Vec<_>>();
        assert!(
            !events.iter().any(|e| e.is_modified(&grass)),
            "hidden grass settles only once"
        );
        app.world_mut()
            .resource_mut::<TerrainRevisionCache>()
            .grass_material = None;
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&destination)
                .unwrap()
                .extension
                .grass_rustle
                .trail,
            GrassTrail::default()
        );
    }

    #[test]
    fn landing_pushes_once_then_rebounds_without_a_card() {
        let mut frame = frame();
        let mut state = Rustle::default();
        state.advance(&frame, true, None, &[], &[], 0.0);
        let push = state.advance(&frame, true, None, &[], &[], 0.06);
        assert_eq!(push.segments[0], Vec4::new(12.0, -24.0, 12.0, -24.0));
        assert!(push.response[0].y > 0.5);
        frame.actors.pop();
        let rebound = state.advance(&frame, true, None, &[], &[], 0.14);
        assert!(rebound.response[0].y < 0.0);
        assert!(!state.advance(&frame, true, None, &[], &[], 0.16).active());
    }

    fn meadow() -> VisualWorldFrame {
        let mut frame = frame();
        frame.actors.pop();
        frame.actors[0].center = Vec2::ZERO;
        frame.grid_size = UVec2::splat(8);
        frame.viewport_size = frame.tile_size * frame.grid_size.as_vec2();
        for row in 0..8 {
            for column in 0..8 {
                frame.tiles.push(VisualTile {
                    column,
                    row,
                    source: VisualTileSource {
                        tileset_id: "johto".into(),
                        metatile_id: 3,
                        subtile_column: (column % 4) as u8,
                        subtile_row: (row % 4) as u8,
                        tile_index: 4,
                    },
                    texture: default(),
                    animation_frames: None,
                    priority: false,
                });
            }
        }
        frame
    }

    #[test]
    fn npc_and_partner_part_grass_independently_with_a_stationary_trainer() {
        let mut frame = meadow();
        let mut state = Rustle::default();
        let heights = [0.0; 64];
        let mut contacts = [
            GroundContact {
                id: VisualActorId::Object(3),
                source: "hiker".into(),
                foot: Vec2::new(-16., 8.),
                ground: 2.,
            },
            GroundContact {
                id: VisualActorId::Object(1 << 16),
                source: "species:TOTODILE:icon_monster".into(),
                foot: Vec2::new(16., 0.),
                ground: 0.,
            },
        ];
        let idle = state.advance(&frame, true, None, &heights, &contacts, 0.);
        assert!(!idle.active());
        for _ in 0..3 {
            contacts[0].foot.x += 2.;
            contacts[1].foot.y -= 2.;
            state.advance(&frame, true, None, &heights, &contacts, 0.02);
        }
        contacts.reverse();
        let trail = state.advance(&frame, true, None, &heights, &contacts, 0.);
        assert_eq!(trail.segments[0], Vec4::new(-16., -8., -10., -8.));
        assert_eq!(trail.segments[1], Vec4::new(16., 0., 16., 6.));
        assert_eq!(trail.response[0].w, 2.);
        assert_eq!(trail.response[1].w, 0.);
        assert!(trail.response[..2].iter().all(|r| r.y > 0.9));
        assert_eq!(trail.response[2], Vec4::ZERO);

        // A new player step and a warp by one actor must not cancel the other.
        frame.actors[0].center.x += 2.;
        contacts[0].foot.x = -16.;
        let next = state.advance(&frame, true, None, &heights, &contacts, 0.18);
        assert_eq!(next.segments[0], Vec4::new(0., 0., 2., 0.));
        assert_eq!(next.segments[1], trail.segments[0]);
        assert!(next.response[1].y < 0.);
        assert_eq!(next.response[2], Vec4::ZERO);
    }

    #[test]
    fn sighting_cannot_sweep_across_scroll_absence_or_a_species_change() {
        let mut frame = meadow();
        frame.actors.clear();
        let mut state = Rustle::default();
        let mut visitors = [GroundContact {
            id: VisualActorId::Object(0x4000_0001),
            source: "first".into(),
            foot: Vec2::ZERO,
            ground: 0.,
        }];
        state.advance(&frame, true, None, &[], &visitors, 0.);
        frame.center += Vec2::new(-8., 4.);
        visitors[0].foot += frame.center;
        assert!(
            !state
                .advance(&frame, true, None, &[], &visitors, 0.02)
                .active()
        );
        state.advance(&frame, true, None, &[], &[], 0.02);
        visitors[0].foot.x += 8.;
        assert!(
            !state
                .advance(&frame, true, None, &[], &visitors, 0.02)
                .active()
        );
        visitors[0].source = "second".into();
        visitors[0].foot.y += 8.;
        assert!(
            !state
                .advance(&frame, true, None, &[], &visitors, 0.02)
                .active()
        );
        visitors[0].foot.x += 1.;
        let step = state.advance(&frame, true, None, &[], &visitors, 0.04);
        assert_eq!(step.segments[0], Vec4::new(0., -12., 1., -12.));
        assert!(step.response[0].y > 0.);
        assert!(
            !state
                .advance(&frame, true, None, &[], &[], RECOVERY)
                .active()
        );
    }

    #[test]
    fn continuous_walking_keeps_the_turn_while_the_first_step_recovers() {
        let mut frame = meadow();
        let mut state = Rustle::default();
        let mut traversal = VisualPlayerTraversal {
            map_id: frame.map_id.clone(),
            gait: Some(VisualGroundGait::Walking),
            step: None,
        };
        let heights = [2.0; 64];
        let idle = state.advance(&frame, true, Some(&traversal), &heights, &[], 0.0);
        assert!(!idle.active());
        for _ in 0..3 {
            frame.actors[0].center.x += 2.0;
            state.advance(&frame, true, Some(&traversal), &heights, &[], 0.02);
        }
        traversal.gait = Some(VisualGroundGait::Running);
        frame.actors[0].center.y += 8.0;
        let turn = state.advance(&frame, true, Some(&traversal), &heights, &[], 0.04);
        assert_eq!(turn.segments[0], Vec4::new(6.0, 0.0, 6.0, -8.0));
        assert_eq!(turn.segments[1], Vec4::new(0.0, 0.0, 6.0, 0.0));
        assert!(turn.response[0].z < turn.response[1].z, "wider running path");
        assert_eq!(turn.response[0].w, 2.0);
        assert_eq!(turn.response[2], Vec4::ZERO);
        frame.actors[0].center += Vec2::new(6.0, 6.0);
        let next = state.advance(&frame, true, Some(&traversal), &heights, &[], 0.12);
        assert_eq!(next.segments[0], Vec4::new(6.0, -8.0, 12.0, -14.0));
        assert!(next.response[0].y > 0.9);
        assert!(next.response[2].y < 0.0);
        assert!(
            !state
                .advance(&frame, true, None, &heights, &[], 0.4)
                .active()
        );
    }

    #[test]
    fn recovery_stays_on_the_same_source_patch_during_scroll_and_recrop() {
        let mut frame = frame();
        let mut state = Rustle::default();
        state.advance(&frame, true, None, &[], &[], 0.0);
        frame.actors.pop();
        frame.center += Vec2::new(3.0, -5.0);
        frame.actors[0].center += frame.center;
        let scrolled = state.advance(&frame, true, None, &[], &[], 0.06);
        assert_eq!(scrolled.segments[0], Vec4::new(15.0, -19.0, 15.0, -19.0));
        frame.grid_origin += IVec2::new(1, 2);
        frame.actors[0].center += Vec2::new(-8.0, 16.0);
        let recropped = state.advance(&frame, true, None, &[], &[], 0.0);
        assert_eq!(recropped.segments[0], Vec4::new(7.0, -35.0, 7.0, -35.0));
        assert_eq!(scrolled.response, recropped.response);
    }

    #[test]
    fn no_trail_across_a_ledge_jump_warp_or_ordinary_ground() {
        let mut frame = meadow();
        let mut state = Rustle::default();
        let jump = VisualPlayerTraversal {
            map_id: frame.map_id.clone(),
            gait: None,
            step: Some(VisualTraversalStep {
                from: Vec2::ZERO,
                to: Vec2::X * 16.0,
                progress: 0.5,
                ledge_jump: true,
            }),
        };
        let heights = [0.0; 64];
        state.advance(&frame, true, None, &heights, &[], 0.0);
        frame.actors[0].center.x += 8.0;
        let airborne = state.advance(&frame, true, Some(&jump), &heights, &[], 0.05);
        assert!(!airborne.active());
        frame.actors[0].center.x += 8.0;
        assert!(
            !state
                .advance(&frame, true, None, &heights, &[], 0.05)
                .active()
        );
        frame.actors[0].center.x = -16.0;
        assert!(
            !state
                .advance(&frame, true, None, &heights, &[], 0.05)
                .active()
        );
        for tile in &mut frame.tiles {
            tile.source.metatile_id = 4;
        }
        frame.actors[0].center.x += 4.0;
        assert!(
            !state
                .advance(&frame, true, None, &heights, &[], 0.05)
                .active()
        );
    }

    #[test]
    fn trail_clears_on_map_changes_and_3d_disable() {
        let mut frame = frame();
        let mut state = Rustle::default();
        state.advance(&frame, true, None, &[], &[], 0.0);
        assert!(state.advance(&frame, true, None, &[], &[], 0.06).active());
        frame.actors.pop();
        frame.map_id = "NewBarkTown".into();
        assert!(!state.advance(&frame, true, None, &[], &[], 0.01).active());
        let frame = self::frame();
        assert!(state.advance(&frame, true, None, &[], &[], 0.0).active());
        assert!(!state.advance(&frame, false, None, &[], &[], 0.01).active());
    }
}
