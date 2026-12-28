//! Native authored winter wildflowers, integrated into the existing stem and
//! expressive eye skin rather than a separate unanimated decorative prop.
use super::{
    BODY, CREST, HEAD, LEFT, LEFT_FOOT, LEFT_TIP, Model, RIGHT, RIGHT_CREST, RIGHT_FOOT, RIGHT_TIP,
};
use bevy::prelude::Vec3;
#[derive(serde::Deserialize)]
struct Family {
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
static FAMILY: std::sync::LazyLock<Family> = std::sync::LazyLock::new(|| {
    let family: Family = serde_json::from_str(include_str!(
        "../../../models/northstar_species/crocus-family.json"
    ))
    .expect("native authored crocus family");
    assert_eq!(family.schema, 1);
    family
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            "left" => LEFT,
            "right" => RIGHT,
            "left_tip" => LEFT_TIP,
            "right_tip" => RIGHT_TIP,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            _ => panic!("unknown winter crocus skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed authored petal");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(p.positions.iter().copied());
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|&n| Vec3::from_array(n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(p.pigments.iter().map(|&p| {
            let v = Vec3::from_array(p).clamp(Vec3::ZERO, Vec3::ONE);
            (v / v.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|&i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use crate::regional_species::{EYE_TRACKS, EYES, Gait, gait};
    #[test]
    fn crocus_family_closed_bud_pointed_bonnet_and_adult_mantle_keep_native_motion() {
        for (species, signature, n) in [
            ("pasquib", "closed outer bud petal", 2),
            ("thawbonnet", "draped pointed bonnet side", 2),
            ("vernacape", "vernacular mantle leaf", 6),
        ] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with(signature))
                    .count(),
                n
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("curled stem foot"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "central snow-tipped wildflower crown")
                    .count(),
                1
            );
            if species == "vernacape" {
                assert_eq!(
                    parts
                        .iter()
                        .filter(|p| p.name.starts_with("open crown"))
                        .count(),
                    4
                );
                assert_eq!(
                    parts
                        .iter()
                        .filter(|p| matches!(p.joint.as_str(), "left_tip" | "right_tip"))
                        .count(),
                    6
                );
            }
            for p in parts {
                assert!(p.positions.iter().flatten().all(|x| x.is_finite()));
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(
                    p.pigments
                        .iter()
                        .all(|c| c.iter().all(|x| (0.0..=1.0).contains(x))
                            && c.iter().sum::<f32>() <= 1.0001)
                );
            }
            let mut m = Model::new(
                [[255; 3], [198, 165, 239], [66, 57, 148], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            assert!(m.owners.contains(&LEFT_FOOT) && m.owners.contains(&RIGHT_FOOT));
            assert!(m.owners.contains(&CREST) && m.owners.contains(&RIGHT_CREST));
            assert!(m.owners.contains(&LEFT) && m.owners.contains(&RIGHT));
            assert!(!m.eyes.is_empty());
            assert!(
                m.owners
                    .iter()
                    .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len())
            );
            assert!(m.owners.iter().any(|&j| j >= EYES));
            assert!(gait(species) == Some(Gait::Step));
            m.finish();
            let ymin = m
                .mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            let ymax = m
                .mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(ymin.abs() < 0.0001 && (ymax - 1.).abs() < 0.0001);
        }
    }
}

#[cfg(test)]
#[test]
fn vernacape_native_frost_crown_and_closed_rear_collar_match_approved_art() {
    let adult = FAMILY.parts.iter().filter(|p| p.species == "vernacape").collect::<Vec<_>>();
    assert!(adult.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
    let count = |prefix: &str| adult.iter().filter(|p| p.name.starts_with(prefix)).count();
    assert_eq!(count("rear collar sepal"), 2);
    assert_eq!(count("open crown"), 4);
    for p in adult.iter().filter(|p| p.name.starts_with("open crown")) {
        assert!(p.pigments.iter().filter(|w| w[0] > w[1].max(w[2])).count() * 3 > p.positions.len());
    }
    for p in adult.iter().filter(|p| p.name.starts_with("rear collar sepal")) {
        assert_eq!(p.joint, "body");
        assert!(p.pigments.iter().all(|w| w[0] > 0.9));
    }
}
