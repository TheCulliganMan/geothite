//! The three tables share a permanent stamp book, committed on cash out.
//! Bonus play suspends the exact shot that earned it, including its momentum.
use super::field::{Ball, Layout};
use super::{Cue, Game, Phase, creatures};

const TABLES: [Layout; 3] = [Layout::Lake, Layout::Foundry, Layout::Garden];
const BONUS_TIME: u16 = 30 * 60;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell::casino) struct Book {
    pub(super) caught: u8,
    pub(super) best: [u32; 3],
    pub(super) cleared: u8,
}

impl Book {
    pub(in crate::bevy_shell::casino) fn from_records(
        caught: u8,
        best: [u32; 3],
        cleared: u8,
    ) -> Self {
        Self { caught, best, cleared }
    }

    pub(in crate::bevy_shell::casino) fn records(self) -> (u8, [u32; 3], u8) {
        (self.caught, self.best, self.cleared)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Hunt {
    Catch(u8),
    Evolve { pops: u8, star: bool },
    Complete,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Bonus {
    shot: Ball,
    flippers: [u8; 2],
    queued: [bool; 2],
    flashes: [u8; 8],
    pub(super) forge: bool,
    pub(super) targets: u8,
    pub(super) time: u16,
}

impl Bonus {
    pub(super) fn goal(self) -> &'static str {
        if self.forge {
            if self.targets == 7 { "HIT A STAR" } else { "HIT ALL 3" }
        } else {
            "HIT LIT POP"
        }
    }

    pub(super) fn wanted(self, i: usize) -> bool {
        if self.forge {
            self.targets & (1 << i) == 0
        } else {
            self.targets.count_ones() as usize == i
        }
    }
}

impl Game {
    pub(super) fn layout(&self) -> Layout {
        match self.bonus {
            Some(bonus) if bonus.forge => Layout::Forge,
            Some(_) => Layout::Rapids,
            None => TABLES[self.table],
        }
    }

    pub(super) fn title(&self) -> &'static str {
        match self.layout() {
            Layout::Lake => "LAKE",
            Layout::Foundry => "FOUNDRY",
            Layout::Garden => "GARDEN",
            Layout::Rapids => "RAPIDS",
            Layout::Forge => "FORGE",
        }
    }

    pub(super) fn species(&self) -> usize {
        self.table * 2 + usize::from(self.hunt == Hunt::Complete)
    }

    pub(super) fn goal(&self) -> String {
        if let Some(stage) = self.bonus {
            return stage.goal().into();
        }
        match self.hunt {
            Hunt::Catch(n) => format!("CATCH {n}/3"),
            Hunt::Evolve { pops, .. } if pops.count_ones() < 2 => {
                format!("NEW POP {}/2", pops.count_ones())
            }
            Hunt::Evolve { .. } => "HIT A STAR".into(),
            Hunt::Complete => "EVOLVED!".into(),
        }
    }

    pub(super) fn wanted(&self, i: usize) -> bool {
        if let Some(stage) = self.bonus {
            return stage.wanted(i);
        }
        match self.hunt {
            Hunt::Catch(_) => true,
            Hunt::Evolve { pops, .. } => pops.count_ones() < 2 && pops & (1 << i) == 0,
            Hunt::Complete => false,
        }
    }

    pub(super) fn mission_hit(&mut self, index: usize) {
        if self.bonus.is_some() || index >= 6 {
            return;
        }
        match &mut self.hunt {
            Hunt::Catch(hits) if index >= 3 => {
                *hits += 1;
                if *hits == 3 {
                    self.add_points(500);
                    self.book.caught |= 1 << self.species();
                    self.hunt = Hunt::Evolve { pops: 0, star: false };
                    self.celebrate = 90;
                    self.cue = Some(Cue::Bonus);
                }
            }
            Hunt::Evolve { pops, star } => {
                if index < 3 {
                    *star = true;
                } else {
                    *pops |= 1 << (index - 3);
                }
                if *star && pops.count_ones() >= 2 {
                    self.add_points(1_000);
                    self.hunt = Hunt::Complete;
                    self.book.caught |= 1 << self.species();
                    self.bonus = Some(Bonus {
                        shot: self.ball,
                        flippers: self.flippers,
                        queued: self.queued,
                        flashes: self.flashes,
                        forge: self.table == 1,
                        targets: 0,
                        time: BONUS_TIME,
                    });
                    self.flippers = [0; 2];
                    self.queued = [false; 2];
                    self.flashes = [0; 8];
                    self.celebrate = 0;
                    self.phase = Phase::Launch;
                    self.cue = Some(Cue::Bonus);
                }
            }
            Hunt::Catch(_) | Hunt::Complete => {}
        }
    }

    // Only lit switches advance a challenge. Normal table points, stars and
    // the double-score clock stay frozen while the reserve ball is in play.
    pub(super) fn bonus_hit(&mut self, index: usize) {
        let Some(stage) = &mut self.bonus else { return };
        if index < 3 && stage.forge && stage.targets == 7 {
            self.return_from_bonus(true);
        } else if (3..6).contains(&index) && stage.wanted(index - 3) {
            stage.targets |= 1 << (index - 3);
            if !stage.forge && stage.targets == 7 {
                self.return_from_bonus(true);
            } else {
                self.cue = Some(Cue::Bumper);
            }
        }
    }

    pub(super) fn return_from_bonus(&mut self, won: bool) {
        let stage = self.bonus.take().expect("a bonus holds a main table shot");
        if won {
            self.add_points(2_000);
            self.book.cleared |= 1 << u8::from(stage.forge);
        }
        self.ball = stage.shot;
        self.flippers = stage.flippers;
        self.queued = stage.queued;
        self.flashes = stage.flashes;
        self.phase = Phase::Return(won);
        self.cue = Some(if won { Cue::Win } else { Cue::Stop });
    }

    pub(super) fn book_lines(&self) -> String {
        let mut text = format!("PIN BOOK {}/6   ALL TIME\n", self.book.caught.count_ones());
        for (i, table) in ["LAKE", "FOUNDRY", "GARDEN"].into_iter().enumerate() {
            let name = |id: usize| {
                if self.book.caught & (1u8 << id) != 0 {
                    creatures::NAMES[id]
                } else {
                    "???"
                }
            };
            text.push_str(&format!(
                "{table} BEST {}   {} / {}\n",
                self.book.best[i], name(i * 2), name(i * 2 + 1)
            ));
        }
        for (i, stage) in ["RAPIDS", "FORGE"].into_iter().enumerate() {
            let mark = if self.book.cleared & (1 << i) != 0 { "CLEAR" } else { "--" };
            text.push_str(&format!("{stage} {mark}  "));
        }
        text.push_str("\nA OR B BACK");
        text
    }
}
