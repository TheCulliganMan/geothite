//! Local bank fixtures for the installed Minnesota cascades. Every launch,
//! climb, return current and dismount uses the visible controller.

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::systems::field_moves::CANOE_ITEM;
use crystal_core::world::map::Direction;
use crystal_core::world::movement::MovementMode;
use crystal_runtime::CrystalRuntime;

use super::super::badge_trails;
use super::{
    Point, WATERFALL_DENIAL, assert_at, collision, fixture_with_items_on_runtime, mount, settle,
    step,
};
use crate::bevy_shell::{PartyFieldMove, VisibleShellController};

// Local walking coordinates. The first point is dry, the last is the pool
// directly south of the chute. Intermediate points are bends in the river.
struct Falls {
    map: &'static str,
    route: &'static [Point],
    summit_y: i16,
}

const BAPTISM: Falls = Falls {
    map: "MnR11C00R00",
    route: &[(22, 26), (18, 26)],
    summit_y: 19,
};

impl Falls {
    fn approach(&self) -> Vec<Point> {
        let mut path = vec![self.route[0]];
        for pair in self.route.windows(2) {
            let [(x, y), (tx, ty)] = [pair[0], pair[1]];
            assert!(x == tx || y == ty, "diagonal river bend on {}", self.map);
            let (dx, dy) = (tx - x, ty - y);
            for n in 1..=dx.abs() + dy.abs() {
                path.push((x + n * dx.signum(), y + n * dy.signum()));
            }
        }
        path
    }
}

fn direction((x, y): Point, (tx, ty): Point) -> GameButton {
    match (tx - x, ty - y) {
        (-1, 0) => GameButton::Left,
        (1, 0) => GameButton::Right,
        (0, -1) => GameButton::Up,
        (0, 1) => GameButton::Down,
        other => panic!("nonadjacent river step {other:?}"),
    }
}

fn face(c: &mut VisibleShellController, facing: Direction, map: &str, point: Point) {
    if c.snapshot().expect("approach").overworld.facing != facing {
        let button = match facing {
            Direction::Up => GameButton::Up,
            Direction::Down => GameButton::Down,
            _ => panic!("cascades flow south"),
        };
        c.press(button).expect("turn towards the falls");
        c.wait_frames(8).expect("finish turning");
    }
    assert_at(c, map, point, "turn without entering the current");
    assert_eq!(c.snapshot().expect("facing").overworld.facing, facing);
}

fn launch(
    assets: &(AssetRoot, CrystalRuntime),
    falls: &Falls,
    path: &[Point],
    harbor: bool,
    learned: bool,
    items: &[(&str, u16)],
) -> VisibleShellController {
    let (_, runtime, mut c) = fixture_with_items_on_runtime(
        assets.clone(),
        falls.map,
        path[0],
        true,
        harbor,
        learned,
        items,
    );
    let launch = direction(path[0], path[1]);
    if items.is_empty() {
        mount(&mut c, launch, falls.map, path[1]);
    } else {
        step(&mut c, launch, falls.map, path[1], "automatic canoe launch");
    }
    for pair in path[1..].windows(2) {
        let button = direction(pair[0], pair[1]);
        step(
            &mut c,
            button,
            falls.map,
            pair[1],
            "approach through the pool",
        );
    }
    let &(x, y) = path.last().expect("river mouth");
    assert_eq!(collision(&runtime, &mut c, (x, y)), "WATER");
    for row in falls.summit_y + 1..y {
        assert_eq!(collision(&runtime, &mut c, (x, row)), "WATERFALL");
    }
    assert_eq!(collision(&runtime, &mut c, (x, falls.summit_y)), "WATER");
    assert_eq!(
        c.snapshot().expect("base").overworld.mode,
        MovementMode::Surf
    );
    face(&mut c, Direction::Up, falls.map, (x, y));
    c.press(GameButton::Up).expect("continued upstream input");
    c.wait_frames(32).expect("finish any resulting movement");
    assert_at(&mut c, falls.map, (x, y), "stay below the falls");
    assert_eq!(
        c.snapshot().expect("uphill facing").overworld.facing,
        Direction::Up
    );
    c
}

fn refusal(c: &mut VisibleShellController) {
    let before = c.snapshot().expect("approach");
    let expected = before
        .presentation
        .asm_text_for_label(WATERFALL_DENIAL)
        .expect("installed waterfall denial");
    c.press(GameButton::A).expect("attempt Waterfall");
    assert_eq!(c.shell.field_notice.as_deref(), Some(expected));
    assert!(c.shell.pending_contextual_field_move.is_none());
    assert!(c.shell.visible_waterfall_animation.is_none());
    settle(c);
    let after = c.snapshot().expect("release refusal");
    assert_eq!(after.overworld.tile, before.overworld.tile);
    assert_eq!(after.overworld.mode, MovementMode::Surf);
    assert_eq!(after.party, before.party);
}

fn return_to_bank(c: &mut VisibleShellController, map: &str, path: &[Point]) {
    for pair in path.windows(2).rev() {
        let button = direction(pair[1], pair[0]);
        step(c, button, map, pair[0], "paddle back and land");
    }
    assert_eq!(
        c.snapshot().expect("bank").overworld.mode,
        MovementMode::Normal
    );
    assert!(!c.has_pending_script_work());
}

#[test]
#[ignore = "requires the installed Minnesota pack in MN_BADGE_TRAILS_PACK"]
fn installed_waterfall_refuses_missing_harbor_badge_or_move_and_releases_input() {
    let assets = badge_trails::load();
    let path = BAPTISM.approach();
    for (badge, learned) in [(true, false), (false, true)] {
        let mut c = launch(&assets, &BAPTISM, &path, badge, learned, &[]);
        refusal(&mut c);
        assert!(!c.shell.flygon_field_actions.contains("waterfall"));
        return_to_bank(&mut c, BAPTISM.map, &path);
    }
}

#[test]
#[ignore = "requires the installed Minnesota pack in MN_BADGE_TRAILS_PACK"]
fn installed_waterfall_climbs_every_stage_and_returns_by_current() {
    let assets = badge_trails::load();
    for falls in [
        BAPTISM,
        Falls {
            map: "MnR11C00R01",
            route: &[(32, 27), (32, 28), (28, 28), (28, 26), (20, 26), (20, 24)],
            summit_y: 17,
        },
        Falls {
            map: "MnR11C00R02",
            route: &[(17, 7), (18, 7), (18, 6)],
            summit_y: 3,
        },
        Falls {
            map: "MnR11C00R02",
            route: &[(22, 10), (18, 10)],
            summit_y: 7,
        },
        Falls {
            map: "MnR11C00R02",
            route: &[(26, 24), (24, 24)],
            summit_y: 21,
        },
        Falls {
            map: "MnR11C00R03",
            route: &[(19, 8), (20, 8)],
            summit_y: 3,
        },
        Falls {
            map: "MnR11C00R03",
            route: &[(24, 12), (22, 12)],
            summit_y: 9,
        },
        Falls {
            map: "MnR11C00R03",
            route: &[(26, 37), (26, 38), (28, 38)],
            summit_y: 31,
        },
        Falls {
            map: "MnMinneapolis",
            route: &[(31, 10), (32, 10)],
            summit_y: 5,
        },
        Falls {
            map: "MnDevilsKettle",
            route: &[(7, 10), (8, 10)],
            summit_y: 5,
        },
        Falls {
            map: "MnDevilsKettle",
            route: &[(18, 10), (14, 10)],
            summit_y: 5,
        },
    ] {
        let path = falls.approach();
        let &(x, bottom) = path.last().expect("base water");
        let summit = (x, falls.summit_y);
        let mut c = launch(&assets, &falls, &path, true, true, &[]);
        let party = c.snapshot().expect("before climb").party;
        c.press(GameButton::A).expect("ask to climb");
        assert_eq!(
            c.shell.pending_contextual_field_move,
            Some(PartyFieldMove::Waterfall)
        );
        c.press(GameButton::A).expect("accept Waterfall");
        settle(&mut c);
        assert_at(&mut c, falls.map, summit, "actual summit");
        assert!(c.shell.flygon_field_actions.contains("waterfall"));
        assert!(c.shell.visible_waterfall_animation.is_none());
        assert!(
            c.shell
                .shell
                .session()
                .state()
                .script_runtime
                .pending_waterfall_field_move
                .is_none()
        );
        let top = c.snapshot().expect("climb finished");
        assert_eq!(top.overworld.mode, MovementMode::Surf);
        assert_eq!(top.party, party, "field use must preserve PP");

        // Facing down cannot trigger a second climb. One step onto the face
        // must let the current carry the rider all the way to the lower pool.
        face(&mut c, Direction::Down, falls.map, summit);
        refusal(&mut c);
        c.press(GameButton::Down).expect("enter current");
        c.wait_frames(96).expect("unassisted descent");
        settle(&mut c);
        assert_at(&mut c, falls.map, (x, bottom), "current outflow");
        assert_eq!(
            c.snapshot().expect("lower pool").overworld.mode,
            MovementMode::Surf
        );
        return_to_bank(&mut c, falls.map, &path);
    }
}

#[test]
#[ignore = "requires the installed Minnesota pack in MN_BADGE_TRAILS_PACK"]
fn installed_waterfall_can_cancel_and_retry_from_a_canoe() {
    let assets = badge_trails::load();
    let path = BAPTISM.approach();
    let mut c = launch(&assets, &BAPTISM, &path, true, true, &[(CANOE_ITEM, 1)]);
    c.press(GameButton::A)
        .expect("contextual prompt from canoe");
    assert_eq!(
        c.shell.pending_contextual_field_move,
        Some(PartyFieldMove::Waterfall)
    );
    c.press(GameButton::B).expect("cancel climb");
    assert_at(&mut c, BAPTISM.map, (18, 26), "stay in lower pool");
    assert!(!c.shell.flygon_field_actions.contains("waterfall"));
    c.press(GameButton::A).expect("ask again");
    c.press(GameButton::A).expect("accept");
    settle(&mut c);
    assert_at(&mut c, BAPTISM.map, (18, 19), "canoe at summit");
    let state = c.shell.shell.session().state();
    let mode = c.shell.shell.session().overworld().player.mode;
    assert!(assets.1.data().is_canoe_mounted(state, BAPTISM.map, mode));
}

/// The installed cascade must remain a real flowing river in both climates.
/// The lower pool is reached by the existing native Surf launch, then the
/// production graphical input owner handles the climb/current at a fixed RTC.
/// No state injection into the traversal, no full campaign, no GPU.
#[test]
#[ignore = "requires installed Northstar pack MN_BADGE_TRAILS_PACK"]
fn installed_kettle_waterfall_current_remains_native_in_green_and_snow() {
    use bevy::prelude::{App,IVec2,KeyCode,Update,IntoScheduleConfigs};
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{
        collision::{permissions,sample_collision,sample_raw_collision},
        map::TilePosition,
    };
    use crystal_render_api::VisualWorldFrame;
    use crystal_runtime::RuntimeRtcSample;
    use crate::bevy_shell::{
        BevyRuntimeShell,NativeRtcSource,mark_runtime_snapshot_dirty,
        publish_visual_world_frame,render_playfield,visible_field_dialogue_is_fully_revealed,
    };
    let falls=Falls{map:"MnDevilsKettle",route:&[(7,10),(8,10)],summit_y:5};
    let assets=badge_trails::load();
    let path=falls.approach();
    let clock=|snow:bool| {
        let mut time=TimeState::default();
        for y in 2026..=2035 {
            for d in 1..=28 {
                let date=GameDate::new(y,if snow{1}else{7},d);
                time.update_server_datetime(date,12,0,0);
                if winter_water::snow_cover(&time)==snow {
                    return RuntimeRtcSample{date,hour:12,minute:0,second:0};
                }
            }
        }
        panic!("no real Superior climate sample");
    };
    let tap=super::super::press_key_for_runtime_hotkey_app;
    let tile=|app:&App| {
        app.world().resource::<BevyRuntimeShell>().shell.session().overworld().player.tile
    };
    // The graphical owner has a real letter-by-letter printer.  Unlike the
    // controller's fixed wait, a second A in the very next frame cannot
    // acknowledge an unfinished notice. Advance actual frames, then press
    // the physical key once for each fully revealed page.
    let print_page=|app:&mut App| {
        for _ in 0..512 {
            app.update();
            let shell=app.world().resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error,None);
            let snapshot=shell.shell.presentation_snapshot().expect("graphical field notice");
            if visible_field_dialogue_is_fully_revealed(shell,&snapshot) {return;}
        }
        panic!("native field notice never finished printing");
    };
    let dismiss_notice=|app:&mut App| {
        for _ in 0..8 {
            if app.world().resource::<BevyRuntimeShell>().field_notice.is_none() {return;}
            print_page(app);
            tap(app,KeyCode::KeyZ);
        }
        assert!(app.world().resource::<BevyRuntimeShell>().field_notice.is_none(),"actual field notice cannot be dismissed");
    };
    let inspect=|app:&App,snow:bool,point:Point| {
        let world=app.world();
        let shell=world.resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error,None);
        let session=shell.shell.session();
        let map=session.overworld();
        assert_eq!(map.map.name,falls.map);
        assert_eq!(map.map.seasonal_water,Phase::Native,"the flowing gorge must never freeze");
        assert_eq!(winter_water::snow_cover(&session.state().time),snow);
        assert_eq!(map.player.mode,MovementMode::Surf);
        assert_eq!(tile(app),TilePosition::new(point.0,point.1));
        // Effective runtime collision, not only the static tile-bank label.
        for y in 5..=10 {
            let p=TilePosition::new(8,y);
            let raw=sample_raw_collision(&map.map,&map.tileset,p).expect("authored river tile");
            let eff=sample_collision(&map.map,&map.tileset,p).expect("live collision tile");
            assert_eq!(eff.permission,if y==5||y==10{permissions::WATER}else{permissions::WATERFALL});
            assert_eq!(eff.permission,raw.permission,"climate changed an authored cascade");
        }
        let frame=world.resource::<VisualWorldFrame>();
        assert_eq!(frame.map_id.as_ref(),falls.map);
        assert_eq!(frame.snow_ground,Some(snow));
        let adjacent=if point.1==10{9}else{6};
        for y in [point.1,adjacent] {
            let origin=IVec2::new(16,i32::from(y)*2);
            let source=frame.tiles.iter().filter(|t|{
                let p=frame.grid_origin+IVec2::new(t.column as i32,t.row as i32);
                p.x>=origin.x&&p.x<origin.x+2&&p.y>=origin.y&&p.y<origin.y+2
            }).collect::<Vec<_>>();
            assert_eq!(source.len(),4,"actual published source quadrants for river tile");
            assert!(source.iter().all(|t|!t.source.tileset_id.starts_with("mn_live_ice")),
                "flowing water presentation replaced by frozen lake art");
        }
    };
    for (snow,harbor,learned) in [(true,false,true),(true,true,false),(false,true,true),(true,true,true)] {
        let mut c=launch(&assets,&falls,&path,harbor,learned,&[]);
        let stamp=clock(snow);
        c.shell.shell.update_clock_from_datetime(stamp.date,stamp.hour,0,0).unwrap();
        mark_runtime_snapshot_dirty(&mut c.shell);
        let mut app=super::super::menu_render_test_app(c.shell);
        app.insert_resource(NativeRtcSource::fixed(stamp))
            .init_resource::<VisualWorldFrame>()
            .add_systems(Update,publish_visual_world_frame.after(render_playfield));
        app.update();app.update();
        inspect(&app,snow,(8,10));
        let before=app.world().resource::<BevyRuntimeShell>().shell.session().state().storage.party.clone();
        tap(&mut app,KeyCode::KeyZ);
        if !harbor||!learned {
            let shell=app.world().resource::<BevyRuntimeShell>();
            let notice=shell.shell.presentation_snapshot().expect("actual refusal");
            assert_eq!(shell.field_notice.as_deref(),Some(notice.presentation.asm_text_for_label(WATERFALL_DENIAL).expect("installed waterfall refusal")));
            assert!(shell.pending_contextual_field_move.is_none()&&shell.visible_waterfall_animation.is_none());
            assert!(!shell.flygon_field_actions.contains("waterfall"));
            inspect(&app,snow,(8,10));
            dismiss_notice(&mut app);
            inspect(&app,snow,(8,10));
            let shell=app.world().resource::<BevyRuntimeShell>();
            assert!(shell.field_notice.is_none()&&shell.pending_contextual_field_move.is_none()&&shell.visible_waterfall_animation.is_none());
            assert!(!shell.flygon_field_actions.contains("waterfall"));
            assert_eq!(shell.shell.session().state().storage.party,before);
            continue;
        }
        assert_eq!(app.world().resource::<BevyRuntimeShell>().pending_contextual_field_move,Some(PartyFieldMove::Waterfall));
        print_page(&mut app);
        tap(&mut app,KeyCode::KeyZ);
        // Acceptance installs a second, explicit WATERFALL-used notice.
        // field_waterfall::advance deliberately waits for its acknowledgment.
        {
            let shell=app.world().resource::<BevyRuntimeShell>();
            assert!(shell.pending_contextual_field_move.is_none());
            assert!(shell.visible_waterfall_animation.is_some()&&shell.field_notice.is_some());
        }
        assert_eq!(tile(&app),TilePosition::new(8,10));
        dismiss_notice(&mut app);
        for _ in 0..384 {
            app.update();
            let shell=app.world().resource::<BevyRuntimeShell>();
            assert_eq!(shell.last_error,None);
            let p=tile(&app);
            assert_eq!(p.x,8);
            assert!((5..=10).contains(&p.y),"climb left the physical chute");
            if p.y==5 && shell.visible_waterfall_animation.is_none() {break;}
        }
        inspect(&app,snow,(8,5));
        assert!(app.world().resource::<BevyRuntimeShell>().flygon_field_actions.contains("waterfall"));
        // Native direction input first faces the falls, then enters its
        // unassisted one-way current. No second HM call or state rewrite.
        tap(&mut app,KeyCode::ArrowDown);
        for _ in 0..8 {app.update();}
        assert_eq!(tile(&app),TilePosition::new(8,5));
        assert_eq!(app.world().resource::<BevyRuntimeShell>().shell.session().overworld().player.facing,Direction::Down);
        tap(&mut app,KeyCode::ArrowDown);
        for _ in 0..192 {
            app.update();
            let p=tile(&app);
            assert_eq!(p.x,8);
            assert!((5..=10).contains(&p.y),"descent left the physical chute");
            if p.y==10 {break;}
        }
        for _ in 0..16 {app.update();}
        inspect(&app,snow,(8,10));
        assert_eq!(app.world().resource::<BevyRuntimeShell>().shell.session().state().storage.party,before);
        let shell=app.world_mut().remove_resource::<BevyRuntimeShell>().expect("actual returned traversal");
        let mut c=VisibleShellController{shell};
        return_to_bank(&mut c,falls.map,&path);
    }
}
