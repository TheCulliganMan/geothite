use std::time::Duration;

use bevy::camera::{PerspectiveProjection, Projection};
use bevy::prelude::{
    App, Assets, IVec2, Mesh, StandardMaterial, Time, Transform, UVec2, Vec2, Vec3, Visibility,
};
use crystal_render_api::{VisualActor, VisualActorId, VisualWorldFrame};

use super::{FLIGHTS, Flight, Part, aircraft};
use crate::{
    ReducedMotion, TerrainCacheKey, TerrainRevisionCache, VoxelViewSettings, VoxelViewStatus,
    VoxelWorldCamera,
};

fn plaza(flight: &Flight) -> VisualWorldFrame {
    let [x, y, _] = flight.route;
    VisualWorldFrame {
        active: true,
        map_id: flight.town.into(),
        source_map_size_core_tiles: Some(UVec2::new(128, 96)),
        grid_size: UVec2::new(80, 64),
        grid_origin: IVec2::new(x * 2 + 1 - 40, (y - 2) * 2 + 1 - 32),
        viewport_size: Vec2::new(160., 144.),
        tile_size: Vec2::splat(8.),
        actors: vec![VisualActor {
            id: VisualActorId::Player,
            source_id: "player".into(),
            model_palette: None,
            texture: Default::default(),
            center: Vec2::ZERO,
            size: Vec2::splat(16.),
            flip_x: false,
            above_priority: false,
            facing: Some(Vec2::Y),
        }],
        ..Default::default()
    }
}

#[test]
fn routes_cross_the_plazas_then_leave_long_quiet_intervals() {
    let towns: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/streets-v01/sites.json"
    ))
    .expect("Minnesota street inventory");
    for flight in FLIGHTS {
        assert!(towns.get(flight.town).is_some());
        assert!(!crate::minnesota::snowy(flight.town));
        let mut view = plaza(flight);
        let pose = VoxelViewSettings::default().camera.pose(view.viewport_size);
        let center = flight.at(&view, &[], 3.).expect("midpoint").craft;
        let later = flight.at(&view, &[], 4.).expect("one second later").craft;
        assert!(later.translation.distance(center.translation) > 8.);
        let (half, period) = flight.timing();
        assert!(period - 2. * half >= 28.);
        assert!(flight.at(&view, &[], half + 5.).is_none());
        let camera = pose.transform();
        let relative = camera.rotation.inverse() * (center.translation - camera.translation);
        let elevation = relative.y / (-relative.z * (pose.vertical_fov_radians * 0.5).tan());
        assert!((0.32..0.78).contains(&elevation), "{}", flight.town);
        assert!(
            super::clearance(&camera, pose.vertical_fov_radians, &view, &[], &center) > 0.86,
            "{}",
            flight.town
        );
        view.grid_origin += IVec2::new(3, 2);
        view.center += Vec2::new(24., -16.);
        assert!(
            flight
                .at(&view, &[], 3.)
                .expect("rebased grid")
                .craft
                .translation
                .abs_diff_eq(center.translation, 0.001)
        );
    }
}

#[test]
fn leisure_flights_follow_live_season_and_precipitation_without_resetting_summer_routes(){
    use crystal_render_api::{VisualOutdoorWeather,VisualSkyFront};
    use super::aircraft::Aircraft::{Airship,Balloon,Sailplane};
    for flight in FLIGHTS {
        let mut frame=plaza(flight);
        frame.snow_ground=Some(false);
        let clear = VisualOutdoorWeather {
            intensity: Some(Vec2::ZERO),
            front: Some(VisualSkyFront::Clear),
            ..Default::default()
        };
        assert!(flight.weather_open(&frame,Some(&clear)));
        let original=flight.at(&frame,&[],3.).unwrap().craft;
        for front in [VisualSkyFront::Snow,VisualSkyFront::Flurries,VisualSkyFront::Rain,
            VisualSkyFront::Storm,VisualSkyFront::Mist,VisualSkyFront::Wind] {
            assert!(!flight.weather_open(&frame,Some(&VisualOutdoorWeather{front:Some(front),..clear})));
        }
        assert!(!flight.weather_open(&frame,Some(&VisualOutdoorWeather{intensity:Some(Vec2::new(0.,0.6)),..clear})));
        frame.snow_ground=Some(true);
        assert_eq!(flight.weather_open(&frame,Some(&clear)),matches!(flight.craft,Airship));
        if matches!(flight.craft,Balloon|Sailplane){assert!(!flight.weather_open(&frame,None));}
        frame.snow_ground=Some(false);
        assert!(flight.weather_open(&frame,Some(&clear)));
        assert_eq!(flight.at(&frame,&[],3.).unwrap().craft,original);
    }
}

#[test]
fn models_have_bounded_finite_geometry_and_clear_the_actor() {
    for model in FLIGHTS
        .iter()
        .map(|f| f.craft.model(f.colors))
        .chain([aircraft::shadow()])
    {
        assert!((1..1600).contains(&model.positions.len()));
        assert!(
            model
                .positions
                .iter()
                .all(|&p| Vec3::from_array(p).length() < 10.)
        );
        assert!(
            model
                .normals
                .iter()
                .all(|&n| Vec3::from_array(n).is_normalized())
        );
        assert!(
            model
                .indices
                .iter()
                .all(|&i| (i as usize) < model.positions.len())
        );
    }
    let mut view = plaza(&FLIGHTS[0]);
    let pose = VoxelViewSettings::default().camera.pose(view.viewport_size);
    let pass = FLIGHTS[0].at(&view, &[], 3.).expect("midpoint");
    let ray = pass.craft.translation - pose.eye;
    let actor = pose.eye + ray * (10. - pose.eye.y) / ray.y;
    view.actors[0].center = Vec2::new(actor.x, -actor.z);
    assert_eq!(
        super::clearance(
            &pose.transform(),
            pose.vertical_fov_radians,
            &view,
            &[],
            &pass.craft
        ),
        0.
    );
}

#[test]
fn held_frames_freeze_the_flight_and_reduced_motion_hides_it() {
    let frame = plaza(&FLIGHTS[0]);
    let settings = VoxelViewSettings {
        enabled: true,
        ..Default::default()
    };
    let pose = settings.camera.pose(frame.viewport_size);
    let mut app = App::new();
    app.insert_resource(TerrainRevisionCache {
        key: Some(TerrainCacheKey::from_frame(&frame)),
        built_frame: Some(frame.clone()),
        ..Default::default()
    })
    .insert_resource(frame)
    .insert_resource(settings)
    .insert_resource(VoxelViewStatus {
        active: true,
        ..Default::default()
    })
    .init_resource::<Time>()
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.world_mut().spawn((
        VoxelWorldCamera,
        pose.transform(),
        Projection::Perspective(PerspectiveProjection {
            fov: pose.vertical_fov_radians,
            ..Default::default()
        }),
    ));
    super::register(&mut app);
    let mut parts = app.world_mut().query::<(&Part, &Transform, &Visibility)>();
    let mut visible = |app: &App| {
        parts.iter(app.world()).find_map(|(part, pose, visible)| {
            (matches!(part, Part::Aircraft) && *visible == Visibility::Visible).then_some(*pose)
        })
    };
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(100));
    for _ in 0..30 {
        app.update();
    }
    let initial = visible(&app).expect("sailplane at midpoint");
    app.world_mut().resource_mut::<VoxelViewStatus>().scene_held = true;
    app.update();
    assert_eq!(visible(&app), Some(initial));
    app.world_mut().resource_mut::<VoxelViewStatus>().scene_held = false;
    app.update();
    assert_ne!(visible(&app), Some(initial));
    let before_weather=visible(&app).unwrap();
    use crystal_render_api::{VisualOutdoorWeather,VisualSkyFront};
    app.insert_resource(VisualOutdoorWeather {
        intensity: Some(Vec2::new(0., 0.8)),
        front: Some(VisualSkyFront::Snow),
        snow_ground: Some(true),
        ..Default::default()
    });
    for _ in 0..30 {app.update();}
    assert!(visible(&app).is_none());
    let mut all_parts = app.world_mut().query::<(&Part, &Visibility)>();
    assert_eq!(all_parts.iter(app.world()).count(), 2);
    assert!(all_parts.iter(app.world()).all(|(_, v)| *v == Visibility::Hidden));
    app.insert_resource(VisualOutdoorWeather {
        intensity: Some(Vec2::ZERO),
        front: Some(VisualSkyFront::Clear),
        ..Default::default()
    });
    app.update();
    let resumed=visible(&app).expect("the same leisure flight resumes");
    assert!(resumed.translation.distance(before_weather.translation)<8.0);
    app.insert_resource(ReducedMotion(true));
    app.update();
    assert!(visible(&app).is_none());
    assert_eq!(parts.iter(app.world()).count(), 2);
}
