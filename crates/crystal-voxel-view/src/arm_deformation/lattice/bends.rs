//! Sparse volume corrections for the fitted cast. A sleeve and its trim
//! share an area-weighted hinge, even across duplicated material seams.

use bevy::math::{Mat4, Vec3};
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};

use super::{Recipe, integrate_centers};
use crate::open_people::PersonRig;

impl Recipe {
    /// Append corrective joints after the face and carried pieces. Use the
    /// existing rigid blend solver and the ordinary four-weight GPU skin.
    pub(crate) fn fit_bends(
        mesh: &mut Mesh,
        rig: &PersonRig,
        palette: &mut Option<Vec<Mat4>>,
    ) -> Option<Self> {
        let pairs = crate::northstar_people::bends(rig);
        let start = palette.as_ref().map_or(rig.skin_nodes.len(), Vec::len);
        if start + pairs.len() > 256 {
            return None;
        }
        let VertexAttributeValues::Float32x3(points) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?
        else {
            return None;
        };
        let VertexAttributeValues::Uint16x4(ids) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)?
        else {
            return None;
        };
        let VertexAttributeValues::Float32x4(weights) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
        else {
            return None;
        };
        let Indices::U32(triangles) = mesh.indices()? else {
            return None;
        };
        // Select only the two-bone joins that were authored on the limb.
        // A pleat extending from hip to thigh must remain free to drape.
        let mut occupied = Vec::with_capacity(pairs.len());
        let mut field = vec![(usize::MAX, 0.); points.len()];
        for (i, (&[a, b, ..], &[wa, wb, wc, wd])) in ids.iter().zip(weights).enumerate() {
            if wa <= 0. || wb <= 0. || wc > 0. || wd > 0. || a == b {
                continue;
            }
            let Some(pair) = pairs
                .iter()
                .position(|&(bones, _)| bones == [a, b] || bones == [b, a])
            else {
                continue;
            };
            let slot = occupied.iter().position(|&p| p == pair).unwrap_or_else(|| {
                occupied.push(pair);
                occupied.len() - 1
            });
            field[i] = (slot, 2. * wa.min(wb));
        }
        if occupied.is_empty() {
            return None;
        }
        let centers = integrate_centers(points, triangles, occupied.len(), |i| [field[i]]);
        let mut sources: Vec<_> = occupied.iter().flat_map(|&k| pairs[k].0).collect();
        sources.sort_unstable();
        sources.dedup();
        let blends = occupied
            .iter()
            .map(|&k| {
                let [a, b] = pairs[k].0.map(|bone| {
                    sources.binary_search(&bone).expect("registered hinge source") as u16
                });
                [(a, 4), (b, 4), (0, 0), (0, 0)]
            })
            .collect();

        // Preserve the outer radius. Leave compression on the inside of
        // the crease so a flexed arm can fold without swelling inwards.
        // Use positions instead of split normals to keep seams welded.
        for (&point, (slot, weight)) in points.iter().zip(&mut field) {
            if *weight > 0. {
                let delta = Vec3::from_array(point) - Vec3::from_array(centers[*slot]);
                let facing = delta.normalize_or_zero().dot(pairs[occupied[*slot]].1);
                let t = (0.5 + 0.85 * facing).clamp(0., 1.);
                *weight *= 0.23 + 0.73 * t * t * (3. - 2. * t);
            }
        }
        let VertexAttributeValues::Uint16x4(ids) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_INDEX)?
        else {
            return None;
        };
        for (joints, &(slot, weight)) in ids.iter_mut().zip(&field) {
            if weight > 0. {
                joints[2] = (start + slot) as u16;
            }
        }
        let VertexAttributeValues::Float32x4(weights) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
        else {
            return None;
        };
        for (w, (_, weight)) in weights.iter_mut().zip(field) {
            if weight == 0. {
                continue;
            }
            // Move equal shares from the two carriers to their midpoint.
            w[0] -= 0.5 * weight;
            w[1] -= 0.5 * weight;
            w[2] = weight;
        }
        palette
            .get_or_insert_with(|| rig.inverse_binds.clone())
            .resize(start + centers.len(), Mat4::IDENTITY);
        Some(Self {
            originals: rig.skin_nodes.len(),
            steps: 8,
            sources,
            blends,
            centers,
        })
    }
}
