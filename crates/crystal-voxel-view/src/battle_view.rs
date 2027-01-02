//! A render-only arena. Presentation cues come from the production shell's
//! retained visible scene; this module has no runtime or battle-engine imports.
use crate::battle_layout::{BattleBody, BattleSceneLayout, BattleUiBounds};
use crate::encounter_terrain::{self, EncounterTerrain};
use crate::{BattleSourceBodyRegistration, BattleSourceBodyRegistrations};
use crate::{VoxelViewSettings, mesh::SurfaceMeshData};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::{AssetId, RenderAssetUsages},
    asset::load_internal_asset,
    camera::{CameraUpdateSystems, ClearColorConfig, RenderTarget, visibility::RenderLayers},
    image::ImageSampler,
    light::CascadeShadowConfigBuilder,
    mesh::skinning::SkinnedMeshInverseBindposes,
    pbr::DistanceFog,
    prelude::*,
    reflect::TypePath,
    render::{
        render_resource::{
            AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureUsages,
        },
        renderer::RenderAdapterInfo,
        view::Tonemapping,
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};
use crystal_render_api::{
    BattleCanvasExtract, BattleFlashMode, VisualBattleBattler, VisualBattleCanvas, VisualBattleCue,
    VisualBattleCueKind, VisualBattleEnvironment, VisualBattleFrame, VisualBattleSide,
    VisualBattleSourceFrame, WorldRenderSet,
};
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
    sync::{Arc, OnceLock},
};

pub(super) const BATTLE_LAYER: usize = 29;
const BATTLE_GRASS_MASK_LAYER: usize = 26;

/// Current actor-only pixels, sharing the real posed entities and camera.
/// Grass can reveal the silhouette without opening a broad floor clearing.
#[derive(Resource, Default)]
pub(super) struct BattleGrassMask {
    pub image: Option<Handle<Image>>,
    pub size: UVec2,
    pub active: bool,
    pub revision: u32,
}
#[derive(Component)]
struct BattleGrassMaskCamera;
// Both actor views are isolated only during the bounded source row phase.
const BATTLE_ROW_LAYERS: [usize; 2] = [27, 28];
// The arena image is drawn behind the native HUD in its existing pass.
// Layer 30 parks classic sprites, and 31 is the modeled overworld.
const BATTLE_COMPOSITE_LAYER: usize = 0;
const MODEL_SCALE: f32 = crate::battle_layout::WORLD_UNITS_PER_METER;
const FALLBACK_CARD_HEIGHT: f32 = 1.9;
const SOURCE_PIXEL_WORLD: f32 = crate::battle_layout::SOURCE_PIXEL_WORLD;
const BATTLE_CAMERA_FOV: f32 = crate::battle_layout::CAMERA_FOV;
const PARTICLES: usize = 32;
const ELEMENTS: [&str; 9] = [
    "NORMAL", "FIRE", "WATER", "GRASS", "ELECTRIC", "ICE", "PSYCHIC", "POISON", "FAIRY",
];

/// An image camera explicitly retaining ownership of the native HUD composite.
/// Unrelated image cameras must not acquire the full battle scene.
#[derive(Component)]
pub struct BattleCompositeImageCamera;

#[path = "battle_trainers.rs"]
pub(crate) mod trainers;

#[path = "battle_aura.rs"]
mod aura;
#[path = "battle_camera.rs"]
mod battle_camera;
#[path = "battle_camera/northstar.rs"]
mod northstar_camera;
#[path = "battle_capture_bridge.rs"]
mod capture_bridge;
#[cfg(test)]
#[path = "battle_capture_tiles.rs"]
mod capture_tiles;
#[path = "battle_row_capture.rs"]
mod row_capture;
#[path = "battle_skinning.rs"]
mod skinning;
#[path = "battle_uploads.rs"]
mod uploads;
#[cfg(not(target_arch = "wasm32"))]
#[path = "battle_mesh_prefetch.rs"]
mod mesh_prefetch;
#[cfg(not(target_arch = "wasm32"))]
pub use mesh_prefetch::BattleMeshPrefetch;

pub(crate) fn warm_species_visibility(rig: &'static crate::species_rig::SpeciesRig) {
    rig.prepare_surface();
    let _ = skinning::cached_influence_bounds(rig);
}

/// Warm a native battle participant's immutable geometry, including alternate
/// forms. Regional art must first be prepared from the mounted pack. An absent
/// model leaves the normal source-picture fallback intact.
#[cfg(not(target_arch = "wasm32"))]
pub fn prewarm_battle_model(model_id: &str) {
    if let Some(rig) = crate::battle_species_models::rig(model_id) {
        warm_species_visibility(rig);
        let _ = model_measurements(rig);
    }
}

#[path = "battle_stage_lighting.rs"]
mod stage_lighting;
#[path = "battle_stage_preparation.rs"]
mod stage_preparation;
#[path = "battle_field.rs"]
mod field;
#[path = "battle_trail_light.rs"]
mod trail_light;

#[derive(Default)]
pub struct BattleViewPlugin;
impl Plugin for BattleViewPlugin {
    fn build(&self, app: &mut App) {
        if app.world().contains_resource::<AssetServer>() {
            app.add_plugins(Material2dPlugin::<BattleCompositeMaterial>::default());
            #[cfg(not(target_arch = "wasm32"))]
            crate::warm_battle_overlay::<BattleCompositeMaterial>(app);
            if let Some(render_app) = app.get_sub_app_mut(bevy::render::RenderApp) {
                // Pay for thread startup before the first encounter.
                #[cfg(not(target_arch = "wasm32"))]
                let _ = crate::BattleWorkers::get();
                // Bevy 0.14's Material2d plugin has no image preparation
                // dependency. A resized image must exist before rebinding it.
                render_app.add_systems(
                    bevy::render::Render,
                    battle_composite_images_ready
                        .in_set(bevy::render::RenderSystems::PrepareAssets)
                        .after(
                            bevy::render::render_asset::prepare_assets::<
                                bevy::render::texture::GpuImage,
                            >,
                        )
                        .before(
                            bevy::render::erased_render_asset::prepare_erased_assets::<
                                MeshMaterial2d<BattleCompositeMaterial>,
                            >,
                        ),
                );
            }
        } else {
            // Minimal headless renderer tests have no asset server/render app.
            app.init_resource::<Assets<BattleCompositeMaterial>>();
        }
        app.init_resource::<Assets<Shader>>()
            .init_resource::<Assets<SkinnedMeshInverseBindposes>>();
        crate::register_surface_material(app);
        load_internal_asset!(
            app,
            BATTLE_COMPOSITE_SHADER,
            "battle_composite.wesl",
            Shader::from_wesl
        );
        aura::register(app);
        app.add_systems(Update, (shore::drift, kettle::drift));
        app.init_resource::<VisualBattleFrame>()
            .init_resource::<crystal_render_api::VisualBattleField>()
            .init_resource::<crystal_render_api::BattleLocationFrame>()
            .init_resource::<EncounterTerrain>()
            .init_resource::<BattleFlashMode>()
            .init_resource::<VisualBattleCanvas>()
            .init_resource::<BattleViewStatus>()
            .init_resource::<EntryWaits>()
            .init_resource::<BattleScene>()
            .init_resource::<trainers::BattleTrainers>()
            .init_resource::<BattleGrassMask>()
            .init_resource::<BattleSceneLayout>()
            .init_resource::<BattleUiBounds>()
            .init_resource::<BattleSourceBodyRegistrations>()
            .init_resource::<capture_bridge::BattleCaptureBridge>()
            .add_systems(
                Update,
                crate::scene_setup::on_demand((
                    setup_battle_scene,
                    stage_lighting::setup,
                    trail_light::setup,
                )),
            )
            .add_systems(
                PostUpdate,
                trace_battle_visibility
                    .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
            )
            .add_systems(
                PostUpdate,
                sync_battle_target
                    .run_if(scene_initialized)
                    .after(BattleCanvasExtract)
                    .before(CameraUpdateSystems)
                    // These views start inactive. Activating after AddClusters
                    // leaves their first render without light uniforms and
                    // SetMeshViewBindGroup panics on the missing view query.
                    .before(bevy::light::SimulationLightSystems::AssignLightsToClusters),
            )
            .add_systems(
                PostUpdate,
                (
                    sync_grass_mask,
                    encounter_terrain::sync_grass_mask_materials,
                )
                    .chain()
                    .run_if(scene_initialized)
                    .after(sync_battle_target)
                    .before(CameraUpdateSystems)
                    .before(bevy::light::SimulationLightSystems::AssignLightsToClusters),
            )
            .add_systems(
                PostUpdate,
                sync_battle_composite
                    .run_if(scene_initialized)
                    .after(CameraUpdateSystems)
                    .before(bevy::transform::TransformSystems::Propagate),
            )
            .add_systems(
                Update,
                toggle_battle_flash_mode.in_set(WorldRenderSet::RenderSync),
            )
            .add_systems(
                Update,
                (
                    encounter_terrain::prepare,
                    trainers::prepare,
                    sync_battle_layout,
                    capture_bridge::select_capture_bridge,
                    sync_battle_scene,
                    stage_lighting::sync,
                    trail_light::sync,
                    trainers::sync,
                    skinning::sync,
                    sync_native_crop_guard,
                    venues::soudan::sync_plate,
                    sync_battle_source_registration,
                    aura::sync,
                    sync_grass_visibility,
                    encounter_terrain::sync,
                    sync_source_objects,
                    sync_modeled_source_effects,
                )
                    .chain()
                    .run_if(battle_work)
                    .after(toggle_battle_flash_mode)
                    .after(crate::toggle_voxel_view)
                    .after(crate::sync_voxel_view)
                    .after(crate::new_bark_actors::sync)
                    .in_set(WorldRenderSet::RenderSync),
            );
        app.add_plugins(row_capture::BattleRowCapturePlugin);
    }
}

// Keep the flash shortcut available in classic play. Once allocated, the
// arena still needs to hide its cameras on switches back to classic.
fn scene_initialized(scene: Res<BattleScene>) -> bool {
    scene.render_target.is_some()
}

// The first inactive update closes every presentation lease. After that an
// empty battle should not serialize the field behind an exclusive World system.
// A witnessed location can precede the battle packet during a walking step.
fn battle_work(
    scene: Res<BattleScene>,
    frame: Res<VisualBattleFrame>,
    location: Res<crystal_render_api::BattleLocationFrame>,
    terrain: Res<EncounterTerrain>,
    mut previous: Local<bool>,
) -> bool {
    let requested = frame.active || location.location.is_some() || terrain.generation().is_some();
    let retire = std::mem::replace(&mut *previous, requested);
    scene.render_target.is_some() && (requested || retire)
}

/// Concurrent entry dependencies, sampled independently of presentation.
#[derive(Resource, Clone, Copy, Default, serde::Serialize)]
pub(super) struct EntryWaits {
    pub trainers: bool,
    pub terrain: bool,
    pub camera: bool,
    pub meshes: bool,
    pub stage: bool,
}

/// Explicit diagnostics distinguish exact modeled species from source-art
/// fallback; support for an icon family never claims a modeled Pokédex entry.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct BattleViewStatus {
    pub active: bool,
    /// The arena is drawing precipitation in 3D, behind the battle HUD.
    pub spatial_weather: bool,
    /// Offscreen scene ready for rendering, independently of field ownership.
    pub prepared: bool,
    /// A witnessed encounter is still preparing its actors, scenery or camera.
    pub preparation_pending: bool,
    pub active_frames: u32,
    pub modeled_species: Vec<String>,
    pub modeled_trainers: Vec<String>,
    pub source_art_species: Vec<String>,
    pub last_error: Option<String>,
    /// Actual source map, including a private cutaway of that map.
    pub map_scenery_id: Option<String>,
    /// Competition room whose dedicated court is on screen.
    pub fieldhouse_id: Option<Arc<str>>,
    /// Why a full field shot was unavailable. When paired with a map ID
    /// this identifies a cutaway, never proof of a retained field camera.
    pub map_scenery_fallback_reason: Option<&'static str>,
    /// Screen order only; the production player/enemy identities never swap.
    pub player_on_right: bool,
    pub lighting: &'static str,
    pub quality: &'static str,
    pub software_renderer: bool,
    pub render_size: UVec2,
    pub output_size: UVec2,
    /// Current actor targets have a successful draw and output submission.
    pub row_capture_ready: [bool; 2],
    /// Actual capture requests still waiting for that receipt, never a timer.
    pub row_capture_pending: [bool; 2],
    pub capture_image_active: bool,
    pub capture_fallback_reason: Option<&'static str>,
}
#[derive(Component)]
struct BattleCamera;
#[derive(Component)]
struct BattleCompositeSprite;
#[derive(Component)]
struct BattleRowCompositeSprite;
#[derive(Component)]
struct BattleRowCamera(usize);

const BATTLE_COMPOSITE_SHADER: Handle<Shader> = Handle::Uuid(
    bevy::asset::uuid::Uuid::from_u128(0x519a630f_8cf7_4303_bb48_30dbdbefb74d),
    std::marker::PhantomData,
);

#[derive(Clone, Debug, PartialEq, ShaderType)]
struct BattleCompositeUniform {
    // Vec4 gives each LCD row a 16-byte aligned uniform stride on WebGL too.
    rows: [Vec4; 96],
    background: Vec4,
    screen_offset: Vec4,
    source_to_view: [Vec4; 3],
    view_to_source: [Vec4; 3],
    // Source Y start/end, BG-cleared flag, active flag. No renderer clock.
    battler_rows: [Vec4; 2],
    actor_view_rects: [Vec4; 2],
    actor_source_rects: [Vec4; 2],
    // Shown tiles (zero hides), source tiles, image-enabled flag; no clock.
    capture_enemy: Vec4,
    capture_slot: Vec4,
}
impl Default for BattleCompositeUniform {
    fn default() -> Self {
        Self {
            rows: [Vec4::ZERO; 96],
            background: Vec4::ONE,
            screen_offset: Vec4::ZERO,
            source_to_view: [Vec4::X, Vec4::Y, Vec4::Z],
            view_to_source: [Vec4::X, Vec4::Y, Vec4::Z],
            battler_rows: [Vec4::ZERO; 2],
            actor_view_rects: [Vec4::ZERO; 2],
            actor_source_rects: [Vec4::ZERO; 2],
            capture_enemy: Vec4::ZERO,
            capture_slot: Vec4::ZERO,
        }
    }
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct BattleCompositeMaterial {
    #[uniform(0)]
    source: BattleCompositeUniform,
    #[texture(1)]
    #[sampler(2)]
    texture: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    player_rows: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    enemy_rows: Handle<Image>,
}
impl Material2d for BattleCompositeMaterial {
    fn fragment_shader() -> ShaderRef {
        BATTLE_COMPOSITE_SHADER.into()
    }

    fn alpha_mode(&self) -> bevy::sprite_render::AlphaMode2d {
        // The shared row quad covers the viewport but emits transparent pixels
        // outside its extracted actor bands. Opaque rendering wrote those
        // pixels as black over the arena. The background pass remains opaque
        // through its own alpha, while the row pass preserves coverage edges.
        bevy::sprite_render::AlphaMode2d::Blend
    }
}

fn battle_composite_uniform(
    layout: &BattleSceneLayout,
    frame: &VisualBattleFrame,
    mode: BattleFlashMode,
    viewport: Vec2,
) -> BattleCompositeUniform {
    let mut out = BattleCompositeUniform::default();
    if let Some(capture) = frame.capture.as_ref().filter(|capture| capture.presented)
        && let Some(enemy) = frame.battlers[1].as_ref()
    {
        out.capture_enemy = Vec4::new(
            f32::from(capture_bridge::picture_tiles(capture)),
            7.0,
            1.0,
            0.0,
        );
        out.capture_slot = Vec4::new(
            enemy.source_rect.min.x,
            enemy.source_rect.min.y,
            enemy.source_rect.max.x,
            enemy.source_rect.max.y,
        );
    }
    let Some(source) = &frame.source else {
        return out;
    };
    for row in 0..95 {
        out.rows[row].x = source
            .line_x_offsets
            .as_ref()
            .map_or(0.0, |lines| f32::from(lines[row]));
        out.rows[row].y = source
            .line_y_offsets
            .as_ref()
            .map_or(0.0, |lines| f32::from(lines[row]));
    }
    let (dark, light) = source_environment_palette(Some(source), mode);
    out.background = rgb(palette(frame.environment).sky)
        .mix(&Color::BLACK, dark)
        .mix(&Color::WHITE, light)
        .to_linear()
        .to_vec4();
    for (index, rows) in source.battler_rows.iter().enumerate() {
        if let Some(rows) = rows {
            out.battler_rows[index] = Vec4::new(
                rows.source_y.x,
                rows.source_y.y,
                if rows.bg_cleared { 1.0 } else { 0.0 },
                1.0,
            );
        }
    }
    // A full-screen LCD scroll moves the entire rendered landscape and
    // the coaches with it. Keep isolated actor rows and local recoil, but
    // never reproject the Northstar arena for an impact.
    let isolated = source.battler_rows.iter().any(Option::is_some);
    if frame.map_id.starts_with("Mn") && !isolated {
        return out;
    }
    // Presentation offsets are Y up, while the LCD sampler is Y down.
    let scrolling = source.screen_offset != Vec2::ZERO
        || out.rows.iter().any(|row| row.x != 0.0 || row.y != 0.0);
    out.screen_offset = Vec4::new(
        source.screen_offset.x,
        -source.screen_offset.y,
        if scrolling { 1.0 } else { 0.0 },
        0.0,
    );
    if scrolling || isolated {
        let projection = source_plane_projection(layout, viewport);
        out.source_to_view = projection
            .to_cols_array_2d()
            .map(|column| Vec3::from_array(column).extend(0.0));
        out.view_to_source = projection
            .inverse()
            .to_cols_array_2d()
            .map(|column| Vec3::from_array(column).extend(0.0));
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum BattleRenderQuality {
    #[default]
    Automatic,
    Native,
    Balanced,
    Performance,
}
impl BattleRenderQuality {
    // Choose once per output size. Keep the HUD and source row projection
    // at canvas size, and avoid resizing the arena during a camera move.
    fn for_output(self, output: UVec2) -> Self {
        if self != Self::Automatic || !cfg!(target_os = "macos") {
            return self;
        }
        let pixels = u64::from(output.x) * u64::from(output.y);
        if pixels <= 1_024_000 {
            Self::Native
        } else if pixels <= 1_024_000 * 16 / 9 {
            Self::Balanced
        } else {
            Self::Performance
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn from_name(name: &str) -> Self {
        match name {
            "balanced" => Self::Balanced,
            "performance" => Self::Performance,
            "native" => Self::Native,
            _ => Self::Automatic,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Automatic => "auto",
            Self::Native => "native",
            Self::Balanced => "balanced",
            Self::Performance => "performance",
        }
    }
    fn target_size(self, output: UVec2) -> UVec2 {
        let numerator = match self {
            Self::Automatic | Self::Native => 4,
            Self::Balanced => 3,
            Self::Performance => 2,
        };
        // Integer extents remain stable between actual resizes. This also
        // bounds unusually large/minimized window allocations.
        let width = (u64::from(output.x) * numerator / 4).max(1);
        let height = (u64::from(output.y) * numerator / 4).max(1);
        let divisor = width.max(height).max(4096);
        UVec2::new(
            (width * 4096 / divisor).max(1) as u32,
            (height * 4096 / divisor).max(1) as u32,
        )
    }
}

fn resolve_battle_profile(
    software_renderer: bool,
    requested_quality: BattleRenderQuality,
    requested_lighting: Option<&str>,
) -> (BattleRenderQuality, bool) {
    let quality = match requested_quality {
        BattleRenderQuality::Automatic if software_renderer => BattleRenderQuality::Balanced,
        BattleRenderQuality::Automatic => BattleRenderQuality::Native,
        explicit => explicit,
    };
    let vertex_lighting = match requested_lighting {
        Some("vertex") => true,
        Some("pbr") => false,
        _ => software_renderer,
    };
    (quality, vertex_lighting)
}

#[derive(Component)]
struct BattleLight;
#[derive(Clone, Copy, PartialEq)]
enum GroundCover {
    Normal,
    Snow,
    RiverBank,
    Soudan(crystal_render_api::VisualSoudan),
    Frontier(crystal_render_api::VisualFrontierVenue),
    Fieldhouse(crystal_render_api::VisualFieldhouse),
    Field(AssetId<Image>),
    Glacier(crate::mesh::glacier::Glacier),
}

#[derive(Component, Clone, Copy, PartialEq)]
struct BattleArena {
    environment: VisualBattleEnvironment,
    doubles: bool,
    kettle: bool,
    cover: GroundCover,
    trees: diorama::Trees,
}

impl BattleArena {
    fn for_frame(
        frame: &VisualBattleFrame,
        weather: Option<&crystal_render_api::VisualOutdoorWeather>,
    ) -> Self {
        let snow_ground = weather.and_then(|w| w.snow_ground);
        let cover = if let Some(station) = frame.soudan {
            GroundCover::Soudan(station)
        } else if let Some(venue) = frame.frontier {
            GroundCover::Frontier(venue)
        } else if let Some(court) = frame.fieldhouse() {
            GroundCover::Fieldhouse(court)
        } else if frame.environment == VisualBattleEnvironment::Ice
            && let Some(chamber) = crate::mesh::glacier::chamber(&frame.map_id)
        {
            GroundCover::Glacier(chamber)
        } else if rainy_river_seasonal_bank(frame) {
            GroundCover::RiverBank
        } else if snow_ground == Some(true)
            && crate::minnesota::outdoors(&frame.map_id)
            && matches!(frame.environment, VisualBattleEnvironment::Meadow | VisualBattleEnvironment::Forest)
        {
            GroundCover::Snow
        } else {
            GroundCover::Normal
        };
        Self {
            environment: frame.environment,
            doubles: frame.doubles.is_some(),
            kettle: frame.frontier.is_none() && kettle_arena(frame),
            cover,
            trees: if frame.frontier == Some(crystal_render_api::VisualFrontierVenue::Lighthouse)
                || frame.frontier.is_none() && crate::minnesota::outdoors(&frame.map_id) {
                diorama::Trees {
                    snow: snow_ground == Some(true),
                    season: weather.map_or_else(Default::default, |w| w.canopy),
                }
            } else {
                diorama::Trees::default()
            },
        }
    }

    // A habitat alone never identifies a battle site. Only authored venues
    // may replace a map, even for four combatants or a missing field witness.
    fn select_site(
        &mut self,
        frame: &VisualBattleFrame,
        field: &crystal_render_api::VisualBattleField,
    ) -> bool {
        if matches!(self.cover, GroundCover::Fieldhouse(_) | GroundCover::Soudan(_) | GroundCover::Frontier(_)
            | GroundCover::Glacier(_)) || self.kettle
        {
            return true;
        }
        let Some((origin, grid)) = &field.source else {
            return false;
        };
        if Some(*origin) != frame.field || grid.map_id != frame.map_id {
            return false;
        }
        self.cover = GroundCover::Field(grid.map_texture.id());
        self.trees = Default::default();
        true
    }

    fn venue(&self) -> VisualBattleEnvironment {
        if matches!(self.cover, GroundCover::Glacier(_)) {
            VisualBattleEnvironment::Cave
        } else {
            self.environment
        }
    }

    fn ground_material<'a>(
        &self,
        scene: &'a BattleScene,
        slot: usize,
    ) -> &'a Handle<crate::VoxelMaterial> {
        if self.cover == GroundCover::Snow
            && let Some(handle) = &scene.snow_material
        {
            return handle;
        }
        &scene.ground_materials[slot]
    }
}
#[derive(Component)]
struct BattleGround;
#[derive(Component)]
struct BattleContactShadow(VisualBattleSide, GroundShade, usize);
#[derive(Clone, Copy, PartialEq, Eq)]
enum GroundShade {
    Contact,
    LowBody,
}
#[derive(Component)]
struct BattleActor;
#[derive(Component)]
struct BattleParticle;
#[derive(Component)]
struct BattleBall;
#[derive(Component)]
struct BattleSourceObject(usize);
#[derive(Component)]
struct BattleModeledSourceEffect(usize);
#[derive(Clone, PartialEq)]
struct ActorKey {
    species: Arc<str>,
    party_index: Option<usize>,
    modeled: bool,
    model_palette: Option<crystal_render_api::VisualPokemonModelPalette>,
}

impl ActorKey {
    fn for_battler(battler: &VisualBattleBattler, modeled: bool) -> Self {
        Self {
            species: if battler.model_id() == battler.species_id.as_ref() {
                battler.species_id.clone()
            } else {
                Arc::from(battler.model_id())
            },
            party_index: battler.party_index,
            modeled,
            model_palette: battler.model_palette,
        }
    }
}
struct ActorInstance {
    entity: Entity,
    key: ActorKey,
    material: Handle<StandardMaterial>,
    mesh: Option<Handle<Mesh>>,
    palette_key: (u8, BattleFlashMode),
    palette_colors: Option<[[f32; 4]; 4]>,
    neutral_colors: Option<Vec<[f32; 4]>>,
    appearance_data: Option<Arc<SurfaceMeshData>>,
    base_pose: Transform,
    contact_bounds: Option<BattleModelBounds>,
    low_body_bounds: Option<BattleModelBounds>,
    source_rect: Rect,
    source_opaque_rect: Rect,
    projected_registration: Option<(Vec2, Transform, Rect)>,
    neutral_effect_registration: Option<(Vec2, Transform, Transform, Rect)>,
    skinned: Option<skinning::SkinnedActor>,
}

impl ActorInstance {
    fn is_articulated(&self) -> bool {
        self.skinned.is_some()
    }

    fn retire(
        self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        commands.entity(self.entity).despawn();
        materials.remove(self.material.id());
        if let Some(mesh) = self.mesh {
            meshes.remove(mesh.id());
        }
    }
}

fn actor_mesh(
    data: &SurfaceMeshData,
    rig: Option<&crate::species_rig::SpeciesRig>,
    rotation: Quat,
    vertex_lighting: bool,
) -> (Mesh, Option<Vec<[f32; 4]>>) {
    let mut painted = data.clone();
    if vertex_lighting {
        painted.colors = actor_vertex_lit_colors(data, rotation);
    }
    let mut mesh = painted.into_mesh();
    if let Some(rig) = rig {
        aura::remove_solid_effects(&mut mesh, rig);
        rig.upload_skin(&mut mesh);
    }
    // Restore the finished paint after a flash. The source palette still
    // maps from the original pigments and never touches the outline.
    let neutral = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) => {
            Some(colors[..data.colors.len()].to_vec())
        }
        _ => None,
    };
    mesh.asset_usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
    (mesh, neutral)
}

fn apply_actor_palette(
    mesh: &mut Mesh,
    data: &SurfaceMeshData,
    neutral: Option<&[[f32; 4]]>,
    source: Option<&VisualBattleSourceFrame>,
    side: usize,
    bgp: u8,
    flash_mode: BattleFlashMode,
) {
    let colors = data
        .colors
        .iter()
        .enumerate()
        .map(|(index, color)| {
            let neutral = neutral.map_or(*color, |colors| colors[index]);
            source.map_or(neutral, |source| {
                let mapped = source_model_color(
                    *color,
                    bgp,
                    &source.battler_palettes[side],
                    BattleFlashMode::Full,
                );
                source_lit_color(neutral, mapped, bgp, flash_mode)
            })
        });
    // The studio outline shares this upload. Keep its ink stable while
    // hit flashes and temporary palettes change the body pigments. Write
    // directly into the mesh, including the common no-outline case.
    if let Some(bevy::mesh::VertexAttributeValues::Float32x4(existing)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        && existing.len() >= data.colors.len()
    {
        for (pixel, color) in existing.iter_mut().zip(colors) {
            *pixel = color;
        }
    } else {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors.collect::<Vec<_>>());
    }
}

/// Species geometry is immutable. Scan it once when loading that species,
/// then reuse these bounds for every source-frontpic footprint and display frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BattleModelBounds {
    min: Vec3,
    max: Vec3,
}
impl BattleModelBounds {
    fn from_surface(model: &SurfaceMeshData) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for point in &model.positions {
            let point = Vec3::from_array(*point);
            min = min.min(point);
            max = max.max(point);
        }
        Self { min, max }
    }
}

#[derive(Clone, Copy)]
struct ModelMeasurements {
    bounds: BattleModelBounds,
    contact: Option<BattleModelBounds>,
    low_body: Option<BattleModelBounds>,
}

// A rig has a stable process-lifetime address. Neither party slots nor
// palettes change its triangle connectivity. Never hold the cache lock while
// traversing the mesh or building the temporary union-find table.
fn model_measurements(rig: &'static crate::species_rig::SpeciesRig) -> ModelMeasurements {
    use std::sync::Mutex;

    static CACHE: OnceLock<Mutex<HashMap<usize, ModelMeasurements>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = std::ptr::from_ref(rig) as usize;
    if let Some(value) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key).copied() {
        return value;
    }
    let bounds = BattleModelBounds::from_surface(&rig.neutral);
    let contact = if crate::species_rig::motion::battle_hovers(rig.species.name()) {
        None
    } else {
        grounded_contact_bounds(&rig.neutral, bounds)
    };
    let low_body = contact.and_then(|_| low_body_shadow_bounds(&rig.neutral, bounds));
    let value = ModelMeasurements { bounds, contact, low_body };
    cache.lock().unwrap_or_else(|e| e.into_inner()).insert(key, value);
    value
}

/// Register the floor-connected geometry close enough to cast contact shading.
/// Suspended plumes stay excluded, while rounded pads retain a visible soft edge.
/// This immutable registration is shared by all actors with the same rig.
fn grounded_contact_bounds(
    model: &SurfaceMeshData,
    bounds: BattleModelBounds,
) -> Option<BattleModelBounds> {
    let height = bounds.max.y - bounds.min.y;
    if !bounds.min.is_finite() || !bounds.max.is_finite() || !height.is_finite() || height <= 0.0 {
        return None;
    }
    let floor = bounds.min.y + height * 0.00001;
    let ceiling = bounds.min.y + height * 0.06;
    let mut parents: Vec<usize> = (0..model.positions.len()).collect();
    fn root(parents: &mut [usize], mut index: usize) -> usize {
        while parents[index] != index {
            parents[index] = parents[parents[index]];
            index = parents[index];
        }
        index
    }
    // Connectivity is restricted below the contact ceiling, so a low hanging
    // tail cannot reach a foot by travelling through the elevated torso.
    for triangle in model.indices.chunks_exact(3) {
        for edge in 0..3 {
            let a = triangle[edge] as usize;
            let b = triangle[(edge + 1) % 3] as usize;
            if model.positions[a][1] <= ceiling && model.positions[b][1] <= ceiling {
                let a = root(&mut parents, a);
                let b = root(&mut parents, b);
                parents[a] = b;
            }
        }
    }
    let mut supports = vec![false; model.positions.len()];
    for (index, point) in model.positions.iter().enumerate() {
        if point[1] <= floor {
            supports[root(&mut parents, index)] = true;
        }
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for (index, point) in model.positions.iter().enumerate() {
        let point = Vec3::from_array(*point);
        if point.is_finite() && point.y <= ceiling && supports[root(&mut parents, index)] {
            min = min.min(point);
            max = max.max(point);
        }
    }
    // Include exact ceiling intersections too; coarse triangles need the same
    // support footprint as a subdivided version of that identical surface.
    for triangle in model.indices.chunks_exact(3) {
        for edge in 0..3 {
            let a = triangle[edge] as usize;
            let b = triangle[(edge + 1) % 3] as usize;
            let low = Vec3::from_array(model.positions[a]);
            let high = Vec3::from_array(model.positions[b]);
            if low.is_finite()
                && high.is_finite()
                && low.y <= ceiling
                && high.y > ceiling
                && supports[root(&mut parents, a)]
            {
                let point = low.lerp(high, (ceiling - low.y) / (high.y - low.y));
                min = min.min(point);
                max = max.max(point);
            }
            if high.is_finite()
                && low.is_finite()
                && high.y <= ceiling
                && low.y > ceiling
                && supports[root(&mut parents, b)]
            {
                let point = high.lerp(low, (ceiling - high.y) / (low.y - high.y));
                min = min.min(point);
                max = max.max(point);
            }
        }
    }
    (min.is_finite() && max.is_finite()).then_some(BattleModelBounds { min, max })
}

/// Nearby overhangs cast faint ground occlusion even when they are not the
/// actual support. Clip the lower body rather than using wings, crowns or a
/// tessellation-dependent vertex count. The tight contact registration remains
/// separate and continues to own physical support and grass registration.
fn low_body_shadow_bounds(
    model: &SurfaceMeshData,
    bounds: BattleModelBounds,
) -> Option<BattleModelBounds> {
    let height = bounds.max.y - bounds.min.y;
    if !bounds.min.is_finite() || !bounds.max.is_finite() || !height.is_finite() || height <= 0.0 {
        return None;
    }
    let ceiling = bounds.min.y + height * 0.30;
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for &point in &model.positions {
        let point = Vec3::from_array(point);
        if point.is_finite() && point.y <= ceiling {
            min = min.min(point);
            max = max.max(point);
        }
    }
    for triangle in model.indices.chunks_exact(3) {
        for edge in 0..3 {
            let a = Vec3::from_array(model.positions[triangle[edge] as usize]);
            let b = Vec3::from_array(model.positions[triangle[(edge + 1) % 3] as usize]);
            if a.is_finite() && b.is_finite() && (a.y <= ceiling) != (b.y <= ceiling) {
                let point = a.lerp(b, (ceiling - a.y) / (b.y - a.y));
                min = min.min(point);
                max = max.max(point);
            }
        }
    }
    (min.is_finite() && max.is_finite() && max.x > min.x && max.z > min.z)
        .then_some(BattleModelBounds { min, max })
}

#[derive(Resource, Default)]
struct BattleScene {
    // Actor/material unit tests run without a world producer.
    #[cfg(test)]
    isolated_renderer_test: bool,
    #[cfg(test)]
    layout_fits: u64,
    surface_white_strength: Option<f32>,
    outdoor: Option<stage_lighting::Outdoor>,
    actors: [Option<ActorInstance>; 2],
    partners: [Option<ActorInstance>; 2],
    uploads: uploads::Lineup,
    #[cfg(not(target_arch = "wasm32"))]
    stage_preparation: stage_preparation::Preparation,
    formation: Option<double_arena::Formation>,
    double_fit: Option<double_arena::FitCache>,
    species_meshes: HashMap<Arc<str>, Option<&'static SurfaceMeshData>>,
    species_bounds: HashMap<Arc<str>, BattleModelBounds>,
    native_idle_bounds: HashMap<Arc<str>, ((Vec3, Vec3),Vec<(Vec3,Vec3)>)>,
    skin_inverse_binds: HashMap<&'static str, Handle<SkinnedMeshInverseBindposes>>,
    surface_material: Handle<crate::VoxelMaterial>,
    venue_material: Handle<crate::VoxelMaterial>,
    field_materials: Vec<Handle<crate::VoxelMaterial>>,
    regional_skin: Handle<Image>,
    ground_materials: [Handle<crate::VoxelMaterial>; ground_material::COUNT],
    snow_material: Option<Handle<crate::VoxelMaterial>>,
    kettlurk_surface: Option<crate::kettlurk_flow::Surface>,
    fallback_mesh: Handle<Mesh>,
    particle_meshes: Vec<Handle<Mesh>>,
    spill: trail_light::Spill,
    particle_materials: Vec<Handle<StandardMaterial>>,
    particles: Vec<Entity>,
    ball: Option<Entity>,
    ball_mesh: Handle<Mesh>,
    ball_neutral_colors: Vec<[f32; 4]>,
    elapsed: f32,
    was_active: bool,
    source_effect_meshes: Vec<Handle<Mesh>>,
    vertex_lighting: bool,
    quality: BattleRenderQuality,
    software_renderer: bool,
    render_target: Option<Handle<Image>>,
    hidden_draws: u8,
    render_size: UVec2,
    row_targets: [Handle<Image>; 2],
    row_sizes: [UVec2; 2],
}
#[derive(Clone, serde::Deserialize)]
struct ArenaPalette {
    ground: [f32; 4],
    stage: [f32; 4],
    edge: [f32; 4],
    accent: [f32; 4],
    sky: [f32; 4],
}
fn palette(environment: VisualBattleEnvironment) -> &'static ArenaPalette {
    static PALETTES: OnceLock<HashMap<String, ArenaPalette>> = OnceLock::new();
    let all = PALETTES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../art/battles/arena-palettes.json"))
            .expect("verified authored arena palette")
    });
    &all[match environment {
        VisualBattleEnvironment::Meadow => "meadow",
        VisualBattleEnvironment::Forest => "forest",
        VisualBattleEnvironment::Cave => "cave",
        VisualBattleEnvironment::Water => "water",
        VisualBattleEnvironment::Interior => "interior",
        VisualBattleEnvironment::Ice => "ice",
    }]
}
fn rgb(c: [f32; 4]) -> Color {
    Color::srgba(c[0], c[1], c[2], c[3])
}
fn side_position(side: VisualBattleSide) -> Vec3 {
    match side {
        VisualBattleSide::Player => Vec3::new(-2.1, 0.12, 1.5),
        VisualBattleSide::Enemy => Vec3::new(2.1, 0.12, -1.5),
    }
}
fn camera_pose() -> Transform {
    // Keep the immersive three-quarter framing fixed while an interpreter
    // sample is held. Only source screen offsets may move the battle image.
    Transform::from_xyz(7.8, 6.3, 11.6).looking_at(Vec3::new(0.0, 0.80, 0.0), Vec3::Y)
}
/// Prepare both immutable neutral bodies before fitting one shared camera.
fn normal_send_out_reveal(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    normal_send_out_envelope(frame, battler)
        && frame
            .source
            .as_ref()
            .is_some_and(|source| matches!(source.frame, 4 | 5))
}

fn normal_send_out_envelope(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    matches!(battler.texture_size, size if size == Vec2::splat(48.0) || size == Vec2::splat(56.0))
        && frame
            .source
            .as_ref()
            .is_some_and(|source| source.frame <= 5)
        && frame.cues.iter().any(|cue| {
            cue.kind == VisualBattleCueKind::SendOut
                && cue.side == battler.side
                && cue.move_id.as_ref() == "SEND_OUT"
                // Shiny sparkle playback restarts the source interpreter at
                // zero after tick 36; it must never resize the sent-out body.
                && cue.progress <= 5. / 36.
        })
}

fn has_picture_clipping(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    frame
        .cues
        .iter()
        .any(|cue| cue.side == battler.side && cue.kind == VisualBattleCueKind::SourcePicture)
}

fn fainting(frame: &VisualBattleFrame, side: VisualBattleSide) -> bool {
    frame
        .cues
        .iter()
        .any(|cue| cue.side == side && cue.kind == VisualBattleCueKind::Faint)
}

fn uses_source_picture(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    // The original faint is a downward bank shift, not a replacement picture.
    // Keep available models and consume the same source displacement below.
    has_picture_clipping(frame, battler) && !fainting(frame, battler.side)
}

fn battler_displacement(
    frame: &VisualBattleFrame,
    battler: &VisualBattleBattler,
    layout: &BattleSceneLayout,
    bounds: Option<BattleModelBounds>,
    pose: Transform,
) -> Vec3 {
    let offset = frame.source.as_ref().map_or(Vec2::ZERO, |source| {
        source.battler_offsets[battler.side.index()]
    });
    let mut delta = layout.source_displacement(offset);
    if fainting(frame, battler.side)
        && let Some(bounds) = bounds
    {
        // Map the source's exact eight-pixel shifts to the neutral silhouette.
        // Transparent padding below its feet is consumed before sinking; the
        // retained real floor clips the model, with no sprite/model swap.
        let height = (bounds.max.y - bounds.min.y) * pose.scale.y.abs();
        let pixels = battler.source_opaque_rect.height().max(1.);
        let padding = (battler.source_rect.max.y - battler.source_opaque_rect.max.y).max(0.);
        delta.y = -(-offset.y - padding).max(0.) * height / pixels;
    }
    delta
}

/// Source reveal ticks resize the same retained sculpture around its ground
/// contact. The full neutral envelope and establishing camera stay unchanged.
fn presented_battler_pose(
    frame: &VisualBattleFrame,
    battler: &VisualBattleBattler,
    layout: &BattleSceneLayout,
    bounds: Option<BattleModelBounds>,
    base: Transform,
    capture_image_active: bool,
) -> Transform {
    let mut pose = base;
    pose.translation += battler_displacement(frame, battler, layout, bounds, base);
    if frame.map_id.starts_with("Mn") && bounds.is_some()
        && let Some(source) = frame.source.as_ref().filter(|s| s.frame <= 14)
        && frame.cues.iter().any(|cue| cue.kind == VisualBattleCueKind::SendOut
            && cue.side == battler.side && cue.move_id.as_ref() == "SEND_OUT"
            && cue.progress < 0.4)
    {
        // Keep the original smoke and reveal tick. Grow from the release
        // mark through the following frames without moving the feet.
        let t = ((source.frame as f32 - 3.) / 11.).clamp(0., 1.);
        let factor = 0.12 + 0.88 * t * t * (3. - 2. * t);
        let mark = layout.origins[battler.side.index()];
        pose.translation = mark + (pose.translation - mark) * factor;
        pose.scale *= factor;
    } else if normal_send_out_reveal(frame, battler) && bounds.is_some() {
        let tick = frame.source.as_ref().expect("send-out source frame").frame;
        let tiles = match (battler.side, tick) {
            (VisualBattleSide::Player, 4) => 2.,
            (VisualBattleSide::Player, _) => 4.,
            (VisualBattleSide::Enemy, 4) => 3.,
            (VisualBattleSide::Enemy, _) => 5.,
        };
        let factor = tiles * 8. / battler.texture_size.y;
        pose.translation = layout.origins[battler.side.index()]
            + (pose.translation - layout.origins[battler.side.index()]) * factor;
        pose.scale *= factor;
    }
    if !capture_image_active
        && battler.side == VisualBattleSide::Enemy
        && bounds.is_some()
        && let Some(capture) = &frame.capture
    {
        let factor = match capture.enemy_picture {
            crystal_render_api::VisualCapturePicture::Full => 1.,
            crystal_render_api::VisualCapturePicture::Tiles(tiles) => f32::from(tiles.min(7)) / 7.,
            crystal_render_api::VisualCapturePicture::Hidden => 0.,
        };
        pose.translation = layout.origins[1] + (pose.translation - layout.origins[1]) * factor;
        pose.scale *= factor;
    }
    pose
}

fn layout_uses_species_model(frame: &VisualBattleFrame, battler: &VisualBattleBattler) -> bool {
    // The first four smoke frames hide the picture but still reserve its
    // complete neutral body. Switching to a billboard envelope there forced
    // a new fit and could discard an already proven 3D encounter camera.
    battler.allow_species_model || normal_send_out_envelope(frame, battler)
}

impl BattleScene {
    fn actor(&self, slot: usize) -> Option<&ActorInstance> {
        if slot < 2 {
            self.actors[slot].as_ref()
        } else {
            self.partners[slot - 2].as_ref()
        }
    }

    fn actor_mut(&mut self, slot: usize) -> &mut Option<ActorInstance> {
        if slot < 2 {
            &mut self.actors[slot]
        } else {
            &mut self.partners[slot - 2]
        }
    }

    /// Keep one neutral mesh per immutable rig. Only palette variants and GPU
    /// uploads need their own storage, even after many different encounters.
    fn cache_species(&mut self, id: &str) {
        if self.species_meshes.contains_key(id) {
            return;
        }
        let rig = crate::battle_species_models::rig(id);
        if let Some(rig) = rig {
            self.species_bounds.insert(Arc::from(id), model_measurements(rig).bounds);
        }
        self.species_meshes.insert(Arc::from(id), rig.map(|rig| &rig.neutral));
    }
}

fn modeled_layout_body(
    scene: &mut BattleScene,
    battler: &VisualBattleBattler,
) -> Option<BattleBody> {
    battler
        .pokedex_size_m
        .filter(|v| v.is_finite() && *v > 0.0)?;
    scene.cache_species(battler.model_id());
    if let Some(bounds) = scene.species_bounds.get(battler.model_id()) {
        if let Some(scale) = crate::battle_layout::model_scale(
            &battler.species_id,
            battler.pokedex_size_m,
            bounds.min,
            bounds.max,
        ) {
            let mut body = BattleBody::modeled(&battler.species_id, bounds.min, bounds.max, scale);
            body.authored_forward_yaw = crate::battle_layout::authored_forward_yaw(battler.model_id());

            if let Some(rig) = crate::species_rig::for_species(battler.model_id()) {
                body.visual_bounds = Some(crate::species_rig::motion::battle_bounds(rig));
            }
            return Some(
                body.with_source_card_envelope(battler.texture_size.x / battler.texture_size.y),
            );
        }
    }
    None
}

/// A lineup owns the physical marks, the idle fit and the wider source fit.
/// A camera cut changes only the projection of those marks.
#[derive(PartialEq)]
struct BattleLineup {
    map: Arc<str>,
    trainers: [Option<Arc<str>>; 2],
    partners: [Option<(Option<usize>, Arc<str>)>; 2],
    action: Option<BattleSceneLayout>,
}

impl BattleLineup {
    fn from_frame(frame: &VisualBattleFrame, action: Option<BattleSceneLayout>) -> Self {
        Self {
            map: frame.map_id.clone(),
            trainers: std::array::from_fn(|i| Self::trainer(frame, i).cloned()),
            partners: frame.battlers.each_ref().map(|b| {
                b.as_ref().map(|b| (b.party_index, b.species_id.clone()))
            }),
            action,
        }
    }

    fn fallback<'a>(&'a self, command: &'a BattleSceneLayout, frame: &VisualBattleFrame) -> &'a BattleSceneLayout {
        self.action.as_ref().filter(|_| retained_source_lens_phase(frame)).unwrap_or(command)
    }

    fn trainer(frame: &VisualBattleFrame, i: usize) -> Option<&Arc<str>> {
        // compose() and retained_shot() fit the whole formation while any
        // trainer is on stage. A release cue only changes who is drawn.
        frame.trainers[i].as_ref()
            .filter(|_| (0..2).any(|slot| trainers::present(frame, slot)))
            .map(|t| &t.source_id)
    }

    fn holds(&self, frame: &VisualBattleFrame) -> bool {
        self.map == frame.map_id && (0..2).all(|i| {
            self.trainers[i].as_ref() == Self::trainer(frame, i)
                && frame.battlers[i].as_ref().is_none_or(|b| {
                    self.partners[i].as_ref().is_some_and(|(slot, species)| {
                        *slot == b.party_index && *species == b.species_id
                    })
                })
        })
    }
}

type BattleLayoutKey = (
    [Option<BattleBody>; 2],
    Option<[Option<BattleBody>; 2]>,
    Vec2,
    Vec2,
    (Option<u64>, bool),
);
#[derive(Default)]
struct PendingBattleCameraFit {
    // Trainer presence can change several times during one send-out without
    // changing either battler's support, the terrain or the viewport.
    #[cfg(not(target_arch = "wasm32"))]
    proven: Option<(BattleLayoutKey, BattleSceneLayout, [Vec3; 2])>,
    #[cfg(target_arch = "wasm32")]
    search: Option<(BattleLayoutKey, encounter_terrain::CameraFitSearch)>,
    #[cfg(not(target_arch = "wasm32"))]
    task: Option<(
        BattleLayoutKey,
        BattleSceneLayout,
        bevy::tasks::Task<Result<(BattleSceneLayout, [Vec3; 2]), &'static str>>,
    )>,
}

/// A retained native lens is a command presentation, not an unsafe crop
/// during source-timed action. Switch at explicit action/portrait boundaries,
/// not when the source offset first appears in the middle of an attack.
fn retained_source_lens_phase(frame:&VisualBattleFrame)->bool {
    frame.trainers.iter().flatten().any(|trainer|trainer.visible)
        || frame.capture.is_some()
        || frame.source.as_ref().is_some_and(|source|source.battler_rows.iter().any(Option::is_some)
            || source.battler_offsets.iter().any(|&offset|offset!=Vec2::ZERO))
        || frame.cues.iter().any(|cue|matches!(cue.kind,
            VisualBattleCueKind::SourcePicture | VisualBattleCueKind::Move | VisualBattleCueKind::Impact
            | VisualBattleCueKind::Faint | VisualBattleCueKind::SendOut | VisualBattleCueKind::Withdraw
            | VisualBattleCueKind::Capture | VisualBattleCueKind::CaptureDeflect))
}

fn sync_battle_layout(
    frame: Res<VisualBattleFrame>,
    time: Res<Time>,
    mut director: Local<northstar_camera::Director>,
    reduced: Option<Res<crate::ReducedMotion>>,
    canvas: Res<VisualBattleCanvas>,
    ui_bounds: Res<BattleUiBounds>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut scene: ResMut<BattleScene>,
    mut layout: ResMut<BattleSceneLayout>,
    mut scenery: ResMut<EncounterTerrain>,
    mut previous: Local<Option<BattleLayoutKey>>,
    mut lineup: Local<Option<BattleLineup>>,
    mut establishing: Local<Option<BattleSceneLayout>>,
    mut pending: Local<PendingBattleCameraFit>,
) {
    let _trace = crate::loading_trace::span("battle.layout", || serde_json::json!({}));
    if !frame.active || frame.models_pending || frame.use_source_scene || frame.validate().is_err() {
        *director = default();
        *previous = None;
        *establishing = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            pending.task = None;
            pending.proven = None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            pending.search = None;
        }
        return;
    }
    let viewport = windows
        .single()
        .map_or(canvas.physical_size.as_vec2(), |window| {
            Vec2::new(
                window.physical_width() as f32,
                window.physical_height() as f32,
            )
        });
    let regional = frame.map_id.starts_with("Mn");
    let steady = frame.preparing || reduced.as_deref().is_some_and(|v| v.0);
    let delta = time.delta_secs().min(0.1);
    if frame.doubles.is_some() {
        *previous = None;
        *establishing = None;
        *pending = PendingBattleCameraFit::default();
        let bodies = std::array::from_fn(|slot| {
            let Some(battler) = frame.actor(slot) else {
                return BattleBody::source_card(1.);
            };
            if (frame.map_id.starts_with("Mn") || battler.allow_species_model)
                && let Some(body) = modeled_layout_body(&mut scene, battler)
            {
                return body;
            }
            BattleBody::source_card(battler.texture_size.x / battler.texture_size.y)
        });
        let native=!frame.use_source_scene && !frame.uses_source_scanlines() && frame.capture.is_none()
            && !(0..2).any(|i| trainers::present(&frame, i))
            && (0..4).all(|slot|frame.actor(slot).is_some_and(|battler|
                battler.allow_species_model && !uses_source_picture(&frame,battler)
                && (!battler.shiny || battler.model_palette.is_some())))
            && frame.doubles.as_ref().is_some_and(|d|d.poses.iter().all(|pose| {
                let faint=pose.cue.as_ref().is_some_and(|cue|cue.kind==VisualBattleCueKind::Faint);
                pose.scale<=1. && pose.offset.x.abs()<=16. &&
                (faint || pose.offset.y.abs()<=18.)
            }));
        // A closer command lens is valid only when no source card/clip
        // displaces the real rig. The full-motion lens is pre-proved at
        // the same stations and cannot change mid-action.
        let command=frame.doubles.as_ref().is_some_and(|d|d.objects.is_empty()
            && d.poses.iter().all(|pose|pose.cue.is_none() && pose.offset==Vec2::ZERO && pose.scale==1.));
        let scene=&mut *scene;
        if native {
            for slot in 0..4 {
                if let Some(battler)=frame.actor(slot) {
                    let id=battler.model_id();
                    if !scene.native_idle_bounds.contains_key(id)
                        && let Some(rig)=crate::species_rig::for_species(id) {
                        scene.native_idle_bounds.insert(std::sync::Arc::from(id),
                            crate::species_rig::motion::battle_idle_view_boxes(rig));
                    }
                }
            }
        }
        let volumes=std::array::from_fn(|slot|frame.actor(slot)
            .and_then(|b|scene.native_idle_bounds.get(b.model_id())));
        let idle=match volumes{
            [Some(a),Some(b),Some(c),Some(d)] if native=>Some([a,b,c,d]),
            _=>None,
        };
        let (arena, formation) = double_arena::cached_layout(
            &mut scene.double_fit,bodies,&frame,viewport,&ui_bounds,native,command,idle);
        scene.formation = Some(formation);
        let arena = if regional {
            let seconds = director.command_time(&frame, delta, steady);
            double_arena::direct(
                arena.with_shot_bounds(&ui_bounds), formation, bodies, &frame, viewport, seconds, steady,
            )
        } else {
            arena
        };
        layout.set_if_neq(arena);
        return;
    }
    scene.formation = None;
    scene.double_fit = None;
    if regional
        && let Some(key) = previous.as_ref()
        && key.2 == viewport && key.4 == scenery.layout_key()
        && let Some(shot) = lineup.as_ref().filter(|shot| shot.holds(&frame))
        && let Some(command) = establishing.as_ref()
    {
        let base = shot.fallback(command, &frame).clone().with_shot_bounds(&ui_bounds);
        layout.set_if_neq(director.singles(&base, &frame, &mut scenery, viewport, delta, steady));
        return;
    }
    let bodies: [Option<BattleBody>; 2] = std::array::from_fn(|index| {
        let Some(battler) = frame.battlers[index].as_ref() else {
            // A temporarily empty active-party slot is not a renderer switch.
            // Keep this encounter's established envelope through replacement
            // selection, or fit its real trainer before the first send-out.
            let generation = scenery.layout_key().0;
            if let Some(previous) = previous
                .as_ref()
                .filter(|previous| generation.is_some() && previous.4.0 == generation)
            {
                return previous.0[index];
            }
            return frame.trainers[index]
                .as_ref()
                .and_then(|trainer| trainers::body(&trainer.source_id));
        };
        if (regional || layout_uses_species_model(&frame, battler))
            && let Some(body) = modeled_layout_body(&mut scene, battler)
        {
            return Some(body);
        }
        Some(BattleBody::source_card(
            battler.texture_size.x / battler.texture_size.y,
        ))
    });
    // Northstar coaches have their own stations. Reserving a second human
    // at each partner's feet also pushes the two partners farther apart.
    let bodies = if regional {
        bodies
    } else {
        std::array::from_fn(|index| {
            bodies[index].map(|body| {
                frame.trainers[index]
                    .as_ref()
                    .map_or(body, |trainer| trainers::reserve(body, &trainer.source_id))
            })
        })
    };
    let retained_generation = scenery.generation().is_some()
        && previous
            .as_ref()
            .is_some_and(|previous| previous.4.0 == scenery.generation());
    let stage_bodies = if frame.map_id.starts_with("Mn") {
        crate::battle_layout::readable_native_stage_pair(bodies)
    } else { bodies };
    let supported = scenery.supported_bodies(
        bodies,
        std::array::from_fn(|index| {
            frame.battlers[index]
                .as_ref()
                .map(|b| b.species_id.as_ref())
                .or_else(|| {
                    if retained_generation {
                        scene.actors[index]
                            .as_ref()
                            .map(|actor| actor.key.species.as_ref())
                    } else {
                        None
                    }
                })
        }),
    );
    let supported = supported.map(|pair| {
        std::array::from_fn(|index| {
            pair[index].map(|mut body| {
                if !body.modeled {
                    // A square horizontal envelope proves every upright billboard yaw.
                    // The actual source mesh remains the original textured flat card.
                    body.min.z = body.min.x;
                    body.max.z = body.max.x;
                    body.scale.z = body.scale.x;
                } else if let Some(battler) = &frame.battlers[index] {
                    // Water stances can move the contact datum. The picture bank
                    // stands at that same surface, not at the model's original min Y.
                    body = body
                        .with_source_card_envelope(battler.texture_size.x / battler.texture_size.y);
                }
                body
            })
        })
    });
    let safe_y = ui_bounds.for_viewport(viewport);
    let key = (bodies, supported, viewport, safe_y, scenery.layout_key());
    if regional || previous.as_ref() != Some(&key) {
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var_os("CRYSTAL_ENCOUNTER_TRACE").is_some() {
            let old = previous.as_ref();
            eprintln!(
                "battle layout refit: bodies={} support={} viewport={:?}->{viewport:?} safe_y={:?}->{safe_y:?} map={:?}->{:?} source_frame={:?}",
                old.is_none_or(|old| old.0 != key.0),
                old.is_none_or(|old| old.1 != key.1),
                old.map(|old| old.2),
                old.map(|old| old.3),
                old.map(|old| old.4),
                key.4,
                frame.source.as_ref().map(|source| source.frame)
            );
        }
        #[cfg(test)]
        {
            scene.layout_fits += 1;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let mut cached = false;
        let anchored = scenery.anchors().and_then(|anchors| {
            let Some(supported) = supported else {
                scenery.reject_layout("battler lacks an authored neutral water stance");
                return None;
            };
            // A worker owns the search. Reuse its starting camera until the
            // viewport, lineup, support, UI strip or encounter changes.
            #[cfg(not(target_arch = "wasm32"))]
            if let Some((requested, seed, _)) = pending.task.as_ref()
                && *requested == key
            {
                return Some((seed.clone(), supported));
            }
            // Avoid constructing and fitting a new seed on a cache hit.
            // Revalidate both lenses against the live terrain first.
            #[cfg(not(target_arch = "wasm32"))]
            if regional && key.4.0.is_some() && pending.task.is_none()
                && let Some((request, shot, checked)) = &pending.proven
                && *request == key
            {
                let mut candidate = shot.clone();
                if scenery.apply_fit(&mut candidate, *checked, supported, viewport) {
                    cached = true;
                    return Some((candidate, supported));
                }
            }
            scenery.reject_layout("battlers do not fit the checked encounter anchors");
            BattleSceneLayout::for_map_bodies(supported, anchors, viewport)
                .map(|layout| (layout.reserve_ui(supported, safe_y), supported))
        });
        let next = if let Some((mut anchored, supported)) = anchored {
            #[cfg(not(target_arch = "wasm32"))]
            let workers = (!cached && (frame.preparing || pending.task.is_some()))
                .then(crate::BattleWorkers::get)
                .flatten();
            #[cfg(not(target_arch = "wasm32"))]
            let asynchronous = cached || workers.is_some();
            #[cfg(target_arch = "wasm32")]
            let asynchronous = frame.preparing || pending.search.is_some();
            #[cfg(target_arch = "wasm32")]
            if asynchronous {
                if pending
                    .search
                    .as_ref()
                    .is_some_and(|(requested, _)| requested != &key)
                {
                    pending.search = None;
                }
                let (_, search) = pending.search.get_or_insert_with(|| {
                    (
                        key,
                        encounter_terrain::CameraFitSearch::new(
                            scenery.clone(),
                            anchored.clone(),
                            supported,
                            viewport,
                        ),
                    )
                });
                // Spend the entry animation on incremental preparation. Once
                // the controller presents battle, finish any remaining search
                // before publishing: yielding here would expose the classic
                // canvas between the retained field and the checked 3D shot.
                let result = if frame.preparing {
                    search.advance_frame()
                } else {
                    loop {
                        if let Some(result) = search.advance() {
                            break Some(result);
                        }
                    }
                };
                let Some(accepted) = result else {
                    scenery.reject_layout("battle camera is preparing offscreen");
                    return;
                };
                if accepted {
                    let mut candidate = search.layout.clone();
                    let anchors = search.scenery.fit_anchors().unwrap();
                    if !scenery.apply_fit(&mut candidate, anchors, supported, viewport) {
                        pending.search = None;
                        return;
                    }
                    anchored = candidate;
                } else {
                    scenery.reject_layout(
                        search
                            .scenery
                            .reason()
                            .unwrap_or("no checked battle camera"),
                    );
                }
                pending.search = None;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(workers) = workers {
                use bevy::tasks::futures_lite::future;
                if pending
                    .task
                    .as_ref()
                    .is_some_and(|(requested, _, _)| requested != &key)
                {
                    pending.task = None;
                }
                if pending.task.is_none() {
                    let mut snapshot = scenery.clone();
                    let mut candidate = anchored.clone();
                    pending.task = Some((
                        key,
                        anchored.clone(),
                        workers.spawn("camera", move || {
                            if snapshot.establish_camera(&mut candidate, supported, viewport) {
                                Ok((candidate, snapshot.fit_anchors().unwrap()))
                            } else {
                                Err(snapshot.reason().unwrap_or("no checked battle camera"))
                            }
                        }),
                    ));
                }
                let completed = pending
                    .task
                    .as_mut()
                    .and_then(|(_, _, task)| future::block_on(future::poll_once(task)));
                let Some(completed) = completed else {
                    scenery.reject_layout("battle camera is preparing offscreen");
                    return;
                };
                pending.task = None;
                match completed {
                    Ok((mut candidate, anchors)) => {
                        if !scenery.apply_fit(&mut candidate, anchors, supported, viewport) {
                            return;
                        }
                        anchored = candidate;
                    }
                    Err(reason) => {
                        scenery.reject_layout(reason);
                    }
                }
            }
            if (asynchronous && scenery.accepted())
                || (!asynchronous && scenery.establish_camera(&mut anchored, supported, viewport))
            {
                #[cfg(not(target_arch = "wasm32"))]
                if regional && !cached && let Some(anchors) = scenery.fit_anchors() {
                    pending.proven = Some((key, anchored.clone(), anchors));
                }
                anchored
            } else {
                BattleSceneLayout::for_free_stage_with_ui(stage_bodies, viewport, safe_y)
            }
        } else {
            BattleSceneLayout::for_free_stage_with_ui(stage_bodies, viewport, safe_y)
        };
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var_os("CRYSTAL_ENCOUNTER_TRACE").is_some() {
            eprintln!(
                "encounter terrain: generation={:?} accepted={} reason={:?} anchors={:?}",
                scenery.generation(),
                scenery.accepted(),
                scenery.reason(),
                scenery.anchors()
            );
        }
        let shot_bodies = if scenery.accepted() {
            supported.unwrap_or(bodies)
        } else {
            stage_bodies
        };
        let next = if shot_bodies
            .iter()
            .flatten()
            .any(|body| body.glyph_plane)
            && let Some(mut readable) = next.readable_portraits(shot_bodies)
        {
            if !scenery.accepted() || scenery.constrain_layout(&mut readable, shot_bodies, viewport)
            {
                readable
            } else {
                let mut restored = next;
                scenery.constrain_camera(&mut restored, shot_bodies, viewport);
                restored
            }
        } else {
            next
        };
        // Once both partners are out, don't spend their screen space on
        // coaches standing several metres outside the duel.
        let show_trainers = (0..2).any(|i| trainers::present(&frame, i));
        let next = if !scenery.accepted()
            && !show_trainers && regional
            && shot_bodies
                .iter()
                .flatten()
                .all(|body| body.modeled && body.regional && !body.human)
            && frame.battlers.iter().all(Option::is_some)
        {
            for battler in frame.battlers.iter().flatten() {
                let id=battler.model_id();
                if !scene.native_idle_bounds.contains_key(id) && let Some(rig)=crate::species_rig::for_species(id){
                    let value=crate::species_rig::motion::battle_idle_view_boxes(rig);
                    scene.native_idle_bounds.insert(Arc::from(id),value);
                }
            }
            let volumes=frame.battlers.each_ref().map(|b|b.as_ref().and_then(|b|scene.native_idle_bounds.get(b.model_id())));
            if let [Some((a,ab)),Some((b,bb))]=volumes {
                next.native_command_portrait_boxes(shot_bodies,[*a,*b],[ab,bb]).unwrap_or(next)
            } else {next}
        } else {
            next
        };
        let next = if regional && show_trainers {
            let mut steady = if next.has_retained_motion_lens() || next.has_native_crop() {
                next.native_source_safety(shot_bodies)
            } else {
                next
            };
            if !scenery.accepted() {
                trainers::compose(&mut steady, &frame, shot_bodies);
                steady
            } else if let Some(shot) =
                trainers::retained_shot(&steady, &frame, shot_bodies, &mut scenery, viewport)
            {
                shot
            } else {
                // Keep the encounter neighborhood, but compose the complete
                // formation independently of the obstructed field camera.
                scenery.reject_layout("no unobstructed trainer formation on the field");
                let stage = BattleSceneLayout::for_free_stage_with_ui(stage_bodies, viewport, safe_y);
                let mut stage = stage.native_source_safety(stage_bodies);
                trainers::compose(&mut stage, &frame, stage_bodies);
                stage
            }
        } else { next };
        *lineup = regional.then(|| {
            let action = (!show_trainers && (next.has_native_crop() || next.has_retained_motion_lens()))
                .then(|| next.native_source_safety(shot_bodies));
            BattleLineup::from_frame(&frame, action)
        });
        if let Some(shot) = lineup.as_ref() {
            let pair = if scenery.accepted() { shot_bodies } else { stage_bodies };
            *director = northstar_camera::Director::new(pair, &frame, &mut scene);
            let base = shot.fallback(&next, &frame).clone().with_shot_bounds(&ui_bounds);
            layout.set_if_neq(director.singles(&base, &frame, &mut scenery, viewport, delta, steady));
        } else {
            layout.set_if_neq(next.clone());
        }
        *establishing = Some(next);
        *previous = Some(key);
    }
    if regional {
        return;
    }
    if let Some(base) = establishing.as_ref() {
        let shot_bodies = if scenery.accepted() {
            supported.unwrap_or(bodies)
        } else {
            stage_bodies
        };
        let literal_picture = frame
            .source
            .as_ref()
            .is_some_and(|source| source.battler_rows.iter().any(Option::is_some))
            || frame
                .battlers
                .iter()
                .flatten()
                .any(|b| uses_source_picture(&frame, b));
        let literal_safety = ((base.has_native_crop() && literal_picture)
            || (base.has_retained_motion_lens() && (literal_picture || retained_source_lens_phase(&frame))))
            .then(|| base.native_source_safety(shot_bodies));
        let base = literal_safety.as_ref().unwrap_or(base);
        let next = if reduced.as_deref().is_some_and(|v| v.0) {
            base.clone()
        } else {
            battle_camera::shot(base, shot_bodies, &frame)
        };
        if next.camera == layout.camera {
            return;
        }
        if scenery.accepted() {
            if let Some(candidate) =
                battle_camera::constrain_shot(base, &next, shot_bodies, |candidate| {
                    scenery.constrain_camera(candidate, shot_bodies, viewport)
                })
            {
                layout.set_if_neq(candidate);
            } else {
                // Restore the complete previously proven map view, including
                // its occlusion fades and fog, when a low shot cannot fit.
                let mut restored = base.clone();
                scenery.constrain_layout(&mut restored, shot_bodies, viewport);
                layout.set_if_neq(restored);
            }
        } else {
            layout.set_if_neq(next);
        }
    }
}

fn layout_actor_pose(
    battler: &VisualBattleBattler,
    bounds: Option<BattleModelBounds>,
    layout: &BattleSceneLayout,
    modeled_support: bool,
) -> Transform {
    if bounds.is_none() && modeled_support {
        return source_card_pose(battler, layout);
    }
    let mut pose = layout.body_poses[battler.side.index()]
        .unwrap_or_else(|| actor_pose(battler, &[], 0.0, bounds, None));
    if bounds.is_none() && pose.rotation == Quat::IDENTITY {
        let back = layout.camera.rotation * Vec3::Z;
        pose.rotation = Quat::from_rotation_y(back.x.atan2(back.z));
    }
    pose
}

fn source_card_pose(battler: &VisualBattleBattler, layout: &BattleSceneLayout) -> Transform {
    let back = layout.camera.rotation * Vec3::Z;
    Transform {
        translation: layout.origins[battler.side.index()] + Vec3::Y * (FALLBACK_CARD_HEIGHT * 0.5),
        rotation: Quat::from_rotation_y(back.x.atan2(back.z)),
        scale: Vec3::new(battler.texture_size.x / battler.texture_size.y, 1.0, 1.0),
    }
}

// Alternate arenas have their own lamp rig and ordinary PBR texture
// coordinates. They share the field's cel response, never its terrain tags.
fn stage_material(base: StandardMaterial) -> crate::VoxelMaterial {
    crate::lit_material(base, crate::SurfaceLight::BattleScenery)
}

fn setup_battle_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut surfaces: ResMut<Assets<crate::VoxelMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut composite_materials: ResMut<Assets<BattleCompositeMaterial>>,
    mut scene: ResMut<BattleScene>,
    mut grass_mask: ResMut<BattleGrassMask>,
    adapter: Option<Res<RenderAdapterInfo>>,
    #[cfg(not(target_arch = "wasm32"))]
    warmup: Option<ResMut<crate::pipeline_preload::BattleWarmup>>,
) {
    scene.software_renderer = adapter
        .as_ref()
        .is_some_and(|adapter| crate::software_renderer(&adapter.name));
    scene.uploads.native = adapter.is_some() && !cfg!(target_arch = "wasm32");
    #[cfg(not(target_arch = "wasm32"))]
    let (requested_quality, requested_lighting) = (
        std::env::var("CRYSTAL_BATTLE_QUALITY")
            .ok()
            .map_or(scene.quality, |quality| {
                BattleRenderQuality::from_name(&quality)
            }),
        std::env::var("CRYSTAL_BATTLE_LIGHTING").ok(),
    );
    #[cfg(target_arch = "wasm32")]
    let (requested_quality, requested_lighting) = (scene.quality, None::<String>);
    // Adapter-based defaults apply to the production native and browser
    // renderers. Explicit native overrides remain useful for matched A/Bs.
    let (quality, vertex_lighting) = resolve_battle_profile(
        scene.software_renderer,
        requested_quality,
        requested_lighting.as_deref(),
    );
    scene.quality = if cfg!(target_os = "macos") && !scene.software_renderer {
        requested_quality
    } else {
        quality
    };
    scene.vertex_lighting = vertex_lighting;
    #[cfg(not(target_arch = "wasm32"))]
    if scene.uploads.native && !vertex_lighting {
        commands.insert_resource(scene.uploads.prefetch.clone());
    }
    let mask_image = images.add(battle_target_image(UVec2::ONE));
    grass_mask.image = Some(mask_image.clone());
    grass_mask.size = UVec2::ONE;
    commands.spawn((
        Camera3d::default(),
        AmbientLight {
            color: Color::WHITE,
            brightness: 5000.0,
            ..default()
        },
        Msaa::Off,
        Camera {
            order: -3,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: bevy::camera::CameraOutputMode::Write {
                blend_state: Some(bevy::render::render_resource::BlendState::REPLACE),
                clear_color: ClearColorConfig::Custom(Color::NONE),
            },
            ..default()
        },
        RenderTarget::Image(mask_image.into()),
        Projection::Perspective(PerspectiveProjection {
            fov: BATTLE_CAMERA_FOV,
            near: 0.1,
            far: 100.0,
            ..default()
        }),
        camera_pose(),
        Tonemapping::AcesFitted,
        bevy::camera::Exposure { ev100: 12.0 },
        RenderLayers::layer(BATTLE_GRASS_MASK_LAYER),
        BattleGrassMaskCamera,
    ));
    scene.row_targets = std::array::from_fn(|_| images.add(battle_target_image(UVec2::ONE)));
    scene.row_sizes = [UVec2::ONE; 2];
    for index in 0..2 {
        commands.spawn((
            (
                Camera3d::default(),
                AmbientLight {
                    color: Color::WHITE,
                    brightness: 5000.0,
                    ..default()
                },
                Msaa::Off,
                (
                    Camera {
                        order: -2,

                        is_active: false,
                        clear_color: ClearColorConfig::Custom(Color::NONE),
                        output_mode: bevy::camera::CameraOutputMode::Write {
                            blend_state: Some(bevy::render::render_resource::BlendState::REPLACE),
                            clear_color: ClearColorConfig::Custom(Color::NONE),
                        },
                        ..default()
                    },
                    RenderTarget::Image(scene.row_targets[index].clone().into()),
                ),
                bevy::camera::Exposure { ev100: 12.0 },
                Projection::Perspective(PerspectiveProjection {
                    fov: BATTLE_CAMERA_FOV,
                    near: 0.1,
                    far: 100.0,
                    ..default()
                }),
                camera_pose(),
                Tonemapping::AcesFitted,
            ),
            RenderLayers::layer(BATTLE_ROW_LAYERS[index]),
            BattleRowCamera(index),
        ));
    }
    {
        let image = images.add(battle_target_image(UVec2::ONE));
        scene.render_size = UVec2::ONE;
        scene.render_target = Some(image.clone());
        let material = composite_materials.add(BattleCompositeMaterial {
            source: BattleCompositeUniform::default(),
            texture: image,
            player_rows: scene.row_targets[0].clone(),
            enemy_rows: scene.row_targets[1].clone(),
        });
        commands.spawn((
            (
                Mesh2d(meshes.add(battle_composite_mesh(false)).into()),
                MeshMaterial2d(material.clone()),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_COMPOSITE_LAYER),
            BattleCompositeSprite,
        ));
        commands.spawn((
            (
                Mesh2d(meshes.add(battle_composite_mesh(true)).into()),
                MeshMaterial2d(material),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_COMPOSITE_LAYER),
            BattleRowCompositeSprite,
        ));
    }

    let arena_camera = commands.spawn((
        (
            Camera3d::default(),
            AmbientLight {
                color: Color::WHITE,
                brightness: 5000.0,
                ..default()
            },
            Msaa::Off,
            (
                Camera {
                    order: -1,

                    is_active: false,
                    clear_color: ClearColorConfig::Custom(rgb(palette(
                        VisualBattleEnvironment::Meadow,
                    )
                    .sky)),
                    ..default()
                },
                scene
                    .render_target
                    .as_ref()
                    .map_or_else(RenderTarget::default, |image| {
                        RenderTarget::Image(image.clone().into())
                    }),
            ),
            bevy::camera::Exposure { ev100: 12.0 },
            Projection::Perspective(PerspectiveProjection {
                fov: BATTLE_CAMERA_FOV,
                near: 0.1,
                far: 100.0,
                ..default()
            }),
            camera_pose(),
            Tonemapping::AcesFitted,
        ),
        RenderLayers::layer(BATTLE_LAYER),
        BattleCamera,
        crate::sky::BattleSky::default(),
        Fxaa {
            enabled: true,
            ..default()
        },
    )).id();
    #[cfg(target_arch = "wasm32")]
    let _ = arena_camera;
    #[cfg(not(target_arch = "wasm32"))]
    let hardware_shadows = std::env::var("CRYSTAL_BATTLE_SHADOWS").is_ok_and(|value| value == "on");
    #[cfg(target_arch = "wasm32")]
    let hardware_shadows = false;
    commands.spawn((
        (
            DirectionalLight {
                illuminance: 10_000.0,
                shadow_maps_enabled: hardware_shadows,
                color: Color::srgb(1.0, 0.94, 0.82),
                shadow_depth_bias: 0.015,
                shadow_normal_bias: 0.6,
                ..default()
            },
            Transform::from_xyz(6.0, 12.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                maximum_distance: 40.0,
                first_cascade_far_bound: 40.0,
                ..default()
            }
            .build(),
            Visibility::Hidden,
        ),
        RenderLayers::from_layers(&[BATTLE_LAYER, BATTLE_ROW_LAYERS[0], BATTLE_ROW_LAYERS[1]]),
        BattleLight,
    ));
    scene.regional_skin = images.add(crate::regional_mesh::finish::chart());
    scene.venue_material = surfaces.add(stage_material(venues::material(
        &mut images,
        scene.vertex_lighting,
    )));
    scene.surface_material = surfaces.add(stage_material(StandardMaterial {
        perceptual_roughness: 0.96,
        reflectance: 0.1,
        unlit: scene.vertex_lighting,
        ..default()
    }));
    let vertex_lighting=scene.vertex_lighting;
    scene.ground_materials = std::array::from_fn(|i| {
        surfaces.add(stage_material(ground_material::material(i, &mut images, vertex_lighting)))
    });
    scene.kettlurk_surface = Some(crate::kettlurk_flow::Surface::new(&mut images));
    scene.fallback_mesh = meshes.add(Rectangle::new(FALLBACK_CARD_HEIGHT, FALLBACK_CARD_HEIGHT));
    for element in ELEMENTS {
        scene.particle_meshes.push(meshes.add(flourish::surface::mesh(element)));
        let color = element_color(element);
        let material = materials.add(StandardMaterial {
            base_color: rgb(color),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        scene.particle_materials.push(material);
    }
    for _ in 0..PARTICLES {
        let entity = commands
            .spawn((
                (
                    Mesh3d(scene.particle_meshes[0].clone()),
                    MeshMaterial3d(scene.particle_materials[0].clone()),
                    Visibility::Hidden,
                    bevy::light::NotShadowCaster,
                ),
                RenderLayers::layer(BATTLE_LAYER),
                BattleParticle,
            ))
            .id();
        scene.particles.push(entity);
    }
    let mut ball_mesh = capture_ball_mesh();
    if scene.vertex_lighting {
        ball_mesh.colors = vertex_lit_colors(&ball_mesh, Quat::IDENTITY);
        scene.ball_neutral_colors = ball_mesh.colors.clone();
    }
    let mut ball_mesh = ball_mesh.into_mesh();
    if scene.vertex_lighting {
        ball_mesh.asset_usage = bevy::asset::RenderAssetUsages::all();
    }
    scene.ball_mesh = meshes.add(ball_mesh);
    let ball = commands
        .spawn((
            (
                Mesh3d(scene.ball_mesh.clone()),
                MeshMaterial3d(scene.surface_material.clone()),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_LAYER),
            BattleBall,
        ))
        .id();
    scene.ball = Some(ball);
    let object_mesh = meshes.add(Rectangle::new(1.0, 1.0));
    // Each source slot can fan out to the two foes and the user's partner.
    for slot in 0..30 {
        commands.spawn((
            (
                Mesh3d(object_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    alpha_mode: AlphaMode::Mask(0.1),
                    unlit: true,
                    cull_mode: None,
                    ..default()
                })),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_LAYER),
            BattleSourceObject(slot),
            bevy::light::NotShadowCaster,
        ));
    }
    // A bounded companion pool adds depth to the currently visible source
    // objects. Its clock, lifetimes and positions remain the interpreter's.
    let mut beam = SurfaceMeshData::default();
    append_cylinder(&mut beam, Vec3::Y * -0.5, 1.0, 1.0, 16, [1.0; 4]);
    scene.source_effect_meshes = vec![
        meshes.add(source_wave_ring_mesh().into_mesh()),
        meshes.add(beam.into_mesh()),
        scene.particle_meshes[0].clone(),
    ];
    for slot in 0..10 {
        commands.spawn((
            (
                Mesh3d(scene.source_effect_meshes[0].clone()),
                MeshMaterial3d(materials.add(StandardMaterial {
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    cull_mode: None,
                    ..default()
                })),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_LAYER),
            BattleModeledSourceEffect(slot),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
    let contact_mesh = meshes.add(contact_shadow_mesh().into_mesh());
    let contact_material = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    #[cfg(not(target_arch = "wasm32"))]
    if scene.uploads.native && !scene.software_renderer && let Some(mut warmup) = warmup {
        warmup.bind(
            arena_camera,
            (contact_mesh.id(), contact_material.id()),
            (scene.ball_mesh.id(), scene.surface_material.id()),
        );
    }
    let low_body_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for (slot, shade) in (0..4)
        .flat_map(|slot| [GroundShade::LowBody, GroundShade::Contact].map(|shade| (slot, shade)))
    {
        let side = [VisualBattleSide::Player, VisualBattleSide::Enemy][slot % 2];
        commands.spawn((
            (
                Mesh3d(contact_mesh.clone()),
                MeshMaterial3d(if shade == GroundShade::Contact {
                    contact_material.clone()
                } else {
                    low_body_material.clone()
                }),
                Visibility::Hidden,
            ),
            RenderLayers::layer(BATTLE_LAYER),
            BattleContactShadow(side, shade, slot),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
}

fn battle_target_image(size: UVec2) -> Image {
    // The arena clears to its live sky and the row views clear to transparent
    // with REPLACE. None of these attachments consumes CPU-authored pixels.
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::all(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

fn battle_composite_mesh(row_overlay: bool) -> Mesh {
    let mut mesh = Mesh::from(Rectangle::new(1.0, 1.0));
    // Per-quad vertex color selects the pass, retaining ONE stable material.
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![[if row_overlay { 1.0 } else { 0.0 }, 0.0, 0.0, 1.0]; 4],
    );
    mesh
}

fn sync_battle_target(
    layout: Res<BattleSceneLayout>,
    #[cfg(not(target_arch = "wasm32"))]
    warmup: Option<ResMut<crate::pipeline_preload::BattleWarmup>>,
    #[cfg(not(target_arch = "wasm32"))]
    field: Option<Res<crate::VoxelViewStatus>>,
    canvas: Res<VisualBattleCanvas>,
    frame: Res<VisualBattleFrame>,
    captures: Res<row_capture::ActorCaptures>,
    capture_bridge: Res<capture_bridge::BattleCaptureBridge>,
    mut scene: ResMut<BattleScene>,
    mut status: ResMut<BattleViewStatus>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<BattleCompositeMaterial>>,
    composites: Query<&MeshMaterial2d<BattleCompositeMaterial>, With<BattleCompositeSprite>>,
    mut battle_cameras: Query<
        (&mut Camera, &mut Projection),
        (With<BattleCamera>, Without<BattleRowCamera>),
    >,
    mut row_cameras: Query<
        (
            &BattleRowCamera,
            &mut Camera,
            &mut Projection,
            &mut Transform,
        ),
        Without<BattleCamera>,
    >,
) {
    let _trace = crate::loading_trace::span("battle.targets", || serde_json::json!({}));
    let output = windows.single().map_or(UVec2::ZERO, |window| {
        UVec2::new(window.physical_width(), window.physical_height())
    });
    status.output_size = output;
    status.lighting = if scene.vertex_lighting {
        "vertex"
    } else {
        "pbr"
    };
    status.software_renderer = scene.software_renderer;
    let canvas_pixels = if canvas.physical_size.min_element() > 0 {
        canvas.physical_size
    } else {
        output
    };
    let quality = scene.quality.for_output(canvas_pixels);
    status.quality = quality.name();
    status.render_size = quality.target_size(canvas_pixels);
    let active = (status.active || status.prepared) && output.min_element() > 0;
    // Exercise the actual pipelines while the field owns presentation, then
    // park the hidden camera. Keep all scene updates and the target alive.
    // The first visible frame always draws, even on a shortened trainer cut.
    const WARM_DRAWS: u8 = 4;
    if !active || !frame.preparing || scene.render_size != status.render_size || layout.is_changed() {
        scene.hidden_draws = 0;
    }
    let draw = active && (!frame.preparing || scene.hidden_draws < WARM_DRAWS);
    if draw && frame.preparing {
        scene.hidden_draws += 1;
    }
    // Only the private 1×1 target can warm early. Do not mark battle assets
    // ready, resize the target, activate row cameras or present a composite.
    #[cfg(not(target_arch = "wasm32"))]
    let draw = warmup.is_some_and(|mut warmup| {
        warmup.advance(
            field.as_deref(),
            frame.active || status.active || status.prepared,
            scene.render_size == UVec2::ONE && output.min_element() > 0,
        )
    }) || draw;
    if !active && scene.render_target.is_some() {
        status.render_size = scene.render_size;
    }
    for (row, mut camera, mut projection, mut transform) in &mut row_cameras {
        transform.set_if_neq(layout.camera);
        // An unconditional mutable dereference marks Projection changed even
        // when the far plane is stable, rerunning Bevy's camera/frustum work.
        if matches!(&*projection, Projection::Perspective(p) if p.far != layout.far)
            && let Projection::Perspective(p) = &mut *projection
        {
            p.far = layout.far;
        }
        let index = row.0;
        // A settled image lease has no pending writer. Pin its GPU view and
        // dimensions through Hidden/EnterMon; do not clear or resize it here.
        if index == 1 && capture_bridge.image_active() {
            if camera.is_active {
                camera.is_active = false;
            }
            continue;
        }
        let row_active = active
            && (battle_has_rows(&frame)
                || (captures.prewarm_actor(&frame, index)
                    && scene.actors[index]
                        .as_ref()
                        .is_some_and(|actor| actor.key.modeled && !actor.is_articulated())));
        if camera.is_active != row_active {
            camera.is_active = row_active;
        }
        if row_active && scene.row_sizes[index] != status.render_size {
            let target = scene.row_targets[index].clone();
            images
                .insert(target.id(), battle_target_image(status.render_size))
                .expect("retained battle row target remains live");
            // Stable IDs get fresh GPU views. Invalidate the material binding,
            // even for a held frame or a zero-scroll first extraction tick.
            for handle in &composites {
                if let Some(mut material) = materials.get_mut(handle) {
                    if index == 0 {
                        material.player_rows = target.clone();
                    } else {
                        material.enemy_rows = target.clone();
                    }
                }
            }
            projection.set_changed();
            scene.row_sizes[index] = status.render_size;
        }
    }
    let Some(target) = scene.render_target.clone() else {
        return;
    };
    for (mut camera, _) in &mut battle_cameras {
        if camera.is_active != draw {
            camera.is_active = draw;
        }
    }
    if active && scene.render_size != status.render_size {
        // Replace only this target's image contents; the stable handle keeps
        // the composite sprite bound across resize/fullscreen transitions.
        images
            .insert(target.id(), battle_target_image(status.render_size))
            .expect("retained battle target remains live");
        // Image replacement preserves its asset ID but creates a new GPU
        // texture view. Invalidate the composite bind group even when source
        // uniforms remain neutral; otherwise it samples the retired 1x1 sky.
        for handle in &composites {
            if let Some(mut material) = materials.get_mut(handle) {
                material.texture = target.clone();
            }
        }
        // Image asset events are flushed in Last, after camera dimensions are
        // updated. Marking Projection changed makes CameraUpdateSystems read
        // the new image extent this frame rather than rendering a stale size.
        for (_, mut projection) in &mut battle_cameras {
            projection.set_changed();
        }
        scene.render_size = status.render_size;
    }
}

fn sync_grass_mask(
    mut mask: ResMut<BattleGrassMask>,
    mut cameras: Query<&mut Camera, With<BattleGrassMaskCamera>>,
) {
    // Foreground grass is hidden across the view, so it no longer samples an
    // actor silhouette. Keep the reserved target dormant instead of rendering
    // both Pokémon into a second full-size image every battle frame.
    if mask.active {
        mask.active = false;
        mask.revision = mask.revision.wrapping_add(1);
    }
    for mut camera in &mut cameras {
        if camera.is_active {
            camera.is_active = false;
        }
    }
}

fn battle_composite_pose(
    projection: &OrthographicProjection,
    camera: &Transform,
) -> (Vec2, Transform) {
    // Fill the actual window through the existing native HUD pass. Following
    // its camera avoids applying source screen movement a second time.
    let depth = -projection.far + (projection.far - projection.near) * 0.01;
    let size = projection.area.size();
    (
        size,
        Transform {
            translation: camera.transform_point(projection.area.center().extend(depth)),
            rotation: camera.rotation,
            scale: camera.scale * size.extend(1.0),
        },
    )
}

fn sync_battle_composite(
    layout: Res<BattleSceneLayout>,
    frame: Res<VisualBattleFrame>,
    mode: Res<BattleFlashMode>,
    mut materials: ResMut<Assets<BattleCompositeMaterial>>,
    status: Res<BattleViewStatus>,
    mut scene: ResMut<BattleScene>,
    cameras: Query<
        (
            &Camera,
            &Projection,
            &RenderTarget,
            &Transform,
            Option<&RenderLayers>,
            Has<BattleCompositeImageCamera>,
        ),
        (
            With<bevy::camera::Camera2d>,
            Without<BattleCompositeSprite>,
            Without<BattleRowCompositeSprite>,
            Without<ChildOf>,
        ),
    >,
    mut sprites: Query<
        (
            &MeshMaterial2d<BattleCompositeMaterial>,
            &mut Transform,
            &mut Visibility,
            Option<&BattleRowCompositeSprite>,
        ),
        Or<(With<BattleCompositeSprite>, With<BattleRowCompositeSprite>)>,
    >,
) {
    let _trace = crate::loading_trace::span("battle.composite", || serde_json::json!({}));
    if !status.active {
        for (_, _, mut visibility, _) in &mut sprites {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    let camera = cameras
        .iter()
        .find(|(camera, _, target, _, layers, image_composite)| {
            camera.is_active
                && (matches!(target, RenderTarget::Window(_))
                    || (*image_composite && matches!(target, RenderTarget::Image(_))))
                && layers.is_none_or(|layers| {
                    layers.intersects(&RenderLayers::layer(BATTLE_COMPOSITE_LAYER))
                })
        });
    let mut source = battle_composite_uniform(&layout, &frame, *mode, status.output_size.as_vec2());
    register_battle_row_actors(
        &layout,
        &mut source,
        &mut scene,
        status.output_size.as_vec2(),
    );
    for (material, mut transform, mut visibility, row_overlay) in &mut sprites {
        let Some((_, projection, _, camera, _, _)) =
            camera.filter(|_| status.output_size.min_element() > 0)
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let Projection::Orthographic(projection) = projection else {
            continue;
        };
        let (_, mut pose) = battle_composite_pose(projection, camera);
        if row_overlay.is_some() {
            if !frame
                .source
                .as_ref()
                .is_some_and(|source| source.battler_rows.iter().any(Option::is_some))
            {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
            // The shell derives this from the same source priority decision
            // and slot as explicit OAM. Validation rejects different depths
            // within this shared row quad; future multi-depth rows need quads
            // of their own rather than silently taking the first row's order.
            pose.translation.z = frame
                .source
                .as_ref()
                .unwrap()
                .battler_rows
                .iter()
                .flatten()
                .next()
                .unwrap()
                .oam_depth;
        }
        if materials
            .get(&material.0)
            .is_some_and(|material| material.source != source)
        {
            materials.get_mut(&material.0).unwrap().source = source.clone();
        }
        transform.set_if_neq(pose);
        visibility.set_if_neq(Visibility::Visible);
    }
}

// Keep the status strings alive across animation frames. Names are in
// presentation order, which can change independently of the uploaded rigs.
fn update_names<'a>(names: &mut Vec<String>, visible: impl Iterator<Item = &'a str>) {
    let mut length = 0;
    for name in visible {
        if let Some(current) = names.get_mut(length) {
            if current.as_str() != name {
                name.clone_into(current);
            }
        } else {
            names.push(name.to_owned());
        }
        length += 1;
    }
    names.truncate(length);
}

#[allow(clippy::too_many_arguments)]
fn sync_battle_scene(
    mut commands: Commands,
    frame: Res<VisualBattleFrame>,
    presentation: (
        Res<VoxelViewSettings>,
        Res<BattleSceneLayout>,
        Res<row_capture::ActorCaptures>,
        Res<capture_bridge::BattleCaptureBridge>,
        ResMut<Assets<SkinnedMeshInverseBindposes>>,
        Res<EncounterTerrain>,
        Res<trainers::BattleTrainers>,
        Option<Res<crate::ReducedMotion>>,
        Option<Res<crystal_render_api::VisualWorldClock>>,
        Option<Res<crystal_render_api::VisualOutdoorWeather>>,
        Option<Res<crystal_render_api::BattleLocationFrame>>,
        ResMut<Assets<Image>>,
        ResMut<Assets<crate::VoxelMaterial>>,
        ResMut<EntryWaits>,
        Res<crystal_render_api::VisualBattleField>,
        Option<Res<crate::live_profiles::LiveProfiles>>,
    ),
    flash_mode: Res<BattleFlashMode>,
    time: Res<Time>,
    mut status: ResMut<BattleViewStatus>,
    mut scene: ResMut<BattleScene>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cameras: Query<
        (
            &mut Camera,
            &mut Transform,
            &mut Projection,
            &mut crate::sky::BattleSky,
        ),
        (
            With<BattleCamera>,
            Without<BattleActor>,
            Without<BattleParticle>,
            Without<BattleBall>,
        ),
    >,
    mut lights: Query<
        &mut Visibility,
        (
            With<BattleLight>,
            Without<BattleArena>,
            Without<BattleActor>,
            Without<BattleParticle>,
            Without<BattleBall>,
        ),
    >,
    mut arenas: Query<
        (Entity, &BattleArena, &mut Visibility, &mut Transform),
        (
            With<BattleArena>,
            Without<BattleCamera>,
            Without<BattleLight>,
            Without<BattleActor>,
            Without<BattleParticle>,
            Without<BattleBall>,
        ),
    >,
    mut actors: Query<
        (&mut Transform, &mut Visibility, &mut RenderLayers),
        (
            With<BattleActor>,
            Without<BattleCamera>,
            Without<BattleLight>,
            Without<BattleArena>,
            Without<BattleParticle>,
            Without<BattleBall>,
        ),
    >,
    mut effects: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            With<BattleParticle>,
            Without<BattleCamera>,
            Without<BattleActor>,
            Without<BattleLight>,
            Without<BattleArena>,
            Without<BattleBall>,
        ),
    >,
    mut balls: Query<
        (&mut Transform, &mut Visibility),
        (
            With<BattleBall>,
            Without<BattleCamera>,
            Without<BattleActor>,
            Without<BattleLight>,
            Without<BattleArena>,
            Without<BattleParticle>,
        ),
    >,
    mut contact_shadows: Query<
        (&BattleContactShadow, &mut Transform, &mut Visibility),
        (
            Without<BattleCamera>,
            Without<BattleActor>,
            Without<BattleLight>,
            Without<BattleArena>,
            Without<BattleParticle>,
            Without<BattleBall>,
        ),
    >,
) {
    let (settings, layout, captures, capture_bridge, mut inverse_binds, scenery, trainers,
        reduced, clock, weather, location, mut images, mut surfaces, mut waits, field, profiles) = presentation;
    #[cfg(feature = "operation-trace")]
    let _span = bevy::log::info_span!("crystal_battle_render_sync").entered();
    let _trace = crate::loading_trace::span("battle.scene", || serde_json::json!({}));
    let valid = frame.validate();
    // A clipped picture is a source raster operation, not a Pokémon walking
    // below the floor or through the map's collision boundary. Its validated
    // physical support stays at the captured anchor while its pixels move.
    let mut support_offsets = frame
        .source
        .as_ref()
        .map_or([Vec2::ZERO; 2], |source| source.battler_offsets);
    for (index, battler) in frame.battlers.iter().enumerate() {
        if battler
            .as_ref()
            .is_some_and(|b| has_picture_clipping(&frame, b))
        {
            support_offsets[index] = Vec2::ZERO;
        }
    }
    let ground_clearance = scenery.permits_displacements(&layout, support_offsets);
    let mut desired = BattleArena::for_frame(&frame, weather.as_deref());
    let camera = scenery.reason() == Some("battle camera is preparing offscreen");
    let use_stage = frame.active && !scenery.accepted() && !camera
        && (!frame.preparing || !scenery.preparation_pending())
        && desired.select_site(&frame, &field);
    let cutaway = matches!(desired.cover, GroundCover::Field(_));
    let map_ready = scenery.accepted() || use_stage;
    #[cfg(test)]
    let map_ready = map_ready || scene.isolated_renderer_test;
    let preparing = settings.enabled && frame.active && frame.preparing
        && !frame.use_source_scene && valid.is_ok();
    let meshes_pending = uploads::stage(&mut scene, &frame, preparing, &mut meshes);
    let input = || cutaway.then(|| field::Input::capture(&field, &images, profiles.as_deref()));
    #[cfg(not(target_arch = "wasm32"))]
    let (prepared_stage, stage_pending) = {
        // Overlap confirmed stage work with the remaining pictures, trainers
        // and participant uploads. A retained map or matching arena wins.
        let build = (preparing && scene.uploads.native || scene.stage_preparation.pending())
            && use_stage && settings.enabled
            && !arenas.iter().any(|(_, existing, _, _)| *existing == desired);
        let request = build.then_some((desired, scene.vertex_lighting));
        let ready = scene.stage_preparation.advance(request, &input);
        (ready, scene.stage_preparation.pending())
    };
    #[cfg(target_arch = "wasm32")]
    let (prepared_stage, stage_pending) = (None::<Box<stage_preparation::Geometry>>, false);
    let active = settings.enabled
        && frame.active
        && !meshes_pending
        && !stage_pending
        && !frame.models_pending
        && !frame.use_source_scene
        && map_ready
        && valid.is_ok()
        && capture_bridge.allows_scene()
        && trainers.ready;
    update_names(
        &mut status.modeled_trainers,
        frame.trainers
            .iter()
            .enumerate()
            .filter(|(index, _)| active && trainers::present(&frame, *index))
            .filter_map(|(_, trainer)| trainer.as_ref())
            .filter(|trainer| trainers::kind(&trainer.source_id).is_some())
            .map(|trainer| trainer.source_id.as_ref()),
    );
    status.prepared = active;
    status.preparation_pending = settings.enabled
        && frame.preparing
        && !active
        && (frame.models_pending || meshes_pending || stage_pending
            || scenery.preparation_pending() || !trainers.ready);
    *waits = EntryWaits {
        trainers: preparing && !trainers.ready,
        terrain: preparing && !camera && !map_ready && scenery.preparation_pending(),
        camera: preparing && camera,
        meshes: meshes_pending,
        stage: stage_pending,
    };
    status.active = active && !frame.preparing;
    status.active_frames = if status.active {
        status.active_frames.saturating_add(1)
    } else {
        0
    };
    status.last_error = valid.err().map(str::to_owned);
    status.player_on_right =
        active && (layout.origins[0] - layout.origins[1]).dot(*layout.camera.right()) > 0.0;
    scene.outdoor = if stage_lighting::native_scene(&frame, &status, &scene) {
        stage_lighting::Outdoor::sample(&frame, clock.as_deref(), weather.as_deref())
    } else {
        None
    };
    status.spatial_weather = status.active && scene.outdoor.is_some();
    status.fieldhouse_id = (active && use_stage && matches!(desired.cover, GroundCover::Fieldhouse(_)))
        .then(|| frame.map_id.clone());
    let scenery_id = (active && (scenery.accepted() || cutaway)).then_some(frame.map_id.as_ref());
    if status.map_scenery_id.as_deref() != scenery_id {
        status.map_scenery_id = scenery_id.map(str::to_owned);
    }
    status.map_scenery_fallback_reason = if settings.enabled && frame.active && (!map_ready || cutaway) {
        Some(if frame.doubles.is_some() {
            "four-station field cutaway"
        } else {
            scenery.reason().unwrap_or("no witnessed map geometry")
        })
    } else {
        None
    };
    let snow_ground = weather.as_deref().and_then(|w| w.snow_ground);
    let (dark, light) = source_environment_palette(frame.source.as_ref(), *flash_mode);
    for (mut camera, mut transform, mut projection, mut dome) in &mut cameras {
        // sync_battle_target owns activation after the canvas size is known.
        if active {
            transform.set_if_neq(layout.camera);
            if matches!(&*projection, Projection::Perspective(p) if p.far != layout.far)
                && let Projection::Perspective(p) = &mut *projection
            {
                p.far = layout.far;
            }
            let kettle_gorge = use_stage && desired.kettle;
            let base = if kettle_gorge {
                Color::srgb(0.40, 0.51, 0.55)
            } else {
                rgb(palette(desired.venue()).sky)
            };
            let horizon = scene.outdoor.map_or(base, |outdoor| outdoor.horizon(base));
            dome.set_if_neq(scene.outdoor.map_or_else(crate::sky::BattleSky::default, |outdoor| {
                crate::sky::BattleSky::outdoor(
                    &frame,
                    location.as_deref(),
                    snow_ground,
                    outdoor.second,
                    horizon,
                    Vec2::new(dark, light),
                )
            }));
            let sky = horizon
                .mix(&Color::BLACK, dark)
                .mix(&Color::WHITE, light);
            if !matches!(camera.clear_color, ClearColorConfig::Custom(color) if color == sky) {
                camera.clear_color = ClearColorConfig::Custom(sky);
            }
        } else {
            dome.set_if_neq(crate::sky::BattleSky::default());
        }
    }
    for mut visibility in &mut lights {
        visibility.set_if_neq(if active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    // Keep one stage and its moving parts. Camera changes and party swaps
    // can adjust the spacing without rebuilding scenery.
    // Publish ready buffers even while trainers or actors are still loading.
    // Hide the root until the normal readiness gate opens the whole scene.
    let mut create_stage = use_stage && (active || prepared_stage.is_some());
    let stage_visibility = if active { Visibility::Visible } else { Visibility::Hidden };
    let stage_pose = Transform::from_scale(Vec3::new(layout.arena_scale, 1., layout.arena_scale));
    for (entity, stage, mut visibility, mut transform) in &mut arenas {
        if !frame.active && matches!(stage.cover, GroundCover::Field(_)) {
            commands.entity(entity).despawn();
            scene.field_materials.clear();
        } else if !create_stage {
            visibility.set_if_neq(Visibility::Hidden);
        } else if *stage == desired {
            visibility.set_if_neq(stage_visibility);
            if cutaway && transform.scale.x != stage_pose.scale.x
                && let Some(handle) = scene.field_materials.first()
                && let Some(mut material) = surfaces.get_mut(handle)
            {
                let grid = &mut material.extension.water_enabled;
                let ratio = stage_pose.scale.x / transform.scale.x;
                *grid *= Vec4::new(1., ratio, ratio, ratio);
            }
            transform.set_if_neq(stage_pose);
            create_stage = false;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if create_stage {
        let _trace = crate::loading_trace::span("battle.build_stage", || serde_json::json!({}));
        // Direct presentations and previews share the exact same builder.
        let mut geometry = prepared_stage.map(|ready| *ready).unwrap_or_else(|| {
            stage_preparation::Geometry::build(desired, scene.vertex_lighting, input())
        });
        scene.field_materials.clear();
        let material = if let Some(local) = &mut geometry.field {
            let handle = surfaces.add(local.painted_material(&mut images, scene.vertex_lighting, layout.arena_scale));
            scene.field_materials.push(handle.clone());
            handle
        } else if venues::modeled(desired.venue()) {
            scene.venue_material.clone()
        } else {
            scene.surface_material.clone()
        };
        let stage = commands
            .spawn((
                desired,
                Mesh3d(meshes.add(geometry.arena)),
                MeshMaterial3d(material),
                stage_pose,
                stage_visibility,
                RenderLayers::layer(BATTLE_LAYER),
            ))
            .id();
        if let Some((plate, display)) = geometry.plate {
            commands.spawn((
                plate,
                Mesh3d(meshes.add(display)),
                MeshMaterial3d(scene.venue_material.clone()),
                Transform::IDENTITY,
                Visibility::Inherited,
                RenderLayers::layer(BATTLE_LAYER),
                ChildOf(stage),
            ));
        }
        if let Some((slot, ground_mesh)) = geometry.floor {
            if desired.cover == GroundCover::Snow
                && scene.snow_material.is_none()
                && let Some(woodland) = surfaces.get(&scene.ground_materials[slot])
            {
                let snow = ground_material::snow(&woodland.base, &mut images);
                scene.snow_material = Some(surfaces.add(stage_material(snow)));
            }
            commands.spawn((
                Mesh3d(meshes.add(ground_mesh)),
                MeshMaterial3d(desired.ground_material(&scene, slot).clone()),
                Transform::IDENTITY,
                Visibility::Inherited,
                RenderLayers::layer(BATTLE_LAYER),
                ChildOf(stage),
                BattleGround,
            ));
        }
        if let Some(local) = geometry.field {
            local.spawn(stage, &mut commands, &mut scene, &mut meshes, &mut images, &mut surfaces);
        } else if let Some([cliff_mesh, fall_mesh]) = geometry.gorge {
            commands.spawn((Mesh3d(meshes.add(cliff_mesh)),
                MeshMaterial3d(scene.ground_materials[ground_material::BRULE_BASALT].clone()),
                Transform::IDENTITY,Visibility::Inherited,RenderLayers::layer(BATTLE_LAYER),ChildOf(stage)));
            commands.spawn((Mesh3d(meshes.add(fall_mesh)),
                MeshMaterial3d(scene.ground_materials[ground_material::BRULE_FALLS].clone()),
                Transform::IDENTITY,Visibility::Inherited,bevy::light::NotShadowCaster,RenderLayers::layer(BATTLE_LAYER),ChildOf(stage)));
            kettle::populate(&mut commands,&mut meshes,&mut materials,&scene.surface_material,stage);
        } else if frame.environment == VisualBattleEnvironment::Water {
            shore::populate(&mut commands, &mut meshes, &scene.surface_material, stage);
        }
    }
    if !active {
        for (_, mut visibility, _) in &mut actors {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for (_, mut visibility, _, _) in &mut effects {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for (_, mut visibility) in &mut balls {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for (_, _, mut visibility) in &mut contact_shadows {
            visibility.set_if_neq(Visibility::Hidden);
        }
        scene.was_active = false;
        status.modeled_species.clear();
        let show_source = frame.active && (frame.use_source_scene || !ground_clearance || !map_ready);
        update_names(
            &mut status.source_art_species,
            (0..4)
                .filter(|_| show_source)
                .filter_map(|slot| frame.actor(slot))
                .map(|battler| battler.species_id.as_ref()),
        );
        return;
    }
    if !scene.was_active {
        scene.elapsed = 0.0;
    }
    scene.was_active = true;
    scene.elapsed += time.delta_secs().clamp(0.0, 0.1);
    let base_color = Color::srgb(1.0 - dark, 1.0 - dark, 1.0 - dark);
    let emissive = LinearRgba::new(light, light, light, 1.0);
    // Assets::get_mut emits Modified even if the value does not change. Avoid
    // re-extracting and preparing the same GPU material every display frame.
    let venue = venues::modeled(desired.venue()).then_some(&scene.venue_material);
    for handle in std::iter::once(&scene.surface_material).chain(venue).chain(&scene.field_materials) {
        if surfaces.get(handle).is_some_and(|material| {
            material.base.base_color != base_color || material.base.emissive != emissive
        }) && let Some(mut material) = surfaces.get_mut(handle)
        {
            material.base.base_color = base_color;
            material.base.emissive = emissive;
        }
    }
    let stage_slots = if !use_stage || cutaway {
        // The witnessed field already shades its own wet surfaces.
        [None; 3]
    } else if desired.kettle {
        [
            Some(ground_material::BRULE_BASALT),
            Some(ground_material::BRULE_SHELF),
            Some(ground_material::BRULE_FALLS),
        ]
    } else {
        [ground_material::slot(frame.environment), None, None]
    };
    let rain = scene
        .outdoor
        .and_then(|_| weather.as_deref()?.intensity)
        .map_or(0., |intensity| intensity.x);
    for slot in stage_slots.into_iter().flatten() {
        let handle = desired.ground_material(&scene, slot);
        let finish = ground_material::Finish::new(slot, desired.cover == GroundCover::Snow, rain);
        let tint = finish.tint(base_color);
        if surfaces.get(handle).is_some_and(|surface| {
            let material = &surface.base;
            material.base_color != tint
                || material.emissive != emissive
                || material.perceptual_roughness != finish.roughness
                || material.reflectance != finish.reflectance
        }) && let Some(mut surface) = surfaces.get_mut(handle)
        {
            let material = &mut surface.base;
            material.base_color = tint;
            material.emissive = emissive;
            material.perceptual_roughness = finish.roughness;
            material.reflectance = finish.reflectance;
        }
    }
    if scene.vertex_lighting && scene.surface_white_strength != Some(light) {
        // Unlit materials deliberately skip emissive. Apply the BGP white
        // flash to the capture ball explicitly, preserving both its
        // source cadence and reduced intensity. OBJ palettes remain separate.
        if let Some(mut mesh) = meshes.get_mut(&scene.ball_mesh) {
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_COLOR,
                surface_white_colors(&scene.ball_neutral_colors, light),
            );
        }
        scene.surface_white_strength = Some(light);
    }
    let mut modeled_names: [Option<&str>; 4] = [None; 4];
    let mut source_names: [Option<&str>; 4] = [None; 4];
    let formation = scene.formation.zip(frame.doubles.as_ref());
    for slot in 0..4 {
        let index = slot % 2;
        let Some(battler) = frame.actor(slot) else {
            if formation.is_none() && slot < 2 && frame.trainers[index].is_some() {
                // Replacement selection temporarily has no active Pokémon.
                // Retain its checked water stance and uploaded rig until the
                // controller selects the next identity; never flash a card.
                if let Some(instance) = scene.actor(slot) {
                    commands.entity(instance.entity).insert(Visibility::Hidden);
                }
            } else if let Some(instance) = scene.actor_mut(slot).take() {
                instance.retire(&mut commands, &mut meshes, &mut materials);
            }
            continue;
        };
        if battler.allow_species_model {
            scene.cache_species(battler.model_id());
        }
        let modeled_data = if uploads::modeled(&frame, battler) {
            scene
                .species_meshes
                .get(battler.model_id())
                .copied()
                .flatten()
        } else {
            None
        };
        let modeled = modeled_data.is_some();
        let skin_rig = modeled
            .then(|| crate::species_rig::for_species(battler.model_id()))
            .flatten();
        let root_data = modeled_data;
        let modeled_bounds = modeled_data
            .as_ref()
            .and_then(|_| scene.species_bounds.get(battler.model_id()))
            .copied();
        let modeled_support = layout_uses_species_model(&frame, battler)
            && scene.species_bounds.contains_key(battler.model_id());
        let source_texture = frame
            .source
            .as_ref()
            .filter(|_| *flash_mode == BattleFlashMode::Full)
            .map(|source| &source.battler_textures[index])
            .filter(|texture| **texture != Handle::default())
            .unwrap_or(&battler.texture);
        let key = ActorKey::for_battler(battler, modeled);
        if modeled {
            modeled_names[slot] = Some(&battler.species_id);
        } else {
            source_names[slot] = Some(&battler.species_id);
        }
        // Visibility is a property of this shot only. Off-camera rigs still
        // advance with the battle and retain their effect registrations.
        let in_shot = battler.visible && layout.portrait_subject.is_none_or(|i| i == slot);
        // Compute the same pose for deferred spawns and existing entities.
        let (base_pose, posed) = if let Some((arena, doubles)) = formation {
            (arena.poses[slot], arena.present(doubles, slot))
        } else {
            let base = layout_actor_pose(battler, modeled_bounds, &layout, modeled_support);
            let pose = presented_battler_pose(
                &frame, battler, &layout, modeled_bounds, base, capture_bridge.image_active(),
            );
            (base, pose)
        };
        if scene.actor(slot).is_none_or(|instance| instance.key != key) {
            let _trace = crate::loading_trace::span("battle.spawn_actor", || {
                serde_json::json!({"slot":slot, "model":battler.model_id()})
            });
            if let Some(instance) = scene.actor_mut(slot).take() {
                instance.retire(&mut commands, &mut meshes, &mut materials);
            }
            let material = materials.add(if !scene.vertex_lighting
                && skin_rig.is_some_and(crate::regional_mesh::finish::uses_chart)
            {
                crate::regional_mesh::finish::material(scene.regional_skin.clone())
            } else if modeled {
                StandardMaterial {
                    perceptual_roughness: 0.92,
                    reflectance: 0.15,
                    unlit: scene.vertex_lighting,
                    ..default()
                }
            } else {
                StandardMaterial {
                    base_color_texture: Some(source_texture.clone()),
                    alpha_mode: AlphaMode::Mask(0.1),
                    unlit: true,
                    cull_mode: None,
                    ..default()
                }
            });
            let transform = posed;
            let measurements = skin_rig.map(model_measurements);
            let contact_bounds = measurements.and_then(|value| value.contact);
            let low_body_bounds = measurements.and_then(|value| value.low_body);
            let (mesh, neutral_colors, appearance_data) = if let Some(data) = root_data {
                let upload = scene.uploads.take(slot, &key).unwrap_or_else(|| {
                    uploads::build(data, skin_rig, &key, transform.rotation, scene.vertex_lighting)
                        .publish(&mut meshes)
                });
                (Some(upload.mesh), upload.colors, upload.appearance)
            } else {
                (None, None, None)
            };
            let entity = commands
                .spawn((
                    (
                        Mesh3d(mesh.clone().unwrap_or_else(|| scene.fallback_mesh.clone())),
                        MeshMaterial3d(material.clone()),
                        transform,
                        if in_shot {
                            Visibility::Visible
                        } else {
                            Visibility::Hidden
                        },
                    ),
                    battle_actor_layers(
                        &frame,
                        index,
                        captures.prewarm_actor(&frame, index) && modeled && skin_rig.is_none(),
                    ),
                    BattleActor,
                ))
                .id();
            let skinned = skin_rig.map(|rig| {
                skinning::spawn(
                    &mut commands,
                    entity,
                    &mut inverse_binds,
                    &mut scene.skin_inverse_binds,
                    rig,
                )
            });
            *scene.actor_mut(slot) = Some(ActorInstance {
                entity,
                key,
                material,
                mesh,
                palette_key: (0xe4, *flash_mode),
                palette_colors: None,
                neutral_colors,
                appearance_data,
                base_pose,
                contact_bounds,
                low_body_bounds,
                source_rect: battler.source_rect,
                source_opaque_rect: battler.source_opaque_rect,
                projected_registration: None,
                neutral_effect_registration: None,
                skinned,
            });
        }
        let vertex_lighting = scene.vertex_lighting;
        // One authored water creature only. Textures are scene-cached;
        // no vertex uploads, joint changes or shared render shader changes.
        let wave = if modeled && battler.model_id().eq_ignore_ascii_case("kettlurk") {
            scene.kettlurk_surface.clone()
        } else { None };
        let wave_uv=crate::kettlurk_flow::phase(scene.elapsed,reduced.as_deref().is_some_and(|v|v.0));
        if let Some(instance) = scene.actor_mut(slot).as_mut() {
            if instance.base_pose != base_pose {
                instance.base_pose = base_pose;
                instance.projected_registration = None;
            }
            if !modeled
                && materials.get(&instance.material).is_some_and(|material| {
                    material.base_color_texture.as_ref() != Some(source_texture)
                })
            {
                materials
                    .get_mut(&instance.material)
                    .unwrap()
                    .base_color_texture = Some(source_texture.clone());
            }
            let bgp = frame
                .source
                .as_ref()
                .map_or(0xe4, |source| source.battler_bgps[index]);
            // Neutral source frames preserve authored colors. Nonneutral
            // palette values can change without changing their BGP register.
            let palette_colors = frame
                .source
                .as_ref()
                .filter(|_| bgp != 0xe4)
                .map(|source| source.battler_palettes[index]);
            if instance.palette_key.0 != bgp
                || (bgp != 0xe4 && instance.palette_key.1 != *flash_mode)
                || instance.palette_colors != palette_colors
            {
                if let (Some(data), Some(handle)) = (
                    instance.appearance_data.as_deref().or(root_data),
                    instance.mesh.as_ref(),
                ) {
                    if let Some(mut mesh) = meshes.get_mut(handle) {
                        apply_actor_palette(
                            &mut mesh,
                            data,
                            instance.neutral_colors.as_deref(),
                            frame.source.as_ref(),
                            index,
                            bgp,
                            *flash_mode,
                        );
                    }
                }

                instance.palette_key = (bgp, *flash_mode);
                instance.palette_colors = palette_colors;
            }
            instance.palette_key = (bgp, *flash_mode);
            let unlit = vertex_lighting
                || !modeled
                || (bgp != 0xe4 && *flash_mode == BattleFlashMode::Full);
            let flash = formation.map_or(0., |(_, doubles)| doubles.poses[slot].flash)
                * flash_mode.palette_strength();
            let color = Color::srgb(1. + flash, 1. + flash, 1. + flash);
            // Native palette flashes own their exact silhouettes and colors.
            // Disable water texture/BRDF while the source palette or double
            // flash is active, then resume the same visual phase afterward.
            let wave_enabled=wave.is_some() && bgp==0xe4 && flash==0.;
            let glow = wave.as_ref().map_or(LinearRgba::new(flash, flash, flash, 1.),
                |surface| surface.glow(wave_enabled,!unlit,flash,battler.model_palette));
            if materials.get(&instance.material).is_some_and(|material| {
                material.unlit != unlit || material.base_color != color || material.emissive != glow
                    || wave.as_ref().is_some_and(|surface| surface.needs_update(material,wave_enabled,!unlit,wave_uv))
            }) && let Some(mut material) = materials.get_mut(&instance.material) {
                material.unlit = unlit;
                material.base_color = color;
                material.emissive = glow;
                if let Some(surface)=&wave { surface.apply(&mut material,wave_enabled,!unlit,wave_uv); }
            }
            if instance.source_rect != battler.source_rect
                || instance.source_opaque_rect != battler.source_opaque_rect
            {
                instance.projected_registration = None;
                instance.source_rect = battler.source_rect;
                instance.source_opaque_rect = battler.source_opaque_rect;
            }
            if let Ok((mut transform, mut visibility, mut layers)) = actors.get_mut(instance.entity)
            {
                layers.set_if_neq(battle_actor_layers(
                    &frame,
                    index,
                    captures.prewarm_actor(&frame, index) && modeled && !instance.is_articulated(),
                ));
                transform.set_if_neq(posed);
                visibility.set_if_neq(if in_shot {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
    update_names(&mut status.modeled_species, modeled_names.into_iter().flatten());
    update_names(&mut status.source_art_species, source_names.into_iter().flatten());
    for (shadow, mut transform, mut visibility) in &mut contact_shadows {
        if shadow.0 == VisualBattleSide::Enemy
            && capture_bridge.image_active()
            && frame
                .capture
                .as_ref()
                .is_some_and(|capture| capture_bridge::picture_tiles(capture) < 7)
        {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let Some(battler) = frame.actor(shadow.2)
            .filter(|b| b.visible && layout.portrait_subject.is_none_or(|i| i == shadow.2))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let mut position = layout.origin(battler.side.index());
        if let Some((arena, doubles)) = formation {
            position = arena.present(doubles, shadow.2).translation;
        }
        if let Some(source) = &frame.source {
            position += layout.source_displacement(source.battler_offsets[battler.side.index()]);
        }
        let ground_y = if scenery.accepted() {
            layout.origin(battler.side.index()).y + 0.006
        } else {
            0.086
        };
        if shadow.1 == GroundShade::LowBody
            && scene.actor(shadow.2)
                .is_none_or(|actor| actor.low_body_bounds.is_none())
        {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let mut next = *transform;
        next.translation = Vec3::new(position.x, ground_y, position.z);
        if let Some(actor) = scene.actor(shadow.2) {
            if let Some(bounds) = scene
                .species_bounds
                .get(battler.model_id())
                .filter(|_| actor.key.modeled)
            {
                let footprint = if shadow.1 == GroundShade::LowBody {
                    actor
                        .low_body_bounds
                        .expect("visible low-body shadow has a registered footprint")
                } else {
                    actor.contact_bounds.unwrap_or(*bounds)
                };
                let pose = formation.map_or(actor.base_pose, |(arena, doubles)| {
                    arena.present(doubles, shadow.2)
                });
                let extent = (footprint.max - footprint.min) * pose.scale;
                let center = pose
                    .transform_point((footprint.min + footprint.max) * 0.5);
                next.translation.x += center.x - pose.translation.x;
                next.translation.z += center.z - pose.translation.z;
                next.rotation = pose.rotation;
                let (padding, minimum) = if shadow.1 == GroundShade::LowBody {
                    // The mesh's outer radius is 1.25: 0.4 keeps the entire
                    // faint ellipse inside the clipped lower-body footprint.
                    (0.40, 0.0)
                } else if actor.contact_bounds.is_some() {
                    (
                        0.60,
                        (bounds.max.y - bounds.min.y) * pose.scale.y * 0.02,
                    )
                } else {
                    (0.48, 0.0)
                };
                next.scale = Vec3::new(
                    (extent.x * padding).max(minimum),
                    1.0,
                    (extent.z * padding).max(minimum),
                );
            } else {
                next.rotation = Quat::IDENTITY;
                next.scale = Vec3::new(0.38, 1.0, 0.23) * MODEL_SCALE;
                if let Some((_, doubles)) = formation {
                    next.scale *= doubles.poses[shadow.2].scale;
                }
            }
        }
        if shadow.0 == VisualBattleSide::Enemy
            && !capture_bridge.image_active()
            && let Some(capture) = &frame.capture
        {
            let factor = match capture.enemy_picture {
                crystal_render_api::VisualCapturePicture::Full => 1.,
                crystal_render_api::VisualCapturePicture::Tiles(tiles) => {
                    f32::from(tiles.min(7)) / 7.
                }
                crystal_render_api::VisualCapturePicture::Hidden => 0.,
            };
            next.scale.x *= factor;
            next.scale.z *= factor;
        }
        transform.set_if_neq(next);
        visibility.set_if_neq(Visibility::Visible);
    }
    // Only the current move emits a trail. Doubles share the bounded pool
    // with selection, release and impact cues from the retained clip.
    let reduced = reduced.as_deref().is_some_and(|v| v.0);
    let trail = flourish::Trail::from_frame(&frame, &layout, reduced);
    let doubles_fx = formation.map(|(arena, doubles)| arena.effects(doubles, &frame, reduced));
    let mut spill = trail_light::Spill::default();
    for (i, &entity) in scene.particles.iter().enumerate() {
        let Ok((mut transform, mut visibility, mut mesh, mut material)) = effects.get_mut(entity) else {
            continue;
        };
        let effect = trail.as_ref().and_then(|trail| trail.sample(i))
            .or_else(|| doubles_fx.as_ref().and_then(|fx| fx.sample(i)));
        if let Some((pose, color)) = effect {
            spill.include(pose, color, &layout);
            transform.set_if_neq(pose);
            if material.0 != scene.particle_materials[color] {
                mesh.0 = scene.particle_meshes[color].clone();
                material.0 = scene.particle_materials[color].clone();
            }
            visibility.set_if_neq(Visibility::Visible);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    scene.spill = spill;
    for (_, mut visibility) in &mut balls {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

/// Register verified source effects to a stable neutral sculpture. The cached
/// footprint is independent of idle, attack, palette and clipping changes.
fn sync_grass_visibility(
    frame: Res<VisualBattleFrame>,
    layout: Res<BattleSceneLayout>,
    mut scene: ResMut<BattleScene>,
    mut terrain: ResMut<encounter_terrain::EncounterTerrain>,
    transforms: Query<&Transform, With<BattleActor>>,
) {
    if frame.doubles.is_some() {
        return;
    }
    let mut contacts = [None; 2];
    let bodies = std::array::from_fn(|index| {
        if !frame.battlers[index]
            .as_ref()
            .is_some_and(|body| body.visible)
        {
            return None;
        }
        let actor = scene.actors[index].as_ref()?;
        let bounds = actor
            .key
            .modeled
            .then(|| scene.species_bounds.get(&actor.key.species).copied())
            .flatten();
        let actor = scene.actors[index].as_mut()?;
        let pose = *transforms.get(actor.entity).ok()?;
        let (min, max) = if let Some(skin) = &mut actor.skinned {
            skin.visible_bounds()?
        } else if let Some(bounds) = bounds {
            (bounds.min, bounds.max)
        } else {
            let body = BattleBody::source_card(1.0);
            (body.min, body.max)
        };
        let (contact_min, contact_max) = actor
            .contact_bounds
            .or(bounds)
            .map_or((min, max), |bounds| (bounds.min, bounds.max));
        contacts[index] = Some((
            BattleBody::modeled(&actor.key.species, contact_min, contact_max, 1.0),
            pose,
        ));
        Some((BattleBody::modeled(&actor.key.species, min, max, 1.0), pose))
    });
    terrain.set_visible_apertures(layout.camera, bodies, contacts);
}

/// The freestanding native crop leaves the display's actual articulated
/// skins in charge of the final action frustum. This is after skin sampling,
/// before source-object registration and camera propagation, so a fast
/// gesture cannot clip or cause a stale one-frame screen mapping.
fn sync_native_crop_guard(
    frame: Res<VisualBattleFrame>,
    status: Res<BattleViewStatus>,
    mut layout: ResMut<BattleSceneLayout>,
    mut scene: ResMut<BattleScene>,
    actors: Query<&Transform, With<BattleActor>>,
    mut cameras: Query<
        (&mut Transform, &mut Projection),
        (With<BattleCamera>, Without<BattleActor>),
    >,
) {
    if frame.map_id.starts_with("Mn") || !layout.has_native_crop()
        || !status.active || frame.doubles.is_some()
    {
        return;
    }
    let displaced = frame
        .source
        .as_ref()
        .is_some_and(|s| s.battler_offsets.iter().any(|x| *x != Vec2::ZERO));
    let moving = scene.actors.iter().flatten().any(|a| {
        a.skinned
            .as_ref()
            .is_some_and(|s| s.crop_needs_pose_guard())
    });
    if !moving && !displaced {
        return;
    }
    let mut points = Vec::with_capacity(16);
    for i in 0..2 {
        if !frame.battlers[i].as_ref().is_some_and(|b| b.visible) {
            continue;
        }
        let Some(actor) = scene.actors[i].as_mut() else {
            continue;
        };
        let Ok(pose) = actors.get(actor.entity) else {
            continue;
        };
        let Some(skin) = actor.skinned.as_mut() else {
            continue;
        };
        let Some((lo, hi)) = skin.visible_bounds() else {
            continue;
        };
        for i in 0..8 {
            points.push(pose.transform_point(Vec3::new(
                if i & 1 == 0 { lo.x } else { hi.x },
                if i & 2 == 0 { lo.y } else { hi.y },
                if i & 4 == 0 { lo.z } else { hi.z },
            )));
        }
    }
    let fitted = layout.protect_native_crop(&points);
    if fitted.camera != layout.camera {
        for (mut transform, mut projection) in &mut cameras {
            transform.set_if_neq(fitted.camera);
            if let Projection::Perspective(p) = &mut *projection {
                p.far = fitted.far;
            }
        }
        layout.set_if_neq(fitted);
    }
}

fn sync_battle_source_registration(
    layout: Res<BattleSceneLayout>,
    frame: Res<VisualBattleFrame>,
    status: Res<BattleViewStatus>,
    canvas: Res<VisualBattleCanvas>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut scene: ResMut<BattleScene>,
    mut registrations: ResMut<BattleSourceBodyRegistrations>,
) {
    let verified = status.active
        && frame.active
        && !frame.use_source_scene
        && frame.source.as_ref().is_some_and(|source| {
            !source.objects.is_empty()
                && source
                    .objects
                    .iter()
                    .all(|object| object.placement.is_some())
        });
    if !verified {
        registrations.set_if_neq(BattleSourceBodyRegistrations::default());
        return;
    }
    let viewport = windows
        .single()
        .map_or(canvas.physical_size.as_vec2(), |window| {
            Vec2::new(
                window.physical_width() as f32,
                window.physical_height() as f32,
            )
        });
    if !viewport.is_finite() || viewport.min_element() <= 0.0 {
        registrations.set_if_neq(BattleSourceBodyRegistrations::default());
        return;
    }
    let bodies = std::array::from_fn(|index| {
        let battler = frame.battlers[index].as_ref()?;
        if normal_send_out_reveal(&frame, battler)
            && scene.actors[index]
                .as_ref()
                .is_some_and(|actor| !actor.key.modeled)
        {
            let actor = scene.actors[index].as_ref()?;
            // The card's full allocation, not the model's hit anchor or the
            // changing opaque reveal bounds, owns its smoke/OAM registration.
            let half = FALLBACK_CARD_HEIGHT * 0.5;
            let corners = [
                [-half, -half, 0.0],
                [half, -half, 0.0],
                [-half, half, 0.0],
                [half, half, 0.0],
            ];
            let footprint = projected_actor_footprint(&layout, &corners, actor.base_pose, viewport);
            let foot = layout.project_point(
                actor.base_pose.transform_point(Vec3::new(0.0, -half, 0.0)),
                viewport,
            );
            // Body charts are upright similarities so source OAM stays round.
            // A perspective card's top and bottom can have different X centers;
            // its floor contact, not their bounding-box average, owns the chart.
            let half_width = footprint.width() * 0.5;
            return Some(BattleSourceBodyRegistration {
                source: battler.source_rect,
                slot: battler.source_rect,
                view: Rect::new(
                    foot.x - half_width,
                    footprint.min.y,
                    foot.x + half_width,
                    foot.y,
                ),
            });
        }
        let data = scene.actors[index]
            .as_ref()
            .filter(|actor| actor.key.modeled)
            .and_then(|actor| scene.species_meshes.get(&actor.key.species))
            .copied()
            .flatten()?;
        let actor = scene.actors[index].as_mut()?;
        let view = if let Some((_, _, _, bounds)) =
            actor
                .neutral_effect_registration
                .filter(|(size, camera, pose, _)| {
                    *size == viewport && *camera == layout.camera && *pose == actor.base_pose
                }) {
            bounds
        } else {
            let bounds =
                projected_actor_footprint(&layout, &data.positions, actor.base_pose, viewport);
            actor.neutral_effect_registration =
                Some((viewport, layout.camera, actor.base_pose, bounds));
            bounds
        };
        Some(BattleSourceBodyRegistration {
            source: actor.source_opaque_rect,
            slot: actor.source_rect,
            view,
        })
    });
    registrations.set_if_neq(BattleSourceBodyRegistrations {
        bodies,
        viewport,
        camera: layout.camera,
    });
}

/// Register source row identity to the sculpture's projected opaque footprint.
/// The source pixels label rows; they do not scale or squash authored geometry.
/// Camera projection scans immutable vertices once per actor/viewport, then caches.
fn register_battle_row_actors(
    layout: &BattleSceneLayout,
    uniform: &mut BattleCompositeUniform,
    scene: &mut BattleScene,
    viewport: Vec2,
) {
    if uniform.battler_rows.iter().all(|rows| rows.w == 0.0) && uniform.capture_enemy.z == 0.0 {
        return;
    }
    for index in 0..2 {
        let data = scene.actors[index]
            .as_ref()
            .and_then(|actor| scene.species_meshes.get(&actor.key.species))
            .copied()
            .flatten();
        let Some(actor) = scene.actors[index].as_mut() else {
            continue;
        };
        let view_rect = if let Some((_size, _camera, bounds)) = actor
            .projected_registration
            .filter(|(size, camera, _)| *size == viewport && *camera == layout.camera)
        {
            bounds
        } else {
            let fallback = [
                [
                    -FALLBACK_CARD_HEIGHT * 0.5,
                    -FALLBACK_CARD_HEIGHT * 0.5,
                    0.0,
                ],
                [FALLBACK_CARD_HEIGHT * 0.5, -FALLBACK_CARD_HEIGHT * 0.5, 0.0],
                [-FALLBACK_CARD_HEIGHT * 0.5, FALLBACK_CARD_HEIGHT * 0.5, 0.0],
                [FALLBACK_CARD_HEIGHT * 0.5, FALLBACK_CARD_HEIGHT * 0.5, 0.0],
            ];
            let points = data
                .as_ref()
                .map_or(fallback.as_slice(), |data| data.positions.as_slice());
            let bounds = projected_actor_footprint(&layout, points, actor.base_pose, viewport);
            actor.projected_registration = Some((viewport, layout.camera, bounds));
            bounds
        };
        let source_rect = if actor.key.modeled {
            actor.source_opaque_rect
        } else {
            actor.source_rect
        };
        uniform.actor_view_rects[index] = Vec4::new(
            view_rect.min.x,
            view_rect.min.y,
            view_rect.max.x,
            view_rect.max.y,
        );
        uniform.actor_source_rects[index] = Vec4::new(
            source_rect.min.x,
            source_rect.min.y,
            source_rect.max.x,
            source_rect.max.y,
        );
    }
}

fn projected_actor_footprint(
    layout: &BattleSceneLayout,
    points: &[[f32; 3]],
    pose: Transform,
    viewport: Vec2,
) -> Rect {
    let view = layout.camera.to_matrix().inverse();
    let tangent = (BATTLE_CAMERA_FOV * 0.5).tan();
    let aspect = viewport.max(Vec2::ONE).x / viewport.max(Vec2::ONE).y;
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for point in points {
        let point = view.transform_point3(pose.transform_point(Vec3::from_array(*point)));
        let uv = Vec2::new(
            0.5 + point.x / (-point.z * 2.0 * tangent * aspect),
            0.5 - point.y / (-point.z * 2.0 * tangent),
        );
        min = min.min(uv);
        max = max.max(uv);
    }
    Rect::from_corners(min, max)
}

fn battle_has_rows(frame: &VisualBattleFrame) -> bool {
    frame
        .source
        .as_ref()
        .is_some_and(|source| source.battler_rows.iter().any(Option::is_some))
}

fn battle_actor_layers(frame: &VisualBattleFrame, index: usize, prewarm: bool) -> RenderLayers {
    if frame.doubles.is_some() {
        return RenderLayers::layer(BATTLE_LAYER);
    }
    if index == 1
        && frame
            .capture
            .as_ref()
            .is_some_and(|capture| capture.presented)
    {
        // The immutable enemy image is composited once. Its original mesh
        // remains available for restoration and keeps its canonical transform.
        RenderLayers::layer(BATTLE_ROW_LAYERS[index])
    } else if battle_has_rows(frame) {
        RenderLayers::layer(BATTLE_ROW_LAYERS[index])
    } else if prewarm {
        // The arena keeps its ordinary actor during prewarm. Its private row
        // camera sees the same entity, so there is no duplicate mesh/entity.
        RenderLayers::from_layers(&[
            BATTLE_LAYER,
            BATTLE_ROW_LAYERS[index],
            BATTLE_GRASS_MASK_LAYER,
        ])
    } else {
        RenderLayers::from_layers(&[BATTLE_LAYER, BATTLE_GRASS_MASK_LAYER])
    }
}

fn toggle_battle_flash_mode(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    settings: Res<VoxelViewSettings>,
    mut mode: ResMut<BattleFlashMode>,
) {
    if settings.allow_f3_toggle && keys.is_some_and(|keys| keys.just_pressed(KeyCode::F4)) {
        *mode = if *mode == BattleFlashMode::Full {
            BattleFlashMode::Reduced
        } else {
            BattleFlashMode::Full
        };
    }
}

pub(super) fn source_environment_palette(
    source: Option<&VisualBattleSourceFrame>,
    mode: BattleFlashMode,
) -> (f32, f32) {
    let Some(source) = source else {
        return (0.0, 0.0);
    };
    let strength = mode.palette_strength();
    let dark = f32::from(source.bgp & 3) / 3.0 * strength;
    let light = if source.bgp == 0 { strength } else { 0.0 };
    (dark, light)
}

/// Map authored model colors to the source palette's closest shade only while
/// its register is changed. Neutral frames retain every authored mesh color.
fn source_model_color(
    color: [f32; 4],
    bgp: u8,
    palette: &[[f32; 4]; 4],
    mode: BattleFlashMode,
) -> [f32; 4] {
    if bgp == 0xe4 {
        return color;
    }
    let shade = (0..4)
        .min_by(|a, b| {
            let distance = |index: usize| {
                (0..3)
                    .map(|channel| (palette[index][channel] - color[channel]).powi(2))
                    .sum::<f32>()
            };
            distance(*a).total_cmp(&distance(*b))
        })
        .unwrap_or(0);
    let mapped = palette[usize::from((bgp >> (shade * 2)) & 3)];
    let strength = mode.palette_strength();
    [
        color[0] + (mapped[0] - color[0]) * strength,
        color[1] + (mapped[1] - color[1]) * strength,
        color[2] + (mapped[2] - color[2]) * strength,
        color[3],
    ]
}

/// Static diffuse lighting keeps the authored volume legible without running
/// a rough-surface BRDF for every covered pixel on software renderers. The
/// source mesh and its normals remain unchanged, including during LCD waves.
fn vertex_lit_colors(data: &SurfaceMeshData, rotation: Quat) -> Vec<[f32; 4]> {
    diffuse_vertex_colors(data, rotation, [0.18, 0.20, 0.23], 0.72, 0.16)
}

/// A soft studio fill keeps shaded paper faces readable against the actual
/// encounter terrain. Bake only on actor creation; move palettes still replace
/// these neutral colors through the unchanged source-flash path. Arena/ball
/// lighting keeps its established values and hardware PBR is unaffected.
/// The minimum fill retains 60% of the authored color on fully shaded faces;
/// key and bounce light supply volume without raising the highlight exposure.
fn actor_vertex_lit_colors(data: &SurfaceMeshData, rotation: Quat) -> Vec<[f32; 4]> {
    diffuse_vertex_colors(data, rotation, [0.60, 0.61, 0.63], 0.34, 0.12)
}

fn diffuse_vertex_colors(
    data: &SurfaceMeshData,
    rotation: Quat,
    ambient: [f32; 3],
    key_strength: f32,
    fill_strength: f32,
) -> Vec<[f32; 4]> {
    let key = Vec3::new(6.0, 12.0, 8.0).normalize();
    let fill = Vec3::new(-5.0, 7.0, -3.0).normalize();
    data.colors
        .iter()
        .zip(&data.normals)
        .map(|(color, normal)| {
            let normal = rotation * Vec3::from_array(*normal);
            let diffuse = normal.dot(key).max(0.0) * key_strength;
            let fill = normal.dot(fill).max(0.0) * fill_strength;
            [
                color[0] * (ambient[0] + diffuse + fill),
                color[1] * (ambient[1] + diffuse * 0.96 + fill),
                color[2] * (ambient[2] + diffuse * 0.88 + fill),
                color[3],
            ]
        })
        .collect()
}

fn source_lit_color(
    neutral: [f32; 4],
    mapped: [f32; 4],
    bgp: u8,
    mode: BattleFlashMode,
) -> [f32; 4] {
    if bgp == 0xe4 {
        return neutral;
    }
    if mode == BattleFlashMode::Full {
        return [mapped[0], mapped[1], mapped[2], neutral[3]];
    }
    let strength = mode.palette_strength();
    [
        neutral[0] + (mapped[0] - neutral[0]) * strength,
        neutral[1] + (mapped[1] - neutral[1]) * strength,
        neutral[2] + (mapped[2] - neutral[2]) * strength,
        neutral[3],
    ]
}

fn surface_white_colors(neutral: &[[f32; 4]], strength: f32) -> Vec<[f32; 4]> {
    neutral
        .iter()
        .map(|color| {
            [
                color[0] + (1.0 - color[0]) * strength,
                color[1] + (1.0 - color[1]) * strength,
                color[2] + (1.0 - color[2]) * strength,
                color[3],
            ]
        })
        .collect()
}

fn source_object_pose(layout: &BattleSceneLayout, center: Vec2, size: Vec2) -> Transform {
    layout.source_pose(center, size)
}

/// One camera-facing similarity used for original LCD scanlines and source OAM.
fn source_plane_projection(layout: &BattleSceneLayout, viewport: Vec2) -> Mat3 {
    layout.source_projection(viewport)
}

fn project_source_point(projection: Mat3, point: Vec2) -> Vec2 {
    let projected = projection * point.extend(1.0);
    projected.truncate() / projected.z
}

/// Raster coverage of the source OAM's projected corners, in viewport pixels.
/// Texture pixels must use `BattleSourceProjection`'s inverse mapping;
/// stretching a Sprite into this bounding rectangle is not a valid projection.
pub fn battle_source_overlay_rect(
    layout: &BattleSceneLayout,
    center: Vec2,
    size: Vec2,
    viewport: Vec2,
) -> Option<Rect> {
    let projection = crate::BattleSourceProjection::new(layout, viewport)?;
    let bounds = projection.coverage(Rect::from_center_size(center, size))?;
    Some(Rect::from_corners(
        bounds.min * viewport,
        bounds.max * viewport,
    ))
}

fn source_battler_displacement(offset: Vec2) -> Vec3 {
    let forward = (side_position(VisualBattleSide::Enemy)
        - side_position(VisualBattleSide::Player))
    .normalize();
    forward * offset.x * SOURCE_PIXEL_WORLD + Vec3::Y * offset.y * SOURCE_PIXEL_WORLD
}

fn sync_source_objects(
    layout: Res<BattleSceneLayout>,
    scene: Res<BattleScene>,
    frame: Res<VisualBattleFrame>,
    status: Res<BattleViewStatus>,
    mode: Res<BattleFlashMode>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut objects: Query<(
        &BattleSourceObject,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    for (slot, mut transform, mut visibility, material) in &mut objects {
        let object = if let Some((arena, doubles)) = scene.formation.zip(frame.doubles.as_ref()) {
            let Some((object, pose)) = arena.source_object(doubles, slot.0, layout.camera.rotation)
                .filter(|_| status.active)
            else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            transform.set_if_neq(pose);
            visibility.set_if_neq(Visibility::Visible);
            object
        } else {
            // Singles composite native source OAM after the BG target.
            visibility.set_if_neq(Visibility::Hidden);
            let Some(source) = frame.source.as_ref().filter(|_| status.active) else {
                continue;
            };
            let Some(object) = source.objects.iter().find(|object| object.slot == slot.0) else {
                continue;
            };
            transform.set_if_neq(source_object_pose(&layout, object.center, object.size));
            object
        };
        let texture = if *mode == BattleFlashMode::Reduced {
            &object.neutral_texture
        } else {
            &object.texture
        };
        let uv_transform = bevy::math::Affine2::from_scale_angle_translation(
            object.uv_rect.size(),
            0.0,
            object.uv_rect.min,
        );
        if materials.get(&material.0).is_some_and(|material| {
            material.base_color_texture.as_ref() != Some(texture)
                || material.uv_transform != uv_transform
        }) {
            let mut material = materials.get_mut(&material.0).unwrap();
            material.base_color_texture = Some(texture.clone());
            material.uv_transform = uv_transform;
        }
    }
}

/// All added volumes are keyed by the actual presented move ID and existing
/// live source objects. No dialogue parsing, predicted target state or timer.
fn modeled_source_effect_pose(
    layout: &BattleSceneLayout,
    frame: &VisualBattleFrame,
    slot: usize,
) -> Option<(usize, Transform, [f32; 4])> {
    let source = frame.source.as_ref()?;
    let cue = frame
        .cues
        .iter()
        .find(|cue| cue.kind == VisualBattleCueKind::Move)?;
    let direction = (layout.hit_anchors[cue.side.opposite().index()]
        - layout.hit_anchors[cue.side.index()])
    .normalize();
    let ring_rotation = Quat::from_rotation_arc(Vec3::Y, direction);
    let object = source.objects.iter().find(|object| object.slot == slot)?;
    let center = source_object_pose(&layout, object.center, object.size).translation;
    match (cue.move_id.as_ref(), object.object_id.as_ref()) {
        ("PSYCHIC_M", "BATTLE_ANIM_OBJ_WAVE") => {
            let radius = (object.size.max_element() * 0.025).max(0.20);
            Some((
                0,
                Transform::from_translation(center)
                    .with_rotation(ring_rotation)
                    .with_scale(Vec3::splat(radius)),
                [0.73, 0.31, 1.0, 0.82],
            ))
        }
        ("HYPER_BEAM", "BATTLE_ANIM_OBJ_BEAM") => {
            let length =
                object.size.x * layout.hit_anchors[0].distance(layout.hit_anchors[1]) / 84.0;
            let radius = (object.size.y * 0.013).clamp(0.08, 0.24);
            Some((
                1,
                Transform::from_translation(center)
                    .with_rotation(ring_rotation)
                    .with_scale(Vec3::new(radius, length, radius)),
                [1.0, 0.73, 0.12, 0.72],
            ))
        }
        ("HYPER_BEAM", "BATTLE_ANIM_OBJ_BEAM_TIP") => Some((
            2,
            Transform::from_translation(center)
                .with_scale(Vec3::splat(object.size.max_element() * 0.020)),
            [1.0, 0.92, 0.46, 0.78],
        )),
        _ => None,
    }
}

fn sync_modeled_source_effects(
    mut effects: Query<&mut Visibility, With<BattleModeledSourceEffect>>,
) {
    // Exact source OAM supplies the silhouette, palette, position and timing.
    // Companion Psychic/Hyper Beam volumes remain disabled until their source
    // projected shapes and colors are verified; they must not add decoration.
    for mut visibility in &mut effects {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

fn source_wave_ring_mesh() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let point = |i: usize, j: usize| {
        let angle = i as f32 / 40.0 * TAU;
        let tube = j as f32 / 6.0 * TAU;
        Vec3::new(
            angle.cos() * (1.0 + 0.055 * tube.cos()),
            tube.sin() * 0.055,
            angle.sin() * (1.0 + 0.055 * tube.cos()),
        )
    };
    for i in 0..40 {
        for j in 0..6 {
            let [a, b, c, d] = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            triangle(&mut mesh, a, b, c, [1.0; 4]);
            triangle(&mut mesh, a, c, d, [1.0; 4]);
        }
    }
    mesh
}

fn actor_pose(
    battler: &VisualBattleBattler,
    _cues: &[VisualBattleCue],
    _elapsed: f32,
    model: Option<BattleModelBounds>,
    source: Option<&VisualBattleSourceFrame>,
) -> Transform {
    let origin = side_position(battler.side);
    let mut transform = Transform::from_translation(origin);
    if let Some((bounds, scale)) = model.and_then(|bounds| {
        crate::battle_layout::model_scale(
            &battler.species_id,
            battler.pokedex_size_m,
            bounds.min,
            bounds.max,
        )
        .map(|scale| (bounds, scale))
    }) {
        // Preserve authored proportions and the original open three-quarter
        // staging. Source sprite footprints do not squash species geometry.
        let direction = (side_position(battler.side.opposite()) - origin).normalize();
        let camera_direction = (camera_pose().translation - origin) * Vec3::new(1.0, 0.0, 1.0);
        let local_front = crate::battle_layout::authored_forward_yaw(battler.model_id());
        let facing = if local_front != 0. {
            direction
        } else {
            direction.lerp(camera_direction.normalize(), 0.40).normalize()
        };
        transform.rotation = Quat::from_rotation_y(crate::battle_layout::battle_heading_yaw(
            facing.x.atan2(facing.z),local_front));

        transform.scale = Vec3::splat(scale);
        transform.translation.y -= bounds.min.y * scale;
    } else {
        transform.rotation = camera_pose().rotation;
        // Lift along the card's actual up vector, so the camera-facing bottom
        // stays on the platform even with a pitched camera.
        transform.translation += transform.rotation * Vec3::Y * (FALLBACK_CARD_HEIGHT * 0.5);
        transform.scale = Vec3::new(battler.texture_size.x / battler.texture_size.y, 1.0, 1.0);
    }
    if let Some(source) = source {
        transform.translation +=
            source_battler_displacement(source.battler_offsets[battler.side.index()]);
    }
    // Move/HP/faint/switch cues never invent lunges, rolls, recoil or shrink.
    // Source-only clipping and reveal sequences keep their native renderer.
    transform
}
fn element_index(element: &str) -> usize {
    match element {
        "FIRE" => 1,
        "WATER" => 2,
        "GRASS" | "BUG" => 3,
        "ELECTRIC" => 4,
        "ICE" => 5,
        "PSYCHIC" | "GHOST" | "DRAGON" => 6,
        "POISON" => 7,
        "FAIRY" => 8,
        _ => 0,
    }
}
fn element_color(element: &str) -> [f32; 4] {
    match element_index(element) {
        1 => [1.0, 0.32, 0.055, 1.0],
        2 => [0.18, 0.67, 1.0, 1.0],
        3 => [0.47, 0.92, 0.22, 1.0],
        4 => [1.0, 0.88, 0.12, 1.0],
        5 => [0.59, 0.96, 1.0, 1.0],
        6 => [0.95, 0.43, 1.0, 1.0],
        7 => [0.62, 0.24, 0.8, 1.0],
        8 => [1.0, 0.58, 0.76, 1.0],
        _ => [1.0, 0.85, 0.59, 1.0],
    }
}

#[path = "battle_flourish.rs"]
mod flourish;
#[path = "battle_shore.rs"]
mod shore;
#[path = "battle_kettle.rs"]
mod kettle;

fn kettle_arena(frame:&VisualBattleFrame)->bool {
    frame.map_id.as_ref()=="MnDevilsKettle" && frame.environment==VisualBattleEnvironment::Water
}
fn rainy_river_seasonal_bank(frame:&VisualBattleFrame)->bool {
    frame.map_id.as_ref()=="MnRainyRiverIcefields" && matches!(frame.environment,
        VisualBattleEnvironment::Meadow|VisualBattleEnvironment::Ice)
}
#[path = "battle_diorama.rs"]
mod diorama;
#[path = "battle_venues.rs"]
mod venues;
#[path = "battle_ground_material.rs"]
mod ground_material;

#[path = "double_arena.rs"]
mod double_arena;

#[cfg(test)]
fn arena_mesh(environment: VisualBattleEnvironment) -> SurfaceMeshData {
    let (mesh, mut ground) = arena_parts(environment, false);
    append_transformed(&mut ground, &mesh, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
    ground
}

#[cfg(test)]
fn arena_parts(environment: VisualBattleEnvironment, doubles: bool) -> (SurfaceMeshData, SurfaceMeshData) {
    arena_parts_with_cover(environment, doubles, GroundCover::Normal, Default::default())
}
fn arena_parts_with_cover(
    environment: VisualBattleEnvironment,
    doubles: bool,
    cover: GroundCover,
    trees: diorama::Trees,
) -> (SurfaceMeshData, SurfaceMeshData) {
    let p = palette(environment);
    let mut mesh = SurfaceMeshData::default();
    let mut ground = SurfaceMeshData::default();
    if environment == VisualBattleEnvironment::Water {
        diorama::beach(&mut ground, &mut mesh);
        shore::append(&mut mesh, trees);
        return (mesh, ground);
    }
    if environment != VisualBattleEnvironment::Interior {
        diorama::landscape(&mut ground, &mut mesh, environment, p, cover, trees);
        return (mesh, ground);
    }
    if !venues::append(&mut mesh, environment, cover) {
        // Keep a playable datum if the embedded studio asset is unavailable.
        append_cylinder(&mut mesh, Vec3::new(0., -0.02, 0.), 24., 0.09, 96, p.stage);
    }
    for slot in 0..if doubles { 4 } else { 2 } {
        let center = if doubles {
            double_arena::STATIONS[slot]
        } else {
            side_position([VisualBattleSide::Player, VisualBattleSide::Enemy][slot])
        } - Vec3::Y * 0.036;
        append_ring(&mut mesh, center, 1.48, 1.53, p.accent);
        append_ring(&mut mesh, center, 1.56, 1.59, p.edge);
    }
    shore::inlay(&mut mesh, p);
    (mesh, ground)
}
fn append_transformed(
    out: &mut SurfaceMeshData,
    source: &SurfaceMeshData,
    translation: Vec3,
    scale: Vec3,
    rotation: Quat,
) {
    let base = out.positions.len() as u32;
    out.positions.extend(
        source
            .positions
            .iter()
            .map(|p| (translation + rotation * (Vec3::from_array(*p) * scale)).to_array()),
    );
    out.normals.extend(source.normals.iter().map(|n| {
        (rotation * (Vec3::from_array(*n) / scale))
            .normalize()
            .to_array()
    }));
    out.uvs.extend_from_slice(&source.uvs);
    out.colors.extend_from_slice(&source.colors);
    out.indices
        .extend(source.indices.iter().map(|index| base + index));
}
fn triangle(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) {
    let normal = (b - a).cross(c - a).normalize_or_zero();
    if normal == Vec3::ZERO {
        return;
    }
    let base = mesh.positions.len() as u32;
    for p in [a, b, c] {
        mesh.positions.push(p.to_array());
        mesh.normals.push(normal.to_array());
        mesh.uvs.push([0.0, 0.0]);
        mesh.colors.push(color);
    }
    mesh.indices.extend([base, base + 1, base + 2]);
}
fn append_cylinder(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    radius: f32,
    height: f32,
    segments: usize,
    color: [f32; 4],
) {
    for i in 0..segments {
        let a = i as f32 / segments as f32 * TAU;
        let b = (i + 1) as f32 / segments as f32 * TAU;
        let p = center + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius);
        let q = center + Vec3::new(b.cos() * radius, 0.0, b.sin() * radius);
        let top = Vec3::Y * height;
        triangle(mesh, center + top, q + top, p + top, color);
        let side = [color[0] * 0.82, color[1] * 0.82, color[2] * 0.82, color[3]];
        triangle(mesh, p, q + top, q, side);
        triangle(mesh, p, p + top, q + top, side);
    }
}
fn append_cone(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    radius: f32,
    height: f32,
    segments: usize,
    color: [f32; 4],
) {
    for i in 0..segments {
        let a = i as f32 / segments as f32 * TAU;
        let b = (i + 1) as f32 / segments as f32 * TAU;
        triangle(
            mesh,
            center + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius),
            center + Vec3::Y * height,
            center + Vec3::new(b.cos() * radius, 0.0, b.sin() * radius),
            color,
        );
    }
}
fn append_ring(mesh: &mut SurfaceMeshData, center: Vec3, inner: f32, outer: f32, color: [f32; 4]) {
    for i in 0..64 {
        let a = i as f32 / 64.0 * TAU;
        let b = (i + 1) as f32 / 64.0 * TAU;
        let p = Vec3::new(a.cos(), 0.0, a.sin());
        let q = Vec3::new(b.cos(), 0.0, b.sin());
        triangle(
            mesh,
            center + p * inner,
            center + q * outer,
            center + p * outer,
            color,
        );
        triangle(
            mesh,
            center + p * inner,
            center + q * inner,
            center + q * outer,
            color,
        );
    }
}
/// A soft contact core and penumbra, shared by both sides.
/// Grounding follows only presented actor visibility/pose, including fainting.
fn contact_shadow_mesh() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for i in 0..48 {
        let a = i as f32 / 48.0 * TAU;
        let b = (i + 1) as f32 / 48.0 * TAU;
        let a = Vec3::new(a.cos(), 0.0, a.sin());
        let b = Vec3::new(b.cos(), 0.0, b.sin());
        let base = mesh.positions.len() as u32;
        // Keep a visible soft edge beyond the feet. A center-to-zero fan
        // contained inside the body footprint disappears beneath the model,
        // especially against textured ground and the retained blade roots.
        for (point, alpha) in [
            (Vec3::ZERO, 0.40),
            (b * 0.60, 0.22),
            (a * 0.60, 0.22),
            (a * 0.60, 0.22),
            (b * 0.60, 0.22),
            (b * 1.25, 0.0),
            (a * 0.60, 0.22),
            (b * 1.25, 0.0),
            (a * 1.25, 0.0),
        ] {
            mesh.positions.push(point.to_array());
            mesh.normals.push(Vec3::Y.to_array());
            mesh.uvs.push([0.0, 0.0]);
            mesh.colors.push([0.015, 0.022, 0.012, alpha]);
        }
        mesh.indices.extend((0..9).map(|offset| base + offset));
    }
    mesh
}

fn capture_ball_mesh() -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    for row in 0..12 {
        for col in 0..24 {
            let vertex = |r: usize, c: usize| {
                let lat = r as f32 / 12.0 * PI;
                let lon = c as f32 / 24.0 * TAU;
                Vec3::new(lat.sin() * lon.cos(), lat.cos(), lat.sin() * lon.sin()) * 0.19
            };
            let color = if row < 5 {
                [0.82, 0.08, 0.12, 1.0]
            } else if row < 7 {
                [0.10, 0.12, 0.15, 1.0]
            } else {
                [0.94, 0.94, 0.88, 1.0]
            };
            let a = vertex(row, col);
            let b = vertex(row + 1, col);
            let c = vertex(row, col + 1);
            let d = vertex(row + 1, col + 1);
            if row > 0 {
                triangle(&mut mesh, a, c, b, color);
            }
            if row < 11 {
                triangle(&mut mesh, c, d, b, color);
            }
        }
    }
    mesh
}

#[cfg(test)]
pub(super) mod tests {
    #[test]
    fn retained_motion_camera_uses_wide_view_for_whole_source_action() {
        let mut frame=VisualBattleFrame::default();
        assert!(!retained_source_lens_phase(&frame));
        for kind in [VisualBattleCueKind::Move,VisualBattleCueKind::Impact,VisualBattleCueKind::SendOut,VisualBattleCueKind::Withdraw,VisualBattleCueKind::Faint,VisualBattleCueKind::Capture,VisualBattleCueKind::CaptureDeflect,VisualBattleCueKind::SourcePicture] {
            for progress in [0.,0.5,1.] {
                frame.cues=vec![VisualBattleCue{kind,side:VisualBattleSide::Player,move_id:Arc::from("TEST"),element:Arc::from("NORMAL"),progress,damaging:true}];
                assert!(retained_source_lens_phase(&frame),"the wide lens already starts at action zero, not at a later offset");
            }
        }
        frame.cues.clear();
        assert!(!retained_source_lens_phase(&frame));
        frame.trainers[1]=Some(crystal_render_api::VisualBattleTrainer{source_id:Arc::from("mn_local_fisher"),visible:true,release_progress:None});
        assert!(retained_source_lens_phase(&frame));
        frame.trainers[1].as_mut().unwrap().visible=false;
        assert!(!retained_source_lens_phase(&frame));
    }
    use super::*;

    #[test]
    fn faint_keeps_model_entity_and_maps_each_source_drop_to_its_silhouette() {
        let mut app = headless_battle_app();
        app.update();
        let original = app.world().resource::<BattleSceneLayout>().clone();
        let actor = app.world().resource::<BattleScene>().actors[0]
            .as_ref()
            .unwrap()
            .entity;
        for dropped in [8., 16., 24., 40., 56.] {
            {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let mut source = source_test_frame(0xe4);
                source.battler_offsets[0].y = -dropped;
                frame.source = Some(source);
                frame.cues = [
                    VisualBattleCueKind::SourcePicture,
                    VisualBattleCueKind::Faint,
                ]
                .map(|kind| VisualBattleCue {
                    kind,
                    side: VisualBattleSide::Player,
                    move_id: Arc::from("FAINT_MON"),
                    element: Arc::from("NORMAL"),
                    progress: dropped / 56.,
                    damaging: false,
                })
                .to_vec();
            }
            let packet = app.world().resource::<VisualBattleFrame>().clone();
            app.update();
            assert!(app.world().resource::<BattleViewStatus>().active);
            let scene = app.world().resource::<BattleScene>();
            let instance = scene.actors[0].as_ref().unwrap();
            assert_eq!(
                instance.entity, actor,
                "fainting must not swap a model for a sprite"
            );
            assert!(instance.key.modeled);
            let bounds = scene.species_bounds.get("CYNDAQUIL").unwrap();
            let battler = packet.battlers[0].as_ref().unwrap();
            let padding = (battler.source_rect.max.y - battler.source_opaque_rect.max.y).max(0.);
            let height = (bounds.max.y - bounds.min.y) * instance.base_pose.scale.y.abs();
            let expected = instance.base_pose.translation.y
                - (dropped - padding).max(0.) * height
                    / battler.source_opaque_rect.height().max(1.);
            let position = app.world().get::<Transform>(actor).unwrap().translation;
            assert!((position.y - expected).abs() < 0.0001);
            assert_eq!(
                app.world().resource::<BattleSceneLayout>().origins,
                original.origins
            );
            assert_eq!(
                *app.world().resource::<VisualBattleFrame>(),
                packet,
                "rendering cannot advance the source faint clock"
            );
        }
    }

    #[test]
    fn normal_capture_keeps_the_model_camera_and_scene_without_a_pilot_flag() {
        let mut app = headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let enemy = frame.battlers[1].as_mut().expect("enemy");
            enemy.species_id = "RATTATA".into();
            enemy.pokedex_size_m = Some(0.3);
        }
        app.update();
        let entity = app.world().resource::<BattleScene>().actors[1]
            .as_ref()
            .expect("model")
            .entity;
        let camera = app.world().resource::<BattleSceneLayout>().camera;
        for tiles in [7, 5, 3, 0, 3, 5, 7] {
            app.world_mut().resource_mut::<VisualBattleFrame>().capture =
                Some(crystal_render_api::VisualBattleCapture {
                    frame: 80,
                    ball_id: "POKE_BALL".into(),
                    presented: true,
                    enemy_picture: if tiles == 0 {
                        crystal_render_api::VisualCapturePicture::Hidden
                    } else {
                        crystal_render_api::VisualCapturePicture::Tiles(tiles)
                    },
                });
            let presented = app.world().resource::<VisualBattleFrame>().clone();
            app.update();
            assert!(
                app.world().resource::<BattleViewStatus>().active,
                "capture tiles {tiles}"
            );
            assert!(
                app.world()
                    .resource::<BattleViewStatus>()
                    .source_art_species
                    .is_empty()
            );
            let scene = app.world().resource::<BattleScene>();
            let actor = scene.actors[1].as_ref().expect("retained model");
            assert!(actor.key.modeled);
            assert_eq!(actor.entity, entity);
            let actual = app.world().get::<Transform>(entity).expect("model pose");
            assert!(
                actual
                    .scale
                    .abs_diff_eq(actor.base_pose.scale * (f32::from(tiles) / 7.), 0.00001)
            );
            assert_eq!(app.world().resource::<BattleSceneLayout>().camera, camera);
            assert_eq!(*app.world().resource::<VisualBattleFrame>(), presented);
        }
    }

    #[test]
    fn send_out_handoff_fits_once_and_registers_the_grounded_source_bank() {
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            let mut app = headless_battle_app();
            app.world_mut()
                .spawn((Window::default(), bevy::window::PrimaryWindow));
            {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let player = frame.battlers[0].as_mut().unwrap();
                player.texture_size = Vec2::splat(48.0);
                player.source_rect = Rect::new(16.0, 48.0, 64.0, 96.0);
                player.source_opaque_rect = player.source_rect;
                let enemy = frame.battlers[1].as_mut().unwrap();
                enemy.species_id = Arc::from("SPEAROW");
                enemy.pokedex_size_m = Some(0.3048);
            }
            app.update();
            let original = app.world().resource::<BattleSceneLayout>().clone();
            let mut retained_entity = None;
            for tick in 0..=36 {
                {
                    let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                    let reveal = matches!(tick, 4 | 5);
                    let battler = frame.battlers[side.index()].as_mut().unwrap();
                    battler.allow_species_model = tick >= 6;
                    battler.visible = tick >= 4;
                    battler.texture = Handle::Uuid(
                        bevy::asset::uuid::Uuid::from_u128(1000 + tick as u128),
                        std::marker::PhantomData,
                    );
                    battler.source_opaque_rect = if reveal {
                        Rect::from_center_size(battler.source_rect.center(), Vec2::splat(16.0))
                    } else {
                        battler.source_rect
                    };
                    let mut source = source_test_frame(0xe4);
                    source.frame = tick;
                    source.battler_offsets = [Vec2::ZERO; 2];
                    source.objects[0].placement = Some(
                        crystal_render_api::VisualBattleSourcePlacement::BattlerLocal { side },
                    );
                    frame.source = Some(source);
                    frame.cues = if tick < 36 {
                        vec![VisualBattleCue {
                            kind: VisualBattleCueKind::SendOut,
                            side,
                            move_id: Arc::from("SEND_OUT"),
                            element: Arc::from("NORMAL"),
                            progress: tick as f32 / 36.0,
                            damaging: false,
                        }]
                    } else {
                        Vec::new()
                    };
                }
                let presented = app.world().resource::<VisualBattleFrame>().clone();
                app.update();
                assert_eq!(*app.world().resource::<VisualBattleFrame>(), presented);
                assert_eq!(
                    app.world().resource::<BattleScene>().layout_fits,
                    1,
                    "source picture-bank changes must not repeat the establishing search"
                );
                let layout = app.world().resource::<BattleSceneLayout>().clone();
                assert_eq!(layout.origins, original.origins);
                assert_eq!(layout.body_poses, original.body_poses);
                let scene = app.world().resource::<BattleScene>();
                let actor = scene.actors[side.index()].as_ref().unwrap();
                assert!(
                    actor.key.modeled,
                    "send-out tick {tick} must retain the model"
                );
                assert!(
                    app.world()
                        .resource::<BattleViewStatus>()
                        .source_art_species
                        .is_empty()
                );
                let entity = actor.entity;
                if tick > 0 {
                    assert_eq!(entity, retained_entity.expect("initial modeled entity"));
                }
                retained_entity = Some(entity);
            }
            let viewport = {
                let world = app.world_mut();
                let window = world.query::<&Window>().single(world).unwrap();
                Vec2::new(
                    window.physical_width() as f32,
                    window.physical_height() as f32,
                )
            };
            app.world_mut()
                .resource_mut::<BattleUiBounds>()
                .reserve(viewport, 0.27, 0.70);
            app.update();
            assert_eq!(
                app.world().resource::<BattleScene>().layout_fits,
                2,
                "settling a real HUD reservation must legitimately refit the scene"
            );
            app.world_mut()
                .resource_mut::<BattleUiBounds>()
                .reserve(viewport, 0.27, 0.70);
            app.update();
            assert_eq!(
                app.world().resource::<BattleScene>().layout_fits,
                2,
                "unchanged measured HUD bounds must not restart the search"
            );
        }
    }

    #[test]
    fn send_out_layout_hint_does_not_admit_other_source_appearances() {
        let app = headless_battle_app();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        let mut battler = frame.battlers[0].as_ref().unwrap().clone();
        battler.allow_species_model = false;
        battler.texture_size = Vec2::splat(48.0);
        let mut source = source_test_frame(0xe4);
        source.frame = 4;
        frame.source = Some(source);
        assert!(!layout_uses_species_model(&frame, &battler));
        frame.cues.push(VisualBattleCue {
            kind: VisualBattleCueKind::SendOut,
            side: battler.side,
            move_id: Arc::from("SEND_OUT"),
            element: Arc::from("NORMAL"),
            progress: 4.0 / 36.0,
            damaging: false,
        });
        assert!(layout_uses_species_model(&frame, &battler));
        battler.texture_size = Vec2::splat(16.0);
        assert!(
            !layout_uses_species_model(&frame, &battler),
            "Substitute/Minimize keep their source body"
        );
        battler.texture_size = Vec2::splat(48.0);
        frame.source.as_mut().unwrap().frame = 6;
        assert!(!layout_uses_species_model(&frame, &battler));
        frame.source.as_mut().unwrap().frame = 4;
        frame.cues[0].side = battler.side.opposite();
        assert!(!layout_uses_species_model(&frame, &battler));
        frame.cues[0].side = battler.side;
        battler.species_id = Arc::from("UNAUTHORED_SPECIES");
        assert!(modeled_layout_body(&mut BattleScene::default(), &battler).is_none());
    }

    #[test]
    fn foreground_grass_does_not_render_or_resize_an_unused_actor_mask() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<BattleScene>()
            .init_resource::<BattleGrassMask>()
            .add_systems(Update, sync_grass_mask);
        let target = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(battle_target_image(UVec2::ONE));
        {
            let mut mask = app.world_mut().resource_mut::<BattleGrassMask>();
            mask.image = Some(target.clone());
            mask.active = true;
        }
        app.world_mut().resource_mut::<BattleScene>().render_size = UVec2::new(320, 240);
        let main = app
            .world_mut()
            .spawn((Camera::default(), BattleCamera))
            .id();
        let mask = app
            .world_mut()
            .spawn((Camera::default(), BattleGrassMaskCamera))
            .id();
        app.update();
        assert!(
            app.world().get::<Camera>(main).unwrap().is_active,
            "the actual battle camera must keep rendering"
        );
        assert!(!app.world().get::<Camera>(mask).unwrap().is_active);
        assert!(!app.world().resource::<BattleGrassMask>().active);
        let revision = app.world().resource::<BattleGrassMask>().revision;
        let camera_change = app
            .world()
            .entity(mask)
            .get_ref::<Camera>()
            .unwrap()
            .last_changed();
        let image_count = app.world().resource::<Assets<Image>>().len();
        app.world_mut().resource_mut::<BattleScene>().render_size = UVec2::new(1280, 720);
        app.update();
        assert_eq!(app.world().resource::<BattleGrassMask>().revision, revision);
        assert_eq!(
            app.world()
                .entity(mask)
                .get_ref::<Camera>()
                .unwrap()
                .last_changed(),
            camera_change
        );
        assert_eq!(app.world().resource::<Assets<Image>>().len(), image_count);
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&target)
                .unwrap()
                .size(),
            UVec2::ONE,
            "resizing the battle view must not allocate an unused full-resolution target"
        );
        assert!(app.world().get::<Camera>(main).unwrap().is_active);
        for side in 0..2 {
            let layers = battle_actor_layers(&VisualBattleFrame::default(), side, true);
            assert!(layers.intersects(&RenderLayers::layer(BATTLE_LAYER)));
            assert!(layers.intersects(&RenderLayers::layer(BATTLE_ROW_LAYERS[side])));
            assert!(!layers.intersects(&RenderLayers::layer(BATTLE_ROW_LAYERS[1 - side])));
        }
    }

    #[test]
    fn mew_layout_envelope_contains_rendered_hover_without_changing_size() {
        let mut app = headless_battle_app();
        let battler = {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let battler = frame.battlers[0].as_mut().unwrap();
            battler.species_id = Arc::from("MEW");
            battler.pokedex_size_m = Some(0.4064);
            battler.clone()
        };
        let body =
            modeled_layout_body(&mut app.world_mut().resource_mut::<BattleScene>(), &battler)
                .unwrap();
        let rig = crate::species_rig::for_species("MEW").unwrap();
        let (min, max) = body.visual_bounds.unwrap();
        assert_eq!((body.min, body.max), rig.neutral_bounds);
        let (mut pose, mut matrices) = (
            vec![Transform::IDENTITY; rig.joints.len()],
            vec![Mat4::IDENTITY; rig.joints.len()],
        );
        for clip in crate::species_rig::Clip::ALL {
            for step in 0..=16 {
                rig.sample_into(
                    clip,
                    rig.clip(clip).duration * step as f32 / 16.0,
                    crate::species_rig::Playback::Clamp,
                    &mut pose,
                )
                .unwrap();
                crate::species_rig::motion::battle_float(rig, &mut pose);
                rig.skin_matrices_into(&pose, &mut matrices).unwrap();
                for v in 0..rig.neutral.positions.len() {
                    let point = rig.skin_point(v, &matrices);
                    assert!(
                        point.cmpge(min - Vec3::splat(0.00001)).all()
                            && point.cmple(max + Vec3::splat(0.00001)).all(),
                        "rendered Mew leaves fitted envelope: {point:?}, {min:?}..{max:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn pidgeotto_animated_envelope_preserves_neutral_size_ground_and_hit_anchor() {
        let rig = crate::species_rig::for_species("PIDGEOTTO").unwrap();
        let bounds = BattleModelBounds::from_surface(&rig.neutral);
        let scale =
            crate::battle_layout::model_scale("PIDGEOTTO", Some(1.0922), bounds.min, bounds.max)
                .unwrap();
        let neutral = BattleBody::modeled("PIDGEOTTO", bounds.min, bounds.max, scale);
        let mut animated = neutral;
        animated.visual_bounds = Some(rig.animated_bounds);
        for viewport in [Vec2::new(1180.0, 812.0), Vec2::new(600.0, 1000.0)] {
            let before = BattleSceneLayout::for_bodies([Some(neutral), None], viewport);
            let after = BattleSceneLayout::for_bodies([Some(animated), None], viewport);
            let pose = after.body_poses[0].unwrap();
            assert_eq!(pose.scale, before.body_poses[0].unwrap().scale);
            assert_eq!(
                pose.translation.y,
                before.body_poses[0].unwrap().translation.y
            );
            assert_eq!(after.hit_anchors[0].y, before.hit_anchors[0].y);
            let corners = animated
                .corners(Transform::IDENTITY)
                .map(|point| point.to_array());
            let registration = projected_actor_footprint(&after, &corners, pose, viewport);
            let (mut local, mut matrices) = (
                vec![Transform::IDENTITY; rig.joints.len()],
                vec![Mat4::IDENTITY; rig.joints.len()],
            );
            for clip in crate::species_rig::Clip::ALL {
                for frame in 0..=32 {
                    rig.sample_into(
                        clip,
                        rig.clip(clip).duration * frame as f32 / 32.,
                        crate::species_rig::Playback::Clamp,
                        &mut local,
                    )
                    .unwrap();
                    rig.skin_matrices_into(&local, &mut matrices).unwrap();
                    for vertex in 0..rig.neutral.positions.len() {
                        let point = rig.skin_point(vertex, &matrices).to_array();
                        let projected = projected_actor_footprint(&after, &[point], pose, viewport);
                        assert!(
                            registration
                                .min
                                .cmple(projected.min + Vec2::splat(0.00001))
                                .all()
                        );
                        assert!(
                            registration
                                .max
                                .cmpge(projected.max - Vec2::splat(0.00001))
                                .all()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn battle_profile_defaults_only_reduce_known_software_renderers() {
        assert_eq!(
            resolve_battle_profile(false, BattleRenderQuality::Automatic, None),
            (BattleRenderQuality::Native, false)
        );
        assert_eq!(
            resolve_battle_profile(true, BattleRenderQuality::Automatic, None),
            (BattleRenderQuality::Balanced, true)
        );
        assert_eq!(
            resolve_battle_profile(
                false,
                BattleRenderQuality::from_name("unknown"),
                Some("unknown")
            ),
            (BattleRenderQuality::Native, false)
        );
        assert_eq!(
            resolve_battle_profile(
                true,
                BattleRenderQuality::from_name("unknown"),
                Some("unknown")
            ),
            (BattleRenderQuality::Balanced, true)
        );
    }

    #[test]
    fn battle_profile_explicit_quality_and_lighting_override_independently() {
        for software in [false, true] {
            assert_eq!(
                resolve_battle_profile(software, BattleRenderQuality::Native, Some("pbr")),
                (BattleRenderQuality::Native, false)
            );
            assert_eq!(
                resolve_battle_profile(software, BattleRenderQuality::Balanced, Some("vertex")),
                (BattleRenderQuality::Balanced, true)
            );
            assert_eq!(
                resolve_battle_profile(software, BattleRenderQuality::Performance, None),
                (BattleRenderQuality::Performance, software)
            );
        }
        assert_eq!(
            resolve_battle_profile(false, BattleRenderQuality::Automatic, Some("vertex")),
            (BattleRenderQuality::Native, true)
        );
        assert_eq!(
            resolve_battle_profile(true, BattleRenderQuality::Automatic, Some("pbr")),
            (BattleRenderQuality::Balanced, false)
        );
    }
    #[test]
    fn scaled_battle_target_is_bounded_and_preserves_aspect() {
        assert_eq!(
            BattleRenderQuality::Balanced.target_size(UVec2::new(1180, 812)),
            UVec2::new(885, 609)
        );
        for output in [
            UVec2::ZERO,
            UVec2::ONE,
            UVec2::new(6016, 3384),
            UVec2::new(800, 8000),
        ] {
            let size = BattleRenderQuality::Balanced.target_size(output);
            assert!(size.min_element() > 0 && size.max_element() <= 4096);
            if output.min_element() >= 800 {
                let expected = output.x as f32 / output.y as f32;
                assert!((size.x as f32 / size.y as f32 - expected).abs() < 0.002);
            }
        }
    }

    #[test]
    fn battle_composite_image_camera_requires_explicit_hud_ownership() {
        use bevy::camera::CameraProjection;
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<BattleScene>().quality = BattleRenderQuality::Balanced;
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        let mut projection = OrthographicProjection::default_2d();
        projection.update(640.0, 576.0);
        let camera = app
            .world_mut()
            .spawn((
                Camera2d,
                Projection::Orthographic(projection),
                RenderLayers::layer(BATTLE_COMPOSITE_LAYER),
            ))
            .id();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0));
        let assert_composite = |app: &mut App, expected| {
            let world = app.world_mut();
            let visible: Vec<_> = world
                .query_filtered::<&Visibility, With<BattleCompositeSprite>>()
                .iter(world)
                .copied()
                .collect();
            assert_eq!(visible, vec![expected]);
        };
        app.update();
        assert_composite(&mut app, Visibility::Visible);
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                640,
                576,
                TextureFormat::Rgba8UnormSrgb,
                None,
            ));
        app.world_mut()
            .entity_mut(camera)
            .insert(RenderTarget::Image(image.into()));
        app.update();
        assert_composite(&mut app, Visibility::Hidden);
        app.world_mut()
            .entity_mut(camera)
            .insert(BattleCompositeImageCamera);
        app.update();
        assert_composite(&mut app, Visibility::Visible);
        app.world_mut()
            .entity_mut(camera)
            .remove::<BattleCompositeImageCamera>();
        app.update();
        assert_composite(&mut app, Visibility::Hidden);
        app.world_mut()
            .entity_mut(camera)
            .insert(RenderTarget::default());
        app.update();
        assert_composite(&mut app, Visibility::Visible);
    }

    #[test]
    fn battle_target_resize_and_f3_keep_native_hud_and_source_state() {
        use bevy::camera::{CameraProjection, ScalingMode};
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<BattleScene>().quality = BattleRenderQuality::Balanced;
        app.world_mut()
            .resource_mut::<VoxelViewSettings>()
            .allow_f3_toggle = true;
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, crate::toggle_voxel_view);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: bevy::window::WindowResolution::new(1180, 812),
                    ..default()
                },
                bevy::window::PrimaryWindow,
            ))
            .id();
        // Match the production root HUD camera, including its specialized
        // 2D depth range, layer, minimum LCD extent and compositor order.
        let mut hud_camera = Camera::default();
        hud_camera.order = 1;
        hud_camera.clear_color = ClearColorConfig::None;
        let mut hud_projection = OrthographicProjection::default_2d();
        hud_projection.scaling_mode = ScalingMode::AutoMin {
            min_width: 640.0,
            min_height: 576.0,
        };
        hud_projection.update(1180.0, 812.0);
        let camera_id = app
            .world_mut()
            .spawn((
                Camera2d,
                hud_camera,
                Projection::Orthographic(hud_projection),
                RenderLayers::layer(0),
            ))
            .id();
        let hud_transform = Transform::from_xyz(310.0, 210.0, 3.2);
        let hud = app
            .world_mut()
            .spawn(((Sprite::default(), hud_transform), RenderLayers::layer(0)))
            .id();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0));
        let frame = app.world().resource::<VisualBattleFrame>().clone();
        app.update();
        let target = app
            .world()
            .resource::<BattleScene>()
            .render_target
            .clone()
            .unwrap();
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<&Camera, With<bevy::camera::Camera2d>>()
                .iter(world)
                .count(),
            1,
            "the native HUD camera must own the only full-window 2D pass"
        );
        let image_count = app.world().resource::<Assets<Image>>().len();
        assert_eq!(
            app.world().resource::<BattleViewStatus>().render_size,
            UVec2::new(885, 609)
        );
        for (width, height) in [(1600, 900), (812, 1180), (1180, 812)] {
            app.world_mut()
                .get_mut::<Window>(window)
                .unwrap()
                .resolution
                .set(width as f32, height as f32);
            if let Projection::Orthographic(projection) =
                &mut *app.world_mut().get_mut::<Projection>(camera_id).unwrap()
            {
                projection.update(width as f32, height as f32);
            }
            app.world_mut()
                .get_mut::<Transform>(camera_id)
                .unwrap()
                .translation = Vec3::new(4.0, -2.0, 0.0);
            app.update();
            assert_eq!(
                app.world().resource::<BattleScene>().render_target.as_ref(),
                Some(&target)
            );
            assert_eq!(app.world().resource::<Assets<Image>>().len(), image_count);
            let status = app.world().resource::<BattleViewStatus>();
            assert_eq!(status.output_size, UVec2::new(width, height));
            assert_eq!(
                status.render_size,
                BattleRenderQuality::Balanced.target_size(status.output_size)
            );
            let image = app
                .world()
                .resource::<Assets<Image>>()
                .get(&target)
                .unwrap();
            assert_eq!(
                UVec2::new(
                    image.texture_descriptor.size.width,
                    image.texture_descriptor.size.height
                ),
                status.render_size
            );
            assert_eq!(app.world().get::<Transform>(hud), Some(&hud_transform));
            assert_eq!(*app.world().resource::<VisualBattleFrame>(), frame);
            let projection = match app.world().get::<Projection>(camera_id).unwrap() {
                Projection::Orthographic(projection) => projection.clone(),
                _ => unreachable!("HUD camera must retain its orthographic projection"),
            };
            let camera_transform = *app.world().get::<Transform>(camera_id).unwrap();
            let world = app.world_mut();
            let (composite, visibility) = world
                .query_filtered::<(&Transform, &Visibility), With<BattleCompositeSprite>>()
                .single(world)
                .unwrap();
            assert_eq!(*visibility, Visibility::Visible);
            assert!(composite.translation.z < hud_transform.translation.z);
            let clip_from_sprite = projection.get_clip_from_view()
                * camera_transform.to_matrix().inverse()
                * composite.to_matrix();
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let half = Vec2::splat(0.5);
                let clip = clip_from_sprite * Vec4::new(x * half.x, y * half.y, 0.0, 1.0);
                let ndc = clip.truncate() / clip.w;
                assert!(
                    (ndc.x - x).abs() < 0.0001 && (ndc.y - y).abs() < 0.0001,
                    "resize and source screen movement must preserve the full-window arena"
                );
                assert!(
                    ndc.z > 0.0 && ndc.z < 1.0,
                    "composite must remain inside the real camera depth range"
                );
            }
        }
        let composite_layers = RenderLayers::layer(BATTLE_COMPOSITE_LAYER);
        assert!(composite_layers.intersects(&RenderLayers::layer(0)));
        for layer in [
            BATTLE_LAYER,
            crate::HIDDEN_CLASSIC_WORLD_RENDER_LAYER,
            crate::VOXEL_RENDER_LAYER,
        ] {
            assert!(!composite_layers.intersects(&RenderLayers::layer(layer)));
        }
        for expected in [false, true] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::F3);
            app.update();
            assert_eq!(app.world().resource::<BattleViewStatus>().active, expected);
            let world = app.world_mut();
            assert!(
                world
                    .query_filtered::<&Camera, With<BattleCamera>>()
                    .iter(world)
                    .all(|camera| camera.is_active == expected)
            );
            assert!(world.get::<Camera>(camera_id).unwrap().is_active);
            assert!(
                world
                    .query_filtered::<&Visibility, With<BattleCompositeSprite>>()
                    .iter(world)
                    .all(|visibility| (*visibility == Visibility::Visible) == expected)
            );
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::F3);
            keys.clear();
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().active = false;
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&Camera, With<BattleCamera>>()
                .iter(world)
                .all(|camera| !camera.is_active)
        );
        assert_eq!(world.get::<Transform>(hud), Some(&hud_transform));
    }

    #[test]
    fn vertex_background_white_flashes_restore_without_touching_object_palettes() {
        let neutral = vec![[0.15, 0.35, 0.1, 1.0], [0.3, 0.4, 0.2, 0.5]];
        let mut source = source_test_frame(0xe4);
        let objects = source.objects.clone();
        for bgp in [0xe4, 0, 0xe4, 0xff, 0, 0xe4] {
            source.bgp = bgp;
            let (_, full) = source_environment_palette(Some(&source), BattleFlashMode::Full);
            let colors = surface_white_colors(&neutral, full);
            assert_eq!(
                colors,
                if bgp == 0 {
                    vec![[1.0; 4], [1.0, 1.0, 1.0, 0.5]]
                } else {
                    neutral.clone()
                }
            );
            let (_, reduced) = source_environment_palette(Some(&source), BattleFlashMode::Reduced);
            let reduced_colors = surface_white_colors(&neutral, reduced);
            if bgp == 0 {
                assert!(
                    reduced_colors[0][0] > neutral[0][0] && reduced_colors[0][0] < colors[0][0]
                );
            }
            assert_eq!(source.objects, objects);
        }
    }

    #[test]
    fn fallback_palette_frames_reuse_actor_entity_and_material() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let original = {
            let scene = app.world().resource::<BattleScene>();
            let actor = scene.actors[VisualBattleSide::Enemy.index()]
                .as_ref()
                .unwrap();
            (actor.entity, actor.material.clone())
        };
        for image in 100..110 {
            let texture = Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(image),
                std::marker::PhantomData,
            );
            app.world_mut()
                .resource_mut::<VisualBattleFrame>()
                .source
                .as_mut()
                .unwrap()
                .battler_textures[1] = texture.clone();
            app.update();
            let scene = app.world().resource::<BattleScene>();
            let actor = scene.actors[VisualBattleSide::Enemy.index()]
                .as_ref()
                .unwrap();
            assert_eq!((actor.entity, actor.material.clone()), original);
            assert_eq!(
                app.world()
                    .resource::<Assets<StandardMaterial>>()
                    .get(&actor.material)
                    .unwrap()
                    .base_color_texture,
                Some(texture)
            );
        }
    }

    #[test]
    fn source_motion_at_30_and_60_hz_preserves_clock_and_trajectory() {
        let mut endpoints = Vec::new();
        for hz in [30_u16, 60] {
            let mut app = headless_battle_app();
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1.0 / f64::from(hz)),
            ));
            let mut last = None::<Vec3>;
            for sample in 0..=hz {
                let source_frame = sample * (60 / hz);
                let fraction = f32::from(source_frame) / 60.0;
                let mut source = source_test_frame(0xe4);
                source.frame = source_frame;
                source.objects[0].center =
                    // Displayed LCD positions have already removed hardware
                    // OAM (8,16); do not reintroduce it in this trajectory.
                    Vec2::new(40.0 + 84.0 * fraction, 72.0 - 40.0 * fraction);
                app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
                let before = app.world().resource::<VisualBattleFrame>().clone();
                app.update();
                assert_eq!(
                    *app.world().resource::<VisualBattleFrame>(),
                    before,
                    "display updates cannot advance source timing or palette events"
                );
                let world = app.world_mut();
                let position = world
                    .query::<(&BattleSourceObject, &Transform)>()
                    .iter(world)
                    .find(|(slot, _)| slot.0 == 0)
                    .unwrap()
                    .1
                    .translation;
                let anchors = world.resource::<BattleSceneLayout>().hit_anchors;
                let expected = anchors[0].lerp(anchors[1], fraction);
                assert!(position.distance(expected) < 0.0001);
                if let Some(last) = last {
                    let maximum_step = anchors[0].distance(anchors[1]) / f32::from(hz);
                    assert!(position.distance(last) <= maximum_step + 0.0001);
                }
                last = Some(position);
            }
            // A repeated presentation sample must hold its source position;
            // adding a display frame never fabricates another source tick.
            let before = app.world().resource::<VisualBattleFrame>().clone();
            app.update();
            assert_eq!(*app.world().resource::<VisualBattleFrame>(), before);
            endpoints.push(last.unwrap());
        }
        assert_eq!(endpoints[0], endpoints[1]);
    }

    #[test]
    fn vertex_lighting_preserves_geometry_and_full_source_palette_flashes() {
        let data = SurfaceMeshData {
            positions: vec![[0.0, 0.0, 0.0]; 2],
            normals: vec![[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]],
            colors: vec![[0.8, 0.4, 0.2, 0.7]; 2],
            ..default()
        };
        let lit = vertex_lit_colors(&data, Quat::IDENTITY);
        assert!(lit[0][0] > lit[1][0]);
        assert_eq!(lit[0][3], 0.7);
        assert_eq!(data.positions, vec![[0.0, 0.0, 0.0]; 2]);
        let mapped = [1.0, 1.0, 1.0, 0.7];
        assert_eq!(
            source_lit_color(lit[0], mapped, 0xe4, BattleFlashMode::Full),
            lit[0]
        );
        assert_eq!(
            source_lit_color(lit[0], mapped, 0, BattleFlashMode::Full),
            mapped
        );
        let reduced = source_lit_color(lit[0], mapped, 0, BattleFlashMode::Reduced);
        assert!(reduced[0] > lit[0][0] && reduced[0] < mapped[0]);
        assert_eq!(reduced[3], 0.7);
    }

    #[test]
    fn actor_fill_reveals_shaded_faces_without_flattening_paper_planes() {
        let data = SurfaceMeshData {
            positions: vec![[0.0, 0.0, 0.0]; 6],
            normals: [Vec3::Y, -Vec3::Y, Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
                .map(|normal| normal.to_array())
                .to_vec(),
            colors: vec![[0.8, 0.4, 0.2, 0.7]; 6],
            ..default()
        };
        let original = data.clone();
        for rotation in [Quat::IDENTITY, Quat::from_rotation_y(PI)] {
            let previous = vertex_lit_colors(&data, rotation);
            let filled = actor_vertex_lit_colors(&data, rotation);
            for (before, after) in previous.iter().zip(&filled) {
                assert_eq!(after[3], before[3]);
                assert!(after[..3].iter().all(|value| value.is_finite()));
                assert!(
                    after[0] > before[0],
                    "both opposed actors gain readable fill"
                );
            }
            let top_gain = filled[0][0] / previous[0][0];
            let underside_gain = filled[1][0] / previous[1][0];
            assert!(underside_gain > top_gain, "lift shade more than highlights");
            assert!(top_gain < 1.15, "do not overexpose the lit paper planes");
            assert!(
                filled[0][0] > filled[1][0] * 1.5,
                "retain directional volume"
            );
            for color in &filled {
                assert!(
                    color[0] >= 0.8 * 0.60,
                    "shaded actor faces retain visible source color"
                );
            }
        }
        assert_eq!(data, original, "lighting never changes authored mesh data");
    }

    #[test]
    fn actor_fill_keeps_black_ink_and_exact_full_source_flashes() {
        let data = SurfaceMeshData {
            positions: vec![[0.0, 0.0, 0.0]; 2],
            normals: vec![[0.0, 1.0, 0.0]; 2],
            colors: vec![[0.0, 0.0, 0.0, 0.7], [0.8, 0.4, 0.2, 0.7]],
            ..default()
        };
        let lit = actor_vertex_lit_colors(&data, Quat::IDENTITY);
        assert_eq!(lit[0], [0.0, 0.0, 0.0, 0.7]);
        for mapped in [[0.0, 0.0, 0.0, 0.7], [1.0, 1.0, 1.0, 0.7]] {
            assert_eq!(
                source_lit_color(lit[1], mapped, 0x00, BattleFlashMode::Full),
                mapped
            );
            assert_eq!(
                source_lit_color(lit[1], mapped, 0xe4, BattleFlashMode::Full),
                lit[1]
            );
            let reduced = source_lit_color(lit[1], mapped, 0x00, BattleFlashMode::Reduced);
            for channel in 0..3 {
                assert!(reduced[channel] > lit[1][channel].min(mapped[channel]));
                assert!(reduced[channel] < lit[1][channel].max(mapped[channel]));
            }
            assert_eq!(reduced[3], 0.7);
        }
    }

    #[test]
    fn stable_battle_frames_do_not_modify_material_assets() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        app.update();
        let changed = app
            .world()
            .get_resource_ref::<Assets<StandardMaterial>>()
            .unwrap()
            .last_changed();
        app.update();
        assert_eq!(
            app.world()
                .get_resource_ref::<Assets<StandardMaterial>>()
                .unwrap()
                .last_changed(),
            changed,
            "steady source frames must retain prepared material assets"
        );
    }

    #[test]
    fn move_cues_do_not_invent_battler_recoil() {
        let battler = VisualBattleBattler {
            side: VisualBattleSide::Enemy,
            species_id: Arc::from("RATTATA"),
            unown_form: None,
            pokedex_size_m: Some(1.0),
            party_index: Some(0),
            texture: Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(1),
                std::marker::PhantomData,
            ),
            texture_size: Vec2::splat(56.0),
            source_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            source_opaque_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            visible: true,
            allow_species_model: true,
            shiny: false,
            model_palette: None,
        };
        let cue = VisualBattleCue {
            kind: VisualBattleCueKind::Move,
            side: VisualBattleSide::Player,
            move_id: Arc::from("TACKLE"),
            element: Arc::from("NORMAL"),
            progress: 0.5,
            damaging: true,
        };
        assert_eq!(
            actor_pose(&battler, &[cue], 0.0, None, None).translation,
            side_position(battler.side)
                + camera_pose().rotation * Vec3::Y * (FALLBACK_CARD_HEIGHT * 0.5)
        );
    }
    #[test]
    fn hp_loss_cues_never_manufacture_particles_or_capture_choreography() {
        let mut app = headless_battle_app();
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .cues
            .push(VisualBattleCue {
                kind: VisualBattleCueKind::Impact,
                side: VisualBattleSide::Enemy,
                move_id: Arc::from("VISIBLE_HP_LOSS"),
                element: Arc::from("NORMAL"),
                progress: 0.5,
                damaging: true,
            });
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&Visibility, Or<(With<BattleParticle>, With<BattleBall>)>>()
                .iter(world)
                .all(|v| *v == Visibility::Hidden)
        );
    }
    #[test]
    fn move_particles_do_not_invent_a_hit() {
        let cue = VisualBattleCue {
            kind: VisualBattleCueKind::Move,
            side: VisualBattleSide::Player,
            move_id: Arc::from("TACKLE"),
            element: Arc::from("NORMAL"),
            progress: 0.5,
            damaging: true,
        };
        assert!(flourish::tests::sample(cue).is_none());
    }
    #[test]
    fn fairy_cues_use_the_registered_rose_material() {
        assert_eq!(element_index("FAIRY"), 8);
        assert_ne!(element_color("FAIRY"), element_color("NORMAL"));
        let cue = VisualBattleCue {
            kind: VisualBattleCueKind::Move,
            side: VisualBattleSide::Player,
            move_id: Arc::from("FAIRY_WIND"),
            element: Arc::from("FAIRY"),
            progress: 0.5,
            damaging: true,
        };
        assert_eq!(flourish::tests::sample(cue).map(|pose| pose.1), Some(8));
    }
    #[test]
    fn faint_and_switch_poses_never_produce_invalid_transforms() {
        let battler = VisualBattleBattler {
            side: VisualBattleSide::Player,
            species_id: Arc::from("CHIKORITA"),
            unown_form: None,
            pokedex_size_m: Some(1.0),
            party_index: Some(3),
            texture: Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(1),
                std::marker::PhantomData,
            ),
            texture_size: Vec2::splat(56.0),
            source_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            source_opaque_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            visible: true,
            allow_species_model: true,
            shiny: false,
            model_palette: None,
        };
        for kind in [
            VisualBattleCueKind::Faint,
            VisualBattleCueKind::SendOut,
            VisualBattleCueKind::Withdraw,
        ] {
            for progress in [0.0, 0.5, 1.0] {
                let cue = VisualBattleCue {
                    kind,
                    side: battler.side,
                    move_id: Arc::from(""),
                    element: Arc::from(""),
                    progress,
                    damaging: false,
                };
                let pose = actor_pose(&battler, &[cue], 0.2, None, None);
                assert!(pose.translation.is_finite());
                assert!(pose.scale.min_element() > 0.0);
            }
        }
    }
    #[test]
    fn rainy_river_same_species_arena_keeps_the_actual_ice_surface_and_other_biomes() {
        use VisualBattleEnvironment::{Ice,Meadow,Water};
        let mut frame=VisualBattleFrame {map_id:"MnRainyRiverIcefields".into(),environment:Meadow,..default()};
        assert!(rainy_river_seasonal_bank(&frame));
        frame.environment=Ice;
        assert!(rainy_river_seasonal_bank(&frame));
        frame.environment=Water;
        assert!(!rainy_river_seasonal_bank(&frame));
        for map in ["MnVoyageursIceB1F","MnStillrootGrove","IcePath1F"] {
            frame.map_id=map.into();frame.environment=Ice;
            assert!(!rainy_river_seasonal_bank(&frame));
        }
        let (bank, ground) = arena_parts_with_cover(Ice, false, GroundCover::RiverBank, Default::default());
        let (other, other_ground) = arena_parts_with_cover(Ice, false, GroundCover::Normal, Default::default());
        assert_eq!(ground,other_ground,"seasonal tree continuity may not alter the frozen floor");
        assert_ne!(bank.positions,other.positions,"permanent ice scenery remains distinct");
        assert!(bank.positions.iter().all(|v|Vec3::from_array(*v).is_finite()));
        assert!(bank.positions.iter().filter(|v|v[1]>1.2).count()>1000);
    }

    #[test]
    fn outdoor_battle_arenas_include_dimensional_regional_scenery() {
        for environment in [VisualBattleEnvironment::Meadow, VisualBattleEnvironment::Forest, VisualBattleEnvironment::Ice] {
            let arena=arena_mesh(environment);
            let raised = arena.positions.iter().filter(|p|p[1]>1.2).count();
            assert!(raised>1000,"native tree crowns and trunks must fill the distant landscape");
            assert!(arena.colors.iter().filter(|c|c[0]!=c[1]).count()>5000);
            // More than a ring at an identical datum: preserve the open actor
            // stage while rolling the distant framing habitat.
            assert!(arena.positions.iter().any(|p|p[1]>2.0));
        }
    }

    #[test]
    fn regional_outdoor_stage_separates_world_uv_floor_from_scenery() {
        for environment in [
            VisualBattleEnvironment::Meadow,
            VisualBattleEnvironment::Forest,
            VisualBattleEnvironment::Water,
            VisualBattleEnvironment::Ice,
            VisualBattleEnvironment::Cave,
        ] {
            let (scenery,ground)=arena_parts(environment,false);
            assert!(ground.positions.len()>1000 && !scenery.indices.is_empty());
            assert!(ground.uvs.iter().any(|uv|uv[0].abs()>1.));
            assert_eq!(ground.positions.len(),ground.uvs.len());
        }
        let (_,ground)=arena_parts(VisualBattleEnvironment::Interior,false);
        assert!(ground.positions.is_empty());
    }

    #[test]
    fn every_authored_arena_has_finite_grounded_geometry() {
        for environment in [
            VisualBattleEnvironment::Meadow,
            VisualBattleEnvironment::Forest,
            VisualBattleEnvironment::Cave,
            VisualBattleEnvironment::Water,
            VisualBattleEnvironment::Interior,
            VisualBattleEnvironment::Ice,
        ] {
            let mesh = arena_mesh(environment);
            assert!(mesh.positions.len() > 1000);
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| (*i as usize) < mesh.positions.len())
            );
        }
    }

    #[test]
    fn capture_ball_is_original_volume_with_outward_normals() {
        let mesh = capture_ball_mesh();
        assert!(mesh.indices.len() > 500);
        for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
            assert!(Vec3::from_array(*p).dot(Vec3::from_array(*n)) > 0.0);
        }
    }

    pub(crate) fn headless_battle_app() -> App {
        headless_battle_app_with_asset_setup(false)
    }

    pub(super) fn headless_battle_app_with_asset_plugin() -> App {
        headless_battle_app_with_asset_setup(true)
    }

    fn headless_battle_app_with_asset_setup(use_asset_plugin: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        if use_asset_plugin {
            use bevy::asset::{AssetApp, AssetPlugin};
            app.add_plugins(AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<Image>()
                .init_asset::<StandardMaterial>()
                .init_asset::<Shader>();
        } else {
            app.init_resource::<Assets<Mesh>>()
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<StandardMaterial>>();
        }
        app.insert_resource(VoxelViewSettings {
                enabled: true,
                ..Default::default()
            })
            // Mirror the rendering plugins' camera requirements in this headless app.
            .register_required_components::<Camera, bevy::render::view::Msaa>()
            .register_required_components::<Camera3d, bevy::render::view::ColorGrading>()
            .register_required_components::<Camera3d, bevy::camera::Exposure>()
            .register_required_components_with::<Camera3d, bevy::core_pipeline::tonemapping::DebandDither>(|| {
                bevy::core_pipeline::tonemapping::DebandDither::Enabled
            })
            .register_required_components_with::<Camera3d, bevy::render::camera::CameraRenderGraph>(|| {
                bevy::render::camera::CameraRenderGraph::new(bevy::core_pipeline::schedule::Core3d)
            })
            .register_required_components::<Camera3d, bevy::core_pipeline::tonemapping::Tonemapping>()
            .register_required_components::<Camera3d, bevy::light::cluster::Clusters>()
            .add_plugins(BattleViewPlugin);
        let battler = |side, species: &str| VisualBattleBattler {
            side,
            species_id: Arc::from(species),
            unown_form: None,
            pokedex_size_m: Some(if species == "CYNDAQUIL" { 0.508 } else { 1.0 }),
            party_index: Some(side.index()),
            texture: Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(20 + side.index() as u128),
                std::marker::PhantomData,
            ),
            texture_size: Vec2::splat(56.0),
            source_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            source_opaque_rect: Rect::new(96.0, 0.0, 152.0, 56.0),
            visible: true,
            allow_species_model: true,
            shiny: false,
            model_palette: None,
        };
        app.world_mut()
            .resource_mut::<BattleScene>()
            .isolated_renderer_test = true;
        app.insert_resource(VisualBattleFrame {
            active: true,
            map_id: Arc::from("Route29"),
            battlers: [
                Some(battler(VisualBattleSide::Player, "CYNDAQUIL")),
                Some(battler(VisualBattleSide::Enemy, "UNAUTHORED_SPECIES")),
            ],
            ..Default::default()
        });
        app
    }

    #[test]
    fn preparing_scene_warms_the_hidden_target_without_claiming_presentation() {
        let mut app = headless_battle_app();
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .preparing = true;
        app.update();
        let status = app.world().resource::<BattleViewStatus>();
        assert!(status.prepared);
        assert!(!status.active);
        assert_eq!(status.active_frames, 0);
        assert!(
            app.world()
                .resource::<BattleScene>()
                .actors
                .iter()
                .all(Option::is_some)
        );
        let mut sprites = app
            .world_mut()
            .query_filtered::<&Visibility, With<BattleCompositeSprite>>();
        assert!(
            sprites
                .iter(app.world())
                .all(|visible| *visible == Visibility::Hidden)
        );
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .preparing = false;
        app.update();
        assert!(app.world().resource::<BattleViewStatus>().active);
    }

    #[test]
    fn pending_models_hold_entry_and_only_the_hidden_camera_parks() {
        let mut app = headless_battle_app();
        app.world_mut().spawn((
            Window {
                resolution: (800, 600).into(),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        {
            let mut packet = app.world_mut().resource_mut::<VisualBattleFrame>();
            packet.preparing = true;
            packet.models_pending = true;
        }
        app.update();
        let status = app.world().resource::<BattleViewStatus>();
        assert!(status.preparation_pending && !status.prepared);
        let mut camera = app.world_mut().query_filtered::<&Camera, With<BattleCamera>>();
        assert!(!camera.single(app.world()).unwrap().is_active);

        app.world_mut().resource_mut::<VisualBattleFrame>().models_pending = false;
        app.update();
        assert!(camera.single(app.world()).unwrap().is_active);
        for _ in 0..5 {
            app.update();
        }
        let status = app.world().resource::<BattleViewStatus>();
        assert!(status.prepared && !status.active);
        assert!(!camera.single(app.world()).unwrap().is_active);

        app.world_mut().resource_mut::<VisualBattleFrame>().preparing = false;
        app.update();
        assert!(app.world().resource::<BattleViewStatus>().active);
        assert!(camera.single(app.world()).unwrap().is_active);
    }

    #[test]
    fn verified_effect_registration_caches_neutral_geometry_and_resets_with_the_scene() {
        let mut app = headless_battle_app();
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: (800, 600).into(),
                    ..default()
                },
                bevy::window::PrimaryWindow,
            ))
            .id();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let player = frame.battlers[0].as_mut().unwrap();
            player.source_rect = Rect::new(16.0, 48.0, 64.0, 96.0);
            player.source_opaque_rect = Rect::new(18.0, 52.0, 64.0, 96.0);
            let enemy = frame.battlers[1].as_mut().unwrap();
            enemy.species_id = Arc::from("SPEAROW");
            enemy.pokedex_size_m = Some(0.3048);
            enemy.source_opaque_rect = Rect::new(108.0, 18.0, 144.0, 53.0);
            let mut source = source_test_frame(0xe4);
            source.battler_offsets = [Vec2::ZERO; 2];
            source.objects[0].placement = Some(
                crystal_render_api::VisualBattleSourcePlacement::BattlerLocal {
                    side: VisualBattleSide::Enemy,
                },
            );
            frame.source = Some(source);
        }
        app.update();
        let registration = app
            .world()
            .resource::<BattleSourceBodyRegistrations>()
            .clone();
        assert!(registration.bodies.iter().all(Option::is_some));
        assert_eq!(registration.viewport, Vec2::new(800.0, 600.0));
        let cached = |app: &App| {
            app.world()
                .resource::<BattleScene>()
                .actors
                .each_ref()
                .map(|actor| actor.as_ref().unwrap().neutral_effect_registration)
        };
        let initial_cache = cached(&app);
        assert!(initial_cache.iter().all(Option::is_some));
        let counts = |app: &App| {
            (
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<Image>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len(),
            )
        };
        let initial_assets = counts(&app);
        for tick in 1..24 {
            let before = {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let source = frame.source.as_mut().unwrap();
                source.frame = tick;
                source.objects[0].center.x += 1.0;
                source.battler_bgps = if tick % 2 == 0 { [0xe4; 2] } else { [0x1b; 2] };
                frame.clone()
            };
            app.update();
            assert_eq!(app.world().resource::<VisualBattleFrame>(), &before);
            assert_eq!(
                app.world().resource::<BattleSourceBodyRegistrations>(),
                &registration
            );
            assert_eq!(cached(&app), initial_cache);
            assert_eq!(counts(&app), initial_assets);
        }
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(1000.0, 700.0);
        app.update();
        let resized = app.world().resource::<BattleSourceBodyRegistrations>();
        assert_eq!(resized.viewport, Vec2::new(1000.0, 700.0));
        assert_ne!(resized, &registration);
        assert!(resized.bodies.iter().all(Option::is_some));
        assert_eq!(counts(&app), initial_assets);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        assert_eq!(
            app.world().resource::<BattleSourceBodyRegistrations>(),
            &BattleSourceBodyRegistrations::default()
        );
    }

    #[test]
    fn northstar_holds_the_shot_through_picture_and_hud_changes() {
        let mut app = headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.map_id = "MnWinona".into();
            for (slot, (species, size)) in frame.battlers.iter_mut()
                .zip([("PINIT", 0.254), ("KETTLURK", 2.1336)])
            {
                let battler = slot.as_mut().expect("battle partner");
                battler.species_id = species.into();
                battler.pokedex_size_m = Some(size);
            }
        }
        app.update();
        let camera = app.world().resource::<BattleSceneLayout>().camera;
        let fits = app.world().resource::<BattleScene>().layout_fits;
        for visible in [false, true] {
            {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let actor = frame.battlers[0].as_mut().expect("active partner");
                actor.visible = visible;
                actor.allow_species_model = visible;
                frame.source = visible.then(|| source_test_frame(0xe4));
            }
            let world = app.world_mut();
            let window = world.query::<&Window>().single(world).expect("window");
            let size = Vec2::new(window.physical_width() as f32, window.physical_height() as f32);
            world.resource_mut::<BattleUiBounds>().reserve(size, 0.27, 0.69);
            app.update();
            assert_eq!(app.world().resource::<BattleSceneLayout>().camera, camera);
            assert_eq!(app.world().resource::<BattleScene>().layout_fits, fits);
        }
    }

    #[test]
    fn unchanged_source_frame_holds_camera_and_idle_actor_poses() {
        let mut app = headless_battle_app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 30.0),
        ));
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let poses = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<(Entity, &Transform), Or<(With<BattleCamera>, With<BattleActor>)>>()
                .iter(world)
                .map(|(entity, pose)| (entity, *pose))
                .collect::<Vec<_>>()
        };
        let before = poses(&mut app);
        let source = app.world().resource::<VisualBattleFrame>().clone();
        for _ in 0..90 {
            app.update();
        }
        assert_eq!(
            poses(&mut app),
            before,
            "wall time cannot invent idle or camera movement"
        );
        assert_eq!(*app.world().resource::<VisualBattleFrame>(), source);
    }

    #[test]
    fn battle_distance_fog_is_absent_in_all_environments() {
        let mut app = headless_battle_app();
        for map in ["Route29", "Route26", "IlexForest", "MnWinona", "MnRainyRiverIcefields"] {
            app.world_mut().resource_mut::<VisualBattleFrame>().map_id = map.into();
            app.update();
            assert!(app.world().resource::<BattleViewStatus>().active);
            let world = app.world_mut();
            let (camera,fog) = world
                .query_filtered::<(&Camera,Option<&DistanceFog>), With<BattleCamera>>()
                .single(world)
                .unwrap();
            assert!(fog.is_none(), "{map} must keep its actual scenery clear");
            assert!(matches!(camera.clear_color,ClearColorConfig::Custom(_)));
        }
    }

    #[test]
    fn battle_scene_switches_modes_restores_world_and_bounds_entity_counts() {
        let mut app = headless_battle_app();
        app.update();
        assert!(app.world().resource::<BattleViewStatus>().active);
        assert_eq!(
            app.world().resource::<BattleViewStatus>().modeled_species,
            ["CYNDAQUIL"]
        );
        assert_eq!(
            app.world()
                .resource::<BattleViewStatus>()
                .source_art_species,
            ["UNAUTHORED_SPECIES"]
        );
        let count = app.world().entities().len();
        let mesh_count = app.world().resource::<Assets<Mesh>>().len();
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(
            app.world().entities().len(),
            count,
            "idle must reuse the scene and bounded particle pool"
        );
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), mesh_count);
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        assert!(!app.world().resource::<BattleViewStatus>().active);
        {
            let world = app.world_mut();
            assert!(
                !world
                    .query_filtered::<&Camera, With<BattleCamera>>()
                    .single(world)
                    .unwrap()
                    .is_active
            );
            assert!(
                world
                    .query_filtered::<&Visibility, With<BattleActor>>()
                    .iter(world)
                    .all(|v| *v == Visibility::Hidden)
            );
        }
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
        app.update();
        assert!(app.world().resource::<BattleViewStatus>().active);
        *app.world_mut().resource_mut::<VisualBattleFrame>() = VisualBattleFrame::default();
        app.update();
        assert!(!app.world().resource::<BattleViewStatus>().active);
        let world = app.world_mut();
        assert!(
            !world
                .query_filtered::<&Camera, With<BattleCamera>>()
                .single(world)
                .unwrap()
                .is_active
        );
    }

    pub(super) fn source_test_frame(bgp: u8) -> VisualBattleSourceFrame {
        VisualBattleSourceFrame {
            frame: 17,
            bgp,
            battler_bgps: [bgp; 2],
            battler_palettes: [[
                [1.0, 1.0, 1.0, 1.0],
                [0.7, 0.7, 0.7, 1.0],
                [0.3, 0.3, 0.3, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ]; 2],
            battler_textures: [
                Handle::Uuid(
                    bevy::asset::uuid::Uuid::from_u128(50),
                    std::marker::PhantomData,
                ),
                Handle::Uuid(
                    bevy::asset::uuid::Uuid::from_u128(51),
                    std::marker::PhantomData,
                ),
            ],
            battler_offsets: [Vec2::new(4.0, 0.0), Vec2::ZERO],
            screen_offset: Vec2::ZERO,
            line_x_offsets: None,
            line_y_offsets: None,
            battler_rows: [None; 2],
            objects: vec![crystal_render_api::VisualBattleSourceObject {
                slot: 0,
                object_id: Arc::from("PRESENTED_SOURCE_OBJECT"),
                texture: Handle::Uuid(
                    bevy::asset::uuid::Uuid::from_u128(60),
                    std::marker::PhantomData,
                ),
                neutral_texture: Handle::Uuid(
                    bevy::asset::uuid::Uuid::from_u128(61),
                    std::marker::PhantomData,
                ),
                center: Vec2::new(92.0, 68.0),
                size: Vec2::splat(16.0),
                uv_rect: Rect::from_corners(Vec2::ZERO, Vec2::ONE),
                placement: None,
            }],
        }
    }

    #[test]
    fn source_palette_full_and_reduced_preserve_timing_and_limit_contrast() {
        let source = source_test_frame(0x1b);
        let dark = [0.0, 0.0, 0.0, 1.0];
        let palette = &source.battler_palettes[0];
        assert_eq!(
            source_model_color(dark, 0x1b, palette, BattleFlashMode::Full),
            [1.0; 4]
        );
        let reduced = source_model_color(dark, 0x1b, palette, BattleFlashMode::Reduced);
        assert_eq!(reduced, [0.12, 0.12, 0.12, 1.0]);
        assert_eq!(
            source_model_color(dark, 0xe4, palette, BattleFlashMode::Full),
            dark
        );
        assert_eq!(
            source_environment_palette(Some(&source), BattleFlashMode::Full),
            (1.0, 0.0)
        );
        assert_eq!(
            source_environment_palette(Some(&source), BattleFlashMode::Reduced),
            (0.12, 0.0)
        );
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        let before = app.world().resource::<VisualBattleFrame>().clone();
        app.update();
        let source_pose = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<(&BattleSourceObject, &Transform)>()
                .iter(world)
                .find(|(slot, _)| slot.0 == 0)
                .unwrap()
                .1
                .to_owned()
        };
        let full = source_pose(&mut app);
        app.world_mut().insert_resource(BattleFlashMode::Reduced);
        app.update();
        let reduced = source_pose(&mut app);
        assert_eq!(full.translation, reduced.translation);
        assert_eq!(full.scale, reduced.scale);
        assert_eq!(
            *app.world().resource::<VisualBattleFrame>(),
            before,
            "flash intensity cannot rewrite the source frame, cue phase, HP or command data"
        );
        let world = app.world_mut();
        let material = world
            .query::<(&BattleSourceObject, &MeshMaterial3d<StandardMaterial>)>()
            .iter(world)
            .find(|(slot, _)| slot.0 == 0)
            .unwrap()
            .1
            .clone();
        assert_eq!(
            world
                .resource::<Assets<StandardMaterial>>()
                .get(&material)
                .unwrap()
                .base_color_texture,
            Some(Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(61),
                std::marker::PhantomData
            )),
            "reduced mode retains OAM/frame but suppresses object palette cycling"
        );
    }

    #[test]
    fn psychic_and_beam_volumes_require_current_source_objects() {
        let layout = BattleSceneLayout::default();
        let mut frame = VisualBattleFrame {
            source: Some(source_test_frame(0xe4)),
            cues: vec![VisualBattleCue {
                kind: VisualBattleCueKind::Move,
                side: VisualBattleSide::Player,
                move_id: Arc::from("PSYCHIC_M"),
                element: Arc::from("PSYCHIC"),
                progress: 0.3,
                damaging: true,
            }],
            ..Default::default()
        };
        assert!(modeled_source_effect_pose(&layout, &frame, 0).is_none());
        frame.source.as_mut().unwrap().objects[0].object_id = Arc::from("BATTLE_ANIM_OBJ_WAVE");
        let ring = modeled_source_effect_pose(&layout, &frame, 0).unwrap();
        assert_eq!(ring.0, 0);
        assert!(ring.1.translation.is_finite());
        assert!(modeled_source_effect_pose(&layout, &frame, 1).is_none());
        assert!(modeled_source_effect_pose(&layout, &frame, 10).is_none());
        frame.source.as_mut().unwrap().line_x_offsets = Some([5; 0x5f]);
        assert!(modeled_source_effect_pose(&layout, &frame, 10).is_none());
        frame.cues[0].move_id = Arc::from("HYPER_BEAM");
        assert!(modeled_source_effect_pose(&layout, &frame, 0).is_none());
        assert!(modeled_source_effect_pose(&layout, &frame, 10).is_none());
        frame.source.as_mut().unwrap().objects[0].object_id = Arc::from("BATTLE_ANIM_OBJ_BEAM");
        let beam = modeled_source_effect_pose(&layout, &frame, 0).unwrap();
        assert_eq!(beam.0, 1);
        assert_eq!(beam.1.translation, ring.1.translation);
        frame.source.as_mut().unwrap().objects.clear();
        assert!(modeled_source_effect_pose(&layout, &frame, 0).is_none());
        frame.source = None;
        assert!((0..13).all(|slot| modeled_source_effect_pose(&layout, &frame, slot).is_none()));
    }

    #[test]
    fn modeled_source_effects_restore_on_interruption_and_reduce_only_intensity() {
        let mut app = headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.source = Some(source_test_frame(0xe4));
            frame.source.as_mut().unwrap().objects[0].object_id = Arc::from("BATTLE_ANIM_OBJ_WAVE");
            frame.source.as_mut().unwrap().line_x_offsets = Some([5; 0x5f]);
            frame.cues.push(VisualBattleCue {
                kind: VisualBattleCueKind::Move,
                side: VisualBattleSide::Player,
                move_id: Arc::from("PSYCHIC_M"),
                element: Arc::from("PSYCHIC"),
                progress: 0.3,
                damaging: true,
            });
        }
        app.update();
        let poses = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query::<(&BattleModeledSourceEffect, &Transform, &Visibility)>();
            query
                .iter(app.world())
                .map(|(slot, pose, visibility)| (slot.0, *pose, *visibility))
                .collect::<Vec<_>>()
        };
        let full = poses(&mut app);
        assert_eq!(
            full.iter()
                .filter(|(_, _, visibility)| *visibility == Visibility::Visible)
                .count(),
            0,
            "native OAM stays outside the background row sampler"
        );
        app.world_mut().insert_resource(BattleFlashMode::Reduced);
        app.update();
        assert_eq!(poses(&mut app), full);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        assert!(
            poses(&mut app)
                .iter()
                .all(|(_, _, visibility)| *visibility == Visibility::Hidden)
        );
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK, the verified Northstar actor bank"]
    fn kettlurk_flow_updates_only_its_live_material_and_yields_to_native_palette() {
        // A cold renderer-only fixture has no game client publishing the
        // active regional species bank. Mount the exact verified source
        // first, like the native battle client; never seed global slots
        // with synthetic portrait art or rely on another test warming it.
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .expect("verified Northstar pack required for this native material receipt");
        let pack = crystal_assets::read_verified_compiled_game_pack(path)
            .expect("verified Northstar Kettlurk source pack");
        assert!(crate::regional_species::prepare_regional_species("KETTLURK", |key|
            pack.runtime_files().get(key).cloned()), "complete native Kettlurk bank");
        let rig = crate::species_rig::for_species("KETTLURK").expect("actual native Guardian skin");
        assert_eq!(rig.species.name(), "kettlurk");
        let digits = pack.data().pokedex_entries["KETTLURK"].height_digits;
        assert!(digits > 0 && digits % 100 < 12);
        let height = f32::from(digits / 100 * 12 + digits % 100) * 0.0254;
        let bytes = pack.runtime_files().get("gfx/pokemon/kettlurk/normal.gbcpal")
            .expect("original normal four-ink bank");
        assert_eq!(bytes.len(),8);
        let palette = std::array::from_fn(|i| {
            let word = u16::from_le_bytes([bytes[2*i], bytes[2*i+1]]);
            [0,5,10].map(|shift| {
                let v=((word >> shift)&31) as u8;
                (v<<3)|(v>>2)
            })
        });
        let mut app=headless_battle_app();
        {
            let mut frame=app.world_mut().resource_mut::<VisualBattleFrame>();
            let player=frame.battlers[0].as_mut().unwrap();
            player.species_id=Arc::from("KETTLURK");
            player.pokedex_size_m=Some(height);
            player.model_palette=Some(crystal_render_api::VisualPokemonModelPalette {
                normal: palette, appearance: palette,
            });
            frame.battlers[1].as_mut().unwrap().species_id=Arc::from("CYNDAQUIL");
        }
        app.update();
        let native_modeled=|app:&App| {
            let status=app.world().resource::<BattleViewStatus>();
            assert!(status.modeled_species.iter().any(|name|name=="KETTLURK"));
            assert!(!status.source_art_species.iter().any(|name|name=="KETTLURK"));
        };
        native_modeled(&app);
        let (handle,mesh,other)={
            let s=app.world().resource::<BattleScene>();
            let k=s.actors[0].as_ref().expect("actual Kettlurk actor");
            assert!(k.skinned.is_some());
            (k.material.clone(),k.mesh.clone().unwrap(),s.actors[1].as_ref().unwrap().material.clone())
        };
        let material=|app:&App,h:&Handle<StandardMaterial>| app.world().resource::<Assets<StandardMaterial>>().get(h).unwrap().clone();
        let first=material(&app,&handle);
        assert!(first.base_color_texture.is_some());
        if !first.unlit { assert!(first.emissive_texture.is_some() && first.metallic_roughness_texture.is_some()); }
        assert!(material(&app,&other).base_color_texture.is_none());
        let image_count=app.world().resource::<Assets<Image>>().len();
        app.world_mut().resource_mut::<BattleScene>().elapsed=0.79;
        app.update();
        native_modeled(&app);
        let next=material(&app,&handle);
        assert_ne!(first.uv_transform,next.uv_transform);
        assert_eq!(first.base_color_texture,next.base_color_texture);
        assert_eq!(app.world().resource::<BattleScene>().actors[0].as_ref().unwrap().mesh.as_ref(),Some(&mesh));
        assert_eq!(app.world().resource::<Assets<Image>>().len(),image_count);
        // Full native palette animation temporarily owns the actor. Source
        // canvas colors are not multiplied by the flowing water material.
        app.world_mut().resource_mut::<VisualBattleFrame>().source=Some(source_test_frame(0x1b));
        app.update();
        native_modeled(&app);
        let flash=material(&app,&handle);
        assert!(flash.base_color_texture.is_none() && flash.emissive_texture.is_none() && flash.metallic_roughness_texture.is_none());
        app.world_mut().resource_mut::<VisualBattleFrame>().source=Some(source_test_frame(0xe4));
        app.world_mut().insert_resource(crate::ReducedMotion(true));
        app.update();
        native_modeled(&app);
        let paused=material(&app,&handle);
        assert!(paused.base_color_texture.is_some());
        assert_eq!(paused.uv_transform,bevy::math::Affine2::IDENTITY);
        assert!(material(&app,&other).base_color_texture.is_none());
        assert_eq!(app.world().resource::<BattleScene>().actors[0].as_ref().unwrap().mesh.as_ref(),Some(&mesh));
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK, the verified Northstar actor bank"]
    fn kettlurk_reciprocal_live_actor_roots_face_each_other_without_source_card_substitution() {
        let pack=crystal_assets::read_verified_compiled_game_pack(
            std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("verified native pack")).unwrap();
        for id in ["KETTLURK","MOTHOSAIC"] {
            assert!(crate::regional_species::prepare_regional_species(id,|key|
                pack.runtime_files().get(key).cloned()));
        }
        let rig=crate::species_rig::for_species("KETTLURK").unwrap();
        let eyes=rig.anatomy.iter().filter(|p|p.name.contains("/tiny pointed spectral gaze-"))
            .map(|p| p.vertices.clone().map(|i|Vec3::from_array(rig.neutral.positions[i]))
                .sum::<Vec3>()/p.vertices.len() as f32).collect::<Vec<_>>();
        assert_eq!(eyes.len(),2);
        let eye_line=eyes[1]-eyes[0];
        let gaze=Vec3::new(-eye_line.z,0.,eye_line.x).normalize();
        for pair in [["KETTLURK","MOTHOSAIC"],["MOTHOSAIC","KETTLURK"]] {
            let mut app=headless_battle_app();
            {
                let mut frame=app.world_mut().resource_mut::<VisualBattleFrame>();
                frame.source=None;
                for (i,id) in pair.into_iter().enumerate(){
                    let b=frame.battlers[i].as_mut().unwrap();
                    b.species_id=Arc::from(id);
                    let digits=pack.data().pokedex_entries[id].height_digits;
                    b.pokedex_size_m=Some(f32::from(digits/100*12+digits%100)*0.0254);
                    let key=format!("gfx/pokemon/{}/normal.gbcpal",id.to_ascii_lowercase());
                    let bytes=&pack.runtime_files()[&key];
                    assert_eq!(bytes.len(),8);
                    let palette=std::array::from_fn(|j|{
                        let word=u16::from_le_bytes([bytes[2*j],bytes[2*j+1]]);
                        [0,5,10].map(|shift|{let v=((word>>shift)&31) as u8;(v<<3)|(v>>2)})
                    });
                    b.model_palette=Some(crystal_render_api::VisualPokemonModelPalette{normal:palette,appearance:palette});
                    assert_eq!(b.model_id(),id);
                }
            }
            // The current production plugin allocates the 3D stage on demand.
            // Start classic, confirm no hidden scene was created, then enter
            // the modeled view using the real settings and production systems.
            app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
            app.update();
            assert!(app.world().resource::<BattleScene>().render_target.is_none());
            app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
            app.update();
            assert!(app.world().resource::<BattleScene>().render_target.is_some());

            let check = |world: &World| {
                let status=world.resource::<BattleViewStatus>();
                let scene=world.resource::<BattleScene>();
                let layout=world.resource::<BattleSceneLayout>();
                let axis=((layout.origins[1]-layout.origins[0])*Vec3::new(1.,0.,1.)).normalize();
                let floor = world.resource::<Assets<crate::VoxelMaterial>>()
                    .get(&scene.surface_material).expect("current native battle terrain material");
                assert_eq!(floor.extension.light, crate::SurfaceLight::BattleScenery);
                std::array::from_fn::<_, 2, _>(|i| {
                    assert!(status.modeled_species.iter().any(|id|id==pair[i]));
                    assert!(!status.source_art_species.iter().any(|id|id==pair[i]));
                    let actor=scene.actors[i].as_ref().unwrap();
                    assert!(actor.skinned.is_some());
                    let pose=*world.get::<Transform>(actor.entity).unwrap();
                    let facing=if pair[i]=="KETTLURK" {gaze} else {Vec3::Z};
                    assert!((pose.rotation*facing).dot(axis*if i==0{1.}else{-1.})>0.995);
                    assert_eq!(pose.rotation,actor.base_pose.rotation);
                    assert_eq!(pose.scale,actor.base_pose.scale);
                    (actor.entity, actor.base_pose.rotation, actor.base_pose.scale)
                })
            };
            let initial = check(app.world());
            let k = if pair[0]=="KETTLURK" {0} else {1};
            let side = if k == 0 {VisualBattleSide::Player} else {VisualBattleSide::Enemy};
            // This is a headless renderer packet probe, not a game battle.
            // The native controller's real Bubblebeam is captured separately.
            // Retained root and model identity must survive the action camera
            // phases and return instead of snapping back to canonical +Z.
            for (kind, progress) in [
                (Some(VisualBattleCueKind::Move), 0.),
                (Some(VisualBattleCueKind::Move), 0.5),
                (Some(VisualBattleCueKind::Impact), 0.85),
                (None, 1.),
            ] {
                let cues = kind.map(|kind| VisualBattleCue {
                    kind, side, move_id: "BUBBLEBEAM".into(),
                    element: "WATER".into(), progress, damaging: true,
                }).into_iter().collect();
                app.world_mut().resource_mut::<VisualBattleFrame>().cues = cues;
                app.update();
                assert_eq!(check(app.world()), initial);
            }
            // Also cover the real no-layout fallback used on the first
            // scene frame, with the exact prepared compact rig bounds.
            let world = app.world();
            let battler = world.resource::<VisualBattleFrame>().battlers[k].as_ref().unwrap();
            let bounds = BattleModelBounds {min: rig.neutral_bounds.0, max: rig.neutral_bounds.1};
            let pose = actor_pose(battler,&[],0.,Some(bounds),None);
            let toward=(side_position(side.opposite())-side_position(side)).normalize();
            assert!((pose.rotation*gaze).dot(toward)>0.995);
        }
    }

    #[test]
    fn source_effect_pools_stay_hidden_through_toggle_and_interruption() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0x1b));
        app.update();
        let counts = (
            app.world().entities().len(),
            app.world().resource::<Assets<Mesh>>().len(),
            app.world().resource::<Assets<StandardMaterial>>().len(),
        );
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(
            (
                app.world().entities().len(),
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len()
            ),
            counts
        );
        let visible_count = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Visibility, With<BattleSourceObject>>()
                .iter(world)
                .filter(|visibility| **visibility == Visibility::Visible)
                .count()
        };
        assert_eq!(visible_count(&mut app), 0);
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        assert_eq!(
            visible_count(&mut app),
            0,
            "classic must not double-render source objects"
        );
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
        app.update();
        assert_eq!(visible_count(&mut app), 0);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        assert_eq!(visible_count(&mut app), 0);
        assert_eq!(
            app.world().resource::<BattleScene>().actors[0]
                .as_ref()
                .unwrap()
                .palette_key
                .0,
            0xe4
        );
        *app.world_mut().resource_mut::<VisualBattleFrame>() = VisualBattleFrame::default();
        app.update();
        assert_eq!(
            visible_count(&mut app),
            0,
            "capture/Dex/world interruptions retire all source effects"
        );
    }

    #[test]
    fn northstar_impact_keeps_the_arena_and_trainers_stationary() {
        let mut source = source_test_frame(0xe4);
        source.screen_offset = Vec2::new(3., -4.);
        source.line_x_offsets = Some([5; 95]);
        let frame = VisualBattleFrame {
            map_id: "MnWinona".into(),
            source: Some(source),
            ..Default::default()
        };
        let uniform = battle_composite_uniform(
            &BattleSceneLayout::default(),
            &frame,
            BattleFlashMode::Full,
            Vec2::new(1280., 720.),
        );
        assert_eq!(uniform.screen_offset, Vec4::ZERO);
    }

    #[test]
    fn source_scroll_uniform_preserves_rows_axes_palette_and_intensity() {
        let layout = BattleSceneLayout::default();
        let mut frame = VisualBattleFrame {
            source: Some(source_test_frame(0xe4)),
            ..Default::default()
        };
        let source = frame.source.as_mut().unwrap();
        source.line_x_offsets = Some([5; 95]);
        source.line_y_offsets = Some([-2; 95]);
        source.screen_offset = Vec2::new(3.0, -4.0);
        let normal = battle_composite_uniform(
            &layout,
            &frame,
            BattleFlashMode::Full,
            Vec2::new(1180.0, 812.0),
        );
        assert!(
            normal.rows[..95]
                .iter()
                .all(|row| row.x == 5.0 && row.y == -2.0)
        );
        assert_eq!(
            normal.rows[95],
            Vec4::ZERO,
            "LCD rows 95 onward cannot inherit row scroll"
        );
        assert_eq!(normal.screen_offset, Vec4::new(3.0, 4.0, 1.0, 0.0));
        assert_eq!(
            normal.background,
            rgb(palette(frame.environment).sky).to_linear().to_vec4()
        );
        frame.source.as_mut().unwrap().bgp = 0xff;
        let full = battle_composite_uniform(
            &layout,
            &frame,
            BattleFlashMode::Full,
            Vec2::new(1180.0, 812.0),
        );
        let reduced = battle_composite_uniform(
            &layout,
            &frame,
            BattleFlashMode::Reduced,
            Vec2::new(1180.0, 812.0),
        );
        assert_eq!(full.rows, normal.rows);
        assert_eq!(reduced.rows, normal.rows);
        assert_eq!(full.background, Vec4::new(0.0, 0.0, 0.0, 1.0));
        assert!(reduced.background.x > 0.0 && reduced.background.x < 1.0);
        assert_eq!(
            battle_composite_uniform(
                &layout,
                &VisualBattleFrame::default(),
                BattleFlashMode::Full,
                Vec2::new(1180.0, 812.0)
            ),
            BattleCompositeUniform::default()
        );
    }

    #[test]
    fn scanline_sampler_keeps_models_and_retains_native_oam_outside_target() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let source = app.world().resource::<VisualBattleFrame>().clone();
        let actor = app.world().resource::<BattleScene>().actors[0]
            .as_ref()
            .unwrap()
            .entity;
        let transform = *app.world().get::<Transform>(actor).unwrap();
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .source
            .as_mut()
            .unwrap()
            .line_y_offsets = Some([2; 95]);
        app.update();
        assert!(app.world().resource::<BattleViewStatus>().active);
        assert_eq!(
            app.world().get::<Transform>(actor),
            Some(&transform),
            "sampling must not bend model geometry"
        );
        assert_eq!(
            app.world().get::<Visibility>(actor),
            Some(&Visibility::Visible)
        );
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&Visibility, With<BattleSourceObject>>()
                .iter(world)
                .all(|v| *v == Visibility::Hidden)
        );
        assert_eq!(
            world
                .query_filtered::<&Camera, With<BattleCamera>>()
                .iter(world)
                .count(),
            1
        );
        assert_eq!(
            world
                .resource::<VisualBattleFrame>()
                .source
                .as_ref()
                .unwrap()
                .frame,
            source.source.as_ref().unwrap().frame
        );
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .source
            .as_mut()
            .unwrap()
            .line_y_offsets = None;
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<&Visibility, With<BattleSourceObject>>()
                .iter(world)
                .filter(|v| **v == Visibility::Visible)
                .count(),
            0
        );
    }

    #[test]
    fn stable_composite_reuses_material_and_resets_sampler_after_interruptions() {
        let mut app = headless_battle_app();
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.world_mut()
            .resource_mut::<VisualBattleFrame>()
            .source
            .as_mut()
            .unwrap()
            .line_x_offsets = Some([4; 95]);
        app.update();
        app.update();
        let changes = app
            .world()
            .get_resource_ref::<Assets<BattleCompositeMaterial>>()
            .unwrap()
            .last_changed();
        app.update();
        assert_eq!(
            app.world()
                .get_resource_ref::<Assets<BattleCompositeMaterial>>()
                .unwrap()
                .last_changed(),
            changes
        );
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        let materials = app.world().resource::<Assets<BattleCompositeMaterial>>();
        assert_eq!(materials.len(), 1);
        assert_eq!(
            materials.iter().next().unwrap().1.source,
            BattleCompositeUniform::default()
        );
    }

    #[test]
    fn changing_frontpic_footprints_reuse_cached_species_bounds() {
        let mut app = headless_battle_app();
        app.update();
        let cached = app.world().resource::<BattleScene>().species_bounds.clone();
        let actor = app.world().resource::<BattleScene>().actors[0]
            .as_ref()
            .unwrap()
            .entity;
        let mesh_count = app.world().resource::<Assets<Mesh>>().len();
        for width in [40.0, 42.0, 38.0, 40.0] {
            app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0]
                .as_mut()
                .unwrap()
                .source_opaque_rect = Rect::new(20.0, 52.0, 20.0 + width, 96.0);
            app.update();
            let scene = app.world().resource::<BattleScene>();
            assert_eq!(scene.species_bounds, cached);
            assert_eq!(scene.actors[0].as_ref().unwrap().entity, actor);
            assert_eq!(app.world().resource::<Assets<Mesh>>().len(), mesh_count);
        }
    }

    #[test]
    fn offscreen_source_effects_stay_hidden_while_source_metadata_remains() {
        let mut app = headless_battle_app();
        for (move_id, object_id) in [
            ("PSYCHIC_M", "BATTLE_ANIM_OBJ_WAVE"),
            ("HYPER_BEAM", "BATTLE_ANIM_OBJ_BEAM"),
            ("HYPER_BEAM", "BATTLE_ANIM_OBJ_BEAM_TIP"),
        ] {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.source = Some(source_test_frame(0xe4));
            frame.source.as_mut().unwrap().objects[0].object_id = Arc::from(object_id);
            frame.cues = vec![VisualBattleCue {
                kind: VisualBattleCueKind::Move,
                side: VisualBattleSide::Player,
                move_id: Arc::from(move_id),
                element: Arc::from("NORMAL"),
                progress: 0.5,
                damaging: true,
            }];
            let source = frame.source.clone();
            drop(frame);
            app.update();
            let world = app.world_mut();
            assert!(
                world
                    .query_filtered::<&Visibility, With<BattleModeledSourceEffect>>()
                    .iter(world)
                    .all(|v| *v == Visibility::Hidden)
            );
            assert_eq!(
                world
                    .query_filtered::<&Visibility, With<BattleSourceObject>>()
                    .iter(world)
                    .filter(|v| **v == Visibility::Visible)
                    .count(),
                0
            );
            assert_eq!(world.resource::<VisualBattleFrame>().source, source);
        }
    }

    #[test]
    fn native_oam_metadata_stays_cached_without_entering_scrolled_bg_target() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let count = app.world().resource::<Assets<StandardMaterial>>().len();
        for (offset, crop) in [
            (Vec2::new(3.0, -2.0), Rect::new(0.25, 0.0, 1.0, 0.75)),
            (Vec2::ZERO, Rect::new(0.0, 0.5, 0.75, 1.0)),
            (Vec2::new(-3.0, 2.0), Rect::new(0.0, 0.0, 1.0, 1.0)),
        ] {
            app.world_mut()
                .resource_mut::<VisualBattleFrame>()
                .source
                .as_mut()
                .unwrap()
                .screen_offset = offset;
            app.world_mut()
                .resource_mut::<VisualBattleFrame>()
                .source
                .as_mut()
                .unwrap()
                .objects[0]
                .uv_rect = crop;
            app.update();
            let world = app.world_mut();
            assert!(
                world
                    .query_filtered::<&Visibility, With<BattleSourceObject>>()
                    .iter(world)
                    .all(|visibility| *visibility == Visibility::Hidden)
            );
            let material = world
                .query::<(&BattleSourceObject, &MeshMaterial3d<StandardMaterial>)>()
                .iter(world)
                .find(|(slot, _)| slot.0 == 0)
                .map(|(_, material)| material.clone())
                .unwrap();
            let material = world
                .resource::<Assets<StandardMaterial>>()
                .get(&material)
                .unwrap();
            assert_eq!(
                material.base_color_texture,
                Some(Handle::Uuid(
                    bevy::asset::uuid::Uuid::from_u128(60),
                    std::marker::PhantomData
                ))
            );
            assert_eq!(material.uv_transform.transform_point2(Vec2::ZERO), crop.min);
            assert_eq!(material.uv_transform.transform_point2(Vec2::ONE), crop.max);
            assert_eq!(world.resource::<Assets<StandardMaterial>>().len(), count);
        }
    }

    #[test]
    fn projected_source_rows_match_oam_across_aspects_scroll_signs_and_modes() {
        let layout = BattleSceneLayout::default();
        for viewport in [
            Vec2::new(1180.0, 812.0),
            Vec2::new(1600.0, 900.0),
            Vec2::new(812.0, 1180.0),
        ] {
            let projection = source_plane_projection(&layout, viewport);
            let inverse = projection.inverse();
            for center in [
                Vec2::new(48.0, 88.0),
                Vec2::new(96.0, 72.0),
                Vec2::new(132.0, 48.0),
            ] {
                let uv = project_source_point(projection, center);
                assert!(
                    (project_source_point(inverse, uv) - center)
                        .abs()
                        .max_element()
                        < 0.002
                );
                let oam = battle_source_overlay_rect(&layout, center, Vec2::splat(16.0), viewport)
                    .unwrap();
                assert!(uv.cmpge(oam.min / viewport).all() && uv.cmple(oam.max / viewport).all());
                let source_rect = Rect::from_center_size(center, Vec2::splat(16.0));
                for corner in [
                    source_rect.min,
                    source_rect.max,
                    Vec2::new(source_rect.min.x, source_rect.max.y),
                    Vec2::new(source_rect.max.x, source_rect.min.y),
                ] {
                    let point = project_source_point(projection, corner) * viewport;
                    assert!(
                        point.cmpge(oam.min - Vec2::splat(0.001)).all()
                            && point.cmple(oam.max + Vec2::splat(0.001)).all()
                    );
                }
                for offset in [
                    Vec2::new(5.0, 0.0),
                    Vec2::new(-5.0, 0.0),
                    Vec2::new(0.0, 3.0),
                    Vec2::new(0.0, -3.0),
                    Vec2::ZERO,
                ] {
                    let sampled = project_source_point(
                        projection,
                        project_source_point(inverse, uv) + offset,
                    );
                    assert!(
                        (project_source_point(inverse, sampled) - center - offset)
                            .abs()
                            .max_element()
                            < 0.002
                    );
                }
            }
            let mut frame = VisualBattleFrame {
                source: Some(source_test_frame(0xe4)),
                ..default()
            };
            let original = frame.clone();
            let neutral =
                battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport);
            assert_eq!(
                neutral.screen_offset.z, 0.0,
                "zero register offsets bypass the sampler"
            );
            for value in [-3, 0, 3] {
                frame.source.as_mut().unwrap().line_y_offsets = Some([value; 95]);
                let full =
                    battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport);
                let reduced =
                    battle_composite_uniform(&layout, &frame, BattleFlashMode::Reduced, viewport);
                assert_eq!(full.rows, reduced.rows);
                assert_eq!(full.source_to_view, reduced.source_to_view);
                assert_eq!(full.view_to_source, reduced.view_to_source);
                assert_eq!(full.screen_offset.z, if value == 0 { 0.0 } else { 1.0 });
            }
            frame.source.as_mut().unwrap().line_y_offsets = None;
            assert_eq!(
                frame, original,
                "projection never advances or rewrites the source frame"
            );
            assert_eq!(
                battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport),
                neutral
            );
        }
    }

    #[test]
    fn source_objects_map_continuously_between_immersive_battlers() {
        let layout = BattleSceneLayout::default();
        // The bridge has removed the hardware OAM origin (8,16) once.
        // These are displayed LCD anchors, not raw hardware coordinates.
        let start = Vec2::new(40.0, 72.0);
        let end = Vec2::new(124.0, 32.0);
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let size = Vec2::new(16.0, 24.0);
            let pose = source_object_pose(&layout, start.lerp(end, t), size);
            assert!(
                pose.translation.distance(
                    side_position(VisualBattleSide::Player)
                        .lerp(side_position(VisualBattleSide::Enemy), t)
                        + Vec3::Y
                ) < 0.0001
            );
            assert_eq!(pose.scale.truncate(), size * SOURCE_PIXEL_WORLD);
            assert_eq!(pose.rotation, camera_pose().rotation);
            let rect = battle_source_overlay_rect(
                &layout,
                start.lerp(end, t),
                size,
                Vec2::new(1180.0, 812.0),
            )
            .unwrap();
            assert!(rect.min.is_finite() && rect.max.is_finite());
            assert!(rect.size().min_element() > 0.0);
        }
        let raw_hardware = start + Vec2::new(8.0, 16.0);
        assert!(
            source_object_pose(&layout, raw_hardware, Vec2::ONE)
                .translation
                .distance(side_position(VisualBattleSide::Player) + Vec3::Y)
                > 0.1,
            "raw OAM coordinates must not be mistaken for displayed pixels"
        );
        assert!(battle_source_overlay_rect(&layout, start, Vec2::ONE, Vec2::ZERO).is_none());
    }

    #[test]
    fn immersive_models_keep_authored_proportions_and_source_motion() {
        let data = SurfaceMeshData {
            positions: vec![[-0.2, 0.0, -0.1], [0.3, 1.2, 0.2]],
            ..Default::default()
        };
        let app = headless_battle_app();
        let mut battler = app.world().resource::<VisualBattleFrame>().battlers[0]
            .clone()
            .unwrap();
        battler.species_id = Arc::from("SUDOWOODO");
        battler.pokedex_size_m = Some(1.1938);
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            battler.side = side;
            let bounds = Some(BattleModelBounds::from_surface(&data));
            let neutral = actor_pose(&battler, &[], 0.0, bounds, None);
            assert_eq!(neutral.translation, side_position(side));
            assert_eq!(neutral.scale, Vec3::splat(neutral.scale.x));
            assert!((neutral.scale.y * 1.2 - 1.1938 * MODEL_SCALE).abs() < 0.00001);
            battler.source_opaque_rect = Rect::new(10.0, 20.0, 25.0, 100.0);
            assert_eq!(actor_pose(&battler, &[], 0.0, bounds, None), neutral);
            let mut source = source_test_frame(0xe4);
            source.battler_offsets[side.index()] = Vec2::new(4.0, -3.0);
            let moved = actor_pose(&battler, &[], 200.0, bounds, Some(&source));
            assert_eq!(
                moved.translation,
                neutral.translation + source_battler_displacement(Vec2::new(4.0, -3.0))
            );
            assert_eq!(moved.rotation, neutral.rotation);
            assert_eq!(moved.scale, neutral.scale);
        }
    }

    #[test]
    fn nonregional_scene_requires_the_witnessed_map_and_never_allocates_an_arena() {
        let mut app = headless_battle_app();
        app.world_mut()
            .resource_mut::<BattleScene>()
            .isolated_renderer_test = false;
        app.update();
        let world = app.world_mut();
        assert!(!world.resource::<BattleViewStatus>().active);
        assert_eq!(
            world
                .query_filtered::<Entity, With<BattleArena>>()
                .iter(world)
                .count(),
            0
        );
        assert!(
            world
                .query_filtered::<&Camera, With<BattleCamera>>()
                .iter(world)
                .all(|camera| !camera.is_active)
        );
        assert!(
            world
                .query_filtered::<&Visibility, With<BattleActor>>()
                .iter(world)
                .all(|visibility| *visibility == Visibility::Hidden)
        );
        assert!(
            world
                .resource::<BattleViewStatus>()
                .map_scenery_id
                .is_none()
        );
    }

    #[test]
    fn route_requires_its_own_encounter_grid_for_both_formations() {
        use crystal_render_api::{VisualBattleField, VisualBattleFieldOrigin, VisualWorldFrame};

        let origin = VisualBattleFieldOrigin { generation: 7, core_tile: IVec2::new(8, 12) };
        let mut frame = VisualBattleFrame {
            map_id: "MnR16C00R00".into(),
            field: Some(origin),
            ..default()
        };
        let mut field = VisualBattleField::default();
        let selects = |frame: &VisualBattleFrame, source: &VisualBattleField| {
            let mut stage = BattleArena::for_frame(frame, None);
            stage.select_site(frame, source).then_some(stage.cover)
        };
        assert!(selects(&frame, &field).is_none());
        let grid = Arc::new(VisualWorldFrame { map_id: frame.map_id.clone(), ..default() });
        let expected = GroundCover::Field(grid.map_texture.id());
        field.source = Some((origin, grid));
        assert!(selects(&frame, &field) == Some(expected));
        frame.doubles = Some(default());
        assert!(selects(&frame, &field) == Some(expected));
        frame.field = Some(VisualBattleFieldOrigin { generation: 8, ..origin });
        assert!(selects(&frame, &field).is_none());
        frame.field = Some(origin);
        frame.map_id = "MnR16C01R00".into();
        assert!(selects(&frame, &field).is_none());
        frame.map_id = "MnMinneapolisGym".into();
        assert!(matches!(selects(&frame, &field), Some(GroundCover::Fieldhouse(_))));
        frame.frontier = Some(crystal_render_api::VisualFrontierVenue::Lodge);
        assert!(matches!(selects(&frame, &field), Some(GroundCover::Frontier(_))));
    }

    #[test]
    fn voyageurs_ice_chamber_reuses_one_3d_stage_and_hides_it_on_exit() {
        let mut app = headless_battle_app();
        app.world_mut()
            .resource_mut::<BattleScene>()
            .isolated_renderer_test = false;
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.map_id = "MnVoyageursIce1F".into();
            frame.environment = VisualBattleEnvironment::Ice;
        }
        app.update();
        let world = app.world_mut();
        assert!(world.resource::<BattleViewStatus>().active);
        assert!(
            world
                .resource::<BattleViewStatus>()
                .map_scenery_id
                .is_none()
        );
        let mut query = world.query::<(Entity, &BattleArena, &Mesh3d, &Visibility)>();
        let (first, arena, mesh, visible) = query.single(world).expect("single regional stage");
        let mesh = mesh.0.id();
        assert_eq!(arena.environment, VisualBattleEnvironment::Ice);
        assert_eq!(*visible, Visibility::Visible);
        let ground = {
            let mut children = world.query_filtered::<
                (Entity, &ChildOf, &MeshMaterial3d<crate::VoxelMaterial>),
                With<BattleGround>,
            >();
            let (entity,parent,material)=children.single(world).expect("one textured ground child");
            assert_eq!(parent.parent(),first);
            let floor = world.resource::<Assets<crate::VoxelMaterial>>()
                .get(&material.0)
                .expect("arena floor");
            assert_eq!(floor.extension.light, crate::SurfaceLight::BattleScenery);
            assert!(floor.base.base_color_texture.is_some());
            entity
        };
        app.update();
        let (second, _, reused, _) = query.single(app.world()).expect("retained stage");
        assert_eq!(first, second);
        assert_eq!(reused.0.id(), mesh);
        assert!(app.world().get::<BattleGround>(ground).is_some());
        app.world_mut().resource_mut::<VisualBattleFrame>().active = false;
        app.update();
        assert_eq!(
            *query.single(app.world()).expect("idle stage").3,
            Visibility::Hidden
        );
    }

    #[test]
    fn contact_shadow_low_body_clip_preserves_overhangs_excludes_high_plumes_and_ignores_tessellation()
     {
        let mut model = SurfaceMeshData {
            positions: vec![
                [0., 0., 0.],
                [-0.4, 0.2, -0.3],
                [0.4, 0.2, -0.3],
                [-0.4, 0.2, 0.3],
                [0.4, 0.2, 0.3],
                [0., 1., 0.],
                [-2., 0.8, 0.],
                [2., 0.8, 0.],
                [0., 0.9, 2.],
            ],
            indices: vec![0, 1, 2, 1, 3, 4, 1, 4, 2, 1, 5, 2, 6, 7, 8],
            ..default()
        };
        let bounds = BattleModelBounds::from_surface(&model);
        let contact = grounded_contact_bounds(&model, bounds).unwrap();
        let low = low_body_shadow_bounds(&model, bounds).unwrap();
        assert!(low.min.abs_diff_eq(Vec3::new(-0.4, 0., -0.3), 0.000001));
        assert!(low.max.abs_diff_eq(Vec3::new(0.4, 0.3, 0.3), 0.000001));
        assert!(low.max.x - low.min.x > (contact.max.x - contact.min.x) * 3.);
        model.positions.push([0., 0.2, 0.]);
        model.indices = vec![
            0, 1, 2, 1, 3, 9, 3, 4, 9, 4, 2, 9, 2, 1, 9, 1, 5, 2, 6, 7, 8,
        ];
        let refined = low_body_shadow_bounds(&model, bounds).unwrap();
        assert!(refined.min.abs_diff_eq(low.min, 0.000001));
        assert!(refined.max.abs_diff_eq(low.max, 0.000001));
        assert!(
            low_body_shadow_bounds(
                &SurfaceMeshData::default(),
                BattleModelBounds {
                    min: Vec3::ZERO,
                    max: Vec3::ZERO
                }
            )
            .is_none()
        );
    }

    #[test]
    fn contact_shadow_adds_bounded_faint_low_body_shading_without_replacing_support_or_floating_shadows()
     {
        for species in ["PINECO", "FORRETRESS", "SENTRET", "CLOYSTER"] {
            let mut app = headless_battle_app();
            {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let player = frame.battlers[0].as_mut().unwrap();
                player.species_id = Arc::from(species);
                player.pokedex_size_m = Some(1.);
                frame.source = Some(source_test_frame(0xe4));
            }
            app.update();
            app.update();
            let world = app.world_mut();
            let actor = world.resource::<BattleScene>().actors[0].as_ref().unwrap();
            let pose = actor.base_pose;
            let low = actor.low_body_bounds;
            let contact = actor.contact_bounds;
            let shadows = world
                .query::<(
                    &BattleContactShadow,
                    &Transform,
                    &Visibility,
                    &MeshMaterial3d<StandardMaterial>,
                )>()
                .iter(world)
                .filter(|(shadow, _, _, _)| shadow.0 == VisualBattleSide::Player)
                .map(|(s, t, v, m)| (s.1, *t, *v, m.0.clone()))
                .collect::<Vec<_>>();
            assert_eq!(shadows.len(), 2);
            let tight = shadows
                .iter()
                .find(|s| s.0 == GroundShade::Contact)
                .unwrap();
            let ambient = shadows
                .iter()
                .find(|s| s.0 == GroundShade::LowBody)
                .unwrap();
            assert_eq!(tight.2, Visibility::Visible);
            if species == "CLOYSTER" {
                assert!(low.is_none() && contact.is_none());
                assert_eq!(ambient.2, Visibility::Hidden);
                continue;
            }
            let low = low.unwrap();
            let contact = contact.unwrap();
            assert_eq!(ambient.2, Visibility::Visible);
            let center = pose.transform_point((low.min + low.max) * 0.5);
            // source_test_frame displaces the player four source pixels in X.
            let source_offset = world
                .resource::<BattleSceneLayout>()
                .source_displacement(Vec2::new(4., 0.));
            assert!((ambient.1.translation.x - center.x - source_offset.x).abs() < 0.00001);
            assert!((ambient.1.translation.z - center.z - source_offset.z).abs() < 0.00001);
            assert!(
                (ambient.1.scale.x - (low.max.x - low.min.x) * pose.scale.x * 0.40).abs() < 0.00001
            );
            assert!(
                (ambient.1.scale.z - (low.max.z - low.min.z) * pose.scale.z * 0.40).abs() < 0.00001
            );
            assert!(
                ambient.1.scale.x * 1.25 <= (low.max.x - low.min.x) * pose.scale.x * 0.5 + 0.00001
            );
            let bounds = world.resource::<BattleScene>().species_bounds[species];
            let extent = (contact.max - contact.min) * pose.scale;
            let minimum = (bounds.max.y - bounds.min.y) * pose.scale.y * 0.02;
            assert!((tight.1.scale.x - (extent.x * 0.60).max(minimum)).abs() < 0.00001);
            assert!((tight.1.scale.z - (extent.z * 0.60).max(minimum)).abs() < 0.00001);
            let materials = world.resource::<Assets<StandardMaterial>>();
            assert!(
                (materials.get(&ambient.3).unwrap().base_color.alpha() - 0.45).abs() < 0.000001
            );
            assert_eq!(materials.get(&tight.3).unwrap().base_color.alpha(), 1.);
            if species == "PINECO" {
                assert!(
                    ambient.1.scale.x > tight.1.scale.x && ambient.1.scale.z > tight.1.scale.z,
                    "low armor needs a broader shadow than the core tip"
                );
            }
        }
    }

    #[test]
    fn contact_shadow_both_layers_follow_battler_visibility_and_classic_view() {
        let mut app = headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let player = frame.battlers[0].as_mut().unwrap();
            player.species_id = Arc::from("PINECO");
            player.pokedex_size_m = Some(0.6096);
            frame.source = Some(source_test_frame(0xe4));
        }
        app.update();
        app.update();
        {
            let world = app.world_mut();
            assert_eq!(
                world
                    .query::<(&BattleContactShadow, &Visibility)>()
                    .iter(world)
                    .filter(|(s, v)| s.0 == VisualBattleSide::Player && **v == Visibility::Visible)
                    .count(),
                2
            );
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0]
            .as_mut()
            .unwrap()
            .visible = false;
        app.update();
        {
            let world = app.world_mut();
            assert!(
                world
                    .query::<(&BattleContactShadow, &Visibility)>()
                    .iter(world)
                    .filter(|(s, _)| s.0 == VisualBattleSide::Player)
                    .all(|(_, v)| *v == Visibility::Hidden)
            );
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0]
            .as_mut()
            .unwrap()
            .visible = true;
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&Visibility, With<BattleContactShadow>>()
                .iter(world)
                .all(|v| *v == Visibility::Hidden)
        );
    }

    #[test]
    fn contact_shadow_support_region_excludes_high_bridges_and_ignores_tessellation() {
        let mut model = SurfaceMeshData {
            positions: vec![
                [0., 0., 0.],
                [-0.1, 0.1, -0.1],
                [0.1, 0.1, -0.1],
                [0., 1., 0.],
                [1., 0.01, 0.],
                [1.1, 0.02, 0.1],
                [0.9, 0.02, -0.1],
            ],
            indices: vec![0, 1, 2, 1, 3, 4, 4, 5, 6],
            ..default()
        };
        let bounds = BattleModelBounds::from_surface(&model);
        let original = grounded_contact_bounds(&model, bounds).unwrap();
        assert!(original.min.distance(Vec3::new(-0.06, 0., -0.06)) < 0.000001);
        assert!(
            original.max.distance(Vec3::new(0.06, 0.06, 0.)) < 0.000001,
            "the suspended low patch must stay excluded across its high bridge"
        );
        model
            .positions
            .extend([[-0.05, 0.05, -0.05], [0.05, 0.05, -0.05], [0., 0.1, -0.1]]);
        model.indices = vec![0, 7, 8, 7, 1, 9, 8, 9, 2, 7, 9, 8, 1, 3, 4, 4, 5, 6];
        let refined = grounded_contact_bounds(&model, bounds).unwrap();
        assert!(refined.min.distance(original.min) < 0.000001);
        assert!(
            refined.max.distance(original.max) < 0.000001,
            "subdividing the identical support surface must not resize its shadow"
        );
    }

    #[test]
    fn sentret_contact_shadow_tracks_the_tail_support() {
        let mut app = headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let player = frame.battlers[0].as_mut().unwrap();
            player.species_id = Arc::from("SENTRET");
            player.pokedex_size_m = Some(0.7874);
            frame.source = Some(source_test_frame(0xe4));
        }
        app.update();
        app.update();
        let world = app.world_mut();
        let scene = world.resource::<BattleScene>();
        let actor = scene.actors[0].as_ref().unwrap();
        let pose = *world.get::<Transform>(actor.entity).unwrap();
        let data = scene.species_meshes["SENTRET"].as_ref().unwrap();
        let support = data
            .positions
            .iter()
            .min_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        let support = Vec2::new(support[0], support[2]);
        let skin = actor.skinned.as_ref().unwrap();
        let mut matrices = vec![Mat4::IDENTITY; skin.rig.joints.len()];
        skin.effect_matrices(&mut matrices);
        let floor = (0..skin.rig.neutral.positions.len())
            .map(|v| pose.transform_point(skin.rig.skin_point(v, &matrices)).y)
            .fold(f32::INFINITY, f32::min);
        assert!(
            (floor - world.resource::<BattleSceneLayout>().origin(0).y).abs() < 0.000001,
            "the rendered support itself must remain on the floor"
        );
        let shadow = *world
            .query::<(&BattleContactShadow, &Transform)>()
            .iter(world)
            .find(|(shadow, _)| {
                shadow.0 == VisualBattleSide::Player && shadow.1 == GroundShade::Contact
            })
            .unwrap()
            .1;
        let local = pose
            .compute_affine()
            .inverse()
            .transform_point3(shadow.translation);
        assert!(
            Vec2::new(local.x, local.z).distance(support) < 0.06,
            "contact shadow misses Sentret's supporting curl: local={local:?}, support={support:?}"
        );
        assert!(
            shadow.scale.x / pose.scale.x < 0.15,
            "contact shadow uses the airborne body's width"
        );
        assert!(
            shadow.scale.z / pose.scale.z < 0.15,
            "contact shadow uses the airborne body's depth"
        );
    }

    #[test]
    fn contact_shadow_registers_articuno_feet_lapras_belly_and_preserves_floating_footprints() {
        for species in ["ARTICUNO", "CLOYSTER", "LAPRAS"] {
            let mut app = headless_battle_app();
            {
                let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
                let player = frame.battlers[0].as_mut().unwrap();
                player.species_id = Arc::from(species);
                player.pokedex_size_m = Some(1.0);
                frame.source = Some(source_test_frame(0xe4));
            }
            app.update();
            app.update();
            let world = app.world_mut();
            let scene = world.resource::<BattleScene>();
            let actor = scene.actors[0].as_ref().unwrap();
            let pose = *world.get::<Transform>(actor.entity).unwrap();
            let bounds = scene.species_bounds[species];
            let expected = if species == "ARTICUNO" {
                assert!(actor.contact_bounds.is_some());
                let rig = crate::species_rig::for_species(species).unwrap();
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for part in &rig.anatomy {
                    if ["Foot /", "Toe /", "Talon /"]
                        .iter()
                        .any(|prefix| part.name.starts_with(prefix))
                    {
                        for v in part.vertices.clone() {
                            let p = Vec3::from_array(rig.neutral.positions[v]);
                            min = min.min(p);
                            max = max.max(p);
                        }
                    }
                }
                (min + max) * 0.5
            } else if species == "LAPRAS" {
                let contact = actor
                    .contact_bounds
                    .expect("Lapras's seated belly needs ground contact");
                assert!(contact.min.y.abs() < 0.00001);
                assert!(contact.max.y <= (bounds.max.y - bounds.min.y) * 0.06001);
                assert!(
                    contact.max.x - contact.min.x < (bounds.max.x - bounds.min.x) * 0.8,
                    "swimming flipper tips must not size the belly contact"
                );
                (contact.min + contact.max) * 0.5
            } else {
                assert!(actor.contact_bounds.is_none());
                (bounds.min + bounds.max) * 0.5
            };
            let shadow = *world
                .query::<(&BattleContactShadow, &Transform)>()
                .iter(world)
                .find(|(shadow, _)| {
                    shadow.0 == VisualBattleSide::Player && shadow.1 == GroundShade::Contact
                })
                .unwrap()
                .1;
            let local = pose
                .compute_affine()
                .inverse()
                .transform_point3(shadow.translation);
            assert!(
                Vec2::new(local.x, local.z).distance(Vec2::new(expected.x, expected.z)) < 0.04,
                "{species} contact shadow is displaced from its support"
            );
            if species == "ARTICUNO" {
                assert!(
                    shadow.scale.x / pose.scale.x < 0.25,
                    "wing span must not size the foot contact"
                );
                assert!(
                    shadow.scale.z / pose.scale.z < 0.25,
                    "streamer length must not size the foot contact"
                );
            } else if species == "CLOYSTER" {
                let extent = (bounds.max - bounds.min) * pose.scale;
                assert!((shadow.scale.x - extent.x * 0.48).abs() < 0.000001);
                assert!((shadow.scale.z - extent.z * 0.48).abs() < 0.000001);
            }
        }
    }

    #[test]
    fn immersive_scene_restores_camera_and_contact_shadows_without_an_arena() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let world = app.world_mut();
        let scene = world.resource::<BattleScene>();
        assert!(scene.isolated_renderer_test);
        let actor = scene.actors[0].as_ref().unwrap().entity;
        let scale = world.get::<Transform>(actor).unwrap().scale;
        assert_eq!(scale, Vec3::splat(scale.x));
        assert!((scale.y * 0.716729 - 0.508 * MODEL_SCALE).abs() < 0.00001);
        assert_eq!(
            world.get::<Transform>(actor).unwrap().translation,
            side_position(VisualBattleSide::Player)
                + source_battler_displacement(Vec2::new(4.0, 0.0))
        );
        assert!(
            world
                .query_filtered::<&Projection, With<BattleCamera>>()
                .iter(world)
                .all(|p| matches!(p, Projection::Perspective(_)))
        );
        assert_eq!(
            world
                .query::<(&BattleContactShadow, &Visibility)>()
                .iter(world)
                .filter(|(shadow, visibility)| shadow.1 == GroundShade::Contact
                    && **visibility == Visibility::Visible)
                .count(),
            2
        );
        world.resource_mut::<VoxelViewSettings>().enabled = false;
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<&Visibility, Or<(With<BattleArena>, With<BattleContactShadow>)>>()
                .iter(world)
                .all(|v| *v == Visibility::Hidden)
        );
    }

    #[test]
    fn native_and_scaled_quality_use_one_bounded_immersive_target() {
        for quality in [
            BattleRenderQuality::Native,
            BattleRenderQuality::Balanced,
            BattleRenderQuality::Performance,
        ] {
            let mut app = headless_battle_app();
            app.world_mut().resource_mut::<BattleScene>().quality = quality;
            app.world_mut()
                .spawn((Window::default(), bevy::window::PrimaryWindow));
            app.insert_resource(VisualBattleCanvas {
                size: Vec2::new(960.0, 864.0),
                physical_size: UVec2::new(960, 864),
            });
            app.update();
            let scene = app.world().resource::<BattleScene>();
            assert!(scene.render_target.is_some());
            assert_eq!(scene.render_size, quality.target_size(UVec2::new(960, 864)));
            let world = app.world_mut();
            assert_eq!(
                world
                    .query_filtered::<&Camera, With<BattleCamera>>()
                    .iter(world)
                    .count(),
                1
            );
            assert_eq!(
                world
                    .query_filtered::<&Mesh2d, With<BattleCompositeSprite>>()
                    .iter(world)
                    .count(),
                1
            );
        }
    }

    #[test]
    fn source_only_sequence_restores_models_without_advancing_source() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source_test_frame(0xe4));
        app.update();
        let counts = (
            app.world().entities().len(),
            app.world().resource::<Assets<Mesh>>().len(),
        );
        let saved = app.world().resource::<VisualBattleFrame>().clone();
        for source_only in [true, false, true, false] {
            app.world_mut()
                .resource_mut::<VisualBattleFrame>()
                .use_source_scene = source_only;
            app.update();
            let frame = app.world().resource::<VisualBattleFrame>();
            assert_eq!(frame.source, saved.source);
            assert_eq!(frame.cues, saved.cues);
            assert_eq!(
                app.world().resource::<BattleViewStatus>().active,
                !source_only
            );
            assert_eq!(
                (
                    app.world().entities().len(),
                    app.world().resource::<Assets<Mesh>>().len()
                ),
                counts
            );
        }
    }

    #[test]
    fn rejected_battle_frame_cannot_hide_the_classic_scene() {
        let mut app = headless_battle_app();
        app.world_mut().resource_mut::<VisualBattleFrame>().battlers[0]
            .as_mut()
            .unwrap()
            .texture = Handle::default();
        app.update();
        let status = app.world().resource::<BattleViewStatus>();
        assert!(!status.active);
        assert!(status.last_error.is_some());
    }

    #[test]
    fn target_resize_rebinds_neutral_composite_without_per_frame_asset_changes() {
        let mut app = headless_battle_app();
        let window = app
            .world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow))
            .id();
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        app.update();
        let stable = app
            .world()
            .get_resource_ref::<Assets<BattleCompositeMaterial>>()
            .unwrap()
            .last_changed();
        app.update();
        assert_eq!(
            app.world()
                .get_resource_ref::<Assets<BattleCompositeMaterial>>()
                .unwrap()
                .last_changed(),
            stable
        );
        let material = app
            .world()
            .resource::<Assets<BattleCompositeMaterial>>()
            .iter()
            .next()
            .unwrap()
            .1
            .clone();
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(1200.0, 800.0);
        app.update();
        let resized = app
            .world()
            .get_resource_ref::<Assets<BattleCompositeMaterial>>()
            .unwrap()
            .last_changed();
        assert_ne!(
            resized, stable,
            "new GPU texture view needs a new bind group even with neutral uniforms"
        );
        let current = app
            .world()
            .resource::<Assets<BattleCompositeMaterial>>()
            .iter()
            .next()
            .unwrap()
            .1;
        assert_eq!(current.source, material.source);
        assert_eq!(
            current.texture, material.texture,
            "stable asset handles must not conceal GPU view replacement"
        );
        app.update();
        assert_eq!(
            app.world()
                .get_resource_ref::<Assets<BattleCompositeMaterial>>()
                .unwrap()
                .last_changed(),
            resized
        );
        assert_eq!(
            app.world()
                .resource::<Assets<BattleCompositeMaterial>>()
                .len(),
            1
        );
    }
    #[test]
    fn row_targets_keep_stable_projection_ticks_and_refresh_dirty_inputs() {
        let mut app = headless_battle_app();
        let window = app
            .world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow))
            .id();
        let mut source = source_test_frame(0xe4);
        source.battler_rows[0] = Some(crystal_render_api::VisualBattleBattlerRows {
            source_y: Vec2::new(48.0, 64.0),
            bg_cleared: true,
            oam_depth: 3.45,
        });
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        app.update();
        let projection_ticks = |app: &mut App| {
            let world = app.world_mut();
            let mut ticks = [0; 2];
            for (row, projection) in world
                .query::<(&BattleRowCamera, Ref<Projection>)>()
                .iter(world)
            {
                ticks[row.0] = projection.last_changed().get();
            }
            ticks
        };
        let stable = projection_ticks(&mut app);
        app.update();
        assert_eq!(
            projection_ticks(&mut app),
            stable,
            "unchanged actor targets must not force camera/frustum recomputation"
        );
        {
            let world = app.world_mut();
            for mut projection in world
                .query_filtered::<&mut Projection, With<BattleRowCamera>>()
                .iter_mut(world)
            {
                if let Projection::Perspective(p) = &mut *projection {
                    p.far = 0.5;
                }
            }
        }
        app.update();
        let far = app.world().resource::<BattleSceneLayout>().far;
        {
            let world = app.world_mut();
            assert!(world
                .query_filtered::<&Projection, With<BattleRowCamera>>()
                .iter(world)
                .all(|projection| matches!(projection, Projection::Perspective(p) if p.far == far)));
        }
        let restored = projection_ticks(&mut app);
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set(1200.0, 800.0);
        app.update();
        let resized = projection_ticks(&mut app);
        assert!(
            resized.iter().zip(restored).all(|(new, old)| *new != old),
            "target resize must still invalidate both camera projections"
        );
        app.update();
        assert_eq!(projection_ticks(&mut app), resized);
    }

    #[test]
    fn row_targets_initialize_pbr_clusters_on_the_first_active_frame() {
        let mut app = headless_battle_app();
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        app.update();
        {
            let world = app.world_mut();
            let mut rows = world
                .query_filtered::<(&Camera, Option<&bevy::light::cluster::Clusters>), With<BattleRowCamera>>();
            assert_eq!(rows.iter(world).count(), 2);
            assert!(
                rows.iter(world)
                    .all(|(camera, clusters)| !camera.is_active && clusters.is_some())
            );
        }
        let mut source = source_test_frame(0xe4);
        source.battler_rows[0] = Some(crystal_render_api::VisualBattleBattlerRows {
            source_y: Vec2::new(48.0, 64.0),
            bg_cleared: true,
            oam_depth: 3.45,
        });
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query_filtered::<(&Camera, Option<&bevy::light::cluster::Clusters>), With<BattleRowCamera>>()
                .iter(world)
                .all(|(camera, clusters)| camera.is_active && clusters.is_some()),
            "a first-use view must be eligible for light uniform preparation in the same frame"
        );
    }

    #[test]
    fn row_targets_are_bounded_and_restore_after_f3_and_interruption() {
        let mut app = headless_battle_app();
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        let mut source = source_test_frame(0xe4);
        source.battler_rows[0] = Some(crystal_render_api::VisualBattleBattlerRows {
            source_y: Vec2::new(48.0, 64.0),
            bg_cleared: true,
            oam_depth: 3.9,
        });
        source.battler_offsets = [Vec2::ZERO; 2];
        source.line_y_offsets = Some([2; 95]);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        app.update();
        app.update();
        assert!(
            app.world()
                .resource::<BattleViewStatus>()
                .modeled_species
                .iter()
                .any(|species| species == "CYNDAQUIL")
        );
        {
            let world = app.world_mut();
            for (_, camera, hdr, fxaa, fog) in world
                .query::<(
                    &BattleRowCamera,
                    &Camera,
                    Option<&bevy::camera::Hdr>,
                    Option<&Fxaa>,
                    Option<&DistanceFog>,
                )>()
                .iter(world)
            {
                assert!(hdr.is_none());
                assert!(
                    matches!(camera.clear_color, ClearColorConfig::Custom(color) if color == Color::NONE)
                );
                assert!(
                    matches!(camera.output_mode, bevy::camera::CameraOutputMode::Write {
                    blend_state: Some(bevy::render::render_resource::BlendState::REPLACE),
                    clear_color: ClearColorConfig::Custom(color),
                } if color == Color::NONE)
                );
                assert!(
                    fxaa.is_none() && fog.is_none(),
                    "actor targets must not inherit arena postprocessing"
                );
            }
            let image = battle_target_image(UVec2::new(8, 8));
            assert!(image.data.is_none(), "row clear belongs to the camera");
            assert!(image.texture_descriptor.usage.contains(TextureUsages::RENDER_ATTACHMENT));
        }
        let counts = (
            app.world().entities().len(),
            app.world().resource::<Assets<Image>>().len(),
            app.world()
                .resource::<Assets<BattleCompositeMaterial>>()
                .len(),
            app.world().resource::<Assets<Mesh>>().len(),
        );
        {
            let world = app.world_mut();
            let overlay = world
                .query_filtered::<(
                    &MeshMaterial2d<BattleCompositeMaterial>,
                    &Transform,
                    &Visibility,
                ), With<BattleRowCompositeSprite>>()
                .single(world)
                .unwrap();
            assert_eq!(
                overlay.1.translation.z, 3.9,
                "row overlay must inherit the current source OAM depth"
            );
            assert_eq!(*overlay.2, Visibility::Visible);
            assert_eq!(world.resource::<Assets<BattleCompositeMaterial>>().len(), 1);
        }
        let handles = app.world().resource::<BattleScene>().row_targets.clone();
        let source = app.world().resource::<VisualBattleFrame>().source.clone();
        for enabled in [false, true, false, true] {
            app.world_mut().resource_mut::<VoxelViewSettings>().enabled = enabled;
            app.update();
            let world = app.world_mut();
            let mut cameras = world.query::<(&BattleRowCamera, &Camera)>();
            for (_, camera) in cameras.iter(world) {
                assert_eq!(
                    camera.is_active, enabled,
                    "both actors use registered source rows"
                );
            }
            assert_eq!(
                world.resource::<VisualBattleFrame>().source,
                source,
                "F3 must hold source tick and masks"
            );
            assert_eq!(world.resource::<BattleScene>().row_targets, handles);
        }
        app.world_mut().insert_resource(BattleFlashMode::Reduced);
        app.update();
        assert_eq!(app.world().resource::<VisualBattleFrame>().source, source);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = None;
        app.update();
        let world = app.world_mut();
        assert!(
            world
                .query::<(&BattleRowCamera, &Camera)>()
                .iter(world)
                .all(|(_, camera)| !camera.is_active)
        );
        assert!(
            world
                .query_filtered::<&Visibility, With<BattleRowCompositeSprite>>()
                .iter(world)
                .all(|visibility| *visibility == Visibility::Hidden)
        );
        assert!(
            world
                .query_filtered::<&RenderLayers, With<BattleActor>>()
                .iter(world)
                .all(|layers| *layers
                    == RenderLayers::from_layers(&[BATTLE_LAYER, BATTLE_GRASS_MASK_LAYER]))
        );
        assert_eq!(
            (
                world.entities().len(),
                world.resource::<Assets<Image>>().len(),
                world.resource::<Assets<BattleCompositeMaterial>>().len(),
                world.resource::<Assets<Mesh>>().len()
            ),
            counts
        );
        assert_eq!(
            world
                .resource::<Assets<BattleCompositeMaterial>>()
                .iter()
                .next()
                .unwrap()
                .1
                .source,
            BattleCompositeUniform::default()
        );
    }

    #[test]
    fn row_target_first_use_and_resize_rebind_stable_handles() {
        let mut app = headless_battle_app();
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        app.update();
        app.update();
        app.world_mut().resource_mut::<VisualBattleFrame>().battlers[1]
            .as_mut()
            .unwrap()
            .species_id = Arc::from("GENGAR");
        let targets = app.world().resource::<BattleScene>().row_targets.clone();
        assert_eq!(
            app.world().resource::<BattleScene>().row_sizes,
            [UVec2::ONE; 2]
        );
        let mut source = source_test_frame(0xe4);
        source.battler_rows[1] = Some(crystal_render_api::VisualBattleBattlerRows {
            source_y: Vec2::new(40.0, 56.0),
            bg_cleared: false,
            oam_depth: 3.45,
        });
        source.battler_offsets = [Vec2::ZERO; 2];
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        for size in [
            UVec2::new(640, 576),
            UVec2::new(940, 610),
            UVec2::new(640, 576),
        ] {
            app.world_mut()
                .resource_mut::<VisualBattleCanvas>()
                .physical_size = size;
            app.update();
            let world = app.world();
            let scene = world.resource::<BattleScene>();
            assert_eq!(scene.row_targets, targets);
            assert_eq!(scene.row_sizes[0], scene.render_size);
            assert_eq!(scene.row_sizes[1], scene.render_size);
            assert_eq!(
                world
                    .resource::<Assets<Image>>()
                    .get(&targets[1])
                    .unwrap()
                    .size(),
                scene.render_size
            );
            assert_eq!(world.resource::<Assets<BattleCompositeMaterial>>().len(), 1);
            let changed = world
                .get_resource_ref::<Assets<BattleCompositeMaterial>>()
                .unwrap()
                .last_changed();
            app.update();
            assert_eq!(
                app.world()
                    .get_resource_ref::<Assets<BattleCompositeMaterial>>()
                    .unwrap()
                    .last_changed(),
                changed,
                "held frames must not recreate material bindings"
            );
        }
    }

    #[test]
    fn row_uniforms_keep_source_bands_unwarped_and_reset() {
        let layout = BattleSceneLayout::default();
        let viewport = Vec2::new(1180.0, 812.0);
        let mut frame = VisualBattleFrame {
            source: Some(source_test_frame(0xe4)),
            ..default()
        };
        frame.source.as_mut().unwrap().battler_rows[0] =
            Some(crystal_render_api::VisualBattleBattlerRows {
                source_y: Vec2::new(48.0, 64.0),
                bg_cleared: true,
                oam_depth: 3.45,
            });
        let full = battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport);
        let reduced = battle_composite_uniform(&layout, &frame, BattleFlashMode::Reduced, viewport);
        assert_eq!(full.battler_rows, reduced.battler_rows);
        assert_eq!(full.battler_rows[0], Vec4::new(48.0, 64.0, 1.0, 1.0));
        assert_eq!(
            full.screen_offset.z, 0.0,
            "row extraction does not invent background movement"
        );
        assert_ne!(
            full.view_to_source,
            BattleCompositeUniform::default().view_to_source,
            "stationary extraction still needs the shared source-plane inverse"
        );
        frame.source.as_mut().unwrap().battler_rows = [None; 2];
        let neutral = battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport);
        assert_eq!(neutral.battler_rows, [Vec4::ZERO; 2]);
        assert_eq!(
            neutral.view_to_source,
            BattleCompositeUniform::default().view_to_source
        );
        frame.source = None;
        assert_eq!(
            battle_composite_uniform(&layout, &frame, BattleFlashMode::Full, viewport),
            BattleCompositeUniform::default()
        );
    }
    #[test]
    fn fallback_card_keeps_native_size_and_projected_bottom_footing() {
        let app = headless_battle_app();
        let frame = app.world().resource::<VisualBattleFrame>();
        let camera_from_world = camera_pose().to_matrix().inverse();
        let screen = |point: Vec3| {
            let view = camera_from_world.transform_point3(point);
            Vec2::new(view.x / -view.z, view.y / -view.z)
        };
        for side in [VisualBattleSide::Player, VisualBattleSide::Enemy] {
            let mut battler = frame.battlers[0].as_ref().unwrap().clone();
            battler.side = side;
            battler.texture_size = Vec2::new(48.0, 56.0);
            let mut source = source_test_frame(0xe4);
            source.battler_offsets[side.index()] = Vec2::new(6.0, -3.0);
            for source in [None, Some(&source)] {
                let pose = actor_pose(&battler, &[], 0.0, None, source);
                let bottom = pose.transform_point(Vec3::new(0.0, -FALLBACK_CARD_HEIGHT * 0.5, 0.0));
                let expected = side_position(side)
                    + source.map_or(Vec3::ZERO, |source| {
                        source_battler_displacement(source.battler_offsets[side.index()])
                    });
                assert!(bottom.abs_diff_eq(expected, 0.00001));
                assert!(screen(bottom).abs_diff_eq(screen(expected), 0.00001));
                let top = pose.transform_point(Vec3::new(0.0, FALLBACK_CARD_HEIGHT * 0.5, 0.0));
                assert!((top.distance(bottom) - 1.9).abs() < 0.00001);
            }
        }
    }
    #[test]
    fn registered_rows_cover_actual_model_feet_without_changing_artistic_pose() {
        let mut app = headless_battle_app();
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        app.world_mut().spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            let player = frame.battlers[0].as_mut().unwrap();
            player.species_id = Arc::from("TOTODILE");
            player.source_rect = Rect::new(16.0, 48.0, 64.0, 96.0);
            player.source_opaque_rect = player.source_rect;
            let enemy = frame.battlers[1].as_mut().unwrap();
            enemy.species_id = Arc::from("GENGAR");
            enemy.source_rect = Rect::new(96.0, 0.0, 152.0, 56.0);
            enemy.source_opaque_rect = enemy.source_rect;
        }
        app.update();
        let original_poses: Vec<_> = {
            let world = app.world_mut();
            world
                .query_filtered::<&Transform, With<BattleActor>>()
                .iter(world)
                .copied()
                .collect()
        };
        let mut source = source_test_frame(0xe4);
        source.battler_offsets = [Vec2::ZERO; 2];
        source.battler_rows[1] = Some(crystal_render_api::VisualBattleBattlerRows {
            source_y: Vec2::new(40.0, 56.0),
            bg_cleared: true,
            oam_depth: 3.45,
        });
        let mut scx = [0; 95];
        scx[47..].fill(-8);
        source.line_x_offsets = Some(scx);
        app.world_mut().resource_mut::<VisualBattleFrame>().source = Some(source);
        app.update();
        let world = app.world_mut();
        let uniform = &world
            .resource::<Assets<BattleCompositeMaterial>>()
            .iter()
            .next()
            .unwrap()
            .1
            .source;
        let view = uniform.actor_view_rects[1];
        let original = uniform.actor_source_rects[1];
        let uv = Vec2::new((view.x + view.z) * 0.5, view.w - (view.w - view.y) * 0.001);
        let registered = original.truncate().truncate()
            + (uv - Vec2::new(view.x, view.y)) / Vec2::new(view.z - view.x, view.w - view.y)
                * Vec2::new(original.z - original.x, original.w - original.y);
        assert!(
            (40.0..56.0).contains(&registered.y),
            "the complete modeled feet belong to the extracted source row"
        );
        let inverse = Mat3::from_cols(
            uniform.view_to_source[0].truncate(),
            uniform.view_to_source[1].truncate(),
            uniform.view_to_source[2].truncate(),
        );
        let raw = inverse * uv.extend(1.0);
        assert!(
            raw.y / raw.z > 56.0,
            "this model exposes the raw-plane crop defect"
        );
        assert_eq!(
            world
                .query_filtered::<&Transform, With<BattleActor>>()
                .iter(world)
                .copied()
                .collect::<Vec<_>>(),
            original_poses,
            "row registration must not reshape or move the neutral sculpture"
        );
        let registration = world.resource::<BattleScene>().actors[1]
            .as_ref()
            .unwrap()
            .projected_registration;
        app.update();
        assert_eq!(
            app.world().resource::<BattleScene>().actors[1]
                .as_ref()
                .unwrap()
                .projected_registration,
            registration
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BattleVisibilityTraceMode {
    Off,
    Once,
    CueEntry,
}

#[derive(Default)]
struct BattleVisibilityTraceWindow {
    baseline: bool,
    cue_samples: u8,
}

/// Keep the old "1" idle receipt and a separately opt-in, bounded first-cue
/// diagnostic. This observes CPU visibility only; GPU color draw must still
/// be proved by the actual captured images, especially at cue zero.
fn battle_visibility_trace_sample(
    mode: BattleVisibilityTraceMode,
    active_frames: u32,
    has_move: bool,
    window: &mut BattleVisibilityTraceWindow,
) -> bool {
    if mode == BattleVisibilityTraceMode::CueEntry && active_frames > 0 && has_move {
        if window.cue_samples < 6 {
            window.cue_samples += 1;
            return true;
        }
        return false;
    }
    if mode != BattleVisibilityTraceMode::Off
        && !window.baseline
        && active_frames >= 60
        && (mode == BattleVisibilityTraceMode::Once || !has_move)
    {
        window.baseline = true;
        return true;
    }
    false
}

#[cfg(test)]
#[test]
fn battle_visibility_trace_keeps_idle_receipt_and_only_first_six_cue_updates() {
    let mut window = BattleVisibilityTraceWindow::default();
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::Off, 100, true, &mut window));
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::Once, 59, false, &mut window));
    assert!(battle_visibility_trace_sample(BattleVisibilityTraceMode::Once, 60, false, &mut window));
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::Once, 61, true, &mut window));
    let mut window = BattleVisibilityTraceWindow::default();
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, 59, false, &mut window));
    assert!(battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, 60, false, &mut window));
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, 66, false, &mut window));
    for frame in 67..73 {
        assert!(battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, frame, true, &mut window));
    }
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, 73, true, &mut window));
    assert!(!battle_visibility_trace_sample(BattleVisibilityTraceMode::CueEntry, 74, false, &mut window));
}

/// Opt-in native diagnostics. Headless tests and CPU admission alone cannot
/// establish that the GPU wrote both models to the actual color target.
fn trace_battle_visibility(
    status: Res<BattleViewStatus>,
    frame: Res<VisualBattleFrame>,
    materials: Res<Assets<StandardMaterial>>,
    cameras: Query<
        (
            &Camera,
            &GlobalTransform,
            &Projection,
            &bevy::camera::visibility::VisibleEntities,
        ),
        With<BattleCamera>,
    >,
    objects: Query<
        (
            Entity,
            &GlobalTransform,
            &Visibility,
            &ViewVisibility,
            Option<&bevy::camera::primitives::Aabb>,
            Has<BattleActor>,
            Option<&RenderLayers>,
            Option<&Mesh3d>,
            Option<&MeshMaterial3d<StandardMaterial>>,
        ),
        Or<(With<BattleActor>, With<BattleArena>, With<BattleGround>)>,
    >,
    mut mode: Local<Option<BattleVisibilityTraceMode>>,
    mut window: Local<BattleVisibilityTraceWindow>,
) {
    let mode = *mode.get_or_insert_with(|| {
        match std::env::var("CRYSTAL_BATTLE_VISIBILITY_TRACE").as_deref() {
            Ok("1") => BattleVisibilityTraceMode::Once,
            Ok("cue0") => BattleVisibilityTraceMode::CueEntry,
            _ => BattleVisibilityTraceMode::Off,
        }
    });
    if mode == BattleVisibilityTraceMode::Off {
        return;
    }
    let move_cue = frame.cues.iter().find(|cue| cue.kind == VisualBattleCueKind::Move);
    if !battle_visibility_trace_sample(mode, status.active_frames, move_cue.is_some(), &mut window) {
        return;
    }
    if mode == BattleVisibilityTraceMode::CueEntry {
        eprintln!(
            "battle_visibility sample active_frame={} source_frame={:?} move={:?} modeled={:?} actor_visibility={:?} source_rows={:?} source_bgps={:?} source_offsets={:?} row_ready={:?} row_pending={:?}",
            status.active_frames,
            frame.source.as_ref().map(|source| source.frame),
            move_cue.map(|cue| (cue.side, cue.move_id.as_ref(), cue.progress)),
            status.modeled_species,
            [frame.actor(0).map(|actor| actor.visible), frame.actor(1).map(|actor| actor.visible)],
            frame.source.as_ref().map(|source| source.battler_rows.each_ref().map(Option::is_some)),
            frame.source.as_ref().map(|source| source.battler_bgps),
            frame.source.as_ref().map(|source| source.battler_offsets),
            status.row_capture_ready,
            status.row_capture_pending,
        );
    }
    for (camera, transform, projection, visible) in &cameras {
        eprintln!(
            "battle_visibility camera active={} target={:?} viewport={:?} global={:?} projection={:?} meshes={:?}",
            camera.is_active,
            camera.physical_target_size(),
            camera.physical_viewport_size(),
            transform,
            projection,
            visible.get(std::any::TypeId::of::<Mesh3d>())
        );
    }
    for (entity, transform, visibility, view, bounds, actor, layers, mesh, material) in &objects {
        eprintln!(
            "battle_visibility mesh {entity:?} global={transform:?} visibility={visibility:?} in_view={} bounds={bounds:?}",
            view.get()
        );
        if mode == BattleVisibilityTraceMode::CueEntry && actor {
            let material_props = material.and_then(|handle| materials.get(&handle.0)).map(|material| (
                material.unlit,
                material.alpha_mode,
                material.base_color,
                material.base_color_texture.as_ref().map(Handle::id),
                material.emissive_texture.as_ref().map(Handle::id),
                material.normal_map_texture.as_ref().map(Handle::id),
            ));
            eprintln!(
                "battle_visibility actor {entity:?} layers={layers:?} mesh_id={:?} material_id={:?} material={material_props:?}",
                mesh.map(|mesh| mesh.0.id()),
                material.map(|material| material.0.id()),
            );
        }
    }
}

// Ordering bridge for Material2d's image-dependent bind group preparation.
fn battle_composite_images_ready() {}
