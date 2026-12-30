//! Small procedural reflection/irradiance maps derived from the visible sky.
//! Persistent handles and a five-minute lighting key bound allocations/uploads.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageSamplerDescriptor},
    light::EnvironmentMapLight,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};
use crystal_render_api::{
    VisualOutdoorWeather, VisualWorldClock, VisualWorldFrame, VisualWorldLighting, WorldRenderSet,
};

use crate::sky::{self, BattleSky};

// The procedural pixels describe normalized sky colors. StandardMaterial
// consumes environment radiance in cd/m² before camera exposure; intensity 1
// leaves its unlit sides almost black beside the 3000-lux world sun.
const SKY_RADIANCE_CD_M2: f32 = 600.0;

#[derive(Clone, Copy, PartialEq, Eq)]
struct EnvironmentKey {
    interval: u32,
    overcast: u8,
    /// Quantized coverage of snow and open lake along connected shorelines.
    ground: Option<[u8; 2]>,
}

impl EnvironmentKey {
    fn new(second: u32, cover: f32, landscape: Option<Vec3>) -> Self {
        let level = |v: f32| (v.clamp(0., 1.) * 4.).round() as u8;
        Self {
            interval: second / 300,
            overcast: level(cover),
            ground: landscape.map(|area| [level(area.x), level(area.y)]),
        }
    }

    fn colors(self) -> [Vec3; 3] {
        let mut colors = sky::environment_colors(self.interval * 300);
        let storm = f32::from(self.overcast) / 4.;
        if storm > 0. {
            for color in &mut colors[..2] {
                let neutral = sky::storm_color(Color::linear_rgb(color.x, color.y, color.z), storm);
                *color = neutral.to_linear().to_vec4().truncate();
            }
            colors[0] = colors[0].lerp(colors[1], 0.40 * storm);
        }
        if let Some([snow, shore]) = self.ground {
            // A downward reflection sees the ground illuminated by the sky.
            // Keep sunset warmth and avoid a white underlight at midnight.
            let incident = colors[1].lerp(colors[0], 0.4);
            let lake = incident * Vec3::new(0.095, 0.19, 0.27);
            let ice = incident * Vec3::new(0.48, 0.54, 0.61);
            colors[2] = colors[2]
                .lerp(lake, f32::from(shore) * 0.18)
                .lerp(ice, f32::from(snow) * 0.25);
        }
        colors
    }
}

#[derive(Resource, Default)]
struct EnvironmentCache {
    key: Option<EnvironmentKey>,
    diffuse: Handle<Image>,
    specular: Handle<Image>,
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<EnvironmentCache>().add_systems(
        Update,
        sync.after(crate::sync_voxel_atmosphere)
            .after(WorldRenderSet::RenderSync)
            .run_if(crate::scene_setup::requested)
            .run_if(crate::can_refresh_field),
    );
}

fn sync(
    mut commands: Commands,
    frame: Res<VisualWorldFrame>,
    clock: Option<Res<VisualWorldClock>>,
    lighting: Option<Res<VisualWorldLighting>>,
    weather: Option<Res<VisualOutdoorWeather>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<EnvironmentCache>,
    mut cameras: Query<
        (Entity, Option<&mut EnvironmentMapLight>, Option<&BattleSky>),
        Or<(With<crate::VoxelWorldCamera>, With<BattleSky>)>,
    >,
) {
    if !crate::render_quality::requested().materials() {
        return;
    }
    let battle = cameras.iter().find_map(|(_, _, view)| {
        let view = view?;
        Some((view.second?, view.landscape))
    });
    let second = battle
        .map(|(second, _)| second)
        .or_else(|| clock.as_deref().and_then(|clock| clock.seconds_of_day()))
        .unwrap_or_else(|| match lighting.as_deref() {
            Some(VisualWorldLighting::Morning) => 7 * 3600,
            Some(VisualWorldLighting::Night | VisualWorldLighting::Dark) => 22 * 3600,
            _ => 12 * 3600,
        });
    // Quantize live precipitation into four change thresholds instead of
    // regenerating all cube faces on every controller intensity change.
    let landscape = if frame.active && crate::minnesota::outdoors(&frame.map_id) {
        // A warming arena can coexist with a visible field. Keep the field's
        // exact connected-map blend until ownership of the image changes.
        Some(sky::landscape(&frame))
    } else {
        battle.map(|(_, area)| area)
    };
    let cover = if landscape.is_some() {
        sky::forecast_cover(weather.as_deref())
    } else {
        0.
    };
    let key = EnvironmentKey::new(second, cover, landscape);
    if cache.key != Some(key) {
        let colors = key.colors();
        let storm = f32::from(key.overcast) / 4.;
        let diffuse = cubemap(colors, 8, 1, true);
        // Reflection directions use the exact same traveling Minnesota
        // key as the actual sun and visible sky. Diffuse irradiance retains
        // its established broad normalization; sharp directional detail is
        // restricted to glossy roughness mips and modeled exterior surfaces.
        let specular = if key.ground.is_some() {
            cubemap_directional(colors, 64, 7, false,
                Some(ReflectionSky::at(key.interval * 300, storm)))
        } else {
            cubemap(colors, 32, 6, false)
        };
        if cache.key.is_none() {
            cache.diffuse = images.add(diffuse);
            cache.specular = images.add(specular);
        } else {
            images
                .insert(cache.diffuse.id(), diffuse)
                .expect("retained environment image handle");
            images
                .insert(cache.specular.id(), specular)
                .expect("retained environment image handle");
        }
        cache.key = Some(key);
    }
    let interior = if frame.map_id.starts_with("Mn") {
        !crate::minnesota::outdoors(&frame.map_id)
    } else {
        crate::interior_cutaway::is_cave(&frame) || frame.tiles.first().is_some_and(|t| {
            crate::interior::has_back_wall(&t.source.tileset_id)
                && !crate::interior::open_air_roof(&frame.map_id, &t.source.tileset_id)
        })
    };
    let field_light = if interior || matches!(lighting.as_deref(), Some(VisualWorldLighting::Dark)) {
        0.0
    } else {
        SKY_RADIANCE_CD_M2
    };
    for (entity, light, arena) in &mut cameras {
        // Only the main outdoor arena shares the probe. The isolated actor
        // captures and mask cameras have no BattleSky component.
        let intensity = match arena {
            Some(view) if view.second.is_some() => SKY_RADIANCE_CD_M2,
            Some(_) => {
                if light.is_some() {
                    commands.entity(entity).remove::<EnvironmentMapLight>();
                }
                continue;
            }
            None => field_light,
        };
        if let Some(mut light) = light {
            if light.intensity != intensity {
                light.intensity = intensity;
            }
        } else {
            commands.entity(entity).insert(EnvironmentMapLight {
                diffuse_map: cache.diffuse.clone(),
                specular_map: cache.specular.clone(),
                intensity,
                ..default()
            });
        }
    }
}

/// Cube-face directions use the WebGPU +/-X, +/-Y, +/-Z convention. A continuous
/// height field avoids seams; roughness levels analytically broaden the sky /
/// horizon / ground lobes rather than simply shrinking sharp sky texels.
fn direction(face: u32, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    }
    .normalize()
}
#[derive(Clone, Copy)]
struct ReflectionSky {
    light: Vec3,
    daylight: f32,
    storm: f32,
}
impl ReflectionSky {
    fn at(second: u32, storm: f32) -> Self {
        let hour = (second % 86_400) as f32 / 3600.0;
        let daylight = ((hour - 4.0).min(20.0 - hour) / 2.0).clamp(0.0, 1.0);
        Self {
            light: crate::north_light::direction(second).normalize(),
            daylight: daylight * daylight * (3.0 - 2.0 * daylight),
            storm: storm.clamp(0.0, 1.0),
        }
    }
    fn color(self, base: Vec3, n: Vec3, roughness: f32) -> Vec3 {
        let upper = n.y.max(0.0);
        let facet = n.dot(self.light).max(0.0);
        let visibility = (1.0 - self.storm * 0.94) * (1.0 - roughness * roughness);
        // The specular source has finite angular extent. Broad rough mips
        // retain sky energy, avoiding a white pinpoint in matte bark/cloth.
        let halo = facet.powf(18.0 - 15.0 * roughness);
        let disc = facet.powf(210.0 - 187.0 * roughness);
        let key = Vec3::new(0.46, 0.28, 0.103) * self.daylight
            + Vec3::new(0.025, 0.038, 0.081) * (1.0 - self.daylight);
        // Angular banks give glass and water broad differentiated reflections
        // at the horizon instead of a directionless cyan stripe. Only the
        // low-frequency envelope is cached, not animated cloud silhouettes.
        let plane = Vec2::new(n.x, n.z) / (0.16 + upper);
        let density = (0.52 + 0.22 * (plane.x * 2.3 + plane.y * 1.1).sin()
            + 0.16 * (plane.y * 3.7 - plane.x * 0.87).sin()
            + self.storm * 0.20).clamp(0.0, 1.0);
        let cloud = (density - 0.52).max(0.0) * (1.0 - roughness)
            * (upper * 4.0).clamp(0.0, 1.0);
        let cloud_color = Vec3::new(0.67, 0.72, 0.79) * (0.045 + 0.75 * self.daylight);
        let sky = base.lerp(cloud_color, cloud * 0.72);
        (sky + key * (halo * 0.30 + disc * 0.58) * visibility
            * (upper * 8.0).clamp(0.0, 1.0)).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

fn cubemap(colors: [Vec3; 3], size: u32, levels: u32, diffuse: bool) -> Image {
    cubemap_directional(colors, size, levels, diffuse, None)
}
fn cubemap_directional(colors: [Vec3; 3], size: u32, levels: u32, diffuse: bool, sky: Option<ReflectionSky>) -> Image {
    let mut pixels = Vec::new();
    let average = (colors[0] + colors[1] * 2.0 + colors[2]) * 0.25;
    // Image's default LayerMajor order stores each face's complete mip chain.
    for face in 0..6 {
        for level in 0..levels {
            let width = (size >> level).max(1);
            let roughness = if diffuse {
                0.8
            } else {
                level as f32 / (levels - 1).max(1) as f32
            };
            for y in 0..width {
                for x in 0..width {
                    let n = direction(
                        face,
                        (x as f32 + 0.5) / width as f32 * 2.0 - 1.0,
                        (y as f32 + 0.5) / width as f32 * 2.0 - 1.0,
                    );
                    let height = n.y;
                    let color = if height >= 0.0 {
                        colors[1].lerp(colors[0], height.sqrt())
                    } else {
                        colors[1].lerp(colors[2], (-height).sqrt())
                    };
                    let mut color = color.lerp(average, roughness * roughness * 0.65);
                    if let Some(sky) = sky.filter(|_| !diffuse && height > 0.0) {
                        color = sky.color(color, n, roughness);
                    }
                    let srgb = Color::linear_rgb(color.x, color.y, color.z).to_srgba();
                    pixels.extend(srgb.to_u8_array());
                }
            }
        }
    }
    // The payload includes every mip, while Image::new validates only the
    // base level. Install the complete payload after its mip count is known.
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(pixels);
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_changes_reuse_two_images_and_fixed_darkness_disables_sky_light() {
        let mut app = App::new();
        app.init_resource::<VisualWorldFrame>()
            .init_resource::<VisualWorldClock>()
            .init_resource::<VisualWorldLighting>()
            .init_resource::<Assets<Image>>()
            .init_resource::<EnvironmentCache>()
            .add_systems(Update, sync);
        let camera = app.world_mut().spawn(crate::VoxelWorldCamera).id();
        let frame = app.world().resource::<VisualWorldFrame>().clone();
        app.world_mut()
            .resource_mut::<VisualWorldClock>()
            .minute_of_day = Some(720);
        app.update();
        let original = app
            .world()
            .get::<EnvironmentMapLight>(camera)
            .unwrap()
            .clone();
        for minute in [721, 722, 730, 1320] {
            app.world_mut()
                .resource_mut::<VisualWorldClock>()
                .minute_of_day = Some(minute);
            app.update();
            let light = app.world().get::<EnvironmentMapLight>(camera).unwrap();
            assert_eq!(light.diffuse_map, original.diffuse_map);
            assert_eq!(light.specular_map, original.specular_map);
            assert_eq!(app.world().resource::<Assets<Image>>().len(), 2);
            assert_eq!(*app.world().resource::<VisualWorldFrame>(), frame);
        }
        *app.world_mut().resource_mut::<VisualWorldLighting>() = VisualWorldLighting::Dark;
        app.update();
        assert_eq!(
            app.world()
                .get::<EnvironmentMapLight>(camera)
                .unwrap()
                .intensity,
            0.0
        );
        *app.world_mut().resource_mut::<VisualWorldLighting>() = VisualWorldLighting::Day;
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.map_id = "CeladonMansionRoof".into();
            frame.tiles = vec![crystal_render_api::VisualTile {
                column: 0,
                row: 0,
                texture: Handle::default(),
                priority: false,
                animation_frames: None,
                source: crystal_render_api::VisualTileSource {
                    tileset_id: "mansion".into(),
                    metatile_id: 0,
                    subtile_column: 0,
                    subtile_row: 0,
                    tile_index: 0,
                },
            }];
        }
        app.update();
        assert_eq!(
            app.world()
                .get::<EnvironmentMapLight>(camera)
                .unwrap()
                .intensity,
            SKY_RADIANCE_CD_M2,
            "an open rooftop receives the same clock-driven sky reflections"
        );
        app.world_mut().resource_mut::<VisualWorldFrame>().map_id =
            "CeladonMansionRoofHouse".into();
        app.update();
        assert_eq!(
            app.world()
                .get::<EnvironmentMapLight>(camera)
                .unwrap()
                .intensity,
            0.0,
            "the enclosed rooftop house must not inherit the outdoor environment"
        );
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 2);
    }
    #[test]
    fn reflection_maps_have_all_faces_mips_and_follow_visible_daylight() {
        let colors = crate::sky::environment_colors(12 * 3600);
        let day = cubemap(colors, 32, 6, false);
        let bytes_per_face = (0..6)
            .map(|l| ((32 >> l) * (32 >> l) * 4) as usize)
            .sum::<usize>();
        assert_eq!(day.data.as_ref().unwrap().len(), bytes_per_face * 6);
        assert_eq!(day.texture_descriptor.mip_level_count, 6);
        assert_eq!(
            day.texture_view_descriptor.unwrap().dimension,
            Some(TextureViewDimension::Cube)
        );
        let night = crate::sky::environment_colors(22 * 3600);
        assert!(colors[0].length() > night[0].length() * 2.0);
        // No face contains uninitialised black/transparent padding.
        assert!(
            day.data
                .as_ref()
                .unwrap()
                .chunks_exact(4)
                .all(|p| p[3] == 255)
        );
    }
    #[test]
    fn stored_sky_fill_has_daylight_energy_without_replacing_the_sun_or_night() {
        // Decode the actual stored sRGB diffuse pixels, rather than accepting
        // a large intensity number as proof of useful indirect illumination.
        let rear_fill = |second| {
            let image = cubemap(crate::sky::environment_colors(second), 8, 1, true);
            let pixels = image.data.as_ref().unwrap();
            let offset = (5 * 8 * 8 + 4 * 8 + 4) * 4;
            let rgb = Color::srgba_u8(pixels[offset], pixels[offset + 1], pixels[offset + 2], 255)
                .to_linear();
            Vec3::new(rgb.red, rgb.green, rgb.blue).dot(Vec3::new(0.2126, 0.7152, 0.0722))
                * SKY_RADIANCE_CD_M2
        };
        let noon = rear_fill(12 * 3600);
        let direct = 3000.0 / std::f32::consts::PI;
        assert!(
            (0.18..0.45).contains(&(noon / direct)),
            "sky fill must reveal a sun-facing-away surface while retaining directional volume: {noon}"
        );
        assert!(
            rear_fill(22 * 3600) < noon * 0.08,
            "the real night sky must remain much darker than daylight"
        );
        assert!(rear_fill(6 * 3600) > rear_fill(4 * 3600));
    }
    #[test]
    fn modeled_reflections_follow_actual_key_and_overcast_damps_its_glint() {
        let sun = ReflectionSky::at(12 * 3600, 0.0);
        let storm = ReflectionSky::at(12 * 3600, 1.0);
        let night = ReflectionSky::at(0, 0.0);
        let base = Vec3::splat(0.2);
        let opposite = Vec3::new(-sun.light.x, sun.light.y, -sun.light.z);
        assert_eq!(sun.light, crate::north_light::direction(12 * 3600).normalize());
        assert!(sun.color(base, sun.light, 0.0).length() >
            sun.color(base, opposite, 0.0).length() * 1.2);
        assert!(sun.color(base, sun.light, 0.0).length() >
            storm.color(base, sun.light, 0.0).length() * 1.12);
        assert_eq!(sun.color(base, sun.light, 1.0), base);
        assert_eq!(night.daylight, 0.0);
        let image = cubemap_directional([base; 3], 64, 7, false, Some(sun));
        assert_eq!(image.texture_descriptor.mip_level_count, 7);
        assert_eq!(image.data.unwrap().len(), 6 * 4 * (0..7).map(|m| (64 >> m) * (64 >> m)).sum::<usize>());
    }
    #[test]
    fn cubemap_face_axes_and_edges_agree() {
        assert_eq!(direction(2, 0.0, 0.0), Vec3::Y);
        assert_eq!(direction(3, 0.0, 0.0), Vec3::NEG_Y);
        assert_eq!(direction(0, -1.0, 0.0), direction(4, 1.0, 0.0));
        assert_eq!(direction(4, 0.0, -1.0), direction(2, 0.0, 1.0));
    }
}
