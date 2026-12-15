//! Minneapolis cabinets and coin tables. The map script keeps one continuation
//! while the player changes games between wagers.

mod baccarat;
mod blackjack;
pub(super) mod cards;
mod deck;
mod dice;
mod floor;
mod high_low;
mod poker;
mod roulette;
pub(super) mod slots;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use crystal_core::input::GameButton;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::northstar_lcd::{Ink, Screen};
use super::{
    BevyRuntimeShell, VisibleCardFlipAnimation as FlipAnimation, VisibleCardFlipPhase as FlipPhase,
    VisibleSlotMachineAnimation as ReelAnimation, VisibleSlotMachinePhase as ReelPhase,
    advance_visible_card_flip_animation, advance_visible_slot_machine_animation,
    clear_visible_slot_runtime_state, close_visible_card_flip, close_visible_slot_machine,
    continue_visible_script_after_prompt, enter_visible_card_flip, enter_visible_slot_machine,
    mark_runtime_snapshot_dirty,
};
use floor::{Cabinet, Lobby};

pub(super) fn in_corner(shell: &BevyRuntimeShell) -> bool {
    shell.shell.current_map_name() == "MnMinneapolisCornerHome"
}

pub(super) fn slot_replay_open(shell: &BevyRuntimeShell) -> bool {
    in_corner(shell)
        && shell
            .visible_slot_machine
            .as_ref()
            .is_some_and(|game| game.phase == ReelPhase::PlayAgain)
}

pub(super) fn active(shell: &BevyRuntimeShell) -> bool {
    shell.casino.is_some()
        || ((shell.visible_slot_machine.is_some() || shell.visible_card_flip.is_some())
            && in_corner(shell))
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Session {
    table: Table,
    random: u64,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Table {
    Lobby(Lobby),
    Blackjack(blackjack::Game),
    Roulette(roulette::Game),
    Dice(dice::Game),
    Poker(poker::Game),
    Baccarat(baccarat::Game),
    HighLow(high_low::Game),
}

impl Session {
    // A stationary bet or result can reuse its retained LCD indefinitely.
    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        if ticks == 0 {
            return false;
        }
        match &mut self.table {
            Table::Lobby(lobby) => lobby.tick(ticks),
            Table::Blackjack(game) => game.tick(ticks),
            Table::Roulette(game) => game.tick(ticks),
            Table::Dice(game) => game.tick(ticks),
            Table::Poker(game) => game.tick(ticks),
            Table::Baccarat(game) => game.tick(ticks),
            Table::HighLow(game) => game.tick(ticks),
        }
    }
}

// Borrow the real Coin Case. Changing tables, skipping animations and leaving
// the machine never transfer a second balance or replay a payment.
struct Wallet<'a> {
    coins: &'a mut u16,
    random: &'a mut u64,
}

impl<'a> Wallet<'a> {
    fn new(coins: &'a mut u16, random: &'a mut u64) -> Self {
        Self { coins, random }
    }

    fn coins(&self) -> u16 {
        *self.coins
    }

    fn bet(&mut self, amount: u16) -> bool {
        if amount == 0 || self.coins() < amount {
            return false;
        }
        *self.coins -= amount;
        true
    }

    fn pay(&mut self, amount: u16) -> u16 {
        let credit = amount.min(GAME_CORNER_MAX_COINS.saturating_sub(self.coins()));
        *self.coins += credit;
        credit
    }

    // Table draws are independent of battle RNG and presentation timing.
    fn draw(&mut self, limit: usize) -> usize {
        let mut rng = fastrand::Rng::with_seed(*self.random);
        let value = rng.usize(..limit);
        *self.random = rng.get_seed();
        value
    }
}

// Each bank keeps its original machine at the north end. Other seats open
// that bank's casino, with a different table in focus along the aisle.
pub(super) fn open_floor(shell: &mut BevyRuntimeShell, row: i16, cards: bool) -> Result<bool> {
    if !in_corner(shell) {
        return Ok(false);
    }
    // Casino controls don't tick the field. Release the opening A here so
    // leaving either a floor or a quick-play machine with B and immediately
    // pressing A again registers a new interaction, even on text clients.
    shell.shell.session_mut().state_mut().apply_joypad_mask(0)?;
    if row == 6 {
        return Ok(false);
    }
    let choice = Cabinet::seat(cards, row);
    shell.casino = Some(Session::lobby(choice)?);
    mark_runtime_snapshot_dirty(shell);
    Ok(true)
}

impl Session {
    fn lobby(choice: Cabinet) -> Result<Self> {
        let random =
            getrandom::u64().map_err(|err| anyhow::anyhow!("Casino random draw failed: {err}"))?;
        Ok(Self {
            table: Table::Lobby(Lobby::new(choice)),
            random,
        })
    }
}

/// SELECT is accepted only at a native machine's uncommitted prompt.
pub(super) fn select(shell: &mut BevyRuntimeShell) -> Result<()> {
    let cabinet =
        if shell.visible_slot_machine.as_ref().is_some_and(|machine| {
            matches!(machine.phase, ReelPhase::Betting | ReelPhase::PlayAgain)
        }) {
            Cabinet::Slots
        } else if shell.visible_card_flip.as_ref().is_some_and(|game| {
            game.animation == FlipAnimation::None
                && matches!(
                    game.phase,
                    FlipPhase::AskPlay | FlipPhase::PlayAgain | FlipPhase::NotEnoughCoins
                )
        }) {
            Cabinet::CardFlip
        } else {
            return Ok(());
        };
    let lobby = Session::lobby(cabinet)?;
    // Use the regular Quit command, replacing just the outgoing sound wait.
    // The original script should resume only when the last table closes.
    if cabinet == Cabinet::Slots {
        close_visible_slot_machine(shell)?;
        shell.visible_slot_machine = None;
        clear_visible_slot_runtime_state(shell);
    } else {
        close_visible_card_flip(shell)?;
        shell.visible_card_flip = None;
        let script = &mut shell.shell.session_mut().state_mut().script_runtime;
        script.card_flip = None;
        script.pending_card_flip_input = None;
    }
    shell.casino = Some(lobby);
    mark_runtime_snapshot_dirty(shell);
    Ok(())
}

pub(super) fn press(shell: &mut BevyRuntimeShell, button: GameButton) -> Result<()> {
    use GameButton::{A, B, Down, Left, Right, Select, Up};

    let session = shell.casino.as_mut().context("closed Game Corner table")?;
    let state = shell.shell.session_mut().state_mut();
    let mut wallet = Wallet::new(&mut state.coins, &mut session.random);
    let before = wallet.coins();
    match &mut session.table {
        Table::Lobby(lobby) => match button {
            B => {
                shell.casino = None;
                mark_runtime_snapshot_dirty(shell);
                return continue_visible_script_after_prompt(shell);
            }
            Up | Down | Left | Right | Select => lobby.navigate(button),
            A if before >= lobby.choice.minimum() => match lobby.choice {
                Cabinet::Slots => {
                    enter_visible_slot_machine(shell, before)?;
                    shell.casino = None;
                }
                Cabinet::CardFlip => {
                    enter_visible_card_flip(shell, before);
                    shell.casino = None;
                }
                Cabinet::Blackjack => session.table = Table::Blackjack(blackjack::Game::new()),
                Cabinet::Roulette => session.table = Table::Roulette(roulette::Game::new()),
                Cabinet::Dice => session.table = Table::Dice(dice::Game::new()),
                Cabinet::Poker => session.table = Table::Poker(poker::Game::new()),
                Cabinet::Baccarat => session.table = Table::Baccarat(baccarat::Game::new()),
                Cabinet::HighLow => session.table = Table::HighLow(high_low::Game::new()),
            },
            _ => {}
        },
        Table::Blackjack(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::Blackjack));
            }
        }
        Table::Roulette(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::Roulette));
            }
        }
        Table::Dice(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::Dice));
            }
        }
        Table::Poker(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::Poker));
            }
        }
        Table::Baccarat(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::Baccarat));
            }
        }
        Table::HighLow(game) => {
            if game.input(button, &mut wallet) {
                session.table = Table::Lobby(Lobby::new(Cabinet::HighLow));
            }
        }
    }
    let after = shell.shell.session().state().coins;
    if before != after {
        shell
            .shell
            .set_script_runtime_accumulator(after.to_string())?;
    }
    mark_runtime_snapshot_dirty(shell);
    Ok(())
}

// Headless controllers have no idle scheduler. Stop at every decision, including
// each separate A press for the reels. All payouts still run through the core.
pub(super) fn settle_automatic_frame(shell: &mut BevyRuntimeShell) -> Result<bool> {
    if let Some(machine) = &shell.visible_slot_machine {
        if matches!(
            machine.animation,
            ReelAnimation::None
                | ReelAnimation::AwaitResult
                | ReelAnimation::Spinning {
                    start_delay: 0,
                    requested_stop: false
                }
        ) {
            return Ok(false);
        }
        advance_visible_slot_machine_animation(shell)?;
    } else if let Some(game) = &shell.visible_card_flip {
        if matches!(
            game.animation,
            FlipAnimation::None | FlipAnimation::AwaitResult | FlipAnimation::Cycle { .. }
        ) {
            return Ok(false);
        }
        advance_visible_card_flip_animation(shell)?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

pub(super) fn render(shell: &BevyRuntimeShell) -> Option<Vec<u8>> {
    if !active(shell) {
        return None;
    }
    if let Some(machine) = &shell.visible_slot_machine {
        return Some(slots::render(machine));
    }
    if let Some(game) = &shell.visible_card_flip {
        return Some(cards::render(game));
    }
    let coins = shell.shell.session().state().coins;
    Some(match &shell.casino.as_ref()?.table {
        Table::Lobby(choice) => choice.render(coins),
        Table::Blackjack(game) => game.render(coins),
        Table::Roulette(game) => game.render(coins),
        Table::Dice(game) => game.render(coins),
        Table::Poker(game) => game.render(coins),
        Table::Baccarat(game) => game.render(coins),
        Table::HighLow(game) => game.render(coins),
    })
}

pub(super) fn lines(shell: &BevyRuntimeShell) -> Option<(&'static str, String)> {
    if !active(shell) {
        return None;
    }
    if let Some(machine) = &shell.visible_slot_machine {
        return Some(("slots", slots::lines(machine)));
    }
    if let Some(game) = &shell.visible_card_flip {
        return Some(("card_flip", cards::lines(game)));
    }
    let coins = shell.shell.session().state().coins;
    Some(match &shell.casino.as_ref()?.table {
        Table::Lobby(choice) => ("game_corner", choice.lines(coins)),
        Table::Blackjack(game) => ("blackjack", game.lines(coins)),
        Table::Roulette(game) => ("roulette", game.lines(coins)),
        Table::Dice(game) => ("dice", game.lines(coins)),
        Table::Poker(game) => ("poker", game.lines(coins)),
        Table::Baccarat(game) => ("baccarat", game.lines(coins)),
        Table::HighLow(game) => ("high_low", game.lines(coins)),
    })
}

fn label(lcd: &mut Screen, x: usize, y: usize, text: &str, color: Ink) {
    lcd.text(x, y, text, color)
        .expect("Game Corner label fits the LCD");
}

fn center(lcd: &mut Screen, y: usize, text: &str, color: Ink) {
    let left = 80usize.saturating_sub(text.chars().count() * 3);
    label(lcd, left, y, text, color);
}
