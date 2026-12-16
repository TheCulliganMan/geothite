//! Minneapolis cabinets and coin tables. The map script keeps one continuation
//! while the player changes games between wagers.

mod baccarat;
mod blackjack;
pub(super) mod cards;
mod club;
#[cfg(test)]
pub(super) fn prize_previews() -> Vec<(&'static str, Vec<u8>)> {
    club::previews()
}
mod deck;
mod dice;
mod floor;
mod high_low;
mod pace;
mod pachinko;
mod pinball;
mod poker;
mod portraits;
mod reels;
mod rolling;
mod roulette;
pub(super) mod slots;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::pace_previews;
mod trim;

use std::time::Duration;

use anyhow::{Context, Result};
use crystal_assets::music_revisions::games;
use crystal_core::input::GameButton;
use crystal_core::northstar;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::northstar_lcd::{Ink, Screen};
use super::{
    BevyRuntimeShell, VisibleCardFlipAnimation as FlipAnimation, VisibleCardFlipPhase as FlipPhase,
    VisibleSlotMachineAnimation as ReelAnimation, VisibleSlotMachinePhase as ReelPhase,
    advance_visible_card_flip_animation, advance_visible_slot_machine_animation,
    clear_visible_slot_runtime_state, close_visible_card_flip, close_visible_slot_machine,
    continue_visible_script_after_prompt, enter_visible_card_flip, enter_visible_slot_machine,
    mark_runtime_presentation_dirty, mark_runtime_snapshot_dirty, northstar_field_audio,
    trim_event_log,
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

// Slots and Card Flip have their own legacy screens, including when entered
// directly from a stool. The lobby, rules and prize desk keep the room music.
pub(super) fn music(shell: &BevyRuntimeShell) -> Option<&'static games::Game> {
    if !in_corner(shell) {
        return None;
    }
    if shell.visible_slot_machine.is_some() {
        return Some(&games::SLOTS);
    }
    if shell.visible_card_flip.is_some() {
        return Some(&games::CARD_FLIP);
    }
    Some(match &shell.casino.as_ref()?.table {
        Table::Lobby(_) => return None,
        Table::Blackjack(_) => &games::BLACKJACK,
        Table::Roulette(_) => &games::ROULETTE,
        Table::Dice(_) => &games::LUCKY_DICE,
        Table::Poker(_) => &games::DRAW_POKER,
        Table::Baccarat(_) => &games::BACCARAT,
        Table::HighLow(_) => &games::HIGH_LOW,
        Table::LoobitLock(_) => &games::LOOBIT_LOCK,
        Table::PartyRush(_) => &games::PARTY_RUSH,
        Table::Pinball(_) => &games::PINBALL,
        Table::Pachinko(_) => &games::PACHINKO,
    })
}

pub(super) fn flippers_active(shell: &BevyRuntimeShell) -> bool {
    matches!(
        shell.casino.as_ref().map(|session| &session.table),
        Some(Table::Pinball(game)) if game.flippers_active()
    )
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct Session {
    table: Table,
    random: u64,
    desk: Option<club::Desk>,
    notice: Option<club::Notice>,
    clock: pace::Clock,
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
    LoobitLock(reels::Game),
    PartyRush(reels::Game),
    Pinball(pinball::Game),
    Pachinko(pachinko::Game),
}

// A cabinet emits at most one accent per input or visual update. Keep the
// playback queue separate from the simulation and from Coin Case settlement.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Cue {
    Select,
    Spin,
    Stop,
    Launch,
    Bumper,
    Bonus,
    Win,
    Drain,
}

impl Cue {
    fn play(self, shell: &mut BevyRuntimeShell) -> Result<()> {
        let sound = match self {
            Self::Select => "SFX_SWITCH_POCKETS",
            Self::Spin => "SFX_SLOT_MACHINE_START",
            Self::Stop => "SFX_STOP_SLOT",
            Self::Launch => "SFX_JUMP_OVER_LEDGE",
            Self::Bumper => "SFX_POKEBALLS_PLACED_ON_TABLE",
            Self::Bonus => "SFX_HIT_END_OF_EXP_BAR",
            Self::Win => "SFX_GET_COIN_FROM_SLOTS",
            Self::Drain => "SFX_QUIT_SLOTS",
        };
        northstar_field_audio::play(shell, sound)?;
        trim_event_log(&mut shell.last_audio_events);
        Ok(())
    }
}

impl Table {
    fn take_cue(&mut self) -> Option<Cue> {
        match self {
            Self::LoobitLock(game) | Self::PartyRush(game) => game.take_cue(),
            Self::Pinball(game) => game.take_cue(),
            Self::Pachinko(game) => game.take_cue(),
            _ => None,
        }
    }

    // A paid game decides when a return to the lobby is safe. The caller
    // must collect the final cue before it drops that game's state.
    fn play(&mut self, button: GameButton, wallet: &mut Wallet<'_>) -> (Cabinet, bool) {
        match self {
            Self::Lobby(_) => unreachable!("floor inputs are not wagers"),
            Self::Blackjack(game) => (Cabinet::Blackjack, game.input(button, wallet)),
            Self::Roulette(game) => (Cabinet::Roulette, game.input(button, wallet)),
            Self::Dice(game) => (Cabinet::Dice, game.input(button, wallet)),
            Self::Poker(game) => (Cabinet::Poker, game.input(button, wallet)),
            Self::Baccarat(game) => (Cabinet::Baccarat, game.input(button, wallet)),
            Self::HighLow(game) => (Cabinet::HighLow, game.input(button, wallet)),
            Self::LoobitLock(game) => (Cabinet::LoobitLock, game.input(button, wallet)),
            Self::PartyRush(game) => (Cabinet::PartyRush, game.input(button, wallet)),
            Self::Pinball(game) => (Cabinet::Pinball, game.input(button, wallet)),
            Self::Pachinko(game) => (Cabinet::Pachinko, game.input(button, wallet)),
        }
    }
}

impl Session {
    // A stationary bet or result can reuse its retained LCD indefinitely.
    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        if ticks == 0 || self.clock.menu {
            return false;
        }
        if let Some(desk) = &mut self.desk {
            return desk.tick(ticks);
        }
        match &mut self.table {
            Table::Lobby(lobby) => lobby.tick(ticks),
            Table::Blackjack(game) => game.tick(ticks),
            Table::Roulette(game) => game.tick(ticks),
            Table::Dice(game) => game.tick(ticks),
            Table::Poker(game) => game.tick(ticks),
            Table::Baccarat(game) => game.tick(ticks),
            Table::HighLow(game) => game.tick(ticks),
            Table::LoobitLock(game) | Table::PartyRush(game) => game.tick(ticks),
            Table::Pinball(game) => game.tick(ticks),
            Table::Pachinko(game) => game.tick(ticks),
        }
    }
}

/// Graphical hosts supply unscaled frame time. Discrete clients call
/// `advance` directly, so their input windows never depend on host FPS.
pub(super) fn advance_realtime(shell: &mut BevyRuntimeShell, elapsed: Duration) -> Result<()> {
    let Some(session) = &mut shell.casino else {
        return Ok(());
    };
    let ticks = session.paced_ticks(elapsed);
    advance(shell, ticks)
}

pub(super) fn advance(shell: &mut BevyRuntimeShell, ticks: usize) -> Result<()> {
    let Some(session) = &mut shell.casino else {
        return Ok(());
    };
    let changed = session.tick(ticks);
    let cue = session.table.take_cue();
    if changed {
        mark_runtime_presentation_dirty(shell);
    }
    if let Some(cue) = cue {
        cue.play(shell)?;
    }
    Ok(())
}

// Text clients have no presentation clock. Give pinball one short window
// per decision, and resolve the pachinko flight once the shot is committed.
pub(super) fn text_turn(shell: &mut BevyRuntimeShell) {
    let Some(session) = &mut shell.casino else {
        return;
    };
    if session.clock.menu {
        return;
    }
    let changed = match &mut session.table {
        Table::Pinball(game) => game.text_turn(),
        Table::Pachinko(game) => game.text_turn(),
        _ => return,
    };
    let _ = session.table.take_cue();
    if changed {
        mark_runtime_snapshot_dirty(shell);
    }
}

// Borrow the real Coin Case. Changing tables, skipping animations and leaving
// the machine never transfer a second balance or replay a payment.
struct Wallet<'a> {
    coins: &'a mut u16,
    random: &'a mut u64,
    receipt: club::Receipt,
}

impl<'a> Wallet<'a> {
    fn new(coins: &'a mut u16, random: &'a mut u64) -> Self {
        Self {
            coins,
            random,
            receipt: club::Receipt::default(),
        }
    }

    fn coins(&self) -> u16 {
        *self.coins
    }

    fn bet(&mut self, amount: u16) -> bool {
        if amount == 0 || self.coins() < amount {
            return false;
        }
        *self.coins -= amount;
        self.receipt.stake = true;
        true
    }

    fn pay(&mut self, amount: u16) -> u16 {
        let credit = amount.min(GAME_CORNER_MAX_COINS.saturating_sub(self.coins()));
        *self.coins += credit;
        self.receipt.paid = credit;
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

// North seats keep quick play. The two southern rows on both banks open
// Midway, and the middle rows select a table on the bank's home floor.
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
            desk: None,
            notice: None,
            clock: pace::Clock::default(),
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
    use GameButton::{A, B, Down, Left, Right, Select, Start, Up};

    let session = shell.casino.as_mut().context("closed Game Corner table")?;
    let state = shell.shell.session_mut().state_mut();
    let before = state.coins;
    club::begin_week(&mut state.northstar.arcade, northstar::week(&state.time));
    let mut cue = None;
    if let Some(desk) = &mut session.desk {
        cue = Some(match desk.press(button, state, shell.runtime.data()) {
            club::Action::Stay(sound) => sound,
            club::Action::Back => {
                session.desk = None;
                session.notice = None;
                Cue::Select
            }
            club::Action::Play(table) => {
                session.desk = None;
                session.notice = None;
                let book = club::book(&state.northstar.arcade);
                session.table = Table::Pinball(pinball::Game::with_book(book, table));
                Cue::Select
            }
        });
    } else if session.pace_input(button) {
        cue = Some(Cue::Select);
    } else {
        match &mut session.table {
            Table::Lobby(lobby) => match button {
                _ if lobby.opens_club(button) => {
                    if lobby.showing_rules() {
                        lobby.navigate(B);
                    }
                    session.desk = Some(club::Desk::open(session.notice));
                    cue = Some(Cue::Select);
                }
                _ if lobby.showing_rules() || button == Start => {
                    let open = lobby.showing_rules();
                    lobby.navigate(button);
                    if lobby.showing_rules() != open {
                        cue = Some(Cue::Select);
                    }
                }
                B => {
                    shell.casino = None;
                    mark_runtime_snapshot_dirty(shell);
                    return continue_visible_script_after_prompt(shell);
                }
                Up | Down | Left | Right | Select => {
                    lobby.navigate(button);
                    cue = Some(Cue::Select);
                }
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
                    Cabinet::LoobitLock => session.table = Table::LoobitLock(reels::Game::hold()),
                    Cabinet::PartyRush => session.table = Table::PartyRush(reels::Game::cascade()),
                    Cabinet::Pinball => {
                        let book = club::book(&state.northstar.arcade);
                        session.table = Table::Pinball(pinball::Game::with_book(book, 0));
                    }
                    Cabinet::Pachinko => session.table = Table::Pachinko(pachinko::Game::new()),
                },
                _ => {}
            },
            table => {
                let mut wallet = Wallet::new(&mut state.coins, &mut session.random);
                let (cabinet, exit) = table.play(button, &mut wallet);
                cue = table.take_cue();
                if let Some(notice) = wallet.receipt.settle(cabinet, &mut state.northstar.arcade) {
                    session.notice = Some(notice);
                    if exit {
                        cue = Some(Cue::Bonus);
                    }
                }
                if exit {
                    *table = Table::Lobby(Lobby::new(cabinet));
                }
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
    if let Some(cue) = cue {
        cue.play(shell)?;
    }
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
    let state = shell.shell.session().state();
    let coins = state.coins;
    let session = shell.casino.as_ref()?;
    if let Some(desk) = session.desk {
        return Some(desk.render(coins, &state.northstar.arcade));
    }
    if session.clock.menu {
        return Some(session.clock.render());
    }
    Some(match &session.table {
        Table::Lobby(choice) => choice.render(coins, &state.northstar.arcade, session.notice),
        Table::Blackjack(game) => game.render(coins),
        Table::Roulette(game) => game.render(coins),
        Table::Dice(game) => game.render(coins),
        Table::Poker(game) => game.render(coins),
        Table::Baccarat(game) => game.render(coins),
        Table::HighLow(game) => game.render(coins),
        Table::LoobitLock(game) | Table::PartyRush(game) => game.render(coins),
        Table::Pinball(game) => game.render(coins, session.clock.pace),
        Table::Pachinko(game) => game.render(coins),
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
    let state = shell.shell.session().state();
    let coins = state.coins;
    let session = shell.casino.as_ref()?;
    if let Some(desk) = session.desk {
        return Some(("game_corner", desk.lines(coins, &state.northstar.arcade)));
    }
    if session.clock.menu {
        return Some(("game_corner", session.clock.lines()));
    }
    Some(match &session.table {
        Table::Lobby(choice) => (
            "game_corner",
            choice.lines(coins, &state.northstar.arcade, session.notice),
        ),
        Table::Blackjack(game) => ("blackjack", game.lines(coins)),
        Table::Roulette(game) => ("roulette", game.lines(coins)),
        Table::Dice(game) => ("dice", game.lines(coins)),
        Table::Poker(game) => ("poker", game.lines(coins)),
        Table::Baccarat(game) => ("baccarat", game.lines(coins)),
        Table::HighLow(game) => ("high_low", game.lines(coins)),
        Table::LoobitLock(game) => ("loobit_lock", game.lines(coins)),
        Table::PartyRush(game) => ("party_rush", game.lines(coins)),
        Table::Pinball(game) => ("pinball", game.lines(coins, session.clock.pace)),
        Table::Pachinko(game) => ("pachinko", game.lines(coins)),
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
