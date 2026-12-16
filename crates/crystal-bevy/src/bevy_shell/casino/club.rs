//! The Prize Club lives behind Start on all three floors. It remains part of
//! the original map event, including when a cup launches directly into a game.
mod display;
mod ledger;
mod prizes;
#[cfg(test)]
mod tests;

use crystal_assets::GameDataSet;
use crystal_core::input::GameButton;
use crystal_core::northstar::arcade::ArcadeRecords;
use crystal_core::state::GameState;

use super::Cue;
pub(super) use ledger::{Combo, Notice, Receipt, Run, begin_week, book, pot};
#[cfg(test)]
pub(super) use tests::previews;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Page {
    #[default]
    Club,
    Cups,
    Medals,
    Prizes,
    Records,
}

const PAGES: [Page; 5] = [
    Page::Club,
    Page::Cups,
    Page::Medals,
    Page::Prizes,
    Page::Records,
];

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Club => "PRIZE CLUB",
            Self::Cups => "WEEKLY CUP",
            Self::Medals => "MEDALS",
            Self::Prizes => "PRIZE BOOTH",
            Self::Records => "RECORDS",
        }
    }

    fn length(self) -> usize {
        match self {
            Self::Club => 1,
            Self::Cups => ledger::TABLES.len(),
            Self::Medals => ledger::MEDALS.len(),
            Self::Prizes => prizes::COUNT,
            Self::Records => ledger::GAMES.len(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Status {
    #[default]
    Browse,
    Confirm,
    Message(&'static str),
    Collected(u16),
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct Desk {
    page: Page,
    cursors: [usize; 5],
    status: Status,
    frame: u8,
    notice: Option<Notice>,
}

pub(super) enum Action {
    Back,
    Play(usize),
    Stay(Cue),
}

impl Desk {
    pub(super) fn open(notice: Option<Notice>) -> Self {
        Self {
            notice,
            ..Self::default()
        }
    }

    pub(super) fn tick(&mut self, ticks: usize) -> bool {
        let old = self.frame;
        self.frame = self.frame.saturating_add(ticks.min(120) as u8).min(120);
        old / 6 != self.frame / 6
    }

    fn cursor(self) -> usize {
        self.cursors[self.page as usize]
    }

    fn message(&mut self, message: &'static str) -> Action {
        self.status = Status::Message(message);
        Action::Stay(Cue::Stop)
    }

    pub(super) fn press(
        &mut self,
        button: GameButton,
        state: &mut GameState,
        data: &GameDataSet,
    ) -> Action {
        use GameButton::{A, B, Down, Left, Right, Select, Start, Up};

        self.frame = 0;
        if self.status == Status::Confirm {
            return match button {
                A => match prizes::trade(state, data, self.cursor()) {
                    Ok(message) => {
                        self.status = Status::Message(message);
                        Action::Stay(Cue::Win)
                    }
                    Err(reason) => self.message(reason),
                },
                _ => {
                    self.status = Status::Browse;
                    Action::Stay(Cue::Select)
                }
            };
        }
        self.status = Status::Browse;
        let records = &mut state.northstar.arcade;
        match button {
            B | Start => return Action::Back,
            Left | Right | Select => {
                let step = if button == Left { PAGES.len() - 1 } else { 1 };
                self.page = PAGES[(self.page as usize + step) % PAGES.len()];
            }
            Up | Down => {
                let n = self.page.length();
                let step = if button == Up { n - 1 } else { 1 };
                self.cursors[self.page as usize] = (self.cursor() + step) % n;
            }
            A => match self.page {
                Page::Club => {
                    if records.reserve == 0 {
                        return self.message("NO AWARDS WAITING");
                    }
                    let paid = ledger::collect(records, &mut state.coins);
                    if paid == 0 {
                        return self.message("COIN CASE FULL");
                    }
                    self.notice = None;
                    self.status = Status::Collected(paid);
                    return Action::Stay(Cue::Win);
                }
                Page::Cups => {
                    if state.coins == 0 {
                        return self.message("NEED 1 COIN");
                    }
                    return Action::Play(self.cursor());
                }
                Page::Prizes => {
                    let prize = prizes::Prize::at(self.cursor(), records.redeemed);
                    if let Err(reason) = prize.eligible(records.medals, state.coins) {
                        return self.message(reason);
                    }
                    self.status = Status::Confirm;
                }
                Page::Medals => self.page = Page::Prizes,
                Page::Records => self.page = Page::Club,
            },
        }
        Action::Stay(Cue::Select)
    }

    pub(super) fn render(self, coins: u16, records: &ArcadeRecords) -> Vec<u8> {
        display::draw(self, coins, records, true).pixels()
    }

    pub(super) fn lines(self, coins: u16, records: &ArcadeRecords) -> String {
        let labels = display::draw(self, coins, records, false).labels;
        labels.join("\n")
    }
}
