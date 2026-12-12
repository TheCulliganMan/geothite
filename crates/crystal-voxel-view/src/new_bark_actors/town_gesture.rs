//! Small, recurring activities for stationary residents. Published actors
//! supply both the cast and the timing. No new objects or movement events.

use crystal_render_api::{VisualActor, VisualActorId, VisualWorldFrame};

use super::trainer_motion::Gesture;
use crate::footing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TownGesture {
    Wave,
    Offer,
    Tend,
    Sketch,
    Reel,
    LookUp,
    Lift,
    Cheer,
    Point,
    WarmHands,
}

/// The object index is local to its source map. Connected actors reserve
/// the high half for that map's identity and keep the same low 16 bits.
pub(super) fn for_actor(frame: &VisualWorldFrame, actor: &VisualActor) -> Option<TownGesture> {
    let (map, slot) = address(frame, actor)?;
    let source = actor
        .source_id
        .strip_prefix("mn_resident_")
        .unwrap_or(&actor.source_id);
    activity(map, slot, source)
}

pub(super) fn address<'a>(
    frame: &'a VisualWorldFrame,
    actor: &VisualActor,
) -> Option<(&'a str, u32)> {
    let VisualActorId::Object(id) = actor.id else {
        return None;
    };
    let map = if id & 0x8000_0000 == 0 {
        frame.map_id.as_ref()
    } else {
        let cell = footing::tile_at_visual_point(frame, footing::actor_ground_point(frame, actor))?;
        let owner = frame.source_map_at(cell.x, cell.y);
        if owner == frame.map_id.as_ref() {
            return None;
        }
        owner
    };
    Some((map, id & 0xffff))
}

// Check the shared sheet as well as the zero-based object index. A story
// portrait, costume replacement or another resident keeps its ordinary idle.
fn activity(map: &str, slot: u32, source: &str) -> Option<TownGesture> {
    use TownGesture::{Cheer, Lift, LookUp, Offer, Point, Reel, Sketch, Tend, WarmHands, Wave};
    Some(match (map, slot, source) {
        ("MnWinona", 0, "fisher") => Wave, // barges below the steps
        ("MnWinona", 1, "teacher") => Point,
        ("MnRochester", 0, "teacher") => Wave,
        ("MnRochester", 1, "gramps") => Tend,
        ("MnMankato", 0, "pokefan_m") => Cheer,
        ("MnMankato", 1, "teacher") => Tend,
        ("MnMoorhead", 0, "fisher") => Sketch,
        ("MnMoorhead", 1, "pokefan_m") => WarmHands,
        ("MnMoorhead", 2, "teacher") => Tend,
        ("MnMoorhead", 3, "cooltrainer_m") => LookUp,
        ("MnMoorhead", 4, "gentleman") => Wave,
        ("MnMinneapolis", 0 | 8, "teacher") => Point,
        ("MnMinneapolis", 2 | 7, "fisher") => Point,
        ("MnMinneapolis", 9, "gentleman") => Wave,
        ("MnMinneapolis", 10, "fisher") => Reel,
        ("MnMinneapolis", 11, "gentleman") => Offer,
        ("MnMinneapolis", 12, "lass") => Lift,
        ("MnMinneapolis", 13 | 15, "teacher") => Tend,
        ("MnMinneapolis", 14, "rocker") => Cheer,
        ("MnMinneapolis", 16, "lass") => Sketch,
        ("MnMinneapolis", 17..=19, "clerk") => Offer,
        ("MnStPaul", 0, "gentleman") => Point,
        ("MnStPaul", 1, "pokefan_f") => Wave,
        ("MnStPaul", 2, "teacher") => Tend,
        ("MnStPaul", 3, "teacher") => Wave,
        ("MnStPaul", 4, "gramps") => Point,
        ("MnStPaul", 5, "fisher") => Reel,
        ("MnStPaul", 6, "lass") => Sketch,
        ("MnStPaul", 9, "pokefan_m") => Cheer,
        ("MnStPaul", 10 | 12, "pokefan_m") => LookUp,
        ("MnStPaul", 11, "pokefan_m") => Point,
        ("MnStateFairgrounds", 0, "granny") => Offer,
        ("MnStateFairgrounds", 1, "fisher") => Lift,
        ("MnStateFairgrounds", 2, "pokefan_m") => Offer,
        ("MnStateFairgrounds", 3, "pokefan_f") => Offer,
        ("MnStateFairgrounds", 4, "gentleman") => WarmHands,
        ("MnStateFairgrounds", 29 | 33, "teacher") => Wave,
        ("MnStateFairgrounds", 30, "pokefan_m") => WarmHands,
        ("MnStateFairgrounds", 31 | 46, "gentleman") => Lift,
        ("MnStateFairgrounds", 32 | 40 | 43, "pokefan_f") => Offer,
        ("MnStateFairgrounds", 34, "gentleman") => Point,
        ("MnStateFairgrounds", 35, "pokefan_f") => Wave,
        ("MnStateFairgrounds", 36 | 47, "teacher") => Sketch,
        ("MnStateFairgrounds", 37, "lass") => Cheer,
        ("MnStateFairgrounds", 38, "pokefan_m") => Cheer,
        ("MnStateFairgrounds", 39, "teacher") => Tend,
        ("MnStateFairgrounds", 41, "gentleman") => Sketch,
        ("MnStateFairgrounds", 44 | 51, "fisher") => Lift,
        ("MnStateFairgrounds", 45, "teacher") => Offer,
        ("MnStateFairgrounds", 48 | 59, "youngster") => Cheer,
        ("MnStateFairgrounds", 49, "pokefan_f") => Point,
        ("MnStateFairgrounds", 50, "lass") => Offer,
        ("MnStateFairgrounds", 52, "super_nerd") => Lift,
        ("MnStateFairgrounds", 58, "gameboy_kid") => Wave,
        ("MnStateFairgrounds", 60, "lass") => Tend,
        ("MnStCloud", 0, "pokefan_m") => Lift,
        ("MnStCloud", 2, "fisher") => Point,
        ("MnStCloud", 3, "teacher") => Sketch,
        ("MnStCloud", 4, "youngster") => LookUp,
        ("MnDetroitLakes", 0, "gentleman") => Wave,
        ("MnDetroitLakes", 1, "teacher") => Tend,
        ("MnDetroitLakes", 3, "fisher") => Reel,
        ("MnDetroitLakes", 4, "gramps") => Point,
        ("MnBrainerd", 1, "fisher") => Reel,
        ("MnBrainerd", 2, "youngster") => Lift,
        ("MnBrainerd", 3, "gentleman") => Offer,
        ("MnBrainerd", 4, "teacher") => Point,
        ("MnBrainerd", 5, "lass") => Cheer,
        ("MnMilleLacs", 1, "lass") => LookUp,
        ("MnMilleLacs", 2, "fisher") => Reel,
        ("MnMilleLacs", 3, "pokefan_f") => Offer,
        ("MnMilleLacs", 4, "sailor") => Wave,
        ("MnLeechLake", 0, "fisher") => Lift,
        ("MnLeechLake", 1, "granny") => Point,
        ("MnLakeItasca", 0, "teacher") => Sketch,
        ("MnLakeItasca", 1, "fisher") => Tend,
        ("MnBemidji", 1, "fisher") => Reel,
        ("MnBemidji", 2, "gramps") => Point,
        ("MnBemidji", 3, "teacher") => Wave,
        ("MnBemidji", 4, "pokefan_m") => WarmHands,
        ("MnGrandRapids", 0, "pokefan_m") => Lift,
        ("MnGrandRapids", 1, "fisher") => Point,
        ("MnInternationalFalls", 0, "pokefan_m") => Wave,
        ("MnInternationalFalls", 1, "teacher") => WarmHands,
        ("MnInternationalFalls", 2, "fisher") => LookUp,
        ("MnInternationalFalls", 3, "cooltrainer_f") => WarmHands,
        ("MnDuluth", 0 | 12, "gramps") => Point,
        ("MnDuluth", 3, "teacher") => Sketch,
        ("MnDuluth", 4 | 15, "fisher") => Reel,
        ("MnDuluth", 6, "lass") => Cheer,
        ("MnDuluth", 7, "granny") => Tend,
        ("MnDuluth", 13 | 17, "fisher") => Lift,
        ("MnDuluth", 14, "lass") => LookUp,
        ("MnDuluth", 16, "gentleman") => Sketch,
        ("MnGrandMarais", 0, "fisher") => Reel,
        ("MnGrandMarais", 1, "gramps") => Wave,
        ("MnGrandMarais", 2, "youngster") => Cheer,
        ("MnGrandMarais", 3, "teacher") => Sketch,
        ("MnGrandMarais", 4, "pokefan_m") => Lift,
        ("MnGrandMarais", 5, "lass") => Point,
        ("MnGrandMarais", 6, "cooltrainer_f") => LookUp,
        ("MnEly", 2, "cooltrainer_f") => WarmHands,
        ("MnEly", 3, "cooltrainer_m") => Wave,
        ("MnBoundaryWaters", 1, "fisher") => Lift,
        ("MnBoundaryWaters", 3, "pokefan_m") => Point,
        _ => return None,
    })
}

impl TownGesture {
    /// The shortest standing beat is over four seconds. Finish well before
    /// that boundary and let the underlying weight transfer settle naturally.
    pub(super) fn apply(self, pose: &mut Gesture, t: f32, attention: f32) {
        if !(0.0..3.5).contains(&t) {
            return;
        }
        let ramp = |start: f32, end: f32| {
            let x = ((t - start) / (end - start)).clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let hold = |start, up, down, end| ramp(start, up) * (1. - ramp(down, end));
        let busy = hold(0., 0.48, 2.68, 3.5);
        let focus = busy * (1. - attention);
        let lift = hold(0.23, 0.84, 2.08, 3.02);
        let beat = hold(0.72, 1.05, 1.09, 1.46) + hold(1.53, 1.86, 1.90, 2.27);
        // Yield the idle hand adjustment to the action. Keep the passerby
        // glance, and let the planted ankle solver own all lower-body motion.
        for arm in &mut pose.reach {
            *arm *= 1. - busy;
        }
        pose.look *= 1. - focus;
        pose.shoulder *= 1. - busy;
        match self {
            Self::Wave => {
                pose.signal[1] = 0.79 * lift + 0.19 * beat;
                pose.shoulder -= 0.18 * lift;
                pose.nod += 0.085 * beat;
            }
            Self::Offer => {
                let pass = hold(0.91, 1.48, 2.14, 2.72);
                pose.signal = [0.52 * lift, 0.36 * lift + 0.50 * pass];
                pose.nod += 0.18 * (lift - pass);
                pose.shoulder -= 0.16 * pass;
            }
            Self::Tend => {
                pose.dip += 0.029 * lift;
                pose.nod += 0.31 * lift;
                pose.shoulder += 0.18 * (lift - 1.6 * beat);
                pose.reach[0] += 0.62 * lift;
                pose.signal[1] = 0.36 * beat;
            }
            Self::Sketch => {
                pose.signal = [0.63 * lift, 0.48 * lift + 0.23 * beat];
                pose.nod += 0.26 * lift - 0.22 * hold(1.08, 1.39, 1.52, 1.85);
                pose.look += 0.18 * focus * (1. - beat);
            }
            Self::Reel => {
                let tug = hold(1.11, 1.41, 1.53, 2.34);
                pose.signal = [0.46 * lift + 0.43 * tug, 0.44 * lift + 0.19 * beat];
                pose.shoulder += 0.19 * (lift - 1.75 * tug);
                pose.dip += 0.014 * (lift - tug);
                pose.nod += 0.18 * lift - 0.25 * tug;
            }
            Self::LookUp => {
                pose.nod -= 0.29 * lift;
                pose.look += 0.34 * focus * (1. - 2. * ramp(1., 1.95));
                pose.signal[0] = 0.68 * hold(1.20, 1.71, 2.37, 3.03);
            }
            Self::Lift => {
                let load = hold(0.18, 0.56, 0.74, 1.25) + hold(1.83, 2.29, 2.43, 3.02);
                pose.dip += 0.032 * load;
                pose.nod += 0.21 * load;
                pose.signal = [0.71 * hold(0.48, 1.28, 1.86, 2.58); 2];
            }
            Self::Cheer => {
                pose.signal = [0.50 * lift + 0.45 * beat, 0.72 * lift + 0.21 * beat];
                pose.nod -= 0.11 * beat;
                pose.dip += 0.026 * (lift - 0.8 * beat);
            }
            Self::Point => {
                pose.look += 0.30 * focus;
                pose.shoulder += 0.18 * lift;
                pose.signal[0] = 0.88 * hold(0.6, 1.11, 2.33, 3.02);
            }
            Self::WarmHands => {
                pose.nod += 0.22 * lift;
                pose.signal = [0.68 * lift + 0.11 * beat, 0.78 * lift - 0.11 * beat];
                pose.shoulder += 0.074 * lift * (t * 12.).sin();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::{App, IVec2, Quat, Time, UVec2, Vec2, Vec3};
    use crystal_render_api::{VisualActor, VisualActorId, VisualSourceRegion, VisualWorldFrame};

    use super::TownGesture;
    use crate::new_bark_actors::trainer_motion::TrainerPose;
    use crate::new_bark_actors::{self, ModeledActors};

    #[test]
    fn ordinary_residents_have_a_local_activity_in_every_street_map() {
        for (map, slot, sheet) in [
            ("MnBemidji", 1, "fisher"),
            ("MnBoundaryWaters", 1, "fisher"),
            ("MnBrainerd", 5, "lass"),
            ("MnDetroitLakes", 1, "teacher"),
            ("MnDuluth", 13, "fisher"),
            ("MnEly", 2, "cooltrainer_f"),
            ("MnGrandMarais", 6, "cooltrainer_f"),
            ("MnGrandRapids", 0, "pokefan_m"),
            ("MnInternationalFalls", 1, "teacher"),
            ("MnLakeItasca", 0, "teacher"),
            ("MnLeechLake", 1, "granny"),
            ("MnMankato", 0, "pokefan_m"),
            ("MnMilleLacs", 4, "sailor"),
            ("MnMinneapolis", 18, "clerk"),
            ("MnMoorhead", 2, "teacher"),
            ("MnRochester", 1, "gramps"),
            ("MnStCloud", 3, "teacher"),
            ("MnStPaul", 5, "fisher"),
            ("MnStateFairgrounds", 2, "pokefan_m"),
            ("MnWinona", 0, "fisher"),
        ] {
            assert!(super::activity(map, slot, sheet).is_some(), "{map}");
            let source = format!("mn_resident_{sheet}");
            assert_eq!(
                new_bark_actors::authored_source(&source),
                Some(source.as_str())
            );
            assert!(super::activity(map, slot, "mn_portrait_fisher").is_none());
        }
        assert!(super::activity("MnBemidji", 0, "officer").is_none());
        assert!(super::activity("MnMinneapolis", 1, "gentleman").is_none());
        assert!(super::activity("MnWinonaHome1F", 0, "fisher").is_none());
        assert!(super::activity("GoldenrodCity", 0, "fisher").is_none());
    }

    #[test]
    #[ignore = "requires the supplied human rigs"]
    fn field_resident_yields_to_reduced_motion_and_walking() {
        let id = VisualActorId::Object(0);
        let mut app = new_bark_actors::tests::actor_test_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualWorldFrame>();
            frame.map_id = "MnWinona".into();
            frame.actors[0].id = id;
            frame.actors[0].source_id = "mn_resident_fisher".into();
        }
        let update = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(20));
            app.update();
            app.world().resource::<ModeledActors>().instances[&id]
                .person
                .trainer_pose
                .and_then(|pose| pose.town)
        };
        let _ = update(&mut app);
        assert_eq!(update(&mut app), Some(TownGesture::Wave));
        app.insert_resource(crate::ReducedMotion(true));
        assert_eq!(update(&mut app), None);
        app.insert_resource(crate::ReducedMotion(false));
        assert_eq!(update(&mut app), Some(TownGesture::Wave));
        app.world_mut().resource_mut::<VisualWorldFrame>().actors[0]
            .center
            .x += 1.;
        assert_eq!(update(&mut app), None);
    }

    #[test]
    fn connected_market_stall_keeps_its_owner_across_the_seam() {
        let mut frame = VisualWorldFrame {
            map_id: "MnStPaul".into(),
            grid_size: UVec2::new(8, 4),
            tile_size: Vec2::splat(8.),
            viewport_size: Vec2::new(64., 32.),
            source_regions: [
                VisualSourceRegion {
                    map_id: "MnStPaul".into(),
                    origin: IVec2::ZERO,
                    size: UVec2::splat(4),
                },
                VisualSourceRegion {
                    map_id: "MnMinneapolis".into(),
                    origin: IVec2::new(4, 0),
                    size: UVec2::splat(4),
                },
            ]
            .into(),
            ..Default::default()
        };
        let mut actor = VisualActor {
            id: VisualActorId::Object(0x8002_0012),
            source_id: "mn_resident_clerk".into(),
            model_palette: None,
            texture: Default::default(),
            center: Vec2::new(8., 8.),
            size: Vec2::splat(16.),
            flip_x: false,
            above_priority: false,
            facing: Some(Vec2::NEG_Y),
        };
        assert_eq!(super::for_actor(&frame, &actor), Some(TownGesture::Offer));
        actor.id = VisualActorId::Object(18);
        assert_eq!(super::for_actor(&frame, &actor), None);
        frame.map_id = "MnMinneapolis".into();
        actor.source_id = "clerk".into();
        assert_eq!(super::for_actor(&frame, &actor), Some(TownGesture::Offer));
        actor.source_id = "mn_casey".into();
        assert_eq!(super::for_actor(&frame, &actor), None);
        actor.source_id = "clerk".into();
        for id in [
            VisualActorId::Player,
            VisualActorId::RemotePlayer(18),
            VisualActorId::PartyFollower,
        ] {
            actor.id = id;
            assert_eq!(super::for_actor(&frame, &actor), None);
        }
    }

    #[test]
    fn local_actions_release_smoothly_without_foot_travel() {
        for action in [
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
        ] {
            let mut pose = TrainerPose::default();
            pose.town = Some(action);
            let feet = [(Vec3::X, Quat::IDENTITY), (Vec3::NEG_X, Quat::IDENTITY)];
            let mut placed = feet;
            pose.place_feet(1., 1., &mut placed);
            assert_eq!(placed, feet);
            let mut previous = [0.; 2];
            let mut peak = 0_f32;
            for tick in 0..540 {
                let seconds = tick as f32 / 60.;
                let sample = pose.gesture(seconds, 3.7, 0., 0.22);
                assert!(sample.nod.abs() < 0.44 && sample.shoulder.abs() < 0.23);
                assert!((0.0..0.05).contains(&sample.dip));
                for (arm, value) in sample.signal.into_iter().enumerate() {
                    assert!((0.0..=1.).contains(&value), "{action:?} at {seconds}");
                    assert!(
                        (value - previous[arm]).abs() < 0.07,
                        "{action:?} at {seconds}"
                    );
                    previous[arm] = value;
                    peak = peak.max(value);
                }
                if seconds % (3.7 * 1.12) > 3.5 {
                    let base = TrainerPose::default().gesture(seconds, 3.7, 0., 0.22);
                    assert_eq!(sample.signal, base.signal);
                    assert_eq!(sample.look, base.look);
                    assert_eq!(sample.reach, base.reach);
                }
            }
            assert!(peak > 0.35, "{action:?}");
        }
    }
}
