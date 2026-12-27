//! Original pike family surfaces: native silhouette, existing family clips,
//! unchanged Dex scale and shared runtime palette. No separate sidecar actor.
use super::super::{Model, BODY, HEAD, LEFT_FOOT, RIGHT, RIGHT_FOOT, RIGHT_TIP};
use crate::regional_species::{EYES, JAW, LEFT_BROW, RIGHT_BROW};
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
    let asset: Family = serde_json::from_str(include_str!(
        "../../../models/northstar_species/pike-family.json"
    ))
    .expect("authored native northern pike family");
    assert_eq!(asset.schema, 1);
    asset
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "jaw" => JAW,
            "lid_0" => EYES,
            "focus_0" => EYES + 1,
            "brow_left" => LEFT_BROW,
            "brow_right" => RIGHT_BROW,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "tail" => RIGHT,
            "tail_tip" => RIGHT_TIP,
            _ => panic!("unknown northern pike skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed native pike surface");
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
    use crate::regional_species::{gait, Gait};
    #[test]
    fn pike_family_native_long_muzzles_and_forked_tails_retain_swim_skin() {
        for (species, min_length) in [("pikeling", 190.), ("pikeman", 205.), ("musketunge", 217.)] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            let zmin = parts
                .iter()
                .flat_map(|p| p.positions.iter())
                .map(|p| p[2])
                .fold(f32::INFINITY, f32::min);
            let zmax = parts
                .iter()
                .flat_map(|p| p.positions.iter())
                .map(|p| p[2])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(zmax - zmin > min_length, "{species} is short and squat");
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.joint == "tail_tip" && p.name.ends_with("forked tail lobe"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "posterior rayed dorsal")
                    .count(),
                1
            );
            assert!(parts
                .iter()
                .all(|p| p.positions.iter().flatten().all(|v| v.is_finite())
                    && p.indices.len() == 6 * (p.positions.len() - 2)));
            let mut m = Model::new(
                [[255; 3], [255, 189, 0], [8, 90, 132], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            assert!(m.owners.contains(&JAW) && m.owners.contains(&RIGHT_TIP));
            assert!(m.owners.contains(&LEFT_FOOT) && m.owners.contains(&RIGHT_FOOT));
            assert!(m.tail.is_some() && !m.eyes.is_empty());
            assert!(gait(species) == Some(Gait::Swim));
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
            assert!(m.mesh.positions.iter().flatten().all(|x| x.is_finite()));
        }
    }
}
