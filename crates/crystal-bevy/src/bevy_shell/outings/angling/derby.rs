//! A weekly, species-normalized derby. Claiming prizes is a separate action
//! from recording a catch so a full pocket cannot erase a podium finish.
use crystal_assets::GameDataSet;
use crystal_core::northstar::{Angling, week};
use crystal_core::state::GameState;

use super::line::Line;
use super::water::Habitat;

pub(super) const RANKS: [&str; 4] = ["OPEN", "BRONZE", "SILVER", "GOLD"];
pub(super) const REWARDS: [(&str, &str); 3] = [
    ("GREAT_BALL", "GREAT BALL"),
    ("LURE_BALL", "LURE BALL"),
    ("RARE_CANDY", "RARE CANDY"),
];
const LOCALS: [&str; 12] = [
    "ELI", "SUE", "HAL", "KAY", "JESS", "MARTY", "TESS", "MILO", "DAN", "IRIS", "FRAN", "OLE",
];

pub(super) fn enter(state: &mut GameState) {
    let now = week(&state.time);
    let record = &mut state.northstar.fishing;
    if now > record.derby_week {
        record.derby_week = now;
        record.derby_best = [0; 3];
    }
}

pub(super) struct Derby {
    pub(super) targets: [(&'static str, u16); 3],
}

impl Derby {
    pub(super) fn at(record: &Angling, class: usize) -> Self {
        let mut rng = fastrand::Rng::with_seed(u64::from(record.derby_week) * 3 + class as u64);
        let mut locals = LOCALS;
        rng.shuffle(&mut locals);
        let targets = std::array::from_fn(|i| (locals[i], [93, 126, 151][i] + rng.u16(0..=9)));
        Self { targets }
    }

    pub(super) fn rank(&self, score: u16) -> usize {
        self.targets
            .iter()
            .take_while(|(_, other)| *other <= score)
            .count()
    }
}

#[derive(Default)]
pub(super) struct ResultCard {
    pub(super) personal_best: bool,
    pub(super) medal: Option<usize>,
}

pub(super) fn register(record: &mut Angling, line: &Line) -> ResultCard {
    record.landed = record.landed.saturating_add(1);
    if line.water == Habitat::Ice {
        record.through_ice = record.through_ice.saturating_add(1);
    }
    if line.clean {
        record.clean_landings = record.clean_landings.saturating_add(1);
    }
    let length = line.length();
    let best = record.longest.entry(line.catch().name.clone()).or_default();
    let personal_best = length > *best;
    *best = length.max(*best);
    let derby = Derby::at(record, line.class);
    let highest = &mut record.derby_best[line.class];
    let old = derby.rank(*highest);
    *highest = (*highest).max(line.score());
    let rank = derby.rank(*highest);
    for i in old..rank {
        record.medals[i] = record.medals[i].saturating_add(1);
        record.pending[i] = record.pending[i].saturating_add(1);
    }
    ResultCard {
        personal_best,
        medal: (rank > old).then_some(rank),
    }
}

pub(super) fn claim(data: &GameDataSet, state: &mut GameState) -> (&'static str, String) {
    let mut claimed = 0;
    let mut full = false;
    for (i, &(id, _)) in REWARDS.iter().enumerate() {
        let count = &mut state.northstar.fishing.pending[i];
        if *count == 0 {
            continue;
        }
        let Ok(item) = data.item(id) else {
            full = true;
            continue;
        };
        while *count > 0 {
            if !matches!(state.bag.add_item(item, 1), Ok(true)) {
                full = true;
                break;
            }
            *count -= 1;
            claimed += 1;
        }
    }
    if full {
        ("REST HELD AT BOOTH", format!("{claimed} ITEMS TO PACK"))
    } else if claimed > 0 {
        ("DERBY PRIZES", format!("{claimed} ITEMS TO PACK"))
    } else {
        ("NO PRIZES WAITING", "BEAT A RIVAL SCORE".into())
    }
}
