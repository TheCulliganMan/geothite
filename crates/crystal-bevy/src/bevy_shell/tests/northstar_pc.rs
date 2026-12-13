//! Disposable LCD fixtures for the regional PC, with no campaign or save file.
use std::path::PathBuf;

use anyhow::Result;
use bevy::ecs::world::CommandQueue;
use bevy::prelude::{Assets, Commands, Image, World};
use crystal_core::input::GameButton;
use crystal_core::input::GameButton::{A, B, Down, Right, Up};
use crystal_core::models::Dv;
use crystal_core::models::pokemon::MailData;
use crystal_core::state::{HallOfFameEntry, HallOfFamePokemon, MailboxMail};
use image::RgbaImage;

use super::keepsakes_phone::setup;
use crate::bevy_shell::{
    self as ui, MenuCursor, RenderedTilesetArt, VisibleShellController, menu_pokemon,
};

fn cursor(surface: &str, index: usize) -> Option<MenuCursor> {
    Some(MenuCursor {
        surface_id: surface.to_owned(),
        option_index: index,
    })
}

fn press(c: &mut VisibleShellController, button: GameButton) {
    // These isolated surfaces have no suspended PCScript to route overworld
    // keys. Exercise the same menu handlers the graphical client dispatches.
    let shell = &mut c.shell;
    ui::advance_visible_pc_input_vblanks(shell, 8);
    match button {
        A => ui::press_visible_a_button(shell),
        B => ui::press_visible_b_button(shell),
        Up => ui::move_visible_primary_cursor_up(shell),
        Down => ui::move_visible_primary_cursor_down(shell),
        Right => ui::move_visible_primary_cursor_right(shell),
        _ => unreachable!("unexpected PC fixture input"),
    }
    .expect("dispatch PC input");
    ui::settle_visible_shell_until_input(shell).expect("finish PC redraw");
    assert_eq!(shell.last_error, None);
}

fn screen(c: &VisibleShellController, name: &str, portrait: bool) -> Result<RgbaImage> {
    let s = c.shell.shell.presentation_snapshot()?;
    let mut world = World::new();
    let mut queue = CommandQueue::default();
    let mut art = RenderedTilesetArt::default();
    art.northstar_windows.active = ui::minnesota_map_active(&s);
    art.selected_window_frame_id = ui::textbox_frame_id(s.trainer.options.frame);
    art.portraits.enabled = true;
    let mut images = Assets::<Image>::default();
    ui::spawn_scene_dialog(
        &mut Commands::new(&mut queue, &world),
        &s,
        &c.shell,
        &mut art,
        &c.shell.asset_root,
        &mut images,
    )?;
    queue.apply(&mut world);
    assert_eq!(
        world
            .query::<&menu_pokemon::Portrait>()
            .iter(&world)
            .count(),
        usize::from(portrait),
        "{name}"
    );
    let image = super::render_pc_audit_canvas(&mut world, &images, name);
    assert!(
        image.pixels().all(|pixel| pixel[3] == 255),
        "{name}: incomplete LCD"
    );
    assert!(
        image
            .pixels()
            .any(|pixel| pixel.0[..3] == ui::battle_panel::MINT),
        "{name}: missing regional UI"
    );
    if let Some(dir) = std::env::var_os("POKEGEAR_PC_RENDER_DIR") {
        std::fs::create_dir_all(&dir)?;
        image.save(PathBuf::from(dir).join(format!("pc-{name}.png")))?;
    }
    Ok(image)
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pc_boot_and_oak() -> Result<()> {
    let mut c = setup()?;
    c.shell.shell.add_party_pokemon(
        "BIRCHIT",
        12,
        None,
        None,
        "CHRIS",
        1,
        Dv::from_non_hp(10, 10, 10, 10),
    )?;
    ui::mark_runtime_snapshot_dirty(&mut c.shell);
    ui::activate_visible_special_routine_boundary(
        &mut c.shell,
        &ui::SpecialRoutineEffect::PokemonCenterPc {
            party_count: 1,
            current_pc_box: 0,
        },
    )?;
    c.wait_frames(1)?;
    screen(&c, "boot", false)?;
    ui::close_visible_special_boundary(&mut c.shell)?;
    c.shell.pc_hub_cursor = None;
    ui::open_visible_oak_rating_question(&mut c.shell)?;
    c.wait_frames(1)?;
    let yes = screen(&c, "oak-yes", false)?;
    press(&mut c, Down);
    assert!(yes != screen(&c, "oak-no", false)?);
    press(&mut c, A);
    assert!(c.shell.pc_confirmation.is_none());
    screen(&c, "oak-close", false)?;
    ui::close_visible_special_boundary(&mut c.shell)?;
    let mut team = std::array::from_fn(|_| None);
    team[0] = Some(HallOfFamePokemon {
        species: "BIRCHIT".into(),
        nickname: "BIRCHIT".into(),
        level: 52,
        trainer_id: 1,
        dvs: 0xaaaa,
    });
    let records = &mut c.shell.shell.session_mut().state_mut().hall_of_fame;
    records.count = 1;
    records.entries.push(HallOfFameEntry { win_count: 1, team });
    c.shell.pc_hub_cursor = cursor("pc:hub", 3);
    ui::mark_runtime_snapshot_dirty(&mut c.shell);
    press(&mut c, A);
    assert_eq!(c.shell.hall_of_fame_pc_index, Some(0));
    screen(&c, "champions", false)?;
    Ok(())
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pc_storage_and_release() -> Result<()> {
    let mut c = setup()?;
    for species in ["BIRCHIT", "KINDLIT", "LOOBIT"] {
        c.shell.shell.add_party_pokemon(
            species,
            12,
            None,
            None,
            "CHRIS",
            1,
            Dv::from_non_hp(10, 10, 10, 10),
        )?;
    }
    c.shell.pc_hub_session_open = true;
    c.shell.pc_hub_cursor = cursor("pc:hub", 0);
    ui::mark_runtime_snapshot_dirty(&mut c.shell);
    screen(&c, "directory", false)?;
    press(&mut c, A);
    for _ in 0..8 {
        if c.shell.special_boundary.is_none() {
            break;
        }
        press(&mut c, A);
    }
    assert!(c.shell.bill_pc_action_cursor.is_some());
    let bill = screen(&c, "bill", false)?;
    press(&mut c, Down);
    assert!(bill != screen(&c, "bill-deposit", false)?);
    press(&mut c, A);
    assert!(c.shell.bill_pc_deposit_open);
    screen(&c, "deposit", true)?;
    press(&mut c, A);
    screen(&c, "actions", true)?;
    press(&mut c, A);
    assert_eq!(c.snapshot()?.party.slots.len(), 2);
    press(&mut c, B);
    press(&mut c, A);
    screen(&c, "withdraw", true)?;
    press(&mut c, A);
    press(&mut c, Down);
    press(&mut c, Down);
    press(&mut c, A);
    assert!(c.shell.pending_pc_release.is_some());
    let yes = screen(&c, "release-yes", true)?;
    press(&mut c, Down);
    assert!(yes != screen(&c, "release-no", true)?);
    press(&mut c, A);
    assert!(c.shell.pending_pc_release.is_none());
    assert_eq!(c.snapshot()?.storage.boxes[0].count, 1);
    press(&mut c, B);
    press(&mut c, B);
    press(&mut c, Down);
    press(&mut c, Down);
    press(&mut c, A);
    assert!(c.shell.bill_pc_box_cursor.is_some());
    screen(&c, "boxes", false)?;
    press(&mut c, A);
    let actions = screen(&c, "box-actions", false)?;
    press(&mut c, Down);
    assert!(actions != screen(&c, "box-name", false)?);
    press(&mut c, B);
    press(&mut c, B);
    // Isolate pickup and insertion without invoking the PC's save operation.
    c.shell.bill_pc_action_cursor = None;
    ui::open_visible_bill_pc_move_mode(&mut c.shell)?;
    press(&mut c, A);
    press(&mut c, A);
    assert!(c.shell.bill_pc_move_source.is_some());
    press(&mut c, Right);
    screen(&c, "move", true)?;
    press(&mut c, B);
    assert!(c.shell.bill_pc_move_source.is_none());
    assert_eq!(c.snapshot()?.storage.boxes[0].count, 1);
    Ok(())
}

#[test]
#[ignore = "requires the regional CRYSTAL_KEEPSAKES_PACK"]
fn northstar_pc_items_mail_and_decoration() -> Result<()> {
    let mut c = setup()?;
    let items = &c.shell.runtime.data().items;
    let state = c.shell.shell.session_mut().state_mut();
    state.bag.pc_items.clear();
    assert!(state.bag.add_item(&items["POTION"], 2).expect("seed Pack"));
    for key in ["POTION", "POKE_BALL", "ANTIDOTE", "REPEL", "SUPER_POTION"] {
        assert!(
            state
                .bag
                .add_pc_item(&items[key], 5)
                .expect("seed PC stack")
        );
    }
    state.mailbox = vec![MailboxMail {
        item_id: "FLOWER_MAIL".into(),
        mail: MailData {
            author: "JUNE".into(),
            message: "MEET ME AT THE LAKE".into(),
            nationality: 0,
            author_id: 12,
            species: "BIRCHIT".into(),
            mail_type: "FLOWER_MAIL".into(),
        },
    }];
    let original = state.bag.pc_items.clone();
    c.shell.player_pc_action_cursor = cursor("pc:player-actions", 0);
    ui::mark_runtime_snapshot_dirty(&mut c.shell);
    screen(&c, "player", false)?;
    press(&mut c, A);
    assert!(c.shell.pc_item_cursor.is_some());
    screen(&c, "items", false)?;
    press(&mut c, A);
    let one = screen(&c, "quantity", false)?;
    press(&mut c, Up);
    assert_eq!(
        c.shell
            .pc_item_quantity
            .as_ref()
            .expect("quantity")
            .quantity,
        2
    );
    assert!(one != screen(&c, "quantity-two", false)?);
    press(&mut c, B);
    for _ in 0..4 {
        press(&mut c, Down);
    }
    assert_eq!(c.shell.pc_item_scroll, 1);
    screen(&c, "items-scroll", false)?;
    press(&mut c, B);
    press(&mut c, Down);
    press(&mut c, A);
    assert!(ui::visible_field_pack_is_open(&c.shell));
    let deposit = screen(&c, "deposit-items", false)?;
    press(&mut c, Right);
    assert!(deposit != screen(&c, "deposit-pocket", false)?);
    press(&mut c, B);
    for _ in 0..2 {
        press(&mut c, Down);
    }
    press(&mut c, A);
    assert!(c.shell.mailbox_cursor.is_some());
    screen(&c, "mailbox", false)?;
    press(&mut c, A);
    screen(&c, "mail-actions", false)?;
    press(&mut c, Down);
    press(&mut c, A);
    assert!(c.shell.pc_confirmation.is_some());
    screen(&c, "mail-confirm", false)?;
    press(&mut c, B);
    assert!(c.shell.pc_confirmation.is_none());
    assert_eq!(c.snapshot()?.mailbox.len(), 1);
    press(&mut c, B);
    press(&mut c, Down);
    press(&mut c, A);
    assert!(c.shell.decoration_menu.is_some());
    screen(&c, "decorations", false)?;
    assert_eq!(c.shell.shell.session().state().bag.pc_items, original);
    Ok(())
}
