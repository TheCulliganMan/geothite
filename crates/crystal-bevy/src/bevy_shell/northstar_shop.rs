//! The clerk, the shop shelves and the player's Pack share one LCD.
//! Cursor order, quantities, prices and the printer all belong to the shell.
mod bakery;
mod stock;

pub(super) use bakery::{active as bakery_active, render as bakery};
pub(super) use stock::pie_inks;

use anyhow::{Context, Result, ensure};
use crystal_core::state::ScriptShopRequest;
use crystal_core::systems::tmhm::TmHmLearnError;
use crystal_runtime::{RuntimeItemCatalogSnapshot, RuntimePartySlotSnapshot, RuntimeShellSnapshot};

use super::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    BevyRuntimeShell, VisibleShopQuantity, battle_move_display_name, capture_art,
    keepsakes_tactics, normalize_boot_text, northstar_portrait, northstar_window,
    sellable_carried_item_ids, shop_cursor_surface_id, source_type_display_name,
    strict_readonly_cursor_index, visible_field_text_reveal_is_complete_for_text,
    visible_revealed_shell_notice_text, visible_shop_quantity_total, visible_window_start,
    wrap_boot_text_for_box, wrap_scene_dialog_line,
};

const EDGE: Ink = [9, 18, 36];
const SKY: Ink = [150, 208, 245];
const SHADE: Ink = [26, 46, 71];
const PINE: Ink = [24, 92, 92];
const ROWS: usize = 5;

pub(super) fn render(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    shop: &ScriptShopRequest,
) -> Result<Panel> {
    let notice = if shell.shop_welcome_seen {
        shell.shop_notice.as_deref()
    } else {
        Some("Welcome! How may I\nhelp you?")
    };
    let selling = shell.sell_cursor.is_some();
    let (heading, accent) = if notice.is_some() || shell.shop_top_cursor.is_some() {
        ("SHOP", MINT)
    } else if selling {
        ("SELL", GOLD)
    } else {
        ("BUY", MINT)
    };
    let mut panel = header(snapshot, heading, accent);

    // A sale can remove the last stack and retire the cursor before the
    // clerk has finished talking. Never look up an item to draw that message.
    if let Some(message) = notice {
        counter(&mut panel, snapshot, &shop.inventory, &shop.source_script, 96);
        dialogue(&mut panel, shell, message);
    } else if shell.shop_top_cursor.is_some() {
        let selected = strict_readonly_cursor_index(&shell.shop_top_cursor, "shop:top", 3)
            .context("shop top-menu cursor is invalid")?;
        counter(&mut panel, snapshot, &shop.inventory, &shop.source_script, 78);
        actions(&mut panel, selected, &[
            ("BUY", "BROWSE STOCK"),
            ("SELL", "FROM YOUR PACK"),
            ("QUIT", "LEAVE THE SHOP"),
        ], "B QUIT");
    } else if let Some(quantity) = &shell.shop_quantity {
        receipt(&mut panel, snapshot, shell, quantity, accent)?;
    } else {
        inventory(&mut panel, snapshot, shell, shop, accent)?;
    }
    Ok(panel)
}

fn header(snapshot: &RuntimeShellSnapshot, heading: &str, accent: Ink) -> Panel {
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    panel.rect(0, 0, 160, 16, EDGE);
    northstar_window::star(&mut panel, 7, 7, GOLD);
    panel.title(15, 4, heading, accent);
    panel.label(69, 4, "WALLET", SKY);
    right(
        &mut panel,
        155,
        4,
        &format!("¥{}", snapshot.trainer.money),
        PAPER,
    );
    panel.rect(0, 15, 160, 1, accent);
    panel
}

fn actions(panel: &mut Panel, selected: usize, entries: &[(&str, &str)], back: &str) {
    let (start, stride) = if entries.len() == 4 { (78, 13) } else { (81, 16) };
    for (i, &(action, hint)) in entries.iter().enumerate() {
        let y = start + i * stride;
        let ink = row(panel, y, stride - 1, i == selected, MINT);
        let text_y = y + (stride - 8) / 2;
        panel.title(16, text_y, action, ink);
        panel.label(62, text_y, hint, if i == selected { NIGHT } else { SKY });
    }
    footer(panel, "A SELECT", back);
}

fn right(panel: &mut Panel, edge: usize, y: usize, text: &str, ink: Ink) {
    panel.label(edge.saturating_sub(text.chars().count() * 6), y, text, ink);
}

fn footer(panel: &mut Panel, left: &str, end: &str) {
    panel.rect(0, 131, 160, 13, EDGE);
    panel.label(5, 134, left, MINT);
    right(panel, 155, 134, end, GOLD);
}

fn row(panel: &mut Panel, y: usize, height: usize, selected: bool, accent: Ink) -> Ink {
    if selected {
        panel.rect(2, y + 2, 153, height - 4, accent);
        panel.rect(4, y, 149, height, accent);
        panel.label(4, y + (height - 7) / 2, ">", NIGHT);
        NIGHT
    } else {
        panel.rect(3, y, 151, height, SHADE);
        PAPER
    }
}

fn display(text: &str) -> String {
    normalize_boot_text(text)
        .replace("<PKMN>", "POKÉMON")
        .replace("<PK><MN>", "POKÉMON")
        .replace('_', " ")
        .replace('@', "")
        .replace("-\n", "")
        .replace('\n', " ")
        .to_uppercase()
}

fn clipped(text: &str, columns: usize) -> String {
    if text.chars().count() <= columns {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(columns - 1).collect();
    short.push('…');
    short
}

pub(super) fn item_name(
    snapshot: &RuntimeShellSnapshot,
    item: &RuntimeItemCatalogSnapshot,
) -> String {
    if let (Some(index), Some(id)) = (item.tmhm_index, &item.tmhm_move) {
        let number = if index > 50 {
            format!("HM{:02}", index - 50)
        } else {
            format!("TM{index:02}")
        };
        return format!(
            "{number} {}",
            display(&battle_move_display_name(snapshot, id))
        );
    }
    display(&item.name)
}

pub(super) fn details(
    snapshot: &RuntimeShellSnapshot,
    item: &RuntimeItemCatalogSnapshot,
) -> Result<String> {
    // Regional attacks extend the original move table. Use the machine's
    // actual move and the same effect text as the battle Pack.
    if let Some(id) = &item.tmhm_move {
        let data = snapshot
            .moves
            .iter()
            .find(|data| data.move_id == *id)
            .with_context(|| format!("missing shop machine move {id}"))?;
        if let Some(note) = keepsakes_tactics::effect_note(data) {
            return Ok(note);
        }
        let kind = source_type_display_name(&data.move_type)?;
        return Ok(format!("{kind}   POWER {}   PP {}", data.power, data.pp));
    }
    Ok(display(
        snapshot
            .item_description(&item.item_id)
            .unwrap_or(&item.description),
    ))
}

fn catalog<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    id: &str,
) -> Result<&'a RuntimeItemCatalogSnapshot> {
    snapshot
        .items
        .iter()
        .find(|item| item.item_id == id)
        .with_context(|| format!("shop item {id} is missing"))
}

fn in_pack(shell: &BevyRuntimeShell, id: &str) -> Result<u16> {
    // The shared carried_item_quantity helper can include PC storage.
    // Show only the player's on-hand count here.
    let item = shell
        .runtime
        .data()
        .items
        .get(id)
        .with_context(|| format!("missing Pack item definition for {id}"))?;
    Ok(shell.shell.session().state().bag.quantity(item))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MachineFit {
    Learn,
    Knows,
    Unable,
}

impl MachineFit {
    fn label(self) -> &'static str {
        match self {
            Self::Learn => "CAN LEARN",
            Self::Knows => "KNOWS",
            Self::Unable => "UNABLE",
        }
    }
}

/// Ask the same teaching code as the Pack, without buying or spending the TM.
/// A full moveset needs at least one replaceable move.
pub(super) fn machine_fit(
    shell: &BevyRuntimeShell,
    item: &RuntimeItemCatalogSnapshot,
    slot: &RuntimePartySlotSnapshot,
) -> MachineFit {
    let mon = &slot.pokemon;
    if mon.is_egg || mon.species.id == "EGG" {
        return MachineFit::Unable;
    }
    if mon
        .moves
        .iter()
        .any(|known| item.tmhm_move.as_ref() == Some(&known.name))
    {
        return MachineFit::Knows;
    }
    let check = |replace| {
        shell
            .shell
            .preview_tmhm_on_party_pokemon(&item.item_id, slot.index, replace)
    };
    match check(None) {
        Ok(_) => MachineFit::Learn,
        Err(err)
            if matches!(err.downcast_ref(), Some(TmHmLearnError::MoveListFull))
                && (0..mon.moves.len()).any(|i| check(Some(i)).is_ok()) =>
        {
            MachineFit::Learn
        }
        Err(_) => MachineFit::Unable,
    }
}

fn machine_party<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    item: &RuntimeItemCatalogSnapshot,
) -> Vec<(&'a str, MachineFit)> {
    snapshot
        .party
        .slots
        .iter()
        .map(|slot| {
            let name = if slot.pokemon.is_egg {
                "EGG"
            } else {
                &slot.pokemon.nickname
            };
            (name, machine_fit(shell, item, slot))
        })
        .collect()
}

pub(super) fn machine_lines(
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    id: &str,
) -> Vec<String> {
    let Ok(item) = catalog(snapshot, id) else {
        return Vec::new();
    };
    if item.tmhm_move.is_none() {
        return Vec::new();
    }
    machine_party(snapshot, shell, item)
        .into_iter()
        .map(|(name, fit)| format!("{name} {}", fit.label()))
        .collect()
}

fn draw_machine_party(panel: &mut Panel, party: &[(&str, MachineFit)]) {
    panel.rect(0, 98, 160, 9, LAKE);
    for (fit, x, label, color) in [
        (MachineFit::Learn, 5, "+ LEARN", MINT),
        (MachineFit::Knows, 65, "! KNOW", GOLD),
        (MachineFit::Unable, 119, "- NO", SKY),
    ] {
        let count = party.iter().filter(|(_, value)| *value == fit).count();
        panel.label(x, 99, &format!("{label} {count}"), color);
    }
    for (i, (name, fit)) in party.iter().take(6).enumerate() {
        let (symbol, color) = match fit {
            MachineFit::Learn => ('+', MINT),
            MachineFit::Knows => ('!', GOLD),
            MachineFit::Unable => ('-', SKY),
        };
        let name = clipped(&name.to_uppercase(), 10);
        panel.label(
            5 + i % 2 * 78,
            107 + i / 2 * 8,
            &format!("{symbol} {name}"),
            color,
        );
    }
}

fn stock_row(
    panel: &mut Panel, top: usize, selected: bool, accent: Ink,
    item: Option<&RuntimeItemCatalogSnapshot>, name: &str, quantity: Option<u16>,
    value: &str, price_ink: Ink,
) {
    let ink = row(panel, top, 12, selected, accent);
    if let Some(item) = item { item_icon(panel, item, 10, top + 1); }
    let x = if item.is_some() { 22 } else { 14 };
    panel.label(x, top + 3, &clipped(name, if quantity.is_some() { 13 } else { 16 }), ink);
    if let Some(qty) = quantity {
        right(panel, 116, top + 3, &qty.to_string(), if selected { NIGHT } else { SKY });
    }
    right(panel, 153, top + 3, value, if selected { NIGHT } else { price_ink });
}

fn stock_details(panel: &mut Panel, bottom: usize, stride: usize, accent: Ink, title: &str, description: &str) {
    panel.rect(0, bottom, 160, 1, LAKE);
    panel.label(5, bottom + stride - 7, &clipped(title, 25), accent);
    let lines = wrap_scene_dialog_line(description, 25);
    for (index, line) in lines.iter().take(3).enumerate() {
        let y = bottom + stride - 7 + (index + 1) * stride;
        if index == 2 && lines.len() > 3 {
            let mut last: String = line.chars().take(24).collect();
            last.push('…');
            panel.label(5, y, &last, PAPER);
        } else {
            panel.label(5, y, line, PAPER);
        }
    }
}

fn inventory(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    shop: &ScriptShopRequest,
    accent: Ink,
) -> Result<()> {
    let selling = shell.sell_cursor.is_some();
    let sellable;
    let (items, selected) = if selling {
        sellable = sellable_carried_item_ids(snapshot);
        let cursor = strict_readonly_cursor_index(&shell.sell_cursor, "sell:bag", sellable.len());
        (&sellable, cursor)
    } else {
        let cursor = strict_readonly_cursor_index(
            &shell.menu_cursor,
            &shop_cursor_surface_id(shop),
            shop.inventory.len() + 1,
        );
        (&shop.inventory, cursor)
    };
    let selected = selected.context("shop item cursor is invalid")?;
    let count = items.len() + usize::from(!selling);
    let machine = items
        .get(selected)
        .filter(|_| !selling)
        .map(|id| catalog(snapshot, id))
        .transpose()?
        .filter(|item| item.tmhm_move.is_some());
    let (rows, height) = if machine.is_some() {
        (3, 12)
    } else {
        (ROWS, 13)
    };
    let first = visible_window_start(selected, count, rows);
    panel.label(6, 19, "ITEM", SKY);
    right(panel, 116, 19, "PACK", SKY);
    right(panel, 153, 19, if selling { "OFFER" } else { "PRICE" }, SKY);
    let mut title = "CANCEL".to_owned();
    let mut description = "RETURN TO THE COUNTER.".to_owned();
    for i in first..(first + rows).min(count) {
        let top = 29 + (i - first) * height;
        let selected_row = i == selected;
        let Some(id) = items.get(i) else {
            let ink = row(panel, top, 12, selected_row, accent);
            panel.label(22, top + 3, "CANCEL", ink);
            continue;
        };
        let item = catalog(snapshot, id)?;
        let name = item_name(snapshot, item);
        let quantity = in_pack(shell, id)?;
        let price = if selling { item.price / 2 } else { item.price };
        let value = if selling && price == 0 { "-".into() } else { format!("¥{price}") };
        let color = if !selling && u32::from(price) > snapshot.trainer.money { CORAL } else { GOLD };
        stock_row(panel, top, selected_row, accent, Some(item), &name, Some(quantity), &value, color);
        if selected_row {
            title = name;
            description = if selling && price == 0 {
                "NO OFFER FOR THIS ITEM.".into()
            } else {
                details(snapshot, item)?
            };
        }
    }
    let bottom = 29 + rows * height;
    if count < rows {
        // The lake through the counter window is visible below short lists.
        let gap = height * (rows - count);
        let lake = northstar_portrait::backdrop().as_raw();
        panel.pixels[(bottom - gap) * 640..bottom * 640]
            .copy_from_slice(&lake[(76 - gap) * 640..76 * 640]);
    } else if count > rows {
        let track = height * rows - 1;
        let h = (track * rows / count).max(4);
        panel.rect(157, 29, 2, track, LAKE);
        panel.rect(157, 29 + first * (track - h) / (count - rows), 2, h, accent);
    }
    let stride = if let Some(item) = machine {
        draw_machine_party(panel, &machine_party(snapshot, shell, item));
        8
    } else {
        9
    };
    stock_details(panel, bottom, stride, accent, &title, &description);
    if selected == items.len() {
        footer(panel, "A RETURN", "B BACK");
    } else {
        footer(
            panel,
            &format!("A PICK   {}/{}", selected + 1, items.len()),
            "B BACK",
        );
    }
    Ok(())
}

fn bill(panel: &mut Panel, snapshot: &RuntimeShellSnapshot, shell: &BevyRuntimeShell,
    q: &VisibleShopQuantity) -> Result<()> {
    ensure!(
        (1..=q.max_quantity).contains(&q.quantity),
        "invalid shop quantity"
    );
    let item = catalog(snapshot, &q.item_id)?;
    let available = in_pack(shell, &q.item_id)?;
    let total = visible_shop_quantity_total(q);
    let wallet = snapshot.trainer.money;
    let (balance, after, ink) = if q.selling {
        let cap = snapshot
            .world_rules
            .currency
            .get("MAX_MONEY")
            .context("missing wallet limit")?;
        ("WALLET AFTER", wallet.saturating_add(total).min(cap), MINT)
    } else if total > wallet {
        ("SHORT BY", total - wallet, CORAL)
    } else {
        ("WALLET AFTER", wallet - total, MINT)
    };
    panel.rect(4, 21, 152, 55, PAPER);
    for x in (4..156).step_by(4) {
        panel.rect(x, 20, 2, 1, PAPER);
        panel.rect(x, 48, 2, 1, LAKE);
    }
    item_icon(panel, item, 9, 24);
    panel.title(24, 25, &clipped(&item_name(snapshot, item), 18), NIGHT);
    panel.label(9, 38, &format!("IN PACK {available}"), PINE);
    right(panel, 152, 38, &format!("QTY {}", q.quantity), NIGHT);
    panel.label(
        9,
        53,
        if q.selling {
            "SHOP OFFERS"
        } else {
            "TOTAL COST"
        },
        NIGHT,
    );
    right(panel, 152, 53, &format!("¥{total}"), NIGHT);
    panel.rect(4, 64, 152, 13, LAKE);
    panel.label(9, 67, balance, ink);
    right(panel, 152, 67, &format!("¥{after}"), ink);
    Ok(())
}

fn receipt(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    shell: &BevyRuntimeShell,
    q: &VisibleShopQuantity,
    accent: Ink,
) -> Result<()> {
    bill(panel, snapshot, shell, q)?;

    if let Some(yes) = q.confirmation {
        panel.title(
            7,
            82,
            if q.selling {
                "CONFIRM SALE?"
            } else {
                "CONFIRM PURCHASE?"
            },
            PAPER,
        );
        for (index, answer) in ["YES", "NO"].into_iter().enumerate() {
            let y = 93 + 18 * index;
            let ink = row(panel, y, 16, yes == (index == 0), accent);
            panel.title(17, y + 4, answer, ink);
        }
        footer(panel, "A CONFIRM", "B CANCEL");
    } else {
        panel.title(9, 86, "HOW MANY?", PAPER);
        panel.rect(94, 81, 59, 19, accent);
        panel.label(99, 87, "v", NIGHT);
        panel.title(112, 87, &format!("×{:02}", q.quantity), NIGHT);
        panel.label(142, 87, "^", NIGHT);
        panel.label(9, 107, "^v ONE", SKY);
        panel.label(95, 107, "<> TEN", SKY);
        footer(panel, "A CONTINUE", "B CANCEL");
    }
    Ok(())
}

fn dialogue(panel: &mut Panel, shell: &BevyRuntimeShell, message: &str) {
    let mut window = northstar_window::paper(156, 6);
    let visible = visible_revealed_shell_notice_text(shell, message);
    let lines = wrap_boot_text_for_box(&visible.to_uppercase(), 23, 3);
    for (i, line) in lines.iter().enumerate() {
        window.label(11, 10 + i * 11, line, NIGHT);
    }
    if visible_field_text_reveal_is_complete_for_text(shell, message) {
        for i in 0..4 {
            window.rect(142 + i, 38 + i, 7 - i * 2, 1, PINE);
        }
    }
    for (dest, source) in panel.pixels[96 * 640..]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(window.pixels.as_chunks::<4>().0)
    {
        if source[3] != 0 {
            *dest = *source;
        }
    }
}

/// One 10×10 pocket emblem shared by the Pack, shop rows and PC item storage.
pub(super) fn item_icon(panel: &mut Panel, item: &RuntimeItemCatalogSnapshot, x: usize, y: usize) {
    if item.pocket == "BALL" {
        capture_art::icon(&mut panel.pixels, &item.item_id, x, y, 10);
        return;
    }
    if stock::draw(panel, item, x, y) {
        return;
    }
    if item.tmhm_move.is_some() {
        panel.rect(x + 2, y, 6, 10, EDGE);
        panel.rect(x, y + 2, 10, 6, EDGE);
        panel.rect(x + 1, y + 1, 8, 8, SKY);
        panel.rect(x + 2, y + 6, 6, 3, [170, 121, 217]);
        panel.rect(x + 2, y + 2, 4, 1, PAPER);
        panel.rect(x + 4, y + 4, 2, 2, EDGE);
    } else if item.revive_hp_percent.is_some() || item.party_revive_hp_percent.is_some() {
        for (dy, half) in [0, 1, 2, 3, 4, 3, 2, 1, 0].into_iter().enumerate() {
            panel.rect(x + 4 - half, y + dy, 2 * half + 2, 1, EDGE);
            if half > 0 {
                panel.rect(x + 5 - half, y + dy, 2 * half, 1, GOLD);
            }
        }
        panel.rect(x + 4, y + 2, 1, 4, PAPER);
        panel.rect(x + 5, y + 4, 2, 2, CORAL);
    } else if item.party_hp_restore || !item.status_heals.is_empty() {
        let tint = if item.party_hp_restore { CORAL } else { MINT };
        bottle(panel, x, y, tint);
    } else {
        panel.rect(x, y + 1, 10, 8, EDGE);
        panel.rect(x + 1, y + 2, 8, 6, GOLD);
        panel.rect(x + 1, y + 3, 8, 1, PAPER);
        panel.rect(x + 1, y + 5, 8, 1, [162, 84, 43]);
        panel.rect(x + 4, y + 2, 2, 6, CORAL);
    }
}

fn bottle(panel: &mut Panel, x: usize, y: usize, color: Ink) {
    panel.rect(x + 2, y, 6, 4, EDGE);
    panel.rect(x + 1, y + 3, 8, 6, EDGE);
    panel.rect(x + 2, y + 9, 6, 1, EDGE);
    panel.rect(x + 3, y + 1, 4, 1, GOLD);
    panel.rect(x + 3, y + 3, 4, 1, PAPER);
    panel.rect(x + 2, y + 4, 6, 4, color);
    panel.rect(x + 3, y + 4, 1, 3, PAPER);
    panel.rect(x + 5, y + 7, 2, 1, LAKE);
}

// Keep the vendor's actual face and clothes. Indirect scripts without a
// matching actor retain the window view instead of inventing a shopkeeper.
fn vendor(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    source: &str,
    shelf: usize,
) {
    let Some(role) = snapshot
        .maps
        .iter()
        .find(|map| map.map_name == snapshot.overworld.map_name)
        .and_then(|map| {
            map.objects
                .iter()
                .find(|actor| actor.script == source)
        })
        .and_then(|actor| actor.sprite.strip_prefix("SPRITE_"))
    else {
        return;
    };
    let model = format!("mn_resident_{}", role.to_ascii_lowercase());
    let Some(design) = crystal_render_api::northstar_cast::find(&model) else {
        return;
    };
    let [front, ..] = design.walking_sheet(None);
    for (i, &[r, g, b, a]) in front.as_chunks::<4>().0.iter().take(13 * 16).enumerate() {
        if a != 0 {
            panel.rect(56 + i % 16 * 3, shelf - 39 + i / 16 * 3, 3, 3, [r, g, b]);
        }
    }
}

fn counter(
    panel: &mut Panel,
    snapshot: &RuntimeShellSnapshot,
    inventory: &[String],
    source: &str,
    bottom: usize,
) {
    const OAK: Ink = [137, 74, 58];
    const MAPLE: Ink = [217, 136, 76];
    let shelf = bottom - 11;
    let lake = northstar_portrait::backdrop().as_raw();
    for y in 16..shelf {
        let src = ((84 + y - shelf) * 160 + 37) * 4;
        let dest = (y * 160 + 37) * 4;
        panel.pixels[dest..dest + 86 * 4].copy_from_slice(&lake[src..src + 86 * 4]);
    }
    for x in [34, 62, 95, 123] {
        panel.rect(x, 16, 3, shelf - 16, EDGE);
        panel.rect(x, 16, 1, shelf - 16, OAK);
    }
    // Draw from the merchant's own stock, independent of the sale cursor.
    let mut products = inventory
        .iter()
        .filter_map(|id| snapshot.items.iter().find(|item| &item.item_id == id))
        .cycle();
    for x in [0, 126] {
        panel.rect(x, 16, 34, shelf - 16, OAK);
        panel.rect(x + 2, 16, 30, shelf - 16, SHADE);
        for row in 0..(shelf - 28) / 13 {
            let y = shelf - (row + 1) * 13;
            for i in 0..3 {
                if let Some(item) = products.next() {
                    item_icon(panel, item, x + 2 + i * 10, y);
                }
            }
            panel.rect(x + 1, y + 10, 32, 3, OAK);
            panel.rect(x + 1, y + 10, 32, 1, MAPLE);
            for tag in [5, 15, 25] {
                panel.rect(x + tag, y + 10, 4, 2, PAPER);
                panel.rect(x + tag + 1, y + 11, 2, 1, OAK);
            }
        }
    }
    let stripe = if snapshot.overworld.map_name.contains("Fair") {
        (CORAL, [148, 53, 67])
    } else if inventory.iter().any(|id| id.starts_with("MN_")) {
        (GOLD, OAK)
    } else {
        (MINT, PINE)
    };
    for i in 0..16 {
        let x = 10 * i;
        let (face, hem) = if i % 2 == 0 {
            stripe
        } else {
            (PAPER, MAPLE)
        };
        panel.rect(x, 16, 10, 9, face);
        panel.rect(x + 1, 25, 8, 2, hem);
        panel.rect(x + 2, 27, 6, 1, EDGE);
        panel.rect(x, 22, 10, 1, hem);
    }
    vendor(panel, snapshot, source, shelf);
    panel.rect(0, shelf, 160, 10, OAK);
    panel.rect(0, shelf, 160, 5, MAPLE);
    panel.rect(0, shelf + 5, 160, 1, GOLD);
    for x in (2..160).step_by(12) {
        panel.rect(x, shelf + 6, 1, 4, EDGE);
    }
    // Polished service bell with a plunger and a stepped enamel foot.
    panel.rect(31, shelf + 1, 28, 2, OAK);
    panel.rect(34, shelf - 2, 21, 4, EDGE);
    panel.rect(36, shelf - 1, 17, 1, PINE);
    panel.rect(42, shelf - 14, 5, 4, EDGE);
    panel.rect(43, shelf - 13, 3, 1, GOLD);
    for (dy, half) in [4, 6, 7, 8, 8, 9, 9, 9, 10].into_iter().enumerate() {
        let y = shelf - 11 + dy;
        panel.rect(44 - half, y, 2 * half + 1, 1, EDGE);
        if dy > 0 {
            panel.rect(45 - half, y, 2 * half - 1, 1, MAPLE);
            panel.rect(45 - half, y, 2 * half - 4, 1, GOLD);
        }
    }
    panel.rect(40, shelf - 9, 4, 1, PAPER);
    panel.rect(39, shelf - 8, 2, 3, PAPER);
    panel.rect(36, shelf - 4, 17, 1, OAK);
    panel.rect(101, shelf - 18, 21, 16, EDGE);
    panel.rect(102, shelf - 17, 19, 6, MINT);
    panel.rect(103, shelf - 16, 17, 4, PINE);
    for x in [110, 113, 116] {
        panel.rect(x, shelf - 15, 2, 2, MINT);
    }
    panel.rect(98, shelf - 10, 26, 13, EDGE);
    panel.rect(99, shelf - 9, 24, 10, SKY);
    panel.rect(100, shelf - 3, 22, 3, LAKE);
    panel.rect(108, shelf - 2, 6, 1, GOLD);
    for x in (101..122).step_by(4) {
        panel.rect(x, shelf - 8, 3, 2, PAPER);
        panel.rect(x, shelf - 6, 3, 1, PINE);
    }
}
