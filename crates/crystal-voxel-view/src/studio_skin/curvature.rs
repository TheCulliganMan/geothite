//! Restore curved silhouettes on the reduced studio meshes. The original
//! smooth normals give us tangent planes on either end of a long chord.
//! Only split shared edges. Open seams, painted boundaries and hard creases
//! must keep their original endpoints.

use std::ops::Range;

use bevy::prelude::Vec3;

use super::Bounds;
use crate::mesh::SurfaceMeshData;
use crate::species_rig::{MAX_INDICES, MAX_VERTICES};

struct CurvedEdge {
    edge: [u32; 2],
    slot: usize,
    rise: f32,
}

fn arcs(mesh: &SurfaceMeshData, bones: &[[u16; 4]], widths: &[u16]) -> Vec<CurvedEdge> {
    let mut arcs = Vec::new();
    for (face, tri) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
        for i in 0..3 {
            let edge = [tri[i], tri[(i + 1) % 3]];
            let [a, b] = edge.map(|v| v as usize);
            if bones[a] != bones[b] || widths[a] != widths[b] {
                continue;
            }
            let chord = Vec3::from_array(mesh.positions[b]) - Vec3::from_array(mesh.positions[a]);
            let start = Vec3::from_array(mesh.normals[a]);
            let end = Vec3::from_array(mesh.normals[b]);
            let left = -chord.dot(start);
            let right = chord.dot(end);
            // Unequal or opposing slopes identify a corner, such as a
            // plow blade, rather than a continuous rounded cheek.
            if start.dot(end) < 0.25 || left.max(right) > left.min(right) * 3. {
                continue;
            }
            let rise = (left + right) * 0.125;
            // Unoutlined features include pupils, lids and small teeth.
            let threshold = if widths[a] == 0 { 0.00065 } else { 0.00115 };
            if rise > threshold {
                // Small slivers at painted intersections have no room for
                // another curved span. Do not fold them over themselves.
                let opposite = Vec3::from_array(mesh.positions[tri[(i + 2) % 3] as usize]);
                let side = opposite - Vec3::from_array(mesh.positions[a]);
                if chord.cross(side).length_squared()
                    > chord.length_squared() * (4. * rise.min(0.003)).powi(2)
                {
                    arcs.push(CurvedEdge {
                        edge,
                        slot: 3 * face + i,
                        rise,
                    });
                }
            }
        }
    }
    arcs
}

fn key(arc: &CurvedEdge) -> [u32; 2] {
    let [a, b] = arc.edge;
    [a.min(b), a.max(b)]
}

/// Split the most visible arcs once. A new vertex inherits the two
/// endpoints' common joint set, with their interpolated flex weights.
/// Appending keeps the existing emitter and rider indices stable.
pub(super) fn refine(
    mesh: &mut SurfaceMeshData,
    bones: &mut Vec<[u16; 4]>,
    weights: &mut Vec<[f32; 4]>,
    widths: &mut Vec<u16>,
    supports: &mut Vec<Range<usize>>,
    (low, high): Bounds,
) {
    // Each shared cut adds one point and splits two triangles.
    let budget = MAX_VERTICES
        .saturating_sub(mesh.positions.len())
        .min(MAX_INDICES.saturating_sub(mesh.indices.len()) / 6)
        .min(mesh.positions.len() / 6);
    if budget == 0 {
        return;
    }
    let mut arcs = arcs(mesh, bones, widths);
    arcs.sort_unstable_by_key(key);
    let mut pairs = Vec::new();
    for group in arcs.chunk_by(|a, b| key(a) == key(b)) {
        if let [first, second] = group
            && first.edge[0] == second.edge[1]
        {
            pairs.push((first, second));
        }
    }
    if pairs.len() > budget {
        // Keep the ordering deterministic on symmetric left/right features.
        pairs.sort_by(|(a, _), (b, _)| b.rise.total_cmp(&a.rise));
        pairs.truncate(budget);
        pairs.sort_unstable_by_key(|(a, _)| key(a));
    }
    if pairs.is_empty() {
        return;
    }
    let mut cuts = vec![0; mesh.indices.len()];
    let original_supports = supports.len();
    for (first, second) in pairs {
        let [a, b] = key(first).map(|v| v as usize);
        let index = mesh.positions.len();
        let [p, q] = [a, b].map(|i| Vec3::from_array(mesh.positions[i]));
        let [u, v] = [a, b].map(|i| Vec3::from_array(mesh.normals[i]));
        let normal = (u + v).normalize();
        let rise = first.rise.min(0.003);
        let point = ((p + q) * 0.5 + rise * normal).clamp(low, high);
        mesh.positions.push(point.to_array());
        mesh.normals.push(normal.to_array());
        let color = std::array::from_fn(|i| (mesh.colors[a][i] + mesh.colors[b][i]) * 0.5);
        let uv = std::array::from_fn(|i| (mesh.uvs[a][i] + mesh.uvs[b][i]) * 0.5);
        let blend = std::array::from_fn(|i| (weights[a][i] + weights[b][i]) * 0.5);
        mesh.colors.push(color);
        mesh.uvs.push(uv);
        bones.push(bones[a]);
        weights.push(blend);
        widths.push(widths[a]);
        if supports[..original_supports]
            .iter()
            .any(|part| part.contains(&a) && part.contains(&b))
        {
            if let Some(last) = supports.last_mut().filter(|part| part.end == index) {
                last.end += 1;
            } else {
                supports.push(index..index + 1);
            }
        }
        cuts[first.slot] = index as u32;
        cuts[second.slot] = index as u32;
    }
    let source = std::mem::take(&mut mesh.indices);
    mesh.indices.reserve(source.len() + cuts.iter().filter(|&&v| v > 0).count() * 3);
    for (&face, &cut) in source.as_chunks::<3>().0.iter().zip(cuts.as_chunks::<3>().0) {
        split(&mut mesh.indices, face, cut);
    }
}

// Rotate the triangle until the cut edges come first. Keep the winding
// of the original face for both the skin and the reversed ink shell.
fn split(indices: &mut Vec<u32>, mut face: [u32; 3], mut cut: [u32; 3]) {
    if cut == [0; 3] {
        indices.extend(face);
        return;
    }
    while cut[0] == 0 || (cut[1] == 0 && cut[2] != 0) {
        face.rotate_left(1);
        cut.rotate_left(1);
    }
    let [a, b, c] = face;
    let [ab, bc, ca] = cut;
    if bc == 0 {
        indices.extend([a, ab, c, ab, b, c]);
    } else if ca == 0 {
        indices.extend([a, ab, c, ab, b, bc, ab, bc, c]);
    } else {
        indices.extend([a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca]);
    }
}
