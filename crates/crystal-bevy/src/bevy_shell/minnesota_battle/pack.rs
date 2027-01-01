//! Field and battle share one five-row Pack. Each controller owns its
//! own item order, cursor and permitted actions.
use anyhow::{Context, Result};
use crystal_core::northstar::berries::Berry;
use crystal_core::northstar::pies::{Flavor, Pie};
use crystal_runtime::{RuntimeItemCatalogSnapshot, RuntimeShellSnapshot};

use super::super::{
    BevyRuntimeShell, FieldPackPocket, capture_art, held_item_swap_details, keepsakes_tactics,
    normalize_boot_text, northstar_postcard, northstar_shop, source_type_display_name,
    strict_readonly_cursor_index, visible_field_pack_action_label, visible_selected_pack_item_actions,
    wrap_boot_text_for_box,
};
use super::{CORAL, EDGE, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel, SKY, SLATE, SUN, pack_art};

const TOP: usize = 19;
const STRIDE: usize = 14;
const ROWS: usize = 5;
const ROW_LEFT: usize = 43;
const ROW_RIGHT: usize = 155;
const PINE: Ink = [15, 86, 76];
const RUST: Ink = [143, 47, 41];

pub(in crate::bevy_shell) enum Mode<'a> {
    Field,
    Battle(Option<&'a [u8]>),
}

pub(in crate::bevy_shell) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    pocket: &FieldPackPocket,
    items: &[(String, u16)],
    selected: usize,
    first: usize,
    mode: Mode<'_>,
) -> Result<Panel> {
    let in_battle = matches!(mode, Mode::Battle(_));
    let from_party = !in_battle && shell.party_held_item_give_target.is_some();
    let (index, heading, accent) = match pocket {
        FieldPackPocket::Items => (0, "ITEMS", MINT),
        FieldPackPocket::Balls => (1, "BALLS", CORAL),
        FieldPackPocket::KeyItems => (2, "KEY ITEMS", GOLD),
        FieldPackPocket::TmHm => (3, "TM/HM", SKY),
        FieldPackPocket::Custom(id) if id == "FRUIT" => (4, "FRUIT", CORAL),
        FieldPackPocket::Custom(id) if id == "PIES" => (5, "PIES", GOLD),
        FieldPackPocket::Custom(_) => anyhow::bail!("unrecognized Pack pocket"),
    };
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    let preview_item = matches!(index, 1 | 5);
    let preview = items
        .get(selected)
        .filter(|_| preview_item)
        .map(|(id, _)| id.as_str());
    let pail = !in_battle && shell.pc_item_action.is_none();
    header(&mut panel, heading, index, accent, preview, pail);
    let total = items.len() + 1; // The final row always belongs to Cancel.
    let count = (total - first).min(ROWS);
    match mode {
        Mode::Battle(Some(scene)) => scenery(&mut panel, scene, count),
        Mode::Field => northstar_postcard::landscape(
            &mut panel,
            snapshot,
            ROW_LEFT,
            TOP + STRIDE * count + 1,
            ROW_RIGHT - ROW_LEFT,
            89,
        ),
        Mode::Battle(None) => {}
    }
    let actions = if shell.field_pack_action_cursor.is_some() {
        visible_selected_pack_item_actions(snapshot, shell, pocket, in_battle)?
    } else {
        Vec::new()
    };
    let toss = shell.pack_toss.as_ref().filter(|_| !in_battle);
    let swap = !in_battle && shell.held_item_swap_prompt;
    let picking = !actions.is_empty() || toss.is_some() || swap;
    let mut title = String::new();
    let mut details = String::new();
    let mut unavailable = false;
    for i in first..first + count {
        let y = TOP + (i - first) * STRIDE;
        let Some((id, quantity)) = items.get(i) else {
            row(
                &mut panel,
                y,
                "CANCEL",
                None,
                None,
                (selected == i).then_some(false),
                true,
            );
            continue;
        };
        let item = snapshot
            .items
            .iter()
            .find(|it| it.item_id == *id)
            .with_context(|| format!("missing Pack item {id}"))?;
        let name = item_name(item, pocket, snapshot)?;
        let row_name = if index == 5 {
            if name == "NORTHERN LIGHTS PIE" { "N. LIGHTS" } else { name.trim_end_matches(" PIE") }
        } else {
            &name
        };
        let can_give = !item
            .property
            .split('|')
            .any(|flag| flag.trim() == "CANT_TOSS");
        let stack = !matches!(pocket, FieldPackPocket::KeyItems) && can_give;
        // A ball or a held item can still be given or tossed outside battle.
        let usable = if in_battle {
            item.battle_usable
        } else {
            !from_party || can_give
        };
        row(
            &mut panel,
            y,
            row_name,
            Some(item),
            stack.then_some(*quantity),
            (selected == i).then_some(picking),
            usable,
        );
        if i == selected {
            title = match Berry::from_item(id) {
                Some(berry) => format!("{name} / {}", berry.flavor().label()),
                None => name,
            };
            unavailable = !usable;
            details = if matches!(pocket, FieldPackPocket::TmHm) {
                machine_details(snapshot, item)?
            } else if let Some(pie) = Pie::from_item(id) {
                let healing = if pie.has(Flavor::Sweet) { "3/8" } else { "1/4" };
                let extra = match (pie.has(Flavor::Fresh), pie.has(Flavor::Rich)) {
                    (true, true) => " CURE +PP",
                    (true, false) => " CURE",
                    (false, true) => " +PP",
                    _ => "",
                };
                // Keep the two held-effect lines together. The third line
                // describes only what choosing USE does immediately.
                format!("HELD {}\nUSE {healing} HP{extra}", pie.description().to_uppercase())
            } else {
                display(snapshot.item_description(id).unwrap_or_default())
            };
        }
    }
    if selected == items.len() {
        title = if items.is_empty() {
            "POCKET EMPTY"
        } else {
            "CLOSE PACK"
        }
        .into();
        details = match mode {
            Mode::Battle(_) => "RETURN TO BATTLE COMMANDS.",
            Mode::Field if from_party => "RETURN TO YOUR PARTY.",
            Mode::Field => "PUT AWAY THE PACK.",
        }
        .into();
    }
    if let Some(toss) = toss {
        if toss.confirming {
            details = format!("THROW AWAY ×{}?\nTHIS CANNOT BE UNDONE.", toss.quantity);
            confirm(&mut panel, snapshot, shell)?;
        } else {
            details = format!(
                "TOSS HOW MANY?   ×{}\n^v CHANGE BY 1\n<> CHANGE BY 10",
                toss.quantity
            );
            panel.label(5, 61, "TOSS", CORAL);
            panel.label(5, 75, &format!("×{}", toss.quantity), GOLD);
        }
    } else if swap {
        let (name, old) = held_item_swap_details(snapshot, shell)?;
        details = format!(
            "{} IS HOLDING\n{}.\nSWITCH ITEMS?",
            clipped(&name.to_uppercase(), 14),
            clipped(&display(&old), 24),
        );
        confirm(&mut panel, snapshot, shell)?;
    } else if picking {
        let choice = strict_readonly_cursor_index(
            &shell.field_pack_action_cursor,
            "pack:actions",
            actions.len(),
        )
        .context("missing Pack action")?;
        let (top, stride) = action_layout(&mut panel, actions.len());
        for (i, action) in actions.into_iter().enumerate() {
            action_button(
                &mut panel,
                top + stride * i,
                visible_field_pack_action_label(action),
                choice == i,
            );
        }
    } else if selected < items.len() {
        let amount = format!("{}/{}", selected + 1, items.len());
        panel.label(21 - amount.len().min(6) * 3, 62, &amount, PAPER);
        panel.label(4, 76, "^v ROW", accent);
    } else {
        panel.label(9, 68, "BACK", accent);
    }
    if total > ROWS {
        let track = ROWS * STRIDE - 1;
        let height = (track * ROWS / total).max(4);
        let start = first * (track - height) / (total - ROWS);
        panel.rect(157, TOP, 2, track, LAKE);
        panel.rect(157, TOP + start, 2, height, accent);
    }
    caption(&mut panel, &title, &details, unavailable);
    if toss.is_some_and(|prompt| !prompt.confirming) {
        panel.label(6, 134, "A NEXT", MINT);
        panel.label(51, 134, "B CANCEL", PAPER);
        panel.label(110, 134, "^v QTY", GOLD);
    } else {
        panel.label(6, 134, "A PICK", MINT);
        panel.label(51, 134, "B BACK", PAPER);
        panel.label(
            94,
            134,
            if picking { "^v ACTION" } else { "<> POCKET" },
            GOLD,
        );
    }
    Ok(panel)
}

fn header(panel: &mut Panel, title: &str, index: usize, accent: Ink, item: Option<&str>, pail: bool) {
    panel.rect(0, 0, 160, 16, EDGE);
    panel.rect(0, 15, 160, 1, SLATE);
    panel.rect(0, 15, 40, 1, accent);
    super::super::northstar_window::star(panel, 6, 7, GOLD);
    panel.title(13, 4, "PACK", PAPER);
    panel.label(46, 4, if pail && index == 2 { "KEYS" } else { title }, accent);
    pack_art::tabs(panel, index, accent, pail);
    panel.rect(3, 24, 35, 27, LAKE);
    panel.rect(6, 21, 29, 33, LAKE);
    panel.rect(9, 53, 23, 1, accent);
    panel.rect(12, 49, 17, 2, NIGHT);
    if index == 1 && let Some(ball) = item {
        capture_art::icon(&mut panel.pixels, ball, 9, 25, 23);
    } else {
        pack_art::icon(panel, 8, 25, index, item);
    }
    panel.rect(40, TOP, 1, ROWS * STRIDE - 1, LAKE);
}

fn scenery(panel: &mut Panel, scene: &[u8], rows: usize) {
    let height = STRIDE * (ROWS - rows);
    // Keep the same skyline as the battle visible under a short list.
    if let Some(source) = scene.get(..height * 160 * 4) {
        for (i, row) in source.as_chunks::<640>().0.iter().enumerate() {
            let at = (TOP + rows * STRIDE + i) * 640 + ROW_LEFT * 4;
            panel.pixels[at..at + (ROW_RIGHT - ROW_LEFT) * 4]
                .copy_from_slice(&row[24 * 4..(24 + ROW_RIGHT - ROW_LEFT) * 4]);
        }
    }
}

fn item_name(
    item: &RuntimeItemCatalogSnapshot,
    pocket: &FieldPackPocket,
    snapshot: &RuntimeShellSnapshot,
) -> Result<String> {
    if !matches!(pocket, FieldPackPocket::TmHm) {
        return Ok(display(&item.name));
    }
    let machine = item.tmhm_index.context("missing TM/HM number")?;
    let number = if machine > 50 {
        format!("HM{:02}", machine - 50)
    } else {
        format!("TM{machine:02}")
    };
    let move_id = item.tmhm_move.as_deref().context("missing TM/HM move")?;
    let name = super::super::battle_move_display_name(snapshot, move_id);
    Ok(format!("{number} {}", display(&name)))
}

fn machine_details(
    snapshot: &RuntimeShellSnapshot,
    item: &RuntimeItemCatalogSnapshot,
) -> Result<String> {
    // Regional moves extend the source table. Resolve the exact move ID
    // rather than inferring the effect from an index into that table.
    let key = item.tmhm_move.as_ref().context("missing machine move")?;
    let data = snapshot
        .moves
        .iter()
        .find(|m| m.move_id == *key)
        .context("missing machine move data")?;
    let kind = source_type_display_name(&data.move_type)?;
    let note =
        keepsakes_tactics::effect_note(data).unwrap_or_else(|| "TEACH OUTSIDE BATTLE.".into());
    if wrap_boot_text_for_box(&note, 25, 3).len() > 2 {
        return Ok(note);
    }
    let power = if data.power <= 1 {
        "-".to_owned()
    } else {
        data.power.to_string()
    };
    Ok(format!("{kind} PWR {power} PP {}\n{note}", data.pp))
}

fn display(text: &str) -> String {
    normalize_boot_text(text)
        .replace('_', " ")
        .replace("<PKMN>", "POKÉMON")
        .replace('@', "")
        .to_uppercase()
        // Reflow the narrow source text into the wider description window.
        .replace("-\n", "")
        .replace('\n', " ")
}

fn clipped(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_owned()
    } else {
        let mut label: String = text.chars().take(limit - 1).collect();
        label.push('…');
        label
    }
}

fn row(
    panel: &mut Panel,
    y: usize,
    name: &str,
    item: Option<&RuntimeItemCatalogSnapshot>,
    stack: Option<u16>,
    selection: Option<bool>,
    usable: bool,
) {
    let (face, text, edge) = match selection {
        Some(false) => (GOLD, NIGHT, SUN),
        Some(true) => (MINT, NIGHT, PAPER),
        None => (LAKE, if usable { PAPER } else { [186, 203, 215] }, SLATE),
    };
    panel.rect(ROW_LEFT + 1, y, 110, 13, face);
    panel.rect(ROW_LEFT, y + 1, 112, 11, face);
    panel.rect(ROW_LEFT + 2, y, 108, 1, edge);
    if let Some(picking) = selection {
        panel.label(45, y + 3, if picking { "<" } else { ">" }, text);
    }
    let mut end = 153;
    if let Some(qty) = stack {
        let amount = format!("×{qty}");
        end -= amount.chars().count() * 6;
        panel.label(
            end,
            y + 3,
            &amount,
            if selection.is_some() { PINE } else { SKY },
        );
        end -= 2;
    }
    // Spend two glyphs on an emblem only if the entire name still fits.
    // Ball sprites retain the same dedicated column at every stack size.
    let left = if let Some(item) = item
        && item.pocket == "BALL"
    {
        capture_art::icon(&mut panel.pixels, &item.item_id, 52, y + 1, 12);
        66
    } else if let Some(item) = item
        && name.chars().count() * 6 <= end - 64
    {
        northstar_shop::item_icon(panel, item, 52, y + 2);
        64
    } else {
        52
    };
    panel.label(left, y + 3, &clipped(name, (end - left) / 6), text);
}

fn confirm(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
) -> Result<()> {
    let choice = super::super::scene_dialog_yes_no_cursor_index(snapshot, shell)?;
    action_button(panel, 57, "YES", choice == 0);
    action_button(panel, 73, "NO", choice == 1);
    Ok(())
}

fn action_layout(panel: &mut Panel, count: usize) -> (usize, usize) {
    // Replace the pocket emblem only when the field commands need its space.
    if count <= 2 {
        return (57, 16);
    }
    panel.rect(0, TOP, 40, ROWS * STRIDE, NIGHT);
    if count == 5 {
        (TOP, STRIDE)
    } else {
        (TOP + (ROWS * STRIDE - count * 16) / 2, 16)
    }
}

fn action_button(panel: &mut Panel, y: usize, label: &str, selected: bool) {
    panel.rect(2, y, 37, 14, if selected { GOLD } else { LAKE });
    if selected {
        panel.label(4, y + 3, ">", NIGHT);
    }
    panel.label(12, y + 3, label, if selected { NIGHT } else { PAPER });
}

fn caption(panel: &mut Panel, title: &str, details: &str, unavailable: bool) {
    panel.rect(3, 92, 154, 37, PAPER);
    panel.rect(2, 94, 156, 33, PAPER);
    panel.rect(3, 92, 154, 1, SUN);
    panel.label(
        6,
        94,
        &clipped(title, if unavailable { 16 } else { 24 }),
        PINE,
    );
    if unavailable {
        panel.label(106, 94, "UNUSABLE", RUST);
    }
    for (i, line) in wrap_boot_text_for_box(details, 25, 3).iter().enumerate() {
        panel.label(6, 103 + 9 * i, line, NIGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::{GOLD, MINT, NIGHT, Panel, action_button, clipped, display, row};

    #[test]
    fn icon_tokens_and_long_labels_fit_the_quantity_column() {
        assert_eq!(display("<POKE> BALL@"), "POKÉ BALL");
        assert_eq!(display("HELP A #-\nMON."), "HELP A POKÉMON.");
        assert_eq!(display("For catch-\ning #mon."), "FOR CATCHING POKÉMON.");
        assert_eq!(clipped("H2 THUNDER PUNCH", 10), "H2 THUNDE…");
        for quantity in [1, 99, 999, u16::MAX] {
            let mut panel = Panel::new(160, 144);
            row(
                &mut panel,
                19,
                "A VERY LONG POKÉMON ITEM",
                None,
                Some(quantity),
                Some(true),
                true,
            );
            action_button(&mut panel, 57, "USE", true);
            let pixel = |x: usize, y: usize| {
                let start = 4 * (y * 160 + x);
                &panel.pixels[start..start + 3]
            };
            assert_eq!(pixel(44, 20), MINT);
            assert_eq!(pixel(2, 57), GOLD);
            assert_eq!(pixel(4, 60), GOLD);
            assert_eq!(pixel(7, 63), NIGHT);
        }
    }
}
