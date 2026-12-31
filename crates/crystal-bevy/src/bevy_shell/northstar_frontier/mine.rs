//! Soudan singles. The set is a pure function of the registration seed,
//! the streak at check-in, and the active regional catalog. Neither the
//! clock nor the player's party is an input to the draw.
mod loadouts;
mod teams;

use std::collections::VecDeque;

use anyhow::{Context, Result, ensure};
use crystal_assets::GameDataSet;
use crystal_core::battle::double_trainers;
use crystal_core::models::{Pokemon, Trainer};
use crystal_core::northstar::frontier::{GOLD_STREAK, SILVER_STREAK, Tour, Venue};
use crystal_render_api::SoudanStation;

use super::league::{self, Round};

const BOUTS: usize = Venue::Mine.rounds() as usize;
const BOTTOM: u8 = 27;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Stop {
    pub depths: [u8; BOUTS],
    pub index: usize,
    pub win: u32,
    pub station: &'static str,
    pub scenery: SoudanStation,
}

impl Stop {
    pub fn depth(self) -> u8 {
        self.depths[self.index]
    }

    pub fn next(self) -> Option<u8> {
        self.depths.get(self.index + 1).copied()
    }
}

/// A different section of the shaft for each stop. Level numbers increase
/// *downward*. Keep space for the rail sidings and always end at Montana.
pub(super) fn depths(seed: u32) -> [u8; BOUTS] {
    let mut stops = [BOTTOM; BOUTS];
    for (i, (first, span)) in [(1, 4), (5, 4), (9, 5), (14, 4), (18, 4), (22, 5)]
        .into_iter()
        .enumerate()
    {
        let n = league::mix(seed ^ 0xcabe_0000 ^ i as u32);
        stops[i] = first + (n % span) as u8;
    }
    stops
}

pub(super) fn grade(best: u32) -> &'static str {
    match best {
        GOLD_STREAK.. => "GOLD",
        SILVER_STREAK.. => "SILVER",
        _ => "PICKAXE",
    }
}

/// Multiple empty hands are legal. Protect the field party by checking
/// the normalized copies, both on entry and before combat.
pub(super) fn entry_problem<'a>(
    team: impl IntoIterator<Item = &'a Pokemon>,
) -> Option<&'static str> {
    let mut species = Vec::with_capacity(3);
    let mut items = Vec::with_capacity(3);
    for mon in team {
        if restricted(&mon.species.id) {
            return Some("NO LEGENDARIES IN MINE");
        }
        let id = mon.species.id.as_str();
        if species.contains(&id) {
            return Some("CHOOSE DIFFERENT SPECIES");
        }
        species.push(id);
        if let Some(item) = &mon.item {
            if items.contains(&item) {
                return Some("REPEATED HELD ITEM");
            }
            items.push(item);
        }
    }
    None
}

fn restricted(id: &str) -> bool {
    matches!(
        id,
        "BABEHEMOTH" | "KETTLURK" | "BUNJANT" | "VERGLOOM" | "VERDIGRIM"
    )
}

#[derive(Clone, Copy)]
struct Station {
    name: &'static str,
    affinity: [&'static str; 2],
    scenery: SoudanStation,
}

// The working names describe the competition, not a historical survey.
// Only the opening partner is themed. The other two cover its weaknesses.
const STATIONS: [Station; 10] = [
    Station {
        name: "PUMP ROOM",
        affinity: ["WATER", "ELECTRIC"],
        scenery: SoudanStation::PumpRoom,
    },
    Station {
        name: "VENT SHAFT",
        affinity: ["FLYING", "ICE"],
        scenery: SoudanStation::VentShaft,
    },
    Station {
        name: "GREENSTONE",
        affinity: ["ROCK", "GRASS"],
        scenery: SoudanStation::Greenstone,
    },
    Station {
        name: "ORE PASS",
        affinity: ["STEEL", "GROUND"],
        scenery: SoudanStation::OrePass,
    },
    Station {
        name: "LAMP ROOM",
        affinity: ["FIRE", "ELECTRIC"],
        scenery: SoudanStation::LampRoom,
    },
    Station {
        name: "NIGHT SHIFT",
        affinity: ["GHOST", "DARK"],
        scenery: SoudanStation::NightShift,
    },
    Station {
        name: "CROSSCUT",
        affinity: ["FIGHTING", "BUG"],
        scenery: SoudanStation::Crosscut,
    },
    Station {
        name: "SURVEY LINE",
        affinity: ["PSYCHIC_TYPE", "FAIRY"],
        scenery: SoudanStation::SurveyLine,
    },
    Station {
        name: "HAULAGE",
        affinity: ["NORMAL", "DRAGON"],
        scenery: SoudanStation::Haulage,
    },
    Station {
        name: "SUMP",
        affinity: ["POISON", "WATER"],
        scenery: SoudanStation::Sump,
    },
];
const STOPE: Station = Station {
    name: "MONTANA STOPE",
    affinity: ["STEEL", "ROCK"],
    scenery: SoudanStation::MontanaStope,
};

fn stations(seed: u32) -> [Station; BOUTS] {
    let mut deck = STATIONS;
    deck.sort_by_key(|s| draw_key(seed ^ 0x8000_1027, s.name));
    let mut stops = [STOPE; BOUTS];
    stops[..BOUTS - 1].copy_from_slice(&deck[..BOUTS - 1]);
    stops
}

fn draw_key(seed: u32, name: &str) -> u32 {
    name.bytes().fold(seed, |s, b| league::mix(s ^ u32::from(b)))
}

fn field_trainer(id: &str) -> bool {
    // Named road opponents only. This keeps scripted story roles, rematches
    // and villains out of the invitation pool.
    id.strip_prefix("MN_R")
        .and_then(|rest| rest.split_once("_T"))
        .is_some_and(|(road, slot)| {
            road.len() == 2
                && slot.len() == 2
                && road.bytes().chain(slot.bytes()).all(|b| b.is_ascii_digit())
        })
}

fn challengers(data: &GameDataSet, seed: u32, start: u32) -> Result<Vec<&Trainer>> {
    let mut road = data
        .trainers
        .trainers
        .values()
        .filter(|host| {
            field_trainer(&host.trainer_id)
                && !host.party.is_empty()
                && !double_trainers::is_double_trainer(&host.trainer_class, &host.trainer_id)
        })
        .collect::<Vec<_>>();
    road.sort_by_key(|host| draw_key(seed, &host.trainer_id));
    let mut captains = [
        "MN_RIDGE_PROSPECTOR_BECK",
        "MN_RIDGE_QUARRY_MARTA",
        "MN_RIDGE_TUNNEL_IVAN",
        "MN_GYM_2",
        "MN_GYM_8",
    ];
    captains.sort_by_key(|id| draw_key(seed, id));
    let boss = captains
        .into_iter()
        .filter_map(|id| data.trainers.get(id))
        .find(|host| !double_trainers::is_double_trainer(&host.trainer_class, &host.trainer_id))
        .context("no Soudan shift boss")?;
    let keeper = data
        .trainers
        .get(league::site(Venue::Mine).keeper)
        .context("missing Soudan keeper")?;
    let mut hosts: Vec<&Trainer> = Vec::with_capacity(BOUTS);
    for i in 0..BOUTS {
        // An imported streak from an earlier edition may cross a milestone
        // before the final stop. Do not delay or skip that challenge.
        let win = start.saturating_add(i as u32 + 1);
        let host = if matches!(win, SILVER_STREAK | GOLD_STREAK) {
            keeper
        } else if i == BOUTS - 1 {
            boss
        } else {
            road.iter()
                .copied()
                .find(|h| {
                    h.name != boss.name
                        && h.name != keeper.name
                        && !hosts.iter().any(|prior| h.name == prior.name)
                })
                .context("not enough different Soudan challengers")?
        };
        hosts.push(host);
    }
    Ok(hosts)
}

/// Deal all seven before accepting an entry. A missing trainer or an
/// unusable moveset must never strand a player six wins into a new shift.
pub(super) fn shift(data: &GameDataSet, tour: &Tour, streak: u32) -> Result<VecDeque<Round>> {
    let first = usize::from(tour.wins);
    ensure!(first < BOUTS, "finished Soudan shift");
    let start = streak.saturating_sub(u32::from(tour.wins));
    let hosts = challengers(data, tour.seed, start)?;
    let stops = stations(tour.seed);
    let levels = depths(tour.seed);
    let teams = teams::draw(data, tour.seed, start, &stops, &hosts)?;
    let mut remaining = VecDeque::with_capacity(BOUTS - first);
    for (index, (host, team)) in hosts.into_iter().zip(teams).enumerate().skip(first) {
        let stop = Stop {
            depths: levels,
            index,
            win: start.saturating_add(index as u32 + 1),
            station: stops[index].name,
            scenery: stops[index].scenery,
        };
        ensure!(entry_problem(&team).is_none(), "illegal opposing trio");
        remaining.push_back(Round {
            trainer_id: host.trainer_id.clone(),
            name: host.name.to_uppercase(),
            team,
            level: 50,
            boss: index == BOUTS - 1,
            stop: Some(stop),
        });
    }
    Ok(remaining)
}

#[cfg(test)]
mod tests;
