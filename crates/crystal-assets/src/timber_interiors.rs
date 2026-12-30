//! Room art shared by the Mothlight builder and the graphical clients.
//!
//! The split order is part of each installed home sheet's address space.
//! Append new splits at the end and keep the four original movement cells.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

mod duluth_rooms;
mod duluth_shops;
mod training_courts;
mod lower_geology;
mod northern_gyms;
mod department_venues;
mod fossil_lab_craft;
mod capitol_archives;
 pub use lower_geology::has_plan as has_lower_geology_plan;
mod field_rooms;
mod foundry_craft;
mod field_architecture;
mod cup_courts;
pub(crate) mod brainerd;
mod campus_library;
pub(crate) mod duluth;
pub(crate) mod manor;
mod mankato_campus_craft;
mod marais_field_craft;
pub(crate) mod ore_ship;
mod homes;
mod household_variety;
mod hq;
mod mill_rooms;
mod landmark_rooms;
mod minneapolis;
pub(crate) mod northern_towns;
mod river_archive;
pub(crate) mod district_landmarks;
mod projection;
mod dungeon_quality;
mod quality;
mod service;
mod saint_paul;
pub(crate) mod st_cloud;
mod stoneworks_craft;
mod union_hall_craft;
pub use homes::open_residential_aisles;
pub use hq::headquarters;
pub use landmark_rooms::has_landmark_plan;
pub use projection::{Cell, Glyph, Interior, resolve, resolve_before_household_variety};

type Palette = [[u8; 12]; 8];
type Detail = (usize, usize, String, [String; 4]);
type Placement = (usize, usize, String, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Collection {
    pub(crate) palettes: BTreeMap<String, Palette>,
    pub(crate) tiles: BTreeMap<String, Tile>,
    pub(crate) rooms: BTreeMap<String, Room>,
    #[serde(skip)]
    public: BTreeMap<String, PublicRoom>,
    #[serde(skip)]
    minneapolis: BTreeMap<String, minneapolis::Plan>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tile {
    inks: String,
    rows: [String; 16],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Room {
    pub(crate) source: String,
    pub(crate) palette: String,
    pub(crate) blocks: BTreeMap<String, [String; 4]>,
    #[serde(default)]
    pub(crate) details: Vec<Detail>,
    #[serde(skip)]
    original_splits: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Woodwork {
    #[serde(default)]
    palettes: BTreeMap<String, Palette>,
    #[serde(default)]
    finishes: BTreeMap<String, String>,
    tiles: BTreeMap<String, Tile>,
    rooms: BTreeMap<String, Vec<Placement>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublicRooms {
    #[serde(default)]
    palettes: BTreeMap<String, Palette>,
    tiles: BTreeMap<String, Tile>,
    rooms: BTreeMap<String, PublicRoom>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublicRoom {
    source: String,
    legacy: Option<String>,
    palette: String,
    details: Vec<Placement>,
    /// Reuse an original native drawing with its own exact authored palette.
    #[serde(default)]
    palette_details: Vec<(usize, usize, String, String, String)>,
    #[serde(default)]
    side_counter: bool,
    floor_palette: Option<String>,
    #[serde(default)]
    stock: Vec<Placement>,
}

impl Tile {
    #[cfg(any(test, feature = "pack-authoring"))]
    pub(crate) fn glyph(&self, x: usize, y: usize) -> Result<(u8, [u8; 16])> {
        let ink = self.inks.as_bytes()[y * 2 + x];
        ensure!((b'0'..=b'7').contains(&ink), "invalid interior palette");
        let mut bytes = [0; 16];
        for row in 0..8 {
            for col in 0..8 {
                let shade = self.rows[y * 8 + row].as_bytes()[x * 8 + col];
                ensure!((b'0'..=b'3').contains(&shade), "invalid interior shade");
                bytes[row * 2] |= ((shade - b'0') & 1) << (7 - col);
                bytes[row * 2 + 1] |= ((shade - b'0') >> 1) << (7 - col);
            }
        }
        Ok((ink - b'0', bytes))
    }
}

impl Room {
    pub(crate) fn sheet_id(&self, name: &str) -> String {
        let suffix = name.trim_start_matches("Mn").to_ascii_lowercase();
        format!("mn_home_{}_{suffix}_timber", self.source)
    }

    fn furnish(&mut self, placements: Vec<Placement>) -> Result<()> {
        let mut placed = BTreeSet::new();
        for (x, y, block, tile) in placements {
            ensure!(placed.insert((x, y)), "overlapping furnishings at {x},{y}");
            let base = self
                .blocks
                .get(&block)
                .context("invalid furniture address")?;
            let position = (x / 2, y / 2);
            let index = self.details.iter().position(|d| (d.0, d.1) == position);
            let index = index.unwrap_or_else(|| {
                self.details
                    .push((position.0, position.1, block.clone(), base.clone()));
                self.details.len() - 1
            });
            let detail = &mut self.details[index];
            ensure!(detail.2 == block, "moved furniture at {x},{y}");
            detail.3[(y % 2) * 2 + x % 2] = tile;
        }
        Ok(())
    }
}

impl Collection {
    fn add_art(
        &mut self,
        tiles: BTreeMap<String, Tile>,
        palettes: BTreeMap<String, Palette>,
    ) -> Result<()> {
        for (name, tile) in tiles {
            ensure!(
                self.tiles.insert(name.clone(), tile).is_none(),
                "duplicate tile {name}"
            );
        }
        for (name, palette) in palettes {
            ensure!(
                self.palettes.insert(name.clone(), palette).is_none(),
                "duplicate palette {name}"
            );
        }
        Ok(())
    }

    fn cabin(&mut self) -> Result<()> {
        const HOUSE: &str = "MnRyansHouse";
        let mut cabin: Self = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/ryans-cabin-timber-v01/cabin.json"
        ))?;
        let replacement = cabin.rooms.remove(HOUSE).context("missing cabin drawing")?;
        let old = self.rooms.get_mut(HOUSE).context("missing cabin plan")?;
        ensure!(
            cabin.rooms.is_empty()
                && old.source == replacement.source
                && old.blocks.keys().eq(replacement.blocks.keys())
                && old.details.len() == replacement.details.len()
                && old
                    .details
                    .iter()
                    .zip(&replacement.details)
                    .all(|(a, b)| (a.0, a.1, &a.2) == (b.0, b.1, &b.2)),
            "Ryan's cabin must retain its native block addresses"
        );
        ensure!(
            cabin.palettes.len() == 1
                && cabin.palettes.contains_key(&replacement.palette)
                && replacement
                    .blocks
                    .values()
                    .chain(replacement.details.iter().map(|d| &d.3))
                    .flatten()
                    .all(|name| cabin.tiles.contains_key(name)),
            "Ryan's cabin requires private drawings and a private palette"
        );
        *old = replacement;
        self.add_art(cabin.tiles, cabin.palettes)
    }

    fn load() -> Result<Self> {
        let mut art: Self = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/rooms-v01/homes.json"
        ))?;
        art.cabin()?;
        let urban: Collection = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/rooms-v01/urban.json"
        ))?;
        art.add_art(urban.tiles, urban.palettes)?;
        for room in art.rooms.values_mut() {
            room.original_splits = room.details.len();
        }
        let wood: Woodwork = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/rooms-v01/woodwork.json"
        ))?;
        art.add_art(wood.tiles, wood.palettes)?;
        for (name, palette) in wood.finishes {
            art.rooms
                .get_mut(&name)
                .context("unknown room finish")?
                .palette = palette;
        }
        for (name, placements) in wood.rooms {
            art.rooms
                .get_mut(&name)
                .context("unknown furniture room")?
                .furnish(placements)
                .with_context(|| format!("woodwork in {name}"))?;
        }
        for plan in [
            include_str!("../../../planning/minnesota/revisions/rooms-v01/public-woodwork.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/workshops.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/landmark-gallery.json"),
            include_str!("../../../planning/minnesota/revisions/link-club-v01/artwork.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/league-lobby.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/brainerd-station.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/brainerd-homes.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/northern-districts.json"),
            include_str!("../../../planning/minnesota/revisions/1227-logging-museum/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-falls-weather-room/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-falls-warming-house/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-falls-tackle/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-river-cabin/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-mille-observatory/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-brainerd-lockworks/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-ely-portage/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-moorhead-grain/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-marais-harbor-coop/art.json"),
            include_str!("../../../planning/minnesota/revisions/1229-millwright-hall/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/medical-device-district.json"),
            include_str!("../../../planning/minnesota/revisions/world-city-south/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-river-archive/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/landmark-districts.json"),
            include_str!("../../../planning/minnesota/towns/world-city-north/room-art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/hq.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/farmhouse.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/saint-paul-private.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/saint-paul-depot.json"),
            include_str!("../../../planning/minnesota/revisions/1227-depot-public-craft/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/saint-paul-shops.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/capital-rooms.json"),
            include_str!("../../../planning/minnesota/revisions/1227-capitol-records/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/duluth-rooms.json"),
            include_str!("../../../planning/minnesota/revisions/1227-duluth-architecture/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-duluth-shops/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-training-courts/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-lower-geology/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-northern-gyms/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-department-venues/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-fossil-lab-craft/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-capitol-archives/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/duluth.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/ore-ship.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/manor.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/mill-rooms.json"),
            include_str!("../../../planning/minnesota/revisions/1227-foundry-museum/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-landmarks/room-art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-interior-quality/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-grandstand-stadium/art.json"),
            include_str!("../../../planning/minnesota/revisions/1228-fair-barn-dairy/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-campus-library/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-mankato-campus-craft/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-union-hall-craft/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/field-rooms.json"),
            include_str!("../../../planning/minnesota/revisions/1227-field-architecture/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-cup-courts/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-service-interiors/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-stoneworks-craft/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-marais-field-craft/art.json"),
            include_str!("../../../planning/minnesota/gyms/grand-arenas-v01/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-dungeon-quality/art.json"),
            include_str!("../../../planning/minnesota/revisions/1227-homes-quality/art.json"),
            include_str!("../../../planning/minnesota/revisions/rooms-v01/st-cloud.json"),
            include_str!("../../../planning/minnesota/revisions/1227-household-variety/art.json"),
            include_str!("../../../planning/minnesota/revisions/winona-v01/woodwork.json"),
        ] {
            let public: PublicRooms = serde_json::from_str(plan)?;
            art.add_art(public.tiles, public.palettes)?;
            for (name, room) in public.rooms {
                ensure!(
                    !art.rooms.contains_key(&name) && !art.public.contains_key(&name),
                    "duplicate room {name}"
                );
                art.public.insert(name, room);
            }
        }
        for (name, tile) in &art.tiles {
            ensure!(
                tile.inks.len() == 4
                    && tile.inks.bytes().all(|i| matches!(i, b'0'..=b'7'))
                    && tile
                        .rows
                        .iter()
                        .all(|r| r.len() == 16 && r.bytes().all(|i| matches!(i, b'0'..=b'3'))),
                "invalid tile {name}"
            );
        }
        ensure!(
            art.palettes.values().flatten().flatten().all(|&v| v < 32),
            "invalid RGB555 color"
        );
        art.minneapolis = minneapolis::load(&art)?;
        Ok(art)
    }
}

/// Initialize the shared room catalog ahead of a doorway transition.
/// Any load failure remains cached and is reported by [`resolve`].
pub fn preload_drawings() {
    let _ = drawings();
}

pub(crate) fn drawings() -> Result<&'static Collection> {
    static ART: LazyLock<Result<Collection>> = LazyLock::new(Collection::load);
    ART.as_ref().map_err(|error| anyhow::anyhow!("{error:#}"))
}

