//! The two Minnesota nurseries share a permanent, append-only lineage book.
//! Capture the family at the successful egg check. Neither desk is guaranteed
//! to hold the same resident by the time the player returns to collect it.
use serde::{Deserialize, Serialize};

use super::{Northstar, partner_id};
use crate::day_care::{BEMIDJI_DAY_CARE, MANKATO_DAY_CARE};
use crate::models::pokemon::{Dv, Pokemon};
use crate::state::DayCareState;
use crate::systems::special_routines::day_care_donors;

/// The status of one particular discovery, independent of its siblings.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Nest {
    Waiting,
    Incubating,
    Hatched { location: u8 },
}

/// Parent slots always follow the man and lady desks in that order. Links
/// point backward to earlier discoveries, even after a parent evolves.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Family {
    pub child: String,
    pub child_id: u64,
    pub parents: [String; 2],
    pub links: [Option<u32>; 2],
    pub site: u8,
    pub inherited: Vec<String>,
    pub moves_from: u8,
    pub stats_from: Option<u8>,
    pub parent_dvs: [Dv; 2],
    pub child_dvs: Dv,
    pub nest: Nest,
}

impl Family {
    /// Match an incubating egg without relying on its changeable party slot.
    pub fn tracks_egg(&self, mon: &Pokemon) -> bool {
        self.nest == Nest::Incubating
            && self.child_id == partner_id(mon)
            && self.child == mon.species.id
            && self.inherited.iter().eq(mon.moves.iter().map(|m| &m.name))
    }
}

fn site_number(id: &str) -> Option<u8> {
    match id {
        MANKATO_DAY_CARE => Some(0),
        BEMIDJI_DAY_CARE => Some(1),
        _ => None,
    }
}

impl Northstar {
    fn parent_record(&self, parent: &Pokemon) -> Option<u32> {
        let id = partner_id(parent);
        let mut candidates = self.families.iter().enumerate().filter(|(_, family)| {
            family.child_id == id && matches!(family.nest, Nest::Hatched { .. })
        });
        let (index, _) = candidates.next()?;
        // Twins can have identical DVs and OT. Never invent a parent link if
        // the original save data cannot disambiguate them.
        if candidates.next().is_some() {
            None
        } else {
            u32::try_from(index).ok()
        }
    }

    pub(crate) fn record_family(&mut self, id: &str, care: &DayCareState) {
        let (Some(site), Some(egg), Some(first), Some(second)) = (
            site_number(id),
            &care.egg,
            &care.man.pokemon,
            &care.lady.pokemon,
        ) else {
            return;
        };
        let parents = [first, second];
        let (_, donor) = day_care_donors(first, second);
        let stats_from = parents
            .iter()
            .position(|parent| {
                parent.dvs.defense == egg.dvs.defense
                    && parent.dvs.special & 7 == egg.dvs.special & 7
            })
            .filter(|_| egg.species.gender_ratio != 255)
            .map(|index| index as u8);
        let links = parents.map(|parent| self.parent_record(parent));
        self.families.push(Family {
            child: egg.species.id.clone(),
            child_id: partner_id(egg),
            parents: parents.map(|parent| parent.species.id.clone()),
            links,
            site,
            inherited: egg.moves.iter().map(|m| m.name.clone()).collect(),
            moves_from: u8::from(std::ptr::eq(donor, second)),
            stats_from,
            parent_dvs: parents.map(|parent| parent.dvs),
            child_dvs: egg.dvs,
            nest: Nest::Waiting,
        });
    }

    pub(crate) fn collect_family(&mut self, id: &str) {
        let Some(site) = site_number(id) else { return };
        if let Some(family) = self
            .families
            .iter_mut()
            .rev()
            .find(|f| f.site == site && f.nest == Nest::Waiting)
        {
            family.nest = Nest::Incubating;
        }
    }

    pub(crate) fn hatch_family(&mut self, pokemon: &Pokemon, location: u8) {
        if let Some(family) = self.families.iter_mut().find(|f| f.tracks_egg(pokemon)) {
            family.nest = Nest::Hatched { location };
        }
    }

    pub(super) fn validate_families(&self) -> Result<(), String> {
        let mut waiting = [false; 2];
        for (entry, f) in self.families.iter().enumerate() {
            let bad_name =
                |s: &String| s.is_empty() || s.len() > 64 || s.chars().any(char::is_control);
            if f.site > 1
                || f.moves_from > 1
                || f.stats_from.is_some_and(|i| i > 1)
                || f.inherited.len() > 4
                || bad_name(&f.child)
                || f.parents.iter().chain(&f.inherited).any(bad_name)
                || f.links.iter().flatten().any(|&parent| {
                    parent as usize >= entry
                        || !matches!(self.families[parent as usize].nest, Nest::Hatched { .. })
                })
                || matches!(f.nest, Nest::Hatched { location } if location > 0x7f)
            {
                return Err("Invalid nursery family".into());
            }
            if f.nest == Nest::Waiting && std::mem::replace(&mut waiting[usize::from(f.site)], true)
            {
                return Err("Duplicate waiting egg".into());
            }
        }
        Ok(())
    }
}
