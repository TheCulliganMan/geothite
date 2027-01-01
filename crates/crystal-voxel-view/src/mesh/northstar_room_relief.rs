//! Collision-footprint relief for the present Minnesota interior floor plans.
//! A whole native 16px quarter must match the committed room/bank/block/phase.
//! Dynamic shutters, bridges, exits and unknown editions retain their native mesh.
use super::modeled_interiors::architecture_box;
use super::{GridGeometry, TerrainMeshData, append_quad, append_solid_quad, append_top};
use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};
use serde::Deserialize;
use std::sync::OnceLock;
#[path = "northstar_room_relief/pine_camp.rs"]
mod pine_camp;
#[path = "northstar_room_relief/arena.rs"]
mod arena;
#[path = "northstar_room_relief/installation.rs"]
mod installation;
#[path = "northstar_room_relief/grandstand_seating.rs"]
mod grandstand_seating;
#[path = "northstar_room_relief/fair_exhibits.rs"]
mod fair_exhibits;
#[path = "northstar_room_relief/champion_floor.rs"]
mod champion_floor;
#[path = "northstar_room_relief/boundary_plant.rs"]
mod boundary_plant;
#[path = "northstar_room_relief/medical_rooms.rs"]
mod medical_rooms;
#[path = "northstar_room_relief/city_fixtures.rs"]
mod city_fixtures;
#[path = "northstar_room_relief/granite_works.rs"]
mod granite_works;
#[path = "northstar_room_relief/stoneworks.rs"]
mod stoneworks;
#[path = "northstar_room_relief/seed_house.rs"]
mod seed_house;
#[path = "northstar_room_relief/flow_exchange.rs"]
mod flow_exchange;
#[path = "northstar_room_relief/river_archive.rs"]
mod river_archive;
#[path = "northstar_room_relief/shorecraft.rs"]
mod shorecraft;
#[path = "northstar_room_relief/dispatch_office.rs"]
mod dispatch_office;
#[path = "northstar_room_relief/studio_fixtures.rs"]
mod studio_fixtures;
#[path = "northstar_room_relief/broadcast_line.rs"]
mod broadcast_line;
#[path = "northstar_room_relief/transmitter_fixtures.rs"]
mod transmitter_fixtures;
#[path = "northstar_room_relief/community_library.rs"]
mod community_library;
#[path = "northstar_room_relief/grain_exchange.rs"]
mod grain_exchange;
#[path = "northstar_room_relief/campus_library.rs"]
mod campus_library;
#[path = "northstar_room_relief/capitol_hall.rs"]
mod capitol_hall;
#[path = "northstar_room_relief/union_halls.rs"]
mod union_halls;
#[path = "northstar_room_relief/mankato_campus.rs"]
mod mankato_campus;
#[path = "northstar_room_relief/print_shop.rs"]
mod print_shop;
#[path = "northstar_room_relief/courier_desk.rs"]
mod courier_desk;
#[path = "northstar_room_relief/arrival_info.rs"]
mod arrival_info;
#[path = "northstar_room_relief/duluth_cargo.rs"]
mod duluth_cargo;
#[path = "northstar_room_relief/battle_club.rs"]
mod battle_club;
#[path = "northstar_room_relief/community_kitchen.rs"]
mod community_kitchen;
#[path = "northstar_room_relief/marais_field.rs"]
mod marais_field;
#[path = "northstar_room_relief/brainerd_ranger.rs"]
mod brainerd_ranger;
#[path = "northstar_room_relief/boundary_visitor.rs"]
mod boundary_visitor;
#[path = "northstar_room_relief/boundary_shelter.rs"]
mod boundary_shelter;
#[path = "northstar_room_relief/rapids_survey.rs"]
mod rapids_survey;
#[path = "northstar_room_relief/prairie_lab.rs"]
mod prairie_lab;
#[path = "northstar_room_relief/boatbuilder.rs"]
mod boatbuilder;
#[path = "northstar_room_relief/arts_studio.rs"]
mod arts_studio;
#[path = "northstar_room_relief/music_room.rs"]
mod music_room;
#[path = "northstar_room_relief/boat_coop.rs"]
mod boat_coop;
#[path = "northstar_room_relief/harbor_house.rs"]
mod harbor_house;
#[path = "northstar_room_relief/weather_study.rs"]
mod weather_study;
#[path = "northstar_room_relief/history_house.rs"]
mod history_house;
#[path = "northstar_room_relief/net_house.rs"]
mod net_house;
#[path = "northstar_room_relief/workshops.rs"]
mod workshops;
#[path = "northstar_room_relief/quilt_house.rs"]
mod quilt_house;
#[path = "northstar_room_relief/camera_house.rs"]
mod camera_house;
mod rochester;
mod household;
pub(super) use household::append as home_textiles;
mod shore_bakery;
pub(super) use shore_bakery::walls::append as append_bakery_walls;
#[path = "northstar_room_relief/sailor_club.rs"]
mod sailor_club;
#[path = "northstar_room_relief/signal_charts.rs"]
mod signal_charts;
#[path = "northstar_room_relief/boat_club.rs"]
mod boat_club;
#[path = "northstar_room_relief/regatta.rs"]
mod regatta;
#[path = "northstar_room_relief/reading_hall.rs"]
mod reading_hall;
#[path = "northstar_room_relief/rare_books.rs"]
mod rare_books;
mod stacks;
#[path = "northstar_room_relief/ore_warehouse.rs"]
mod ore_warehouse;
#[path = "northstar_room_relief/summit_exhibition.rs"]
mod summit_exhibition;
#[path = "northstar_room_relief/pattern_studio.rs"]
mod pattern_studio;
#[path = "northstar_room_relief/community_hall.rs"]
mod community_hall;
#[path = "northstar_room_relief/mankato_bakery.rs"]
mod mankato_bakery;
mod bakehouse;
mod printworks;
pub(super) mod trade_walls;
#[path = "northstar_room_relief/tool_workshop.rs"]
mod tool_workshop;
#[path = "northstar_room_relief/field_club.rs"]
mod field_club;
#[path = "northstar_room_relief/westside_community.rs"]
mod westside_community;
#[path = "northstar_room_relief/river_inn.rs"]
mod river_inn;
#[path = "northstar_room_relief/maritime_coop.rs"]
mod maritime_coop;
#[path = "northstar_room_relief/maritime_repair.rs"]
mod maritime_repair;
#[path = "northstar_room_relief/mankato_press.rs"]
mod mankato_press;
#[path = "northstar_room_relief/lookout_lodge.rs"]
mod lookout_lodge;
#[path = "northstar_room_relief/duluth_kitchen.rs"]
mod duluth_kitchen;
#[path = "northstar_room_relief/hillside_hostel.rs"]
mod hillside_hostel;
#[path = "northstar_room_relief/hostel_rest.rs"]
mod hostel_rest;
#[path = "northstar_room_relief/east_workshop.rs"]
mod east_workshop;
#[path = "northstar_room_relief/south_landing.rs"]
mod south_landing;
#[path = "northstar_room_relief/stpaul_freight.rs"]
mod stpaul_freight;
#[path = "northstar_room_relief/bookbinder.rs"]
mod bookbinder;
#[path = "northstar_room_relief/hill_garden.rs"]
mod hill_garden;
#[path = "northstar_room_relief/duluth_pottery.rs"]
mod duluth_pottery;
#[path = "northstar_room_relief/gate_exhibits.rs"]
mod gate_exhibits;
#[path = "northstar_room_relief/clinic.rs"]
mod clinic;
pub(crate) use clinic::recovery_cabinet;
#[path = "northstar_room_relief/depot.rs"]
mod depot;
#[path = "northstar_room_relief/floor_material.rs"]
mod floor_material;
#[path = "northstar_room_relief/marked_decks.rs"]
mod marked_decks;
#[path = "northstar_room_relief/hatchery.rs"]
pub(in crate::mesh) mod hatchery;
#[path = "northstar_room_relief/home.rs"]
mod home;
#[path = "northstar_room_relief/ice.rs"]
mod ice;
#[path = "northstar_room_relief/ice_operations.rs"]
mod ice_operations;
#[path = "northstar_room_relief/jo_home.rs"]
mod jo_home;
#[path = "northstar_room_relief/link.rs"]
mod link;
#[path = "northstar_room_relief/luminaires.rs"]
pub(crate) mod luminaires;
#[path = "northstar_room_relief/manor.rs"]
mod manor;
mod manor_steamers;
#[path = "northstar_room_relief/north_bell.rs"]
mod north_bell;
#[path = "northstar_room_relief/north_bell_deck.rs"]
mod north_bell_deck;
pub(super) use north_bell_deck::append_if_owned as append_north_bell_deck_shell;
pub(super) use north_bell::append_deck_floor_cell;
#[path = "northstar_room_relief/presentation.rs"]
mod presentation;
#[path = "northstar_room_relief/signature.rs"]
mod signature;
#[path = "northstar_room_relief/lighthouse.rs"]
mod lighthouse;
pub(crate) use lighthouse::beacon;
#[path = "northstar_room_relief/duluth_shops.rs"]
mod duluth_shops;
#[path = "northstar_room_relief/training_courts.rs"]
mod training_courts;
#[path = "northstar_room_relief/department.rs"]
mod department;
#[path = "northstar_room_relief/capitol_archives.rs"]
mod capitol_archives;
#[path = "northstar_room_relief/foundry_museum.rs"]
mod foundry_museum;
#[path = "northstar_room_relief/civic_museum.rs"]
mod civic_museum;
#[path = "northstar_room_relief/fossil_lab.rs"]
mod fossil_lab;
mod research;
mod league_lobby;
pub(crate) mod league_pool;
mod soudan;
pub(crate) use presentation::backdrop_color;

#[derive(Deserialize)]
struct Plan {
    map: String,
    bank: String,
    width: usize,
    height: usize,
    style: String,
    rows: Vec<String>,
}
fn plans() -> &'static [Plan] {
    static PLANS: OnceLock<Vec<Plan>> = OnceLock::new();
    PLANS.get_or_init(|| {
        let mut all: Vec<Plan> = serde_json::from_str(include_str!("northstar_room_relief/plans.json"))
            .expect("reviewed native room relief plans");
        all.push(serde_json::from_str(include_str!("northstar_room_relief/league_lobby.json"))
            .expect("Ely reception hall service bays"));
        pine_camp::extend(&mut all);
        workshops::extend(&mut all);
        all.retain(|p|p.map!="MnMankatoSeedHouse");
        all.push(serde_json::from_str(include_str!("northstar_room_relief/detroit_gate.json"))
            .expect("Detroit Lakes paired gate booths"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/stoneworks.json"))
            .expect("St Cloud Stone Works engraving floor"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/leech_care.json"))
            .expect("compact Leech Lake care cabin"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/seed_house.json")).expect("actual eight-by-eight Mankato seed house source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/jo_home.json"))
            .expect("source-authenticated dispatcher residence"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("northstar_room_relief/north_bell.json")).expect("source-authenticated North Bell ship"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/grandstand.json"))
            .expect("source-authenticated Fair stadium"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("../../../../planning/minnesota/revisions/1228-duluth-shops/relief.json")).expect("exact five Duluth shop plans"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("../../../../planning/minnesota/revisions/1228-training-courts/relief.json")).expect("exact training court plans"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("northstar_room_relief/fair_exhibits.json")).expect("source-authenticated Fair exhibit wings"));
        let department:Vec<Plan>=serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-department-venues/relief.json")).expect("exact department floor source");
        all.retain(|p|!department.iter().any(|d|d.map==p.map));
        all.extend(department);
        all.push(serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-civic-museum-architecture/relief.json")).expect("exact expanded Civic museum source"));
        all.push(serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-fossil-lab-craft/relief.json")).expect("exact fossil lab source"));
        all.push(serde_json::from_str(include_str!("../../../../planning/minnesota/revisions/1228-foundry-architecture/relief.json")).expect("exact expanded Foundry museum source"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("../../../../planning/minnesota/revisions/1228-capitol-archives/relief.json")).expect("exact Capitol records source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/community_library.json")).expect("exact expanded Community Library source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/grain_exchange.json")).expect("exact expanded Grain Exchange source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/campus_library.json")).expect("exact expanded Campus Library source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/capitol_hall.json")).expect("exact expanded Capitol Hall source"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("northstar_room_relief/union_halls.json")).expect("exact expanded Duluth Union Hall source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/mankato_campus.json")).expect("exact expanded Mankato geology classroom source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/print_shop.json")).expect("exact expanded print shop source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/courier_desk.json")).expect("exact expanded courier desk source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/arrival_info.json")).expect("exact expanded arrival info source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/duluth_cargo.json")).expect("exact expanded Duluth cargo source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/battle_club.json")).expect("exact Minneapolis Battle Club source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/community_kitchen.json")).expect("exact Minneapolis Community Kitchen source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/marais_field.json")).expect("exact Grand Marais field craft source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/brainerd_ranger.json")).expect("exact Brainerd Ranger Station source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/boundary_visitor.json")).expect("exact Boundary Visitor Hall source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/boundary_shelter.json")).expect("exact Boundary Survey Shelter source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/rapids_survey.json")).expect("exact Grand Rapids Survey Depot source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/prairie_lab.json")).expect("exact Mankato Prairie Lab source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/boatbuilder.json")).expect("exact Duluth Boat Builder source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/arts_studio.json")).expect("exact Minneapolis Arts Studio source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/music_room.json")).expect("exact Minneapolis Music Room source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/boat_coop.json")).expect("exact St Paul Boat Coop source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/harbor_house.json")).expect("exact Duluth Harbor House source"));
        all.extend(serde_json::from_str::<Vec<Plan>>(include_str!("northstar_room_relief/weather_study.json")).expect("exact two Duluth Weather Study floors"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/history_house.json")).expect("exact Duluth History House source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/net_house.json")).expect("exact Winona Net House source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/quilt_house.json")).expect("exact Winona Quilt House source"));
        rochester::extend(&mut all);
        all.push(shore_bakery::plan());
        all.push(serde_json::from_str(include_str!("northstar_room_relief/sailor_club.json")).expect("exact Duluth Sailor Club source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/signal_charts.json")).expect("exact Duluth Sailor Club signal charts source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/boat_club.json")).expect("exact Duluth Boat Club source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/regatta.json")).expect("exact Duluth Boat Club regatta source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/reading_hall.json")).expect("exact Duluth Reading Hall source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/rare_books.json")).expect("exact Duluth Reading Hall rare books source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/ore_warehouse.json")).expect("exact Duluth Ore Warehouse source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/summit_exhibition.json")).expect("exact Summit Exhibition Club source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/pattern_studio.json")).expect("exact Minneapolis Pattern Studio source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/community_hall.json")).expect("exact St Paul Community Hall source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/mankato_bakery.json")).expect("exact Mankato Bakery source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/tool_workshop.json")).expect("exact Minneapolis Tool Workshop source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/field_club.json")).expect("exact Minneapolis Field Club source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/westside_community.json")).expect("exact St Paul Westside community source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/river_inn.json")).expect("exact Minneapolis River Inn source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/maritime_coop.json")).expect("exact Duluth Maritime Coop source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/maritime_repair.json")).expect("exact Duluth Maritime repair source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/mankato_press.json")).expect("exact Mankato Press source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/lookout_lodge.json")).expect("exact Duluth Lookout Lodge source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/duluth_kitchen.json")).expect("exact Duluth Community Kitchen source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/hillside_hostel.json")).expect("exact Duluth Hillside Hostel source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/hostel_rest.json")).expect("exact Duluth Hillside Hostel rest wing source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/east_workshop.json")).expect("exact St Paul East Workshop source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/south_landing.json")).expect("exact St Paul South Landing Inn source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/stpaul_freight.json")).expect("exact St Paul Freight Office source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/bookbinder.json")).expect("exact Minneapolis Bookbinder source"));
        all.push(serde_json::from_str(include_str!("northstar_room_relief/duluth_pottery.json")).expect("exact Duluth Pottery House source"));
        all.push(soudan::plan());
        all
    })
}
/// These source-complete projected rooms have explicit native relief. Their
/// original painted Classic room cells are the 3D surface texture as well.
pub(crate) fn contains(map: &str) -> bool {
    plans().iter().any(|p| p.map == map)
}

// Some public interiors have a full unused border outside their built
// wall. Follow the continuous pair of side returns, never an isolated
// interior partition. Only an already resolved plan can own the outline.
pub(super) fn inset_walls(map: &str, width: usize, height: usize) -> bool {
    let Some(p) = plans().iter().find(|p| p.map == map && (p.width, p.height) == (width, height))
    else {
        return false;
    };
    if matches!((p.map.as_str(), width, height),
        ("MnStPaulCapitolLibrary", 16, 12) | ("MnDuluthReadingHall2F", 16, 20))
    {
        return true;
    }
    width >= 6 && height >= 6
        && (1..height - 1).all(|z| {
            p.role(0, z) == b'.' && p.role(width - 1, z) == b'.'
                && p.role(1, z) == b'W' && p.role(width - 2, z) == b'W'
        })
        && (1..width - 1).all(|x| p.role(x, 1) == b'W')
}

pub(crate) fn local_fixture(
    map: &str,
    bank: &str,
    [width, height]: [usize; 2],
    [x, z]: [i32; 2],
    block: u16,
) -> bool {
    // A repainted split metatile can already point at a donor block when
    // the timber room is projected. Recover the installed source before
    // collecting four glyphs into a fitted floor panel or workstation.
    if (map == "MnDuluthHillsideHostel1F" || trade_walls::fitted(map)) && x >= 0 && z >= 0 {
        return plans().iter().any(|p| {
            p.map == map && p.bank == bank && p.width == 2 * width && p.height == 2 * height
                && p.cell(x as usize / 2, z as usize / 2).is_some_and(|(id, _)| id == block)
        });
    }
    if !matches!(bank, "gate" | "mn_shore_bakery")
        && !bank.starts_with("mn_shop_")
        && !pine_camp::owns(map)
        && !matches!(
            map,
            "MnGrandMaraisFieldStation" | "MnBrainerdRangerStation"
                | "MnMinneapolisCommunityLibrary" | "MnDuluthReadingHall1F"
                | "MnDuluthReadingHall2F" | "MnStCloudCampusLibrary" | "MnStPaulCapitolLibrary"
                | "MnMinneapolisArrivalInfo" | "MnDuluthCargoOffice"
                | "MnStPaulFreightOffice" | "MnRochesterFossilLab" | "MnMankatoPrairieLab"
                | "MnSoudanDryHouse" | "MnLeagueLobby"
        )
    {
        return false;
    }
    let (Ok(x), Ok(z)) = (usize::try_from(x), usize::try_from(z)) else { return false };
    plans().iter().any(|p| {
        p.map == map && p.bank == bank && p.width == 2 * width && p.height == 2 * height
            && (bank != "gate" || gate_exhibits::is_checkpoint(p))
            && p.cell(x / 2, z / 2).is_some_and(|(id, role)| {
                // The paired gate desks and their woven runner span partial
                // blocks. Keep their floor under the same phase checks.
                id == block && (bank == "gate" || matches!(role, b'W' | b'C' | b'D' | b'S')
                    || (bank == "mn_capitol_library" && matches!(role, b'V' | b'R'))
                    || (bank == "mn_shore_bakery" && role == b'f'))
            })
    })
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Plot {
    column: usize,
    row: usize,
    x: usize,
    z: usize,
    role: u8,
    plan: usize,
}
impl Plot {
    fn indices(self, w: usize) -> [usize; 4] {
        let i = self.row * w + self.column;
        [i, i + 1, i + w, i + w + 1]
    }
}
impl Plan {
    fn cell(&self, x: usize, z: usize) -> Option<(u16, u8)> {
        let b = self
            .rows
            .get(z)?
            .as_bytes()
            .get(x.checked_mul(3)?..x.checked_mul(3)? + 3)?;
        let digit = |a: u8| match a {
            b'0'..=b'9' => Some(u16::from(a - b'0')),
            b'a'..=b'f' => Some(u16::from(a - b'a' + 10)),
            _ => None,
        };
        let role = if self.style == "trade" && b[2] == b'.' {
            trade_walls::edge(&self.map, x, z)
        } else if self.style == "clinic-modern" {
            clinic::role(x, z, b[2])
        } else if self.map == "MnMinneapolisCommunityLibrary" && b[2] == b'.' && &b[..2] == b"09" {
            community_library::additional_role(x, z)
        } else {
            b[2]
        };
        Some((digit(b[0])? * 16 + digit(b[1])?, role))
    }
    fn role(&self, x: usize, z: usize) -> u8 {
        self.cell(x, z).map_or(b'.', |c| c.1)
    }
}

/// League courts supply their own blocked perimeter. Keep the fallback
/// when any visible wall square belongs to another drawing.
/// If any complete visible W plot has changed ownership or source, retain
/// the existing inferred-shell fallback for that edition.
pub(super) fn league_shell_complete(
    frame:&VisualWorldFrame,cells:&[&VisualTile],g:&GridGeometry,mesh:&TerrainMeshData
)->bool {
    let map = frame.map_id.as_ref();
    if !matches!(map, "MnLeagueChampion" | "MnLeagueRoom1" | "MnLeagueRoom2"
        | "MnLeagueRoom3" | "MnLeagueRoom4") {
        return false;
    }
    let Some(p) = plans().iter().find(|p| p.map == map) else { return false };
    if frame.source_map_size_core_tiles.map(|s| s.to_array()) != Some([p.width as u32, p.height as u32])
        || cells.len() != g.width * g.height || mesh.authored_cells.len() != cells.len() {
        return false;
    }
    let mut count=0;
    for z in 0..p.height {
        for x in 0..p.width {
            let Some((block, b'W')) = p.cell(x, z) else { continue };
            let (c,r)=(x as i32*2-frame.grid_origin.x,z as i32*2-frame.grid_origin.y);
            if c<0||r<0||c+1>=g.width as i32||r+1>=g.height as i32 {continue;}
            for dy in 0..2usize {
                for dx in 0..2usize {
                    let i=(r as usize+dy)*g.width+c as usize+dx;
                    let s=&cells[i].source;
                    if s.tileset_id.as_ref()!=p.bank||s.metatile_id!=block||
                        usize::from(s.subtile_column)!=2*(x%2)+dx||
                        usize::from(s.subtile_row)!=2*(z%2)+dy||
                        mesh.authored_cells[i]!=Some("northstar/room-relief"){return false;}
                }
            }
            count+=1;
        }
    }
    count>0
}

pub(super) fn resolve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Plot> {
    let Some((plan_id, p)) = plans()
        .iter()
        .enumerate()
        .find(|(_, p)| p.map == frame.map_id.as_ref())
    else {
        return Vec::new();
    };
    if !frame
        .source_map_size_core_tiles
        .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
        || cells.len() != grid.width * grid.height
        || reserved.len() != cells.len()
    {
        return Vec::new();
    }
    let mut result = Vec::new();
    for z in 0..p.height {
        for x in 0..p.width {
            let Some((block, role)) = p.cell(x, z) else {
                continue;
            };
            if role == b'.' || (role==b'F' && p.style=="training-court") {
                continue;
            }
            let (Ok(column), Ok(row)) = (
                usize::try_from(x as i32 * 2 - frame.grid_origin.x),
                usize::try_from(z as i32 * 2 - frame.grid_origin.y),
            ) else {
                continue;
            };
            if column + 1 >= grid.width || row + 1 >= grid.height {
                continue;
            }
            let pp = Plot {
                column,
                row,
                x,
                z,
                role,
                plan: plan_id,
            };
            // The original source bank, block and all four phase indices must still be live.
            // Do not re-interpret a block whose state changed, even if it looks similar.
            if !pp
                .indices(grid.width)
                .into_iter()
                .enumerate()
                .all(|(i, k)| {
                    let s = &cells[k].source;
                    !reserved[k]
                        && ((s.tileset_id.as_ref() == p.bank && s.metatile_id == block)
                            || (role == b'Q' && s.metatile_id == block
                                && league_pool::live(&p.map, cells[k]))
                            || clinic::projected_source(p, x, z, block, role, s))
                        && usize::from(s.subtile_column) == 2 * (x % 2) + i % 2
                        && usize::from(s.subtile_row) == 2 * (z % 2) + i / 2
                })
            {
                continue;
            }
            // Never own the real boundary warp, including old save recovery exits.
            if frame
                .boundary_warps
                .iter()
                .any(|v| v.x == x as i32 && v.y == z as i32)
            {
                continue;
            }
            for k in pp.indices(grid.width) {
                reserved[k] = true;
            }
            result.push(pp);
        }
    }
    pine_camp::prune_partial(p, grid, &mut result, reserved);
    jo_home::prune_partial(p, grid, &mut result, reserved);
    clinic::prune_partial(p, grid, &mut result, reserved);
    gate_exhibits::prune_partial(p, grid, &mut result, reserved);
    north_bell::prune_partial(p, grid, &mut result, reserved);
    ice_operations::prune_partial(p, grid, &mut result, reserved);
    result
}

type Paint = [f32; 3];
#[derive(Clone, Copy)]
struct Finish {
    body: Paint,
    cap: Paint,
    edge: Paint,
    glow: Paint,
    dark: Paint,
}
fn finish(style: &str) -> Finish {
    let (body, cap, edge, glow, dark) = match style {
        "fairBarnWing" => ([0.46,0.25,0.13],[0.68,0.42,0.22],[0.75,0.49,0.19],[0.91,0.67,0.35],[0.16,0.079,0.04]),
        "fairDairyWing" => ([0.39,0.51,0.49],[0.68,0.75,0.67],[0.11,0.37,0.39],[0.91,0.82,0.48],[0.09,0.18,0.20]),
        "fairStadium" => (
            [0.24, 0.29, 0.30],
            [0.40, 0.43, 0.43],
            [0.73, 0.56, 0.27],
            [0.88, 0.68, 0.39],
            [0.10, 0.12, 0.15],
        ),
        "manor" => (
            [0.23, 0.105, 0.071],
            [0.37, 0.19, 0.12],
            [0.66, 0.42, 0.19],
            [0.83, 0.55, 0.28],
            [0.055, 0.036, 0.042],
        ),
        "marais" => (
            [0.32, 0.47, 0.49],
            [0.58, 0.69, 0.65],
            [0.18, 0.34, 0.39],
            [0.86, 0.75, 0.35],
            [0.05, 0.15, 0.20],
        ),
        "splitrock" => (
            [0.43, 0.32, 0.17],
            [0.61, 0.46, 0.28],
            [0.79, 0.51, 0.17],
            [0.90, 0.74, 0.40],
            [0.12, 0.08, 0.055],
        ),
        "medical" => (
            [0.37, 0.53, 0.56],
            [0.69, 0.80, 0.78],
            [0.15, 0.41, 0.49],
            [0.15, 0.86, 0.78],
            [0.06, 0.17, 0.22],
        ),
        "fern" => (
            [0.17, 0.30, 0.14],
            [0.31, 0.46, 0.22],
            [0.73, 0.56, 0.21],
            [0.65, 0.78, 0.42],
            [0.071, 0.14, 0.078],
        ),
        "flint" => (
            [0.31, 0.20, 0.14],
            [0.44, 0.30, 0.21],
            [0.77, 0.42, 0.16],
            [0.99, 0.43, 0.09],
            [0.11, 0.07, 0.06],
        ),
        "veil" => (
            [0.22, 0.23, 0.39],
            [0.38, 0.40, 0.58],
            [0.55, 0.47, 0.78],
            [0.64, 0.71, 0.96],
            [0.082, 0.083, 0.16],
        ),
        "halden" => (
            [0.16, 0.38, 0.44],
            [0.32, 0.56, 0.57],
            [0.70, 0.54, 0.27],
            [0.39, 0.79, 0.84],
            [0.047, 0.15, 0.23],
        ),
        "champion" => (
            [0.28, 0.22, 0.31],
            [0.45, 0.35, 0.45],
            [0.81, 0.64, 0.27],
            [0.92, 0.81, 0.58],
            [0.094, 0.065, 0.13],
        ),
        "landing" | "reservoir" | "crossing" => (
            [0.26, 0.27, 0.23],
            [0.43, 0.43, 0.33],
            [0.70, 0.39, 0.13],
            [0.20, 0.67, 0.72],
            [0.055, 0.10, 0.13],
        ),
        "relay" | "cargo" | "records" | "maintenance" | "transfer" | "studio" | "transmitter"
        | "sorting" | "exchange" | "vault" | "yard" | "rings" | "uplink" => (
            [0.18, 0.28, 0.34],
            [0.29, 0.41, 0.48],
            [0.59, 0.47, 0.25],
            [0.19, 0.76, 0.80],
            [0.047, 0.10, 0.15],
        ),
        _ => (
            [0.31, 0.18, 0.10],
            [0.48, 0.30, 0.16],
            [0.72, 0.47, 0.21],
            [0.83, 0.67, 0.40],
            [0.10, 0.08, 0.055],
        ),
    };
    Finish {
        body,
        cap,
        edge,
        glow,
        dark,
    }
}
// All local relief is built inside its source quarter. Use real source
// textures on faces that carry signage/dials; not randomized decoration.
struct Kit<'a> {
    mesh: &'a mut TerrainMeshData,
    grid: &'a GridGeometry,
    plot: Plot,
    p: Finish,
    origin: [f32; 2],
    scale: [f32; 3],
}
impl Kit<'_> {
    fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [
            self.origin[0] + x * self.scale[0],
            y * self.scale[1],
            self.origin[1] + z * self.scale[2],
        ]
    }
    fn block(&mut self, b: [f32; 6], c: Paint) {
        let a = self.point([b[0], b[2], b[4]]);
        let d = self.point([b[1], b[3], b[5]]);
        architecture_box(
            &mut self.mesh.solid,
            [a[0], d[0], a[1], d[1], a[2], d[2]],
            c,
        );
    }
    fn face(&mut self, vertices: [[f32; 3]; 4], color: Paint) {
        let v = vertices.map(|p| self.point(p));
        let a = Vec3::from_array(v[1]) - Vec3::from_array(v[0]);
        let b = Vec3::from_array(v[2]) - Vec3::from_array(v[0]);
        let Some(n) = a.cross(b).try_normalize() else {
            return;
        };
        append_solid_quad(
            &mut self.mesh.solid,
            v,
            n.to_array(),
            [color[0], color[1], color[2], 1.],
        );
    }
    fn uv(&self) -> (f32, f32, f32, f32) {
        let (u0, _, v0, _) = self.grid.uv(self.plot.column, self.plot.row);
        let (_, u1, _, v1) = self.grid.uv(self.plot.column + 1, self.plot.row + 1);
        (u0, u1, v0, v1)
    }
    fn top(&mut self, h: f32) {
        let b = [
            self.origin[0],
            self.origin[0] + 16. * self.scale[0],
            self.origin[1],
            self.origin[1] + 16. * self.scale[2],
        ];
        let uv = self.uv();
        append_top(&mut self.mesh.textured, b, h * self.scale[1], uv);
    }
    fn front(&mut self, b: [f32; 5]) {
        let [a, d, bottom, top, z] = b;
        let (u0, u1, v0, v1) = self.uv();
        let v = [[a, bottom, z], [d, bottom, z], [d, top, z], [a, top, z]].map(|p| self.point(p));
        append_quad(
            &mut self.mesh.textured,
            v,
            [0., 0., 1.],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [1.; 4],
        );
    }
    fn ring(&mut self, c: [f32; 2], profile: &[(f32, f32, Paint)]) {
        for pair in profile.windows(2) {
            let (r, h, col) = pair[0];
            let (s, k, _) = pair[1];
            for i in 0..8 {
                let angle = std::f32::consts::TAU * i as f32 / 8.;
                let next = angle + std::f32::consts::TAU / 8.;
                let q = |a: f32, r: f32, h: f32| [c[0] + r * a.cos(), h, c[1] + r * a.sin()];
                self.face(
                    [
                        q(angle, r, h),
                        q(angle, s, k),
                        if s == 0. {
                            q(next, r, h)
                        } else {
                            q(next, s, k)
                        },
                        q(next, r, h),
                    ],
                    col,
                )
            }
        }
    }
    fn wall(&mut self, h: f32) {
        let f = self.p;
        // Partition the cap, body and plinth; never stack coincident top
        // triangles. The native GPU showed a checker of alternating materials.
        self.block([0., 16., 1.15, h - 1.25, 0., 16.], f.body);
        self.block([0., 16., 0., 1.15, 0., 16.], f.dark);
        self.block([0., 16., h - 1.25, h, 0., 16.], f.cap);
        self.front([0.1, 15.9, 1.3, h - 1.3, 16.001]);
    }
    fn furniture(&mut self, role: u8) {
        if league_lobby::fixture(self) || (role == b'S' && research::fixture(self)) {
            return;
        }
        if matches!(plans()[self.plot.plan].style.as_str(), "workshop" | "rochester-home" | "shore-bakery") {
            // Fittings span several source quarters and are placed as a unit below.
            return;
        }
        if stoneworks::floor(self) {
            return;
        }
        if fair_exhibits::fixture(self, role) { return; }
        if grandstand_seating::fixture(self, role) { return; }
        if plans()[self.plot.plan].style == "fairStadium" {
            match role {
                b'q' => {
                    // Flush stage and aisle surfaces preserve native standing height.
                    self.top(0.018);
                    return;
                }
                b'B' => {
                    // Individual north-facing seats on concrete plinths. The rear
                    // backrest is south of the pan, not towards the stage.
                    let red = [0.46, 0.085, 0.11];
                    let deep = [0.21, 0.032, 0.055];
                    self.block([0.1, 15.9, 0., 1.2, 0.2, 15.8], self.p.cap);
                    for x in [1.0, 13.1] {
                        self.block([x, x + 1.9, 1.2, 4.6, 3., 13.7], self.p.dark);
                        self.block([x, x + 1.9, 4.6, 6.0, 2., 13.9], self.p.edge);
                    }
                    self.block([2.1, 13.9, 3.3, 5.2, 2.1, 12.9], red);
                    self.block([1.9, 14.1, 4.9, 11.7, 12.4, 14.8], deep);
                    self.block([2.8, 13.2, 5.4, 11.1, 11.9, 12.45], red);
                    return;
                }
                b'S' => {
                    // Full stage speaker stacks, cabinet feet, stacked driver
                    // relief and grille lip. Only own blocked side-stage squares.
                    self.block([1., 15., 0., 1.2, 1., 15.], self.p.dark);
                    self.block([1.5, 14.5, 1.2, 17.2, 1.7, 14.5], [0.075, 0.09, 0.11]);
                    self.block([2.2, 13.8, 2.0, 16.3, 14.5, 15.1], [0.21, 0.23, 0.26]);
                    for y in [3.0, 9.4] {
                        self.block([4., 12., y, y+5.5, 15.1, 15.65], [0.055, 0.065, 0.08]);
                        self.block([7., 9., y+1.8, y+3.7, 15.65, 15.8], [0.30, 0.32, 0.34]);
                    }
                    return;
                }
                _ => {}
            }
        }
        let plan = &plans()[self.plot.plan];
        if duluth_pottery::fixture(self,plan) || hill_garden::fixture(self,plan) || bookbinder::fixture(self,plan) || stpaul_freight::fixture(self,plan) || south_landing::fixture(self,plan) || hostel_rest::fixture(self,plan) || hillside_hostel::fixture(self,plan) || duluth_kitchen::fixture(self,plan) || lookout_lodge::fixture(self,plan) || maritime_repair::fixture(self,plan) || maritime_coop::fixture(self,plan) || river_inn::fixture(self,plan) || westside_community::fixture(self,plan) || community_hall::fixture(self,plan) || summit_exhibition::fixture(self,plan) || ore_warehouse::fixture(self,plan) || rare_books::fixture(self,plan) || reading_hall::fixture(self,plan) || regatta::fixture(self,plan) || boat_club::fixture(self,plan) || signal_charts::fixture(self,plan) || sailor_club::fixture(self,plan) || quilt_house::fixture(self,plan) || net_house::fixture(self,plan) || history_house::fixture(self,plan) || weather_study::fixture(self,plan) || harbor_house::fixture(self,plan) || boat_coop::fixture(self,plan) || boatbuilder::fixture(self,plan) || prairie_lab::fixture(self,plan) || rapids_survey::fixture(self,plan) || boundary_shelter::fixture(self,plan) || boundary_visitor::fixture(self,plan) || brainerd_ranger::fixture(self,plan) || marais_field::fixture(self,plan) || battle_club::fixture(self,plan) || duluth_cargo::fixture(self,plan) || arrival_info::fixture(self,plan) || courier_desk::fixture(self,plan) || union_halls::fixture(self,plan) || capitol_hall::fixture(self,plan) || campus_library::fixture(self,plan) || grain_exchange::fixture(self,plan) || community_library::fixture(self,plan) || transmitter_fixtures::fixture(self,plan) || broadcast_line::fixture(self,plan) || studio_fixtures::fixture(self,plan) || dispatch_office::fixture(self,plan) || shorecraft::fixture(self,plan) || river_archive::fixture(self,plan) || flow_exchange::fixture(self,plan) || seed_house::fixture(self,plan) || granite_works::fixture(self,plan) || fossil_lab::fixture(self, plan) || civic_museum::fixture(self, plan) || foundry_museum::fixture(self, plan) || capitol_archives::fixture(self, plan) || department::floor(self, plan) || medical_rooms::wall(self, plan) || training_courts::model(self, plan) || duluth_shops::fixture(self, plan) || lighthouse::furniture(self, plan) || ice_operations::floor(self, role)
            || north_bell::floor(self, role)
            || jo_home::floor(self, role)
            || boundary_plant::floor(self, role)
            || city_fixtures::floor(self, role)
            || clinic::floor(self, role)
            || home::floor(self, role)
            || manor::floor(self, role)
            || ice::floor(self, role)
            || link::floor(self, role)
            || arena::floor(self, role)
            || depot::floor(self, role)
        {
            return;
        }
        let f = self.p;
        // Complete native art remains the surface of low props. The legs,
        // rails and bevels continue under it, not as a separate floating sprite.
        match role {
            b'D' => {
                for x in [1., 13.] {
                    for z in [1., 13.] {
                        self.block([x, x + 2., 0., 5.5, z, z + 2.], f.dark)
                    }
                }
                self.block([0.6, 15.4, 3.7, 6.6, 0.6, 15.4], f.body);
                self.block([0., 16., 6.6, 7.6, 0., 16.], f.edge);
                self.top(7.62);
                self.front([1., 15., 0.8, 6.4, 15.42]);
            }
            b'S' => {
                self.block([0.5, 15.5, 0., 14.8, 0.6, 15.3], f.body);
                self.block([0., 16., 14.8, 16., 0., 16.], f.cap);
                for y in [1.2, 6.3, 11.2] {
                    self.block([0.8, 15.2, y, y + 0.8, 15.2, 16.], f.edge)
                }
                self.front([1., 15., 1.9, 14.65, 15.35]);
            }
            b'C' => {
                self.block([1., 15., 0.5, 9.8, 1., 15.], f.body);
                self.block([0.6, 15.4, 9.3, 10.7, 0.6, 15.4], f.cap);
                for x in [1., 13.] {
                    self.block([x, x + 2., 0., 10.9, 0.5, 15.5], f.edge)
                }
                self.front([2.7, 13.2, 1.1, 9.0, 15.05]);
            }
            b'B' => {
                self.block([1., 15., 0., 3., 1., 15.], f.dark);
                self.block([0.5, 15.5, 3., 5.9, 0.4, 15.6], f.body);
                self.top(5.92);
                self.block([0.5, 15.5, 5.9, 10.7, 0.4, 2.1], f.cap);
                self.front([1., 15., 0.6, 3., 15.61]);
            }
            b'T' => {
                // Upper blocked stair half only. Its actual ladder square is
                // untouched; the short flight climbs from the adjacent landing.
                let high = if self.plot.z == 0 { 8. } else { 4. };
                for j in 0..4 {
                    let z = j as f32 * 4.;
                    let h = high + (4 - j) as f32;
                    self.block([1., 15., 0., h, z, z + 4.], f.body);
                    self.block([0.8, 15.2, h, h + 0.32, z, z + 4.], f.cap);
                }
                for x in [0.2, 14.9] {
                    self.block([x, x + 0.9, 0., high + 4.5, 0., 16.], f.edge);
                }
            }
            b'A' => {
                // Upright maritime portrait, house glass display or framed instrument.
                self.block([1., 15., 0., 4.2, 2., 14.], f.dark);
                self.block([1., 15., 3.9, 14.8, 3., 13.], f.body);
                self.block([0.6, 15.4, 14.8, 15.8, 2.6, 13.4], f.edge);
                self.front([1.5, 14.5, 4.6, 14.65, 13.005]);
                for x in [0.8, 14.2] {
                    self.block([x, x + 1., 4.3, 14.9, 12.9, 13.75], f.edge);
                }
            }
            b'O' | b'J' => {
                // The organ and ship museum model are a single fitted object
                // built below only when the whole original drawing is visible.
                self.block([0., 16., 0., 2.8, 0., 16.], f.dark);
                self.top(2.82);
            }
            b'P' => {
                self.block([1., 15., 0., 3., 1., 15.], f.dark);
                self.ring(
                    [8., 8.],
                    &[
                        (6., 3., f.body),
                        (6.5, 4., f.edge),
                        (4., 6., f.body),
                        (3.5, 11., f.cap),
                        (5., 12., f.edge),
                        (4., 13., f.glow),
                        (0., 14., f.glow),
                    ],
                );
                self.front([1., 15., 0.75, 3., 15.001]);
            }
            b'M' => {
                self.block([1., 15., 0., 2., 1., 15.], f.dark);
                self.block([1.4, 14.6, 2., 10., 1.4, 14.6], f.body);
                self.block([0.7, 15.3, 10., 11.5, 0.7, 15.3], f.cap);
                self.top(11.52);
                self.front([2., 14., 3., 9.7, 14.62]);
                for x in [1., 14.] {
                    self.block([x, x + 1., 2., 10., 15., 15.8], f.edge)
                }
            }
            b'I' => {
                self.block([0.4, 15.6, 0., 10.6, 0.4, 15.6], f.body);
                self.block([0., 16., 10.6, 11.7, 0., 16.], f.cap);
                self.front([0.7, 15.3, 1., 10.5, 15.62]);
                for z in [1.2, 14.] {
                    self.block([0.2, 15.8, 11.7, 12.6, z, z + 1.2], f.edge)
                }
            }
            b'G' => {
                self.ring(
                    [8., 8.],
                    &[
                        (7., 0., f.dark),
                        (7.2, 0.8, f.body),
                        (5.3, 4.6, f.cap),
                        (4.6, 6.7, f.body),
                        (1.8, 8., f.glow),
                        (0., 8.45, f.cap),
                    ],
                );
                self.ring(
                    [4.5, 4.8],
                    &[
                        (3.1, 1., f.dark),
                        (3.7, 4.8, f.body),
                        (1.3, 6.5, f.cap),
                        (0., 7., f.cap),
                    ],
                );
            }
            b'F' => {
                self.block([0.5, 15.5, 0., 2.5, 0.5, 15.5], f.dark);
                self.top(2.52);
                self.ring(
                    [8., 8.],
                    &[
                        (6.8, 2.52, f.body),
                        (5.5, 4.2, f.edge),
                        (4., 7., f.cap),
                        (2.5, 8.8, f.body),
                        (0., 9.2, f.glow),
                    ],
                );
            }
            b'V' | b'R' => {
                let h = if role == b'V' { 9. } else { 12. };
                self.ring(
                    [8., 8.],
                    &[
                        (7.7, 0., f.dark),
                        (7.1, 2.6, f.body),
                        (5.6, h * 0.78, f.cap),
                        (2.1, h, f.glow),
                        (0., h + 1.2, f.cap),
                    ],
                );
            }
            b'Q' => {
                self.top(-0.4);
                self.block([0., 16., -2., -0.42, 0., 16.], f.dark);
            }
            b'L' => {
                self.block([0., 16., 0., 2.8, 0., 16.], f.dark);
                self.top(2.82);
            }
            _ => self.top(0.),
        }
    }
}

pub(super) fn finish_scene(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
) {
    floor_material::append(mesh, frame, grid);
    gate_exhibits::runner(mesh, frame, grid);
    shore_bakery::landing(mesh, frame, grid);
    link::legacy_rear(mesh,frame,grid);
    marked_decks::detroit(mesh,frame,grid);
    duluth_shops::floor(mesh,frame,grid);
    training_courts::floor(mesh,frame,grid);
    department::runner_floor(mesh,frame,grid);
    champion_floor::append(mesh, frame, grid);
    presentation::finish(mesh, frame, grid);
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    plots: &[Plot],
    claimed: &mut [bool],
) {
    if pine_camp::append(mesh, grid, plots, claimed) {
        return;
    }
    hatchery::append(mesh, grid, plots, claimed);
    for &plot in plots {
        let p = &plans()[plot.plan];
        let mut f = finish(&p.style);
        let northern_public = p.map.starts_with("MnWcn") || p.map == "MnSoudanDryHouse";
        if northern_public {
            f.cap = match p.map.as_str() {
                "MnWcnMoorheadGrainExchange" => [0.35, 0.16, 0.12],
                "MnWcnGrandMaraisHarborCooperative" => [0.14, 0.30, 0.42],
                "MnWcnLeechLakeHatcheryLab" | "MnWcnElyPortageWorkshop" => [0.15, 0.34, 0.28],
                "MnWcnDetroitShorecraftExchange" => [0.42, 0.23, 0.14],
                _ => [0.24, 0.36, 0.41],
            };
        }
        let idx = plot.indices(grid.width);
        // Prior authored reservation owns this cell; if some other source
        // deliberately claimed it, the older object wins rather than clipping.
        if idx
            .iter()
            .any(|&k| claimed[k] || mesh.authored_cells[k].is_some())
        {
            continue;
        }
        if p.style == "trade" && plot.role == b'v' {
            // Only matching, otherwise unoccupied source quadrants reach
            // here. Leave the room background visible outside the walls.
            for i in idx {
                claimed[i] = true;
                mesh.authored_cells[i] = Some("northstar/room-edge");
            }
            continue;
        }
        let (w, _, n, _) = grid.bounds(plot.column, plot.row);
        // Ground remains present under a camera-faded model. This wafer is
        // never in the occluder range and does not raise player footing.
        let (_, e, _, s) = grid.bounds(plot.column + 1, plot.row + 1);
        if !matches!(plot.role, b'Q' | b't') {
            append_solid_quad(
                &mut mesh.solid,
                [[w, -0.01, n], [w, -0.01, s], [e, -0.01, s], [e, -0.01, n]],
                [0., 1., 0.],
                [f.dark[0], f.dark[1], f.dark[2], 1.],
            );
        }
        let scale = [
            grid.tile_width / 8.,
            grid.tile_height / 8.,
            grid.tile_height / 8.,
        ];
        let mut k = Kit {
            mesh,
            grid,
            plot,
            p: f,
            origin: [w, n],
            scale,
        };
        floor_material::furnishing_base(&mut k, 1, 1);
        if p.style == "rochester-home" {
            rochester::carpet(&mut k, p);
            rochester::trim(&mut k,p);
        } else if p.style == "shore-bakery" {
            shore_bakery::boards(&mut k);
        }
        let first_s = k.mesh.solid.positions.len();
        let first_t = k.mesh.textured.positions.len();
        let authenticated_wall = p.style == "trade" || soudan::fixture(&mut k, p)
            || gate_exhibits::base(&mut k, p)
            || city_fixtures::wall(&mut k, plot.role);
        if authenticated_wall {
            // The exact W/A/D rear timber course owns its real household decor.
        } else if plot.role == b'W' {
            // Rear wall is a room-scale architectural surface; front and
            // side returns are low cutaways. Internal partitions remain tall
            // enough to read but not tall enough to hide the player corridor.
            let h = if northern_public && plot.z == 0 {
                29.
            } else if northern_public && plot.z == 1 {
                14.0
            } else if northern_public && plot.z + 2 >= p.height {
                2.8
            } else if northern_public && (plot.x < 2 || plot.x + 2 >= p.width) {
                5.5
            } else if plot.z < 2 {
                22.
            } else if plot.z + 2 >= p.height {
                3.5
            } else if plot.x < 2 || plot.x + 2 >= p.width {
                7.5
            } else {
                11.5
            };
            if arena::wall(&mut k,p) {
                // The League walls already include their interior trim.
            } else if medical_rooms::wall(&mut k,p) {
                // Source-authenticated clinical/cleanroom wall courses.
            } else if capitol_hall::wall(&mut k,p) {
                // Source-authenticated Capitol Hall rear architecture.
            } else if union_halls::shell(&mut k,p) {
                // Original union hall limestone frame and meeting-room notices.
            } else if reading_hall::shell(&mut k,p) {
                // Original limestone-frame library and lavender skyline panes.
            } else if boat_club::shell(&mut k,p) {
                // Native boat club stone frame and harbor-view glazing.
            } else if maritime_coop::wall(&mut k,p) {
                // Native timber cooperative frame and staircase sign.
            } else if sailor_club::wall(&mut k,p) {
                // Native maritime club framed lake-view room boundary.
            } else if community_hall::wall(&mut k,p) {
                // Warm authentic community hall paneled room shell.
            } else if duluth_kitchen::wall(&mut k,p) {
                // Original kitchen framed rear plaster, glazing and cutaway side walls.
            } else if campus_library::wall(&mut k,p) {
                // Native campus library archive and rear reading wall.
            } else if grain_exchange::wall(&mut k,p) {
                // Actual expanded Grain Exchange ledger architecture.
            } else if community_library::wall(&mut k,p) {
                // Exact expanded civic library rear glazing and cutaway.
            } else if civic_museum::wall(&mut k,p) {
                // Civic gallery architecture on its expanded source.
            } else if foundry_museum::wall(&mut k,p) {
                // Original source museum shell.
            } else if capitol_archives::wall(&mut k,p) {
                // Native records-shell construction.
            } else if p.map=="MnWcnBrainerdLockworks" && city_fixtures::floor(&mut k,b'W') {
                // Exact freestanding native interlocking signal display.
            } else if department::wall(&mut k,p) {
                // Shared department construction and native sign faces.
            } else if training_courts::wall(&mut k,p) {
                // Real training facility wall courses.
            } else if duluth_shops::wall(&mut k,p) {
                // Exact retail cutaway and wall glazing.
            } else if lighthouse::wall(&mut k,p) {
                // True architectural lighthouse wall courses.
            } else if ice_operations::wall(&mut k,p) {
                // Source-authenticated dimensional steel wall.
            } else if p.map == "MnWcnLeechLakeHatcheryLab" && plot.z < 2 {
                // Raise the sign and lake windows clear of the equipment ledge.
                if plot.z == 0 {
                    k.block([0.,16.,0.,34.,0.,16.], f.body);
                    k.block([0.,16.,34.,35.5,0.,16.], f.cap);
                    k.front([0.,16.,12.,34.,16.001]);
                } else {
                    k.wall(11.5);
                }
            } else if p.map == "MnWcnLeechLakeHatcheryLab" && plot.z + 2 >= p.height {
                // Keep the original wall texture as a low architectural
                // cutaway, rather than an opaque green foreground slab.
                k.block([0., 16., 0., 0.65, 0., 16.], f.dark);
                k.block([0., 16., 0.65, 0.95, 0., 16.], f.cap);
                k.top(0.97);
                k.block([0., 16., 0.95, 1.14, 0., 0.27], f.edge);
            } else if !presentation::cutaway(&mut k, p) {
                k.wall(h);
            }
            if northern_public {
                k.mesh.solid.uvs[first_s..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
            }
        } else {
            k.furniture(plot.role)
        };
        // All higher relief can disappear in the real camera cutaway. Its
        // projected floor image is not retained beneath geometry by mistake.
        if authenticated_wall || (matches!(p.style.as_str(), "fairBarnWing"| "fairDairyWing") && matches!(plot.role,b'1'..=b'7')) || matches!(
            plot.role,
            b'W' | b'S'
                | b'P'
                | b'I'
                | b'M'
                | b'R'
                | b'V'
                | b'G'
                | b'F'
                | b'A'
                | b'O'
                | b'T'
                | b'a'
        ) {
            if first_s != mesh.solid.positions.len() {
                mesh.solid.cutaway_ranges.push(first_s..mesh.solid.positions.len());
            }
            if first_t != mesh.textured.positions.len() {
                mesh.textured
                    .cutaway_ranges
                    .push(first_t..mesh.textured.positions.len());
            }
        }
        for i in idx {
            claimed[i] = true;
            mesh.authored_cells[i] = Some("northstar/room-relief");
            mesh.footing_heights[i] = 0.;
        }
    }
    trade_walls::furnish(mesh, grid, plots);
    append_manor_displays(mesh, grid, plots);
    league_lobby::medallion(mesh, grid, plots);
    arena::append(mesh, grid, plots);
    depot::append(mesh, grid, plots);
    manor::append(mesh, grid, plots);
    link::append(mesh, grid, plots);
    ice::append(mesh, grid, plots);
    ice_operations::append(mesh, grid, plots);
    home::append(mesh, grid, plots);
    jo_home::append(mesh, grid, plots);
    north_bell::append(mesh, grid, plots);
    clinic::append(mesh, grid, plots);
    city_fixtures::append(mesh, grid, plots);
    granite_works::append(mesh,grid,plots);
    stoneworks::append(mesh, grid, plots);
    flow_exchange::append(mesh,grid,plots);
    mankato_campus::append(mesh,grid,plots);
    print_shop::append(mesh,grid,plots);
    courier_desk::append(mesh,grid,plots);
    arrival_info::append(mesh,grid,plots);
    duluth_cargo::append(mesh,grid,plots);
    duluth_shops::append(mesh, grid, plots);
    battle_club::append(mesh,grid,plots);
    community_kitchen::append(mesh,grid,plots);
    marais_field::append(mesh,grid,plots);
    brainerd_ranger::append(mesh,grid,plots);
    boundary_visitor::append(mesh,grid,plots);
    boundary_shelter::append(mesh,grid,plots);
    rapids_survey::append(mesh,grid,plots);
    prairie_lab::append(mesh,grid,plots);
    boatbuilder::append(mesh,grid,plots);
    arts_studio::append(mesh,grid,plots);
    music_room::append(mesh,grid,plots);
    boat_coop::append(mesh,grid,plots);
    harbor_house::append(mesh,grid,plots);
    weather_study::append(mesh,grid,plots);
    history_house::append(mesh,grid,plots);
    net_house::append(mesh,grid,plots);
    workshops::append(mesh, grid, plots);
    quilt_house::append(mesh,grid,plots);
    camera_house::append(mesh,grid,plots);
    rochester::append(mesh, grid, plots);
    shore_bakery::append(mesh, grid, plots);
    sailor_club::append(mesh,grid,plots);
    signal_charts::append(mesh,grid,plots);
    boat_club::append(mesh,grid,plots);
    regatta::append(mesh,grid,plots);
    reading_hall::append(mesh,grid,plots);
    rare_books::append(mesh,grid,plots);
    ore_warehouse::append(mesh,grid,plots);
    summit_exhibition::append(mesh,grid,plots);
    pattern_studio::append(mesh,grid,plots);
    community_hall::append(mesh,grid,plots);
    mankato_bakery::append(mesh,grid,plots);
    tool_workshop::append(mesh,grid,plots);
    field_club::append(mesh,grid,plots);
    westside_community::append(mesh,grid,plots);
    river_inn::append(mesh,grid,plots);
    maritime_coop::append(mesh,grid,plots);
    maritime_repair::append(mesh,grid,plots);
    mankato_press::append(mesh,grid,plots);
    lookout_lodge::append(mesh,grid,plots);
    duluth_kitchen::append(mesh,grid,plots);
    duluth_pottery::append(mesh,grid,plots);
    hill_garden::append(mesh,grid,plots);
    bookbinder::append(mesh,grid,plots);
    stpaul_freight::append(mesh,grid,plots);
    south_landing::append(mesh,grid,plots);
    east_workshop::append(mesh,grid,plots);
    hostel_rest::append(mesh,grid,plots);
    hillside_hostel::append(mesh,grid,plots);
    union_halls::append(mesh,grid,plots);
    capitol_hall::append(mesh,grid,plots);
    campus_library::append(mesh,grid,plots);
    grain_exchange::append(mesh,grid,plots);
    community_library::append(mesh,grid,plots);
    capitol_archives::append(mesh, grid, plots);
    transmitter_fixtures::append(mesh,grid,plots);
    broadcast_line::append(mesh,grid,plots);
    studio_fixtures::append(mesh,grid,plots);
    dispatch_office::append(mesh,grid,plots);
    shorecraft::append(mesh,grid,plots);
    river_archive::append(mesh,grid,plots);
    gate_exhibits::append(mesh,grid,plots);
    boundary_plant::append(mesh, grid, plots);
    lighthouse::append(mesh,grid,plots);
    department::append(mesh,grid,plots);
    foundry_museum::append(mesh,grid,plots);
    civic_museum::append(mesh,grid,plots);
    fossil_lab::append(mesh,grid,plots);
}

// A source-complete cluster must own all its identical planned quarters.
// A partial camera crop keeps the real pixel-art cap, not half a ship or a
// disconnected free-floating pipe. Both display pieces stay on blocked plots.
fn append_manor_displays(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    for role in [b'O', b'J'] {
        let Some(&first) = plots.iter().find(|p| p.role == role) else {
            continue;
        };
        let plan = &plans()[first.plan];
        let steamer = if role == b'J' {
            let Some(authentic) = manor_steamers::source(plan) else {continue;};
            Some(authentic.0)
        } else {None};
        let expected = (0..plan.height)
            .map(|z| (0..plan.width).filter(|&x| plan.role(x, z) == role).count())
            .sum::<usize>();
        let group: Vec<_> = plots
            .iter()
            .filter(|p| {
                p.role == role
                    && p.indices(grid.width)
                        .iter()
                        .all(|&i| mesh.authored_cells[i] == Some("northstar/room-relief"))
            })
            .collect();
        if expected != group.len() || group.is_empty() {
            continue;
        }
        let x0 = group.iter().map(|p| p.column).min().unwrap();
        let x1 = group.iter().map(|p| p.column).max().unwrap() + 2;
        let y0 = group.iter().map(|p| p.row).min().unwrap();
        let y1 = group.iter().map(|p| p.row).max().unwrap() + 2;
        if expected * 4 != (x1 - x0) * (y1 - y0) {
            continue;
        } // rectangular fully solid footprint only
        let (w, _, n, _) = grid.bounds(x0, y0);
        let (_, e, _, s) = grid.bounds(x1 - 1, y1 - 1);
        let f = finish(&plan.style);
        let start = mesh.solid.positions.len();
        let mut k = Kit {
            mesh,
            grid,
            plot: first,
            p: f,
            origin: [w, n],
            scale: [(e - w) / 16., grid.tile_height / 8., (s - n) / 16.],
        };
        if role == b'O' {
            signature::organ(&mut k);
        } else if let Some(kind)=steamer {
            manor_steamers::fixture(&mut k,kind);
        }
        mesh.solid
            .cutaway_ranges
            .push(start..mesh.solid.positions.len());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_room_plan_is_dense_unique_and_retains_hall_of_fame() {
        let mut names = std::collections::HashSet::new();
        for p in plans() {
            assert!(names.insert(&p.map));
            assert_eq!(p.rows.len(), p.height);
            for z in 0..p.height {
                assert_eq!(p.rows[z].len(), 3 * p.width);
                for x in 0..p.width {
                    let (_, r) = p.cell(x, z).unwrap();
                    assert!(b".WDCSBPMIGFVQRLAOTJNUEKHhvxytacbdwsZnmkfgriujlopq".contains(&r));
                }
            }
        }
        assert!(names.len() >= 50);
        assert!(!names.iter().any(|n| n.as_str() == "MnLeagueHallOfFame"));
    }
    #[test]
    fn all_fittings_are_finite_and_inside_their_own_footprint() {
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let p = Plot {
            column: 0,
            row: 0,
            x: 0,
            z: 0,
            role: b'D',
            plan: 0,
        };
        for role in b"WDCSBPMIGFVQRLAOTJNUEKHhvxytacbdwsZnmkfgriujlopq" {
            let mut m = TerrainMeshData::default();
            let mut k = Kit {
                mesh: &mut m,
                grid: &g,
                plot: p,
                p: finish("medical"),
                origin: [0., 0.],
                scale: [1.; 3],
            };
            if *role == b'W' {
                k.wall(12.)
            } else {
                k.furniture(*role)
            };
            for surface in [&m.solid, &m.textured] {
                for v in &surface.positions {
                    assert!(v.iter().all(|f| f.is_finite()));
                    assert!(
                        (-0.02..=16.02).contains(&v[0]) && (-0.02..=16.02).contains(&v[2]),
                        "role {} : {v:?}",
                        *role as char
                    );
                }
            }
        }
    }
    #[test]
    fn native_source_footprint_guard_preserves_warps_floor_and_changed_blocks() {
        use bevy::prelude::{IVec2, UVec2};
        use crystal_render_api::VisualTileSource;
        for target in [
            "MnDuluthManorHall",
            "MnIceOperations",
            "MnDepotExchange",
            "MnBoundaryLanding",
            "MnGrandMaraisLighthouseLantern",
            "MnLeagueRoom4",
            "MnMinneapolisPulseLab",
            "Pokecenter2F",
            "TradeCenter",
            "Colosseum",
            "TimeCapsule",
            "MnIceRecords",
            "MnIceMaintenance",
            "MnIceTransfer",
            "MnDuluthHillGardenHouse",
            "MnWinonaPokecenter1F",
            "MnMinneapolisPokecenter1F",
        ] {
            let p = plans().iter().find(|p| p.map == target).unwrap();
            let w = p.width * 2;
            let h = p.height * 2;
            let g = GridGeometry {
                width: w,
                height: h,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut tiles: Vec<_> = (0..w * h)
                .map(|i| {
                    let (x, y) = (i % w, i / w);
                    let (block, _) = p.cell(x / 2, y / 2).unwrap();
                    VisualTile {
                        column: x as u32,
                        row: y as u32,
                        source: VisualTileSource {
                            tileset_id: p.bank.as_str().into(),
                            metatile_id: block,
                            subtile_column: (x % 4) as u8,
                            subtile_row: (y % 4) as u8,
                            tile_index: 0,
                        },
                        texture: Default::default(),
                        animation_frames: None,
                        priority: false,
                    }
                })
                .collect();
            let frame = VisualWorldFrame {
                map_id: target.into(),
                source_map_size_core_tiles: Some(UVec2::new(p.width as u32, p.height as u32)),
                grid_origin: IVec2::ZERO,
                ..Default::default()
            };
            let mut reserved = vec![false; w * h];
            let plots = resolve(&frame, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
            let want = p
                .rows
                .iter()
                .map(|r| {
                    r.as_bytes()
                        .chunks_exact(3)
                        .filter(|c| c[2] != b'.')
                        .count()
                })
                .sum::<usize>();
            assert!(want > 0);
            assert_eq!(plots.len(), want, "{target}");
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; w * h],
                footing_heights: vec![0.; w * h],
                ..Default::default()
            };
            let mut claimed = vec![false; w * h];
            append(&mut mesh, &g, &plots, &mut claimed);
            assert_eq!(claimed, reserved, "{target}");
            assert!(mesh.footing_heights.iter().all(|h| *h == 0.));
            let sample = plots[plots.len() / 2];
            let first = sample.indices(w)[0];
            tiles[first].source.metatile_id = u16::MAX;
            let mut reserved = vec![false; w * h];
            let changed = resolve(&frame, &tiles.iter().collect::<Vec<_>>(), &g, &mut reserved);
            assert_eq!(changed.len(), want - 1, "{target}");
            assert!(sample.indices(w).iter().all(|&i| !reserved[i]));
            let mut with_warp = frame;
            let second = plots[0];
            with_warp.boundary_warps = vec![IVec2::new(second.x as i32, second.z as i32)].into();
            let mut reserved = vec![false; w * h];
            let fewer = resolve(
                &with_warp,
                &tiles.iter().collect::<Vec<_>>(),
                &g,
                &mut reserved,
            );
            assert_eq!(fewer.len(), want - 2, "{target}");
        }
    }
}
