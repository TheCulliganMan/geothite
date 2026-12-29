use crate::regional_mesh::{DARK, INK, Model, WHITE};
use crate::regional_species::{
    BODY, BRUSH, CREST, HEAD, JAW, LEFT, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_FOOT, RIGHT_HIND,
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
        "../../../models/northstar_species/taconite-dragons.json"
    ))
    .expect("verified original taconite ore dragons");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "crest" => CREST,
        "brush" => BRUSH,
        "jaw" => JAW,
        "left" => LEFT,
        "right" => RIGHT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown taconite dragon native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, species: &str) {
    let adult = species == "taconarch";
    m.jaw([0, 40, 41]);
    m.brush([0, 30, -36]);
    if adult {
        m.hinge(CREST, [0, 64, 26]);
    }
    for (s, arm, foot, hind) in [
        (-1, LEFT, LEFT_FOOT, LEFT_HIND),
        (1, RIGHT, RIGHT_FOOT, RIGHT_HIND),
    ] {
        m.hinge(arm, [s * 23, 37, 16]);
        m.hinge(foot, [s * 23, 37, 24]);
        m.hinge(hind, [s * 23, 37, -34]);
    }
    for p in ART.parts.iter().filter(|p| p.species == species) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed ore dragon anatomy");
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
    let eye_z = if species == "taconib" { 61 } else { 66 };
    let (lid, _) = m.eye_joints(HEAD, 58, 5);
    m.pair(lid, WHITE, [14, 58, eye_z - 3], [8, 7, 5]);
    m.eyes(HEAD, [0, 58, eye_z], 13, 5);
    m.pair(HEAD, INK, [8, 49, 70], [3, 2, 2]);
    for s in [-1, 1] {
        m.brow([s * 13, 65, eye_z - 3], DARK, [13, 4, 6], s * 22);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn taconarch_has_three_broad_scallops_two_long_flat_crown_blades_and_curled_tail() {
        let p: Vec<_> = ART.parts.iter().filter(|p| p.species == "taconarch").collect();
        let span = |part: &Part, axis: usize| {
            part.positions.iter().map(|v| v[axis]).fold(f32::NEG_INFINITY, f32::max)
                - part.positions.iter().map(|v| v[axis]).fold(f32::INFINITY, f32::min)
        };
        let plates: Vec<_> = p.iter().filter(|p| p.name == "overlapping wrapped taconite dorsal armor scute").collect();
        assert_eq!(plates.len(), 3);
        assert!(plates.iter().all(|p| span(p, 0) > 67. && span(p, 2) > 34.));
        assert!(span(plates[0], 0) > span(plates[1], 0) && span(plates[1], 0) > span(plates[2], 0));
        let crown: Vec<_> = p.iter().filter(|p| p.name == "mature fluted ore crown swept shield blade").collect();
        assert_eq!(crown.len(), 2);
        assert!(crown.iter().all(|p| p.joint == "crest" && span(p, 2) > 75. && span(p, 1) > 30.));
        assert!(p.iter().all(|p| !p.name.contains("pointed dorsal ore scute") && !p.name.contains("backward horn")));
        let tail = p.iter().find(|p| p.name == "upturned tapered armored tail tip").unwrap();
        assert_eq!(tail.joint, "brush");
        assert!(span(tail, 1) > 39. && span(tail, 2) > 38.);
    }
    #[test]
    fn pelletank_middle_stage_has_three_seamed_ore_plates_and_four_faceted_limb_blocks() {
        let ps: Vec<_> = ART.parts.iter().filter(|p|p.species=="pelletank").collect();
        let body=ps.iter().find(|p|p.name=="continuous long ore dragon ribcage").unwrap();
        let inside=|p:&Part,point:[f32;3]| {
            let o=Vec3::from_array(point);let d=Vec3::new(0.214,0.955,0.24).normalize();
            p.indices.chunks_exact(3).filter(|tri|{
                let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|Vec3::from_array(p.positions[i as usize]));
                let e=b-a;let f=c-a;let q=d.cross(f);let det=e.dot(q);
                if det.abs()<1.0e-7{return false;}
                let r=o-a;let u=r.dot(q)/det;let v=d.dot(r.cross(e))/det;
                u>=0. && v>=0. && u+v<=1. && f.dot(r.cross(e))/det>1.0e-5
            }).count()%2==1
        };
        let plates:Vec<_>=ps.iter().filter(|p|p.name=="overlapping wrapped taconite dorsal armor scute").collect();
        assert_eq!(plates.len(),3);
        for p in plates {
            assert!(p.positions.iter().filter(|&&v|inside(body,v)).count()>=100);
            assert!(p.pigments.iter().filter(|w|w[2]>0.7).count()>230);
            assert!(p.pigments.iter().filter(|w|w[1]>0.7).count()>65);
        }
        let limbs:Vec<_>=ps.iter().filter(|p|p.name=="moving armored shoulder mineral plate"||p.name=="rear ore haunch facet").collect();
        assert_eq!(limbs.len(),4);
        for p in limbs {
            assert!(p.positions.iter().filter(|&&v|inside(body,v)).count()>80);
            assert!(p.pigments.iter().filter(|w|w[2]>0.7).count()>200);
            assert!(p.pigments.iter().filter(|w|w[1]>0.7).count()>45);
        }
        let points=ps.iter().flat_map(|p|p.positions.iter().copied().map(Vec3::from_array));
        let (lo,hi)=crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-43.,0.,-103.),0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(43.,88.,74.8323),0.0001));
    }
    #[test]
    fn original_taconite_dragons_progressive_armor_horns_and_native_claws() {
        for (i, species) in ["taconib", "pelletank", "taconarch"]
            .into_iter()
            .enumerate()
        {
            let p: Vec<_> = ART.parts.iter().filter(|p| p.species == species).collect();
            assert_eq!(
                p.iter()
                    .filter(
                        |p| p.name == "overlapping wrapped taconite dorsal armor scute"
                            && p.joint == "body"
                    )
                    .count(),
                [2, 3, 3][i]
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "individual ivory ore dragon claw")
                    .count(),
                12
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "mature fluted ore crown swept shield blade"
                        && p.joint == "crest")
                    .count(),
                if i == 2 { 2 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(
                        |p| p.name == "long muscular armored ore dragon tail" && p.joint == "brush"
                    )
                    .count(),
                1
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
