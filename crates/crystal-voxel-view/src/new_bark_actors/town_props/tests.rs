use std::time::Duration;

use bevy::math::{Vec3, vec3};
use bevy::prelude::{Assets, Mesh, Time, Transform};
use crystal_render_api::{VisualActorId, VisualBattleFrame, VisualWorldFrame};

use super::placement::{self, Piece, ROD_TIP, SPOUT};
use super::{PALM, TownGesture, geometry};
use crate::new_bark_actors::trainer_motion::TrainerPose;
use crate::new_bark_actors::{self, ModeledActors};

const ACTIONS: [TownGesture; 10] = [
    TownGesture::Wave,
    TownGesture::Offer,
    TownGesture::Tend,
    TownGesture::Sketch,
    TownGesture::Reel,
    TownGesture::LookUp,
    TownGesture::Lift,
    TownGesture::Cheer,
    TownGesture::Point,
    TownGesture::WarmHands,
];

#[test]
fn tools_have_finite_closed_sections_and_bounded_geometry() {
    for piece in [
        Piece::Pennant(0xef4935),
        Piece::Balloon,
        Piece::Foldout,
        Piece::Basket,
        Piece::Loaf,
        Piece::Cookie,
        Piece::Pretzel,
        Piece::Berries,
        Piece::Rope,
        Piece::Curds,
        Piece::Posy,
        Piece::Cocoa,
        Piece::RootBeer,
        Piece::Pot,
        Piece::Can,
        Piece::Drops,
        Piece::Pad,
        Piece::Pencil,
        Piece::Rod,
        Piece::Line,
        Piece::Creel,
        Piece::Glasses,
        Piece::Apples,
        Piece::Corn,
        Piece::Timber,
        Piece::Granite,
        Piece::Books,
    ] {
        let mesh = geometry::build(piece);
        let n = mesh.positions.len();
        assert!((32..2400).contains(&n), "{piece:?}: {n} vertices");
        assert_eq!(
            [mesh.uvs.len(), mesh.colors.len(), mesh.normals.len()],
            [n; 3]
        );
        assert!(mesh.indices.iter().all(|&i| (i as usize) < n));
        assert!(
            mesh.normals
                .iter()
                .all(|&normal| Vec3::from_array(normal).is_normalized()),
            "{piece:?}"
        );
        assert!(
            mesh.positions.iter().flatten().all(|v| v.abs() < 2.5),
            "{piece:?}"
        );
        assert!(mesh.colors.iter().flatten().all(|v| (0.0..=1.).contains(v)));
    }
}

#[test]
fn action_cycle_moves_the_tool_continuously_and_keeps_its_grips() {
    for action in ACTIONS {
        let mut trainer = TrainerPose::default();
        trainer.town = Some(action);
        let mut last: Option<Vec3> = None;
        let mut low = f32::MAX;
        let mut high = f32::MIN;
        let mut pours = 0;
        for i in 0..540 {
            let sample = trainer.gesture(i as f32 / 120., 3.7, 0., 0.22);
            let palms = [0, 1].map(|side| {
                let Some(target) = super::grip(action, &sample, side) else {
                    return Vec3::ZERO;
                };
                let shoulder = vec3(if side == 0 { 0.336 } else { -0.336 }, 2.36, 0.017);
                let [upper, forearm] = super::solve(shoulder, target, 0.471, 0.527 + PALM, side);
                assert!((upper.length() - 0.471).abs() < 1e-4);
                assert!((forearm.length() - (0.527 + PALM)).abs() < 1e-4);
                let palm = shoulder + upper + forearm;
                assert!(palm.distance(target) < 0.001, "{action:?} {i} {side}");
                palm
            });
            let parts = placement::parts(action, "MnWinona", 0, palms);
            let (_, main) = parts[0].expect("each activity has a held item");
            if let Some(previous) = last {
                assert!(
                    previous.distance(main.translation) < 0.06,
                    "{action:?} frame {i}"
                );
            }
            last = Some(main.translation);
            low = low.min(main.translation.y);
            high = high.max(main.translation.y);
            match action {
                TownGesture::Reel => {
                    let (_, leader) = parts[1].expect("fishing line");
                    assert!(main.transform_point(ROD_TIP).distance(leader.translation) < 0.001);
                    assert!(leader.transform_point(Vec3::NEG_Y).y < leader.translation.y - 0.9);
                }
                TownGesture::Tend => {
                    if let Some((Piece::Drops, drops)) = parts[2] {
                        let (_, can) = parts[1].expect("watering can");
                        assert!(can.transform_point(SPOUT).distance(drops.translation) < 0.001);
                        assert!(drops.transform_point(Vec3::Y).y < drops.translation.y);
                        pours += 1;
                    }
                }
                TownGesture::Lift | TownGesture::WarmHands | TownGesture::LookUp => {
                    assert!(main.translation.distance((palms[0] + palms[1]) * 0.5) < 0.001);
                }
                _ => {}
            }
        }
        assert!(high - low > 0.06, "{action:?} tool never lifted");
        if action == TownGesture::Tend {
            assert!((50..200).contains(&pours));
        }
    }
}

#[test]
#[ignore = "requires the supplied human rigs"]
fn field_tools_follow_the_skin_and_retire_with_the_action() {
    let mut app = new_bark_actors::tests::actor_test_app();
    let id = VisualActorId::Object(1);
    {
        let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
        frame.map_id = "MnBemidji".into();
        frame.actors[0].id = id;
        frame.actors[0].source_id = "mn_resident_fisher".into();
    }
    app.update();
    app.update();
    let tools = |state: &ModeledActors| {
        state.instances[&id]
            .carried
            .as_ref()
            .expect("pier gear")
            .0
            .map(|part| part.expect("rod, leader and creel").1)
    };
    let entities = tools(app.world().resource::<ModeledActors>());
    let meshes = app.world().resource::<Assets<Mesh>>().len();
    let mut low = f32::MAX;
    let mut high = f32::MIN;
    for _ in 0..240 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(40));
        app.update();
        let state = app.world().resource::<ModeledActors>();
        let person = &state.instances[&id].person;
        assert_eq!(tools(state), entities);
        let rod = app.world().get::<Transform>(entities[0]).expect("rod");
        let left = super::hands(&person.rig, person.sampled_pose())[0];
        assert!(rod.translation.distance(left) < 0.001);
        low = low.min(left.y);
        high = high.max(left.y);
    }
    assert!(high - low > 0.6);
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), meshes);
    app.insert_resource(crate::ReducedMotion(true));
    app.update();
    assert!(
        entities
            .into_iter()
            .all(|e| app.world().get_entity(e).is_err())
    );
    app.insert_resource(crate::ReducedMotion(false));
    app.update();
    let restored = tools(app.world().resource::<ModeledActors>());
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), meshes);
    app.insert_resource(VisualBattleFrame {
        active: true,
        ..Default::default()
    });
    app.update();
    assert!(
        restored
            .into_iter()
            .all(|e| app.world().get_entity(e).is_err())
    );
}
