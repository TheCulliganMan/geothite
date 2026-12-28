//! Original editable Rekink and Revertail tapered striped skink anatomy.
use super::super::super::{BODY, HEAD, Model, RIGHT, RIGHT_TIP};
use crate::regional_species::{LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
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
static SKINKS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/rekink-family.json"
    ))
    .expect("checked original skink family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "tip_right" => RIGHT_TIP,
        "right" => RIGHT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("invalid native skink skin joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in SKINKS.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed skink anatomy");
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
        m.owners.extend(std::iter::repeat_n(owner, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{owner}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}
#[cfg(test)]
#[test]
fn native_skink_family_preserves_tapered_real_tail_and_regenerated_decoy() {
    use crate::regional_mesh::Gaze;
    for (name, adult, total) in [("rekink", false, 20), ("revertail", true, 23)] {
        let parts: Vec<_> = SKINKS.parts.iter().filter(|p| p.species == name).collect();
        assert_eq!(parts.len(), total);
        assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "long arched tapering native tail" && p.joint == "right")
                .count(),
            1
        );
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "folded false-eye tail lobe" && p.joint == "tip_right")
                .count(),
            if adult { 2 } else { 0 }
        );
        assert_eq!(
            parts
                .iter()
                .filter(|p| p.name == "separate splayed skink toe")
                .count(),
            12
        );
        let mut m = Model::new([[0; 3]; 4], Gaze::for_species(name));
        super::skink(&mut m, adult);
        assert_eq!(
            m.tail.unwrap().map(|p| p.to_array()),
            [[0., 32., -31.], [57., 71., -30.]]
        );
        assert!(m.owners.contains(&RIGHT_TIP));
        assert!(m.owners.contains(&RIGHT_HIND));
        assert_eq!(m.eyes.len(), if adult { 2 } else { 1 });
        if adult {
            let tail=parts.iter().find(|p|p.name=="long arched tapering native tail").unwrap();
            let rings=tail.pigments[1..tail.pigments.len()-1].chunks_exact(40)
                .map(|row|row.iter().filter(|w|w[0]+w[1]>0.65).count()).collect::<Vec<_>>();
            assert!(rings.iter().skip(10).filter(|&&n|n==40).count()>=12,
                "wide pale regeneration collars must wrap around the actual tail");
            assert!(rings.iter().skip(10).filter(|&&n|n==0).count()>=12);
            for (i,leaf) in parts.iter().filter(|p|p.name=="folded false-eye tail lobe").enumerate() {
                assert!(leaf.pigments.iter().filter(|w|w.iter().sum::<f32>()<0.45).count()>=100);
                assert!(leaf.pigments.iter().filter(|w|w[0]>0.60).count()<=12);
                // Preserve native front false-eye surface at x44/66, y88.
                // Ray tracing the source mesh prevents a floating eye.
                let x=if i==0 {44.0} else {66.0};
                let depth=leaf.indices.chunks_exact(3).filter_map(|tri| {
                    let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|leaf.positions[i as usize]);
                    let det=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]);
                    if det.abs()<1e-8{return None;}
                    let u=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(88.0-c[1]))/det;
                    let v=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(88.0-c[1]))/det;
                    (u>=0.0&&v>=0.0&&u+v<=1.0).then_some(u*a[2]+v*b[2]+(1.0-u-v)*c[2])
                }).fold(f32::NEG_INFINITY,f32::max);
                assert!((-14.0..-11.0).contains(&depth));
            }
        }

    }
}
