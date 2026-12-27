//! Original authored regional bats; native expression and flight skin survive.
use super::{BODY, CREST, HEAD, LEFT, LEFT_TIP, Model, RIGHT, RIGHT_CREST, RIGHT_TIP};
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
        "../../../models/northstar_species/bat-family.json"
    ))
    .expect("authored native bat family");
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
            _ => panic!("unknown bat skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed patagium or skin");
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
    fn bat_family_distinct_folded_and_flight_silhouettes_retain_native_eye_and_wing_joints() {
        for (species, span) in [("hushbat", 45.), ("deepulse", 77.), ("noctector", 104.)] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            let wing_parts: Vec<_> = parts
                .iter()
                .filter(|p| p.name.contains("wing") || p.name.contains("patagium"))
                .collect();
            if species == "hushbat" {
                assert_eq!(
                    wing_parts
                        .iter()
                        .filter(|p| p.name.starts_with("wrapped proximal wing"))
                        .count(),
                    2
                );
                assert_eq!(
                    wing_parts
                        .iter()
                        .filter(|p| p.name.starts_with("diagonal folded wing tip"))
                        .count(),
                    2
                );
                assert!(
                    !wing_parts
                        .iter()
                        .any(|p| p.name.contains("flight patagium"))
                );
            } else {
                assert_eq!(
                    wing_parts
                        .iter()
                        .filter(|p| p.name.starts_with("continuous scalloped flight patagium"))
                        .count(),
                    2
                );
                assert!(parts.iter().any(|p| p.name == "lower serrated cave mantle"));
                let xmax = wing_parts
                    .iter()
                    .flat_map(|p| p.positions.iter())
                    .map(|v| v[0].abs())
                    .fold(0., f32::max);
                assert!((xmax - span).abs() < 2.5);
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
                [[255; 3], [198, 115, 239], [66, 57, 165], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            if species == "hushbat" {
                assert_eq!(m.hinges[LEFT], Some(Vec3::new(-11.,62.,-6.)));
                assert_eq!(m.hinges[RIGHT], Some(Vec3::new(11.,62.,-6.)));
                assert_eq!(m.hinges[LEFT_TIP], Some(Vec3::new(-14.,56.,10.)));
                assert_eq!(m.hinges[RIGHT_TIP], Some(Vec3::new(14.,56.,10.)));
            }
            assert!(m.owners.contains(&LEFT) && m.owners.contains(&RIGHT));
            assert!(m.owners.contains(&CREST) && m.owners.contains(&RIGHT_CREST));
            assert!(!m.eyes.is_empty());
            assert!(
                m.owners
                    .iter()
                    .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len())
            );
            assert!(m.owners.iter().any(|&j| j >= EYES));
            assert!(gait(species) == Some(Gait::Wing));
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
