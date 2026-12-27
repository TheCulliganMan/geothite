//! Original native canalarm warning canary anatomy. Existing reactive eye,
//! wing, jaw and crest animation uses the same native skin.
use super::super::{BODY,HEAD,LEFT,LEFT_TIP,LEFT_FOOT,Model,RIGHT,RIGHT_FOOT,RIGHT_TIP,CREST,RIGHT_CREST};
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
        "../../../models/northstar_species/canalarm-family.json"
    ))
    .expect("native authored canalarm family");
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
            "crest_left" => CREST,
            "jaw" => crate::regional_species::JAW,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original canalarm skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored canalarm surface"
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
    fn canalarm_native_gauge_six_feathers_crown_and_lightning_tail_wing_skin() {
        let parts=&FAMILY.parts;
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("long overlapping marked flight feather")).count(),6);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("dark enamel gauge index")).count(),5);
        assert_eq!(parts.iter().filter(|p|p.name=="angular warning flash lightning tail paddle").count(),1);
        let mut m=Model::new([[255;3],[255,200,40],[80,85,110],[0;3]],Gaze::for_species("canalarm"));
        assert!(super::super::sculpt(&mut m,"canalarm"));
        for j in [LEFT,RIGHT,LEFT_TIP,RIGHT_TIP,LEFT_FOOT,RIGHT_FOOT,CREST,RIGHT_CREST,crate::regional_species::JAW] {assert!(m.owners.contains(&j));}
        assert!(!m.eyes.is_empty());
        assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
        assert!(gait("canalarm")==Some(Gait::Wing));
        m.finish();
        assert!(m.mesh.positions.len()<20000);
    }
}
