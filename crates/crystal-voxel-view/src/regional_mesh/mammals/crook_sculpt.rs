//! Editable original Blender Minnesota branch-marten family, evaluated closed parts
//! attached to the existing Northstar marten skin and four-ink palette.
use super::super::super::{BODY, HEAD, Model};
use crate::regional_species::{BRUSH, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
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
static CROOKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/crook-family.json"
    ))
    .expect("checked original branch-marten family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "brush" => BRUSH,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("invalid native branch-marten joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in CROOKS.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed marten anatomy");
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
fn original_crook_line_preserves_native_four_feet_forked_brush_and_stage_morphology() {
    use crate::regional_mesh::Gaze;
    for species in ["crookit", "crookveil"] {
        let parts: Vec<_> = CROOKS
            .parts
            .iter()
            .filter(|p| p.species == species)
            .collect();
        assert_eq!(parts.len(), 30);
        assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "separate sculpted fork-tail lobe" && p.joint == "brush")
                .count(),
            2
        );
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "continuous curved fork-tail root" && p.joint == "brush")
                .count(),
            1
        );
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "swept dorsal branch-fur crest" && p.joint == "body")
                .count(),
            2
        );
        for p in &parts {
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
            [[255; 3], [206, 132, 66], [82, 58, 74], [0; 3]],
            Gaze::for_species(species),
        );
        append(&mut m, species);
        assert_eq!(m.parts.len(), parts.len());
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        for owner in [
            BODY, HEAD, BRUSH, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
        ] {
            assert!(m.owners.contains(&owner));
        }
        for p in &m.parts {
            assert!(
                m.owners[p.vertices.clone()]
                    .iter()
                    .all(|j| *j == m.owners[p.vertices.start])
            );
        }
    }
    let span = |species: &str, axis: usize| {
        let positions = || {
            CROOKS
                .parts
                .iter()
                .filter(|p| p.species == species)
                .flat_map(|p| p.positions.iter().map(move |v| v[axis]))
        };
        positions().fold(f32::NEG_INFINITY, f32::max) - positions().fold(f32::INFINITY, f32::min)
    };
    assert!(span("crookveil", 2) > span("crookit", 2) + 20.);
    assert!(span("crookveil", 1) > span("crookit", 1) + 5.);
    let head_low = |species: &str| {
        CROOKS
            .parts
            .iter()
            .filter(|p| p.species == species && p.name.contains("marten skull"))
            .flat_map(|p| p.positions.iter().map(|v| v[1]))
            .fold(f32::INFINITY, f32::min)
    };
    assert!(head_low("crookveil") < head_low("crookit") - 8.);
}

#[cfg(test)]
#[test]
fn crookit_raised_fur_crown_and_dark_fork_match_the_juvenile_sprite() {
    let parts=CROOKS.parts.iter().filter(|p|p.species=="crookit").collect::<Vec<_>>();
    let torso=parts.iter().find(|p|p.name=="continuous arched marten torso").unwrap();
    assert!(torso.positions.iter().zip(&torso.pigments)
        .filter(|(v,w)|v[1]>65.&&w[2]>0.5).count()>100);
    let crests=parts.iter().filter(|p|p.name=="swept dorsal branch-fur crest").collect::<Vec<_>>();
    assert!(crests.iter().any(|p|p.positions.iter().any(|v|v[1]>83.)));
    assert!(crests.iter().all(|p|p.pigments.iter().filter(|w|w[2]>0.6).count()>100));
    let forks=parts.iter().filter(|p|p.name=="separate sculpted fork-tail lobe").collect::<Vec<_>>();
    assert_eq!(forks.len(),2);
    for p in forks {
        assert_eq!(p.joint,"brush");
        assert!(p.positions.iter().zip(&p.pigments).filter(|(v,w)|v[1]>90.&&w[2]>0.55).count()>150);
    }
}
