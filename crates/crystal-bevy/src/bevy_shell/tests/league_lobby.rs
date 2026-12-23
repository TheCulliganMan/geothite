//! Only the League threshold, its public services and the first chamber's gate.
//! These disposable native sessions never load or write a player save.

#[path = "league_lobby_approach.rs"]
mod approach;
#[path = "league_lobby_legacy.rs"]
mod legacy;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use bevy::prelude::{App, Assets, Image, KeyCode, Mut, Sprite, With};
use crystal_assets::AssetRoot;
use crystal_core::input::GameButton::{A, B, Down, Up};
use crystal_core::models::Dv;
use crystal_core::systems::time::GameDate;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;

use super::super::{
    BevyRuntimeShell, HealMachineWorldSprite, RuntimeBadgeRegion, VisibleShellController,
    mark_runtime_snapshot_dirty,
};
use super::interior_life::{fixture_at_tile, talk};
use super::league_return_trip::in_progress;
use super::minnesota_gyms::walk_to;
use super::northstar_ice_lair::{choice, event, page};
use super::r10_gallery::settle;
use super::winona::{at, press, travel};
use super::{
    clinic_pc_until, integrated_shell_test_app, pokemon_overworld_context_canvas_scaled,
    press_key_for_runtime_hotkey_app, tile_animation_app, workspace_desktop_runtime,
};

const LOBBY: &str = "MnLeagueLobby";
const REGISTRAR: (u16, u16) = (15, 6);
const ACTIVE: &str = "EVENT_MN_LEAGUE_RUN_ACTIVE";
const RESTORED: &str = "EVENT_MN_SURVEY_RESTORED";

fn capture(app: &mut App, dir: &Path, name: &str) {
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None, "{name}");
    assert_eq!(
        shell.shell.snapshot().expect("scene").overworld.map_name,
        LOBBY
    );
    let lcd = app
        .world_mut()
        .resource_scope(|world, images: Mut<Assets<Image>>| {
            pokemon_overworld_context_canvas_scaled(world, &images, 4)
        });
    assert_eq!(lcd.dimensions(), (160, 144));
    lcd.save(dir.join(format!("{name}.png")))
        .expect("native LCD");
    image::imageops::resize(&lcd, 640, 576, image::imageops::FilterType::Nearest)
        .save(dir.join(format!("{name}-4x.png")))
        .expect("player-scale LCD");
}

fn view(mut c: VisibleShellController, dir: &Path, name: &str, hour: u8) -> VisibleShellController {
    let clock = c
        .shell
        .shell
        .update_clock_from_datetime(GameDate::new(2000, 1, 1), hour, 0, 0)
        .expect("fixed capture clock");
    assert_eq!(clock.hour, hour);
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut app = tile_animation_app(c.shell);
    app.update();
    app.update();
    capture(&mut app, dir, name);
    VisibleShellController {
        shell: app
            .world_mut()
            .remove_resource()
            .expect("resume at this counter"),
    }
}

fn enter(root: &AssetRoot, runtime: &CrystalRuntime, lane: i16) -> VisibleShellController {
    let mut c = fixture_at_tile(root, runtime, "MnEly", (25 + lane, 14));
    travel(&mut c, Up, LOBBY, (11 + lane, 17));
    assert_eq!(
        c.snapshot().expect("arrival").overworld.facing,
        Direction::Up
    );
    c
}

fn face_north(c: &mut VisibleShellController, r: &CrystalRuntime, stand: (u16, u16)) {
    walk_to(c, r, stand);
    press(c, Up);
    at(c, LOBBY, (stand.0 as i16, stand.1 as i16));
    assert_eq!(c.snapshot().expect("approach").overworld.facing, Direction::Up);
}

fn registration(root: &AssetRoot, r: &CrystalRuntime, dir: &Path) {
    for (badges, restored, reply) in [
        (7, true, "MnElyMissingBadge8Text"),
        (8, false, "MnElyLookAtItascaText"),
        (8, true, "MnElyRegistrationText"),
    ] {
        let mut c = enter(root, r, 0);
        for slot in 0..badges {
            c.shell
                .shell
                .award_badge(RuntimeBadgeRegion::Johto, slot)
                .expect("badge");
        }
        c.shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(RESTORED, restored)
            .expect("prior survey");
        mark_runtime_snapshot_dirty(&mut c.shell);
        face_north(&mut c, r, REGISTRAR);
        press(&mut c, A);
        page(&mut c, reply);
        if badges < 8 || !restored {
            settle(&mut c, "denied registration");
            at(&mut c, LOBBY, (15, 6));
            assert!(!event(&c, ACTIVE));
            // One denial per lane. The left door must enforce the badge
            // requirement and the right must enforce the survey requirement.
            let x = if badges < 8 { 11 } else { 12 };
            face_north(&mut c, r, (x, 4));
            press(&mut c, A);
            page(&mut c, reply);
            settle(&mut c, "north door refusal");
            at(&mut c, LOBBY, (x as i16, 4));
            assert!(!event(&c, ACTIVE));
            continue;
        }
        c = view(c, dir, "registrar", 12);
        choice(&mut c, false);
        page(&mut c, "MnElyPrepareOutsideText");
        settle(&mut c, "decline");
        assert!(!event(&c, ACTIVE));
        face_north(&mut c, r, REGISTRAR);
        press(&mut c, A);
        choice(&mut c, true);
        settle(&mut c, "registration");
        at(&mut c, "MnLeagueRoom1", (4, 16));
        assert!(event(&c, ACTIVE));
        let state = c.shell.shell.session().state();
        assert_eq!(state.script_runtime.memory["wMnLeagueRun"], "0");
        assert_eq!(
            state.last_spawn_map_constant.as_deref(),
            Some("MN_ELY_POKECENTER_1F")
        );
        walk_to(&mut c, r, (4, 4));
        press(&mut c, Up);
        let gate = c.snapshot().expect("Fern's gate").overworld.tile;
        press(&mut c, Up);
        assert_eq!(c.snapshot().expect("no bypass").overworld.tile, gate);
        walk_to(&mut c, r, (4, 16));
        travel(&mut c, Down, LOBBY, (11, 16));
        assert!(!event(&c, ACTIVE));
        assert!(event(&c, RESTORED));
        // Both door panels offer the same decision as the desk. Each new
        // round trip starts with the inactive run left by the last retreat.
        for x in [11, 12] {
            face_north(&mut c, r, (x, 4));
            if x == 11 {
                c = view(c, dir, "north-door", 12);
            }
            press(&mut c, A);
            page(&mut c, reply);
            assert!(!event(&c, ACTIVE));
            choice(&mut c, true);
            settle(&mut c, "north door admission");
            at(&mut c, "MnLeagueRoom1", (4, 16));
            assert!(event(&c, ACTIVE));
            travel(&mut c, Down, LOBBY, (11, 16));
            assert!(!event(&c, ACTIVE));
        }
        println!("Desk and both north doors enforced registration and admitted a qualified party.");
    }

    // Backtrack from the second chamber with one recorded win. Re-entering
    // Fern's room runs its door callback against the carried progress.
    let mut c = in_progress(root, r, 1, false);
    walk_to(&mut c, r, (4, 16));
    travel(&mut c, Down, "MnLeagueRoom1", (4, 4));
    walk_to(&mut c, r, (4, 3));
    travel(&mut c, Up, "MnLeagueRoom2", (4, 16));
    assert!(event(&c, ACTIVE));
    assert_eq!(
        c.shell.shell.session().state().script_runtime.memory["wMnLeagueRun"],
        "1"
    );
    travel(&mut c, Down, "MnLeagueRoom1", (4, 4));
    walk_to(&mut c, r, (5, 16));
    travel(&mut c, Down, LOBBY, (12, 16));
    assert!(!event(&c, ACTIVE));
    assert_eq!(
        c.shell.shell.session().state().script_runtime.memory["wMnLeagueRun"],
        "0"
    );
    println!("One prior win opened Fern's gate. Right return lane reset the run.");
}

fn buy(mut c: VisibleShellController, r: &CrystalRuntime, dir: &Path) {
    let item = &r.data().items["FULL_RESTORE"];
    let cash = 12_000;
    c.shell.shell.session_mut().state_mut().money = cash;
    mark_runtime_snapshot_dirty(&mut c.shell);
    face_north(&mut c, r, (19, 8));
    c = view(c, dir, "mart-counter", 12);
    press(&mut c, A);
    for _ in 0..24 {
        if c.shell.shop_top_cursor.is_some()
            && c.shell.shop_welcome_seen
            && c.shell.shop_notice.is_none()
        {
            break;
        }
        press(&mut c, A);
    }
    let shop = c
        .snapshot()
        .expect("clerk")
        .pending_shop
        .expect("live Mart");
    assert_eq!(shop.mart_id, "MART_MN_LEAGUE");
    assert_eq!(shop.inventory.len(), 16);
    assert_eq!(shop.inventory[0], "FULL_RESTORE");
    for supply in ["MAX_POTION", "HYPER_POTION", "REVIVE", "FULL_HEAL"] {
        assert!(shop.inventory.iter().any(|id| id == supply), "{supply}");
    }
    press(&mut c, A);
    c = view(c, dir, "mart-buy", 12);
    for _ in 1..shop.inventory.len() {
        press(&mut c, Down);
    }
    assert_eq!(
        c.shell
            .menu_cursor
            .as_ref()
            .expect("Mart stock")
            .option_index,
        shop.inventory.len() - 1
    );
    c = view(c, dir, "mart-supplies", 12);
    for _ in 1..shop.inventory.len() {
        press(&mut c, Up);
    }
    press(&mut c, A);
    assert_eq!(
        c.shell.shop_quantity.as_ref().expect("quantity").item_id,
        "FULL_RESTORE"
    );
    press(&mut c, A);
    assert_eq!(c.shell.shell.session().state().money, cash);
    press(&mut c, A);
    let state = c.shell.shell.session().state();
    assert_eq!(state.money, cash - u32::from(item.price));
    assert_eq!(state.bag.quantity(item), 1);
    println!(
        "Stock {:?}. One Full Restore cost {}.",
        shop.inventory, item.price
    );
    for _ in 0..32 {
        if c.snapshot().expect("shop").pending_shop.is_none() && !c.has_pending_script_work() {
            break;
        }
        press(&mut c, B);
    }
    assert!(c.snapshot().expect("exit").pending_shop.is_none());
    walk_to(&mut c, r, (19, 13));
    assert!(talk(&mut c, (20, 13)).contains("MnLeagueChallengerText"));
    walk_to(&mut c, r, (12, 16));
    travel(&mut c, Down, "MnEly", (26, 14));
}

fn heal(mut c: VisibleShellController, r: &CrystalRuntime, dir: &Path) {
    // Enter the actual counter from the lobby floor. Run the graphical update
    // schedule here so the controller's instant text mode cannot skip the cues.
    walk_to(&mut c, r, (4, 8));
    let state = c.shell.shell.session_mut().state_mut();
    for id in [
        "POUCHID", "KINDLIT", "BIRCHIT", "KNOTLET", "TUGGET", "TAPDUCK",
    ] {
        let mut partner = r
            .data()
            .create_pokemon(id, 10, Dv::default())
            .expect("partner");
        partner.hp = 1;
        partner.moves[0].current_pp = 0;
        assert!(state.storage.party.add_pokemon(partner));
    }
    state.sync_party_from_storage();
    let cash = state.money;
    mark_runtime_snapshot_dirty(&mut c.shell);
    c.shell.pending_audio.clear();
    let mut app = integrated_shell_test_app(c.shell);
    let mut lit = false;
    let mut started = false;
    let mut returned = false;
    for tick in 0..1600 {
        if tick == 2 {
            press_key_for_runtime_hotkey_app(&mut app, KeyCode::ArrowUp);
        } else if tick % 12 == 6 && (!started || lit) {
            press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
        } else {
            app.update();
        }
        let shell = app.world().resource::<BevyRuntimeShell>();
        assert_eq!(shell.last_error, None);
        if let Some(machine) = &shell.visible_heal_machine {
            started = true;
            assert_eq!((machine.kind, machine.party_count), (0, 6));
            if !lit && machine.frame >= 180 {
                assert_eq!(shell.active_music.as_deref(), Some("MUSIC_HEAL"));
                let world = app.world_mut();
                let mut sprites = world.query_filtered::<&Sprite, With<HealMachineWorldSprite>>();
                assert_eq!(sprites.iter(world).count(), 8, "six balls and two lights");
                capture(&mut app, dir, "nurse-healing");
                lit = true;
            }
        } else if lit {
            let ui = shell.shell.snapshot().expect("nurse").ui;
            returned |= ui.text.is_some_and(|t| t.label == "NurseReturnPokemonText");
            if returned && !ui.text_window_open {
                let state = shell.shell.session().state();
                assert_eq!(state.money, cash);
                for p in state.storage.party.pokemon.iter().flatten() {
                    assert_eq!(p.hp, p.max_hp);
                    assert_eq!(p.moves[0].current_pp, r.data().moves[&p.moves[0].name].pp);
                }
                for id in ["SFX_SECOND_PART_OF_ITEMFINDER", "MUSIC_HEAL"] {
                    let (_, source) = shell
                        .audio_source_cache
                        .iter()
                        .find(|(key, _)| key.audio_id == id && !key.looped)
                        .expect("one-shot clinic audio");
                    assert!(!source.samples.is_empty());
                    let channels = usize::from(source.format.channels);
                    println!("{id} decoded {} frames", source.samples.len() / channels);
                }
                println!("Six partners fully healed, PP restored, no charge.");
                return;
            }
        }
    }
    panic!("nurse did not finish: started={started}, lit={lit}, returned={returned}");
}

// Share the immutable pack, never a player's progress or input state.
fn load() -> &'static (AssetRoot, CrystalRuntime, PathBuf) {
    static PACK: OnceLock<(AssetRoot, CrystalRuntime, PathBuf)> = OnceLock::new();
    PACK.get_or_init(|| {
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("regional pack");
        let root = AssetRoot::new(Path::new(&path).parent().expect("pack directory"));
        let runtime = workspace_desktop_runtime(&root);
        let dir = PathBuf::from(std::env::var_os("LEAGUE_LOBBY_REVIEW").expect("image directory"));
        std::fs::create_dir_all(&dir).expect("image directory");
        (root, runtime, dir)
    })
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn doors_and_registration() {
    let (root, r, dir) = load();
    for (lane, light, hour) in [(0, "day", 12), (1, "night", 22)] {
        let mut c = enter(root, r, lane);
        c = view(c, dir, &format!("arrival-{light}"), hour);
        travel(&mut c, Up, LOBBY, (11 + lane, 16));
        c = view(c, dir, &format!("entrance-{light}"), hour);
        face_north(&mut c, r, REGISTRAR);
        c = view(c, dir, &format!("reception-{light}"), hour);
        walk_to(&mut c, r, ((11 + lane) as u16, 16));
        travel(&mut c, Down, "MnEly", (25 + lane, 14));
        println!("{light} entry and exit via lane {lane} reached Ely.");
    }

    registration(root, r, dir);
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn party_terminal() {
    let (root, r, dir) = load();
    let mut c = enter(root, r, 0);
    // The shared PC rejects a visitor without a partner.
    let partner = r
        .data()
        .create_pokemon("BIRCHIT", 12, Dv::default())
        .expect("partner");
    let state = c.shell.shell.session_mut().state_mut();
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    mark_runtime_snapshot_dirty(&mut c.shell);
    face_north(&mut c, r, (1, 10));
    c = view(c, dir, "pc-terminal", 12);
    press(&mut c, A);
    clinic_pc_until(&mut c, |s| {
        s.pc_hub_cursor.is_some()
            && s.special_boundary.is_none()
            && s.pc_notice.is_none()
            && s.field_notice.is_none()
    });
    view(c, dir, "pc-hub", 12);
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn mart_and_challenger() {
    let (root, r, dir) = load();
    buy(enter(root, r, 1), r, dir);
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn healing() {
    let (root, r, dir) = load();
    heal(enter(root, r, 0), r, dir);
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn gatehouse_continue() {
    let (root, r, _) = load();
    legacy::check(root, r);
}

#[cfg(all(feature = "fullscreen-scaling", not(feature = "voxel-view")))]
#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK and LEAGUE_LOBBY_REVIEW"]
fn guide() {
    let (root, r, dir) = load();
    super::overworld_explorer::league_views(root, r, dir).expect("Ely and League guide");
}
