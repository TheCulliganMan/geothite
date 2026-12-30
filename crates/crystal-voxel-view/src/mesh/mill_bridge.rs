//! The two masonry arches visible on each side of the Stone Arch
//! Bridge. The ordinary fence producer owns the paving and footprint.
//! Each one-cell piece describes the same curve across a four-cell span.

use bevy::math::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::kanto_craft::{block, face};
use crate::mesh::SurfaceMeshData;
use crate::minnesota;

type Paint = [f32; 3];
const IRON: Paint = [0.035, 0.132, 0.113];
const COPPER: Paint = [0.183, 0.37, 0.276];
const LIMESTONE: Paint = [0.66, 0.48, 0.317];

struct Span {
    left: f32,
    width: f32,
    center: f32,
    unit: f32,
}

impl Span {
    // A closed voussoir or spandrel, with the underside visible from
    // the river. The ends follow the curve and the top meets the coping.
    fn wedge(
        &self,
        out: &mut SurfaceMeshData,
        ends: [[f32; 3]; 2],
        depth: f32,
        tint: Paint,
    ) {
        let [l, r] = ends.map(|[u, bottom, top]| {
            let x = self.left + u * self.width;
            let at = |h, dir| Vec3::new(x, h * self.unit, self.center + dir * depth * self.unit);
            [at(bottom, -1.), at(bottom, 1.), at(top, 1.), at(top, -1.)]
        });
        let middle = (l[0] + l[2] + r[0] + r[2]) * 0.25;
        for i in 0..4 {
            let j = (i + 1) % 4;
            face(out, vec![l[i], l[j], r[j], r[i]], middle, tint, -1., self.unit);
        }
        face(out, l.to_vec(), middle, tint, -1., self.unit);
        face(out, r.to_vec(), middle, tint, -1., self.unit);
    }

    fn arch(&self, out: &mut SurfaceMeshData, column: i32) {
        let height = |u: f32| {
            let x = (column as f32 + u - 2.) / 1.76;
            0.88 * (1. - x * x).max(0.).sqrt()
        };
        for i in 0..4 {
            let ends = [i as f32 * 0.25, (i + 1) as f32 * 0.25];
            let stone = ends.map(|u| [u, height(u) + 0.032, 1.19]);
            self.wedge(out, stone, 0.173, [0.38, 0.147, 0.075]);

            let key = matches!((column, i), (1, 3) | (2, 0));
            let proud = if key { 0.243 } else { 0.213 };
            let tint = if key {
                LIMESTONE
            } else if (i + column) % 3 == 0 {
                [0.561, 0.316, 0.181]
            } else {
                [0.497, 0.239, 0.11]
            };
            let abutment = |u| [u, height(u), height(u) + if key { 0.31 } else { 0.182 }];
            self.wedge(out, [abutment(ends[0] + 0.01), abutment(ends[1] - 0.01)], proud, tint);
        }
    }

    fn bar(&self, out: &mut SurfaceMeshData, bounds: [f32; 4], d: f32, paint: Paint) {
        let [a, b, low, high] = bounds;
        let u = self.unit;
        let prism = [
            self.left + a * self.width, self.left + b * self.width,
            u * low, u * high, self.center - d * u, self.center + d * u,
        ];
        block(out, prism, 0.032 * u, paint, -1., u);
    }
}

/// Called only for a pair of matching horizontal rail courses. Retain
/// the original blocked strip, with a clear deck and two open sidewalks.
pub(super) fn append(
    out: &mut SurfaceMeshData,
    t: &VisualTile,
    view: &VisualWorldFrame,
    [west, east, north, south]: [f32; 4],
    unit: f32,
) -> bool {
    let map = view.scenery_map_at(t.column, t.row);
    if map != "MnMinneapolis" || t.priority {
        return false;
    }
    let p = view.scenery_grid_origin_at(t.column, t.row)
        + IVec2::new(t.column as i32, t.row as i32);
    let s = &t.source;
    if !(60..76).contains(&p.x)
        || !matches!((p.y, s.metatile_id, s.subtile_row), (24, 0x41, 0) | (34, 0x49, 2))
        || !matches!(s.tileset_id.as_ref(), "johto" | "johto_modern")
        || s.tile_index != 0x5a
        || i32::from(s.subtile_column) != p.x.rem_euclid(4)
    {
        return false;
    }

    let span = Span { left: west, width: east - west, center: (north + south) * 0.5, unit };
    let snow = minnesota::frame_snow_cover(view, map, p.as_vec2().to_array()) >= 0.5;
    let cap = if snow { [0.806, 0.89, 0.967] } else { LIMESTONE };
    if (64..72).contains(&p.x) {
        span.arch(out, p.x.rem_euclid(4));
        span.bar(out, [0., 1., 1.163, 1.326], 0.233, cap);
    } else {
        span.bar(out, [0., 1., 0., 0.15], 0.157, LIMESTONE);
        span.bar(out, [0., 1., 0.2, 0.283], 0.065, IRON);
        for x in [0.24, 0.76] {
            span.bar(out, [x - 0.045, x + 0.045, 0.145, 1.07], 0.062, IRON);
            span.bar(out, [x - 0.084, x + 0.084, 0.77, 0.91], 0.096, COPPER);
        }
        span.bar(out, [0., 1., 1.018, 1.137], 0.106, if snow { cap } else { COPPER });
    }
    true
}
