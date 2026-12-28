//! Original native beacon lighthouse spirits anatomy. Existing reactive eye,
//! limb and luminous flame animation uses the same native skin.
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
        "../../../models/northstar_species/beacon-family.json"
    ))
    .expect("native authored beacon family");
    assert_eq!(family.schema, 1);
    family
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "beam" => crate::regional_species::EYES+1,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "arm_left" => LEFT,
            "arm_right" => RIGHT,
            "tip_left" => LEFT_TIP,
            "tip_right" => RIGHT_TIP,
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original beacon skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored beacon surface"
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



pub(super) fn sculpt(m:&mut Model,name:&str) {
    if name=="wickit" {
        append(m,name);
        m.eyes(HEAD,[0,38,18],8,6);
        let lip=m.jaw([0,33,13]);
        m.ball(lip,super::DARK,[0,31,18],[4,3,3]);
        m.hinge(CREST,[0,58,0]);
    } else {
        // The native pupil track turns the sculpted Fresnel lens.
        let (_,beam)=m.eye_joints(HEAD,41,8);
        assert_eq!(beam,crate::regional_species::EYES+1);
        append(m,name);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use crate::regional_species::{EYE_TRACKS,EYES,Gait,gait};
    #[test]
    fn splitbeam_packed_star_has_four_sharp_facets_and_two_slit_signal_jewels() {
        let parts=FAMILY.parts.iter().filter(|p|p.species=="splitbeam").collect::<Vec<_>>();
        assert_eq!(parts.len(),17);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),14_224);
        let crown=parts.iter().find(|p|p.name=="four-point concave faceted lantern star crown").unwrap();
        assert_eq!(crown.joint,"head");
        let ring_max = |row:usize| crown.positions[1+(row-1)*64..1+row*64].iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max);
        // A balloon-shaped radial interpolation produces a much broader
        // cross section near the optical face. The folded source star has
        // planar taper and the same four extreme tip coordinates.
        assert!((7.6..7.8).contains(&ring_max(3)));
        assert!((20.4..20.7).contains(&ring_max(8)));
        assert!((30.7..31.0).contains(&ring_max(12)));
        assert!((43.5..43.8).contains(&ring_max(17)));
        let jewels=parts.iter().filter(|p|p.name.starts_with("small star tip signal jewel")).collect::<Vec<_>>();
        assert_eq!(jewels.len(),2);
        for p in jewels {
            assert_eq!(p.joint,"head");
            assert_eq!(p.pigments.iter().filter(|w|w[1]>0.6).count(),244);
            assert_eq!(p.pigments.iter().filter(|w|w.iter().sum::<f32>()<0.25).count(),26);
        }
    }
    #[test]
    fn beacon_native_wax_flame_and_four_point_star_fresnel_eye_skin() {
        for species in ["wickit","splitbeam"] {
            let parts:Vec<_>=FAMILY.parts.iter().filter(|p|p.species==species).collect();
            assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
            let mut m=Model::new([[255;3],[255,180,80],[100,60,25],[0;3]],Gaze::for_species(species));
            assert!(super::super::sculpt(&mut m,species));
            for j in [LEFT,RIGHT,LEFT_FOOT,RIGHT_FOOT] {assert!(m.owners.contains(&j));}
            if species=="wickit" {
                assert!(m.owners.contains(&CREST));
                assert_eq!(parts.iter().filter(|p|p.name.starts_with("long flowing white wax drip")).count(),5);
            } else {
                assert_eq!(parts.iter().filter(|p|p.name=="moving concentric Fresnel lens core" && p.joint=="beam").count(),1);
                assert!(m.owners.contains(&(EYES+1)));
                assert_eq!(parts.iter().filter(|p|p.name=="four-point concave faceted lantern star crown").count(),1);
            }
            assert!(!m.eyes.is_empty());
            assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
            assert!(gait(species)==Some(Gait::Step));
            m.finish();
            assert!(m.mesh.positions.len()<20000);
        }
    }
}
