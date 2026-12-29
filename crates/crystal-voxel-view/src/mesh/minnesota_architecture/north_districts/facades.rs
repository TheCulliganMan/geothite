//! The models are in original pixels from each lot's southwest corner.
//! Reuse prop meshes at their surveyed anchors in both seasons.
use bevy::math::{Vec2, Vec3};
use crystal_render_api::northern_districts::Kind;

use super::{Structure, clinic_fronts};
use crate::hatchery_swimmers::{Mode, Specimen, Swim};
use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::{GridGeometry, TerrainMeshData};

struct Layer(Suite, &'static str, &'static str);

fn frontage(kind: Kind) -> &'static [Layer] {
    match kind {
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
        Kind::Portage | Kind::Harbor | Kind::LoggingMuseum | Kind::Weather | Kind::Locks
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
    // At the two spark guards, the hot air escapes below the cap.
    let vents: &[[f32; 3]] = match kind {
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
