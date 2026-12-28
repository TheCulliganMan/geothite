//! Original native rondive four-eyed whirligig anatomy. Existing reactive eye,
//! paddle and antenna animation uses the same native skin.
use super::super::{BODY,HEAD,LEFT,LEFT_TIP,LEFT_FOOT,LEFT_HIND,Model,RIGHT,RIGHT_FOOT,RIGHT_HIND,RIGHT_TIP,CREST,RIGHT_CREST};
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
        "../../../models/northstar_species/rondive-family.json"
    ))
    .expect("native authored rondive family");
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
            "hind_left" => LEFT_HIND,
            "hind_right" => RIGHT_HIND,
            "jaw" => crate::regional_species::JAW,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original rondive skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed authored rondive surface"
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
    fn rondive_has_four_visible_white_orbital_windows_and_a_real_elytra_suture() {
        let parts=&FAMILY.parts;
        for (name,side) in [("long raised striped elytron -1",-1.),("long raised striped elytron 1",1.)] {
            let p=parts.iter().find(|p|p.name==name).unwrap();
            assert!(p.positions.iter().all(|p|side*p[0]>=1.24),"paired shell plates overlap");
        }
        let divider=parts.iter().find(|p|p.name=="continuous cyan waterline between lower and upper eyes").unwrap();
        let (lo,hi)=divider.positions.iter().fold((f32::INFINITY,f32::NEG_INFINITY),|(lo,hi),p|(lo.min(p[1]),hi.max(p[1])));
        assert!(hi-lo<3.1);
        let mut m=Model::new([[255;3],[107,198,210],[38,60,90],[0;3]],Gaze::for_species("rondive"));
        assert!(super::super::sculpt(&mut m,"rondive"));
        assert_eq!(m.eyes.len(),2);
        for cx in [-14.,14.] {
            for cy in [32.,57.] {
                let mut pale=0;let mut dark=0;
                for dx in [-6.,-5.,-4.,0.,4.,5.,6.] {
                    for dy in [-5.,-3.,0.,3.,5.] {
                        let x=cx+dx;let y=cy+dy;
                        let mut depth=f32::NEG_INFINITY;let mut pigment=Vec3::ZERO;
                        for tri in m.mesh.indices.chunks_exact(3) {
                            let [i,j,k]=[tri[0] as usize,tri[1] as usize,tri[2] as usize];
                            let a=Vec3::from_array(m.mesh.positions[i]);
                            let b=Vec3::from_array(m.mesh.positions[j])-a;
                            let c=Vec3::from_array(m.mesh.positions[k])-a;
                            let den=b.x*c.y-b.y*c.x;
                            if den.abs()<1e-7 {continue;}
                            let u=((x-a.x)*c.y-(y-a.y)*c.x)/den;
                            let v=(b.x*(y-a.y)-b.y*(x-a.x))/den;
                            if u<0.||v<0.||u+v>1.{continue;}
                            let z=a.z+u*b.z+v*c.z;
                            if z>depth {
                                depth=z;
                                let w=|i:usize|Vec3::from_array(m.mesh.colors[i][..3].try_into().unwrap());
                                pigment=w(i)*(1.-u-v)+w(j)*u+w(k)*v;
                            }
                        }
                        if pigment.x>0.60 {pale+=1;}
                        if depth.is_finite()&&pigment.element_sum()<0.1 {dark+=1;}
                    }
                }
                assert!(pale>=15&&dark>0,"the actual foremost ocular window must show ivory sclera and a dark pupil");
            }
        }
    }

    #[test]
    fn rondive_two_elytra_six_paddles_four_native_eyes_and_antenna_skin() {
        let parts=&FAMILY.parts;
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("long raised striped elytron")).count(),2);
        assert_eq!(parts.iter().filter(|p|p.name.contains("rowing paddle") || p.name.contains("powerful paddle")).count(),6);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("curved clubbed sensory antenna")).count(),2);
        let mut m=Model::new([[255;3],[107,198,210],[38,60,90],[0;3]],Gaze::for_species("rondive"));
        assert!(super::super::sculpt(&mut m,"rondive"));
        for j in [LEFT,RIGHT,LEFT_FOOT,RIGHT_FOOT,LEFT_HIND,RIGHT_HIND,CREST,RIGHT_CREST,crate::regional_species::JAW] {assert!(m.owners.contains(&j));}
        assert_eq!(m.eyes.len(),2);
        assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
        assert!(gait("rondive")==Some(Gait::Step));
        m.finish();
        assert!(m.mesh.positions.len()<20000);
    }
}
