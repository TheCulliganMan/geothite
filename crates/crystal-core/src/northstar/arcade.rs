//! Persistent Minneapolis records. Active hands and unlaunched balls are transient.
use serde::{Deserialize, Serialize};

mod cabinets;

pub use cabinets::{COLUMNS, Cabinet};

/// The two banks share one progressive pot, one unclaimed prize balance and
/// one weekly standings sheet. Only settled runs count towards the pin book.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ArcadeRecords {
    /// One bit per catch and evolution, ordered by Lake, Foundry and Garden.
    pub stamps: u8,
    /// All-time pinball scores by table.
    pub best: [u32; 3],
    /// Completed Rapids and Forge bonus stages.
    pub cleared: u8,
    /// Coins added to the 75-coin starting jackpot.
    pub jackpot: u16,
    /// Awards awaiting transfer to the Coin Case, including any excess.
    pub reserve: u32,
    /// Accepted stakes, including doubles and parlays.
    pub plays: u32,
    /// Nonzero table payments.
    pub wins: u32,
    /// Highest single cabinet payout.
    pub biggest: u16,
    /// Cabinets on which a stake has been placed.
    pub cabinets: u16,
    /// Number of progressive pots won.
    pub jackpots: u16,
    /// Permanent, once-per-save achievement flags.
    pub medals: u16,
    /// Partners already redeemed at the prize desk.
    pub redeemed: u16,
    /// Week of the last competition, based on the local game clock.
    pub week: u32,
    /// Best weekly run per table.
    pub scores: [u32; 3],
    /// Number of bronze, silver and gold thresholds reached across all cups.
    pub trophies: [u16; 3],
    /// Highest individual payment at each of the ten club games.
    pub payouts: [u16; 10],
}

impl ArcadeRecords {
    /// Reject unknown unlocks or impossible table and prize totals in a save.
    ///
    /// # Errors
    /// Returns a description of the first inconsistent record.
    pub fn validate(&self) -> Result<(), String> {
        if self.stamps > 0x3f
            || self.cleared > 3
            || self.medals > 0xff
            || self.redeemed > 0x3f
            || self.cabinets > 0x3ff
        {
            return Err("unknown Game Corner award".into());
        }
        if self.jackpot > 924
            || self.biggest > 9999
            || self.payouts.iter().copied().max() != Some(self.biggest)
        {
            return Err("invalid Game Corner payment".into());
        }
        for (i, best) in self.best.into_iter().enumerate() {
            if best > 99_999 || self.scores[i] > best || self.stamps >> (2 * i) & 3 == 2 {
                return Err(format!("invalid pinball record on table {i}"));
            }
        }
        if !self.trophies.windows(2).all(|pair| pair[0] >= pair[1]) {
            return Err("invalid Game Corner cup totals".into());
        }
        Ok(())
    }
}
