//! Crop rows follow the crests of the prairie road's actual planting beds.
//! Keep the ends ragged against paths without extending the tilled footprint.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};

use super::SurfaceMeshData;
use crate::mesh::new_bark::{lattice, meadow_noise};
use crate::model_storage::{include_model, pieces};
use crate::understory::NATIVE_SWAY_TAG;

fn model(name: &str) -> Option<&'static pieces::Piece> {
    static ROW: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    ROW.get_or_init(|| {
        pieces::read(include_model!("models/northstar_woodlands/harvest.glb"), 24_000)
    })
    .as_ref()?
    .get(name)
}

pub(super) fn phase(along: f32, across: f32) -> f32 {
    across * 0.8 + 0.22 * meadow_noise(along * 0.37, across * 0.21)
}

pub(super) fn sow(
    mesh: &mut SurfaceMeshData,
    bounds: [f32; 4],
    point: IVec2,
    base: f32,
    winter: bool,
    edges: [bool; 4],
) {
    let [w, e, n, s] = bounds;
    let unit = (e - w).min(s - n);
    let east = point.x >= 64;
    let (start, cross) = if east {
        (point.y, point.x as f32 + 0.25)
    } else {
        (point.x, point.y as f32)
    };
    // At most one crest per cell. Sampling along a shared row (including
    // its small planting error) keeps a crest on one side of a seam only.
    let row = phase(start as f32 + 0.5, cross + 0.5).round();
    let random = |j| lattice(start * 7 + j, row as i32 * 43 + 17);
    let t = 0.33 + random(1) * 0.34;
    let along = start as f32 + t;
    let mut crest = row / 0.8;
    for _ in 0..3 {
        crest += (row - phase(along, crest)) / 0.8;
    }
    let f = crest - cross;
    if !(0.0..1.).contains(&f) {
        return;
    }
    let (fx, fz) = if east { (f, t) } else { (t, f) };
    let mut clearance = 1_f32;
    for (boundary, gap) in edges.into_iter().zip([fz, 1. - fx, 1. - fz, fx]) {
        if boundary {
            clearance = clearance.min(gap);
        }
    }
    let growth = meadow_noise(0.31 * along, row * 0.23 - 6.);
    let thinning = if winter { 0.52 } else { 0.10 };
    if clearance < 0.23 || random(2) < thinning - 0.31 * growth {
        return;
    }
    // A run of neighboring rows is one planting, with younger leaves in
    // cool patches. A single bright fruit is separated by stretches of vine.
    let planting = (row as i32).div_euclid(4).rem_euclid(5);
    let (name, width, height, bend) = if winter {
        ("Stubble", 0.83, 0.78, 0.012)
    } else if matches!(planting, 0 | 3) {
        ("GoldenOats", 0.82, 0.65, 0.16)
    } else if planting == 2 {
        if random(3) < 0.35 {
            ("Pumpkin", 0.86, 0.87, 0.022)
        } else {
            ("BloomingVine", 0.85, 0.80, 0.073)
        }
    } else if growth < -0.14 || clearance < 0.45 {
        ("Sprout", 0.68, 0.62, 0.12)
    } else {
        ("SweetCorn", 0.83, 0.65, 0.093)
    };
    let Some(plant) = model(name) else { return };
    let size = (0.88 + 0.19 * growth + 0.19 * random(4))
        .min((clearance - 0.06) / (plant.radius() * width));
    let scale = Vec3::new(width, height, width) * size * unit;
    let turn = if planting == 2 || winter {
        TAU * random(5)
    } else {
        let orientation = if east { FRAC_PI_2 } else { 0. };
        orientation + 0.68 * (random(5) - 0.5) + (start & 1) as f32 * FRAC_PI_2 * 2.
    };
    let taper = (clearance * 1.8).min(1.);
    let p = Vec3::new(w + (e - w) * fx, base + unit * 0.016 * taper, n + (s - n) * fz);
    let gold = random(6) - 0.5;
    let tint = Vec3::new(1. + 0.27 * gold, 1. - 0.09 * gold, 1. - 0.25 * gold);
    plant.append(mesh, p, scale, Quat::from_rotation_y(turn), |local, _, pigment, _| {
        let level = (local.y / scale.y).clamp(0., 1.);
        let light = 0.59 + 0.55 * (level * 2.23).min(1.);
        let flex = local.y.max(0.) * bend * level;
        (pigment * tint * light, [NATIVE_SWAY_TAG, flex])
    });
}
