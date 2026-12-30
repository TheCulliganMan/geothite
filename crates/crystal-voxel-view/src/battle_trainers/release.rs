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

/// The camera reserves the whole path before the trainer becomes visible.
pub(super) fn reach(height: f32) -> f32 {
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
    pub(crate) fn sample(&mut self, person: &Person, progress: f32) -> Option<Transform> {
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
            let spin = Quat::from_rotation_x(age * std::f32::consts::TAU * 0.85);
            let height = person.rig.height * person.model_scale.y;
            let remaining = ((1. - age) * (10. / 3.)).clamp(0., 1.);
            let size = remaining * remaining * (3. - 2. * remaining);
            Transform::from_translation(arc(start.translation, height, age))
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

/// Both actors occupy the same contact. Aim over its forward edge, or the
/// shell would fly backwards through the returning arm to reach the feet.
/// Keep horizontal speed constant and let only the vertical path bend.
fn arc(start: Vec3, height: f32, t: f32) -> Vec3 {
    let front = (reach(height) - RADIUS).max(start.z);
    let end = Vec3::new(0., 0.32, front);
    let lift = (start.y - end.y).max(0.) + 0.09;
    start.lerp(end, t) + Vec3::Y * (lift * t * (1. - t))
}

#[cfg(test)]
mod tests {
    use super::{RADIUS, arc, reach};
    use bevy::math::Vec3;

    #[test]
    fn shell_carries_forward_until_the_sendout() {
        let start = Vec3::new(-0.21, 0.96, 0.48);
        for height in [1.14, 1.38] {
            let mut previous = arc(start, height, 0.);
            assert_eq!(previous, start);
            for tick in 1..=10 {
                let point = arc(start, height, tick as f32 / 10.);
                assert!(point.z > previous.z && point.x > previous.x);
                assert!(point.z + RADIUS <= reach(height) + 1e-6);
                previous = point;
            }
            assert!(previous.x.abs() < 1e-6 && (previous.y - 0.32).abs() < 1e-6);
        }
    }
}
