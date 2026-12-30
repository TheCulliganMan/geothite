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
        if progress >= 0.97 {
            return None;
        }
        let hand = person.ball_grip(RADIUS)?;
        let pose = if progress < THROW_RELEASE {
            self.launch = None;
            self.previous = Some((progress, hand));
            hand
        } else {
            let start = *self.launch.get_or_insert_with(|| {
                self.previous.map_or(hand, |(t, p)| {
                    let u = (THROW_RELEASE - t) / (progress - t);
                    Transform::from_translation(p.translation.lerp(hand.translation, u))
                        .with_rotation(p.rotation.slerp(hand.rotation, u))
                })
            });
            let age = (progress - THROW_RELEASE) / (1. - THROW_RELEASE);
            let spin = Quat::from_rotation_x(age * std::f32::consts::TAU * 0.85);
            Transform::from_translation(arc(start.translation, progress))
                .with_rotation(spin * start.rotation)
        };
        // The original model radius is 0.19. Cancel the character's build
        // and height. The parent supplies facing and battle-world scale.
        let inverse = person.model_scale.recip();
        Some(Transform {
            translation: pose.translation * inverse,
            rotation: pose.rotation,
            scale: inverse * (RADIUS / 0.19),
        })
    }
}

fn arc(start: Vec3, progress: f32) -> Vec3 {
    let t = ((progress - THROW_RELEASE) / (1. - THROW_RELEASE)).clamp(0., 1.);
    let target = Vec3::Y * 0.32;
    let arch = 4. * t * (1. - t);
    start.lerp(target, t) + Vec3::new(0., 0.26, 0.22) * arch
}

#[cfg(test)]
mod tests {
    use super::{THROW_RELEASE, arc};
    use bevy::math::Vec3;

    #[test]
    fn release_arc_connects_hand_to_sendout_contact() {
        let start = Vec3::new(0.3, 1.2, 0.25);
        assert_eq!(arc(start, THROW_RELEASE), start);
        let target = Vec3::Y * 0.32;
        assert!(arc(start, 1.).distance(target) < 1e-6);
        let middle = arc(start, (THROW_RELEASE + 1.) * 0.5);
        assert!(middle.y > (start.y + target.y) * 0.5 && middle.z > start.z);
    }
}
