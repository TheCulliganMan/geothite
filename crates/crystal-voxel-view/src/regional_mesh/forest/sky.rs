//! Northern lights, inversion layers and the split current.

use super::{HEAD, Model, SIDES};

pub(super) fn star(m: &mut Model, name: &str) {
    super::super::starter_sculpts::append(m, name);
    m.eyes(HEAD, [0, 68, 21], 8, 5);
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 11, 65, -4]);
        m.hinge(tip, [s * 30, 60, -9]);
    }
}

pub(super) fn mirage(m: &mut Model, name: &str) {
    if name == "kettlurk" {
        kettlurk(m);
        return;
    }
    let upper = name == "inverveil";
    m.eye_joints(HEAD, 78, 5);
    if upper {
        for (s, arm, tip, _, _) in SIDES {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s*11, 84, 13]);
            m.hinge(arm, [s*12, 20, -3]);
            m.hinge(tip, [s*34, 21, 2]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}

/// Devil's Kettle guardian, an asymmetric open waterfall, with a swept
/// profile mask and actual authored slit optics. Keep native body rig.
fn kettlurk(m: &mut Model) {
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(crest, [s * 8, 97, 4]);
        m.hinge(arm, [s * 16, 71, 0]);
        m.hinge(tip, [s * 37, 43, 10]);
        m.hinge(foot, [s * 12, 18, 0]);
    }
    // Exact original eye line and radius. The native lid/focus joints animate
    // real slanted authored geometry; no synthetic forward-facing eyeballs.
    m.eye_joints(HEAD, 91, 3);
    m.hinge(crate::regional_species::LEFT_BROW, [-17, 93, 5]);
    m.hinge(crate::regional_species::RIGHT_BROW, [-10, 93, 17]);
    super::super::starter_sculpts::append(m, "kettlurk");
}

#[cfg(test)]
mod kettlurk_shape_tests {
    use super::*;
    use super::super::BODY;
    use crate::regional_mesh::Gaze;

    #[test]
    fn kettlurk_has_two_swept_horns_webbed_hands_and_a_real_torso_opening() {
        let mut m = Model::new(
            [[255; 3], [98, 205, 238], [57, 57, 164], [0; 3]],
            Gaze::for_species("kettlurk"),
        );
        mirage(&mut m, "kettlurk");
        for (label,count) in [
            ("swept horn",2), ("webbed palm",2), ("braced water foot",2),
            ("interwoven current",2), ("curved web finger",6),
            ("narrow angular spectral eye socket",2), ("tiny pointed spectral gaze",2),
        ] {
            assert_eq!(m.parts.iter().filter(|p|p.name.contains(&format!("/{label}-"))).count(),count);
        }
        // Trace actual projected authored triangles from front and both
        // three-quarter directions. A broad grid in the open spiral must not
        // be filled by any body mesh. This tests the hole, not centers or UVs.
        for degrees in [-35.0_f32,0.0,35.0] {
            let (sin,cos)=degrees.to_radians().sin_cos();
            let project=|p:[f32;3]| [p[0]*cos+p[2]*sin,p[1]];
            for point in [[7.,47.],[11.,47.],[5.,51.],[11.,51.],[3.,55.],[11.,55.],[1.,59.],[9.,59.],[1.,63.],[11.,63.],[1.,67.],[9.,67.]] {
                let mut hits=0;
                for part in m.parts.iter().filter(|p|p.name.starts_with(&format!("{BODY}/"))) {
                    for tri in m.mesh.indices[part.indices.clone()].chunks_exact(3) {
                        let [a,b,c]=[project(m.mesh.positions[tri[0] as usize]),project(m.mesh.positions[tri[1] as usize]),project(m.mesh.positions[tri[2] as usize])];
                        let den=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                        if den.abs()<1e-8 {continue;}
                        let u=((b[1]-c[1])*(point[0]-c[0])+(c[0]-b[0])*(point[1]-c[1]))/den;
                        let v=((c[1]-a[1])*(point[0]-c[0])+(a[0]-c[0])*(point[1]-c[1]))/den;
                        if u>=0. && v>=0. && u+v<=1. {hits+=1;}
                    }
                }
                assert_eq!(hits,0,"current hole obstructed at {degrees} degrees {point:?}");
            }
        }
        let arc_depths=m.parts.iter().filter(|p|p.name.contains("/interwoven current-")).map(|p| {
            let sample=m.mesh.positions[p.vertices.clone()].iter().filter(|v|(51.0..59.0).contains(&v[1])).collect::<Vec<_>>();
            assert!(!sample.is_empty());
            sample.iter().map(|v|v[2]).sum::<f32>()/sample.len() as f32
        }).collect::<Vec<_>>();
        assert!((arc_depths[0]-arc_depths[1]).abs()>8.,"separate front/back water streams");
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].parent,HEAD);
        assert_eq!(m.eyes[0].height,91.);
        let eye=m.mesh.positions.iter().zip(&m.owners)
            .filter(|(_,owner)|**owner>=crate::regional_species::EYES)
            .map(|(p,_)|*p).collect::<Vec<_>>();
        assert!(!eye.is_empty());
        assert!(eye.iter().all(|p|(87.0..95.0).contains(&p[1])));
        // Left-facing actual source silhouette, not a forward mascot.
        assert!(eye.iter().all(|p|p[0]<0.));
        let xmin=m.mesh.positions.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min);
        let xmax=m.mesh.positions.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max);
        let ymax=m.mesh.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
        assert!((xmax-xmin)/ymax>1.0,"source lateral reach must exceed height");
        assert!(m.mesh.positions.len()<=16500);
        assert!(crate::regional_species::gait("kettlurk")==Some(crate::regional_species::Gait::Hover));
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v|v.is_finite()));
    }
}
