//! Sunlight shared by the connected Minnesota landscape.
use bevy::math::{Vec2, Vec3, Vec4};
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use crate::{cave_water, footing, minnesota};

/// Reserved vertex role for rooted Minnesota trees. Y carries maximum flex.
pub(super) const CROWN_UV: f32 = 86_300.;

/// Keep the sun off the camera axis most of the day. In the afternoon the
/// low western key rakes across the fronts of the buildings and the paths.
pub(super) fn direction(second: u32) -> Vec3 {
    let hour = (second % 86_400) as f32 / 3600.0;
    let phase = (hour - 12.0) * std::f32::consts::PI / 14.;
    let (west, altitude) = phase.sin_cos();
    // At midday the old key fell almost directly behind the facades.
    // Carry the shadow across the footpath. Both ends of the arc still
    // meet the original dawn and evening directions.
    let high = altitude.max(0.);
    let daylight = Vec3::new(
        28. - 410. * west - 98. * high * high,
        144. + 145. * high,
        118. + 48. * high,
    );
    // The moon keeps the existing night direction, including at midnight.
    let blend = ((hour - 4.).min(20. - hour) * 0.5).clamp(0., 1.);
    Vec3::new(-180., 260., 220.).lerp(daylight, blend * blend * (3. - 2. * blend))
}

/// Only the small region table is retained. The source atlas and actor list
/// never enter this cache. A connected edge changes local coordinates but
/// must leave a passing patch of sunlight in the same place.
#[derive(Default)]
pub(super) struct SunPlane {
    previous: VisualWorldFrame,
    offset: Vec2,
}

impl SunPlane {
    pub(super) fn sample(&mut self, frame: &VisualWorldFrame, still: bool) -> Vec4 {
        if !frame.active || !minnesota::outdoors(&frame.map_id) || frame.tile_size.x <= 0. {
            self.offset = Vec2::ZERO;
            if !self.previous.map_id.is_empty() {
                self.previous = VisualWorldFrame::default();
            }
            return Vec4::ZERO;
        }
        if self.previous.map_id != frame.map_id {
            self.offset = self
                .previous
                .connected_source_shift(frame)
                .map_or(Vec2::ZERO, |shift| self.offset - shift.as_vec2());
            self.previous.map_id.clone_from(&frame.map_id);
            self.previous
                .source_regions
                .clone_from(&frame.source_regions);
        }
        let grid = cave_water::registration(frame);
        let origin = Vec2::new(grid.z, grid.w) / grid.y + self.offset;
        Vec4::new(
            origin.x,
            origin.y,
            grid.y.recip(),
            if still { 0. } else { 1. },
        )
    }
}

pub(super) const MAX_CONTACTS: usize = 8;

/// A pair of supports in world space. A stopped cyclist can also plant
/// a shoe. The terrain shader has a fixed budget for the whole scene.
pub(super) enum Footprint {
    Shoes([[Vec3; 2]; 2]),
    Points {
        centers: [Vec3; 2],
        radius: f32,
        brace: Option<[Vec3; 2]>,
    },
}

impl Footprint {
    fn project(self, support: f32, unit: f32) -> ([Vec4; 2], Option<Vec4>) {
        let shoe = |sole| shoe_contact(sole, support, unit);
        match self {
            Self::Shoes(pair) => (pair.map(shoe), None),
            Self::Points { centers, radius, brace } => {
                let grid = 128. / unit;
                let radius = radius.clamp(0.12 * unit, 0.58 * unit);
                let points = centers.map(|mut p| {
                    p.y = p.y.max(support);
                    (p.extend(-radius) * grid).round() / grid
                });
                (points, brace.map(shoe))
            }
        }
    }
}

// Move pressure toward the ball of the foot on push-off and back to the
// heel on landing. A negative radius tells ground_occlusion to use the
// shoe profile. Keep the lift in world Y so an airborne foot loses contact.
fn shoe_contact([heel, toe]: [Vec3; 2], support: f32, unit: f32) -> Vec4 {
    let length = heel.distance(toe).clamp(unit * 0.23, unit * 0.65);
    let roll = ((heel.y - toe.y) / length * 1.65).clamp(-1., 1.);
    let mut center = heel.lerp(toe, 0.5 + roll * 0.39);
    center.y = support.max(heel.y.min(toe.y) + 0.12 * (heel.y - toe.y).abs());
    // Subpixel ankle settling needn't re-upload the terrain material.
    let grid = 128. / unit;
    let radius = (length * 0.61 * (1. - 0.15 * roll.abs())).max(unit * 0.17);
    (center.extend(-radius) * grid).round() / grid
}

/// A small, height-limited umbra at the actual feet keeps actors grounded
/// where the light is too soft for a directional shadow. Select the closest
/// actors without sorting or rebuilding the world mesh.
pub(super) fn contacts(
    frame: &VisualWorldFrame,
    heights: &[f32],
    flying_partner: Option<VisualActorId>,
    footprint: impl Fn(VisualActorId) -> Option<Footprint>,
) -> [Vec4; MAX_CONTACTS] {
    let mut result = [Vec4::ZERO; MAX_CONTACTS];
    if !frame.active || !frame.map_id.starts_with("Mn") || frame.tile_size.x <= 0. {
        return result;
    }
    let mut distances = [f32::INFINITY; MAX_CONTACTS];
    let mut actors = [None; MAX_CONTACTS];
    for actor in &frame.actors {
        if flying_partner == Some(actor.id) || matches!(
            actor.id,
            VisualActorId::Effect(_) | VisualActorId::SurfMount
        ) {
            continue;
        }
        let foot = footing::actor_ground_point(frame, actor);
        let distance = foot.distance_squared(frame.view_center);
        let Some(slot) = distances.iter().position(|&d| d > distance) else {
            continue;
        };
        let Some(height) = footing::resolved_footing_height(frame, foot, heights) else {
            continue;
        };
        distances[slot..].rotate_right(1);
        result[slot..].rotate_right(1);
        actors[slot..].rotate_right(1);
        actors[slot] = Some(actor.id);
        distances[slot] = distance;
        let radius = actor
            .size
            .x
            .clamp(frame.tile_size.x, 2.4 * frame.tile_size.x)
            * 0.39;
        result[slot] = footing::visual_point_to_voxel(foot, height).extend(radius);
    }
    // Spend spare slots on the closest pairs. In a crowd reserve one for
    // the lead figure's other support. A braking foot has lower priority
    // than either wheel or another nearby actor's pair of feet.
    let mut next = actors.iter().take_while(|id| id.is_some()).count().min(MAX_CONTACTS - 1);
    let mut planted = None;
    for (index, id) in actors.into_iter().flatten().enumerate() {
        if next == MAX_CONTACTS || index >= next {
            break;
        }
        let Some(pair) = footprint(id) else { continue };
        let ([first, second], brace) = pair.project(result[index].y, frame.tile_size.x);
        result[index] = first;
        result[next] = second;
        planted = planted.or(brace);
        next += 1;
    }
    if next < MAX_CONTACTS && let Some(foot) = planted {
        result[next] = foot;
    }
    result
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, UVec2, Vec2, Vec3, Vec4};
    use crystal_render_api::{VisualSourceRegion, VisualWorldFrame};

    use super::{SunPlane, direction, shoe_contact};

    #[test]
    fn contact_rolls_from_heel_to_toe_and_lifts_off_the_support() {
        let footprint = |heel, toe| {
            shoe_contact(
                [Vec3::new(12., heel, -2.), Vec3::new(12., toe, 2.)],
                8.,
                8.,
            )
        };
        let landing = footprint(8., 9.5);
        let planted = footprint(8., 8.);
        let pushing = footprint(9.5, 8.);
        let lifted = footprint(11., 11.);
        assert!(landing.z < -0.7 && pushing.z > 0.7);
        assert_eq!(planted.z, 0.);
        assert!(planted.w < landing.w && landing.w < 0.);
        assert_eq!(footprint(7.75, 7.75), planted);
        assert_eq!(lifted.y - planted.y, 3.);
        assert_eq!(lifted.w, planted.w);
    }

    #[test]
    fn afternoon_light_clears_the_default_camera() {
        let morning = direction(9 * 3600);
        let afternoon = direction(15 * 3600);
        assert!(morning.x > 0.7 * morning.y);
        assert!(afternoon.x < -0.7 * afternoon.y);
        assert!(afternoon.z > 0. && afternoon.y > 0.);
        assert_eq!(morning, direction(33 * 3600));
        let noon = direction(12 * 3600);
        assert!(noon.x.abs() > 0.2 * noon.y);
        assert!(noon.y > noon.z);
    }

    #[test]
    fn cloud_plane_tracks_connected_sources_and_never_enters_a_room() {
        let region = |map: &str, x| VisualSourceRegion {
            map_id: map.into(),
            origin: IVec2::new(x, 0),
            size: UVec2::splat(64),
        };
        let mut frame = VisualWorldFrame {
            active: true,
            map_id: "MnWinona".into(),
            source_regions: vec![region("MnWinona", 0), region("MnR01C00R00", 64)].into(),
            grid_size: UVec2::splat(64),
            tile_size: Vec2::splat(8.),
            ..Default::default()
        };
        let mut plane = SunPlane::default();
        let initial = plane.sample(&frame, false);
        frame.view_center.x += 10.;
        assert_eq!(plane.sample(&frame, false), initial);
        frame.map_id = "MnR01C00R00".into();
        frame.source_regions = vec![region("MnR01C00R00", 0), region("MnWinona", -64)].into();
        frame.grid_origin.x -= 64;
        let still = plane.sample(&frame, true);
        assert_eq!(still.truncate(), initial.truncate());
        assert_eq!(still.w, 0.);
        frame.map_id = "MnWinonaHome1F".into();
        assert_eq!(plane.sample(&frame, false), Vec4::ZERO);
    }
}
