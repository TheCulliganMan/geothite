//! Broken sill under Split Rock. The exposed end of each joint projects
//! into the surf. Only the narrow shore strip carries the taller rocks.

use bevy::math::{IVec2, Vec3};

use super::{Edge, SurfaceMeshData};
use crate::mesh::new_bark::{lattice, meadow_noise};

pub(super) fn shelf(out: &mut SurfaceMeshData, edge: &Edge, at: IVec2, winter: f32) {
    let u = at.x;
    let v = at.y;
    let split = lattice(u, v);
    let shelf = 0.5 + meadow_noise(u as f32 * 0.17, v as f32 * 0.17);
    let reach = 0.55 + shelf * 0.38;
    let high = (edge.lip + edge.rise * 0.5).max(0.) + 0.35 + shelf * 0.85;
    let dry = Vec3::new(0.114, 0.104, 0.127)
        .lerp(Vec3::new(0.343, 0.209, 0.158), lattice(u + 13, v - 9));
    let cap = |rock: Vec3| {
        (rock * 1.32).lerp(Vec3::new(0.82, 0.9, 0.95), winter)
    };
    // A wide, tilted slab and a much narrower buttress against its joint.
    // Overlap depends on the length of uninterrupted coast at this point.
    edge.stone(
        out,
        [0.14 - split * 0.28, -0.05],
        [0.73 + 0.35 * split, reach],
        high * (0.79 + split * 0.38),
        split,
        [dry, cap(dry)],
    );
    edge.stone(
        out,
        [0.33, 0.27],
        [0.24 + 0.14 * shelf, 0.29 + 0.11 * split],
        high * 0.55,
        1. - split,
        [dry * 0.62, cap(dry * 0.81)],
    );
    if split > 0.39 {
        let shingle = dry.lerp(Vec3::new(0.21, 0.24, 0.27), split);
        edge.stone(
            out,
            [-0.25, 0.73],
            [0.21 + 0.17 * shelf, 0.19],
            0.1 + split * 0.18,
            shelf,
            [shingle * 0.71, shingle],
        );
    }
}
