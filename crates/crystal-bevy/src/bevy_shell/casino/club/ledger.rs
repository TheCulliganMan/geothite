//! A button produces a single receipt. Replaying a spin or viewing a score
//! never pays a second time. Cup and jackpot awards stay at the desk until
//! the Coin Case has room for them.

use crystal_core::northstar::arcade::ArcadeRecords;
use crystal_core::systems::special_routines::GAME_CORNER_MAX_COINS;

use super::super::{Cabinet, pinball};

pub(super) const GAMES: [Cabinet; 10] = [
    Cabinet::Blackjack,
    Cabinet::Roulette,
    Cabinet::Dice,
    Cabinet::Poker,
    Cabinet::Baccarat,
    Cabinet::HighLow,
    Cabinet::LoobitLock,
    Cabinet::PartyRush,
    Cabinet::Pinball,
    Cabinet::Pachinko,
];

pub(super) const TABLES: [&str; 3] = ["LAKE", "FOUNDRY", "GARDEN"];
const BASE: u16 = 75;
const POT_LIMIT: u16 = 999;
const RIVALS: [&str; 12] = [
    "NELL", "IDA", "CAL", "KIT", "VIN", "JUNE", "AVA", "MOSS", "THEO", "MAX", "RUTH", "LEE",
];

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell::casino) enum Combo {
    ThreeLoobit,
    PartyFour,
    PartyFive,
    Bells,
    CenterBells,
}

pub(in crate::bevy_shell::casino) struct Run {
    pub(in crate::bevy_shell::casino) book: pinball::Book,
    pub(in crate::bevy_shell::casino) table: usize,
    pub(in crate::bevy_shell::casino) score: u32,
}

#[derive(Default)]
pub(in crate::bevy_shell::casino) struct Receipt {
    pub(in crate::bevy_shell::casino) stake: bool,
    pub(in crate::bevy_shell::casino) paid: u16,
    pub(in crate::bevy_shell::casino) combo: Option<Combo>,
    pub(in crate::bevy_shell::casino) pin: Option<Run>,
}

/// A lobby shows the latest prize without intercepting the player's next input.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell::casino) struct Notice {
    pub(super) pot: u16,
    pub(super) rank: u8,
    pub(super) medals: u16,
    pub(in crate::bevy_shell::casino) award: u16,
}

impl Notice {
    pub(in crate::bevy_shell::casino) fn headline(self) -> &'static str {
        if self.pot > 0 {
            "JACKPOT"
        } else if self.rank > 0 {
            ["", "BRONZE", "SILVER", "GOLD"][usize::from(self.rank)]
        } else if self.medals != 0 {
            "NEW MEDAL"
        } else {
            "CLUB"
        }
    }
}

pub(super) struct Medal {
    pub(super) name: &'static str,
    pub(super) goal: &'static str,
    pub(super) coins: u16,
}

pub(super) const MEDALS: [Medal; 8] = [
    Medal {
        name: "FIRST LIGHT",
        goal: "WIN A PAYOUT",
        coins: 10,
    },
    Medal {
        name: "NIGHT OUT",
        goal: "PLAY 4 CLUB GAMES",
        coins: 30,
    },
    Medal {
        name: "BELL CHOIR",
        goal: "LIGHT ALL 3 BELLS",
        coins: 40,
    },
    Medal {
        name: "ENCORE",
        goal: "RUSH MATCH 4 OR 5",
        coins: 50,
    },
    Medal {
        name: "HIGH ROLLER",
        goal: "WIN A JACKPOT",
        coins: 75,
    },
    Medal {
        name: "DOUBLE ACT",
        goal: "CLEAR BOTH BONUS MAPS",
        coins: 100,
    },
    Medal {
        name: "COLLECTOR",
        goal: "FILL THE PIN BOOK",
        coins: 160,
    },
    Medal {
        name: "HEADLINER",
        goal: "WIN A GOLD CUP",
        coins: 200,
    },
];

pub(in crate::bevy_shell::casino) fn pot(records: &ArcadeRecords) -> u16 {
    BASE + records.jackpot
}

/// Each weekly cup has a fixed local field. Its top three scores determine
/// the podium. A tie favours the player. No real network opponents are implied.
#[derive(Clone, Copy)]
pub(super) struct Cup {
    pub(super) field: [(&'static str, u32); 3],
}

impl Cup {
    pub(super) const PAY: [u16; 4] = [0, 30, 100, 250];

    pub(super) fn new(week: u32, table: usize) -> Self {
        let mut rng = fastrand::Rng::with_seed(u64::from(week) * 3 + table as u64);
        let mut names = RIVALS;
        rng.shuffle(&mut names);
        let field = std::array::from_fn(|place| {
            let base = [900, 2_300, 4_700][place];
            (names[place], base + rng.u32(0..=10) * 50)
        });
        Self { field }
    }

    pub(super) fn rank(&self, score: u32) -> usize {
        self.field
            .iter()
            .take_while(|(_, target)| score >= *target)
            .count()
    }

    fn submit(ledger: &mut ArcadeRecords, table: usize, score: u32, notice: &mut Notice) {
        let old = ledger.scores[table];
        if score <= old {
            return;
        }
        ledger.scores[table] = score;
        let cup = Self::new(ledger.week, table);
        let previous = cup.rank(old);
        let place = cup.rank(score);
        if previous == place {
            return;
        }
        for count in &mut ledger.trophies[previous..place] {
            *count = count.saturating_add(1);
        }
        notice.rank = place as u8;
        notice.award += Self::PAY[place] - Self::PAY[previous];
    }
}

pub(in crate::bevy_shell::casino) fn begin_week(records: &mut ArcadeRecords, week: u32) {
    // A clock correction cannot reopen a paid week.
    if week > records.week {
        records.week = week;
        records.scores = [0; 3];
    }
}

pub(in crate::bevy_shell::casino) fn book(records: &ArcadeRecords) -> pinball::Book {
    pinball::Book::from_records(records.stamps, records.best, records.cleared)
}

pub(super) fn collect(records: &mut ArcadeRecords, coins: &mut u16) -> u16 {
    let room = GAME_CORNER_MAX_COINS.saturating_sub(*coins);
    let credit = records.reserve.min(u32::from(room)) as u16;
    *coins += credit;
    records.reserve -= u32::from(credit);
    credit
}

impl Receipt {
    pub(in crate::bevy_shell::casino) fn settle(
        self,
        game: Cabinet,
        records: &mut ArcadeRecords,
    ) -> Option<Notice> {
        if !self.stake && self.paid == 0 && self.combo.is_none() && self.pin.is_none() {
            return None;
        }
        let index = GAMES.iter().position(|g| *g == game).expect("club cabinet");
        if self.stake {
            records.plays = records.plays.saturating_add(1);
            records.cabinets |= 1 << index;
            records.jackpot = (records.jackpot + 3).min(POT_LIMIT - BASE);
        }
        if self.paid > 0 {
            records.wins = records.wins.saturating_add(1);
            records.biggest = records.biggest.max(self.paid);
            records.payouts[index] = records.payouts[index].max(self.paid);
        }
        let mut notice = Notice::default();
        let mut jackpot = matches!(
            self.combo,
            Some(Combo::ThreeLoobit | Combo::PartyFive | Combo::CenterBells)
        );
        if let Some(run) = self.pin {
            let (stamps, best, cleared) = run.book.records();
            records.stamps |= stamps;
            records.cleared |= cleared;
            for (stored, achieved) in records.best.iter_mut().zip(best) {
                *stored = (*stored).max(achieved);
            }
            Cup::submit(records, run.table, run.score, &mut notice);
            jackpot = run.score >= 7_500;
        }
        if jackpot {
            notice.pot = pot(records);
            notice.award += notice.pot;
            records.jackpot = 0;
            records.jackpots = records.jackpots.saturating_add(1);
        }
        let earned = [
            records.wins > 0,
            records.cabinets.count_ones() >= 4,
            matches!(self.combo, Some(Combo::Bells | Combo::CenterBells)),
            matches!(self.combo, Some(Combo::PartyFour | Combo::PartyFive)),
            jackpot,
            records.cleared == 3,
            records.stamps == 0x3f,
            records.trophies[2] > 0,
        ];
        for (i, unlocked) in earned.into_iter().enumerate() {
            let flag = 1 << i;
            if unlocked && records.medals & flag == 0 {
                records.medals |= flag;
                notice.medals |= flag;
                notice.award += MEDALS[i].coins;
            }
        }
        records.reserve = records.reserve.saturating_add(u32::from(notice.award));
        (notice.award > 0).then_some(notice)
    }
}
