//! Camera-centered procedural sky. No textures, lights, or gameplay state.
mod battle;
mod northstar;

pub(super) use battle::BattleSky;
pub(super) use northstar::weather as landscape;

use crate::{VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelWorldCamera, day_cycle::DayCycle};
use bevy::{
    asset::load_internal_asset,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin},
    prelude::*,
    render::render_resource::{
        AsBindGroup, CompareFunction, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use crystal_render_api::{VisualOutdoorWeather, VisualSkyFront, VisualWorldClock, VisualWorldFrame, VisualWorldLighting};

const SHADER: Handle<Shader> = Handle::Uuid(
    bevy::asset::uuid::Uuid::from_u128(0x4367_dc38_77ad_4e42_b18d_688e_a65f_ba90),
    std::marker::PhantomData,
);
#[derive(Component)]
struct SkyDome;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, PartialEq)]
pub(super) struct SkyMaterial {
    #[uniform(0)]
    center: Vec4,
    #[uniform(0)]
    zenith: Vec4,
    #[uniform(0)]
    horizon: Vec4,
    #[uniform(0)]
    cloud: Vec4,
    #[uniform(0)]
    sun: Vec4,
    #[uniform(0)]
    parameters: Vec4,
    #[uniform(0)]
    skyline: Vec4,
}
impl Material for SkyMaterial {
    // The dome paints the background without writing depth. It cannot supply
    // scene geometry to SSAO, a depth prepass or a shadow map.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }

    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    // Bevy draws the alpha-mask bin strictly after its opaque bin in the
    // same render pass, before transmission and transparent geometry.
    // This opaque-color sky writes no depth and never discards; placing it
    // here lets hardware reject its expensive cloud shader behind the world.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.5)
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The camera is always at the dome center. Draw only the inside
        // face; flattening depth must not expose the near hemisphere to an
        // orthographic camera or cause a second sky evaluation per pixel.
        descriptor.primitive.cull_mode = Some(Face::Front);
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            // The sky vertex places the dome at reverse-Z depth zero. Only
            // untouched camera depth can pass, regardless of mesh extent.
            depth.depth_compare = Some(CompareFunction::GreaterEqual);
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Palette {
    zenith: Vec3,
    cloud: Vec3,
    stars: f32,
    daylight: f32,
}
impl Palette {
    fn at(second: u32) -> Self {
        let night = Self {
            zenith: Vec3::new(0.009, 0.018, 0.055),
            cloud: Vec3::new(0.13, 0.17, 0.27),
            stars: 1.0,
            daylight: 0.0,
        };
        let dawn = Self {
            zenith: Vec3::new(0.27, 0.48, 0.72),
            cloud: Vec3::new(0.98, 0.83, 0.65),
            stars: 0.0,
            daylight: 1.0,
        };
        let day = Self {
            zenith: Vec3::new(0.17, 0.42, 0.75),
            cloud: Vec3::new(0.97, 0.98, 1.0),
            stars: 0.0,
            daylight: 1.0,
        };
        let dusk = Self {
            zenith: Vec3::new(0.20, 0.24, 0.47),
            cloud: Vec3::new(0.94, 0.62, 0.45),
            stars: 0.10,
            daylight: 0.65,
        };
        let stops = [
            (0.0, night),
            (4.0, night),
            (6.0, dawn),
            (9.0, day),
            (15.0, day),
            (18.0, dusk),
            (20.0, night),
            (24.0, night),
        ];
        let hour = (second % 86_400) as f32 / 3600.0;
        let pair = stops.windows(2).find(|pair| hour < pair[1].0).unwrap();
        let t = (hour - pair[0].0) / (pair[1].0 - pair[0].0);
        let t = t * t * (3.0 - 2.0 * t);
        let (a, b) = (pair[0].1, pair[1].1);
        Self {
            zenith: a.zenith.lerp(b.zenith, t),
            cloud: a.cloud.lerp(b.cloud, t),
            stars: a.stars + (b.stars - a.stars) * t,
            daylight: a.daylight + (b.daylight - a.daylight) * t,
        }
    }
}
fn linear(rgb: Vec3) -> Vec4 {
    Color::srgb(rgb.x, rgb.y, rgb.z).to_linear().to_vec4()
}

/// Use the real grove drawings to select woodland haze. Open water, rooftops
/// and enclosed maps retain their ordinary sky, without a map-name allowlist.
pub(super) fn woodland_strength(frame: &VisualWorldFrame) -> f32 {
    if !frame.active || !outdoors(frame) || frame.tiles.is_empty() {
        return 0.0;
    }
    let mut trees = 0;
    for tile in &frame.tiles {
        let shape = crate::profile::shape_for_source(&tile.source);
        // Camera fog affects the whole scene. Keep every water-bearing frame
        // on its existing atmosphere; directional sky haze can still fill
        // the wooded shore without touching the sea or a pond.
        if shape == crate::profile::CellShape::Water {
            return 0.0;
        }
        trees += usize::from(is_tree(shape));
    }
    coverage_strength(trees as f32 / frame.tiles.len() as f32)
}

fn is_tree(shape: crate::profile::CellShape) -> bool {
    matches!(
        shape,
        crate::profile::CellShape::FacadeBand {
            solid: crate::profile::SolidKind::Tree,
            ..
        } | crate::profile::CellShape::RaisedTop {
            solid: crate::profile::SolidKind::Tree,
            ..
        }
    )
}

fn coverage_strength(coverage: f32) -> f32 {
    let t = ((coverage - 0.12) / 0.28).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Distance fog on actual woodland geometry retains the live horizon energy.
/// It does not paint vegetation or opaque sectors onto the sky.
pub(super) fn woodland_color(horizon: Color) -> Color {
    let rgb = horizon.to_linear().to_vec4().truncate();
    let energy = rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    Color::linear_rgb(energy * 0.20, energy * 0.30, energy * 0.26)
}
/// A single atmospheric extinction scalar from the live controller; legacy
/// render frames and enclosed spaces retain their existing appearance.
pub(super) fn front(frame:&VisualWorldFrame, weather:Option<&VisualOutdoorWeather>) -> Option<VisualSkyFront> {
    crate::minnesota::outdoors(&frame.map_id).then(||weather.and_then(|w|w.front)).flatten()
}
pub(super) fn cloud_cover(frame: &VisualWorldFrame, weather: Option<&VisualOutdoorWeather>) -> f32 {
    if crate::minnesota::outdoors(&frame.map_id) {
        forecast_cover(weather)
    } else {
        0.
    }
}

pub(super) fn forecast_cover(weather: Option<&VisualOutdoorWeather>) -> f32 {
    let precipitation = weather
        .and_then(|w| w.intensity)
        .map_or(0., |v| v.max_element().clamp(0., 1.));
    if weather.and_then(|w| w.front) == Some(VisualSkyFront::Mist) {
        precipitation.max(0.18)
    } else {
        precipitation
    }
}
/// Preserve the six-vector sky uniform layout. Mode marker is one, with a
/// fractional precipitation value and two non-overlapping actual-front bits.
fn sky_marker(weather: Option<&VisualOutdoorWeather>) -> f32 {
    let flags = match weather.and_then(|w| w.front) {
        Some(VisualSkyFront::Aurora) => 2.,
        Some(VisualSkyFront::Mist) => 4.,
        _ => 0.,
    };
    1. + forecast_cover(weather) + flags
}
/// Preserve the old +/- reduced-motion convention on actual water faces.
/// Only the rare native aurora forecast enables its reflected light.
pub(super) fn water_marker(frame:&VisualWorldFrame,weather:Option<&VisualOutdoorWeather>,reduced:bool)->f32 {
    if !crate::minnesota::outdoors(&frame.map_id){return 0.;}
    let aurora=front(frame,weather)==Some(VisualSkyFront::Aurora);
    let wet=weather.and_then(|w|w.intensity).is_some_and(|v|v.x>0.05);
    let magnitude=1.+cloud_cover(frame,weather)+if aurora{2.}else{0.}+if wet{4.}else{0.};
    if reduced {-magnitude}else{magnitude}
}

/// Neutralize horizon chroma toward cold, soft diffuse daylight. Preserve a
/// dim but readable nocturnal overcast instead of lifting midnight to noon.
pub(super) fn storm_color(color: Color, cover: f32) -> Color {
    let rgb = color.to_linear().to_vec4().truncate();
    let energy = rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let cloud = Vec3::new(0.88, 0.96, 1.08) * energy;
    let next = rgb.lerp(cloud, 0.68 * cover);
    Color::linear_rgb(next.x, next.y, next.z)
}

pub(super) fn environment_colors(second: u32) -> [Vec3; 3] {
    let palette = Palette::at(second);
    let cycle = DayCycle::at_seconds(second);
    let upper = linear(palette.zenith.lerp(palette.cloud, 0.18)).truncate();
    let horizon = cycle.horizon.to_linear().to_vec4().truncate();
    let ground = linear(Vec3::new(0.22, 0.20, 0.16)).truncate() * cycle.ambient_gain;
    [upper, horizon, ground]
}
fn material(second: u32, reduced_motion: bool) -> SkyMaterial {
    let palette = Palette::at(second);
    let cycle = DayCycle::at_seconds(second);
    SkyMaterial {
        center: Vec4::ZERO,
        skyline: Vec4::ZERO,
        zenith: linear(palette.zenith),
        horizon: cycle.horizon.to_linear().to_vec4(),
        cloud: linear(palette.cloud),
        sun: cycle.direction.normalize().extend(0.0),
        parameters: Vec4::new(if reduced_motion { 1.0 } else { 0.0 }, palette.stars, palette.daylight, 0.0),
    }
}
pub(super) fn register(app: &mut App) {
    load_internal_asset!(app, SHADER, "sky.wesl", Shader::from_wesl);
    app.add_plugins(MaterialPlugin::<SkyMaterial>::default())
        .add_systems(Update, crate::scene_setup::on_demand(setup))
        .add_systems(
            Update,
            sync.after(crate::sync_voxel_view)
                .after(crate::sync_voxel_atmosphere)
                .run_if(crate::can_refresh_field),
        );
    if !cfg!(target_arch = "wasm32") {
        app.add_systems(
            Update,
            battle::sync.after(crystal_render_api::WorldRenderSet::RenderSync),
        );
    }
}
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let mesh = meshes.add(Sphere::new(3000.0).mesh().uv(64, 32));
    let mut dome = |layer| {
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(material(12 * 3600, false))),
            Transform::default(),
            Visibility::Hidden,
            bevy::camera::visibility::RenderLayers::layer(layer),
            NotShadowCaster,
            NotShadowReceiver,
        )
    };
    commands.spawn((SkyDome, dome(VOXEL_RENDER_LAYER)));
    if !cfg!(target_arch = "wasm32") {
        // The field can still be visible while the first battle shot warms.
        commands.spawn((battle::BattleDome, dome(crate::battle_view::BATTLE_LAYER)));
    }
}
pub(super) fn outdoors(frame: &VisualWorldFrame) -> bool {
    // Minnesota's gym and laboratory sheets can mix outdoor and indoor
    // drawings. A moving camera must never turn the sky on by clipping a tree.
    if frame.map_id.starts_with("Mn") {
        return crate::minnesota::outdoors(&frame.map_id);
    }
    !crate::interior_cutaway::is_cave(frame)
        && frame.tiles.first().is_some_and(|tile| {
            !crate::interior::has_back_wall(&tile.source.tileset_id)
                || crate::interior::open_air_roof(&frame.map_id, &tile.source.tileset_id)
        })
}
fn sync(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    reduced: Option<Res<crate::ReducedMotion>>,
    clock: Option<Res<VisualWorldClock>>,
    period: Option<Res<VisualWorldLighting>>,
    weather: Option<Res<VisualOutdoorWeather>>,
    overview: Option<Res<crate::GuideOverviewCapture>>,
    cameras: Query<Ref<Transform>, (With<VoxelWorldCamera>, Without<SkyDome>)>,
    mut domes: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<SkyMaterial>,
        ),
        (With<SkyDome>, Without<VoxelWorldCamera>),
    >,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let visible = overview.is_none() && frame.active
        && settings.enabled
        && outdoors(&frame)
        && !matches!(period.as_deref(), Some(VisualWorldLighting::Dark));
    let second = clock
        .and_then(|clock| clock.seconds_of_day())
        .unwrap_or_else(|| match period.as_deref().copied().unwrap_or_default() {
            VisualWorldLighting::Morning => 6 * 3600,
            VisualWorldLighting::Night | VisualWorldLighting::Dark => 0,
            VisualWorldLighting::Day => 12 * 3600,
        });
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for (mut transform, mut visibility, handle) in &mut domes {
        let next = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
        if !visible {
            continue;
        }
        if transform.translation != camera.translation {
            transform.translation = camera.translation;
        }
        let scale = if crate::summit_vista::enabled(&frame) {
            Vec3::splat(5000. * crate::summit_vista::world_units(&frame) / 3000.)
        } else {
            Vec3::ONE
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
        // Camera center and elapsed animation are already in the engine's
        // view/global GPU uniforms. Only actual sky parameters need a
        // material upload; a stationary camera with an animated cloud deck
        // no longer dirties/reprepares this asset every frame.
        let mut sky = material(second, reduced.as_deref().is_some_and(|r| r.0));
        if crate::minnesota::outdoors(&frame.map_id) {
            sky.sun = crate::north_light::direction(second).normalize().extend(0.);
            northstar::apply(&mut sky, &frame, second);
            let cover = cloud_cover(&frame, weather.as_deref());
            sky.sun.w = sky_marker(weather.as_deref());
            let horizon = storm_color(DayCycle::at_seconds(second).horizon, cover);
            sky.horizon = horizon.to_linear().to_vec4().truncate().extend(sky.horizon.w);
            let amount = 0.92 + 0.08 * sky.cloud.w;
            // A yaw toward the far corner of the flat apron can otherwise
            // put its straight edge above the entire distant treeline.
            // Limit the dip by the eye's height above the water plane,
            // keeping distant ridges behind the last real crowns.
            let height = camera.translation.y.max(0.) / frame.tile_size.y.max(0.001);
            let dip = northstar::shore_dip(-camera.forward().y, amount);
            sky.parameters.w = dip.min(0.004 + height / 380.);
        } else if crate::summit_vista::enabled(&frame) {
            sky.parameters.w = 1.0;
        }
        update_material(&mut materials, handle, sky);
    }
}

fn update_material(
    materials: &mut Assets<SkyMaterial>,
    handle: &MeshMaterial3d<SkyMaterial>,
    sky: SkyMaterial,
) {
    if materials.get(&handle.0).is_some_and(|current| current != &sky)
        && let Some(mut current) = materials.get_mut(&handle.0)
    {
        *current = sky;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storm_extinction_is_live_outdoor_only_and_preserves_night_energy() {
        let mut frame = VisualWorldFrame { map_id: "MnDuluth".into(), ..Default::default() };
        let weather = VisualOutdoorWeather {
            intensity: Some(Vec2::new(0.2, 0.8)),
            ..Default::default()
        };
        assert_eq!(cloud_cover(&frame, Some(&weather)), 0.8);
        assert_eq!(cloud_cover(&frame, None), 0.);
        frame.map_id = "MnGrandRapidsLoggingMuseum".into();
        assert_eq!(cloud_cover(&frame, Some(&weather)), 0.);
        let dark = Color::linear_rgb(0.015, 0.025, 0.055);
        let next = storm_color(dark, 1.).to_linear().to_vec4().truncate();
        assert!(next.max_element() < 0.06);
        assert!(next.x > 0.015 && next.z < 0.055);
        assert_eq!(storm_color(dark, 0.).to_linear(), dark.to_linear());
    }
    #[test]
    fn sky_and_water_emit_aurora_only_for_the_real_local_front() {
        let frame=VisualWorldFrame {map_id:"MnRainyRiverIcefields".into(),..Default::default()};
        let mut weather = VisualOutdoorWeather {
            intensity: Some(Vec2::ZERO),
            front: Some(VisualSkyFront::Clear),
            ..Default::default()
        };
        assert_eq!(sky_marker(Some(&weather)),1.);
        assert_eq!(water_marker(&frame,Some(&weather),false),1.);
        weather.front=Some(VisualSkyFront::Aurora);
        assert_eq!(sky_marker(Some(&weather)),3.);
        assert_eq!(water_marker(&frame,Some(&weather),true),-3.);
        weather.front=Some(VisualSkyFront::Mist);
        assert!((sky_marker(Some(&weather))-5.18).abs()<0.001);
        assert!((water_marker(&frame,Some(&weather),false)-1.18).abs()<0.001);
    }
    fn grove_frame() -> VisualWorldFrame {
        let tile = crystal_render_api::VisualTile {
            column: 0,
            row: 0,
            priority: false,
            texture: Handle::default(),
            animation_frames: None,
            source: crystal_render_api::VisualTileSource {
                tileset_id: "johto_modern".into(),
                metatile_id: 5,
                subtile_column: 0,
                subtile_row: 0,
                tile_index: 0x1e,
            },
        };
        VisualWorldFrame {
            active: true,
            map_id: "AzaleaTown".into(),
            viewport_size: Vec2::new(160., 144.),
            tile_size: Vec2::splat(8.),
            grid_size: UVec2::splat(40),
            tiles: (0..1600)
                .map(|i| {
                    let mut tile = tile.clone();
                    tile.column = i % 40;
                    tile.row = i / 40;
                    tile
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn late_sky_has_no_depth_prepass_or_shadow_and_motion_is_gpu_owned() {
        let day=material(12*3600,false);
        let still=material(12*3600,true);
        assert_eq!(day.alpha_mode(), AlphaMode::Mask(0.5));
        assert!(!SkyMaterial::enable_prepass());
        assert!(!SkyMaterial::enable_shadows());
        assert_eq!(day.center, Vec4::ZERO);
        assert_eq!(day.parameters.x,0.0);
        assert_eq!(still.parameters.x,1.0);
        assert_eq!((day.parameters.y,day.parameters.z,day.parameters.w),(still.parameters.y,still.parameters.z,still.parameters.w));
        assert_eq!(day,material(12*3600,false));
    }

    #[test]
    fn sky_palette_does_not_depend_on_forest_coverage_water_or_viewport_origin() {
        let mut app = App::new();
        app.insert_resource(grove_frame())
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..Default::default()
            })
            .insert_resource(VisualWorldClock {
                minute_of_day: Some(720),
                second_of_minute: 0,
            })
            .init_resource::<Time>()
            .init_resource::<Assets<SkyMaterial>>()
            .add_systems(Update, sync);
        let eye = Vec3::new(20., 30., 40.);
        app.world_mut()
            .spawn((VoxelWorldCamera, Transform::from_translation(eye)));
        let handle = app
            .world_mut()
            .resource_mut::<Assets<SkyMaterial>>()
            .add(material(0, false));
        let dome = app
            .world_mut()
            .spawn((
                SkyDome,
                Transform::default(),
                Visibility::Hidden,
                MeshMaterial3d(handle.clone()),
            ))
            .id();
        let reference = material(12 * 3600, false);
        for scene in 0..4 {
            {
                let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
                frame.grid_origin += IVec2::new(4, -4);
                frame.terrain_revision += 1;
                for tile in &mut frame.tiles {
                    if (scene == 1 && tile.column >= 30) || scene == 2 {
                        tile.source.metatile_id = 0;
                        tile.source.tile_index = 0x14;
                    } else if scene == 3 {
                        tile.source.metatile_id = 0;
                        tile.source.tile_index = 0x01;
                    }
                }
            }
            app.update();
            assert_eq!(
                *app.world().get::<Visibility>(dome).unwrap(),
                Visibility::Visible
            );
            let actual = app
                .world()
                .resource::<Assets<SkyMaterial>>()
                .get(&handle)
                .unwrap();
            assert_eq!(
                actual, &reference,
                "trees must form the forest silhouette; the sky cannot synthesize dark backdrop sectors"
            );
        }
    }

    #[test]
    fn woodland_distance_fog_requires_source_trees_and_excludes_rooms() {
        let mut frame = grove_frame();
        assert_eq!(woodland_strength(&frame), 1.0);
        for tile in &mut frame.tiles[160..] {
            tile.source.metatile_id = 0;
            tile.source.tile_index = 5;
        }
        assert_eq!(
            woodland_strength(&frame),
            0.0,
            "a few garden trees are not forest"
        );
        for tile in &mut frame.tiles {
            tile.source.tileset_id = "house".into();
        }
        assert_eq!(woodland_strength(&frame), 0.0);
        frame = grove_frame();
        frame.active = false;
        assert_eq!(woodland_strength(&frame), 0.0);
    }

    #[test]
    fn forest_distance_fog_is_absent_and_clock_still_lights_the_sky() {
        use bevy::{anti_alias::fxaa::Fxaa,pbr::DistanceFog};
        let mut app = App::new();
        app.insert_resource(grove_frame())
            .insert_resource(VoxelViewSettings {enabled:true,..Default::default()})
            .insert_resource(VisualWorldClock {minute_of_day:Some(720),second_of_minute:0})
            .init_resource::<crate::live_profiles::LiveProfiles>()
            .add_systems(Update,crate::sync_voxel_atmosphere);
        let entity=app.world_mut().spawn((VoxelWorldCamera,Camera::default(),Fxaa::default())).id();
        for minute in [720,0] {
            app.world_mut().resource_mut::<VisualWorldClock>().minute_of_day=Some(minute);
            app.update();
            assert!(app.world().get::<DistanceFog>(entity).is_none());
            assert!(matches!(app.world().get::<Camera>(entity).unwrap().clear_color,
                bevy::camera::ClearColorConfig::Custom(color) if color==DayCycle::at(minute).horizon));
        }
        {
            let mut frame=app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.tiles[0].source.metatile_id=0;
            frame.tiles[0].source.tile_index=0x14;
            frame.terrain_revision+=1;
        }
        app.update();
        assert!(app.world().get::<DistanceFog>(entity).is_none());
        assert!(matches!(app.world().get::<Camera>(entity).unwrap().clear_color,
            bevy::camera::ClearColorConfig::Custom(color) if color==DayCycle::at(0).horizon));
        {
            let mut frame=app.world_mut().resource_mut::<VisualWorldFrame>();
            for tile in &mut frame.tiles {tile.source.tileset_id="house".into();}
            frame.terrain_revision+=1;
        }
        app.update();
        assert!(app.world().get::<DistanceFog>(entity).is_none());
    }

    #[test]
    fn distance_fog_stays_absent_in_clear_snow_rain_and_mist() {
        use bevy::{anti_alias::fxaa::Fxaa,pbr::DistanceFog};
        for map in ["Route26","Route29","MnWinona","MnR03C00R00"] {
            let mut frame=grove_frame();frame.map_id=map.into();
            let mut app=App::new();
            app.insert_resource(frame)
                .insert_resource(VoxelViewSettings{enabled:true,..Default::default()})
                .insert_resource(VisualOutdoorWeather {
                    intensity: Some(Vec2::ZERO),
                    front: Some(VisualSkyFront::Clear),
                    ..Default::default()
                })
                .init_resource::<crate::live_profiles::LiveProfiles>()
                .add_systems(Update,crate::sync_voxel_atmosphere);
            let camera=app.world_mut().spawn((Camera::default(),Fxaa::default(),VoxelWorldCamera)).id();
            for (rain,snow,front) in [(0.,0.,VisualSkyFront::Clear),(0.,1.,VisualSkyFront::Clear),
                (1.,0.,VisualSkyFront::Clear),(0.,0.,VisualSkyFront::Mist)] {
                app.world_mut().insert_resource(VisualOutdoorWeather {
                    intensity: Some(Vec2::new(rain, snow)),
                    front: Some(front),
                    ..Default::default()
                });
                app.update();
                assert!(app.world().get::<DistanceFog>(camera).is_none(),"{map} haze");
                assert!(matches!(app.world().get::<Camera>(camera).unwrap().clear_color,
                    bevy::camera::ClearColorConfig::Custom(_)));
            }
        }
        let terrain=include_str!("voxel_surface.wesl");
        assert!(!terrain.contains("shaded = mix(shaded, vapor"),"no second material haze layer");
    }

    #[test]
    fn skybox_is_continuous_and_stars_fade_before_daylight() {
        assert_eq!(Palette::at(0).stars, 1.0);
        assert_eq!(Palette::at(6 * 3600).stars, 0.0);
        assert!(Palette::at(19 * 3600).stars > Palette::at(18 * 3600).stars);
        for second in 1..=86_400 {
            let (a, b) = (Palette::at(second - 1), Palette::at(second));
            assert!(a.zenith.distance(b.zenith) < 0.001);
            assert!((a.stars - b.stars).abs() < 0.001);
        }
    }
    #[test]
    fn skybox_follows_camera_and_hides_in_caves_and_interiors() {
        let mut app = App::new();
        app.init_resource::<VisualWorldFrame>()
            .init_resource::<VisualWorldClock>()
            .init_resource::<Time>()
            .init_resource::<Assets<SkyMaterial>>()
            .insert_resource(VoxelViewSettings {
                enabled: true,
                ..Default::default()
            })
            .add_systems(Update, sync);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<SkyMaterial>>()
            .add(material(0, false));
        let camera = app
            .world_mut()
            .spawn((VoxelWorldCamera, Transform::from_xyz(20.0, 30.0, 40.0)))
            .id();
        let dome = app
            .world_mut()
            .spawn((
                SkyDome,
                Transform::default(),
                Visibility::Hidden,
                MeshMaterial3d(handle.clone()),
            ))
            .id();
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.active = true;
            frame.tiles = vec![crystal_render_api::VisualTile {
                column: 0,
                row: 0,
                priority: false,
                texture: Handle::default(),
                animation_frames: None,
                source: crystal_render_api::VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 0,
                    subtile_column: 0,
                    subtile_row: 0,
                    tile_index: 0,
                },
            }];
        }
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(dome).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            app.world().get::<Transform>(dome).unwrap().translation,
            app.world().get::<Transform>(camera).unwrap().translation
        );
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.tiles[0].source.tileset_id = "cave".into();
        }
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(dome).unwrap(),
            Visibility::Hidden
        );
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.tiles[0].source.tileset_id = "house".into();
        }
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(dome).unwrap(),
            Visibility::Hidden
        );
        for (map, atlas) in [
            ("CeladonMansionRoof", "mansion"),
            ("GoldenrodDeptStoreRoof", "mart"),
            ("TinTowerRoof", "tower"),
        ] {
            {
                let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
                frame.map_id = map.into();
                frame.tiles[0].source.tileset_id = atlas.into();
            }
            app.update();
            assert_eq!(
                *app.world().get::<Visibility>(dome).unwrap(),
                Visibility::Visible,
                "{map}"
            );
        }
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.map_id = "CeladonMansionRoofHouse".into();
            frame.tiles[0].source.tileset_id = "mansion".into();
        }
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(dome).unwrap(),
            Visibility::Hidden
        );
    }
}
