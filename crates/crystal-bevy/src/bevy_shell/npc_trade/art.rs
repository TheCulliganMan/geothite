//! One 160x144 raster for local trade questions, list, animation and receipt.
//! The menu text and the preview use the same rule and the same selected slot.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Commands, Image};
use crystal_assets::NpcTradeRule;
use crystal_runtime::RuntimeShellSnapshot;

use super::{active_id, rule, stage};
use crate::bevy_shell::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    BevyRuntimeShell, PokemonSpriteSide, RenderedTilesetArt, VisiblePcConfirmation, capture_art,
    northstar_pc, northstar_window, pokemon_frame_for_art, visible_npc_trade_requested_name,
    visible_pc_pokemon_info,
};

const SEA: Ink = [28, 94, 99];
const FADED: Ink = [168, 194, 203];

pub(in crate::bevy_shell) fn render(
    commands: &mut Commands,
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    if let Some(scene) = &shell.npc_trade_reveal {
        stage::draw(&mut panel, scene, shell, snapshot, art, images);
    } else {
        let id = active_id(shell).context("No local offer")?;
        let trade = rule(snapshot, id)?;
        if shell.party_menu_open {
            party(&mut panel, trade, shell, snapshot);
        } else {
            compare(&mut panel, trade, shell, snapshot, art, images);
        }
    }
    northstar_pc::fullscreen(panel, commands, art, images, 7.5)
}

pub(super) fn fit(text: &str, limit: usize) -> String {
    let text = text.replace('_', " ").to_uppercase();
    if text.chars().count() <= limit {
        return text;
    }
    text.chars().take(limit - 1).chain(['…']).collect()
}

pub(super) fn center(p: &mut Panel, mid: usize, y: usize, text: &str, ink: Ink) {
    p.label(mid.saturating_sub(text.chars().count() * 3), y, text, ink);
}

pub(super) fn header(p: &mut Panel, text: &str) {
    p.rect(0, 0, 160, 16, NIGHT);
    p.rect(0, 15, 160, 1, LAKE);
    northstar_window::star(p, 9, 7, GOLD);
    northstar_window::star(p, 150, 7, GOLD);
    center(p, 80, 4, &fit(text, 21), PAPER);
}

pub(super) fn item(snapshot: &RuntimeShellSnapshot, id: Option<&str>) -> String {
    let Some(id) = id.filter(|s| !matches!(*s, "" | "NO_ITEM")) else {
        return "NO ITEM".into();
    };
    snapshot
        .items
        .iter()
        .find(|entry| entry.item_id == id)
        .map_or_else(|| id.replace('_', " "), |entry| entry.name.clone())
}

// Use the same cached, transparent, palette-correct pictures as the Pokédex.
// A missing optional picture leaves the ball and the full species label intact.
pub(super) struct Portrait<'a> {
    pub(super) id: &'a str,
    pub(super) shiny: bool,
    pub(super) center: usize,
    pub(super) base: usize,
    pub(super) size: usize,
    pub(super) light: bool,
}

impl Portrait<'_> {
    pub(super) fn draw(
        &self,
        p: &mut Panel,
        shell: &BevyRuntimeShell,
        art: &mut RenderedTilesetArt,
        images: &mut Assets<Image>,
    ) {
        let sprite = pokemon_frame_for_art(
            art,
            &shell.asset_root,
            self.id,
            PokemonSpriteSide::Front,
            self.shiny,
            images,
        );
        let source = sprite
            .as_ref()
            .and_then(|frame| images.get(&frame.handle))
            .and_then(|image| {
                let (w, h) = (image.width() as usize, image.height() as usize);
                let pixels = image.data.as_deref()?;
                (w > 0 && h > 0 && pixels.len() == w * h * 4).then_some((w, h, pixels))
            });
        let Some((w, h, pixels)) = source else {
            capture_art::icon(
                &mut p.pixels,
                "POKE_BALL",
                self.center - 8,
                self.base - 22,
                16,
            );
            return;
        };
        let bound = w.max(h);
        let size = self.size.min(bound);
        let width = (size * w / bound).max(1);
        let height = (size * h / bound).max(1);
        for y in 0..height {
            for x in 0..width {
                let i = ((y * h / height) * w + x * w / width) * 4;
                if pixels[i + 3] == 0 {
                    continue;
                }
                let ink = if self.light {
                    PAPER
                } else {
                    [pixels[i], pixels[i + 1], pixels[i + 2]]
                };
                p.rect(
                    self.center + x - width / 2,
                    self.base + y - height,
                    1,
                    1,
                    ink,
                );
            }
        }
    }
}

fn compare(
    p: &mut Panel,
    trade: &NpcTradeRule,
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    let slot = match &shell.pc_confirmation {
        Some(VisiblePcConfirmation::NpcTradeExchange(exchange)) => snapshot
            .party
            .slots
            .iter()
            .find(|slot| slot.index == exchange.party_index),
        _ => None,
    };
    let selected = slot.map(|slot| visible_pc_pokemon_info(&slot.pokemon));
    let available = snapshot
        .party
        .slots
        .iter()
        .any(|slot| trade.accepts(&slot.pokemon));
    let title = format!("TRADE WITH {}?", trade.original_trainer_name);
    header(p, &title);
    let requested = visible_npc_trade_requested_name(trade);
    for (x, description, ink, ground, id, shiny) in [
        (
            39,
            "YOU SEND",
            CORAL,
            [251, 226, 192],
            requested.as_str(),
            selected.as_ref().is_some_and(|s| s.is_shiny),
        ),
        (
            121,
            "YOU GET",
            MINT,
            [203, 237, 221],
            trade.offered_species.as_str(),
            false,
        ),
    ] {
        let left = x - 35;
        center(p, x, 19, description, ink);
        p.rect(left + 2, 29, 66, 52, ground);
        p.rect(left, 31, 70, 48, ground);
        p.rect(left + 3, 78, 64, 3, ink);
        p.rect(x - 22, 74, 44, 3, [143, 169, 161]);
        p.rect(x - 17, 73, 34, 5, [143, 169, 161]);
        let sending = x == 39;
        let pic = if sending {
            selected
                .as_ref()
                .map_or(&trade.requested_species, |s| &s.frontpic_asset_id)
        } else {
            &trade.offered_species
        };
        Portrait {
            id: pic,
            shiny,
            center: x,
            base: 76,
            size: 46,
            light: false,
        }
        .draw(p, shell, art, images);
        center(p, x, 84, &fit(id, 12), PAPER);
    }
    // The opposing arrowheads sit in the gap between plates.
    for (y, sign, ink) in [(50, 1_i32, CORAL), (60, -1, MINT)] {
        p.rect(76, y, 8, 2, ink);
        for i in 0..4 {
            let x = (80 + sign * i as i32) as usize;
            p.rect(x, y - 3 + i, 1, 8 - 2 * i, ink);
        }
    }
    let received = item(snapshot, Some(&trade.held_item));
    if let (Some(slot), Some(partner)) = (slot, &selected) {
        let level = format!("LV{}", partner.level);
        // A default nickname repeats the species. Show the chosen slot so
        // even two matches at the same level can be told apart before consent.
        let name = if partner.nickname.eq_ignore_ascii_case(&partner.species_id) {
            format!("SLOT {}", slot.index + 1)
        } else {
            fit(&partner.nickname, 12)
        };
        center(p, 39, 94, &name, FADED);
        center(p, 121, 94, &fit(&trade.nickname, 12), FADED);
        let given = item(snapshot, partner.held_item.as_deref());
        center(p, 39, 104, &fit(&given, 12), CORAL);
        center(p, 121, 104, &fit(&received, 12), MINT);
        p.label(6, 119, &format!("BOTH {level}"), GOLD);
        let note = if snapshot.party.slots.len() == 1 {
            "ONLY PARTNER"
        } else if partner.held_item.is_some() {
            "ITEM GOES TOO"
        } else {
            "FINAL CHOICE"
        };
        p.label(6, 131, note, PAPER);
    } else {
        let description = if received == "NO ITEM" {
            format!("NICKNAME: {}", trade.nickname)
        } else {
            format!("{} HOLDS {received}", trade.nickname)
        };
        center(p, 80, 96, &fit(&description, 25), GOLD);
        center(p, 80, 106, "SAME LEVEL AS YOURS", FADED);
        p.label(
            6,
            120,
            if available {
                "CHOOSE FROM"
            } else {
                "NO MATCH IN"
            },
            PAPER,
        );
        p.label(
            6,
            131,
            if available {
                "YOUR PARTY?"
            } else {
                "YOUR PARTY"
            },
            if available { PAPER } else { CORAL },
        );
    }
    let yes = shell
        .yes_no_cursor
        .as_ref()
        .is_some_and(|cursor| cursor.option_index == 0);
    let action = if selected.is_some() {
        "TRADE"
    } else if available {
        "CHOOSE"
    } else {
        "OK"
    };
    for (y, name, chosen) in [(116, action, yes), (130, "CANCEL", !yes)] {
        p.rect(92, y, 64, 13, if chosen { GOLD } else { LAKE });
        if chosen {
            p.label(96, y + 3, "→", NIGHT);
        }
        p.label(106, y + 3, name, if chosen { NIGHT } else { PAPER });
    }
}

fn party(
    p: &mut Panel,
    trade: &NpcTradeRule,
    shell: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
) {
    header(
        p,
        &format!("PICK {}", visible_npc_trade_requested_name(trade)),
    );
    let slots = &snapshot.party.slots;
    for (row, slot) in slots.iter().enumerate() {
        let mon = &slot.pokemon;
        let matched = trade.accepts(mon);
        let selected = shell.party_cursor == row;
        let y = 18 + 15 * row;
        let face = if selected {
            PAPER
        } else if matched {
            SEA
        } else {
            LAKE
        };
        let ink = if selected {
            NIGHT
        } else if matched {
            PAPER
        } else {
            FADED
        };
        p.rect(3, y, 154, 14, face);
        p.rect(3, y, 3, 14, if matched { MINT } else { FADED });
        if selected {
            p.label(8, y + 3, "→", NIGHT);
        }
        let name = if mon.is_egg { "EGG" } else { &mon.nickname };
        p.label(17, y + 3, &fit(name, 10), ink);
        if !mon.is_egg {
            p.label(82, y + 3, &format!("LV{}", mon.level), ink);
        }
        p.label(118, y + 3, if matched { "MATCH" } else { "-" }, ink);
    }
    let cancel = shell.party_cursor == slots.len();
    p.rect(3, 109, 154, 13, if cancel { GOLD } else { LAKE });
    center(p, 80, 112, "CANCEL", if cancel { NIGHT } else { PAPER });
    let hint = match slots.get(shell.party_cursor) {
        Some(slot) if !trade.accepts(&slot.pokemon) => "CHOOSE A MATCH".into(),
        Some(slot) => format!("HOLDS {}", item(snapshot, slot.pokemon.item.as_deref())),
        None => "KEEP YOUR PARTY".into(),
    };
    center(p, 80, 130, &fit(&hint, 25), GOLD);
}
