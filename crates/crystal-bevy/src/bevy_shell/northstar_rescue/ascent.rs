//! Ease Iver up each stair when the crew pulls. The dialogue owns the
//! landing, so a restored scene starts there without replaying the pull.

use bevy::prelude::{App, IntoScheduleConfigs, Local, Query, Res, Time, Transform, Update, Vec2};

use super::super::{
    BevyRuntimeShell, TILE_SIZE, VisibleObjectSprite, northstar_opening, render_playfield,
    sync_visible_object_sprites,
};

pub(in crate::bevy_shell) fn install(app: &mut App) {
    let climb = climb
        .after(render_playfield)
        .after(sync_visible_object_sprites);
    #[cfg(feature = "voxel-view")]
    let climb = climb.before(super::super::publish_visual_world_frame);
    app.add_systems(Update, climb);
    #[cfg(feature = "voxel-view")]
    app.add_systems(
        Update,
        crew.after(super::super::publish_visual_world_frame)
            .before(crystal_render_api::WorldRenderSet::RenderSync),
    );
}

#[cfg(feature = "voxel-view")]
fn crew(
    shell: Res<BevyRuntimeShell>,
    objects: Query<(&VisibleObjectSprite, &Transform)>,
    mut line: bevy::prelude::ResMut<crystal_voxel_view::RescueCrew>,
) {
    use crystal_render_api::VisualActorId;

    let actor = |name: &str| {
        let (sprite, position) = objects
            .iter()
            .find(|(actor, _)| actor.object_identifier.as_deref() == Some(name))?;
        let id = VisualActorId::Object(u32::try_from(sprite.object_index).ok()?);
        Some((id, position.translation.truncate()))
    };
    let next = (shell.shell.current_map_name() == "MnBoundaryIntake")
        .then(|| {
            Some([
                actor("MN_ARC_INTAKE_IVY")?,
                actor(super::IVER)?,
                actor("MN_ARC_INTAKE_FINN")?,
            ])
        })
        .flatten();
    if line.0 != next {
        line.0 = next;
    }
}

struct Step {
    drawn: Vec2,
    target_y: f32,
}

impl Step {
    fn advance(&mut self, pose: Vec2, seconds: f32) -> f32 {
        // The field retains our previous transform between redraws. On a
        // redraw it supplies the scripted destination again.
        if pose != self.drawn {
            self.target_y = pose.y;
            if pose.x != self.drawn.x || !(0.0..=2. * TILE_SIZE).contains(&(pose.y - self.drawn.y))
            {
                self.drawn = pose;
            }
        }
        self.drawn.y = (self.drawn.y + 2. * TILE_SIZE * seconds / 0.35).min(self.target_y);
        self.drawn.y
    }
}

fn climb(
    time: Res<Time>,
    shell: Res<BevyRuntimeShell>,
    mut objects: Query<(&VisibleObjectSprite, &mut Transform)>,
    mut step: Local<Option<Step>>,
) {
    if shell.shell.current_map_name() != "MnBoundaryIntake" || shell.field_text_reveal.is_none() {
        *step = None;
        return;
    }
    let Some((_, mut transform)) = objects
        .iter_mut()
        .find(|(actor, _)| actor.object_identifier.as_deref() == Some(super::IVER))
    else {
        *step = None;
        return;
    };
    if northstar_opening::prefers_reduced_motion() {
        return;
    }
    let pose = transform.translation.truncate();
    let step = step.get_or_insert(Step {
        drawn: pose,
        target_y: pose.y,
    });
    let y = step.advance(pose, time.delta_secs());
    if pose.y != y {
        transform.translation.y = y;
    }
}

#[test]
fn step_survives_redraws_and_stops_on_the_landing() {
    let mut step = Step {
        drawn: Vec2::ZERO,
        target_y: 0.,
    };
    let top = Vec2::Y * (2. * TILE_SIZE);
    let first = step.advance(top, 0.1);
    let second = step.advance(Vec2::Y * first, 0.1);
    assert!(0. < first && first < second && second < top.y);
    assert_eq!(step.advance(top, 0.2), top.y);
    assert_eq!(step.advance(top, 1.), top.y);
}
