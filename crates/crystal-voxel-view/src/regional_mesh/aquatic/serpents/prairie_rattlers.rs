use crate::regional_mesh::{DARK, INK, Model};
use crate::regional_species::{BODY, HEAD, JAW, RIGHT, RIGHT_TIP};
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
        "../../../../models/northstar_species/prairie-rattlers.json"
    ))
    .expect("verified original prairie rattlesnake sculpts");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "right" => RIGHT,
        "right_tip" => RIGHT_TIP,
        _ => panic!("unknown prairie serpent native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, species: &str) {
    let adult = species == "castanake";
    let r = if adult { 13 } else { 10 };
    m.tail_pivots([19, r, -23], [61, 46, -18]);
    m.jaw([0, 48, 29]);
    for p in ART.parts.iter().filter(|p| p.species == species) {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed prairie serpent native anatomy"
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
    m.eyes(HEAD, [0, 62, 37], if adult { 15 } else { 13 }, 6);
    m.pair(HEAD, INK, [5, 56, 48], [2; 3]);
    for s in [-1, 1] {
        m.brow(
            [s * (13 + if adult { 2 } else { 0 }), 67, 36],
            DARK,
            [9, 3, 6],
            s * if adult { 23 } else { 10 },
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prairie_rattler_original_closed_body_and_tail_native_owners() {
        for (i, species) in ["hushiss", "castanake"].into_iter().enumerate() {
            let p: Vec<_> = ART.parts.iter().filter(|p| p.species == species).collect();
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "continuous sinuous prairie serpent body"
                        && p.joint == "body")
                    .count(),
                1
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "segmented interlocking raised rattle"
                        && p.joint == "right_tip")
                    .count(),
                1
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "mature hinged ivory fang" && p.joint == "head")
                    .count(),
                2 * i
            );
            assert_eq!(
                p.iter()
                    .filter(|p| p.name == "forked sensory tongue tip" && p.joint == "jaw")
                    .count(),
                2 * (1 - i)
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
