//! Cabins that share a roof drawing but face different watersheds.
//! Each address is paired with its complete wall span and entrance column.

use bevy::math::{Quat, Vec2, Vec3};

use super::street_model::Front;
use super::{Facade, Style};
use crate::foliage::Tree;
use crate::mesh::housewares::{self, Prop, Suite};
use crate::mesh::{BuildingPlacement, GridGeometry, SurfaceMeshData, TerrainMeshData};
use crate::model_storage::include_model;

#[path = "baptism_gable.rs"]
mod baptism_gable;

#[path = "mill_houses.rs"]
mod mill_houses;

#[path = "saint_paul.rs"]
mod saint_paul;

static JOSIE: Front = Front::new(
    include_model!("models/northstar_furnishings/josie.glb"),
    [64., 64.],
).heated(&[[52.513, 39.519, 55.090]]);

static DRIFT_GURU: Front = Front::new(
    include_model!("models/northstar_furnishings/driftguru.glb"),
    [64., 64.],
).heated(&[[52.658, 45.189, 54.032]]);

static GUNFLINT: Front = Front::new(
    include_model!("models/northstar_furnishings/stonehut.glb"),
    [96., 96.],
).heated(&[[82.673, 63.238, 78.859]]);

static BORDER_PINES: Front = Front::new(
    include_model!("models/northstar_furnishings/markerhut.glb"),
    [96., 96.],
).heated(&[[80.912, 69.663, 76.283]]);

static WARMING_HUT: Front = Front::new(
    include_model!("models/northstar_furnishings/icewatch.glb"),
    [96., 96.],
).heated(&[[77.971, 56.883, 82.381]]);

static BAPTISM: Front = Front::new(
    include_model!("models/northstar_furnishings/ryans.glb"),
    [64., 48.],
).heated(&[[51.054, 31.462, 57.029]]);

static DIARIST: Front = Front::new(
    include_model!("models/northstar_furnishings/fisherhouse.glb"),
    [64., 48.],
).heated(&[[51.865, 32.679, 53.181]]);

static PINE_KNITTER: Front = Front::new(
    include_model!("models/northstar_furnishings/needlework.glb"),
    [64., 64.],
).heated(&[[16.272, 43.348, 61.289]]);

static PIE_SHOP: Front = Front::new(
    include_model!("models/northstar_furnishings/pieslice.glb"),
    [64., 64.],
).kitchen(&[[54.774, 46.316, 54.828]]);

static SMOKEHOUSE: Front = Front::new(
    include_model!("models/northstar_furnishings/smokehouse.glb"),
    [64., 48.],
).kitchen(&[[24.831, 24.116, 69.5], [39.169, 24.116, 69.5]]);

static ELI: Front = Front::new(
    include_model!("models/northstar_furnishings/lakecabin.glb"),
    [64., 32.],
).heated(&[[53.393, 22.278, 51.279]]);

static RIVER_GURU: Front = Front::new(
    include_model!("models/northstar_furnishings/riverguru.glb"),
    [64., 64.],
).heated(&[[53.151, 38.137, 62.252]]);

static DECK_GURU: Front = Front::new(
    include_model!("models/northstar_furnishings/deckguru.glb"),
    [64., 64.],
).heated(&[[53.840, 42.351, 55.257]]);

static LIND: Front = Front::new(
    include_model!("models/northstar_furnishings/lindfarm.glb"),
    [64., 48.],
).heated(&[[50.085, 33.000, 62.041]]);

static TOOL_KEEPER: Front = Front::new(
    include_model!("models/northstar_furnishings/sawshed.glb"),
    [96., 64.],
).heated(&[[84.204, 46.879, 61.352]]);

static CYCLIST: Front = Front::new(
    include_model!("models/northstar_furnishings/cyclist.glb"),
    [64., 64.],
)
.heated(&[[50., 38., 57.84]]);

static PHOTOGRAPHER: Front = Front::new(
    include_model!("models/northstar_furnishings/darkroom.glb"),
    [64., 64.],
);

static TEA_PORCH: Front = Front::new(
    include_model!("models/northstar_furnishings/teaporch.glb"),
    [64., 64.],
)
.kitchen(&[[12., 31.87, 56.7]]);

static PADDLE_BENCH: Front = Front::new(
    include_model!("models/northstar_furnishings/paddlebench.glb"),
    [64., 64.],
)
.heated(&[[10.5, 43.32, 54.22]]);

static SPRING_OFFICE: Front = Front::new(
    include_model!("models/northstar_furnishings/springoffice.glb"),
    [64., 48.],
)
.heated(&[[52.2, 28.47, 52.06]]);

static SHELF_GARDEN: Front = Front::new(
    include_model!("models/northstar_furnishings/shelfgarden.glb"),
    [64., 64.],
)
.heated(&[[52., 39.36, 55.56]]);

static DOCK_FIND: Front = Front::new(
    include_model!("models/northstar_furnishings/dockfind.glb"),
    [64., 64.],
)
.heated(&[[52.382, 41.71, 54.46]]);

pub(super) fn select(town: &str, door: [i32; 2], site: Facade) -> Option<&'static Front> {
    let plan = (site.style, site.width, site.height, site.roof_rows, site.door);
    match (town, door, plan) {
        ("MnMinneapolis", _, _) => mill_houses::select(door, site),
        ("MnStPaul", _, _) => saint_paul::select(door, site),
        ("MnRochester", [11, 17], (Style::Timber, 8, 8, 4, 2)) => Some(&CYCLIST),
        ("MnRochester", [15, 25], (Style::Timber, 8, 8, 4, 2)) => Some(&PHOTOGRAPHER),
        ("MnRochester", [25, 25], (Style::Timber, 8, 8, 4, 2)) => Some(&TEA_PORCH),
        ("MnDetroitLakes", [33, 27], (Style::Timber, 8, 8, 4, 2)) => Some(&PADDLE_BENCH),
        ("MnDetroitLakes", [41, 27], (Style::Timber, 8, 6, 4, 2)) => Some(&SPRING_OFFICE),
        ("MnBemidji", [7, 15], (Style::Timber, 8, 8, 4, 2)) => Some(&SHELF_GARDEN),
        ("MnBemidji", [33, 17], (Style::Timber, 8, 8, 4, 2)) => Some(&DOCK_FIND),
        ("MnR11C00R00", [23, 21], (Style::Timber, 8, 6, 4, 2)) => Some(&BAPTISM),
        ("MnLeechLake", [9, 35], (Style::Timber, 8, 6, 4, 2)) => Some(&DIARIST),
        ("MnR06C00R01", [9, 13], (Style::Timber, 8, 8, 4, 2)) => Some(&PINE_KNITTER),
        ("MnR11C00R01", [31, 35], (Style::Harbor, 8, 8, 4, 2)) => Some(&PIE_SHOP),
        ("MnR11C00R03", [35, 7], (Style::Timber, 8, 6, 4, 2)) => Some(&SMOKEHOUSE),
        ("MnR15C00R00", [53, 11], (Style::Timber, 8, 4, 2, 2)) => Some(&ELI),
        ("MnR03C00R00", [31, 29], (Style::Timber, 8, 8, 4, 2)) => Some(&RIVER_GURU),
        ("MnR06C00R00", [37, 39], (Style::Timber, 8, 8, 4, 2)) => Some(&DECK_GURU),
        ("MnR02C00R00", [11, 11], (Style::Timber, 8, 6, 2, 2)) => Some(&LIND),
        ("MnR02C00R00", [52, 33], (Style::Timber, 12, 8, 4, 4)) => Some(&TOOL_KEEPER),
        _ => None,
    }
}

/// The cabin drawing has a young evergreen at the west end of the
/// flower box. Grow it in the box so it moves with the house cutaway.
fn planter_spruce(
    out: &mut SurfaceMeshData,
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
    cell: [i32; 2],
    pot: Vec3,
    height: f32,
) {
    let spruce = if snow { Tree::SnowSpruce } else { Tree::Spruce };
    let center = anchor + pot * unit;
    let r = 2.10 * unit.x.min(unit.z);
    let size = height * unit.y / spruce.height(cell);
    spruce.append(
        out,
        [center.x - r, center.x + r, center.z - r, center.z + r],
        center.y,
        size,
        cell,
        [false; 4],
    );
}

pub(super) fn install(
    out: &mut SurfaceMeshData,
    model: &'static Front,
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
) -> bool {
    let Some(parts) = model.parts() else { return false };
    let first = out.positions.len();
    if !model.place_shell(out, parts, anchor, unit, snow, ["Dwelling", "DwellingSnow"]) {
        return false;
    }
    crate::city_lights::mark_dwelling_glass(out, first);
    if std::ptr::eq(model, &BAPTISM) {
        baptism_gable::append(out, anchor, unit);
        planter_spruce(out, anchor, unit, snow, [44, 43], Vec3::new(5.65, 4.85, -5.05), 17.4);
    } else if std::ptr::eq(model, &mill_houses::SUNDOWN) {
        planter_spruce(out, anchor, unit, snow, [9, 45], Vec3::new(86.17, 5.89, -6.78), 24.1);
    }
    if let Some(disc) = parts.get("CutDisc") {
        disc.append(out, anchor, unit, Quat::IDENTITY, |_, _, ink, _| {
            (ink, [86_760., unit.z])
        });
    }
    if let Some(prints) = parts.get("Snapshots") {
        prints.append(out, anchor, unit, Quat::IDENTITY, |local, _, ink, _| {
            let hem = (20.48 - local.y / unit.y) / 5.08;
            (ink, [86_754., hem.clamp(0., 1.)])
        });
    }
    if let Some(net) = parts.get("Mended") {
        net.append(out, anchor, unit, Quat::IDENTITY, |local, _, ink, _| {
            let across = (local.x / unit.x - 33.444) / 25.402;
            (ink, [86_753., across.clamp(0., 1.)])
        });
    }
    // Both drops start inside the ferrule. The shader reads the live diary
    // state, including when the player is standing on a neighboring map.
    for (name, direction) in [("FirstDrop", 1.), ("SecondDrop", -1.)] {
        if let Some(drop) = parts.get(name) {
            drop.append(out, anchor, unit, Quat::IDENTITY, |_, _, ink, _| {
                (ink + Vec3::new(0.08, 0.17, 0.21), [86_758., direction * unit.y])
            });
        }
    }
    true
}

// Northstar resolves these drawings as complete landmarks. The Border
// Pines doorway belongs to the row below its roof's source map.
pub(in crate::mesh) fn landmark(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    town: &str,
    door: [i32; 2],
    site: BuildingPlacement,
    doorway: Vec2,
    snow: bool,
) -> bool {
    let (model, prop) = match (town, door, site.width, site.height) {
        ("MnR01C00R00", [49, 15], 8, 8) => (
            &JOSIE,
            Some(Prop::new(Suite::FieldKit, "camera", [46.47, 7.884, -8.51]).turned(-0.064, 1.03)),
        ),
        ("MnR01C00R00", [25, 33], 8, 8) => (&DRIFT_GURU, None),
        ("MnR12C00R00", [49, 45], 12, 12) => (
            &GUNFLINT,
            Some(Prop::new(Suite::FieldKit, "rock", [42.165, 11.154, -7.173]).turned(0.176, 0.752)),
        ),
        ("MnR17C00R00", [45, 49], 12, 12) => (&BORDER_PINES, None),
        ("MnRainyRiverIcefields", [9, 27], 12, 12) => (&WARMING_HUT, None),
        _ => return false,
    };
    let (west, _, _, south) = grid.bounds(site.column, site.row + site.height - 1);
    let unit = housewares::unit(grid);
    let anchor = Vec3::new(west, 0., south);
    if !install(&mut mesh.solid, model, anchor, unit, snow) {
        return false;
    }
    model.fire(mesh, anchor, unit, doorway, snow);
    if let Some(item) = prop {
        item.install(&mut mesh.solid, anchor, unit);
    }
    true
}
