//! Original authored trout surfaces. The native rig, tail curl, jaw, eyes,
//! shared palette and Dex length scaling remain unchanged.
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
        "../../../models/northstar_species/trout-family.json"
    ))
    .expect("native authored trout family");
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
            _ => panic!("unknown trout skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored trout surface"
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
    fn rillbow_eyes_are_lateral_seated_lenses_not_forward_protruding_balls() {
        let mut m = Model::new([[255;3],[189,214,206],[49,107,123],[0;3]], Gaze::for_species("rillbow"));
        assert!(super::super::sculpt(&mut m,"rillbow"));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,50.);
        assert_eq!(m.eyes[0].radius,9.);
        let eye = EYES+1;
        let pupils = m.owners.iter().zip(&m.mesh.positions).filter(|(j,_)|**j==eye);
        for (_,p) in pupils {
            assert!(p[0].abs()>20. && p[2]<54., "pupil must sit on the lateral orbital face");
        }
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-50.,12.12646,-74.),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(75.,104.0601,68.43859),0.00001));
        assert_eq!(m.tail,Some([Vec3::new(13.,52.,-20.), Vec3::new(49.,75.,-52.)]));
        m.finish();
        assert!(m.neck.abs_diff_eq(Vec3::new(-0.13596764,0.38622284,0.47160262),0.000001));
    }

    #[test]
    fn authored_trout_deep_body_adipose_curved_fork_and_gill_keep_native_swim_skin() {
        for species in ["rillbow", "torrout"] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("tapered operculum"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.ends_with("forked caudal lobe"))
                    .count(),
                2
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "small adipose fin")
                    .count(),
                1
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "large rayed dorsal fin")
                    .count(),
                1
            );
            let body = parts
                .iter()
                .find(|p| p.name == "continuous deep trout body")
                .unwrap();
            let lo = body
                .positions
                .iter()
                .map(|v| v[1])
                .fold(f32::INFINITY, f32::min);
            let hi = body
                .positions
                .iter()
                .map(|v| v[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(hi - lo > if species == "torrout" { 56. } else { 46. });
            assert!(body.pigments.iter().any(|v| v[0] > 0.75));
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
                Some([Vec3::new(13., 52., -20.), Vec3::new(49., 75., -52.)])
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
