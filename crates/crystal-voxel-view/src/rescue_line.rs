//! The intake crew takes up slack with each pull. Both views follow the
//! interpolated field actors, including while the printer is stopped.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::{
    Assets, Color, Commands, Component, Cylinder, Entity, GlobalTransform, Mesh, Mesh3d,
    MeshMaterial3d, Quat, Query, Res, ResMut, Resource, Sprite, StandardMaterial, Transform, Vec2,
    Vec3, Without,
};
use crystal_render_api::VisualActorId;

use super::human_locomotion::{rotate_world, world};
use super::new_bark_actors::ModeledActors;
use super::open_people::PersonRig;
use super::{VOXEL_RENDER_LAYER, VoxelViewSettings, VoxelViewStatus};

/// Ivy, Iver and Finn in that order, with their classic sprite centers.
/// The field renderer clears this once any participant leaves the scene.
#[derive(Resource, Default)]
pub struct RescueCrew(pub Option<[(VisualActorId, Vec2); 3]>);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Grip {
    side: f32,
    pull: f32,
}

impl RescueCrew {
    fn drop_pixels(&self) -> Option<f32> {
        let [ivy, iver, _] = self.0?;
        let drop = ivy.1.y - iver.1.y;
        (5.0..=144.).contains(&drop).then_some(drop)
    }

    pub(crate) fn grip(&self, actor: VisualActorId) -> Option<Grip> {
        let drop = self.drop_pixels()?;
        let index = self.0?.iter().position(|(id, _)| *id == actor)?;
        // The middle of each tile is the loaded part of the stroke. Use
        // Iver's actual travel so a paused dialogue never repeats a tug.
        let phase = (drop / 32.).fract();
        Some(Grip {
            side: [1., 0., -1.][index],
            pull: 4. * phase * (1. - phase),
        })
    }
}

impl Grip {
    pub(crate) fn pose(self, rig: &PersonRig, joints: &mut [Transform], wrists: &[usize]) {
        for &wrist in wrists {
            let Some(lower) = rig.parents[wrist] else {
                continue;
            };
            let Some(upper) = rig.parents[lower] else {
                continue;
            };
            let at = |node| world(rig, joints, node).transform_point3(Vec3::ZERO);
            let side = at(upper).x.signum();
            // Each helper uses the inside arm. Iver braces both arms
            // apart so the rope clears his shoulders even during a step.
            let (reach, fold, spread) = if self.side == 0. {
                (0.74, 1.04 + 0.20 * self.pull, 0.52)
            } else if side == self.side {
                (0.68 - self.pull * 0.38, 0.71 + 0.83 * self.pull, 0.19)
            } else {
                continue;
            };
            let aim = |angle: f32| Vec3::new(side * spread, -angle.cos(), angle.sin()).normalize();
            let raise = Quat::from_rotation_arc((at(lower) - at(upper)).normalize(), aim(reach));
            let forearm = raise * (at(wrist) - at(lower)).normalize();
            rotate_world(rig, joints, upper, raise);
            rotate_world(
                rig,
                joints,
                lower,
                Quat::from_rotation_arc(forearm, aim(reach + fold)),
            );
        }
    }
}

const SECTIONS: usize = 8;
const GOLD: Color = Color::srgb(1., 0.82, 0.07);

#[derive(Component)]
pub(super) struct Strand {
    index: usize,
    modeled: bool,
}

// A fixed number of short spans keeps the ends on the actual wrists. The
// rope dips further as the gap closes, then the helpers take it in.
fn span(index: usize, hands: [[Vec3; 2]; 2], modeled: bool) -> Transform {
    let [from, to] = hands[index / SECTIONS];
    let length = from.distance(to);
    let sag = ((150. - length) * 0.16).clamp(3., 16.);
    let point = |i: usize| {
        let t = i as f32 / SECTIONS as f32;
        from.lerp(to, t) - Vec3::Y * (4. * t * (1. - t) * sag)
    };
    let i = index % SECTIONS;
    let (a, b) = (point(i), point(i + 1));
    let segment = b - a;
    let thickness = if modeled { 2.1 } else { 3. };
    Transform {
        translation: (a + b) * 0.5,
        rotation: Quat::from_rotation_arc(Vec3::Y, segment.try_normalize().unwrap_or(Vec3::Y)),
        scale: Vec3::new(thickness, segment.length() + 0.6, thickness),
    }
}

fn ends(
    crew: &RescueCrew,
    settings: &VoxelViewSettings,
    status: &VoxelViewStatus,
    actors: &ModeledActors,
    joints: &Query<&GlobalTransform, Without<Strand>>,
) -> Option<[[Vec3; 2]; 2]> {
    let [ivy, iver, finn] = crew.0?;
    // Release at the top tread, before the crew walks out. The signed
    // distance is in playfield pixels and independent of camera orbit.
    crew.drop_pixels()?;
    if !settings.enabled {
        let grip = |p: Vec2, dx| (p + Vec2::new(dx, -6.)).extend(2.45);
        return Some([
            [grip(ivy.1, 12.), grip(iver.1, -12.)],
            [grip(finn.1, -12.), grip(iver.1, 12.)],
        ]);
    }
    if !status.active || status.scene_held {
        return None;
    }
    let grips = |id| {
        let [a, b] = actors.wrists(id)?;
        let a = joints.get(a).ok()?.translation();
        let b = joints.get(b).ok()?.translation();
        // In the intake, west is Ivy's side of the stairs.
        Some(if a.x < b.x { [a, b] } else { [b, a] })
    };
    let [west, east] = grips(iver.0)?;
    Some([[grips(ivy.0)?[1], west], [grips(finn.0)?[0], east]])
}

type Spans<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Strand,
        &'static mut Transform,
        &'static mut GlobalTransform,
    ),
>;

pub(super) fn draw(
    mut commands: Commands,
    crew: Res<RescueCrew>,
    (settings, status, actors): (
        Res<VoxelViewSettings>,
        Res<VoxelViewStatus>,
        Res<ModeledActors>,
    ),
    joints: Query<&GlobalTransform, Without<Strand>>,
    mut spans: Spans,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let ends = ends(&crew, &settings, &status, &actors, &joints);
    let modeled = settings.enabled;
    let mut retained = false;
    for (entity, strand, mut local, mut world) in &mut spans {
        if let Some(points) = ends
            && strand.modeled == modeled
        {
            *local = span(strand.index, points, modeled);
            *world = GlobalTransform::from(*local);
            retained = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some(points) = ends.filter(|_| !retained) else {
        return;
    };
    let geometry = modeled.then(|| {
        let mesh = meshes.add(Cylinder::new(1., 1.));
        let material = materials.add(StandardMaterial {
            base_color: GOLD,
            perceptual_roughness: 0.85,
            ..Default::default()
        });
        (mesh, material)
    });
    for index in 0..2 * SECTIONS {
        let t = span(index, points, modeled);
        let mut part = commands.spawn((Strand { index, modeled }, t, GlobalTransform::from(t)));
        if let Some((mesh, material)) = &geometry {
            part.insert((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(VOXEL_RENDER_LAYER),
            ));
        } else {
            part.insert(Sprite::from_color(GOLD, Vec2::ONE));
        }
    }
}

#[test]
fn the_crew_pulls_once_per_stair_and_releases_on_the_landing() {
    let actor = VisualActorId::Object;
    let position = |drop: f32| {
        RescueCrew(Some([
            (actor(3), Vec2::ZERO),
            (actor(4), Vec2::new(32., -drop)),
            (actor(5), Vec2::new(64., 0.)),
        ]))
    };
    for (drop, pull) in [(64., 0.), (48., 1.), (32., 0.), (16., 1.)] {
        for (id, side) in [(3, 1.), (4, 0.), (5, -1.)] {
            let grip = position(drop).grip(actor(id)).expect("taut line");
            assert_eq!((grip.side, grip.pull), (side, pull));
        }
        assert!(position(drop).grip(actor(6)).is_none());
    }
    assert!(position(0.).grip(actor(4)).is_none());
}

#[test]
fn both_lines_follow_the_hands_and_dip_between_them() {
    for modeled in [false, true] {
        for distance in [128., 64., 24.] {
            let hands = [
                [Vec3::new(-52., 40., 0.), Vec3::new(-10., 40., distance)],
                [Vec3::new(52., 40., 0.), Vec3::new(10., 40., distance)],
            ];
            for (i, [start, end]) in hands.into_iter().enumerate() {
                let first = span(i * SECTIONS, hands, modeled);
                let last = span((i + 1) * SECTIONS - 1, hands, modeled);
                let middle = span(i * SECTIONS + SECTIONS / 2, hands, modeled);
                assert!(first.transform_point(Vec3::NEG_Y * 0.5).distance(start) < 0.4);
                assert!(last.transform_point(Vec3::Y * 0.5).distance(end) < 0.4);
                assert!((22.0..40.).contains(&middle.translation.y));
            }
        }
    }
}
