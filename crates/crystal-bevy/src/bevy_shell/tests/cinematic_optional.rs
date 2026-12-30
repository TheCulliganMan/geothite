//! Native controller entrances and optional scene permission boundaries.
use super::interior_life::{fixture, walk};
use super::northstar_ice_lair::{choice, event};
use super::winona::{at, finish, finish_dialogue, press, travel};
use anyhow::Result;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton::{Down, Left, Right, Up};
use crystal_runtime::CrystalRuntime;
use std::path::PathBuf;

const TITLE: &str = "EVENT_MN_LEAGUE_CHAMPION";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";
const RELEASED: &str = "EVENT_MN_KETTLURK_RELEASED";

fn load() -> Result<(AssetRoot, CrystalRuntime)> {
    let path = PathBuf::from(std::env::var("CRYSTAL_CINEMATIC_STORY_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    Ok((root, runtime))
}

#[test]
#[ignore = "requires current V2 story pack in CRYSTAL_CINEMATIC_STORY_PACK"]
fn cinematic_optional_entrances_remain_optional() -> Result<()> {
    let (root, runtime) = load()?;
    let untouched = [
        "EVENT_MN_BORDER_REPORT",
        "EVENT_MN_FAIR_PRIZE_CLAIMED",
        "EVENT_MN_LAKE_DERBY",
        "EVENT_MN_PRAIRIE_CIRCUIT_REWARDED",
        "EVENT_MN_LAKE_OBSERVATIONS_REWARDED",
        TITLE,
        RESTORED,
    ];
    for (map, start, step, arrival, flag) in [
        (
            "MnMilleLacs",
            (2, 12),
            Right,
            (3, 12),
            "EVENT_MN_N2_MILLE_WELCOME",
        ),
        (
            "MnDetroitLakes",
            (4, 19),
            Left,
            (3, 19),
            "EVENT_MN_N2_DETROIT_WELCOME",
        ),
        (
            "MnDetroitLakes",
            (45, 19),
            Left,
            (44, 19),
            "EVENT_MN_N2_DETROIT_WELCOME",
        ),
        (
            "MnDetroitLakes",
            (24, 5),
            Down,
            (24, 6),
            "EVENT_MN_N2_DETROIT_WELCOME",
        ),
        (
            "MnMoorhead",
            (31, 13),
            Left,
            (30, 13),
            "EVENT_MN_N2_MOORHEAD_WELCOME",
        ),
        (
            "MnInternationalFalls",
            (20, 26),
            Up,
            (20, 25),
            "EVENT_MN_N2_FALLS_WELCOME",
        ),
    ] {
        let mut c = fixture(&root, &runtime, map, start);
        travel(&mut c, step, map, arrival);
        let visible = c.snapshot()?.ui.text_window_open || c.has_pending_script_work();
        c = super::minneapolis::capture(
            c,
            "NORTHSTAR_CINEMATIC_QA_DIR",
            &format!("n2-optional-{map}-{}-{}", arrival.0, arrival.1),
        )?;
        let pages = finish(&mut c);
        assert!(
            visible || pages > 0,
            "{map} entry must be visible at {arrival:?}; flag={}",
            event(&c, flag)
        );
        assert!(event(&c, flag), "missing arrival {flag}");
        at(&mut c, map, arrival);
        for f in untouched {
            assert!(!event(&c, f), "{map} granted {f} on entry");
        }
    }

    let map = "MnStateFairgrounds";
    let mut c = fixture(&root, &runtime, map, (92, 67));
    press(&mut c, Down);
    finish_dialogue(&mut c, true);
    assert!(
        c.snapshot()?.ui.pending_yes_no.is_some(),
        "Fair offer must reach an actual choice"
    );
    c = super::minneapolis::capture(c, "NORTHSTAR_CINEMATIC_QA_DIR", "n2-optional-fair-offer")?;
    choice(&mut c, false);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_FAIR_WELCOME"));
    assert!(!event(&c, "EVENT_MN_N2_FAIR_CHASE"));
    assert!(!event(&c, "EVENT_MN_N2_FAIR_REUNION"));
    assert_eq!(runtime.data().maps[map].objects.len(), 255);
    let child = "MnFairMazeGuest145";
    let child_actor = runtime.data().maps[map].objects.iter()
        .find(|actor| actor.script == child).expect("original Fair child");
    assert_eq!((child_actor.x, child_actor.y), (88, 64));
    let view = c.snapshot()?;
    assert!(view.visible_object_runtime_tiles.contains_key(child), "child visible at gate");
    for f in untouched {
        assert!(!event(&c, f), "{map} granted {f} on decline");
    }

    let mut c = fixture(&root, &runtime, map, (92, 67));
    // This accepted local chase crosses the deliberate Dairy trainer ray.
    // No trainer flag or victory is seeded. Give the review player a legal
    // partner so the real mandatory challenge can actually be completed.
    const DAIRY:&str="MN_FAIR_DAIRY_KID_TRAINER";
    const DAIRY_WON:&str="EVENT_MN_FAIR_DAIRY_KID_DEFEATED";
    let dairy=runtime.data().maps[map].objects.iter().find(|o|o.script==DAIRY).expect("authored Dairy trainer");
    assert_eq!((dairy.x,dairy.y,dairy.radius),(89,61,8));
    assert_eq!(dairy.sightline_direction_override.as_deref(),Some("DOWN"));
    // Kai's real second partner is Ground type; the former one-move Electric
    // fixture was guaranteed to lose regardless of level. Use a legal nearby
    // stage/level with natural attacks covering both actual opponents.
    let mut partner=runtime.data().create_pokemon("CADENSET",29,crystal_core::models::Dv::default())?;
    partner.moves=["MACH_PUNCH","DOUBLE_KICK","SPARK"].into_iter().map(|name|{
        assert!(runtime.data().learnsets["CADENSET"].iter().any(|m|m.0<=29&&m.1==name));
        crystal_core::models::LearnedMove{name:name.into(),current_pp:runtime.data().moves[name].pp,pp_ups:0}
    }).collect();
    let state=c.shell.shell.session_mut().state_mut();assert!(state.storage.party.add_pokemon(partner));state.sync_party_from_storage();
    super::super::mark_runtime_snapshot_dirty(&mut c.shell);
    assert!(!event(&c,DAIRY_WON));
    press(&mut c, Down);
    finish_dialogue(&mut c, true);
    choice(&mut c, true);
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_FAIR_CHASE"));
    // The real actors completed their authored movement, neither resting on
    // the fixed Dairy trainer's x=89 ray after the chase.
    let world = c.shell.shell.session().overworld();
    use crystal_core::world::map::TilePosition;
    for (id, x, y) in [
        ("MnFairMazeGuest145", 88, 64),
        ("MnFairMazeGuest148", 90, 66),
        ("MnFairExhibit01", 88, 66),
    ] {
        assert_eq!(world.object_runtime_tile_by_id(id)?, TilePosition::new(x, y), "{id}");
    }
    assert!(!event(&c, "EVENT_MN_N2_FAIR_REUNION"));
    c = super::minneapolis::capture(c, "NORTHSTAR_CINEMATIC_QA_DIR", "n2-optional-fair-chase")?;
    // The live x89,68 approach is within the intentionally preserved Dairy
    // sightline. Generic interior walking stops at the native field notice;
    // acknowledge and perform this real trainer battle before continuing.
    walk(&mut c,&runtime,(89,68));
    let notice=c.snapshot()?;assert_eq!(notice.overworld.tile,TilePosition::new(89,68));
    assert!(notice.ui.text.as_ref().is_some_and(|t|t.label=="visible-shell:field-notice"));
    assert!(!event(&c,DAIRY_WON));assert!(!event(&c,"EVENT_MN_N2_FAIR_REUNION"));
    for _ in 0..96 {
        if c.snapshot()?.battle.is_some(){break;}
        press(&mut c,crystal_core::input::GameButton::A);
    }
    assert!(matches!(c.snapshot()?.battle.expect("actual Dairy ray battle").kind,
        crystal_runtime::RuntimeBattleKind::Trainer{trainer_id,event_flag,..} if trainer_id==DAIRY && event_flag==DAIRY_WON));
    assert!(super::rochester_earned::try_battle(&mut c,&runtime,DAIRY,DAIRY_WON));
    finish(&mut c);assert!(event(&c,DAIRY_WON));
    assert!(!event(&c,"EVENT_MN_N2_FAIR_REUNION"));
    walk(&mut c, &runtime, (28, 50));
    c = super::minneapolis::capture(
        c,
        "NORTHSTAR_CINEMATIC_QA_DIR",
        "n2-optional-fair-ring-reunion",
    )?;
    finish(&mut c);
    assert!(event(&c, "EVENT_MN_N2_FAIR_REUNION"));
    let world=c.shell.shell.session().overworld();
    assert_eq!(world.object_runtime_tile_by_id("MnFairExhibit01")?,TilePosition::new(27,48),"native OATLET actually walked into its ring");
    assert_eq!(world.object_runtime_tile_by_id("MnFairMazeGuest148")?,TilePosition::new(29,49),"native steward actually followed into the ring");
    assert!(!event(&c, "EVENT_MN_FAIR_PRIZE_CLAIMED"));
    Ok(())
}

#[test]
#[ignore = "requires current V2 story pack in CRYSTAL_CINEMATIC_STORY_PACK"]
fn cinematic_optional_legendary_gates_preserved() -> Result<()> {
    let (root, runtime) = load()?;
    for restored in [false, true] {
        let mut c = fixture(&root, &runtime, "MnDevilsKettle", (30, 30));
        if restored {
            let flags = &mut c.shell.shell.session_mut().state_mut().flags;
            flags.set_event_flag(RESTORED, true)?;
            flags.set_event_flag(RELEASED, true)?;
        }
        press(&mut c, Down);
        if restored {
            c = super::minneapolis::capture(
                c,
                "NORTHSTAR_CINEMATIC_QA_DIR",
                "n2-optional-kettle-keeper",
            )?;
        }
        finish(&mut c);
        assert_eq!(event(&c, "EVENT_MN_N2_KETTLE_WELCOME"), restored);
        assert!(!event(&c, "EVENT_MN_DEVILS_KETTLE_CAUGHT"));
    }
    for champion in [false, true] {
        let mut c = fixture(&root, &runtime, "MnStillrootGrove", (16, 26));
        if champion {
            c.shell
                .shell
                .session_mut()
                .state_mut()
                .flags
                .set_event_flag(TITLE, true)?;
        }
        press(&mut c, Down);
        if champion {
            c = super::minneapolis::capture(
                c,
                "NORTHSTAR_CINEMATIC_QA_DIR",
                "n2-optional-stillroot-arrival",
            )?;
        }
        finish(&mut c);
        assert_eq!(event(&c, "EVENT_MN_N2_STILLROOT_WELCOME"), champion);
        for clue in [
            "EVENT_MN_ANCIENT_MIRE_TIMBER",
            "EVENT_MN_ANCIENT_MIRE_FOOTPRINT",
            "EVENT_MN_ANCIENT_MIRE_MOSS",
        ] {
            assert!(!event(&c, clue), "entrance is not an actual observation");
        }
    }
    Ok(())
}
