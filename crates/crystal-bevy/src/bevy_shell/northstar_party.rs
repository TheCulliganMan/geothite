//! Field commands reuse the battle roster's icon spacing and HP gauges.
//! The action window stays to the right of the animated sprite column.
use anyhow::{Context, Result};
use crystal_runtime::RuntimePartySlotSnapshot;

use super::super::{
    BevyRuntimeShell, FieldPackTargetMode, PartyAction, RuntimeShellSnapshot,
    active_visible_field_pack_pocket, battle_move_display_name, battle_move_learning,
    can_view_party_moves, item_display_name, keepsakes_tactics, normalize_boot_text,
    northstar_postcard, party_action_label, selected_field_pack_item_id_from_snapshot,
    source_type_display_name, strict_readonly_cursor_index, visible_party_actions,
    wrap_boot_text_for_box,
};
use super::{
    FOOT, GOLD, Ink, LAKE, MINT, Mode, NIGHT, PAPER, Panel, ROW, SKY, TOP, choice, nickname, roster,
};

pub(in crate::bevy_shell) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    selected: usize,
) -> Result<Panel> {
    let slots = &snapshot.party.slots;
    let gift = if shell.field_pack_target_mode == Some(FieldPackTargetMode::HeldItem) {
        let pocket = active_visible_field_pack_pocket(shell);
        let id = selected_field_pack_item_id_from_snapshot(snapshot, shell, &pocket)
            .context("GIVE requires a selected Pack item")?;
        Some(item_display_name(snapshot, &id))
    } else {
        None
    };
    let moving = shell
        .party_switch_cursor
        .as_ref()
        .map(|_| shell.party_cursor);
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    roster(
        &mut panel,
        slots,
        selected,
        gift.as_deref(),
        None,
        Mode::Field { moving },
    );
    let top = TOP + slots.len() * ROW;
    northstar_postcard::landscape(&mut panel, snapshot, 0, top, 160, FOOT);
    panel.rect(0, FOOT, 160, 1, MINT);
    let mut confirm = "SELECT";
    if shell.party_give_take_cursor.is_some() || shell.party_action_cursor.is_some() {
        if let Some(slot) = slots.get(selected) {
            panel.title(5, 120, &nickname(slot), GOLD);
            let mon = &slot.pokemon;
            if !mon.is_egg {
                panel.label(78, 120, &format!("LV{}", mon.level), SKY);
                let hp = format!("{}/{}", mon.hp.min(999), mon.max_hp.min(999));
                panel.label(158 - hp.len() * 6, 120, &hp, PAPER);
            }
        }
        if let Some(cursor) = &shell.party_give_take_cursor {
            let (surface, labels): (_, &[&str]) = if cursor.surface_id == "party:mail-actions" {
                ("party:mail-actions", &["READ", "TAKE", "QUIT"])
            } else {
                ("party:give-take", &["GIVE", "TAKE"])
            };
            let index =
                strict_readonly_cursor_index(&shell.party_give_take_cursor, surface, labels.len())
                    .context("invalid party item cursor")?;
            commands(&mut panel, labels, index);
        } else {
            let actions = visible_party_actions(snapshot, shell)?;
            let index = strict_readonly_cursor_index(
                &shell.party_action_cursor,
                "party:actions",
                actions.len(),
            )
            .context("invalid party command cursor")?;
            if actions[index] == PartyAction::Move {
                confirm = "MOVES";
            }
            let labels: Vec<_> = actions.into_iter().map(party_action_label).collect();
            commands(&mut panel, &labels, index);
        }
    } else if moving.is_some() {
        panel.label(5, 120, "MOVE TO WHICH SLOT?", GOLD);
    } else {
        if shell.party_hp_transfer_source.is_some() {
            panel.label(5, 120, "GIVE HP TO WHOM?", GOLD);
        } else if let Some(slot) = slots.get(selected) {
            if let Some(id) = slot.pokemon.item.as_deref() {
                let item = normalize_boot_text(&item_display_name(snapshot, id)).to_uppercase();
                panel.label(5, 120, "HELD", SKY);
                panel.label(36, 120, &item.chars().take(12).collect::<String>(), PAPER);
            } else {
                panel.label(5, 120, "NO HELD ITEM", SKY);
            }
        } else {
            panel.label(5, 120, "RETURN TO FIELD", SKY);
        }
        // The Pack cursor cycles through members only. B returns to the list.
        if gift.is_some() {
            confirm = "GIVE";
        } else {
            choice(&mut panel, 119, "CANCEL", selected == slots.len());
        }
    }
    button(&mut panel, 5, "A", confirm, MINT);
    button(&mut panel, 64, "B", "BACK", SKY);
    Ok(panel)
}

fn button(panel: &mut Panel, x: usize, key: &str, label: &str, ink: Ink) {
    panel.rect(x, 131, 10, 10, ink);
    panel.label(x + 2, 132, key, NIGHT);
    panel.label(x + 14, 132, label, PAPER);
}

pub(in crate::bevy_shell) const WALKER: [usize; 2] = [5, 3];

/// Draw the current partner's real move slots. Regional moves extend the
/// original description table, so use the same effects as the battle guide.
pub(in crate::bevy_shell) fn moves(
    snapshot: &RuntimeShellSnapshot,
    slot: &RuntimePartySlotSnapshot,
    selected: usize,
    origin: Option<usize>,
) -> Result<Panel> {
    let moves = &slot.pokemon.moves;
    let current = &moves[selected];
    let data = battle_move_learning::metadata(snapshot, current)?;
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    let [x, y] = WALKER;
    panel.rect(x - 1, y - 1, 18, 18, PAPER);
    panel.title(27, 7, &nickname(slot), PAPER);
    if origin.is_some() {
        panel.label(102, 7, "SWAP WITH", MINT);
    } else {
        panel.title(121, 7, "MOVES", MINT);
    }
    panel.rect(0, 21, 160, 1, MINT);
    battle_move_learning::move_rows(&mut panel, snapshot, moves, selected, origin, 24)?;
    for i in moves.len()..4 {
        panel.label(21, 26 + i * 13, "---", SKY);
    }

    panel.rect(0, 77, 160, 15, LAKE);
    let move_type = source_type_display_name(&data.move_type).unwrap_or("???");
    panel.label(5, 81, move_type, MINT);
    let power = battle_move_learning::power(data);
    panel.label(60, 81, &format!("PWR {power}"), PAPER);
    if data.accuracy == 0 || data.effect == "ALWAYS_HIT" {
        panel.label(108, 81, "ACC  --", PAPER);
    } else {
        panel.label(108, 81, &format!("ACC {:>3}%", data.accuracy), PAPER);
    }
    let note = if let Some(from) = origin {
        let name = battle_move_display_name(snapshot, &moves[from].name).to_uppercase();
        if from == selected {
            format!("PICK A SECOND MOVE TO SWAP WITH {name}.")
        } else {
            let other = battle_move_display_name(snapshot, &current.name).to_uppercase();
            format!("SWAP {name} WITH {other}?")
        }
    } else {
        keepsakes_tactics::effect_note(data).unwrap_or_else(|| {
            if moves.len() == 1 {
                "THIS IS THE ONLY MOVE KNOWN.".into()
            } else {
                "PICK TWO MOVES TO SWAP THEIR ORDER IN BATTLE.".into()
            }
        })
    };
    for (i, line) in wrap_boot_text_for_box(&note, 25, 3).iter().enumerate() {
        panel.label(5, 96 + i * 10, line, PAPER);
    }
    panel.rect(0, 127, 160, 1, MINT);
    if let Some(from) = origin {
        let action = if from == selected { "CLEAR" } else { "SWAP" };
        button(&mut panel, 5, "A", action, MINT);
        button(&mut panel, 64, "B", "CANCEL", SKY);
    } else {
        if moves.len() > 1 {
            button(&mut panel, 5, "A", "PICK", MINT);
        } else {
            panel.label(5, 132, "ONE MOVE", SKY);
        }
        button(&mut panel, 57, "B", "BACK", SKY);
        if snapshot.party.slots.iter().any(|other| {
            other.index != slot.index && can_view_party_moves(other)
        }) {
            panel.label(107, 132, "<> PARTY", GOLD);
        }
    }
    Ok(panel)
}

fn commands(panel: &mut Panel, labels: &[&str], selected: usize) {
    // Start after the last pixel of the HP gauge. The full column fits
    // eight commands, including the eleven letters of SWEET SCENT.
    panel.rect(91, TOP, 69, FOOT - TOP, NIGHT);
    for (i, label) in labels.iter().enumerate() {
        let y = TOP + i * 12;
        let active = selected == i;
        panel.rect(92, y, 67, 11, if active { GOLD } else { LAKE });
        let x = 93 + 11_usize.saturating_sub(label.len()) * 3;
        panel.label(
            x,
            y + 2,
            &label.to_ascii_uppercase(),
            if active { NIGHT } else { PAPER },
        );
    }
}
