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
            ("swept horn",2), ("upper current arm",2), ("braced water foot",2),
            ("interwoven current",2), ("curved web finger",6),
            ("narrow angular spectral eye socket",2), ("tiny pointed spectral gaze",2),
        ] {
            assert_eq!(m.parts.iter().filter(|p|p.name.contains(&format!("/{label}-"))).count(),count);
        }
        // The previous source-front-only model passed hole tests yet was
        // a razor-thin sliver in actual side-on battle. Measure projected
        // silhouette and the bounded interior opening at real 45 and 90
        // degree angles as well. No reliance on camera compensation.
        let height=m.mesh.positions.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max)
            -m.mesh.positions.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
        for (degrees,min_width,min_arm_span) in [
            (0.0_f32,1.05,80.0),
            (30.0,0.90,75.0),(-30.0,0.90,75.0),
            (45.0,0.68,60.0),(-45.0,0.77,60.0),
            (90.0,0.68,36.0),(-90.0,0.68,36.0),
        ] {
            let (sin,cos)=degrees.to_radians().sin_cos();
            let project=|p:[f32;3]|[p[0]*cos+p[2]*sin,p[1]];
            let lo=m.mesh.positions.iter().map(|p|project(*p)[0]).fold(f32::INFINITY,f32::min);
            let hi=m.mesh.positions.iter().map(|p|project(*p)[0]).fold(f32::NEG_INFINITY,f32::max);
            assert!((hi-lo)/height>=min_width,"razor-thin guardian at {degrees}°");
            // The rejected d5e native model had large isolated shoulders.
            // Instead require low flaring water wider than the upper side
            // currents at every real projected view, including ±30 and ±90.
            let width=|low:f32, high:f32| {
                let mut lo=f32::INFINITY;let mut hi=f32::NEG_INFINITY;
                for part in m.parts.iter().filter(|p|p.name.contains("/upper current arm-")) {
                    for p in m.mesh.positions[part.vertices.clone()].iter().filter(|v|(low..high).contains(&v[1])) {
                        let x=project(*p)[0];lo=lo.min(x);hi=hi.max(x);
                    }
                }
                hi-lo
            };
            let upper=width(44.,70.);let low=width(4.,22.);
            assert!(low>=min_arm_span && low>1.15*upper,"low trailing surf must replace broad shoulder silhouette at {degrees}");
            // A bounded interval of actual negative space, not a ray outside
            // the creature: occupied projected triangles on either side.
            let body_tris=m.parts.iter().filter(|p|p.name.starts_with(&format!("{BODY}/")))
                .flat_map(|p|m.mesh.indices[p.indices.clone()].chunks_exact(3))
                .map(|tri|[project(m.mesh.positions[tri[0] as usize]),project(m.mesh.positions[tri[1] as usize]),project(m.mesh.positions[tri[2] as usize])]).collect::<Vec<_>>();
            for y in [41.,51.,55.,59.,63.,67.,70.,73.,76.] {
                let occupied=(-48..=48).map(|x|body_tris.iter().any(|[a,b,c]| {
                    let den=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                    if den.abs()<1e-8 {return false;}
                    let u=((b[1]-c[1])*(x as f32-c[0])+(c[0]-b[0])*(y-c[1]))/den;
                    let v=((c[1]-a[1])*(x as f32-c[0])+(a[0]-c[0])*(y-c[1]))/den;
                    u>=0.&&v>=0.&&u+v<=1.
                })).collect::<Vec<_>>();
                let first=occupied.iter().position(|&v|v).unwrap();
                let last=occupied.iter().rposition(|&v|v).unwrap();
                let mut run=0;let mut gap=0;
                for &hit in &occupied[first..=last] {
                    if hit {run=0;} else {run+=1;gap=gap.max(run);}
                }
                // The real fefd battle still displayed the old large ring. The
                // lower/middle apron must now truly close in all views; only
                // an upper diagonal notch may remain in the exposed side.
                let max_gap=if y==41. {2} else if y==51. {if degrees.abs()==90. {8} else {5}} else if degrees==0. || degrees==30. || degrees==45. {3}
                    else if degrees.abs()==90. {11} else {17};
                assert!(last-first>=20 && gap<=max_gap, "continuous plunging curtain at {degrees} y{y}: {gap}");
                if matches!(degrees,-30. | -45.) && y==70. { assert!((9..=17).contains(&gap),"small upper curl opening survives on the exposed side"); }
                if y==76. { assert!(gap<=2,"crest remains physically joined"); }
            }
        }
        let arc_depths=m.parts.iter().filter(|p|p.name.contains("/interwoven current-")).map(|p| {
            let sample=m.mesh.positions[p.vertices.clone()].iter().filter(|v|(51.0..59.0).contains(&v[1])).collect::<Vec<_>>();
            assert!(!sample.is_empty());
            sample.iter().map(|v|v[2]).sum::<f32>()/sample.len() as f32
        }).collect::<Vec<_>>();
        assert!((arc_depths[0]-arc_depths[1]).abs()>22.,"spatially deep return wall and main breaking curtain");
        let neck=m.parts.iter().find(|p|p.name.contains("/slanted neck and shoulder surge-")).unwrap();
        let mask=m.parts.iter().find(|p|p.name.contains("/angular water mask-")).unwrap();
        assert!(m.mesh.positions[neck.vertices.clone()].iter().any(|a|m.mesh.positions[mask.vertices.clone()].iter().any(|b|
            (a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)<1.0)),
            "side-view mask must physically meet the volumetric neck");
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
        assert!((xmax-xmin)/ymax>1.15,"guardian must be wider than its crown height, not a narrow eel");
        for palm in m.parts.iter().filter(|p|p.name.contains("/upper current arm-")) {
            // The entire distal half of the single flowed arm IS the
            // actual palm and web. No duplicate closed forearm plate.
            let verts=&m.mesh.positions[palm.vertices.start+1+26*20..palm.vertices.end];
            let span=|axis:usize| verts.iter().map(|p|p[axis]).fold(f32::NEG_INFINITY,f32::max)-verts.iter().map(|p|p[axis]).fold(f32::INFINITY,f32::min);
            assert!(span(0)>26. && span(1)>29. && span(2)>22.,"claw palm must read as broad sculptural water, including oblique views");
        }
        assert!(m.mesh.positions.len()<=16500);
        assert!(crate::regional_species::gait("kettlurk")==Some(crate::regional_species::Gait::Hover));
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v|v.is_finite()));
    }
}

#[cfg(test)]
mod loomlet_shape_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    #[test]
    fn loomlet_has_one_swept_crest_and_separate_shadow_current() {
        let mut m=Model::new(
            [[255;3],[172,172,222],[65,74,148],[0;3]],
            Gaze::for_species("loomlet"),
        );
        mirage(&mut m,"loomlet");
        let tips=m.parts.iter()
            .filter(|p|p.name.contains("/crest distorted refraction tip "))
            .map(|p|m.mesh.positions[p.vertices.clone()].iter()
                .copied().max_by(|a,b|a[1].total_cmp(&b[1])).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(tips.len(),2);
        assert!(tips.iter().all(|p|p[0]>15.));
        assert!((tips[0][1]-tips[1][1]).abs()>8.0);
        let pool=m.parts.iter().find(|p|p.name.contains("/dark real low mirage pool-")).unwrap();
        let link=m.parts.iter().find(|p|p.name.contains("/narrow undulating refraction link-")).unwrap();
        let head=m.parts.iter().find(|p|p.name.contains("/small hovering distorted reflected flame-")).unwrap();
        assert!(m.mesh.positions[pool.vertices.clone()].iter().all(|p|p[1]<31.));
        assert!(m.mesh.positions[head.vertices.clone()].iter().all(|p|p[1]>=56.));
        assert!(m.mesh.positions[link.vertices.clone()].iter().any(|p|(35.0..50.0).contains(&p[1])));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].parent,HEAD);
        assert_eq!(m.eyes[0].height,78.);
    }
}

