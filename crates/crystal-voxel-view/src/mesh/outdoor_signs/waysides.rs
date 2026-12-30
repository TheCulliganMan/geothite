//! Distinct tools and markers on Minnesota's walking routes. A marker is
//! part of an existing complete sign, including signs on an elevated lip.
//! All feet sit behind the inscription, inside the same interaction square.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};

use crate::city_lights;
use crate::mesh::{GridGeometry, TerrainMeshData, housewares, minnesota_architecture};
use crate::model_storage::{include_model, pieces};

pub(super) fn at(owner: &str, local: IVec2) -> Option<&'static str> {
    if local.x % 2 != 0 || local.y % 2 != 0 {
        return None;
    }
    Some(match (owner, local.x / 2, local.y / 2) {
        ("MnR01C00R00", 52, 16) => "DinnerBell",
        ("MnR02C00R00", 15, 15) => "Windpump",
        ("MnR03C00R00", 28, 26) => "Level",
        ("MnR04C00R00", 11, 12) => "Trellis",
        ("MnR05C00R00", 50, 18) => "Outlook",
        ("MnR06C00R00", 30, 34) => "Cabin",
        ("MnR07C00R00", 28, 12) => "Oars",
        ("MnR08C00R00", 8, 32) => "Vane",
        ("MnR09C00R00", 38, 42) => "Winding",
        ("MnR10C00R00", 38, 24) => "Lamp",
        ("MnR11C00R01", 42, 44) => "Beacon",
        ("MnR12C00R00", 5, 27) => "Canoe",
        ("MnR13C00R01", 16, 8) => "Shelter",
        ("MnR14C00R00", 20, 12) => "Transit",
        ("MnR15C00R00", 49, 25) => "Helm",
        ("MnR16C01R00", 14, 22) => "Grain",
        ("MnR17C00R00", 25, 25) => "Snowshoes",
        ("MnR18C00R00", 14, 28) => "Propeller",
        ("MnR19C00R00", 54, 14) => "Cone",
        ("MnR19C00R00", 40, 34) => "Pitcher",
        ("MnR19C00R00", 22, 44) => "Sunflower",
        ("MnR20C00R00", 58, 34) => "Cairn",
        _ => return None,
    })
}

fn kit() -> &'static pieces::Collection {
    static KIT: OnceLock<pieces::Collection> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/waysides.glb"), 144_000)
            .expect("the trail equipment collection must contain valid geometry")
    })
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    column: usize,
    row: usize,
    name: &str,
    snow: bool,
) {
    let pieces = kit();
    let (_, east, north, _) = grid.bounds(column, row);
    let unit = housewares::unit(grid);
    let origin = Vec3::new(east, 0., north + 5.34 * unit.z);
    let out = &mut mesh.solid;
    let first = out.positions.len();
    housewares::place(out, &pieces[name], origin, unit, Quat::IDENTITY, false);
    if snow {
        let cover = &pieces[format!("{name}Snow").as_str()];
        housewares::place(out, cover, origin, unit, Quat::IDENTITY, false);
    }
    if let Some(glass) = pieces.get(format!("{name}Glass").as_str()) {
        let start = out.positions.len();
        housewares::place(out, glass, origin, unit, Quat::IDENTITY, false);
        let end = out.positions.len();
        city_lights::mark_window(out, start..end, first, false);
    }
    // Share the game clock, wind and reduced-motion behavior with the
    // municipal mills. Only the bearing assembly rotates.
    let axle = match name {
        "Windpump" => Some(("WindpumpSails", 37., 86_756.)),
        "Winding" => Some(("WindingDrive", 26., 86_757.)),
        "Propeller" => Some(("PropellerDrive", 24.321, 86_756.)),
        _ => None,
    };
    if let Some((rotor, height, role)) = axle {
        minnesota_architecture::axle(out, &pieces[rotor], origin, unit, [0., height], role);
    }
    let range = first..out.positions.len();
    out.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range);
}
