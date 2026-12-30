//! Local legal Mew80/Surf/badge/RNG fixtures, then production input only.
//! These cases certify the optional winter branch, not earned regional access.
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::super::super::{VisibleFieldItemPhase, mark_runtime_snapshot_dirty};
use super::super::r10_gallery::{completed_visible_page, continue_save, flags, remember_dialogue};
use super::super::rochester_earned::try_battle;
use super::grand_marais_harbor::use_max_repel;
use super::{
    Point, VisibleShellController, assert_at, at, collision, fixture_with_items_on_runtime, settle,
    step,
};

const FIELD: &str = "MnRainyRiverIcefields";
const HUT: &str = "MnRainyRiverWarmingHut";
const R20: &str = "MnR20C00R00";
const CACHE: &str = "EVENT_MN_ICE_NEVERMELTICE";

fn load() -> (AssetRoot, CrystalRuntime) {
    static LOADED: OnceLock<(AssetRoot, CrystalRuntime)> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            let path = PathBuf::from(
                std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK")
                    .expect("actual written winter-region pack"),
            )
            .canonicalize()
            .expect("external winter pack path");
            let root = AssetRoot::new(path.parent().expect("pack parent"));
            let r = CrystalRuntime::from_loaded_compiled_pack(
                &root,
                read_loaded_verified_compiled_game_pack(path).expect("verified winter pack"),
            )
            .expect("native winter runtime");
            let field = &r.data().maps[FIELD];
            assert_eq!([field.attributes.width, field.attributes.height], [32, 24]);
            let blocks = field.blocks.iter().map(|b| *b as u8).collect::<Vec<_>>();
            let expected = if r.data().maps[FIELD]
                .blocks
                .iter()
                .filter(|&&b| b == 0x3d)
                .count()
                == 14
            {
                "5794d029f45ab670c32d7ea008dfbd485b8d1b9e22cf83e33481e0bba08944a0"
            } else {
                "718fcae45a4ade9bef073c5577c6e40ba1aa28a4ba6e1441b3abac55fc1ec057"
            };
            assert_eq!(format!("{:x}", Sha256::digest(blocks)), expected);
            (root, r)
        })
        .clone()
}

fn fixture(
    map: &str,
    point: Point,
    injured: bool,
) -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let (root, r, mut c) =
        fixture_with_items_on_runtime(load(), map, point, false, false, false, &[("MAX_REPEL", 2)]);
    // Extend only the explicit initial fixture. No gameplay input has occurred.
    if injured {
        let state = c.shell.shell.session_mut().state_mut();
        let p = state.storage.party.pokemon[0]
            .as_mut()
            .expect("fixture Mew");
        p.hp = p.max_hp - 30;
        p.status = Some("PARALYSIS".into());
        p.moves[0].current_pp = 1;
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
    }
    // All subsequent changes, including Repel consumption, are native inputs.
    (root, r, c)
}

fn capture_save(c: &mut VisibleShellController, label: &str) {
    if let Some(directory) = std::env::var_os("CRYSTAL_WINTER_REGION_SAVE_DIR") {
        let directory = PathBuf::from(directory);
        std::fs::create_dir_all(&directory).expect("ignored native winter capture saves");
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("capture clock")
            .as_nanos();
        let path = directory.join(format!(
            "winter-{label}-{}-{nonce}.crystalsave",
            std::process::id()
        ));
        assert!(!path.exists(), "preserve every earlier native capture save");
        c.save(path)
            .expect("production save at actual reached winter stop");
    }
}

fn plan() -> Value {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../planning/minnesota/regions/ice/rainy-river-controller-plan.json"
    )))
    .expect("explicit frozen actor/sight-aware winter input courses")
}

fn point(value: &Value) -> Point {
    (
        i16::try_from(value[0].as_i64().expect("core x")).expect("core x range"),
        i16::try_from(value[1].as_i64().expect("core y")).expect("core y range"),
    )
}

fn button(label: &str) -> GameButton {
    match label {
        "up" => GameButton::Up,
        "right" => GameButton::Right,
        "down" => GameButton::Down,
        "left" => GameButton::Left,
        other => panic!("unknown explicit source input {other}"),
    }
}

fn opposite(button: GameButton) -> GameButton {
    match button {
        GameButton::Up => GameButton::Down,
        GameButton::Right => GameButton::Left,
        GameButton::Down => GameButton::Up,
        GameButton::Left => GameButton::Right,
        other => panic!("not a cardinal winter input {other:?}"),
    }
}

fn event(c: &VisibleShellController, name: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(name)
        .expect("native winter flag")
}

fn quantity(c: &VisibleShellController, r: &CrystalRuntime, item: &str) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items[item])
}

fn keep_repel(c: &mut VisibleShellController, r: &CrystalRuntime) {
    if c.shell.shell.session().state().repel_steps_remaining == 0 {
        use_max_repel(c, r);
    }
}

fn walk_course(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    key: &str,
    reverse: bool,
) -> usize {
    let plan = plan();
    let edges = plan["courses"][key]
        .as_array()
        .expect("named source course");
    let edges = if reverse {
        edges.iter().rev().collect::<Vec<_>>()
    } else {
        edges.iter().collect()
    };
    let before_flags = flags(c);
    let mut grass = 0;
    for (index, edge) in edges.into_iter().enumerate() {
        assert_eq!(
            edge["traversed"]
                .as_array()
                .expect("ordinary traversal")
                .len(),
            1
        );
        let (from, target, input) = if reverse {
            (
                point(&edge["to_core"]),
                point(&edge["from_core"]),
                opposite(button(edge["button"].as_str().expect("button"))),
            )
        } else {
            (
                point(&edge["from_core"]),
                point(&edge["to_core"]),
                button(edge["button"].as_str().expect("button")),
            )
        };
        assert_at(c, FIELD, from, key);
        let kind = collision(r, c, target);
        assert!(
            matches!(kind.as_str(), "FLOOR" | "TALL_GRASS"),
            "{key} step{index} {target:?}: {kind}"
        );
        grass += usize::from(kind == "TALL_GRASS");
        keep_repel(c, r);
        step(c, input, FIELD, target, &format!("{key} step{index}"));
        assert!(c.snapshot().expect("ordinary snow course").battle.is_none());
        assert_eq!(
            flags(c),
            before_flags,
            "ordinary course changes no story flags"
        );
    }
    grass
}

fn slide(c: &mut VisibleShellController, r: &CrystalRuntime, key: &str) {
    let plan = plan();
    let edge = &plan["courses"][key][0];
    let from = point(&edge["from_core"]);
    let stop = point(&edge["to_core"]);
    let forward = button(edge["button"].as_str().expect("slide input"));
    let course = edge["traversed"]
        .as_array()
        .expect("all traversed ice/stop tiles");
    assert_at(c, FIELD, from, key);
    for p in &course[..course.len() - 1] {
        assert_eq!(
            collision(r, c, point(p)),
            "ICE",
            "{key}: native ICE, not snow"
        );
    }
    let before_flags = flags(c);
    let mut observed = Vec::new();
    for _ in 0..8 {
        c.press(forward).expect("actual entry into ice");
        c.wait_frames(1).expect("observe a live native ice frame");
        let actual = at(c);
        observed.push(actual.clone());
        if actual.1 != from {
            break;
        }
    }
    let entered = at(c).1;
    assert_ne!(entered, from, "{key}: {observed:?}");
    assert!(
        course.iter().any(|p| point(p) == entered),
        "{key}: {observed:?}"
    );
    if entered != stop {
        assert_eq!(collision(r, c, entered), "ICE");
        c.press(opposite(forward))
            .expect("opposing input during real forced ice travel");
    } else {
        assert!(
            course.len() <= 3,
            "a long slide must expose an intermediate frame: {observed:?}"
        );
    }
    for _ in 0..128 {
        if at(c).1 == stop {
            break;
        }
        c.wait_frames(8)
            .expect("empty frames continue native ice direction");
        let actual = at(c);
        observed.push(actual.clone());
        assert_eq!(actual.0, FIELD);
        assert!(
            course.iter().any(|p| point(p) == actual.1),
            "{key}: {observed:?}"
        );
    }
    assert_at(c, FIELD, stop, &format!("{key}: {observed:?}"));
    c.wait_frames(80)
        .expect("native stop stays stationary without input");
    assert_at(c, FIELD, stop, key);
    assert_eq!(flags(c), before_flags);
}

fn shelter_heal(c: &mut VisibleShellController, r: &CrystalRuntime) {
    step(c, GameButton::Up, HUT, (5, 6), "approach the shelter keeper");
    let before = c.snapshot().expect("injured team before shelter").party;
    let mut expected = before.clone();
    for slot in &mut expected.slots {
        let p = &mut slot.pokemon;
        assert!(p.hp < p.max_hp && p.status.is_some());
        assert!(p.moves.iter().all(|m| m.current_pp == 1));
        p.hp = p.max_hp;
        p.status = None;
        for learned in &mut p.moves {
            learned.current_pp = r.data().moves[&learned.name].pp;
        }
    }
    c.press(GameButton::Up).expect("face actual shelter keeper");
    c.press(GameButton::A)
        .expect("start native HealParty program");
    let mut printed = BTreeMap::new();
    let mut history = VecDeque::new();
    let mut healed = false;
    for _ in 0..64 {
        c.wait_frames(240).expect("print actual keeper page");
        remember_dialogue(c, &mut history);
        let s = c.snapshot().expect("native HealParty continuation");
        if s.party == expected && printed.len() == 2 {
            healed = true;
            break;
        }
        assert_eq!(
            s.party, before,
            "healing waits for actual text acknowledgement: {history:#?}"
        );
        if let Some((index, page)) = completed_visible_page(c) {
            printed.insert(index, page);
            let position = at(c);
            c.press(GameButton::Down)
                .expect("keeper dialogue owns movement");
            assert_eq!(at(c), position);
        }
        c.press(GameButton::A)
            .expect("acknowledge completed keeper page");
    }
    assert_eq!(
        printed.get(&0).map(String::as_str),
        Some("Shelter's open.\nWarm up your team."),
        "{history:#?}"
    );
    assert_eq!(
        printed.get(&1).map(String::as_str),
        Some("No border report\nis handled here."),
        "{history:#?}"
    );
    assert!(
        healed,
        "actual native HealParty must restore HP/status/PP: {history:#?}"
    );
    settle(c);
    assert_eq!(c.snapshot().expect("healed partner").party, expected);
}

fn collect_cache(c: &mut VisibleShellController, r: &CrystalRuntime) {
    assert_at(c, FIELD, (20, 11), "actual cache approach");
    assert_eq!(quantity(c, r, "NEVERMELTICE"), 0);
    c.press(GameButton::Right)
        .expect("face occupied NeverMeltIce tile");
    assert_at(c, FIELD, (20, 11), "item still occupies tile21,11");
    c.press(GameButton::A).expect("native one-time item ball");
    assert!(event(c, CACHE));
    assert_eq!(quantity(c, r, "NEVERMELTICE"), 1);
    let name = r.data().items["NEVERMELTICE"].name.replace('_', " ");
    let notice = c
        .shell
        .visible_field_item_notice
        .as_ref()
        .expect("retained native item notice");
    assert_eq!(notice.sound_trigger_text, format!("CHRIS found\n{name}!"));
    let expected_pocket = notice.pocket_text.clone();
    let mut printed = BTreeMap::new();
    let mut history = VecDeque::new();
    for _ in 0..1280 {
        remember_dialogue(c, &mut history);
        if let Some((index, page)) = completed_visible_page(c) {
            assert_eq!(
                c.shell
                    .visible_field_item_notice
                    .as_ref()
                    .expect("item printer owns page")
                    .phase,
                VisibleFieldItemPhase::PocketText
            );
            printed.insert(index, page);
            let position = at(c);
            c.press(GameButton::Down)
                .expect("fully printed pocket page owns movement");
            assert_eq!(at(c), position);
            c.press(GameButton::A)
                .expect("acknowledge fully printed pocket page");
        }
        if c.shell.visible_field_item_notice.is_none()
            && c.shell.field_notice.is_none()
            && !c.has_pending_script_work()
        {
            break;
        }
        c.wait_frames(1).expect("native found/fanfare/pocket clock");
    }
    assert_eq!(
        printed.len(),
        2,
        "both actual PocketText pages: {history:#?}"
    );
    assert_eq!(printed[&0], format!("CHRIS put the\n{name} in"));
    assert_eq!(printed[&1], format!("{name} in\nthe ITEM POCKET."));
    assert!(expected_pocket.contains(&name));
    settle(c);
    assert!(c.shell.visible_field_item_notice.is_none());
}

#[test]
#[ignore = "requires actual written winter-region pack; local legal Mew80/Surf fixture only"]
fn winter_region_controller_both_seam_lanes_long_slides_grass_shelter_and_continue() {
    let (root, r, mut c) = fixture(R20, (2, 44), true);
    let initial_flags = flags(&c);
    use_max_repel(&mut c, &r);
    for (input, map, target) in [
        (GameButton::Left, R20, (1, 44)),
        (GameButton::Left, R20, (0, 44)),
        (GameButton::Left, FIELD, (63, 44)),
        (GameButton::Down, FIELD, (63, 45)),
        (GameButton::Right, R20, (0, 45)),
        (GameButton::Right, R20, (1, 45)),
        (GameButton::Left, R20, (0, 45)),
        (GameButton::Left, FIELD, (63, 45)),
        (GameButton::Up, FIELD, (63, 44)),
        (GameButton::Right, R20, (0, 44)),
        (GameButton::Left, FIELD, (63, 44)),
        (GameButton::Left, FIELD, (62, 44)),
        (GameButton::Left, FIELD, (61, 44)),
        (GameButton::Left, FIELD, (60, 44)),
    ] {
        step(&mut c, input, map, target, "actual reciprocal R20 seam");
    }
    walk_course(&mut c, &r, "entry_to_east_stop", false);
    slide(&mut c, &r, "lower_west");
    capture_save(&mut c, "lower-seventeen-stop");
    slide(&mut c, &r, "lower_east");
    slide(&mut c, &r, "lower_west");
    assert_eq!(walk_course(&mut c, &r, "west_stop_to_hut", false), 6);
    step(
        &mut c,
        GameButton::Up,
        HUT,
        (5, 7),
        "arrive on the shelter mat",
    );
    assert_eq!(
        c.snapshot().expect("shelter entrance").overworld.facing,
        Direction::Up
    );
    shelter_heal(&mut c, &r);
    capture_save(&mut c, "hut-after-heal");
    assert_eq!(
        flags(&c),
        initial_flags,
        "shelter awards no border/quest flags"
    );
    c = continue_save(root, r.clone(), &mut c);
    // Continue preserves the keeper approach after healing.
    assert_at(&mut c, HUT, (5, 6), "Continue inside the real shelter");
    assert_eq!(collision(&r, &mut c, (5, 7)), "WARP_CARPET_DOWN");
    step(
        &mut c,
        GameButton::Down,
        HUT,
        (5, 7),
        "native carpet landing precedes its directional warp",
    );
    step(
        &mut c,
        GameButton::Down,
        FIELD,
        (9, 28),
        "native carpet returns to exterior passive2",
    );
    c.wait_frames(80)
        .expect("safe passive exterior return does not rewarp");
    assert_at(&mut c, FIELD, (9, 28), "stable hut return");
    assert_eq!(walk_course(&mut c, &r, "west_stop_to_hut", true), 6);
    assert_eq!(flags(&c), initial_flags);
    assert_eq!(quantity(&c, &r, "MAX_REPEL"), 1);
    assert!(c.shell.shell.session().state().repel_steps_remaining > 0);
}

#[test]
#[ignore = "requires actual written winter-region pack and source ICE/cache courses"]
fn winter_region_controller_cache_requires_ice_once_wall_stop_turn_and_continue() {
    let (root, r, mut c) = fixture(FIELD, (19, 7), false);
    use_max_repel(&mut c, &r);
    let before_flags = flags(&c);
    slide(&mut c, &r, "cache_down");
    walk_course(&mut c, &r, "island_to_cache", false);
    collect_cache(&mut c, &r);
    capture_save(&mut c, "cache-after-pocket-pages");
    step(
        &mut c,
        GameButton::Right,
        FIELD,
        (21, 11),
        "collected cache no longer occupies tile",
    );
    step(
        &mut c,
        GameButton::Left,
        FIELD,
        (20, 11),
        "return to cache approach",
    );
    walk_course(&mut c, &r, "cache_to_island_wall_launch", false);
    slide(&mut c, &r, "island_wall_stop");
    assert_eq!(collision(&r, &mut c, (12, 10)), "ICE");
    capture_save(&mut c, "stationary-ice-wall-stop");
    c = continue_save(root, r.clone(), &mut c);
    assert_at(
        &mut c,
        FIELD,
        (12, 10),
        "Continue preserves real stationary ice stop",
    );
    slide(&mut c, &r, "island_wall_return");
    walk_course(&mut c, &r, "island_to_exit", false);
    slide(&mut c, &r, "cache_up");
    slide(&mut c, &r, "cache_down");
    walk_course(&mut c, &r, "island_to_cache", false);
    c.press(GameButton::Right)
        .expect("approach already collected cache");
    settle(&mut c);
    c.press(GameButton::A).expect("no second cache award");
    settle(&mut c);
    assert_eq!(quantity(&c, &r, "NEVERMELTICE"), 1);
    let mut expected_flags = before_flags;
    expected_flags.0.insert(CACHE.into());
    assert_eq!(flags(&c), expected_flags);
}

fn trainer(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    id: &str,
    flag: &str,
    face: GameButton,
) {
    assert!(!event(c, flag));
    let money = c.shell.shell.session().state().money;
    let pp = c.snapshot().expect("actual initial battle PP").party.slots[0]
        .pokemon
        .moves[0]
        .current_pp;
    c.press(face).expect("face real optional native trainer");
    c.press(GameButton::A)
        .expect("native optional trainer interaction");
    assert!(
        try_battle(c, r, id, flag),
        "actual trainer victory required"
    );
    assert!(event(c, flag));
    assert!(c.shell.shell.session().state().money > money);
    assert!(
        c.snapshot().expect("real post-battle PP").party.slots[0]
            .pokemon
            .moves[0]
            .current_pp
            < pp
    );
    let after = c.snapshot().expect("one-time trainer outcome");
    let money = c.shell.shell.session().state().money;
    c.press(GameButton::A)
        .expect("already defeated trainer talks without rebattle");
    settle(c);
    assert_eq!(
        c.snapshot().expect("no second trainer reward").party,
        after.party
    );
    assert_eq!(c.shell.shell.session().state().money, money);
}

#[test]
#[ignore = "requires actual written winter-region pack; actual legal native winter trainers"]
fn winter_region_controller_long_snow_return_two_native_battles_pp_money_once_and_continue() {
    let (root, r, mut c) = fixture(FIELD, (37, 36), false);
    use_max_repel(&mut c, &r);
    assert_eq!(
        plan()["courses"]["ordinary_snow_return"]
            .as_array()
            .expect("return")
            .len(),
        139
    );
    walk_course(&mut c, &r, "ordinary_snow_return", false);
    walk_course(&mut c, &r, "east_stop_to_skier", false);
    trainer(
        &mut c,
        &r,
        "MN_ICE_SKIER_ELSA",
        "EVENT_MN_ICE_SKIER_ELSA",
        GameButton::Right,
    );
    walk_course(&mut c, &r, "skier_to_boarder", false);
    trainer(
        &mut c,
        &r,
        "MN_ICE_BOARDER_NILS",
        "EVENT_MN_ICE_BOARDER_NILS",
        GameButton::Down,
    );
    capture_save(&mut c, "after-both-native-trainers");
    c = continue_save(root, r.clone(), &mut c);
    assert!(event(&c, "EVENT_MN_ICE_SKIER_ELSA"));
    assert!(event(&c, "EVENT_MN_ICE_BOARDER_NILS"));
    assert!(!event(&c, CACHE));
}

#[path = "rainy_icefields_grass.rs"]
mod rainy_icefields_grass;

#[test]
#[ignore = "requires CRYSTAL_WINTER_REGION_CONTROLLER_PACK, the integrated runtime pack"]
fn seasonal_lake_save_thaw_freeze_and_fishing_holes() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::systems::{map_context::SpawnMemoryUpdate, time::{GameDate, TimeState}};
    use crystal_core::world::{
        collision::{sample_collision, sample_raw_collision, permissions},
        map::TilePosition, movement::{MovementMode, StepOptions, StepOutcome},
    };
    // This test exercises the current verified runtime composition, not the
    // historical 32x24 sliding-course pack pinned by load() above. Keep that
    // older fixture's exact block hash unchanged and assert the relevant
    // current semantic cells below.
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK")
        .expect("current integrated runtime pack")).canonicalize()?;
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root, read_loaded_verified_compiled_game_pack(path)?,
    )?;
    let rainy_map = &runtime.data().maps[FIELD];
    assert_eq!([rainy_map.attributes.width, rainy_map.attributes.height],[32,24]);
    let rainy_raw = crystal_core::world::map::OverworldMapData::from_attributes(
        FIELD,&rainy_map.attributes,rainy_map.blocks.clone());
    let rainy_tiles = runtime.data().tileset_collision(&rainy_map.attributes.tileset_name)?;
    for (x,y) in [(14,8),(53,37)] {
        let tile=TilePosition::new(x,y);
        let raw=sample_raw_collision(&rainy_raw,&rainy_tiles,tile)
            .expect("native icefield hole coordinate").permission;
        assert!(winter_water::seasonal_raw(FIELD,raw));
        assert!(matches!(raw,permissions::ICE | permissions::ICE_2B));
        assert_eq!(winter_water::effective_permission(FIELD,Phase::Open,tile,64,48,raw),permissions::WATER);
        assert_eq!(winter_water::effective_permission(FIELD,Phase::Frozen,tile,64,48,raw),permissions::WATER);
    }
    let map = "MnLeechLake";
    let data = runtime.data();
    let module = &data.maps[map];
    let tileset = data.tileset_collision(&module.attributes.tileset_name)?;
    let raw = crystal_core::world::map::OverworldMapData::from_attributes(
        map, &module.attributes, module.blocks.clone(),
    );
    let wet = |tile| sample_raw_collision(&raw,&tileset,tile).map(|s|s.permission);
    let dims = (raw.width*2, raw.height*2);
    let mut shore = None;
    for y in 2..dims.1 as i16-2 {
        for x in 2..dims.0 as i16-2 {
            let tile = TilePosition::new(x,y);
            if wet(tile) != Some(permissions::WATER)
                || winter_water::ice_hole(map,tile,dims.0,dims.1) { continue; }
            for dir in [Direction::Up,Direction::Down,Direction::Left,Direction::Right] {
                let land=tile.moved(dir);
                if wet(land)==Some(permissions::FLOOR)
                    && !module.objects.iter().any(|o| (o.x as i16,o.y as i16)==(land.x,land.y)
                        || (o.x as i16,o.y as i16)==(tile.x,tile.y)) {
                    shore=Some((tile,land));
                    break;
                }
            }
            if shore.is_some(){break;}
        }
        if shore.is_some(){break;}
    }
    let (water,land)=shore.expect("native clear water and dry shore");
    let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),map,(land.x,land.y),false,false,false,&[]);
    let base=controller.shell.shell.session().state().clone();
    assert!(base.badges.johto[data.field_moves.surf.badge.index], "native Surf badge fixture");
    let warm=GameDate::new(2026,7,1);
    let mut t=TimeState::default();
    let frozen=(1..=28).find_map(|day|{
        let date=GameDate::new(2026,1,day);
        t.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&t).then_some(date)
    }).expect("actual winter front");
    for (label,mode,before,after,expected) in [
        ("surfer",MovementMode::Surf,warm,frozen,Phase::Open),
        ("walker",MovementMode::Normal,frozen,warm,Phase::Frozen)
    ] {
        let mut state=base.clone();
        state.time.update_server_datetime(before,12,0,0);
        let mut world=data.overworld_session_for_traversal_with_state(map,water,state.frame_counter,mode.traversal_state(),Some(&state))?;
        world.player.mode=mode;
        data.commit_overworld_snapshot(&mut state,&world,SpawnMemoryUpdate::Preserve);
        let nonce=SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path=crate::bevy_shell::tests::authored_route_fixture::reached_save_path(&format!("seasonal-lake-{label}-{nonce}.crystalsave"));
        runtime.save_game(&path,state)?;
        let mut saved=runtime.load_save(&path)?;
        // Continue with the opposite actual RTC weather, not by changing map art.
        saved.time.update_server_datetime(after,12,0,0);
        let mut continued=runtime.resume_overworld_session(&root,saved)?;
        assert_eq!(continued.overworld_mut().player.tile,water);
        assert_eq!(continued.overworld_mut().player.mode,mode);
        assert_eq!(continued.overworld_mut().map.seasonal_water,expected);
        let (state,world)=continued.state_and_overworld_mut();
        let exit=[Direction::Up,Direction::Down,Direction::Left,Direction::Right]
            .into_iter().find(|direction| water.moved(*direction)==land).expect("adjacent shore");
        world.player.facing=exit;
        assert!(matches!(world.step_checked(exit,StepOptions::default())?,
            StepOutcome::Moved { to, .. } if to==land));
        assert_eq!(world.player.mode,MovementMode::Normal);
        data.sync_seasonal_water(state,world)?;
        assert_eq!(world.map.seasonal_water,if expected==Phase::Open {Phase::Frozen}else{Phase::Open});
        crate::bevy_shell::tests::authored_route_fixture::cleanup_reached_save(&path);
    }
    let mut state=base;
    state.time.update_server_datetime(frozen,12,0,0);
    let mut world=data.overworld_session_for_traversal_with_state(map,land,state.frame_counter,
        MovementMode::Normal.traversal_state(),Some(&state))?;
    let hole=TilePosition::new(35,23);
    let ice=TilePosition::new(35,24);
    assert_eq!(sample_collision(&world.map,&world.tileset,hole).unwrap().permission,permissions::WATER);
    assert_eq!(sample_collision(&world.map,&world.tileset,ice).unwrap().permission,permissions::FLOOR);
    world.player.tile=ice;
    world.player.facing=Direction::Up;
    assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
    world.player.facing=Direction::Down;
    assert!(data.checked_fishing_water_target(&state,&world).is_err());
    let rainy=&data.wild_encounters[FIELD];
    assert!(rainy.water.is_some() && rainy.water_rate.is_some());
    assert!(data.maps[FIELD].attributes.fishing_group.is_some());
    Ok(())
}

/// Actual registered rod at the authored Leech Lake hole, ordinary RUN,
/// then native walking/A/SELECT on adjacent frozen water. No injected battle.
#[test]
#[ignore = "requires exact current pack in CRYSTAL_WINTER_REGION_CONTROLLER_PACK"]
fn winter_hole_registered_rod_native_bite_run_and_no_false_surf() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{collision::{permissions,sample_collision,sample_raw_collision},map::TilePosition,movement::MovementMode};
    use crystal_core::models::{Dv,LearnedMove};
    use crystal_runtime::{RuntimeRtcSample,RuntimeBattleKind};
    use super::super::super::{BevyShellConfig,BevyShellStart,BattleOriginContact,initialize_bevy_runtime_shell,
        complete_visible_smoke_player_name_if_needed};
    const MAP:&str="MnLeechLake";
    const ROD:&str="GOOD_ROD";
    let path=PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("current pack")).canonicalize()?;
    let root=AssetRoot::new(path.parent().unwrap());
    let r=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(path)?)?;
    let hole=TilePosition::new(35,23);let ice=TilePosition::new(35,24);
    let bank=TilePosition::new(36,21);
    let module=&r.data().maps[MAP];
    let raw=crystal_core::world::map::OverworldMapData::from_attributes(MAP,&module.attributes,module.blocks.clone());
    let tileset=r.data().tileset_collision(&module.attributes.tileset_name)?;
    assert!(winter_water::ice_hole(MAP,hole,raw.width*2,raw.height*2));
    assert_eq!(sample_raw_collision(&raw,&tileset,bank).unwrap().permission,permissions::FLOOR);
    for tile in [hole,ice,TilePosition::new(35,25),TilePosition::new(35,26),TilePosition::new(35,27),
        TilePosition::new(36,22),TilePosition::new(36,23),TilePosition::new(36,24),TilePosition::new(36,25),TilePosition::new(34,24)] {
        assert_eq!(sample_raw_collision(&raw,&tileset,tile).unwrap().permission,permissions::WATER);
        assert!(!module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(tile.x,tile.y)));
        assert!(!module.events.warps.iter().any(|w|(w.x as i16,w.y as i16)==(tile.x,tile.y)));
        assert!(!module.events.coord_events.iter().any(|e|(e.x as i16,e.y as i16)==(tile.x,tile.y)));
        assert!(!module.events.bg_events.iter().any(|e|(e.x as i16,e.y as i16)==(tile.x,tile.y)));
        if tile!=hole {assert!(!winter_water::ice_hole(MAP,tile,raw.width*2,raw.height*2));}
    }
    let mut weather=TimeState::default();
    let date=(1..=28).find_map(|day| {
        let date=GameDate::new(2026,1,day);weather.update_server_datetime(date,12,0,1);
        winter_water::snow_cover(&weather).then_some(date)
    }).expect("actual snowy front");
    let shell=initialize_bevy_runtime_shell(root.clone(),r.clone(),BevyShellStart::NewGameAtRuntimeTile {
        // New Game cannot legally spawn standing on raw water before the
        // declared prior Surf badge and real winter RTC have been applied.
        spawn_identifier:r.title_new_game_spawn_identifier()?,map_name:MAP.into(),tile_x:bank.x,tile_y:bank.y,
    },BevyShellConfig{smoke_player_name:Some("CHRIS".into()),render_test_hour:Some(12),render_test_date:Some(date),..Default::default()})?;
    let mut c=VisibleShellController{shell};
    complete_visible_smoke_player_name_if_needed(&mut c.shell,Some("CHRIS"))?;
    c.shell.test_controller_rtc_sample=Some(RuntimeRtcSample{date,hour:12,minute:0,second:1});
    {
        let (state,world)=c.shell.shell.session_mut().state_and_overworld_mut();
        let mut partner=r.data().create_pokemon("VOYAGEAR",60,Dv::default())?;
        assert!(partner.species.tmhm_learnset.iter().any(|m|m=="SURF"));
        partner.moves.retain(|m|m.name!="SURF");
        partner.moves.insert(0,LearnedMove{name:"SURF".into(),current_pp:r.data().moves["SURF"].pp,pp_ups:0});partner.moves.truncate(4);
        partner.item=Some("SMOKE_BALL".into());
        assert!(state.storage.party.add_pokemon(partner));state.sync_party_from_storage();
        for (i,flag) in crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[..6].iter().enumerate() {
            state.badges.johto[i]=true;state.flags.set_engine_flag(flag,true)?;
        }
        // This is a post-arrival fishing checkpoint, not an automatic main
        // story witness test. The actual previously heard Elle receipt is
        // already present; no new battle or fishing result is seeded.
        state.flags.set_event_flag("EVENT_MN_N2_LEECH_HANDOFF",true)?;
        assert!(state.bag.add_item(&r.data().items["HM_SURF"],1).map_err(anyhow::Error::msg)?);
        assert!(state.bag.add_item(&r.data().items[ROD],1).map_err(anyhow::Error::msg)?);
        // Isolate the actual casting test from random approach encounters;
        // enable them again before the native rod input below.
        state.flags.set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F",true)?;
        world.set_player_facing(Direction::Down);
        state.overworld=crystal_core::state::OverworldMemory::from_snapshot(&world.snapshot());
    }
    c.shell.shell.register_key_item(ROD)?;
    c.shell.shell.update_clock_from_datetime(date,12,0,1)?;
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    let dry=c.snapshot()?;
    assert_eq!(dry.overworld.map_name,MAP);assert_eq!(dry.overworld.tile,bank);
    assert!(winter_water::snow_cover(&c.shell.shell.session().state().time),"controller RTC really selected snow");
    assert_eq!(c.shell.shell.session().overworld().map.seasonal_water,Phase::Frozen,"actual snowy shore, before touching ice");
    // Walk from the authentic bank into the frozen lake. Ordinary ice slips
    // may overrun a step by one; correct that via normal controller inputs.
    for _ in 0..32 {
        let p=c.snapshot()?.overworld.tile;
        if p==ice {break;}
        let button=if p.x==36 && p.y<24 {GameButton::Down}
            else if p.x==36 && p.y>24 {GameButton::Up}
            else if p.y==24 && p.x>35 {GameButton::Left}
            else if p.y==24 && p.x<35 {GameButton::Right}
            else {panic!("unintended ice approach tile {p:?}")};
        c.press(button)?;c.wait_frames(80)?;
        let s=c.snapshot()?;assert_eq!(s.overworld.map_name,MAP);assert_eq!(s.overworld.mode,MovementMode::Normal);
        assert!(s.battle.is_none() && !s.ui.text_window_open,"safe off-story approach");
    }
    assert_eq!(c.snapshot()?.overworld.tile,ice,"actually reached frozen rod tile");
    // Turn toward the genuine hole, which cannot be walked into. The test
    // must not leave the tile, enter Surf or inject a battle.
    c.press(GameButton::Up)?;c.wait_frames(16)?;
    c.shell.shell.session_mut().state_mut().flags.set_engine_flag("STATUSFLAGS_NO_WILD_ENCOUNTERS_F",false)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let before=c.snapshot()?;
    let world=c.shell.shell.session().overworld();
    assert_eq!(world.map.seasonal_water,Phase::Frozen);
    assert_eq!(world.player.tile,ice);assert_eq!(world.player.mode,MovementMode::Normal);
    assert_eq!(sample_collision(&world.map,&world.tileset,ice).unwrap().permission,permissions::FLOOR);
    assert_eq!(sample_collision(&world.map,&world.tileset,hole).unwrap().permission,permissions::WATER);
    assert_eq!(r.data().checked_fishing_water_target(c.shell.shell.session().state(),world)?,hole);
    assert!(c.shell.shell.session().state().badges.johto[r.data().field_moves.surf.badge.index]);
    let (roll,species)={
        let data=r.data();let group=data.map_fishing_group(MAP)?.expect("real lake rod table");
        let (_,rod)=data.fishing_rod_item(ROD)?;let group=&data.fishing.groups[group];
        assert!(group.bite_threshold>0);
        let mut lower=0u8;
        group.rod_tables[rod].slots.iter().find_map(|slot| {
            let roll=lower;lower=slot.threshold.saturating_add(1);
            slot.species.as_ref().filter(|s|!matches!(s.as_str(),"MAGIKARP"|"UNOWN"))
                .filter(|_|roll<=slot.threshold).map(|species|(roll,species.clone()))
        }).expect("actual native regional direct species")
    };
    // Same native Random trace contract as the registered-fishing origin
    // test. First pair bites, next pair selects a real existing table slot;
    // subsequent samples are reproducible ordinary battle/field RNG.
    let trace=[0,0,0,0u8.wrapping_sub(roll),0,roll,0,0,0,0];
    {
        let session=c.shell.shell.session_mut();
        session.state_mut().random_state=crystal_core::random::CrystalRandomState::default();
        *session.divider_mut_for_tests()=crystal_core::random::RuntimeDividerSource::replay(trace.into_iter()
            .chain((0u32..131072).map(|n|((n*73+19)%256) as u8)));
    }
    capture_save(&mut c,"leech-hole-before");
    c.press(GameButton::Select)?;
    assert!(c.shell.visible_fishing_animation.is_some());
    assert!(c.snapshot()?.battle.is_none(),"cast notice still owns the field presentation");
    assert!(c.shell.shell.snapshot()?.battle.is_some(),"real core bite, not injected battle");
    let origin=c.battle_presentation_origin().expect("real winter cast location");
    assert_eq!(origin.source.map_name,MAP);assert_eq!(origin.source.tile,ice);
    assert_eq!(origin.contact,Some(BattleOriginContact::FishingWaterTarget{map_id:MAP.into(),tile:hole}));
    for _ in 0..190 {
        if c.snapshot()?.battle.is_some(){break;}
        assert_eq!(c.snapshot()?.overworld.tile,ice);
        c.press(GameButton::A)?;
    }
    let b=c.snapshot()?.battle.expect("acknowledged native bite");
    assert_eq!(b.battle_type,"BATTLETYPE_FISH");assert_eq!(b.enemy_pokemon.species.id,species);
    assert!(matches!(b.kind,RuntimeBattleKind::Wild{..}));
    capture_save(&mut c,"leech-hole-actual-fish");
    super::super::rochester::flee(&mut c);
    let result=c.snapshot()?;
    assert!(result.battle.is_none());assert_eq!(result.overworld.map_name,MAP);
    assert_eq!(result.overworld.tile,ice);assert_eq!(result.overworld.mode,MovementMode::Normal);
    assert_eq!(result.party,before.party);assert_eq!(result.bag,before.bag);
    assert!(c.battle_presentation_origin().is_none(),"returned field retires exact encounter provenance");
    assert_eq!(c.shell.shell.session().overworld().map.seasonal_water,Phase::Frozen);
    capture_save(&mut c,"leech-hole-returned");
    // The rod returned the player facing its northward target. Crystal's
    // ordinary discrete directional input first turns in place; a neutral
    // wait is not a held arrow. Authenticate the real turn separately so a
    // movement regression cannot be hidden by a retry loop.
    assert_eq!(c.shell.shell.session().overworld().player.facing,Direction::Up);
    c.press(GameButton::Down)?;c.wait_frames(80)?;
    let turned=c.snapshot()?;
    assert_eq!(turned.overworld.map_name,MAP);assert_eq!(turned.overworld.tile,ice);
    assert_eq!(turned.overworld.mode,MovementMode::Normal);
    assert!(turned.battle.is_none() && !turned.ui.text_window_open);
    assert_eq!(c.shell.shell.session().overworld().player.facing,Direction::Down);
    // Now actually walk on the authenticated adjacent ice. Allow its
    // ordinary optional single slip, but no mounted or unintended encounter.
    c.press(GameButton::Down)?;c.wait_frames(80)?;
    let walked=c.snapshot()?;
    assert_eq!(walked.overworld.map_name,MAP);assert_eq!(walked.overworld.tile.x,35);
    assert!((25..=26).contains(&walked.overworld.tile.y),"actual post-turn step, got {:?}",walked.overworld.tile);
    assert_eq!(walked.overworld.mode,MovementMode::Normal);
    assert!(walked.battle.is_none() && !walked.ui.text_window_open);
    let world=c.shell.shell.session().overworld();
    assert_eq!(world.player.facing,Direction::Down);
    assert_eq!(sample_collision(&world.map,&world.tileset,world.player.tile.moved(Direction::Down)).unwrap().permission,permissions::FLOOR);
    assert!(r.data().checked_fishing_water_target(c.shell.shell.session().state(),world).is_err());
    c.press(GameButton::A)?;c.wait_frames(8)?;
    let no_surf=c.snapshot()?;
    assert!(no_surf.battle.is_none() && no_surf.ui.pending_yes_no.is_none());
    assert_eq!(no_surf.overworld.mode,MovementMode::Normal);
    assert_eq!(no_surf.overworld.tile,walked.overworld.tile);
    c.press(GameButton::Select)?;c.wait_frames(16)?;
    assert!(c.shell.visible_fishing_animation.is_none(),"solid ice is not a rod target");
    assert!(c.snapshot()?.battle.is_none());assert!(c.battle_presentation_origin().is_none());
    Ok(())
}

/// The current source pack omitted both town lakes and the three headwater
/// ponds. Check actual raw collision and RTC-driven movement, not just pixels.
#[test]
#[ignore = "requires CRYSTAL_WINTER_REGION_CONTROLLER_PACK"]
fn town_lakes_freeze_with_safe_fishing_holes() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::systems::time::{GameDate, TimeState};
    use crystal_core::world::{
        collision::{permissions, sample_collision, sample_raw_collision},
        map::TilePosition, movement::{MovementMode, StepOptions, StepOutcome},
    };
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("pack"));
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, read_loaded_verified_compiled_game_pack(path)?)?;
    let data = runtime.data();
    let mut t = TimeState::default();
    let warm = GameDate::new(2026,7,1);
    let cold = (1..=28).find_map(|day| {
        let date = GameDate::new(2026,1,day);
        t.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&t).then_some(date)
    }).expect("settled snow");
    let sites = [
        ("MnBrainerd", &[(40,15,39,15),(56,21,56,22)][..]),
        ("MnBemidji", &[(32,28,32,27),(30,42,29,42)][..]),
        ("MnMankato", &[(36,8,36,7),(39,29,39,30)][..]),
        ("MnRochester", &[(32,24,32,23)][..]),
        ("MnEly", &[(11,10,12,10)][..]),
        ("MnFormerShores", &[(30,7,29,7)][..]),
        ("MnTallTaleTrail", &[(6,9,5,9)][..]),
        ("MnR09C00R00", &[(54,24,54,23),(55,39,55,40),(15,11,15,12)][..]),
        ("MnR09C01R00", &[(7,32,8,32),(54,7,54,8),(59,31,59,32)][..]),
        ("MnR09C01R01", &[(15,19,15,20)][..]),
        ("MnR14C00R00", &[(17,12,18,12),(14,21,14,22),(32,5,32,6)][..]),
        ("MnR14C01R00", &[(24,21,24,22)][..]),
        ("MnR14C01R01", &[(18,5,18,6),(22,3,21,3)][..]),
    ];
    for (map, holes) in sites {
        let module = &data.maps[map];
        assert!(module.attributes.fishing_group.is_some(), "{map} native rod table");
        let tileset = data.tileset_collision(&module.attributes.tileset_name)?;
        let model = crystal_core::world::map::OverworldMapData::from_attributes(
            map, &module.attributes, module.blocks.clone());
        let wet = |p| sample_raw_collision(&model, &tileset, p).map(|s| s.permission);
        for &(x,y,lx,ly) in holes {
            let hole=TilePosition::new(x,y);
            let land=TilePosition::new(lx,ly);
            assert_eq!(wet(hole),Some(permissions::WATER),"{map} raw hole");
            assert_eq!(wet(land),Some(permissions::FLOOR),"{map} dry bank");
            for pos in [hole,land] {
                assert!(!module.objects.iter().any(|o| (o.x as i16,o.y as i16)==(pos.x,pos.y)));
                assert!(!module.events.warps.iter().any(|o| (o.x as i16,o.y as i16)==(pos.x,pos.y)));
                assert!(!module.events.coord_events.iter().any(|o| (o.x as i16,o.y as i16)==(pos.x,pos.y)));
                assert!(!module.events.bg_events.iter().any(|o| (o.x as i16,o.y as i16)==(pos.x,pos.y)));
            }
            let (_, _, controller) = fixture_with_items_on_runtime(
                (root.clone(),runtime.clone()),map,(lx,ly),false,false,false,&[]);
            let mut state=controller.shell.shell.session().state().clone();
            let direction=[Direction::Up,Direction::Down,Direction::Left,Direction::Right]
                .into_iter().find(|&d| land.moved(d)==hole).expect("adjacent bank");
            for (date,phase) in [(warm,Phase::Open),(cold,Phase::Frozen)] {
                state.time.update_server_datetime(date,12,0,0);
                let mut world=data.overworld_session_for_traversal_with_state(
                    map,land,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
                assert_eq!(world.map.seasonal_water,phase,"{map} real RTC phase");
                world.player.facing=direction;
                assert_eq!(sample_collision(&world.map,&world.tileset,hole).unwrap().permission,permissions::WATER);
                assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
                if phase==Phase::Frozen {
                    assert!(!matches!(world.step_checked(direction,StepOptions::default())?,StepOutcome::Moved { .. }));
                    let another=(0..model.height as i16*2).flat_map(|y|(0..model.width as i16*2).map(move|x|TilePosition::new(x,y)))
                        .find(|p| wet(*p)==Some(permissions::WATER)
                            && winter_water::seasonal_basin(map,*p)
                            && !winter_water::ice_hole(map,*p,model.width*2,model.height*2)
                            && winter_water::ice_shack_origin(map,*p).is_none()).expect("standing lake ice");
                    assert_eq!(sample_collision(&world.map,&world.tileset,another).unwrap().permission,permissions::FLOOR);
                    // Brainerd's deliberately public launch is still accessible
                    // after Surf and never becomes a pre-badge shortcut.
                    if map == "MnBrainerd" && x == 40 {
                        let launch = TilePosition::new(44,20);
                        let ice = TilePosition::new(44,19);
                        let mut unlocked = data.overworld_session_for_traversal_with_state(
                            map,launch,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
                        unlocked.player.facing=Direction::Up;
                        assert!(matches!(unlocked.step_checked(Direction::Up,StepOptions::default())?,
                            StepOutcome::Moved { to,.. } if to==ice));
                        let mut early=state.clone();
                        early.badges.johto[data.field_moves.surf.badge.index]=false;
                        let mut locked = data.overworld_session_for_traversal_with_state(
                            map,launch,early.frame_counter,MovementMode::Normal.traversal_state(),Some(&early))?;
                        assert_eq!(locked.map.seasonal_water,Phase::FrozenLocked);
                        locked.player.facing=Direction::Up;
                        assert!(!matches!(locked.step_checked(Direction::Up,StepOptions::default())?,StepOutcome::Moved { .. }));
                    }
                }
            }
            eprintln!("{map} hole ({x},{y}) fishing from ({lx},{ly}), clear WATER / winter ICE + hole");
        }
    }
    // The main lake now freezes across both native Needle Lake sections,
    // independently of the southern flowing outlet. The neighboring
    // Iron Descent shoreline is open Superior, tested separately below.
    for (map, hole, land, expected, expected_flow) in [
        ("MnR06C00R00", (29,43), (30,43), 549, 0),
        ("MnR06C00R01", (28,12), (27,12), 356, 172),
    ] {
        let module = &data.maps[map];
        let model = crystal_core::world::map::OverworldMapData::from_attributes(
            map, &module.attributes, module.blocks.clone());
        let bank = data.tileset_collision(&module.attributes.tileset_name)?;
        let (w,h) = (model.width*2,model.height*2);
        let hole = TilePosition::new(hole.0,hole.1);
        let land = TilePosition::new(land.0,land.1);
        let raw = |p|sample_raw_collision(&model,&bank,p).unwrap().permission;
        assert_eq!(raw(hole),permissions::WATER);
        assert_eq!(raw(land),permissions::FLOOR);
        assert!(winter_water::ice_hole(map,hole,w,h));
        assert!(module.attributes.fishing_group.is_some());
        let mut counts = [0,0];
        for y in 0..h as i16 { for x in 0..w as i16 {
            let p = TilePosition::new(x,y);
            let role = raw(p);
            let standing = winter_water::standing_basin(map,p);
            assert_eq!(winter_water::effective_permission(map,Phase::Open,p,w,h,role),role);
            if role == permissions::WATER {
                counts[usize::from(!standing)]+=1;
                let open = !winter_water::seasonal_basin(map,p) || winter_water::ice_hole(map,p,w,h);
                assert_eq!(winter_water::effective_permission(map,Phase::Frozen,p,w,h,role),
                    if open { permissions::WATER } else if winter_water::ice_shack_origin(map,p).is_some() {permissions::WALL} else { permissions::FLOOR });
                assert_eq!(winter_water::effective_permission(map,Phase::FrozenLocked,p,w,h,role),
                    if open { permissions::WATER } else { permissions::WALL });
            } else {
                assert_eq!(winter_water::effective_permission(map,Phase::Frozen,p,w,h,role),role);
            }
        }}
        assert_eq!(counts,[expected,expected_flow],"{map} verified lake and outlet");
        let (_, _, controller) = fixture_with_items_on_runtime(
            (root.clone(),runtime.clone()),map,(land.x,land.y),false,false,false,&[]);
        let mut state=controller.shell.shell.session().state().clone();
        state.time.update_server_datetime(cold,12,0,0);
        let mut world=data.overworld_session_for_traversal_with_state(
            map,land,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
        world.player.facing=[Direction::Up,Direction::Down,Direction::Left,Direction::Right]
            .into_iter().find(|&d|land.moved(d)==hole).unwrap();
        assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
    }
    // Exact component counts on the installed mixed watersheds. The rest
    // of each map remains WATER in January and summer, including the creek,
    // young river and their native seams.
    for (map,expected,expected_flow) in [("MnR09C00R00",256,204),("MnR09C01R00",152,0),("MnR09C01R01",44,0),("MnR14C00R00",188,444),("MnR14C01R00",24,0),("MnR14C01R01",32,0)] {
        let module=&data.maps[map];
        let model=crystal_core::world::map::OverworldMapData::from_attributes(map,&module.attributes,module.blocks.clone());
        let tileset=data.tileset_collision(&module.attributes.tileset_name)?;
        let mut basin=0; let mut flowing=0;
        for y in 0..model.height as i16*2 { for x in 0..model.width as i16*2 {
            let p=TilePosition::new(x,y);
            let raw=sample_raw_collision(&model,&tileset,p).unwrap().permission;
            if raw!=permissions::WATER { continue; }
            if winter_water::standing_basin(map,p) { basin+=1; } else {
                flowing+=1;
                assert_eq!(winter_water::effective_permission(map,Phase::Frozen,p,model.width*2,model.height*2,raw),
                    if winter_water::river_ice_at(map,p) {permissions::FLOOR} else {permissions::WATER});
            }
        }}
        assert_eq!(basin,expected,"{map} exact standing-water footprint");
        assert_eq!(flowing,expected_flow,"{map} separately flowing water");
    }
    let park = "MnR04C00R00";
    let module=&data.maps[park];
    let model=crystal_core::world::map::OverworldMapData::from_attributes(park,&module.attributes,module.blocks.clone());
    let tileset=data.tileset_collision(&module.attributes.tileset_name)?;
    let mut upper=0; let mut lower=0;
    for y in 0..model.height as i16*2 {
        for x in 0..model.width as i16*2 {
            let p=TilePosition::new(x,y);
            let raw=sample_raw_collision(&model,&tileset,p).unwrap().permission;
            if raw==permissions::WATER_21 {
                assert_eq!(winter_water::effective_permission(park,Phase::Open,p,model.width*2,model.height*2,raw),raw);
                let hole=winter_water::ice_hole(park,p,model.width*2,model.height*2);
                if (8..=15).contains(&y) && (24..=33).contains(&x) {
                    upper+=1;
                    assert_eq!(winter_water::effective_permission(park,Phase::Frozen,p,model.width*2,model.height*2,raw),
                        if hole { permissions::WATER } else { permissions::FLOOR });
                    if !hole { assert_eq!(winter_water::effective_permission(park,Phase::FrozenLocked,p,model.width*2,model.height*2,raw),permissions::WALL); }
                } else {
                    assert!((22..=25).contains(&y) && (26..=31).contains(&x),"no third water feature: {p:?}");
                    lower+=1;
                    assert_eq!(winter_water::effective_permission(park,Phase::Frozen,p,model.width*2,model.height*2,raw),permissions::WALL);
                    assert!(!hole);
                }
            }
        }
    }
    // Six extra 4-cell metatiles come from rose_walk.json's upper ~ strokes.
    // The raw hosted payload has 48 upper + 24 lower; installed art is 72+24.
    assert_eq!((upper,lower),(72,24),"exact installed upper fishing and lower sculpture pond components");
    for (x,y,lx,ly) in [(26,10,25,10),(31,11,32,11)] {
        let hole=TilePosition::new(x,y);let land=TilePosition::new(lx,ly);
        assert_eq!(sample_raw_collision(&model,&tileset,hole).unwrap().permission,permissions::WATER_21);
        assert_eq!(sample_raw_collision(&model,&tileset,land).unwrap().permission,permissions::FLOOR);
        assert!(!module.objects.iter().any(|o|[(x,y),(lx,ly)].contains(&(o.x as i16,o.y as i16))));
        let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),park,(lx,ly),false,false,false,&[]);
        let mut state=controller.shell.shell.session().state().clone();
        let facing=[Direction::Up,Direction::Down,Direction::Left,Direction::Right].into_iter()
            .find(|&d| land.moved(d)==hole).unwrap();
        for date in [warm,cold] {
            state.time.update_server_datetime(date,12,0,0);
            let mut world=data.overworld_session_for_traversal_with_state(
                park,land,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
            world.player.facing=facing;
            assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
        }
    }
    for river in ["MnMoorhead","MnStCloud","MnWinona","MnStPaul","MnR16C00R00","MnR16C01R00"] {
        assert!(winter_water::seasonal_water_map(river));
        let module=&data.maps[river];
        let model=crystal_core::world::map::OverworldMapData::from_attributes(river,&module.attributes,module.blocks.clone());
        let bank=data.tileset_collision(&module.attributes.tileset_name)?;
        let (w,h)=(model.width*2,model.height*2);
        let mut count=[0,0];
        for y in 0..h as i16 {for x in 0..w as i16 {
            let p=TilePosition::new(x,y);
            let raw=sample_raw_collision(&model,&bank,p).unwrap().permission;
            let ice=winter_water::river_ice_at(river,p)&&raw==permissions::WATER;
            if raw==permissions::WATER {count[usize::from(ice)]+=1;}
            assert_eq!(winter_water::effective_permission(river,Phase::Open,p,w,h,raw),raw);
            assert_eq!(winter_water::effective_permission(river,Phase::Frozen,p,w,h,raw),if ice{permissions::FLOOR}else{raw});
            assert_eq!(winter_water::effective_permission(river,Phase::FrozenLocked,p,w,h,raw),if ice{permissions::WALL}else{raw});
        }}
        assert!(count.iter().all(|n|*n>0),"{river} must show both ice and open water");
    }
    // This native mill basin is enclosed, not a flowing river, and all
    // four openings/one two-by-two seasonal shack share actual source WATER.
    let name="MnGrandRapids";let module=&data.maps[name];
    let model=crystal_core::world::map::OverworldMapData::from_attributes(name,&module.attributes,module.blocks.clone());
    let bank=data.tileset_collision(&module.attributes.tileset_name)?;let (w,h)=(model.width*2,model.height*2);
    assert!(winter_water::seasonal_water_map(name)&&!winter_water::river_ice_map(name));
    let mut count=[0,0,0,0];
    for y in 0..h as i16 {for x in 0..w as i16 {
        let p=TilePosition::new(x,y);let raw=sample_raw_collision(&model,&bank,p).unwrap().permission;
        assert_eq!(winter_water::effective_permission(name,Phase::Open,p,w,h,raw),raw);
        if raw!=permissions::WATER {continue;}
        count[0]+=1;assert!(winter_water::standing_basin(name,p));
        let frozen=winter_water::effective_permission(name,Phase::Frozen,p,w,h,raw);
        if winter_water::ice_hole(name,p,w,h){assert_eq!(frozen,permissions::WATER);count[1]+=1;}
        else if winter_water::ice_shack_origin(name,p).is_some(){assert_eq!(frozen,permissions::WALL);count[2]+=1;}
        else {assert_eq!(frozen,permissions::FLOOR);count[3]+=1;}
    }}
    assert_eq!(count,[280,4,4,272]);
    assert!(module.objects.iter().any(|o|o.object_identifier.as_deref()==Some("MN_ICE_FISHER_GRANDRAPIDS_VERA") && (o.x,o.y)==(35,39)));
    for superior in ["MnDuluth","MnGrandMarais","MnR11C01R00","MnR11C01R01","MnR11C01R02","MnR11C01R03"] {
        assert!(!winter_water::seasonal_water_map(superior));
    }
    Ok(())
}

/// Actual Minneapolis lake neighborhood and south pond freeze; the
/// separately authored Mississippi with its waterfall, buoys, and bridges
/// retains the native roles in every phase. No new gate or warp is invented.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn minneapolis_standing_ponds_freeze_without_blocking_the_native_river() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{collision::{permissions,sample_collision,sample_raw_collision},
        map::{OverworldMapData,TilePosition},movement::MovementMode};
    let (root,runtime)=super::super::badge_trails::load();
    let data=runtime.data();
    let map="MnMinneapolis";
    let module=&data.maps[map];
    assert_eq!((module.attributes.width,module.attributes.height),(40,32));
    let model=OverworldMapData::from_attributes(map,&module.attributes,module.blocks.clone());
    let bank=data.tileset_collision(&module.attributes.tileset_name)?;
    let width=model.width*2;
    let height=model.height*2;
    let raw=|p|sample_raw_collision(&model,&bank,p).unwrap().permission;
    let mut counts=[0usize;4];
    let mut holes=0;
    let mut falls=0;
    for y in 0..height as i16 { for x in 0..width as i16 {
        let p=TilePosition::new(x,y);
        let role=raw(p);
        let standing=winter_water::standing_basin(map,p);
        let is_hole=winter_water::ice_hole(map,p,width,height);
        if is_hole {assert_eq!(role,permissions::WATER);assert!(standing);holes+=1;}
        if role==permissions::WATER {
            counts[if standing {if x>=20 {1}else if y<34 {2}else{0}}else{3}]+=1;
            for (phase,permission) in [(Phase::Open,role),
                (Phase::Frozen,if (standing||winter_water::river_ice_at(map,p))&&!is_hole{if winter_water::ice_shack_origin(map,p).is_some(){permissions::WALL}else{permissions::FLOOR}}else{role}),
                (Phase::FrozenLocked,if (standing||winter_water::river_ice_at(map,p))&&!is_hole{permissions::WALL}else{role})] {
                assert_eq!(winter_water::effective_permission(map,phase,p,width,height,role),permission,"{p:?}");
            }
        } else {
            if role==permissions::WATERFALL {falls+=1;}
            for phase in [Phase::Open,Phase::Frozen,Phase::FrozenLocked] {
                assert_eq!(winter_water::effective_permission(map,phase,p,width,height,role),role,"nonwater role at {p:?}");
            }
        }
    }}
    assert_eq!(counts,[80,32,4,246],"exact two closed ponds, dock pocket and separate flowing river");
    for (x,y) in [(14,32),(15,32),(14,33),(15,33)] {
        let p=TilePosition::new(x,y);
        assert_eq!(raw(p),permissions::WATER);
        assert!(winter_water::seasonal_basin(map,p));
        assert!(!winter_water::ice_hole(map,p,width,height),"the tiny enclosed dock pocket freezes solid; the three actual banks retain fishing");
    }
    assert_eq!(holes,3+winter_water::interior_ice_holes(map).len());
    assert_eq!(falls,16);
    assert!(module.attributes.fishing_group.is_some(),"ordinary native rods retained");
    let warm=GameDate::new(2026,7,1);
    let mut t=TimeState::default();
    let cold=(1..=28).find_map(|day| {
        let date=GameDate::new(2026,1,day);t.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&t).then_some(date)
    }).expect("actual winter sample");
    // Each bank and fishing opening is free of all authored residents,
    // story events and doors, including the new medical-device district.
    for (x,y,lx,ly) in [(5,36,6,36),(15,41,15,42),(23,58,23,57)] {
        let hole=TilePosition::new(x,y);
        let land=TilePosition::new(lx,ly);
        assert_eq!(raw(hole),permissions::WATER);
        assert_eq!(raw(land),permissions::FLOOR);
        for p in [hole,land] {
            assert!(!module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y)));
            assert!(!module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y)));
            assert!(!module.events.coord_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y)));
            assert!(!module.events.bg_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y)));
        }
        let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),map,(lx,ly),false,false,false,&[]);
        let mut state=controller.shell.shell.session().state().clone();
        let direction=[Direction::Up,Direction::Down,Direction::Left,Direction::Right].into_iter()
            .find(|&d|land.moved(d)==hole).expect("dry shore next to hole");
        for (date,badge,phase) in [(warm,false,Phase::Open),(cold,false,Phase::FrozenLocked),(cold,true,Phase::Frozen)] {
            state.time.update_server_datetime(date,12,0,0);
            state.badges.johto[data.field_moves.surf.badge.index]=badge;
            let mut session=data.overworld_session_for_traversal_with_state(map,land,state.frame_counter,
                MovementMode::Normal.traversal_state(),Some(&state))?;
            assert_eq!(session.map.seasonal_water,phase);
            session.player.facing=direction;
            assert_eq!(sample_collision(&session.map,&session.tileset,hole).unwrap().permission,permissions::WATER);
            assert_eq!(data.checked_fishing_water_target(&state,&session)?,hole,"fishing from the original bank");
            assert_eq!(sample_collision(&session.map,&session.tileset,TilePosition::new(34,8)).unwrap().permission,permissions::WATERFALL);
        }
    }
    Ok(())
}

/// Fishing from the mainland must remain possible before Surf, while
/// offshore trainers remain weather- and traversal-gated.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn leech_and_mille_native_ice_anglers_and_bank_fishing() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::systems::time::{GameDate, TimeState};
    use crystal_core::world::{collision::{permissions, sample_raw_collision, sample_collision},
        map::{TilePosition, OverworldMapData}, movement::MovementMode};
    let (root,runtime)=super::super::badge_trails::load();
    let data=runtime.data();
    let warm=GameDate::new(2026,7,1);
    let mut time=TimeState::default();
    let cold=(1..=28).find_map(|day| {
        let date=GameDate::new(2026,1,day);
        time.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&time).then_some(date)
    }).expect("actual winter front");
    for (map,bank,hole,expected,anglers) in [
        ("MnLeechLake",(31,22),(32,22),5,[
            ("MN_ICE_FISHER_LEECH_HOLT",(34,23),(35,23)),
            ("MN_ICE_FISHER_LEECH_INEZ",(50,40),(51,40))]),
        ("MnMilleLacs",(16,29),(17,29),3,[
            ("MN_ICE_FISHER_MILLE_GUS",(29,15),(30,15)),
            ("MN_ICE_FISHER_MILLE_BECK",(35,23),(36,23))]),
    ] {
        let module=&data.maps[map];
        let tiles=data.tileset_collision(&module.attributes.tileset_name)?;
        let raw_map=OverworldMapData::from_attributes(map,&module.attributes,module.blocks.clone());
        let pos=|(x,y)|TilePosition::new(x,y);
        let raw=|p|sample_raw_collision(&raw_map,&tiles,p).expect("native lake tile").permission;
        let land=pos(bank);
        let target=pos(hole);
        assert_eq!(raw(land),permissions::FLOOR);
        assert_eq!(raw(target),permissions::WATER);
        assert_eq!(land.moved(Direction::Right),target);
        let dims=(raw_map.width*2,raw_map.height*2);
        let occupied=|p:TilePosition| module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.coord_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.bg_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y));
        assert!(!occupied(land) && !occupied(target));
        // Prove this is an ordinary mainland approach, not an island that
        // only happens to have a dry tile. A coordinate event is a script
        // on a traversable cell, not an actor or wall. The real Mille Lacs
        // arrival guide deliberately occupies both FLOOR entry lanes with
        // triggers; under the old occupancy predicate only two boundary
        // squares could be visited even though the player walks through.
        let walk_blocked=|p:TilePosition| module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.bg_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y));
        if map=="MnMilleLacs" {
            for (x,y) in [(1,12),(1,13),(3,12),(3,13)] {
                assert_eq!(raw(pos((x,y))),permissions::FLOOR);
                assert!(module.events.coord_events.iter().any(|e|(e.x,e.y)==(x as u16,y as u16) && e.script_name=="MnN2OptionalMilleEntry"));
                assert!(!walk_blocked(pos((x,y))),"native arrival trigger must not be interpreted as a physical obstacle");
            }
        }
        let mut reach=std::collections::BTreeSet::new();
        let mut queue=VecDeque::new();
        let inside=|p:TilePosition| p.x>=0 && p.y>=0 && p.x<dims.0 as i16 && p.y<dims.1 as i16;
        for y in 0..dims.1 as i16 { for x in 0..dims.0 as i16 {
            let p=pos((x,y));
            if (x==0 || y==0 || x+1==dims.0 as i16 || y+1==dims.1 as i16)
                && raw(p)==permissions::FLOOR && !walk_blocked(p) && reach.insert((x,y)) {
                queue.push_back(p);
            }
        }}
        while let Some(p)=queue.pop_front() {
            for d in [Direction::Up,Direction::Down,Direction::Left,Direction::Right] {
                let n=p.moved(d);
                if inside(n) && !walk_blocked(n) && matches!(raw(n),permissions::FLOOR|permissions::TALL_GRASS)
                    && reach.insert((n.x,n.y)) {queue.push_back(n);}
            }
        }
        assert!(reach.contains(&(land.x,land.y)),"bank reachable without Surf");
        assert!(module.attributes.fishing_group.is_some());
        assert!(winter_water::ice_hole(map,target,dims.0,dims.1));
        let mut holes=0;
        for y in 0..dims.1 as i16 { for x in 0..dims.0 as i16 {
            let p=pos((x,y));
            if winter_water::ice_hole(map,p,dims.0,dims.1) {
                assert_eq!(raw(p),permissions::WATER);
                holes+=1;
            }
        }}
        assert_eq!(holes,expected+winter_water::interior_ice_holes(map).len());
        let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),map,bank,false,false,false,&[]);
        let mut state=controller.shell.shell.session().state().clone();
        for (date,badge,phase) in [(warm,false,Phase::Open),(cold,false,Phase::FrozenLocked),(cold,true,Phase::Frozen)] {
            state.time.update_server_datetime(date,12,0,0);
            state.badges.johto[data.field_moves.surf.badge.index]=badge;
            let mut session=data.overworld_session_for_traversal_with_state(map,land,state.frame_counter,
                MovementMode::Normal.traversal_state(),Some(&state))?;
            assert_eq!(session.map.seasonal_water,phase);
            session.player.facing=Direction::Right;
            assert_eq!(data.checked_fishing_water_target(&state,&session)?,target);
            for (id,actor,offshore_hole) in anglers {
                let actor=pos(actor);
                let offshore_hole=pos(offshore_hole);
                let event=session.objects.iter().find(|o|o.script==id).expect("stable native optional ice angler");
                assert_eq!((event.x as i16,event.y as i16),(actor.x,actor.y));
                assert_eq!(session.is_object_visible(event),phase==Phase::Frozen);
                assert_eq!(sample_collision(&session.map,&session.tileset,actor).unwrap().permission,
                    match phase {Phase::Frozen=>permissions::FLOOR,Phase::FrozenLocked=>permissions::WALL,_=>permissions::WATER});
                assert_eq!(sample_collision(&session.map,&session.tileset,offshore_hole).unwrap().permission,permissions::WATER);
            }
        }
    }
    Ok(())
}

/// Real binary checkpoints from the retained 2601 native renderer, not newly
/// serialized in the candidate. Exercise both RTC transitions and a re-save.
#[test]
#[ignore = "requires CRYSTAL_WINTER_REGION_CONTROLLER_PACK and NORTHSTAR_OLD2601_LAKE_DIR"]
fn old2601_lake_checkpoints_resume_and_resave() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::systems::{map_context::SpawnMemoryUpdate, time::{GameDate, TimeState}};
    use crystal_core::world::{
        collision::{permissions, sample_raw_collision},
        movement::{MovementMode, StepOptions, StepOutcome},
    };
    let pack = PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("pack"));
    let dir = PathBuf::from(std::env::var_os("NORTHSTAR_OLD2601_LAKE_DIR").expect("previous saves"));
    let root = AssetRoot::new(pack.parent().expect("pack parent"));
    let r = CrystalRuntime::from_loaded_compiled_pack(&root, read_loaded_verified_compiled_game_pack(pack)?)?;
    let data=r.data();
    let room=&data.maps["MnLeechLake"];
    let tiles=data.tileset_collision(&room.attributes.tileset_name)?;
    let raw=crystal_core::world::map::OverworldMapData::from_attributes("MnLeechLake",&room.attributes,room.blocks.clone());
    let mut time=TimeState::default();
    let warm=GameDate::new(2026,7,1);
    let frozen=(1..=28).find_map(|day|{
        let d=GameDate::new(2026,1,day);
        time.update_server_datetime(d,12,0,0);
        winter_water::snow_cover(&time).then_some(d)
    }).expect("winter front");
    for (label,mode,after,expected) in [("surfer",MovementMode::Surf,frozen,Phase::Open),("walker",MovementMode::Normal,warm,Phase::Frozen)] {
        let mut files=std::fs::read_dir(&dir)?.filter_map(Result::ok).map(|p|p.path())
            .filter(|p|p.file_name().and_then(|p|p.to_str()).is_some_and(|n|n.starts_with(&format!("seasonal-lake-{label}-")) && n.ends_with(".crystalsave")));
        let path=files.next().expect("one written 2601 checkpoint");
        assert!(files.next().is_none());
        let original=std::fs::read(&path)?;
        let mut prior=r.load_save(&path)?;
        let (map,water,_,_)=prior.overworld.snapshot_identity().expect("old saved lake");
        assert_eq!(map,"MnLeechLake");
        let exit=[Direction::Up,Direction::Down,Direction::Left,Direction::Right].into_iter()
            .find(|direction|sample_raw_collision(&raw,&tiles,water.moved(*direction)).is_some_and(|hit|hit.permission==permissions::FLOOR))
            .expect("old saved water has a legal shore");
        let land=water.moved(exit);
        let (party,bag,badges,money,flags)=(prior.storage.party.clone(),prior.bag.clone(),prior.badges.clone(),prior.money,prior.flags.clone());
        prior.time.update_server_datetime(after,12,0,0);
        let mut continued=r.resume_overworld_session(&root,prior)?;
        let (state,world)=continued.state_and_overworld_mut();
        assert_eq!(world.player.tile,water);
        assert_eq!(world.player.mode,mode);
        assert_eq!(world.map.seasonal_water,expected);
        world.player.facing=exit;
        assert!(matches!(world.step_checked(exit,StepOptions::default())?,StepOutcome::Moved {to,..} if to==land));
        assert_eq!(world.player.mode,MovementMode::Normal);
        data.sync_seasonal_water(state,world)?;
        data.commit_overworld_snapshot(state,world,SpawnMemoryUpdate::Preserve);
        let out=dir.join(format!("fixed-{label}.crystalsave"));
        r.save_game(&out,state.clone())?;
        let again=r.load_save(&out)?;
        assert_eq!(again.storage.party,party);
        assert_eq!(again.bag,bag);
        assert_eq!(again.badges,badges);
        assert_eq!(again.money,money);
        assert_eq!(again.flags,flags);
        let resumed=r.resume_overworld_session(&root,again)?;
        assert_eq!(resumed.overworld().player.tile,land);
        assert_eq!(resumed.overworld().player.mode,MovementMode::Normal);
        assert_eq!(std::fs::read(&path)?,original);
    }
    Ok(())
}

#[test]
#[ignore="requires exact Northstar winter-region controller pack"]
fn middle_lake_ice_houses_and_rod_openings_use_authored_collision_and_safe_continue() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{
        collision::{permissions,sample_raw_collision,sample_collision},map::{OverworldMapData,TilePosition},
        movement::{MovementMode,StepOptions,StepOutcome},
    };
    use crystal_core::state::OverworldMemory;
    let path=PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("pack"));
    let root=AssetRoot::new(path.parent().expect("pack parent"));
    let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(path)?)?;
    let data=runtime.data();
    let mut total_holes=0; let mut total_houses=0;
    for (name,module) in &data.maps {
        let holes=winter_water::interior_ice_holes(name);
        let houses=winter_water::ice_shack_origins(name);
        if holes.is_empty()&&houses.is_empty(){continue}
        let model=OverworldMapData::from_attributes(name,&module.attributes,module.blocks.clone());
        let bank=data.tileset_collision(&module.attributes.tileset_name)?;
        let (w,h)=(model.width*2,model.height*2);
        let raw=|p|sample_raw_collision(&model,&bank,p).unwrap().permission;
        let occupied=|p:TilePosition|module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.coord_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y))
            || module.events.bg_events.iter().any(|o|(o.x as i16,o.y as i16)==(p.x,p.y));
        for &(x,y) in holes {
            let p=TilePosition::new(x,y);
            assert!(!occupied(p),"{name} interior hole overlaps native content");
            assert!(winter_water::ice_hole(name,p,w,h));
            assert!(winter_water::standing_basin(name,p)&&winter_water::seasonal_raw_at(name,p,raw(p)));
            assert!(winter_water::ice_shack_origin(name,p).is_none());
            for dx in -1..=1 {for dy in -1..=1 {
                let q=TilePosition::new(x+dx,y+dy);
                assert!(winter_water::standing_basin(name,q)&&winter_water::seasonal_raw_at(name,q,raw(q)),
                    "{name} new middle hole lands outside the 3x3 native ice ring");
            }}
            for phase in [Phase::Open,Phase::Frozen,Phase::FrozenLocked] {
                assert_eq!(winter_water::effective_permission(name,phase,p,w,h,raw(p)),permissions::WATER);
            }
            total_holes+=1;
        }
        for &(x,y) in houses {
            assert!(x%2==0&&y%2==0,"complete authored visual footprint");
            for dx in 0..=1 {for dy in 0..=1{
                let p=TilePosition::new(x+dx,y+dy);
                assert!(!occupied(p)&&!winter_water::ice_hole(name,p,w,h));
                assert!(winter_water::standing_basin(name,p)&&winter_water::seasonal_raw_at(name,p,raw(p)));
                assert_eq!(winter_water::ice_shack_origin(name,p),Some(TilePosition::new(x,y)));
                for phase in [Phase::Frozen,Phase::FrozenLocked]{
                    assert_eq!(winter_water::effective_permission(name,phase,p,w,h,raw(p)),permissions::WALL);
                }
                assert_eq!(winter_water::effective_permission(name,Phase::Open,p,w,h,raw(p)),permissions::WATER);
            }}
            total_houses+=1;
        }
    }
    assert_eq!(total_holes,137); // includes the separate Pine Camp west pond opening
    assert_eq!(total_houses,34); // includes the separate Pine Camp west pond shelter
    let mut time=TimeState::default();
    let cold=(1..=28).find_map(|day|{
        let date=GameDate::new(2026,1,day);
        time.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&time).then_some(date)
    }).expect("settled snowfall");
    for (name,hole,from,house) in [
        ("MnLeechLake",(47,16),(48,16),(46,18)),
        ("MnMilleLacs",(28,31),(29,31),(28,28)),
        ("MnR18C00R00",(38,39),(39,39),(38,36)),
        ("MnRainyRiverIcefields",(25,18),(26,18),(24,20)),
        ("MnBoundarySafariC00R00",(18,23),(18,22),(16,18)),
          ("MnGrandRapids",(14,39),(15,39),(16,40)),
    ] {
        let module=&data.maps[name];
        let origin=TilePosition::new(house.0,house.1);
        let model=OverworldMapData::from_attributes(name,&module.attributes,module.blocks.clone());
        let bank=data.tileset_collision(&module.attributes.tileset_name)?;
        if name=="MnBoundarySafariC00R00" {
            use std::collections::{BTreeSet,VecDeque};
            let pos=|(x,y)|TilePosition::new(x,y);
            let route=[(22,20),(21,20),(20,20),(19,20),(18,20),(18,21),(18,22)];
            let raw=|at|sample_raw_collision(&model,&bank,pos(at)).unwrap().permission;
            let occupied=|(x,y)|module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(x,y))
                ||module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(x,y))
                ||module.events.coord_events.iter().any(|o|(o.x as i16,o.y as i16)==(x,y))
                ||module.events.bg_events.iter().any(|o|(o.x as i16,o.y as i16)==(x,y));
            assert_eq!(raw(route[0]),permissions::FLOOR);
            for &at in &route {
                assert!(!occupied(at));
                assert_eq!(winter_water::effective_permission(name,Phase::Frozen,pos(at),64,48,raw(at)),permissions::FLOOR);
            }
            for &at in &route[1..] {assert_eq!(raw(at),permissions::WATER);}
            let mut water=BTreeSet::new();
            let mut queue=VecDeque::from([(13,21)]);
            while let Some((x,y))=queue.pop_front(){
                if !(0..64).contains(&x)||!(0..48).contains(&y)||raw((x,y))!=permissions::WATER||!water.insert((x,y)){continue;}
                queue.extend([(x-1,y),(x+1,y),(x,y-1),(x,y+1)]);
            }
            assert_eq!(water.len(),220,"the Pine Camp west pond is a distinct native basin");
            let ice: BTreeSet<_>=water.into_iter().filter(|&at|
                winter_water::effective_permission(name,Phase::Frozen,pos(at),64,48,raw(at))==permissions::FLOOR && !occupied(at)).collect();
            let mut reached=BTreeSet::new();
            let mut queue=VecDeque::from([route[1]]);
            while let Some((x,y))=queue.pop_front(){
                if !ice.contains(&(x,y))||!reached.insert((x,y)){continue;}
                queue.extend([(x-1,y),(x+1,y),(x,y-1),(x,y+1)]);
            }
            assert_eq!(ice.len(),214);
            assert_eq!(reached,ice,"both openings and the shelter leave the entire basin connected");
            assert!(reached.contains(&(12,21))&&reached.contains(&(18,22)));
        }
        let land=(1..model.height as i16*2-1).flat_map(|y|(1..model.width as i16*2-1).map(move|x|(x,y)))
            .find(|&(x,y)|sample_raw_collision(&model,&bank,TilePosition::new(x,y))
                .is_some_and(|s|s.permission==permissions::FLOOR)
                && !module.objects.iter().any(|o|(o.x as i16,o.y as i16)==(x,y))
                && !module.events.warps.iter().any(|o|(o.x as i16,o.y as i16)==(x,y))).expect("dry fixture bank");
        let land=if name=="MnBoundarySafariC00R00" {(22,20)} else {land};
        let mut state=if name=="MnBoundarySafariC00R00" {
            use crystal_core::systems::{map_context::SpawnMemoryUpdate,safari::{self,SafariPhase}};
            use crystal_runtime::RuntimeRtcSample;
            // The preserve's native gate correctly rejects inactive saves.
            // Begin at the real free ranger instead, pay the real admission
            // through the existing controller prompt, then take a local
            // authorized checkpoint at this isolated basin. Do not mint a
            // permit or silently disable/skip the production gate.
            let zone=data.safari_zone.as_ref().expect("installed preserve admission");
            let gate=zone.return_to.tile;
            let (_,_,mut c)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),
                &zone.admission_map,(gate.x,gate.y),false,false,false,&[]);
            let mut inactive=c.shell.shell.session().state().clone();
            inactive.overworld=OverworldMemory::Active{map_name:name.into(),tile:TilePosition::new(land.0,land.1),facing:Direction::Down,mode:MovementMode::Normal};
            assert!(data.validate_saved_safari_references(&inactive).unwrap_err().to_string().contains("inactive expedition cannot enter the preserve"));
            assert!(safari::session(c.shell.shell.session().state()).unwrap().is_none());
            c.shell.shell.session_mut().state_mut().money=1500;
            c.shell.test_controller_rtc_sample=Some(RuntimeRtcSample{date:cold,hour:12,minute:0,second:1});
            c.shell.shell.update_clock_from_datetime(cold,12,0,1).expect("native cold gate clock");
            mark_runtime_snapshot_dirty(&mut c.shell);
            let actor=TilePosition::new(zone.admission_actor_core[0] as i16,zone.admission_actor_core[1] as i16);
            let button=[(Direction::Up,GameButton::Up),(Direction::Down,GameButton::Down),
                (Direction::Left,GameButton::Left),(Direction::Right,GameButton::Right)]
                .into_iter().find(|(d,_)|gate.moved(*d)==actor).expect("real adjacent ranger").1;
            let press=|c:&mut VisibleShellController,button| {
                c.press(button).expect("native expedition input");
                c.wait_frames(16).expect("native admission presentation");
            };
            press(&mut c,button);
            assert_at(&mut c,&zone.admission_map,(gate.x,gate.y),"real ranger approach");
            press(&mut c,GameButton::A);
            let offer=c.snapshot().expect("actual ranger offer").safari_prompt.expect("real paid expedition prompt");
            assert!(offer.selected_yes);
            press(&mut c,GameButton::A);
            let arrival=c.snapshot().expect("actual paid preserve entry");
            let paid=arrival.safari.expect("native expedition admission");
            assert_eq!(paid.phase,SafariPhase::Exploring);
            assert_eq!(paid.zone_id,zone.id);
            assert_eq!(paid.return_to,zone.return_to);
            assert_eq!((paid.balls_remaining,paid.steps_remaining),(safari::BALL_BUDGET,safari::STEP_BUDGET));
            assert_eq!(c.shell.shell.session().state().money,1500-safari::ADMISSION_FEE);
            assert_eq!(arrival.overworld.map_name,zone.entry.map_name);
            assert_eq!(arrival.overworld.tile,zone.entry.tile);
            let mut authorized=c.shell.shell.session().state().clone();
            // This is an isolated local checkpoint in an actually admitted
            // expedition, not a claim to have played from the gate to Pine.
            let local=data.overworld_session_for_traversal_with_state(name,TilePosition::new(land.0,land.1),authorized.frame_counter,MovementMode::Normal.traversal_state(),Some(&authorized))?;
            data.commit_overworld_snapshot(&mut authorized,&local,SpawnMemoryUpdate::Preserve);
            data.validate_saved_safari_references(&authorized)?;
            assert_eq!(safari::session(&authorized).unwrap(),Some(paid));
            authorized
        } else {
            let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),name,land,false,false,false,&[]);
            controller.shell.shell.session().state().clone()
        };
        state.time.update_server_datetime(cold,12,0,0);
        state.badges.johto[data.field_moves.surf.badge.index]=true;
        let from=TilePosition::new(from.0,from.1);
        let hole=TilePosition::new(hole.0,hole.1);
        let start=if name=="MnBoundarySafariC00R00" {TilePosition::new(22,20)} else {from};
        let mut world=data.overworld_session_for_traversal_with_state(name,start,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
        if name=="MnBoundarySafariC00R00" {
            let route=[(22,20),(21,20),(20,20),(19,20),(18,20),(18,21),(18,22)]
                .map(|(x,y)|TilePosition::new(x,y));
            for pair in route.windows(2) {
                let direction=[Direction::Up,Direction::Down,Direction::Left,Direction::Right]
                    .into_iter().find(|&d|pair[0].moved(d)==pair[1]).unwrap();
                let step=world.step_and_check_warp_checked(direction,StepOptions {force_step_after_turn:true,..Default::default()})?;
                assert!(matches!(step.outcome,StepOutcome::Moved{from,to,..} if from==pair[0]&&to==pair[1]));
                assert!(step.warp.is_none());
            }
            assert_eq!(world.player.tile,from);
        }
        world.player.facing=[Direction::Up,Direction::Down,Direction::Left,Direction::Right].into_iter()
            .find(|&d|from.moved(d)==hole).unwrap();
        assert_eq!(world.map.seasonal_water,Phase::Frozen);
        assert_eq!(sample_collision(&world.map,&world.tileset,origin).unwrap().permission,permissions::WALL);
        assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
        // Reproduce the original valid saved walk on a new occupied ice tile.
        state.overworld=OverworldMemory::Active{map_name:name.into(),tile:origin,facing:Direction::Down,mode:MovementMode::Normal};
        data.restore_seasonal_ice_landing(&mut state)?;
        let (_,safe,_,mode)=state.overworld.snapshot_identity().expect("saved outdoor position");
        assert_ne!(safe,origin);
        assert!(origin.x.abs_diff(safe.x)+origin.y.abs_diff(safe.y)<=3);
        assert!(winter_water::ice_shack_origin(name,safe).is_none());
        data.overworld_session_for_traversal_with_state(name,safe,state.frame_counter,mode.traversal_state(),Some(&state))?;
        assert!(module.attributes.fishing_group.is_some());
    }
    Ok(())
}

/// The new middle Leech Lake hole must be reachable from real land around
/// the shack, and an actual saved walker can retreat even if the lake thaws.
#[test]
#[ignore = "requires exact Northstar winter-region controller pack"]
fn middle_leech_shack_cast_native_walk_continue_and_thaw_retreat() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self, Phase};
    use crystal_core::random::ReplayDivider;
    use crystal_core::systems::{map_context::SpawnMemoryUpdate, time::{GameDate, TimeState}};
    use crystal_core::world::{
        collision::{permissions, sample_collision, sample_raw_collision},
        fishing::{resolve_fishing_slot, resolve_group_token},
        map::{OverworldMapData, TilePosition},
        movement::{MovementMode, StepOptions, StepOutcome},
    };
    const MAP: &str = "MnLeechLake";
    const ROD: &str = "GOOD_ROD";
    // Exact raw hosted geometry: eleven walking steps from the nearest dry
    // west bank at (41,20), along the north face of the new shack at (46,18).
    let route = [(41,20),(41,19),(41,18),(41,17),(42,17),(43,17),
        (44,17),(45,17),(46,17),(47,17),(48,17),(48,16)].map(|(x,y)|TilePosition::new(x,y));
    let (land, cast_at, hole, shack) = (route[0], route[11], TilePosition::new(47,16), TilePosition::new(46,18));
    let path = PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("pack")).canonicalize()?;
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, read_loaded_verified_compiled_game_pack(path)?)?;
    let data = runtime.data();
    let module = &data.maps[MAP];
    let model = OverworldMapData::from_attributes(MAP,&module.attributes,module.blocks.clone());
    let tileset = data.tileset_collision(&module.attributes.tileset_name)?;
    let raw = |p| sample_raw_collision(&model,&tileset,p).expect("real lake tile").permission;
    assert_eq!(raw(land), permissions::FLOOR);
    assert!(winter_water::interior_ice_holes(MAP).contains(&(hole.x,hole.y)));
    assert!(winter_water::ice_shack_origins(MAP).contains(&(shack.x,shack.y)));
    for &tile in &route[1..] {
        assert_eq!(raw(tile),permissions::WATER);
        assert!(!winter_water::ice_hole(MAP,tile,model.width*2,model.height*2));
        assert!(winter_water::ice_shack_origin(MAP,tile).is_none());
        assert!(!module.events.warps.iter().any(|e|(e.x as i16,e.y as i16)==(tile.x,tile.y)));
        assert!(!module.events.coord_events.iter().any(|e|(e.x as i16,e.y as i16)==(tile.x,tile.y)));
    }
    let mut time = TimeState::default();
    let cold = (1..=28).find_map(|day| {
        let date = GameDate::new(2026,1,day);
        time.update_server_datetime(date,12,0,0);
        winter_water::snow_cover(&time).then_some(date)
    }).expect("actual cold RTC");
    let warm = GameDate::new(2026,7,1);
    time.update_server_datetime(warm,12,0,0);
    assert!(!winter_water::snow_cover(&time));
    let (_,_,controller) = fixture_with_items_on_runtime((root.clone(),runtime.clone()),MAP,(land.x,land.y),false,false,false,&[(ROD,1)]);
    let mut state = controller.shell.shell.session().state().clone();
    state.time.update_server_datetime(cold,12,0,0);
    state.badges.johto[data.field_moves.surf.badge.index] = true;
    let mut world = data.overworld_session_for_traversal_with_state(MAP,land,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
    let direction = |from:TilePosition,to:TilePosition| [Direction::Up,Direction::Down,Direction::Left,Direction::Right]
        .into_iter().find(|&d|from.moved(d)==to).expect("native adjacent route");
    for pair in route.windows(2) {
        let step = world.step_and_check_warp_checked(direction(pair[0],pair[1]),StepOptions {force_step_after_turn:true,..Default::default()})?;
        assert!(matches!(step.outcome, StepOutcome::Moved{from,to,..} if from==pair[0]&&to==pair[1]));
        assert!(step.warp.is_none());
        data.sync_seasonal_water(&state,&mut world)?;
        assert_eq!(world.player.mode,MovementMode::Normal);
        assert_eq!(world.map.seasonal_water,Phase::Frozen);
    }
    world.player.facing=Direction::Left;
    assert_eq!(world.player.tile,cast_at);
    assert_eq!(data.checked_fishing_water_target(&state,&world)?,hole);
    assert_eq!(sample_collision(&world.map,&world.tileset,shack).unwrap().permission,permissions::WALL);
    data.commit_overworld_snapshot(&mut state,&world,SpawnMemoryUpdate::Preserve);
    let nonce=SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let save=crate::bevy_shell::tests::authored_route_fixture::reached_save_path(&format!("middle-leech-shack-{nonce}.crystalsave"));
    runtime.save_game(&save,state)?;
    let bytes=std::fs::read(&save)?;
    for date in [cold,warm] {
        let mut saved=runtime.load_save(&save)?;
        saved.time.update_server_datetime(date,12,0,0);
        let mut continued=runtime.resume_overworld_session(&root,saved)?;
        let (state,world)=continued.state_and_overworld_mut();
        assert_eq!(world.player.tile,cast_at,"no compatibility teleport from a valid cast tile");
        assert_eq!(world.player.mode,MovementMode::Normal);
        assert_eq!(world.map.seasonal_water,Phase::Frozen,"defer thaw beneath the walker");
        assert_eq!(sample_collision(&world.map,&world.tileset,shack).unwrap().permission,permissions::WALL);
        assert_eq!(data.checked_fishing_water_target(state,world)?,hole);
        // Real native Good Rod bite using the selected runtime group. Use a
        // disposable clone so the native battle does not replace the escape test.
        let mut fishing=state.clone();
        fishing.random_state=Default::default();
        let group=resolve_group_token(data.map_fishing_group(MAP)?,Some(&fishing),Some(&data.fishing)).expect("native Leech group");
        let roll=200u8;
        let expected=resolve_fishing_slot(&data.fishing,&group,ROD,fishing.time.time_of_day,roll)?;
        let mut samples=[19;512];samples[..4].copy_from_slice(&[0,0,0,roll.wrapping_neg()]);
        let bite=data.cast_fishing_rod_in_session_with_divider(&mut fishing,world,ROD,&mut ReplayDivider::new(samples))?;
        assert_eq!(bite.checked_water_target,hole);
        assert_eq!(bite.bite,Some(true));
        assert_eq!(bite.session.outcome.group.as_deref(),Some(group.as_str()));
        assert_eq!(bite.wild_battle.as_ref().map(|b|b.enemy_pokemon.species.id.as_str()),Some(expected.species.as_str()));
        // Walk out via the same actual route, never entering the hole or shack.
        for pair in route.windows(2).rev() {
            let step=world.step_and_check_warp_checked(direction(pair[1],pair[0]),StepOptions {force_step_after_turn:true,..Default::default()})?;
            assert!(matches!(step.outcome,StepOutcome::Moved{from,to,..} if from==pair[1]&&to==pair[0]));
            assert!(step.warp.is_none());
            data.sync_seasonal_water(state,world)?;
            assert_eq!(world.player.mode,MovementMode::Normal);
            let phase=if pair[0]==land && date==warm {Phase::Open}else{Phase::Frozen};
            assert_eq!(world.map.seasonal_water,phase,"phase switches only on the dry bank");
        }
        assert_eq!(world.player.tile,land);
        assert_eq!(sample_collision(&world.map,&world.tileset,shack).unwrap().permission,
            if date==warm {permissions::WATER}else{permissions::WALL});
        assert_eq!(std::fs::read(&save)?,bytes,"disposable original save is immutable");
    }
    crate::bevy_shell::tests::authored_route_fixture::cleanup_reached_save(&save);
    Ok(())
}

/// Route10's one open south-edge component is the actual Superior shore,
/// not a landlocked lake. All 509 native water cells stay open, old erroneous
/// walking saves recover to native banks, and FAY remains an inland angler.
#[test]
#[ignore="requires exact Northstar winter-region controller pack"]
fn iron_descent_native_superior_stays_open_and_fay_moves_inland() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::state::OverworldMemory;
    use crystal_core::random::ReplayDivider;
    use crystal_core::world::fishing::{FISHING_RODS,resolve_fishing_slot};
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{collision::{permissions,sample_raw_collision,sample_collision},map::{OverworldMapData,TilePosition},movement::MovementMode};
    let (root,runtime)=super::super::badge_trails::load();let data=runtime.data();
    let mut time=TimeState::default();let warm=GameDate::new(2026,7,1);
    let cold=(1..=28).find_map(|day|{let date=GameDate::new(2026,1,day);time.update_server_datetime(date,12,0,0);winter_water::snow_cover(&time).then_some(date)}).expect("actual snowfall");
    let fay="MN_ICE_FISHER_R10C01R00_FAY";
    for (name,fish_group,bank_pos,water_pos,deep,expected) in [
        ("MnR10C00R00","FISHGROUP_MN_ECO_MNR10C00R00",(42,33),(42,34),(52,38),189),
        ("MnR10C01R00","FISHGROUP_MN_ECO_MNR10C01R00",(9,29),(9,30),(30,38),320),
    ] {
        let m=&data.maps[name];let model=OverworldMapData::from_attributes(name,&m.attributes,m.blocks.clone());
        let tiles=data.tileset_collision(&m.attributes.tileset_name)?;let(w,h)=(model.width*2,model.height*2);
        let raw=|p|sample_raw_collision(&model,&tiles,p).expect("native Superior cell").permission;
        let pos=|(x,y)|TilePosition::new(x,y);let land=pos(bank_pos);let water=pos(water_pos);let deep=pos(deep);
        assert!(!winter_water::seasonal_water_map(name));assert!(winter_water::superior_descent(name));
        assert!(winter_water::interior_ice_holes(name).is_empty()&&winter_water::ice_shack_origins(name).is_empty());
        assert!(!m.objects.iter().any(|o|o.script==fay));assert_eq!(raw(land),permissions::FLOOR);assert_eq!(raw(water),permissions::WATER);assert_eq!(raw(deep),permissions::WATER);
        assert_eq!(data.map_fishing_group(name)?,Some(fish_group));
        let mut count=0;
        for y in 0..h as i16 {for x in 0..w as i16 {
            let p=pos((x,y));let role=raw(p);
            if role==permissions::WATER{count+=1;}
            assert!(!winter_water::seasonal_raw_at(name,p,role));assert!(!winter_water::ice_hole(name,p,w,h));
            for phase in [Phase::Native,Phase::Open,Phase::Frozen,Phase::FrozenLocked] {assert_eq!(winter_water::effective_permission(name,phase,p,w,h,role),role);}
        }}
        assert_eq!(count,expected);
        let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),name,bank_pos,false,false,false,&[("OLD_ROD",1),("GOOD_ROD",1),("SUPER_ROD",1)]);
        let mut state=controller.shell.shell.session().state().clone();
        for date in [warm,cold] {
            state.time.update_server_datetime(date,12,0,0);
            state.badges.johto[data.field_moves.surf.badge.index]=true;
            let mut world=data.overworld_session_for_traversal_with_state(name,land,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
            assert_eq!(world.map.seasonal_water,Phase::Native);world.player.facing=Direction::Down;
            assert_eq!(data.checked_fishing_water_target(&state,&world)?,water);
            // The native same-position cast must actually bite and choose the
            // same regional group/clock/rod slot the Guide advertises.
            for hour in [7,12,22] { for &rod in FISHING_RODS {
                let mut fishing=state.clone();
                fishing.time.update_server_datetime(date,hour,0,0);
                fishing.random_state=Default::default();
                let roll=200u8;
                let expected=resolve_fishing_slot(&data.fishing,fish_group,rod,fishing.time.time_of_day,roll)?;
                assert_eq!(data.field_fishing_rod(&fishing,rod)?,rod);
                let mut samples=[19;512];samples[..4].copy_from_slice(&[0,0,0,roll.wrapping_neg()]);
                let cast=data.cast_fishing_rod_in_session_with_divider(&mut fishing,&world,rod,&mut ReplayDivider::new(samples))?;
                assert_eq!(cast.checked_water_target,water);
                assert_eq!(cast.bite,Some(true));
                assert_eq!(cast.session.outcome.group.as_deref(),Some(fish_group));
                assert_eq!(cast.session.outcome.encounter.as_ref().map(|m|m.species.as_str()),Some(expected.species.as_str()));
                assert_eq!(cast.wild_battle.as_ref().map(|b|b.enemy_pokemon.species.id.as_str()),Some(expected.species.as_str()));
            }}
            assert_eq!(sample_collision(&world.map,&world.tileset,water).unwrap().permission,permissions::WATER);
            // Native surfing remains legal, even in settled snow.
            data.overworld_session_for_traversal_with_state(name,water,state.frame_counter,MovementMode::Surf.traversal_state(),Some(&state))?;
            state.overworld=OverworldMemory::Active{map_name:name.into(),tile:deep,facing:Direction::Down,mode:MovementMode::Normal};
            data.restore_seasonal_ice_landing(&mut state)?;
            let (_,shore,_,mode)=state.overworld.snapshot_identity().expect("saved Superior shore");
            assert_ne!(shore,deep);assert_eq!(mode,MovementMode::Normal);
            assert!(matches!(raw(shore),permissions::FLOOR|permissions::TALL_GRASS));
            assert!(shore.x.abs_diff(deep.x)+shore.y.abs_diff(deep.y)<=13);
            data.overworld_session_for_traversal_with_state(name,shore,state.frame_counter,mode.traversal_state(),Some(&state))?;
            state.overworld=OverworldMemory::Active{map_name:name.into(),tile:deep,facing:Direction::Down,mode:MovementMode::Surf};
            data.restore_seasonal_ice_landing(&mut state)?;
            assert_eq!(state.overworld.snapshot_identity().unwrap().1,deep);
            state.overworld=OverworldMemory::Active{map_name:name.into(),tile:land,facing:Direction::Down,mode:MovementMode::Normal};
            data.restore_seasonal_ice_landing(&mut state)?;
            assert_eq!(state.overworld.snapshot_identity().unwrap().1,land);
        }
    }
    let name="MnR11C00R01";let m=&data.maps[name];let model=OverworldMapData::from_attributes(name,&m.attributes,m.blocks.clone());let tiles=data.tileset_collision(&m.attributes.tileset_name)?;
    let actor=TilePosition::new(7,18);let hole=TilePosition::new(8,18);let fishing=TilePosition::new(9,18);
    assert!(m.objects.iter().any(|o|o.script==fay&&(o.x,o.y)==(7,18)));
    assert_eq!(data.maps.values().flat_map(|m|m.objects.iter()).filter(|o|o.script==fay).count(),1);
    assert!(m.objects.iter().any(|o|o.script=="MN_ICE_FISHER_R11_BASALT_IVAR"&&(o.x,o.y)==(10,36)));
    assert_eq!(data.trainers.get(fay).expect("stable Fay trainer").party.iter().map(|p|(p.species.as_str(),p.level)).collect::<Vec<_>>(),vec![("SCUTLET",38),("BARBELISK",40)]);
    for p in [actor,hole,fishing] {assert_eq!(sample_raw_collision(&model,&tiles,p).unwrap().permission,permissions::WATER);}
    assert!(winter_water::ice_hole(name,hole,model.width*2,model.height*2));
    let (_,_,controller)=fixture_with_items_on_runtime((root.clone(),runtime.clone()),name,(5,17),false,false,false,&[]);let mut state=controller.shell.shell.session().state().clone();
    state.badges.johto[data.field_moves.surf.badge.index]=true;
    for (date,phase) in [(warm,Phase::Open),(cold,Phase::Frozen)] {
        state.time.update_server_datetime(date,12,0,0);
        let world=data.overworld_session_for_traversal_with_state(name,TilePosition::new(5,17),state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;
        assert_eq!(world.map.seasonal_water,phase);let event=world.objects.iter().find(|o|o.script==fay).expect("Fay actual native object");
        assert_eq!(world.is_object_visible(event),phase==Phase::Frozen);
        if phase==Phase::Frozen {
            let mut on_ice=data.overworld_session_for_traversal_with_state(name,fishing,state.frame_counter,MovementMode::Normal.traversal_state(),Some(&state))?;on_ice.player.facing=Direction::Left;
            assert_eq!(data.checked_fishing_water_target(&state,&on_ice)?,hole);
        }
    }
    Ok(())
}

/// Actual source cells, not map-wide cold tint: three tiny North Shore
/// kettle ponds separated from every waterfall and the open Superior coast.
#[test]
#[ignore="requires exact Northstar winter-region controller pack"]
fn north_shore_native_ponds_keep_superior_open() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{OverworldMapData,TilePosition}};
    let path=PathBuf::from(std::env::var_os("CRYSTAL_WINTER_REGION_CONTROLLER_PACK").expect("pack"));
    let root=AssetRoot::new(path.parent().expect("pack parent"));
    let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(path)?)?;
    let data=runtime.data();
    for (name,expected,holes,angler) in [
        ("MnR11C00R01",80,4,"MN_ICE_FISHER_R11_BASALT_IVAR"),
        ("MnR11C00R02",48,2,"MN_ICE_FISHER_R11_SPLIT_SAGE"),
    ] {
        let module=&data.maps[name];
        let model=OverworldMapData::from_attributes(name,&module.attributes,module.blocks.clone());
        let bank=data.tileset_collision(&module.attributes.tileset_name)?;
        let (w,h)=(model.width*2,model.height*2);
        let mut counts=[0,0,0];
        for y in 0..h as i16 { for x in 0..w as i16 {
            let p=TilePosition::new(x,y);
            let raw=sample_raw_collision(&model,&bank,p).unwrap().permission;
            assert_eq!(winter_water::effective_permission(name,Phase::Open,p,w,h,raw),raw);
            let cold=winter_water::effective_permission(name,Phase::Frozen,p,w,h,raw);
            if raw==permissions::WATER && winter_water::standing_basin(name,p) {
                counts[0]+=1;
                if winter_water::ice_hole(name,p,w,h){assert_eq!(cold,permissions::WATER);counts[1]+=1;}
                else {assert_eq!(cold,permissions::FLOOR);}
            } else {assert_eq!(cold,raw);if raw==permissions::WATER {counts[2]+=1;}}
        }}
        assert_eq!(counts[0],expected);assert_eq!(counts[1],holes);assert!(counts[2]>300);
        assert!(module.objects.iter().any(|o|o.object_identifier.as_deref()==Some(angler)));
    }
    Ok(())
}

/// Each registered local bite is credited by the real fishing transaction
/// in both seasons. No capture or prize flags are injected by the cast.
#[test]
#[ignore = "requires current Northstar native pack; actual seasonal Mille Lacs derby fishing"]
fn mille_lacs_derby_credits_real_open_water_and_frozen_bank_hole_bites() -> anyhow::Result<()> {
    use crystal_core::northstar::winter_water::{self,Phase};
    use crystal_core::random::ReplayDivider;
    use crystal_core::state::GameState;
    use crystal_core::systems::map_context::SpawnMemoryUpdate;
    use crystal_core::systems::time::{GameDate,TimeState};
    use crystal_core::world::{fishing::{ROD_GOOD,ROD_SUPER},map::TilePosition,movement::MovementMode};
    let (_,runtime)=super::super::badge_trails::load();
    let data=runtime.data();
    const MAP:&str="MnMilleLacs";
    const DERBY:&str="EVENT_MN_LAKE_DERBY";
    const KEY:&str="EVENT_MN_LAKE_KEYPOUT";
    const CRAPPIE:&str="EVENT_MN_LAKE_CRAPPELLER";
    const NIGHT:&str="EVENT_MN_LAKE_LATCHUSK";
    const RESTORED:&str="EVENT_MN_SURVEY_RESTORED";
    const PRIZE:&str="EVENT_MN_LAKE_PRIZE";
    const RIBBON:&str="EVENT_MN_LAKE_RIBBON";
    let source=&data.maps[MAP];
    assert!(source.objects.iter().any(|o|o.script=="MnLakeJudge"&&(o.x,o.y)==(21,22)));
    let lines=|label:&str|source.scripts[label].as_array().unwrap().iter()
        .filter_map(|v|v["args"][0].as_str()).map(|v|v.trim_matches('"')).collect::<Vec<_>>().join(" ");
    let night=lines("MnLakeNightText");
    for cue in ["crew is safe","LATCHUSK","night","SUPER ROD","marked ice holes","No catch needed",
        "ROUTE 6 house by the east-bank pier","KING'S ROCK"] {
        assert!(night.contains(cue),"actual judge missing {cue}: {night}");
    }
    // Confirm the named physical house and free, native Super Rod grant,
    // rather than sending the derby player to a late unrelated tackle shop.
    let house=&data.maps["MnPineCountryFishingGuruHouse"];
    let constant=house.attributes.map_constant.as_deref().expect("actual fishing guru map");
    let mut doors=data.maps.values()
        .filter(|m|m.id.starts_with("MnR06"))
        .flat_map(|m|m.events.warps.iter().filter(|w|w.target_map_constant==constant)
            .map(move |w|(m.id.as_str(),w.x,w.y)))
        .collect::<Vec<_>>();
    doors.sort_unstable();
    assert_eq!(doors,[("MnR06C00R00",37,39),("MnR06C00R00",37,40)]);
    assert!(house.objects.iter().any(|o|o.script=="MnPineCountryFishingGuruHouseGuru"));
    assert!(house.scripts["MnPineCountryFishingGuruHouseGuru"].as_array().unwrap().iter()
        .any(|op|op["command"]=="verbosegiveitem" && op["args"]==serde_json::json!(["SUPER_ROD","1"])));
    let kid=lines("MnN2OptionalMilleKidText");
    assert!(kid.contains("marked holes")&&kid.contains("DOT counts bites")&&!kid.contains("cut ice holes"));
    for (label,item,receipt) in [("MnLakeAward","FOCUS_BAND",PRIZE),("MnLakeNightPrize","KINGS_ROCK",RIBBON)] {
        let rows=source.scripts[label].as_array().expect("actual judge prize");
        let at=rows.iter().position(|v|v["command"]=="giveitem"&&v["args"][0]==item).expect("native prize item");
        assert!(rows[at+1..].iter().any(|v|v["command"]=="setevent"&&v["args"][0]==receipt));
    }
    let bank=TilePosition::new(16,29);
    let target=TilePosition::new(17,29);
    assert!(winter_water::ice_hole(MAP,target,source.attributes.width*2,source.attributes.height*2));
    let warm=GameDate::new(2026,7,1);
    let mut time=TimeState::default();
    let snow=(1..=28).find_map(|day| {
        let date=GameDate::new(2026,1,day);
        time.update_server_datetime(date,12,0,0);
        let day_snow=winter_water::snow_cover(&time);
        time.update_server_datetime(date,22,0,0);
        (day_snow&&winter_water::snow_cover(&time)).then_some(date)
    }).expect("real snow weather lasting through day and night");
    for (date,phase) in [(warm,Phase::Open),(snow,Phase::Frozen)] {
        for (rod,hour,roll,species,registered,restored,credit) in [
            (ROD_GOOD,12,0u8,"KEYPOUT",false,false,None),
            (ROD_GOOD,12,0u8,"KEYPOUT",true,false,Some(KEY)),
            (ROD_SUPER,12,200u8,"CRAPPELLER",true,false,Some(CRAPPIE)),
            (ROD_SUPER,22,128u8,"LATCHUSK",true,false,None),
            (ROD_SUPER,22,128u8,"LATCHUSK",true,true,Some(NIGHT)),
        ] {
            let mut state=GameState::reset_wram_for_new_game();
            state.storage.party.pokemon[0]=Some(data.create_pokemon("GILLPUP",20,Default::default())?);
            state.sync_party_from_storage();
            state.time.update_server_datetime(date,hour,0,0);
            state.badges.johto[data.field_moves.surf.badge.index]=true;
            state.flags.set_event_flag(DERBY,registered)?;
            state.flags.set_event_flag(RESTORED,restored)?;
            let mut session=data.overworld_session_for_traversal_with_state(MAP,bank,state.frame_counter,
                MovementMode::Normal.traversal_state(),Some(&state))?;
            session.player.facing=Direction::Right;
            assert_eq!(session.map.seasonal_water,phase);
            data.commit_overworld_snapshot(&mut state,&session,SpawnMemoryUpdate::Preserve);
            state.random_state=Default::default();
            let mut samples=[19;512];samples[..4].copy_from_slice(&[0,0,0,roll.wrapping_neg()]);
            let cast=data.cast_fishing_rod_in_session_with_divider(&mut state,&session,rod,&mut ReplayDivider::new(samples))?;
            assert_eq!(cast.checked_water_target,target);
            assert_eq!(cast.bite,Some(true));
            assert_eq!(cast.wild_battle.as_ref().map(|b|b.enemy_pokemon.species.id.as_str()),Some(species));
            for f in [KEY,CRAPPIE,NIGHT,PRIZE,RIBBON] {
                assert_eq!(state.flags.is_event_flag_set(f)?,credit==Some(f),"{phase:?} {species} {f}");
            }
        }
    }
    Ok(())
}
