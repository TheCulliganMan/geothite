//! Four squares of rare grass behind a single overgrown opening.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};
use crystal_core::world::encounters::WildEncounterZone;
use serde::Deserialize;

use super::{Donor, Point, neighbors};
use crate::authored_town_geometry::kind;
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, MapModule};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Glade {
    corner: Point,
    pub(super) grass: Donor,
}

impl Glade {
    pub(super) fn cells(&self) -> [Point; 4] {
        let [x, y] = self.corner;
        [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]]
    }

    pub(super) fn check_margin(
        &self,
        pack: &CompiledGamePack,
        map: &MapModule,
        trail: &BTreeSet<Point>,
        mouth: Point,
    ) -> Result<()> {
        let [x, y] = self.corner;
        ensure!(
            x >= 2 && y >= 2
                && x + 3 < 2 * map.attributes.width
                && y + 3 < 2 * map.attributes.height,
            "glade touches a connection"
        );
        let mut entrances = 0;
        for cell in self.cells() {
            ensure!(!trail.contains(&cell), "glade overlaps path");
            for neighbor in neighbors(cell) {
                if neighbor == mouth {
                    entrances += 1;
                } else {
                    ensure!(
                        !trail.contains(&neighbor) && kind(pack, map, neighbor)? == "WALL",
                        "second entrance to glade at {neighbor:?}"
                    );
                }
            }
        }
        ensure!(entrances == 1, "glade needs a single opening");
        Ok(())
    }

    pub(super) fn install(
        &self,
        pack: &mut CompiledGamePack,
        map: &MapModule,
        route: &str,
        roster: &RegionalRoster,
    ) -> Result<()> {
        let habitat = pack.data.wild_encounters.get_mut(&map.id).context("glade habitat")?;
        let [x, y] = self.corner.map(i16::try_from);
        let (min_x, min_y) = (x?, y?);
        let mut grass = habitat.grass.clone().context("missing grass encounters")?;
        for slots in [&mut grass.morning, &mut grass.day, &mut grass.night] {
            ensure!(
                slots.len() == 7 && slots.iter().all(|slot| roster.allowed.contains(&slot.species)),
                "glade requires a full Minnesota grass table"
            );
            // Trade the 10% and 1% slots in this patch only. The local rare
            // keeps its level, time of day and the route's ordinary step rate.
            slots.swap(3, 6);
        }
        let zone = WildEncounterZone {
            id: format!("MN_GLADE_{route}"),
            min_x,
            min_y,
            max_x: min_x + 1,
            max_y: min_y + 1,
            grass_rates: habitat.grass_rates.clone().context("missing grass rates")?,
            grass,
        };
        for x in min_x..=zone.max_x {
            for y in min_y..=zone.max_y {
                ensure!(habitat.zone_at(x, y).is_none(), "glade overlaps another habitat");
            }
        }
        habitat.zones.push(zone);
        Ok(())
    }
}
