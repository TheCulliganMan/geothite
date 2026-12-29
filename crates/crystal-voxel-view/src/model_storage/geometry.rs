//! Rigid Blender artwork. Decode one mesh primitive at a time, applying
//! the complete transform hierarchy and preserving the material boundaries.

use bevy::math::{Mat4, Vec3};

use super::{Source, decode_bytes};

pub(crate) struct Primitive<'a> {
    pub node: &'a str,
    pub material: gltf::Material<'a>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub tex_coords: Option<Vec<[f32; 2]>>,
}

/// Read only the embedded, compressed project assets. Refuse non-triangle
/// drawing modes, singular transforms and invalid vertex references.
pub(crate) fn read<T>(
    source: Source<'_>,
    mut remaining: usize,
    mut convert: impl FnMut(Primitive<'_>) -> Option<T>,
) -> Option<Vec<T>> {
    let bytes = decode_bytes(source).ok()?;
    let glb = gltf::Gltf::from_slice_without_validation(&bytes).ok()?;
    let data = glb.blob.as_deref()?;
    let scene = glb.default_scene().or_else(|| glb.scenes().next())?;
    fn visit<T>(
        node: gltf::Node<'_>,
        parent: Mat4,
        data: &[u8],
        remaining: &mut usize,
        convert: &mut impl FnMut(Primitive<'_>) -> Option<T>,
        out: &mut Vec<T>,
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
                *remaining = remaining.checked_sub(prim.indices()?.count())?;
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
                out.push(convert(Primitive {
                    node: node.name().unwrap_or(""),
                    material: prim.material(),
                    positions,
                    normals,
                    indices,
                    tex_coords: reader.read_tex_coords(0).map(|uv| uv.into_f32().collect()),
                })?);
            }
        }
        for child in node.children() {
            visit(child, matrix, data, remaining, convert, out)?;
        }
        Some(())
    }
    let mut out = Vec::new();
    for node in scene.nodes() {
        visit(node, Mat4::IDENTITY, data, &mut remaining, &mut convert, &mut out)?;
    }
    (!out.is_empty()).then_some(out)
}
