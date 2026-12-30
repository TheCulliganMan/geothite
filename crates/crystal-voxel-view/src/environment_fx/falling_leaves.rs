//! Small pieces of the actual canopy. Keep the same eight folded shapes
//! and a cupped petal in memory, repainting only when the date changes.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use crystal_render_api::{CanopySeason, CanopyStage};

use super::precipitation::Ground;
use crate::foliage::calendar::{self, Leaf};
use crate::mesh::SurfaceMeshData;

pub(super) const PETAL: Vec3 = Vec3::new(1.0, 0.60, 0.71);

#[derive(Clone, Copy)]
pub(super) struct Site {
    pub(super) leaf: Leaf,
    height: f32,
    pub(super) seed: f32,
}

impl Site {
    pub(super) fn planted(leaf: Leaf, height: f32, at: [i32; 2]) -> Self {
        // Tree-local time and scatter must survive a different camera,
        // terrain origin, particle slot or traversal of a route boundary.
        let phase = Vec2::new(at[0] as f32, at[1] as f32).dot(Vec2::new(0.731, 2.371));
        Self { leaf, height, seed: phase.rem_euclid(TAU) }
    }

    pub(super) fn blossom(self, season: CanopySeason) -> bool {
        self.leaf == Leaf::Crabapple && season.stage == CanopyStage::Bloom
    }

    pub(super) fn pose(
        self,
        base: Vec3,
        seconds: f64,
        tile: f32,
        season: CanopySeason,
        ground: Option<&Ground<'_>>,
    ) -> Transform {
        let blossom = self.blossom(season);
        let rate = 0.121 + 0.026 * self.seed.cos();
        let cycle = seconds * f64::from(rate) + f64::from(self.seed);
        let seed = self.seed + (cycle % 13.).floor() as f32 * TAU * 5. / 13.;
        // A bough releases successive leaves at different points. Petals
        // linger longer in the breeze and land closer to the apple tree.
        let active = if blossom {
            0.82
        } else {
            0.37 + f32::from(season.autumn.min(60)) * 0.009
        };
        let f = (cycle.fract() as f32 / active).min(1.);
        let turn = seed + f * TAU * 1.48;
        let heave = (turn * 1.34).sin();
        let gust = Vec3::new(0.92, 0., -0.39);
        let side = Vec3::new(-gust.z, 0., gust.x);
        let height = self.height;
        let radius = height * (0.16 + 0.09 * seed.sin());
        let start = (gust * seed.cos() + side * seed.sin()) * radius;
        let drop = height * (0.69 + 0.14 * seed.cos());
        let travel = if blossom { 0.34 } else { 0.52 };
        let drift = gust * (f * travel + 0.095 * turn.sin()) + side * (0.113 * turn.cos());
        let loft = 0.046 * heave * (f * PI).sin();
        let mut point = base + start + drift * height;
        point.y += drop * (1. - f) + height * loft;
        let mut envelope = (f * 9.).min(1.) * ((1. - f) * 8.).min(1.);
        if f > 0.45 && f < 1. && let Some(surface) = ground {
            // Approach the actual terrace under the leaf. Let it disappear
            // above an obstacle instead of travelling through solid decor.
            if let Some(landing) = surface.meadow(point) {
                let correction = landing.y - base.y;
                let t = ((f - 0.45) / 0.55).clamp(0., 1.);
                point.y += correction * t * t * (3. - 2. * t);
                envelope *= ((point.y - landing.y) / (0.26 * tile)).clamp(0., 1.);
            } else {
                envelope *= ((0.87 - f) * 4.).clamp(0., 1.);
            }
        }
        let rotation = Quat::from_euler(
            EulerRot::YXZ, turn + 0.35 * heave, 0.51 * (turn * 2.3).cos(), 0.22 + heave * 0.79,
        );
        let size = match self.leaf {
            Leaf::Maple | Leaf::Oak => 0.185,
            Leaf::Crabapple if blossom => 0.104,
            Leaf::Willow => 0.145,
            Leaf::Tamarack => 0.102,
            _ => 0.14,
        };
        Transform::from_translation(point)
            .with_rotation(rotation)
            .with_scale(Vec3::splat(tile * size * envelope * (0.97 + 0.21 * seed.sin())))
    }
}

#[derive(Resource)]
pub(super) struct Palette {
    mesh: [Handle<Mesh>; 8],
    petal: Handle<Mesh>,
    material: [Handle<StandardMaterial>; 8],
    season: Option<CanopySeason>,
}

pub(super) const SUMMER: [Vec3; 8] = [
    Vec3::new(0.41, 0.60, 0.075), Vec3::new(0.27, 0.57, 0.057),
    Vec3::new(0.15, 0.36, 0.069), Vec3::new(0.36, 0.65, 0.120),
    Vec3::new(0.20, 0.43, 0.076), Vec3::new(0.36, 0.47, 0.105),
    Vec3::new(0.32, 0.56, 0.063), Vec3::new(0.19, 0.57, 0.088),
];

impl Palette {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            mesh: Leaf::ALL.map(|kind| meshes.add(shape(kind).into_mesh())),
            petal: meshes.add(petal().into_mesh()),
            material: Leaf::ALL.map(|_| materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                perceptual_roughness: 0.82,
                ..default()
            })),
            season: None,
        }
    }

    pub(super) fn pair(&self, kind: Leaf) -> (&Handle<Mesh>, &Handle<StandardMaterial>) {
        let mesh = if kind == Leaf::Crabapple
            && self.season.is_some_and(|s| s.stage == CanopyStage::Bloom)
        {
            &self.petal
        } else {
            &self.mesh[kind as usize]
        };
        (mesh, &self.material[kind as usize])
    }

    pub(super) fn repaint(&mut self, season: CanopySeason, materials: &mut Assets<StandardMaterial>) {
        if self.season == Some(season) {
            return;
        }
        self.season = Some(season);
        for (i, (color, ink)) in SUMMER.into_iter().zip(calendar::paint(season)).enumerate() {
            let handle = &self.material[i];
            if let Some(mut material) = materials.get_mut(handle) {
                let rgb = if i == Leaf::Crabapple as usize && season.stage == CanopyStage::Bloom {
                    PETAL
                } else {
                    calendar::tint(color, ink)
                };
                material.base_color = Color::linear_rgb(rgb.x, rgb.y, rgb.z);
            }
        }
    }
}

/// Span and half width from the stem to the tip. Each side folds about
/// the raised vein and curves over at the tip, even when seen edge-on.
pub(super) fn shape(kind: Leaf) -> SurfaceMeshData {
    let profile: &[(f32, f32)] = match kind {
        Leaf::Maple => &[
            (-0.79, 0.01), (-0.64, 0.46), (-0.47, 0.89), (-0.18, 0.51),
            (0.20, 0.77), (0.24, 0.32), (0.58, 0.33), (1., 0.),
        ],
        Leaf::Oak => &[
            (-0.84, 0.01), (-0.72, 0.36), (-0.53, 0.43), (-0.36, 0.24), (-0.23, 0.53),
            (0., 0.59), (0.22, 0.36), (0.36, 0.51), (0.61, 0.45), (0.71, 0.25),
            (0.9, 0.21), (1., 0.),
        ],
        Leaf::Birch => &[(-0.8, 0.02), (-0.49, 0.54), (-0.16, 0.65), (-0.03, 0.48),
                        (0.14, 0.51), (0.49, 0.24), (0.65, 0.25), (1., 0.)],
        Leaf::Aspen => &[(-0.85, 0.03), (-0.74, 0.48), (-0.43, 0.73), (-0.03, 0.75),
                        (0.33, 0.61), (0.69, 0.34), (1., 0.)],
        Leaf::Elm => &[(-0.83, 0.02), (-0.59, 0.46), (-0.18, 0.62), (0.12, 0.49),
                      (0.29, 0.49), (0.39, 0.32), (0.58, 0.28), (1., 0.)],
        Leaf::Crabapple => &[(-0.79, 0.02), (-0.55, 0.37), (-0.21, 0.51),
                            (0.18, 0.49), (0.5, 0.31), (1., 0.)],
        Leaf::Willow => &[(-0.87, 0.01), (-0.43, 0.14), (0., 0.19), (0.48, 0.13), (1., 0.)],
        Leaf::Tamarack => &[(-0.88, 0.01), (-0.27, 0.09), (0.32, 0.08), (1., 0.)],
    };
    folded(profile, kind == Leaf::Elm, false)
}

pub(super) fn petal() -> SurfaceMeshData {
    folded(&[
        (-0.77, 0.035), (-0.45, 0.30), (-0.09, 0.56), (0.27, 0.66),
        (0.56, 0.58), (0.76, 0.31), (0.81, 0.),
    ], false, true)
}

fn folded(profile: &[(f32, f32)], asymmetric: bool, petal: bool) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let fold = if petal { -1. } else { 1. };
    for (i, &(x, width)) in profile.iter().enumerate() {
        let end = i + 1 == profile.len();
        let spine = i as u32 * 3;
        let height = 0.18 * (1. - x * x) - 0.17 * x * x * x;
        for side in if end { &[0.0_f32][..] } else { &[-1., 0., 1.][..] } {
            let z = side * width;
            let bias = if asymmetric { 0.16 * z } else { 0.052 * z };
            mesh.positions.push([x + bias, fold * (height - 0.36 * z.abs()), z + 0.086 * x * x]);
            let n = Vec3::new(fold * (0.36 * x + 0.51 * x * x), 1., fold * 0.49 * side);
            mesh.normals.push(n.normalize().to_array());
            mesh.uvs.push([0.; 2]);
            let value = (0.91 - 0.28 * side.abs() + 0.10 * x).min(1.);
            mesh.colors.push(if petal {
                let blush = 0.78 + 0.52 * x;
                [1., blush * value, (0.9 + 0.32 * x) * value, 1.]
            } else {
                [value, value, value, 1.]
            });
        }
        if i == 0 {
            continue;
        }
        for j in 0..2 {
            let a = spine - 3 + j;
            let b = if end { spine } else { spine + j };
            mesh.indices.extend([a, a + 1, b]);
            if !end {
                mesh.indices.extend([a + 1, b + 1, b]);
            }
        }
    }
    if petal {
        return mesh;
    }
    let [x, y, z] = mesh.positions[1];
    let stem = mesh.positions.len() as u32;
    for tip in [[-1.16, y - 0.08, z - 0.036], [x + 0.26, y, z - 0.059],
                [x + 0.26, y, z + 0.059], [x + 0.16, y + 0.08, z]] {
        mesh.positions.push(tip);
        mesh.normals.push(Vec3::Y.to_array());
        mesh.colors.push([0.55, 0.29, 0.18, 1.]);
        mesh.uvs.push([0.; 2]);
    }
    mesh.indices.extend([stem, stem + 3, stem + 1, stem, stem + 2, stem + 3]);
    mesh
}
