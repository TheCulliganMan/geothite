//! Original Blender-authored Minnesota caddis family. Only the native
//! fitted solid surfaces change; eyes, jaw, legs and flap rigs remain live.
use super::{Model, BODY, HEAD, LEFT_TIP, RIGHT_TIP};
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
        "../../../models/northstar_species/caddis-family.json"
    ))
    .expect("authored native caddis family");
    assert_eq!(asset.schema, 1);
    asset
});

pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "left_tip" => LEFT_TIP,
            "right_tip" => RIGHT_TIP,
            _ => panic!("unknown caddis skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed caddis sculpt");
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
    #[test]
    fn tesslarv_stones_have_real_staggered_seams_and_no_exposed_mortar_pokes() {
        let larva: Vec<_> = FAMILY.parts.iter().filter(|p| p.species=="tesslarv").collect();
        let hull=larva.iter().find(|p| p.name=="continuous dark mortar case").unwrap();
        let stones: Vec<_> = larva.iter().filter(|p| p.name.starts_with("beveled case tile")).collect();
        assert_eq!(stones.len(),16);
        // A shared staggered interior rim has visibly angled seams.
        let span = |row: usize| {
            let z=&hull.positions[row*6..row*6+6];
            z.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max)
                -z.iter().map(|p|p[2]).fold(f32::INFINITY,f32::min)
        };
        assert!(span(1)>8. && span(3)>8.);
        let tri = |p: &Part, i: &[u32]| [Vec3::from_array(p.positions[i[0] as usize]),Vec3::from_array(p.positions[i[1] as usize]),Vec3::from_array(p.positions[i[2] as usize])];
        let ht: Vec<_> = hull.indices.chunks_exact(3).map(|i|tri(hull,i)).collect();
        let ray = |o: Vec3, d: Vec3, [a,b,c]: [Vec3;3]| {
            let e1=b-a; let e2=c-a; let q=d.cross(e2); let det=e1.dot(q);
            if det.abs()<0.000001 {return false}
            let u=(o-a).dot(q)/det;
            if !(0.0..=1.0).contains(&u) {return false}
            let r=(o-a).cross(e1); let v=d.dot(r)/det;
            v>=0. && u+v<=1. && e2.dot(r)/det>0.01
        };
        for stone in stones {
            assert!(stone.pigments[..4].iter().all(|w|w.iter().sum::<f32>()<0.01));
            let center=stone.positions.iter().map(|p|Vec3::from_array(*p)).sum::<Vec3>()/16.;
            let radial=Vec3::new(center.x,center.y-35.,0.);
            for idx in stone.indices.chunks_exact(3).filter(|i|i.iter().all(|&k|k>=12)) {
                let [a,b,c]=tri(stone,idx);
                let mut dir=(b-a).cross(c-a).normalize();
                if radial.dot(dir)<0. {dir=-dir;}
                for i in 1..12 {for j in 1..12-i {
                    let o=(a*((12-i-j)as f32)+b*i as f32+c*j as f32)/12.;
                    assert!(!ht.iter().any(|&t|ray(o,dir,t)), "{} mortar intersects exposed stone",stone.name);
                }}
            }
        }
        let head=larva.iter().find(|p|p.name=="larval exposed head").unwrap();
        assert!(head.positions.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max)>36.);
    }

    use super::*;
    use crate::regional_mesh::Gaze;
    use crate::regional_species::{gait, Gait, EYES, EYE_TRACKS};
    #[test]
    fn caddis_family_has_closed_real_case_tiles_and_four_wing_lobes() {
        let larva: Vec<_> = FAMILY
            .parts
            .iter()
            .filter(|p| p.species == "tesslarv")
            .collect();
        assert_eq!(
            larva
                .iter()
                .filter(|p| p.name.starts_with("beveled case tile"))
                .count(),
            16
        );
        assert!(larva
            .iter()
            .all(|p| matches!(p.joint.as_str(), "body" | "head")));
        let adult: Vec<_> = FAMILY
            .parts
            .iter()
            .filter(|p| p.species == "mothosaic")
            .collect();
        for (side, joint) in [(-1, "left_tip"), (1, "right_tip")] {
            for lobe in ["forewing", "hindwing"] {
                let prefix = format!("{lobe} {side:+} dark joined substrate");
                assert_eq!(
                    adult
                        .iter()
                        .filter(|p| p.name.starts_with(&prefix) && p.joint == joint)
                        .count(),
                    3
                );
            }
        }
        for p in &FAMILY.parts {
            assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
            assert_eq!(p.normals.len(), p.positions.len());
            assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
            assert!(p
                .pigments
                .iter()
                .all(|c| c.iter().all(|x| (0.0..=1.0).contains(x))
                    && c.iter().sum::<f32>() <= 1.0001));
        }
        assert!(gait("tesslarv") == Some(Gait::Slide));
        assert!(gait("mothosaic") == Some(Gait::Wing));
        for species in ["tesslarv", "mothosaic"] {
            let mut m = Model::new(
                [[255; 3], [198, 173, 107], [66, 107, 123], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            assert!(!m.eyes.is_empty());
            assert!(m
                .owners
                .iter()
                .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len()));
            assert_eq!(m.owners.len(), m.mesh.positions.len());
            assert!(
                m.owners.contains(&super::super::LEFT_FOOT)
                    && m.owners.contains(&super::super::RIGHT_FOOT)
            );
            if species == "mothosaic" {
                assert!(m.owners.contains(&LEFT_TIP) && m.owners.contains(&RIGHT_TIP));
            }
            // Runtime derives canonical height from unchanged Dex dimensions.
            m.finish();
            assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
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
