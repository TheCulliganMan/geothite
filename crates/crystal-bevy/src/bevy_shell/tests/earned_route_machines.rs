//! Optional route-machine visits using earned badges and ordinary native input.
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::VisibleShellController;
use super::earned_rod_visits::encounter;
use super::interior_life::{collision, target_name, walk, walk_with_encounters};
use super::minnesota_hm_progression::talk;
use super::winona::{continue_in_place, enter_room, press, travel};
use std::collections::{BTreeSet, VecDeque};

type Point = (i16, i16);

// The cave overhaul moved the tutor from (5,5) to (5,15). Choose a
// reachable adjacent floor from the actual loaded room, not a former layout.
fn adjacent_machine_stand(
    r: &CrystalRuntime,
    m: &crystal_assets::MapModule,
    start: Point,
    actor: Point,
) -> Point {
    let occupied: BTreeSet<_> = m.objects.iter().map(|o| (o.x as i16, o.y as i16)).collect();
    let mut seen = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        if (p.0 - actor.0).abs() + (p.1 - actor.1).abs() == 1
            && collision(r, m, p) == Some("FLOOR")
            && !occupied.contains(&p)
        {
            return p;
        }
        for next in [
            (p.0, p.1 - 1),
            (p.0 - 1, p.1),
            (p.0 + 1, p.1),
            (p.0, p.1 + 1),
        ] {
            if !occupied.contains(&next)
                && matches!(
                    collision(r, m, next),
                    Some("FLOOR" | "BRIDGE_NS_DECK" | "BRIDGE_EW_DECK")
                )
                && seen.insert(next)
            {
                queue.push_back(next);
            }
        }
    }
    panic!(
        "{}: no reachable native tutor approach from {start:?} to {actor:?}",
        m.id
    );
}

fn gift(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    root: &AssetRoot,
    room: &str,
    actor_script: &str,
    item: &str,
) {
    let outside = c
        .snapshot()
        .expect("earned route approach")
        .overworld
        .map_name;
    let origin = c
        .snapshot()
        .expect("machine entrance approach")
        .overworld
        .tile;
    let entrance = r.data().maps[&outside]
        .events
        .warps
        .iter()
        .filter(|warp| target_name(r, &warp.target_map_constant) == room)
        .min_by_key(|warp| (warp.x as i16 - origin.x).abs() + (warp.y as i16 - origin.y).abs())
        .expect("actual route entrance");
    let inside = &r.data().maps[room];
    enter_room(c, GameButton::Up, room);
    let arrival = c
        .snapshot()
        .expect("actual machine room entry")
        .overworld
        .tile;
    let actor = inside
        .objects
        .iter()
        .find(|o| o.script == actor_script)
        .expect("actual native machine tutor");
    let actor = (actor.x as i16, actor.y as i16);
    let stand = adjacent_machine_stand(r, inside, (arrival.x, arrival.y), actor);
    println!("{item}: native arrival {arrival:?}, tutor {actor:?}, stand {stand:?}");
    walk_with_encounters(c, r, stand, |c| encounter(c, r));
    talk(c, actor);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items[item]),
        1
    );
    continue_in_place(c, root, r, &format!("campaign-earned-{item}"));
    talk(c, actor);
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items[item]),
        1,
        "native machine repeat after Continue"
    );
    let exit = inside
        .events
        .warps
        .iter()
        .find(|warp| {
            warp.index == u16::try_from(entrance.target_warp_id).expect("native return warp index")
                && target_name(r, &warp.target_map_constant) == outside
        })
        .expect("original route return");
    walk_with_encounters(c, r, (exit.x as i16, exit.y as i16), |c| encounter(c, r));
    for _ in 0..8 {
        if c.snapshot().expect("machine return").overworld.map_name == outside {
            break;
        }
        press(c, GameButton::Down);
    }
    assert_eq!(
        c.snapshot()
            .expect("actual route return")
            .overworld
            .map_name,
        outside
    );
}

pub(super) fn flash(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    super::rochester::trail_with(c, r, (18, 18), |c| encounter(c, r));
    gift(
        c,
        r,
        root,
        "MnR01Cave1F",
        "MN_R01_HOLLOW_GUIDEFieldHM",
        "HM_FLASH",
    );
}

pub(super) fn cut(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    walk(c, r, (46, 18));
    travel(c, GameButton::Right, "MnR02C00R00", (0, 30));
    assert!(super::prairie_story::try_road_with(c, r, (52, 34), |c| {
        encounter(c, r)
    }));
    gift(
        c,
        r,
        root,
        "MnR02ToolShed",
        "MN_R02_TOOL_KEEPERFieldHM",
        "HM_CUT",
    );
    assert!(super::prairie_story::try_road_with(c, r, (0, 30), |c| {
        encounter(c, r)
    }));
    travel(c, GameButton::Left, "MnMankato", (47, 18));
    travel(c, GameButton::Left, "MnMankato", (46, 18));
}

#[test]
#[ignore = "requires current Minnesota pack; declared prior badge/location, native door/gift/Continue only"]
fn earned_route_machines_native_flash_and_cut_doors_gifts_and_continue() {
    let (root, r) = super::winona::load();
    for (room, outside, actor, item, badge) in [
        (
            "MnR01Cave1F",
            "MnR01C00R00",
            "MN_R01_HOLLOW_GUIDEFieldHM",
            "HM_FLASH",
            0,
        ),
        (
            "MnR02ToolShed",
            "MnR02C00R00",
            "MN_R02_TOOL_KEEPERFieldHM",
            "HM_CUT",
            1,
        ),
    ] {
        let mouth = r.data().maps[outside]
            .events
            .warps
            .iter()
            .find(|w| target_name(&r, &w.target_map_constant) == room)
            .expect("actual native first mouth");
        let mut c =
            super::interior_life::fixture(&root, &r, outside, (mouth.x as i16, mouth.y as i16 + 1));
        {
            let state = c.shell.shell.session_mut().state_mut();
            for index in 0..=badge {
                state.badges.johto[index] = true;
                state
                    .flags
                    .set_engine_flag(
                        crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[index],
                        true,
                    )
                    .expect("declared earlier badge");
            }
        }
        super::super::mark_runtime_snapshot_dirty(&mut c.shell);
        gift(&mut c, &r, &root, room, actor, item);
    }
}
