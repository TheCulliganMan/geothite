//! Static Northstar artwork shared with the model studio. Keep terrain in
//! four-vertex faces so terrain partitioning, cutaway and terraces agree.
use super::SurfaceMeshData;
use crate::model_storage::{self, include_model};
use bevy::prelude::{Quat, Vec3};
use std::collections::HashMap;
use std::sync::OnceLock;

// A position may meet several different pieces of trim. Share its transform
// across all of them, but keep the authored pigment of each corner separate.
struct Model {
    points: Box<[Vec3]>,
    paint: Box<[[f32; 4]]>,
    faces: Box<[Face]>,
}

struct Face {
    corners: [u16; 4],
    colors: [u16; 4],
    normal: Vec3,
    glow: bool,
}

fn index<T: Copy, const N: usize>(
    value: T,
    key: [u32; N],
    entries: &mut Vec<T>,
    lookup: &mut HashMap<[u32; N], u16>,
) -> Option<u16> {
    use std::collections::hash_map::Entry;
    match lookup.entry(key) {
        Entry::Occupied(slot) => Some(*slot.get()),
        Entry::Vacant(slot) => {
            let id = u16::try_from(entries.len()).ok()?;
            entries.push(value);
            slot.insert(id);
            Some(id)
        }
    }
}

// These local GLBs have identity node transforms, flat paint, quantized
// normals and no skin. Compute geometric normals once for the field shader.
fn decode(source: model_storage::Source<'_>) -> Option<Model> {
    let bytes = model_storage::decode_bytes(source).ok()?;
    // gltf-rs does not validate KHR_mesh_quantization. Only accept bounded,
    // build-time assets of the specific format below. Never read user data.
    let file = gltf::Gltf::from_slice_without_validation(&bytes).ok()?;
    let data = file.blob.as_deref()?;
    let mut faces = Vec::new();
    let mut points = Vec::new();
    let mut palette = Vec::new();
    let mut positions_by_bits = HashMap::new();
    let mut colors_by_bits = HashMap::new();
    for node in file.nodes() {
        if node.transform().matrix() != bevy::math::Mat4::IDENTITY.to_cols_array_2d() {
            return None;
        }
        let Some(mesh) = node.mesh() else { continue };
        for prim in mesh.primitives() {
            if prim.mode() != gltf::mesh::Mode::Triangles {
                return None;
            }
            let glow = match prim.material().name()? {
                "Glow" => true,
                "Pigment" => false,
                _ => return None,
            };
            let reader = prim.reader(|buffer| (buffer.index() == 0).then_some(data));
            let positions: Vec<_> = reader.read_positions()?.collect();
            let paint: Vec<_> = reader.read_colors(0)?.into_rgba_f32().collect();
            let indices: Vec<_> = reader
                .read_indices()?
                .into_u32()
                .map(|i| i as usize)
                .collect();
            if positions.len() != paint.len()
                || indices.len() % 3 != 0
                || indices.iter().any(|&i| i >= positions.len())
            {
                return None;
            }
            let mut corners = Vec::with_capacity(positions.len());
            for (&point, &color) in positions.iter().zip(&paint) {
                let pos = index(
                    Vec3::from_array(point),
                    point.map(f32::to_bits),
                    &mut points,
                    &mut positions_by_bits,
                )?;
                let pigment = index(
                    color,
                    color.map(f32::to_bits),
                    &mut palette,
                    &mut colors_by_bits,
                )?;
                corners.push((pos, pigment));
            }
            let mut i = 0;
            while i < indices.len() {
                let [a, b, c] = [indices[i], indices[i + 1], indices[i + 2]];
                i += 3;
                let point = |v: usize| Vec3::from_array(positions[v]);
                let Some(normal) = (point(b) - point(a))
                    .cross(point(c) - point(a))
                    .try_normalize()
                else {
                    continue;
                };
                // Fold adjacent coplanar pairs into the original face. The
                // common Three.js plane is [a,b,c], [b,d,c] (edge b-c).
                let mut quad = [a, b, c, a];
                if i + 3 <= indices.len() {
                    let [u, v, w] = [indices[i], indices[i + 1], indices[i + 2]];
                    let pair = if u == b && w == c {
                        Some([c, a, b, v])
                    } else if u == a && v == c {
                        Some([a, b, c, w])
                    } else {
                        None
                    };
                    if let Some(joined) = pair {
                        let n = (point(v) - point(u))
                            .cross(point(w) - point(u))
                            .normalize_or_zero();
                        if n.dot(normal) > 0.99999 {
                            quad = joined;
                            i += 3;
                        }
                    }
                }
                faces.push(Face {
                    corners: quad.map(|j| corners[j].0),
                    colors: quad.map(|j| corners[j].1),
                    normal,
                    glow,
                });
            }
        }
    }
    (!faces.is_empty()).then(|| Model {
        points: points.into_boxed_slice(),
        paint: palette.into_boxed_slice(),
        faces: faces.into_boxed_slice(),
    })
}

macro_rules! catalog {
    ($($name:literal),+ $(,)?) => {
        #[cfg(test)]
        const KEYS:&[&str]=&[$($name),+];
        fn model(key:&str)->Option<&'static Model>{
            match key {
                $($name=>{
                    static ART:OnceLock<Option<Model>>=OnceLock::new();
                    ART.get_or_init(||decode(include_model!(concat!("models/northstar_atlas/",$name,".glb")))).as_ref()
                },)+
                _=>None,
            }
        }
    };
}
catalog!(
    "cottage",
    "station",
    "bakery",
    "boathouse",
    "market",
    "inn",
    "liftBridge",
    "laker",
    "lighthouse",
    "cutter",
    "sailboat",
    "lamp",
    "flowers",
    "bench",
    "spruce",
    "maple",
    "cedar",
    "aspen",
    "boulders",
    "elm",
    "oak",
    "pier",
    "skiff",
    "buoy",
    "compass",
    "fence"
);

pub(crate) fn append(
    out: &mut SurfaceMeshData,
    key: &str,
    base: [f32; 3],
    scale: [f32; 3],
    yaw: f32,
) -> bool {
    append_with_phase(out, key, base, scale, yaw, 0.)
}

// The second paint coordinate is zero on land. A moored hull supplies one
// positive phase for all its faces, baked once with the ordinary vertex data.
pub(super) fn append_with_phase(
    out: &mut SurfaceMeshData,
    key: &str,
    base: [f32; 3],
    scale: [f32; 3],
    yaw: f32,
    phase: f32,
) -> bool {
    let Some(art) = model(key) else {
        return false;
    };
    let scale = Vec3::from_array(scale);
    let origin = Vec3::from_array(base);
    if !origin.is_finite() || !scale.is_finite() || scale.min_element() <= 0. || !yaw.is_finite() {
        return false;
    }
    let turn = Quat::from_rotation_y(yaw);
    let placed: Vec<_> = art
        .points
        .iter()
        .map(|&point| (origin + turn * (point * scale)).to_array())
        .collect();
    let vertices = art.faces.len() * 4;
    out.positions.reserve(vertices);
    out.normals.reserve(vertices);
    out.uvs.reserve(vertices);
    out.colors.reserve(vertices);
    out.indices.reserve(art.faces.len() * 6);
    let owner = out.positions.len();
    let mut lit_start = None;
    let mut paint = crate::scenery_finish::ATLAS_PAINT_UV;
    paint[1] = phase;
    for face in &art.faces {
        if face.glow {
            lit_start.get_or_insert(out.positions.len());
        } else if let Some(start) = lit_start.take() {
            crate::city_lights::mark_window(out, start..out.positions.len(), owner, true);
        }
        let points = face.corners.map(|i| placed[usize::from(i)]);
        let normal = (turn * (face.normal / scale).normalize()).to_array();
        super::append_quad_colors(
            out,
            points,
            normal,
            [paint; 4],
            face.colors.map(|i| art.paint[usize::from(i)]),
        );
    }
    if let Some(start) = lit_start {
        crate::city_lights::mark_window(out, start..out.positions.len(), owner, true);
    }
    true
}

/// Discard the second triangle of an Atlas face padded as [a, b, c, a].
///
/// Call only after the four-corner terrain passes, before the cutaway and
/// spatial partitions copy referenced vertices. Keep source vertex numbers
/// intact for building ranges, window owners and linked overlays.
pub(crate) fn strip_padding(surface: &mut SurfaceMeshData) {
    let count = surface.positions.len();
    let (triangles, tail) = surface.indices.as_chunks_mut::<3>();
    if !tail.is_empty()
        || surface.uvs.len() != count
        || surface.normals.len() != count
        || surface.colors.len() != count
    {
        return;
    }
    let mut retained = 0;
    for i in 0..triangles.len() {
        let [a, c, d] = triangles[i].map(|k| k as usize);
        if d < count && d.checked_sub(a) == Some(3) && c == a + 2 {
            let uv = surface.uvs[a];
            // Include moored boats with nonzero phase and emissive window
            // faces. A fold with different deformation inputs must survive.
            if (uv[0] == crate::scenery_finish::ATLAS_PAINT_UV[0]
                || crate::city_lights::source_window_tag(uv))
                && surface.positions[a] == surface.positions[d]
                && uv == surface.uvs[d]
                && surface.normals[a] == surface.normals[d]
                && surface.colors[a] == surface.colors[d]
            {
                continue;
            }
        }
        if retained != i {
            triangles[retained] = triangles[i];
        }
        retained += 1;
    }
    surface.indices.truncate(retained * 3);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_preserves_every_painted_triangle_and_cutaway_anchor() {
        let mut surface = SurfaceMeshData::default();
        for &key in KEYS {
            let first = surface.positions.len();
            assert!(append_with_phase(
                &mut surface,
                key,
                [8., 1., 2.],
                [1.; 3],
                0.21,
                2.3
            ));
            surface.cutaway_ranges.push(first..surface.positions.len());
        }
        let ranges = surface.cutaway_ranges.clone();
        let expected: Vec<_> = surface
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|tri| surface.positions[tri[0] as usize] != surface.positions[tri[2] as usize])
            .copied()
            .collect();
        let before = surface.indices.len() / 3;
        strip_padding(&mut surface);
        let after = surface.indices.len() / 3;
        eprintln!("Atlas catalog: {before} prepared triangles, {after} uploaded");
        assert!(after * 5 < before * 4);
        assert_eq!(surface.indices.as_chunks::<3>().0, expected);
        assert_eq!(surface.cutaway_ranges, ranges);
        strip_padding(&mut surface);
        assert_eq!(surface.indices.len(), after * 3);
    }

    #[test]
    fn identical_positions_with_distinct_wind_phases_are_not_padding() {
        let mut surface = SurfaceMeshData::default();
        let mut paint = [crate::scenery_finish::ATLAS_PAINT_UV; 4];
        paint[3][1] = 1.;
        super::super::append_quad_colors(
            &mut surface,
            [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::ZERO].map(|p| p.to_array()),
            Vec3::Z.to_array(),
            paint,
            [[1.; 4]; 4],
        );
        strip_padding(&mut surface);
        assert_eq!(surface.indices, [0, 1, 2, 0, 2, 3]);
        surface.uvs[3] = surface.uvs[0];
        strip_padding(&mut surface);
        assert_eq!(surface.indices, [0, 1, 2]);
    }

    #[test]
    fn indexed_art_shares_transforms_and_paint_across_all_models() {
        let (mut points, mut faces, mut storage) = (0, 0, 0);
        for &key in KEYS {
            let art = model(key).expect("every atlas asset must fit the index format");
            points += art.points.len();
            faces += art.faces.len();
            storage +=
                size_of_val(&*art.points) + size_of_val(&*art.paint) + size_of_val(&*art.faces);
            for face in &art.faces {
                let [a, b, c, _] = face.corners.map(|index| art.points[usize::from(index)]);
                let normal = (b - a).cross(c - a).normalize();
                assert!(face.normal.dot(normal) > 0.9999, "{key}");
                for index in face.colors {
                    let paint = art.paint[usize::from(index)];
                    assert!(paint.iter().all(|v| (0.0..=1.0).contains(v)), "{key}");
                }
            }
        }
        // The previous expanded form stored four position/color pairs,
        // a Vec3 normal and a padded glow flag for every face.
        let expanded = faces * 128;
        eprintln!(
            "Atlas transforms {points}/{} and cached bytes {storage}/{expanded}",
            faces * 4
        );
        assert!(points < faces * 2);
        assert!(storage < expanded / 2);
    }

    #[test]
    fn field_art_keeps_its_indexed_triangles_and_terrain_face_contract() {
        for &key in KEYS {
            let mut result = SurfaceMeshData::default();
            assert!(
                append(&mut result, key, [8., 1., 2.], [1.3, 0.9, 0.72], 0.21),
                "{key}"
            );
            assert_eq!(result.positions.len() % 4, 0);
            assert_eq!(result.indices.len() / 6, result.positions.len() / 4);
            assert_eq!(result.positions.len(), result.colors.len());
            assert!(
                result
                    .normals
                    .iter()
                    .all(|&n| Vec3::from_array(n).is_normalized())
            );
            let count = result
                .positions
                .chunks_exact(4)
                .map(|p| if p[0] == p[3] { 1 } else { 2 })
                .sum::<usize>();
            let expected = match key {
                "station" => 9060,
                "cottage" => 4488,
                "liftBridge" => 7184,
                "laker" => 3828,
                "sailboat" => 1182,
                "lighthouse" => 8300,
                _ => continue,
            };
            assert_eq!(count, expected, "{key}");
        }
    }
}
