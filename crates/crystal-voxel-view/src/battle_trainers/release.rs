//! Both the live trainer and the fixed-camera sheet carry the ball under
//! the trainer root. Sample the hand first, then let the ball fly on its own.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    Assets, Commands, Entity, Handle, Mesh, Mesh3d, MeshMaterial3d, Quat, StandardMaterial,
    Transform, Vec3, Visibility,
};

use crate::new_bark_actors::trainer_motion::THROW_RELEASE;
use crate::open_people_skin::Person;

const RADIUS: f32 = 0.045;

/// Camera margin for the outstretched arm. Free flight uses the space
/// between the two battle marks already framed by the camera.
pub(super) fn arm_reach(height: f32) -> f32 {
    (0.55 * height).max(0.45)
}

#[derive(Clone)]
pub(crate) struct Ball {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl Ball {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            mesh: meshes.add(super::super::capture_ball_mesh().into_mesh()),
            material: materials.add(StandardMaterial {
                perceptual_roughness: 0.36,
                metallic: 0.12,
                ..StandardMaterial::default()
            }),
        }
    }

    pub(crate) fn spawn(&self, commands: &mut Commands, root: Entity, layer: usize) -> Entity {
        let entity = commands.spawn((
            Mesh3d(self.mesh.clone()),
            MeshMaterial3d(self.material.clone()),
            RenderLayers::layer(layer),
            Visibility::Hidden,
        )).id();
        commands.entity(root).add_child(entity);
        entity
    }
}

#[derive(Default)]
pub(crate) struct Flight {
    previous: Option<(f32, Transform)>,
    launch: Option<Transform>,
}

impl Flight {
    /// Position in trainer space. If two displayed frames straddle the
    /// release, interpolate the launch point once, then ignore the returning
    /// wrist. Reset on a new exit or an interrupted throw.
    pub(crate) fn sample(
        &mut self,
        person: &Person,
        progress: f32,
        opponent_distance: Option<f32>,
        to_partner: bool,
    ) -> Option<Transform> {
        if progress >= 1. {
            return None;
        }
        let pose = if progress < THROW_RELEASE {
            let hand = person.ball_grip(RADIUS)?;
            self.launch = None;
            self.previous = Some((progress, hand));
            hand
        } else {
            let start = if let Some(start) = self.launch {
                start
            } else {
                let hand = person.ball_grip(RADIUS)?;
                let start = self.previous.map_or(hand, |(t, p)| {
                    let u = (THROW_RELEASE - t) / (progress - t);
                    Transform::from_translation(p.translation.lerp(hand.translation, u))
                        .with_rotation(p.rotation.slerp(hand.rotation, u))
                });
                self.launch = Some(start);
                start
            };
            let age = (progress - THROW_RELEASE) / (1. - THROW_RELEASE);
            let spin = Quat::from_rotation_x(age * std::f32::consts::TAU * 1.2);
            let height = person.rig.height * person.model_scale.y;
            let remaining = ((1. - age) * (10. / 3.)).clamp(0., 1.);
            let size = remaining * remaining * (3. - 2. * remaining);
            let mut point = arc(start.translation, height, opponent_distance, age);
            if to_partner && let Some(distance) = opponent_distance {
                point.z = start.translation.z + (distance - start.translation.z) * age;
            }
            Transform::from_translation(point)
                .with_rotation(spin * start.rotation)
                .with_scale(Vec3::splat(size))
        };
        // The original model radius is 0.19. Cancel the character's build
        // and height. The parent supplies facing and battle-world scale.
        let inverse = person.model_scale.recip();
        Some(Transform {
            translation: pose.translation * inverse,
            rotation: pose.rotation,
            scale: inverse * (RADIUS / 0.19) * pose.scale,
        })
    }
}

/// Measure the throw from the palm, independent of how far the trainer
/// stepped. Leave room for the opponent on a compact stage. The sample
/// sheet has no opposing mark and shows the full travel.
fn arc(start: Vec3, height: f32, opponent_distance: Option<f32>, t: f32) -> Vec3 {
    let range = 0.62 * height;
    let carry = opponent_distance.map_or(range, |distance| {
        range.min(0.56 * (distance - start.z).max(0.))
    });
    let end = Vec3::new(0., 0.32, start.z + carry);
    // Keep forward speed through the whole throw. The upward component
    // at release follows the hand even on the last ten short source ticks.
    let lift = (start.y - end.y).max(0.) + 0.58 * height;
    start.lerp(end, t) + Vec3::Y * (lift * t * (1. - t))
}

#[cfg(test)]
mod tests {
    use super::arc;
    use bevy::math::Vec3;

    #[test]
    fn shell_carries_forward_until_the_sendout() {
        let start = Vec3::new(-0.21, 0.96, 0.78);
        for height in [1.14, 1.38] {
            let mark = Some(1.9);
            let mut previous = arc(start, height, mark, 0.);
            assert_eq!(previous, start);
            assert!(arc(start, height, mark, 0.2).y > start.y);
            for tick in 1..=10 {
                let point = arc(start, height, mark, tick as f32 / 10.);
                assert!(point.z > previous.z && point.x > previous.x);
                previous = point;
            }
            assert!(previous.z > start.z + 0.5 && previous.z < 1.9);
            assert!(arc(start, height, None, 1.).z > previous.z);
            assert!(previous.x.abs() < 1e-6 && (previous.y - 0.32).abs() < 1e-6);
        }
    }
}
