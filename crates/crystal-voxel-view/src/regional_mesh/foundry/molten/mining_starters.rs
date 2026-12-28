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
    super::super::visor(
        m,
        if adult { 61 } else { 54 },
        if adult { 19 } else { 23 },
        10,
    );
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
