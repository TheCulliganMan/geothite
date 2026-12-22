//! The Minnesota team sheet and its battle, switch and item targets.
#[path = "northstar_party.rs"]
pub(super) mod field;
#[path = "minnesota_switch.rs"]
pub(super) mod switch;
use anyhow::{Context, Result};
use crystal_assets::GameDataSet;
use crystal_core::models::{Item, Pokemon};
use crystal_core::systems::battle_items::{
    BattleItemError, apply_active_battle_item_effect, apply_battle_pp_item_effect,
};
use crystal_runtime::{RuntimePartySlotSnapshot, RuntimeShellSnapshot};

use super::battle_panel::{CORAL, GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use super::{
    BattlePackTargetMode, BevyRuntimeShell, battle_hud_hp_pixels, carried_battle_non_ball_item_ids,
    normalize_boot_text, party_status_token, strict_readonly_cursor_index, visible_hp_zone,
};

const SKY: Ink = [157, 215, 246];
const SLATE: Ink = [63, 92, 116];
const PINE: Ink = [9, 80, 71];
const RUST: Ink = [127, 34, 40];
const TOP: usize = 20;
const ROW: usize = 16;
const FOOT: usize = TOP + ROW * 6;

pub(super) struct Target<'a> {
    item: &'a str,
    effect: Effect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    Restore(u16),
    RestorePp(u16),
    Cure,
    ChooseMove,
    Unchanged,
    Unknown,
}

/// Read the highlighted stack in pocket order. A medicine preview runs only on
/// a detached copy of the selected partner. No bag, turn or RNG is involved.
pub(super) fn target<'a>(
    snapshot: &RuntimeShellSnapshot,
    shell: &'a BevyRuntimeShell,
    selected: usize,
) -> Result<Option<Target<'a>>> {
    let Some(mode) = shell.battle_pack_target_mode else {
        return Ok(None);
    };
    let ids = carried_battle_non_ball_item_ids(snapshot);
    let index = strict_readonly_cursor_index(&shell.bag_cursor, "battle:bag-items", ids.len())
        .context("battle target has no selected item")?;
    let item = shell
        .runtime
        .data()
        .items
        .get(&ids[index])
        .context("battle target has no item data")?;
    let effect = match snapshot.party.slots.get(selected) {
        None => Effect::Unknown,
        Some(slot) if slot.pokemon.is_egg => Effect::Unchanged,
        Some(slot) if mode == BattlePackTargetMode::PartyMove => {
            if slot.pokemon.moves.is_empty() {
                Effect::Unchanged
            } else {
                Effect::ChooseMove
            }
        }
        Some(slot) => preview(&slot.pokemon, item, shell.runtime.data()),
    };
    Ok(Some(Target {
        item: &item.name,
        effect,
    }))
}

fn preview(mon: &Pokemon, item: &Item, data: &GameDataSet) -> Effect {
    let mut projected = mon.clone();
    let outcome = if item.pp_restore_scope.as_deref() == Some("POKEMON") {
        apply_battle_pp_item_effect(&mut projected, item, &data.moves, None, false)
    } else {
        apply_active_battle_item_effect(&mut projected, item, false)
    };
    match outcome {
        Ok(outcome) if !outcome.pp_changes.is_empty() => Effect::RestorePp(
            outcome
                .pp_changes
                .iter()
                .map(|delta| u16::from(delta.pp_after.saturating_sub(delta.pp_before)))
                .sum(),
        ),
        Ok(outcome) if outcome.hp_after > outcome.hp_before => Effect::Restore(outcome.hp_after),
        Ok(outcome)
            if outcome.status_before != outcome.status_after
                || outcome.confusion_turns_after < outcome.confusion_turns_before =>
        {
            Effect::Cure
        }
        Err(
            BattleItemError::TargetEgg { .. }
            | BattleItemError::NoTargetChange { .. }
            | BattleItemError::TargetFainted { .. },
        ) => Effect::Unchanged,
        _ => Effect::Unknown,
    }
}

pub(super) fn render(
    slots: &[RuntimePartySlotSnapshot],
    selected: usize,
    action: Option<usize>,
    target: Option<Target<'_>>,
    option_count: usize,
    backdrop: Option<&[u8]>,
    matchup: Option<&switch::Preview>,
    partner: Option<usize>,
) -> Panel {
    let mut panel = Panel::new(160, 144);
    panel.rect(0, 0, 160, 144, NIGHT);
    // Show the current encounter's landscape in the space left by short
    // parties. Never expose the underlying battlers, even in the 3D view.
    let lines = ROW * 6_usize.saturating_sub(slots.len());
    let stride = 160 * 4;
    if let Some(scene) = backdrop.and_then(|rgba| rgba.get(..lines * stride)) {
        panel.pixels[(FOOT - lines) * stride..FOOT * stride].copy_from_slice(scene);
    }
    roster(
        &mut panel,
        slots,
        selected,
        target.as_ref().map(|target| target.item),
        matchup,
        Mode::Battle { partner },
    );
    let can_cancel = option_count > slots.len();
    if matchup.is_some() {
        panel.label(
            103,
            6,
            if can_cancel { "B CANCEL" } else { "SEND OUT" },
            MINT,
        );
        return panel;
    }
    panel.rect(0, FOOT, 160, 1, MINT);
    if let Some(action) = action {
        if let Some(slot) = slots.get(selected) {
            panel.label(6, 121, &nickname(slot), GOLD);
        }
        // All three choices stay below the final member, even for a full team.
        panel.rect(105, FOOT + 1, 55, 27, LAKE);
        for (i, label) in ["SWITCH", "STATS", "CANCEL"].into_iter().enumerate() {
            choice(&mut panel, FOOT + 1 + i * 9, label, i == action);
        }
    } else {
        if let Some(target) = target {
            effect_caption(&mut panel, target.effect, slots, selected);
        } else {
            let prompt = if can_cancel {
                "CHOOSE A POKÉMON"
            } else {
                "SEND OUT A POKÉMON"
            };
            panel.label(6, 121, prompt, PAPER);
        }
        if can_cancel {
            choice(&mut panel, 124, "CANCEL", selected == slots.len());
        }
    }
    panel.rect(6, 131, 9, 9, MINT);
    panel.label(8, 132, "A", NIGHT);
    panel.label(19, 132, "SELECT", PAPER);
    if can_cancel || action.is_some() {
        panel.rect(62, 131, 9, 9, SKY);
        panel.label(64, 132, "B", NIGHT);
        panel.label(75, 132, "BACK", PAPER);
    }
    panel
}

#[derive(Clone, Copy)]
enum Mode {
    Battle { partner: Option<usize> },
    Field { moving: Option<usize> },
}

fn roster(
    panel: &mut Panel,
    slots: &[RuntimePartySlotSnapshot],
    selected: usize,
    target: Option<&str>,
    matchup: Option<&switch::Preview>,
    mode: Mode,
) {
    for (delta, half) in [5, 2, 1, 1, 0, 0].into_iter().enumerate() {
        panel.rect(10 - half, 9 - delta, half * 2 + 1, 1, GOLD);
        panel.rect(10 - half, 9 + delta, half * 2 + 1, 1, GOLD);
    }
    panel.rect(9, 8, 3, 3, PAPER);
    let title = target.map_or_else(
        || "PARTY".to_owned(),
        |item| {
            normalize_boot_text(item)
                .replace('_', " ")
                .to_uppercase()
                .chars()
                .take(13)
                .collect()
        },
    );
    if let Some(preview) = matchup {
        panel.label(20, 6, &preview.opponent, PAPER);
    } else if target.is_some() {
        panel.label(20, 6, &title, PAPER);
    } else {
        panel.title(20, 6, &title, PAPER);
    }
    let mut ready = 0;
    for i in 0..6 {
        let x = 58 + i * 7;
        let Some(slot) = slots.get(i) else {
            if target.is_none() && matchup.is_none() {
                panel.rect(x + 1, 8, 3, 3, SLATE);
            }
            continue;
        };
        let available = !slot.pokemon.is_egg && slot.pokemon.hp > 0;
        ready += usize::from(available);
        if target.is_none() && matchup.is_none() {
            let pip = if available { MINT } else { CORAL };
            panel.rect(x, 8, 5, 3, pip);
            panel.rect(x + 1, 7, 3, 5, pip);
        }
        let label = match mode {
            Mode::Field { moving } if moving == Some(i) => "MOVING",
            Mode::Field { .. } if available && ready == 1 => "LEAD",
            Mode::Battle { partner }
                if slot.is_active_battle_pokemon
                    || (partner == Some(slot.index) && slot.pokemon.hp > 0) =>
            {
                "ACTIVE"
            }
            _ => "",
        };
        row(panel, TOP + i * ROW, slot, selected == i, label);
    }
    if let Some(preview) = matchup {
        panel.rect(0, FOOT, 160, 1, MINT);
        panel.label(5, 119, &preview.types, GOLD);
        panel.label(120, 119, "A PICK", MINT);
        panel.label(5, 128, &preview.incoming, SKY);
        panel.label(
            5,
            137,
            &preview.coverage,
            if preview.fatal { CORAL } else { PAPER },
        );
    } else if target.is_some() && matches!(mode, Mode::Field { .. }) {
        panel.label(103, 6, "GIVE TO?", MINT);
    } else {
        panel.label(103, 6, &format!("{ready}/{} READY", slots.len()), MINT);
    }
    panel.rect(0, 17, 160, 1, LAKE);
    panel.rect(4, 17, 49, 1, MINT);
    panel.rect(55, 17, 3, 1, GOLD);
}

fn effect_caption(
    panel: &mut Panel,
    effect: Effect,
    slots: &[RuntimePartySlotSnapshot],
    selected: usize,
) {
    let Some(slot) = slots.get(selected) else {
        panel.label(6, 121, "RETURN TO PACK", SKY);
        return;
    };
    match effect {
        Effect::Restore(after) => {
            let mon = &slot.pokemon;
            let before = battle_hud_hp_pixels(mon.hp, mon.max_hp);
            let end = battle_hud_hp_pixels(after, mon.max_hp);
            // A pale striped extension previews only the recoverable part.
            for i in before..end {
                let ink = if (i - before).is_multiple_of(2) {
                    PAPER
                } else {
                    SKY
                };
                panel.rect(42 + usize::from(i), TOP + selected * ROW + 9, 1, 5, ink);
            }
            let gain = after.saturating_sub(mon.hp);
            let text = format!("HP {}→{} +{gain}", mon.hp, after);
            let label = if text.chars().count() <= 16 {
                text
            } else {
                format!("+{gain} HP")
            };
            panel.label(6, 121, &label, MINT);
        }
        Effect::RestorePp(gain) => panel.label(6, 121, &format!("+{gain} PP TOTAL"), MINT),
        Effect::Cure => panel.label(6, 121, "CURE STATUS", MINT),
        Effect::ChooseMove => panel.label(6, 121, "CHOOSE A MOVE", SKY),
        Effect::Unchanged => panel.label(6, 121, "NO EFFECT", CORAL),
        Effect::Unknown => panel.label(6, 121, "USE ON WHOM?", PAPER),
    }
}

fn choice(panel: &mut Panel, y: usize, label: &str, selected: bool) {
    panel.rect(107, y, 51, 9, if selected { GOLD } else { LAKE });
    if selected {
        panel.label(109, y + 1, ">", NIGHT);
    }
    panel.label(117, y + 1, label, if selected { NIGHT } else { PAPER });
}

fn nickname(slot: &RuntimePartySlotSnapshot) -> String {
    slot.pokemon
        .nickname
        .to_uppercase()
        .chars()
        .take(10)
        .collect()
}

fn row(panel: &mut Panel, y: usize, slot: &RuntimePartySlotSnapshot, selected: bool, label: &str) {
    let mon = &slot.pokemon;
    let (face, text, accent, warning) = if selected {
        (GOLD, NIGHT, PINE, RUST)
    } else if label == "MOVING" {
        (MINT, NIGHT, PINE, RUST)
    } else {
        (LAKE, PAPER, MINT, CORAL)
    };
    panel.rect(1, y, 158, 15, face);
    // Center the full 16px walk on paper. Keep the cursor and held badge
    // in their own 8px column, clear of the creature on either step.
    panel.rect(7, y, 18, 16, if selected { PAPER } else { [218, 234, 230] });
    if selected {
        let offset = if mon.item.is_some() { 0 } else { 4 };
        panel.label(1, y + offset, ">", NIGHT);
    }
    panel.label(28, y, &nickname(slot), text);
    panel.label(121, y, label, accent);
    if mon.is_egg {
        panel.label(28, y + 8, "EGG", accent);
        return;
    }
    panel.label(91, y, &format!("LV{}", mon.level), text);
    let status = super::minnesota_battle::battle_status_token(mon.status.as_deref())
        .filter(|_| mon.hp != 0)
        .unwrap_or_else(|| party_status_token(mon));
    if status != "OK" {
        panel.label(139, y + 8, status, warning);
    }
    let hp = format!("{}/{}", mon.hp.min(999), mon.max_hp.min(999));
    panel.label(136 - hp.len() * 6, y + 8, &hp, text);
    panel.label(28, y + 8, "HP", text);
    let fill = battle_hud_hp_pixels(mon.hp, mon.max_hp);
    let color = match visible_hp_zone(fill) {
        0 => CORAL,
        1 => GOLD,
        _ => MINT,
    };
    panel.rect(41, y + 8, 50, 7, NIGHT);
    panel.rect(42, y + 9, 48, 5, SLATE);
    panel.rect(42, y + 9, usize::from(fill), 5, color);
    for x in [54, 66, 78] {
        panel.rect(x, y + 9, 1, 2, NIGHT);
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::models::{BaseStats, Dv, PokemonSpecies};

    use super::*;

    fn team() -> [RuntimePartySlotSnapshot; 6] {
        std::array::from_fn(|index| {
            let species =
                PokemonSpecies::new_for_tests("KINDLIT", BaseStats::new(40, 50, 60, 70, 80, 90));
            let mut pokemon = Pokemon::new_for_tests(species, 100, Dv::from_non_hp(9, 9, 9, 9));
            pokemon.nickname = "LONGNAME10".into();
            pokemon.max_hp = 999;
            pokemon.hp = [0, 400, 999, 999, 999, 1][index];
            pokemon.is_egg = index == 4;
            pokemon.status = (index == 2).then(|| "POISON".into());
            RuntimePartySlotSnapshot {
                index,
                pokemon,
                is_active_battle_pokemon: index == 3,
            }
        })
    }

    fn pixel(panel: &Panel, x: usize, y: usize) -> &[u8] {
        let start = (y * 160 + x) * 4;
        &panel.pixels[start..start + 3]
    }

    #[test]
    fn full_party_keeps_every_hp_row_clear_of_actions() {
        let slots = team();
        let base = render(&slots, 5, None, None, 7, None, None, None);
        for (i, ink) in [(0, SLATE), (1, GOLD), (2, MINT), (3, MINT), (5, CORAL)] {
            assert_eq!(pixel(&base, 42, TOP + ROW * i + 11), ink);
        }
        // The EGG label overlaps the left edge of a regular member's gauge.
        let egg_y = TOP + ROW * 4 + 11;
        assert_eq!(pixel(&base, 42, egg_y), MINT);
        assert!((46..91).all(|x| pixel(&base, x, egg_y) == LAKE));
        assert_eq!(pixel(&base, 43, TOP + ROW * 5 + 11), SLATE);
        assert_eq!(pixel(&base, 139, TOP + 8), CORAL, "fainted");
        assert_eq!(pixel(&base, 139, TOP + 2 * ROW + 8), CORAL, "poison");
        assert_eq!(pixel(&base, 122, TOP + 3 * ROW), MINT, "active");
        for action in 0..3 {
            let menu = render(&slots, 5, Some(action), None, 7, None, None, None);
            let end = FOOT * 160 * 4;
            assert_eq!(&base.pixels[..end], &menu.pixels[..end]);
            assert_eq!(pixel(&menu, 107, FOOT + 1 + action * 9), GOLD);
        }
    }

    #[test]
    fn only_cancellable_targets_show_cancel_and_back() {
        let slots = team();
        let forced = render(&slots[..2], 1, None, None, 2, None, None, None);
        assert_eq!(pixel(&forced, 107, 124), NIGHT);
        assert_eq!(pixel(&forced, 62, 131), NIGHT);
        let scenery = vec![255; 160 * 96 * 4];
        for item in [
            None,
            Some(Target {
                item: "POTION",
                effect: Effect::Unknown,
            }),
        ] {
            let target = render(&slots[..2], 2, None, item, 3, Some(&scenery), None, None);
            assert_eq!(pixel(&target, 107, 124), GOLD);
            assert_eq!(pixel(&target, 62, 131), SKY);
            assert_eq!(pixel(&target, 50, TOP + ROW * 2), [255; 3]);
            assert!(target.pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
    }
}
