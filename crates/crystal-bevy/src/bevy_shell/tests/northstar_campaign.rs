//! Continue the earned Winona party through the story without fixture mutations.
use std::path::PathBuf;

use crystal_assets::AssetRoot;
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture::indoor_walk;
use super::super::northstar_earned_gyms;
use super::super::prairie_story::{mankato_arrival, road, try_road_with};
use super::super::rochester::flee;
use super::super::rochester_earned::{checkout, try_battle};
use super::super::winona::{at as location, continue_in_place, load, press, travel};
use super::{VisibleShellController, event, interact, walk_to};

#[path = "northstar_prairie_recruitment.rs"]
mod recruitment;

fn arrival() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_EARNED_SAVE") else {
        return mankato_arrival();
    };
    // Development continuation accepts a real exported checkpoint, never a
    // synthesized state or a save migrated to another pack identity. The default
    // course above earns this state from New Game in the same invocation.
    let (root, r) = load();
    let mut c =
        VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
            .expect("actual earned checkpoint with matching pack identity");
    c.set_runtime_journal_enabled(false);
    assert!(event(&c, "EVENT_MN_DELIVERED_ROCHESTER_PARCEL"));
    assert!(event(&c, "EVENT_MN_GYM_1_DEFEATED"));
    if r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_R3_CONVOY_ACTIVE")
    {
        assert!(
            event(&c, "EVENT_MN_N2_R3_CONVOY_ACTIVE") || event(&c, "EVENT_MN_PRAIRIE_NOTEBOOK")
        );
    } else {
        assert!(event(&c, "EVENT_MN_PRAIRIE_NOTEBOOK"));
    }
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, false, false, false, false, false, false, false]
    );
    assert!(
        c.snapshot()
            .expect("earned arrival")
            .overworld
            .map_name
            .starts_with("MnMankato")
    );
    assert_eq!(c.snapshot().expect("caught partner").party.slots.len(), 2);
    (root, r, c)
}

/// Follow the native R03 north connection into the current city footprint.
/// Repaired Minneapolis is larger than its original 48-tile fixture outline.
pub(super) fn enter_minneapolis(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let source = c.snapshot().expect("R03 departure").overworld;
    assert_eq!(source.map_name, "MnR03C00R00");
    assert_eq!(source.tile.y, 0);
    let connection = r.data().maps[&source.map_name]
        .attributes
        .connections
        .iter()
        .find(|link| link.direction == "north" && link.target_map == "MnMinneapolis")
        .expect("native Minneapolis connection");
    let city = &r.data().maps["MnMinneapolis"];
    let arrival = (
        i16::try_from(i32::from(source.tile.x) - connection.offset * 2).expect("native arrival x"),
        i16::try_from(city.attributes.height * 2 - 1).expect("native arrival y"),
    );
    travel(c, GameButton::Up, "MnMinneapolis", arrival);
    if r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_JO_MET")
        && event(c, "EVENT_MN_N2_CONVOY_LEFT")
        && !event(c, "EVENT_MN_N2_JO_MET")
    {
        super::super::winona::cinematic_read(
            c,
            "MnN2SouthJoStreetText",
            &["ELLIS", "Rail Dispatch", "home"],
        );
        assert!(event(c, "EVENT_MN_N2_JO_MET"));
    }
    travel(
        c,
        GameButton::Up,
        "MnMinneapolis",
        (arrival.0, arrival.1 - 1),
    );
}

fn depart_prairie(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot) {
    if r.data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_R3_CONVOY_ACTIVE")
        && event(c, "EVENT_MN_N2_R3_CONVOY_ACTIVE")
    {
        super::super::winona::finish(c);
        assert!(event(c, "EVENT_MN_N2_CONVOY_LEFT"));
    }
    if c.shell
        .shell
        .session()
        .state()
        .bag
        .quantity(&r.data().items["HM_CUT"])
        == 0
    {
        super::super::earned_route_machines::cut(c, r, root);
    }
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["HM_CUT"]),
        1
    );
    let tail_required = r
        .data()
        .story_event_script_constants
        .global
        .contains_key("EVENT_MN_N2_CONVOY_TAIL_DEFEATED")
        && event(c, "EVENT_MN_N2_CONVOY_LEFT");
    for attempt in 0..4 {
        // The optional Cut recruitment can leave the lead poisoned or fainted.
        // Use real clinic care immediately before pursuing the convoy.
        care(c, r);
        supplies(c, r);
        walk_to(c, r, (24, 2));
        travel(c, GameButton::Up, "MnMankato", (24, 1));
        super::super::winona::finish(c); // Torven's original road potion.
        travel(c, GameButton::Up, "MnR03C00R01", (18, 15));
        if !tail_required || event(c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED") {
            break;
        }
        super::super::winona::finish(c);
        if c.snapshot()
            .expect("native tail outcome")
            .overworld
            .map_name
            == "MnR03C00R01"
            && !event(c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED")
        {
            travel(c, GameButton::Up, "MnR03C00R01", (18, 14));
            super::super::winona::finish(c);
        }
        if event(c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED") {
            continue_in_place(c, root, r, "campaign-earned-convoy-tail");
            break;
        }
        assert_eq!(
            c.snapshot()
                .expect("tail defeat recovery")
                .overworld
                .map_name,
            "MnMankatoPokecenter1F",
            "only a genuine blackout warrants retry"
        );
        println!("earned convoy tail loss attempt {attempt}; retry from actual clinic");
    }
    assert!(!tail_required || event(c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"));
    for attempt in 0..6 {
        // Trainer sight encounters en route may knock out the party. The native
        // route driver returns false after blackout, preserving each win
        // already earned. Re-enter by the actual clinic and road after care.
        let good_rod = c
            .shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["GOOD_ROD"]);
        let mut arrived = good_rod == 1
            || super::river_cities::try_road_with(c, r, (31, 30), |c| {
                super::super::earned_rod_visits::encounter(c, r)
            });
        if arrived && good_rod == 0 {
            super::super::earned_rod_visits::claim(
                c,
                r,
                root,
                "MnRiverValleyFishingGuruHouse",
                "MnR03C00R00",
                "GOOD_ROD",
            );
        }
        if arrived {
            arrived = super::river_cities::try_road_with(c, r, (20, 0), |c| {
                super::super::earned_rod_visits::encounter(c, r)
            });
        }
        if arrived {
            break;
        }
        assert_eq!(
            c.snapshot()
                .expect("actual Route 3 recovery")
                .overworld
                .map_name,
            "MnMankatoPokecenter1F"
        );
        assert!(
            !tail_required || event(c, "EVENT_MN_N2_CONVOY_TAIL_DEFEATED"),
            "route loss must not erase genuine convoy victory"
        );
        println!("earned Route 3 blackout attempt {attempt}; retry after actual clinic care");
        care(c, r);
        supplies(c, r);
        walk_to(c, r, (24, 2));
        travel(c, GameButton::Up, "MnMankato", (24, 1));
        super::super::winona::finish(c);
        travel(c, GameButton::Up, "MnR03C00R01", (18, 15));
    }
    assert_eq!(
        c.snapshot()
            .expect("actual north connection")
            .overworld
            .map_name,
        "MnR03C00R00"
    );
    assert_eq!(
        c.snapshot()
            .expect("actual north connection tile")
            .overworld
            .tile
            .y,
        0
    );
    enter_minneapolis(c, r);
}

fn mankato_clinic_arrival(r: &CrystalRuntime) -> (i16, i16) {
    let warp = r.data().maps["MnMankatoPokecenter1F"]
        .events
        .warps
        .iter()
        .find(|warp| warp.index == 3)
        .expect("Mankato clinic arrival");
    (
        i16::try_from(warp.x).expect("arrival x"),
        i16::try_from(warp.y).expect("arrival y"),
    )
}

fn select_prairie_lead(c: &mut VisibleShellController, species: &str) {
    let slot = c
        .snapshot()
        .expect("earned party")
        .party
        .slots
        .iter()
        .position(|slot| slot.pokemon.species.id == species)
        .unwrap_or_else(|| panic!("earned party does not contain {species}"));
    super::northstar_arc_campaign::switch_lead(c, slot);
}

fn restore_starter_lead(c: &mut VisibleShellController) {
    let starter = super::super::winona::campaign_starter();
    let snapshot = c.snapshot().expect("earned starter family");
    let species = snapshot
        .party
        .slots
        .iter()
        .find(|slot| starter.family.contains(&slot.pokemon.species.id.as_str()))
        .expect("selected starter remains in the carried party")
        .pokemon
        .species
        .id
        .clone();
    select_prairie_lead(c, &species);
}

fn care(c: &mut VisibleShellController, r: &CrystalRuntime) {
    if c.snapshot().expect("care approach").overworld.map_name == "MnMankato" {
        indoor_walk(c, r, (21, 12));
        super::super::winona::enter_room(c, GameButton::Up, "MnMankatoPokecenter1F");
    }
    super::super::rochester_earned::heal_party(c, r);
    assert!(
        c.snapshot()
            .expect("ordinary care")
            .party
            .slots
            .iter()
            .all(|s| {
                s.pokemon.hp == s.pokemon.max_hp
                    && s.pokemon.status.is_none()
                    && s.pokemon
                        .moves
                        .iter()
                        .all(|m| m.current_pp == r.data().moves[&m.name].pp)
            })
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .last_spawn_map_constant
            .as_deref(),
        Some("MN_MANKATO_POKECENTER_1F")
    );
    super::super::rochester_earned::leave_service_room(c, r, "MnMankato");
}

fn supplies(c: &mut VisibleShellController, r: &CrystalRuntime) {
    let money = c.shell.shell.session().state().money;
    let id = if money >= u32::from(r.data().items["SUPER_POTION"].price) {
        "SUPER_POTION"
    } else {
        "POTION"
    };
    let item = &r.data().items[id];
    let owned = c.shell.shell.session().state().bag.quantity(item);
    let quantity =
        (money / u32::from(item.price)).min(u32::from(3_u16.saturating_sub(owned))) as u16;
    if quantity == 0 {
        return;
    }
    indoor_walk(c, r, (33, 22));
    super::super::winona::enter_room(c, GameButton::Up, "MnMankatoMart");
    indoor_walk(c, r, (3, 3));
    press(c, GameButton::Left);
    press(c, GameButton::A);
    checkout(c, r, id, quantity);
    super::super::rochester_earned::leave_service_room(c, r, "MnMankato");
}

pub(super) fn learn_tm(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    item: &str,
    learned: &str,
    forgotten: &str,
) {
    learn_machine_on(c, r, item, learned, forgotten, 0);
}

/// Teach the actual carried machine through Pack and the selected party slot.
pub(super) fn learn_machine_on(
    c: &mut VisibleShellController,
    r: &CrystalRuntime,
    item: &str,
    learned: &str,
    forgotten: &str,
    target_slot: usize,
) {
    let tm = &r.data().items[item];
    let remaining = u16::from(item.starts_with("HM_"));
    assert!(
        c.snapshot()
            .expect("legal native machine recipient")
            .party
            .slots[target_slot]
            .pokemon
            .species
            .tmhm_learnset
            .iter()
            .any(|m| m == learned)
    );
    if c.snapshot().expect("continued learned move").party.slots[target_slot]
        .pokemon
        .moves
        .iter()
        .any(|m| m.name == learned)
    {
        assert_eq!(
            c.shell.shell.session().state().bag.quantity(tm),
            remaining,
            "native machine consumption persists across Continue"
        );
        return;
    }
    assert_eq!(c.shell.shell.session().state().bag.quantity(tm), 1);
    let target_move = c.snapshot().expect("known earned moves").party.slots[target_slot]
        .pokemon
        .moves
        .iter()
        .position(|m| m.name == forgotten)
        .or_else(|| {
            c.snapshot().expect("regional move replacement").party.slots[target_slot]
                .pokemon
                .moves
                .iter()
                .position(|m| r.data().moves[&m.name].power == 0)
        })
        .or_else(|| {
            c.snapshot()
                .expect("deliberate attack replacement")
                .party
                .slots[target_slot]
                .pokemon
                .moves
                .iter()
                .enumerate()
                .filter(|(_, m)| !matches!(m.name.as_str(), "CUT" | "SURF"))
                .min_by_key(|(_, m)| r.data().moves[&m.name].power)
                .map(|(i, _)| i)
        })
        .expect("deliberately selected move to replace");
    let original_moves = c.snapshot().expect("original carried moves").party.slots[target_slot]
        .pokemon
        .moves
        .iter()
        .map(|known| known.name.clone())
        .collect::<Vec<_>>();
    press(c, GameButton::Start);
    let entries = super::super::super::visible_start_menu_entries(&c.shell).expect("native Start");
    let target = entries
        .iter()
        .position(|s| s.trim_start_matches('>').trim() == "PACK")
        .expect("PACK");
    for _ in 0..16 {
        let index = c
            .shell
            .start_menu_cursor
            .as_ref()
            .expect("Start cursor")
            .option_index;
        if index == target {
            break;
        }
        press(
            c,
            if index < target {
                GameButton::Down
            } else {
                GameButton::Up
            },
        );
    }
    press(c, GameButton::A);
    for _ in 0..4 {
        if c.shell.tmhm_cursor.is_some() {
            break;
        }
        press(c, GameButton::Right);
    }
    assert!(c.shell.tmhm_cursor.is_some());
    let machine_index = c
        .snapshot()
        .expect("carried machine pocket")
        .bag
        .tm_hm
        .iter()
        .position(|m| m.item_id == item)
        .expect("actual earned machine");
    for _ in 0..128 {
        let index = c
            .shell
            .tmhm_cursor
            .as_ref()
            .expect("native machine cursor")
            .option_index;
        if index == machine_index {
            break;
        }
        press(
            c,
            if index < machine_index {
                GameButton::Down
            } else {
                GameButton::Up
            },
        );
    }
    for _ in 0..128 {
        if c.snapshot().expect("native machine knowledge").party.slots[target_slot]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == learned)
        {
            break;
        }
        // Read the native pages, select a compatible partner and choose a move.
        let button = if c.shell.pending_tmhm_text_stage.is_some() || c.shell.field_notice.is_some()
        {
            GameButton::A
        } else if c.shell.tmhm_forget_menu_open
            && c.shell.pending_tmhm_text_stage.is_none()
            && c.shell.field_notice.is_none()
        {
            let index = c
                .shell
                .party_move_cursor
                .as_ref()
                .expect("native TM forget cursor")
                .option_index;
            if index < target_move {
                GameButton::Down
            } else if index > target_move {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else if c.shell.field_pack_target_mode
            == Some(super::super::super::FieldPackTargetMode::TmHmPokemon)
        {
            if c.shell.party_cursor < target_slot {
                GameButton::Down
            } else if c.shell.party_cursor > target_slot {
                GameButton::Up
            } else {
                GameButton::A
            }
        } else {
            GameButton::A
        };
        press(c, button);
    }
    assert_eq!(c.shell.shell.session().state().bag.quantity(tm), remaining);
    assert!(
        c.snapshot().expect("native TM learning").party.slots[target_slot]
            .pokemon
            .moves
            .iter()
            .any(|m| m.name == learned)
    );
    let actual_moves = c.snapshot().expect("selected replacement only").party.slots[target_slot]
        .pokemon
        .moves
        .iter()
        .map(|known| known.name.clone())
        .collect::<Vec<_>>();
    let mut expected_moves = original_moves;
    if expected_moves.len() < 4 {
        expected_moves.push(learned.into());
    } else {
        expected_moves[target_move] = learned.into();
    }
    assert_eq!(
        actual_moves, expected_moves,
        "native teaching must replace only the selected move"
    );
    for _ in 0..128 {
        if !super::super::super::has_visible_shell_direction_action(&mut c.shell) {
            break;
        }
        let text = c.shell.pending_tmhm_text_stage.is_some() || c.shell.field_notice.is_some();
        press(c, if text { GameButton::A } else { GameButton::B });
    }
    assert!(!super::super::super::has_visible_shell_direction_action(
        &mut c.shell
    ));
}

fn enter_road(c: &mut VisibleShellController, r: &CrystalRuntime) {
    indoor_walk(c, r, (46, 18));
    travel(c, GameButton::Right, "MnR02C00R00", (0, 30));
}

fn leave_road(c: &mut VisibleShellController, r: &CrystalRuntime) {
    if c.snapshot().expect("road outcome").overworld.map_name == "MnR02C00R00" {
        road(c, r, (0, 30));
        travel(c, GameButton::Left, "MnMankato", (47, 18));
        travel(c, GameButton::Left, "MnMankato", (46, 18));
    } else {
        location(c, "MnMankatoPokecenter1F", mankato_clinic_arrival(r));
    }
}

fn train(c: &mut VisibleShellController, r: &CrystalRuntime, root: &AssetRoot, level: u8) {
    for outing in 0..32 {
        if c.snapshot().expect("earned level").party.slots[0]
            .pokemon
            .level
            >= level
        {
            return;
        }
        care(c, r);
        enter_road(c, r);
        let mut fought = false;
        for step in 0..64 {
            let target = if step % 2 == 0 { (36, 18) } else { (39, 18) };
            let arrived = try_road_with(c, r, target, |c| {
                let s = c.snapshot().expect("training encounter");
                let b = s.battle.as_ref().expect("ordinary wild fight");
                if !fought && b.enemy_pokemon.level <= s.party.slots[0].pokemon.level + 1 {
                    let _ = try_battle(c, r, "WILD", "");
                    fought = true;
                } else {
                    flee(c);
                }
            });
            if !arrived || fought {
                break;
            }
        }
        leave_road(c, r);
        continue_in_place(c, root, r, &format!("campaign-training-{level}-{outing}"));
    }
    assert!(
        c.snapshot().expect("bounded ordinary training").party.slots[0]
            .pokemon
            .level
            >= level
    );
}

#[test]
#[ignore = "live-RNG earned campaign; optional CRYSTAL_NORTHSTAR_EARNED_SAVE must be a genuine Mankato checkpoint"]
fn northstar_campaign_earned_party_wins_prairie_and_reaches_minneapolis() {
    let _ = prairie();
}

pub(super) fn prairie() -> (AssetRoot, CrystalRuntime, VisibleShellController) {
    if let Some(path) = std::env::var_os("CRYSTAL_NORTHSTAR_PRAIRIE_EXIT_SAVE") {
        let (root, r) = load();
        let mut c =
            VisibleShellController::load_save(root.clone(), r.clone(), PathBuf::from(path), None)
                .expect("actual same-pack earned Prairie victory checkpoint");
        c.set_runtime_journal_enabled(false);
        let map = c
            .snapshot()
            .expect("earned Prairie exit")
            .overworld
            .map_name;
        assert!(matches!(
            map.as_str(),
            "MnMankato" | "MnMankatoPokecenter1F"
        ));
        assert_eq!(
            c.shell.shell.session().state().badges.johto,
            [true, true, false, false, false, false, false, false]
        );
        for flag in [
            "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
            "EVENT_MN_GYM_1_DEFEATED",
            "EVENT_MN_REED_ROCHESTER_DEFEATED",
            "EVENT_MN_GYM_2_DEFEATED",
        ] {
            assert!(event(&c, flag), "played checkpoint prerequisite {flag}");
        }
        // This resumes a retained, genuinely played checkpoint. No state,
        // inventory, level, position, flags or RNG are rewritten after load.
        if map == "MnMankatoPokecenter1F" {
            care(&mut c, &r);
        }
        recruitment::cut_partner(&mut c, &r, &root);
        depart_prairie(&mut c, &r, &root);
        continue_in_place(&mut c, &root, &r, "campaign-earned-minneapolis-arrival");
        return (root, r, c);
    }
    let (root, r, mut c) = arrival();
    care(&mut c, &r);
    learn_tm(&mut c, &r, "TM_HEADBUTT", "HEADBUTT", "TACKLE");
    for (tile, facing, id, flag) in [
        (
            (52, 21),
            GameButton::Left,
            "MN_R02_T01",
            "EVENT_MN_R02_TRAINER_01",
        ),
        (
            (24, 19),
            GameButton::Left,
            "MN_R02_T02",
            "EVENT_MN_R02_TRAINER_02",
        ),
        (
            (46, 37),
            GameButton::Right,
            "MN_R02_T03",
            "EVENT_MN_R02_TRAINER_03",
        ),
    ] {
        for attempt in 0..4 {
            if event(&c, flag) {
                break;
            }
            care(&mut c, &r);
            enter_road(&mut c, &r);
            road(&mut c, &r, tile);
            let won = if event(&c, flag) {
                true
            } else {
                press(&mut c, facing);
                press(&mut c, GameButton::A);
                try_battle(&mut c, &r, id, flag)
            };
            leave_road(&mut c, &r);
            continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-{attempt}"));
            if won {
                break;
            }
        }
        assert!(event(&c, flag));
    }
    for id in ["MN_GYM_2_TRAINER_1", "MN_GYM_2_TRAINER_2", "MN_GYM_2"] {
        let flag = format!("EVENT_{id}_DEFEATED");
        if event(&c, &flag) {
            continue;
        }
        if id == "MN_GYM_2" {
            train(
                &mut c,
                &r,
                &root,
                if r.data().maps.contains_key("MnBoundaryIntake") {
                    16
                } else {
                    14
                },
            );
            assert!(
                super::super::winona::campaign_starter().family.contains(
                    &c.snapshot()
                        .expect("native starter progression")
                        .party
                        .slots[0]
                        .pokemon
                        .species
                        .id
                        .as_str()
                )
            );
        }
        for attempt in 0..4 {
            care(&mut c, &r);
            supplies(&mut c, &r);
            let sand_strategy =
                id == "MN_GYM_2" && std::env::var_os("CRYSTAL_PRAIRIE_SAND_STRATEGY").is_some();
            if sand_strategy {
                select_prairie_lead(&mut c, "NIBBIN");
            }
            indoor_walk(&mut c, &r, (10, 12));
            northstar_earned_gyms::enter(&mut c, 2);
            if id == "MN_GYM_2" {
                let snapshot = c.snapshot().expect("earned leader party");
                for slot in snapshot.party.slots {
                    let pokemon = slot.pokemon;
                    eprintln!(
                        "Prairie party: {} level {} HP {}/{} moves {:?}",
                        pokemon.species.id,
                        pokemon.level,
                        pokemon.hp,
                        pokemon.max_hp,
                        pokemon
                            .moves
                            .iter()
                            .map(|m| m.name.as_str())
                            .collect::<Vec<_>>()
                    );
                }
            }
            interact(&mut c, &r, northstar_earned_gyms::opponent(&r, 2, id));
            if try_battle(&mut c, &r, id, &flag) {
                northstar_earned_gyms::leave(&mut c, &r, 2, "MnMankato", (10, 12));
                if id == "MN_GYM_2"
                    && r.data()
                        .story_event_script_constants
                        .global
                        .contains_key("EVENT_MN_N2_R3_CONVOY_ACTIVE")
                    && event(&c, "EVENT_MN_N2_R3_CONVOY_ACTIVE")
                {
                    super::super::winona::cinematic_read(
                        &mut c,
                        "MnN2SouthConvoyDepartureText",
                        &["MINNEAPOLIS", "Route 3", "Rail Dispatch"],
                    );
                    assert!(event(&c, "EVENT_MN_N2_CONVOY_LEFT"));
                }
                if sand_strategy {
                    restore_starter_lead(&mut c);
                }
                continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-win"));
                break;
            }
            location(&mut c, "MnMankatoPokecenter1F", mankato_clinic_arrival(&r));
            assert!(
                !c.shell.shell.session().state().badges.johto[1],
                "a loss cannot award Prairie"
            );
            continue_in_place(&mut c, &root, &r, &format!("campaign-{id}-loss-{attempt}"));
            if sand_strategy {
                restore_starter_lead(&mut c);
            }
            train(&mut c, &r, &root, 14 + attempt);
        }
        assert!(event(&c, &flag));
    }
    assert_eq!(
        c.shell.shell.session().state().badges.johto,
        [true, true, false, false, false, false, false, false]
    );
    assert_eq!(
        c.shell
            .shell
            .session()
            .state()
            .bag
            .quantity(&r.data().items["TM_MUD_SLAP"]),
        1
    );
    recruitment::cut_partner(&mut c, &r, &root);
    depart_prairie(&mut c, &r, &root);
    continue_in_place(&mut c, &root, &r, "campaign-earned-minneapolis-arrival");
    assert!(!event(&c, "EVENT_MN_ICE_ENFORCER_DEFEATED"));
    (root, r, c)
}

#[path = "northstar_machine_replacement.rs"]
mod machine_replacement;
