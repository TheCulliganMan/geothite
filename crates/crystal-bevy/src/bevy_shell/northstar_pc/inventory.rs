//! Item stacks and letters share the controller's four-row scrolling window.
use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Commands, Image};
use crystal_assets::AssetRoot;
use crystal_core::models::PC_ITEM_CAPACITY;
use crystal_runtime::RuntimeShellSnapshot;

use super::art;
use crate::bevy_shell::battle_panel::{GOLD, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    self as ui, BevyRuntimeShell, FieldPackPocket, RenderedTilesetArt, SceneDialogMarker,
    VISIBLE_MAILBOX_ACTIONS, VisiblePlayerPcAction, VisibleSaveFlowStage, northstar_shop,
    northstar_window,
};

/// The Pack owns five rows per pocket and retains a separate scroll position
/// for each one. The PC only changes their appearance while depositing.
pub(in crate::bevy_shell) fn deposit(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    pocket: &FieldPackPocket,
    items: &[(String, u16)],
    selected: usize,
    scroll: usize,
) -> Result<Panel> {
    let label = match pocket {
        FieldPackPocket::Items => "ITEMS",
        FieldPackPocket::Balls => "BALLS",
        FieldPackPocket::KeyItems => "KEY ITEMS",
        FieldPackPocket::TmHm => "TM/HM",
        FieldPackPocket::Custom(id) => id,
    };
    let p = art::heading("DEPOSIT", &format!("< {} >", art::name(label, 9)));
    let stacks = items
        .iter()
        .map(|(id, n)| (id.as_str(), *n))
        .collect::<Vec<_>>();
    stacks_panel(s, shell, p, &stacks, selected, scroll)
}

pub(in crate::bevy_shell) fn items(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Result<Panel> {
    let items = &s.bag.pc_items;
    let selected =
        ui::strict_readonly_cursor_index(&shell.pc_item_cursor, "pc:items", items.len() + 1)
            .context("PC item list needs a valid cursor")?;
    let scroll = shell.pc_item_scroll;
    ensure!(
        scroll <= selected && selected < scroll + 4,
        "PC item selection is outside its window"
    );
    let title = if shell.pc_item_switch_origin.is_some() {
        "MOVE ITEM"
    } else if shell.pc_item_action == Some(VisiblePlayerPcAction::TossItem) {
        "TOSS ITEM"
    } else {
        "WITHDRAW ITEM"
    };
    let p = art::heading(title, &format!("{}/{PC_ITEM_CAPACITY}", items.len()));
    let stacks = items
        .iter()
        .map(|item| (item.item_id.as_str(), item.quantity))
        .collect::<Vec<_>>();
    stacks_panel(s, shell, p, &stacks, selected, scroll)
}

fn stacks_panel(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    mut p: Panel,
    items: &[(&str, u16)],
    selected: usize,
    scroll: usize,
) -> Result<Panel> {
    let deposit = shell.pc_item_action == Some(VisiblePlayerPcAction::DepositItem);
    let (rows, pitch) = if deposit { (5, 13) } else { (4, 16) };
    art::card(&mut p, 2, 17, 156, 72, PAPER);
    let mut description = if items.is_empty() && deposit {
        "This pocket is empty."
    } else if items.is_empty() {
        "No items in storage."
    } else {
        "Return to your PC."
    }
    .to_owned();
    for index in scroll..(scroll + rows).min(items.len() + 1) {
        let y = 21 + pitch * (index - scroll);
        let baseline = y + (pitch - 7) / 2;
        let ink = art::row(&mut p, 5, y, 147, pitch, "", index == selected);
        let Some(&(id, quantity)) = items.get(index) else {
            p.label(34, baseline, "CANCEL", ink);
            break;
        };
        let catalog = s
            .items
            .iter()
            .find(|entry| entry.item_id == id)
            .with_context(|| format!("Missing PC item {id}"))?;
        if selected == index {
            description = northstar_shop::details(s, catalog)?;
        }
        if shell.pc_item_switch_origin == Some(index) {
            p.rect(5, y, 3, pitch, GOLD);
            if selected != index {
                p.label(10, baseline, ">", art::TEAL);
            }
        }
        northstar_shop::item_icon(&mut p, catalog, 19, y + (pitch - 10) / 2);
        p.label(
            34,
            baseline,
            &art::name(&northstar_shop::item_name(s, catalog), 15),
            ink,
        );
        if !catalog
            .property
            .split('|')
            .any(|flag| flag.trim() == "CANT_TOSS")
        {
            p.label(128, baseline, &format!("×{quantity:>2}"), ink);
        }
    }
    art::scroll(&mut p, 21, rows * pitch, scroll, rows, items.len() + 1);
    if shell.pc_notice.is_none() {
        art::card(&mut p, 2, 91, 156, 37, NIGHT);
        for (i, line) in ui::wrap_scene_dialog_line(&description, 23)
            .iter()
            .take(3)
            .enumerate()
        {
            p.label(10, 96 + i * 10, &line.to_uppercase(), PAPER);
        }
        if deposit {
            art::footer(&mut p, "< > POCKET", "B BACK");
        } else if shell.pc_item_switch_origin.is_some() {
            art::footer(&mut p, "A PLACE", "B CANCEL");
        } else if selected < items.len() {
            art::footer(&mut p, "A CHOOSE", "SELECT MOVE");
        } else {
            art::footer(&mut p, "A RETURN", "B BACK");
        }
    } else {
        p.rect(0, 89, 160, 55, NIGHT);
    }
    Ok(p)
}

pub(in crate::bevy_shell) fn mailbox(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    selected: usize,
    scroll: usize,
) -> Result<Panel> {
    let count = s.mailbox.len();
    let label = if count == 1 { "LETTER" } else { "LETTERS" };
    let mut p = art::heading("MAIL BOX", &format!("{count} {label}"));
    let letter = s.mailbox.get(selected);
    if shell.mailbox_action_cursor.is_some() {
        let action = ui::strict_readonly_cursor_index(
            &shell.mailbox_action_cursor,
            "pc:mailbox-actions",
            VISIBLE_MAILBOX_ACTIONS.len(),
        )
        .context("invalid mailbox action")?;
        let letter = letter.context("CANCEL has no mailbox actions")?;
        art::terminal(&mut p, [0, 127, 99, 85, 73, 65, 127]);
        art::card(&mut p, 51, 19, 107, 74, PAPER);
        for (i, label) in VISIBLE_MAILBOX_ACTIONS.iter().enumerate() {
            art::row(&mut p, 54, 24 + i * 16, 100, 16, label, i == action);
        }
        p.rect(0, 96, 160, 33, NIGHT);
        p.label(
            8,
            106,
            &format!("FROM {}", art::name(&letter.mail.author, 17)),
            MINT,
        );
    } else {
        art::card(&mut p, 2, 18, 156, 77, PAPER);
        for index in scroll..(scroll + 4).min(s.mailbox.len() + 1) {
            let mail = s.mailbox.get(index);
            let author = mail.map_or("CANCEL", |entry| entry.mail.author.as_str());
            let y = 22 + 17 * (index - scroll);
            let ink = art::row(
                &mut p,
                5,
                y,
                147,
                17,
                &art::name(author, 8),
                index == selected,
            );
            if let Some(entry) = mail {
                p.label(
                    76,
                    y + 5,
                    &art::name(&ui::item_display_name(s, &entry.item_id), 12),
                    ink,
                );
            }
        }
        art::scroll(&mut p, 22, 68, scroll, 4, s.mailbox.len() + 1);
        p.rect(0, 96, 160, 33, NIGHT);
        if let Some(entry) = letter {
            let text = entry.mail.message.replace(['\n', '@'], " ");
            p.label(8, 107, &art::name(&text, 24), PAPER);
        } else {
            p.label(8, 107, "RETURN TO YOUR PC.", PAPER);
        }
    }
    art::footer(&mut p, "A CHOOSE", "B BACK");
    Ok(p)
}

struct Prompt {
    text: String,
    complete: bool,
    choice: Option<usize>,
}

pub(in crate::bevy_shell) fn connection(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    art::overlay(
        super::menus::connection(snapshot, shell)?,
        commands,
        art,
        images,
    );
    if shell.pc_notice.is_some() {
        return notice(commands, shell, art, root, images);
    }
    let message = if let Some(flow) = shell
        .save_flow
        .as_ref()
        .filter(|_| shell.special_boundary.is_none())
    {
        let mut lines = Vec::new();
        ui::push_visible_save_dialog_entries(&mut lines, snapshot, shell)?;
        lines.retain(|line| !ui::is_visible_yes_no_prompt_entry(line));
        let question = matches!(
            flow.stage,
            VisibleSaveFlowStage::Prompt | VisibleSaveFlowStage::OverwritePrompt
        );
        Prompt {
            text: lines.join(" "),
            complete: true,
            choice: question.then_some(flow.yes_no_index),
        }
    } else {
        let text = ui::visible_field_dialog_text(snapshot, shell).context("Missing PC text")?;
        Prompt {
            text: ui::visible_revealed_field_dialog_text(shell, &text),
            complete: ui::visible_field_dialogue_is_fully_revealed(shell, snapshot),
            choice: None,
        }
    };
    prompt(commands, shell, art, root, images, message);
    Ok(())
}

pub(in crate::bevy_shell) fn notice(
    commands: &mut Commands,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let Some(notice) = shell.pc_notice.as_deref() else {
        return Ok(());
    };
    let complete = ui::visible_field_text_reveal_is_complete_for_text(shell, notice);
    let choice =
        if ui::visible_pc_has_timed_yes_no(shell) && ui::visible_pc_source_yes_no_printed(shell) {
            Some(
                ui::strict_readonly_cursor_index(&shell.yes_no_cursor, "pc:confirmation", 2)
                    .context("PC confirmation needs a valid cursor")?,
            )
        } else {
            None
        };
    // The controller owns the duration of a refusal. These messages have no
    // field printer, and there is no button to press until the hold expires.
    let timed = shell.pc_transfer_sequence.is_some() || shell.pc_release_sequence.is_some();
    let message = Prompt {
        text: if timed {
            notice.to_owned()
        } else {
            ui::visible_revealed_shell_notice_text(shell, notice)
        },
        complete: complete && !timed,
        choice,
    };
    prompt(commands, shell, art, root, images, message);
    Ok(())
}

/// Questions retain their printer state during the input delay. Show a
/// quantity or a confirmation only once its last glyph has appeared.
fn prompt(
    commands: &mut Commands,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
    message: Prompt,
) {
    // The selector is part of the lower card. It must not obscure the
    // selected stack, even when it occupies the last visible row.
    let mut p = if art.selected_window_frame_id == 1 {
        let mut p = northstar_window::paper(156, 8);
        northstar_window::star(&mut p, 80, 4, GOLD);
        p
    } else {
        ui::spawn_scene_dialog_window(commands, art, root, images, 0., 12., 20., 6., 4.5);
        Panel::new(160, 48)
    };
    let question = message.choice.is_some() || ui::visible_pc_has_timed_yes_no(shell);
    let columns = if question || shell.pc_item_quantity.is_some() {
        18
    } else {
        23
    };
    let lines = prompt_lines(&message.text, columns);
    let (top, pitch) = match lines.len() {
        0..=2 => (14, 14),
        3 => (10, 11),
        _ => (9, 8),
    };
    for (i, line) in lines.iter().take(4).enumerate() {
        p.label(9, top + i * pitch, line, NIGHT);
    }
    if message.complete {
        if let Some(q) = &shell.pc_item_quantity {
            art::card(&mut p, 117, 10, 36, 30, LAKE);
            p.label(121, 15, "^", MINT);
            p.label(121, 27, "v", MINT);
            p.title(129, 15, &format!("×{:02}", q.quantity), PAPER);
            p.label(130, 27, &format!("/{:02}", q.maximum), GOLD);
        } else if let Some(selected) = message.choice {
            for (i, label) in ["YES", "NO"].iter().enumerate() {
                art::row(&mut p, 118, 11 + i * 14, 33, 14, label, selected == i);
            }
        } else if lines.len() < 4 {
            for i in 0..4 {
                p.rect(142 + i, 38 + i, 7 - 2 * i, 1, art::TEAL);
            }
        }
    }
    commands.spawn((
        p.sprite(images, &mut art.battle_panels.pc_prompt, 0., 96., 4.8),
        SceneDialogMarker,
    ));
}

fn prompt_lines(text: &str, columns: usize) -> Vec<String> {
    // Source tiles combine contractions and symbols. Count the actual glyphs
    // of the 5x7 display font so YES/NO cannot overwrite the last word.
    let text = ui::normalize_boot_text(text)
        .replace("<PK><MN>", "POKÉMON")
        .replace("<PKMN>", "POKÉMON")
        .replace('@', "")
        .to_uppercase();
    ui::wrap_scene_dialog_line(&text, columns)
}

#[cfg(test)]
mod tests {
    #[test]
    fn northstar_pc_prompt_wraps_before_the_selector() {
        for (text, columns) in [
            ("Remove the <PK><MN>'s MAIL before depositing it.", 18),
            ("Change BOX? This will save the game.", 18),
            ("Printer Error 2\n\nCheck the Game Boy\nPrinter Manual.", 23),
        ] {
            let lines = super::prompt_lines(text, columns);
            assert!(lines.len() <= 4);
            assert!(lines.iter().all(|line| line.chars().count() <= columns));
            assert_eq!(
                lines.join(" "),
                text.replace("<PK><MN>", "POKÉMON")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_uppercase()
            );
        }
    }
}
