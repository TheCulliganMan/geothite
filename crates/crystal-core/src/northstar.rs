//! Minnesota trainer records. No images, renderer state or wall-clock reads are
//! part of a save. The same trainer and RTC always see the same daily events.
pub mod agatot;
pub mod arcade;
pub mod berries;
pub mod pies;
pub mod boundary_tents;
mod cabin;
pub use cabin::{Cabin, Furniture};
mod family;
pub mod field_props;
pub mod quest_items;
pub mod frontier;
pub mod harbor_props;
pub mod shiner;
pub mod show;
pub mod tree_seasons;
pub mod lake_groves;
pub mod trail_clues;
pub mod trestles;
pub mod winter_scenery;
pub mod workshops;
pub mod tall_tale_rock;
pub mod ore_cave_source;
pub mod winona_lots;
pub mod winona_boardwalk;
pub mod marais_boardwalk;
pub mod winona_plaza;
pub mod mankato_boardwalk;
pub mod winona_retaining_sites;
pub mod leech_erratic;
pub mod fallen_cedar;
pub mod weather;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::models::pokemon::Pokemon;
use crate::systems::time::{GameDate, TimeState, compute_day_count};

pub use family::{Family, Nest};

/// Index of a calendar day, with a Sunday origin, independent of RTC wraps.
pub fn day(time: &TimeState) -> u32 {
    day_index(time.current_date)
}

fn day_index(date: GameDate) -> u32 {
    u32::from(compute_day_count(GameDate::new(1970, 1, 4), date)) + 1
}

/// Challenge week. Zero is reserved for a trainer who has never entered.
pub fn week(time: &TimeState) -> u32 {
    (day(time) - 1) / 7 + 1
}

/// Keep memories with a partner through renames, trades and evolution. The
/// original trainer and four inherited DVs also survive boxing and daycare.
pub fn partner_id(mon: &Pokemon) -> u64 {
    let dv = &mon.dvs;
    let mut id = u64::from(mon.original_trainer_id);
    for v in [dv.attack, dv.defense, dv.speed, dv.special] {
        id = (id << 4) | u64::from(v);
    }
    for byte in mon.original_trainer_name.bytes() {
        id = id.wrapping_mul(1099511628211) ^ u64::from(byte);
    }
    id
}

/// Experience with a particular partner. Happiness itself stays on Pokémon.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Memories {
    pub games: u16,
    pub meals: u16,
    pub affection: u16,
    pub discoveries: u16,
    pub keepsakes: u8,
    pub last_meal: u32,
    pub last_walk: u32,
    pub last_pet: u32,
    pub last_game: u32,
    pub favorite: u8,
}

/// A camera negative contains the subject and the scene at exposure. It never
/// borrows the current party, lighting or clock when viewed again.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Photo {
    pub species: String,
    pub name: String,
    pub shiny: bool,
    pub landscape: u8,
    pub weather: u8,
    pub season: u8,
    pub hour: u8,
    pub moment: u16,
    pub pose: u8,
    pub visitor: bool,
    pub depth: u8,
    pub step: u8,
    pub left: i16,
    pub top: i16,
    pub scale: u8,
    pub stars: u8,
    pub day: u32,
    pub place: String,
}

/// Longest landed catches by species in millimetres and derby results.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Angling {
    pub longest: BTreeMap<String, u16>,
    pub landed: u32,
    pub missed: u32,
    pub derby_week: u32,
    /// Best scores this week in the Old, Good and Super Rod classes.
    pub derby_best: [u16; 3],
    /// Bronze, silver and gold finishes. A promotion also earns lower tiers.
    pub medals: [u16; 3],
    /// Unclaimed Great Balls, Lure Balls and Rare Candy survive a full pocket.
    pub pending: [u16; 3],
    pub through_ice: u32,
    pub clean_landings: u32,
    pub saw_current: bool,
}

impl Angling {
    fn validate(&self) -> Result<(), String> {
        if self.longest.len() > 512
            || self.longest.iter().any(|(name, mm)| {
                name.is_empty()
                    || name.len() > 64
                    || name == "KETTLURK"
                    || *mm == 0
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            })
            || self.through_ice > self.landed
            || self.clean_landings > self.landed
            || self.derby_best.iter().any(|score| *score > 999)
            || self.medals.windows(2).any(|pair| pair[0] < pair[1])
            || self
                .pending
                .iter()
                .zip(self.medals)
                .any(|(&count, earned)| count > earned)
        {
            return Err("Invalid North Star fishing records".into());
        }
        Ok(())
    }
}

/// The region's permanent accomplishments. Active outings hold transient
/// cursors and animation clocks separately in the visible controller.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Northstar {
    pub arcade: arcade::ArcadeRecords,
    pub frontier: frontier::FrontierRecords,
    pub partners: BTreeMap<u64, Memories>,
    /// In discovery order. Two siblings may have identical inherited stats.
    pub families: Vec<Family>,
    pub photos: Vec<Photo>,
    pub challenges: u16,
    pub cabin: Cabin,
    pub fishing: Angling,
    pub recipes: u16,
    pub meals: u16,
    pub festival_stamps: u32,
    pub patronage: [u32; 19],
    pub local_stories: [u8; 19],
    pub orders: [u32; 19],
    pub last_stage: [u32; 19],
    pub mail_route: Option<(u8, u8)>,
    pub deliveries: u16,
    /// Regional Fair records, introduced alongside the Blue Bell.
    #[serde(
        default,
        skip_serializing_if = "crate::save::omit_before_v32",
        deserialize_with = "crate::save::deserialize_since_v32"
    )]
    pub show: show::Ledger,
}

impl Northstar {
    /// A companion may discover one regional keepsake on an outdoor walk
    /// each day. Run only at committed walking boundaries, never on redraw.
    pub fn walk(state: &mut crate::state::GameState, map: &str) {
        if !map.starts_with("Mn") || state.step_events.step_count % 64 != 0 {
            return;
        }
        let today = day(&state.time);
        let Some(mon) = state
            .storage
            .party
            .pokemon
            .iter_mut()
            .flatten()
            .find(|m| m.hp > 0 && !m.is_egg)
        else {
            return;
        };
        let m = state.northstar.partners.entry(partner_id(mon)).or_default();
        if m.last_walk == today {
            return;
        }
        m.last_walk = today;
        m.discoveries = m.discoveries.saturating_add(1);
        let region = weather::Region::of(map);
        m.keepsakes |= 1 << (region as u8);
        mon.happiness = mon.happiness.saturating_add(2);
    }

    /// Reject invalid indices and oversized collection data before presentation.
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.arcade.validate()?;
        self.show.validate()?;
        if self.festival_stamps >> 19 != 0
            || self
                .mail_route
                .is_some_and(|(a, b)| a >= 19 || b >= 19 || a == b)
        {
            return Err("Invalid Minnesota market passport".into());
        }
        self.frontier.validate()?;
        if self.photos.len() > 36
            || self.photos.iter().any(|p| {
                p.species.is_empty()
                    || p.species.len() > 64
                    || p.name.len() > 64
                    || p.place.len() > 96
                    || p.hour > 23
                    || !(1..=5).contains(&p.stars)
                    || !(1..=6).contains(&p.scale)
                    || p.pose > 7
                    || p.season > 3
                    || p.weather > 7
                    || p.landscape > 7
                    || p.depth > 5
                    || p.step > 3
                    || !(-320..=320).contains(&p.left)
                    || !(-288..=288).contains(&p.top)
            })
        {
            return Err("Invalid North Star photograph".into());
        }
        self.cabin.validate()?;
        self.validate_families()?;
        self.fishing.validate()?;
        Ok(())
    }
}

pub mod winter_water;
