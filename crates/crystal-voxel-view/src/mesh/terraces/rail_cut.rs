//! Close exposed rock under the viaduct where the railway passes
//! from a native plateau into lower, repeated border scenery.

use bevy::math::{IVec2, Vec2};

use super::{Field, SurfaceMeshData};
use crate::mesh::new_bark::ledge_finish;

pub(super) fn append(out: &mut SurfaceMeshData, owners: &[Option<&str>], field: &Field<'_>) {
    if field.datum.is_none() || field.source_regions.is_empty() {
        return;
    }
    let native = |p: IVec2| {
        field.source_regions.iter().any(|region| {
            let offset = p - region.origin;
            offset.min_element() >= 0 && offset.cmplt(region.size.as_ivec2()).all()
        })
    };
    let g = field.g;
    let origin = IVec2::from_array(field.origin);
    let unit = Vec2::new(g.tile_width, g.tile_height);
    let world = Vec2::new(g.origin_x, g.origin_z);
    for (i, owner) in owners.iter().enumerate() {
        if *owner != Some("northstar/glacier-verge") {
            continue;
        }
        let local = IVec2::new((i % g.width) as i32, (i / g.width) as i32);
        let here = origin + local;
        if native(here) {
            continue;
        }
        // Only the lower filler cell emits a face, including on chunk
        // boundaries. A native jump, path or shoreline retains its own lip.
        for normal in [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y] {
            if !native(here - normal) {
                continue;
            }
            let n = normal.as_vec2();
            let edge = local.as_vec2() + (Vec2::ONE - n) * 0.5;
            let along = Vec2::new(-n.y, n.x);
            let [(a, b), (d, c)] = [-0.5, 0.5].map(|side| {
                let p = world + (edge + along * side) * unit;
                let sample = origin.as_vec2() + edge + along * (side * 0.999);
                let low = field.map_height(sample + n * 0.001);
                let high = field.map_height(sample - n * 0.001).max(low);
                ([p.x, low, p.y], [p.x, high, p.y])
            });
            if b[1] - a[1] < 0.001 && c[1] - d[1] < 0.001 {
                continue;
            }
            ledge_finish::append_natural_bank(
                out,
                [a, b, c, d],
                [n.x, 0., n.y],
                g,
                field.origin,
                [[0.42, 0.36, 0.33], [0.20, 0.18, 0.22]],
            );
        }
    }
}
