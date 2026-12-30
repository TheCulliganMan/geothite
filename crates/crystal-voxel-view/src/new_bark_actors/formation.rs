//! Make room for the trainer when a flying partner crosses the near
//! side of the view. The ground trail still supplies heading and speed.

use std::f32::consts::FRAC_PI_4;

use bevy::math::{Vec2, Vec3};
use crystal_render_api::{VisualActor, VisualActorId, VisualWorldFrame};

use super::attention::open_column;
use super::travel::approach;
use super::turn_steps::ease;
use super::{CreatureScale, actor_ground_point, modeled_character_height};
use crate::VoxelCameraControls;
use crate::species_rig::SpeciesRig;

#[derive(Default)]
pub(super) struct Formation {
    pub(super) airborne: Option<VisualActorId>,
    side: Option<f32>,
    shift: Option<Vec3>,
    velocity: Vec3,
}

impl Formation {
    /// Return a map displacement and additional height in field pixels.
    /// Stay on the chosen shoulder through a turn. A crowded
    /// shoulder leaves more of the clearance to the climb.
    pub(super) fn offset(
        &mut self,
        frame: &VisualWorldFrame,
        camera: VoxelCameraControls,
        partner: &VisualActor,
        player: &VisualActor,
        rig: &SpeciesRig,
        scale: CreatureScale,
        dt: Option<f32>,
    ) -> (Vec2, f32) {
        self.airborne = Some(partner.id);
        let right = Vec2::from_angle(camera.rotation_step * FRAC_PI_4);
        let forward = right.perp();
        let foot = actor_ground_point(frame, partner);
        let gap = (actor_ground_point(frame, player) - foot) / scale.square;
        let depth = gap.dot(forward);
        let across = -gap.dot(right);
        let span = (rig.neutral_bounds.1.x - rig.neutral_bounds.0.x) * scale.model / scale.square;
        let breadth = (span * 0.5).clamp(0.23, 1.);
        let lane = 0.40 + 0.48 * breadth;
        let overlap = ease((depth - 0.08) / 0.82) * ease((lane - across.abs()) / (lane - 0.24));
        let mut goal = Vec3::ZERO;
        if camera.first_person || overlap == 0. {
            self.side = None;
        } else {
            // Keep the body at its authored size. Test both the shoulder
            // and the route to it before committing to that side.
            let advance = forward * (0.57 * depth.min(1.));
            let slope = camera.pitch_degrees.clamp(5., 52.).to_radians().tan();
            let room = |offset: Vec2| {
                let point = foot + offset * scale.square;
                if !open_column(frame, point) || !open_column(frame, foot.lerp(point, 0.5)) {
                    return 0.;
                }
                // A transient grass rustle under a wing is not an obstacle.
                frame.actors
                    .iter()
                    .filter(|a| {
                        a.id != partner.id
                            && matches!(a.id, VisualActorId::Object(_) | VisualActorId::RemotePlayer(_))
                    })
                    .map(|a| actor_ground_point(frame, a).distance(point) / scale.square)
                    .fold(1., f32::min)
            };
            let shoulder = |sign: f32| {
                let reach = (lane - sign * across).clamp(0., lane);
                advance + right * (sign * reach)
            };
            let side = *self.side.get_or_insert_with(|| {
                let bias = across.clamp(-0.3, 0.3);
                if room(shoulder(1.)) + bias > room(shoulder(-1.)) { 1. } else { -1. }
            });
            let route = shoulder(side);
            let open = ease((room(route) - 0.42) / 0.5);
            let mut shift = route * open;
            let mut rise = 0.41 * breadth + 0.48 * slope + 0.65 * (1. - open);
            // A clear floor can still put a tail over the face of a person
            // one row back. Project the row spacing onto the vertical axis.
            // Stay on the same shoulder as that person passes behind us.
            let mut cover = 0.0_f32;
            for actor in &frame.actors {
                if !matches!(actor.id, VisualActorId::Object(_) | VisualActorId::RemotePlayer(_)) {
                    continue;
                }
                let delta = (actor_ground_point(frame, actor) - foot) / scale.square - shift;
                let behind = delta.dot(forward);
                let margin = 0.23 + 0.57 * breadth - delta.dot(right).abs();
                if behind <= 0. || behind > 3. || margin <= 0. {
                    continue;
                }
                let Some(height) = modeled_character_height(frame, actor) else { continue; };
                let projected = height / scale.square + behind * slope - rise;
                let aligned = ease((projected - 0.83) / 0.56) * ease((3.2 - projected) / 0.85);
                cover = cover.max(aligned * ease(margin / 0.52) * ease((3. - behind) / 0.7));
            }
            if cover > 0. {
                // Reserve room at the top and sides for a full upstroke
                // as the camera closes in. Preserve the trainer clearance.
                let room_in_view = 1. - 0.23 * ease((camera.zoom_step - 2.) / 2.);
                let drift = right * (side * 0.27 * breadth * room_in_view);
                let space = open * ease((room(route + drift) - 0.42) / 0.5);
                shift += drift * (cover * space);
                rise += (0.51 - 0.15 * space) * breadth * cover * room_in_view;
            }
            goal = shift.extend(rise) * overlap;
        }
        // Integrate in map axes so an orbit cannot jump the model from
        // one wingtip to the other. Never feed this into travel cadence.
        let mut shift = self.shift.unwrap_or(goal);
        if let Some(dt) = dt.filter(|t| (0.0..=0.25).contains(t)) {
            for axis in 0..3 {
                shift[axis] = approach(shift[axis], &mut self.velocity[axis], goal[axis], 22., dt);
            }
        } else {
            shift = goal;
            self.velocity = Vec3::ZERO;
        }
        self.shift = Some(shift);
        (shift.truncate() * scale.square, shift.z * scale.square)
    }
}
