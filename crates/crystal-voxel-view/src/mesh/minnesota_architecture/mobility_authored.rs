//! Fit the editable Northstar buildings and landmarks to their native lots.
//! GLBs supply rendering geometry and material coordinates only.
use super::super::fair_wheel_motion;
use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::{city_lights, model_storage, scenery_finish};
use bevy::prelude::Vec3;
use std::sync::OnceLock;
#[path = "mankato_roof_snow.rs"]
mod mankato_roof_snow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::mesh) enum Asset {
    Mobility,
    Pulse,
    Device,
    Seed,
    Archive,
    Bungalow,
    Store,
    Lodge,
    GateFive,
    Spoon,
    Wheel,
    Depot,
    Foundry,
    Fossil,
    Millstone,
    Capitol,
}
impl Asset {
    fn source(self) -> model_storage::Source<'static> {
        match self {
            Self::Mobility => {
                model_storage::include_model!("models/northstar_architecture/mobility-lab.glb")
            }
            Self::Pulse => {
                model_storage::include_model!("models/northstar_architecture/pulse-lab.glb")
            }
            Self::Device => {
                model_storage::include_model!("models/northstar_architecture/device-lab.glb")
            }
            Self::Seed => {
                model_storage::include_model!("models/northstar_architecture/seed-house.glb")
            }
            Self::Archive => {
                model_storage::include_model!("models/northstar_architecture/river-archive.glb")
            }
            Self::Bungalow => {
                model_storage::include_model!("models/northstar_architecture/bungalow.glb")
            }
            Self::Store => {
                model_storage::include_model!("models/northstar_architecture/store.glb")
            }
            Self::Lodge => {
                model_storage::include_model!("models/northstar_architecture/lodge.glb")
            }
            Self::GateFive => {
                model_storage::include_model!("models/northstar_architecture/fair-gate-five.glb")
            }
            Self::Spoon => {
                model_storage::include_model!("models/northstar_architecture/spoon.glb")
            }
            Self::Wheel => {
                model_storage::include_model!("models/northstar_architecture/wheel.glb")
            }
            Self::Depot => {
                model_storage::include_model!("models/northstar_architecture/depot.glb")
            }
            Self::Foundry => {
                model_storage::include_model!("models/northstar_architecture/foundry.glb")
            }
            Self::Fossil => {
                model_storage::include_model!("models/northstar_architecture/fossil.glb")
            }
            Self::Millstone => {
                model_storage::include_model!("models/northstar_architecture/millstone.glb")
            }
            Self::Capitol => {
                model_storage::include_model!("models/northstar_architecture/capitol.glb")
            }
        }
    }
    fn width(self) -> f32 {
        match self {
            Self::Depot => 28.,
            Self::Foundry | Self::Millstone => 20.,
            Self::Pulse | Self::Device | Self::Capitol => 16.,
            Self::Bungalow | Self::Store | Self::Lodge | Self::Wheel | Self::Fossil => 8.,
            _ => 12.,
        }
    }
    pub(super) fn fits(self, width: f32, door: f32) -> bool {
        width == self.width() && door == self.door()
    }
    fn door(self) -> f32 {
        match self {
            Self::GateFive => 6.,
            Self::Depot => 13.,
            Self::Foundry | Self::Millstone => 9.,
            Self::Capitol => 5.,
            Self::Fossil => 3.,
            Self::Pulse | Self::Device => 11.,
            Self::Bungalow | Self::Store | Self::Lodge => 3.,
            _ => 7.,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    Stone,
    Roof,
    Timber,
    Glass,
    Light,
    Metal,
    Paint,
}
#[derive(Clone)]
struct Piece {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
    // Only grain and glazing need per-vertex coordinates.
    surface_uvs: Vec<[f32; 2]>,
    pigment: [f32; 4],
    finish: Finish,
    roughness: f32,
    metallic: f32,
    wheel_part: fair_wheel_motion::Part,
    gate_header: bool,
    spoon_role: u8,
    roof_part: mankato_roof_snow::Part,
}

// These named parts are the actual authored span in the Gate Five GLB,
// verified against its source Blender objects. Do not classify by height:
// the high copper pier crowns and numbered pier plaques must stay solid.
fn gate_header(name: &str) -> bool {
    [
        "Structural curved bronze iron arch",
        "Arch gilded relief",
        "Arch purlin",
        "Arched gate identity enamel slab",
        "Brass sign border",
        "Original northbound fair lettering",
        "Original southbound city lettering",
        "Blue and brass Gate 5 crest",
        "Inset enamel gate crest",
        "Gate numeral",
    ]
    .iter()
    .any(|prefix| name.starts_with(*prefix))
}

fn finish(name: &str) -> Finish {
    if name.contains("glass") {
        Finish::Glass
    } else if name.starts_with("timber ") {
        Finish::Timber
    } else if name.starts_with("light") {
        Finish::Light
    } else if name.contains("limestone")
        || name.contains("brick")
        || name == "sandstone"
        || name == "mortar"
    {
        Finish::Stone
    } else if name.starts_with("roof ") {
        Finish::Roof
    } else if name.contains("stainless")
        || name.contains("copper")
        || name.contains("navy")
        || name.contains("louver")
        || name.contains("brass")
        || name.contains("ironwork")
    {
        Finish::Metal
    } else {
        Finish::Paint
    }
}

// Project along the width of the actual opening, including on a side wall
// where X spans only the glass thickness. Cache in model space so a wider
// lot or a reflected entrance cannot change the selected plane.
fn pane_uvs(positions: &[[f32; 3]], material: &str) -> Vec<[f32; 2]> {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for &point in positions {
        let p = Vec3::from_array(point);
        low = low.min(p);
        high = high.max(p);
    }
    let span = (high - low).max(Vec3::splat(0.0001));
    let skylight = material.starts_with("glass skylight");
    let lit = !skylight && material != "glass shaded";
    positions
        .iter()
        .map(|&point| {
            let p = (Vec3::from_array(point) - low) / span;
            let coordinates = if skylight {
                [p.x, p.z]
            } else if span.z > span.x {
                [p.z, p.y]
            } else {
                [p.x, p.y]
            };
            scenery_finish::source_glass_uv(coordinates, lit)
        })
        .collect()
}

fn model(asset: Asset) -> Option<&'static Vec<Piece>> {
    static M: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static P: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static D: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static S: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static A: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static B: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static T: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static L: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static G: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static SP: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static W: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static DP: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static FM: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static FL: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static ME: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static CH: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    let cache = match asset {
        Asset::Mobility => &M,
        Asset::Pulse => &P,
        Asset::Device => &D,
        Asset::Seed => &S,
        Asset::Archive => &A,
        Asset::Bungalow => &B,
        Asset::Store => &T,
        Asset::Lodge => &L,
        Asset::GateFive => &G,
        Asset::Spoon => &SP,
        Asset::Wheel => &W,
        Asset::Depot => &DP,
        Asset::Foundry => &FM,
        Asset::Fossil => &FL,
        Asset::Millstone => &ME,
        Asset::Capitol => &CH,
    };
    cache.get_or_init(|| decode(asset)).as_ref()
}
fn decode(asset: Asset) -> Option<Vec<Piece>> {
    let out = model_storage::geometry::read(asset.source(), 240_000, |part| {
        let material = part.material.name().unwrap_or("");
        let pbr = part.material.pbr_metallic_roughness();
        let finish = finish(material);
        let surface_uvs = match finish {
            Finish::Glass => pane_uvs(&part.positions, material),
            Finish::Timber => {
                let grain = part.tex_coords?;
                if grain.len() != part.positions.len()
                    || grain.iter().flatten().any(|v| !(0. ..16.).contains(v))
                {
                    return None;
                }
                grain.into_iter()
                    .map(|[u, v]| [u, scenery_finish::TOWN_TIMBER_BASE + v])
                    .collect()
            }
            _ => Vec::new(),
        };
        Some(Piece {
            positions: part.positions,
            normals: part.normals,
            indices: part.indices,
            surface_uvs,
            pigment: pbr.base_color_factor(),
            finish,
            roughness: pbr.roughness_factor(),
            metallic: pbr.metallic_factor(),
            wheel_part: fair_wheel_motion::role(part.node),
            gate_header: gate_header(part.node),
            roof_part: mankato_roof_snow::role(part.node),
            spoon_role: match material {
                "lacquer vermilion" => 1,
                "stem bronze" => 2,
                "stainless polished" | "stainless underside" => 3,
                _ => 0,
            },
        })
    })?;
    let depth = match asset {
        Asset::GateFive => 4.,
        Asset::Wheel => 6.,
        Asset::Depot => 12.,
        Asset::Foundry | Asset::Millstone => 16.,
        _ => 8.,
    };
    let high = match asset {
        Asset::Mobility => 11.8,
        Asset::Wheel | Asset::Foundry | Asset::Millstone => 12.6,
        Asset::Capitol => 11.4,
        Asset::Depot => 10.6,
        _ => 7.,
    };
    if out
        .iter()
        .flat_map(|p| p.positions.iter())
        .any(|&[x, y, z]| {
            x < -0.02
                || x > asset.width() + 0.02
                || y < -0.02
                || y > high
                || z < -depth - 0.02
                || z > 0.02
        })
    {
        return None;
    }
    Some(out)
}
pub(in crate::mesh) fn append(
    asset: Asset,
    target: &mut SurfaceMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    snowy: bool,
) -> bool {
    let unit = grid.tile_height;
    if unit <= 0. || grid.tile_width <= 0. {
        return false;
    }
    let scale = Vec3::new(grid.tile_width, unit, unit);
    let origin = Vec3::new(west, 0., south);
    append_transformed(asset, target, origin, scale, snowy, 0)
}

/// Reuse the authored mesh only inside an already authenticated whole native
/// course. Fit a single affine model about the actual paired door axis; even
/// mirrored storefronts preserve normals and do not spill into an adjacent lot.
pub(in crate::mesh) fn append_fitted(
    asset: Asset,
    target: &mut SurfaceMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    width: usize,
    depth: usize,
    entrance: usize,
    snowy: bool,
    variant: u8,
) -> bool {
    if !matches!(asset, Asset::Bungalow | Asset::Store | Asset::Lodge)
        || !matches!(
            (width, entrance),
            (8, 3 | 5) | (12, 5 | 7) | (16, 5 | 7 | 9)
        )
        || !(4..=12).contains(&depth)
        || grid.tile_width <= 0.
        || grid.tile_height <= 0.
    {
        return false;
    }
    let mirror = entrance * 2 > width;
    let left = if mirror { 5. } else { 3. };
    let right = 8. - left;
    let sx = (entrance as f32 / left)
        .min((width - entrance) as f32 / right)
        .min(1.55);
    let scale = Vec3::new(
        grid.tile_width * sx * if mirror { -1. } else { 1. },
        grid.tile_height * if depth <= 4 { 0.84 } else { 1. },
        grid.tile_height * depth as f32 / 8.,
    );
    let origin = Vec3::new(
        west + grid.tile_width * entrance as f32 - scale.x * asset.door(),
        0.,
        south,
    );
    append_transformed(asset, target, origin, scale, snowy, variant)
}

// Preserve the previous park landmark's actual spoon anchor at pool
// center, rather than creating a new source claim or changing its water.
pub(in crate::mesh) fn append_spoon(
    target: &mut SurfaceMeshData,
    at: Vec3,
    unit: f32,
    snowy: bool,
) -> bool {
    if unit <= 0. {
        return false;
    }
    append_transformed(
        Asset::Spoon,
        target,
        at + Vec3::Z * 4. * unit,
        Vec3::splat(unit),
        snowy,
        0,
    )
}

// Retain authenticated GLB topology and bowl contact; refine the cherry's
// upper shoulders, narrowed base, deep stem cleft and curved bronze stem.
fn spoon_shape(p: Vec3, role: u8) -> Vec3 {
    let center=Vec3::new(9.04,2.45,-4.03);
    let v=p-center;
    if role==1 {
        let h=(v.y/1.13).clamp(-1.,1.);
        let shoulder=((h-0.31)/0.46).powi(2);
        let flare=1.0+0.11*(-shoulder).exp()+0.13*h;
        let cleft=(-((v.x/0.42).powi(2)+(v.z/0.48).powi(2))).exp()
            * ((h-0.35)/0.65).clamp(0.,1.).powi(2);
        center+Vec3::new(v.x*flare+0.045*h,v.y-0.25*cleft,v.z*flare*1.035)
    } else if role==2 {
        let t=((v.y-1.0)/1.44).clamp(0.,1.);
        center+Vec3::new(v.x-0.29*t*t+0.045,v.y-0.23*(1.-t).powi(2),v.z-0.20*t*t)
    } else { p }
}
fn spoon_normal(p: Vec3, n: Vec3, role: u8) -> Vec3 {
    if role!=1 && role!=2 { return n; }
    let ref_axis=if n.y.abs()>0.8 {Vec3::X} else {Vec3::Y};
    let t=ref_axis.cross(n).normalize_or_zero();
    let b=n.cross(t).normalize_or_zero();
    let step=0.002;
    let a=spoon_shape(p+t*step,role)-spoon_shape(p-t*step,role);
    let c=spoon_shape(p+b*step,role)-spoon_shape(p-b*step,role);
    a.cross(c).normalize_or_zero()
}
fn append_transformed(
    asset: Asset,
    target: &mut SurfaceMeshData,
    origin: Vec3,
    scale: Vec3,
    snowy: bool,
    variant: u8,
) -> bool {
    let Some(model) = model(asset) else {
        return false;
    };
    let owner = target.positions.len();
    // Gate span is contiguous after the solid masonry: one reveal group,
    // not individual fading sign letters, arch beams or medallions.
    let mut header_start = None;
    let pieces = model
        .iter()
        .filter(|p| asset != Asset::GateFive || !p.gate_header)
        .chain(model.iter().filter(|p| asset == Asset::GateFive && p.gate_header));
    for primitive in pieces {
        let start = target.positions.len();
        if asset == Asset::GateFive && primitive.gate_header {
            header_start.get_or_insert(start);
        }
        // Never interpolate packed factors with a paint tag on bevels.
        // Use one finish across the piece if it carries winter accumulation.
        let paint = if primitive.finish == Finish::Metal
            && !(snowy
                && (asset == Asset::Spoon || primitive.positions.iter().any(|p| p[1] > 3.92)))
        {
            scenery_finish::material_uv(primitive.roughness, primitive.metallic)
        } else {
            scenery_finish::ATLAS_PAINT_UV
        };
        for tri in primitive.indices.chunks_exact(3) {
            let [a, mut b, mut c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if scale.x < 0. {
                std::mem::swap(&mut b, &mut c);
            }
            let points =
                [a, b, c].map(|i| {
                    let p=Vec3::from_array(primitive.positions[i]);
                    origin+scale*if asset==Asset::Spoon {spoon_shape(p,primitive.spoon_role)} else {p}
                });
            if (points[1] - points[0])
                .cross(points[2] - points[0])
                .length_squared()
                < 0.0000001
            {
                continue;
            }
            let base = target.positions.len() as u32;
            // Terrain passes retain 4-vertex face layout; the padded corner
            // is not indexed by a second degenerate triangle.
            for i in [a, b, c, a] {
                let p = Vec3::from_array(primitive.positions[i]);
                let n=Vec3::from_array(primitive.normals[i]);
                let normal = ((if asset==Asset::Spoon {spoon_normal(p,n,primitive.spoon_role)} else {n})/scale).normalize();
                let q = origin+scale*if asset==Asset::Spoon {spoon_shape(p,primitive.spoon_role)} else {p};
                let mut color = primitive.pigment;
                if asset==Asset::Spoon && primitive.spoon_role==1 {
                    let h=((p.y-1.32)/2.26).clamp(0.,1.);
                    color=[0.34+0.38*h,0.009+0.023*h,0.025+0.023*h,1.];
                } else if asset==Asset::Spoon && primitive.spoon_role==2 {
                    color=[0.14,0.105,0.055,1.];
                }
                if matches!(asset, Asset::Bungalow | Asset::Store | Asset::Lodge)
                    && primitive.finish == Finish::Roof
                    && variant >= 3
                {
                    // Exact Mankato bluff homes: stone cottage slate, music
                    // porch berry, brick college flats plum. These are native
                    // art's own pigments, never generic location hashes.
                    if let Some(pigment) = [
                        [0.055, 0.100, 0.185], // sRGB #424b78 slate hue
                        [0.33, 0.043, 0.076],  // sRGB #9c3a4e berry
                        [0.083, 0.038, 0.15],  // sRGB #51406c plum
                    ]
                    .get((variant - 3) as usize)
                    {
                        for k in 0..3 {
                            color[k] = color[k] * 0.15 + pigment[k] * 0.85;
                        }
                    }
                } else if matches!(asset, Asset::Bungalow | Asset::Store | Asset::Lodge)
                    && primitive.finish == Finish::Roof
                    && variant % 3 != 0
                {
                    let tint = if variant % 3 == 1 {
                        [0.16, 0.24, 0.23]
                    } else {
                        [0.27, 0.18, 0.12]
                    };
                    for k in 0..3 {
                        color[k] = color[k] * 0.72 + tint[k] * 0.28;
                    }
                }
                // Preserve authored base colors, per-material optics and
                // smooth normals with the live field shader; winter coats
                // only upward roof and coping surfaces, never glass or letters.
                let winter_dusting=snowy
                    && (p.y > 3.92
                        || (primitive.finish == Finish::Roof && p.y > 2.5)
                        || (asset == Asset::Spoon
                            && primitive.finish == Finish::Metal
                            && p.y > 0.20))
                    && normal.y > 0.72
                    && matches!(
                        primitive.finish,
                        Finish::Metal | Finish::Roof | Finish::Stone
                    );
                let bluff_snow=mankato_roof_snow::cover(asset==Asset::Bungalow,variant,snowy,primitive.finish==Finish::Roof,primitive.roof_part,p.y,normal.y);
                if let Some(snow)=bluff_snow {color[..3].copy_from_slice(&snow);}
                if bluff_snow.is_none() && winter_dusting {
                    let alpha = 0.72 + (normal.y - 0.72).max(0.) * 0.4;
                    for k in 0..3 {
                        color[k] += ([0.83, 0.91, 0.98][k] - color[k]) * alpha;
                    }
                }
                let mut uv = match primitive.finish {
                    Finish::Glass | Finish::Timber => primitive.surface_uvs[i],
                    Finish::Stone => [
                        p.x,
                        scenery_finish::TOWN_PAINT_BASE + 32. + p.y.min(7.) * 0.27,
                    ],
                    Finish::Roof if asset == Asset::Bungalow => [
                        p.x,
                        scenery_finish::TOWN_PAINT_BASE + 64. + p.y * 0.27,
                    ],
                    Finish::Roof => [p.x, scenery_finish::TOWN_SLATE_BASE + p.y.min(7.) * 0.27],
                    _ => paint,
                };
                if bluff_snow.is_some() { uv=scenery_finish::ATLAS_PAINT_UV; }
                if asset==Asset::Spoon {
                    uv=crate::mesh::park_basin::sculpture_tag(primitive.spoon_role);
                }
                if asset == Asset::Wheel {
                    let light = primitive.finish == Finish::Light;
                    uv = fair_wheel_motion::uv(primitive.wheel_part, p, scale, light).unwrap_or(
                        if light {
                            [0., city_lights::UV_BASE + 2.]
                        } else {
                            uv
                        },
                    );
                }
                target.positions.push(q.to_array());
                target.normals.push(normal.to_array());
                target.colors.push(color);
                target.uvs.push(uv);
            }
            target
                .indices
                .extend_from_slice(&[base, base + 1, base + 2]);
        }
        let end = target.positions.len();
        if end == start {
            continue;
        }
        if primitive.finish == Finish::Light {
            if asset != Asset::Wheel {
                city_lights::mark_window(target, start..end, owner, false);
            }
            // Wheel bulbs already carry their motion/emission tag, avoiding
            // point light allocation and keeping each light on its real car.
        }
    }
    if let Some(start) = header_start
        && start < target.positions.len()
    {
        target.cutaway_ranges.push(start..target.positions.len());
    }
    target.positions.len() > owner
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_glb_is_dimensioned_materialized_and_seasonal_in_native_lot() {
        for asset in [
            Asset::Mobility,
            Asset::Pulse,
            Asset::Device,
            Asset::Seed,
            Asset::Archive,
        ] {
            let m = model(asset).expect("actual authored binary asset");
            assert!(m.len() > 100, "{asset:?}");
            assert!(
                m.iter()
                    .any(|p| p.finish == Finish::Glass && p.roughness < 0.25)
            );
            assert!(
                m.iter()
                    .any(|p| p.finish == Finish::Metal && p.metallic > 0.6)
            );
            let grid = GridGeometry {
                width: asset.width() as usize,
                height: 8,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut clear = SurfaceMeshData::default();
            let mut snow = SurfaceMeshData::default();
            assert!(append(asset, &mut clear, &grid, 0., 0., false));
            assert!(append(asset, &mut snow, &grid, 0., 0., true));
            assert_eq!(clear.positions, snow.positions);
            assert_eq!(clear.indices, snow.indices);
            assert_ne!(clear.colors, snow.colors);
            assert!(
                clear.positions.iter().all(|&[x, y, z]| x >= -0.2
                    && x <= asset.width() * 8. + 0.2
                    && y >= -0.2
                    && z >= -64.2
                    && z <= 0.2),
                "{asset:?}"
            );
            assert!(clear.normals.iter().flatten().all(|v| v.is_finite()));
            assert!(
                clear
                    .uvs
                    .iter()
                    .any(|&u| scenery_finish::source_glass_coordinates(u).is_some())
            );
            assert!(clear.indices.len() > 30_000);
            // Materialized symmetrical entry leaf geometry centered on
            // the exact native source-cell warp, not a scaled approximation.
            let x = asset.door() * 8.;
            assert!(
                clear
                    .positions
                    .iter()
                    .any(|p| (p[0] - x).abs() < 0.4 && p[1] < 4. && p[2] > -5.0)
            );
        }
    }

    #[test]
    fn mankato_roof_courses_keep_snow_coat_on_the_two_bluff_variants() {
        use mankato_roof_snow::Part;
        let model=model(Asset::Bungalow).expect("actual bungalow GLB");
        let count = |part| model.iter()
            .filter(|p| p.finish == Finish::Roof && p.roof_part == part)
            .count();
        assert!(count(Part::Course) > 6);
        assert_eq!(count(Part::Ridge), 3);
        assert_eq!(count(Part::Deck), 6);
        let grid=GridGeometry{width:8,height:8,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        for variant in [2,3,4,5] {
            let mut clear=SurfaceMeshData::default();let mut snow=SurfaceMeshData::default();
            assert!(append_fitted(Asset::Bungalow,&mut clear,&grid,0.,0.,8,8,3,false,variant));
            assert!(append_fitted(Asset::Bungalow,&mut snow,&grid,0.,0.,8,8,3,true,variant));
            assert_eq!(clear.positions,snow.positions);assert_eq!(clear.indices,snow.indices);assert_eq!(clear.normals,snow.normals);
            let changed=(0..clear.uvs.len()).filter(|&i|clear.uvs[i]!=snow.uvs[i]).collect::<Vec<_>>();
            // The ordinary winter hardware rule intentionally swaps packed
            // PBR metal factors to matte paint on whole elevated pieces, on
            // every variant. The Mankato-specific extra coat concerns only
            // actual clay/roof kind 2. Do not ignore any other UV changes.
            let mut roof = Vec::new();
            let mut hardware = 0;
            for i in changed {
                let uv = clear.uvs[i];
                assert_eq!(snow.uvs[i], scenery_finish::ATLAS_PAINT_UV, "variant {variant}, vertex {i}");
                if scenery_finish::town_paint_kind(uv) == Some(2) {
                    roof.push(i);
                } else {
                    assert!(uv[0] == scenery_finish::ATLAS_PAINT_UV[0] && (-4096. ..=-1.).contains(&uv[1]), "unrelated UV change in variant {variant}, vertex {i}: {uv:?}");
                    hardware += 1;
                }
            }
            assert!(hardware > 0, "variant {variant}: generic high hardware winter coat vanished");
            if matches!(variant,3|4) {
                assert!(roof.len()>2000);
                assert!(roof.iter().all(|&i|snow.colors[i][0]>=0.81&&snow.colors[i][2]>=0.94));
            } else {
                assert!(roof.is_empty(), "variant {variant}: extra bluff coat leaked");
            }
        }
    }

    #[test]
    fn side_glass_spans_the_opening_and_skylights_stay_dark() {
        let side = pane_uvs(&[[2., 1., -3.], [2., 1., -2.]], "glass blue");
        assert_eq!(side[0][0], 0.);
        assert_eq!(side[1][0], 1.);
        let sky = pane_uvs(&[[1., 2., -3.], [2., 2., -2.]], "glass skylight");
        assert_eq!(
            scenery_finish::source_glass_coordinates(sky[1]),
            Some(([1., 1.], false))
        );
    }

    #[test]
    fn actual_neighborhood_assets_fit_mirrored_and_wider_native_doors() {
        for asset in [Asset::Bungalow, Asset::Store, Asset::Lodge] {
            let parts = model(asset).expect("real Blender model");
            assert!(parts.len() > 100);
            assert!(parts.iter().any(|p| p.finish == Finish::Timber));
            for (width, depth, door) in [(8, 8, 3), (8, 6, 5), (12, 8, 5), (16, 12, 9)] {
                let grid = GridGeometry {
                    width,
                    height: depth,
                    tile_width: 8.,
                    tile_height: 8.,
                    origin_x: 0.,
                    origin_z: 0.,
                };
                let mut green = SurfaceMeshData::default();
                let mut snow = SurfaceMeshData::default();
                assert!(append_fitted(
                    asset, &mut green, &grid, 0., 0., width, depth, door, false, 1
                ));
                assert!(append_fitted(
                    asset, &mut snow, &grid, 0., 0., width, depth, door, true, 1
                ));
                assert_eq!(green.positions, snow.positions);
                assert_ne!(green.colors, snow.colors);
                assert!(
                    green.positions.iter().all(|&[x, y, z]| x >= -0.01
                        && x <= width as f32 * 8. + 0.01
                        && y >= -0.01
                        && z >= -(depth as f32) * 8. - 0.01
                        && z <= 0.01),
                    "{asset:?}: {width} {depth} {door}"
                );
                assert!(green.normals.iter().flatten().all(|n| n.is_finite()));
                assert!(green.uvs.iter().any(|&uv| {
                    scenery_finish::town_timber_coordinates(uv).is_some()
                }));
                assert!(green.uvs.iter().any(|&[u, v]| {
                    u == scenery_finish::ATLAS_PAINT_UV[0] && (-4096. ..=-1.).contains(&v)
                }));
                assert!(
                    green
                        .uvs
                        .iter()
                        .any(|&u| scenery_finish::source_glass_coordinates(u).is_some())
                );
                let pivot = door as f32 * 8.;
                for sign in [-1., 1.] {
                    assert!(
                        green
                            .positions
                            .iter()
                            .any(|&[x, y, z]| (x - pivot) * sign > 1.
                                && (x - pivot).abs() < 10.
                                && y > 2.
                                && y < 20.
                                && z > -14.)
                    );
                }
            }
        }
    }

    #[test]
    fn gate_five_native_opening_has_no_geometry_in_walking_lanes() {
        let asset = Asset::GateFive;
        let parts = model(asset).expect("actual Gate Five Blender asset");
        assert!(parts.len() > 100);
        let grid = GridGeometry {
            width: 12,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = SurfaceMeshData::default();
        assert!(append(asset, &mut mesh, &grid, 0., 0., false));
        assert!(mesh.positions.iter().all(|&[x, y, z]| x >= -0.01
            && x <= 96.01
            && z >= -32.01
            && z <= 0.01
            && (!(32.0..64.0).contains(&x) || y >= 3.65 * 8.)));
        // Verify the central header is a genuine arch, not merely two pylons.
        assert!(
            mesh.positions
                .iter()
                .any(|&[x, y, _]| (x - 48.).abs() < 1. && y > 43.)
        );
    }

    #[test]
    fn actual_gate_five_header_reveals_player_but_pier_and_open_lane_stay_solid() {
        let model = model(Asset::GateFive).expect("actual authored GLB");
        assert_eq!(model.iter().filter(|p| p.gate_header).count(), 126);
        let grid = GridGeometry {
            width: 12,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = SurfaceMeshData::default();
        assert!(append(Asset::GateFive, &mut mesh, &grid, 0., 0., false));
        assert_eq!(mesh.cutaway_ranges.len(), 1);
        let span = mesh.cutaway_ranges[0].clone();
        assert_eq!(span.end, mesh.positions.len());
        // Both tall pier crowns and all masonry remain in opaque geometry.
        assert!(mesh.positions[..span.start].iter().any(|p| p[0] < 24. && p[1] > 34.));
        assert!(mesh.positions[..span.start].iter().any(|p| p[0] > 72. && p[1] > 34.));
        assert!(mesh.positions[span.clone()].iter().all(|p| p[1] > 28.));
        let (opaque, mut groups) = crate::occluder_fade::prepare(mesh);
        assert_eq!(groups.len(), 1);
        assert!(!opaque.indices.is_empty());
        crate::occluder_fade::use_source_depth_coverage_fade(&mut groups, &[span.clone()]);
        crate::occluder_fade::use_building_reveal(&mut groups, &[span]);
        assert_eq!(
            crate::occluder_fade::prepared_reveal_policies(&groups),
            vec![(false, true, 0.18_f32.to_bits())]
        );
        use crate::occluder_fade::prepared_source_blocks;
        // Actual front and rear sign triangles screen the player head when
        // viewed from each side of the native walkway; standing eye-height
        // through the opening does not intersect the real overhead mesh.
        let g = &groups[0];
        assert!(prepared_source_blocks(g, Vec3::new(48., 75., 32.), Vec3::new(48., 16., -27.)));
        assert!(prepared_source_blocks(g, Vec3::new(48., 75., -64.), Vec3::new(48., 16., -5.)));
        assert!(!prepared_source_blocks(g, Vec3::new(48., 12., 8.), Vec3::new(48., 12., -40.)));
        assert!(!prepared_source_blocks(g, Vec3::new(8., 75., 32.), Vec3::new(8., 16., -27.)));
    }

    #[test]
    fn spoon_uses_distinct_materials_and_deformed_smooth_berry_without_moving_steel() {
        let model=model(Asset::Spoon).expect("actual authored spoon asset");
        for role in 1..=3 {
            assert!(model.iter().any(|p|p.spoon_role==role));
        }
        let center=Vec3::new(9.04,2.45,-4.03);
        let upper=center+Vec3::new(0.8,0.35,0.);
        let lower=center+Vec3::new(0.8,-0.80,0.);
        assert!(spoon_shape(upper,1).x>upper.x);
        assert!(spoon_shape(lower,1).x<lower.x);
        let top=center+Vec3::Y;
        assert!(spoon_shape(top,1).y<top.y-0.1);
        assert_eq!(spoon_shape(lower,3),lower);
        for p in model.iter().filter(|p|p.spoon_role==1 || p.spoon_role==2) {
            for (&v,&n) in p.positions.iter().zip(&p.normals) {
                let n=spoon_normal(Vec3::from_array(v),Vec3::from_array(n),p.spoon_role);
                assert!(n.is_finite() && n.length_squared()>0.9);
            }
        }
    }

    #[test]
    fn actual_landmark_models_fit_pool_and_wheel_native_counter() {
        let unit = 8.;
        let mut spoon = SurfaceMeshData::default();
        let mut winter = SurfaceMeshData::default();
        assert!(append_spoon(&mut spoon, Vec3::ZERO, unit, false));
        assert!(append_spoon(&mut winter, Vec3::ZERO, unit, true));
        assert_eq!(spoon.positions, winter.positions);
        assert_ne!(spoon.colors, winter.colors);
        assert!(
            spoon
                .positions
                .iter()
                .all(|&[x, y, z]| x >= 0. && x < 96. && y >= 0. && z.abs() < 16.)
        );
        assert!(spoon.positions.iter().any(|p| p[1] > 30.));
        let grid = GridGeometry {
            width: 8,
            height: 6,
            tile_width: unit,
            tile_height: unit,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut wheel = SurfaceMeshData::default();
        assert!(append(Asset::Wheel, &mut wheel, &grid, 0., 0., false));
        assert!(wheel.positions.iter().all(|&[x, y, z]| x >= 0.
            && x < 64.
            && y >= 2.7 * unit
            && y <= 12.6 * unit
            && z > -48.
            && z < -32.));
        assert!(wheel.positions.iter().any(|p| p[1] > 90.));
    }

    #[test]
    fn civic_authored_facades_fit_the_exact_native_city_lots() {
        for (asset, width, depth, door, height) in [
            (Asset::Depot, 28, 12, 13, 10.6),
            (Asset::Foundry, 20, 16, 9, 12.6),
            (Asset::Fossil, 8, 8, 3, 7.0),
            (Asset::Millstone, 20, 16, 9, 12.6),
            (Asset::Capitol, 16, 8, 5, 11.4),
        ] {
            assert!(asset.fits(width as f32, door as f32));
            let parts = model(asset).expect("actual authored civic GLB");
            assert!(parts.len() > 90);
            let grid = GridGeometry {
                width,
                height: depth,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut clear = SurfaceMeshData::default();
            let mut snow = SurfaceMeshData::default();
            assert!(append(asset, &mut clear, &grid, 0., 0., false));
            assert!(append(asset, &mut snow, &grid, 0., 0., true));
            assert_eq!(clear.positions, snow.positions);
            assert_ne!(clear.colors, snow.colors);
            assert!(
                clear.positions.iter().all(|&[x, y, z]| x >= -0.01
                    && x <= width as f32 * 8. + 0.01
                    && y >= 0.
                    && y <= height * 8.
                    && z >= -(depth as f32) * 8. - 0.01
                    && z <= 0.01),
                "{asset:?}"
            );
            assert!(
                clear
                    .positions
                    .iter()
                    .any(|&[x, y, z]| (x - door as f32 * 8.).abs() < 0.4 && y < 4. && z > -8.),
                "{asset:?} door"
            );
            assert!(
                clear
                    .uvs
                    .iter()
                    .any(|&uv| scenery_finish::source_glass_coordinates(uv).is_some())
            );
        }
    }

    #[test]
    fn actual_wheel_glb_preserves_all_sixteen_rigid_gondola_groups() {
        use super::super::super::fair_wheel_motion::{
            CABIN, CABIN_LAMP, Part, ROTOR, ROTOR_LAMP, decode, offset_at,
        };
        let pieces = model(Asset::Wheel).expect("real authored wheel");
        for i in 0..16 {
            assert!(
                pieces
                    .iter()
                    .filter(|p| p.wheel_part == Part::Cabin(i))
                    .count()
                    > 6,
                "cabin {i}"
            );
        }
        assert!(pieces.iter().any(|p| p.wheel_part == Part::Fixed));
        assert!(pieces.iter().any(|p| p.wheel_part == Part::Rotor));
        let grid = GridGeometry {
            width: 8,
            height: 6,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = SurfaceMeshData::default();
        assert!(append(Asset::Wheel, &mut mesh, &grid, 0., 0., false));
        let mut codes = std::collections::BTreeSet::new();
        for &uv in &mesh.uvs {
            if uv[0] == CABIN || uv[0] == CABIN_LAMP {
                codes.insert(uv[1] as u32);
                let radius = decode(uv).length();
                assert!((radius - 24.8).abs() < 0.08);
                assert!(offset_at(uv, 15., false).length() > 30.);
            }
        }
        assert_eq!(codes.len(), 16);
        assert!(mesh.uvs.iter().any(|u| u[0] == ROTOR));
        assert!(mesh.uvs.iter().any(|u| u[0] == ROTOR_LAMP));
        assert!(mesh.uvs.iter().any(|u| u[0] == CABIN_LAMP));
        // Real asset vertices stay on the authorized rear support envelope
        // at every 90-degree sample, not only the authoring pose.
        for seconds in [0., 7.5, 15., 22.5, 30., 45., 60.] {
            for (&p, &uv) in mesh.positions.iter().zip(&mesh.uvs) {
                let delta = if (ROTOR..=CABIN_LAMP).contains(&uv[0]) {
                    offset_at(uv, seconds, false)
                } else {
                    Vec3::ZERO.truncate()
                };
                let q = [p[0] + delta.x, p[1] + delta.y, p[2]];
                assert!(
                    q[0] >= -0.05
                        && q[0] <= 64.05
                        && q[1] >= 2.7 * 8.
                        && q[1] <= 12.6 * 8.
                        && q[2] > -48.
                        && q[2] < -32.,
                    "motion escaped source support at {seconds}s: {q:?}"
                );
            }
        }
    }
}
