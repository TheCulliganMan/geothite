//! Original Driftless karst limestone anatomy in the native regional rig.
//! The upper shelf, lower jaw, legs and braces are independently owned.
use crate::regional_mesh::{DARK, Model, WHITE};
use crate::regional_species::{
    BODY, HEAD, JAW, LEFT, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_FOOT, RIGHT_HIND,
};
use bevy::prelude::Vec3;
#[derive(serde::Deserialize)]
struct Asset {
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
static ART: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let a: Asset = serde_json::from_str(include_str!(
        "../../../../models/northstar_species/karst-family.json"
    ))
    .expect("checked original native karst family");
    assert_eq!(a.schema, 1);
    a
});
fn owner(j: &str) -> usize {
    match j {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "left" => LEFT,
        "right" => RIGHT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown karst native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, stage: usize) {
    let name = ["driptip", "sinknook", "karstalker"][stage];
    let width = [24, 36, 44][stage];
    m.jaw(if stage == 2 {
        [0, 18, 28]
    } else {
        [0, 20, 20 + stage as i32 * 3]
    });
    for (side, arm, fore, hind) in [
        (-1, LEFT, LEFT_FOOT, LEFT_HIND),
        (1, RIGHT, RIGHT_FOOT, RIGHT_HIND),
    ] {
        let x = side * if stage == 0 { 18 } else { width - 7 };
        m.hinge(fore, [x, 24, 21]);
        if stage > 0 {
            m.hinge(hind, [x, 28, -30]);
        }
        if stage == 2 {
            m.hinge(arm, [side * 30, 30, 10]);
        }
    }
    for p in ART.parts.iter().filter(|p| p.species == name) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed karst sculpt");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let start = m.mesh.indices.len();
        let first = m.mesh.positions.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(p.pigments.iter().map(|w| {
            let w = Vec3::from_array(*w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
    let (spacing, y, z, r) = [(10, 31, 40, 5), (11, 31, 41, 5), (13, 45, 51, 6)][stage];
    if stage == 0 {
        // The original dark cave aperture carries two small white-rimmed
        // eyes. Seat the enamel below the existing moving black pupils.
        let (lid,_) = m.eye_joints(HEAD,y,r);
        m.pair(lid,WHITE,[spacing,y,z-1],[6,4,2]);
    }
    m.eyes(HEAD, [0, y, z], spacing, r);
    if stage == 2 {
        for side in [-1, 1] {
            m.brow([side * spacing, y + 6, z - 1], DARK, [10, 3, 6], side * 20);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use std::collections::BTreeMap;
    #[test]
    fn driptip_has_real_eroded_beds_a_dark_cave_window_and_recessed_native_white_eyes() {
        let crown=ART.parts.iter().find(|p|p.species=="driptip"&&p.name=="blunt dripstone crown and overhang").unwrap();
        assert!(Vec3::from_array(*crown.positions.last().unwrap()).abs_diff_eq(Vec3::new(7.,82.,-12.),0.00005));
        for (lo,hi,count) in [(0.16,0.4,90),(0.43,0.70,50)] {
            let dark=crown.pigments.iter().enumerate().skip(1).take(crown.pigments.len()-2)
                .filter(|(i,w)|{let t=(1+(i-1)/40)as f32/28.;t>=lo&&t<=hi&&w[2]>0.65}).count();
            assert!(dark>count,"native diagonal bedding grooves must remain visible");
        }
        // The actual pale rock has a recessed dark groove in front, not
        // merely a painted horizontal ring over a smooth cone.
        let cut=crown.positions.iter().zip(&crown.pigments).enumerate().skip(1).take(crown.positions.len()-2)
            .filter(|(i,(p,w))| {
                let t=(1+(i-1)/40)as f32/28.;
                let v=(std::f32::consts::TAU*((i-1)%40)as f32/40.).sin();
                let original=-12.*t+37.*(std::f32::consts::PI*t).sin().max(0.).powf(0.35)*(1.-0.72*t)*v.max(0.).powf(0.49);
                t>0.1 && v>0.2 && w[2]>0.65 && p[2]<original-0.5
            }).count();
        assert!(cut>=14);
        let lip=ART.parts.iter().find(|p|p.species=="driptip"&&p.name=="broad asymmetric dripstone lip").unwrap();
        let jaw=ART.parts.iter().find(|p|p.species=="driptip"&&p.name=="compact narrow hinged lower stone lip").unwrap();
        let lo=lip.positions.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
        let hi=jaw.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        assert!(lo-hi>8.,"readable open dark cave window between the upper and lower shelves");
        let mut m=Model::new([[255;3],[222,206,156],[99,82,99],[0;3]],Gaze::for_species("driptip"));
        sculpt(&mut m,0);
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,31.);
        assert_eq!(m.eyes[0].radius,5.);
        let e=crate::regional_species::EYES;
        let sclera=m.owners.iter().zip(&m.mesh.positions).zip(&m.mesh.colors)
            .filter(|((j,_),w)|**j==e&&w[0]>0.9);
        assert!(sclera.clone().count()>=124);
        let white_front=sclera.map(|((_,p),_)|p[2]).fold(f32::NEG_INFINITY,f32::max);
        let pupil_front=m.owners.iter().zip(&m.mesh.positions).filter(|(j,_)|**j==e+1)
            .map(|(_,p)|p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(pupil_front>white_front+1.);
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-35.83969,-2.57374,-34.56071),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(34.44957,82.,54.22026),0.00001));
        m.finish();
        assert!(m.neck.abs_diff_eq(Vec3::new(0.,0.50077677,-0.1285358),0.000001));
    }

    #[test]
    fn original_karst_family_has_real_stone_layers_column_teeth_and_native_joint_ownership() {
        for (stage, name) in ["driptip", "sinknook", "karstalker"]
            .into_iter()
            .enumerate()
        {
            let p = ART
                .parts
                .iter()
                .filter(|p| p.species == name)
                .collect::<Vec<_>>();
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "stone pillar weight-bearing limb")
                    .count(),
                if stage == 0 { 2 } else { 4 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "upper pendant cave-column tooth" && p.joint == "head")
                    .count(),
                if stage == 2 { 3 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "lower rising cave-column tooth" && p.joint == "jaw")
                    .count(),
                if stage == 2 { 3 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "arched hooked front stone brace")
                    .count(),
                if stage == 2 { 2 } else { 0 }
            );
            if stage == 2 {
                let face = p
                    .iter()
                    .find(|p| p.name == "deep rear shadowed face cavity")
                    .unwrap();
                let top = p
                    .iter()
                    .find(|p| p.name == "upper pendant cave-column tooth")
                    .unwrap();
                assert!(
                    face.positions
                        .iter()
                        .map(|v| v[2])
                        .fold(f32::NEG_INFINITY, f32::max)
                        < top
                            .positions
                            .iter()
                            .map(|v| v[2])
                            .fold(f32::NEG_INFINITY, f32::max),
                    "cave interior cannot fill the jaw opening"
                );
            }
            for p in &p {
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(p.pigments.iter().all(|w| {
                    w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001
                }));
                let mut e = BTreeMap::new();
                let mut vol = 0.;
                for t in p.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from_array(p.positions[i as usize]));
                    let n = (b - a).cross(c - a);
                    assert!(
                        n.length_squared() > 0.00000001,
                        "{name}: {} degenerate",
                        p.name
                    );
                    vol += a.dot(n);
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        *e.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                    }
                }
                assert!(vol > 0.);
                assert!(e.values().all(|&n| n == 2));
            }
            let mut m = Model::new(
                [[255; 3], [222, 206, 156], [99, 82, 99], [0; 3]],
                Gaze::for_species(name),
            );
            sculpt(&mut m, stage);
            assert!(m.mesh.positions.len() <= 20_000);
            assert_eq!(m.mesh.positions.len(), m.owners.len());
            for j in [BODY, HEAD, JAW, LEFT_FOOT, RIGHT_FOOT] {
                assert!(m.owners.contains(&j));
            }
            if stage > 0 {
                for j in [LEFT_HIND, RIGHT_HIND] {
                    assert!(m.owners.contains(&j));
                }
            }
            if stage == 2 {
                for j in [LEFT, RIGHT] {
                    assert!(m.owners.contains(&j));
                }
            }
            for p in m.parts.iter().take(p.len()) {
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|&j| j == m.owners[p.vertices.start])
                );
            }
            assert!(m.hinges[JAW].is_some() && !m.eyes.is_empty());
            m.finish();
            assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
