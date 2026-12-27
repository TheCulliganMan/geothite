//! Original whitetail family; genuine detached Shedstag antlers are carried
//! by the two existing ghost crest joints. Four animated hoof contacts and
//! the existing muzzle/gaze controller remain native.
use super::super::{
    BODY, CREST, HEAD, LEFT_FOOT, LEFT_HIND, Model, RIGHT_CREST, RIGHT_FOOT, RIGHT_HIND,
};
use crate::regional_species::BRUSH;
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
        "../../../models/northstar_species/deer-family.json"
    ))
    .expect("native authored whitetail family");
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
            "brush" => BRUSH,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "hind_left" => LEFT_HIND,
            "hind_right" => RIGHT_HIND,
            _ => panic!("unknown whitetail skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored whitetail surface"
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
    fn native_whitetail_split_hooves_spotted_fawn_and_shed_antler_branches_retain_bound_rig() {
        for species in ["velvawn", "shedstag"] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("cupped deer ear"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("velvet growing bud"))
                    .count(),
                2
            );
            for joint in ["foot_left", "foot_right", "hind_left", "hind_right"] {
                let hooves: Vec<_> = parts
                    .iter()
                    .filter(|p| p.joint == joint && p.name.starts_with("cloven hoof"))
                    .collect();
                assert_eq!(hooves.len(), 2);
                assert!(
                    hooves
                        .iter()
                        .all(|p| p.positions.iter().any(|v| v[1].abs() < 0.0001))
                );
            }
            if species == "shedstag" {
                assert!(
                    parts
                        .iter()
                        .filter(|p| matches!(p.joint.as_str(), "crest" | "crest_right"))
                        .all(|p| p.positions.iter().all(|v| v[0].abs() > 25.))
                );
                // Spectral tethers bind the approved hovering beams without making them rooted skull antlers.
                assert_eq!(parts.iter().filter(|p|p.joint=="head"&&p.name.starts_with("spectral shed-antler tether")).count(),2);

                for joint in ["crest", "crest_right"] {
                    assert_eq!(
                        parts
                            .iter()
                            .filter(|p| p.joint == joint
                                && p.name.starts_with("shed guardian antler main beam"))
                            .count(),
                        1
                    );
                    assert_eq!(
                        parts
                            .iter()
                            .filter(|p| p.joint == joint
                                && p.name.starts_with("shed branching brow tine"))
                            .count(),
                        4
                    );
                }
            } else {
                assert!(!parts.iter().any(|p| p.name.starts_with("shed guardian")));
                let torso = parts
                    .iter()
                    .find(|p| p.name == "continuous deer shoulder and barrel")
                    .unwrap();
                assert!(
                    torso
                        .positions
                        .iter()
                        .zip(&torso.pigments)
                        .filter(|(v, c)| v[0].abs() > 12. && v[1] > 50. && c[0] > 0.80)
                        .count()
                        >= 20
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
                [[255; 3], [198, 156, 90], [66, 115, 58], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            for j in [LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND, BRUSH] {
                assert!(m.owners.contains(&j));
            }
            assert!(!m.eyes.is_empty());
            assert!(
                m.owners
                    .iter()
                    .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len())
            );
            assert!(gait(species) == Some(Gait::Bound));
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
