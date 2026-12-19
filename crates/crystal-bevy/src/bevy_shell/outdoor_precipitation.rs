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
use crystal_core::northstar::weather::{Season, Sky, Weather as Front};
use crystal_core::state::GameState;
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, FixedBattleCanvasMarker, MainCameraMarker, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH,
    RenderedViewport, RuntimeTickTimer, TILE_SIZE, outdoor_weather_policy,
    outdoor_weather_policy::Weather, visible_overworld_camera_offset,
};

const SNOWFLAKES: usize = 48;
const RAINDROPS: usize = 80;
const CLASSIC_BATTLE_PARTICLES: usize = 24;

// All flakes share a six-armed crystal. Keep white in transparent texels
// so small rotating flakes have a soft white edge against dark scenery.
fn snowflake() -> Image {
    let mask = [
        "    +    ",
        " . +#+ . ",
        "+#  #  #+",
        " ++###++ ",
        "   ###   ",
        " ++###++ ",
        "+#  #  #+",
        " . +#+ . ",
        "    +    ",
    ];
    let mut pixels = Vec::with_capacity(9 * 9 * 4);
    for row in mask {
        for mark in row.bytes() {
            let alpha = match mark {
                b'#' => 255,
                b'+' => 192,
                b'.' => 85,
                _ => 0,
            };
            pixels.extend_from_slice(&[245, 252, 255, alpha]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: 9,
            height: 9,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

fn flake_depth(index: usize) -> f32 {
    (index * 17 % 31) as f32 / 30.0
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
    battle_view: Option<Res<'w, crystal_voxel_view::BattleViewStatus>>,
}

pub(super) fn scene_weather(snapshot: &RuntimeShellSnapshot, state: &GameState) -> Weather {
    let world = &snapshot.overworld;
    if !world.map_name.starts_with("Mn") {
        return Weather::default();
    }
    // A move can replace the ambience even without the competitive HUD.
    if snapshot.battle.is_some()
        && let Some(combat) = &state.script_runtime.active_battle_combat
    {
        match combat.weather {
            BattleWeather::Rain => {
                return Weather {
                    rain: 1.0,
                    snow: 0.0,
                };
            }
            BattleWeather::Sun | BattleWeather::Sandstorm => return Weather::default(),
            BattleWeather::None => {}
        }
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
    outdoor_weather_policy::sample(
        &world.map_name,
        &map.attributes.tileset_name,
        environment,
        world.tile.x,
        world.tile.y,
        &state.time,
    )
}

fn position(index: usize, seconds: f32, extent: Vec2, rain: bool, scroll_fall: f32) -> Vec2 {
    let phase = index as f32 * 2.399_963;
    let (drift, fall) = if rain {
        (
            seconds * 22.0 + phase.sin() * 4.0,
            seconds * (180.0 + (index % 5) as f32 * 7.0) + scroll_fall,
        )
    } else {
        // A broad gust carries nearby flakes together. Each flake then
        // tumbles at its own rate, with faster motion in the foreground.
        let depth = flake_depth(index);
        let gust = (seconds * 0.68 + phase.sin() * 0.4).sin();
        let flutter = seconds * (1.4 + depth * 0.9) + phase;
        (
            seconds * (6.0 + depth * 8.0) + gust * 18.0 + flutter.sin() * (5.0 + depth * 6.0),
            seconds * (34.0 + depth * 38.0) + flutter.cos() * 2.0,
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
    let native = view.settings.is_none_or(|s| !s.enabled);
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
            field_sky=Some(Sky::at(&shell.shell.session().state().time,&snapshot.overworld.map_name));
        }
        if !native && !battle {
            // The modeled field already has world-space snow emitters.
            weather.snow = 0.0;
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
            let (size, angle, opacity) = if particle.rain {
                (Vec2::new(3.0, 16.0), -0.15, 0.72)
            } else {
                if sprite.image.id() != crystal.id() {
                    sprite.image.clone_from(crystal);
                }
                let layer = flake_depth(particle.index);
                let phase = particle.index as f32 * 2.399_963;
                let tilt = phase + (seconds * (0.9 + layer) + phase).sin() * 0.7;
                (Vec2::splat(5.0 + 8.0 * layer), tilt, 0.52 + 0.46 * layer)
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
                    particle.rain,
                    if battle { 0.0 } else { *scroll_fall },
                );
            *transform = Transform::from_xyz(at.x, at.y, depth)
                .with_rotation(Quat::from_rotation_z(angle));
            sprite.color = if particle.rain {
                Color::srgba(0.66, 0.80, 0.94, strength * opacity)
            } else {
                Color::srgba(1.0, 1.0, 1.0, strength * opacity)
            };
        }
    }
    if let Ok((mut sprite, mut transform, mut visibility)) = shade.single_mut() {
        let front=field_sky.map(|s|s.weather);
        *visibility = if weather.rain > 0.0 || front==Some(Front::Mist) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        sprite.custom_size = Some(extent);
        sprite.color = if front==Some(Front::Mist) {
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
    use super::{RAINDROPS, SNOWFLAKES, ScrollSample, position};
    use crate::bevy_shell::{
        RenderedViewport, TILE_SIZE, overworld_walk_camera_offset_for_duration_with_subframe,
    };
    use bevy::prelude::Vec2;

    #[test]
    fn precipitation_moves_inside_a_bounded_pool_at_different_window_sizes() {
        assert_eq!(RAINDROPS + SNOWFLAKES, 128);
        for extent in [Vec2::new(640.0, 576.0), Vec2::new(1280.0, 720.0)] {
            for (rain, count) in [(false, SNOWFLAKES), (true, RAINDROPS)] {
                for index in 0..count {
                    let start = position(index, 0.0, extent, rain, 0.0);
                    let after = position(index, 2.0, extent, rain, 0.0);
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
            let before = position(10, 0.0, extent, true, 0.0);
            let after = position(10, dt, extent, true, world_scroll);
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
            position(10, 0.02, extent, false, 0.0),
            position(10, 0.02, extent, false, 9.0)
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
        let mut previous_rain = position(1, 0.0, extent, true, fall).y;
        for frame in 0..=8 {
            let remaining = 8 - frame;
            let offset = overworld_walk_camera_offset_for_duration_with_subframe(
                &rendered, remaining, 8, 0.0,
            );
            let camera_y = 18.0 * TILE_SIZE + offset.y;
            let world_motion = scroll.downward_world_motion(Some("route"), camera_y, 1.0);
            fall += world_motion;
            let rain = position(1, frame as f32 * 0.01, extent, true, fall).y;
            if frame > 0 {
                assert!(rain < previous_rain - world_motion);
            }
            previous_rain = rain;
        }
        assert_eq!(fall, 2.0 * TILE_SIZE);
    }
}
