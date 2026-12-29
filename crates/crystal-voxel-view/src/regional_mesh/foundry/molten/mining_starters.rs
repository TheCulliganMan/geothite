use crate::regional_mesh::Model;
use crate::regional_species::{
    BODY, CREST, HEAD, LEFT, LEFT_FOOT, LEFT_TIP, RIGHT, RIGHT_FOOT, RIGHT_TIP,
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
        "../../../../models/northstar_species/mining-starters.json"
    ))
    .expect("verified original original mining starters");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "crest" => CREST,
        "left" => LEFT,
        "right" => RIGHT,
        "left_tip" => LEFT_TIP,
        "right_tip" => RIGHT_TIP,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        _ => panic!("unknown mining native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, species: &str) {
    let adult = species == "mesablast";
    let w = if species == "cindore" {
        24
    } else if adult {
        34
    } else {
        33
    };
    m.hinge(CREST, [0, if adult { 74 } else { 66 }, -2]);
    for (s, arm, tip, foot) in [
        (-1, LEFT, LEFT_TIP, LEFT_FOOT),
        (1, RIGHT, RIGHT_TIP, RIGHT_FOOT),
    ] {
        m.hinge(arm, [s * (w - 8), if adult { 48 } else { 45 }, 0]);
        m.hinge(tip, [s * (w + 8), 33, 5]);
        m.hinge(foot, [s * 20, 20, 3]);
    }
    for p in ART.parts.iter().filter(|p| p.species == species) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed original ore starter anatomy"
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
    if species == "cindore" {
        // The juvenile is charcoal and molten ore, not a goggled robot.
        // Keep the identical native enamel, iris and eyelid tracks, but
        // seat the eye lenses diagonally in the real angular ore face.
        use bevy::prelude::Quat;
        let first = m.mesh.positions.len();
        super::super::visor_eyes(m,54,23,10);
        for i in first..m.mesh.positions.len() {
            let p=Vec3::from_array(m.mesh.positions[i]);
            let side=p.x.signum();
            let old=Vec3::new(side*10.,54.,28.);
            let center=Vec3::new(side*12.,54.,28.);
            let turn=Quat::from_rotation_y(side*37_f32.to_radians());
            let scale=Vec3::new(1.,1.,0.72);
            m.mesh.positions[i]=(center+turn*((p-old)*scale)).to_array();
            m.mesh.normals[i]=(turn*(Vec3::from_array(m.mesh.normals[i])/scale)).normalize().to_array();
        }
        // This is an actual mounted eye plane, but its most anterior point
        // still defines the original neutral envelope and native neck.
        let front=m.mesh.positions[first..].iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max);
        for p in &mut m.mesh.positions[first..] {p[2]+=33.-front;}
    } else {
        super::super::visor(m,if adult {61}else{54},if adult {19}else{23},10);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    // Front and rear orthographic ray against actual source triangles.
    // A raised colored blob cannot satisfy the recessed louver test.
    fn depth(part:&Part,x:f32,y:f32,direction:f32)->f32 {
        part.indices.chunks_exact(3).filter_map(|tri| {
            let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|part.positions[i as usize]);
            let det=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
            if det.abs()<1e-8{return None;}
            let u=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(y-c[1]))/det;
            let v=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(y-c[1]))/det;
            (u>=0.0 && v>=0.0 && u+v<=1.0).then_some(direction*(u*a[2]+v*b[2]+(1.0-u-v)*c[2]))
        }).fold(f32::NEG_INFINITY,f32::max)
    }
    #[test]
    fn pelletor_two_rear_molten_ports_are_physical_recesses_with_dark_divider() {
        let parts=ART.parts.iter().filter(|p|p.species=="pelletor").collect::<Vec<_>>();
        assert_eq!(parts.len(),27);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),10_862);
        let shell=parts.iter().find(|p|p.name=="rounded recessed twin rear furnace surround").unwrap();
        let bridge=parts.iter().find(|p|p.name=="dark iron bridge separating rear ports").unwrap();
        let slots=parts.iter().filter(|p|p.name=="recessed rear molten furnace port").collect::<Vec<_>>();
        assert_eq!(slots.len(),2);
        assert!(shell.joint=="body" && bridge.joint=="body" && slots.iter().all(|p|p.joint=="body"));
        assert!(slots.iter().all(|p|p.pigments.iter().all(|w|w[1]>0.90)));
        assert!(bridge.pigments.iter().all(|w|w[1]==0.0 && w[2]>0.85));
        let rim=shell.positions.iter().map(|p|-p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(rim>36.5);
        for x in [-5.0,0.0,5.0] {
            for y in [34.0,44.0] {
                let floor=depth(shell,x,y,-1.0);
                let bar=slots.iter().map(|p|depth(p,x,y,-1.0)).fold(f32::NEG_INFINITY,f32::max);
                assert!((30.9..31.1).contains(&floor));
                assert!((33.0..33.4).contains(&bar));
                assert!(rim-bar>3.0 && bar-floor>2.0);
            }
            let divider=depth(bridge,x,39.0,-1.0);
            assert!(divider>35.5);
            assert!(slots.iter().all(|p|!depth(p,x,39.0,-1.0).is_finite()));
        }
    }
    #[test]
    fn mesablast_three_recessed_hot_slots_each_side_and_four_rear_exhausts() {
        let parts=ART.parts.iter().filter(|p|p.species=="mesablast").collect::<Vec<_>>();
        assert_eq!(parts.len(),46);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),16_262);
        assert_eq!(parts.iter().filter(|p|p.name=="rear heat exhaust cooling louver").count(),4);
        assert_eq!(parts.iter().filter(|p|p.name=="armored rear firebox recessed surround").count(),1);
        for (joint,side) in [("left",-1.0_f32),("right",1.0_f32)] {
            let shell=parts.iter().find(|p|p.name=="heavy articulated ore shoulder"&&p.joint==joint).unwrap();
            let hot=parts.iter().filter(|p|p.name=="recessed shoulder furnace louver"&&p.joint==joint).collect::<Vec<_>>();
            assert_eq!(hot.len(),6);
            for direction in [-1.0_f32,1.0] {
                let rim=shell.positions.iter().map(|p|p[2]*direction).fold(f32::NEG_INFINITY,f32::max);
                assert!(rim>24.0);
                for slot in [-1.0_f32,0.0,1.0] {
                    let x=side*40.4+slot*5.4;
                    let floor=depth(shell,x,53.0,direction);
                    let bar=hot.iter().map(|p|depth(p,x,53.0,direction)).fold(f32::NEG_INFINITY,f32::max);
                    assert!((16.0..17.0).contains(&floor));
                    assert!((17.5..18.5).contains(&bar));
                    assert!(bar>floor+1.0 && rim-bar>5.0);
                }
            }
        }
    }
    #[test]
    fn mesablast_adult_window_is_rectangular_and_visible_over_lower_steel_ribs() {
        let p: Vec<_>=ART.parts.iter().filter(|p|p.species=="mesablast").collect();
        let core=p.iter().find(|p|p.name=="recessed glowing hearth core").unwrap();
        let ribs:Vec<_>=p.iter().filter(|p|p.name=="inset heat resistant hearth grille").collect();
        assert_eq!(ribs.len(),3);
        // Across the full central window, the glowing geometric panel is
        // in front of every opaque armor and the cooling ribs below it.
        for y in 27..41 {
            for x in -10..=10 {
                let inset=p.iter().find(|p|p.name=="red furnace hearth door inset").unwrap();
                let h=depth(core,x as f32,y as f32,1.).max(depth(inset,x as f32,y as f32,1.));
                assert!(h.is_finite());
                assert!(p.iter().filter(|q|q.name!=core.name
                    && q.name!="red furnace hearth door inset")
                    .all(|q|depth(q,x as f32,y as f32,1.) < h));
            }
        }
        let points=p.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-65.32127,-1.06493,-38.),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(63.01533,98.,36.44252),0.0001));
    }
    #[test]
    fn cindore_molten_grin_is_attached_and_rear_vein_continues_through_actual_ore() {
        let parts:Vec<_>=ART.parts.iter().filter(|p|p.species=="cindore").collect();
        let mouth=parts.iter().find(|p|p.name=="glowing Cindore lower mouth seam" && p.joint=="head").unwrap();
        let body=parts.iter().find(|p|p.name=="continuous sculpted furnace torso").unwrap();
        let cap=parts.iter().find(|p|p.name=="angular charcoal brow and head cap").unwrap();
        assert_eq!(mouth.positions.len(),342);
        // Every original 20-vertex loop follows the actual face at its
        // source-space ring center; the hot seam is not a floating lip.
        for ring in mouth.positions[1..mouth.positions.len()-1].chunks_exact(20) {
            let c=ring.iter().map(|p|Vec3::from_array(*p)).sum::<Vec3>()/20.;
            let z=depth(body,c.x,c.y,1.).max(depth(cap,c.x,c.y,1.));
            assert!((c.z-z-0.9).abs()<0.04);
        }
        let (lo,hi)=crate::species_rig::point_bounds(mouth.positions.iter().copied().map(Vec3::from_array));
        assert!(hi.x-lo.x>43.);
        assert!((lo.y-31.52305).abs()<0.0001,"native neck extent must remain at the authored forehead/face anchor");
        for n in ["continuous sculpted furnace torso","angular charcoal brow and head cap","back ore pellet with chipped facets"] {
            assert!(parts.iter().filter(|p|p.name==n).flat_map(|p|&p.pigments).filter(|w|w[1]>0.9).count()>30);
        }
        let crown=parts.iter().find(|p|p.name=="splitting molten iron ore crown").unwrap();
        assert!(crown.pigments.iter().filter(|w|w[1]>0.9).count()>220);
        assert!(parts.iter().filter(|p|p.name=="heavy articulated ore shoulder").flat_map(|p|&p.positions).all(|p|p[1]<49.));
        let (lo,hi)=crate::species_rig::point_bounds(parts.iter().flat_map(|p|p.positions.iter().copied()).map(Vec3::from_array));
        assert!(lo.distance(Vec3::new(-49.36331,-1.06493,-33.00216))<0.0001);
        assert!(hi.distance(Vec3::new(47.34013,93.,31.03259))<0.0001);
    }

    #[test]
    fn cindore_visible_side_molten_vein_and_tapered_ore_cap_survive_real_occlusion() {
        let parts=ART.parts.iter().filter(|p|p.species=="cindore").collect::<Vec<_>>();
        let cap=parts.iter().find(|p|p.name=="angular charcoal brow and head cap").unwrap();
        let top=cap.positions.iter().filter(|p|p[1]>65.);
        let (lo,hi)=top.map(|p|p[0]).fold((f32::INFINITY,f32::NEG_INFINITY),|(a,b),x|(a.min(x),b.max(x)));
        assert!(hi-lo<32.,"juvenile upper ore cap tapers rather than forming ape shoulders");
        for side in [-1.,1.] {
            // Rasterize actual authored triangle faces onto the Y/Z side
            // plane, retaining only the nearest real surface and its
            // interpolated hot ink. Hidden buried pigment cannot pass.
            let mut rays=[[(f32::NEG_INFINITY,0_f32);61];50];
            for part in &parts {
                for tri in part.indices.chunks_exact(3) {
                    let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|part.positions[i as usize]);
                    let [wa,wb,wc]=[tri[0],tri[1],tri[2]].map(|i|part.pigments[i as usize][1]);
                    let det=(b[2]-c[2])*(a[1]-c[1])+(c[1]-b[1])*(a[2]-c[2]);
                    if det.abs()<1e-8 {continue}
                    let miny=a[1].min(b[1]).min(c[1]).ceil().max(25.) as i32;
                    let maxy=a[1].max(b[1]).max(c[1]).floor().min(74.) as i32;
                    let minz=a[2].min(b[2]).min(c[2]).ceil().max(-30.) as i32;
                    let maxz=a[2].max(b[2]).max(c[2]).floor().min(30.) as i32;
                    for y in miny..=maxy {
                        for z in minz..=maxz {
                            let u=((b[2]-c[2])*(y as f32-c[1])+(c[1]-b[1])*(z as f32-c[2]))/det;
                            let v=((c[2]-a[2])*(y as f32-c[1])+(a[1]-c[1])*(z as f32-c[2]))/det;
                            if u<0.||v<0.||u+v>1. {continue}
                            let q=1.-u-v;
                            let x=side*(u*a[0]+v*b[0]+q*c[0]);
                            let ray=&mut rays[(y-25)as usize][(z+30)as usize];
                            if x>ray.0 {*ray=(x,u*wa+v*wb+q*wc);}
                        }
                    }
                }
            }
            let hot=rays.iter().flatten().filter(|(_,w)|*w>0.72).count();
            let rows=rays.iter().filter(|row|row.iter().any(|(_,w)|*w>0.72)).count();
            assert!(hot>280 && rows>35,"side glow must actually survive the occluding ore plates: {side} {hot} {rows}");
        }
        let mut m=Model::new([[255;3],[255,107,24],[66,57,66],[0;3]],crate::regional_mesh::Gaze::for_species("cindore"));
        sculpt(&mut m,"cindore");
        assert!(!m.parts.iter().any(|p|p.name.contains("bezel")));
        assert_eq!(m.eyes.len(),1);
        assert_eq!(m.eyes[0].height,54.);
        assert_eq!(m.eyes[0].radius,4.);
        let (lo,hi)=crate::species_rig::point_bounds(m.mesh.positions.iter().copied().map(Vec3::from_array));
        assert!(lo.abs_diff_eq(Vec3::new(-49.36331,-1.06493,-33.00216),0.00001));
        assert!(hi.abs_diff_eq(Vec3::new(47.34013,93.,33.),0.00001));
        m.finish();
        assert!(m.neck.abs_diff_eq(Vec3::new(0.009251282,0.5392587,0.0001398176),0.000001));
    }

    #[test]
    fn original_mining_starters_distinct_ore_crown_heart_and_hollow_furnace() {
        for (i, species) in ["cindore", "pelletor", "mesablast"].into_iter().enumerate() {
            let p: Vec<_> = ART.parts.iter().filter(|p| p.species == species).collect();
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "splitting molten iron ore crown" && p.joint == "crest")
                    .count(),
                if i < 2 { 1 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "bright molten circular pellet heart")
                    .count(),
                if i == 1 { 1 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name.contains("hollow flared iron furnace chimney")
                        && p.joint == "crest")
                    .count(),
                if i == 2 { 1 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "faceted articulated ore fist")
                    .count(),
                2
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "steel boot toe plate")
                    .count(),
                if i == 2 { 6 } else { 0 }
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
