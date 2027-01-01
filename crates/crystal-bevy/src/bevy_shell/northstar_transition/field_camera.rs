//! Stop submitting the field once a painted wild intro covers it. Leave the
//! world, its terrain evidence and the offscreen arena on their normal clocks.

use bevy::camera::ClearColorConfig;
use bevy::prelude::{Assets, Camera, Entity, Image, Local, Query, Res, Sprite, With, Without};
use crystal_render_api::VisualBattleFrame;
use crystal_voxel_view::{BattleViewStatus, VoxelViewSettings, VoxelViewStatus, VoxelWorldCamera};

use super::{BevyRuntimeShell, Cel, MainCameraMarker, art, native_wild_duration};
use crate::bevy_shell::RenderedViewport;

fn covers_field(cel: &Cel, generation: u64) -> bool {
    cel.generation == generation
        && cel.card.is_none()
        && cel.reveal == 0
        && cel.duration != 0
        && art::opaque(f32::from(cel.frame) / f32::from(cel.duration), cel.still)
}

// Run after the ordinary layer selection and before camera extraction. Use
// the last painted cel, not the controller tick that is about to be painted.
pub(in crate::bevy_shell) fn park_covered_field(
    shell: Res<BevyRuntimeShell>,
    rendered: Res<RenderedViewport>,
    settings: Res<VoxelViewSettings>,
    field: Res<VoxelViewStatus>,
    arena: Res<BattleViewStatus>,
    frame: Res<VisualBattleFrame>,
    images: Res<Assets<Image>>,
    overlay: Query<(&Cel, &Sprite)>,
    mut cameras: Query<(Entity, &mut Camera), (With<VoxelWorldCamera>, Without<MainCameraMarker>)>,
    mut main: Query<&mut Camera, With<MainCameraMarker>>,
    mut parked: Local<Option<Entity>>,
) {
    if parked.is_none() && shell.visible_battle_transition.is_none() {
        return;
    }
    let Ok((entity, mut camera)) = cameras.single_mut() else {
        *parked = None;
        return;
    };
    let field_active = settings.enabled && field.active && !rendered.classic_field_visible;
    if field_active
        && (camera.is_active || *parked == Some(entity))
        && frame.active
        && frame.preparing
        && arena.prepared
        && !field.scene_held
        && !field.warming_field
        && !field.progressive
        && let Some(transition) = &shell.visible_battle_transition
        && let Some(origin) = shell.battle_origin.active.as_deref()
        && native_wild_duration(origin, transition).is_some()
        && frame.map_id.as_ref() == origin.source.map_name.as_str()
        && let Ok((cel, sprite)) = overlay.single()
        && covers_field(cel, origin.generation)
        && images.contains(&sprite.image)
        && let Ok(mut compositor) = main.single_mut()
        && compositor.is_active
    {
        if parked.is_none() {
            drop(crystal_voxel_view::loading_trace::span("battle.park_field", || {
                serde_json::json!({"map": frame.map_id.as_ref(), "frame": cel.frame})
            }));
        }
        *parked = Some(entity);
        if camera.is_active {
            camera.is_active = false;
        }
        // This camera is now the first window writer, including the margins.
        compositor.clear_color = ClearColorConfig::Default;
    } else if parked.take() == Some(entity) && field_active && !camera.is_active {
        // A cancelled entry can leave the same unchanged field frame in place.
        // Never resurrect a camera retired by a map change or a view switch.
        camera.is_active = true;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::UVec2;

    use super::{Cel, art, covers_field};

    #[test]
    fn only_a_matching_fully_opaque_wild_cel_can_park_the_field() {
        let mut cel = Cel {
            generation: 1,
            style: art::Style::Aurora,
            card: None,
            size: UVec2::new(230, 144),
            frame: 19,
            duration: 55,
            hold_ticks: 0,
            reveal: 0,
            still: false,
        };
        assert!(!covers_field(&cel, 1));
        cel.frame = 20;
        assert!(covers_field(&cel, 1));
        assert!(!covers_field(&cel, 2));
        cel.still = true;
        cel.frame = 18;
        assert!(!covers_field(&cel, 1));
        cel.frame = 19;
        assert!(covers_field(&cel, 1));
        cel.reveal = 1;
        assert!(!covers_field(&cel, 1));
    }
}
