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

/// Use the close mesh as the sole source of cover. The distant model can
/// have its own leaf vertices but must not cast a second layer of shade.
pub(super) fn bake(
    positions: &[[f32; 3]],
    indices: &[u32],
    foliage: &[bool],
    normals: &mut [[f32; 3]],
    colors: &mut [[f32; 4]],
) {
    let mut cover = vec![0.0; LAYER * SIDE];
    for &triangle in indices.as_chunks::<3>().0 {
        if !triangle.iter().all(|&i| foliage[i as usize]) {
            continue;
        }
        let [a, b, c] = triangle.map(|i| Vec3::from_array(positions[i as usize]));
        // Project closed leaves onto the ground. The cross product gives
        // twice the area and both sides of each leaf contribute.
        let area = (b - a).cross(c - a).y.abs() / (4. * CELL * CELL);
        for (i, weight) in samples((a + b + c) / 3.) {
            cover[i] += weight * area;
        }
    }
    for i in (0..cover.len() - LAYER).rev() {
        let above = cover[i + LAYER];
        cover[i] += above;
    }
    for (i, &position) in positions.iter().enumerate() {
        if !foliage[i] {
            continue;
        }
        // Sample above this spray to avoid shading it with its own faces.
        let p = Vec3::from_array(position) + Vec3::Y * 0.135;
        let shade = 1. - openness(&cover, p);
        for (channel, loss) in colors[i][..3].iter_mut().zip([0.46, 0.34, 0.16]) {
            *channel *= 1. - shade * loss;
        }

        // The open side of a branch catches light as a group. Turn the
        // shading normals slightly toward that opening, keeping the slope
        // used to settle snow and the original geometry in both LODs.
        let gradient = |axis: Vec3| {
            let offset = axis * (CELL * 0.65);
            openness(&cover, p + offset) - openness(&cover, p - offset)
        };
        let [x, y, z] = normals[i];
        let turn = (x * gradient(Vec3::Z) - z * gradient(Vec3::X)) * 0.48;
        let (sine, cosine) = turn.sin_cos();
        normals[i] = [x * cosine - z * sine, y, z * cosine + x * sine];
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
