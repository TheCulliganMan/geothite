//! Silver Bay's dark sand and rounded gravel. Pigment and loose stones
//! follow the same curved high-water mark on the existing walking plane.

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_core::northstar::agatot::black_sand;

use super::super::{GroundFinish, face_bounds, lattice, meadow_noise, pebble};
use super::{Color, mix};
use crate::mesh::SurfaceMeshData;
use crate::minnesota::habitat;

pub(in crate::mesh) struct Gravel {
    cover: f32,
    wet: f32,
    swash: f32,
    fine: f32,
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Gravel {
    pub(super) fn at([x, z]: [f32; 2]) -> Option<Self> {
        // A shared vertex belongs to the sand if either incident
        // walking square is part of the authored beach.
        let (east, south) = (x * 0.5, z * 0.5);
        let columns = east.ceil() as i32 - 1..=east.floor() as i32;
        let mut rows = south.ceil() as i32 - 1..=south.floor() as i32;
        if !rows.any(|row| columns.clone().any(|col| black_sand(col, row))) {
            return None;
        }
        // Follow the upper cove, wind around the rock and curl back
        // toward the southern ledge. The second strand breaks inland.
        let ripple = meadow_noise(x * 0.74, z * 0.87);
        let cover = smooth((east - 46. + 0.33 * ripple) / 1.85);
        let line = 48.45 + 12.1 * smooth((south - 12.6) / 7.65)
            - 6.05 * smooth((south - 20.35) / 5.6);
        let distance = line - east + 0.19 * ripple;
        let wet = smooth(0.5 - distance * 1.57);
        let drift = meadow_noise(x * 0.27 + 9., z * 0.33);
        let rim = smooth(1. - (distance - 0.08).abs() / 0.43);
        let high = smooth(1. - (distance - 1.25 - drift).abs() / 0.54);
        let swash = rim.max(high * (0.45 + drift));
        let [dx, dz] = habitat::origin("MnR11C00R01");
        let fine = meadow_noise((x + dx) / 1.7, (z + dz) / 1.7);
        Some(Self { cover, wet, swash, fine })
    }

    pub(super) fn pigment(&self, trail: Color, broad: f32) -> Color {
        let dry = [0.026, 0.028, 0.034];
        let washed = [0.005, 0.008, 0.014];
        let gunmetal = [0.053, 0.064, 0.076];
        let bed = mix(mix(dry, washed, self.wet), gunmetal, self.swash);
        // Ordinary path noise exceeds the full black sand range. Reduce
        // both fields at the coordinates used by ground_color_with_path_palette.
        let sand = bed.map(|c| c - broad * 0.184 - self.fine * 0.081);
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
        let density = (0.23 + 0.51 * self.swash - 0.14 * self.wet + 0.22 * self.fine)
            * self.cover
            * (1. - snow);
        for i in 0..9 {
            let seed = |key| lattice(col * 97 + i * 9 + key, row * 71);
            if seed(0) >= density {
                continue;
            }
            let u = ((i % 3) as f32 + 0.22 + seed(1) * 0.56) / 3.;
            let v = ((i / 3) as f32 + 0.22 + seed(2) * 0.56) / 3.;
            let root = Vec3::new(w + u * (e - w), positions[0][1], n + v * (s - n));
            let size = 0.039 + seed(3).powi(2) * (0.082 + self.swash * 0.045);
            let size = size.min(u).min(1. - u).min(v).min(1. - v);
            let tint = match seed(4) {
                t if t < 0.035 => Vec3::new(0.29, 0.30, 0.32),
                t if t < 0.12 => Vec3::new(0.143, 0.061, 0.035),
                _ => Vec3::new(0.036, 0.043, 0.056) * (0.23 + 1.82 * seed(5)),
            };
            let light = (1. - finish.darkness(root.to_array())) * (1. - 0.26 * self.wet);
            pebble(mesh, root, unit * size, seed(6) * TAU, tint * light);
        }
    }
}
