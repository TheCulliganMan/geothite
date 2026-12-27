//! Original native burbot bent freshwater burbot anatomy. Existing reactive eye,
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
        "../../../models/northstar_species/burbot-family.json"
    ))
    .expect("native authored burbot family");
    assert_eq!(family.schema, 1);
    family
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "jaw" => crate::regional_species::JAW,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "tail" => RIGHT,
            "tail_tip" => RIGHT_TIP,
            _ => panic!("unknown original burbot skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored burbot surface"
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
    fn burbot_native_long_banded_ribbons_and_canonical_swim_joints() {
        for species in ["keypout","latchusk"] {
            let parts: Vec<_> = FAMILY.parts.iter().filter(|p|p.species==species).collect();
            assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
            assert_eq!(parts.iter().filter(|p|p.name.starts_with("hinged curved")).count(),2);
            assert_eq!(parts.iter().filter(|p|p.name.contains("living eel caudal curve")).count(),2);
            assert_eq!(parts.iter().filter(|p|p.name.contains("ventral") && p.name.contains("ribbon")).count(),if species=="latchusk" {2}else{0});
            let mut m=Model::new([[255;3],[153,201,181],[58,70,110],[0;3]],Gaze::for_species(species));
            assert!(super::super::sculpt(&mut m,species));
            for j in [RIGHT,RIGHT_TIP,LEFT_FOOT,RIGHT_FOOT] {assert!(m.owners.contains(&j));}
            assert!(!m.eyes.is_empty());
            assert!(m.owners.contains(&crate::regional_species::JAW));
            assert_eq!(parts.iter().filter(|p|p.joint=="jaw" && p.name=="living curled key barbel").count(),1);
            assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
            assert!(gait(species)==Some(Gait::Swim));
            assert_eq!(m.tail,Some([Vec3::new(10.,50.,-23.),Vec3::new(47.,38.,-53.)]));
            m.finish();
            assert!(m.mesh.positions.len()<20000);
        }
    }
}
