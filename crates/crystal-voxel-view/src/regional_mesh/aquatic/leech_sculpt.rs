//! Original editable Leechimp and Leechurge anatomy, evaluated closed mesh parts.
use super::super::super::{BODY, HEAD, LEFT, Model, RIGHT};
use crate::regional_species::{JAW, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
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
static LEECHES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/leech-family.json"
    ))
    .expect("checked original leech family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "left" => LEFT,
        "right" => RIGHT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("invalid native leech skin joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in LEECHES.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed leech anatomy");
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
#[cfg(test)]
#[test]
fn leech_family_has_real_concave_suckers_and_native_motion() {
    use crate::regional_mesh::Gaze;
    for (species, adult, parts_n) in [("leechimp", false, 20), ("leechurge", true, 24)] {
        let parts: Vec<_> = LEECHES
            .parts
            .iter()
            .filter(|p| p.species == species)
            .collect();
        assert_eq!(parts.len(), parts_n);
        assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
        let cup = parts
            .iter()
            .find(|p| p.name == "corrugated concave feeding funnel")
            .unwrap();
        assert_eq!(cup.joint, "jaw");
        let floor = cup.positions.last().unwrap()[2];
        let rim = cup
            .positions
            .iter()
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(rim - floor > 4.0, "physical recessed funnel");
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "radial recurved sucker tooth" && p.joint == "jaw")
                .count(),
            8
        );
        let mut m = Model::new([[0; 3]; 4], Gaze::for_species(species));
        super::leech(&mut m, adult);
        for joint in [BODY, HEAD, JAW, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT] {
            assert!(m.owners.contains(&joint));
        }
        assert_eq!(m.owners.contains(&LEFT_HIND), adult);
        assert_eq!(m.owners.contains(&RIGHT_HIND), adult);
        assert_eq!(
            m.hinges[JAW].unwrap().to_array(),
            if adult {
                [0., 68., 51.]
            } else {
                [0., 44., 27.]
            }
        );
    }
}
