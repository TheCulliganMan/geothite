//! City/party placement is an explicit fixture. Every conversation, choice,
//! exchange and repeat attempt below goes through production controller input.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crystal_assets::{AssetRoot, MapModule, NpcTradeRule, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::super::{
    BevyShellConfig, BevyShellStart, VisiblePcConfirmation, VisibleShellController,
    complete_visible_smoke_player_name_if_needed, initialize_bevy_runtime_shell,
    mark_runtime_snapshot_dirty,
};
use super::super::interior_life::collision;
use super::{continue_save, press};

#[path = "npc_trade_receipts.rs"]
mod receipts;

fn load() -> (AssetRoot, CrystalRuntime) {
    let path = PathBuf::from(
        std::env::var_os("CRYSTAL_CITY_LIFE_PACK")
            .or_else(|| std::env::var_os("CRYSTAL_RENDER_TEST_PACK"))
            .expect("published city population"),
    );
    let root = AssetRoot::new(path.parent().expect("pack parent"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path).expect("verified population"),
    )
    .expect("population runtime");
    (root, runtime)
}

fn fixture(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    map: &str,
    x: u16,
    y: u16,
) -> VisibleShellController {
    let mut c = VisibleShellController {
        shell: initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime
                    .title_new_game_spawn_identifier()
                    .expect("original HOME"),
                map_name: map.into(),
                tile_x: x as i16,
                tile_y: y as i16,
            },
            BevyShellConfig {
                smoke_player_name: Some("CHRIS".into()),
                ..Default::default()
            },
        )
        .expect("explicit local city fixture"),
    };
    complete_visible_smoke_player_name_if_needed(&mut c.shell, Some("CHRIS")).expect("name");
    // A deterministic divider is explicit fixture setup. NPC positions and
    // movement after setup are controlled solely by production input/clock.
    *c.shell.shell.session_mut().divider_mut_for_tests() =
        crystal_core::random::RuntimeDividerSource::replay(
            (0..65536)
                .scan(0x9e3779b9_u32, |state, _| {
                    *state ^= *state << 13;
                    *state ^= *state >> 17;
                    *state ^= *state << 5;
                    Some((*state >> 16) as u8)
                })
                .collect::<Vec<_>>(),
        );
    c
}

fn talk(c: &mut VisibleShellController) {
    press(c, GameButton::A);
    for _ in 0..128 {
        if c.shell.pc_confirmation.is_some() {
            return;
        }
        press(c, GameButton::A);
    }
    let snapshot = c.snapshot().expect("stalled trade");
    panic!(
        "{} trader did not offer confirmation: text={:?} boundary={:?} notice={:?} pending={} position={:?}",
        snapshot.overworld.map_name,
        snapshot.ui.text.as_ref().map(|t| &t.label),
        c.shell.special_boundary.as_ref().map(|b| &b.label),
        c.shell.pc_notice,
        c.has_pending_script_work(),
        snapshot.overworld.tile
    );
}

fn idle(c: &mut VisibleShellController) {
    for _ in 0..128 {
        assert!(
            c.shell.pc_confirmation.is_none(),
            "a choice must receive explicit input"
        );
        let snapshot = c.snapshot().expect("trade result/dialogue");
        if !snapshot.ui.text_window_open
            && !c.has_pending_script_work()
            && c.shell.field_notice.is_none()
            && c.shell.pc_notice.is_none()
            && c.shell.special_boundary.is_none()
            && c.shell.battle_messages.is_empty()
            && !c.shell.party_menu_open
        {
            assert_eq!(
                c.shell.shell.session().state().joypad.h_joy_down,
                0,
                "the closing A must be released before another conversation"
            );
            return;
        }
        press(c, GameButton::A);
    }
    panic!("local dialogue did not release its input owner");
}

struct Trader<'a> {
    map: &'a MapModule,
    script: &'a str,
    id: &'a String,
    rule: &'a NpcTradeRule,
}

fn traders(runtime: &CrystalRuntime) -> impl Iterator<Item = Trader<'_>> {
    let data = runtime.data();
    data.maps
        .values()
        .filter(|map| map.id.starts_with("Mn"))
        .flat_map(move |map| {
            map.script_runtime_commands
                .iter()
                .filter(|cmd| cmd.command == "trade")
                .map(move |cmd| {
                    let id = cmd.args.first().expect("trade id");
                    let rule = &data.npc_trades[id];
                    for species in [&rule.requested_species, &rule.offered_species] {
                        assert!(
                            data.minnesota_dex_members().any(|s| s == species.as_str()),
                            "{id} references nonregional {species}"
                        );
                    }
                    Trader {
                        map,
                        script: &cmd.source_script,
                        id,
                        rule,
                    }
                })
        })
}

fn check_trade(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    trader: Trader<'_>,
    review: Option<&Path>,
) {
    let Trader {
        map,
        script,
        id,
        rule,
    } = trader;
    let actor = map
        .objects
        .iter()
        .find(|o| o.script == script)
        .expect("live trader");
    let (x, y) = (actor.x as i16, actor.y as i16);
    let mut positions = [
        (x, y + 1, GameButton::Up, "DOWN"),
        (x - 1, y, GameButton::Right, "LEFT"),
        (x + 1, y, GameButton::Left, "RIGHT"),
        (x, y - 1, GameButton::Down, "UP"),
    ];
    positions.sort_by_key(|&(_, _, _, direction)| !actor.spritemovedata.ends_with(direction));
    let (tx, ty, facing, _) = positions
        .into_iter()
        .find(|&(tx, ty, _, _)| {
            collision(runtime, map, (tx, ty)) == Some("FLOOR")
                && !map.objects.iter().any(|o| (o.x as i16, o.y as i16) == (tx, ty))
        })
        .expect("walkable tile beside trader");
    let mut c = fixture(root, runtime, &map.id, tx as u16, ty as u16);
    let requested = rule.requested_species.as_str();
    let mut others = runtime
        .data()
        .minnesota_dex_members()
        .filter(|&species| species != requested && species != rule.offered_species.as_str());
    let first = others.next().expect("unrelated regional partner");
    c.shell
        .shell
        .add_party_pokemon(first, 18, None, None, "CHRIS", 1, Dv::default())
        .expect("initial party without a match");
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, facing);
    let pos = c.snapshot().expect("actor collision").overworld.tile;
    assert_eq!((pos.x, pos.y), (tx, ty));
    let no_match = c.snapshot().expect("no eligible partner").party;
    talk(&mut c);
    if let Some(directory) = review {
        c = receipts::no_match(c, directory);
    }
    press(&mut c, GameButton::A);
    assert!(!c.shell.party_menu_open);
    assert!(
        c.shell.pc_notice.as_ref().expect("no match advice")
            .contains(&requested.replace('_', " "))
    );
    idle(&mut c);
    assert_eq!(c.snapshot().expect("no exchange").party, no_match);

    // A spare match of a different level makes both incorrect selection and
    // an accidental second exchange after Continue observable.
    let attack = if rule.gender_requirement == "TRADE_GENDER_MALE" {
        15
    } else {
        0
    };
    if let Some(directory) = review {
        let mut solo = fixture(root, runtime, &map.id, tx as u16, ty as u16);
        solo.shell.shell.add_party_pokemon(
            requested, 17, None, None, "CHRIS", 1, Dv::from_non_hp(attack, 10, 10, 10),
        ).expect("single eligible partner");
        mark_runtime_snapshot_dirty(&mut solo.shell);
        press(&mut solo, facing);
        talk(&mut solo);
        let mut solo = receipts::only_partner(solo, directory);
        idle(&mut solo);
        let snapshot = solo.snapshot().expect("single partner exchanged");
        assert_eq!(snapshot.party.slots.len(), 1);
        assert_eq!(snapshot.party.slots[0].pokemon.species.id, rule.offered_species);
        assert_eq!(snapshot.party.slots[0].pokemon.level, 17);
        assert!(snapshot.script_events.completed_trades.contains(id));
    }
    for (species, level) in [(requested, 20), (requested, 26)]
        .into_iter()
        .chain(others.take(3).map(|s| (s, 18)))
    {
        let held = (level == 20).then(|| "BERRY".to_owned());
        c.shell
            .shell
            .add_party_pokemon(
                species,
                level,
                held,
                None,
                "CHRIS",
                1,
                Dv::from_non_hp(attack, 10, 10, 10),
            )
            .expect("complete regional trade party");
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    let original = c.snapshot().expect("before offer").party;
    assert_eq!(original.slots.len(), 6);

    talk(&mut c);
    press(&mut c, GameButton::B);
    idle(&mut c);
    assert_eq!(c.snapshot().expect("declined offer").party, original);

    talk(&mut c);
    press(&mut c, GameButton::A);
    assert!(c.shell.party_menu_open);
    assert_eq!(c.shell.party_cursor, 1);
    press(&mut c, GameButton::Up);
    assert_eq!(c.shell.party_cursor, 0);
    press(&mut c, GameButton::A);
    assert!(c.shell.party_menu_open, "wrong species must allow reselection");
    assert!(c.shell.pc_confirmation.is_none());
    press(&mut c, GameButton::B);
    idle(&mut c);
    assert_eq!(c.snapshot().expect("cancelled selector").party, original);

    for decline in [GameButton::B, GameButton::A] {
        talk(&mut c);
        select_match(&mut c);
        press(&mut c, decline);
        assert!(c.shell.pc_notice.is_some());
        idle(&mut c);
        let snapshot = c.snapshot().expect("declined exchange");
        assert_eq!(snapshot.party, original);
        assert!(!snapshot.script_events.completed_trades.contains(id));
    }

    talk(&mut c);
    if let Some(directory) = review {
        c = receipts::exchange(c, directory);
    } else {
        select_match(&mut c);
        assert_eq!(c.snapshot().expect("pending confirmation").party, original);
        press(&mut c, GameButton::Up);
        press(&mut c, GameButton::A);
        assert_eq!(
            c.shell.special_boundary.as_ref().map(|b| b.label.as_str()),
            Some("MnNpcTradeReveal")
        );
        let committed = c.snapshot().expect("committed");
        assert!(committed.script_events.completed_trades.contains(id));
        if receipts::frame(&c.shell) < 264 {
            press(&mut c, GameButton::B);
        }
        assert_eq!(receipts::frame(&c.shell), 264);
        press(&mut c, GameButton::A);
    }
    assert!(c.shell.npc_trade_reveal.is_none());
    idle(&mut c);
    let traded = c.snapshot().expect("native exchange");
    assert!(traded.script_events.completed_trades.contains(id));
    assert_eq!(traded.party.slots.len(), 6);
    for (slot, original_index) in [0, 2, 3, 4, 5].into_iter().enumerate() {
        assert_eq!(
            traded.party.slots[slot].pokemon,
            original.slots[original_index].pokemon
        );
    }
    let received = &traded.party.slots[5].pokemon;
    assert_eq!(received.species.id, rule.offered_species);
    assert_eq!(received.level, original.slots[1].pokemon.level);
    assert_eq!(received.nickname, rule.nickname);
    assert_eq!(received.original_trainer_name, rule.original_trainer_name);
    assert_eq!(received.original_trainer_id, rule.original_trainer_id);
    let held = match rule.held_item.as_str() {
        "" | "NO_ITEM" => None,
        item => Some(item),
    };
    assert_eq!(received.item.as_deref(), held);
    assert!(traded.progression.pokedex_seen_species.contains(&received.species.id));
    assert!(traded.progression.pokedex_caught_species.contains(&received.species.id));

    let mut c = continue_save(&mut c, root, runtime);
    press(&mut c, facing);
    press(&mut c, GameButton::A);
    idle(&mut c);
    let repeat = c.snapshot().expect("once-only after Continue");
    assert_eq!(repeat.party, traded.party);
    assert_eq!(repeat.script_events.completed_trades, traded.script_events.completed_trades);
    assert!(repeat.progression.pokedex_caught_species.contains(&received.species.id));
}

fn select_match(c: &mut VisibleShellController) {
    press(c, GameButton::A);
    assert!(c.shell.party_menu_open);
    assert_eq!(c.shell.party_cursor, 1);
    press(c, GameButton::A);
    assert!(matches!(
        c.shell.pc_confirmation.as_ref(),
        Some(VisiblePcConfirmation::NpcTradeExchange(_))
    ));
    let cursor = c.shell.yes_no_cursor.as_ref().expect("default No");
    assert_eq!(cursor.option_index, 1);
    assert!(c.shell.pc_notice.as_ref().expect("trade summary").contains("BERRY"));
}

#[test]
#[ignore = "requires CRYSTAL_CITY_LIFE_PACK published external population pack"]
fn city_life_trades_decline_reject_cancel_exchange_and_persist_in_every_city() {
    let (root, runtime) = load();
    let mut cities = BTreeSet::new();
    for trader in traders(&runtime) {
        cities.insert(&trader.map.id);
        check_trade(&root, &runtime, trader, None);
    }
    assert!(cities.len() >= 14);
}

#[test]
#[ignore = "requires an external Minnesota trade pack and NPC_TRADE_REVIEW output directory"]
fn northstar_npc_trade_receipts() {
    let (root, runtime) = load();
    let directory = PathBuf::from(std::env::var_os("NPC_TRADE_REVIEW").expect("output directory"));
    std::fs::create_dir_all(&directory).expect("create trade review directory");
    let trader = traders(&runtime)
        .find(|t| t.id == "NPC_TRADE_MN_WINONA")
        .or_else(|| traders(&runtime).next())
        .expect("installed Minnesota trade");
    eprintln!("{} on {} via {}", trader.id, trader.map.id, trader.script);
    check_trade(&root, &runtime, trader, Some(&directory));
}

#[test]
#[ignore = "requires CRYSTAL_CITY_LIFE_PACK published external population pack"]
fn city_life_local_dialogue_owns_input_and_walkers_move_within_authored_lanes() {
    let (root, runtime) = load();
    let source = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../planning/minnesota/city-life.json"),
    )
    .expect("population source");
    let source: Value = serde_json::from_str(&source).expect("population contract");
    for city in source["cities"].as_array().expect("cities") {
        let name = city["map"].as_str().expect("city");
        let Some(map) = runtime.data().maps.get(name) else {
            continue;
        };
        eprintln!("{name}: local speech and walking");
        for actor in city["actors"].as_array().expect("cast").iter().skip(1) {
            let id = actor["id"].as_str().expect("resident");
            let object = map
                .objects
                .iter()
                .find(|o| o.script == id)
                .expect("installed resident");
            let positions = [
                (object.x, object.y + 1, GameButton::Up),
                (object.x + 1, object.y, GameButton::Left),
                (object.x - 1, object.y, GameButton::Right),
                (object.x, object.y - 1, GameButton::Down),
            ];
            let (x, y, face) = positions
                .into_iter()
                .find(|&(x, y, _)| {
                    let block = map.blocks[usize::from(y / 2) * usize::from(map.attributes.width)
                        + usize::from(x / 2)];
                    runtime.data().tilesets[&map.attributes.tileset_name].collision
                        [&format!("{block:02x}")][usize::from(y % 2 * 2 + x % 2)]
                        == "FLOOR"
                        && !map.objects.iter().any(|o| o.x == x && o.y == y)
                        && !map.events.warps.iter().any(|w| w.x == x && w.y == y)
                        && !map.events.coord_events.iter().any(|e| e.x == x && e.y == y)
                })
                .expect("safe neighbor for local fixture");
            let mut c = fixture(&root, &runtime, name, x, y);
            if actor["movement"] == "stand" {
                press(&mut c, face);
                press(&mut c, GameButton::A);
                let snapshot = c.snapshot().expect("local dialogue");
                assert_eq!(
                    snapshot.ui.text.as_ref().map(|t| t.label.as_str()),
                    Some(format!("{id}Text").as_str()),
                    "{id}"
                );
                let at = snapshot.overworld.tile;
                press(&mut c, GameButton::Left);
                assert_eq!(
                    c.snapshot().expect("text owns input").overworld.tile,
                    at,
                    "{id}"
                );
                idle(&mut c);
            } else {
                let mut seen =
                    std::collections::BTreeSet::from([(object.x as i16, object.y as i16)]);
                for frame in 0..256 {
                    c.wait_frames(1).expect("native NPC clock");
                    let tile = c
                        .shell
                        .shell
                        .session()
                        .overworld()
                        .object_runtime_tile_by_id(id)
                        .expect("live walker");
                    assert!(
                        tile.x.abs_diff(object.x as i16) <= object.move_range_x.saturating_sub(1)
                            && tile.y.abs_diff(object.y as i16)
                                <= object.move_range_y.saturating_sub(1),
                        "{id} left its lane"
                    );
                    seen.insert((tile.x, tile.y));
                    if frame >= 32 && seen.len() > 1 {
                        break;
                    }
                }
                assert!(seen.len() > 1, "{id} must actually walk");
            }
        }
    }
}
