use crate::regional_mesh::{DARK, LIGHT, Model, WHITE};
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
        "../../../../models/northstar_species/trilobite-family.json"
    ))
    .expect("verified original trilobite fossil sculpts");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "right" => RIGHT,
        "left" => LEFT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown trilobite native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, species: &str) {
    let adult = species == "panoplite";
    m.jaw([0, 33, 45]);
    for (s, arm, foot, hind) in [
        (-1, LEFT, LEFT_FOOT, LEFT_HIND),
        (1, RIGHT, RIGHT_FOOT, RIGHT_HIND),
    ] {
        m.hinge(arm, [s * 25, 40, 25]);
        m.hinge(foot, [s * 23, 32, 14]);
        m.hinge(hind, [s * 23, 32, -16]);
    }
    for p in ART.parts.iter().filter(|p| p.species == species) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed trilobite native anatomy"
        );
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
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
    let (_, gaze) = m.eye_joints(HEAD, 44, 6);
    for s in [-1, 1] {
        let slant = if adult { 24 } else { 9 };
        m.brow([s * 17, 53, 56], LIGHT, [17, 5, 6], s * slant);
        let start=m.mesh.positions.len();
        m.tilt(
            gaze,
            if adult { DARK } else { WHITE },
            [s * 18, 44, 59],
            [12, if adult { 5 } else { 7 }, 3],
            [0, 0, s * slant],
        );
        if adult {
            // Original adult's mature dark visor carries a narrow
            // white eye slit instead of a juvenile wide white orb.
            // Same actual gaze geometry and blink/joint anchor.
            let white=m.pigment(WHITE).extend(1.).to_array();
            let dark=m.pigment(DARK);
            let ink=(dark*0.24).extend(1.).to_array();
            let slope=(s as f32)*0.445;
            for (v,c) in m.mesh.positions[start..].iter().zip(&mut m.mesh.colors[start..]) {
                let dx=v[0]-s as f32*18.;
                let local_y=v[1]-44.-slope*dx;
                *c=if dx.abs()<8.6 && local_y.abs()<1.7 && v[2]>59.2 {white} else {ink};
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adult_panoplite_has_bronze_segmented_armor_and_dark_mature_visor() {
        let p:Vec<_>=ART.parts.iter().filter(|p|p.species=="panoplite").collect();
        let body=p.iter().find(|p|p.name=="living arthropod body below fused shell").unwrap();
        let inside=|part:&Part,v:[f32;3]|{
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();let mut hits=0;
            for t in part.indices.chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(part.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5{hits+=1}
            }
            hits%2==1
        };
        let plates:Vec<_>=p.iter().filter(|p|p.name=="overlapping three-lobed fossil shell pleuron").collect();
        assert_eq!(plates.len(),5);
        for (plate,min_contact) in plates.into_iter().zip([165,200,200,190,80]) {
            assert!(plate.positions.iter().filter(|&&v|inside(body,v)).count()>min_contact);
            assert!(plate.pigments.iter().filter(|w|w[1]>0.8).count()>80);
        }
        for (name,mature) in [("trilume",false),("panoplite",true)] {
            let mut m=Model::new([[255;3],[173,144,82],[49,82,123],[0;3]],crate::regional_mesh::Gaze::for_species(name));
            sculpt(&mut m,name);
            let focus=m.mesh.colors.iter().zip(&m.owners).filter(|(_,owner)|**owner==crate::regional_species::EYES+1).map(|(c,_)|c);
            let white=focus.clone().filter(|c|c[0]>0.8).count();
            let dark=focus.clone().filter(|c|c[0]+c[1]+c[2]<0.3).count();
            let total=focus.count();
            assert!(white>0 && total>0);
            if mature {assert!(white*2<total && dark*2>total);}
            else {assert_eq!(white,total);}
        }
    }

    #[test]
    fn trilobite_original_five_pleura_and_native_advanced_claws() {
        for (i, species) in ["trilume", "panoplite"].into_iter().enumerate() {
            let p: Vec<_> = ART.parts.iter().filter(|p| p.species == species).collect();
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "overlapping three-lobed fossil shell pleuron"
                        && p.joint == "body")
                    .count(),
                5
            );
            assert_eq!(
                p.iter()
                    .filter(
                        |p| p.name == "single broad arched cephalon helmet with axial keel"
                            && p.joint == "head"
                    )
                    .count(),
                1
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "adult sculpted digging claw finger")
                    .count(),
                4 * i
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "articulated segmented crawling limb")
                    .count(),
                6
            );
            assert!(p.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
            for part in p {
                assert_eq!(part.indices.len(), 6 * (part.positions.len() - 2));
                assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(part.pigments.iter().all(|w| {
                    w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001
                }));
                let mut edges = std::collections::BTreeMap::new();
                let mut volume = 0.;
                for t in part.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from_array(part.positions[i as usize]));
                    let n = (b - a).cross(c - a);
                    assert!(n.length_squared() > 0.00000001, "{} degenerate", part.name);
                    volume += a.dot(n);
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                    }
                }
                assert!(volume > 0. && edges.values().all(|&n| n == 2));
            }
        }
    }
}
