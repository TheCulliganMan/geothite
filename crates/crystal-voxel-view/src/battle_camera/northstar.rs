//! Direct the native stage from the visible battle, never the resolved turn.
//! The established layout owns all marks. A shot only gets a new projection.
use std::sync::Arc;

use bevy::prelude::{Transform, Vec2, Vec3};
use crystal_render_api::{VisualBattleCueKind, VisualBattleFrame, VisualBattleSide};

use super::{BattleScene, trainers};
use crate::battle_layout::{BattleBody, BattleSceneLayout, CAMERA_FOV};
use crate::encounter_terrain::EncounterTerrain;
use crate::species_rig;

type Pair = [Option<BattleBody>; 2];

// The outside shots let the coaches and scenery breathe. The inside shots
// stay long enough to see the individual idle poses without rushing the menu.
const CYCLE: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Beat {
    Command(u8),
    Throw(usize),
    Move(usize),
    Reaction(usize),
    Exit(usize),
}

#[derive(Clone, Copy, Debug)]
enum Framing {
    Pair,
    Portrait(usize),
    Coach(usize),
    Full,
}

#[derive(Clone, Copy, Debug)]
struct Shot {
    beat: Beat,
    framing: Framing,
    // Angle from behind the player's mark, on the established side of the lane.
    yaw: f32,
    pitch: f32,
    // Extra distance as a fraction of the closest fit for these subjects.
    padding: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Shot {
    fn command(seconds: f32) -> Self {
        let index = (seconds / 4.) as u8;
        let t = ease((seconds / 4.).fract());
        let (framing, yaw, pitch, padding) = match index {
            0 => (Framing::Pair, 42. + 17. * t, 14. - 6. * t, 0.12 - 0.09 * t),
            1 => (
                Framing::Portrait(1),
                55. - 17. * t,
                9. + 3. * t,
                0.07 - 0.07 * t,
            ),
            2 => (Framing::Full, 114. - 20. * t, 24. - 10. * t, 0.26 - 0.12 * t),
            _ => (
                Framing::Portrait(0),
                139. - 17. * t,
                7. + 3. * t,
                0.01 + 0.06 * t,
            ),
        };
        Self {
            beat: Beat::Command(index),
            framing,
            yaw,
            pitch,
            padding,
        }
    }

    fn release(side: usize, progress: f32) -> Self {
        let t = ease(progress);
        Self {
            beat: Beat::Throw(side),
            framing: Framing::Coach(side),
            // Follow the near throw from behind the player, rising above
            // foreground props as the partner lands. Face the far throw.
            yaw: if side == 0 { 82. - 14. * t } else { 70. + 16. * t },
            pitch: if side == 0 { 12. + 5. * t } else { 12. - 5. * t },
            padding: 0.08 - 0.06 * t,
        }
    }

    fn action(frame: &VisualBattleFrame) -> Option<Self> {
        for (side, trainer) in frame.trainers.iter().enumerate() {
            if let Some(t) = trainer
                .as_ref()
                .and_then(|trainer| trainer.release_progress)
            {
                return Some(Self::release(side, 0.55 * t));
            }
        }
        let cue = frame
            .cues
            .iter()
            .find(|cue| cue.kind != VisualBattleCueKind::SourcePicture)?;
        let side = cue.side.index();
        let sign = if cue.side == VisualBattleSide::Player {
            1.
        } else {
            -1.
        };
        let t = ease(cue.progress);
        match cue.kind {
            VisualBattleCueKind::Move => {
                // Start on the attacking side and carry the view down the lane.
                // Both anchors stay in shot even if the attack misses.
                let travel = ease((cue.progress - 0.12) / 0.68);
                let (angle, pitch) = if !cue.damaging {
                    (29. - 9. * t, 16. + 7. * t)
                } else if matches!(
                    cue.element.as_ref(),
                    "NORMAL" | "FIGHTING" | "GROUND" | "ROCK"
                ) {
                    (16. - 21. * travel, 11. - 5. * travel)
                } else {
                    (-34. + 22. * travel, 10. + 6. * travel)
                };
                Some(Self {
                    beat: Beat::Move(side),
                    framing: Framing::Pair,
                    yaw: 90. + sign * angle,
                    pitch,
                    padding: 0.15 - 0.12 * travel,
                })
            }
            // HP loss is a separate visual cue. Never deduce it from move power.
            VisualBattleCueKind::Impact => Some(Self {
                beat: Beat::Reaction(side),
                framing: Framing::Portrait(side),
                yaw: 90. + sign * (27. + 5. * t),
                pitch: 10.,
                padding: 0.07 - 0.07 * t,
            }),
            VisualBattleCueKind::Faint | VisualBattleCueKind::Withdraw => Some(Self {
                beat: Beat::Exit(side),
                framing: Framing::Portrait(side),
                yaw: 90. + sign * 32.,
                pitch: 10. + 4. * t,
                padding: 0.06 + 0.16 * t,
            }),
            VisualBattleCueKind::SendOut => Some(Self::release(side, 0.55 + 0.45 * t)),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Director {
    bodies: Pair,
    idle: Pair,
    seconds: f32,
    last: Option<(Beat, BattleSceneLayout)>,
    fallback: Option<Transform>,
    blocked: Option<Beat>,
}

impl Director {
    pub(super) fn new(bodies: Pair, frame: &VisualBattleFrame, scene: &mut BattleScene) -> Self {
        let mut idle = bodies;
        for (body, battler) in idle.iter_mut().zip(&frame.battlers) {
            let (Some(body), Some(battler)) = (body, battler) else {
                continue;
            };
            let id = battler.model_id();
            if !scene.native_idle_bounds.contains_key(id)
                && let Some(rig) = species_rig::for_species(id)
            {
                scene.native_idle_bounds.insert(
                    Arc::from(id),
                    species_rig::motion::battle_idle_view_boxes(rig),
                );
            }
            if let Some(&((lo, hi), _)) = scene.native_idle_bounds.get(id) {
                body.visual_bounds = Some((lo.min(body.min), hi.max(body.max)));
            }
        }
        Self {
            bodies,
            idle,
            ..Self::default()
        }
    }

    pub(super) fn command_time(
        &mut self,
        frame: &VisualBattleFrame,
        delta: f32,
        steady: bool,
    ) -> f32 {
        self.seconds = if !steady && frame.selecting_command {
            (self.seconds + delta) % CYCLE
        } else {
            0.
        };
        self.seconds
    }

    pub(super) fn singles(
        &mut self,
        base: &BattleSceneLayout,
        frame: &VisualBattleFrame,
        scenery: &mut EncounterTerrain,
        viewport: Vec2,
        delta: f32,
        steady: bool,
    ) -> BattleSceneLayout {
        let seconds = self.command_time(frame, delta, steady);
        let visible = frame
            .battlers
            .iter()
            .all(|b| b.as_ref().is_some_and(|b| b.visible));
        let safe = !steady
            && frame.capture.is_none()
            && !super::battle_has_rows(frame)
            && self
                .bodies
                .iter()
                .all(|b| b.is_some_and(|b| b.modeled && !b.human))
            && frame.battlers.iter().all(|b| {
                b.as_ref()
                    .is_some_and(|b| b.allow_species_model && !super::uses_source_picture(frame, b))
            });
        let shot = if safe
            && frame.selecting_command
            && visible
            && frame.source.is_none()
            && frame.cues.is_empty()
        {
            Some(Shot::command(seconds))
        } else if safe {
            Shot::action(frame).filter(|shot| match shot.framing {
                Framing::Portrait(i) => frame.battlers[i].as_ref().is_some_and(|b| b.visible),
                _ => true,
            })
        } else {
            None
        };
        let retained = scenery.accepted();
        let Some(shot) = shot else {
            // Preserve the previous framing over a narration gap. Returning
            // to the master for just a tick between the move and HP looks like
            // a flash. A missing partner or source picture always wins.
            if safe
                && visible
                && frame.source.is_none()
                && frame.cues.is_empty()
                && let Some((Beat::Command(_) | Beat::Move(_) | Beat::Reaction(_), last)) = &self.last
            {
                return last.clone();
            }
            self.blocked = None;
            return self.restore(base, scenery, viewport, retained);
        };
        if self.blocked == Some(shot.beat) {
            return self
                .last
                .as_ref()
                .map_or_else(|| base.clone(), |(_, view)| view.clone());
        }
        self.blocked = None;
        let bodies = if matches!(shot.beat, Beat::Command(_)) {
            self.idle
        } else {
            self.bodies
        };
        if let Some(mut view) = compose(base, frame, bodies, shot, viewport) {
            if let Some((beat, last)) = &self.last
                && *beat == shot.beat
                && last.camera == view.camera
            {
                return last.clone();
            }
            if !retained
                || ((view.portrait_subject.is_some() || coaches_clear(&view, frame, scenery))
                    && scenery.constrain_camera(&mut view, self.bodies, viewport))
            {
                self.last = Some((shot.beat, view.clone()));
                return view;
            }
        }
        // An obstructed arc stops at its last clear frame until the next cut.
        // Failed terrain probes change fades and admission, so republish it.
        self.blocked = Some(shot.beat);
        if let Some((beat, last)) = &mut self.last
            && *beat == shot.beat
            && (!retained || scenery.constrain_camera(last, self.bodies, viewport))
        {
            return last.clone();
        }
        self.restore(base, scenery, viewport, retained)
    }

    fn restore(
        &mut self,
        base: &BattleSceneLayout,
        scenery: &mut EncounterTerrain,
        viewport: Vec2,
        retained: bool,
    ) -> BattleSceneLayout {
        let mut view = base.clone();
        if retained && (self.last.is_some() || !scenery.accepted() || self.fallback != Some(base.camera)) {
            scenery.constrain_camera(&mut view, self.bodies, viewport);
        }
        self.fallback = Some(base.camera);
        self.last = None;
        view
    }
}

fn coaches_clear(
    view: &BattleSceneLayout,
    frame: &VisualBattleFrame,
    scenery: &EncounterTerrain,
) -> bool {
    frame.trainers.iter().enumerate().all(|(index, trainer)| {
        if !trainers::present(frame, index) {
            return true;
        }
        trainer
            .as_ref()
            .and_then(|t| trainers::body(&t.source_id))
            .is_none_or(|body| {
                scenery.trainer_clear(view.camera, body, trainers::station(view, index))
            })
    })
}

fn compose(
    base: &BattleSceneLayout,
    frame: &VisualBattleFrame,
    bodies: Pair,
    shot: Shot,
    viewport: Vec2,
) -> Option<BattleSceneLayout> {
    let lane = ((base.origins[1] - base.origins[0]) * Vec3::new(1., 0., 1.)).try_normalize()?;
    let normal = lane.cross(Vec3::Y);
    let side = normal.dot(*base.camera.back()).signum();
    let (sin, cos) = shot.yaw.to_radians().sin_cos();
    // A low lens on a hand-sized subject can run into the floor. Raise
    // the arc progressively for short models, retaining their close framing.
    let pitch = if let Framing::Portrait(i) = shot.framing {
        let height = bodies[i]?.reference_height * base.body_poses[i]?.scale.y;
        shot.pitch + (1. - height).clamp(0., 1.) * 29.
    } else {
        shot.pitch
    };
    let (up, level) = pitch.to_radians().sin_cos();
    let back = (normal * side * sin - lane * cos) * level + Vec3::Y * up;
    let mut view = base.clone();
    view.camera = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
    // Never fit to a flashing sprite or to a live recoil pose. These bounds
    // were measured once on the stationary marks and include hover clearance.
    let mut points = [Vec3::ZERO; 32];
    let mut count = 0;
    for i in 0..2 {
        if matches!(shot.framing, Framing::Portrait(s) | Framing::Coach(s) if s != i) {
            continue;
        }
        let mut body = bodies[i]?;
        if matches!(shot.beat, Beat::Move(_) | Beat::Reaction(_) | Beat::Exit(_)) {
            body.visual_bounds = body.native_motion_bounds;
        }
        points[count..count + 8].copy_from_slice(&body.corners(base.body_poses[i]?));
        count += 8;
        if matches!(shot.framing, Framing::Full | Framing::Coach(_))
            && trainers::present(frame, i)
            && let Some(trainer) = &frame.trainers[i]
            && let Some(human) = trainers::body(&trainer.source_id)
        {
            let pose =
                Transform::from_translation(trainers::station(base, i)).with_scale(human.scale);
            let human = trainers::reserve(human, &trainer.source_id);
            points[count..count + 8].copy_from_slice(&human.corners(pose));
            count += 8;
        }
    }
    if !view.fit_portrait(&points[..count], 0.09) {
        return None;
    }
    let extra = view.distance * shot.padding;
    view.camera.translation += back * extra;
    view.distance += extra;
    view.far += extra;
    // Leave space in front of the subject's face in the two opposing singles.
    if let Framing::Portrait(index) = shot.framing {
        view.portrait_subject = Some(index);
        let right = *view.camera.right();
        let look = (base.origins[1 - index] - base.origins[index])
            .dot(right)
            .signum();
        let width = 2. * view.distance * (CAMERA_FOV * 0.5).tan() * viewport.x / viewport.y;
        let project = view.projector(viewport);
        let mut room = 0.065 * width;
        for &point in &points[..count] {
            let x = project(point).x;
            let edge = if look > 0. { x } else { 1. - x };
            let depth = (view.camera.translation - point).dot(back);
            room = room.min((edge - 0.055).max(0.) * width * depth / view.distance);
        }
        view.camera.translation += right * (look * room);
    }
    Some(view)
}

#[cfg(test)]
mod tests {
    use super::{Beat, Director, Shot, compose};
    use crate::battle_layout::{BattleBody, BattleSceneLayout};
    use crate::battle_view::{tests::headless_battle_app, trainers};
    use crate::encounter_terrain::EncounterTerrain;
    use bevy::prelude::{Vec2, Vec3};
    use crystal_render_api::{
        VisualBattleCue, VisualBattleCueKind, VisualBattleFrame, VisualBattleSide,
        VisualBattleTrainer,
    };

    #[test]
    fn commands_and_actions_keep_marks_and_respond_to_the_presented_clock() {
        let app = headless_battle_app();
        let mut frame = app.world().resource::<VisualBattleFrame>().clone();
        frame.map_id = "MnWinona".into();
        frame.selecting_command = true;
        frame.trainers[0] = Some(VisualBattleTrainer {
            source_id: "chris".into(),
            visible: false,
            release_progress: None,
        });
        let body = BattleBody::modeled(
            "KINDLIT",
            Vec3::new(-0.4, 0., -0.4),
            Vec3::new(0.4, 1.4, 0.4),
            1.,
        )
        .with_source_card_envelope(1.);
        let pair = [Some(body); 2];
        let viewport = Vec2::new(1280., 720.);
        let mut base = BattleSceneLayout::for_bodies(pair, viewport);
        trainers::compose(&mut base, &frame, pair);
        let mut camera = Director {
            bodies: pair,
            idle: pair,
            ..Director::default()
        };
        let mut terrain = EncounterTerrain::default();
        let start = camera.singles(&base, &frame, &mut terrain, viewport, 0., false);
        let moving = camera.singles(&base, &frame, &mut terrain, viewport, 0.1, false);
        assert_ne!(start.camera, moving.camera);
        for seconds in [0., 2., 4., 6., 8., 10., 12., 14.] {
            let view = compose(&base, &frame, pair, Shot::command(seconds), viewport)
                .expect("valid command camera");
            assert_eq!(view.origins, base.origins);
            assert_eq!(view.body_poses, base.body_poses);
            assert_eq!(view.hit_anchors, base.hit_anchors);
            let subject = match seconds as u8 {
                4 | 6 => Some(1),
                12 | 14 => Some(0),
                _ => None,
            };
            assert_eq!(view.portrait_subject, subject);
            assert_eq!(trainers::station(&base, 0), trainers::station(&view, 0));
            let [a, b] = view.hit_anchors.map(view.projector(viewport));
            assert!(a.x < b.x, "crossed the battle axis at {seconds}");
        }
        frame.selecting_command = false;
        frame.cues.push(VisualBattleCue {
            kind: VisualBattleCueKind::Move,
            side: VisualBattleSide::Player,
            move_id: "EMBER".into(),
            element: "FIRE".into(),
            progress: 0.4,
            damaging: true,
        });
        let release = camera.singles(&base, &frame, &mut terrain, viewport, 0., false);
        assert_ne!(release.camera, moving.camera);
        assert_eq!(
            release,
            camera.singles(&base, &frame, &mut terrain, viewport, 0.1, false)
        );
        assert_eq!(camera.last.as_ref().map(|shot| shot.0), Some(Beat::Move(0)));
        frame.cues[0].progress = 0.8;
        assert_ne!(
            release.camera,
            camera
                .singles(&base, &frame, &mut terrain, viewport, 0., false)
                .camera
        );
        frame.cues[0].kind = VisualBattleCueKind::Impact;
        frame.cues[0].side = VisualBattleSide::Enemy;
        let reaction = camera.singles(&base, &frame, &mut terrain, viewport, 0., false);
        assert_eq!(reaction.portrait_subject, Some(1));
        assert_eq!(
            camera.last.as_ref().map(|shot| shot.0),
            Some(Beat::Reaction(1))
        );
        frame.cues.clear();
        assert_eq!(
            reaction,
            camera.singles(&base, &frame, &mut terrain, viewport, 0.1, false)
        );
        frame.selecting_command = true;
        assert_eq!(
            base,
            camera.singles(&base, &frame, &mut terrain, viewport, 0.1, true)
        );
    }
}
