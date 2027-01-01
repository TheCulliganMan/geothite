//! The Fair ledger keeps earned results only. Changes to a routine, its
//! presentation or a partner's current name cannot rewrite a winning entry.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The scorecard kept with a winner's State Fair ribbon.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Winner {
    pub species: String,
    pub name: String,
    pub shiny: bool,
    pub class: u8,
    pub rank: u8,
    pub score: u8,
    pub day: u32,
}

/// Ribbon tiers per partner, in Personality, Elegance, Athletics, Intelligence
/// and Showmanship order. Zero means unplaced, five means Best in Show.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub ribbons: [u8; 5],
    pub best: [u8; 5],
    pub entries: u32,
    pub wins: u32,
    pub accessory: u8,
    /// Second and third places earn red and white ribbons without unlocking a tier.
    #[serde(default)]
    pub placings: [u32; 2],
}

impl Record {
    /// Whether the partner can wear this ribbon. Zero unpins the current ribbon.
    pub fn owns(&self, ribbon: u8) -> bool {
        match ribbon {
            0 => true,
            1..=5 => self.ribbons.iter().any(|&tier| tier >= ribbon),
            6 | 7 => self.placings[usize::from(ribbon - 6)] != 0,
            _ => false,
        }
    }
}

/// The top print in each division stays on the wall, along with the most
/// recent winner. Partners retain every lower tier on promotion.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Ledger {
    pub partners: BTreeMap<u64, Record>,
    pub portraits: [Option<Winner>; 5],
    pub last: Option<Winner>,
}

impl Ledger {
    pub(super) fn validate(&self) -> Result<(), String> {
        for r in self.partners.values() {
            if r.wins > r.entries
                || r.ribbons.iter().any(|&v| v > 5)
                || r.best.iter().any(|&v| v > 100)
                || !r.owns(r.accessory)
                || r.ribbons.iter().map(|&v| u32::from(v)).sum::<u32>() > r.wins
                || r.placings[0]
                    .saturating_add(r.placings[1])
                    .saturating_add(r.wins)
                    > r.entries
            {
                return Err("Invalid State Fair partner record".into());
            }
        }
        for w in self.portraits.iter().flatten().chain(&self.last) {
            if w.rank >= 5
                || w.class >= 5
                || w.score > 100
                || w.name.len() > 64
                || w.species.is_empty()
                || w.species.len() > 64
                || !w
                    .species
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
            {
                return Err("Invalid State Fair champion".into());
            }
        }
        Ok(())
    }
}
