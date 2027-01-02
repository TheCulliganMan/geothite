//! Individual woodland plants scattered through the union of native tree plots.
//! Legacy maps use their original CC0 Quaternius plants. Minnesota uses the
//! authored seasonal plant and fallen timber models below the canopy.
mod saplings;
mod windfall;
mod woodland;

use crate::{
    foliage::{GroveFamily, Tree},
    mesh::SurfaceMeshData,
};
use bevy::prelude::{Mat3, Quat, Transform, Vec3};
use std::sync::OnceLock;

pub(crate) const SPECIES: usize = 4;
const PALETTE_VARIANTS: usize = SPECIES * 3;
const BOTANICAL: usize = PALETTE_VARIANTS * 3;
const WOODLAND: usize = BOTANICAL + windfall::COUNT;
pub(crate) const VARIANTS: usize = WOODLAND + woodland::COUNT;
pub(crate) const MAX_VERTICES: usize = 20_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plot {
    pub bounds: [f32; 4],
    pub cells: [u8; 2],
    /// Six by six source cells, including a one-cell halo around a 4x4 plot.
    /// Bit (x+1)+(z+1)*6 identifies a recognized plant-bearing tree cell.
    pub occupied: u64,
}
impl Plot {
    pub fn isolated(bounds: [f32; 4]) -> Self {
        let mut result = Self {
            bounds,
            cells: [2, 2],
            occupied: 0,
        };
        for z in 0..2 {
            for x in 0..2 {
                result.occupied |= 1 << ((x + 1) + (z + 1) * 6);
            }
        }
        result
    }
    fn cell(&self) -> [f32; 2] {
        [
            (self.bounds[1] - self.bounds[0]) / self.cells[0] as f32,
            (self.bounds[3] - self.bounds[2]) / self.cells[1] as f32,
        ]
    }
    fn contains(&self, x: i32, z: i32) -> bool {
        (-1..=4).contains(&x)
            && (-1..=4).contains(&z)
            && self.occupied & (1 << ((x + 1) + (z + 1) * 6)) != 0
    }
    /// Clearance to the union's exposed boundary, never an internal plot seam.
    fn clearance(&self, x: f32, z: f32) -> f32 {
        let [w, d] = self.cell();
        let mut distance = w.min(d) * 2.;
        for iz in -1..=self.cells[1] as i32 {
            for ix in -1..=self.cells[0] as i32 {
                if self.contains(ix, iz) {
                    continue;
                }
                let dx = (ix as f32 * w - x).max(x - (ix + 1) as f32 * w).max(0.);
                let dz = (iz as f32 * d - z).max(z - (iz + 1) as f32 * d).max(0.);
                distance = distance.min(dx.hypot(dz));
            }
        }
        distance
    }
}
fn seed(x: i32, z: i32, k: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b9)
        ^ (z as u32).wrapping_mul(0x85ebca6b)
        ^ k.wrapping_mul(0x7feb352d);
    n ^= n >> 16;
    n = n.wrapping_mul(0x846ca68b);
    n ^= n >> 16;
    (n & 65535) as f32 / 65535.
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plant {
    pub variant: usize,
    pub transform: Transform,
}

/// The random field is anchored to source cells, not tree centers or chunks.
/// No border fronds, flat mats, rectangular clipping or stretched prototypes.
pub(crate) fn plants(plot: Plot, base: f32, coordinates: [i32; 2]) -> Vec<Plant> {
    if plot.cells.contains(&0) || plot.cells.iter().any(|&n| n > 4) {
        return Vec::new();
    }
    let [w, d] = plot.cell();
    let unit = w.min(d);
    if unit <= 0. {
        return Vec::new();
    }
    let mut result = Vec::new();
    for iz in 0..plot.cells[1] as i32 {
        for ix in 0..plot.cells[0] as i32 {
            let (x, z) = (coordinates[0] + ix, coordinates[1] + iz);
            for layer in 0..2 {
                let k = layer * 43;
                if seed(x, z, k) > if layer == 0 { 0.94 } else { 0.27 } {
                    continue;
                }
                let u = 0.08 + seed(x, z, k + 1) * 0.84;
                let v = 0.08 + seed(x, z, k + 2) * 0.84;
                let px = (ix as f32 + u) * w;
                let pz = (iz as f32 + v) * d;
                let choice = seed(x, z, k + 3);
                let species = if layer == 1 {
                    2
                } else if choice < 0.38 {
                    0
                } else if choice < 0.77 {
                    1
                } else if choice < 0.91 {
                    2
                } else {
                    3
                };
                let radius = unit
                    * match species {
                        0 => 0.67 + seed(x, z, k + 4) * 0.33,
                        1 => 0.30 + seed(x, z, k + 4) * 0.25,
                        2 => 0.34 + seed(x, z, k + 4) * 0.25,
                        _ => 0.16 + seed(x, z, k + 4) * 0.12,
                    };
                // Varied setbacks leave a scalloped outline only at exposed edges.
                let setback = unit * (0.06 + seed(x, z, k + 5) * 0.19);
                let radius = radius.min(plot.clearance(px, pz) - setback);
                if radius < unit * if species == 3 { 0.12 } else { 0.23 } {
                    continue;
                }
                let tone = ((seed(x.div_euclid(3), z.div_euclid(3), 71) * 3.) as usize).min(2);
                result.push(Plant {
                    variant: species + tone * SPECIES,
                    transform: Transform {
                        translation: Vec3::new(plot.bounds[0] + px, base, plot.bounds[2] + pz),
                        rotation: Quat::from_rotation_y(seed(x, z, k + 6) * std::f32::consts::TAU),
                        scale: Vec3::new(
                            radius,
                            radius
                                * (0.85 + seed(x, z, k + 7) * 0.38)
                                * if species == 0 { 1.65 } else { 1. },
                            radius,
                        ),
                    },
                });
            }
        }
    }
    result
}
/// How much of the source planting to retain under a tree.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Density {
    Sparse,
    Paired,
    Full,
}

/// Keep the same primary plant in each source-anchored 2x2 patch. In
/// sheltered stands also keep its diagonal neighbour, if that root fit.
/// Selection never moves or rescales a plant and is independent of chunk splits.
fn select_plants(plot: Plot, base: f32, coordinates: [i32; 2], density: Density) -> Vec<Plant> {
    let mut result = plants(plot, base, coordinates);
    if density == Density::Full || result.is_empty() {
        return result;
    }
    let [w, d] = plot.cell();
    let mut occupied = 0u16;
    result.retain(|plant| {
        let ix = ((plant.transform.translation.x - plot.bounds[0]) / w).floor() as i32;
        let iz = ((plant.transform.translation.z - plot.bounds[2]) / d).floor() as i32;
        let x = coordinates[0] + ix;
        let z = coordinates[1] + iz;
        let selected = ((seed(x.div_euclid(2), z.div_euclid(2), 137) * 4.) as i32).min(3);
        let corner = x.rem_euclid(2) + z.rem_euclid(2) * 2;
        if corner != selected && !(density == Density::Paired && corner == 3 - selected) {
            return false;
        }
        let bit = 1u16 << (ix + iz * 4);
        if occupied & bit != 0 {
            return false;
        }
        occupied |= bit;
        true
    });
    result
}

#[derive(serde::Deserialize)]
struct Model {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
fn models() -> &'static [Model; SPECIES] {
    static MODELS: OnceLock<[Model; SPECIES]> = OnceLock::new();
    MODELS.get_or_init(|| {
        [
            crate::model_storage::include_model!("models/understory/fern.mesh.json"),
            crate::model_storage::include_model!("models/understory/woodland_stem.mesh.json"),
            crate::model_storage::include_model!("models/understory/clover.mesh.json"),
            crate::model_storage::include_model!("models/understory/wildflower.mesh.json"),
        ]
        .map(|source| {
            let model: Model =
                crate::model_storage::parse(source).expect("validated CC0 woodland plant");
            assert!(model.positions.len() <= MAX_VERTICES);
            assert_eq!(model.normals.len(), model.positions.len());
            assert_eq!(model.colors.len(), model.positions.len());
            assert!(
                model
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < model.positions.len())
            );
            model
        })
    })
}
/// Select only the appearance of an already approved source plant. Do not
/// move or introduce any plant when the ground's live season changes.
pub(crate) fn variant_for_family(variant: usize, family: GroveFamily) -> usize {
    match family {
        GroveFamily::Minnesota { tree, .. } => {
            let winter = tree.is_winter();
            variant % PALETTE_VARIANTS + PALETTE_VARIANTS * if winter { 2 } else { 1 }
        }
        _ => variant % PALETTE_VARIANTS,
    }
}
fn appearance(
    plant: &Plant,
    family: GroveFamily,
    plot: Plot,
    coordinates: [i32; 2],
) -> usize {
    let variant = variant_for_family(plant.variant, family);
    // Only the primary layer receives a focal piece. Preserve the secondary
    // sedge on the same square as a soft edge around it.
    if variant < PALETTE_VARIANTS || variant % SPECIES == 2 {
        return variant;
    }
    let winter = variant >= PALETTE_VARIANTS * 2;
    windfall::select(plant, plot, coordinates, family, winter)
        .map_or(variant, |accent| BOTANICAL + accent)
}

pub(crate) fn ground_plants(
    plot: Plot,
    base: f32,
    coordinates: [i32; 2],
    family: GroveFamily,
    density: Density,
) -> Vec<Plant> {
    let mut plants = select_plants(plot, base, coordinates, density);
    for plant in &mut plants {
        plant.variant = appearance(plant, family, plot, coordinates);
    }
    if let GroveFamily::Minnesota { tree, .. } = family
        && !tree.is_winter()
    {
        woodland::dress(&mut plants, plot, base, coordinates);
    }
    plants
}

fn native_models() -> &'static [Model; SPECIES * 2] {
    static MODELS: OnceLock<[Model; SPECIES * 2]> = OnceLock::new();
    MODELS.get_or_init(|| {
        [
            crate::model_storage::include_model!("models/northstar_woodlands/fern_green.mesh.json"),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/shrub_green.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/sedge_green.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/wildflower_green.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/fern_winter.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/shrub_winter.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/sedge_winter.mesh.json"
            ),
            crate::model_storage::include_model!(
                "models/northstar_woodlands/wildflower_winter.mesh.json"
            ),
        ]
        .map(|source| {
            let model: Model =
                crate::model_storage::parse(source).expect("checked Northstar Blender botanical");
            assert!(model.positions.len() <= 1100 && model.indices.len() <= 5400);
            assert_eq!(model.positions.len(), model.normals.len());
            assert_eq!(model.positions.len(), model.colors.len());
            assert!(
                model
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < model.positions.len())
            );
            model
        })
    })
}
/// Reserved source-native plant flex. The root never moves. Different
/// species have different stiffness; dormant winter stalks retain their
/// own silhouettes instead of behaving like rubber summer grass.
pub(crate) const NATIVE_SWAY_TAG: f32 = 86600.;
fn authored_flex(height: f32, species: usize, winter: bool) -> f32 {
    let stem = [0.12, 0.065, 0.21, 0.16][species];
    let h = height.max(0.);
    h * (h / 0.36).clamp(0., 1.) * stem * if winter { 0.66 } else { 1. }
}

pub(crate) fn prototype(variant: usize) -> SurfaceMeshData {
    if let Some(index) = variant.checked_sub(WOODLAND) {
        return woodland::prototype(index);
    }
    if let Some(index) = variant.checked_sub(BOTANICAL)
        && let Some(mesh) = windfall::prototype(index)
    {
        return mesh;
    }
    let native = variant >= PALETTE_VARIANTS;
    let winter = variant >= PALETTE_VARIANTS * 2;
    let model = if native {
        &native_models()[variant % SPECIES + if winter { SPECIES } else { 0 }]
    } else {
        &models()[variant % SPECIES]
    };
    let tone = (variant % PALETTE_VARIANTS) / SPECIES;
    let mut mesh = SurfaceMeshData {
        positions: model.positions.clone(),
        normals: model.normals.clone(),
        colors: model.colors.clone(),
        indices: model.indices.clone(),
        uvs: vec![[0.; 2]; model.positions.len()],
        ..Default::default()
    };
    if native {
        for (p, uv) in mesh.positions.iter().zip(&mut mesh.uvs) {
            *uv = [
                NATIVE_SWAY_TAG,
                authored_flex(p[1], variant % SPECIES, winter),
            ];
        }
    }
    for c in &mut mesh.colors {
        if native {
            // The native Blender materials are already botanical paint;
            // preserve their berry, petal, bark and dormant straw pigments.
            let [r, g, b, _] = *c;
            if g > r * 1.15 && g > b * 1.2 && !winter {
                let tint = [[0.89, 0.94, 0.88], [1., 1., 1.], [1.04, 1.07, 0.97]][tone];
                for (channel, factor) in c[..3].iter_mut().zip(tint) {
                    *channel = (*channel * factor).min(1.);
                }
            }
            continue;
        }
        if variant % SPECIES != 3 || (c[1] > c[0] * 1.15 && c[1] > c[2] * 1.2) {
            // The source kit includes purple clover and autumn leaves. Preserve
            // their painted veins/gradients while fitting evergreen woodland.
            let luminance = (c[0] * 0.25 + c[1] * 0.60 + c[2] * 0.15).max(0.045);
            let palette = [[0.35, 0.72, 0.36], [0.48, 0.94, 0.34], [0.52, 0.94, 0.52]][tone];
            *c = [
                luminance * palette[0],
                luminance * palette[1],
                luminance * palette[2],
                1.,
            ];
        }
    }
    mesh
}
/// The same authored sedge is used at the existing steep Minnesota lake
/// bank anchor. Only appearance is substituted; callers own its exact root.
pub(crate) fn append_native_sedge(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    scale: Vec3,
    yaw: f32,
    winter: bool,
) {
    append_native_bank_plant(mesh,root,scale,yaw,winter,2)
}
/// Existing original native wildflower/dormant perennial mesh on an exact
/// site-specific planting bed. Identical motion system, seasonal palette,
/// rooting contract and bounded footprint as the authored sedge.
pub(crate) fn append_native_perennial(
    mesh:&mut SurfaceMeshData,root:Vec3,scale:Vec3,yaw:f32,winter:bool,
) {
    append_native_bank_plant(mesh,root,scale,yaw,winter,3)
}
fn append_native_bank_plant(
    mesh:&mut SurfaceMeshData,root:Vec3,scale:Vec3,yaw:f32,winter:bool,species:usize,
) {
    let model = &native_models()[species + if winter { SPECIES } else { 0 }];
    let first = mesh.positions.len() as u32;
    let turn = Quat::from_rotation_y(yaw);
    for i in 0..model.positions.len() {
        mesh.positions
            .push((root + turn * (Vec3::from_array(model.positions[i]) * scale)).to_array());
        mesh.normals
            .push((turn * (Vec3::from_array(model.normals[i]) / scale).normalize()).to_array());
        mesh.colors.push(model.colors[i]);
        mesh.uvs.push([
            NATIVE_SWAY_TAG,
            authored_flex(model.positions[i][1], species, winter) * scale.y,
        ]);
    }
    mesh.indices
        .extend(model.indices.iter().map(|&i| first + i));
}
pub(crate) fn append(
    mesh: &mut SurfaceMeshData,
    plot: Plot,
    base: f32,
    _tile: f32,
    coordinates: [i32; 2],
    family: GroveFamily,
) {
    static MESHES: OnceLock<[OnceLock<SurfaceMeshData>; VARIANTS]> = OnceLock::new();
    let prototypes = MESHES.get_or_init(|| std::array::from_fn(|_| OnceLock::new()));
    for plant in ground_plants(plot, base, coordinates, family, Density::Full) {
        let variant = plant.variant;
        let source = prototypes[variant].get_or_init(|| prototype(variant));
        append_plant(mesh, source, plant.transform, variant >= BOTANICAL);
    }
}

/// Keep a cuttable tree distinct from the tall surrounding forest. The
/// whole crown fits within its own plot, including the authored lean.
pub(crate) fn append_cuttable(
    mesh: &mut SurfaceMeshData,
    [west, east, north, south]: [f32; 4],
    height: f32,
    tree: Tree,
    [x, z]: [i32; 2],
) -> bool {
    let Some(index) = saplings::variant(tree) else { return false };
    let Some(source) = saplings::prototype(index) else { return false };
    let top = source.positions.iter().map(|p| p[1]).fold(0., f32::max);
    if top <= 0. {
        return false;
    }
    let transform = Transform {
        translation: Vec3::new((west + east) * 0.5, 0., (north + south) * 0.5),
        rotation: Quat::from_rotation_y(seed(x, z, 19) * std::f32::consts::TAU),
        scale: Vec3::new(
            (east - west) * 0.49,
            height * (0.9 + seed(x, z, 71) * 0.1) / top,
            (south - north) * 0.49,
        ),
    };
    append_plant(mesh, &source, transform, true);
    true
}

fn append_plant(
    mesh: &mut SurfaceMeshData,
    source: &SurfaceMeshData,
    transform: Transform,
    botanical: bool,
) {
    let first = mesh.positions.len() as u32;
    let normals = Mat3::from_quat(transform.rotation)
        * Mat3::from_diagonal(transform.scale.recip());
    mesh.positions.extend(source.positions.iter().map(|&p| {
        transform.transform_point(Vec3::from_array(p))
            .to_array()
    }));
    mesh.normals.extend(
        source
            .normals
            .iter()
            .map(|&n| (normals * Vec3::from_array(n)).normalize().to_array()),
    );
    mesh.colors.extend_from_slice(&source.colors);
    mesh.uvs.extend(source.uvs.iter().map(|&uv| {
        if uv[0] == NATIVE_SWAY_TAG || botanical {
            [uv[0], uv[1] * transform.scale.y]
        } else {
            uv
        }
    }));
    mesh.indices
        .extend(source.indices.iter().map(|&i| first + i));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_plant_motion_is_rooted_and_winter_is_stiffer() {
        for species in 0..SPECIES {
            let clear = prototype(PALETTE_VARIANTS + species);
            let winter = prototype(PALETTE_VARIANTS * 2 + species);
            for mesh in [&clear, &winter] {
                assert!(
                    mesh.uvs
                        .iter()
                        .all(|uv| uv[0] == NATIVE_SWAY_TAG && uv[1] >= 0.)
                );
                assert!(
                    mesh.positions
                        .iter()
                        .zip(&mesh.uvs)
                        .all(|(p, uv)| p[1] > 0. || uv[1] == 0.)
                );
                assert!(mesh.uvs.iter().any(|uv| uv[1] > 0.));
            }
            assert!(authored_flex(0.7, species, true) < authored_flex(0.7, species, false));
            assert!(prototype(species).uvs.iter().all(|uv| *uv == [0., 0.]));
        }
    }

    #[test]
    fn northstar_botanicals_change_season_without_changing_source_placement() {
        let clear = GroveFamily::Minnesota {
            tree: Tree::AtlasSpruce,
            kanto: false,
        };
        let winter = GroveFamily::Minnesota {
            tree: Tree::SnowSpruce,
            kanto: false,
        };
        for variant in 0..PALETTE_VARIANTS {
            assert_eq!(variant_for_family(variant, GroveFamily::JohtoPine), variant);
            let g = prototype(variant_for_family(variant, clear));
            let w = prototype(variant_for_family(variant, winter));
            assert_ne!(g.colors, w.colors);
            assert!(g.indices.len() / 3 < 1800 && w.indices.len() / 3 < 1800);
        }
        let plot = Plot::isolated([0., 32., 0., 32.]);
        let summer = plants(plot, 0., [14, 16]).into_iter().map(|mut p| {
            p.variant = variant_for_family(p.variant, clear);
            p
        });
        let cold = plants(plot, 0., [14, 16]).into_iter().map(|mut p| {
            p.variant = variant_for_family(p.variant, winter);
            p
        });
        assert!(
            summer
                .zip(cold)
                .all(|(a, b)| a.transform == b.transform
                    && a.variant + PALETTE_VARIANTS == b.variant)
        );
    }

    #[test]
    fn splitting_connected_plots_preserves_every_world_anchored_plant() {
        let mask = (0..4)
            .flat_map(|z| (0..4).map(move |x| 1u64 << ((x + 1) + (z + 1) * 6)))
            .sum();
        let whole = Plot {
            bounds: [0., 32., 0., 32.],
            cells: [4, 4],
            occupied: mask,
        };
        let left = Plot {
            bounds: [0., 16., 0., 32.],
            cells: [2, 4],
            occupied: mask,
        };
        let mut right_mask = 0;
        for z in 0..4 {
            for x in -1..2 {
                right_mask |= 1 << ((x + 1) + (z + 1) * 6);
            }
        }
        let right = Plot {
            bounds: [16., 32., 0., 32.],
            cells: [2, 4],
            occupied: right_mask,
        };
        for density in [Density::Full, Density::Sparse, Density::Paired] {
            let mut split = select_plants(left, 3., [0, 0], density);
            split.extend(select_plants(right, 3., [2, 0], density));
            let all = select_plants(whole, 3., [0, 0], density);
            assert_eq!(split.len(), all.len());
            for plant in all {
                assert!(
                    split.contains(&plant),
                    "plant changes at internal plot seam: {plant:?}"
                );
            }
            if split.len() > 4 {
                assert!(
                    split
                        .iter()
                        .any(|p| (p.transform.translation.x - 16.).abs() < p.transform.scale.x)
                );
            }
        }
    }
    #[test]
    fn adaptive_cover_retains_exact_original_plants_with_a_bounded_draw_budget() {
        let mut dense_count = 0;
        let mut adaptive_count = 0;
        for z in -16..16 {
            for x in -16..16 {
                let plot = Plot::isolated([0., 32., 0., 32.]);
                let dense = plants(plot, 3., [x * 2, z * 2]);
                let sparse = select_plants(plot, 3., [x * 2, z * 2], Density::Sparse);
                let paired = select_plants(plot, 3., [x * 2, z * 2], Density::Paired);
                assert!(paired.len() <= 2);
                assert!(sparse.iter().all(|plant| paired.contains(plant)));
                assert!(paired.iter().all(|plant| dense.contains(plant)));
                assert!(
                    sparse.len() <= 1,
                    "one decorative draw per aligned 2x2 source patch"
                );
                assert!(
                    sparse.iter().all(|plant| dense.contains(plant)),
                    "retain exact source transforms and geometry"
                );
                assert_eq!(sparse, select_plants(plot, 3., [x * 2, z * 2], Density::Sparse));
                dense_count += dense.len();
                adaptive_count += sparse.len();
            }
        }
        assert!(adaptive_count > 0);
        assert!(adaptive_count * 3 < dense_count);
    }

    #[test]
    fn plants_have_varied_silhouettes_and_irregular_exposed_edges() {
        let mut species = std::collections::HashSet::new();
        let mut setbacks = Vec::new();
        for x in -12..12 {
            let plot = Plot::isolated([0., 16., 0., 16.]);
            let plants = plants(plot, 3., [x, 17]);
            assert_eq!(plants, super::plants(plot, 3., [x, 17]));
            for p in plants {
                species.insert(p.variant % SPECIES);
                let root = p.transform.translation;
                let edge = root.x.min(16. - root.x).min(root.z).min(16. - root.z);
                assert!(
                    edge > p.transform.scale.x,
                    "plants must stay off authored paths"
                );
                assert_eq!(root.y, 3.);
                assert_eq!(p.transform.scale.x, p.transform.scale.z);
                setbacks.push(edge - p.transform.scale.x);
            }
        }
        assert_eq!(species.len(), SPECIES);
        assert!(
            setbacks.iter().copied().fold(0., f32::max)
                - setbacks.iter().copied().fold(f32::INFINITY, f32::min)
                > 2.
        );
    }
    #[test]
    fn imported_plants_are_grounded_finite_and_use_real_leaf_silhouettes() {
        for variant in 0..VARIANTS {
            let mesh = prototype(variant);
            assert!(mesh.positions.len() > 100 && mesh.positions.len() <= MAX_VERTICES);
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| p[1] >= 0. && p[0].hypot(p[2]) <= 1.0001)
            );
            assert!(mesh.positions.iter().any(|p| p[1] == 0.));
            assert!(
                mesh.normals
                    .iter()
                    .all(|n| (Vec3::from_array(*n).length() - 1.).abs() < 0.001)
            );
            if variant < PALETTE_VARIANTS {
                assert!(mesh.uvs.iter().all(|&uv| uv == [0.; 2]));
            } else {
                assert!(mesh.uvs.iter().all(|&[role, bend]| {
                    let live_shoot = variant >= BOTANICAL && crate::foliage::calendar::Leaf::ALL
                        .iter()
                        .any(|species| role == species.tag(0.));
                    (role == NATIVE_SWAY_TAG || live_shoot) && bend.is_finite() && bend >= 0.
                }));
            }
            assert!(mesh.colors.iter().all(|c| c[3] == 1.));
        }
    }
}
