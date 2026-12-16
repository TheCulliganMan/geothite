//! North Star's six postgame competitions. Only registered partners and
//! completed rounds are saved. A combat copy is never a PC or party slot.
use serde::{Deserialize, Serialize};

use crate::models::{Dv, LearnedMove};

/// Identifies an exhibition match that must never be saved as a field party.
pub const MATCH_SCRIPT: &str = "MnFrontierExhibition";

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
    pub fn rounds(self) -> u8 {
        match self {
            Self::Lodge => 5,
            Self::Mine | Self::Lab | Self::Arena => 4,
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
/// closing the map or reloading. A Mine card also remembers spent PP and HP.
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
            if r.streak > r.best
                || r.best > r.wins
                || r.medals > r.starts
                || r.medals > r.wins / u32::from(venue.rounds())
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

    /// Record one victory exactly once at the match's terminal boundary.
    /// A completed challenge retires its entry cards and awards a medal.
    /// Returns the number of earned BP or zero if there was no course.
    pub fn win(&mut self, extra: u32) -> u32 {
        let Some(tour) = &mut self.tour else { return 0 };
        let venue = tour.venue;
        let record = &mut self.results[venue as usize];
        record.wins = record.wins.saturating_add(1);
        record.streak = record.streak.saturating_add(1);
        record.best = record.best.max(record.streak);
        tour.wins += 1;
        tour.swapped = false;
        let mut payout = 3 + u32::from(tour.wins) + (record.streak / 5).min(6) + extra.min(4);
        if tour.wins == venue.rounds() {
            record.medals = record.medals.saturating_add(1);
            payout += if record.medals == 1 { 20 } else { 12 };
            self.tour = None;
            if record.medals == 1 && self.medals() == 6 {
                payout += 60;
            }
        }
        let before = self.points;
        self.points = self.points.saturating_add(payout);
        self.earned = self.earned.saturating_add(payout);
        self.points - before
    }
}

#[cfg(test)]
mod tests {
    use super::{Entrant, FrontierRecords, Tour, Venue};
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
    fn sixth_distinct_medal_bonus_only_once() {
        let mut board = FrontierRecords::default();
        for venue in Venue::ALL {
            enter(&mut board, venue);
            for _ in 1..venue.rounds() {
                board.win(0);
                assert_eq!(board.validate(), Ok(()));
            }
            let points = board.win(0);
            assert_eq!(points >= 60, venue == Venue::Grandstand);
            assert!(board.tour.is_none());
            assert_eq!(board.win(0), 0);
        }
        assert_eq!(board.medals(), 6);
        enter(&mut board, Venue::Lab);
        for _ in 0..Venue::Lab.rounds() {
            assert!(board.win(0) < 60);
        }
        assert_eq!(board.results[Venue::Lab as usize].best, 8);
        assert_eq!(board.validate(), Ok(()));
    }

    #[test]
    fn incomplete_registration_is_rejected_and_retirement_keeps_points() {
        let mut board = FrontierRecords::default();
        enter(&mut board, Venue::Arena);
        let prize = board.win(0);
        board.tour.as_mut().expect("not yet cleared").team.pop();
        assert!(board.validate().is_err());
        board.retire();
        assert_eq!(board.points, prize);
        assert_eq!(board.results[Venue::Arena as usize].streak, 0);
        assert_eq!(board.results[Venue::Arena as usize].best, 1);
    }
}
