//! Trim back faces from native Minnesota walking draws after the original
//! bounds, reveal geometry and collision trees have taken ownership.
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};

use super::PreparedGroup;
use crate::terrain_batches::PreparedBatch;

fn trim(mesh: &mut Mesh) -> usize {
    let Some(mut indices) = mesh.remove_indices() else {
        return 0;
    };
    let removed = match (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
    ) {
        (
            Some(VertexAttributeValues::Float32x3(points)),
            Some(VertexAttributeValues::Float32x2(uvs)),
        ) if points.len() == uvs.len() => match &mut indices {
            Indices::U16(list) => trim_indices(list, points, uvs),
            Indices::U32(list) => trim_indices(list, points, uvs),
        },
        _ => 0,
    };
    mesh.insert_indices(indices);
    if removed > 0 {
        super::reorder_vertices(mesh, false);
    }
    removed
}

// Match the rigid paths in grass_vertex. Do not assume a resting triangle
// stays back-facing once a rig, hull, leaf, rotor or blade starts moving.
fn rigid([u, v]: [f32; 2]) -> bool {
    u < 83_999.5
        || u >= 86_766.5
        || u == 85_000.
        || (u == 86_400. && v <= 0.)
        || u == crate::scenery_finish::ATLAS_STONE_UV[0]
}

fn trim_indices<I: Copy + Into<u32>>(
    indices: &mut Vec<I>,
    points: &[[f32; 3]],
    uvs: &[[f32; 2]],
) -> usize {
    let original = indices.len();
    if !original.is_multiple_of(3) {
        return 0;
    }
    let mut kept = 0;
    for start in (0..original).step_by(3) {
        let ids = [start, start + 1, start + 2].map(|i| indices[i].into() as usize);
        let [a, b, c] = ids.map(|i| points[i]);
        // The long-lens walking camera looks down at every yaw. The sun
        // and moon in north_light are also above the horizon. Restrict this
        // to flat undersides, even on sloped terrain. Use triangle winding,
        // since blended vertex normals can point in another direction.
        if a[1] == b[1]
            && a[1] == c[1]
            && (b[2] - a[2]) * (c[0] - a[0]) < (b[0] - a[0]) * (c[2] - a[2])
            && ids.into_iter().all(|i| rigid(uvs[i]))
        {
            continue;
        }
        if kept != start {
            indices.copy_within(start..start + 3, kept);
        }
        kept += 3;
    }
    // Avoid publishing empty draw slots. A fully culled bucket is uncommon.
    if kept == 0 {
        return 0;
    }
    indices.truncate(kept);
    (original - kept) / 3
}

pub(crate) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        !cfg!(feature = "scenery-full-detail")
            && std::env::var("CRYSTAL_FIELD_LOD").as_deref() != Ok("off")
    })
}

// Keep authored pigments and the high-valued motion tags bit-exact. The
// normal already goes through Bevy's octahedral decoder on packed crowns.
// Only apply the same encoding to large static field buffers. The original
// vertices have already supplied their bounds, sight and encounter coverage.
fn pack_normals(mesh: &mut Mesh) -> bool {
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return false;
    };
    if normals.len() < 1024
        || normals.len() != mesh.count_vertices()
        || !normals.iter().all(|&n| bevy::math::Vec3::from_array(n).is_normalized())
    {
        return false;
    }
    mesh.compress_normals().is_ok()
}

/// Apply the walking-camera restriction only to back-culled field materials.
/// Keep the original sorted fade leaves and shared prototypes untouched.
pub(crate) fn prepare(map: &str, solids: &mut [PreparedBatch], groups: &mut [PreparedGroup]) {
    let mut triangles = 0;
    let mut vertices = 0;
    let mut removed = 0;
    let mut saved = 0;
    let mut normal_bytes_saved = 0;
    let enabled = enabled();
    let pack = enabled && std::env::var("CRYSTAL_FIELD_NORMALS").as_deref() != Ok("full");
    let batches = solids
        .iter_mut()
        .map(|batch| (&mut batch.mesh, batch.placement.as_mut(), true));
    let opaque = groups.iter_mut().filter_map(|group| {
        let leaf = group.opaque_leaf.as_mut()?;
        (leaf.shared.is_none() && leaf.uploaded.is_none()).then_some((&mut leaf.mesh, None, false))
    });
    for (mesh, placement, solid) in batches.chain(opaque) {
        let before = mesh.count_vertices();
        triangles += mesh.indices().map_or(0, |indices| indices.len() / 3);
        vertices += before;
        if enabled {
            let skipped = trim(mesh);
            let packed = pack && solid && pack_normals(mesh);
            if packed {
                normal_bytes_saved += 8 * mesh.count_vertices();
            }
            if let Some(placement) = placement {
                placement.key.trimmed = skipped > 0;
                placement.key.packed_normals = packed;
            }
            removed += skipped;
            saved += before - mesh.count_vertices();
        }
    }
    drop(crate::loading_trace::span("region.geometry_lod", || {
        serde_json::json!({
            "map": map, "triangles": triangles, "vertices": vertices,
            "removed_triangles": removed, "removed_vertices": saved,
            "normal_bytes_saved": normal_bytes_saved,
        })
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_upward_faces_and_wind_driven_undersides_in_order() {
        let p = [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.], [0., 0., 1.]];
        let mut uv = [[86_400., 0.]; 4];
        uv[3] = [84_000., 1.];
        let mut indices = vec![0_u16, 1, 2, 0, 2, 1, 0, 1, 3];
        assert_eq!(trim_indices(&mut indices, &p, &uv), 1);
        assert_eq!(indices, [0, 2, 1, 0, 1, 3]);
    }
}
