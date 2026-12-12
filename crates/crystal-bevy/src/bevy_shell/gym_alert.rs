//! Project a gym trainer's sight alert above their head in 3D.
//! Its animation never advances dialogue or controls the trainer's approach.

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::{
    App, Assets, Camera, Commands, Component, Entity, GlobalTransform, Image, IntoScheduleConfigs,
    PostUpdate, Query, Rect, Res, ResMut, Sprite, Time, Transform, Update, Vec2, Vec3, Visibility,
    With, Without,
};
use bevy::transform::TransformSystems;
use crystal_render_api::VisualActorId;

use super::{
    BevyRuntimeShell, MainCameraMarker, RenderedTilesetArt, VisibleObjectSprite,
    emote_frame_for_art, northstar_opening,
};

#[derive(Component)]
struct Reaction {
    actor: VisualActorId,
    elapsed: f32,
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, sync.after(super::publish_visual_world_frame));
    app.add_systems(
        PostUpdate,
        place
            .after(TransformSystems::Propagate)
            .after(crystal_voxel_view::ActorHeadProjection)
            .before(VisibilitySystems::VisibilityPropagate),
    );
}

// The ordinary shock sprite belongs to the classic world layer, which is
// hidden in 3D. Only the currently sighting trainer owns the projected copy.
fn alert_target(
    shell: &BevyRuntimeShell,
    objects: &Query<&VisibleObjectSprite>,
) -> Option<VisualActorId> {
    let sight = shell.pending_trainer_sight.as_ref()?;
    let emote = shell.visible_overworld_emote.as_ref()?;
    if emote.frames_remaining == 0
        || emote.emote != "EMOTE_SHOCK"
        || emote.object != sight.object_id
        || !sight.interaction.script.starts_with("MN_GYM_")
    {
        return None;
    }
    let object = objects
        .iter()
        .find(|object| object.object_identifier.as_deref() == Some(sight.object_id.as_str()))?;
    let slot = u32::try_from(object.object_index).ok()?;
    Some(VisualActorId::Object(slot))
}

fn sync(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    mut art: ResMut<RenderedTilesetArt>,
    mut images: ResMut<Assets<Image>>,
    reactions: Query<(Entity, &Reaction)>,
    settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
    objects: Query<&VisibleObjectSprite>,
) {
    let requested = settings
        .filter(|view| view.enabled)
        .and_then(|_| alert_target(&shell, &objects));
    for (entity, reaction) in &reactions {
        if Some(reaction.actor) == requested {
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some(actor) = requested else { return };
    let Some(frame) = emote_frame_for_art(&mut art, &shell.asset_root, "EMOTE_SHOCK", &mut images)
    else {
        return;
    };
    commands.spawn((
        crystal_voxel_view::EmoteTarget(actor),
        Reaction {
            actor,
            elapsed: if northstar_opening::prefers_reduced_motion() {
                POP_DURATION
            } else {
                0.0
            },
        },
        Sprite {
            image: frame.handle,
            custom_size: Some(frame.size),
            ..Default::default()
        },
        Visibility::Hidden,
    ));
}

const POP_DURATION: f32 = 0.28;

fn pose(head: Vec2, height: f32, elapsed: f32) -> Transform {
    let t = (elapsed / POP_DURATION).clamp(0.0, 1.0);
    let arc = 4.0 * t * (1.0 - t);
    let size = 1.0 - 0.2 * (1.0 - t).powi(2) + 0.08 * arc;
    let lift = height * 0.125 * arc;
    // Keep the bottom edge above the head. Match the native overworld
    // emote layer, behind dialogue and fades.
    Transform::from_xyz(head.x, head.y + height * size * 0.5 + lift, 3.2)
        .with_scale(Vec3::new(size, size, 1.0))
}

/// A close-up can leave less than a bubble of space above the head. Tuck
/// the bubble beside it, allowing room for the full pop without clipping.
fn projected_anchor(head: Vec2, size: Vec2, view: Rect) -> Vec2 {
    let mut anchor = head;
    let room = size.y * 1.2;
    if head.y + room > view.max.y {
        let side = if head.x > view.center().x { -1.0 } else { 1.0 };
        anchor.x += side * size.x * 0.8;
        anchor.y = view.max.y - room;
    }
    let margin = (size.x * 0.55).min(view.width() * 0.5);
    anchor.x = anchor.x.clamp(view.min.x + margin, view.max.x - margin);
    anchor
}

type OverlayCamera = (With<MainCameraMarker>, Without<Reaction>);

fn place(
    time: Res<Time>,
    heads: Option<Res<crystal_voxel_view::ActorScreenHeads>>,
    cameras: Query<(&Camera, &GlobalTransform), OverlayCamera>,
    mut reactions: Query<(
        &mut Reaction,
        &Sprite,
        &mut Transform,
        &mut GlobalTransform,
        &mut Visibility,
    )>,
) {
    let Ok((mut reaction, sprite, mut transform, mut global, mut visible)) = reactions.single_mut()
    else {
        return;
    };
    let Some(size) = sprite.custom_size else {
        *visible = Visibility::Hidden;
        return;
    };
    let anchor = || {
        let head = heads.as_ref()?.0.get(&reaction.actor).copied()?;
        let (camera, transform) = cameras.single().ok()?;
        // Head positions already include viewport offsets and use a downward
        // Y axis. Unproject through the overlay camera, never the world camera.
        let screen = head * camera.logical_target_size()?;
        let point = camera.viewport_to_world_2d(transform, screen).ok()?;
        let viewport = camera.logical_viewport_rect()?;
        let view = Rect::from_corners(
            camera.viewport_to_world_2d(transform, viewport.min).ok()?,
            camera.viewport_to_world_2d(transform, viewport.max).ok()?,
        );
        Some(projected_anchor(point, size, view))
    };
    let Some(head) = anchor() else {
        *visible = Visibility::Hidden;
        return;
    };
    if reaction.elapsed < POP_DURATION {
        reaction.elapsed = (reaction.elapsed + time.delta_secs().min(0.05)).min(POP_DURATION);
    }
    let next = pose(head, size.y, reaction.elapsed);
    if *transform != next {
        *transform = next;
        // This unparented overlay moves after transform propagation. Publish
        // the same pose for extraction now so it never trails a camera turn.
        *global = GlobalTransform::from(next);
    }
    if *visible != Visibility::Visible {
        *visible = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Rect, Vec2};

    use super::{POP_DURATION, pose};

    #[test]
    fn gym_alert_fits_projected_closeups_even_during_the_pop() {
        let view = Rect::from_center_size(Vec2::new(24.0, -16.0), Vec2::new(640.0, 576.0));
        let size = Vec2::splat(64.0);
        for x in [view.min.x, view.center().x, view.max.x] {
            let head = Vec2::new(x, view.max.y - 3.0);
            let anchor = super::projected_anchor(head, size, view);
            assert!((anchor.x - x).abs() > size.x * 0.5);
            for tick in 0..30 {
                let frame = pose(anchor, size.y, tick as f32 * 0.01);
                let half = frame.scale.truncate() * size * 0.5;
                assert!(view.contains(frame.translation.truncate() - half));
                assert!(view.contains(frame.translation.truncate() + half));
            }
        }
    }

    #[test]
    fn gym_alert_pops_once_and_settles_at_the_reduced_motion_pose() {
        let sample = |elapsed| pose(Vec2::ZERO, 64.0, elapsed);
        let resting = sample(POP_DURATION);
        assert!(sample(0.0).scale.x < resting.scale.x);
        assert!(sample(POP_DURATION * 0.5).translation.y > resting.translation.y);
        assert_eq!(sample(10.0), resting);
        for tick in 0..30 {
            let frame = sample(tick as f32 * 0.01);
            assert!(frame.translation.y >= frame.scale.y * 32.0);
        }
    }
}
