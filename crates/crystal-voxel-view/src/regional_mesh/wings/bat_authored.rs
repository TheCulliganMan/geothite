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
    fn noctector_membranes_keep_the_forward_face_clear_and_native_rib_contrast() {
        let parts = FAMILY.parts.iter().filter(|p| p.species == "noctector").collect::<Vec<_>>();
        let face = parts.iter().find(|p| p.name == "sculpted masked face").unwrap();
        let forward = face.positions.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
        assert!(forward > 40. && forward < 43., "actual adult cheek, not a global model scale");
        for p in parts.iter().filter(|p| p.name.contains("flight patagium")) {
            let back = p.positions.last().unwrap();
            assert!((back[0].abs()-104.).abs() < 0.001);
            assert!(back[2] < -17. && back[2] > -23., "adult membrane remains lateral, without wrapping around the face");
            assert!(p.positions.iter().all(|v| v[2] < 4.), "wing cannot enter the actual forward cheek plane");
            let bright = p.pigments.iter().map(|v| v[1]).sum::<f32>() / p.pigments.len() as f32;
            assert!(bright > 0.44 && bright < 0.60, "purple bay reads without bleaching dark ribs");
            assert!(p.pigments.iter().filter(|v| v[2] > v[1]).count() > p.pigments.len()/3);
        }
        let mut m = Model::new([[255;3],[189,82,247],[41,58,173],[0;3]], Gaze::for_species("noctector"));
        assert!(super::super::sculpt(&mut m,"noctector"));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].radius,9.);
        assert!(m.mesh.positions.iter().zip(&m.owners).filter(|(_,joint)| **joint >= EYES).all(|(p,_)| p[2] > 30.),
                "rigged eye assemblies stay on the actual front cheek, never pasted onto the back");
        m.finish();
    }

    #[test]
    fn hushbat_upper_fold_wraps_both_cheeks_without_covering_the_sleepy_gaze() {
        let parts=FAMILY.parts.iter().filter(|p|p.species=="hushbat").collect::<Vec<_>>();
        for side in [-1.,1.] {
            let suffix=if side<0. {"-1"}else{"1"};
            let wing=parts.iter().find(|p|p.name==format!("diagonal folded wing tip {suffix}")).unwrap();
            assert!(wing.positions.iter().filter(|v|v[0]*side>18.&&v[1]>60.).count()>20);
            assert!(wing.positions.iter().all(|v|v[2]<28.));
            let back=parts.iter().find(|p|p.name==format!("wrapped proximal wing {suffix}")).unwrap();
            assert!(back.positions.iter().filter(|v|
                v[0]*side>8.&&v[0]*side<14.&&(30.0..50.0).contains(&v[1])&&v[2]< -20.).count()>25);
            let ear=parts.iter().find(|p|p.name==format!("cupped tall pinna {suffix}")).unwrap();
            assert!(ear.positions.iter().any(|v|(v[1]-95.).abs()<0.001&&v[2]<1.));
        }
        let mut m=Model::new([[255;3],[198,115,239],[66,57,165],[0;3]],Gaze::for_species("hushbat"));
        assert!(super::super::sculpt(&mut m,"hushbat"));
        assert_eq!(m.hinges[LEFT],Some(Vec3::new(-11.,62.,-6.)));
        assert_eq!(m.hinges[RIGHT],Some(Vec3::new(11.,62.,-6.)));
        assert_eq!(m.hinges[LEFT_TIP],Some(Vec3::new(-14.,56.,10.)));
        assert_eq!(m.hinges[RIGHT_TIP],Some(Vec3::new(14.,56.,10.)));
        let gaze=m.mesh.positions.iter().zip(&m.owners).filter(|(_,j)|**j>=EYES)
            .map(|(p,_)|p).collect::<Vec<_>>();
        let (lo,hi)=gaze.iter().fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),p|(lo.min(p[1]),hi.max(p[1])));
        assert!(hi-lo<9.5 && gaze.iter().all(|p|p[2]>26.5));
        assert_eq!(m.eyes[0].radius,6.);
    }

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
                let wrist_height = if species == "noctector" { 85. } else { 81. };
                let patagia = wing_parts.iter().filter(|p| p.name.contains("patagium"));
                for wing in patagia {
                    let end = wing.positions.last().unwrap();
                    // Taper into a real downturned outer finger, not the
                    // broad rounded cap of the obsolete accordion slab.
                    assert!(end[1] < 0.55 * wrist_height && end[2] < -17.);
                    let dark = wing.pigments.iter().filter(|w| w[2] > w[1]).count();
                    assert!(dark > wing.positions.len() / 3, "indigo membrane ribs and edges");
                    assert!(wing.pigments.iter().any(|w| w[1] > 0.55), "native rich inner membrane");
                }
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
            } else {
                let (shoulder_y, wrist_x, wrist_y) = if species == "noctector" {
                    (45., 54., 85.)
                } else { (46., 40., 81.) };
                assert_eq!(m.hinges[LEFT], Some(Vec3::new(-12., shoulder_y, -2.)));
                assert_eq!(m.hinges[RIGHT], Some(Vec3::new(12., shoulder_y, -2.)));
                assert_eq!(m.hinges[LEFT_TIP], Some(Vec3::new(-wrist_x, wrist_y, -10.)));
                assert_eq!(m.hinges[RIGHT_TIP], Some(Vec3::new(wrist_x, wrist_y, -10.)));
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
