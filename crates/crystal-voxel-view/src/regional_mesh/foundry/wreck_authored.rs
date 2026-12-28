//! Original native wreck living drowned hull anatomy. Existing reactive eye,
//! limb and sail animation uses the same native skin.
use super::super::{BODY,HEAD,LEFT,LEFT_TIP,LEFT_FOOT,Model,RIGHT,RIGHT_FOOT,RIGHT_TIP,CREST,RIGHT_CREST};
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
        "../../../models/northstar_species/wreck-family.json"
    ))
    .expect("native authored wreck family");
    assert_eq!(family.schema, 1);
    family
});
fn append(m: &mut Model, species: &str) {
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
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            _ => panic!("unknown original wreck skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        let link = p.name.starts_with("cast open chain link") || p.name.starts_with("cast shoulder chain eyelet");
        // These specifically authored metal loops are genus-one closed
        // toroidal meshes; every other closed solid remains genus zero.
        assert_eq!(p.indices.len(), if link { 6 * n } else { 6 * (n - 2) },
            "closed authored wreck surface topology {}", p.name);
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



pub(super) fn sculpt(m:&mut Model) {
    append(m,"wreckquiem");
    // The exact approved F043 design has ONE small cyclops eye, never a
    // large two-eye visor. Preserve native gaze/eyelid animation track.
    let first = m.mesh.colors.len();
    m.eye(HEAD,[0,64,29],4);
    for ink in &mut m.mesh.colors[first..] {
        let light = ink[1] * 0.90;
        ink[0] += light;
        ink[1] -= light;
        ink[2] *= 0.35;
    }
    m.hinge(CREST,[0,64,-5]);
    m.brow([0,70,27],super::DARK,[7,2,3],0);
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use crate::regional_species::{EYE_TRACKS,EYES,Gait,gait};
    #[test]
    fn wreckquiem_real_bell_aperture_clapper_and_open_interlocked_chain() {
        let parts=&FAMILY.parts;
        assert_eq!(parts.len(),45);
        let chamber=parts.iter().find(|p|p.name=="open concave bell chamber and silver rolled lip").unwrap();
        assert_eq!(chamber.joint,"body");
        // Center of the actual recessed cup lies >18 units behind the
        // opening. Both end caps are recessed and the full mouth is open.
        assert!(chamber.positions.iter().any(|v|v[2] >= 33.9 && v[1] < 25.));
        assert!(chamber.positions[0][2] < 16.);
        assert!(chamber.positions.last().unwrap()[2] < 16.);
        let clapper=parts.iter().find(|p|p.name=="separate solid bell clapper").unwrap();
        assert!(clapper.positions.iter().all(|v|v[2] < 32. && v[1] > 30.));
        let links=parts.iter().filter(|p|p.name.starts_with("cast open chain link") ||
            p.name.starts_with("cast shoulder chain eyelet")).collect::<Vec<_>>();
        assert_eq!(links.len(),18);
        for link in links {
            assert_eq!(link.indices.len(),6*link.positions.len(),"true open genus-one chain");
            let mut edges=std::collections::BTreeMap::new();
            for tri in link.indices.chunks_exact(3) {
                for e in 0..3 {
                    let a=tri[e];let b=tri[(e+1)%3];
                    *edges.entry((a.min(b),a.max(b))).or_insert(0)+=1;
                }
            }
            assert!(edges.values().all(|&n|n==2));
            assert_eq!(link.positions.len()+link.indices.len()/3,edges.len(),"closed genus-one ring");
        }
    }
    #[test]
    fn wreckquiem_native_torn_mast_ghost_wisps_curved_anchor_hover_skin() {
        let parts=&FAMILY.parts;
        assert!(parts.iter().map(|p|p.positions.len()).sum::<usize>()<=16500);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("forged curved fluke")).count(),4);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("tapered water spirit wisp")).count(),3);
        assert_eq!(parts.iter().filter(|p|p.name.starts_with("splintered mast")).count(),4);
        let mut m=Model::new([[255;3],[165,204,210],[99,65,49],[0;3]],Gaze::for_species("wreckquiem"));
        assert!(super::super::sculpt(&mut m,"wreckquiem"));
        for j in [LEFT,RIGHT,LEFT_TIP,RIGHT_TIP,CREST] {assert!(m.owners.contains(&j));}
        assert!(!m.owners.contains(&LEFT_FOOT)&&!m.owners.contains(&RIGHT_FOOT));
        assert_eq!(m.eyes.len(),1);
        assert!(m.owners.iter().all(|&j|j<EYES+EYE_TRACKS*m.eyes.len()));
        assert!(gait("wreckquiem")==Some(Gait::Hover));
        m.finish();
        assert!(m.mesh.positions.len()<20000);
    }
}
