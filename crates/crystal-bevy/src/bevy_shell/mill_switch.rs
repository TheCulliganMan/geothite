//! Hints appear only in the entry lane or facing a readable breaker.
use anyhow::Result;
use bevy::prelude::{Assets, Commands, Handle, Image, KeyCode};

use super::battle_panel::{GOLD, MINT, NIGHT, PAPER, Panel};
use super::{BevyRuntimeShell, FieldCommandMarker, RuntimeShellSnapshot, keyboard_bindings};

pub(super) fn show(
    commands: &mut Commands,
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    images: &mut Assets<Image>,
    texture: &mut Option<Handle<Image>>,
) -> Result<()> {
    if shell.start_menu_cursor.is_some()
        || shell.party_menu_open
        || shell.field_notice.is_some()
        || super::visible_field_pack_is_open(shell)
        || super::visible_pokegear_screen_active(shell)
        || super::scene_dialog_surface_active(snapshot, shell)
    {
        return Ok(());
    }
    let flags = &shell.shell.session().state().flags;
    if flags.is_event_flag_set("EVENT_MN_GYM_3_DEFEATED")? {
        return Ok(());
    }
    let tile = snapshot.overworld.tile;
    let entry = matches!((tile.x, tile.y), (6..=7, 18..=20));
    let locked = !flags.is_engine_flag_set("ENGINE_HIVEBADGE")?;
    let (label, ink) = if entry && locked {
        ("PRAIRIE BADGE REQUIRED".to_owned(), GOLD)
    } else {
        let Some(talk) = shell.shell.current_overworld_interaction_checked()? else {
            return Ok(());
        };
        let (name, flag) = match talk.script.as_str() {
            "MnMinneapolisGymWEST_FEEDERRouting" => ("WEST", "EVENT_MN_GYM_3_V2_WEST_FEED_ON"),
            "MnMinneapolisGymEAST_FEEDERRouting" => ("EAST", "EVENT_MN_GYM_3_V2_EAST_FEED_ON"),
            _ => return Ok(()),
        };
        let key = keyboard_bindings::physical_label(KeyCode::KeyZ);
        #[cfg(not(target_arch = "wasm32"))]
        let key = format!("{key}/{}", super::handheld_input::button_label(KeyCode::KeyZ));
        let (status, ink) = if locked {
            ("LOCKED", GOLD)
        } else if flags.is_event_flag_set(flag)? {
            ("ON", MINT)
        } else {
            ("OFF", PAPER)
        };
        (format!("{key}  {name}  {status}"), ink)
    };
    let width = label.chars().take(25).count() * 6 + 10;
    let mut panel = Panel::new(width, 15);
    panel.rect(0, 0, width, 15, NIGHT);
    panel.rect(0, 1, 2, 13, ink);
    panel.label(6, 4, &label, ink);
    let left = (160 - width) as f32 * 0.5;
    commands.spawn((panel.sprite(images, texture, left, 126., 3.2), FieldCommandMarker));
    Ok(())
}
