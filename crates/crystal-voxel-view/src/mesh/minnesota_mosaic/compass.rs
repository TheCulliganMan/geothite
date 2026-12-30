//! Flush cut-stone medallions. Each of the sixteen source faces keeps
//! ownership of its own part of the inlay, including the brass fillets.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Vec2, Vec3};

use super::{Emblem, Inlay, SurfaceMeshData, append_quad_colors};

const BRASS: Vec3 = Vec3::new(0.92, 0.48, 0.092);
const POLISH: Vec3 = Vec3::new(1., 0.79, 0.35);
const BRONZE: Vec3 = Vec3::new(0.45, 0.18, 0.035);
const IVORY: Vec3 = Vec3::new(0.97, 0.86, 0.65);
const ENAMEL: Vec3 = Vec3::new(0.015, 0.081, 0.102);

#[derive(Clone, Copy, Default)]
struct Vertex {
    point: Vec2,
    color: Vec3,
}

impl Vertex {
    fn between(self, next: Self, t: f32) -> Self {
        Self {
            point: self.point.lerp(next.point, t),
            color: self.color.lerp(next.color, t),
        }
    }
}

// Author one quadrant and reflect it into the other three. Clip facets
// at the actual cell boundaries, including inside wider paving panels.
pub(super) struct Cell {
    center: Vec2,
    radius: Vec2,
    limits: [[f32; 2]; 2],
}

impl Cell {
    pub(super) fn new([w, e, n, s]: [f32; 4], offset: [i32; 2], span: f32) -> Self {
        let unit = Vec2::new(e - w, s - n);
        let delta = Vec2::from_array(offset.map(|d| d as f32));
        let distances = (delta + Vec2::splat(0.5)).abs() - Vec2::splat(0.5);
        Self {
            center: Vec2::new(w, n) - unit * delta,
            radius: span * unit * (delta + Vec2::splat(0.5)).signum(),
            limits: distances.to_array().map(|d| [d / span, (d + 1.) / span]),
        }
    }

    pub(super) fn facet(&self, mesh: &mut SurfaceMeshData, points: [Vec2; 4], colors: [Vec3; 4]) {
        // A convex quad gains at most one vertex per clipping plane.
        let mut polygon = [Vertex::default(); 8];
        let mut count = if points[0] == points[3] { 3 } else { 4 };
        for i in 0..count {
            polygon[i] = Vertex {
                point: points[i],
                color: colors[i],
            };
        }
        for (axis, edge) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let limit = self.limits[axis][edge];
            if limit == 0. || limit == 1. {
                continue;
            }
            // A diagonal through the shared grid corner can land a few
            // ulps to either side after clipping against the first line.
            for v in &mut polygon[..count] {
                if (v.point[axis] - limit).abs() < 0.000001 {
                    v.point[axis] = limit;
                }
            }
            let input = polygon;
            let mut a = input[count - 1];
            let mut len = 0;
            for &b in &input[..count] {
                let da = a.point[axis] - limit;
                let db = b.point[axis] - limit;
                if da * db < 0. {
                    let mut cut = a.between(b, da / (da - db));
                    cut.point[axis] = limit;
                    polygon[len] = cut;
                    len += 1;
                }
                if db == 0. || (db > 0.) == (edge == 0) {
                    polygon[len] = b;
                    len += 1;
                }
                a = b;
            }
            if len < 3 {
                return;
            }
            count = len;
        }
        // The terrain batcher expects four vertices per face. Bisect the
        // far edge of any last triangle to keep both index triples valid.
        for i in (1..count - 1).step_by(2) {
            let a = polygon[i];
            let b = polygon[i + 1];
            let mut quad = if i + 2 < count {
                [polygon[0], a, b, polygon[i + 2]]
            } else {
                [polygon[0], a, a.between(b, 0.5), b]
            };
            if self.radius.x * self.radius.y < 0. {
                quad.swap(1, 3);
            }
            let positions = quad.map(|v| {
                let p = self.center + self.radius * v.point;
                [p.x, 0., p.y]
            });
            append_quad_colors(
                mesh,
                positions,
                [0., 1., 0.],
                [[0.; 2]; 4],
                quad.map(|v| v.color.extend(1.).to_array()),
            );
        }
    }

    fn waves(&self, mesh: &mut SurfaceMeshData, arc: [Vec2; 2], blue: Vec3) {
        // Vertical cuts meet the lower half of the circular rim. Match
        // both sides at x=0 and taper the ripples into the horizon.
        let mut top = arc.map(|p| Vec2::new(p.x, 0.));
        for (depth, color) in [
            (0.15, blue),
            (0.29, IVORY),
            (0.53, blue),
            (0.66, IVORY),
            (1., blue),
        ] {
            let bottom = arc.map(|p| {
                let wave = (p.x * self.radius.x.signum() * 11.).sin();
                let inset = depth + wave * 0.39 * depth * (1. - depth);
                Vec2::new(p.x, p.y * inset)
            });
            self.facet(
                mesh,
                [top[0], top[1], bottom[1], bottom[0]],
                [color, color, color * 0.75, color * 0.75],
            );
            top = bottom;
        }
    }
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    offset: [i32; 2],
    inlay: Inlay,
) {
    let cell = Cell::new([w, e, n, s], offset, 2.);
    let stone = Vec3::from_array(inlay.paving);
    let field = Vec3::from_array(inlay.field);
    let rim = Vec3::from_array(inlay.rim);
    let rays: [Vec2; 17] = std::array::from_fn(|i| match i {
        0 => Vec2::X,
        16 => Vec2::Y,
        _ => Vec2::from_angle(FRAC_PI_2 * (i as f32 / 16.)),
    });
    let bright = cell.radius.x * cell.radius.y > 0.;
    let water = matches!(inlay.emblem, Emblem::Water) && cell.radius.y > 0.;
    if !water {
        for i in (0..16).step_by(2) {
            let sun = [
                Vec2::ZERO,
                rays[i + 2] * 0.135,
                rays[i + 1] * 0.135,
                rays[i] * 0.135,
            ];
            cell.facet(mesh, sun, [POLISH, BRASS, BRASS, BRASS]);
        }
    }
    for i in 0_usize..16 {
        let a = rays[i];
        let b = rays[i + 1];
        let ring = |r: f32| [a * r, b * r];
        // Intersect each bearing with the straight edge of a needle.
        // This keeps the tips sharp while the rim follows a 64-sided arc.
        let edge = |lengths: [f32; 5]| {
            let k = i / 4;
            let p = rays[k * 4] * lengths[k];
            let q = rays[k * 4 + 4] * lengths[k + 1];
            [i, i + 1].map(|j| {
                let v = rays[j];
                if j.is_multiple_of(4) {
                    v * lengths[j / 4]
                } else {
                    v * (p.perp_dot(q) / v.perp_dot(q - p))
                }
            })
        };
        if water {
            cell.waves(mesh, ring(0.837), field);
        }
        let mut inside = ring(if water { 0.837 } else { 0.135 });
        let mut band = |outside: [Vec2; 2], inner: Vec3, outer: Vec3| {
            cell.facet(
                mesh,
                [inside[0], inside[1], outside[1], outside[0]],
                [inner, inner, outer, outer],
            );
            inside = outside;
        };
        let lit = (i / 4).is_multiple_of(2) == bright;
        let enamel = match inlay.emblem {
            Emblem::Compass => {
                let face = if (4..12).contains(&i) { rim } else { field };
                let tone = if lit { 0.83 } else { 0.34 };
                band(ring(0.177), POLISH, BRONZE);
                band(
                    edge([0.788, 0.311, 0.533, 0.311, 0.788]),
                    face * tone,
                    face * tone * 1.13,
                );
                band(edge([0.821, 0.337, 0.567, 0.337, 0.821]), BRASS, POLISH);
                band(ring(0.837), IVORY, IVORY * 0.93);
                ENAMEL
            }
            Emblem::Star => {
                let point = if (4..12).contains(&i) { IVORY } else { BRASS };
                let side = if lit { point } else { point * 0.62 };
                band(ring(0.168), POLISH, BRONZE);
                band(edge([0.793, 0.272, 0.49, 0.272, 0.793]), side, point);
                band(edge([0.82, 0.302, 0.517, 0.302, 0.82]), IVORY, POLISH);
                band(ring(0.837), field * 0.38, field * 0.82);
                rim * 0.5
            }
            Emblem::Bloom => {
                let petal = |r: f32| {
                    [i, i + 1].map(|j| {
                        let theta = j as f32 * std::f32::consts::FRAC_PI_4;
                        rays[j] * (r + theta.cos() * 0.21)
                    })
                };
                band(ring(0.204), BRASS, BRONZE);
                band(petal(0.515), if lit { POLISH } else { IVORY * 0.79 }, IVORY);
                band(petal(0.55), POLISH, BRASS);
                band(ring(0.837), field * 0.5, field);
                rim * 0.5
            }
            Emblem::Water => {
                if !water {
                    let rays = [i, i + 1]
                        .map(|j| rays[j] * if j.is_multiple_of(2) { 0.552 } else { 0.383 });
                    band(ring(0.348), BRASS, POLISH);
                    band(rays, BRASS, rim);
                    band(ring(0.837), field * 0.65, field);
                }
                ENAMEL
            }
        };
        // Sixteen index marks are cut into the dark vitreous chapter ring.
        let ticks = [i, i + 1].map(|k| rays[k] * if k.is_multiple_of(4) { 0.90 } else { 0.86 });
        band(ticks, POLISH, BRASS);
        band(ring(0.936), enamel * 1.55, enamel);
        band(ring(0.961), BRASS, POLISH);
        band(ring(0.979), BRONZE, stone * 0.56);
        band(
            [a / a.max_element(), b / b.max_element()],
            stone * 0.91,
            stone,
        );
    }
}
