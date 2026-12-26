//! Local placement/party are fixtures; conversations, errands and care use input.
#[path = "capitol_river_chart.rs"]
mod capitol_river_chart;
#[path = "duluth_visits.rs"]
mod duluth_visits;
#[path = "food_neighbors.rs"]
mod food_neighbors;
#[path = "glacier_line_controller.rs"]
mod glacier_line;
#[path = "mill_clinic.rs"]
mod mill_clinic;
#[path = "mill_inn_rest.rs"]
mod mill_inn_rest;
#[path = "interior_regional_flavor.rs"]
mod regional_flavor;
#[path = "shore_bakery.rs"]
mod shore_bakery;
#[path = "st_paul_public_rooms.rs"]
mod st_paul_public_rooms;
#[path = "store_elevator.rs"]
mod store_elevator;
#[path = "store_landings.rs"]
mod store_landings;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;

use crystal_assets::{AssetRoot, MapModule, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};

type Point = (i16, i16);

pub(super) fn load() -> (AssetRoot, CrystalRuntime, Value) {
    let path =
        PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("published interiors"));
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path).expect("verified interior pack"),
    )
    .expect("runtime");
    let source = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../planning/minnesota/interior-life/stories.json"),
    )
    .expect("room contract");
    (
        root,
        runtime,
        serde_json::from_str(&source).expect("authored rooms"),
    )
}

pub(super) fn fixture(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    map: &str,
    at: Point,
) -> VisibleShellController {
    assert_eq!(
        collision(runtime, &runtime.data().maps[map], at),
        Some("FLOOR"),
        "explicit interior fixture must start on native floor in {map}"
    );
    fixture_at_tile(root, runtime, map, at)
}

// A stationary render may start on a warp itself. Movement fixtures
// continue to require a clear floor square before sending any input.
pub(super) fn fixture_at_tile(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    map: &str,
    at: Point,
) -> VisibleShellController {
    let mut c = VisibleShellController {
        shell: initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime.title_new_game_spawn_identifier().expect("HOME"),
                map_name: map.into(),
                tile_x: at.0,
                tile_y: at.1,
            },
            BevyShellConfig {
                smoke_player_name: Some("CHRIS".into()),
                ..Default::default()
            },
        )
        .expect("explicit room fixture"),
    };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    c.set_runtime_journal_enabled(false);
    c
}

fn press(c: &mut VisibleShellController, button: GameButton) {
    c.press(button).expect("production interior input");
    c.wait_frames(16).expect("settle visible input");
}

fn at(c: &mut VisibleShellController) -> Point {
    let s = c.snapshot().expect("room position");
    (s.overworld.tile.x, s.overworld.tile.y)
}

fn face(from: Point, to: Point) -> GameButton {
    match (to.0 - from.0, to.1 - from.1) {
        (1, 0) => GameButton::Right,
        (-1, 0) => GameButton::Left,
        (0, 1) => GameButton::Down,
        (0, -1) => GameButton::Up,
        other => panic!("nonadjacent conversation {other:?}"),
    }
}

pub(super) fn talk(c: &mut VisibleShellController, actor: Point) -> String {
    let start = at(c);
    press(c, face(start, actor));
    assert_eq!(at(c), start, "resident body blocks the facing input");
    press(c, GameButton::A);
    assert!(
        c.snapshot()
            .expect("opened conversation")
            .ui
            .text_window_open
    );
    press(c, GameButton::Right);
    assert_eq!(at(c), start, "dialogue owns movement");
    let mut pages = String::new();
    for _ in 0..200 {
        let s = c.snapshot().expect("visible dialogue page");
        if let Some(t) = s.ui.text {
            pages.push_str(&t.label);
            pages.push_str(&t.asm_text.unwrap_or_default());
            pages.push('\n');
        }
        if !s.ui.text_window_open
            && !c.has_pending_script_work()
            && c.shell.field_notice.is_none()
            && c.shell.pc_notice.is_none()
            && c.shell.special_boundary.is_none()
            && c.shell.battle_messages.is_empty()
        {
            c.wait_frames(16).expect("release closing A");
            return pages;
        }
        press(c, GameButton::A);
    }
    panic!("conversation did not release input: {pages}");
}

pub(super) fn collision<'a>(r: &'a CrystalRuntime, m: &MapModule, p: Point) -> Option<&'a str> {
    let (x, y) = (u16::try_from(p.0).ok()?, u16::try_from(p.1).ok()?);
    if x >= m.attributes.width * 2 || y >= m.attributes.height * 2 {
        return None;
    }
    let b = m.blocks[usize::from(y / 2) * usize::from(m.attributes.width) + usize::from(x / 2)];
    Some(
        r.data().tilesets[&m.attributes.tileset_name].collision[&format!("{b:02x}")]
            [usize::from(y % 2 * 2 + x % 2)]
        .as_str(),
    )
}

pub(super) fn walk(c: &mut VisibleShellController, r: &CrystalRuntime, target: Point) {
    walk_with_encounters(c, r, target, |c| {
        panic!(
            "unexpected interior battle: {:?}",
            c.snapshot().expect("battle").battle
        );
    });
}

pub(super) fn walk_with_encounters(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    target: Point,
    mut encounter: impl FnMut(&mut VisibleShellController),
) {
    if c.snapshot().expect("walk input owner").battle.is_some() {
        encounter(c);
    }
    let snapshot = c.snapshot().expect("walk origin");
    let name = snapshot.overworld.map_name;
    let m = &r.data().maps[&name];
    let start = at(c);
    // The coach and gardener leave their authored tiles while the controller
    // walks between doors. Route around the actual assigned errand lanes.
    let mut occupied: BTreeSet<_> = m.objects.iter().map(|o| (o.x as i16, o.y as i16)).collect();
    if name == "MnMankato" {
        for actor in &c.shell.shell.session().overworld().objects {
            let (x, y) = (actor.x as i16, actor.y as i16);
            match actor.script.as_str() {
                "MN_MK_GARDENER" => {
                    occupied.extend((0..actor.move_range_y as i16).map(|step| (x, y + step)));
                }
                "MN_MK_COACH" => {
                    occupied.extend((0..actor.move_range_x as i16).map(|step| (x + step, y)));
                }
                _ => {}
            }
        }
    }
    let mut prev = BTreeMap::new();
    let mut seen = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        if p == target {
            break;
        }
        for q in [
            (p.0 - 1, p.1),
            (p.0 + 1, p.1),
            (p.0, p.1 - 1),
            (p.0, p.1 + 1),
        ] {
            if seen.contains(&q) || occupied.contains(&q) {
                continue;
            }
            let Some(k) = collision(r, m, q) else {
                continue;
            };
            if !matches!(
                k,
                "FLOOR"
                    | "DOOR"
                    | "LADDER"
                    | "STAIRCASE"
                    | "WARP_CARPET_DOWN"
                    | "BRIDGE_NS_DECK"
                    | "BRIDGE_EW_DECK"
            ) {
                continue;
            }
            if q != target && matches!(k, "DOOR" | "LADDER" | "STAIRCASE" | "WARP_CARPET_DOWN") {
                continue;
            }
            seen.insert(q);
            prev.insert(q, p);
            queue.push_back(q);
        }
    }
    assert!(
        seen.contains(&target),
        "{name}: no path {start:?} to {target:?}"
    );
    let mut route = vec![];
    let mut cursor = target;
    while cursor != start {
        let previous = prev[&cursor];
        route.push((previous, cursor));
        cursor = previous;
    }
    let last_button = route.first().map(|(from, to)| face(*from, *to));
    for (from, to) in route.into_iter().rev() {
        for _ in 0..8 {
            press(c, face(from, to));
            if c.snapshot()
                .expect("native walking encounter")
                .battle
                .is_some()
            {
                encounter(c);
            }
            if c.snapshot().expect("walking map").overworld.map_name != name {
                return;
            }
            if at(c) == to {
                break;
            }
        }
        let snapshot = c.snapshot().expect("native walking state");
        assert_eq!(
            at(c),
            to,
            "{name} native step; text {:?}; phase {:?}",
            snapshot.ui.text,
            snapshot.phase
        );
    }
    // A native exit carpet owns the following outward step, not merely the
    // approach onto its painted tile. Keep that final step on the same input path.
    let outward = match collision(r, m, target) {
        Some("WARP_CARPET_DOWN") => Some(GameButton::Down),
        Some("DOOR") => Some(GameButton::Up),
        Some("LADDER" | "STAIRCASE") => last_button,
        _ => None,
    };
    if let Some(button) = outward {
        for _ in 0..4 {
            press(c, button);
            if c.snapshot().expect("outward warp").overworld.map_name != name {
                return;
            }
        }
    }
}

pub(super) fn target_name(r: &CrystalRuntime, name: &str) -> String {
    if r.data().maps.contains_key(name) {
        return name.into();
    }
    r.data()
        .runtime_map_metadata
        .get(name)
        .expect("native warp destination")
        .name
        .clone()
}

pub(super) fn travel(c: &mut VisibleShellController, r: &CrystalRuntime, target: &str) {
    let start = c.snapshot().expect("journey origin").overworld.map_name;
    let mut prev = BTreeMap::new();
    let mut seen = BTreeSet::from([start.clone()]);
    let mut queue = VecDeque::from([start.clone()]);
    while let Some(name) = queue.pop_front() {
        if name == target {
            break;
        }
        let m = &r.data().maps[&name];
        for w in &m.events.warps {
            let destination = target_name(r, &w.target_map);
            if seen.contains(&destination)
                || !matches!(
                    collision(r, m, (w.x as i16, w.y as i16)),
                    Some("DOOR" | "LADDER" | "STAIRCASE" | "WARP_CARPET_DOWN")
                )
            {
                continue;
            }
            seen.insert(destination.clone());
            prev.insert(
                destination.clone(),
                (name.clone(), (w.x as i16, w.y as i16)),
            );
            queue.push_back(destination);
        }
    }
    assert!(
        seen.contains(target),
        "no building journey {start} to {target}"
    );
    let mut route = vec![];
    let mut cursor = target.to_owned();
    while cursor != start {
        let (name, tile) = &prev[&cursor];
        route.push((cursor.clone(), *tile));
        cursor = name.clone();
    }
    for (name, tile) in route.into_iter().rev() {
        walk(c, r, tile);
        assert_eq!(
            c.snapshot()
                .expect("reciprocal room warp")
                .overworld
                .map_name,
            name
        );
    }
}

pub(super) fn resident(r: &CrystalRuntime, name: &str, script: &str) -> Point {
    let o = r.data().maps[name]
        .objects
        .iter()
        .find(|o| o.script == script)
        .expect("authored resident");
    (o.x as i16, o.y as i16)
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK"]
fn interior_life_all_new_residents_talk_without_blocking_room_returns() {
    let (root, r, plan) = load();
    let relocated: Value = std::env::var_os("CRYSTAL_INTERIOR_ACTOR_RELOCATIONS")
        .map(|path| {
            serde_json::from_str(
                &std::fs::read_to_string(path).expect("explicit resident relocation source"),
            )
            .expect("resident relocation contract")
        })
        .unwrap_or(Value::Null);
    let mut count = 0;
    for room in plan["rooms"].as_array().expect("rooms") {
        let name = room["map"].as_str().expect("room name");
        for conversation in room["conversations"].as_array().into_iter().flatten() {
            let Some(a) = conversation.get("actor") else {
                continue;
            };
            let mut pos = (
                a["approach"][0].as_i64().expect("x") as i16,
                a["approach"][1].as_i64().expect("y") as i16,
            );
            if let Some(move_) = relocated["actor_relocations"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|move_| move_["map"] == name && move_["script"] == conversation["script"])
            {
                assert_eq!(
                    move_["before"], a["tile"],
                    "preserved original actor source"
                );
                pos = (
                    move_["approach"][0].as_i64().expect("relocated approach x") as i16,
                    move_["approach"][1].as_i64().expect("relocated approach y") as i16,
                );
                let actual = resident(&r, name, conversation["script"].as_str().expect("resident"));
                assert_eq!(
                    (
                        move_["tile"][0].as_i64().expect("resident x") as i16,
                        move_["tile"][1].as_i64().expect("resident y") as i16
                    ),
                    actual,
                    "actual native resident relocation"
                );
            }
            let mut c = fixture(&root, &r, name, pos);
            let pages = talk(
                &mut c,
                resident(&r, name, conversation["script"].as_str().expect("script")),
            );
            assert!(!pages.is_empty(), "visible local story {name}");
            let exterior = r.data().maps[name]
                .events
                .warps
                .iter()
                .find(|w| {
                    w.target_map != name
                        && matches!(
                            collision(&r, &r.data().maps[name], (w.x as i16, w.y as i16)),
                            Some("DOOR" | "LADDER" | "STAIRCASE" | "WARP_CARPET_DOWN")
                        )
                })
                .expect("room exit");
            walk(&mut c, &r, (exterior.x as i16, exterior.y as i16));
            assert_eq!(
                c.snapshot().expect("room return").overworld.map_name,
                target_name(&r, &exterior.target_map)
            );
            count += 1;
        }
    }
    assert_eq!(count, 117, "every explicitly placed new resident");
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK"]
fn interior_life_full_gift_pocket_preserves_unclaimed_reward_after_continue() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, "MnDuluthHillGardenHouse", (8, 4));
    // Native inventory supports several stacks of the same item. One 99-stack
    // is not a full pocket; fill every physical slot in this explicit fixture.
    while c.shell.shell.session().state().bag.items.len()
        < crystal_core::models::bag::ITEM_POCKET_CAPACITY
    {
        c.shell
            .shell
            .add_bag_item("BERRY", 99)
            .expect("explicit full gift pocket");
    }
    let initial = c
        .shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items["BERRY"]);
    mark_runtime_snapshot_dirty(&mut c.shell);
    let pages = talk(&mut c, (8, 5));
    assert!(
        pages.to_lowercase().contains("full"),
        "visible bag-full feedback: {pages}"
    );
    let item = &r.data().items["BERRY"];
    assert_eq!(c.shell.shell.session().state().bag.quantity(item), initial);
    assert!(
        !c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_INTERIOR_WINDOWSILL_BERRY")
            .expect("gift completion")
    );
    let mut c = super::r10_gallery::continue_save(root.clone(), r.clone(), &mut c);
    talk(&mut c, (8, 5));
    assert!(
        !c.shell
            .shell
            .session()
            .state()
            .flags
            .is_event_flag_set("EVENT_MN_INTERIOR_WINDOWSILL_BERRY")
            .expect("gift still waits")
    );
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK"]
fn interior_life_weather_and_labor_errands_walk_reward_save_and_deny_repeats() {
    let (root, r, _) = load();
    for (reward_room, script, witnesses, item) in [
        (
            "MnDuluthWeatherStudy2F",
            "MN_DULUTH_X_WEATHERSTUDY_F2_HOST",
            [
                ("MnDuluthLookoutLodge2F", "MN_DULUTH_X_LOOKOUTLODGE_F2_HOST"),
                ("MnDuluthReadingHall2F", "MN_DULUTH_X_READINGHALL_F2_HOST"),
            ],
            "MINT_BERRY",
        ),
        (
            "MnDuluthUnionHall2F",
            "MN_DULUTH_X_UNIONHALL_F2_HOST",
            [
                ("MnDuluthUnionHall1F", "MN_DULUTH_X_UNIONHALL_F1_HOST"),
                ("MnDuluthOreWarehouse2F", "MN_DULUTH_X_OREWAREHOUSE_F2_HOST"),
            ],
            "ETHER",
        ),
    ] {
        let mut c = fixture(&root, &r, reward_room, (5, 6));
        let actor = resident(&r, reward_room, script);
        let initial = c
            .shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items[item]);
        talk(&mut c, actor);
        assert_eq!(
            c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items[item]),
            initial,
            "no early award"
        );
        for (room, witness) in witnesses {
            travel(&mut c, &r, room);
            let npc = resident(&r, room, witness);
            walk(&mut c, &r, (npc.0, npc.1 + 1));
            talk(&mut c, npc);
        }
        travel(&mut c, &r, reward_room);
        walk(&mut c, &r, (5, 6));
        talk(&mut c, actor);
        assert_eq!(
            c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items[item]),
            initial + 1,
            "real native item reward"
        );
        let mut c = super::r10_gallery::continue_save(root.clone(), r.clone(), &mut c);
        talk(&mut c, actor);
        assert_eq!(
            c.shell
                .shell
                .session()
                .state()
                .bag
                .quantity(&r.data().items[item]),
            initial + 1,
            "no repeat reward after Continue"
        );
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK"]
fn interior_life_dorothy_restores_hp_pp_and_status_for_free() {
    let (root, r, _) = load();
    let mut c = fixture(&root, &r, "MnBoundaryRootBeerCabin", (5, 4));
    let mut pokemon = r
        .data()
        .create_pokemon("CHIKORITA", 20, Dv::default())
        .expect("legal partner");
    pokemon.hp = 1;
    pokemon.status = Some("POISON".into());
    for m in &mut pokemon.moves {
        m.current_pp = 0;
    }
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(pokemon));
    state.sync_party_from_storage();
    state.money = 0;
    mark_runtime_snapshot_dirty(&mut c.shell);
    talk(&mut c, (5, 3));
    let s = c.snapshot().expect("rested partners");
    let p = &s.party.slots[0].pokemon;
    assert_eq!(p.hp, p.max_hp);
    assert!(p.status.is_none());
    assert!(p.moves.iter().all(|m| m.current_pp > 0));
    assert_eq!(c.shell.shell.session().state().money, 0);
    talk(&mut c, (5, 3)); // A second visit stays free and does not open a fee/menu.
    walk(&mut c, &r, (5, 7));
    assert_eq!(
        c.snapshot().expect("island return").overworld.map_name,
        "MnBoundarySafariC01R01"
    );
}

/// Walk to a sidewalk, a station lawn, a shop and a home. Each neighbor
/// must leave the player free to turn back and keep the same party and bag.
#[test]
#[ignore = "requires the Shores pack in CRYSTAL_INTERIOR_PACK"]
fn town_neighbors_answer_and_release_the_walk() {
    let (root, runtime, _) = load();
    for (map, start, stand, neighbor, word) in [
        ("MnStPaul", (5, 16), (8, 16), (9, 16), "NIBBIN"),
        ("MnDetroitLakes", (37, 10), (37, 7), (37, 6), "HOLLOWL"),
        ("MnMoorheadMart", (5, 3), (7, 3), (8, 3), "SUPER POTION"),
        ("MnMankatoRiverHouse", (6, 4), (7, 4), (8, 4), "SCUTLET"),
    ] {
        let mut c = fixture(&root, &runtime, map, start);
        let initial = c.snapshot().expect("arrival");
        // A pre-expansion save can put the player on today's talking tile.
        // Keep that position, with only the new arrival hidden for this visit.
        let mut previous = c.shell.shell.session().state().clone();
        let crystal_core::state::OverworldMemory::Active { tile, .. } = &mut previous.overworld
        else {
            panic!("expected active town");
        };
        *tile = crystal_core::world::map::TilePosition::new(neighbor.0, neighbor.1);
        let post = *tile;
        let memory = previous.map_object_overrides.entry(map.into()).or_default();
        memory.objects.retain(|id, _| !id.starts_with("MN_NEIGHBOR_"));
        let room = &runtime.data().maps[map];
        memory.object_structs.structs.retain(|slot| {
            !room.objects[usize::from(slot.map_object_index) - 1]
                .script
                .starts_with("MN_NEIGHBOR_")
        });
        let original = memory.clone();
        runtime.data().restore_town_neighbors(&mut previous);
        let restored = &previous.map_object_overrides[map];
        assert_eq!(previous.overworld.snapshot_identity().expect("town").1, post);
        assert_eq!(restored.object_structs, original.object_structs);
        assert_eq!(restored.objects, original.objects);
        assert!(room.objects.iter().any(|a| {
            (a.x as i16, a.y as i16) == neighbor
                && restored.hidden_object_identifiers.contains(&a.script)
        }));
        walk(&mut c, &runtime, stand);
        let pages = talk(&mut c, neighbor);
        assert!(pages.contains(word), "{map} conversation: {pages}");
        walk(&mut c, &runtime, start);
        assert_eq!(at(&mut c), start);
        let end = c.snapshot().expect("departure");
        assert_eq!(end.overworld.map_name, map);
        assert!(end.battle.is_none());
        assert_eq!(end.bag, initial.bag);
        assert_eq!(end.party, initial.party);
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK"]
fn leech_neighbor_leaves_the_island_drop_clear() {
    use super::minneapolis_falls::step;

    let (root, runtime, _) = load();
    let map = "MnLeechLake";
    let mut c = fixture_at_tile(&root, &runtime, map, (52, 34));
    step(&mut c, GameButton::Down, map, (52, 36), "island landing");
    press(&mut c, GameButton::Up);
    assert_eq!(at(&mut c), (52, 36));
    step(&mut c, GameButton::Down, map, (52, 37), "island visitor");
    assert!(talk(&mut c, (53, 37)).contains("LOOBIT"));
    walk(&mut c, &runtime, (49, 35));
    assert_eq!(at(&mut c), (49, 35));
}
 
#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK, CRYSTAL_RESIDENTIAL_OLD_SAVE and CRYSTAL_RESIDENTIAL_REVIEW"]
fn residential_quality_native_review_and_old2602_continue() {
    let (root, r, _) = load();
    let old_save = PathBuf::from(std::env::var_os("CRYSTAL_RESIDENTIAL_OLD_SAVE").expect("actual 2602 save"));
    let review = PathBuf::from(std::env::var_os("CRYSTAL_RESIDENTIAL_REVIEW").expect("review destination"));
    let map = "MnDuluthHillGardenHouse";
    let room = &r.data().maps[map];
    assert_eq!((room.attributes.width,room.attributes.height), (9,6));
    let prior = r.load_save(&old_save).expect("decode old 2602 bytes");
    assert!(prior.map_object_overrides.get(map).is_some(), "genuine old room-object memory");
    let mut c = VisibleShellController::load_save(root.clone(), r.clone(), old_save, None).expect("old 2602 Continue");
    assert_eq!(at(&mut c), (8,4));
    assert_eq!(c.snapshot().unwrap().overworld.map_name, map);
    {
        let loaded = c.shell.shell.session().state();
        assert_eq!(loaded.storage, prior.storage);
        assert_eq!(loaded.bag, prior.bag);
        assert_eq!(loaded.money, prior.money);
        let old = &prior.map_object_overrides[map];
        let new = &loaded.map_object_overrides[map];
        assert_eq!(new.objects, old.objects);
        assert_eq!(new.hidden_object_identifiers, old.hidden_object_identifiers);
        assert_eq!(new.shown_object_identifiers, old.shown_object_identifiers);
    }
    let flags = super::r10_gallery::flags(&c);
    let berry = &r.data().items["BERRY"];
    let original = prior.bag.quantity(berry);
    let pages = talk(&mut c,(8,5));
    assert!(pages.to_lowercase().contains("full"), "full bag old actor greeting {pages}");
    assert_eq!(c.shell.shell.session().state().bag.quantity(berry), original);
    assert!(!c.shell.shell.session().state().flags.is_event_flag_set("EVENT_MN_INTERIOR_WINDOWSILL_BERRY").unwrap());
    walk(&mut c,&r,(13,8));
    assert_eq!(at(&mut c),(13,8), "new conservatory reached by actual input");
    let mut c = super::r10_gallery::continue_save(root.clone(),r.clone(), &mut c);
    assert_eq!(at(&mut c),(13,8));
    travel(&mut c,&r,"MnDuluth");
    travel(&mut c,&r,map);
    walk(&mut c,&r,(8,4));
    assert_eq!(at(&mut c),(8,4));
    // A first actual town visit discovers its Fly destination, independently of the home.
    let mut expected_flags = flags;
    expected_flags.1.insert("ENGINE_FLYPOINT_MN_DULUTH".to_owned());
    assert_eq!(super::r10_gallery::flags(&c), expected_flags);
    assert_eq!(c.shell.shell.session().state().bag.quantity(berry),original);
    // Review the same hosted-edition room catalog used by the full Guide.
    // Preserve the actual old-save exercise above on the original pack.
    let (guide_root, guide_runtime) = super::badge_trails::load();
    super::overworld_explorer::review_views(&guide_root,&guide_runtime,&review,&[
        "room-mnduluthhillgardenhouse","room-mnwinonaquilthouse","room-mnwinonanethouse",
        "room-mnrochesterteahouse","room-mnbrainerdgrowerhome","room-mnbrainerdcreelhome",
        "room-mnduluthfishercottage","room-mnminneapolisdispatcherhouse","room-mnstpaulsummitpresshouse",
    ]).expect("native day/night residential art");
}
