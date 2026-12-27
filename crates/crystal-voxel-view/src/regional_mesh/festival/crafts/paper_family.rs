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
        "../../../../models/northstar_species/paper-family.json"
    ))
    .expect("verified original folded note sculpts");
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
        _ => panic!("unknown folded paper native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, species: &str) {
    let n = match species {
        "jotlet" => 1,
        "memofold" => 2,
        _ => 3,
    };
    let y = [39, 44, 53][(n - 1) as usize];
    m.hinge(CREST, [13, y + 14, 4]);
    for (s, arm, tip) in [(-1, LEFT, LEFT_TIP), (1, RIGHT, RIGHT_TIP)] {
        m.hinge(arm, [s * 13, y - 10, 1]);
        if n > 1 {
            m.hinge(tip, [s * 37, y - 11, -3]);
        }
    }
    for p in ART.parts.iter().filter(|p| p.species == species) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed paper native anatomy");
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
    m.eyes(HEAD, [0, y, 7], 11, 6);
    super::super::smile(m, [y - 8, 8], 5. + n as f32, 2.2 - n as f32);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_paper_family_closed_rectangular_faces_and_distinct_layered_guardian() {
        for (i, species) in ["jotlet", "memofold", "recallisk"].into_iter().enumerate() {
            let p: Vec<_> = ART.parts.iter().filter(|p| p.species == species).collect();
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "single folded rectangular front note face"
                        && p.joint == "head")
                    .count(),
                1
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "flat upturned paper toe")
                    .count(),
                2
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "raised overlapping upper guardian note")
                    .count(),
                if i == 2 { 2 } else { 0 }
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "movable curled lower hand tip")
                    .count(),
                if i > 0 { 2 } else { 0 }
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
