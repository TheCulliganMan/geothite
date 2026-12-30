//! Connect each workshop to its own door, residents and equipment.
//! Only replace the known solid lots. Append returns after all existing city
//! warps so the clinic, cycling loop, city trades and old saves keep their IDs.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::northstar::workshops::{self, BANK, WORKSHOPS, Workshop};
use serde_json::{Value, json};

use super::street_homes::{Home, Layout, Neighbor, warp};
use crate::{GameDataSet, MapModule};

#[path = "workshops/road_house.rs"]
mod road_house;

#[path = "workshops/visits.rs"]
mod visits;

pub(crate) const TEMPLATE: &str = "MnMinneapolisBoatHouse";

struct Address {
    original: &'static [u16],
    owner: Neighbor,
    guest: Neighbor,
    exhibits: &'static [(u16, u16, &'static str)],
}

const MARKET: &[u16] = &[0x93, 0x95, 0x96, 0x98];

fn address(shop: &Workshop) -> Option<Address> {
    Some(match shop.room {
        "MnMinneapolisSodaWorks" => Address {
            original: MARKET,
            owner: ("MnBottleFizz", "SPRITE_TEACHER", (6, 3), "RIGHT"),
            guest: ("MnBottleCap", "SPRITE_YOUNGSTER", (2, 4), "LOOK_AROUND"),
            exhibits: &[(7, 4, "MnBottleRack"), (8, 4, "MnBottleRack")],
        },
        "MnMinneapolisLampRepair" => Address {
            original: MARKET,
            owner: ("MnLampBench", "SPRITE_COOLTRAINER_F", (5, 3), "LEFT"),
            guest: ("MnLampWick", "SPRITE_SUPER_NERD", (9, 4), "UP"),
            exhibits: &[(3, 4, "MnLampGlass"), (4, 4, "MnLampGlass")],
        },
        "MnMinneapolisFlourMill" => Address {
            original: &[0x05; 12],
            owner: ("MnMiller", "SPRITE_GRANNY", (3, 3), "LEFT"),
            guest: ("MnMillDust", "SPRITE_TWIN", (9, 4), "LEFT"),
            exhibits: &[(7, 4, "MnMillMap"), (8, 4, "MnMillMap")],
        },
        "MnDuluthRiggingLoft" => Address {
            original: &[0x82, 0x83, 0x84, 0x89, 0x8a, 0x8b, 0x85, 0x86, 0x88],
            owner: ("MnSpliceTug", "SPRITE_SAILOR", (4, 3), "RIGHT"),
            guest: ("MnSpliceLesson", "SPRITE_LASS", (8, 4), "LEFT"),
            exhibits: &[(5, 4, "MnSpliceCoil"), (6, 4, "MnSpliceCoil")],
        },
        "MnRochesterChimeRoom" => Address {
            original: &[0x05, 0x05],
            owner: ("MnChimeClock", "SPRITE_GENTLEMAN", (5, 4), "LEFT"),
            guest: ("MnChimeGuest", "SPRITE_LASS", (8, 3), "UP"),
            exhibits: &[(3, 4, "MnChimeKey"), (4, 4, "MnChimeKey")],
        },
        "MnR01NelsonPress" => Address {
            original: &[
                0xb5, 0xb0, 0xb0,
                0xb1, 0xa6, 0xa5,
                0xa5, 0xa6, 0xb2,
                0xb0, 0xb5, 0x8e,
            ],
            owner: ("MnPressCider", "SPRITE_POKEFAN_F", (6, 4), "RIGHT"),
            guest: ("MnPressPicker", "SPRITE_COOLTRAINER_M", (3, 3), "UP"),
            exhibits: &[(7, 4, "MnPressBasket"), (8, 4, "MnPressBasket")],
        },
        "MnMinneapolisFoundDesk" => Address {
            original: &[0x05; 6],
            owner: ("MnLostKeeper", "SPRITE_GENTLEMAN", (5, 2), "DOWN"),
            guest: ("MnLostChild", "SPRITE_TWIN", (9, 5), "UP"),
            exhibits: &[(7, 4, "MnMittenTray"), (8, 4, "MnMittenTray")],
        },
        "MnMinneapolisSupperHouse" => Address {
            original: &[0x05; 6],
            owner: ("MnSupperCook", "SPRITE_TEACHER", (4, 3), "RIGHT"),
            guest: ("MnSupperPrint", "SPRITE_SUPER_NERD", (7, 4), "LEFT"),
            exhibits: &[(5, 4, "MnSupperMenu"), (6, 4, "MnSupperMenu")],
        },
        "MnMinneapolisPianoFlat" => Address {
            original: &[0x05; 10],
            owner: ("MnPianoNeighbor", "SPRITE_GRANNY", (7, 2), "UP"),
            guest: ("MnPianoDancer", "SPRITE_LASS", (4, 4), "RIGHT"),
            exhibits: &[(7, 1, "MnPianoKeys"), (6, 1, "MnPianoKeys")],
        },
        "MnMinneapolisHatShop" => Address {
            original: &[0x05; 8],
            owner: ("MnHatMaker", "SPRITE_COOLTRAINER_F", (9, 3), "LEFT"),
            guest: ("MnHatKid", "SPRITE_YOUNGSTER", (4, 4), "UP"),
            exhibits: &[(7, 4, "MnHatBrim"), (8, 4, "MnHatBrim")],
        },
        "MnMinneapolisPottery" => Address {
            original: &[0x05; 2],
            owner: ("MnKilnPotter", "SPRITE_POKEFAN_F", (6, 2), "DOWN"),
            guest: ("MnKilnKid", "SPRITE_YOUNGSTER", (9, 4), "LEFT"),
            exhibits: &[
                (3, 3, "MnKilnLeft"), (4, 3, "MnKilnLeft"),
                (3, 4, "MnKilnLeft"), (4, 4, "MnKilnLeft"),
                (7, 3, "MnKilnRight"), (8, 3, "MnKilnRight"),
                (7, 4, "MnKilnRight"), (8, 4, "MnKilnRight"),
            ],
        },
        _ => return None,
    })
}

/// Open the court and its side lane only with the corresponding door.
/// Coordinates are metatiles. Stop at the existing sidewalk, clear of the
/// signs, the two cycling families and the entrance to the arts studio.
fn court(shop: &Workshop) -> &'static [(u16, u16)] {
    match shop.room {
        "MnMinneapolisFoundDesk" => &[(6, 2), (7, 2), (8, 2), (6, 3), (6, 4), (6, 5)],
        "MnMinneapolisSupperHouse" => &[(22, 2), (23, 2), (24, 2), (25, 2), (25, 3), (25, 4)],
        // Both front doors face the same lane beside the music room.
        "MnMinneapolisPianoFlat" => &[(25, 2), (25, 3), (25, 4)],
        "MnMinneapolisHatShop" => &[(36, 2), (37, 2), (38, 2), (39, 2), (38, 3), (38, 4)],
        // The studio closes the south wall. The court turns north to the brick walk.
        "MnMinneapolisPottery" => &[(8, 8), (9, 8), (10, 8), (10, 7)],
        _ => &[],
    }
}

fn compatible(town: &MapModule, shop: &Workshop, address: &Address) -> bool {
    let (bank, width) = match shop.city {
        "MnMinneapolis" => ("mn_minneapolis_city", 40),
        "MnDuluth" => ("mn_duluth_expanded", 64),
        "MnRochester" => ("johto_modern", 20),
        "MnR01C00R00" => ("mn_outdoor_johto_stairs", 32),
        _ => return false,
    };
    let (left, top) = shop.corner;
    let (col, row) = shop.door;
    let occupied = |x: u16, y: u16| {
        (x >= left && usize::from(x - left) < 2 * shop.columns && (top..=row).contains(&y))
            || (x, y) == (col, row + 1)
            || court(shop).contains(&(x / 2, y / 2))
    };
    let origin = usize::from(top / 2) * width + usize::from(left / 2);
    town.attributes.tileset_name == bank
        && usize::from(town.attributes.width) == width
        && address.original.chunks_exact(shop.columns).enumerate().all(|(i, original)| {
            let at = origin + i * width;
            town.blocks.get(at..at + shop.columns) == Some(original)
        })
        && court(shop).iter().all(|&(x, y)| {
            town.blocks.get(usize::from(y) * width + usize::from(x)) == Some(&0x05)
        })
        && !town.events.warps.iter().any(|w| occupied(w.x, w.y))
        && !town.events.coord_events.iter().any(|e| occupied(e.x, e.y))
        && !town.events.bg_events.iter().any(|e| occupied(e.x, e.y))
        && !town.objects.iter().any(|a| occupied(a.x, a.y))
}

impl GameDataSet {
    /// Open the workshops on the original municipal lots, leaving custom
    /// maps, occupied addresses and previously installed rooms alone.
    ///
    /// # Errors
    /// Reports malformed scripts, missing furniture, or exhausted map or flag IDs.
    pub fn materialize_workshops(&mut self) -> Result<()> {
        let Some(base) = self.maps.get(TEMPLATE) else { return Ok(()) };
        if base.attributes.tileset_name != BANK
            || (base.attributes.width, base.attributes.height) != (6, 4)
            || !base.events.warps.iter().map(|w| (w.x, w.y)).eq([(2, 7), (3, 7), (2, 6)])
        {
            return Ok(());
        }
        let available: Vec<_> = WORKSHOPS
            .iter()
            .filter_map(|shop| {
                let plot = address(shop)?;
                let city = self.maps.get(shop.city)?;
                let sheet = self.tilesets.get(&city.attributes.tileset_name)?;
                let (x, y) = shop.door;
                let below = usize::from((y + 1) / 2) * usize::from(city.attributes.width)
                    + usize::from(x / 2);
                let mut entrance = ["WALL"; 4];
                entrance[usize::from(y % 2 * 2 + x % 2)] = "DOOR";
                let index = usize::from((y - shop.corner.1) / 2) * shop.columns
                    + usize::from((x - shop.corner.0) / 2);
                let door = format!("{:02x}", shop.front[index]);
                let block = *city.blocks.get(below)?;
                // A single tree block closes the lane beside the farmhouse.
                let approach = if !court(shop).is_empty() {
                    court(shop).contains(&(x / 2, (y + 1) / 2))
                        && sheet.collision.get("05")?.as_slice() == ["WALL"; 4]
                } else if shop.city == "MnR01C00R00" {
                    block == 0x8e && sheet.collision.get("8e")?.as_slice() == ["WALL"; 4]
                } else {
                    sheet.collision.get(&format!("{block:02x}"))?.as_slice() == ["FLOOR"; 4]
                };
                (compatible(city, shop, &plot)
                    && !self.maps.contains_key(shop.room)
                    && !self.runtime_map_metadata.contains_key(shop.constant)
                    && sheet.collision.get(&door)?.as_slice() == entrance
                    && sheet.collision.get("01")?.as_slice() == ["FLOOR"; 4]
                    && approach)
                    .then_some((shop, plot))
            })
            .collect();
        let gate = road_house::vacant(self);
        if available.is_empty() && gate.is_none() {
            return Ok(());
        }
        let pages: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"), "/workshops.json"
        )))?;
        let paired = ["MnMinneapolisFoundDesk", "MnMinneapolisHatShop"].into_iter()
            .all(|map| available.iter().any(|(shop, _)| shop.room == map));
        visits::install(self, pages, paired)?;
        if let Some(hall) = gate {
            road_house::staff(self, hall)?;
        }
        for (shop, plot) in available {
            self.open_workshop(shop, plot)?;
        }
        Ok(())
    }

    fn open_workshop(&mut self, shop: &Workshop, plot: Address) -> Result<()> {
        let mut town = self.maps[shop.city].clone();
        let width = usize::from(town.attributes.width);
        let (left, top) = shop.corner;
        let (x, y) = shop.door;
        let origin = usize::from(top / 2) * width + usize::from(left / 2);
        ensure!(shop.front.len() == plot.original.len(), "workshop lot size");
        for (row, front) in shop.front.chunks_exact(shop.columns).enumerate() {
            let start = origin + row * width;
            town.blocks[start..start + shop.columns].copy_from_slice(front);
        }
        for &(col, row) in court(shop) {
            town.blocks[usize::from(row) * width + usize::from(col)] = 0x01;
        }
        if matches!(shop.city, "MnDuluth" | "MnR01C00R00") {
            // Meet the brick street in Duluth and the original east lane at Nelson's.
            town.blocks[usize::from((y + 1) / 2) * width + usize::from(x / 2)] = 0x01;
        }
        let sidewalk = u16::try_from(town.events.warps.len() + 2)?;
        let city = town.attributes.map_constant.as_deref().context("workshop city")?;
        let mut events: Vec<Value> = town.map_event_section_commands.iter()
            .map(|row| json!({"command":row.command,"args":row.args}))
            .collect();
        let split = events.iter().position(|row| row["command"] == "def_coord_events")
            .context("workshop exterior warp section")?;
        events.splice(split..split, [
            warp(x, y, shop.constant, 3),
            warp(x, y + 1, city, sidewalk),
        ]);
        let (script, sprite, resident, facing) = plot.owner;
        let mut exhibits = plot.exhibits.to_vec();
        if let Some((column, label)) = workshops::display(shop.room) {
            exhibits.extend([(column, 1, label), (column + 1, 1, label)]);
        }
        self.install_street_home(
            &town,
            Home {
                name: shop.room.into(),
                constant: shop.constant,
                script,
                sprite,
                layout: Layout { template: TEMPLATE, blocks: shop.floor, resident, facing },
                guest: Some(plot.guest),
                exhibits: &exhibits,
            },
            sidewalk,
        )?;
        self.publish_street(town, events)
    }
}
