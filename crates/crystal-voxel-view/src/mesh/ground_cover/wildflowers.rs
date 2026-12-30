//! Small colonies along source-owned trail verges. Draw from the same
//! neighborhood in a connected halo, on the foreground map and after a turn.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::{GroundFinish, SurfaceMeshData, lattice, meadow_noise};
use crate::minnesota::habitat::Habitat;
use crate::model_storage::{include_model, pieces};
use crate::understory::NATIVE_SWAY_TAG;

fn specimen(name: &str) -> Option<&'static pieces::Piece> {
    static MODELS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    MODELS
        .get_or_init(|| {
            pieces::read(
                include_model!("models/northstar_woodlands/trail-plants.glb"),
                110_000,
            )
        })
        .as_ref()?
        .get(name)
}

/// A few mature stems over the living grass. Wind, player contact and
/// clearance at ledges act on the same root-relative height as every blade.
pub(in crate::mesh) fn seedheads(
    mesh: &mut SurfaceMeshData,
    map: &str,
    [x, z]: [i32; 2],
    [west, east, north, south]: [f32; 4],
    base: f32,
    winter: Option<bool>,
) {
    use crate::minnesota::habitat;

    let local = [x as f32 + 0.5, z as f32 + 0.5];
    let [ox, oz] = habitat::origin(map);
    let (u, v) = (local[0] + ox, local[1] + oz);
    let seed = |i| lattice(u.floor() as i32 * 31 + i, v.floor() as i32 * 47 - 3);
    let drift = meadow_noise(u * 0.22 - v * 0.09, v * 0.28 + u * 0.17);
    // Tall stems ripen together in ribbons with open ground between.
    let ripeness = (0.38 + 1.42 * drift).clamp(0., 1.);
    if seed(0) > 0.044 + 0.76 * ripeness * ripeness {
        return;
    }
    let name = match Habitat::at(map, local) {
        Habitat::Prairie | Habitat::Bluffs | Habitat::Iron => "Bluestem",
        Habitat::Tamarack | Habitat::Fen | Habitat::Bottomland | Habitat::Lakes => "Sedge",
        Habitat::Town => return,
        _ => "Bluejoint",
    };
    let Some(model) = specimen(name) else {
        return;
    };
    let snow = crate::minnesota::snow_at(winter, map, local);
    let unit = (east - west).min(south - north);
    let clearance = (0.47 - model.radius()).max(0.);
    let spread = (clearance * 0.49).min(0.18) * 2. * unit;
    let root = Vec3::new(
        (west + east) * 0.5 + (seed(1) - 0.5) * spread,
        base,
        (north + south) * 0.5 + (seed(2) - 0.5) * spread,
    );
    // The bent tips use the same prevailing direction as nearby stems.
    // Keep the roots on the original plot and let the wind shader flex
    // each stem from its actual height above this patch of ground.
    let lean = (0.04 + 0.063 * ripeness).min(0.51 * clearance / 2.5);
    let turn = Quat::from_rotation_z(lean * (0.58 + 0.42 * seed(5)))
        * Quat::from_rotation_y(TAU * seed(3));
    let size = Vec3::new(1., 1.80 + 0.32 * seed(4) + 0.23 * ripeness, 1.) * unit;
    model.append(mesh, root, size, turn, |local, _, pigment, _| {
        let t = (local.y / size.y).clamp(0., 1.);
        let frost = Vec3::new(0.72, 0.83, 0.92);
        let tip = (t - 0.72).max(0.) * 3.57;
        let bloom = (1. - snow) * ripeness * tip * 0.27;
        let color = pigment.lerp(frost, snow * t * 0.82) * (0.48 + t * 0.49 + bloom);
        (color, [84_000., local.y.max(0.)])
    });
}

/// A dense, cultivated bed on a level planter. Keep the stems behind the
/// coping and stagger the front row to leave the taller flowers visible.
pub(in crate::mesh) fn planter(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    unit: f32,
    [x, z]: [i32; 2],
    snow: bool,
) {
    for (i, dx, dz) in [(0, -0.24, -0.18), (1, 0.23, -0.1), (2, -0.05, 0.25)] {
        let seed = |k| lattice(x * 19 + i * 3 + k, z * 23 + 21);
        let name = match (snow, i) {
            (true, 0) => "Frostfruit",
            (true, _) => "Sedge",
            (false, 0 | 1) if seed(0) > 0.24 => "Coneflower",
            (false, 2) if seed(0) < 0.45 => "Trillium",
            _ => "Columbine",
        };
        let Some(model) = specimen(name) else { continue };
        let root = center + Vec3::new(dx, -0.015, dz) * unit;
        let scale = (0.86 + seed(1) * 0.41) * unit;
        let size = Vec3::new(scale, scale * if i == 2 { 0.88 } else { 1.24 }, scale);
        let turn = Quat::from_rotation_y(TAU * seed(2));
        model.append(mesh, root, size, turn, |local, _, color, _| {
            let height = local.y.max(0.);
            let tip = (height / size.y * 1.7).clamp(0., 1.);
            let pigment = if snow {
                color.lerp(Vec3::new(0.79, 0.86, 0.98), 0.78 * tip)
            } else {
                color
            };
            (pigment * (0.52 + 0.56 * tip), [NATIVE_SWAY_TAG, height * 0.045 * tip])
        });
    }
}

/// Small plants anchored in joints of a finished rock surface. Their
/// spread includes the sway at the tips. The root stays fixed on the
/// named surface, even on a tilted slab.
pub(in crate::mesh) fn crevice_plant(
    mesh: &mut SurfaceMeshData,
    area: Habitat,
    root: Vec3,
    up: Vec3,
    radius: f32,
    age: f32,
    snow: f32,
) {
    if snow >= 0.62 {
        return;
    }
    let name = match area {
        Habitat::Prairie | Habitat::Iron => "Bluestem",
        Habitat::Bluffs | Habitat::Bottomland if age > 0.72 => "Columbine",
        Habitat::Pine | Habitat::Thicket | Habitat::Bluffs if age > 0.23 => "Fiddlehead",
        Habitat::Tamarack | Habitat::Fen | Habitat::Bottomland => "Sedge",
        Habitat::Town => return,
        _ => "Bunchberry",
    };
    let Some(model) = specimen(name) else { return };
    let size = radius * 0.83 / model.radius().max(0.33);
    let scale = Vec3::new(1., 0.78 + age * 0.25, 1.) * size;
    let growth = Vec3::Y.lerp(up, 0.39).normalize();
    let tilt = Quat::from_rotation_arc(Vec3::Y, growth);
    let facing = tilt * Quat::from_rotation_y(age * TAU);
    let anchor = root - growth * (radius * 0.095);
    model.append(mesh, anchor, scale, facing, |p, _, rgb, _| {
        let height = p.y.max(0.);
        let tips = (height / size * 1.85).min(1.);
        let light = 0.50 + tips * (0.44 + age * 0.09);
        let frost = Vec3::new(0.69, 0.79, 0.87);
        let color = rgb.lerp(frost, snow * tips * 0.75);
        (color * light, [NATIVE_SWAY_TAG, height * tips * 0.055])
    });
}

fn flower(area: Habitat, damp: bool, shaded: bool, variety: f32) -> &'static str {
    use Habitat::{
        Bluffs, Bottomland, Fen, Granite, Iron, Lakes, Pine, Prairie, Superior, Tamarack, Thicket,
        Town,
    };
    match area {
        _ if damp && !shaded && variety > -0.19 => "Iris",
        _ if shaded && variety < -0.08 => "Fiddlehead",
        _ if shaded && variety > 0.11 => "Trillium",
        Prairie if variety > 0.07 => "Switchgrass",
        Prairie if variety < -0.20 => "Lupine",
        Prairie => "Coneflower",
        Bluffs | Town if variety < 0.12 => "Columbine",
        Bluffs | Town => "Trillium",
        Bottomland | Fen | Tamarack if variety < 0.02 => "Iris",
        Bottomland | Fen | Tamarack => "Fiddlehead",
        Pine | Thicket if variety > 0.05 => "Bunchberry",
        Pine | Thicket => "Trillium",
        Granite | Iron if variety > 0.17 => "Columbine",
        Granite | Iron => "Bunchberry",
        Superior | Lakes if variety < -0.13 => "Bunchberry",
        Superior | Lakes => "Lupine",
    }
}

pub(super) fn plant(
    finish: &GroundFinish<'_>,
    mesh: &mut SurfaceMeshData,
    center: [f32; 3],
    [x, z]: [f32; 2],
    area: Habitat,
    snow: f32,
) -> bool {
    let unit = finish.geometry.tile_width.min(finish.geometry.tile_height);
    let seed = |k| lattice(x.floor() as i32 * 23 + k, z.floor() as i32 * 37 + 11);
    // Broad ribbons of bloom alternate with open grass. Break up the
    // perimeter, but keep closely related colors in each drift.
    let chance = seed(0);
    if chance > 0.45 {
        return false;
    }
    let swath = meadow_noise(x * 0.126 + z * 0.077, z * 0.224 - x * 0.087);
    let pockets = meadow_noise(x * 0.44 + 29., z * 0.46 - 13.);
    let edge = finish.blend.near(center, finish.geometry);
    let wet = finish.shore.near(center, finish.geometry);
    let limit = if wet { 0.30 } else if edge { 0.24 } else { 0.14 };
    let cover = (swath * 2.68 + pockets * 0.82 - 0.06).clamp(0., 1.);
    if chance >= limit * cover * (1. - snow * 0.58) {
        return false;
    }
    let shadow = finish.tree_darkness(center);
    let variety = meadow_noise(x * 0.074 - 18., z * 0.123 + 34.) + (seed(1) - 0.5) * 0.14;
    let cold = seed(2) < snow;
    let name = if !cold {
        flower(area, wet, shadow > 0.095, variety)
    } else if area == Habitat::Prairie || (wet && variety > 0.) {
        "Switchgrass"
    } else {
        "Frostfruit"
    };
    let Some(model) = specimen(name) else {
        return false;
    };
    // Actual model radius bounds every leaf, including the tilted outer
    // stems. Allow room for their wind excursion within the source lawn.
    let scale = (0.65 + 0.24 * seed(3) + 0.12 * cover).min(0.414 / model.radius());
    let width = scale * unit;
    let size = Vec3::new(width, width * (0.87 + seed(4) * 0.17), width);
    let spread = (0.446 - model.radius() * scale).min(0.18);
    let jitter = Vec3::new(seed(5) - 0.5, 0., seed(6) - 0.5) * (2. * spread * unit);
    let origin = Vec3::from_array(center) + jitter;
    let turn = Quat::from_rotation_y(TAU * seed(7));
    let warmth = seed(8) - 0.5;
    let tint = Vec3::new(1. + warmth * 0.21, 1., 1. - warmth * 0.15);
    let exposure = (1. - shadow * 0.69) * (0.92 + seed(9) * 0.12);
    let flexibility = match name {
        "Frostfruit" | "Bunchberry" => 0.048,
        "Lupine" | "Switchgrass" => 0.123,
        _ => 0.093,
    };
    model.append(mesh, origin, size, turn, |local, _, rgb, _| {
        let height = local.y.max(0.);
        let level = (height / size.y).min(1.);
        let light = exposure * (0.58 + 0.54 * (level * 1.91).min(1.));
        let flex = height * flexibility * level;
        (rgb * tint * light, [NATIVE_SWAY_TAG, flex])
    });
    true
}
