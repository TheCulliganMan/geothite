//! Ice-smoothed whalebacks with a steep landward joint, a long polished
//! ramp and smaller steps at the water. All dimensions are in source tiles.

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_core::northstar::tree_seasons::boundary::{Cover, Outcrop};

use super::{Model, shade};
use crate::mesh::{append_polygon, append_quad};

const SIDES: usize = 18;

struct Slab {
    center: Vec3,
    out: Vec3,
    breadth: f32,
    depth: f32,
    height: f32,
    phase: f32,
}

impl Slab {
    // The toe of the rock points out into the water. Shift the high part
    // inland so the profile reads as a ramp from either side of the lake.
    fn ring(&self, level: f32, radius: f32, drift: f32) -> [Vec3; SIDES] {
        let across = Vec3::Y.cross(self.out);
        std::array::from_fn(|i| {
            let angle = TAU * i as f32 / SIDES as f32;
            let (s, c) = angle.sin_cos();
            let seam = (angle * 3. + self.phase).cos();
            let chip = (angle * 7. - self.phase).sin();
            let r = radius * (1. + 0.055 * seam + 0.024 * chip);
            let a = c.signum() * c.abs().powf(0.78);
            let b = s.signum() * s.abs().powf(0.80);
            let lift = level * self.height;
            let grade = r * (0.18 * b + 0.043 * a - 0.022 * chip);
            self.center
                + across * (a * r * self.breadth)
                + self.out * ((b * r - drift) * self.depth)
                + Vec3::Y * (lift * (1. - grade))
        })
    }
}

impl Model<'_> {
    pub(super) fn shield(&mut self, plot: Outcrop) {
        let [a, b] = plot.aspect;
        let out = Vec3::new(a as f32, 0., b as f32).normalize();
        let across = Vec3::Y.cross(out);
        let [x, y] = plot.at;
        let phase = (x * 7 + y * 19) as f32 * 0.327;
        let height = f32::from(plot.rise) / 8.;
        let handed = if phase.sin() < 0. { -1. } else { 1. };
        let shoulder = -out * 0.08 + across * (0.09 * handed);
        let rock = Slab {
            center: shoulder,
            out,
            breadth: 1.80 + 0.06 * phase.cos(),
            depth: 1.77,
            height,
            phase,
        };
        self.slab(&rock, plot);
        self.slab(
            &Slab {
                center: out * 1.19 - across * (0.40 * handed),
                out,
                breadth: 1.39,
                depth: 0.94,
                height: 0.40 * height,
                phase: phase + 1.29,
            },
            plot,
        );
        self.slab(
            &Slab {
                center: out * 0.36 + across * (1.27 * handed),
                out: (out + across * (0.28 * handed)).normalize(),
                breadth: 0.81,
                depth: 1.25,
                height: 0.65 * height,
                phase: phase - 2.18,
            },
            plot,
        );

        let root = shoulder - out * 0.50 + Vec3::Y * (height - 0.10);
        if plot.cover != Cover::Juniper {
            self.lake_pine(root, phase, plot.cover == Cover::Snag);
        }
        // Blue-green juniper mats collect in the joints on the dry side.
        let cushion = root - out * 0.15 - across * (0.43 * handed);
        let count = if plot.cover == Cover::Juniper { 7 } else { 4 };
        for i in 0..count {
            let theta = phase + i as f32 * 2.39;
            let (s, c) = theta.sin_cos();
            let base =
                cushion + across * (0.46 * c) + out * (0.29 * s) - Vec3::Y * (0.04 + 0.06 * c);
            self.needles(
                base,
                theta,
                0.39 + 0.13 * c,
                shade([0.09, 0.22, 0.104], 1. + 0.22 * s),
            );
        }
    }

    fn slab(&mut self, rock: &Slab, plot: Outcrop) {
        // These accents are fitted after the terrain. Register in owner
        // space exactly like mineral_paint, including across camera seams.
        let source = Vec3::new((plot.at[0] * 2 + 2) as f32, 0., (plot.at[1] * 2 + 2) as f32);
        let vertex = |p: Vec3| {
            let anchor = (source + p) * self.scale;
            let uv = [-10_000. - anchor.x, -80_000. - anchor.z];
            ((self.origin + p * self.scale).to_array(), uv)
        };
        let mut low = rock.ring(-0.45, 0.92, 0.);
        for (level, radius, slide, value) in [
            (0.03, 1.01, 0., 0.28),
            (0.19, 1., 0.01, 0.43),
            (0.40, 0.95, 0.045, 0.52),
            (0.69, 0.83, 0.128, 0.59),
            (0.87, 0.67, 0.217, 0.63),
            (0.97, 0.47, 0.26, 0.69),
            (1., 0.24, 0.28, 0.75),
        ] {
            let high = rock.ring(level, radius, slide);
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                let points = [low[i], high[i], high[j], low[j]];
                let normal = (points[2] - points[0])
                    .cross(points[3] - points[1])
                    .normalize();
                let cover = if self.snow {
                    ((normal.y - 0.2) * 1.5).clamp(0., 1.)
                } else {
                    0.
                };
                let surface = points.map(vertex);
                append_quad(
                    self.mesh,
                    surface.map(|v| v.0),
                    normal.to_array(),
                    surface.map(|v| v.1),
                    [value, cover, 0.75, 1.],
                );
            }
            low = high;
        }
        low.reverse();
        let snow = if self.snow { 1. } else { 0. };
        append_polygon(
            self.mesh,
            &low.map(vertex),
            [0., 1., 0.],
            [0.76, snow, 0.75, 1.],
        );
    }
}
