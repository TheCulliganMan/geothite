//! Bill's PC. The selected list may still describe the state before a transfer.
use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Commands, Image, Sprite, Transform, default};
use crystal_assets::AssetRoot;
use crystal_core::models::{MAX_BOX_MONS, MAX_PC_BOXES, PARTY_SIZE};
use crystal_runtime::RuntimeShellSnapshot;

use super::art;
use crate::bevy_shell::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    self as ui, BevyRuntimeShell, FieldCommandMarker, PLAYFIELD_LEFT, PLAYFIELD_TOP,
    PokemonSpriteSide, RenderedTilesetArt, SOURCE_TILE_SIZE, TILE_SIZE, VisiblePcPokemonInfo,
    VisiblePcPokemonLocation, menu_pokemon, northstar_shop, northstar_window,
};

pub(in crate::bevy_shell) struct Roster<'a> {
    pub(in crate::bevy_shell) names: Vec<&'a str>,
    pub(in crate::bevy_shell) selected: usize,
    pub(in crate::bevy_shell) scroll: usize,
    pub(in crate::bevy_shell) party: bool,
    pub(in crate::bevy_shell) info: Option<&'a VisiblePcPokemonInfo>,
    pub(in crate::bevy_shell) prompt: &'a str,
}

pub(in crate::bevy_shell) fn roster(
    commands: &mut Commands,
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
    list: Roster<'_>,
) -> Result<()> {
    let pc_box = ui::visible_storage_box(s, shell)?;
    let title = if shell.bill_pc_move_open {
        "MOVE"
    } else if shell.bill_pc_deposit_open {
        "DEPOSIT"
    } else {
        "WITHDRAW"
    };
    let count = list.names.len();
    let status = if list.party {
        format!("PARTY {count}/{PARTY_SIZE}")
    } else {
        format!("{} {count}/{MAX_BOX_MONS}", art::name(&pc_box.name, 8))
    };
    let mut p = art::heading(title, &status);
    let (tray, trim) = if list.party {
        (LAKE, MINT)
    } else {
        match pc_box.index % 4 {
            0 => ([24, 75, 83], [130, 226, 194]),
            1 => ([69, 57, 105], [217, 184, 239]),
            2 => ([105, 56, 60], [255, 178, 126]),
            _ => ([38, 67, 111], [169, 220, 247]),
        }
    };
    art::card(&mut p, 72, 18, 86, 89, PAPER);
    ensure!(
        list.scroll <= list.selected && list.selected < list.scroll + 5,
        "PC selection outside its five rows"
    );
    let moving = shell.bill_pc_move_source.is_some() || shell.bill_pc_move_save.is_some();
    let cursor = &shell.bill_pc_pokemon_action_cursor;
    if cursor.is_some() {
        let name = list
            .names
            .get(list.selected)
            .context("PC submenu needs a selected Pokémon")?;
        p.rect(75, 21, 80, 16, LAKE);
        p.title(79, 25, &art::name(name, 10), PAPER);
        if shell.pending_pc_release.is_some() {
            let answer =
                ui::strict_readonly_cursor_index(&shell.yes_no_cursor, "pc:release-confirm", 2)
                    .context("PC release confirmation needs a valid cursor")?;
            p.rect(75, 37, 80, 16, CORAL);
            p.title(86, 42, "RELEASE?", NIGHT);
            for (i, label) in ["YES", "NO"].iter().enumerate() {
                art::row(&mut p, 75, 58 + i * 20, 80, 20, label, i == answer);
            }
        } else {
            let actions = ui::visible_pc_pokemon_action_labels(shell);
            let action =
                ui::strict_readonly_cursor_index(cursor, "pc:pokemon-actions", actions.len())
                    .context("Invalid PC Pokémon action")?;
            for (i, label) in actions.iter().enumerate() {
                art::row(&mut p, 75, 38 + i * 16, 80, 16, label, i == action);
            }
        }
    } else if shell.pc_transfer_sequence.is_some()
        || shell.pc_release_sequence.is_some()
        || shell.bill_pc_move_save.is_some()
    {
        // A transfer can retain the old names after the slot array changes.
        // Never place a new occupant's icon beside an old occupant's name.
        for index in list.scroll..(list.scroll + 5).min(count + 1) {
            let end = if moving { "AT END" } else { "CANCEL" };
            let label = list.names.get(index).copied().unwrap_or(end);
            let y = 22 + (index - list.scroll) * 16;
            art::row(&mut p, 75, y, 77, 16, label, list.selected == index);
            if moving && list.selected == index {
                p.rect(75, y, 77, 2, GOLD);
            }
        }
        art::scroll(&mut p, 22, 80, list.scroll, 5, count + 1);
    } else {
        // Down advances to the next slot. Fill each column top to bottom,
        // preserving the existing left/right box controls.
        let capacity = if list.party { PARTY_SIZE } else { MAX_BOX_MONS };
        let rows = if list.party { 3 } else { 5 };
        p.rect(72, 16, 86, 93, NIGHT);
        p.rect(73, 17, 84, 91, tray);
        for i in 0..capacity {
            let (x, y) = if list.party {
                (84 + i / rows * 42, 24 + i % rows * 29)
            } else {
                (75 + i / rows * 20, 18 + i % rows * 18)
            };
            let selected = i == list.selected && i < count;
            cell(&mut p, x, y, trim, selected, i < count);
            if i >= count {
                continue;
            }
            let summary;
            let mon = if list.party {
                &s.party.slots.get(i).context("missing PC party member")?.pokemon
            } else {
                let slot = pc_box.slots.get(i).context("missing boxed Pokémon")?;
                if selected {
                    // Box data omits live HP. Use the same temporary stats as
                    // the summary screen to decide whether this partner walks.
                    let location = VisiblePcPokemonLocation::Box {
                        box_index: pc_box.index,
                        box_slot: slot.index,
                    };
                    summary = ui::visible_pc_summary_pokemon(s, location)?;
                    &summary
                } else {
                    &slot.pokemon
                }
            };
            let frames = ui::battle_party_icon_frames(s, mon, art, root, images)?;
            if selected {
                // Leave the backing clear when the selected partner steps.
                menu_pokemon::spawn_walker(commands, mon, frames, [x + 2, y + 1], 4.1);
            } else {
                let icon = images
                    .get(&frames[0].handle)
                    .context("missing PC walking sprite")?;
                ui::blit_sprite_frame_image(icon, x + 2, y + 1, 160, 144, &mut p.pixels);
            }
        }
    }

    if let Some(info) = list.info {
        let species = if info.is_egg {
            "EGG".to_owned()
        } else {
            ui::canonical_species_display_name(&info.species_id)
        };
        art::card(&mut p, 2, 77, 68, 32, tray);
        // During MOVE the portrait belongs to the carried partner, even
        // when the cursor is over a different box or party member.
        let name = if list.selected == count {
            if moving { "AT END" } else { "CANCEL" }
        } else {
            &info.nickname
        };
        p.label(6, 80, &art::name(name, 10), GOLD);
        p.label(6, 89, &art::name(&species, 10), PAPER);
        if !info.is_egg {
            let level = format!("LV{} {}", info.level, info.gender.unwrap_or(' '));
            p.label(6, 98, &level, MINT);
            if info.is_shiny {
                northstar_window::star(&mut p, 8, 24, GOLD);
            }
            if let Some(item) = info.held_item.as_ref()
                && let Some(entry) = s.items.iter().find(|entry| entry.item_id == *item)
            {
                northstar_shop::item_icon(&mut p, entry, 54, 96);
            }
        }
        // Both views use the transparent, palette-correct front. Keep the model
        // independent of the list image so its normal portrait animation runs.
        let frame = ui::pokemon_frame_for_art(
            art,
            root,
            &info.frontpic_asset_id,
            PokemonSpriteSide::Front,
            info.is_shiny,
            images,
        )
        .with_context(|| format!("Missing PC portrait for {}", info.species_id))?;
        let portrait = art.portraits.present(frame, images);
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let size = portrait.size * scale;
        commands.spawn((
            Sprite {
                image: portrait.handle,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(
                PLAYFIELD_LEFT + 36. * scale,
                PLAYFIELD_TOP - 77. * scale + size.y / 2.,
                4.2,
            ),
            menu_pokemon::Portrait,
            FieldCommandMarker,
        ));
    } else if list.selected == count {
        let end = if moving { "AT END" } else { "CANCEL" };
        art::card(&mut p, 3, 79, 67, 28, tray);
        p.title(16, 90, end, GOLD);
        if count == 0 {
            art::card(&mut p, 4, 40, 64, 18, NIGHT);
            p.label(21, 45, "EMPTY", GOLD);
        }
    }
    p.rect(0, 110, 160, 1, GOLD);
    let prompt = list
        .prompt
        .replace("<PK><MN>", "POKÉMON")
        .replace("<PKMN>", "POKÉMON")
        .replace('@', "")
        .to_uppercase();
    let lines = ui::wrap_scene_dialog_line(&prompt, 24);
    let y = if lines.len() > 1 { 113 } else { 118 };
    for (i, line) in lines.iter().take(2).enumerate() {
        p.label(8, y + i * 9, line, PAPER);
    }
    if shell.pc_transfer_sequence.is_none()
        && shell.pc_release_sequence.is_none()
        && shell.bill_pc_move_save.is_none()
    {
        if shell.bill_pc_move_open && cursor.is_none() {
            art::footer(
                &mut p,
                "< > BOX",
                if moving {
                    "A PLACE  B UNDO"
                } else {
                    "A CHOOSE"
                },
            );
        } else if shell.bill_pc_deposit_open && shell.pending_pc_release.is_none() {
            art::footer(
                &mut p,
                &format!("TO {}", art::name(&pc_box.name, 8)),
                "B BACK",
            );
        } else {
            art::footer(&mut p, "A CHOOSE", "B BACK");
        }
    }
    art::fullscreen(p, commands, art, images, 4.)
}

fn cell(
    panel: &mut Panel,
    x: usize,
    y: usize,
    trim: Ink,
    selected: bool,
    occupied: bool,
) {
    let rim = if selected { GOLD } else { NIGHT };
    panel.rect(x, y + 1, 19, 16, rim);
    panel.rect(x + 1, y, 17, 18, rim);
    if !occupied {
        panel.rect(x + 8, y + 8, 3, 2, LAKE);
        return;
    }
    panel.rect(x + 1, y + 1, 17, 16, if selected { PAPER } else { trim });
    if selected {
        for corner in [x, x + 15] {
            panel.rect(corner, y, 4, 2, GOLD);
            panel.rect(corner, y + 16, 4, 2, GOLD);
        }
    }
}

pub(in crate::bevy_shell) fn boxes(
    s: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    selected: usize,
) -> Result<Panel> {
    let mut p = art::heading("CHANGE BOX", &format!("{:02}/{MAX_PC_BOXES}", selected + 1));
    let scroll = ui::visible_window_start(selected, MAX_PC_BOXES, 7);
    let actions = &shell.bill_pc_box_action_cursor;
    art::card(&mut p, 2, 17, 156, 111, PAPER);
    for index in scroll..scroll + 7 {
        let pc_box = s
            .storage
            .boxes
            .iter()
            .find(|b| b.index == index)
            .context("Box missing from PC")?;
        let y = 20 + (index - scroll) * 15;
        let ink = art::row(
            &mut p,
            5,
            y,
            147,
            15,
            &art::name(&pc_box.name, 8),
            selected == index,
        );
        if s.storage.current_pc_box == index {
            northstar_window::star(
                &mut p,
                74,
                y + 7,
                if index == selected { GOLD } else { art::TEAL },
            );
        }
        let fill = if index == selected { MINT } else { art::TEAL };
        let empty = if index == selected {
            NIGHT
        } else {
            [209, 210, 191]
        };
        for i in 0..MAX_BOX_MONS {
            let x = 84 + i % 10 * 3;
            p.rect(
                x,
                y + 4 + i / 10 * 4,
                2,
                3,
                if i < pc_box.count { fill } else { empty },
            );
        }
        p.label(
            119,
            y + 4,
            &format!("{:02}/{MAX_BOX_MONS}", pc_box.count),
            ink,
        );
    }
    art::scroll(&mut p, 20, 105, scroll, 7, MAX_PC_BOXES);
    if actions.is_some() {
        let labels = ["SWITCH", "NAME", "PRINT", "QUIT"];
        let action = ui::strict_readonly_cursor_index(actions, "pc:bill-box-actions", labels.len())
            .context("Invalid box action")?;
        art::card(&mut p, 85, 35, 73, 75, PAPER);
        for (i, label) in labels.iter().enumerate() {
            art::row(&mut p, 88, 40 + i * 16, 67, 16, label, i == action);
        }
        art::footer(&mut p, "A CHOOSE", "B BACK");
    } else {
        northstar_window::star(&mut p, 8, 136, GOLD);
        p.label(16, 133, "ACTIVE", MINT);
        p.label(101, 133, "A OPTIONS", GOLD);
    }
    Ok(p)
}
