//! Diffuse skylight through the authored sprays. Compute cover in tree
//! space once on model load so both detail levels use the same leaf paint.

use bevy::prelude::Vec3;

// Woodland models have unit-height trunks and reach up to 1.48 sideways.
// A cell spans a cluster of leaflets. Leave space above the tallest tips.
const SIDE: usize = 16;
const LAYER: usize = SIDE * SIDE;
const CELL: f32 = 0.22;

fn samples(p: Vec3) -> [(usize, f32); 8] {
    let center = (SIDE - 1) as f32 * 0.5;
    let grid = Vec3::new(center + p.x / CELL, p.y * 10., center + p.z / CELL)
        .clamp(Vec3::ZERO, Vec3::splat((SIDE - 2) as f32));
    let base = grid.floor();
    let index = base.x as usize + base.z as usize * SIDE + base.y as usize * LAYER;
    let [x, y, z] = (grid - base).to_array();
    let weights = [
        (index, (1. - x) * (1. - z)),
        (index + 1, x * (1. - z)),
        (index + SIDE, (1. - x) * z),
        (index + SIDE + 1, x * z),
    ];
    std::array::from_fn(|i| {
        let (cell, weight) = weights[i % 4];
        if i < 4 {
            (cell, weight * (1. - y))
        } else {
            (cell + LAYER, weight * y)
        }
    })
}

fn openness(cover: &[f32], p: Vec3) -> f32 {
    let depth = samples(p)
        .into_iter()
        .map(|(i, weight)| cover[i] * weight)
        .sum::<f32>();
    0.65 / (0.65 + depth)
}

/// A temporary volume for one tree. Rasterize the complete canopy once on
/// load and sample the same volume on every level of detail.
pub(super) struct CanopyLight {
    cover: Vec<f32>,
    density: Vec<f32>,
}

impl CanopyLight {
    pub(super) fn new(indices: &[u32], leaf: impl Fn(usize) -> Option<Vec3>) -> Self {
        let mut cover = vec![0.0; LAYER * SIDE];
        let mut density = vec![0.0; LAYER * SIDE];
        for &triangle in indices.as_chunks::<3>().0 {
            let [Some(a), Some(b), Some(c)] = triangle.map(|i| leaf(i as usize)) else {
                continue;
            };
            // Project closed leaves onto three planes. Each face has a back,
            // and a cross product measures twice the area of its triangle.
            let projection = (b - a).cross(c - a).abs() / 4.;
            let area = projection.y / (CELL * CELL);
            let side = (projection.x + projection.z) / (CELL * 0.1);
            for (i, weight) in samples((a + b + c) / 3.) {
                cover[i] += weight * area;
                density[i] += weight * (area + side);
            }
        }
        for i in (0..cover.len() - LAYER).rev() {
            let above = cover[i + LAYER];
            cover[i] += above;
        }
        Self { cover, density }
    }

    /// Turn the normal toward openings and tint the sheltered interior.
    /// Preserve its vertical component for snow accumulation on the tips.
    pub(super) fn shade(
        &self,
        center: Vec3,
        normal: Vec3,
        color: Vec3,
        strength: f32,
    ) -> (Vec3, Vec3) {
        let p = center + Vec3::Y * 0.135;
        let shade = (1. - openness(&self.cover, p)) * strength;
        let paint = color * (Vec3::ONE - Vec3::new(0.46, 0.34, 0.16) * shade);

        // A lateral opening can still illuminate a spray under another bough.
        let gradient = |axis: Vec3| {
            let d = axis * (CELL * 0.65);
            let sky = openness(&self.cover, p + d) - openness(&self.cover, p - d);
            let air = openness(&self.density, center + d) - openness(&self.density, center - d);
            sky * 0.38 + air * 0.72
        };
        let [x, y, z] = normal.to_array();
        let turn = (x * gradient(Vec3::Z) - z * gradient(Vec3::X)).clamp(-0.66, 0.66);
        let (sine, cosine) = turn.sin_cos();
        (Vec3::new(x * cosine - z * sine, y, z * cosine + x * sine), paint)
    }
}

/// A shared tint per prototype keeps the youngest growth on a tree coherent.
pub(super) fn growth(phase: f32) -> Vec3 {
    let warmth = (phase * 1.83).sin();
    Vec3::new(0.15, 0.12, 0.076) + Vec3::new(0.23, 0.074, -0.12) * warmth
}

pub(super) fn leaf([r, g, b, alpha]: [f32; 4], height: f32, tint: Vec3) -> [f32; 4] {
    let level = height.clamp(0., 1.);
    let paint = Vec3::new(r, g, b) * (Vec3::ONE + tint * level * level);
    paint.min(Vec3::ONE).extend(alpha).to_array()
}
