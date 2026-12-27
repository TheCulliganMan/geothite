//! Original native paddlefish electroreceptor anatomy. Existing reactive eye,
//! pectoral, jaw and caudal animation uses the same native skin.
use super::super::{BODY, HEAD, LEFT_FOOT, Model, RIGHT, RIGHT_FOOT, RIGHT_TIP};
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
        "../../../models/northstar_species/paddlefish-family.json"
    ))
    .expect("native authored paddlefish family");
    assert_eq!(family.schema, 1);
    family
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "tail" => RIGHT,
            "tail_tip" => RIGHT_TIP,
            _ => panic!("unknown original paddlefish skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored paddlefish surface"
        );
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
    fn paddlefish_native_two_and_three_sensory_paddles_unequal_tail_and_swim_rig() {
        for (species, count) in [("pinglet", 2), ("paddarray", 3)] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16500);
            let sensors: Vec<_> = parts
                .iter()
                .filter(|p| {
                    p.name.contains("sensory paddle") || p.name.contains("electroreceptor paddle")
                })
                .collect();
            assert_eq!(sensors.len(), count);
            assert!(
                sensors
                    .iter()
                    .all(|p| p.joint == "head" && p.pigments.iter().any(|c| c[2] > 0.8))
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "living flattened sensory rostrum")
                    .count(),
                1
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.ends_with("heterocercal tail lobe"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("articulated operculum"))
                    .count(),
                2
            );
            if species == "paddarray" {
                let lo = sensors
                    .iter()
                    .flat_map(|p| p.positions.iter())
                    .map(|v| v[1])
                    .fold(f32::INFINITY, f32::min);
                let hi = sensors
                    .iter()
                    .flat_map(|p| p.positions.iter())
                    .map(|v| v[1])
                    .fold(f32::NEG_INFINITY, f32::max);
                assert!(hi - lo > 45.);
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
                [[255; 3], [223, 180, 77], [40, 103, 131], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            for j in [RIGHT, RIGHT_TIP, LEFT_FOOT, RIGHT_FOOT] {
                assert!(m.owners.contains(&j));
            }
            assert!(!m.eyes.is_empty());
            assert!(
                m.owners
                    .iter()
                    .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len())
            );
            assert!(gait(species) == Some(Gait::Swim));
            assert_eq!(
                m.tail,
                Some([Vec3::new(8., 47., -34.), Vec3::new(28., 53., -60.)])
            );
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
