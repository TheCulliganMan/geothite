//! Flush timber courses for Minnesota's dry piers and shop approaches.
//! Each map glyph spans two boards. Work in map coordinates so the end
//! joints, pegs and grain stay in place as the visible grid scrolls.

use bevy::math::{IVec2, Vec3};

use super::{SurfaceMeshData, append_quad_colors};
use crate::scenery_finish::{DECK_TIMBER_BASE, TOWN_TIMBER_BASE};

pub(super) enum Grain {
    EastWest,
    NorthSouth,
}

pub(super) struct Planks {
    pub grain: Grain,
    pub wood: [f32; 3],
    pub snow: f32,
}

impl Planks {
    pub(super) fn append(
        &self,
        out: &mut SurfaceMeshData,
        [w, e, n, s]: [f32; 4],
        base: f32,
        p: IVec2,
    ) {
        let (along, across) = match self.grain {
            Grain::EastWest => (p.x, p.y),
            Grain::NorthSouth => (p.y, p.x),
        };
        let frost = Vec3::new(0.81, 0.89, 0.95);
        for half in 0..2 {
            let row = 2 * across + half;
            let shift = [0, 2, 1, 3, 1, 2, 0, 3][row.rem_euclid(8) as usize];
            let panel = (along + shift).div_euclid(4);
            let step = (along + shift).rem_euclid(4);
            let tint = ((row * 31 + panel * 11 + row * panel * 3).rem_euclid(17) - 8) as f32;
            let cover = self.snow.clamp(0., 1.) * (0.922 + 0.0035 * tint);
            let face = Vec3::from_array(self.wood) * (1. + tint * 0.011);
            // The deck shader rounds the long edges and sets iron pins near
            // each end. Use the quieter grain under a blanket of snow.
            let band = if cover > 0.52 { TOWN_TIMBER_BASE } else { DECK_TIMBER_BASE };
            let mut strip = |start: f32, end: f32, ink: Vec3| {
                let corners = match self.grain {
                    Grain::EastWest => [(start, 0.), (start, 1.), (end, 1.), (end, 0.)],
                    Grain::NorthSouth => [(start, 0.), (end, 0.), (end, 1.), (start, 1.)],
                };
                let points = corners.map(|(a, b)| {
                    let cross = (half as f32 + b) * 0.5;
                    let (x, z) = match self.grain {
                        Grain::EastWest => (a, cross),
                        Grain::NorthSouth => (cross, a),
                    };
                    [w + (e - w) * x, base, n + (s - n) * z]
                });
                // Keep a complete four-glyph length in the same shader band,
                // including its last vertex. Wrap only at an actual joint.
                let uv = corners.map(|(a, b)| [
                    (row.rem_euclid(42) as f32 + b) / 3.,
                    band + (step as f32 + a) * 2.1,
                ]);
                let color = ink.lerp(frost, cover).extend(1.).to_array();
                append_quad_colors(out, points, [0., 1., 0.], uv, [color; 4]);
            };
            if step == 0 {
                strip(0., 0.032, face * 0.41);
                strip(0.032, 1., face);
            } else {
                strip(0., 1., face);
            }
        }
    }
}
