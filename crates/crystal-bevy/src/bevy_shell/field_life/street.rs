//! The same six opening periods as Town Life, sampled from the live save.
//! Only a district's actual public streets can acquire a shift. A resident's
//! art, facing and collision square remain owned by the overworld.
mod counters;
mod workers;

use crystal_core::northstar::day;
use crystal_core::state::GameState;

use crate::bevy_shell::outings;
pub(in crate::bevy_shell) use counters::Counter;
pub(super) use workers::Prop;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Period {
    Setup,
    Work,
    Lunch,
    Trade,
    Show,
    Late,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::bevy_shell) struct Street {
    town: usize,
    period: Period,
    sold: bool,
    served: bool,
    stamp: bool,
}

impl Street {
    pub(in crate::bevy_shell) fn at(map: &str, state: &GameState) -> Option<Self> {
        let (town, index) = outings::street_shift(map, state.time.registers.hours)?;
        let period = match index {
            0 => Period::Setup,
            1 => Period::Work,
            2 => Period::Lunch,
            3 => Period::Trade,
            4 => Period::Show,
            _ => Period::Late,
        };
        let today = day(&state.time);
        let record = &state.northstar;
        Some(Self {
            town,
            period,
            sold: record.orders[town] == today,
            served: record.patronage[town] == today,
            stamp: record.festival_stamps & (1 << town) != 0,
        })
    }

    /// Speed up selected work cycles during the afternoon shift. All input
    /// and directional banks continue to use the real game clock.
    pub(super) fn work_time(self, t: u64) -> u64 {
        match self.period {
            Period::Trade => t + t / 3,
            Period::Late => t / 2,
            _ => t,
        }
    }
}
