//! Glacial chambers keep the gallery's navigable clearing and deep passage.
//! The ice comes from the very same model collection as the field walls.
use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualBattleEnvironment;

use super::SurfaceMeshData;
use crate::mesh::glacier::{self, Glacier};

// Anchor in gallery space, scale and local yaw. Plant the crests into the
// broken foot of the wall, then hang the curtains from the overhangs above.
// Leave the bend of the central passage open, including in the doubles shot.
const CRESTS: [[f32; 7]; 2] = [
    [-7.63, -0.42, -5.62, 1.09, 0.88, 0.80, 0.54],
    [4.55, -0.30, -7.08, 0.76, 0.59, 0.66, -0.47],
];
const FANS: [[f32; 7]; 1] = [
    [7.72, -0.12, -6.34, 0.88, 0.76, 1.04, -0.31],
];
const CURTAINS: [[f32; 7]; 3] = [
    [-5.15, 0.24, -8.25, 1.24, 1.18, 1.21, 0.39],
    [0.37, 1.54, -10.26, 1.36, 0.77, 1.56, -0.11],
    [5.92, 0.68, -7.23, 0.81, 1.05, 1.09, -0.45],
];

pub(in crate::battle_view) fn append(mesh: &mut SurfaceMeshData, ice: Glacier) {
    let start = mesh.positions.len();
    super::append(mesh, VisualBattleEnvironment::Cave, super::GroundCover::Glacier(ice));
    for i in start..mesh.positions.len() {
        let base = Vec3::from_slice(&mesh.colors[i][..3]);
        let normal = Vec3::from_array(mesh.normals[i]);
        let height = mesh.positions[i][1];
        let value = base.dot(Vec3::new(0.213, 0.715, 0.072));
        // Leave the recesses dark. Only the shoulders of the exposed stone
        // hold frost. Preserve the gallery's original metal and mica response.
        let shelf = ((normal.y - 0.28) * 1.36).clamp(0., 1.);
        let cap = shelf * ((height + 0.25) * 0.86).clamp(0., 1.);
        let stone = base * 0.44 + (ice.deep + ice.vein * 0.36) * (0.038 + 0.90 * value);
        let color = stone.lerp(ice.frost * (0.17 + value * 0.74), cap * 0.79);
        mesh.colors[i] = color.extend(1.).to_array();
    }
    let (curtain, fan) = ice.formations();
    let axis = Quat::from_rotation_y(0.558_f32.atan2(0.830));
    for (name, placements) in [
        (ice.ridge, CRESTS.as_slice()),
        (fan, FANS.as_slice()),
        (curtain, CURTAINS.as_slice()),
    ] {
        let Some(piece) = glacier::piece(name) else { continue };
        for &[x, y, z, sx, sy, sz, yaw] in placements {
            piece.append(
                mesh,
                axis * Vec3::new(x, y, z),
                Vec3::new(sx, sy, sz),
                axis * Quat::from_rotation_y(yaw),
                |point, normal, pigment, emission| {
                    let foot = (point.y * 1.9).clamp(0., 1.);
                    let frost = normal.y.max(0.).powi(3) * 0.13;
                    let base = pigment.lerp(ice.deep, 0.30) * (0.39 + 0.48 * foot);
                    let grain = base.lerp(ice.frost, frost) + emission * 0.36;
                    let roughness = 0.29 + frost * 2.6;
                    (grain, [0.75 - 0.50 * roughness, 0.25])
                },
            );
        }
    }
}
