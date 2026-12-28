//! Editable original Blender Northstar Bunjant giant, evaluated closed parts
//! attached to the existing Northstar woodsman skin and four-ink palette.
use super::super::{
    BODY, CREST, DARK, HEAD, LEFT, LEFT_FOOT, LEFT_TIP, Model, RIGHT, RIGHT_CREST, RIGHT_FOOT,
    RIGHT_TIP,
};
use bevy::prelude::Vec3;

#[derive(serde::Deserialize)]
struct Asset {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    species: String,
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static BUNJANT: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset =
        serde_json::from_str(include_str!("../../../models/northstar_species/bunjant.json"))
            .expect("checked original legendary Bunjant");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "crest" => CREST,
        "crest_right" => RIGHT_CREST,
        "left" => LEFT,
        "right" => RIGHT,
        "tip_left" => LEFT_TIP,
        "tip_right" => RIGHT_TIP,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        _ => panic!("invalid original Bunjant skin joint"),
    }
}
fn append(m: &mut Model) {
    for p in BUNJANT.parts.iter().filter(|p| p.species == "bunjant") {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed Bunjant anatomy");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(p.pigments.iter().map(|w| {
            let w = Vec3::from_array(*w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(owner, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{owner}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}

/// The original Bunjant-specific shape replaces the old shared woodsman
/// silhouette, keeping the exact native arm/wrist hinges and animated face.
pub(super) fn sculpt(m: &mut Model) {
    append(m);
    m.eyes(HEAD, [0, 74, 20], 9, 5);
    for (s, arm, tip) in [(-1, LEFT, LEFT_TIP), (1, RIGHT, RIGHT_TIP)] {
        m.hinge(arm, [s * 23, 54, 1]);
        m.hinge(tip, [s * 43, 37, 10]);
        m.brow([s * 10, 81, 17], DARK, [8, 3, 5], s * 29);
    }
}
#[cfg(test)]
#[test]
fn original_bunjant_preserves_branched_crown_beard_fists_and_all_native_hinges() {
    use crate::regional_mesh::Gaze;
    let parts = &BUNJANT.parts;
    assert_eq!(parts.len(), 50);
    assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
    let count = |name: &str| parts.iter().filter(|p| p.name == name).count();
    assert_eq!(count("weathered crown prong"), 5);
    assert_eq!(count("drooping rooted moss beard"), 5);
    assert_eq!(count("massive root fist palm"), 2);
    assert_eq!(count("root finger"), 6);
    assert_eq!(count("forward draped shoulder moss"), 6);
    assert_eq!(count("rear draped shoulder moss"), 6);
    assert_eq!(count("separate grounded root toe"), 6);
    for p in parts {
        assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(
            p.normals
                .iter()
                .all(|&n| (Vec3::from_array(n).length() - 1.).abs() < 0.002)
        );
        assert!(
            p.pigments
                .iter()
                .all(|w| w.iter().all(|v| (0.0..=1.0).contains(v))
                    && w.iter().sum::<f32>() <= 1.00001)
        );
        assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
        let mut edges = std::collections::BTreeMap::new();
        for tri in p.indices.chunks_exact(3) {
            for i in 0..3 {
                let (a, b) = (tri[i], tri[(i + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&n| n == 2));
    }
    let mut m = Model::new(
        [[255; 3], [140, 197, 90], [82, 74, 33], [0; 3]],
        Gaze::for_species("bunjant"),
    );
    sculpt(&mut m);
    assert!(m.mesh.positions.len() < 20_000);
    assert_eq!(m.owners.len(), m.mesh.positions.len());
    assert_eq!(m.eyes.len(), 1);
    for owner in [
        BODY,
        HEAD,
        CREST,
        RIGHT_CREST,
        LEFT,
        RIGHT,
        LEFT_TIP,
        RIGHT_TIP,
        LEFT_FOOT,
        RIGHT_FOOT,
    ] {
        assert!(m.owners.contains(&owner));
    }
    for (joint, at) in [
        (LEFT, [-23., 54., 1.]),
        (RIGHT, [23., 54., 1.]),
        (LEFT_TIP, [-43., 37., 10.]),
        (RIGHT_TIP, [43., 37., 10.]),
    ] {
        assert_eq!(m.hinges[joint], Some(Vec3::from_array(at)));
    }
}

#[cfg(test)]
#[test]
fn bunjant_real_log_end_grain_and_bark_plates_survive_native_export() {
    let palms = BUNJANT.parts.iter().filter(|p| p.name == "massive root fist palm");
    for p in palms {
        // The end is an actual transverse solid, not painted onto the old
        // longitudinal bulb. Five radial stations alternate moss and bark.
        let n = p.positions.len();
        let start = n - 1 - 9 * 24;
        let rings = (0..9).map(|i| {
            p.pigments[start + i*24 .. start + (i+1)*24]
                .iter().map(|w| w[1]).sum::<f32>() / 24.
        }).collect::<Vec<_>>();
        let high = rings.iter().copied().fold(0., f32::max);
        let low = rings.iter().copied().fold(1., f32::min);
        assert!(high - low > 0.23, "readable growth rings: {rings:?}");
    }
    for p in BUNJANT.parts.iter().filter(|p| p.name == "rear draped shoulder moss") {
        let bright = p.pigments.iter().filter(|w| w[1] > w[2]).count();
        let dark = p.pigments.iter().filter(|w| w[1] < w[2]).count();
        assert!(bright > 20 && dark > 20, "both broad bark inks");
    }
}
