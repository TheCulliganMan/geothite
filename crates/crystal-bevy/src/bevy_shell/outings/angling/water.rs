//! Minnesota schools are sampled from the actual rod table at the current
//! water target, including time-dependent and swarm slots.
mod behavior;

use crystal_core::northstar::weather::{Region, Sky};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::fishing::{
    FISHING_RODS, FishingError, resolve_fishing_slot, resolve_group_token,
};

use super::line::Tackle;
use super::{BevyRuntimeShell, Visit};
pub(super) use behavior::behavior;

/// The shallowest lure setting rides on the waterline or the rim of the hole.
pub(super) const SURFACE: i32 = 34;

/// Fishing tendencies, independent of catch eligibility or encounter rolls.
/// Speed is the half-period of the patrol. All durations use lake-clock ticks.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Behavior {
    pub(super) name: &'static str,
    pub(super) depth: i32,
    pub(super) lure: Tackle,
    pub(super) speed: i32,
    pub(super) power: i32,
    pub(super) rest: i32,
    pub(super) run: i32,
    pub(super) leap: bool,
    pub(super) tip: &'static str,
}

pub(super) const RODS: [&str; 3] = ["OLD ROD", "GOOD ROD", "SUPER ROD"];

#[derive(Clone)]
pub(super) struct Rod {
    pub(super) item: String,
    pub(super) class: usize,
}

impl Rod {
    pub(super) fn bag(shell: &BevyRuntimeShell) -> Vec<Self> {
        let data = shell.runtime.data();
        let state = shell.shell.session().state();
        let mut rods = Vec::new();
        for (class, &id) in FISHING_RODS.iter().enumerate() {
            if let Some((item, _)) = data.fishing.rod_items.iter().find(|(item, rod)| {
                rod.as_str() == id && data.field_fishing_rod(state, item).is_ok()
            }) {
                rods.push(Self {
                    item: item.clone(),
                    class,
                });
            }
        }
        rods
    }

    pub(super) fn water(&self, shell: &BevyRuntimeShell) -> Result<Water, &'static str> {
        let session = shell.shell.session();
        let state = session.state();
        let data = shell.runtime.data();
        let map = shell.shell.current_map_name();
        let rod = data
            .field_fishing_rod(state, &self.item)
            .map_err(|_| "NEED THE ROD")?;
        if !map.starts_with("Mn") {
            return Err("MINNESOTA WATERS ONLY");
        }
        data.checked_fishing_water_target(state, session.overworld())
            .map_err(|err| {
                if matches!(
                    err.downcast_ref::<FishingError>(),
                    Some(FishingError::CannotFishWhileSurfing)
                ) {
                    "USE A CANOE OR THE BANK"
                } else {
                    "FACE A WATER TILE"
                }
            })?;
        let catalog = &data.fishing;
        let source = data.map_fishing_group(map).map_err(|_| "NO FISHING HERE")?;
        let name =
            resolve_group_token(source, Some(state), Some(catalog)).ok_or("NO FISHING HERE")?;
        let group = catalog.groups.get(&name).ok_or("NO FISHING HERE")?;
        let table = group.rod_tables.get(&rod).ok_or("TRY A DIFFERENT ROD")?;
        let mut pool = vec![];
        let mut start = 0u16;
        for slot in &table.slots {
            let end = u16::from(slot.threshold) + 1;
            if end <= start {
                continue;
            }
            let roll = start as u8;
            let weight = end - start;
            start = end;
            let Ok(encounter) =
                resolve_fishing_slot(catalog, &name, &rod, state.time.time_of_day, roll)
            else {
                continue;
            };
            let species = encounter.species;
            if species == "KETTLURK" || !data.minnesota_dex_members().any(|id| id == species) {
                continue;
            }
            // Dex heights are packed feet and inches. Keep the authored size
            // as a species baseline so a tiny partner can still win a derby.
            let base = data.pokedex_entries.get(&species).map_or(400, |p| {
                let digits = u32::from(p.height_digits);
                ((digits / 100 * 12 + digits % 100) * 254 / 10).clamp(50, 20_000) as u16
            });
            pool.push(Slot {
                name: species,
                group: name.clone(),
                level: encounter.level,
                time: state.time.time_of_day,
                roll,
                weight,
                base,
            });
        }
        if pool.is_empty() || group.bite_threshold == 0 {
            return Err("TRY A DIFFERENT ROD");
        }
        let habitat = Habitat::at(map, Sky::at(&state.time, map));
        let current = !state
            .flags
            .is_event_flag_set("EVENT_MN_DEVILS_KETTLE_CAUGHT")
            .unwrap_or(false)
            && (matches!(habitat, Habitat::Superior)
                || (matches!(habitat, Habitat::River)
                    && matches!(state.time.registers.hours, 5..=7 | 17..=20)));
        Ok(Water {
            pool,
            habitat,
            current,
            bite: group.bite_threshold,
        })
    }
}

#[derive(Clone)]
pub(super) struct Slot {
    pub(super) name: String,
    pub(super) group: String,
    pub(super) time: TimeOfDay,
    pub(super) level: u8,
    pub(super) roll: u8,
    pub(super) weight: u16,
    pub(super) base: u16,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Habitat {
    River,
    Superior,
    Reeds,
    Lake,
    Ice,
    Cavern,
}

impl Habitat {
    fn at(map: &str, sky: Sky) -> Self {
        if ["Cave", "Mine", "Sump", "Grotto", "Shaft"]
            .iter()
            .any(|word| map.contains(word))
        {
            Self::Cavern
        } else if sky.frozen() {
            Self::Ice
        } else {
            match sky.region {
                Region::Superior => Self::Superior,
                Region::River | Region::Cities => Self::River,
                Region::Prairie | Region::Pines => Self::Reeds,
                _ => Self::Lake,
            }
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::River => "RIVER",
            Self::Superior => "SUPERIOR",
            Self::Reeds => "WETLANDS",
            Self::Lake => "INLAND",
            Self::Ice => "ICE HUT",
            Self::Cavern => "CAVE POOL",
        }
    }
}

pub(super) struct Water {
    pub(super) pool: Vec<Slot>,
    pub(super) habitat: Habitat,
    pub(super) current: bool,
    pub(super) bite: u8,
}

impl Water {
    pub(super) fn load(&self, shell: &BevyRuntimeShell, visit: &mut Visit) {
        for slot in &self.pool {
            visit.art.load(&shell.asset_root, &slot.name, false);
        }
        if self.current {
            visit.art.load(&shell.asset_root, "KETTLURK", false);
        }
    }

    pub(super) fn choose(&self, rng: &mut fastrand::Rng, rare: bool) -> Slot {
        let weight = |slot: &Slot| {
            if rare {
                slot.weight.isqrt()
            } else {
                slot.weight
            }
        };
        let mut roll = rng.u16(0..self.pool.iter().map(weight).sum::<u16>());
        for slot in &self.pool {
            if roll < weight(slot) {
                let mut choice = slot.clone();
                choice.roll += rng.u16(0..slot.weight) as u8;
                return choice;
            }
            roll -= weight(slot);
        }
        unreachable!("nonempty weighted school")
    }
}
