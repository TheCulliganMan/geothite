//! Original native tug living harbor boiler anatomy. Existing reactive eye,
//! limb and steam animation uses the same native skin.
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
        "../../../models/northstar_species/tug-family.json"
    ))
    .expect("native authored tug family");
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
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original tug skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored tug surface"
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
    fn harbor_boiler_true_grille_gauntlets_steam_and_native_step_joints() {
        for (species,stacks) in [("tugget",1),("lakernaut",2)] {
            let parts: Vec<_> = FAMILY.parts.iter().filter(|p|p.species==species).collect();
            assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
            assert_eq!(parts.iter().filter(|p|p.name.contains("exhaust steam plume")).count(),stacks);
            assert_eq!(parts.iter().filter(|p|p.name.contains("marine gauntlet")).count(),2);
            assert_eq!(parts.iter().filter(|p|p.name.contains("recessed dark vents")).count(),1);
            assert_eq!(parts.iter().filter(|p|p.name.contains("raised golden firebox grille rib")).count(),5);
            assert_eq!(parts.iter().filter(|p|p.name.contains("propulsive gauntlet nozzle")).count(),if stacks==2{2}else{0});
            let hull = parts.iter().find(|p| p.name == "radiused steel boiler hull").unwrap();
            let furnace = parts.iter().find(|p| p.name.contains("recessed dark vents")).unwrap();
            assert_eq!(hull.joint, furnace.joint);
            // The adult casting must embed in the hull at its broad central
            // cross section, not simply approach it within a seam tolerance.
            assert!(furnace.positions.iter().any(|p| p[0].abs() < 1. && (33. ..39.).contains(&p[1]) && p[2] < 26.));
            let bed = parts.iter().find(|p| p.name.contains("cast-metal firebox slotbed")).unwrap();
            for rib in parts.iter().filter(|p| p.name.contains("raised golden firebox grille rib")) {
                assert_eq!(rib.joint, bed.joint);
                // Both tips are recessed below the outer face of the slotbed.
                for tip in [rib.positions.first().unwrap(), rib.positions.last().unwrap()] {
                    assert!(tip[2] < bed.positions.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max) - 2.);
                }
            }
            let mut m=Model::new([[255;3],[255,150,90],[40,70,110],[0;3]],Gaze::for_species(species));
            assert!(super::super::sculpt(&mut m,species));
            for j in [LEFT,RIGHT,LEFT_TIP,RIGHT_TIP,LEFT_FOOT,RIGHT_FOOT,CREST] { assert!(m.owners.contains(&j)); }
            assert_eq!(m.owners.contains(&RIGHT_CREST),stacks==2);
            assert!(!m.eyes.is_empty());
            assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
            assert!(gait(species)==Some(Gait::Step));
            m.finish();
            assert!(m.mesh.positions.len()<20000);
        }
    }
}
