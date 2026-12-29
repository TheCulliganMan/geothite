//! Thin ridged crests, eddies and shallow gravel bars on open water. A
//! short segment is the unit of clipping so the ends can enter a bank.

use std::f32::consts::{PI, TAU};

use bevy::color::{Color, ColorToComponents};
use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::minnesota_places::OutdoorDetail;

use super::Plot;
use crate::mesh::{SurfaceMeshData, append_quad_colors};
use crate::profile::WATER_HEIGHT;

// A shared phase drives the surface and its narrow highlight. Stones only
// receive reflected light. Their positions never bob with the swell.
const CREST: f32 = 86_740.;
const PEBBLE: f32 = 86_741.;

struct Channel<'p, 'a, 'frame> {
    plot: &'p Plot<'a, 'frame>,
    out: &'p mut SurfaceMeshData,
    colors: [[f32; 4]; 4],
    phase: f32,
}

impl Channel<'_, '_, '_> {
    fn patch(&mut self, points: [Vec2; 4], heights: [f32; 4], tags: [usize; 4], kind: f32) {
        let mut lo = points[0];
        let mut hi = lo;
        for &p in &points[1..] {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        // Include the entire possible horizontal excursion.
        let inset = if kind == CREST { 0.24 } else { 0. };
        let low = ((lo - Vec2::splat(inset)) / 8.).floor().as_ivec2();
        let high = ((hi + Vec2::splat(inset)) / 8.).floor().as_ivec2();
        if low.cmplt(IVec2::ZERO).any() || high.cmpge(self.plot.size).any() {
            return;
        }
        let unit = self.plot.unit;
        let mut level: Option<f32> = None;
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let Some(i) = self.plot.index(IVec2::new(x, y), true) else {
                    return;
                };
                let water = self.plot.surface.heights[i] + WATER_HEIGHT * unit.y;
                if level.is_some_and(|h| (water - h).abs() > unit.y * 0.01) {
                    return;
                }
                level = Some(water);
            }
        }
        let Some(base) = level else { return };
        let start = self.plot.corner();
        let mut vertices = std::array::from_fn::<_, 4, _>(|i| {
            let p = points[i];
            Vec3::new(start.x + p.x * unit.x, base + heights[i] * unit.y, start.y + p.y * unit.z)
        });
        let mut colors = tags.map(|i| self.colors[i]);
        let mut normal = (vertices[2] - vertices[0]).cross(vertices[3] - vertices[1]).normalize_or_zero();
        if normal.y < 0. {
            vertices.swap(1, 3);
            colors.swap(1, 3);
            normal = -normal;
        }
        let uv = [kind, self.phase];
        if points[2] == points[3] {
            // A stone facet tapers to one vertex at the crown.
            let base = self.out.positions.len() as u32;
            let order = if vertices[2] == vertices[3] { [0, 1, 2] } else { [0, 2, 3] };
            self.out.positions.extend(order.map(|i| vertices[i].to_array()));
            self.out.colors.extend(order.map(|i| colors[i]));
            self.out.uvs.extend([uv; 3]);
            self.out.normals.extend([normal.to_array(); 3]);
            self.out.indices.extend([base, base + 1, base + 2]);
        } else {
            append_quad_colors(self.out, vertices.map(|v| v.to_array()), normal.to_array(),
                [uv; 4], colors);
        }
    }

    fn ribbon(&mut self, at: impl Fn(f32) -> Vec2, width: f32, steps: usize, bright: bool) {
        let section = |i: usize| {
            let t = i as f32 / steps as f32;
            let p = at(t);
            let tangent = (at(t + 0.001) - at(t - 0.001)).normalize_or_zero();
            let r = width * (0.04 + 0.96 * (PI * t).sin().max(0.).sqrt());
            let side = Vec2::new(-tangent.y, tangent.x) * r;
            [p - side * 0.33, p, p + side * 0.67]
        };
        let crest = if bright { 0 } else { 1 };
        let mut a = section(0);
        for i in 1..=steps {
            let b = section(i);
            self.patch([a[0], a[1], b[1], b[0]], [0.091, 0.17, 0.17, 0.091],
                [1, crest, crest, 1], CREST);
            self.patch([a[1], a[2], b[2], b[1]], [0.17, 0.069, 0.069, 0.17],
                [crest, 2, 2, crest], CREST);
            a = b;
        }
    }

    fn line(&mut self, p: [[f32; 2]; 3], width: f32, bright: bool) {
        let [a, b, c] = p.map(Vec2::from_array);
        self.ribbon(|t| a.lerp(b, t).lerp(b.lerp(c, t), t), width, 10, bright);
    }

    fn gravel(&mut self) {
        for (i, (x, y, w, d)) in [
            (7.6, 4.6, 2.85, 1.53), (3.7, 7.5, 1.31, 0.76), (8.0, 10.4, 4.24, 2.17),
            (14.6, 6.4, 3.15, 1.96), (20.7, 3.4, 4.48, 2.19), (26.7, 5.9, 1.76, 1.28),
            (26.1, 11.2, 2.83, 1.91), (17.5, 12.8, 3.58, 1.71), (10.5, 14.2, 1.12, 0.75),
        ].into_iter().enumerate() {
            let center = Vec2::new(x, y);
            let rim = |j| {
                let t = TAU * j as f32 / 9.;
                let r = 1. + 0.09 * (3. * t + i as f32).sin();
                center + Vec2::new(t.cos() * w, (t.sin() - t.cos() * 0.19) * d) * r
            };
            let peak = center + Vec2::new(-w * 0.114, -d * 0.23);
            for j in 0..9 {
                let a = rim(j);
                let b = rim(j + 1);
                let light = if j < 4 { 3 } else { 2 };
                let top = if j < 4 { 2 } else { 1 };
                self.patch([a, b, b.lerp(peak, 0.52), a.lerp(peak, 0.52)],
                    [0.029, 0.029, 0.121, 0.121], [light, light, top, top], PEBBLE);
                self.patch([a.lerp(peak, 0.52), b.lerp(peak, 0.52), peak, peak],
                    [0.121, 0.121, 0.197, 0.197], [top, top, 1, 1], PEBBLE);
            }
        }
    }
}

pub(super) fn append(
    plot: &Plot<'_, '_>,
    out: &mut SurfaceMeshData,
    detail: OutdoorDetail,
    inks: [[u8; 3]; 4],
) {
    let mut ch = Channel {
        plot, out,
        colors: inks.map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array()),
        phase: TAU * plot.seed,
    };
    match detail {
        OutdoorDetail::WhiteCap => {
            ch.line([[1.5, 5.3], [6.2, 0.2], [14.3, 3.6]], 1.31, true);
            ch.line([[4., 6.5], [6.2, 4.7], [8.9, 4.8]], 0.54, false);
        }
        OutdoorDetail::Wake => {
            ch.line([[3., 7.7], [8., 1.9], [14.8, 4.2]], 1.28, true);
            ch.line([[13.2, 4.1], [20.8, 6.3], [29.6, 1.5]], 1.09, false);
            ch.line([[4.7, 12.4], [14., 5.3], [24.8, 9.7]], 1.71, true);
            ch.line([[9.6, 14.1], [11.7, 12.4], [15.2, 13.6]], 0.82, false);
        }
        OutdoorDetail::Eddy => {
            let swirl = |t: f32| {
                let a = (1. - t) * 2.22 * TAU + 0.82;
                Vec2::new(16., 8.) + Vec2::new(a.cos() * 12., a.sin() * 6.78) * (0.041 + 0.96 * t)
            };
            for (start, end, bright) in [(0.091, 0.39, true), (0.423, 0.61, false),
                                         (0.64, 0.79, true), (0.812, 0.99, false)] {
                ch.ribbon(|t| swirl(start + (end - start) * t), 1.22, 15, bright);
            }
        }
        OutdoorDetail::Shimmer => {
            for (x, y, r) in [(7.7, 9.8, 1.), (19.1, 3.1, 0.69), (24.3, 9.3, 0.91)] {
                ch.line([[x - 5.7 * r, y + 0.72], [x, y - 0.72], [x + 5.24 * r, y + 0.72]], r * 1.22, true);
                ch.line([[x, y - r * 2.54], [x, y], [x, y + r * 2.32]], r * 1.04, true);
            }
            ch.line([[8., 4.3], [12., 6.7], [18.4, 5.1]], 0.92, false);
            ch.line([[9., 13.], [15.3, 15.8], [22.1, 12.5]], 0.85, false);
        }
        OutdoorDetail::Shoal => {
            ch.gravel();
            ch.line([[6.7, 8.1], [11.7, 9.3], [19.3, 5.8]], 0.64, false);
            ch.line([[17.9, 2.6], [21.3, 1.1], [24.9, 2.1]], 0.72, true);
        }
        _ => {}
    }
}
