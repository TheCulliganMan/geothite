//! Two isolated visits from the public street, with no campaign or saved player.
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_core::models::bag::ITEM_POCKET_CAPACITY;
use crystal_core::models::item::{ITEM_POCKET_ITEM, is_mail_item_id};
use crystal_core::state::OverworldMemory;
use crystal_core::world::map::TilePosition;
use crystal_core::world::movement::MovementMode;

use super::super::badge_trails;
use super::{
    CrystalRuntime, Point, VisibleShellController, at, fixture_at_tile,
    mark_runtime_snapshot_dirty, talk, walk_with_encounters,
};

fn walk(c: &mut VisibleShellController, r: &CrystalRuntime, target: Point) {
    walk_with_encounters(c, r, target, |c| {
        let b = c.snapshot().expect("native encounter").battle.expect("battle");
        let mon = &b.enemy_pokemon.species;
        assert!(mon.type1 == "GHOST" || mon.type2 == "GHOST");
        assert!(b.commands.can_run && b.commands.can_use_items && mon.catch_rate > 0);
        println!("Encounter while exploring: {}", mon.id);
        let before = c.snapshot().expect("pre-escape").overworld;
        super::super::rochester::flee(c);
        let after = c.snapshot().expect("post-escape").overworld;
        assert_eq!(after.map_name, before.map_name, "native escape must not black out");
        assert_eq!(after.tile, before.tile, "native escape resumes the exact walking square");
    });
}

fn cross(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    door: Point,
    map: &str,
    landing: Point,
) {
    let origin = c.snapshot().expect("origin").overworld.map_name;
    walk(c, r, door);
    assert_eq!(
        c.snapshot().expect("after crossing").overworld.map_name,
        map
    );
    assert_eq!(at(c), landing);
    println!("{origin} {door:?} -> {map} {landing:?}");
}

fn capture_manor_page(c: &mut VisibleShellController) {
    let Some(directory) = std::env::var_os("NORTHSTAR_CINEMATIC_QA_DIR").map(std::path::PathBuf::from) else {
        return;
    };
    let snap = c.snapshot().expect("controller-owned story");
    let Some(text) = snap.ui.text else { return; };
    let body = text.asm_text.as_deref().unwrap_or_default();
    let name = match text.label.as_str() {
        "MnManorArrivalText" if body.contains("inheritance") => "manor-01-inheritance.png",
        "MnManorOrganText" if body.contains("IONA") => "manor-02-mitten.png",
        "MnManorGalleryArrivalText" if body.contains("steamer") => "manor-03-apparition.png",
        "MnManorModelText" if body.contains("brass key") => "manor-04-key.png",
        "MnManorIonaEchoText" if body.contains("lining") => "manor-02b-iona-apparition.png",
        "MnManorMarenEchoText" if body.contains("toy boat") => "manor-04b-maren-apparition.png",
        "MnManorFinaleText" if body.contains("signed") => "manor-05-will.png",
        "MnManorFinaleText" if body.contains("ALDERCREST") => "manor-06-refuge.png",
        "MnManorFinaleText" if body.contains("never sold") => "manor-07-proof.png",
        "MnManorAfterText" if body.contains("stay open") => "manor-08-keeper.png",
        _ => return,
    };
    if directory.join(name).exists() { return; }
    // A prior wait naturally reveals the current native text page;
    // do not synthesize text, teleport the real player or rewrite the UI.
    c.wait_frames(90).expect("finish visible print");
    let root = c.shell.asset_root.clone();
    let runtime = c.shell.shell.runtime().clone();
    let spare = fixture_at_tile(&root, &runtime, "MnDuluth", (84, 34));
    let actual = std::mem::replace(c, spare);
    *c = super::super::brainerd_guide::capture(actual, Some(&directory), name);
    println!("Native LCD: {name}");
}

fn talk_manor(c: &mut VisibleShellController, point: Point) -> String {
    let start = at(c);
    let button = match (point.0 - start.0, point.1 - start.1) {
        (1,0) => GameButton::Right, (-1,0) => GameButton::Left,
        (0,1) => GameButton::Down, (0,-1) => GameButton::Up,
        other => panic!("nonadjacent Manor conversation {other:?}"),
    };
    c.press(button).expect("face Manor fixture");
    c.wait_frames(16).expect("settle facing");
    assert_eq!(at(c), start);
    c.press(GameButton::A).expect("open actual Manor conversation");
    c.wait_frames(16).expect("settle A");
    assert!(c.snapshot().expect("opened Manor text").ui.text_window_open);
    settle(c, None)
}

fn read(c: &mut VisibleShellController, r: &CrystalRuntime, fixture: Point, expected: &str) -> String {
    walk(c, r, (fixture.0, fixture.1 + 1));
    let pages = if expected.starts_with("MnManor") {
        talk_manor(c, fixture)
    } else {
        talk(c, fixture)
    };
    assert!(
        pages.contains(expected),
        "{expected} at {fixture:?}: {pages}"
    );
    println!("Read {expected}");
    pages
}

fn prize(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    point: Point,
    item: &str,
    prefix: &str,
    repeat: &str,
) -> String {
    let old = c.shell.shell.session().state().bag.clone();
    let b = &mut c.shell.shell.session_mut().state_mut().bag;
    b.items.clear();
    for (_, it) in r
        .data()
        .items
        .iter()
        .filter(|(id, it)| {
            it.pocket == ITEM_POCKET_ITEM && id.as_str() != item && !is_mail_item_id(id)
        })
        .take(ITEM_POCKET_CAPACITY)
    {
        assert!(b.add_item(it, 1).expect("fixture slot"));
    }
    assert_eq!(b.items.len(), ITEM_POCKET_CAPACITY);
    let full = b.clone();
    mark_runtime_snapshot_dirty(&mut c.shell);
    let first = read(c, r, point, &format!("{prefix}FullText"));
    assert_eq!(c.shell.shell.session().state().bag, full);
    c.shell.shell.session_mut().state_mut().bag = old.clone();
    mark_runtime_snapshot_dirty(&mut c.shell);
    read(c, r, point, &format!("{prefix}PrizeText"));
    read(c, r, point, repeat);
    let reward = &r.data().items[item];
    assert_eq!(
        c.shell.shell.session().state().bag.quantity(reward),
        old.quantity(reward) + 1
    );
    println!("{item} full pocket, retry and repeat passed");
    first
}

#[test]
#[ignore = "requires the external Minnesota Shores pack"]
fn duluth_visits() {
    let (root, r) = badge_trails::load();
    let mut c = fixture_at_tile(&root, &r, "MnDuluth", (20, 86));
    let mut old = c.shell.shell.session().state().clone();
    for (x, y, expected) in [(32, 81, 88), (26, 87, 88), (30, 77, 77), (60, 85, 85)] {
        let OverworldMemory::Active { tile, mode, .. } = &mut old.overworld else {
            panic!("Duluth landing");
        };
        *tile = TilePosition::new(x, y);
        *mode = MovementMode::Surf;
        r.data().restore_town_neighbors(&mut old);
        let (_, after, _, mode) = old
            .overworld
            .snapshot_identity()
            .expect("preserved position");
        assert_eq!(after, TilePosition::new(x, expected));
        assert_eq!(mode, MovementMode::Surf);
    }
    println!("Surf positions under the berth moved to open water. Adjacent positions unchanged.");
    cross(&mut c, &r, (33, 85), "MnDuluthOreDeck", (4, 13));
    cross(&mut c, &r, (6, 6), "MnDuluthOreMess", (6, 8));
    read(&mut c, &r, (2, 3), "MnBellShelfText");
    cross(&mut c, &r, (7, 9), "MnDuluthOreDeck", (6, 7));
    cross(&mut c, &r, (28, 6), "MnDuluthOreBridge", (4, 8));
    read(&mut c, &r, (8, 5), "MnBellChartText");
    cross(&mut c, &r, (4, 9), "MnDuluthOreDeck", (28, 7));
    cross(&mut c, &r, (18, 6), "MnDuluthOreHold", (8, 10));
    read(&mut c, &r, (4, 5), "MnBellWrongText");
    read(&mut c, &r, (10, 5), "MnBellFirstText");
    read(&mut c, &r, (4, 5), "MnBellSecondText");
    prize(
        &mut c,
        &r,
        (16, 5),
        "METAL_COAT",
        "MnBell",
        "MnBellDoneText",
    );
    cross(&mut c, &r, (8, 11), "MnDuluthOreDeck", (18, 7));
    cross(&mut c, &r, (5, 13), "MnDuluth", (33, 86));
    walk(&mut c, &r, (20, 86));
}

fn event(c: &VisibleShellController, name: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(name)
        .expect("event flag")
}
fn settle(c: &mut VisibleShellController, required: Option<&str>) -> String {
    let mut seen = String::new();
    for _ in 0..160 {
        capture_manor_page(c);
        let s = c.snapshot().expect("native arrival");
        if let Some(t) = s.ui.text {
            if let Some((actor,anchor))=match t.label.as_str() {
                "MnManorIonaEchoText"=>Some(("MnManorHallSpirit",(8,6))),
                "MnManorMarenEchoText"=>Some(("MnManorGallerySpirit",(16,5))),
                _=>None,
            } {
                let tile=s.visible_object_runtime_tiles.get(actor)
                    .expect("native apparition actually visible during its speech");
                assert_eq!((tile.x,tile.y),anchor);
            }
            seen.push_str(&t.label);
            seen.push_str(&t.asm_text.unwrap_or_default());
        }
        if !s.ui.text_window_open && !c.has_pending_script_work() {
            c.wait_frames(16).expect("release arrival input");
            if let Some(needle) = required {
                assert!(seen.contains(needle), "arrival expected {needle}: {seen}");
            }
            return seen;
        }
        c.press(GameButton::A).expect("advance native scene");
        c.wait_frames(16).expect("arrival response");
        assert_eq!(c.shell.last_error, None);
    }
    panic!("arrival script did not finish");
}

fn test_party(r: &CrystalRuntime, c: &mut VisibleShellController, repel: bool) {
    let state = c.shell.shell.session_mut().state_mut();
    let mut partner = r.data()
        .create_pokemon("KINDLIT", 52, Dv::default())
        .expect("local ordinary partner");
    // Level scaling can match even a strong companion; equip the genuine
    // escape item so this navigation fixture cannot lose its sole partner.
    // The encounter-only test below still checks ordinary wild commands.
    if repel {
        partner.item = Some("SMOKE_BALL".into());
    }
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    if repel {
        state.active_repel_item = Some("MAX_REPEL".into());
        state.repel_steps_remaining = 250;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_manor_aligned_stairs_story_and_retry() {
    let (root, r) = badge_trails::load();
    let mut c = fixture_at_tile(&root, &r, "MnDuluth", (84, 34));
    test_party(&r, &mut c, true);
    walk(&mut c, &r, (83, 29));
    assert_eq!(
        c.snapshot().unwrap().overworld.map_name,
        "MnDuluthManorHall"
    );
    println!("Mansion exterior landing {:?}", at(&mut c));
    assert!(matches!(at(&mut c), (10, 18) | (10, 19)));
    let arrival = settle(&mut c, Some("MnManorArrivalText"));
    assert!(arrival.contains("ALDERCREST") && arrival.contains("inheritance"));
    assert!(arrival.contains("shut") && arrival.contains("Save this home."));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_INTRO"));
    let mitten = read(&mut c, &r, (6, 3), "MnManorOrganText");
    assert!(mitten.contains("IONA") && mitten.contains("steamer"));
    assert!(mitten.contains("MnManorIonaEchoText"),"the first keepsake must trigger its physical apparition");
    assert!(!c.snapshot().unwrap().visible_object_runtime_tiles.contains_key("MnManorHallSpirit"));
    let repeat=read(&mut c,&r,(6,3),"MnManorKeysText");
    assert!(!repeat.contains("MnManorIonaEchoText"),"old receipt must not replay the apparition");
    // The shared room-walk oracle intentionally reserves all authored actors,
    // including one that has departed. Reach the adjacent true floor normally,
    // then make the actual controller step onto the now-vacant source square.
    walk(&mut c, &r, (14, 5));
    for _ in 0..8 {
        if at(&mut c) == (15, 5) { break; }
        super::super::winona::press(&mut c, GameButton::Right);
    }
    assert_eq!(at(&mut c), (15, 5), "native movement onto departed IONA floor");
    super::super::winona::continue_in_place(&mut c,&root,&r,"manor-departed-iona");
    assert_eq!(at(&mut c),(15,5),"Continue must preserve the vacated original IONA square");
    assert!(event(&c,"EVENT_MN_DULUTH_NELL_MITTEN"));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_MITTEN"));
    cross(&mut c, &r, (20, 2), "MnDuluthManorGallery", (20, 3));
    settle(&mut c, Some("MnManorGalleryArrivalText"));
    // The actual model and portrait are visible in the gallery, not remote notes.
    let portrait = read(&mut c, &r, (11, 3), "MnManorPortraitText");
    assert!(portrait.contains("ASHWICK") && portrait.contains("IONA"));
    let key=read(&mut c, &r, (19, 7), "MnManorModelText");
    assert!(key.contains("MnManorMarenEchoText"),"the second keepsake must trigger MAREN");
    assert!(!c.snapshot().unwrap().visible_object_runtime_tiles.contains_key("MnManorGallerySpirit"));
    let repeat=read(&mut c,&r,(19,7),"MnManorWheelText");
    assert!(!repeat.contains("MnManorMarenEchoText"));
    walk(&mut c, &r, (16, 6));
    for _ in 0..8 {
        if at(&mut c) == (15, 6) { break; }
        super::super::winona::press(&mut c, GameButton::Left);
    }
    assert_eq!(at(&mut c), (15, 6), "native movement onto departed MAREN floor");
    super::super::winona::continue_in_place(&mut c,&root,&r,"manor-departed-maren");
    assert_eq!(at(&mut c),(15,6),"Continue must preserve the vacated original MAREN square");
    assert!(event(&c,"EVENT_MN_DULUTH_NELL_KEY"));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_KEY"));
    cross(&mut c, &r, (2, 2), "MnDuluthManorAttic", (2, 3));
    let arrival = settle(&mut c, Some("MnManorAtticArrivalText"));
    assert!(!arrival.contains("MnManorColdText") && !arrival.contains("MnManorWindText"));
    super::super::winona::continue_in_place(&mut c, &root, &r, "manor-attic");
    assert_eq!(at(&mut c), (2, 3));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_MITTEN") && event(&c, "EVENT_MN_DULUTH_NELL_KEY"));
    let ready = read(&mut c, &r, (11, 8), "MnManorBoatSpiritText");
    assert!(ready.contains("My mitten!") && ready.contains("And the key!")
        && ready.contains("There's a box in") && ready.contains("that little boat.")
        && ready.contains("Face its lock") && ready.contains("press A."),
        "the actual companion confirms both keepsakes and how to use the boat: {ready}");
    assert!(!event(&c,"EVENT_MN_DULUTH_NELL_REUNITED") && !event(&c,"EVENT_MN_DULUTH_NELL_TAG"));
    // Deliberately fill the Pack: the spirits depart exactly once, while
    // the Spell Tag can remain at the boat for a later visit.
    let finale = prize(
        &mut c,
        &r,
        (12, 9),
        "SPELL_TAG",
        "MnManor",
        "MnManorQuietText",
    );
    assert!(finale.contains("signed") && finale.contains("will.") && finale.contains("ALDERCREST") && finale.contains("heirs.") && finale.contains("never sold")
        && finale.contains("sale form") && finale.contains("unsigned") && finale.contains("both papers"));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_REUNITED") && event(&c, "EVENT_MN_DULUTH_NELL_TAG"));
    cross(&mut c, &r, (2, 2), "MnDuluthManorGallery", (2, 3));
    settle(&mut c, None);
    cross(&mut c, &r, (20, 2), "MnDuluthManorHall", (20, 3));
    settle(&mut c, None);
    assert!(!c.snapshot().unwrap().visible_object_runtime_tiles.contains_key("MnManorHallSpirit"),"departed IONA stays departed after reentry");
    super::super::winona::continue_in_place(&mut c, &root, &r, "manor-hall-return");
    assert_eq!(at(&mut c), (20, 3));
    walk(&mut c, &r, (10, 16));
    let keeper = talk_manor(&mut c, (9, 16));
    assert!(keeper.contains("MnManorAfterText") && keeper.contains("stay open to all."));
    cross(&mut c, &r, (10, 19), "MnDuluth", (83, 30));
    walk(&mut c, &r, (84, 34));
    assert!(event(&c, "EVENT_MN_DULUTH_NELL_REUNITED"));
}

#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_manor_native_ghost_encounters_and_continue_repair() {
    let (root, r) = badge_trails::load();
    use std::collections::{BTreeSet, VecDeque};
    for (name, entry) in [
        ("MnDuluthManorHall", (10, 18)),
        ("MnDuluthManorGallery", (20, 3)),
        ("MnDuluthManorAttic", (2, 3)),
    ] {
        let map = &r.data().maps[name];
        assert_eq!((map.attributes.width, map.attributes.height), (13, 10));
        let mut tiles = BTreeSet::new();
        for y in 0..20 {
            for x in 0..26 {
                let p = (x, y);
                if matches!(
                    super::collision(&r, map, p),
                    Some("FLOOR" | "STAIRCASE" | "WARP_CARPET_DOWN" | "LADDER")
                ) && !map.objects.iter().any(|o| (o.x as i16, o.y as i16) == p)
                {
                    tiles.insert(p);
                }
            }
        }
        let mut seen = BTreeSet::from([entry]);
        let mut q = VecDeque::from([entry]);
        while let Some((x, y)) = q.pop_front() {
            for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if tiles.contains(&p) && seen.insert(p) {
                    q.push_back(p);
                }
            }
        }
        let unreachable: Vec<_> = tiles.difference(&seen).collect();
        assert!(
            unreachable.is_empty(),
            "{name} disconnected floor {unreachable:?}"
        );
        println!("{name}, {} connected native walking squares", tiles.len());
    }
    for (name, p, q) in [
        ("MnDuluthManorHall", (4, 12), (5, 12)),
        ("MnDuluthManorGallery", (4, 12), (5, 12)),
        ("MnDuluthManorAttic", (4, 10), (5, 10)),
    ] {
        let mut c = fixture_at_tile(&root, &r, name, p);
        settle(&mut c, None);
        test_party(&r, &mut c, false);
        let encounter = r
            .data()
            .wild_encounters_for_map(name)
            .expect("haunting habitat");
        assert!(encounter.zone_at(p.0, p.1).is_some());
        assert!(encounter.zone_at(q.0, q.1).is_some());
        assert!(encounter.zone_at(12, 18).is_none());
        let mut found = false;
        for _ in 0..512 {
            let button = if at(&mut c) == p {
                GameButton::Right
            } else {
                GameButton::Left
            };
            c.press(button).expect("native step");
            c.wait_frames(16).expect("native room movement");
            let snap = c.snapshot().expect("encounter");
            if let Some(b) = snap.battle {
                let mon = &b.enemy_pokemon.species;
                assert!(
                    mon.type1 == "GHOST" || mon.type2 == "GHOST",
                    "ordinary Ghost encounter required: {}",
                    mon.id
                );
                assert!(b.commands.can_run && b.commands.can_use_items && mon.catch_rate > 0);
                println!("{name}: native {} level {}", mon.id, b.enemy_pokemon.level);
                found = true;
                break;
            }
            assert!(at(&mut c) == p || at(&mut c) == q);
            assert_eq!(c.shell.last_error, None);
        }
        assert!(found, "no actual Ghost battle in {name}");
    }
    // Simulate an old save standing on old walkable coordinates that now
    // contain furniture. Only that player address and stale keeper slot
    // may change; do not award the story or mutate party or bag.
    let mut c = fixture_at_tile(&root, &r, "MnDuluthManorHall", (10, 16));
    settle(&mut c, None);
    let mut state = c.shell.shell.session().state().clone();
    // An older unresolved save at the original IONA source square is
    // still blocked. Do not globally exempt visible actors/furniture.
    let mut unresolved=state.clone();
    let OverworldMemory::Active{tile,..}=&mut unresolved.overworld else {panic!("local save")};
    *tile=TilePosition::new(15,5);
    assert!(!unresolved.flags.is_event_flag_set("EVENT_MN_DULUTH_NELL_MITTEN").unwrap());
    r.data().restore_town_neighbors(&mut unresolved);
    assert_eq!(unresolved.overworld.snapshot_identity().unwrap().1,TilePosition::new(10,18));

    state
        .flags
        .set_event_flag("EVENT_MN_DULUTH_NELL_MITTEN", true)
        .unwrap();
    let OverworldMemory::Active { tile, .. } = &mut state.overworld else {
        panic!("local save")
    };
    *tile = TilePosition::new(4, 4);
    let old_bag = state.bag.clone();
    let flags = state.flags.clone();
    r.data().restore_town_neighbors(&mut state);
    assert_eq!(
        state.overworld.snapshot_identity().unwrap().1,
        TilePosition::new(10, 18)
    );
    assert_eq!(state.bag, old_bag);
    assert_eq!(state.flags, flags);
}

/// A player who goes straight to the attic must receive the actual two-shaft
/// return route, rather than be told to use an east stair that does not exist
/// on 3F. No quest outcome is manufactured by the missing-keepsake prompts.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_manor_missing_keepsakes_give_correct_stair_directions() {
    let (root, r) = badge_trails::load();
    for (has_mitten, label, directions) in [
        (
            false,
            "MnManorColdText",
            &["red mitten", "Take the west", "stairs down to 2F.", "Then the east", "stairs down to 1F.", "pipe organ", "in the NW corner."][..],
        ),
        (
            true,
            "MnManorWindText",
            &["keyhole", "Go down the west", "stairs to 2F.", "Find the key", "on the model ship", "at the east end", "of the gallery."][..],
        ),
    ] {
        // Independent local checkpoint, on the real gallery landing. Enter
        // the attic through its actual staircase before touching the boat.
        let mut c = fixture_at_tile(&root, &r, "MnDuluthManorGallery", (2, 3));
        settle(&mut c, None);
        test_party(&r, &mut c, true);
        if has_mitten {
            c.shell.shell.session_mut().state_mut().flags
                .set_event_flag("EVENT_MN_DULUTH_NELL_MITTEN", true).unwrap();
            mark_runtime_snapshot_dirty(&mut c.shell);
        }
        let bag = c.shell.shell.session().state().bag.clone();
        assert!(!event(&c, "EVENT_MN_DULUTH_NELL_ATTIC"));
        cross(&mut c, &r, (2, 2), "MnDuluthManorAttic", (2, 3));
        let arrival = settle(&mut c, Some("MnManorAtticArrivalText"));
        assert!(arrival.contains(label), "arrival must offer the first missing keepsake: {arrival}");
        assert!(!arrival.contains(if has_mitten { "MnManorColdText" } else { "MnManorWindText" }));
        assert_eq!(at(&mut c), (2, 3), "directions arrive beside the actual return stair");
        assert!(event(&c, "EVENT_MN_DULUTH_NELL_ATTIC"));
        assert!(c.snapshot().unwrap().visible_object_runtime_tiles.contains_key("MnManorBoatSpirit"));
        let spirit = read(&mut c, &r, (11, 8), label);
        let retry = read(&mut c, &r, (12, 9), label);
        for word in directions {
            assert!(arrival.contains(word), "missing arrival return clue {word}: {arrival}");
            assert!(retry.contains(word), "missing boat return clue {word}: {retry}");
            assert!(spirit.contains(word), "missing companion spirit return clue {word}: {spirit}");
        }
        assert_eq!(event(&c, "EVENT_MN_DULUTH_NELL_MITTEN"), has_mitten);
        for flag in ["EVENT_MN_DULUTH_NELL_KEY", "EVENT_MN_DULUTH_NELL_REUNITED", "EVENT_MN_DULUTH_NELL_TAG"] {
            assert!(!event(&c, flag), "missing prompt cannot award {flag}");
        }
        assert_eq!(c.shell.shell.session().state().bag, bag);
        cross(&mut c, &r, (2, 2), "MnDuluthManorGallery", (2, 3));
        settle(&mut c, None);
        cross(&mut c, &r, (2, 2), "MnDuluthManorAttic", (2, 3));
        let repeated = settle(&mut c, None);
        assert!(!repeated.contains("MnManorAtticArrivalText") && !repeated.contains(label));
    }
}

/// A real keeper conversation on the hall floor, in each of the four
/// independent unfinished receipt states. The clues themselves award nothing.
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn duluth_manor_keeper_names_only_remaining_keepsake_or_attic_lock() {
    let (root,r)=badge_trails::load();
    const GLOVE:&str="EVENT_MN_DULUTH_NELL_MITTEN";
    const KEY:&str="EVENT_MN_DULUTH_NELL_KEY";
    const RESOLVED:&str="EVENT_MN_DULUTH_NELL_REUNITED";
    const TAG:&str="EVENT_MN_DULUTH_NELL_TAG";
    for (glove,key,label,clues) in [
        (false,false,"MnManorKeeperText", &["IONA's red mitten","northwest pipe organ on 1F.","east stairs to 2F.","model ship on the east side","brass key"][..]),
        (true,false,"MnManorKeeperOnlyMittenText", &["found IONA's","mitten","east stairs","model ship","brass key","west stairs"][..]),
        (false,true,"MnManorKeeperOnlyKeyText", &["have the brass","key","mitten","pipe organ","this floor","east stairs","west stairs"][..]),
        (true,true,"MnManorKeeperReadyText", &["Both keepsakes","east stairs","gallery","west stairs","attic","toy boat's lock","press A"][..]),
    ] {
        let mut c=fixture_at_tile(&root,&r,"MnDuluthManorHall",(10,16));
        settle(&mut c,None);
        {
            let state=c.shell.shell.session_mut().state_mut();
            state.flags.set_event_flag(GLOVE,glove).unwrap();
            state.flags.set_event_flag(KEY,key).unwrap();
        }
        mark_runtime_snapshot_dirty(&mut c.shell);
        let bag=c.shell.shell.session().state().bag.clone();
        let text=talk_manor(&mut c,(9,16));
        assert!(text.contains(label),"{glove}/{key}: {text}");
        let words=text.replace(label," ").split_whitespace().collect::<Vec<_>>().join(" ");
        for clue in clues { assert!(words.contains(clue),"{label}: missing {clue}: {words}"); }
        for other in ["MnManorKeeperText","MnManorKeeperOnlyMittenText","MnManorKeeperOnlyKeyText","MnManorKeeperReadyText","MnManorAfterText"] {
            if other!=label { assert!(!text.contains(other),"wrong keeper branch {other}: {text}"); }
        }
        assert_eq!(event(&c,GLOVE),glove);
        assert_eq!(event(&c,KEY),key);
        assert!(!event(&c,RESOLVED));
        assert!(!event(&c,TAG));
        assert_eq!(c.shell.shell.session().state().bag,bag);
        assert_eq!(at(&mut c),(10,16));
    }
}
