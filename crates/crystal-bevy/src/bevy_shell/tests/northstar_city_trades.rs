//! Each trader is approached from the public entrance with just one partner.
//! No NPC, completed trade or script cursor is injected into the fixture.
use std::collections::BTreeSet;
use std::path::PathBuf;

use crystal_assets::{AssetRoot, MapModule, NpcTradeRule, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::models::Dv;
use crystal_runtime::CrystalRuntime;

use super::super::super::{
    PendingScriptPartySelection, VisiblePcConfirmation, VisibleShellController,
    mark_runtime_snapshot_dirty,
};
use super::super::interior_life::{fixture, target_name, travel};
use super::super::minneapolis::capture;
use super::super::native_city_ports::city_port;
use super::super::winona::{at, travel as step_through};
use super::{Point, continue_save, interact, press, walk_to};

type Tile = (i16, i16);

struct Approach {
    city: String,
    outside: Tile,
    inside: Tile,
}

impl Approach {
    fn for_map(runtime: &CrystalRuntime, map: &MapModule) -> Self {
        // The park's west road and the shelter doorstep are on the traders'
        // maps already, so there is no entrance warp to follow.
        let outdoor = match map.id.as_str() {
            "MnMilleLacs" => Some((0, 13)),
            "MnBoundaryWaters" => Some((43, 20)),
            _ => None,
        };
        if let Some(tile) = outdoor {
            return Self {
                city: map.id.clone(),
                outside: tile,
                inside: tile,
            };
        }
        let exit = map.events.warps.first().expect("public exit");
        let city = target_name(runtime, &exit.target_map_constant);
        // Grand Marais indexes the door and the exit carpet themselves.
        // Its native warp automatically steps off each one on arrival.
        let (outside, inside) = if map.id == "MnGrandMaraisPokecenter" {
            ((15, 10), (3, 6))
        } else {
            city_port(runtime, &city, &map.id)
        };
        Self {
            city,
            outside,
            inside,
        }
    }

    fn enter(&self, c: &mut VisibleShellController, room: &str) {
        let direction = if room == "MnItascaGatehouse" {
            GameButton::Right
        } else {
            GameButton::Up
        };
        step_through(c, direction, room, self.inside);
    }

    fn leave(&self, c: &mut VisibleShellController, runtime: &CrystalRuntime, room: &str) {
        if self.city == room || room == "MnItascaGatehouse" {
            walk_to(c, runtime, (self.inside.0 as u16, self.inside.1 as u16));
            if room == "MnItascaGatehouse" {
                step_through(c, GameButton::Left, &self.city, self.outside);
            }
        } else {
            travel(c, runtime, &self.city);
        }
        at(c, &self.city, self.outside);
    }
}

fn offer(c: &mut VisibleShellController, id: &str, rule: &NpcTradeRule) {
    for _ in 0..64 {
        if let Some(choice) = &c.shell.pc_confirmation {
            assert!(matches!(
                choice,
                VisiblePcConfirmation::NpcTrade(PendingScriptPartySelection::NpcTrade {
                    trade_id, ..
                }) if trade_id == id
            ));
            let notice = c.shell.pc_notice.as_deref().expect("visible trade terms");
            for species in [&rule.requested_species, &rule.offered_species] {
                assert!(notice.contains(&species.replace('_', " ")), "{id}: {notice}");
            }
            return;
        }
        press(c, GameButton::A);
    }
    panic!("{id} did not offer a trade");
}

fn finish(c: &mut VisibleShellController, id: &str) {
    for _ in 0..128 {
        assert!(c.shell.pc_confirmation.is_none(), "{id} unexpected choice");
        assert!(!c.shell.party_menu_open, "{id} unexpected party selector");
        let s = c.snapshot().expect("trade dialogue");
        assert!(s.battle.is_none());
        if !s.ui.text_window_open
            && !c.has_pending_script_work()
            && c.shell.pc_notice.is_none()
            && c.shell.field_notice.is_none()
            && c.shell.special_boundary.is_none()
            && c.shell.battle_messages.is_empty()
        {
            return;
        }
        press(c, GameButton::A);
    }
    panic!("{id} did not return control");
}

fn exchange(
    root: &AssetRoot,
    runtime: &CrystalRuntime,
    map: &MapModule,
    actor: Point,
    id: &str,
    rule: &NpcTradeRule,
) -> String {
    let route = Approach::for_map(runtime, map);
    let mut c = fixture(root, runtime, &route.city, route.outside);
    let attack = if rule.gender_requirement == "TRADE_GENDER_MALE" {
        15
    } else {
        0
    };
    c.shell
        .shell
        .add_party_pokemon(
            &rule.requested_species,
            23,
            None,
            None,
            "CHRIS",
            1,
            Dv::from_non_hp(attack, 8, 8, 8),
        )
        .expect("sole regional partner");
    mark_runtime_snapshot_dirty(&mut c.shell);
    route.enter(&mut c, &map.id);
    interact(&mut c, runtime, actor);
    offer(&mut c, id, rule);
    c = capture(c, "CRYSTAL_TRADE_CAPTURE", &format!("{id}-offer")).expect("native offer");
    let original = c.snapshot().expect("before exchange").party;
    assert_eq!(original.slots.len(), 1);
    press(&mut c, GameButton::A);
    assert!(c.shell.party_menu_open);
    assert_eq!(c.shell.party_cursor, 0);
    press(&mut c, GameButton::A);
    assert_eq!(c.snapshot().expect("selected").party, original);
    if c.shell.pc_confirmation.is_some() {
        let cursor = c.shell.yes_no_cursor.as_ref().expect("default No");
        assert_eq!(cursor.option_index, 1);
        press(&mut c, GameButton::Up);
        press(&mut c, GameButton::A);
    }
    finish(&mut c, id);
    let traded = c.snapshot().expect("sole partner exchanged");
    assert_eq!(traded.script_events.completed_trades.as_slice(), [id]);
    assert_eq!(traded.party.slots.len(), 1);
    let received = &traded.party.slots[0].pokemon;
    assert_eq!(received.species.id, rule.offered_species);
    assert_eq!(received.level, original.slots[0].pokemon.level);
    assert_eq!(received.nickname, rule.nickname);
    assert_eq!(received.original_trainer_id, rule.original_trainer_id);
    assert_eq!(received.original_trainer_name, rule.original_trainer_name);

    let mut c = continue_save(&mut c, root, runtime);
    let saved = c.snapshot().expect("saved trade");
    assert_eq!(saved.script_events.completed_trades.as_slice(), [id]);
    interact(&mut c, runtime, actor);
    finish(&mut c, id);
    let repeated = c.snapshot().expect("return visit");
    assert_eq!(repeated.party, traded.party);
    assert_eq!(repeated.script_events.completed_trades.as_slice(), [id]);
    route.leave(&mut c, runtime, &map.id);
    route.city
}

#[test]
#[ignore = "requires CRYSTAL_CITY_LIFE_PACK, optional CRYSTAL_TRADE_CAPTURE directory"]
fn northstar_city_trades_native_offers_and_continue() {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_CITY_LIFE_PACK").expect("external pack"));
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path).expect("verified pack"),
    )
    .expect("Northstar runtime");
    let data = runtime.data();
    let expected = data
        .npc_trades
        .keys()
        .filter(|id| id.starts_with("NPC_TRADE_MN_"))
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), 23);
    let mut visited = BTreeSet::new();
    let mut cities = BTreeSet::new();
    for map in data.maps.values().filter(|m| m.id.starts_with("Mn")) {
        for cmd in map
            .script_runtime_commands
            .iter()
            .filter(|cmd| cmd.command == "trade")
        {
            let [id] = cmd.args.as_slice() else {
                panic!("{} trade must have one ID", map.id);
            };
            assert!(expected.contains(id.as_str()), "unexpected {id}");
            assert!(visited.insert(id.as_str()), "duplicate trade script {id}");
            let mut actors = map.objects.iter().filter(|o| o.script == cmd.source_script);
            let actor = actors.next().expect("resident owning the trade");
            assert!(actors.next().is_none(), "multiple residents share {id}");
            eprintln!("{} {id} at ({}, {})", map.id, actor.x, actor.y);
            cities.insert(exchange(
                &root,
                &runtime,
                map,
                (actor.x, actor.y),
                id,
                &data.npc_trades[id],
            ));
        }
    }
    assert_eq!(visited, expected);
    assert_eq!(cities.len(), 20);
}
