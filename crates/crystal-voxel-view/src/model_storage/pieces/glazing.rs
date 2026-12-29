//! Install a window finish on the outside face of each authored sash. A
//! building also contains lamps, gauges and the hidden back of each pane.
//! Only complete vertical rectangles in the glass materials light the road.
use bevy::math::Vec3;

use super::Piece;
use crate::model_storage::geometry::Primitive;
use crate::scenery_finish::{TOWN_GLASS_BASE, source_glass_uv};

pub(super) struct Corner {
    pub index: usize,
    pub uv: [f32; 2],
}

pub(super) fn capture(piece: &mut Piece, p: &Primitive<'_>, center: Vec3) {
    let lit = match p.material.name() {
        Some("Inner glass" | "Reading lamp" | "Porch glow" | "Lit pane") => true,
        Some("Window 4" | "Window 5" | "Lake light 5" | "Lake light 6" | "Unlit pane") => false,
        _ => return,
    };
    // The joinery exporter triangulates each rectangular face into two
    // consecutive triangles. Never guess a neighboring component when
    // the diagonal, plane or material changes.
    for indices in p.indices.chunks_exact(6) {
        let mut ids = [0; 6];
        ids.copy_from_slice(indices);
        ids.sort_unstable();
        let mut unique = ids.chunk_by(|a, b| a == b).map(|group| group[0]);
        let (Some(a), Some(b), Some(c), Some(d), None) =
            (unique.next(), unique.next(), unique.next(), unique.next(), unique.next())
        else {
            continue;
        };
        let corners = [a, b, c, d];
        let normal = Vec3::from_array(p.normals[corners[0] as usize]);
        if normal.y.abs() > 0.001 || normal.x.abs().max(normal.z.abs()) <= 0.9 {
            continue;
        }
        let across = Vec3::new(normal.z, 0., -normal.x);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        let project = |i: u32| {
            let q = Vec3::from_array(p.positions[i as usize]) - center;
            Vec3::new(q.dot(across), q.y, q.dot(normal))
        };
        for &i in &corners {
            let v = project(i);
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let size = hi - lo;
        if lo.z <= 0. || size.z > 0.002 || size.x < 1.25 || size.y < 1.65 {
            continue;
        }
        if !corners.iter().all(|&i| {
            let d = project(i) - lo;
            d.x.min(size.x - d.x) < 0.002 && d.y.min(size.y - d.y) < 0.002
        }) {
            continue;
        }
        for i in corners {
            let d = project(i) - lo;
            let (u, v) = (d.x / size.x, d.y / size.y);
            let uv = if lit {
                [u, TOWN_GLASS_BASE + v]
            } else {
                source_glass_uv([u, v], false)
            };
            piece.windows.push(Corner { index: piece.vertices.len() + i as usize, uv });
        }
    }
}
