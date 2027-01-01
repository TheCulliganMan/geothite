//! Controller checks for the passport games. Only the local fair fixture is touched.
use std::path::PathBuf;

use anyhow::Result;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::input::GameButton;
use crystal_core::systems::script_text::ScriptTextBody;
use crystal_runtime::CrystalRuntime;

use super::super::afterglow::{Booth, FLAGS, Game, Round};
use super::super::northstar_journal::Section;
use super::super::{
    StartMenuOption, VisibleShellController, VisibleTrainerCardPage, keepsakes_album,
    visible_start_menu_options, visible_trainer_card_entries,
};
use super::interior_life;
use super::northstar_ice_lair::event;
use super::r10_gallery::continue_save;
use super::winona::press;

fn dialogue_words(body: &ScriptTextBody) -> String {
    body.commands
        .iter()
        .flat_map(|part| &part.args)
        .map(|arg| arg.trim_matches('"'))
        .collect::<Vec<_>>()
        .join(" ")
}

fn open(c: &mut VisibleShellController) -> Result<()> {
    use GameButton::{A, B, Down, Left, Start, Up};
    press(c, Start);
    let snapshot = c.snapshot()?;
    let row = visible_start_menu_options(&c.shell, &snapshot)
        .iter()
        .position(|o| *o == StartMenuOption::Journal)
        .expect("journal");
    for _ in 0..row {
        press(c, Down);
    }
    press(c, A);
    assert_eq!(
        c.shell.trainer_card_page,
        VisibleTrainerCardPage::Journal(Section::Passport)
    );
    let lines = visible_trainer_card_entries(&c.snapshot()?, &c.shell);
    assert!(lines.iter().any(|s| s.contains("DOWN GAMES")));
    press(c, Up);
    let gate_five = c.shell.shell.runtime().data().maps["MnStateFairgrounds"]
        .events
        .warps
        .iter()
        .any(|warp| (warp.x, warp.y) == (92, 70) && warp.target_map == "MN_ST_PAUL");
    assert_eq!(
        current(c).round,
        Round::Guide {
            here: (11, 17),
            stop: 0,
            gate_five,
        }
    );
    press(c, Left);
    assert_eq!(
        current(c).round,
        Round::Guide {
            here: (11, 17),
            stop: if gate_five { 10 } else { 9 },
            gate_five,
        }
    );
    if gate_five {
        let lines = Section::Midway(current(c)).entry(&c.snapshot()?).lines();
        assert!(lines.iter().any(|s| s == "GATE 5 92 / 70"));
        assert!(lines.iter().any(|s| s == "SOUTH TO ST. PAUL"));
    }
    check_frame(c, "guide")?;
    buttons(c, &[A, B]);
    assert_eq!(
        c.shell.trainer_card_page,
        VisibleTrainerCardPage::Journal(Section::Passport)
    );
    press(c, Down);
    assert_eq!(current(c).round, Round::Menu);
    Ok(())
}

fn current(c: &VisibleShellController) -> Game {
    let VisibleTrainerCardPage::Journal(Section::Midway(game)) = c.shell.trainer_card_page else {
        panic!(
            "expected a midway page, got {:?}",
            c.shell.trainer_card_page
        );
    };
    game
}

fn check_frame(c: &mut VisibleShellController, tag: &str) -> Result<()> {
    let entry = Section::Midway(current(c)).entry(&c.snapshot()?);
    let data = entry.render();
    assert_eq!(data.len(), 160 * 144 * 4);
    assert!(data.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
    assert!(entry.lines().iter().any(|s| s.contains("BACK")));
    if let Some(dir) = std::env::var_os("CRYSTAL_AFTERGLOW_CAPTURE") {
        image::save_buffer(
            PathBuf::from(dir).join(format!("{tag}.png")),
            &data,
            160,
            144,
            image::ColorType::Rgba8,
        )?;
    }
    Ok(())
}

fn buttons(c: &mut VisibleShellController, keys: &[GameButton]) {
    for &key in keys {
        press(c, key);
    }
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PACK"]
fn afterglow_controller_plays_each_booth_and_remembers_the_photos() -> Result<()> {
    use GameButton::{A, B, Down, Left, Right, Up};
    let path = PathBuf::from(std::env::var("CRYSTAL_AFTERGLOW_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let host = runtime.data().script_text_body_for_map("MnStateFairgrounds", "MnFairCareHostText")?;
    assert!(dialogue_words(host).contains("Sprout Guild"));
    let mut c = interior_life::fixture(&root, &runtime, "MnFairGrandstand", (5, 10));
    let initial = c.snapshot()?;
    open(&mut c)?;
    check_frame(&mut c, "menu")?;
    buttons(&mut c, &[A, A, B]);
    assert_eq!(current(&c).round, Round::Menu);
    assert!(!event(&c, FLAGS[0]));
    press(&mut c, A);
    check_frame(&mut c, "grill")?;
    buttons(&mut c, &[Up, A, Up, A]);
    assert_eq!(current(&c).round, Round::Photo);
    assert!(event(&c, FLAGS[0]));
    check_frame(&mut c, "win")?;
    buttons(&mut c, &[A, Down, A]);
    assert_eq!(current(&c).booth, Booth::Herd);
    check_frame(&mut c, "barn")?;
    let start = current(&c);
    buttons(&mut c, &[Down, Right, A]);
    assert_eq!(start, current(&c));
    buttons(&mut c, &[Right, Down, Right, Up, Right, Up, Right, Down]);
    assert_eq!(current(&c).round, Round::Photo);
    assert!(event(&c, FLAGS[1]));
    buttons(&mut c, &[B, Down, A, A]);
    assert!(matches!(
        current(&c).round,
        Round::Lens {
            taken: 0,
            miss: true,
            ..
        }
    ));
    check_frame(&mut c, "wheel")?;
    for (x, y) in [(112, 48), (272, 112), (200, 64)] {
        let Round::Lens { x: px, y: py, .. } = current(&c).round else {
            panic!("wheel camera");
        };
        for _ in 0..(px - x).abs() / 8 {
            press(&mut c, if px < x { Right } else { Left });
        }
        for _ in 0..(py - y).abs() / 8 {
            press(&mut c, if py < y { Down } else { Up });
        }
        check_frame(&mut c, &format!("focus{x}"))?;
        press(&mut c, A);
    }
    assert_eq!(current(&c).round, Round::Photo);
    assert!(event(&c, FLAGS[2]));
    buttons(&mut c, &[B, Right, Up, A]);
    assert!(current(&c).gold);
    check_frame(&mut c, "hard")?;
    buttons(
        &mut c,
        &[
            Down, Right, Down, Left, Right, Up, Left, Up, Right, Up, Right, Down, Left, Down,
            Right, Down, Right,
        ],
    );
    assert_eq!(current(&c).round, Round::Photo);
    assert!(event(&c, FLAGS[4]));
    press(&mut c, B);
    check_frame(&mut c, "complete")?;
    buttons(&mut c, &[B, B, B]);
    assert!(!c.shell.trainer_card_open);
    // Closing Start advances the field clock by one frame.
    let returned = c.snapshot()?;
    assert_eq!(initial.overworld.map_name, returned.overworld.map_name);
    assert_eq!(initial.overworld.tile, returned.overworld.tile);
    assert_eq!(initial.overworld.facing, returned.overworld.facing);
    assert_eq!(initial.overworld.mode, returned.overworld.mode);
    assert_eq!(initial.bag, returned.bag);
    c = continue_save(root, runtime, &mut c);
    for flag in [FLAGS[0], FLAGS[1], FLAGS[2], FLAGS[4]] {
        assert!(event(&c, flag));
    }
    let saved = c.snapshot()?;
    let scenes: Vec<_> = keepsakes_album::unlocked(&saved)
        .into_iter()
        .map(|m| m.scene)
        .collect();
    assert_eq!(scenes, [18, 19, 20]);
    open(&mut c)?;
    check_frame(&mut c, "return")?;
    Ok(())
}

// Basin intentionally requires each real attraction, unlike the historical
// Afterglow archive. Verify the controller enters all three native games on
// their grounds rather than accepting a remote launch or just showing artwork.
#[test]
#[ignore = "requires a current Basin archive in CRYSTAL_FAIR_FESTIVAL_PACK"]
fn basin_festival_restores_midway_at_actual_attractions() -> Result<()> {
    use GameButton::{A, B, Down, Left, Right, Start, Up};
    let path = PathBuf::from(std::env::var("CRYSTAL_FAIR_FESTIVAL_PACK")?);
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    // Check the final text after every regional overlay, including the
    // Moorhead shop added after the original fair.
    for (map, label, expected) in [
        ("MnStateFairgrounds", "MnFairCareQuestionText", "Sprout Guild"),
        ("MnStateFairgrounds", "MnFairFourHGuideText", "Sprout Guild"),
        ("MnStateFairgrounds", "MnFairFourHGuideVisit0Text", "our judge"),
        ("MnStateFairgrounds", "MnFairBerryProjectWelcomeText", "Sprout Guild"),
        ("MnStateFairgrounds", "MnFairMazeGuest033Text", "Sprout Guild"),
        ("MnStateFairgrounds", "MnFairCornVendorWelcomeText", "PUFFLARE POP"),
        ("MnStateFairgrounds", "MnFairMazeGuest100Text", "PUFFLARE POPS"),
        ("MnStateFairgrounds", "MnFairMidwaySignText", "RIBBON MIDWAY"),
        ("MnMoorhead", "MN_MOORHEAD_COMMUNITY_STARTSText", "SEVENCAP CO-OP"),
        ("MnWcnMoorheadGrainExchange", "MnWcnMoorheadGrainExchangeTalk0Text", "OATLET EXCHANGE"),
        ("MnMinneapolis", "MN_MP_GRAINEXCHANGE_SIGNText", "MILLSTONE EXCHANGE"),
        ("MnMinneapolis", "MN_MP_SUPPLYCOOP_SIGNText", "INKWHEEL CO-OP"),
        ("MnRochester", "MnRCClinicSignText", "POKEMON CENTER"),
        ("MnWinona", "MnWClinicSignText", "POKEMON CENTER"),
        ("MnMinneapolis", "MN_MP_NORTH_LOOP_VENDORText", "MILLSTONE EXCHANGE"),
        ("MnMinneapolisPrintShop", "MnMPExpansionPrintTakeMissingText", "MILLSTONE"),
        ("MnDuluthBoatClub1F", "MN_DULUTH_X_BOATCLUB_F1_HOSTText", "KEELWING CLUB"),
        ("MnDuluthBoatClub2F", "MN_DULUTH_X_BOATCLUB_F2_HOSTText", "Keelwing crew"),
    ] {
        let body = runtime
            .data()
            .script_text_body_for_map(map, label)?;
        let words = dialogue_words(body);
        assert!(words.contains(expected), "{label}: {words}");
    }
    let snack = &runtime.data().items["FAIR_PRONTO_PUP"];
    assert_eq!(snack.name, "PUFFLARE POP");
    assert_eq!(snack.description, "Spicy corn spiral.\nRestores 30 HP.");
    assert_eq!((snack.price, snack.parameter), (250, 30));
    for room in runtime.data().maps.values().filter(|room| room.id.starts_with("Mn")) {
        for (label, body) in &room.script_text_bodies {
            let text = dialogue_words(body).to_ascii_lowercase();
            let words = text
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>();
            assert!(
                !words.iter().any(|word| matches!(*word, "lions" | "4h" | "fourh"))
                    && !words.windows(2).any(|pair| matches!(
                        pair,
                        ["4" | "four", "h"] | ["grain", "exchange"] | ["pronto", "pup"]
                            | ["mighty", "midway"]
                    ))
                    && !words.windows(4).any(|part| part == ["red", "river", "co", "op"]),
                "{} / {label}: {text}",
                room.id
            );
        }
    }
    let fair = &runtime.data().maps["MnStateFairgrounds"];
    assert_eq!((fair.attributes.width, fair.attributes.height), (48, 36));
    assert!(
        fair.script_vertical_menus
            .values()
            .any(|menu| menu.source_script == "MnFestivalCropA")
    );
    assert!(
        fair.script_vertical_menus
            .values()
            .any(|menu| menu.source_script == "MnFestivalCropB")
    );
    let menu = |c: &mut VisibleShellController| -> Result<()> {
        press(c, Start);
        let snapshot = c.snapshot()?;
        let row = visible_start_menu_options(&c.shell, &snapshot)
            .iter()
            .position(|o| *o == StartMenuOption::Journal)
            .expect("fair journal");
        for _ in 0..row {
            press(c, Down);
        }
        press(c, A);
        assert_eq!(
            c.shell.trainer_card_page,
            VisibleTrainerCardPage::Journal(Section::Passport)
        );
        press(c, Down);
        assert_eq!(current(c).round, Round::Menu);
        Ok(())
    };

    let mut remote = interior_life::fixture(&root, &runtime, "MnStateFairgrounds", (92, 68));
    menu(&mut remote)?;
    press(&mut remote, A);
    assert!(matches!(
        current(&remote).round,
        Round::Guide {
            stop: 3,
            gate_five: true,
            ..
        }
    ));
    assert!(!event(&remote, FLAGS[0]));

    let mut corn = interior_life::fixture(&root, &runtime, "MnStateFairgrounds", (59, 12));
    menu(&mut corn)?;
    buttons(&mut corn, &[A, Up, A, Up, A]);
    assert_eq!(current(&corn).round, Round::Photo);
    assert!(event(&corn, FLAGS[0]));

    let mut hay = interior_life::fixture(&root, &runtime, "MnFairBarn", (5, 5));
    menu(&mut hay)?;
    buttons(
        &mut hay,
        &[Down, A, Right, Down, Right, Up, Right, Up, Right, Down],
    );
    assert_eq!(current(&hay).round, Round::Photo);
    assert!(event(&hay, FLAGS[1]));

    let mut sky = interior_life::fixture(&root, &runtime, "MnStateFairgrounds", (6, 15));
    menu(&mut sky)?;
    buttons(&mut sky, &[Up, A]);
    for (x, y) in [(112, 48), (272, 112), (200, 64)] {
        let Round::Lens { x: px, y: py, .. } = current(&sky).round else {
            panic!("expected the actual giant wheel photo game");
        };
        for _ in 0..(px - x).abs() / 8 {
            press(&mut sky, if px < x { Right } else { Left });
        }
        for _ in 0..(py - y).abs() / 8 {
            press(&mut sky, if py < y { Down } else { Up });
        }
        press(&mut sky, A);
    }
    assert_eq!(current(&sky).round, Round::Photo);
    assert!(event(&sky, FLAGS[2]));
    buttons(&mut sky, &[B, B, B, B]);
    assert_eq!(sky.snapshot()?.overworld.tile.x, 6);
    assert_eq!(sky.snapshot()?.overworld.tile.y, 15);
    Ok(())
}
