//! Two isolated visits from the public street, with no campaign or saved player.
use crystal_core::models::bag::ITEM_POCKET_CAPACITY;
use crystal_core::models::item::{ITEM_POCKET_ITEM, is_mail_item_id};
use crystal_core::state::OverworldMemory;
use crystal_core::world::map::TilePosition;
use crystal_core::world::movement::MovementMode;

use super::super::badge_trails;
use super::{
    CrystalRuntime, Point, VisibleShellController, at, fixture_at_tile,
    mark_runtime_snapshot_dirty, talk, walk,
};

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

fn read(c: &mut VisibleShellController, r: &CrystalRuntime, fixture: Point, expected: &str) {
    walk(c, r, (fixture.0, fixture.1 + 1));
    let pages = talk(c, fixture);
    assert!(
        pages.contains(expected),
        "{expected} at {fixture:?}: {pages}"
    );
    println!("Read {expected}");
}

fn prize(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    point: Point,
    item: &str,
    prefix: &str,
    repeat: &str,
) {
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
    read(c, r, point, &format!("{prefix}FullText"));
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
    let mut c = fixture_at_tile(&root, &r, "MnDuluth", (84, 34));
    cross(&mut c, &r, (83, 29), "MnDuluthManorHall", (8, 13));
    read(&mut c, &r, (8, 3), "MnManorOrganText");
    cross(&mut c, &r, (14, 2), "MnDuluthManorGallery", (12, 10));
    read(&mut c, &r, (6, 3), "MnManorPortraitText");
    read(&mut c, &r, (9, 7), "MnManorModelText");
    cross(&mut c, &r, (2, 2), "MnDuluthManorAttic", (4, 8));
    prize(
        &mut c,
        &r,
        (6, 5),
        "SPELL_TAG",
        "MnManor",
        "MnManorQuietText",
    );
    cross(&mut c, &r, (4, 9), "MnDuluthManorGallery", (2, 3));
    cross(&mut c, &r, (12, 11), "MnDuluthManorHall", (14, 3));
    cross(&mut c, &r, (8, 13), "MnDuluth", (83, 30));
    walk(&mut c, &r, (84, 34));
}
