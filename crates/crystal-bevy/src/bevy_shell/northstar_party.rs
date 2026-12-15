//! Field commands reuse the battle roster's icon spacing and HP gauges.
//! The action window stays to the right of the animated sprite column.
use anyhow::{Context, Result};

use super::super::{
    BevyRuntimeShell, RuntimeShellSnapshot, item_display_name, normalize_boot_text,
    northstar_postcard, party_action_label, strict_readonly_cursor_index, visible_party_actions,
};
use super::{
    FOOT, GOLD, LAKE, MINT, Mode, NIGHT, PAPER, Panel, ROW, SKY, TOP, choice, nickname, roster,
};

pub(in crate::bevy_shell) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    selected: usize,
) -> Result<Panel> {
    let slots = &snapshot.party.slots;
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
        None,
        None,
        Mode::Field { moving },
    );
    let top = TOP + slots.len() * ROW;
    northstar_postcard::landscape(&mut panel, snapshot, 0, top, 160, FOOT);
    panel.rect(0, FOOT, 160, 1, MINT);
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
        choice(&mut panel, 119, "CANCEL", selected == slots.len());
    }
    for (x, key, label, ink) in [(5, "A", "SELECT", MINT), (64, "B", "BACK", SKY)] {
        panel.rect(x, 131, 10, 10, ink);
        panel.label(x + 2, 132, key, NIGHT);
        panel.label(x + 14, 132, label, PAPER);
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
