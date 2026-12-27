//! Editable Blender-authored architecture, loaded from the standards-based
//! GLB catalog and fitted into Rochester's exact existing 12x8 source lot.
//! Unlike the former building helper, all visible topology and corner normals
//! are authored in the asset. No gameplay geometry is supplied by GLB.
use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::{city_lights, model_storage, scenery_finish};
use bevy::prelude::{Mat4, Vec3};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asset {
    Mobility,
    Pulse,
    Device,
    Seed,
    Archive,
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
        }
    }
    fn width(self) -> f32 {
        if matches!(self, Self::Pulse | Self::Device) {
            16.
        } else {
            12.
        }
    }
    pub(super) fn fits(self, width: f32, door: f32) -> bool {
        width == self.width() && door == self.door()
    }
    fn door(self) -> f32 {
        if matches!(self, Self::Pulse | Self::Device) {
            11.
        } else {
            7.
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    Stone,
    Roof,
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
    pigment: [f32; 4],
    finish: Finish,
    roughness: f32,
    metallic: f32,
}

fn finish(name: &str) -> Finish {
    if name.contains("glass") {
        Finish::Glass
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
fn model(asset: Asset) -> Option<&'static Vec<Piece>> {
    static M: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static P: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static D: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static S: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    static A: OnceLock<Option<Vec<Piece>>> = OnceLock::new();
    let cache = match asset {
        Asset::Mobility => &M,
        Asset::Pulse => &P,
        Asset::Device => &D,
        Asset::Seed => &S,
        Asset::Archive => &A,
    };
    cache.get_or_init(|| decode(asset)).as_ref()
}
fn decode(asset: Asset) -> Option<Vec<Piece>> {
    let bytes = model_storage::decode_bytes(asset.source()).ok()?;
    let glb = gltf::Gltf::from_slice_without_validation(&bytes).ok()?;
    let data = glb.blob.as_deref()?;
    let scene = glb.default_scene().or_else(|| glb.scenes().next())?;
    fn visit_node(
        node: gltf::Node<'_>,
        parent: Mat4,
        data: &[u8],
        out: &mut Vec<Piece>,
    ) -> Option<()> {
        let matrix = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if !matrix.is_finite() || matrix.determinant().abs() < 0.00001 {
            return None;
        }
        let normal_m = matrix.inverse().transpose();
        if let Some(mesh) = node.mesh() {
            for prim in mesh.primitives() {
                if prim.mode() != gltf::mesh::Mode::Triangles {
                    return None;
                }
                let mat = prim.material();
                let pbr = mat.pbr_metallic_roughness();
                let reader = prim.reader(|b| (b.index() == 0).then_some(data));
                let positions: Vec<_> = reader
                    .read_positions()?
                    .map(|p| matrix.transform_point3(Vec3::from_array(p)).to_array())
                    .collect();
                let normals: Vec<_> = reader
                    .read_normals()?
                    .map(|n| {
                        normal_m
                            .transform_vector3(Vec3::from_array(n))
                            .normalize_or_zero()
                            .to_array()
                    })
                    .collect();
                let mut indices: Vec<_> = reader.read_indices()?.into_u32().collect();
                if normals.len() != positions.len()
                    || indices.len() % 3 != 0
                    || positions.iter().flatten().any(|p| !p.is_finite())
                    || normals.iter().any(|&n| {
                        !Vec3::from_array(n).is_finite()
                            || Vec3::from_array(n).length_squared() < 0.5
                    })
                    || indices.iter().any(|i| *i as usize >= positions.len())
                {
                    return None;
                }
                if matrix.determinant() < 0. {
                    for tri in indices.chunks_exact_mut(3) {
                        tri.swap(1, 2);
                    }
                }
                out.push(Piece {
                    positions,
                    normals,
                    indices,
                    pigment: pbr.base_color_factor(),
                    finish: finish(mat.name().unwrap_or("")),
                    roughness: pbr.roughness_factor(),
                    metallic: pbr.metallic_factor(),
                });
            }
        }
        for child in node.children() {
            visit_node(child, matrix, data, out)?;
        }
        Some(())
    }
    // Recursive node transforms are applied once at decode, preserving
    // authored smooth normals and physically distinct material primitives.
    fn visit(n: gltf::Node<'_>, p: Mat4, d: &[u8], o: &mut Vec<Piece>) -> Option<()> {
        visit_node(n, p, d, o)
    }
    let mut out = Vec::new();
    for n in scene.nodes() {
        visit(n, Mat4::IDENTITY, data, &mut out)?;
    }
    if out.is_empty() || out.iter().map(|p| p.indices.len()).sum::<usize>() > 240_000 {
        return None;
    }
    if out
        .iter()
        .flat_map(|p| p.positions.iter())
        .any(|&[x, y, z]| {
            x < -0.02 || x > asset.width() + 0.02 || y < -0.02 || y > 7.0 || z < -8.02 || z > 0.02
        })
    {
        return None;
    }
    Some(out)
}
pub(super) fn append(
    asset: Asset,
    target: &mut SurfaceMeshData,
    grid: &GridGeometry,
    west: f32,
    south: f32,
    snowy: bool,
) -> bool {
    let Some(model) = model(asset) else {
        return false;
    };
    let unit = grid.tile_height;
    if unit <= 0. || grid.tile_width <= 0. {
        return false;
    }
    let scale = Vec3::new(grid.tile_width, unit, unit);
    let origin = Vec3::new(west, 0., south);
    let owner = target.positions.len();
    for primitive in model {
        let start = target.positions.len();
        let mut bounds = [
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for tri in primitive.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let points =
                [a, b, c].map(|i| origin + scale * Vec3::from_array(primitive.positions[i]));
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
                let normal = (Vec3::from_array(primitive.normals[i]) / scale).normalize();
                let q = origin + scale * p;
                let mut color = primitive.pigment;
                // Preserve authored base colors, per-material optics and
                // smooth normals with the live field shader; winter coats
                // only upward roof and coping surfaces, never glass or letters.
                if snowy
                    && p.y > 3.92
                    && normal.y > 0.72
                    && matches!(
                        primitive.finish,
                        Finish::Metal | Finish::Roof | Finish::Stone
                    )
                {
                    let alpha = 0.72 + (normal.y - 0.72).max(0.) * 0.4;
                    for k in 0..3 {
                        color[k] += ([0.83, 0.91, 0.98][k] - color[k]) * alpha;
                    }
                }
                let uv = match primitive.finish {
                    Finish::Stone => [
                        p.x,
                        scenery_finish::TOWN_PAINT_BASE + 32. + p.y.min(7.) * 0.27,
                    ],
                    Finish::Roof => [p.x, scenery_finish::TOWN_SLATE_BASE + p.y.min(7.) * 0.27],
                    _ => scenery_finish::ATLAS_PAINT_UV,
                };
                bounds[0] = bounds[0].min(q.x);
                bounds[1] = bounds[1].max(q.x);
                bounds[2] = bounds[2].min(q.y);
                bounds[3] = bounds[3].max(q.y);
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
        if primitive.finish == Finish::Glass {
            bounds[1] = bounds[1].max(bounds[0] + 0.001);
            bounds[3] = bounds[3].max(bounds[2] + 0.001);
            scenery_finish::mark_source_glass(target, start..end, bounds, true);
        } else if primitive.finish == Finish::Light {
            city_lights::mark_window(target, start..end, owner, false);
        }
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
}
