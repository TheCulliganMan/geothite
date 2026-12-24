//! A local offer uses the normal script command and party picker. Nothing in
//! the presentation clock can change storage or complete a script command.
use anyhow::{Context, Result};
use crystal_assets::NpcTradeRule;
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, MenuCursor, PendingNpcTradeCommit, PendingScriptPartySelection,
    SpecialBoundaryDisplay, VisiblePcConfirmation, VisiblePcPokemonInfo,
    apply_visible_npc_trade_selection, close_visible_special_boundary, mark_runtime_presentation_dirty,
    mark_runtime_snapshot_dirty, northstar_opening, queue_visible_pokemon_cry,
    queue_visible_shell_sound_effect, resolve_visible_pc_confirmation,
    resolve_visible_script_party_selection, set_shell_action_status, strict_readonly_cursor_index,
    visible_npc_trade_requested_name, visible_pc_pokemon_info,
};

mod art;
mod stage;

pub(super) use art::render;

const RECALL: u16 = 40;
const TRANSIT: u16 = 78;
const ARRIVAL: u16 = 150;
const OPEN: u16 = 190;
const WELCOME: u16 = 216;
const RECEIPT: u16 = 264;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Reveal {
    pub(super) frame: u16,
    outgoing: VisiblePcPokemonInfo,
    incoming: VisiblePcPokemonInfo,
    ball: String,
    trainer: String,
}

fn pending_id(request: &PendingScriptPartySelection) -> Option<&str> {
    match request {
        PendingScriptPartySelection::NpcTrade {
            origin_map_name,
            trade_id,
            ..
        } if origin_map_name.starts_with("Mn") => Some(trade_id),
        _ => None,
    }
}

fn active_id(shell: &BevyRuntimeShell) -> Option<&str> {
    match &shell.pc_confirmation {
        Some(VisiblePcConfirmation::NpcTrade(request)) => pending_id(request),
        Some(VisiblePcConfirmation::NpcTradeExchange(exchange)) => Some(&exchange.trade_id),
        _ if shell.party_menu_open => shell
            .pending_script_party_selection
            .as_ref()
            .and_then(pending_id),
        _ => None,
    }
}

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.npc_trade_reveal.is_some() || active_id(shell).is_some()
}

// This fullscreen modal owns A/B ahead of the script's open text window.
pub(super) fn press(shell: &mut BevyRuntimeShell, confirm: bool) -> Result<()> {
    if shell.npc_trade_reveal.is_some() {
        return close_visible_special_boundary(shell);
    }
    if shell.pc_confirmation.is_some() {
        let yes = strict_readonly_cursor_index(&shell.yes_no_cursor, "pc:confirmation", 2)
            .context("Trade confirmation requires a cursor")? == 0;
        return resolve_visible_pc_confirmation(shell, confirm && yes);
    }
    let selected = if confirm {
        let snapshot = shell.shell.presentation_snapshot()?;
        snapshot.party.slots.get(shell.party_cursor).map(|slot| slot.index)
    } else {
        None
    };
    resolve_visible_script_party_selection(shell, selected)
}

pub(super) fn party_offer<'a>(
    shell: &BevyRuntimeShell,
    snapshot: &'a RuntimeShellSnapshot,
) -> Option<&'a NpcTradeRule> {
    let id = pending_id(shell.pending_script_party_selection.as_ref()?)?;
    snapshot.special.npc_trades.get(id)
}

fn rule<'a>(snapshot: &'a RuntimeShellSnapshot, id: &str) -> Result<&'a NpcTradeRule> {
    snapshot
        .special
        .npc_trades
        .get(id)
        .with_context(|| format!("Missing local trade {id}"))
}

pub(super) fn offer(trade: &NpcTradeRule) -> String {
    format!(
        "{} offers {} for your {}.\nChoose a partner?",
        trade.original_trainer_name,
        trade.offered_species.replace('_', " "),
        visible_npc_trade_requested_name(trade),
    )
}

pub(super) fn first_match(shell: &BevyRuntimeShell, id: &str) -> Result<Option<usize>> {
    let snapshot = shell.shell.snapshot()?;
    let trade = rule(&snapshot, id)?;
    Ok(snapshot
        .party
        .slots
        .iter()
        .position(|slot| trade.accepts(&slot.pokemon)))
}

pub(super) fn no_match(shell: &BevyRuntimeShell, id: &str) -> Result<String> {
    let snapshot = shell.shell.snapshot()?;
    let requested = visible_npc_trade_requested_name(rule(&snapshot, id)?);
    Ok(format!("Bring {requested}\nnext time!"))
}

pub(super) fn reply(trade: &NpcTradeRule, result: &str) -> String {
    match result {
        "1" => format!(
            "I'm looking for\n{}.",
            visible_npc_trade_requested_name(trade)
        ),
        "2" => format!("Take care of {}!", trade.nickname),
        _ => "No rush. I'll be\nhere if you decide.".into(),
    }
}

pub(super) fn confirm(shell: &mut BevyRuntimeShell, exchange: PendingNpcTradeCommit) -> Result<()> {
    let snapshot = shell.shell.snapshot()?;
    let trade = rule(&snapshot, &exchange.trade_id)?;
    let partner = snapshot
        .party
        .slots
        .iter()
        .find(|slot| slot.index == exchange.party_index)
        .context("Trade partner left the party")?;
    let mon = &partner.pokemon;
    let held = mon
        .item
        .as_deref()
        .map_or_else(String::new, |id| format!(" with {}", id.replace('_', " ")));
    shell.pc_notice = Some(format!(
        "Trade {} Lv.{}{} for {}'s {}?",
        mon.nickname,
        mon.level,
        held,
        trade.original_trainer_name,
        trade.offered_species.replace('_', " ")
    ));
    shell.pc_confirmation = Some(VisiblePcConfirmation::NpcTradeExchange(exchange));
    // A second tap on the party row must never transfer a partner.
    shell.yes_no_cursor = Some(MenuCursor {
        surface_id: "pc:confirmation".into(),
        option_index: 1,
    });
    set_shell_action_status(shell, "TRADE THIS PARTNER?");
    Ok(())
}

pub(super) fn answer(
    shell: &mut BevyRuntimeShell,
    exchange: PendingNpcTradeCommit,
    accepted: bool,
) -> Result<()> {
    let state = shell.shell.session().state();
    let index = exchange.party_index;
    let outgoing = state
        .storage
        .party
        .pokemon
        .get(index)
        .and_then(Option::as_ref)
        .filter(|_| accepted)
        .map(|mon| {
            (
                visible_pc_pokemon_info(mon),
                mon.capture_ball_id().to_owned(),
            )
        });
    let id = exchange.trade_id;
    apply_visible_npc_trade_selection(
        shell,
        exchange.origin_map_name,
        exchange.source_script,
        exchange.command_index,
        id.clone(),
        outgoing.as_ref().map(|_| index),
    )?;
    let Some((outgoing, ball)) = outgoing else {
        return Ok(());
    };
    let state = shell.shell.session().state();
    let scripts = &state.script_runtime;
    if scripts
        .variables
        .get("_npc_trade_result")
        .map(String::as_str)
        != Some("2")
        || !scripts.completed_trades.contains(&id)
    {
        return Ok(());
    }
    // The cartridge compacts the party, then appends the received partner.
    // Read its actual nickname, form, item, level and OT after the mutation.
    let incoming = state
        .storage
        .party
        .pokemon
        .iter()
        .rev()
        .flatten()
        .next()
        .context("Completed trade has no received partner")?;
    let trainer = incoming.original_trainer_name.clone();
    let incoming = visible_pc_pokemon_info(incoming);
    let still = northstar_opening::prefers_reduced_motion();
    shell.pc_notice = None;
    shell.special_boundary = Some(SpecialBoundaryDisplay {
        label: "MnNpcTradeReveal".into(),
        details: vec![
            format!("Sent {} to {trainer}.", outgoing.nickname),
            format!(
                "Received {} ({}) Lv.{}.",
                incoming.nickname, incoming.species_id, incoming.level
            ),
        ],
    });
    let cry = if still { &incoming } else { &outgoing };
    let _ = queue_visible_pokemon_cry(shell, &cry.species_id, "npc_trade");
    shell.npc_trade_reveal = Some(Reveal {
        frame: if still { RECEIPT } else { 0 },
        outgoing,
        incoming,
        ball,
        trainer,
    });
    set_shell_action_status(shell, "TRADE COMPLETE");
    mark_runtime_snapshot_dirty(shell);
    Ok(())
}

// The same elapsed LCD ticks serve native and browser. Each sound threshold
// fires at most once even if several frames arrive together. Missing optional
// audio cannot block a trade or delay its receipt.
pub(super) fn advance(shell: &mut BevyRuntimeShell, ticks: u32) {
    let Some(scene) = &mut shell.npc_trade_reveal else {
        return;
    };
    let previous = scene.frame;
    if previous == RECEIPT || ticks == 0 {
        return;
    }
    let frame = previous
        .saturating_add(ticks.min(u32::from(RECEIPT)) as u16)
        .min(RECEIPT);
    scene.frame = frame;
    let crossed = |at| previous < at && at <= frame;
    let cry = crossed(WELCOME).then(|| scene.incoming.species_id.clone());
    for (at, effect) in [
        (RECALL, "SFX_BALL_POOF"),
        (TRANSIT, "SFX_WARP_TO"),
        (ARRIVAL, "SFX_WARP_FROM"),
        (OPEN, "SFX_BALL_POOF"),
    ] {
        if crossed(at) {
            let _ = queue_visible_shell_sound_effect(shell, effect);
        }
    }
    if let Some(id) = cry {
        let _ = queue_visible_pokemon_cry(shell, &id, "npc_trade");
    }
    mark_runtime_presentation_dirty(shell);
}

// Explicit input skips only the movie. The receipt always gets a separate
// acknowledgement and the original boundary then resumes the NPC script.
pub(super) fn acknowledge(shell: &mut BevyRuntimeShell) -> bool {
    let Some(scene) = &mut shell.npc_trade_reveal else {
        return false;
    };
    if scene.frame == RECEIPT {
        shell.npc_trade_reveal = None;
        mark_runtime_snapshot_dirty(shell);
        return false;
    }
    scene.frame = RECEIPT;
    mark_runtime_presentation_dirty(shell);
    true
}

pub(super) fn finish_text_reveal(shell: &mut BevyRuntimeShell) {
    if let Some(scene) = &mut shell.npc_trade_reveal {
        scene.frame = RECEIPT;
    }
}
