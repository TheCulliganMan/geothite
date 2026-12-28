//! Editable original Blender Minnesota haunted-knit family, evaluated closed parts
//! attached to the existing Northstar textile-family skin and four-ink palette.
use super::super::super::{BODY, HEAD, LEFT, LEFT_TIP, Model, RIGHT, RIGHT_TIP};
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
static MITTENS: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/mittens-family.json"
    ))
    .expect("checked original Minnesota haunted-knit family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "left" => LEFT,
        "right" => RIGHT,
        "tip_left" => LEFT_TIP,
        "tip_right" => RIGHT_TIP,
        _ => panic!("invalid native textile skin joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in MITTENS.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed textile anatomy");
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
fn original_haunted_knit_anatomy_keeps_native_mates_cuffs_tabs_and_no_third_face() {
    use crate::regional_mesh::Gaze;
    for (species, count, owners) in [
        ("mitwist", 3, &[HEAD][..]),
        ("mispair", 6, &[LEFT, RIGHT, LEFT_TIP, RIGHT_TIP][..]),
        (
            "shawlter",
            11,
            &[BODY, LEFT, RIGHT, LEFT_TIP, RIGHT_TIP][..],
        ),
    ] {
        let parts: Vec<_> = MITTENS
            .parts
            .iter()
            .filter(|p| p.species == species)
            .collect();
        assert_eq!(parts.len(), count);
        assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16_500);
        for p in &parts {
            assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                p.normals
                    .iter()
                    .all(|&n| (Vec3::from_array(n).length() - 1.).abs() < 0.002)
            );
            assert!(
                p.pigments
                    .iter()
                    .all(|w| w.iter().all(|v| (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001)
            );
            assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
            let mut edges = std::collections::BTreeMap::new();
            for tri in p.indices.chunks_exact(3) {
                for i in 0..3 {
                    let (a, b) = (tri[i], tri[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                }
            }
            assert!(edges.values().all(|&n| n == 2));
        }
        let count_mates = |name: &str| parts.iter().filter(|p| p.name == name).count();
        let mates = if species == "mitwist" { 1 } else { 2 };
        for label in ["mitten", "knit cuff", "thumb"] {
            assert_eq!(count_mates(label), mates);
        }
        if mates == 2 {
            let left = parts
                .iter()
                .find(|p| p.name == "mitten" && p.joint == "left")
                .unwrap();
            let right = parts
                .iter()
                .find(|p| p.name == "mitten" && p.joint == "right")
                .unwrap();
            let dominant = |p: &Part, i: usize| p.pigments.iter().filter(|w| w[i] > 0.6).count();
            assert!(dominant(left, 2) > left.pigments.len() * 9 / 10);
            assert!(dominant(right, 1) > right.pigments.len() * 7 / 10);
            assert!(dominant(right, 2) > 200);
        }
        if species == "shawlter" {
            assert_eq!(count_mates("shawl"), 1);
            assert_eq!(count_mates("smiling fold"), 1);
            assert_eq!(count_mates("gold hanging knit tab"), 3);
            let cloth = parts.iter().find(|p| p.name == "shawl").unwrap();
            assert_eq!(cloth.joint, "body");
            let span = |axis: usize| cloth.positions.iter().map(|p|p[axis]).fold(f32::NEG_INFINITY,f32::max)
                -cloth.positions.iter().map(|p|p[axis]).fold(f32::INFINITY,f32::min);
            assert!(span(2)>38.0, "actual billowing depth, not a near-flat shawl");
            let palm_height=|joint:&str| {
                let p=parts.iter().find(|p|p.name=="mitten"&&p.joint==joint).unwrap();
                p.positions.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max)
                    -p.positions.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min)
            };
            assert!(palm_height("left")>palm_height("right")+10.0);

            assert!(
                cloth
                    .positions
                    .iter()
                    .map(|p| p[0])
                    .fold(f32::NEG_INFINITY, f32::max)
                    > 65.
            );
            assert!(cloth.pigments.iter().filter(|w| w[0] > 0.6).count() > 2000);
            assert!(cloth.pigments.iter().filter(|w| w[1] > 0.6).count() > 100);
            assert!(cloth.pigments.iter().filter(|w| w[2] > 0.6).count() > 25);
        }
        // Only the original independently animated facial surfaces are
        // supplied by native crafts::mittens; the authored shawl owns none.
        assert!(parts.iter().all(|p| !p.name.contains("eye")));
        let mut m = Model::new(
            [[255; 3], [239, 221, 156], [82, 123, 156], [0; 3]],
            Gaze::for_species(species),
        );
        append(&mut m, species);
        assert_eq!(m.parts.len(), parts.len());
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        for owner in owners {
            assert!(m.owners.contains(owner));
        }
        for p in &m.parts {
            assert!(
                m.owners[p.vertices.clone()]
                    .iter()
                    .all(|j| *j == m.owners[p.vertices.start])
            );
        }
    }
}
