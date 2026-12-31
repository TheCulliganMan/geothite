//! The models are in original pixels from each lot's southwest corner.
//! Reuse prop meshes at their surveyed anchors in both seasons.
use bevy::math::{Vec2, Vec3};
use crystal_render_api::northern_districts::{Camp, Kind, Minneapolis};

use super::{Structure, clinic_fronts};
use crate::hatchery_swimmers::{Mode, Specimen, Swim};
use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::{GridGeometry, TerrainMeshData};

struct Layer(Suite, &'static str, &'static str);

fn frontage(kind: Kind) -> &'static [Layer] {
    match kind {
        Kind::Pine(Camp::Paddle) => &[Layer(Suite::TwinPaddles, "Street", "StreetSnow")],
        Kind::Pine(Camp::Grower) => &[Layer(Suite::BerryGlass, "Street", "StreetSnow")],
        Kind::Pine(Camp::Cafe) => &[Layer(Suite::TrailCafe, "Street", "StreetSnow")],
        Kind::Pine(Camp::Station) => &[Layer(Suite::PineTower, "Street", "StreetSnow")],
        Kind::Pine(Camp::Coach) => &[Layer(Suite::FinishLine, "Street", "StreetSnow")],
        Kind::Pine(Camp::Quilt) => &[Layer(Suite::SouthQuilt, "Street", "StreetSnow")],
        Kind::Pine(Camp::Creel) => &[Layer(Suite::WillowCreel, "Street", "StreetSnow")],
        Kind::League => &[Layer(Suite::NorthCrown, "Street", "StreetSnow")],
        Kind::Minneapolis(Minneapolis::RiverInn) => {
            &[Layer(Suite::RiverInn, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Music) => {
            &[Layer(Suite::DownBeat, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Kitchen) => {
            &[Layer(Suite::StockPot, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Library) => {
            &[Layer(Suite::BookVault, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Club) => {
            &[Layer(Suite::ArenaClub, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Garden) => {
            &[Layer(Suite::SeedTray, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Bindery) => {
            &[Layer(Suite::GiltEdge, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Pattern) => {
            &[Layer(Suite::SilkScreen, "Street", "StreetSnow")]
        }
        Kind::Minneapolis(Minneapolis::Naturalist) => {
            &[Layer(Suite::SandBar, "Street", "StreetSnow")]
        }
        Kind::Press => &[Layer(Suite::Imprint, "Street", "StreetSnow")],
        Kind::Study => &[Layer(Suite::Orbits, "Street", "StreetSnow")],
        Kind::Grain => &[
            Layer(Suite::GrainExchange, "Exchange", "ExchangeSnow"),
            Layer(Suite::Elevator, "Elevator", "ElevatorSnow"),
        ],
        Kind::Observatory => &[
            Layer(Suite::Surveyhouse, "Sounding", "SoundingSnow"),
            Layer(Suite::Meridian, "Meridian", "MeridianSnow"),
            Layer(Suite::Meridian, "Azimuth", "AzimuthSnow"),
        ],
        Kind::Hatchery => &[
            Layer(Suite::Broodhouse, "Hatchery", "HatcherySnow"),
            Layer(Suite::Aquaculture, "Filters", "FiltersSnow"),
        ],
        Kind::Canoe => &[
            Layer(Suite::Canoehouse, "Shorecraft", "ShorecraftSnow"),
        ],
        Kind::Millwright => &[
            Layer(Suite::Sashmill, "Millwright", "MillwrightSnow"),
            Layer(Suite::Waterwheel, "Flume", "FlumeSnow"),
        ],
        Kind::Library => &[
            Layer(Suite::Readingroom, "RiverLibrary", "RiverLibrarySnow"),
        ],
        Kind::Cabin => &[
            Layer(Suite::Riverside, "RiverRest", "RiverRestSnow"),
        ],
        Kind::Tackle => &[
            Layer(Suite::Tackleshop, "Tackle", "TackleSnow"),
        ],
        Kind::Warming => &[
            Layer(Suite::Warming, "WarmRoom", "WarmRoomSnow"),
        ],
        Kind::Cafe => &[
            Layer(Suite::Coffeehouse, "BorderCafe", "BorderCafeSnow"),
        ],
        Kind::Harbor => &[Layer(Suite::Cooperation, "Street", "StreetSnow")],
        Kind::Portage => &[Layer(Suite::CarryTrail, "Street", "StreetSnow")],
        Kind::LoggingMuseum | Kind::Weather | Kind::Locks | Kind::Soudan
        | Kind::MillClinic | Kind::EastAid | Kind::FieldClinic => &[],
    }
}

fn parts(kind: Kind, snow: bool) -> impl Iterator<Item = Prop> {
    let main = frontage(kind).iter().flat_map(move |&Layer(kit, body, cap)| {
        [body, cap].into_iter()
            .take(if snow { 2 } else { 1 })
            .map(move |name| Prop::new(kit, name, [0.; 3]))
    });
    let cargo = match kind {
        Kind::Grain => Some(
            Prop::new(Suite::Parcels, "Sacks", [19.849, 3.886, -6.048]).turned(-0.06, 0.558)
        ),
        Kind::Canoe => Some(
            Prop::new(Suite::Outfitter, "boots", [72.175, 0.99, -5.623]).turned(0., 0.904)
        ),
        Kind::Cabin => Some(
            Prop::new(Suite::Outfitter, "bait", [11.886, 2.826, -9.912]).turned(0.086, 0.638)
        ),
        Kind::Tackle => Some(
            Prop::new(Suite::Outfitter, "reel", [51.614, 2.342, -6.987]).turned(0.18, 0.826)
        ),
        Kind::Cafe => Some(
            Prop::new(Suite::Breadpan, "HotRolls", [23.633, 9.814, -9.027]).turned(-0.016, 0.862)
        ),
        _ => None,
    };
    let weighing = ["ScalePlate", "ScaleHand"].into_iter()
        .filter(move |_| kind == Kind::Grain)
        .map(|node| Prop::new(Suite::GrainExchange, node, [0.; 3]));
    let race = ["Wheel", "Tailwater", "Spray"].into_iter()
        .filter(move |_| kind == Kind::Millwright)
        .map(|node| Prop::new(Suite::Waterwheel, node, [0.; 3]));
    main.chain(cargo).chain(weighing).chain(race)
}

pub(super) fn ready(kind: Kind) -> bool {
    if let Some(branch) = clinic_fronts::branch(kind) {
        return branch.clinic_ready();
    }
    parts(kind, true).all(|part| part.ready())
}

pub(super) fn install(h: &mut Structure, kind: Kind, snow: bool) {
    if let Some(branch) = clinic_fronts::branch(kind) {
        branch.place_clinic(h.surface, h.grid, h.west, h.south, snow);
        return;
    }
    let unit = housewares::unit(h.grid);
    let anchor = Vec3::new(h.west, 0., h.south);
    for part in parts(kind, snow) {
        part.install(h.surface, anchor, unit);
    }
    if kind == Kind::Grain {
        crate::regional_mesh::residents::on_scale(h.surface, anchor, unit);
    }
}


pub(super) fn stoves(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    doorway: Vec2,
    kind: Kind,
    snow: bool,
) {
    // Outlet coordinates are in the model’s southwest corner frame.
    let vents: &[[f32; 3]] = match kind {
        Kind::Pine(Camp::Paddle) if snow => &[[48.561, 47.172, 52.718]],
        Kind::Pine(Camp::Grower) if snow => &[[12.328, 47.473, 56.123]],
        Kind::Pine(Camp::Cafe) if snow => &[[45.162, 44.291, 55.486]],
        Kind::Pine(Camp::Station) if snow => &[[13.624, 43.181, 52.731]],
        Kind::Pine(Camp::Coach) if snow => &[[15.485, 36.291, 52.248]],
        Kind::Pine(Camp::Quilt) if snow => &[[18.78, 44.339, 54.967]],
        Kind::Pine(Camp::Creel) if snow => &[[17.153, 44.431, 47.991]],
        Kind::Portage if snow => &[[37.744, 46.366, 53.337]],
        Kind::Minneapolis(Minneapolis::Bindery) if snow => &[[50.81, 42.338, 59.948]],
        Kind::Minneapolis(Minneapolis::Pattern) if snow => &[[10.383, 41.14, 57.164]],
        Kind::Minneapolis(Minneapolis::Kitchen) => &[[33.738, 34.736, 82.534]],
        Kind::Minneapolis(Minneapolis::RiverInn) if snow => &[[17.726, 73.483, 84.583]],
        Kind::Press if snow => &[[52.8, 51.5, 50.5]],
        Kind::Study if snow => &[[13., 44., 56.]],
        Kind::Cafe => &[[21.4, 44.167, 50.846]],
        Kind::Warming if snow => &[[56.175, 34.374, 58.071], [56.175, 40.47, 58.071]],
        Kind::Cabin if snow => &[[51.9, 50.356, 50.64]],
        _ => &[],
    };
    for &mouth in vents {
        housewares::flue(mesh, Vec3::new(west, 0., south), housewares::unit(grid), doorway, mouth);
    }
}

pub(super) fn morning_reader(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    doorway: Vec2,
) {
    let unit = housewares::unit(grid);
    let center = Vec3::new(west, 0., south) + Vec3::new(46.315, 8.872, -7.38) * unit;
    mesh.hatchery_swimmers.push(Specimen {
        mesh: crate::regional_mesh::residents::at_library(unit.min_element()),
        support: Some(doorway.to_array()),
        swim: Swim {
            mode: Mode::MorningSill,
            center: center.to_array(),
            heading: -0.51,
            lane: [0.; 2],
            phase: 0.37,
            rate: 0.842,
            bob: 0.,
        },
    });
}
