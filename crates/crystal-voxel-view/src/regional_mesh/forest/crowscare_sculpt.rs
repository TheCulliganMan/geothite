//! Editable original Blender Northstar Crowscare giant, evaluated closed parts
//! attached to the existing Northstar woodsman skin and four-ink palette.
use super::super::{
    BODY, CREST, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, Model, RIGHT, RIGHT_CREST, RIGHT_FOOT,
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
static CROWSCARE: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/crowscare.json"
    ))
    .expect("checked original legendary Crowscare");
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
        _ => panic!("invalid original Crowscare skin joint"),
    }
}
fn append(m: &mut Model) {
    for p in CROWSCARE.parts.iter().filter(|p| p.species == "crowscare") {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed Crowscare anatomy");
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

/// Preserves live original arm and wrist hinges, crest crow and animated face.
pub(super) fn sculpt(m: &mut Model) {
    append(m);
    m.eyes(HEAD, [0, 74, 19], 9, 4);
    for (s, arm, tip) in [(-1, LEFT, LEFT_TIP), (1, RIGHT, RIGHT_TIP)] {
        m.hinge(arm, [s * 8, 54, 1]);
        m.hinge(tip, [s * 28, 37, 10]);
        m.brow([s * 10, 79, 18], INK, [6, 2, 3], s * 25);
    }
}
#[cfg(test)]
#[test]
fn original_crowscare_has_perched_corvid_straw_stitches_and_live_claws() {
    use crate::regional_mesh::Gaze;
    let parts = &CROWSCARE.parts;
    assert_eq!(parts.len(), 72);
    assert_eq!(
        parts.iter().map(|p| p.positions.len()).sum::<usize>(),
        15_124
    );
    let count = |label: &str, owner: &str| {
        parts
            .iter()
            .filter(|p| p.name == label && p.joint == owner)
            .count()
    };
    assert_eq!(count("perched crow torso", "crest"), 1);
    assert_eq!(count("swept separate crow primary", "crest"), 5);
    assert_eq!(count("draped separate crow secondary", "crest"), 4);
    assert_eq!(count("long hooked straw finger", "tip_left"), 3);
    assert_eq!(count("long hooked straw finger", "tip_right"), 3);
    assert_eq!(count("dark seam binding stitch", "head"), 7);
    let mut m = Model::new(
        [[255; 3], [206, 156, 82], [66, 49, 90], [0; 3]],
        Gaze::for_species("crowscare"),
    );
    sculpt(&mut m);
    for j in [
        BODY, HEAD, CREST, LEFT, RIGHT, LEFT_TIP, RIGHT_TIP, LEFT_FOOT, RIGHT_FOOT,
    ] {
        assert!(m.owners.contains(&j));
    }
    assert_eq!(m.hinges[LEFT].unwrap().to_array(), [-8., 54., 1.]);
    assert_eq!(m.hinges[RIGHT_TIP].unwrap().to_array(), [28., 37., 10.]);
    assert_eq!(m.eyes.len(), 1);
}
