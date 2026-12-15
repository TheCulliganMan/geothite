//! A small mark over the helper shows which action answered the call.
//! Reduced motion holds the mark still without delaying the dialogue.

mod marks;

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::{
    App, Assets, Camera, Commands, Component, Entity, GlobalTransform, Image, IntoScheduleConfigs,
    PostUpdate, Query, Res, ResMut, Sprite, Time, Transform, Update, Vec2, Vec3, Visibility, With,
    Without,
};
use bevy::transform::TransformSystems;
use crystal_render_api::VisualActorId;
use crystal_voxel_view::{ActorHeadProjection, ActorScreenHeads, EmoteTarget, VoxelViewSettings};

use super::super::{
    MainCameraMarker, VisibleObjectSprite, northstar_cast, northstar_opening,
    publish_visual_world_frame,
};

#[derive(Component)]
struct Signal {
    actor: VisualActorId,
    mark: marks::Mark,
    elapsed: f32,
}

pub(in crate::bevy_shell) fn install(app: &mut App) {
    app.add_systems(Update, sync.after(publish_visual_world_frame));
    app.add_systems(
        PostUpdate,
        project
            .after(TransformSystems::Propagate)
            .after(ActorHeadProjection)
            .before(VisibilitySystems::VisibilityPropagate),
    );
}

fn sync(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    objects: Query<&VisibleObjectSprite>,
    current: Query<(Entity, &Signal)>,
) {
    let active = objects.iter().find_map(|object| {
        let mark = marks::action(object.object_identifier.as_deref()?)?;
        let id = VisualActorId::Object(u32::try_from(object.object_index).ok()?);
        Some((id, mark))
    });
    for (entity, signal) in &current {
        if active == Some((signal.actor, signal.mark)) {
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some((actor, mark)) = active else { return };
    let art = mark.draw();
    let frame = northstar_cast::upload(art, 2., &mut images);
    commands.spawn((
        EmoteTarget(actor),
        Signal {
            actor,
            mark,
            elapsed: if northstar_opening::prefers_reduced_motion() {
                1.
            } else {
                0.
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

fn pulse(seconds: f32) -> f32 {
    let distance = (seconds - 0.18).abs().min((seconds - 0.66).abs());
    (1. - distance / 0.18).max(0.).powi(2)
}

type SceneCamera = (With<MainCameraMarker>, Without<Signal>);

fn project(
    time: Res<Time>,
    view: Option<Res<VoxelViewSettings>>,
    heads: Option<Res<ActorScreenHeads>>,
    cameras: Query<(&Camera, &GlobalTransform), SceneCamera>,
    objects: Query<(&VisibleObjectSprite, &Transform), Without<Signal>>,
    mut sparks: Query<(
        &mut Signal,
        &mut Transform,
        &mut GlobalTransform,
        &mut Visibility,
    )>,
) {
    let Ok((mut spark, mut transform, mut global, mut visible)) = sparks.single_mut() else {
        return;
    };
    let anchor = || {
        if view.as_ref().is_some_and(|s| s.enabled) {
            let point = heads.as_ref()?.0.get(&spark.actor)?;
            let (camera, camera_transform) = cameras.single().ok()?;
            camera
                .viewport_to_world_2d(camera_transform, *point * camera.logical_target_size()?)
                .ok()
        } else {
            let (_, pose) = objects.iter().find(|(o, _)| {
                u32::try_from(o.object_index)
                    .ok()
                    .map(VisualActorId::Object)
                    == Some(spark.actor)
            })?;
            Some(pose.translation.truncate() + Vec2::Y * super::super::TILE_SIZE)
        }
    };
    let Some(head) = anchor() else {
        *visible = Visibility::Hidden;
        return;
    };
    spark.elapsed = (spark.elapsed + time.delta_secs().min(0.05)).min(1.);
    let amount = pulse(spark.elapsed);
    let scale = 0.75 + amount * 0.68;
    let next = Transform::from_xyz(head.x, head.y + 9. + 10. * amount, 3.2)
        .with_scale(Vec3::new(scale, scale, 1.));
    *transform = next;
    *global = GlobalTransform::from(next);
    *visible = Visibility::Visible;
}

#[test]
fn two_knocks_settle_without_looping() {
    let peaks = (0..120).filter(|t| pulse(*t as f32 / 60.) > 0.9).count();
    assert_eq!(peaks, 2);
    assert_eq!(pulse(1.), 0.);
    assert_eq!(pulse(2.), 0.);
}
