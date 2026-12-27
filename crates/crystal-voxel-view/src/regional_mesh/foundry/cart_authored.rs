//! Original native cart ore hopper spirit anatomy. Existing reactive eye,
//! limb and spectral ore animation uses the same native skin.
use super::super::{BODY,HEAD,LEFT,LEFT_TIP,LEFT_FOOT,LEFT_HIND,Model,RIGHT,RIGHT_FOOT,RIGHT_HIND,RIGHT_TIP,CREST,RIGHT_CREST};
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
        "../../../models/northstar_species/cart-family.json"
    ))
    .expect("native authored cart family");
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
            "arm_left" => LEFT,
            "arm_right" => RIGHT,
            "tip_left" => LEFT_TIP,
            "tip_right" => RIGHT_TIP,
            // The central mineral crystal and left mineral stalk share the native crest hinge.
            "crest" | "crest_left" => CREST,
            "hind_left" => LEFT_HIND,
            "hind_right" => RIGHT_HIND,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original cart skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored cart surface"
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
    use crate::regional_species::{EYE_TRACKS,EYES,Gait,gait};
    #[test]
    fn ore_hopper_native_open_rim_wheels_haunted_claws_and_four_foot_tracks() {
        for species in ["cartick","haulgeist"] {
            let parts:Vec<_>=FAMILY.parts.iter().filter(|p|p.species==species).collect();
            assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
            assert_eq!(parts.iter().filter(|p|p.name=="open deep rolled-rim rectangular ore hopper").count(),1);
            if species=="cartick" {
                assert_eq!(parts.iter().filter(|p|p.name.starts_with("rolled tire and luminous rim")).count(),4);
            } else {
                assert_eq!(parts.iter().filter(|p|p.name.starts_with("living curled spectral ore plume")).count(),5);
                assert_eq!(parts.iter().filter(|p|p.name.starts_with("curved spectral claw digit")).count(),6);
                assert_eq!(parts.iter().filter(|p|p.name.starts_with("spectral curled wheel spirit")).count(),4);
            }
            let mut m=Model::new([[255;3],[150,210,150],[60,65,100],[0;3]],Gaze::for_species(species));
            assert!(super::super::sculpt(&mut m,species));
            for j in [LEFT,RIGHT,LEFT_TIP,RIGHT_TIP,LEFT_FOOT,RIGHT_FOOT,LEFT_HIND,RIGHT_HIND,CREST,RIGHT_CREST] {assert!(m.owners.contains(&j));}
            assert!(!m.eyes.is_empty());
            assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
            assert!(gait(species)==Some(Gait::Step));
            m.finish();
            assert!(m.mesh.positions.len()<20000);
        }
    }
}
