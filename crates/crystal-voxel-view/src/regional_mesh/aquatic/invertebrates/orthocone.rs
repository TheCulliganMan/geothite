//! Original straight fossil cephalopods, evaluated Blender geometry.
//! The chamber shell, mantle, grasping fins, four feet and lower jaw use
//! exact existing regional shape, native joint and palette machinery.
use crate::regional_mesh::{DARK, Model};
use crate::regional_species::{
    BODY, HEAD, JAW, LEFT, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_FOOT, RIGHT_HIND,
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
        "../../../../models/northstar_species/orthocone-family.json"
    ))
    .expect("checked original native orthocone family");
    assert_eq!(a.schema, 1);
    a
});
fn owner(j: &str) -> usize {
    match j {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "left" => LEFT,
        "right" => RIGHT,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown orthocone native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, adult: bool) {
    let name = if adult { "obelurk" } else { "siphlet" };
    m.jaw([0, 28, 26]);
    for (side, arm, fore, hind) in [
        (-1, LEFT, LEFT_FOOT, LEFT_HIND),
        (1, RIGHT, RIGHT_FOOT, RIGHT_HIND),
    ] {
        m.hinge(arm, [side * 15, 27, 2]);
        m.hinge(fore, [side * 11, 30, 10]);
        m.hinge(hind, [side * 11, 30, -12]);
    }
    for p in ART.parts.iter().filter(|p| p.species == name) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed orthocone mesh");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let start = m.mesh.indices.len();
        let first = m.mesh.positions.len();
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
    let s = if adult { 13 } else { 11 };
    let r = if adult { 7 } else { 6 };
    m.eyes(HEAD, [0, 40, 31], s, r);
    if adult {
        for side in [-1, 1] {
            m.brow([side * s, 47, 30], DARK, [10, 3, 6], side * 18);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use std::collections::BTreeMap;
    #[test]
    fn original_orthocone_chamber_shell_and_mantle_native_owners_closed_finite() {
        for (name, adult) in [("siphlet", false), ("obelurk", true)] {
            let p = ART
                .parts
                .iter()
                .filter(|p| p.species == name)
                .collect::<Vec<_>>();
            assert_eq!(
                p.iter()
                    .filter(
                        |p| p.name == "continuous articulated chambered orthocone shell"
                            && p.joint == "head"
                    )
                    .count(),
                1
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "broad grasping cephalopod fin"
                        && matches!(p.joint.as_str(), "left" | "right"))
                    .count(),
                2
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "curved weight-bearing muscular tendril")
                    .count(),
                4
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "small shaped suction pad on forward tendril")
                    .count(),
                6
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "single solid rear ink mantle veil")
                    .count(),
                if adult { 1 } else { 0 }
            );
            for p in &p {
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(p.pigments.iter().all(|w| {
                    w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001
                }));
                let mut edges = BTreeMap::new();
                let mut volume = 0.;
                for t in p.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|i| Vec3::from_array(p.positions[i as usize]));
                    let norm = (b - a).cross(c - a);
                    assert!(norm.length_squared() > 0.00000001, "{} degenerate", p.name);
                    volume += a.dot(norm);
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                    }
                }
                assert!(volume > 0. && edges.values().all(|&n| n == 2));
            }
            let mut m = Model::new(
                [[255; 3], [206, 181, 140], [74, 91, 132], [0; 3]],
                Gaze::for_species(name),
            );
            sculpt(&mut m, adult);
            assert!(m.mesh.positions.len() <= 20_000);
            assert_eq!(m.mesh.positions.len(), m.owners.len());
            for j in [
                BODY, HEAD, JAW, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
            ] {
                assert!(m.owners.contains(&j));
            }
            for part in m.parts.iter().take(p.len()) {
                assert!(
                    m.owners[part.vertices.clone()]
                        .iter()
                        .all(|&j| j == m.owners[part.vertices.start])
                );
            }
            assert!(m.hinges[JAW].is_some() && !m.eyes.is_empty());
            m.finish();
            assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
