//! North Star's six postgame competitions. Only registered partners and
//! completed rounds are saved. A combat copy is never a PC or party slot.
use serde::{Deserialize, Serialize};

use crate::models::{Dv, LearnedMove};

/// Identifies an exhibition match that must never be saved as a field party.
pub const MATCH_SCRIPT: &str = "MnFrontierExhibition";

/// Separates an underground match from an exhibition on the waterfront.
/// Both hold a temporary party and must return to the parked field session.
pub const MINE_SCRIPT: &str = "MnSoudanExhibition";

/// The Mine keeper issues a Silver Pickaxe at this many straight wins.
pub const SILVER_STREAK: u32 = 21;
/// The Mine keeper's second challenge awards the Gold Pickaxe.
pub const GOLD_STREAK: u32 = 49;

/// Whether a trainer battle uses a registered team instead of the field party.
pub fn is_exhibition(script: &str) -> bool {
    matches!(script, MATCH_SCRIPT | MINE_SCRIPT)
}

/// Saved order is stable and shared by the venue records and medal case.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Venue {
    Lodge,
    Mine,
    Lab,
    Arena,
    Lighthouse,
    Grandstand,
}

impl Venue {
    /// Index order used in the save file.
    pub const ALL: [Self; 6] = [
        Self::Lodge,
        Self::Mine,
        Self::Lab,
        Self::Arena,
        Self::Lighthouse,
        Self::Grandstand,
    ];

    /// Number of wins required to defeat the venue's guardian.
    pub const fn rounds(self) -> u8 {
        match self {
            Self::Lodge => 5,
            Self::Mine => 7,
            Self::Lab | Self::Arena => 4,
            Self::Lighthouse => 6,
            Self::Grandstand => 3,
        }
    }

    /// Number of partners that must be registered, in opening order.
    pub fn party_size(self) -> usize {
        match self {
            Self::Arena => 4,
            Self::Grandstand => 6,
            _ => 3,
        }
    }
}

/// Per-venue records. Finishing a course keeps the streak for the next visit.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub starts: u32,
    pub wins: u32,
    pub streak: u32,
    pub best: u32,
    pub medals: u32,
}

/// A level 50 entry card. Rebuilding from current pack data keeps a stale
/// species definition, an item or a rental from leaking into a field save.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entrant {
    pub species: String,
    pub nickname: String,
    pub dvs: Dv,
    pub moves: Vec<LearnedMove>,
    pub item: Option<String>,
    pub happiness: u8,
    pub hp: u16,
}

/// A suspended course. Draws use a fixed seed and cannot be rerolled by
/// closing the map or reloading. Matches always start from the entry cards.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tour {
    pub venue: Venue,
    pub seed: u32,
    pub wins: u8,
    pub team: Vec<Entrant>,
    pub swapped: bool,
}

/// Battle Points and records for one player's Minnesota campaign.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontierRecords {
    pub points: u32,
    pub earned: u32,
    pub results: [Record; 6],
    pub tour: Option<Tour>,
}

impl FrontierRecords {
    /// Checks structural invariants before a save is accepted. Species, moves
    /// and held items are checked against the live pack when resuming.
    /// Returns the reason if an invalid course or record is encountered.
    pub fn validate(&self) -> Result<(), String> {
        if self.points > self.earned {
            return Err("Frontier balance exceeds lifetime BP".into());
        }
        for (venue, r) in Venue::ALL.into_iter().zip(&self.results) {
            // Previously awarded Pickaxes took four wins. Those medals and
            // unfinished registrations remain valid in the seven-bout Mine.
            let minimum = if venue == Venue::Mine {
                4
            } else {
                venue.rounds()
            };
            if r.streak > r.best
                || r.best > r.wins
                || r.medals > r.starts
                || r.medals > r.wins / u32::from(minimum)
            {
                return Err("Inconsistent Frontier standings".into());
            }
        }
        if let Some(tour) = &self.tour {
            let venue = tour.venue;
            let record = &self.results[venue as usize];
            if tour.wins >= venue.rounds()
                || record.starts == 0
                || u32::from(tour.wins) > record.streak
                || tour.team.len() != venue.party_size()
                || (tour.swapped && (venue != Venue::Lab || tour.wins == 0))
                || !tour.team.iter().any(|m| m.hp > 0)
            {
                return Err("Invalid suspended Frontier course".into());
            }
            for entry in &tour.team {
                if entry.species.trim().is_empty()
                    || entry.species == "EGG"
                    || entry.moves.is_empty()
                    || entry.moves.len() > 4
                    || entry.moves.iter().any(|m| m.pp_ups > 3)
                    || entry.nickname.chars().any(char::is_control)
                    || entry.item.as_ref().is_some_and(|s| s.trim().is_empty())
                {
                    return Err("Invalid Frontier registration card".into());
                }
            }
        }
        Ok(())
    }

    /// Current tally for the six unique medals, regardless of repeat clears.
    pub fn medals(&self) -> usize {
        self.results.iter().filter(|r| r.medals != 0).count()
    }

    /// Forfeit the suspended course without withdrawing already earned BP.
    pub fn retire(&mut self) {
        if let Some(tour) = self.tour.take() {
            self.results[tour.venue as usize].streak = 0;
        }
    }

    fn medal_bonus(&self, venue: Venue) -> u32 {
        if self.results[venue as usize].medals > 0 {
            12
        } else if self.medals() == 5 {
            20 + 60
        } else {
            20
        }
    }

    /// BP for clearing the current or next seven-battle shift, including
    /// the first Pickaxe and sixth-medal bonuses. A loss pays no partial BP.
    pub fn mine_prize(&self) -> u32 {
        let record = &self.results[Venue::Mine as usize];
        let already_won = self
            .tour
            .as_ref()
            .filter(|t| t.venue == Venue::Mine)
            .map_or(0, |t| u32::from(t.wins));
        let length = u32::from(Venue::Mine.rounds());
        let before = record.streak.saturating_sub(already_won);
        let last = before.saturating_add(length);
        // A suspended four-bout-era streak may cross a milestone mid-shift.
        let bonus = if before < GOLD_STREAK && last >= GOLD_STREAK {
            24
        } else if before < SILVER_STREAK && last >= SILVER_STREAK {
            12
        } else {
            0
        };
        18 + 3 * (before / length).min(6) + bonus + self.medal_bonus(Venue::Mine)
    }

    /// Record one victory exactly once at the match's terminal boundary.
    /// A completed challenge retires its entry cards and awards a medal.
    /// Returns the number of earned BP, zero between Mine stops or when idle.
    pub fn win(&mut self) -> u32 {
        let Some(tour) = &self.tour else { return 0 };
        let venue = tour.venue;
        let clear = tour.wins + 1 == venue.rounds();
        let payout = if venue == Venue::Mine {
            if clear { self.mine_prize() } else { 0 }
        } else {
            let streak = self.results[venue as usize].streak.saturating_add(1);
            let bonus = if clear { self.medal_bonus(venue) } else { 0 };
            3 + u32::from(tour.wins + 1) + (streak / 5).min(6) + bonus
        };
        let record = &mut self.results[venue as usize];
        record.wins = record.wins.saturating_add(1);
        record.streak = record.streak.saturating_add(1);
        record.best = record.best.max(record.streak);
        if clear {
            record.medals = record.medals.saturating_add(1);
            self.tour = None;
        } else if let Some(tour) = &mut self.tour {
            tour.wins += 1;
            tour.swapped = false;
        }
        let before = self.points;
        self.points = self.points.saturating_add(payout);
        self.earned = self.earned.saturating_add(payout);
        self.points - before
    }
}

#[cfg(test)]
mod tests {
    use super::{Entrant, FrontierRecords, MATCH_SCRIPT, MINE_SCRIPT, Record, Tour, Venue, is_exhibition};
    use crate::models::{Dv, LearnedMove};

    fn enter(board: &mut FrontierRecords, venue: Venue) {
        let card = Entrant {
            species: "LOOBIT".into(),
            nickname: "LOOBIT".into(),
            dvs: Dv::from_non_hp(12, 12, 12, 12),
            moves: vec![LearnedMove {
                name: "TACKLE".into(),
                current_pp: 12,
                pp_ups: 0,
            }],
            item: None,
            happiness: 100,
            hp: 40,
        };
        board.results[venue as usize].starts += 1;
        board.tour = Some(Tour {
            venue,
            seed: 40,
            wins: 0,
            team: vec![card; venue.party_size()],
            swapped: false,
        });
    }

    #[test]
    fn mine_pays_the_quoted_purse_once_and_streaks_across_shifts() {
        let mut board = FrontierRecords::default();
        for (index, purse) in [38, 33, 48, 39, 42, 45, 72, 48].into_iter().enumerate() {
            assert_eq!(board.mine_prize(), purse);
            enter(&mut board, Venue::Mine);
            let balance = board.points;
            for win in 1..7 {
                assert_eq!(board.win(), 0);
                assert_eq!(board.mine_prize(), purse);
                assert_eq!(board.points, balance);
                assert_eq!(board.tour.as_ref().map(|t| t.wins), Some(win));
                assert_eq!(board.validate(), Ok(()));
            }
            assert_eq!(board.win(), purse);
            assert_eq!(board.win(), 0);
            assert_eq!(board.points, balance + purse);
            assert_eq!(board.earned, board.points);
            assert!(board.tour.is_none());
            let standing = &board.results[Venue::Mine as usize];
            assert_eq!(standing.streak, 7 * (index as u32 + 1));
            assert_eq!(standing.best, standing.streak);
            assert_eq!(board.medals(), 1);
        }
        enter(&mut board, Venue::Mine);
        let balance = board.points;
        for _ in 0..6 {
            board.win();
        }
        board.retire();
        assert_eq!(board.points, balance);
        assert_eq!(board.results[Venue::Mine as usize].best, 62);
        assert_eq!(board.results[Venue::Mine as usize].streak, 0);
        assert_eq!(board.mine_prize(), 30);
        assert_eq!(board.validate(), Ok(()));
    }

    #[test]
    fn legacy_pickaxes_and_unfinished_streak_survive_the_longer_course() {
        let mut board = FrontierRecords::default();
        let i = Venue::Mine as usize;
        board.results[i] = Record { starts: 4, medals: 4, wins: 16, best: 16, streak: 16 };
        enter(&mut board, Venue::Mine);
        board.tour.as_mut().expect("entered").wins = 3;
        board.results[i].wins = 19;
        board.results[i].best = 19;
        board.results[i].streak = 19;
        assert_eq!(board.validate(), Ok(()));
        for _ in 0..3 {
            assert_eq!(board.mine_prize(), 48);
            assert_eq!(board.win(), 0);
        }
        assert_eq!(board.win(), 48);
        assert_eq!(board.results[i].medals, 5);
        assert_eq!(board.results[i].streak, 23);
        assert_eq!(board.mine_prize(), 39);
        assert_eq!(board.validate(), Ok(()));
        assert!(is_exhibition(MINE_SCRIPT) && is_exhibition(MATCH_SCRIPT));
        assert!(!is_exhibition("MnSoudanDryHouseTalk0"));
    }

    #[test]
    fn last_missing_medal_is_included_in_the_mine_quote() {
        let mut board = FrontierRecords::default();
        for venue in Venue::ALL.into_iter().filter(|&v| v != Venue::Mine) {
            enter(&mut board, venue);
            for _ in 0..venue.rounds() {
                board.win();
            }
        }
        assert_eq!(board.mine_prize(), 98);
        enter(&mut board, Venue::Mine);
        for _ in 0..6 {
            board.win();
        }
        assert_eq!(board.win(), 98);
        assert_eq!(board.mine_prize(), 33);
        assert_eq!(board.medals(), 6);
    }

    #[test]
    fn sixth_distinct_medal_bonus_only_once() {
        let mut board = FrontierRecords::default();
        for venue in Venue::ALL {
            enter(&mut board, venue);
            for _ in 1..venue.rounds() {
                board.win();
                assert_eq!(board.validate(), Ok(()));
            }
            let points = board.win();
            assert_eq!(points >= 60, venue == Venue::Grandstand);
            assert!(board.tour.is_none());
            assert_eq!(board.win(), 0);
        }
        assert_eq!(board.medals(), 6);
        enter(&mut board, Venue::Lab);
        for _ in 0..Venue::Lab.rounds() {
            assert!(board.win() < 60);
        }
        assert_eq!(board.results[Venue::Lab as usize].best, 8);
        assert_eq!(board.validate(), Ok(()));
    }

    #[test]
    fn incomplete_registration_is_rejected_and_retirement_keeps_points() {
        let mut board = FrontierRecords::default();
        enter(&mut board, Venue::Arena);
        let prize = board.win();
        board.tour.as_mut().expect("not yet cleared").team.pop();
        assert!(board.validate().is_err());
        board.retire();
        assert_eq!(board.points, prize);
        assert_eq!(board.results[Venue::Arena as usize].streak, 0);
        assert_eq!(board.results[Venue::Arena as usize].best, 1);
    }
}
