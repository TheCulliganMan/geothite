//! A wind front crosses the camera. The old field stays up until peak cover.
//! Only graphical clients run this clock. No wall time enters the game state.
mod wind;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::{
    Assets, Commands, Component, Entity, Image, Projection, Query, Res, ResMut, Sprite,
    Time, Transform, Vec2, With,
};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_render_api::BattleFlashMode;

use super::{
    BevyRuntimeShell, MainCameraMarker, PLAYFIELD_HEIGHT, PLAYFIELD_WIDTH,
    mark_runtime_snapshot_dirty, northstar_opening, outdoor_weather_policy, prepare_lcd_texture,
    queue_visible_shell_sound_effect,
};

#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    progress: f32,
    snow: bool,
    still: bool,
}

impl Cut {
    pub(super) fn covering(self) -> bool {
        self.progress < 0.46
    }
}

pub(super) fn advance(
    mut shell: ResMut<BevyRuntimeShell>,
    time: Res<Time>,
    flashes: Option<Res<BattleFlashMode>>,
) {
    if shell.bell_cue {
        shell.bell_cue = false;
        shell.bell_cut = Some(Cut {
            progress: 0.0,
            snow: outdoor_weather_policy::snow_cover(&shell.shell.session().state().time),
            still: northstar_opening::prefers_reduced_motion()
                || flashes.as_deref() == Some(&BattleFlashMode::Reduced),
        });
        return;
    }
    let Some(mut cut) = shell.bell_cut else { return };
    let was_covering = cut.covering();
    let previous = cut.progress;
    cut.progress += time.delta_secs().min(0.06) / if cut.still { 0.44 } else { 1.54 };
    if previous < 0.12 && cut.progress >= 0.12
        && let Err(error) = queue_visible_shell_sound_effect(&mut shell, "SFX_WHIRLWIND")
    {
        shell.last_audio_events.push(error.to_string());
    }
    if was_covering && !cut.covering() {
        mark_runtime_snapshot_dirty(&mut shell);
    }
    shell.bell_cut = (cut.progress < 1.0).then_some(cut);
}

#[derive(Component)]
pub(super) struct Gust;

pub(super) fn paint(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    cameras: Query<&Projection, With<MainCameraMarker>>,
    mut images: ResMut<Assets<Image>>,
    mut overlay: Query<(Entity, &mut Sprite), With<Gust>>,
) {
    let current = overlay.single_mut().ok();
    let Some(cut) = shell.bell_cut else {
        if let Some((entity, _)) = current {
            commands.entity(entity).despawn();
        }
        return;
    };
    let extent = match cameras.single() {
        Ok(Projection::Orthographic(camera)) if camera.area.size().min_element() > 0.0 => {
            camera.area.size()
        }
        _ => Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT),
    };
    let scale = (160.0 / extent.min_element()).min(512.0 / extent.max_element());
    let size = (extent * scale).round().max(Vec2::ONE).as_uvec2();
    // Repaint the existing LCD buffer while the viewport stays the same size.
    if let Some((_, mut sprite)) = current {
        sprite.custom_size = Some(extent);
        if let Some(mut image) = images.get_mut(&sprite.image) {
            if image.size() != size {
                *image = gust_texture(size.x, size.y, cut);
            } else if let Some(data) = image.data.as_deref_mut() {
                wind::draw(size.x as i32, size.y as i32, cut, data);
            }
        }
        return;
    }
    commands.spawn((
        Gust,
        Sprite {
            image: images.add(gust_texture(size.x, size.y, cut)),
            custom_size: Some(extent),
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, 91.0),
    ));
}

fn gust_texture(width: u32, height: u32, cut: Cut) -> Image {
    let mut image = Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels(width as i32, height as i32, cut),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    prepare_lcd_texture(&mut image);
    image
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pixels(w: i32, h: i32, cut: Cut) -> Vec<u8> {
    let mut rgba = vec![0; (w * h * 4) as usize];
    wind::draw(w, h, cut, &mut rgba);
    rgba
}

#[cfg(test)]
mod tests {
    use super::{Cut, pixels};

    #[test]
    fn gust_covers_the_terrain_handoff_and_clears_both_edges() {
        for (width, height) in [(284, 160), (160, 284)] {
            for snow in [true, false] {
                for (progress, alpha) in [(0.0, 0), (0.46, 255), (0.504, 255), (1.0, 0)] {
                    let cut = Cut { progress, snow, still: false };
                    let frame = pixels(width, height, cut);
                    assert!(frame.chunks_exact(4).all(|pixel| pixel[3] == alpha));
                }
            }
        }
    }
}
