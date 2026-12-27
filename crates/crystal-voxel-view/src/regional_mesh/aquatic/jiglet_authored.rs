//! Original native jiglet golden lure anatomy. Existing reactive eye,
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
        "../../../models/northstar_species/jiglet-family.json"
    ))
    .expect("native authored jiglet family");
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
            _ => panic!("unknown original jiglet skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored jiglet surface"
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
    fn jiglet_single_open_eyelet_and_forged_hook_keep_native_swim_skin() {
        let parts=&FAMILY.parts;
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
        assert_eq!(parts.iter().filter(|p|p.name=="single raised golden open eyelet").count(),1);
        assert_eq!(parts.iter().filter(|p|p.name=="single curved forged fishing hook" && p.joint=="tail_tip").count(),1);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("spatulate jig pectoral")).count(),2);
        let mut m=Model::new([[255;3],[255,181,58],[58,120,155],[0;3]],Gaze::for_species("jiglet"));
        assert!(super::super::sculpt(&mut m,"jiglet"));
        for j in [RIGHT,RIGHT_TIP,LEFT_FOOT,RIGHT_FOOT] {assert!(m.owners.contains(&j));}
        assert!(!m.eyes.is_empty());
        assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
        assert!(gait("jiglet")==Some(Gait::Swim));
        assert_eq!(m.tail,Some([Vec3::new(4.,42.,-19.),Vec3::new(32.,45.,-49.)]));
        m.finish();
        assert!(m.mesh.positions.len()<20000);
    }
}
