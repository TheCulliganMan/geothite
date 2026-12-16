//! The field session stays parked for the entire match. Neither an opponent's
//! held item nor a rental can enter permanent storage. Field money, faint
//! counters, random stream, quest flags and Pokédex observations stay intact.
use anyhow::{Context, Result, ensure};
use crystal_core::battle::damage::Weather;
use crystal_core::battle::start::{self, TrainerBattleStart, TrainerBattleStartStatus};
use crystal_core::battle::turn;
use crystal_core::models::{self, Party};
use crystal_core::northstar::frontier::{MATCH_SCRIPT, Venue};
use crystal_core::state::BattleMemory;
use crystal_runtime::RuntimeOverworldSession;

use super::super::{
    BevyRuntimeShell, mark_runtime_snapshot_dirty, prepare_visible_battle_entry,
    queue_visible_current_music, reset_visible_battle_exit_state,
    reset_visible_battle_presentation, reset_visible_music_state,
};
use super::league;
use super::session::{Page, ResultCard, Session};

pub(in crate::bevy_shell) fn in_match(shell: &BevyRuntimeShell) -> bool {
    shell
        .frontier
        .as_ref()
        .is_some_and(|ui| ui.campaign.is_some())
}

fn stage(shell: &BevyRuntimeShell, ui: &Session) -> Result<Box<RuntimeOverworldSession>> {
    let data = shell.runtime.data();
    let mut session = Box::new(shell.shell.session().clone());
    let state = session.state_mut();
    let tour = state
        .northstar
        .frontier
        .tour
        .as_ref()
        .context("missing Frontier course")?;
    ensure!(
        (state.hall_of_fame.count > 0 || !state.hall_of_fame.entries.is_empty())
            && state.link_session.link_mode == 0
            && matches!(state.battle, BattleMemory::Inactive)
            && tour.venue == ui.venue,
        "not at the Frontier desk"
    );
    let round = ui.opponent.as_ref().context("missing challenger")?;
    let trainer = data
        .trainers
        .trainers
        .get(&round.trainer_id)
        .context("uncatalogued trainer")?;
    let weather = league::weather(ui.venue, tour.wins);
    let mut party = Party::default();
    let order: Vec<_> = if ui.venue == Venue::Grandstand {
        ensure!(ui.order.len() == 4, "choose a team of four");
        ui.order.clone()
    } else {
        (0..ui.team.len()).collect()
    };
    for slot in order {
        let mut mon = ui.team.get(slot).context("unregistered partner")?.clone();
        mon.original_trainer_id = state.player_id;
        mon.original_trainer_name.clone_from(&state.player_name);
        if ui.venue == Venue::Mine && !ui.ore {
            // The spring cannot revive a knocked-out partner. It refills PP
            // even if the current lead entered the tunnel at full health.
            if mon.hp > 0 {
                mon.hp = mon.max_hp.min(mon.hp + (mon.max_hp * 35).div_ceil(100));
                for m in &mut mon.moves {
                    let cap = models::max_move_pp(data.moves[&m.name].pp, m.pp_ups);
                    m.current_pp = cap.min(m.current_pp.saturating_add(5));
                }
            }
        }
        ensure!(party.add_pokemon(mon), "invalid registration length");
    }
    state.storage.party = party;
    state.sync_party_from_storage();
    state.bag = Default::default();
    let start = TrainerBattleStartStatus::Started(TrainerBattleStart {
        battle_type: "BATTLETYPE_BATTLE_TOWER".into(),
        trainer_class: trainer.trainer_class.clone(),
        trainer_id: trainer.trainer_id.clone(),
        trainer_name: round.name.clone(),
        seen_text: String::new(),
        event_flag: String::new(),
        win_text: String::new(),
        loss_text: String::new(),
        callback: String::new(),
        source_script: MATCH_SCRIPT.into(),
        enemy_pokemon: round.team.first().context("empty challenger team")?.clone(),
        enemy_party: round.team.clone(),
        reward: 0,
        encounter_music: trainer.encounter_music.clone(),
        ai_move_flags: trainer.ai_move_flags,
        ai_item_switch_flags: trainer.ai_item_switch_flags,
        ai_layers: trainer.ai_layers.clone(),
    });
    start::activate_trainer_battle_start_status(state, &start, &data.items)
        .context("stage Frontier exhibition")?;
    if ui.venue == Venue::Arena {
        ensure!(
            state
                .script_runtime
                .active_battle_combat
                .as_ref()
                .is_some_and(|combat| combat.doubles.is_some()),
            "need two starting pairs"
        );
    }
    if weather != Weather::None {
        let mut combat = turn::active_battle_combat_state(state)
            .map_err(|err| anyhow::anyhow!("Lighthouse conditions: {err:?}"))?;
        combat.weather = weather;
        combat.weather_turns = 5;
        state.script_runtime.active_battle_combat = Some(combat);
    }
    Ok(session)
}

fn enter(shell: &mut BevyRuntimeShell) -> Result<()> {
    let ui = shell
        .frontier
        .as_ref()
        .context("missing registration desk")?;
    ensure!(ui.campaign.is_none(), "exhibition in progress");
    let mut reserve = stage(shell, ui)?;
    std::mem::swap(shell.shell.session_mut(), &mut reserve);
    mark_runtime_snapshot_dirty(shell);
    if let Err(err) = prepare_visible_battle_entry(shell) {
        std::mem::swap(shell.shell.session_mut(), &mut reserve);
        reset_visible_battle_presentation(shell);
        mark_runtime_snapshot_dirty(shell);
        return Err(err);
    }
    shell
        .frontier
        .as_mut()
        .context("lost registration desk")?
        .campaign = Some(reserve);
    Ok(())
}

pub(super) fn launch(shell: &mut BevyRuntimeShell) -> Result<()> {
    if let Err(err) = enter(shell) {
        bevy::log::warn!("Exhibition not started: {err:#}");
        if let Some(ui) = &mut shell.frontier {
            ui.message("MATCH UNAVAILABLE");
        }
        super::sound(shell, "SFX_STOP_SLOT")?;
    }
    Ok(())
}

/// Called instead of a trainer script, Battle Tower callback or blackout.
/// Only the Mine's spent HP, PP and consumed items travel to the next round.
pub(in crate::bevy_shell) fn finish(shell: &mut BevyRuntimeShell, won: bool) -> Result<()> {
    let ui = shell.frontier.as_mut().context("missing Frontier desk")?;
    let mut exhibition = ui.campaign.take().context("missing campaign reserve")?;
    std::mem::swap(shell.shell.session_mut(), &mut exhibition);
    let board = &mut shell.shell.session_mut().state_mut().northstar.frontier;
    let venue = ui.venue;
    let record = &board.results[venue as usize];
    let boss = ui.opponent.as_ref().is_some_and(|round| round.boss);
    let first = boss && won && record.medals == 0;
    let streak = record.streak.saturating_add(u32::from(won));
    let payout = if won {
        if venue == Venue::Mine
            && !boss
            && let Some(tour) = &mut board.tour
        {
            for (card, mon) in tour
                .team
                .iter_mut()
                .zip(exhibition.state().storage.party.pokemon.iter().flatten())
            {
                card.hp = mon.hp.min(mon.max_hp);
                if mon.item.is_none() {
                    card.item = None;
                }
                for (m, spent) in card.moves.iter_mut().zip(&mon.moves) {
                    if m.name == spent.name {
                        m.current_pp = spent.current_pp;
                    }
                }
            }
        }
        board.win(if venue == Venue::Mine && ui.ore { 4 } else { 0 })
    } else {
        board.retire();
        0
    };
    ui.result = Some(ResultCard {
        win: won,
        payout,
        boss,
        first,
        streak,
        champion: first && board.medals() == 6,
    });
    ui.page = Page::Result;
    ui.notice = None;
    reset_visible_battle_exit_state(shell);
    if shell.battle_messages.is_empty() {
        reset_visible_battle_presentation(shell);
    }
    mark_runtime_snapshot_dirty(shell);
    reset_visible_music_state(shell);
    queue_visible_current_music(shell)?;
    super::sound(
        shell,
        if won {
            "SFX_HIT_END_OF_EXP_BAR"
        } else {
            "SFX_STOP_SLOT"
        },
    )
}
