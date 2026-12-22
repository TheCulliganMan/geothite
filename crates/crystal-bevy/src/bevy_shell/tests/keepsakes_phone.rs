//! Isolated local phone fixtures, including direct use of the production inputs.
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;

use super::super::{
    StartMenuOption, VisibleShellController, keepsakes_phone, mark_runtime_snapshot_dirty,
    visible_pokegear_menu_entries, visible_start_menu_options,
};
use super::interior_life::fixture;
use super::winona::press;

pub(super) fn setup() -> Result<VisibleShellController> {
    let path = PathBuf::from(std::env::var("CRYSTAL_KEEPSAKES_PACK")?);
    let root = AssetRoot::new(path.parent().context("parent folder")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let mut c = fixture(&root, &runtime, "MnWinonaStation", (6, 11));
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    for name in ["ENGINE_POKEGEAR", "ENGINE_MAP_CARD", "ENGINE_PHONE_CARD"] {
        flags.set_engine_flag(name, true)?;
    }
    for name in [
        "EVENT_MN_HOME_INTRO",
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_WINONA_CYNDAQUIL",
    ] {
        flags.set_event_flag(name, true)?;
    }
    mark_runtime_snapshot_dirty(&mut c.shell);
    Ok(c)
}

fn check(c: &mut VisibleShellController, name: &str, expected: &str) -> Result<()> {
    let snapshot = c.snapshot()?;
    let data = keepsakes_phone::active(&c.shell)
        .context("phone screen")?
        .render(&snapshot)?;
    let text = visible_pokegear_menu_entries(&snapshot, &c.shell)?.join(" ");
    assert!(text.contains(expected), "{name} => {text}");
    assert_eq!(data.len(), 160 * 144 * 4);
    assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    if let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE") {
        image::save_buffer(
            PathBuf::from(path).join(format!("{name}.png")),
            &data,
            160,
            144,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pause_readout_uses_the_drawn_labels_only_on_the_regional_screen() -> Result<()> {
    use super::super::{start_menu_option_display_label, visible_start_menu_entries};
    let mut c = setup()?;
    press(&mut c, GameButton::Start);
    let entries = visible_start_menu_entries(&c.shell)?.join(" ");
    for label in ["POKEGEAR", "TRAINER", "OPTIONS"] {
        assert!(entries.contains(label), "{entries}");
    }
    let mut s = c.snapshot()?;
    let label = |s: &crystal_runtime::RuntimeShellSnapshot| {
        start_menu_option_display_label(StartMenuOption::Pokemon, s)
    };
    assert_eq!(label(&s), "PARTY");
    s.bug_contest.timer_active = true;
    assert_eq!(label(&s), "#MON");
    s.bug_contest.timer_active = false;
    s.link_session.link_mode = 1;
    assert_eq!(label(&s), "#MON");
    s.link_session.link_mode = 0;
    s.boot.modpack_id.clear();
    assert_eq!(label(&s), "#MON");
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pause_previews_follow_the_snapshot_and_fit_all_rows() -> Result<()> {
    use super::super::northstar_lcd::{GOLD, LAKE, MINT, NIGHT};
    use crystal_core::models::Dv;

    let mut c = setup()?;
    c.shell.shell.add_party_pokemon(
        "KINDLIT",
        8,
        None,
        None,
        "CHRIS",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    let mut s = c.snapshot()?;
    let mut options = visible_start_menu_options(&c.shell, &s);
    // A browser-only Profile row is the densest layout. Keep the controller
    // untouched while inspecting both the native and browser presentations.
    let render = |snapshot: &crystal_runtime::RuntimeShellSnapshot,
                  rows: &[StartMenuOption],
                  option: StartMenuOption,
                  name: &str|
     -> Result<Vec<u8>> {
        let i = rows
            .iter()
            .position(|&row| row == option)
            .context("missing row")?;
        let frame = keepsakes_phone::pause(&c.shell, snapshot, rows, i)?;
        assert_eq!(frame.len(), 160 * 144 * 4);
        assert!(frame.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        if let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE") {
            image::save_buffer(
                PathBuf::from(path).join(format!("pause-{name}.png")),
                &frame,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
        Ok(frame)
    };
    let outings = render(&s, &options, StartMenuOption::Outings, "outings")?;
    if let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE") {
        let native = image::RgbaImage::from_raw(160, 144, outings).context("pause raster")?;
        image::imageops::resize(&native, 960, 864, image::imageops::FilterType::Nearest)
            .save(PathBuf::from(path).join("pause-outings-6x.png"))?;
    }
    let party = render(&s, &options, StartMenuOption::Pokemon, "healthy")?;
    s.party.slots[0].pokemon.hp = 1;
    let low = render(&s, &options, StartMenuOption::Pokemon, "low")?;
    assert_ne!(party, low);
    let meter = (111 * 160 + 4) * 4;
    assert_eq!(low[meter..meter + 3], [255, 143, 120]);
    s.party.slots[0].pokemon.is_egg = true;
    let egg = render(&s, &options, StartMenuOption::Pokemon, "egg")?;
    assert_ne!(low, egg);
    s.party.slots[0].pokemon.is_egg = false;
    if !options.contains(&StartMenuOption::Personalization) {
        let i = options
            .iter()
            .position(|&row| row == StartMenuOption::Options)
            .context("Options")?;
        options.insert(i, StartMenuOption::Personalization);
    }
    assert_eq!(options.len(), 12);
    s.trainer.player_name = "LONG-NAME!".to_owned();
    s.trainer.money = 999_999;
    let spacing = 102 / options.len();
    let top = 15 + (102 - options.len() * spacing) / 2;
    let mut spills = Vec::new();
    for (i, &option) in options.iter().enumerate() {
        let frame = render(&s, &options, option, &format!("row-{i}"))?;
        // A single gold strip spanning the menu column must follow focus.
        for row in 0..options.len() {
            let offset = ((top + row * spacing + 2) * 160 + 97) * 4;
            assert_eq!(frame[offset..offset + 3] == GOLD, row == i);
        }
        // The hint has four pixels of padding before the rule. Mint ink
        // belongs to the preview and footer, never the menu column.
        for y in 80..117 {
            let pixel = |x: usize| &frame[(y * 160 + x) * 4..][..3];
            if (76..80).any(|x| pixel(x) != LAKE)
                || pixel(80) != NIGHT
                || (81..160).any(|x| pixel(x) == MINT)
            {
                spills.push((option, y));
            }
        }
    }
    assert!(spills.is_empty(), "preview outside the left panel: {spills:?}");
    s.boot.modpack_id.push_str("+northstar-grandstand-v1");
    s.overworld.map_name = "MnStateFairgrounds".to_owned();
    let passport = render(&s, &options, StartMenuOption::Journal, "passport")?;
    s.progression
        .active_event_flags
        .insert("EVENT_MN_FAIR_BARN_STAMP".into());
    let stamped = render(&s, &options, StartMenuOption::Journal, "stamped")?;
    assert_ne!(
        passport, stamped,
        "the Journal preview must update on a stamp"
    );
    // Compare the actual glyphs in the preview to the atlas stop. Several
    // interiors share a caught-location ID with a different town or road.
    for (map, stop) in [
        ("MnStateFairgrounds", "STATE FAIR"),
        ("MnSplitRockPokecenter1F", "ROUTE 11"),
        ("MnStaplesStation", "ROUTE 15"),
    ] {
        use super::super::northstar_lcd::{CREAM, Screen};
        s.overworld.map_name = map.into();
        let exit = render(&s, &options, StartMenuOption::Exit, map)?;
        let mut expected = Screen::new(true);
        expected.text(4, 93, stop, CREAM)?;
        for y in 93..100 {
            for x in 4..76 {
                let i = (y * 160 + x) * 4;
                assert_eq!(
                    exit[i..i + 3] == CREAM,
                    expected.pixels[i..i + 3] == CREAM,
                    "{map} should show {stop} at ({x},{y})"
                );
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_field_line_controls_album_topics_and_map() -> Result<()> {
    use GameButton::{A, B, Down, Left, Right, Start};
    let mut c = setup()?;
    let position = c.snapshot()?.overworld;
    press(&mut c, Start);
    let before = c.snapshot()?;
    let index = visible_start_menu_options(&c.shell, &before)
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .context("gear")?;
    for _ in 0..index {
        press(&mut c, Down);
    }
    press(&mut c, A);
    check(&mut c, "book", "MOM")?;
    press(&mut c, A);
    check(&mut c, "call", "KINDLIT")?;
    press(&mut c, Down);
    press(&mut c, A);
    check(&mut c, "reply", "POCKET")?;
    press(&mut c, Left);
    check(&mut c, "history", "CHRIS")?;
    press(&mut c, B);
    press(&mut c, Down);
    press(&mut c, A);
    check(&mut c, "prints", "FIRST IMPRESSIONS")?;
    press(&mut c, Right);
    check(&mut c, "first", "BEFORE I LEFT")?;
    press(&mut c, B);
    press(&mut c, Left);
    assert!(keepsakes_phone::active(&c.shell).is_none());
    press(&mut c, Right);
    check(&mut c, "return", "MOM")?;
    press(&mut c, B);
    c.wait_frames(48)?;
    assert!(!c.shell.pokegear_menu_open);
    assert_eq!(c.snapshot()?.overworld, position);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_all_call_branches_and_album_entries_fit() -> Result<()> {
    let mut c = setup()?;
    let mut snapshot = c.snapshot()?;
    keepsakes_phone::audit(&mut snapshot)
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_incoming_calls_offer_once_per_milestone_and_respect_decline() -> Result<()> {
    use GameButton::{A, B, Down, Start};
    let mut c = setup()?;
    let flags = &mut c.shell.shell.session_mut().state_mut().flags;
    flags.set_event_flag("EVENT_MN_REED_FIRST_MET", true)?;
    flags.set_engine_flag("ENGINE_POKEDEX", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, Start);
    let s = c.snapshot()?;
    let opts = visible_start_menu_options(&c.shell, &s);
    let gear = opts
        .iter()
        .position(|o| *o == StartMenuOption::Pokegear)
        .context("gear")?;
    for i in 0..opts.len() {
        let data = keepsakes_phone::pause(&c.shell, &s, &opts, i)?;
        assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        if i == gear
            && let Some(path) = std::env::var_os("CRYSTAL_KEEPSAKES_CAPTURE")
        {
            image::save_buffer(
                PathBuf::from(path).join("incoming-menu.png"),
                &data,
                160,
                144,
                image::ColorType::Rgba8,
            )?;
        }
    }
    for _ in 0..gear {
        press(&mut c, Down);
    }
    press(&mut c, A);
    check(
        &mut c,
        "incoming",
        "INCOMING CALL OPTIONAL TAMARACK FIELD STN. THE CASE",
    )?;
    check(&mut c, "decline", "A PICK UP B LATER")?;
    press(&mut c, B);
    check(&mut c, "later", "FIELD LINE OPTIONAL")?;
    press(&mut c, A);
    check(&mut c, "callback", "THE CASE")?;
    press(&mut c, B);
    press(&mut c, B);
    c.wait_frames(48)?;
    press(&mut c, A);
    check(&mut c, "no-repeat", "FIELD LINE")?;
    press(&mut c, B);
    c.wait_frames(48)?;
    c.shell
        .shell
        .session_mut()
        .state_mut()
        .flags
        .set_event_flag("EVENT_MN_DELIVERED_ROCHESTER_PARCEL", true)?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, A);
    check(
        &mut c,
        "mom",
        "INCOMING CALL OPTIONAL MOM WINONA FIRST NIGHT",
    )?;
    press(&mut c, A);
    check(&mut c, "answered", "FIRST NIGHT")?;
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK"]
fn keepsakes_real_home_dialogue_owns_art_only_while_open() -> Result<()> {
    use super::super::keepsakes_album::{MEMORIES, visible_scene};
    use super::northstar_ice_lair::page;
    let path = PathBuf::from(std::env::var("CRYSTAL_KEEPSAKES_PACK")?);
    let root = AssetRoot::new(path.parent().context("parent folder")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    for memory in MEMORIES {
        assert!(
            runtime
                .data()
                .maps
                .values()
                .any(|map| map.scripts.contains_key(memory.label)),
            "missing hook {}",
            memory.label
        );
    }
    let mut c = fixture(&root, &runtime, "MnWinonaHome1F", (6, 5));
    press(&mut c, GameButton::Down);
    for (label, scene) in [("MnWHomeIntroText", 0), ("MnWHomeGearReceivedText", 13)] {
        page(&mut c, label);
        let snapshot = c.snapshot()?;
        assert_eq!(visible_scene(&snapshot, &c.shell), Some(scene));
    }
    for _ in 0..16 {
        if !c.snapshot()?.ui.text_window_open {
            break;
        }
        press(&mut c, GameButton::A);
        c.wait_frames(128)?;
    }
    assert!(
        c.snapshot()?
            .progression
            .active_engine_flags
            .contains("ENGINE_PHONE_CARD")
    );
    assert_eq!(visible_scene(&c.snapshot()?, &c.shell), None);
    Ok(())
}

// Focused production controls, no campaign, no account or player save.
#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PACK and a fresh GEAR_PROOF directory"]
fn gear_field_proof() -> Result<()> {
    use super::super::outings;
    use GameButton::*;
    use crystal_core::models::Dv;
    let dir = PathBuf::from(std::env::var("GEAR_PROOF")?);
    std::fs::create_dir_all(&dir)?;
    let frame = |c: &VisibleShellController, name: &str| -> Result<()> {
        let bytes = outings::render(&c.shell).context("outing")?;
        image::save_buffer(
            dir.join(format!("{name}.png")),
            &bytes,
            160,
            144,
            image::ColorType::Rgba8,
        )?;
        eprintln!("{name}: {}", outings::lines(&c.shell).unwrap().1);
        Ok(())
    };
    let phone = |c: &mut VisibleShellController, target: &str| -> Result<()> {
        press(c, Start);
        let snap = c.snapshot()?;
        let n = visible_start_menu_options(&c.shell, &snap)
            .iter()
            .position(|o| *o == StartMenuOption::Pokegear)
            .context("gear row")?;
        for _ in 0..n {
            press(c, Down)
        }
        press(c, A);
        for _ in 0..18 {
            let snap = c.snapshot()?;
            let labels = visible_pokegear_menu_entries(&snap, &c.shell)?.join(" ");
            if labels.contains(&format!(">{target}")) {
                let bytes = keepsakes_phone::active(&c.shell)
                    .context("line")?
                    .render(&snap)?;
                image::save_buffer(
                    dir.join(format!("phone-{target}.png")),
                    &bytes,
                    160,
                    144,
                    image::ColorType::Rgba8,
                )?;
                press(c, A);
                return Ok(());
            }
            press(c, Down);
        }
        anyhow::bail!("no {target}")
    };
    let mut c = setup()?;
    let mut home = fixture(
        &c.shell.asset_root,
        &c.shell.runtime,
        "MnWinonaHome1F",
        (6, 5),
    );
    press(&mut home, Down);
    for label in ["MnWHomeIntroText", "MnWHomeGearReceivedText"] {
        super::northstar_ice_lair::page(&mut home, label);
    }
    super::winona::finish(&mut home);
    phone(&mut home, "OUTINGS")?;
    frame(&home, "first-use")?;
    press(&mut home, A);
    frame(&home, "fresh")?;
    assert!(!home.shell.shell.session().state().northstar.cabin.owned);
    use super::super::northstar_frontier as frontier;
    frontier::open(&mut home.shell, frontier::Entrance::Map);
    assert!(!frontier::active(&home.shell));
    // Enter the unlocked forecast's Daybook and browse up to the two
    // Frontier actions. Neither Medals nor Exchange can open from here.
    for button in [Start, Up, A, B, Right, A] {
        press(&mut home, button);
    }
    assert!(!frontier::active(&home.shell));
    assert!(
        outings::lines(&home.shell)
            .unwrap()
            .1
            .contains("HALL OF FAME")
    );
    press(&mut home, B);
    press(&mut home, B);
    press(&mut home, Left);
    press(&mut home, A);
    frame(&home, "frontier-locked")?;
    assert!(
        outings::lines(&home.shell)
            .unwrap()
            .1
            .contains("HALL OF FAME")
    );
    press(&mut home, B);
    press(&mut home, Start);
    assert!(
        outings::lines(&home.shell)
            .unwrap()
            .1
            .contains("HALL OF FAME")
    );
    press(&mut home, B);
    home.shell
        .shell
        .session_mut()
        .state_mut()
        .hall_of_fame
        .count = 1;
    press(&mut home, A);
    assert!(frontier::active(&home.shell));
    frame(&home, "frontier")?;
    drop(home);
    c.shell
        .shell
        .add_party_pokemon("KINDLIT", 8, None, None, "CHRIS", 1, Dv::default())?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    phone(&mut c, "REMATCHES")?;
    frame(&c, "empty")?;
    press(&mut c, B);
    phone(&mut c, "OUTINGS")?;
    frame(&c, "welcome")?;
    press(&mut c, A);
    frame(&c, "local")?;
    press(&mut c, A);
    frame(&c, "partner")?;
    press(&mut c, Down);
    press(&mut c, Down);
    press(&mut c, A);
    frame(&c, "cook-locked")?;
    assert!(outings::lines(&c.shell).unwrap().1.contains("LOCKED"));
    press(&mut c, B);
    press(&mut c, B);
    for _ in 0..3 {
        press(&mut c, Right)
    }
    press(&mut c, A);
    frame(&c, "locked")?;
    assert!(outings::lines(&c.shell).unwrap().1.contains("LOCKED"));
    press(&mut c, B);
    press(&mut c, Start);
    assert!(outings::lines(&c.shell).unwrap().1.contains("LOCKED"));
    assert_eq!(c.shell.shell.current_map_name(), "MnWinonaStation");
    assert!(!c.shell.shell.session().state().northstar.cabin.owned);
    let r = c.shell.runtime.clone();
    let root = c.shell.asset_root.clone();
    let map = "MnR01C00R00";
    let id = "MN_R01_T01";
    let win = "EVENT_MN_R01_TRAINER_01";
    let room = &r.data().maps[map];
    let npc = room.objects.iter().find(|o| o.script == id).unwrap();
    use crystal_core::world::{map::Direction, session::object_tile_position_checked};
    let tile = object_tile_position_checked(npc).unwrap();
    let facing = match npc
        .sightline_direction_override
        .as_deref()
        .unwrap()
        .to_ascii_uppercase()
        .as_str()
    {
        "LEFT" => Direction::Right,
        "RIGHT" => Direction::Left,
        "DOWN" => Direction::Up,
        "UP" => Direction::Down,
        other => panic!("{other}"),
    };
    let (dx, dy) = facing.delta();
    let mut c = super::interior_life::fixture_at_tile(&root, &r, map, (tile.x - dx, tile.y - dy));
    let (s, w) = c.shell.shell.session_mut().state_and_overworld_mut();
    w.set_player_facing(facing);
    s.overworld = crystal_core::state::OverworldMemory::from_snapshot(&w.snapshot());
    let state = c.shell.shell.session_mut().state_mut();
    for name in ["ENGINE_POKEGEAR", "ENGINE_PHONE_CARD", "ENGINE_MAP_CARD"] {
        state.flags.set_engine_flag(name, true)?;
    }
    state
        .flags
        .set_event_flag("EVENT_MN_STARTER_RECEIVED", true)?;
    c.shell
        .shell
        .add_party_pokemon("BOREALYNX", 48, None, None, "CHRIS", 1, Dv::default())?;
    c.shell
        .shell
        .add_party_pokemon("KINDLIT", 48, None, None, "CHRIS", 1, Dv::default())?;
    mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, A);
    for _ in 0..60 {
        if c.snapshot()?.battle.is_some() {
            break;
        }
        press(&mut c, A)
    }
    assert!(super::rochester_earned::try_battle(&mut c, &r, id, win));
    super::winona::finish(&mut c);
    let talk = c
        .shell
        .shell
        .current_overworld_interaction_checked()?
        .context("Brook")?;
    let state = c.shell.shell.session_mut().state_mut();
    let now = state.pve_wins();
    assert_eq!(
        r.data()
            .resolve_overworld_interaction_dispatch(state, &talk)?
            .unwrap()
            .script,
        id
    );
    assert!(
        state
            .script_runtime
            .memory
            .contains_key("MN_FIELD_LINE_WIN_MN_R01_T01")
    );
    let req = r
        .data()
        .scripted_trainer_battle_request(map, "MnFieldReturn_MN_R01_T01", 3)?;
    assert!(r.data().trainer_battle_start(state, req.clone()).is_err());
    assert!(!r.data().book_field_invitation(state, id));
    let mut stale = state.clone();
    stale
        .script_runtime
        .memory
        .insert("MN_FIELD_LINE_BOOKED".into(), id.into());
    assert!(r.data().trainer_battle_start(&stale, req.clone()).is_err());
    assert_eq!(
        r.data()
            .resolve_overworld_interaction_dispatch(&stale, &talk)?
            .unwrap()
            .script,
        id
    );
    let mut legacy = state.clone();
    legacy
        .script_runtime
        .memory
        .remove("MN_FIELD_LINE_WIN_MN_R01_T01");
    assert_eq!(r.data().field_invitations(&mut legacy)[0].wins_left, 3);
    legacy
        .script_runtime
        .memory
        .insert("GEOTHITE_PVE_WINS".into(), (now + 2).to_string());
    assert!(!r.data().book_field_invitation(&mut legacy, id));
    legacy
        .script_runtime
        .memory
        .insert("GEOTHITE_PVE_WINS".into(), (now + 3).to_string());
    assert!(r.data().book_field_invitation(&mut legacy, id));
    let path = dir.join("gear-test.crystalsave");
    assert!(!path.exists());
    c.save(&path)?;
    c = VisibleShellController::load_save(root.clone(), r.clone(), path.clone(), None)?;
    std::fs::remove_file(&path)?;
    assert_eq!(
        r.data()
            .field_invitations(c.shell.shell.session_mut().state_mut())[0]
            .wins_left,
        3
    );
    phone(&mut c, "REMATCHES")?;
    frame(&c, "cooldown")?;
    press(&mut c, A);
    frame(&c, "too-soon")?;
    press(&mut c, B);
    press(&mut c, B);
    // Simulate a healed team and intervening victories. All Brook fights run live.
    for mon in c
        .shell
        .shell
        .session_mut()
        .state_mut()
        .storage
        .party
        .pokemon
        .iter_mut()
        .flatten()
    {
        mon.hp = mon.max_hp;
    }
    for (badges, name, ace) in [
        (2, "scout", 24),
        (4, "mid", 36),
        (6, "expert", 48),
        (8, "late", 50),
        (9, "master", 52),
        (0, "early", 12),
    ] {
        let s = c.shell.shell.session_mut().state_mut();
        s.script_runtime
            .memory
            .insert("GEOTHITE_PVE_WINS".into(), (now + 3).to_string());
        s.script_runtime
            .memory
            .insert("GEOTHITE_PVE_BATTLES".into(), (now + 3).to_string());
        for (i, b) in s.badges.johto.iter_mut().enumerate() {
            *b = i < badges
        }
        s.hall_of_fame.count = if badges == 9 { 1 } else { 0 };
        for (event, trainer) in [
            ("EVENT_MN_R01_TRAINER_02", "MN_R01_T02"),
            ("EVENT_MN_R02_TRAINER_01", "MN_R02_T01"),
        ] {
            s.flags.set_event_flag(event, badges > 0)?;
            let key = format!("MN_FIELD_LINE_WIN_{trainer}");
            if badges == 0 {
                s.script_runtime.memory.remove(&key);
            } else if trainer == "MN_R01_T02" {
                s.script_runtime.memory.insert(key, now.to_string());
            }
        }
        let invites = r.data().field_invitations(s);
        assert_eq!(invites[0].level, ace);
        assert!(invites[0].ready());
        mark_runtime_snapshot_dirty(&mut c.shell);
        phone(&mut c, "REMATCHES")?;
        frame(&c, name)?;
        if badges == 0 {
            press(&mut c, A);
            frame(&c, "booked")?;
            press(&mut c, A)
        }
        press(&mut c, B);
    }
    press(&mut c, A);
    for _ in 0..50 {
        if super::held_picnic::at_battle_menu(&c) {
            break;
        }
        press(&mut c, A)
    }
    let enemy = c.snapshot()?.battle.context("real rematch")?.enemy_pokemon;
    assert!(enemy.level <= 12);
    c = super::brainerd_guide::capture(c, Some(&dir), "battle.png");
    assert!(super::rochester_earned::try_battle(&mut c, &r, id, win));
    super::winona::finish(&mut c);
    let s = c.shell.shell.session_mut().state_mut();
    assert_eq!(s.pve_wins(), now + 4);
    assert!(!r.data().book_field_invitation(s, id));
    assert!(r.data().trainer_battle_start(s, req.clone()).is_err());
    c.save(&path)?;
    c = VisibleShellController::load_save(root, r.clone(), path.clone(), None)?;
    std::fs::remove_file(&path)?;
    let s = c.shell.shell.session_mut().state_mut();
    assert_eq!(r.data().field_invitations(s)[0].wins_left, 3);
    assert!(!r.data().book_field_invitation(s, id));
    assert!(r.data().trainer_battle_start(s, req).is_err());
    phone(&mut c, "REMATCHES")?;
    frame(&c, "again")?;
    press(&mut c, B);
    // A second interval unlocks a veteran challenge. Check the real enemy level.
    let s = c.shell.shell.session_mut().state_mut();
    s.script_runtime
        .memory
        .insert("GEOTHITE_PVE_WINS".into(), (now + 7).to_string());
    s.script_runtime
        .memory
        .insert("GEOTHITE_PVE_BATTLES".into(), (now + 7).to_string());
    s.badges.johto.fill(true);
    mark_runtime_snapshot_dirty(&mut c.shell);
    phone(&mut c, "REMATCHES")?;
    press(&mut c, A);
    press(&mut c, A);
    press(&mut c, B);
    press(&mut c, A);
    for _ in 0..50 {
        if super::held_picnic::at_battle_menu(&c) {
            break;
        }
        press(&mut c, A)
    }
    let foe = c
        .snapshot()?
        .battle
        .context("veteran rematch")?
        .enemy_pokemon;
    assert!((43..=56).contains(&foe.level));
    let c = super::brainerd_guide::capture(c, Some(&dir), "veteran-battle.png");
    // A local deed cannot be cycled to another town. The established deed
    // remains usable on an older save with no guide or visit markers.
    let mut town = fixture(&c.shell.asset_root, &r, "MnDuluthHillGardenHouse", (8, 4));
    let state = town.shell.shell.session_mut().state_mut();
    state.flags.set_engine_flag("ENGINE_POKEGEAR", true)?;
    state
        .flags
        .set_event_flag("EVENT_MN_DELIVERED_ROCHESTER_PARCEL", true)?;
    state.money = 8000;
    town.shell
        .shell
        .add_party_pokemon("KINDLIT", 8, None, None, "CHRIS", 1, Dv::default())?;
    outings::open(&mut town.shell)?;
    for button in [A, Down, Right, A] {
        press(&mut town, button);
    }
    frame(&town, "deed")?;
    assert!(outings::lines(&town.shell).unwrap().1.contains("DULUTH"));
    for button in [Right, B, A, A] {
        press(&mut town, button);
    }
    let state = town.shell.shell.session().state();
    assert_eq!(state.money, 3800);
    assert!(state.northstar.cabin.owned);
    assert_eq!(state.northstar.cabin.plot, 1);
    let mut old = fixture(&c.shell.asset_root, &r, "MnWinonaStation", (6, 11));
    let before = old.shell.shell.session_mut().state_mut();
    before.flags.set_engine_flag("ENGINE_POKEGEAR", true)?;
    before.northstar.cabin = state.northstar.cabin.clone();
    outings::open(&mut old.shell)?;
    // The forecast is selected without a partner. Move back to the cabin.
    for button in [A, Up, Left, A] {
        press(&mut old, button);
    }
    frame(&old, "owned")?;
    assert!(!outings::lines(&old.shell).unwrap().1.contains("LOCKED"));
    assert_eq!(old.shell.shell.current_map_name(), "MnWinonaStation");
    Ok(())
}
