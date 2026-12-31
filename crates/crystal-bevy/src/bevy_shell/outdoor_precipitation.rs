//! A bounded precipitation layer below the field and battle interface.
use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::image::ImageSampler;
use bevy::prelude::{
    Assets, Color, Commands, Component, Handle, Image, Local, Projection, Quat, Query, Res, ResMut,
    Sprite, Time, Transform, Vec2, Visibility, With, Without,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_core::battle::damage::Weather as BattleWeather;
use crystal_core::northstar::weather::{Season, Weather as Front};
use crystal_core::state::GameState;
use crystal_render_api::snowfall;
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, FixedBattleCanvasMarker, MainCameraMarker, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH,
    RenderedViewport, RuntimeTickTimer, TILE_SIZE, outdoor_weather_policy,
    outdoor_weather_policy::Weather, visible_overworld_camera_offset,
};

const SNOWFLAKES: usize = 112;
const RAINDROPS: usize = 80;
const CLASSIC_BATTLE_PARTICLES: usize = 24;

fn snowflake() -> Image {
    let mut image = Image::new(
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
    image.sampler = ImageSampler::linear();
    image
}

#[derive(Component)]
pub(super) struct Particle {
    index: usize,
    rain: bool,
}

#[derive(Component)]
pub(super) struct CloudShade;

type ShadeSprites<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (With<CloudShade>, Without<Particle>),
>;

#[derive(SystemParam)]
pub(super) struct WeatherView<'w, 's> {
    rendered: Res<'w, RenderedViewport>,
    time: Res<'w, Time>,
    timer: Res<'w, RuntimeTickTimer>,
    cameras: Query<'w, 's, &'static Projection, With<MainCameraMarker>>,
    battle_canvas: Query<'w, 's, (), With<FixedBattleCanvasMarker>>,
    #[cfg(feature = "fullscreen-scaling")]
    world_root: Query<
        'w,
        's,
        &'static Transform,
        (
            With<super::FullscreenWorldRoot>,
            Without<Particle>,
            Without<CloudShade>,
        ),
    >,
    #[cfg(feature = "voxel-view")]
    settings: Option<Res<'w, crystal_voxel_view::VoxelViewSettings>>,
    #[cfg(feature = "voxel-view")]
    world_view: Option<Res<'w, crystal_voxel_view::VoxelViewStatus>>,
    #[cfg(feature = "voxel-view")]
    battle_view: Option<Res<'w, crystal_voxel_view::BattleViewStatus>>,
}

/// A move replaces both the local precipitation and its visible sky front.
pub(super) fn battle_weather(snapshot: &RuntimeShellSnapshot, state: &GameState) -> Option<Weather> {
    snapshot.battle.as_ref()?;
    let combat = state.script_runtime.active_battle_combat.as_ref()?;
    match combat.weather {
        BattleWeather::Rain => Some(Weather { rain: 1.0, snow: 0.0 }),
        BattleWeather::Sun | BattleWeather::Sandstorm => Some(Weather::default()),
        BattleWeather::None => None,
    }
}

pub(super) fn scene_weather(snapshot: &RuntimeShellSnapshot, state: &GameState) -> Weather {
    let world = &snapshot.overworld;
    if !world.map_name.starts_with("Mn") {
        return Weather::default();
    }
    if let Some(weather) = battle_weather(snapshot, state) {
        return weather;
    }
    let Some(map) = snapshot.maps.iter().find(|m| m.map_name == world.map_name) else {
        return Weather::default();
    };
    let environment = map
        .attributes
        .environment
        .as_deref()
        .or_else(|| map.metadata.as_ref().map(|m| m.environment.as_str()))
        .unwrap_or_default();
    outdoor_weather_policy::sample(&world.map_name, environment, &state.time)
}

fn position(
    index: usize,
    seconds: f32,
    extent: Vec2,
    snow: Option<&snowfall::Flake>,
    scroll_fall: f32,
) -> Vec2 {
    let phase = index as f32 * 2.399_963;
    let (drift, fall) = if let Some(flake) = snow {
        (
            seconds * (5.0 + flake.size * 9.0) + flake.sway,
            seconds * (24.0 + flake.size * 48.0 + phase.sin() * 4.0) + flake.eddy,
        )
    } else {
        (
            seconds * 22.0 + phase.sin() * 4.0,
            seconds * (180.0 + (index % 5) as f32 * 7.0) + scroll_fall,
        )
    };
    wrap(index, drift, fall, extent)
}

fn wrap(index: usize, drift: f32, fall: f32, extent: Vec2) -> Vec2 {
    let x = ((index * 73 % 257) as f32 / 257.0 * extent.x + drift).rem_euclid(extent.x);
    let y = ((index * 47 % 251) as f32 / 251.0 * extent.y + fall).rem_euclid(extent.y);
    Vec2::new(x - extent.x * 0.5, extent.y * 0.5 - y)
}

#[derive(Default)]
pub(super) struct ScrollSample {
    map: Option<String>,
    camera_y: f32,
    scale: f32,
}

impl ScrollSample {
    fn downward_world_motion(&mut self, map: Option<&str>, camera_y: f32, scale: f32) -> f32 {
        let motion = if self.map.as_deref() == map && self.scale == scale {
            // Map coordinates grow southward; a decreasing camera coordinate
            // moves the ground down in the screen's upward-positive space.
            (self.camera_y - camera_y).max(0.0) * scale
        } else {
            0.0
        };
        if self.map.as_deref() != map {
            self.map = map.map(str::to_owned);
        }
        self.camera_y = camera_y;
        self.scale = scale;
        motion
    }
}

pub(super) fn animate(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    view: WeatherView,
    images: Option<ResMut<Assets<Image>>>,
    mut flake: Local<Option<Handle<Image>>>,
    mut scroll_fall: Local<f32>,
    mut previous_scroll: Local<ScrollSample>,
    mut particles: Query<
        (&Particle, &mut Transform, &mut Visibility, &mut Sprite),
        Without<CloudShade>,
    >,
    mut shade: ShadeSprites,
) {
    let crystal = flake.get_or_insert_with(|| {
        for (rain, count) in [(false, SNOWFLAKES), (true, RAINDROPS)] {
            for index in 0..count {
                commands.spawn((
                    Particle { index, rain },
                    Sprite::default(),
                    Transform::default(),
                    Visibility::Hidden,
                ));
            }
        }
        commands.spawn((
            CloudShade,
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
        ));
        images
            .map(|mut images| images.add(snowflake()))
            .unwrap_or_default()
    });
    #[cfg(feature = "voxel-view")]
    let native = view.rendered.classic_field_visible || view.settings.as_deref().is_none_or(|s| !s.enabled)
        || !view.world_view.as_deref().is_some_and(|s| s.active);
    #[cfg(not(feature = "voxel-view"))]
    let native = true;
    #[cfg(feature = "fullscreen-scaling")]
    let battle_presented = super::fullscreen_battle_active(&shell);
    #[cfg(not(feature = "fullscreen-scaling"))]
    let battle_presented = shell.battle_lcd_animation_active
        || shell
            .battle_message_scene
            .as_ref()
            .is_some_and(|scene| scene.battle.is_some());
    let battle = !view.battle_canvas.is_empty();
    // RTC updates retain the map snapshot. Read the live clock even while
    // standing still, without taking another snapshot or ticking the game.
    let mut weather = Weather::default();
    let mut field_sky = None;
    if !view.rendered.title_active
        && shell.visible_battle_transition.is_none()
        && !super::retained_field_fullscreen_active(&shell)
        && (battle || !battle_presented)
        && let Some((revision, snapshot)) = &shell.cached_snapshot
        && *revision == shell.snapshot_revision
        && snapshot.battle.is_some() == battle
        && view.rendered.map_name.as_deref() == Some(&snapshot.overworld.map_name)
    {
        weather = scene_weather(snapshot, shell.shell.session().state());
        if native && !battle && snapshot.overworld.map_name.starts_with("Mn")
            && snapshot.maps.iter().find(|m|m.map_name==snapshot.overworld.map_name)
                .is_some_and(|m|matches!(m.attributes.environment.as_deref(),Some("ROUTE" | "TOWN" | "FOREST"))) {
            field_sky = Some(outdoor_weather_policy::sky(
                &snapshot.overworld.map_name,
                &shell.shell.session().state().time,
            ));
        }
        #[cfg(feature = "voxel-view")]
        if (!battle && !native)
            || (battle && view.battle_view.as_deref().is_some_and(|s| s.spatial_weather))
        {
            // A requested view may still be warming its target. Hand off
            // only once the corresponding 3D camera owns this presentation.
            weather = Weather::default();
        }
    }
    let extent = view
        .cameras
        .single()
        .ok()
        .and_then(|p| match p {
            Projection::Orthographic(p) => Some(p.area.size()),
            _ => None,
        })
        .filter(|size| size.min_element() > 0.0)
        .unwrap_or(Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT));
    #[cfg(feature = "voxel-view")]
    let classic_battle = battle && !view.battle_view.is_some_and(|status| status.active);
    #[cfg(not(feature = "voxel-view"))]
    let classic_battle = battle;
    #[cfg(not(feature = "fullscreen-scaling"))]
    let extent = if classic_battle {
        Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)
    } else {
        extent
    };
    // The lower six LCD rows belong to the command panel. The immersive
    // camera fills the entire window and draws its own HUD above this layer.
    let center = if classic_battle {
        Vec2::new(0.0, extent.y / 6.0)
    } else {
        Vec2::ZERO
    };
    let extent = extent - center * 2.0;
    let depth = if battle { 2.8 } else { 2.65 };
    #[cfg(feature = "fullscreen-scaling")]
    let world_scale = view.world_root.single().map_or(1.0, |root| root.scale.y);
    #[cfg(not(feature = "fullscreen-scaling"))]
    let world_scale = 1.0;
    let camera_offset =
        visible_overworld_camera_offset(&view.rendered, &shell, view.timer.presentation_subframe());
    let camera_y = view
        .rendered
        .viewport_origin
        .map_or(0.0, |(_, y)| f32::from(y) * TILE_SIZE + camera_offset.y);
    let map = view
        .rendered
        .viewport_origin
        .and(view.rendered.map_name.as_deref());
    let world_motion = previous_scroll.downward_world_motion(map, camera_y, world_scale);
    *scroll_fall = (*scroll_fall + world_motion).rem_euclid(extent.y);
    let still=super::northstar_opening::prefers_reduced_motion();
    let seconds=if still {0.0}else{view.time.elapsed_secs()};
    let aurora=field_sky.is_some_and(|s|s.weather==Front::Aurora);
    let leaves=field_sky.is_some_and(|s|s.season==Season::Autumn);
    for (particle, mut transform, mut visibility, mut sprite) in &mut particles {
        // Reuse the tops of the two particle pools. Set size and rotation on
        // every change of role, including when the battle HUD takes over.
        if aurora && particle.rain && particle.index<60 {
            let u=particle.index as f32/59.0;
            let crest=(u*10.+seconds*0.55).sin()+0.45*(u*18.-seconds*0.29).cos();
            let h=extent.y*(0.14+0.05*crest);
            let x=center.x+extent.x*(u-0.5);
            *transform=Transform::from_xyz(x,center.y+extent.y*0.5-h*0.5,depth-0.1);
            *visibility=Visibility::Visible;
            sprite.custom_size=Some(Vec2::new(extent.x/58.0,h));
            sprite.color=Color::srgba(0.31+0.12*crest,0.86,0.93,0.16+0.06*crest);
            continue;
        }
        if leaves && !particle.rain && particle.index<16 && weather.snow==0.0 {
            let phase=particle.index as f32*4.3+seconds*1.6;
            let sway = (particle.index as f32 * 2.399_963).sin();
            let drift = seconds * 0.65 * (3.0 + sway) + sway * 4.0;
            let fall = seconds * 0.65 * (13.0 + (particle.index % 5) as f32);
            let at = center + wrap(particle.index, drift, fall, extent)
                + Vec2::new(phase.sin()*12.0,phase.cos()*3.0);
            *transform=Transform::from_xyz(at.x,at.y,depth).with_rotation(Quat::from_rotation_z(phase.sin()));
            *visibility=Visibility::Visible;
            sprite.image = Handle::default();
            sprite.custom_size=Some(Vec2::new(7.,4.));
            sprite.color=Color::srgba(0.97,if particle.index%2==0 {0.48}else{0.76},0.16,0.85);
            continue;
        }
        let strength = if particle.rain {
            weather.rain
        } else {
            weather.snow
        };
        let visible =
            strength > 0.0 && (!classic_battle || particle.index < CLASSIC_BATTLE_PARTICLES);
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if visible {
            let snow = (!particle.rain).then(|| snowfall::flake(particle.index, seconds));
            let (size, angle, opacity) = if let Some(flake) = &snow {
                if sprite.image.id() != crystal.id() {
                    sprite.image.clone_from(crystal);
                }
                let diameter = 4.5 + 12.0 * flake.size.powi(2);
                (
                    Vec2::new(diameter * flake.width, diameter),
                    flake.angle,
                    (0.54 + 0.46 * flake.size) * flake.light,
                )
            } else {
                (Vec2::new(3.0, 16.0), -0.15, 0.72)
            };
            sprite.custom_size = Some(size);
            let bounds = if classic_battle {
                (extent - Vec2::splat(size.length())).max(Vec2::ONE)
            } else {
                extent
            };
            let at = center
                + position(
                    particle.index,
                    seconds,
                    bounds,
                    snow.as_ref(),
                    if battle { 0.0 } else { *scroll_fall },
                );
            *transform = Transform::from_xyz(at.x, at.y, depth)
                .with_rotation(Quat::from_rotation_z(angle));
            sprite.color = if particle.rain {
                Color::srgba(0.66, 0.80, 0.94, strength * opacity)
            } else {
                // Dissolve at the wrap seam, including above the command panel.
                let margin = bounds * 0.5 - (at - center).abs();
                let fade = (margin.min_element() / size.y).clamp(0.0, 1.0);
                Color::srgba(1.0, 1.0, 1.0, strength * opacity * fade)
            };
        }
    }
    if let Ok((mut sprite, mut transform, mut visibility)) = shade.single_mut() {
        let front=field_sky.map(|s|s.weather);
        let overcast = native && !battle && weather.snow > 0.0;
        *visibility = if overcast || weather.rain > 0.0 || front == Some(Front::Mist) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        sprite.custom_size = Some(extent);
        sprite.color = if overcast && front != Some(Front::Mist) {
            Color::srgba(0.10, 0.20, 0.36, weather.snow * 0.18)
        } else if front == Some(Front::Mist) {
            Color::srgba(0.75,0.85,0.94,0.19+0.03*(seconds*0.32).sin())
        }else if front==Some(Front::Storm) && !still && seconds.rem_euclid(8.7)<0.36 {
            Color::srgba(0.72,0.83,1.,0.23*(1.0-seconds.rem_euclid(8.7)/0.36))
        }else{
            Color::srgba(0.04, 0.07, 0.12, weather.rain * 0.13)
        };
        *transform = Transform::from_xyz(center.x, center.y, depth - 0.05);
    }
}

#[cfg(test)]
mod tests {
    use super::{RAINDROPS, SNOWFLAKES, ScrollSample, position, snowfall};
    use crate::bevy_shell::{
        RenderedViewport, TILE_SIZE, overworld_walk_camera_offset_for_duration_with_subframe,
    };
    use bevy::prelude::Vec2;

    #[test]
    fn precipitation_moves_inside_a_bounded_pool_at_different_window_sizes() {
        assert_eq!(RAINDROPS + SNOWFLAKES, 192);
        for extent in [Vec2::new(640.0, 576.0), Vec2::new(1280.0, 720.0)] {
            for (rain, count) in [(false, SNOWFLAKES), (true, RAINDROPS)] {
                for index in 0..count {
                    let sample = |seconds| {
                        let snow = (!rain).then(|| snowfall::flake(index, seconds));
                        position(index, seconds, extent, snow.as_ref(), 0.0)
                    };
                    let start = sample(0.0);
                    let after = sample(2.0);
                    assert_ne!(start, after);
                    for at in [start, after] {
                        assert!(at.x.abs() <= extent.x * 0.5 && at.y.abs() <= extent.y * 0.5);
                    }
                }
            }
        }
    }

    #[test]
    fn upward_walking_adds_downward_rain_motion_without_affecting_snow() {
        let extent = Vec2::new(640.0, 576.0);
        for scale in [1.0, 2.0] {
            let mut scroll = ScrollSample::default();
            assert_eq!(
                scroll.downward_world_motion(Some("route"), 100.0, scale),
                0.0
            );
            let dt = 0.02;
            let world_scroll = scroll.downward_world_motion(Some("route"), 92.0, scale);
            assert_eq!(world_scroll, 8.0 * scale);
            let before = position(10, 0.0, extent, None, 0.0);
            let after = position(10, dt, extent, None, world_scroll);
            // Upward travel moves the ground down. Rain must descend faster
            // than that ground in screen coordinates as well as on screen.
            assert!(after.y < before.y - world_scroll);
            assert_eq!(
                scroll.downward_world_motion(Some("route"), 100.0, scale),
                0.0
            );
            assert_eq!(
                scroll.downward_world_motion(Some("other"), 120.0, scale),
                0.0
            );
            assert_eq!(
                scroll.downward_world_motion(Some("other"), -500.0, scale),
                620.0 * scale
            );
            assert_eq!(
                scroll.downward_world_motion(Some("other"), -500.0, scale),
                0.0
            );
            assert_eq!(
                scroll.downward_world_motion(Some("other"), -510.0, scale * 2.0),
                0.0
            );
            assert_eq!(scroll.downward_world_motion(None, 0.0, scale), 0.0);
        }
        assert_eq!(
            position(10, 0.02, extent, Some(&snowfall::flake(10, 0.02)), 0.0),
            position(10, 0.02, extent, Some(&snowfall::flake(10, 0.02)), 9.0)
        );
    }

    #[test]
    fn rain_tracks_the_rendered_camera_through_an_upward_step() {
        let rendered = RenderedViewport {
            walk_viewport_origin: Some((10, 20)),
            viewport_origin: Some((10, 18)),
            ..Default::default()
        };
        let mut scroll = ScrollSample::default();
        let extent = Vec2::new(640.0, 576.0);
        let mut fall = 0.0;
        let mut previous_rain = position(1, 0.0, extent, None, fall).y;
        for frame in 0..=8 {
            let remaining = 8 - frame;
            let offset = overworld_walk_camera_offset_for_duration_with_subframe(
                &rendered, remaining, 8, 0.0,
            );
            let camera_y = 18.0 * TILE_SIZE + offset.y;
            let world_motion = scroll.downward_world_motion(Some("route"), camera_y, 1.0);
            fall += world_motion;
            let rain = position(1, frame as f32 * 0.01, extent, None, fall).y;
            if frame > 0 {
                assert!(rain < previous_rain - world_motion);
            }
            previous_rain = rain;
        }
        assert_eq!(fall, 2.0 * TILE_SIZE);
    }
}
