//! Weathered rock and sedge on the exposed face between a dry terrace
//! and the lake. This is decorative geometry in the existing solid batch.
//! Nothing here owns a tile or changes the ground supporting an actor.

use bevy::prelude::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::margins;
#[path = "coves.rs"]
mod coves;
#[path = "high_falls.rs"]
mod high_falls;
#[path = "iron_shore_source.rs"]
mod iron_shore_source;
#[path = "lake_margin.rs"]
mod lake_margin;
#[path = "leech_rod_source.rs"]
mod leech_rod_source;
#[path = "mankato_pond_source.rs"]
mod mankato_pond_source;
#[path = "plunge_basin.rs"]
mod plunge_basin;
#[path = "quays.rs"]
mod quays;
#[path = "shoreline.rs"]
mod shoreline;
#[path = "agate_beds.rs"]
mod agate_beds;
#[path = "split_rock.rs"]
mod split_rock;
use crate::mesh::new_bark::{GroundMaterial, ground_material, ledge_finish, meadow_noise};
use crate::mesh::terrace_regions::north_shore;
use crate::mesh::{Direction, GridGeometry, SurfaceMeshData, TerrainMeshData, kanto_shore, strata};
use crate::minnesota::{self, habitat::Habitat};
use crate::profile::CellShape;
use crate::water_surface;

type Paint = [f32; 4];

/// Local distances are fractions of a source cell, with positive depth
/// pointing into the water. The origin is at the foot of the dry tile.
struct Edge {
    origin: Vec3,
    along: Vec3,
    out: Vec3,
    up: Vec3,
    lip: f32,
    rise: f32,
    span: [f32; 2],
}

impl Edge {
    fn point(&self, x: f32, depth: f32, height: f32) -> Vec3 {
        self.origin + self.along * x + self.out * depth + self.up * height
    }

    fn stone(
        &self,
        mesh: &mut SurfaceMeshData,
        center: [f32; 2],
        radii: [f32; 2],
        height: f32,
        variant: f32,
        [mineral, crown]: [Vec3; 2],
    ) {
        let [offset, depth] = center;
        let [width, length] = radii;
        // Large ledges cross the grid only on a confirmed run of bank.
        // Clip the whole footprint, keeping the tapered rings concentric.
        let left = (offset - width).max(self.span[0]);
        let right = (offset + width).min(self.span[1]);
        let x = (left + right) * 0.5;
        let width = (right - left) * 0.5;
        // Clipped corners on opposing sides differ. Thin shards and thick
        // shoulders can interlock without laying out a row of equal bricks.
        let cut = 0.22 + variant * 0.52;
        let points = [
            [1., 0.17 - cut * 0.71],
            [0.41 + cut * 0.52, 0.76],
            [-0.32 - cut * 0.58, 1.],
            [-1., cut * 0.55 - 0.12],
            [-0.87 + cut * 0.56, -0.88],
            [cut, -1.],
        ];
        let ring = |radius: f32, retreat: f32, y: f32, tilt: f32| {
            points.map(|[u, v]| {
                self.point(
                    x + u * width * radius,
                    depth + length * (v * radius - retreat),
                    y + tilt * (u * (variant - 0.5) - v),
                )
            })
        };
        let foot = ring(1., 0., -0.074, 0.);
        let rim = ring(0.94, 0.023, height * (0.35 + variant * 0.29), height * 0.19);
        // Dip the cut face toward open water, with the lee side up.
        // Keep the highest edge below the original seat and the lowest
        // above its matching shoulder, even on thin shingle.
        let lean = 0.048 + 0.078 * variant;
        let top = ring(
            0.25 + cut * 0.43,
            0.28,
            height * (1. - 1.5 * lean),
            height * lean,
        );
        let paint = |rgb: Vec3| -> Paint { rgb.extend(1.).to_array() };
        let wet = mineral * 0.33 + Vec3::new(0.006, 0.017, 0.023);
        margins::course(mesh, foot, rim, paint(wet), paint(mineral * 0.91));
        margins::course(mesh, rim, top, paint(mineral * 0.94), paint(crown));
        margins::cap(mesh, top, paint(crown));
    }

    fn sedge(&self, mesh: &mut SurfaceMeshData, x: f32, seed: f32, snow: bool) {
        let root = self.point(x, -0.81, self.lip + self.rise * 0.81 - 0.09);
        // Preserve the authored steep-bank root and its original envelope.
        // The Blender sedge has tapered solid blades and individual seed
        // heads. In snow only the dormant straw silhouette survives.
        let radius = self.along.length().min(self.out.length()) * (0.42 + seed * 0.09);
        let height = self.up.length() * (0.78 + seed * 0.11);
        crate::understory::append_native_sedge(
            mesh,
            root,
            Vec3::new(radius, height, radius),
            seed * std::f32::consts::TAU,
            snow,
        );
    }
}

fn granite(area: Habitat, hue: f32) -> Vec3 {
    let (dark, light) = match area {
        Habitat::Superior => ([0.073, 0.119, 0.155], [0.297, 0.324, 0.349]),
        Habitat::Granite | Habitat::Pine => ([0.145, 0.156, 0.165], [0.452, 0.344, 0.306]),
        Habitat::Iron => ([0.128, 0.067, 0.064], [0.415, 0.168, 0.072]),
        Habitat::Prairie | Habitat::Bluffs => ([0.222, 0.152, 0.096], [0.504, 0.365, 0.232]),
        _ => ([0.139, 0.179, 0.211], [0.438, 0.397, 0.304]),
    };
    Vec3::from_array(dark).lerp(Vec3::from_array(light), hue)
}

// The natural falls touch bare basalt on the North Shore.
// Break the joint with talus. Keep the channel center open
// and sample the final liquid height, including in a connected map crop.
fn riffle(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    cell: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
    snow: bool,
) {
    let [x, z] = cell.as_vec2().to_array();
    let shelf = meadow_noise(x * 0.38 + 6., z * 0.41) + 0.5;
    let chip = meadow_noise(z + 73., x - 7.) + 0.5;
    let seam = meadow_noise(x * 0.41 + 18., z * 0.57 + 19.) + 0.5;
    // Leave gaps of bare rock between runs of broken stone. Broader
    // joints make long shelves, fine ones leave just a chip in the water.
    let fracture = meadow_noise(x * 0.93 + 12., z * 1.27 - 8.) + 0.5;
    let mass = (shelf * 1.08 + chip * 0.37 + fracture * 0.51 - seam * 0.68 - 0.32)
        .clamp(0., 1.);
    if mass < 0.16 || fracture < 0.21 {
        return;
    }
    let first = mesh.positions.len();
    let stone = granite(Habitat::Superior, 0.09 + 0.54 * chip);
    // Seat each fragment in the current rather than projecting a
    // broad slab out of a plunging wall at walking height.
    let fall = (edge.along.y.abs() / edge.up.y).min(1.);
    let height = (0.05 + mass * (0.32 + 0.40 * seam)) * (1. - 0.41 * fall);
    let cap = if snow {
        Vec3::new(0.743, 0.821, 0.894)
    } else {
        stone * 1.31 + Vec3::new(0.041, 0.034, 0.028)
    };
    edge.stone(
        mesh,
        [(0.5 - chip) * 0.62, -0.18 + 0.19 * fracture - 0.044 * fall],
        [(0.14 + 0.71 * mass) * (1. - 0.17 * fall), 0.11 + 0.41 * mass],
        height,
        chip,
        [stone, cap],
    );
    if mass > 0.38 {
        edge.stone(
            mesh,
            [chip - 0.5, 0.06 + 0.23 * mass],
            [0.18 + 0.18 * seam, 0.12 + 0.13 * chip],
            height * 0.48,
            1. - chip,
            [stone * 0.58, stone * 0.95],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
}

// The upper springs leave flat, sandy strips between the current and the
// wall. Low, overlapping fins break up that straight step without changing
// the shore or obstructing the rock path one row back.
fn spring_rim(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    cell: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
    snow: bool,
    ledge: bool,
) {
    let [x, z] = cell.as_vec2().to_array();
    let bed = meadow_noise(0.38 * x - 6., 0.31 * z + 9.) + 0.5;
    let seam = meadow_noise(z - 13., x + 19.) + 0.5;
    let reach = (bed * 0.85 + 0.64 * seam - 0.23).clamp(0., 1.);
    if !ledge && reach < 0.15 {
        return;
    }
    let first = mesh.positions.len();
    let shade = granite(Habitat::Superior, seam * 0.55 + 0.11);
    let cap = if snow {
        Vec3::new(0.78, 0.868, 0.927)
    } else {
        shade.lerp(Vec3::new(0.204, 0.269, 0.117), (bed - 0.35).max(0.)) * 1.22
    };
    edge.stone(
        mesh,
        [(0.5 - seam) * 0.71, if ledge { 0.08 - 0.23 * bed } else { -0.73 }],
        [0.29 + 0.81 * reach, if ledge { 0.34 + 0.24 * reach } else { 0.32 + 0.47 * reach }],
        edge.lip + 0.12 + reach * if ledge { 0.37 + 0.16 * seam } else { 0.49 },
        seam,
        [shade, cap],
    );
    if reach > 0.39 {
        edge.stone(
            mesh,
            [seam * 0.87 - 0.37, if ledge { 0.13 } else { -0.17 }],
            [0.23 + 0.31 * seam, 0.27 + 0.34 * bed],
            edge.lip + reach * 0.26,
            1. - seam,
            [shade * 0.61, cap * 0.84],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
    if !ledge && bed > 0.45 && seam < 0.52 {
        edge.sedge(mesh, 0.39 - 0.24 * seam, bed, snow);
    }
}

// A shaded spring wells up between offset slabs under the spruce. Bury
// the backs in the bank and let the toes run out into the first wet row.
// Smaller stones and pockets of sedge follow both sides into the elbows.
fn spring_head(
    mesh: &mut SurfaceMeshData,
    spring: north_shore::Headwater,
    edge: &Edge,
    cell: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
    snow: bool,
    gravel: bool,
) {
    let [x, z] = cell.as_vec2().to_array();
    let joint = |offset: f32| meadow_noise(x + offset - 36., z + 11.) + 0.5;
    let grain = joint(0.);
    let fold = meadow_noise(0.33 * z + 8., 0.23 * x - 3.) + 0.5;
    let head = edge.out.z > 0. && spring.row <= 1;
    let round = |t: f32| {
        let distance = if head {
            0.64 * (spring.from_edge(t) - if gravel { 0.86 } else { 0. })
        } else {
            0.38 * (spring.row as f32 - t * edge.out.x.signum())
        };
        (1. - distance).clamp(0., 1.)
    };
    let corner = round(0.);
    // A broad slab spans a pair of cells. Only the exposed ends and
    // local high points carry a second course. Between them, the rock
    // recedes to a low broken sill just under the forest floor.
    let rib = head && (corner >= 0.99
        || (spring.from_edge(0.) >= 2. && grain > joint(-1.) && grain >= joint(1.)));
    let shelter = (0.96 * fold + 0.91 * grain - 0.54).clamp(0., 1.);
    let shelf = if head { 0.17 + 0.85 * shelter } else { 0.24 + 0.82 * shelter };
    let prominence = spring.spur.min(1.);
    let stone = granite(Habitat::Superior, 0.26 + 0.55 * grain) * (1. - 0.21 * prominence);
    let crown = if snow {
        Vec3::new(0.76, 0.853, 0.92)
    } else {
        (stone * 1.35).lerp(Vec3::new(0.152, 0.225, 0.078), 0.7 * fold)
    };
    let first = mesh.positions.len();
    lake_margin::spring(mesh, edge, cell, round, snow);
    if spring.to_lip == 1 && edge.out.z < 0. && spring.spill_distance > 0. {
        // The south edge has bare bedrock and no gravel. Keep the crest
        // of the waterfall wide open. Outside it, let a broken shelf
        // narrow the last corner of the pool, lowest next to the chute.
        let end = ((spring.spill_distance - 0.5) * 0.39).clamp(0., 1.);
        let wedge = (0.34 + 0.58 * fold + 0.43 * grain) * (0.30 + 0.70 * end);
        let level = edge.lip + (edge.rise * 0.5).clamp(0., 0.39);
        edge.stone(
            mesh,
            [0.39 - 0.77 * fold, 0.07 + 0.23 * end],
            [0.47 + 0.53 * grain, 0.45 + 0.69 * wedge],
            level + 0.18 + 0.41 * wedge,
            fold,
            [stone * 0.71, crown],
        );
    }
    if gravel {
        // The dry shoulder is one cell behind the water, tucked under
        // the mineral walk. Let tilted slabs cross that join in groups.
        // Taper to a low chip before reaching a walking center or lip.
        let bed = (0.72 * grain + 0.81 * fold + 0.22 * corner - 0.36).clamp(0., 1.);
        let ledge = bed * (spring.to_lip as f32 * 0.46).min(1.);
        if ledge > 0.13 || rib {
            edge.stone(
                mesh,
                [0.73 * (fold - 0.5), -0.85 - 0.13 * grain],
                [0.57 + 0.65 * bed, 0.44 + 0.49 * ledge],
                edge.lip + 0.079 + ledge * (0.31 + 0.42 * prominence),
                grain,
                [stone * 0.84, crown.lerp(stone * 1.2, if snow { 0. } else { 0.38 })],
            );
        }
    }
    let shoulder = 0.24 + 0.36 * fold + 0.24 * grain;
    let projection = if rib { 0.41 } else { 0. };
    let shift = if head { 0.83 } else { 0.38 };
    edge.stone(
        mesh,
        [shift * (grain - 0.5), -0.14 - 0.23 * fold],
        [shoulder + projection + 0.31 * corner, (0.39 + 0.44 * grain) * shelf + 0.44 * corner],
        edge.lip + (0.10 + 0.24 * fold) * shelf + 0.27 * corner,
        grain,
        [stone, crown],
    );
    if spring.spur > 0.11 {
        // Let one tilted bed rise above the back of the spring. Its
        // broken tops follow the local ridge rather than the width of
        // the pool. Even at its tallest, stay between the walk centers.
        let shoulder = edge.lip + 0.23 + spring.spur * (0.57 + 0.47 * grain);
        let cap = if snow {
            crown
        } else {
            crown.lerp(Vec3::new(0.19, 0.268, 0.079), fold * 0.72)
        };
        edge.stone(
            mesh,
            [0.35 - 0.68 * grain, -0.16],
            [0.48 + 0.66 * fold, 0.56 + 0.22 * prominence],
            shoulder,
            1. - grain,
            [stone * 0.79, cap],
        );
        if rib || grain > 0.61 {
            edge.stone(
                mesh,
                [0.2 - 0.67 * fold, 0.28],
                [0.41 + 0.48 * grain, 0.29 + 0.25 * fold],
                shoulder * (0.39 + 0.23 * fold),
                grain,
                [stone * 0.65, cap * 0.87],
            );
        }
    } else if rib || (!head && fold > 0.54 && grain > 0.32) {
        edge.stone(
            mesh,
            [0.42 - 0.83 * fold, -0.33 - 0.17 * fold],
            [0.32 + projection + 0.58 * grain, 0.44 + 0.21 * fold],
            edge.lip + 0.43 * shoulder + if head { 0.38 * shelf + 0.39 * corner } else { 0.11 },
            1. - grain,
            [stone * 0.84, crown * 0.88],
        );
    }
    if grain > 0.63 || corner > 0. {
        edge.stone(
            mesh,
            [0.29 - 0.63 * grain, 0.12 + 0.36 * corner],
            [0.17 + 0.28 * fold, 0.16 + 0.23 * grain],
            edge.lip + 0.15 * fold + 0.08 * corner,
            fold,
            [stone * 0.7, crown * 0.75],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
    if !snow && spring.spur > 0.3 && grain < 0.54 {
        // Bunchberry and fern leaves hang over the wet side of a crack.
        let root = edge.point(0.28 - 0.46 * grain, 0.31, edge.lip + spring.spur * 0.18);
        let radius = grid.tile_width.min(grid.tile_height) * (0.54 + 0.22 * fold);
        crate::mesh::new_bark::crevice_plant(
            mesh, Habitat::Pine, root, Vec3::Y, radius, grain, 0.,
        );
    } else if edge.rise < 0.94 && ((!head && grain < 0.34) || (head && !rib && fold < 0.41)) {
        // Grow out of the wet seam, not a full cell back on the trail.
        let unit = grid.tile_width.min(grid.tile_height);
        crate::understory::append_native_sedge(
            mesh, edge.point(0.36 - 0.77 * fold, 0.17, -0.056),
            Vec3::new(0.31, 0.61 + 0.42 * fold, 0.31) * unit,
            grain * std::f32::consts::TAU, snow,
        );
    }
}

// Rime gathers on the landward side of the ice. Preserve both
// the walking surface and the width of the break in the ice.
fn frozen_rim(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    cell: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
) {
    let [x, z] = cell.as_vec2().to_array();
    let bed = meadow_noise(0.52 * x + 2., 0.54 * z + 9.) + 0.5;
    let cut = meadow_noise(z * 1.3 + 7., x * 0.96 - 5.) + 0.5;
    let size = (bed * 0.74 + cut * 0.82 - 0.29).clamp(0., 1.);
    let first = mesh.positions.len();
    let stone = granite(Habitat::Granite, 0.11 + 0.33 * cut);
    let ice = Vec3::new(0.65, 0.78, 0.88);
    let snow = Vec3::new(0.82, 0.89, 0.95);
    edge.stone(
        mesh,
        [0.51 * (0.5 - cut), -0.12 - 0.11 * bed],
        [0.27 + 0.68 * size, 0.21 + 0.16 * bed],
        0.063 + size * (0.18 + 0.32 * edge.rise),
        cut,
        [stone, ice.lerp(snow, bed)],
    );
    if size > 0.45 {
        edge.stone(
            mesh,
            [0.33 - 0.82 * bed, -0.034],
            [0.21 + 0.18 * cut, 0.16],
            0.046 + 0.11 * cut,
            1. - bed,
            [stone.lerp(ice, 0.32), snow],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
}

// The east end of each three-block footbridge marks the transition
// from a sheltered riverbank to Superior. Use the dry tile's local
// metatile so a connected camera sees the same open shore.
fn exposed_superior(map: &str, cell: IVec2) -> bool {
    let [x, y] = cell.to_array().map(|v| v.div_euclid(4));
    match map {
        "MnR11C00R02" if (11..=15).contains(&y) => x >= 19, // Knife River
        "MnR11C00R03" if y >= 16 => x >= 25, // Lester River
        "MnR11C00R00" | "MnR11C00R01" | "MnR11C00R02" | "MnR11C00R03" => x >= 22,
        "MnR11C01R00" | "MnR11C01R01" | "MnR11C01R02" | "MnR11C01R03" => true,
        _ => false,
    }
}

fn dress(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    map: &str,
    cell: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
    snow_ground: Option<bool>,
) {
    let [x, z] = cell.as_vec2().to_array();
    let snow = minnesota::snow_at(snow_ground, map, [x, z]) > 0.45;
    let area = Habitat::at(map, [x, z]);
    let [ox, oz] = minnesota::habitat::origin(map);
    let (x, z) = (x + ox, z + oz);
    let reach = meadow_noise(x * 0.21 + 7., z * 0.21 - 11.) + 0.5;
    // A weathered bed often spans several adjacent cells. Leave short
    // gaps where the foot is exposed and shingle collects in the lee.
    let bed = meadow_noise(x * 0.38 + z * 0.07, z * 0.35 - x * 0.16) + 0.5;
    let v = meadow_noise(x + 13., z + 53.) + 0.5;
    let hue = meadow_noise(z - 83., x + 23.) + 0.5;
    let steep = edge.rise > 0.24;
    let marsh = matches!(area, Habitat::Fen | Habitat::Tamarack | Habitat::Bottomland);
    // Sheltered reaches retain exposed sand or aquatic planting. Steep
    // reaches have a second, staggered shelf above the water-worn toe.
    let bend = wooded_edge(map, cell);
    if !steep && !bend && reach + v * 0.27 < if marsh { 0.78 } else { 0.43 } {
        return;
    }
    let first = mesh.positions.len();
    let cap = |rock: Vec3| {
        if snow {
            Vec3::new(0.78, 0.878, 0.944)
        } else {
            rock * 1.23 + Vec3::splat(0.032)
        }
    };
    let mineral = granite(area, hue);
    let columnar = matches!(area, Habitat::Superior | Habitat::Iron);
    let plunge = steep && bend;
    let width = 0.21 + reach * 0.32 + v * 0.16 + 0.19 * bed;
    let toe = edge.lip * (0.62 + 0.57 * reach + 0.23 * bed) + v * 0.13;
    edge.stone(
        mesh,
        [(hue - 0.5) * 0.81, 0.074 + v * 0.095],
        [width, 0.184 + hue * 0.135],
        toe,
        v,
        [mineral, cap(mineral)],
    );
    let joint = if plunge { 0.48 } else if columnar { 0.24 } else { 0.46 };
    if steep && bed + v * 0.36 > joint {
        let rock = granite(area, 0.17 + v * 0.76);
        let size = if plunge {
            0.32 + hue * 0.55 + (1. - v) * 0.29
        } else if columnar {
            0.38 + hue * 0.34 + v * 0.26
        } else {
            0.57 + hue * 0.35 + bed * 0.29
        };
        let raised = if columnar { 0.29 } else { 0.07 };
        let crest = if plunge {
            // A few tilted slabs reach well up the bank. Most are
            // wider than they are tall where the current undercuts them.
            (0.19 + 0.42 * v * v + 0.31 * bed - 0.13 * hue).max(0.18)
        } else {
            (raised + 0.36 * reach + 0.43 * bed + 0.21 * v).min(0.96)
        };
        let moss = if snow || marsh {
            0.
        } else {
            (reach - 0.46).max(0.) * 1.41
        };
        // A headland can stand much higher than one deposited stone.
        // Expose its broad toe rather than a row of narrow upright fins.
        let headland = plunge && minnesota::chunk(map) != Some("MnR11");
        let height = if headland {
            (edge.rise * crest).min(0.15 + 0.55 * size)
        } else {
            edge.rise * crest
        };
        let depth = if headland { -0.078 - v * 0.13 } else { -0.13 - v * 0.19 };
        edge.stone(
            mesh,
            [(0.5 - v) * 0.67, depth],
            [size, 0.37 + reach * 0.18 + 0.08 * bed],
            edge.lip + height,
            hue,
            [rock, cap(rock).lerp(Vec3::new(0.138, 0.236, 0.053), moss)],
        );
    }
    if bend && !steep {
        // The outlet meanders through level sod under the spruce. Keep
        // rounded, overlapping stone at the waterline. A deep fin like
        // those on the bare upper wall cuts a furrow across the grass.
        let grain = meadow_noise(0.74 * z - 3.2, x + 91.) + 0.5;
        let size = (0.29 * reach + 0.33 * bed + 0.61 * grain - 0.08).clamp(0., 1.);
        let rock = granite(area, 0.14 + 0.5 * (1. - hue));
        let moss = if snow { 0. } else { (v - 0.34).max(0.) * 0.83 };
        edge.stone(
            mesh,
            [0.36 - v * 0.72, -0.04 - 0.18 * hue],
            [0.39 + 0.62 * size, 0.26 + 0.34 * size],
            edge.lip + 0.052 + 0.37 * size * size,
            grain,
            [rock, cap(rock).lerp(Vec3::new(0.13, 0.23, 0.083), moss)],
        );
    }
    if hue < 0.54 || bed < 0.32 {
        let side = if hue < 0.27 { 1. } else { -1. };
        let rock = granite(area, 1. - hue);
        edge.stone(
            mesh,
            [side * 0.316, 0.175 + 0.13 * v],
            [0.128 + 0.053 * v, 0.142],
            toe * (0.36 + v * 0.42),
            reach,
            [rock, cap(rock)],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
    let rooted = !bend || edge.rise < 0.76;
    let patch = (steep && (reach > 0.49 || v < 0.32)) || (bend && v < 0.21 && bed > 0.52);
    if rooted && patch && !exposed_superior(map, cell) {
        edge.sedge(mesh, (hue - 0.5) * 0.35, v, snow);
    }
}

/// Small ornamental public pond: native LCD has a narrow reedy turf/silt
/// margin, not a row of heavy orange bluff boulders. Fit a shallow bank toe
/// against the existing wet/dry support, never claim or lift either tile.
fn mankato_pond_dress(mesh: &mut SurfaceMeshData, edge: &Edge, cell: IVec2, snow: bool) {
    let seed = meadow_noise(cell.x as f32 * 1.31, cell.y as f32 * 1.13) + 0.5;
    let h = (edge.lip + edge.rise * 0.5).max(0.01);
    let left = (-0.48f32).max(edge.span[0]);
    let right = 0.48f32.min(edge.span[1]);
    let width = 0.115 + seed * 0.075;
    let knots = [
        (-0.015, h * 0.91),
        (width * 0.30, h * 0.63),
        (width, h * 0.13),
        (width + 0.038, 0.003),
    ];
    let paints = if snow {
        [
            [0.68, 0.78, 0.83, 1.],
            [0.58, 0.66, 0.70, 1.],
            [0.31, 0.39, 0.43, 1.],
        ]
    } else {
        [
            [0.20, 0.28, 0.105, 1.],
            [0.26, 0.218, 0.13, 1.],
            [0.15, 0.135, 0.094, 1.],
        ]
    };
    for i in 0..3 {
        let (a, y) = knots[i];
        let (b, z) = knots[i + 1];
        let mut q = [
            edge.point(left, a, y),
            edge.point(right, a, y),
            edge.point(right, b, z),
            edge.point(left, b, z),
        ];
        let mut normal = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero();
        if normal.y < 0. {
            q.reverse();
            normal = -normal;
        }
        super::super::append_solid_quad(
            mesh,
            q.map(|v| v.to_array()),
            normal.to_array(),
            paints[i],
        );
    }
    // A few quiet small pebbles along sheltered edges. Neither a continuous
    // riprap row nor large stones on top of tiny native fishing steps.
    if seed > 0.77 {
        let color = if snow {
            Vec3::new(0.64, 0.72, 0.75)
        } else {
            Vec3::new(0.25, 0.22, 0.16)
        };
        edge.stone(
            mesh,
            [(seed - 0.5) * 0.43, 0.115],
            [0.095, 0.065],
            (h * 0.24).min(0.11),
            seed,
            [color, color * 1.17],
        );
    }
}
/// The actual Leech Lake sand/grass shore in the native rod frame is a thin
/// reedy littoral edge, not granite cliffs. Existing terrain retains its
/// full height and water datum; dress only its already admitted decorative
/// shoulder with wet sediment and quiet low glacial gravel.
fn leech_rod_dress(mesh: &mut SurfaceMeshData, edge: &Edge, cell: IVec2, snow: bool) {
    let seed = meadow_noise(cell.x as f32 * 1.71, cell.y as f32 * 1.23) + 0.5;
    let h = (edge.lip + edge.rise * 0.5).max(0.01);
    let left = (-0.48f32).max(edge.span[0]);
    let right = 0.48f32.min(edge.span[1]);
    let width = 0.12 + 0.045 * seed;
    let knot = [
        [-0.035, h * 0.94],
        [width * 0.23, h * 0.61],
        [width * 0.60, h * 0.31],
        [width, 0.035],
        [width + 0.028, 0.004],
    ];
    let inks = if snow {
        [
            [0.73, 0.81, 0.86, 1.],
            [0.54, 0.62, 0.65, 1.],
            [0.37, 0.45, 0.48, 1.],
            [0.17, 0.25, 0.28, 1.],
        ]
    } else {
        [
            [0.38, 0.33, 0.22, 1.],
            [0.28, 0.25, 0.19, 1.],
            [0.20, 0.20, 0.17, 1.],
            [0.13, 0.16, 0.14, 1.],
        ]
    };
    for i in 0..4 {
        let [a, y] = knot[i];
        let [b, z] = knot[i + 1];
        let mut pts = [
            edge.point(left, a, y),
            edge.point(right, a, y),
            edge.point(right, b, z),
            edge.point(left, b, z),
        ];
        let mut normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        if normal.y < 0. {
            pts.reverse();
            normal = -normal;
        }
        let mut ink = inks[i];
        for c in &mut ink[..3] {
            *c *= 0.93 + 0.13 * seed;
        }
        super::super::append_solid_quad(mesh, pts.map(|p| p.to_array()), normal.to_array(), ink);
    }
    if seed > 0.45 {
        let gray = if snow {
            Vec3::new(0.45, 0.53, 0.56)
        } else {
            Vec3::new(0.22, 0.23, 0.20)
        };
        edge.stone(
            mesh,
            [(seed - 0.5) * 0.51, 0.115],
            [0.08 + 0.035 * seed, 0.055],
            (h * 0.2).min(0.10),
            seed,
            [gray, gray * 1.2],
        );
    }
}
// The actual Superior littoral strip is small dark eroded shore stone,
// not a wall of orange iron-ore cubes. A continuous irregular apron
// preserves the original crest; wet toe intersects liquid only at its
// existing contact. Adjacent cells sample shared endpoint coordinates.
// Native triplanar shoreline stone; normal scene lighting remains active.
fn iron_shore_uv(x: f32, z: f32) -> [f32; 2] {
    [88000. + x, -20000. - z]
}
fn iron_shore_dress(mesh: &mut SurfaceMeshData, edge: &Edge, cell: IVec2, snow: bool) {
    let crest = (edge.lip + edge.rise * 0.5).max(0.01);
    let along = bevy::prelude::Vec2::new(edge.along.x, edge.along.z).normalize_or_zero();
    let out = bevy::prelude::Vec2::new(edge.out.x, edge.out.z).normalize_or_zero();
    // One angular apron instead of small stones over a smooth wall. The
    // crest joins the existing land and only the wet side receives relief.
    let point = |t: f32, course: usize| {
        let p = cell.as_vec2() + along * t;
        let broad = meadow_noise(p.x * 0.72 + 43., p.y * 0.66 - 19.);
        let detail = meadow_noise(p.x * 2.1 + 8., p.y * 1.8 + 31.);
        let width = 0.29 + broad * 0.15 + detail * 0.06;
        let (depth, height) = match course {
            0 => (-0.012, crest * 0.995),
            1 => (
                width * (0.35 + detail * 0.15),
                crest * (0.70 + broad * 0.23),
            ),
            2 => (
                width * (0.80 + broad * 0.12),
                crest * (0.30 + detail * 0.24),
            ),
            _ => (width + 0.02, -0.01),
        };
        let chart =
            cell.as_vec2() + bevy::prelude::Vec2::splat(0.5) + along * t + out * (0.5 + depth);
        let rgb = iron_shore_pigment(height / crest, broad + detail * 0.3, snow);
        (
            edge.point(t, depth, height),
            iron_shore_uv(chart.x, chart.y),
            rgb,
        )
    };
    // Half-cell wide fracture tongues; shared end positions and pigments.
    for segment in 0..2 {
        let left = -0.5 + segment as f32 * 0.5;
        let right = left + 0.5;
        for course in 0..3 {
            let mut q = [
                point(left, course),
                point(right, course),
                point(right, course + 1),
                point(left, course + 1),
            ];
            let mut normal = (q[1].0 - q[0].0).cross(q[2].0 - q[0].0).normalize_or_zero();
            if normal.y < 0. {
                q.reverse();
                normal = -normal;
            }
            super::super::append_quad_colors(
                mesh,
                q.map(|v| v.0.to_array()),
                normal.to_array(),
                q.map(|v| v.1),
                q.map(|v| v.2),
            );
        }
    }
}

// Warm iron-bearing crest, dark wet toe, limited exposed frost.
fn iron_shore_pigment(h: f32, grain: f32, snow: bool) -> Paint {
    let level = h.clamp(0., 1.);
    let wet = Vec3::new(0.080, 0.105, 0.112);
    let stone =
        Vec3::new(0.32, 0.23, 0.16).lerp(Vec3::new(0.45, 0.31, 0.21), (grain + 0.5).clamp(0., 1.));
    let mineral = wet.lerp(stone, level.powf(0.65));
    let cap = if snow {
        ((level - 0.70) / 0.30).clamp(0., 1.) * (0.62 + grain * 0.25)
    } else {
        0.
    };
    mineral
        .lerp(Vec3::new(0.72, 0.80, 0.84), cap)
        .extend(1.)
        .to_array()
}
// Weather the actual already-built retaining side at the Iron Descent
// liquid contact. No new wall is placed. Retag the original native
// support only where both real shore and water phases are proven,
// preserving its perimeter and all original normals. This happens before
// the separate wet-side apron is emitted.
fn iron_contact(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    mesh: &TerrainMeshData,
    g: &GridGeometry,
    center: Vec3,
    n: Vec3,
) -> Option<(IVec2, bool, f32, f32)> {
    if n.y.abs() > 0.50 {
        return None;
    }
    let unit = g.tile_width.min(g.tile_height);
    let horizontal = Vec3::new(n.x, 0., n.z).normalize_or_zero();
    if horizontal.x.abs().max(horizontal.z.abs()) < 0.86 {
        return None;
    }
    let index = |p: Vec3| {
        let x = ((p.x - g.origin_x) / g.tile_width).floor() as i32;
        let z = ((p.z - g.origin_z) / g.tile_height).floor() as i32;
        (x >= 0 && z >= 0 && x < g.width as i32 && z < g.height as i32)
            .then(|| z as usize * g.width + x as usize)
    };
    let j = index(center - horizontal * unit * 0.30)?;
    let i = index(center + horizontal * unit * 0.30)?;
    if i == j || shapes[i] != CellShape::Water || shapes[j] != CellShape::ShoreBand {
        return None;
    }
    let wet = cells[i];
    let dry = cells[j];
    if wet.priority || dry.priority {
        return None;
    }
    let map = frame.scenery_map_at(dry.column, dry.row);
    if !matches!(map, "MnR10C00R00" | "MnR10C01R00")
        || frame.scenery_map_at(wet.column, wet.row) != map
    {
        return None;
    }
    let local = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
    };
    let d = local(dry);
    let w = local(wet);
    let a = &wet.source;
    let b = &dry.source;
    if [a.subtile_column, a.subtile_row] != w.to_array().map(|v| v.rem_euclid(4) as u8)
        || [b.subtile_column, b.subtile_row] != d.to_array().map(|v| v.rem_euclid(4) as u8)
        || !iron_shore_source::edge(
            map,
            w.to_array(),
            &a.tileset_id,
            [a.metatile_id, a.tile_index],
            d.to_array(),
            &b.tileset_id,
            [b.metatile_id, b.tile_index],
        )
    {
        return None;
    }
    let water = mesh.footing_heights[i] + CellShape::Water.surface_height(g.tile_height);
    let crest = mesh.footing_heights[j];
    if center.y < water - unit * 0.12 || center.y > crest + unit * 0.12 {
        return None;
    }
    let snow = crate::minnesota::frame_snow_cover(frame, map, d.as_vec2().to_array()) > 0.45;
    Some((
        d + if map == "MnR10C01R00" {
            IVec2::new(128, 0)
        } else {
            IVec2::ZERO
        },
        snow,
        water,
        crest,
    ))
}

// Existing vertical support, never a second fanized wall.
fn iron_wall_paint(p: Vec3, cell: IVec2, snow: bool, water: f32, crest: f32) -> Paint {
    let h = (p.y - water) / (crest - water).max(0.01);
    let grain = meadow_noise(cell.x as f32 * 0.72 + 43., cell.y as f32 * 0.66 - 19.);
    iron_shore_pigment(h, grain, snow)
}
fn finish_iron_existing_walls(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    if !matches!(frame.map_id.as_ref(), "MnR10C00R00" | "MnR10C01R00")
        && !frame
            .source_regions
            .iter()
            .any(|r| matches!(r.map_id.as_ref(), "MnR10C00R00" | "MnR10C01R00"))
    {
        return;
    }
    if cells.len() != shapes.len() || cells.len() != mesh.footing_heights.len() {
        return;
    }
    let old = std::mem::take(&mut mesh.solid.indices);
    let mut indices = Vec::with_capacity(old.len());
    for tri in old.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if ids
            .iter()
            .any(|i| mesh.solid.cutaway_ranges.iter().any(|r| r.contains(i)))
        {
            indices.extend_from_slice(tri);
            continue;
        }
        let p = ids.map(|i| Vec3::from_array(mesh.solid.positions[i]));
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let center = (p[0] + p[1] + p[2]) / 3.;
        let Some((cell, snow, water, crest)) =
            iron_contact(frame, cells, shapes, mesh, g, center, n)
        else {
            indices.extend_from_slice(tri);
            continue;
        };
        // Exact dry-cell coordinates. Keep the original winding, perimeter,
        // normals and triangle count, using the same stone as the apron.
        let side = Vec3::new(n.x, 0., n.z).normalize_or_zero();
        let dry = center - side * g.tile_width.min(g.tile_height) * 0.30;
        let bx = ((dry.x - g.origin_x) / g.tile_width).floor();
        let bz = ((dry.z - g.origin_z) / g.tile_height).floor();
        let start = mesh.solid.positions.len() as u32;
        for (i, v) in ids.into_iter().zip(p) {
            let chart_x = cell.x as f32 + (v.x - g.origin_x) / g.tile_width - bx;
            let chart_z = cell.y as f32 + (v.z - g.origin_z) / g.tile_height - bz;
            mesh.solid.positions.push(v.to_array());
            mesh.solid.normals.push(mesh.solid.normals[i]);
            mesh.solid
                .colors
                .push(iron_wall_paint(v, cell, snow, water, crest));
            mesh.solid.uvs.push(iron_shore_uv(chart_x, chart_z));
        }
        indices.extend([start, start + 1, start + 2]);
    }
    mesh.solid.indices = indices;
}
// The pier panels may borrow dry ground drawings. Test the owning source
// coordinates so cropped chunks on both sides of a map seam agree.
fn deck(map: &str, cell: IVec2) -> bool {
    // Keep the gauge shoe and both open faces of the bridge clear.
    if map == "MnLakeItasca" && matches!((cell.x, cell.y), (44, 42..=43) | (44..=47, 50..=53)) {
        return true;
    }
    water_surface::fishing_pier(map).iter().any(|&p| {
        let local = cell - IVec2::from_array(p) * 2;
        (0..4).contains(&local.x) && (0..4).contains(&local.y)
    }) || (map == "MnGrandMarais"
        && (((28..52).contains(&cell.x) && (56..60).contains(&cell.y))
            // The quay stringers continue two cells beyond the boardwalk.
            || ((36..48).contains(&cell.x) && (60..62).contains(&cell.y))))
}

fn wooded_edge(map: &str, p: IVec2) -> bool {
    if lake_margin::northern(map) {
        return true;
    }
    match minnesota::chunk(map) {
        Some("MnR06" | "MnR07") => true,
        Some("MnR11") => crate::mesh::terrace_regions::shore_rounding::graded(map, p),
        _ => false,
    }
}

fn natural(tile: &VisualTile, shape: CellShape, claim: Option<&str>) -> bool {
    // A fallen cedar owns the whole forest-floor plot beneath it. At
    // the edge the soil still meets the lake, including through the ice.
    if claim == Some(crate::mesh::fallen_cedar::LABEL) {
        return !tile.priority;
    }
    if tile.priority
        || !matches!(
            claim,
            None | Some("outdoor/johto-shore" | "outdoor/kanto-shore")
        )
    {
        return false;
    }
    match shape {
        CellShape::ShoreBand => true,
        CellShape::Flat | CellShape::PlaneAt { height: 0. } => {
            kanto_shore::source_bank(&tile.source)
                || matches!(
                    ground_material(&tile.source),
                    Some(GroundMaterial::Lawn | GroundMaterial::Path)
                )
        }
        _ => false,
    }
}

// Authenticated Route 13 spring: four 0x85 blocks on the upper cliff,
// with native edge rather than a rectangular liquid/forest junction.
// A shallow wet-rock toe hugs the true seam; no footing or water ownership
// is touched, and the existing frozen fishing opening remains unobstructed.
fn route13_spring_rim(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    for (i, t) in cells.iter().enumerate() {
        if frame.scenery_map_at(t.column, t.row) != "MnR13C00R00"
            || t.priority
            || t.source.metatile_id != 0x85
        {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        if !(92..96).contains(&p.x)
            || !(16..32).contains(&p.y)
            || t.source.subtile_column != p.x.rem_euclid(4) as u8
            || t.source.subtile_row != p.y.rem_euclid(4) as u8
        {
            continue;
        }
        let frozen = t.source.tileset_id.as_ref() == "mn_live_ice";
        if !(frozen
            || (t.source.tileset_id.as_ref() == "mn_live_water" && shapes[i] == CellShape::Water))
        {
            continue;
        }
        if mesh.authored_cells[i].is_some() {
            continue;
        }
        let (x, z) = (i % g.width, i / g.width);
        let (w, e, n, s) = g.bounds(x, z);
        let level = mesh.footing_heights[i]
            + if frozen {
                0.
            } else {
                CellShape::Water.surface_height(g.tile_height)
            };
        let u = g.tile_width.min(g.tile_height);
        // No polygon crosses a source cell or exceeds 0.14 of its width.
        for (edge, active) in [p.x == 92, p.x == 95, p.y == 16, p.y == 31]
            .into_iter()
            .enumerate()
        {
            if !active {
                continue;
            }
            let (dx, dz) = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)][edge];
            let Some(nx) = x.checked_add_signed(dx) else {
                continue;
            };
            let Some(nz) = z.checked_add_signed(dz) else {
                continue;
            };
            if nx >= g.width || nz >= g.height {
                continue;
            }
            let j = nz * g.width + nx;
            let dry = cells[j];
            if frame.scenery_map_at(dry.column, dry.row) != "MnR13C00R00"
                || dry.source.tileset_id.as_ref() != "mn_outdoor_winter_stairs"
                || !matches!(
                    dry.source.metatile_id,
                    0x70 | 0x8f | 0x90 | 0x9f | 0xa6 | 0xa1 | 0x83
                )
            {
                continue;
            }
            let (a, b, inward) = match edge {
                0 => (Vec3::new(w, 0., s), Vec3::new(w, 0., n), Vec3::X),
                1 => (Vec3::new(e, 0., n), Vec3::new(e, 0., s), -Vec3::X),
                2 => (Vec3::new(w, 0., n), Vec3::new(e, 0., n), Vec3::Z),
                _ => (Vec3::new(e, 0., s), Vec3::new(w, 0., s), -Vec3::Z),
            };
            let rise = (mesh.footing_heights[j] - level).clamp(0.01 * u, 0.10 * u);
            let points = |k: usize| {
                let t = k as f32 / 4.;
                let seed = meadow_noise(
                    p.x as f32 * 2.3 + t + edge as f32 * 23.,
                    p.y as f32 * 2.7 + t,
                );
                let d = (0.10 + 0.07 * seed) * u;
                let rim = a.lerp(b, t) + Vec3::Y * (level + rise);
                (rim, rim + inward * d - Vec3::Y * (rise - 0.006 * u))
            };
            for k in 0..4 {
                let (outer0, inner0) = points(k);
                let (outer1, inner1) = points(k + 1);
                let ink = if frozen {
                    [0.59, 0.72, 0.79, 1.]
                } else {
                    let tint =
                        0.85 + 0.23 * meadow_noise(p.x as f32 + k as f32, p.y as f32 + edge as f32);
                    [0.25 * tint, 0.23 * tint, 0.26 * tint, 1.]
                };
                let surface = [outer0, outer1, inner1, inner0];
                let normal = (surface[1] - surface[0])
                    .cross(surface[2] - surface[0])
                    .normalize_or_zero();
                let normal = if normal.y < 0. { -normal } else { normal };
                let ordered = if (surface[1] - surface[0]).cross(surface[2] - surface[0]).y < 0. {
                    [outer1, outer0, inner0, inner1]
                } else {
                    surface
                };
                super::super::append_solid_quad(
                    &mut mesh.solid,
                    ordered.map(|p| p.to_array()),
                    normal.to_array(),
                    ink,
                );
            }
        }
    }
}

// Shiner's all-WATER rock drawing owns a narrow sloping face. Keep
// every layer of relief inside its cap, clear of the channel and ice.
const SHINER_MAP: &str = "MnR15C00R00";
fn shiner_reserved(p: IVec2) -> bool {
    use crystal_core::{northstar::winter_water, world::map::TilePosition};
    let [x, z] = p.to_array();
    ((72..96).contains(&x) && (48..62).contains(&z)) // bridge, rails, sills
        || ((68..84).contains(&x) && (28..32).contains(&z)) // extended pier+sill
        || {
            let movement=TilePosition::new(x.div_euclid(2) as i16,z.div_euclid(2) as i16);
            winter_water::ice_hole(SHINER_MAP,movement,64,36)
                || winter_water::ice_shack_origin(SHINER_MAP,movement).is_some()
        }
}
fn shiner_local(frame: &VisualWorldFrame, t: &VisualTile) -> Option<IVec2> {
    if t.priority
        || frame.source_map_at(t.column, t.row) != SHINER_MAP
        || frame.scenery_map_at(t.column, t.row) != SHINER_MAP
    {
        return None;
    }
    let q = IVec2::new(t.column as i32, t.row as i32);
    let p = frame.source_grid_origin_at(t.column, t.row) + q;
    (p == frame.scenery_grid_origin_at(t.column, t.row) + q
        && (0..128).contains(&p.x)
        && (0..72).contains(&p.y)
        && [t.source.subtile_column, t.source.subtile_row]
            == p.to_array().map(|v| v.rem_euclid(4) as u8)
        && !shiner_reserved(p))
    .then_some(p)
}
fn shiner_cap_contact(
    frame: &VisualWorldFrame,
    cap: &VisualTile,
    wet: &VisualTile,
    cap_shape: CellShape,
    wet_shape: CellShape,
    owner: Option<&str>,
) -> Option<IVec2> {
    use crystal_render_api::shiner_shore as raw;
    if owner != Some("northstar/shiner-native-shore")
        || cap_shape != CellShape::ShoreBand
        || wet_shape != CellShape::Water
        || cap.animation_frames.is_some()
        || cap.source.tileset_id.as_ref() != raw::BANK
        || wet.source.tileset_id.as_ref() != "johto"
        || wet.source.metatile_id != 0x35
        || wet.source.tile_index != 0x14
    {
        return None;
    }
    let p = shiner_local(frame, cap)?;
    let q = shiner_local(frame, wet)?;
    let s = &cap.source;
    if (p - q).abs().element_sum() != 1
        || !raw::bank_phase(s.metatile_id, s.subtile_column, s.subtile_row, s.tile_index)
        || !raw::site(s.metatile_id, p.x, p.y)
        || minnesota::frame_snow_cover(frame, SHINER_MAP, p.as_vec2().to_array()) > 0.45
    {
        return None;
    }
    Some(p)
}
/// Glacial stone grading down to dark wet gravel. The bank can sit a
/// full course above the lake, so measure the fall after the water pass.
fn shiner_riprap(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    fall: f32,
    seed: f32,
    detail: f32,
    stone: Vec3,
) {
    let toe = Edge {
        origin: edge.origin - fall * edge.up,
        ..*edge
    };
    let color = stone.lerp(Vec3::new(0.265, 0.174, 0.099), detail * 0.62);
    let thick = 0.28 + 0.31 * detail;
    let step = fall * (0.56 + 0.32 * detail) + 0.10;
    toe.stone(
        mesh,
        [(seed - 0.5) * 0.39, -0.364],
        [thick, 0.338],
        step,
        seed,
        [color * 0.72, color * 1.27],
    );
    let side = if seed > 0.5 { -1. } else { 1. };
    toe.stone(
        mesh,
        [side * (0.26 + 0.099 * detail), -0.202],
        [0.229 + seed * 0.078, 0.188],
        step * (0.42 + seed * 0.24),
        1. - detail,
        [color * 0.64, color * 0.97],
    );
    // Short runs of lighter broken shale between larger boulders.
    if detail > 0.34 {
        toe.stone(
            mesh,
            [0.18 * side, -0.114],
            [0.103 + seed * 0.046, 0.092],
            0.08 + step * 0.17,
            1. - seed,
            [color * 0.88, color * 1.32],
        );
    }
}

fn append_shiner_cap_relief(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    if grid.width == 0
        || cells.len() != grid.width * grid.height
        || shapes.len() != cells.len()
        || mesh.authored_cells.len() != cells.len()
        || mesh.footing_heights.len() != cells.len()
    {
        return;
    }
    for (i, &cap) in cells.iter().enumerate() {
        if mesh.authored_cells[i] != Some("northstar/shiner-native-shore") {
            continue;
        }
        let (x, z) = (i % grid.width, i / grid.width);
        // A full ring prevents the selected shore side changing with crop.
        if x == 0 || z == 0 || x + 1 >= grid.width || z + 1 >= grid.height {
            continue;
        }
        for dir in Direction::ALL {
            let (dx, dz) = dir.offset();
            let j =
                z.checked_add_signed(dz).unwrap() * grid.width + x.checked_add_signed(dx).unwrap();
            if mesh.authored_cells[j].is_some() {
                continue;
            }
            let Some(p) = shiner_cap_contact(
                frame,
                cap,
                cells[j],
                shapes[i],
                shapes[j],
                mesh.authored_cells[i],
            ) else {
                continue;
            };
            // Stable source coordinates produce irregular gaps and scale.
            let hash = p.x.wrapping_mul(73856093) ^ p.y.wrapping_mul(19349663);
            let seed = hash.rem_euclid(97) as f32 / 96.;
            let water = mesh.footing_heights[j] + CellShape::Water.surface_height(grid.tile_height);
            let fall = (mesh.footing_heights[i] - water) / grid.tile_height;
            if seed < 0.39 && (fall <= 0.14 || seed < 0.13) {
                break;
            }
            let detail = (meadow_noise(p.x as f32 * 1.73 + 17., p.y as f32 * 1.19 - 31.) + 0.5)
                .clamp(0., 1.);
            let (w, e, n, s) = grid.bounds(x, z);
            let out = Vec3::new(
                dx as f32 * grid.tile_width,
                0.,
                dz as f32 * grid.tile_height,
            );
            let center = Vec3::new((w + e) * 0.5, mesh.footing_heights[i], (n + s) * 0.5);
            let edge = Edge {
                origin: center + out * 0.5,
                along: Vec3::new(
                    -dz as f32 * grid.tile_width,
                    0.,
                    dx as f32 * grid.tile_height,
                ),
                out,
                up: Vec3::Y * grid.tile_height,
                lip: 0.,
                rise: 0.,
                span: [-0.495, 0.495],
            };
            let shade = granite(
                Habitat::at(SHINER_MAP, p.as_vec2().to_array()),
                0.49 + detail * 0.36,
            );
            let first = mesh.solid.positions.len();
            if fall > 0.14 {
                shiner_riprap(&mut mesh.solid, &edge, fall, seed, detail, shade);
            }
            edge.stone(
                &mut mesh.solid,
                [(seed - 0.5) * 0.29, -0.44 + detail * 0.10],
                [0.18 + detail * 0.11, 0.12 + seed * 0.055],
                0.075 + seed * 0.09,
                detail,
                [shade, shade * 1.16 + Vec3::splat(0.024)],
            );
            if seed > 0.81 {
                let shade = shade * 0.88;
                edge.stone(
                    &mut mesh.solid,
                    [-0.32, -0.66],
                    [0.075, 0.07],
                    0.052 + detail * 0.027,
                    1. - detail,
                    [shade, shade * 1.19],
                );
            }
            for (position, uv) in mesh.solid.positions[first..]
                .iter()
                .zip(&mut mesh.solid.uvs[first..])
            {
                *uv = ledge_finish::cliff_material_uv(
                    *position,
                    grid,
                    frame.source_grid_origin_at(cap.column, cap.row).to_array(),
                );
            }
            break;
        }
    }
}

pub(in crate::mesh) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    append_shiner_cap_relief(mesh, frame, cells, shapes, grid);
    route13_spring_rim(mesh, frame, cells, shapes, grid);
    finish_iron_existing_walls(mesh, frame, cells, shapes, grid);
    crate::mesh::terrace_regions::shore_rounding::light(&mut mesh.solid, frame, grid);
    let mut shoreline = coves::append(mesh, frame, cells, shapes, grid);
    quays::append(mesh, frame, cells, shapes, grid);
    high_falls::append(mesh, frame, cells, shapes, grid);
    agate_beds::append(mesh, frame, cells, shapes, grid);
    crate::mesh::north_shore_life::append(mesh, frame, cells, shapes, grid);
    // Northern lakes freeze around the same stone
    // foundations. Keep holes, huts and the gaps beneath piers clear.
    let ice = |i: usize| {
        let t = cells[i];
        if t.source.tileset_id.as_ref() != "mn_live_ice" {
            return false;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        matches!(minnesota::chunk(map), Some("MnR06" | "MnR07")) || lake_margin::northern(map)
    };
    let open = |i: usize| {
        (shapes[i] == CellShape::Water || ice(i))
            && !cells[i].priority
            && mesh.authored_cells[i].is_none()
            && (!minnesota::rapids(&cells[i].source) || {
                let map = frame.scenery_map_at(cells[i].column, cells[i].row);
                matches!(map, "MnMinneapolis" | "MnDevilsKettle")
                    || minnesota::chunk(map) == Some("MnR11")
            })
            && !minnesota::kettle_channel(&cells[i].source)
    };
    let neighbor = |index: usize, dx: isize, dz: isize| {
        let x = (index % grid.width).checked_add_signed(dx)?;
        let z = (index / grid.width).checked_add_signed(dz)?;
        (x < grid.width && z < grid.height).then(|| z * grid.width + x)
    };
    for i in 0..cells.len() {
        if !open(i) {
            continue;
        }
        if frame.scenery_map_at(cells[i].column, cells[i].row) == "MnR13C00R00"
            && cells[i].source.metatile_id == 0x85
        {
            let p = frame.scenery_grid_origin_at(cells[i].column, cells[i].row)
                + IVec2::new(cells[i].column as i32, cells[i].row as i32);
            if (92..96).contains(&p.x) && (16..32).contains(&p.y) {
                continue;
            }
        }
        let (x, z) = (i % grid.width, i / grid.width);
        for dir in Direction::ALL {
            let (dx, dz) = dir.offset();
            let Some(j) = neighbor(i, dx, dz) else {
                continue;
            };
            if matches!(shapes[j], CellShape::Water | CellShape::Waterfall) {
                continue;
            }
            let dry = cells[j];
            let frozen = ice(i);
            if frozen && (ice(j) || dry.source.tileset_id.as_ref() == "mn_live_ice_hole") {
                continue;
            }
            let rapids = minnesota::rapids(&cells[i].source);
            // A modeled cliff may own the dry tile beside the chute.
            // Only line the two outer edges, never the lip or the pool.
            if rapids && dx == 0 {
                continue;
            }
            let ledge = !rapids && crate::mesh::outdoor_mountains::permanent(&dry.source, shapes[j]);
            let map = frame.scenery_map_at(dry.column, dry.row);
            let origin = frame.scenery_grid_origin_at(dry.column, dry.row);
            let cell = origin + IVec2::new(dry.column as i32, dry.row as i32);
            if !minnesota::outdoors(map) || deck(map, cell) {
                continue;
            }
            // A tree drawing can end directly on open water. Only the
            // earth under the tree meets the river, never its canopy.
            let same_bank = frame.scenery_map_at(cells[i].column, cells[i].row) == map;
            let wet = cells[i];
            let owner = frame.scenery_map_at(wet.column, wet.row);
            let wet_cell = frame.scenery_grid_origin_at(wet.column, wet.row)
                + IVec2::new(wet.column as i32, wet.row as i32);
            let source = north_shore::headwater(owner, wet_cell);
            let headwater = source.is_some();
            let basin = same_bank && map == "MnDevilsKettle"
                && plunge_basin::bank(wet, wet_cell, cell);
            let bend = !rapids && !ledge && (headwater || same_bank && wooded_edge(map, cell));
            if frozen && !bend {
                continue;
            }
            let grove = !rapids && !ledge && !natural(dry, shapes[j], mesh.authored_cells[j]);
            if grove && !(bend && strata::dry_contact(dry, shapes[j], mesh.authored_cells[j])) {
                continue;
            }
            // Where there is no strip of sand the walking ledge meets
            // the spring directly. Keep the toe out on the water side.
            let spring = !rapids
                && (ledge || shapes[j] == CellShape::ShoreBand)
                && minnesota::chunk(map) == Some("MnR11")
                && frame.scenery_map_at(cells[i].column, cells[i].row) == map
                && north_shore::gravel(map, cell);
            if ledge && !spring && !headwater && !basin {
                continue;
            }
            // Liquid lies one native half-pixel below actor support. The
            // final fit lowered support and liquid together on sea-level
            // maps, while raised pools retained the native separation.
            let water = mesh.footing_heights[i] + if frozen {
                0.
            } else {
                CellShape::Water.surface_height(grid.tile_height)
            };
            let lip = if frozen {
                0.
            } else {
                (-water / grid.tile_height)
                    .max(-crate::profile::WATER_HEIGHT / crate::profile::SOURCE_TILE_HEIGHT)
            };
            let land = if grove {
                let floor = Vec2::new(dry.column as f32, dry.row as f32) + Vec2::splat(0.5);
                crate::mesh::outdoor_mountains::datum_offset(
                    grid, frame.grid_origin.to_array(), frame.terrace_datum.as_deref(), floor,
                )
            } else {
                mesh.footing_heights[j]
            };
            let rise = 2. * ((land - water) / grid.tile_height - lip);
            // At a stream cut the soil above the foot can stand more
            // than one course high. Keep the talus at the toe of the
            // slope instead of stretching individual rocks up the wall.
            let cut = rise > 1.5 && bend;
            if !rapids && !(headwater || cut || ledge || (-0.001..=1.5).contains(&rise)) {
                continue;
            }
            let rise = if cut { rise.min(1.85) } else { rise };
            let span = [-1, 1].map(|side| {
                let (a, b) = (-dz * side, dx * side);
                if rapids
                    && neighbor(i, a, b).is_some_and(|wet| minnesota::rapids(&cells[wet].source))
                    && neighbor(j, a, b).is_some_and(|dry| shapes[dry] != CellShape::Water)
                {
                    return side as f32 * 0.83;
                }
                if (bend || spring) && neighbor(i, a, b).is_some_and(open)
                    && neighbor(j, a, b).is_some_and(open)
                {
                    // A projecting point has water on both sides.
                    return side as f32 * 0.94;
                }
                let continuous = neighbor(i, a, b).is_some_and(|wet| {
                    open(wet) && (headwater || mesh.footing_heights[wet] == mesh.footing_heights[i])
                }) && neighbor(j, a, b).is_some_and(|land| {
                    let t = cells[land];
                    (natural(t, shapes[land], mesh.authored_cells[land])
                        || (bend && strata::dry_contact(t, shapes[land], mesh.authored_cells[land]))
                        || ((headwater || spring || basin)
                            && crate::mesh::outdoor_mountains::permanent(&t.source, shapes[land])))
                        && frame.scenery_map_at(t.column, t.row) == map
                        && !deck(map, cell + IVec2::new(a as i32, b as i32))
                });
                side as f32 * if continuous { 1.19 } else { 0.495 }
            });
            let (west, east, north, south) = grid.bounds(x, z);
            let center = Vec3::new((west + east) * 0.5, water, (north + south) * 0.5);
            let out = Vec3::new(
                -dx as f32 * grid.tile_width,
                0.,
                -dz as f32 * grid.tile_height,
            );
            let grade = if rapids || headwater {
                // The shore turns twice before the drop. Follow the local
                // tangent on the cross-stream edges as well as the sides.
                let level = |a, b| {
                    neighbor(i, a, b)
                        .filter(|&k| open(k))
                        .map_or(mesh.footing_heights[i], |k| mesh.footing_heights[k])
                };
                (level(-dz, dx) - level(dz, -dx)) * 0.5
            } else {
                0.
            };
            let edge = Edge {
                origin: center - out * 0.5 - Vec3::Y * (0.085 * grade.abs()),
                along: Vec3::new(
                    -dz as f32 * grid.tile_width,
                    grade,
                    dx as f32 * grid.tile_height,
                ),
                out,
                up: Vec3::Y * grid.tile_height,
                lip,
                rise,
                span,
            };
            if edge.rise <= 0.24 && lake_margin::northern(map) {
                // Fetch is the width of open water facing the shore. A
                // pond in a trail cut has room for shingle, not a full
                // headland. Both edges sharing a joint see the same pair
                // of cross sections, even if the far bank turns there.
                let fetch = |side: isize| {
                    let distance = (1..=6)
                        .take_while(|&n| {
                            neighbor(i, -dz * side - dx * n, dx * side - dz * n)
                                .is_some_and(open)
                        })
                        .count();
                    ((distance as f32 - 1.5) / 4.5).clamp(0., 1.)
                };
                let near = fetch(0);
                let room = [-1, 1].map(|side| near.min(fetch(side)));
                let snow = frozen || minnesota::snow_at(
                    frame.snow_ground, map, cell.as_vec2().to_array(),
                ) > 0.45;
                lake_margin::append(&mut mesh.solid, &edge, map, cell, snow, grid, origin, room);
                continue;
            }
            if frozen {
                frozen_rim(&mut mesh.solid, &edge, cell, grid, origin);
                continue;
            }
            if rapids {
                if frame.scenery_map_at(cells[i].column, cells[i].row) == map {
                    let snow = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                    if map == "MnMinneapolis" {
                        if cells[i].source.subtile_row == 0 {
                            let course = |k: usize| {
                                let t = cells[k];
                                open(k) && minnesota::rapids(&t.source)
                                    && frame.scenery_map_at(t.column, t.row) == map
                            };
                            quays::spillway(
                                &mut mesh.solid, &mesh.footing_heights, course, grid, i, dx, snow,
                            );
                        }
                    } else if map == "MnDevilsKettle"
                        && matches!((wet_cell.x, cell.x), (16, 15) | (35, 36))
                    {
                        plunge_basin::append(&mut mesh.solid, &edge, wet_cell, grid, origin, snow);
                    } else {
                        riffle(&mut mesh.solid, &edge, cell, grid, origin, snow);
                    }
                }
                continue;
            }
            if basin {
                let snow = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                plunge_basin::append(&mut mesh.solid, &edge, wet_cell, grid, origin, snow);
                continue;
            }
            if same_bank && map == "MnR11C00R01"
                && (124..128).contains(&cell.x)
                && (36..40).contains(&cell.y)
                && dry.source.metatile_id == 0x0a
            {
                let snow = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array());
                agate_beds::point(&mut mesh.solid, &edge, cell.y, snow);
                continue;
            }
            if same_bank && matches!(map, "MnR11C00R01" | "MnR11C00R02")
                && shapes[j] == CellShape::ShoreBand
            {
                let chart = cell + IVec2::new(0, if map == "MnR11C00R01" { 96 } else { 192 });
                if matches!((chart.x, chart.y), (112..=115, 180..=215) | (92..=111, 212..=215)) {
                    let cover = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array());
                    split_rock::shelf(&mut mesh.solid, &edge, chart, cover);
                    continue;
                }
            }
            if let Some(bank) = source {
                let snow = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                // Only the five inland rock springs have this one-cell
                // gravel seam. The cabin and the Kettle have their own
                // channel widths and bank profiles.
                let gravel = matches!(owner, "MnR11C00R01" | "MnR11C00R02" | "MnR11C00R03")
                    && shapes[j] == CellShape::ShoreBand
                    && neighbor(j, dx, dz).is_some_and(|k| {
                        crate::mesh::outdoor_mountains::permanent(&cells[k].source, shapes[k])
                    });
                if gravel {
                    shoreline.spring(
                        grid,
                        IVec2::new(x as i32, z as i32),
                        wet_cell,
                        IVec2::new(dx as i32, dz as i32),
                        bank.to_lip,
                        water,
                    );
                }
                spring_head(&mut mesh.solid, bank, &edge, cell, grid, origin, snow, gravel);
                continue;
            }
            if spring {
                let snow = minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                spring_rim(&mut mesh.solid, &edge, cell, grid, origin, snow, ledge);
                continue;
            }
            if matches!(map, "MnR10C00R00" | "MnR10C01R00")
                && frame.scenery_map_at(cells[i].column, cells[i].row) == map
                && shapes[j] == CellShape::ShoreBand
            {
                let wet = cells[i];
                let wp = frame.scenery_grid_origin_at(wet.column, wet.row)
                    + IVec2::new(wet.column as i32, wet.row as i32);
                let a = &wet.source;
                let b = &dry.source;
                if [a.subtile_column, a.subtile_row] == wp.to_array().map(|v| v.rem_euclid(4) as u8)
                    && [b.subtile_column, b.subtile_row]
                        == cell.to_array().map(|v| v.rem_euclid(4) as u8)
                    && iron_shore_source::edge(
                        map,
                        wp.to_array(),
                        &a.tileset_id,
                        [a.metatile_id, a.tile_index],
                        cell.to_array(),
                        &b.tileset_id,
                        [b.metatile_id, b.tile_index],
                    )
                {
                    let winter =
                        minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                    let shore_cell = if map == "MnR10C01R00" {
                        cell + IVec2::new(128, 0)
                    } else {
                        cell
                    };
                    iron_shore_dress(&mut mesh.solid, &edge, shore_cell, winter);
                    continue;
                }
            }
            if map == "MnMankato" && frame.scenery_map_at(cells[i].column, cells[i].row) == map {
                let wet = cells[i];
                let wp = frame.scenery_grid_origin_at(wet.column, wet.row)
                    + IVec2::new(wet.column as i32, wet.row as i32);
                let a = &wet.source;
                let b = &dry.source;
                if a.subtile_column == wp.x.rem_euclid(4) as u8
                    && a.subtile_row == wp.y.rem_euclid(4) as u8
                    && b.subtile_column == cell.x.rem_euclid(4) as u8
                    && b.subtile_row == cell.y.rem_euclid(4) as u8
                    && mankato_pond_source::edge(
                        wp.to_array(),
                        &a.tileset_id,
                        [a.metatile_id, a.tile_index],
                        cell.to_array(),
                        &b.tileset_id,
                        [b.metatile_id, b.tile_index],
                    )
                {
                    let snow =
                        minnesota::snow_at(frame.snow_ground, map, [cell.x as f32, cell.y as f32])
                            > 0.45;
                    mankato_pond_dress(&mut mesh.solid, &edge, cell, snow);
                    continue;
                }
            }
            if map == "MnLeechLake" && frame.scenery_map_at(cells[i].column, cells[i].row) == map {
                let wet = cells[i];
                let wp = frame.scenery_grid_origin_at(wet.column, wet.row)
                    + IVec2::new(wet.column as i32, wet.row as i32);
                let a = &wet.source;
                let b = &dry.source;
                if [a.subtile_column, a.subtile_row] == wp.to_array().map(|v| v.rem_euclid(4) as u8)
                    && [b.subtile_column, b.subtile_row]
                        == cell.to_array().map(|v| v.rem_euclid(4) as u8)
                    && leech_rod_source::edge(
                        wp.to_array(),
                        &a.tileset_id,
                        [a.metatile_id, a.tile_index],
                        cell.to_array(),
                        &b.tileset_id,
                        [b.metatile_id, b.tile_index],
                    )
                {
                    let winter =
                        minnesota::frame_snow_cover(frame, map, cell.as_vec2().to_array()) > 0.45;
                    leech_rod_dress(&mut mesh.solid, &edge, cell, winter);
                    continue;
                }
            }
            dress(
                &mut mesh.solid,
                &edge,
                map,
                cell,
                grid,
                origin,
                frame.snow_ground,
            );
        }
    }
    shoreline.finish(mesh, grid);
}
#[cfg(test)]
mod shiner_cap_tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};
    #[test]
    fn shiner_native_cap_relief_preserves_clear_water_winter_ice_and_exact_footprints() {
        // Current $94 at block(13,1), rock glyph(3,0) = (55,4).
        // Real east neighbor (56,4), $94 glyph $94 projects to $35/$14.
        let mut cap = source_with_tile(0x94, 3, 0, 0x33);
        cap.tileset_id = crystal_render_api::shiner_shore::BANK.into();
        let wet = source_with_tile(0x35, 0, 0, 0x14);
        let mut sources = vec![source_with_tile(1, 0, 0, 6); 9];
        sources[4] = cap;
        sources[5] = wet;
        let mut f = frame(3, 3, sources);
        f.map_id = SHINER_MAP.into();
        f.grid_origin = IVec2::new(54, 3);
        f.snow_ground = Some(false);
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut shapes = vec![CellShape::Flat; 9];
        shapes[4] = CellShape::ShoreBand;
        shapes[5] = CellShape::Water;
        let mut claims = vec![None; 9];
        claims[4] = Some("northstar/shiner-native-shore");
        let original = TerrainMeshData {
            footing_heights: vec![5.; 9],
            authored_cells: claims,
            ..Default::default()
        };
        let draw = |f: &VisualWorldFrame, mut m: TerrainMeshData| {
            let refs = f.tiles.iter().collect::<Vec<_>>();
            append_shiner_cap_relief(&mut m, f, &refs, &shapes, &g);
            m
        };
        let result = draw(&f, original.clone());
        assert!(!result.solid.positions.is_empty());
        assert_eq!(result.footing_heights, original.footing_heights);
        assert_eq!(result.authored_cells, original.authored_cells);
        assert_eq!(result.textured, original.textured);
        assert!(
            result
                .solid
                .positions
                .iter()
                .all(|p| (8.0..16.).contains(&p[0])
                    && (8.0..16.).contains(&p[2])
                    && (4.40..6.40).contains(&p[1]))
        );
        // Source identity and clear-only guard must defeat near-misses.
        for change in 0..7 {
            let mut bad = f.clone();
            match change {
                0 => bad.snow_ground = Some(true),
                1 => bad.tiles[5].source.tileset_id = "mn_live_ice".into(),
                2 => bad.tiles[5].source.tileset_id = "mn_live_ice_hole".into(),
                3 => bad.tiles[5].source.tileset_id = "mn_live_ice_shack".into(),
                4 => bad.tiles[4].source.tile_index = 0x54,
                5 => bad.tiles[4].priority = true,
                _ => bad.map_id = "MnR15C00R01".into(),
            }
            assert!(
                draw(&bad, original.clone()).solid.positions.is_empty(),
                "near-miss {change}"
            );
        }
        let mut no_claim = original.clone();
        no_claim.authored_cells[4] = None;
        assert!(draw(&f, no_claim).solid.positions.is_empty());
        let mut claimed_wet = original.clone();
        claimed_wet.authored_cells[5] = Some("northstar/shiner-blooms");
        assert!(draw(&f, claimed_wet).solid.positions.is_empty());
        for x in 72..96 {
            for z in 48..62 {
                assert!(shiner_reserved(IVec2::new(x, z)));
            }
        }
        for x in 68..84 {
            for z in 28..32 {
                assert!(shiner_reserved(IVec2::new(x, z)));
            }
        }
        for (x, z) in [(25, 2), (33, 8), (37, 21), (39, 32)] {
            for dz in 0..2 {
                for dx in 0..2 {
                    assert!(shiner_reserved(IVec2::new(2 * x + dx, 2 * z + dz)));
                }
            }
        }
        for z in 20..24 {
            for x in 64..68 {
                assert!(shiner_reserved(IVec2::new(x, z)));
            }
        }
        assert!(!shiner_reserved(IVec2::new(55, 4)));
    }
}

#[cfg(test)]
mod mankato_pond_tests {
    use super::*;
    #[test]
    fn source_pond_strand_is_low_and_never_crosses_the_dry_tile_or_water_cell() {
        let edge = Edge {
            origin: Vec3::ZERO,
            along: Vec3::X,
            out: Vec3::Z,
            up: Vec3::Y,
            lip: 0.22,
            rise: 0.18,
            span: [-0.495, 0.495],
        };
        for snow in [false, true] {
            for x in 64..84 {
                let mut mesh = SurfaceMeshData::default();
                mankato_pond_dress(&mut mesh, &edge, IVec2::new(x, 56), snow);
                assert!(!mesh.positions.is_empty());
                assert!(mesh.positions.iter().all(|p| p[0] >= -0.495
                    && p[0] <= 0.495
                    && p[1] < 0.32
                    && p[2] >= -0.017
                    && p[2] <= 0.30));
            }
        }
    }
    #[test]
    fn iron_descent_existing_wall_face_weather_is_bound_to_real_native_water() {
        use crate::mesh::tests::{frame, source_with_tile};
        let mut f = frame(
            2,
            1,
            vec![
                source_with_tile(0x54, 0, 1, 61),
                source_with_tile(0x54, 1, 1, 20),
            ],
        );
        f.map_id = "MnR10C01R00".into();
        f.grid_origin = IVec2::new(32, 57);
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut initial = TerrainMeshData {
            footing_heights: vec![0., -1.5],
            authored_cells: vec![None; 2],
            ..Default::default()
        };
        super::super::super::append_solid_quad(
            &mut initial.solid,
            [[8., -2., 0.], [8., 0., 0.], [8., 0., 8.], [8., -2., 8.]],
            [1., 0., 0.],
            [0.7, 0.7, 0.7, 1.],
        );
        let draw = |view: &VisualWorldFrame| {
            let cells = view.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| crate::profile::shape_for_source(&t.source))
                .collect::<Vec<_>>();
            let mut m = initial.clone();
            finish_iron_existing_walls(&mut m, view, &cells, &shapes, &g);
            m
        };
        f.snow_ground = Some(false);
        let clear = draw(&f);
        f.snow_ground = Some(true);
        let snow = draw(&f);
        assert_eq!(clear.footing_heights, initial.footing_heights);
        assert_eq!(clear.authored_cells, initial.authored_cells);
        assert_eq!(clear.solid.positions, snow.solid.positions);
        assert_eq!(clear.solid.indices, snow.solid.indices);
        assert_ne!(clear.solid.colors, snow.solid.colors);
        assert_eq!(clear.solid.positions[..4], initial.solid.positions);
        assert_eq!(clear.solid.indices.len(), initial.solid.indices.len());
        for (old, new) in initial.solid.indices.iter().zip(&clear.solid.indices) {
            assert_eq!(
                initial.solid.positions[*old as usize],
                clear.solid.positions[*new as usize]
            );
            assert_eq!(
                initial.solid.normals[*old as usize],
                clear.solid.normals[*new as usize]
            );
            assert!(
                clear.solid.uvs[*new as usize][0] > 88000.
                    && clear.solid.uvs[*new as usize][1] < -20000.
            );
        }
        assert!(clear.solid.positions[4..].iter().all(|p| p[0] == 8.
            && p[1] >= -2.
            && p[1] <= 0.
            && p[2] >= 0.
            && p[2] <= 8.));
        f.tiles[1].source.tileset_id = "mn_live_ice".into();
        let ice = draw(&f);
        assert_eq!(ice.solid, initial.solid);
    }

    #[test]
    fn iron_existing_bank_pigment_is_wet_below_and_frosted_only_at_the_crest() {
        let cell = IVec2::new(160, 57);
        let toe = Vec3::new(0., -2., 0.);
        let crown = Vec3::new(0., 0., 0.);
        let a = iron_wall_paint(toe, cell, false, -2., 0.);
        let b = iron_wall_paint(crown, cell, false, -2., 0.);
        assert_eq!(a, iron_wall_paint(toe, cell, true, -2., 0.));
        let winter = iron_wall_paint(crown, cell, true, -2., 0.);
        assert!(b[0] > b[1] && b[1] > b[2] && b[0] > a[0]);
        assert!(winter[2] > b[2] + 0.20);
        assert_eq!(iron_shore_uv(160., 57.), [88160., -20057.]);
    }

    #[test]
    fn iron_descent_shore_retains_low_shared_crest_and_liquid_toe() {
        let edge = Edge {
            origin: Vec3::ZERO,
            along: Vec3::X,
            out: Vec3::Z,
            up: Vec3::Y,
            lip: 0.13,
            rise: 0.42,
            span: [-0.495, 0.495],
        };
        let render = |x, snow| {
            let mut mesh = SurfaceMeshData::default();
            iron_shore_dress(&mut mesh, &edge, IVec2::new(x, 56), snow);
            mesh
        };
        for x in 84..160 {
            let clear = render(x, false);
            let snow = render(x, true);
            let next = render(x + 1, false);
            assert_eq!(clear.positions, snow.positions);
            assert_ne!(clear.colors, snow.colors);
            assert!(
                clear.positions.iter().all(|p| p[0].abs() <= 0.501
                    && p[1] <= 0.341
                    && p[2] >= -0.080
                    && p[2] <= 0.44)
            );
            // Six quads make the entire continuous apron; there is no
            // separate pebble or overdraw. Matching edges seal adjacent tiles.
            assert_eq!(clear.positions.len(), 24);
            assert!(clear.uvs.iter().all(|p| p[0] > 88000. && p[1] < -20000.));
            for p in clear.positions.iter().filter(|p| p[0] == 0.5) {
                assert!(next.positions.iter().any(|q| q[0] == -0.5
                    && (p[1] - q[1]).abs() < 1e-6
                    && (p[2] - q[2]).abs() < 1e-6));
            }
        }
    }
    #[test]
    fn native_leech_sediment_is_bounded_by_existing_crest_and_shore_contact() {
        for (lip, rise) in [(0.0625, 0.0), (0.23, 0.46), (0.31, 1.0)] {
            let edge = Edge {
                origin: Vec3::ZERO,
                along: Vec3::X,
                out: Vec3::Z,
                up: Vec3::Y,
                lip,
                rise,
                span: [-0.495, 0.495],
            };
            let crest = lip + rise * 0.5;
            for y in 44..56 {
                let build = |snow| {
                    let mut m = SurfaceMeshData::default();
                    leech_rod_dress(&mut m, &edge, IVec2::new(64, y), snow);
                    m
                };
                let clear = build(false);
                let snow = build(true);
                assert_eq!(clear.positions, snow.positions);
                assert_ne!(clear.colors, snow.colors);
                assert!(clear.positions.iter().all(|p| p[0].abs() <= 0.495
                    && p[2] >= -0.036
                    && p[2] <= 0.25
                    && p[1] <= crest + 0.001));
                assert!(
                    clear.positions.len() <= 72,
                    "bounded decorative gravel, not riprap"
                );
            }
        }
    }
}
