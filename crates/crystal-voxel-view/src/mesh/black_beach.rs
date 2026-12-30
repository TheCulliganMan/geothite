//! Silver Bay's dark sand and rounded gravel. Pigment and loose stones
//! follow the same curved high-water mark on the existing walking plane.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::super::{GroundFinish, face_bounds, lattice, meadow_noise, pebble};
use super::{Color, mix};
use crate::mesh::SurfaceMeshData;

pub(in crate::mesh) struct Gravel {
    cover: f32,
    wet: f32,
}

impl Gravel {
    pub(super) fn at([x, z]: [f32; 2]) -> Option<Self> {
        // Two 8px source cells per walking square. The upper pocket
        // opens onto the trail to the west. Below it, the sign shares
        // the dry back of the beach with the lower stretch of sand.
        if !(28.0..=36.0).contains(&z)
            || !(96.0..=112.0).contains(&x)
            || (z < 32. && x > 108.)
            || (z > 32. && x < 100.)
        {
            return None;
        }
        let smooth = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let ripple = meadow_noise(x * 0.87, z * 1.16);
        let cover = smooth((x - 96. + ripple) / 5.);
        let along = z - 29.;
        let line = 105.4 + 0.092 * along * along + 0.48 * ripple;
        let wet = smooth(0.5 + (x - line) / 1.22);
        Some(Self { cover, wet })
    }

    pub(super) fn pigment(&self, trail: Color, broad: f32) -> Color {
        let dry = [0.105, 0.115, 0.134];
        let washed = [0.023, 0.032, 0.049];
        // Reduce the broad variation added by the path painter. Keep
        // its fine grain and the normal seasonal cover over the sand.
        let sand = mix(dry, washed, self.wet).map(|c| c - broad * 0.16);
        mix(trail, sand, self.cover)
    }

    pub(in crate::mesh) fn scatter(
        &self,
        finish: &GroundFinish<'_>,
        mesh: &mut SurfaceMeshData,
        positions: [[f32; 3]; 4],
        [col, row]: [i32; 2],
        snow: f32,
    ) {
        let [w, e, n, s] = face_bounds(&positions);
        let unit = (e - w).min(s - n);
        // The wash sorts the coarser stones into a band above the
        // smooth wet sand. Spare pale chips catch light at the edge.
        let band = 4. * self.wet * (1. - self.wet);
        let density = (0.62 + 0.37 * band - 0.26 * self.wet) * self.cover * (1. - snow);
        for i in 0..9 {
            let seed = |key| lattice(col * 97 + i * 9 + key, row * 71);
            if seed(0) >= density {
                continue;
            }
            let u = ((i % 3) as f32 + 0.22 + seed(1) * 0.56) / 3.;
            let v = ((i / 3) as f32 + 0.22 + seed(2) * 0.56) / 3.;
            let root = Vec3::new(w + u * (e - w), positions[0][1], n + v * (s - n));
            let size = 0.048 + seed(3).powi(2) * (0.10 + band * 0.05);
            let size = size.min(u).min(1. - u).min(v).min(1. - v);
            let tint = match seed(4) {
                t if t < 0.044 => Vec3::new(0.44, 0.47, 0.49),
                t if t < 0.17 => Vec3::new(0.25, 0.103, 0.057),
                _ => Vec3::new(0.073, 0.088, 0.116) * (0.37 + 1.73 * seed(5)),
            };
            let light = (1. - finish.darkness(root.to_array())) * (1. - 0.26 * self.wet);
            pebble(mesh, root, unit * size, seed(6) * TAU, tint * light);
        }
    }
}
