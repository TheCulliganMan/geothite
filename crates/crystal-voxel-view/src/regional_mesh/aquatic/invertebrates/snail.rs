//! Original native evaluated Blender F146 shell surfaces; animation and
//! normal/shiny color are retained from the installed regional art.
use crate::regional_mesh::Model;
use crate::regional_species::{BODY, HEAD, JAW, LEFT, RIGHT};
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
        "../../../../models/northstar_species/snail-family.json"
    ))
    .expect("checked native original sanctuary snails");
    assert_eq!(a.schema, 1);
    a
});
fn owner(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "left" => LEFT,
        "right" => RIGHT,
        _ => panic!("unknown snail native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, stage: usize) {
    let name = ["snugslug", "mantlsnail", "cloisterra"][stage];
    m.jaw([0, 26, 46]);
    let width = [29, 35, 48][stage];
    for (side, joint) in [(-1, LEFT), (1, RIGHT)] {
        m.hinge(joint, [side * (width * 43 / 100), 13, 8]);
    }
    for p in ART.parts.iter().filter(|p| p.species == name) {
        let joint = owner(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed snail sculpt");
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
    // Eyes have native moving iris, pupil and closing upper lid. Each exact
    // anchor rests on the separate authored round ocular bulb, under the
    // shelter lip at the final stage; never baked as a rigid sticker.
    let (spacing, y, z, r) = [(14, 57, 56, 6), (15, 59, 58, 7), (16, 38, 58, 6)][stage];
    m.eyes(HEAD, [0, y, z], spacing, r);
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use std::collections::BTreeMap;
    #[test]
    fn snugslug_bilateral_spiral_is_actually_visible_dark_ink_not_a_pink_rope() {
        let parts=ART.parts.iter().filter(|p|p.species=="snugslug"&&
            (p.name.contains("shell with carved")||p.name.contains("growth ridge"))).collect::<Vec<_>>();
        assert_eq!(parts.len(),3);
        for side in [-1.,1.] {
            let mut visible_dark=0;
            for i in 0..20 {
                let r=0.15+0.68*i as f32/19.;
                let angle=side*(2.*std::f32::consts::PI*1.25*r-0.35);
                let y=45.+34.*r*angle.cos();
                let z=36.*r*(1.+0.085*(angle+0.6).cos())*angle.sin()-9.;
                let mut depth=f32::NEG_INFINITY;
                let mut ink=0.;
                for p in &parts {
                    for tri in p.indices.chunks_exact(3) {
                        let [i,j,k]=[tri[0] as usize,tri[1] as usize,tri[2] as usize];
                        let a=Vec3::from_array(p.positions[i]);
                        let b=Vec3::from_array(p.positions[j])-a;
                        let c=Vec3::from_array(p.positions[k])-a;
                        let den=b.y*c.z-b.z*c.y;
                        if den.abs()<1e-8 {continue;}
                        let u=((y-a.y)*c.z-(z-a.z)*c.y)/den;
                        let v=(b.y*(z-a.z)-b.z*(y-a.y))/den;
                        if u<0.||v<0.||u+v>1. {continue;}
                        let x=side*(a.x+u*b.x+v*c.x);
                        if x>depth {
                            depth=x;
                            ink=1.-(Vec3::from_array(p.pigments[i])*(1.-u-v)+
                                Vec3::from_array(p.pigments[j])*u+Vec3::from_array(p.pigments[k])*v).element_sum();
                        }
                    }
                }
                if ink>0.45 {visible_dark+=1;}
            }
            assert!(visible_dark>=18,"the actual visible coil must remain dark on both flanks");
        }
    }

    #[test]
    fn cloisterra_two_shelter_recesses_and_sensory_tips_match_approved_native_shape() {
        let parts: Vec<_> = ART.parts.iter().filter(|p|p.species=="cloisterra").collect();
        assert_eq!(parts.len(),24);
        assert_eq!(parts.iter().map(|p|p.positions.len()).sum::<usize>(),16270);
        let shell=parts.iter().find(|p|p.name=="closed living shell with carved bilateral spiral").unwrap();
        assert!(shell.pigments.iter().filter(|w|w[1]>0.7).count()>300);
        assert!(shell.pigments.iter().filter(|w|w[0]>0.5).count()>15);
        for name in ["raised sanctuary sensory stalk","rounded sanctuary sensory tip"] {
            let pair: Vec<_> = parts.iter().filter(|p|p.name==name&&p.joint=="head").collect();
            assert_eq!(pair.len(),2);
            assert!(pair.iter().all(|p|p.positions.iter().any(|p|p[1]>64.)));
        }
        // Actual ray/triangle intersections measure the shelter depth
        // on both sides of the sculpt, rather than claiming a cavity
        // based on dark pigment applied to a closed outer surface.
        let hit = |side: f32, y: f32, z: f32| {
            let mut outer=f32::NEG_INFINITY;
            for p in parts.iter().filter(|p|p.joint=="body") {
                for tri in p.indices.chunks_exact(3) {
                    let a=Vec3::from_array(p.positions[tri[0] as usize]);
                    let b=Vec3::from_array(p.positions[tri[1] as usize])-a;
                    let c=Vec3::from_array(p.positions[tri[2] as usize])-a;
                    let det=b.y*c.z-b.z*c.y;
                    if det.abs()<1e-7 {continue;}
                    let u=((y-a.y)*c.z-(z-a.z)*c.y)/det;
                    let v=(b.y*(z-a.z)-b.z*(y-a.y))/det;
                    if u>=0.&&v>=0.&&u+v<=1. {
                        outer=outer.max(side*(a.x+u*b.x+v*c.x));
                    }
                }
            }
            outer
        };
        for side in [-1.,1.] {
            let recess=hit(side,34.,15.);
            assert!(recess.is_finite()&&recess<40.);
            assert!(hit(side,46.,15.)-recess>25.,"real outer arch above the shell recess");
            assert!(hit(side,26.,15.)-recess>15.,"real lower rim below the shell recess");
        }
    }

    #[test]
    fn original_sanctuary_snail_shell_growth_closed_articulated_and_palette_preserved() {
        for (i, name) in ["snugslug", "mantlsnail", "cloisterra"]
            .into_iter()
            .enumerate()
        {
            let selected = ART
                .parts
                .iter()
                .filter(|p| p.species == name)
                .collect::<Vec<_>>();
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "closed living shell with carved bilateral spiral")
                    .count(),
                1
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "one continuous muscular undulating snail foot")
                    .count(),
                1
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "flexible attached ocular tentacle")
                    .count(),
                if i < 2 { 2 } else { 0 }
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "overhanging enclosing shell aperture lip")
                    .count(),
                if i > 0 { 1 } else { 0 }
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "side sanctuary chamber swept shell lobe")
                    .count(),
                if i == 2 { 2 } else { 0 }
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "short lower sensory tentacle" && p.joint == "jaw")
                    .count(),
                2
            );
            for p in selected.iter() {
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(p.pigments.iter().all(|w| {
                    w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001
                }));
                let mut edges = BTreeMap::new();
                let mut volume = 0.;
                for tri in p.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(p.positions[i as usize]));
                    let norm = (b - a).cross(c - a);
                    assert!(
                        norm.length_squared() > 0.00000001,
                        "{name}: {} degenerate",
                        p.name
                    );
                    volume += a.dot(norm);
                    for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                        *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                    }
                }
                assert!(volume > 0.);
                assert!(edges.values().all(|&n| n == 2));
            }
            let mut m = Model::new(
                [[255; 3], [255, 132, 107], [123, 41, 173], [0; 3]],
                Gaze::for_species(name),
            );
            sculpt(&mut m, i);
            assert!(m.mesh.positions.len() <= 20_000);
            assert_eq!(m.mesh.positions.len(), m.owners.len());
            for j in [HEAD, JAW, LEFT, RIGHT] {
                assert!(m.owners.contains(&j));
            }
            for p in m.parts.iter().take(selected.len()) {
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|&i| i == m.owners[p.vertices.start])
                );
            }
            assert!(m.hinges[JAW].is_some() && !m.eyes.is_empty());
            m.finish();
            assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
