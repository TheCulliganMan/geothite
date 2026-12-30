//! Retained, presentation-only 3D weather. Source tiles locate emitters; no
//! collision, scripts, terrain textures or gameplay state are modified.

use super::*;
use bevy::image::ImageSampler;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_render_api::snowfall;

mod falling_leaves;
mod leaf_bed;
mod precipitation;
mod spray;

use crate::foliage::calendar::Leaf;
use crystal_render_api::CanopyStage;

// Restrict the production emitters to Minnesota. Generic source emitter
// fixtures exercise other regions without enabling their weather in game.
#[derive(Resource)]
struct MinnesotaWeather;

/// Shared transparent profile for warm air. A short opacity ramp lets a
/// moving plume dissipate without editing or allocating materials per frame.
#[derive(Resource)]
pub(crate) struct Vapor {
    pub(crate) plane: Handle<Mesh>,
    pub(crate) paint: [Handle<StandardMaterial>; 10],
}

pub(super) fn register_minnesota_weather(app: &mut App) {
    app.insert_resource(MinnesotaWeather).add_plugins(EnvironmentFxPlugin);
}

pub(super) struct EnvironmentFxPlugin;
impl Plugin for EnvironmentFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Emitters>()
            .add_systems(Update, crate::scene_setup::on_demand(setup))
            .add_systems(
                Update,
                animate
                    .run_if(resource_exists::<Vapor>)
                    .after(sync_voxel_view)
                    .after(crystal_render_api::WorldRenderSet::RenderSync),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Leaf,
    Precipitation,
    Mist,
    Frost,
    Glow,
}
impl Kind {
    const fn count(self) -> usize {
        match self {
            Self::Leaf => 40,
            Self::Precipitation => 157,
            Self::Mist => 16,
            Self::Frost => 20,
            Self::Glow => 18,
        }
    }
}
#[derive(Component)]
struct Particle {
    kind: Kind,
    slot: usize,
}
#[derive(Resource, Default)]
struct Emitters {
    key: Option<TerrainCacheKey>,
    leaves: Vec<Vec3>,
    grove_key: Option<TerrainCacheKey>,
    leaf_sites: std::collections::HashMap<[u32; 3], falling_leaves::Site>,
    water: Vec<Vec3>,
    impacts: Vec<Vec3>,
    precipitation: Vec<Vec3>,
    frost: Vec<Vec3>,
    meadows: Vec<Vec3>,
    visible: [Vec<Vec3>; 6],
    candidates: Vec<Vec3>,
    view_offset: Option<Vec3>,
}

pub(super) fn frozen(frame: &VisualWorldFrame) -> bool {
    interior_cutaway::is_cave(frame)
        && (frame.map_id.starts_with("IcePath")
            || frame.map_id.starts_with("SeafoamIslands")
            || crate::minnesota::ice_cave(&frame.map_id))
}
pub(super) fn coastal(frame: &VisualWorldFrame) -> bool {
    coastal_map(&frame.map_id)
}
pub(crate) fn coastal_map(map: &str) -> bool {
    crate::minnesota::shore(map)
        || matches!(
            map,
            "NewBarkTown"
                | "OlivineCity"
                | "CianwoodCity"
                | "CherrygroveCity"
                | "Route19"
                | "Route20"
                | "Route21"
                | "Route26"
                | "Route27"
                | "Route34"
                | "Route40"
                | "Route41"
                | "WhirlIslandNW"
                | "WhirlIslandNE"
                | "WhirlIslandSW"
                | "WhirlIslandSE"
        )
}

fn rebuild(frame: &VisualWorldFrame, emitters: &mut Emitters) {
    emitters.leaves.clear();
    emitters.leaf_sites.clear();
    emitters.water.clear();
    emitters.impacts.clear();
    emitters.precipitation.clear();
    emitters.frost.clear();
    emitters.meadows.clear();
    let size = frame.grid_size.as_vec2() * frame.tile_size;
    let bounds = authentic_mesh_bounds(frame);
    let cave = interior_cutaway::is_cave(frame);
    let ice_cave = frozen(frame);
    for tile in &frame.tiles {
        let p = Vec3::new(
            (tile.column as f32 + 0.5) * frame.tile_size.x - size.x * 0.5,
            0.0,
            (tile.row as f32 + 0.5) * frame.tile_size.y - size.y * 0.5,
        );
        if bounds.is_some_and(|b| p.x < b.min.x || p.x > b.max.x || p.z < b.min.y || p.z > b.max.y)
        {
            continue;
        }
        let shape = shape_for_source(&tile.source);
        // Select the climate of each connected source region, including its
        // cleared town streets. Never seed leaves on a snowy tree.
        let source_map = frame.scenery_map_at(tile.column, tile.row);
        let outside = crate::minnesota::outdoors(source_map);
        let snow = if outside {
            let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
            let point = [origin.x + tile.column as i32, origin.y + tile.row as i32];
            crate::minnesota::frame_snow_cover(frame, source_map, point.map(|c| c as f32)) >= 0.5
        } else {
            false
        };
        if snow || (outside && frame.snow_ground.is_some()) {
            emitters.precipitation.push(p);
        }
        if outside && !snow && !cave && matches!(shape,
            CellShape::Cutout { solid: SolidKind::Flower | SolidKind::Grass, .. }
                | CellShape::ShoreBand)
        {
            emitters.meadows.push(p);
        }
        if emitters.grove_key.is_none()
            && !snow
            && !cave
            && !(outside && frame.canopy_stage == CanopyStage::Bare)
            && (outside
                || matches!(
                    tile.source.tileset_id.as_ref(),
                    "johto" | "johto_modern" | "kanto" | "forest" | "park"
                ))
            && matches!(
                shape,
                CellShape::Cutout {
                    solid: SolidKind::Tree,
                    ..
                } | CellShape::RaisedTop {
                    solid: SolidKind::Tree,
                    ..
                } | CellShape::FacadeBand {
                    solid: SolidKind::Tree,
                    ..
                }
            )
        {
            // A non-streamed scene can still recover the local habitat
            // from its source cells. Use the stand's movement-square origin.
            if outside {
                let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
                let at = [(origin.x + tile.column as i32) & !1, (origin.y + tile.row as i32) & !1];
                let native = crate::foliage::GroveFamily::from_tileset(&tile.source.tileset_id);
                let family = native.regional_ground(source_map, at, frame.snow_ground);
                if let crate::foliage::GroveFamily::Minnesota { tree, .. } = family
                    && let Some(leaf) = tree.leaf()
                {
                    let height = frame.tile_size.y * tree.height(at);
                    emitters.leaf_sites.insert(
                        p.to_array().map(f32::to_bits),
                        falling_leaves::Site::planted(leaf, height, at),
                    );
                    emitters.leaves.push(p);
                }
            } else {
                emitters.leaves.push(p);
            }
        }
        if crate::minnesota::rapids(&tile.source) {
            let cell = frame.scenery_grid_origin_at(tile.column, tile.row)
                + IVec2::new(tile.column as i32, tile.row as i32);
            if crate::mesh::spray_landing(source_map, cell) {
                emitters.impacts.push(p);
            }
        }
        if coastal_map(source_map) && shape == CellShape::Water {
            emitters.water.push(p);
        }
        if ice_cave {
            if tile.source.tileset_id.as_ref() == "ice_path"
                && tile.source.tile_index == ice_path::SMOOTH_ICE_TILE
                || frame.map_id.starts_with("SeafoamIslands")
                    && tile.source.tileset_id.as_ref() == "cave"
                    && tile.source.tile_index == 0x16
            {
                emitters.precipitation.push(p);
            }
            if ice_path::edge_rock_local(&tile.source).is_some_and(|(_, x, y)| x == 0 && y == 0) {
                emitters.frost.push(p + Vec3::Y * 8.0);
            }
            if frame.map_id.starts_with("SeafoamIslands")
                && cave::small_rock_local(&tile.source) == Some((0, 0))
            {
                emitters.frost.push(p + Vec3::Y * cave::CAVE_ROCK_HEIGHT);
            }
        }
    }
    emitters.key = Some(TerrainCacheKey::from_frame(frame));
    emitters.view_offset = None;
    for visible in &mut emitters.visible {
        visible.clear();
    }
}

// Same ground-space reference used by the native orbit camera. Older
// screen-centred frames retain ZERO through their default view_center.
fn weather_camera_ground(frame: &VisualWorldFrame) -> Vec3 {
    let point = frame
        .actors
        .iter()
        .find(|actor| actor.id == crystal_render_api::VisualActorId::Player)
        .map(|player| crate::footing::actor_ground_point(frame, player))
        .filter(|point| point.is_finite())
        .unwrap_or(frame.view_center);
    crate::footing::visual_point_to_voxel(point, 0.0)
}

// A tree owns a particular falling leaf until it leaves the active set.
// Always admit newly visible crowns on the way into a wood. Replacing a
// distant slot by its old array rank can assign two slots to the same tree.
fn select_crowns(
    visible: &mut Vec<Vec3>,
    candidates: &mut Vec<Vec3>,
    distance: impl Fn(Vec3) -> f32,
) {
    let slots = Kind::Leaf.count();
    if candidates.len() > slots {
        candidates.select_nth_unstable_by(slots, |&a, &b| {
            distance(a).total_cmp(&distance(b))
                .then_with(|| a.x.total_cmp(&b.x))
                .then_with(|| a.z.total_cmp(&b.z))
        });
        candidates.truncate(slots);
    }
    let mut free = [0; Kind::Leaf.count()];
    let mut open = 0;
    visible.truncate(candidates.len());
    for (slot, site) in visible.iter().enumerate() {
        if let Some(i) = candidates.iter().position(|p| p == site) {
            candidates.swap_remove(i);
        } else {
            free[open] = slot;
            open += 1;
        }
    }
    for &slot in &free[..open] {
        visible[slot] = candidates.pop().expect("vacant slot has a replacement crown");
    }
    visible.append(candidates);
}

fn update_visible(emitters: &mut Emitters, relative_offset: Vec3) {
    // The soft outer edge covers a full tile of camera travel. Avoid rescanning
    // every connected tree and snow cell during subpixel interpolation.
    if emitters
        .view_offset
        .is_some_and(|last| last.distance_squared(relative_offset) < 8.0 * 8.0)
    {
        return;
    }
    let distance_squared = |p: Vec3| (p + relative_offset).xz().length_squared();
    let candidates = &mut emitters.candidates;
    for (visible, (kind, anchors)) in emitters.visible.iter_mut().zip([
        (Kind::Leaf, &emitters.leaves),
        (Kind::Precipitation, &emitters.precipitation),
        (Kind::Mist, &emitters.water),
        (Kind::Frost, &emitters.frost),
        (Kind::Glow, &emitters.meadows),
        (Kind::Mist, &emitters.impacts),
    ]) {
        // Keep each particle attached to its source while the camera pans.
        // Resorting all slots when one distant tree exits makes snow jump.
        if anchors.is_empty()
            || (kind != Kind::Leaf
                && !visible.is_empty()
                && visible
                    .iter()
                    .all(|p| distance_squared(*p) <= 220.0 * 220.0))
        {
            continue;
        }
        candidates.clear();
        candidates.extend(
            anchors
                .iter()
                .copied()
                .filter(|&p| distance_squared(p) <= 220.0 * 220.0),
        );
        if candidates.is_empty() {
            visible.clear();
            continue;
        }
        if kind == Kind::Leaf {
            select_crowns(visible, candidates, distance_squared);
            continue;
        }
        let initial = visible.is_empty();
        let count = match kind {
            Kind::Glow => kind.count().min(candidates.len().div_ceil(3)),
            _ => kind.count(),
        };
        let retained = visible.len();
        visible.resize(count, Vec3::ZERO);
        for (slot, anchor) in visible.iter_mut().enumerate() {
            if initial || slot >= retained || distance_squared(*anchor) > 220.0 * 220.0 {
                *anchor = candidates[slot * candidates.len() / count];
            }
        }
    }
    emitters.view_offset = Some(relative_offset);
}

// Soft, uneven density, with zero alpha at every edge. Built in memory once;
// no generated image or content-pack artifact is written to disk.
fn mist_pixels() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let p = Vec2::new(x as f32, y as f32) / 63.0 * 2.0 - Vec2::ONE;
            let edge = (1.0 - p.length_squared()).max(0.0);
            let billow = 0.62
                + 0.20 * (p.x * 10.0 + p.y * 7.0).sin()
                + 0.18 * (p.x * 17.0 - p.y * 13.0).cos();
            pixels.extend_from_slice(&[220, 238, 245, (edge.powi(3) * billow * 66.0) as u8]);
        }
    }
    pixels
}
pub(super) fn leaf_mesh() -> Mesh {
    // A folded, pointed lamina rather than a flat quad or green sphere.
    let positions = vec![
        [-1.0, 0.0, 0.0],
        [-0.4, 0.0, 0.65],
        [0.0, 0.22, 0.0],
        [0.4, 0.0, 0.65],
        [1.0, 0.0, 0.0],
        [0.4, 0.0, -0.65],
        [-0.4, 0.0, -0.65],
    ];
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + 1.0) * 0.5, (p[2] / 0.65 + 1.0) * 0.5])
        .collect();
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(bevy::mesh::Indices::U32(vec![
        0, 1, 2, 1, 3, 2, 3, 4, 2, 4, 5, 2, 5, 6, 2, 6, 0, 2,
    ]));
    mesh.compute_smooth_normals();
    mesh
}
// Only a soft glint. The field's inhabitants come from the local encounter table.
fn glow_pixels() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(32 * 32 * 4);
    for z in 0..32 {
        for x in 0..32 {
            let p = Vec2::new(x as f32 - 15.5, z as f32 - 15.5) / 15.5;
            let r = p.length();
            let core = (1. - r * 6.8).max(0.);
            let haze = (1. - r).max(0.).powi(4);
            let alpha = (core * 1.97 + haze * 0.34).min(1.);
            pixels.extend_from_slice(&[
                255,
                (200. + 55. * haze) as u8,
                (61. + 171. * core) as u8,
                (255. * alpha).round() as u8,
            ]);
        }
    }
    pixels
}

fn dusk(second: u32) -> f32 {
    let hour = (second % 86400) as f32 / 3600.;
    let t = ((hour - 12.).abs() - 5.16).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut crystal = Image::new(
        Extent3d {
            width: snowfall::SIDE,
            height: snowfall::SIDE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        snowfall::pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    crystal.sampler = ImageSampler::linear();
    let snow = images.add(crystal);
    let mist = images.add(Image::new(
        Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        mist_pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let leaves = falling_leaves::Palette::new(&mut meshes, &mut materials);
    let glow = images.add(Image::new(
        Extent3d { width: 32, height: 32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        glow_pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    for kind in [Kind::Leaf, Kind::Precipitation, Kind::Mist, Kind::Frost, Kind::Glow] {
        let (mesh, material) = if kind == Kind::Leaf {
            let (geometry, ink) = leaves.pair(Leaf::Birch);
            (geometry.clone(), ink.clone())
        } else {
            let mesh = meshes.add(match kind {
                Kind::Leaf => unreachable!("leaf meshes follow the planted species"),
                Kind::Precipitation | Kind::Mist | Kind::Glow => Mesh::from(Rectangle::new(1.0, 1.0)),
                Kind::Frost => Mesh::from(
                    Cone {
                        radius: 0.6,
                        height: 4.0,
                    }
                    .mesh()
                    .resolution(6),
                ),
            });
            let material = materials.add(StandardMaterial {
                base_color: match kind {
                    Kind::Frost => Color::srgb(0.48, 0.79, 0.92),
                    _ => Color::WHITE,
                },
                base_color_texture: match kind {
                    Kind::Precipitation => Some(snow.clone()),
                    Kind::Mist => Some(mist.clone()),
                    Kind::Glow => Some(glow.clone()),
                    _ => None,
                },
                alpha_mode: if kind == Kind::Glow {
                    AlphaMode::Add
                } else if matches!(kind, Kind::Mist | Kind::Precipitation) {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                perceptual_roughness: if kind == Kind::Frost { 0.18 } else { 0.85 },
                metallic: if kind == Kind::Frost { 0.25 } else { 0.0 },
                unlit: matches!(kind, Kind::Mist | Kind::Precipitation | Kind::Glow),
                double_sided: true,
                cull_mode: None,
                ..default()
            });
            (mesh, material)
        };
        if kind == Kind::Mist {
            let paint = std::array::from_fn(|i| {
                if i == 9 {
                    return material.clone();
                }
                materials.add(StandardMaterial {
                    base_color: Color::srgba(1., 1., 1., (i + 1) as f32 * 0.1),
                    base_color_texture: Some(mist.clone()),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                })
            });
            commands.insert_resource(Vapor { plane: mesh.clone(), paint });
        }
        if kind == Kind::Precipitation {
            commands.insert_resource(precipitation::Paint::new(
                material.clone(),
                &mut images,
                &mut materials,
            ));
        }
        for slot in 0..kind.count() {
            commands.spawn((
                Particle { kind, slot },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(VOXEL_RENDER_LAYER),
                NotShadowCaster,
                NotShadowReceiver,
            ));
        }
    }
    commands.insert_resource(leaves);
}

// Keep airborne flakes visible at ordinary field camera scale without
// adding emitters, distance haze, or a camera-space snow overlay.
fn snow_flake_diameter(size: f32, edge: f32, light: f32) -> f32 {
    (1.2 + 2.8 * size.powi(2)) * edge * light
}

fn pose(kind: Kind, slot: usize, anchor: Vec3, t: f32, camera: Quat) -> Transform {
    let seed = slot as f32 * 2.399963;
    let phase = (t * match kind {
        Kind::Precipitation => 0.085 + 0.032 * seed.cos(),
        _ => 0.07,
    } + seed.fract())
    .fract();
    let envelope = (phase * std::f32::consts::PI).sin();
    let mut transform = Transform::from_translation(anchor);
    match kind {
        Kind::Leaf => unreachable!("leaf fall follows its planted crown"),
        Kind::Precipitation => {
            let flake = snowfall::flake(slot, t);
            // Keep the entire fall in world space so roofs and trees occlude it.
            let height = 52.0 + 18.0 * flake.size;
            transform.translation += Vec3::new(
                (phase - 0.5) * 14.0 + flake.sway * 0.54,
                0.7 + (1.0 - phase) * height,
                flake.eddy + seed.sin() * 4.0,
            );
            let edge = (phase.min(1.0 - phase) * 9.0).min(1.0);
            let diameter = snow_flake_diameter(flake.size, edge, flake.light);
            transform.rotation = camera * Quat::from_rotation_z(flake.angle);
            transform.scale = Vec3::new(diameter * flake.width, diameter, 1.0);
        }
        Kind::Mist => {
            transform.translation +=
                Vec3::new((phase - 0.5) * 16.0, 3.0 + (seed + t * 0.3).sin(), 0.0);
            transform.rotation = camera;
            transform.scale = Vec3::new(32.0, 12.0, 1.0) * envelope;
        }
        Kind::Frost => {
            transform.rotation = Quat::from_rotation_z(0.3 * seed.sin());
            transform.scale = Vec3::splat(0.8 + seed.sin().abs() * 0.7);
        }
        Kind::Glow => {
            let drift = t * (0.78 + 0.17 * seed.sin()) + seed;
            let pulse = (0.5 + 0.5 * (drift * 2.65 + seed * 1.23).cos()).powi(3);
            transform.translation += Vec3::new(
                5.2 * drift.cos(),
                5.1 + 1.65 * (drift * 1.46).sin(),
                4.3 * (drift * 1.15).sin(),
            );
            transform.rotation = camera;
            transform.scale = Vec3::splat(1.2 + 8.7 * pulse);
        }
    }
    transform
}

#[derive(bevy::ecs::system::SystemParam)]
struct WeatherView<'w, 's> {
    paint: Res<'w, precipitation::Paint>,
    vapor: Res<'w, Vapor>,
    leaves: ResMut<'w, falling_leaves::Palette>,
    drifts: leaf_bed::Drifts<'w, 's>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    battle: Option<Res<'w, BattleViewStatus>>,
    layout: Option<Res<'w, BattleSceneLayout>>,
    sky: Query<'w, 's, &'static crate::sky::BattleSky>,
    cameras: Query<'w, 's, &'static Transform, (With<VoxelWorldCamera>, Without<Particle>)>,
}

fn animate(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    status: Res<VoxelViewStatus>,
    time: Res<Time>,
    mut emitters: ResMut<Emitters>,
    scope: Option<Res<MinnesotaWeather>>,
    weather: Option<Res<crystal_render_api::VisualOutdoorWeather>>,
    clock: Option<Res<crystal_render_api::VisualWorldClock>>,
    lighting: Option<Res<crystal_render_api::VisualWorldLighting>>,
    cache: Option<Res<TerrainRevisionCache>>,
    reduced: Option<Res<crate::ReducedMotion>>,
    overview: Option<Res<crate::GuideOverviewCapture>>,
    mut was_active: Local<bool>,
    mut view: WeatherView,
    mut particles: Query<(
        &Particle,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut RenderLayers,
    )>,
) {
    let arena = view
        .battle
        .as_deref()
        .filter(|battle| battle.spatial_weather)
        .and(view.layout.as_deref());
    let field = !view.battle.as_deref().is_some_and(|battle| battle.active)
        && frame.active
        && status.active
        && (scope.is_none()
            || crate::minnesota::outdoors(&frame.map_id)
            || crate::minnesota::ice_cave(&frame.map_id));
    let effects_enabled = overview.is_none()
        && settings.enabled
        && !reduced.as_deref().is_some_and(|r| r.0);
    if status.scene_held && arena.is_none() {
        // The camera still sees the last good terrain, including its weather.
        return;
    }
    let season = weather.as_deref().map_or_else(Default::default, |w| w.canopy);
    let litter = (season.autumn > 0 || season.stage == CanopyStage::Bloom)
        && frame.canopy_stage != CanopyStage::Bare
        && crate::minnesota::outdoors(&frame.map_id);
    let offset = terrain_transform(&frame).translation;
    let camera_ground = weather_camera_ground(&frame);
    if field && (effects_enabled || litter) {
        let library = cache.as_deref().and_then(|terrain| {
            if !crate::minnesota::outdoors(&frame.map_id) {
                return None;
            }
            let stream = terrain.groves.as_ref()?;
            let shift = terrain_tracking::offset(terrain.built_frame.as_ref()?, &frame);
            Some((stream, terrain.key.as_ref()?, Vec3::new(shift.x, 0., shift.y)))
        });
        if emitters.key.as_ref() != Some(&TerrainCacheKey::from_frame(&frame))
            || emitters.grove_key.as_ref() != library.map(|(_, key, _)| key)
        {
            emitters.grove_key = library.map(|(_, key, _)| key.clone());
            rebuild(&frame, &mut emitters);
            if let Some((stream, _, shift)) = library
                && frame.canopy_stage != CanopyStage::Bare
            {
                for (base, height, leaf, at) in stream.leaf_sites() {
                    let point = base + shift;
                    emitters.leaves.push(point);
                    emitters.leaf_sites.insert(
                        point.to_array().map(f32::to_bits),
                        falling_leaves::Site::planted(leaf, height, at),
                    );
                }
            }
        }
        // Terrain and particles live in absolute, retained map space. The
        // candidate cache and distance fade are relative to the actual camera
        // ground pivot, not map origin (often thousands of pixels away).
        update_visible(&mut emitters, offset - camera_ground);
    }
    let ground = cache.as_deref()
        .filter(|_| field && settings.enabled && overview.is_none())
        .and_then(|terrain| precipitation::Ground::new(&frame, terrain));
    if field && !emitters.visible[0].is_empty() {
        view.leaves.repaint(season, &mut view.materials);
    }
    if litter && let Some(surface) = ground.as_ref() {
        view.drifts.place(&frame, &emitters, surface, offset, season, &view.leaves, &mut view.materials);
        view.drifts.stir(&frame, surface, effects_enabled, time.delta_secs());
    } else {
        view.drifts.clear();
    }
    if !effects_enabled || (!field && arena.is_none()) {
        if *was_active {
            for (_, _, mut visibility, _, _, _) in &mut particles {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
        *was_active = false;
        return;
    }
    *was_active = true;
    let lens = arena
        .map(|layout| &layout.camera)
        .or_else(|| view.cameras.single().ok());
    let camera = lens
        .map(|camera| camera.rotation)
        .unwrap_or_else(|| settings.camera.pose(frame.viewport_size).transform().rotation);
    let night = clock.and_then(|value| value.seconds_of_day()).map(dusk).unwrap_or_else(|| {
        if lighting.as_deref() == Some(&crystal_render_api::VisualWorldLighting::Night) {
            1.
        } else {
            0.
        }
    });
    let storm = weather.as_deref().and_then(|w| w.intensity);
    let cover = storm.unwrap_or_default();
    let glow = night * (1. - cover.x * 2.2 - cover.y * 5.).clamp(0., 1.);
    // Untimed source scenes can still have their authored ice particles.
    let intensity = storm.unwrap_or_else(|| {
        if arena.is_none() && frame.snow_ground.is_none() {
            Vec2::Y
        } else {
            Vec2::ZERO
        }
    });
    // Use the same bounded set of mist particles over rough and calm
    // water. Only a visible cascade needs the heavier splash droplets.
    let impact = arena.is_none() && !emitters.visible[5].is_empty();
    if intensity.max_element() > 0. || impact {
        let opacity = arena
            .and_then(|_| view.sky.single().ok())
            .map_or(1., crate::sky::BattleSky::weather_opacity);
        view.paint.illuminate(&mut view.materials, night, opacity);
    }
    let layer = RenderLayers::layer(if arena.is_some() {
        crate::battle_view::BATTLE_LAYER
    } else {
        VOXEL_RENDER_LAYER
    });
    let seconds = time.elapsed_secs();
    for (particle, mut transform, mut visibility, mut mesh, mut material, mut layers) in &mut particles {
        let anchors = match particle.kind {
            Kind::Leaf => &emitters.visible[0],
            Kind::Precipitation => &emitters.visible[1],
            Kind::Mist if impact => &emitters.visible[5],
            Kind::Mist => &emitters.visible[2],
            Kind::Frost => &emitters.visible[3],
            Kind::Glow => &emitters.visible[4],
        };
        if (arena.is_none() && particle.slot >= anchors.len())
            || (arena.is_some() && particle.kind != Kind::Precipitation)
            || (particle.kind == Kind::Glow && glow < 0.01)
        {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        }
        let slot = particle.slot;
        let anchor = if particle.kind == Kind::Precipitation {
            if slot as f32 >= intensity.max_element() * Kind::Precipitation.count() as f32 {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
            let site = if let Some(layout) = arena {
                precipitation::Site::arena(layout, slot)
            } else {
                // Spread a light shower across the same stable set of source cells.
                let point = anchors[slot * 97 % anchors.len()] + offset;
                precipitation::Site::field(point, frame.tile_size.y / 8., ground.as_ref())
            };
            let Some((mut next, paint)) = site.pose(&view.paint, slot, seconds, camera, intensity)
            else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            if let Some(lens) = lens {
                let fade = site.lens_gain(next.translation, lens, arena.map(|layout| layout.distance));
                if fade <= 0. {
                    visibility.set_if_neq(Visibility::Hidden);
                    continue;
                }
                next.scale *= fade;
            }
            layers.set_if_neq(layer.clone());
            if material.0 != *paint {
                material.0 = paint.clone();
            }
            *transform = next;
            visibility.set_if_neq(Visibility::Visible);
            if arena.is_some() {
                continue;
            }
            site.point
        } else {
            let point = anchors[slot] + offset;
            if particle.kind == Kind::Leaf {
                let key = anchors[slot].to_array().map(f32::to_bits);
                let site = emitters.leaf_sites.get(&key).copied().unwrap_or_else(|| {
                    falling_leaves::Site::planted(
                        Leaf::ALL[slot % Leaf::ALL.len()],
                        frame.tile_size.y * 4.7,
                        [slot as i32, 0],
                    )
                });
                let (geometry, ink) = view.leaves.pair(site.leaf);
                if mesh.0 != *geometry {
                    mesh.0 = geometry.clone();
                }
                if material.0 != *ink {
                    material.0 = ink.clone();
                }
                let next = site.pose(
                    point, time.elapsed_secs_f64(), frame.tile_size.y, season, ground.as_ref(),
                );
                if next.scale.x <= 0. {
                    visibility.set_if_neq(Visibility::Hidden);
                    continue;
                }
                *transform = next;
            } else if particle.kind == Kind::Mist && impact {
                let Some(base) = ground.as_ref().and_then(|g| g.rapid(point)) else {
                    visibility.set_if_neq(Visibility::Hidden);
                    continue;
                };
                let (next, fine) = spray::pose(slot, base, frame.tile_size.y, seconds, camera);
                let paint = if fine {
                    &view.vapor.paint[(8. - 4. * night) as usize]
                } else {
                    &view.paint.spray
                };
                if material.0 != *paint {
                    material.0 = paint.clone();
                }
                *transform = next;
            } else {
                if particle.kind == Kind::Mist && material.0 != view.vapor.paint[9] {
                    material.0 = view.vapor.paint[9].clone();
                }
                *transform = pose(particle.kind, slot, point, seconds, camera);
            }
            visibility.set_if_neq(Visibility::Visible);
            point
        };
        let distance = (anchor - camera_ground).xz().length_squared();
        if particle.kind == Kind::Glow {
            let point = anchor.xz() * Vec2::new(1., -1.);
            if let Some(height) = cache.as_ref().and_then(|terrain| {
                crate::footing::resolved_footing_height(&frame, point, &terrain.footing_heights)
            }) {
                transform.translation.y += height;
            }
            transform.scale *= glow;
        }
        transform.scale *=
            ((212.0 * 212.0 - distance) / (212.0 * 212.0 - 168.0 * 168.0)).clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_render_api::{VisualTile, VisualTileSource};
    #[test]
    fn snowflake_diameter_keeps_bounded_depth_variation_and_phase_fade() {
        assert_eq!(snow_flake_diameter(0.0, 1.0, 1.0), 1.2);
        assert!((snow_flake_diameter(1.0, 1.0, 1.0) - 4.0).abs() < 1e-5);
        assert_eq!(snow_flake_diameter(0.7, 0.0, 1.0), 0.0);
        assert_eq!(snow_flake_diameter(0.7, 1.0, 0.0), 0.0);
        assert!(snow_flake_diameter(0.75, 1.0, 1.0) > snow_flake_diameter(0.25, 1.0, 1.0));
        assert!(snow_flake_diameter(0.7, 0.5, 1.0) < snow_flake_diameter(0.7, 1.0, 1.0));
    }

    fn fixture(map: &str, tileset: &str, index: u16) -> VisualWorldFrame {
        VisualWorldFrame {
            active: true,
            map_id: map.into(),
            grid_size: UVec2::new(2, 2),
            tile_size: Vec2::splat(8.0),
            viewport_size: Vec2::splat(16.0),
            source_map_size_core_tiles: Some(UVec2::ONE),
            tiles: (0..4)
                .map(|i| VisualTile {
                    column: i % 2,
                    row: i / 2,
                    priority: false,
                    animation_frames: None,
                    texture: default(),
                    source: VisualTileSource {
                        tileset_id: tileset.into(),
                        tile_index: index,
                        metatile_id: 0x05,
                        subtile_column: 0,
                        subtile_row: 0,
                    },
                })
                .collect(),
            ..default()
        }
    }
    #[test]
    fn ely_snowfall_covers_the_cleared_outdoor_streets_and_stops_inside() {
        let mut emitters = Emitters::default();
        rebuild(&fixture("MnEly", "kanto", 0), &mut emitters);
        assert_eq!(emitters.precipitation.len(), 4);
        rebuild(
            &fixture("MnElyPokecenter1F", "pokecenter", 0),
            &mut emitters,
        );
        assert!(emitters.precipitation.is_empty());
        rebuild(&fixture("MnR11C00R02", "mn_north_shore", 0), &mut emitters);
        assert!(emitters.precipitation.is_empty());
    }

    #[test]
    fn minnesota_weather_follows_the_authored_climate_and_keeps_nearby_anchors() {
        let mut emitters = Emitters::default();
        rebuild(&fixture("MnWinona", "johto", 0x26), &mut emitters);
        assert_eq!(emitters.leaves.len(), 4);
        rebuild(&fixture("MnR12C00R00", "johto", 0x26), &mut emitters);
        assert!(emitters.leaves.is_empty());
        assert_eq!(emitters.precipitation.len(), 4);
        rebuild(&fixture("MnGrandMarais", "johto", 0x14), &mut emitters);
        assert_eq!(emitters.water.len(), 4);
        emitters
            .water
            .extend((-27..=27).map(|x| Vec3::X * (x as f32 * 8.0)));
        update_visible(&mut emitters, Vec3::ZERO);
        let before = emitters.visible[2].clone();
        assert_eq!(before.len(), Kind::Mist.count());
        update_visible(&mut emitters, Vec3::X * 48.);
        for (old, next) in before.iter().zip(&emitters.visible[2]) {
            if old.x < 168. {
                assert_eq!(old, next);
            }
        }
    }

    #[test]
    fn actual_anchored_mankato_weather_culls_at_camera_not_world_zero() {
        use crystal_render_api::{VisualActor, VisualActorId, VisualOutdoorWeather, VisualSkyFront};
        // Real native Mankato Market camera audit was near (-1312,1888),
        // over 2200 units from origin. Preserve absolute particle transforms.
        let mut frame = fixture("MnMankato", "johto", 0);
        frame.snow_ground = Some(true);
        frame.center = Vec2::new(-1312.0, 1888.0);
        frame.actors.push(VisualActor {
            id: VisualActorId::Player,
            source_id: "mn_player_m".into(),
            model_palette: None,
            texture: default(),
            center: frame.center,
            size: Vec2::splat(16.0),
            flip_x: false,
            above_priority: false,
            facing: Some(Vec2::NEG_Y),
        });
        let native_pivot = Vec3::new(-1312.0, 0.0, -1888.0);
        assert_eq!(weather_camera_ground(&frame), native_pivot);
        let mut app = App::new();
        app.insert_resource(frame)
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..default()
            })
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .insert_resource(VisualOutdoorWeather {
                intensity: Some(Vec2::new(0.0, 1.0)),
                front: Some(VisualSkyFront::Snow),
                snow_ground: Some(true),
                ..Default::default()
            })
            .init_resource::<Time>()
            .init_resource::<Emitters>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup)
            .add_systems(Update, animate);
        app.update();
        let before = app.world().resource::<Emitters>().visible[1].clone();
        assert_eq!(before.len(), Kind::Precipitation.count());
        let mut query = app.world_mut().query::<(&Particle, &Transform, &Visibility)>();
        let visible_near = query.iter(app.world()).filter(|(p, t, v)| {
            p.kind == Kind::Precipitation
                && **v == Visibility::Visible
                && t.scale.x > 0.01
                && (t.translation - native_pivot).xz().length() < 40.0
        }).count();
        assert!(visible_near > Kind::Precipitation.count() / 2);
        // A small player substep cannot reshuffle retained anchor ownership.
        app.world_mut().resource_mut::<VisualWorldFrame>().actors[0].center.x += 4.0;
        app.update();
        assert_eq!(app.world().resource::<Emitters>().visible[1], before);
        // A genuine distant camera leaves this small source terrain behind.
        app.world_mut().resource_mut::<VisualWorldFrame>().actors[0].center.x += 300.0;
        app.update();
        assert!(query.iter(app.world()).filter(|(p, _, _)| p.kind == Kind::Precipitation)
            .all(|(_, _, v)| *v == Visibility::Hidden));
        // No-player retained cameras use their explicit camera origin.
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.actors.clear();
            frame.view_center = frame.center;
        }
        app.update();
        assert_eq!(app.world().resource::<Emitters>().visible[1], before);
        // Settled winter ground alone must not create falling snow.
        {
            let mut weather = app.world_mut().resource_mut::<VisualOutdoorWeather>();
            weather.intensity = Some(Vec2::ZERO);
            weather.front = Some(VisualSkyFront::Clear);
        }
        app.update();
        assert!(query.iter(app.world()).filter(|(p, _, _)| p.kind == Kind::Precipitation)
            .all(|(_, _, v)| *v == Visibility::Hidden));
    }

    #[test]
    fn environment_pool_retains_assets_animates_and_hides_when_3d_stops() {
        let frame = fixture("IcePath1F", "ice_path", ice_path::SMOOTH_ICE_TILE);
        let mut app = App::new();
        app.insert_resource(frame)
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..default()
            })
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .init_resource::<Time>()
            .init_resource::<Emitters>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(Startup, setup)
            .add_systems(Update, animate);
        app.update();
        let assets = (
            app.world().resource::<Assets<Mesh>>().len(),
            app.world().resource::<Assets<StandardMaterial>>().len(),
            app.world().resource::<Assets<Image>>().len(),
        );
        let mut query = app
            .world_mut()
            .query::<(&Particle, &Transform, &Visibility, &RenderLayers)>();
        let before: Vec<_> = query
            .iter(app.world())
            .filter(|(p, _, _, _)| p.kind == Kind::Precipitation)
            .map(|(_, t, v, layers)| {
                assert_eq!(layers, &RenderLayers::layer(VOXEL_RENDER_LAYER));
                assert_eq!(*v, Visibility::Visible);
                t.translation
            })
            .collect();
        assert_eq!(before.len(), Kind::Precipitation.count());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(1));
        app.update();
        let after: Vec<_> = query
            .iter(app.world())
            .filter(|(p, _, _, _)| p.kind == Kind::Precipitation)
            .map(|(_, t, _, _)| t.translation)
            .collect();
        assert_ne!(before, after);
        app.world_mut().resource_mut::<VisualWorldFrame>().center.x = 300.0;
        app.update();
        assert!(
            query
                .iter(app.world())
                .all(|(_, _, v, _)| *v == Visibility::Hidden),
            "scrolling terrain away from the camera must hide its emitters"
        );
        app.world_mut().resource_mut::<VisualWorldFrame>().center.x = 0.0;
        app.update();
        assert_eq!(
            query
                .iter(app.world())
                .filter(|(_, _, v, _)| **v == Visibility::Visible)
                .count(),
            Kind::Precipitation.count()
        );
        assert_eq!(
            assets,
            (
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len(),
                app.world().resource::<Assets<Image>>().len()
            )
        );
        app.world_mut().insert_resource(crate::ReducedMotion(true));
        app.update();
        assert!(
            query
                .iter(app.world())
                .all(|(_, _, v, _)| *v == Visibility::Hidden)
        );
        app.world_mut().remove_resource::<crate::ReducedMotion>();
        app.update();
        assert!(
            query
                .iter(app.world())
                .any(|(_, _, v, _)| *v == Visibility::Visible)
        );
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        assert!(
            query
                .iter(app.world())
                .all(|(_, _, v, _)| *v == Visibility::Hidden)
        );
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
        *app.world_mut().resource_mut::<VisualWorldFrame>() =
            fixture("PlayersHouse1F", "house", 0x14);
        app.update();
        assert!(
            query
                .iter(app.world())
                .all(|(_, _, v, _)| *v == Visibility::Hidden)
        );
        assert_eq!(query.iter(app.world()).count(), 124);
    }
    #[test]
    fn weather_uses_source_roles_and_excludes_padded_terrain_and_ceremonial_ice() {
        let mut emitters = Emitters::default();
        let mut frame = fixture("Route40", "johto", 0x14);
        rebuild(&frame, &mut emitters);
        assert_eq!(emitters.water.len(), 4);
        frame.grid_origin = IVec2::new(-1, -1);
        rebuild(&frame, &mut emitters);
        assert_eq!(emitters.water.len(), 1, "padding cannot emit ocean spray");
        frame = fixture("HallOfFame", "ice_path", ice_path::SMOOTH_ICE_TILE);
        rebuild(&frame, &mut emitters);
        assert!(emitters.precipitation.is_empty());
        for map in ["NewBarkTown", "Route29"] {
            frame = fixture(map, "johto", 0x26);
            rebuild(&frame, &mut emitters);
            assert!(
                !emitters.leaves.is_empty(),
                "reference map must emit leaves: {map}"
            );
            assert!(emitters.precipitation.is_empty() && emitters.water.is_empty());
        }
    }
    #[test]
    fn mist_texture_has_soft_edges_and_uneven_density() {
        let pixels = mist_pixels();
        assert_eq!(pixels.len(), 64 * 64 * 4);
        for y in 0..64 {
            for x in 0..64 {
                if x == 0 || y == 0 || x == 63 || y == 63 {
                    assert_eq!(pixels[(y * 64 + x) * 4 + 3], 0);
                }
            }
        }
        assert!(pixels.chunks_exact(4).any(|p| p[3] > 30));
    }

    #[test]
    fn light_palette_restores_without_automatic_haze() {
        let mut app = App::new();
        app.insert_resource(fixture("NewBarkTown", "johto", 0x26))
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..default()
            })
            .init_resource::<live_profiles::LiveProfiles>()
            .add_systems(Update, sync_voxel_atmosphere);
        let sun = app
            .world_mut()
            .spawn((
                DirectionalLight::default(),
                bevy::light::CascadeShadowConfig::default(),
                VoxelSun,
            ))
            .id();
        let camera = app
            .world_mut()
            .spawn((Fxaa::default(), VoxelWorldCamera))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<DirectionalLight>(sun).unwrap().color,
            Color::srgb(1.0, 0.94, 0.82)
        );
        assert!(app.world().get::<DistanceFog>(camera).is_none());
        *app.world_mut().resource_mut::<VisualWorldFrame>() =
            fixture("IcePath1F", "ice_path", ice_path::SMOOTH_ICE_TILE);
        app.update();
        assert_eq!(
            app.world().get::<DirectionalLight>(sun).unwrap().color,
            Color::srgb(0.68, 0.85, 1.0)
        );
        *app.world_mut().resource_mut::<VisualWorldFrame>() =
            fixture("PlayersHouse1F", "house", 0x14);
        app.update();
        assert_eq!(
            app.world().get::<DirectionalLight>(sun).unwrap().color,
            Color::WHITE
        );
        assert!(app.world().get::<DistanceFog>(camera).is_none());
        *app.world_mut().resource_mut::<VisualWorldFrame>() = fixture("Route29", "johto", 0x26);
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        assert!(app.world().get::<DistanceFog>(camera).is_none());
    }
}
