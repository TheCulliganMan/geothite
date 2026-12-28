//! Isolated Route 8 fixtures, followed only by production input.

use crystal_core::input::GameButton;
use crystal_core::models::{Dv, LearnedMove};
use crystal_runtime::{CrystalRuntime, RuntimeBattleKind};

use super::super::{
    BevyShellConfig, BevyShellStart, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::northstar_ice_lair::{choice, event, page, save, talk, walk};
use super::winona::{at, finish, load, press, travel};

const ROUTE: &str = "MnR08C00R00";
const GROVE: &str = "MnStillrootGrove";
const CHAMPION: &str = "EVENT_MN_LEAGUE_CHAMPION";
const READY: &str = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
const CAUGHT: &str = "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT";
const ACTOR: &str = "MN_ANCIENT_MIRE_VERGLOOM";
const FOOTPRINT: &str = "EVENT_MN_ANCIENT_MIRE_FOOTPRINT";
const TIMBER: &str = "EVENT_MN_ANCIENT_MIRE_TIMBER";
const MOSS: &str = "EVENT_MN_ANCIENT_MIRE_MOSS";
const WELCOME: &str = "EVENT_MN_N2_STILLROOT_WELCOME";

fn setup(
    prior_flags: &[&str],
    weak: bool,
    ball: bool,
) -> (
    crystal_assets::AssetRoot,
    CrystalRuntime,
    VisibleShellController,
) {
    let (root, r) = load();
    let shell = initialize_bevy_runtime_shell(
        root.clone(),
        r.clone(),
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier: r.title_new_game_spawn_identifier().expect("HOME"),
            map_name: ROUTE.into(),
            tile_x: 58,
            tile_y: 22,
        },
        BevyShellConfig {
            smoke_player_name: Some("CHRIS".into()),
            ..Default::default()
        },
    )
    .expect("declared optional chapter fixture");
    let mut c = VisibleShellController { shell };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    let state = c.shell.shell.session_mut().state_mut();
    let mut p = r
        .data()
        .create_pokemon(
            if weak { "CROOKIT" } else { "BOREALYNX" },
            if weak { 1 } else { 60 },
            Dv::from_non_hp(8, 9, 8, 9),
        )
        .expect("active Minnesota fixture partner");
    if !weak {
        p.item = Some("SMOKE_BALL".into());
        assert!(p.species.tmhm_learnset.iter().any(|m| m == "HEADBUTT"));
        p.moves[3] = LearnedMove {
            name: "HEADBUTT".into(),
            current_pp: r.data().moves["HEADBUTT"].pp,
            pp_ups: 0,
        };
    }
    assert!(state.storage.party.add_pokemon(p));
    if !weak && !ball {
        let mut reserve = r
            .data()
            .create_pokemon("GOOSNIDE", 60, Dv::from_non_hp(8, 9, 8, 9))
            .expect("declared Minnesota knockout-fixture reserve");
        reserve.item = Some("SMOKE_BALL".into());
        assert!(state.storage.party.add_pokemon(reserve));
    }
    state.sync_party_from_storage();
    state.last_spawn_map_constant = Some("MN_ROCHESTER_POKECENTER_1F".into());
    // The one Master Ball is an explicit capture-fixture input, never an earned
    // campaign claim. Its actual native consumption and capture are verified.
    if ball {
        state
            .bag
            .add_item(&r.data().items["MASTER_BALL"], 1)
            .expect("declared capture item");
    }
    for &flag in prior_flags {
        state
            .flags
            .set_event_flag(flag, true)
            .expect("declared prior progress");
    }
    let (state, overworld) = c.shell.shell.session_mut().state_and_overworld_mut();
    r.data()
        .apply_map_setup_callbacks(state, overworld, ROUTE, "MAPSETUP_WARP")
        .expect("native entry object roster");
    c.set_runtime_journal_enabled(false);
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.wait_frames(64).expect("fixture presentation");
    // No state, party, item, flag, position or RNG writes below this boundary.
    (root, r, c)
}

fn visible(c: &mut VisibleShellController) -> bool {
    c.snapshot()
        .expect("native creature visibility")
        .visible_objects
        .iter()
        .any(|o| o.object_identifier.as_deref() == Some(ACTOR))
}

fn enter(c: &mut VisibleShellController) {
    at(c, ROUTE, (58, 22));
    talk(c, GameButton::Up);
    choice(c, true);
    finish(c);
    at(c, GROVE, (16, 28));
    if !event(c,WELCOME) {
        travel(c,GameButton::Up,GROVE,(16,27));
        super::winona::cinematic_read(c,"MnN2OptionalStillText",&["west of the pond","footprint","Moss hangs east","Examine all three","decide what moved","read a clue again"]);
        assert!(event(c,WELCOME));
    }
    travel(c, GameButton::Up, GROVE, (16, 21));
}

fn leave(c: &mut VisibleShellController) {
    travel(c, GameButton::Down, GROVE, (16, 21));
    travel(c, GameButton::Down, GROVE, (16, 28));
    press(c, GameButton::Down);
    finish(c);
    at(c, ROUTE, (58, 22));
    assert!(!visible(c));
}

fn reenter(c: &mut VisibleShellController) {
    leave(c);
    enter(c);
    travel(c, GameButton::Up, GROVE, (16, 13));
}

fn encounter(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let party = c
        .snapshot()
        .expect("native scaling party")
        .party
        .slots
        .iter()
        .map(|p| p.pokemon.clone())
        .collect::<Vec<_>>();
    let expected_level = r
        .data()
        .wild_challenge
        .map_or(40, |rules| rules.encounter_level(&party, 40, 2));
    talk(c, GameButton::Up);
    choice(c, true);
    for _ in 0..64 {
        let snapshot = c.snapshot().expect("legendary encounter");
        if let Some(b) = snapshot.battle {
            assert!(
                matches!(&b.kind, RuntimeBattleKind::StaticWild { source_script, species, level, .. } if source_script == ACTOR && species == "VERGLOOM" && *level == expected_level)
            );
            assert_eq!(b.enemy_pokemon.species.id, "VERGLOOM");
            assert_eq!(b.enemy_pokemon.level, expected_level);
            let options = snapshot
                .ui
                .menu
                .as_ref()
                .map(|m| {
                    m.layout
                        .vertical_menus
                        .iter()
                        .flat_map(|v| v.options.iter())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if options.iter().any(|o| o.contains("FIGHT")) {
                for action in ["FIGHT", "PKMN", "PACK", "RUN"] {
                    assert!(
                        options.iter().any(|o| o.contains(action)),
                        "missing production battle command {action}"
                    );
                }
                return;
            }
        }
        press(c, GameButton::A);
    }
    panic!("native optional encounter did not begin");
}

#[test]
#[ignore = "requires regional Stillroot Grove pack"]
fn ancient_swamp_trail_blocks_non_champions_even_with_legacy_tracks() {
    for flags in [&[][..], &[FOOTPRINT, READY][..]] {
        let (root, r, mut c) = setup(flags, false, false);
        assert!(!event(&c, CHAMPION) && !visible(&mut c));
        assert!(
            r.data().maps[ROUTE]
                .objects
                .iter()
                .all(|o| o.object_identifier.as_deref() != Some(ACTOR))
        );
        talk(&mut c, GameButton::Up);
        page(&mut c, "MnStillrootClosedText");
        finish(&mut c);
        at(&mut c, ROUTE, (58, 22));
        assert_eq!(event(&c, READY), flags.contains(&READY));
        assert!(!visible(&mut c) && !event(&c, CAUGHT));
        assert!(c.snapshot().expect("closed trail").battle.is_none());
        let grove = &r.data().maps[GROVE];
        assert!(grove.attributes.connections.is_empty() && grove.events.warps.is_empty());
        assert!(r.data().maps[ROUTE].scripted_wild_battles.is_empty());
        if flags.contains(&READY) {
            // Continue facing the former encounter from the original approach.
            travel(&mut c, GameButton::Down, ROUTE, (58, 24));
            travel(&mut c, GameButton::Right, ROUTE, (59, 24));
            c = save(&mut c, &root, &r, "legacy-bank");
            travel(&mut c, GameButton::Up, ROUTE, (59, 23));
            assert!(!visible(&mut c) && c.snapshot().expect("old bank").battle.is_none());
            travel(&mut c, GameButton::Up, ROUTE, (59, 22));
            travel(&mut c, GameButton::Left, ROUTE, (58, 22));
        }
    }
}

fn select_grove_answer(c:&mut VisibleShellController,index:usize) {
    for _ in 0..96 {
        let snap=c.snapshot().expect("native deduction menu");
        if let Some(menu)=snap.ui.menu.as_ref().filter(|m|m.window_open) {
            let options=menu.layout.vertical_menus.iter().flat_map(|m|m.options.iter()).collect::<Vec<_>>();
            if options.iter().any(|v|v.contains("MOVING MOSS")) {
                for expected in ["DRIFTED SNOW","MOVING MOSS","THE FOOTPATH"] {
                    assert!(options.iter().any(|v|v.contains(expected)),"missing {expected}");
                }
                for _ in 0..index {press(c,GameButton::Down);}
                press(c,GameButton::A);return;
            }
        }
        press(c,GameButton::A);
    }
    panic!("actual grove deduction menu never appeared");
}

#[test]
#[ignore = "requires regional Stillroot Grove pack and isolated Save/Continue directory"]
fn ancient_swamp_three_clues_deduction_refusal_flee_reentry_capture_and_continue() {
    let (root, r, mut c) = setup(&[CHAMPION], false, true);
    talk(&mut c, GameButton::Up);
    choice(&mut c, false);
    finish(&mut c);
    at(&mut c, ROUTE, (58, 22));
    enter(&mut c);
    assert!(!event(&c, READY) && !event(&c, CAUGHT) && !visible(&mut c));
    talk(&mut c, GameButton::Left);
    page(&mut c, "MnAncientFootprintText");
    assert!(!event(&c, FOOTPRINT));
    page(&mut c,"MnCupGroveTimberText");finish(&mut c);
    assert!(event(&c,FOOTPRINT)&&!event(&c,READY)&&!event(&c,CAUGHT));
    assert!(!event(&c,TIMBER)&&!event(&c,MOSS));
    let grove=&r.data().maps[GROVE];
    for (x,y,label) in [(11,17,"MnAncientClue0"),(15,21,"MnAncientClue1"),(20,15,"MnAncientClue2")] {
        assert!(grove.events.bg_events.iter().any(|e|(e.x,e.y,e.script.as_str())==(x,y,label)));
    }
    // Approach the real fallen timber from its south side, not the optional
    // prompt tile east of it. Read the physical object with native A.
    walk(&mut c,&r,(16,18));walk(&mut c,&r,(11,18));
    talk(&mut c,GameButton::Up);page(&mut c,"MnAncientTimberText");
    assert!(!event(&c,TIMBER));page(&mut c,"MnCupGroveMossText");finish(&mut c);
    assert!(event(&c,TIMBER)&&!event(&c,READY)&&!event(&c,MOSS));
    // The mossy stone is on the east pool bank; read from the south face.
    walk(&mut c,&r,(20,18));walk(&mut c,&r,(20,16));
    talk(&mut c,GameButton::Up);page(&mut c,"MnAncientMossText");
    assert!(!event(&c,MOSS));
    page(&mut c,"MnCupGrovePrompt");assert!(event(&c,MOSS)&&!event(&c,READY));
    select_grove_answer(&mut c,0); // drifted snow: deliberately wrong
    super::winona::cinematic_read(&mut c,"MnCupGroveTry",&["against the wind","try again"]);
    assert!(!event(&c,READY)&&!event(&c,CAUGHT));
    talk(&mut c,GameButton::Up);
    page(&mut c,"MnCupGrovePrompt");
    select_grove_answer(&mut c,1); // moving moss; all three clues remain earned
    super::winona::cinematic_read(&mut c,"MnAncientRevealedText",&["VERGLOOM","raised middle trail north","from the south"]);
    assert!(event(&c,FOOTPRINT)&&event(&c,TIMBER)&&event(&c,MOSS)&&event(&c,READY)&&!event(&c,CAUGHT));
    walk(&mut c,&r,(16,16));walk(&mut c,&r,(16,13));
    assert!(visible(&mut c));
    c = save(&mut c, &root, &r, "mire-revealed");
    assert!(visible(&mut c));
    talk(&mut c, GameButton::Up);
    choice(&mut c, false);
    finish(&mut c);
    assert!(!event(&c, CAUGHT) && visible(&mut c));
    encounter(&mut c, &r);
    super::rochester::flee(&mut c);
    assert!(!event(&c, CAUGHT));
    c = save(&mut c, &root, &r, "mire-fled");
    assert!(!visible(&mut c));
    reenter(&mut c);
    assert!(visible(&mut c));
    encounter(&mut c, &r);
    assert!(super::rochester_earned::try_recruit_with_ball(
        &mut c,
        &r,
        "MASTER_BALL"
    ));
    finish(&mut c);
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    let s = c.snapshot().expect("native capture result");
    assert_eq!(s.party.slots.len(), 2);
    assert!(
        s.party
            .slots
            .iter()
            .any(|p| p.pokemon.species.id == "VERGLOOM")
    );
    assert!(
        s.bag
            .balls
            .iter()
            .all(|b| b.item_id != "MASTER_BALL" || b.quantity == 0)
    );
    c = save(&mut c, &root, &r, "mire-captured");
    leave(&mut c);
    enter(&mut c);
    talk(&mut c, GameButton::Left);
    finish(&mut c);
    travel(&mut c, GameButton::Up, GROVE, (16, 13));
    assert!(event(&c, CAUGHT) && !visible(&mut c));
    let continued = c
        .snapshot()
        .expect("captured save after revisiting the clue");
    assert_eq!(
        continued
            .party
            .slots
            .iter()
            .filter(|p| p.pokemon.species.id == "VERGLOOM")
            .count(),
        1
    );
    leave(&mut c);
    assert!(!event(&c, "EVENT_MN_SURVEY_RESTORED"));
}

#[test]
#[ignore = "requires regional Stillroot Grove pack and isolated Save/Continue directory"]
fn ancient_swamp_knockout_and_native_loss_do_not_consume_capture() {
    let (root, r, mut c) = setup(&[CHAMPION, FOOTPRINT, TIMBER, MOSS, READY], false, false);
    enter(&mut c);
    travel(&mut c, GameButton::Up, GROVE, (16, 13));
    assert!(visible(&mut c));
    encounter(&mut c, &r);
    let before = c.snapshot().expect("initial native PP").party.slots[0]
        .pokemon
        .moves
        .clone();
    assert!(super::rochester_earned::try_battle(&mut c, &r, "WILD", ""));
    finish(&mut c);
    let after = c.snapshot().expect("actual native PP spending");
    assert!(after.party.slots[0].pokemon.moves.iter().any(|m| {
        before
            .iter()
            .any(|old| old.name == m.name && m.current_pp < old.current_pp)
    }));
    assert!(!event(&c, CAUGHT) && event(&c, READY) && !visible(&mut c));
    c = save(&mut c, &root, &r, "mire-knockout");
    reenter(&mut c);
    assert!(visible(&mut c) && !event(&c, CAUGHT));
    let (root, r, mut weak) = setup(&[CHAMPION, FOOTPRINT, TIMBER, MOSS, READY], true, false);
    enter(&mut weak);
    travel(&mut weak, GameButton::Up, GROVE, (16, 13));
    encounter(&mut weak, &r);
    assert!(!super::rochester_earned::try_battle(
        &mut weak, &r, "WILD", ""
    ));
    assert!(!event(&weak, CAUGHT) && event(&weak, READY));
    let continued = save(&mut weak, &root, &r, "mire-native-loss");
    assert!(!event(&continued, CAUGHT));
}
