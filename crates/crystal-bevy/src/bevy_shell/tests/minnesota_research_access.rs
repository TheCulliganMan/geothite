//! Isolated research partner, party capacity and fossil fixtures.
#[path = "winona_research_choices.rs"]
pub(super) mod choices;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::authored_route_fixture::indoor_walk;
use super::interior_life::fixture;
use super::minnesota_fossils::{hunter_approach, leave_bluff, take_fossil, talk};
use super::r10_gallery::continue_save;
use super::winona::{at, load, press, travel};
use crate::bevy_shell::{VisibleShellController, mark_runtime_snapshot_dirty};

const DELIVERED: &str = "EVENT_MN_DELIVERED_ROCHESTER_PARCEL";
pub(super) const CHAMPION: &str = "EVENT_MN_LEAGUE_CHAMPION";

pub(super) fn postgame_starters(runtime: &CrystalRuntime) -> bool {
    runtime
        .modpack()
        .id()
        .split('+')
        .any(|id| id == crystal_assets::northstar_friend::HEADWATERS)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visit {
    BeforeDelivery,
    Delivered,
    Champion,
}

fn offer_stage(runtime: &CrystalRuntime) -> Visit {
    if postgame_starters(runtime) {
        Visit::Champion
    } else {
        Visit::Delivered
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Route 1 connecting passage"]
fn early_route_passage_sign_identifies_both_destinations() {
    let (root, runtime) = load();
    let mut c = fixture(&root, &runtime, "MnR01C00R00", (16, 21));
    let text = super::interior_life::talk(&mut c, (16, 20));
    assert!(text.contains("LIMESTONE PASSAGE"), "{text}");
    assert!(text.contains("WEST: ROCHESTER"), "{text}");
    assert!(text.contains("EAST: WINONA"), "{text}");
}

fn event(c: &VisibleShellController, flag: &str) -> bool {
    c.shell
        .shell
        .session()
        .state()
        .flags
        .is_event_flag_set(flag)
        .expect("research flag")
}
fn quantity(c: &VisibleShellController, item: &str) -> u16 {
    c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&c.shell.shell.runtime().data().items[item])
}

fn lab_fixture(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    chosen: &str,
    initial: &str,
    count: usize,
    visit: Visit,
    claims: &[&str],
) -> VisibleShellController {
    let mut c = fixture(root, runtime, "MnWinonaFieldStation", (3, 9));
    let state = c.shell.shell.session_mut().state_mut();
    for name in [
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_WINONA_BALLS_RECEIVED",
        &format!("EVENT_MN_WINONA_{initial}"),
    ] {
        state
            .flags
            .set_event_flag(name, true)
            .expect("declared opening choice");
    }
    for (flag, value) in [
        ("EVENT_MN_R01_PARCEL_RECEIVED", true),
        (DELIVERED, visit != Visit::BeforeDelivery),
        (CHAMPION, visit == Visit::Champion),
    ] {
        state
            .flags
            .set_event_flag(flag, value)
            .expect("declared research milestone");
    }
    state
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)
        .expect("research access");
    for index in 0..count {
        assert!(
            state.storage.party.add_pokemon(
                runtime
                    .data()
                    .create_pokemon(
                        if index == 0 { chosen } else { "CROOKIT" },
                        5,
                        Dv::default()
                    )
                    .expect("legal initial starter")
            )
        );
    }
    state.sync_party_from_storage();

    for flag in claims {
        state
            .flags
            .set_event_flag(&format!("EVENT_MN_{flag}_RESEARCH_RECEIVED"), true)
            .expect("earlier research receipt");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    c
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with research partner choices"]
fn early_research_starters_all_choices_decline_full_party_and_continue() {
    let (root, runtime) = load();
    for (chosen, initial) in [
        ("POUCHID", "CHIKORITA"),
        ("KINDLIT", "CYNDAQUIL"),
        ("BIRCHIT", "TOTODILE"),
    ] {
        let ready = offer_stage(&runtime);
        for (visit, count) in [(Visit::BeforeDelivery, 1), (ready, 6), (ready, 1)] {
            let mut c = lab_fixture(&root, &runtime, chosen, initial, count, visit, &[]);
            let money = c.shell.shell.session().state().money;
            let eligible = visit == ready;
            if eligible && choices::installed(&runtime) {
                choices::review_visit(&root, &runtime, c, chosen, count);
                continue;
            }
            // No progress, position, party, resources or RNG writes after setup.
            if eligible {
                talk(&mut c, GameButton::Left, &[false]);
                assert_eq!(c.snapshot().expect("refused gift").party.slots.len(), count);
            }
            let alternatives = ["POUCHID", "KINDLIT", "BIRCHIT"]
                .into_iter()
                .filter(|s| *s != chosen)
                .collect::<Vec<_>>();
            for (index, species) in alternatives.iter().enumerate() {
                talk(
                    &mut c,
                    GameButton::Left,
                    if eligible { &[true] } else { &[] },
                );
                let accepted = eligible && count < 6;
                assert_eq!(
                    event(&c, &format!("EVENT_MN_{species}_RESEARCH_RECEIVED")),
                    accepted
                );
                if accepted {
                    let s = c.snapshot().expect("research gift");
                    assert_eq!(s.party.slots[count + index].pokemon.species.id, *species);
                    assert_eq!(s.party.slots[count + index].pokemon.level, 5);
                    assert!(c.shell.shell.session().state().pokedex.has_caught(species));
                }
                c = continue_save(root.clone(), runtime.clone(), &mut c);
                if !accepted {
                    break;
                }
            }
            assert_eq!(
                c.shell.shell.session().state().money,
                money,
                "all starter partners are free"
            );
            assert_eq!(event(&c, CHAMPION), visit == Visit::Champion);
            if eligible && count < 6 {
                talk(&mut c, GameButton::Left, &[]);
                assert_eq!(c.snapshot().expect("once-only gifts").party.slots.len(), 3);
                assert!(
                    !event(&c, &format!("EVENT_MN_{chosen}_RESEARCH_RECEIVED")),
                    "original choice is not granted again"
                );
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with Headwaters"]
fn postgame_starters_winona_requires_the_title_for_new_and_remaining_offers() {
    let (root, runtime) = load();
    assert!(postgame_starters(&runtime));
    for (chosen, initial, first, second) in [
        ("POUCHID", "CHIKORITA", "KINDLIT", "BIRCHIT"),
        ("KINDLIT", "CYNDAQUIL", "POUCHID", "BIRCHIT"),
        ("BIRCHIT", "TOTODILE", "POUCHID", "KINDLIT"),
    ] {
        let original = format!("EVENT_MN_WINONA_{initial}");
        for visit in [Visit::Delivered, Visit::Champion] {
            // An imported receipt still counts when its partner is no longer in the party.
            for prior in [None, Some(first)] {
                let mut c =
                    lab_fixture(&root, &runtime, chosen, initial, 1, visit, prior.as_slice());
                if visit == Visit::Delivered {
                    choices::wait_for_title(&mut c);
                } else {
                    if prior.is_none() {
                        choices::open(&mut c, [first, second]);
                        choices::select(&mut c, Some(second));
                    } else {
                        choices::start(&mut c);
                    }
                    choices::confirm(&mut c, second, true);
                }
                c = continue_save(root.clone(), runtime.clone(), &mut c);
                let joined = visit == Visit::Champion;
                assert_eq!(event(&c, CHAMPION), joined);
                assert!(event(&c, &original));
                assert!(!event(&c, &format!("EVENT_MN_{chosen}_RESEARCH_RECEIVED")));
                assert_eq!(
                    event(&c, &format!("EVENT_MN_{first}_RESEARCH_RECEIVED")),
                    prior.is_some()
                );
                assert_eq!(
                    event(&c, &format!("EVENT_MN_{second}_RESEARCH_RECEIVED")),
                    joined
                );
                let state = c.shell.shell.session().state();
                assert_eq!(state.storage.party.filled_slots(), 1 + usize::from(joined));
                assert_eq!(state.pokedex.has_caught(second), joined);
            }
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with early research access and Rochester lab"]
fn early_research_fossils_both_choices_walk_to_lab_restore_both_without_champion() {
    let (root, runtime) = load();
    let (approach, facing) = hunter_approach(&runtime);
    for (fossil, first_item, first, second_item, second) in [
        ("LENS", "LENS_FOSSIL", "TRILUME", "SPIRE_FOSSIL", "SIPHLET"),
        ("SPIRE", "SPIRE_FOSSIL", "SIPHLET", "LENS_FOSSIL", "TRILUME"),
    ] {
        let mut c = fixture(&root, &runtime, "MnR01C00R00", approach);
        let state = c.shell.shell.session_mut().state_mut();
        state.badges.johto[0] = true;
        state
            .flags
            .set_engine_flag("ENGINE_ZEPHYRBADGE", true)
            .expect("declared Care Badge");
        let mut partner = runtime
            .data()
            .create_pokemon("POUCHID", 10, Dv::default())
            .expect("legal escort");
        partner.item = Some("SMOKE_BALL".into());
        assert!(state.storage.party.add_pokemon(partner));
        state.sync_party_from_storage();
        mark_runtime_snapshot_dirty(&mut c.shell);
        // Care Badge and escort are declared; all fossils and gifts are earned below.
        take_fossil(&mut c, facing, fossil);
        assert_eq!(quantity(&c, first_item), 1);
        talk(&mut c, facing, &[]);
        assert_eq!(
            quantity(&c, second_item),
            0,
            "restore the first fossil before claiming the other"
        );
        if approach == (26, 15) {
            leave_bluff(&mut c, &runtime);
        }
        super::rochester::trail(&mut c, &runtime, (0, 24));
        travel(&mut c, GameButton::Left, "MnRochester", (39, 18));
        indoor_walk(&mut c, &runtime, (23, 10));
        travel(&mut c, GameButton::Up, "MnRochesterFossilLab", (5, 8));
        indoor_walk(&mut c, &runtime, (7, 7));
        talk(&mut c, GameButton::Up, &[]);
        assert!(!event(&c, "EVENT_MN_FOSSIL_EXCHANGED"));
        indoor_walk(&mut c, &runtime, (3, 5));
        talk(&mut c, GameButton::Up, &[true]);
        assert_eq!(quantity(&c, first_item), 0);
        assert!(event(&c, &format!("EVENT_MN_{first}_RESTORED")));
        indoor_walk(&mut c, &runtime, (7, 7));
        talk(&mut c, GameButton::Up, &[false]);
        assert!(!event(&c, "EVENT_MN_FOSSIL_EXCHANGED"));
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        let money = c.shell.shell.session().state().money;
        talk(&mut c, GameButton::Up, &[true]);
        assert!(event(&c, "EVENT_MN_FOSSIL_EXCHANGED"));
        assert_eq!(quantity(&c, second_item), 1);
        assert_eq!(c.shell.shell.session().state().money, money);
        talk(&mut c, GameButton::Up, &[]);
        assert_eq!(
            quantity(&c, second_item),
            1,
            "shared claim prevents duplicate fossils"
        );
        indoor_walk(&mut c, &runtime, (3, 5));
        talk(&mut c, GameButton::Up, &[true]);
        assert_eq!(quantity(&c, second_item), 0);
        assert!(event(&c, &format!("EVENT_MN_{second}_RESTORED")));
        assert!(!event(&c, "EVENT_MN_LEAGUE_CHAMPION"));
        c = continue_save(root.clone(), runtime.clone(), &mut c);
        let state = c.shell.shell.session().state();
        assert!(state.pokedex.has_caught(first) && state.pokedex.has_caught(second));
        assert_eq!(state.storage.party.filled_slots(), 3);
        indoor_walk(&mut c, &runtime, (7, 7));
        talk(&mut c, GameButton::Up, &[]);
        assert_eq!(quantity(&c, first_item) + quantity(&c, second_item), 0);
        at(&mut c, "MnRochesterFossilLab", (7, 7));
        press(&mut c, GameButton::Start);
        press(&mut c, GameButton::B);
    }
}
