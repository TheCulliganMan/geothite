//! Original evaluated Blender snapping turtle surfaces and exact native
//! joint attachment. Normal/shiny coloration remains the runtime art bank.
use crate::regional_mesh::{HEAD as FACE, Model};
use crate::regional_species::{
    BODY, HEAD, JAW, LEFT_BROW, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_BROW, RIGHT_FOOT, RIGHT_HIND,
    RIGHT_TIP,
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
        "../../../../models/northstar_species/snapper-family.json"
    ))
    .expect("checked native snapper");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "brow_left" => LEFT_BROW,
        "brow_right" => RIGHT_BROW,
        "right" => RIGHT,
        "tip_right" => RIGHT_TIP,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown authored snapper joint"),
    }
}
pub(super) fn sculpt(m: &mut Model, adult: bool) {
    let name = if adult { "bankmaw" } else { "mudnip" };
    let reach = if adult { 74 } else { 53 };
    let shell_x = if adult { 55 } else { 43 };
    let shell_z = if adult { 57 } else { 44 };
    m.jaw([0, 34, reach + 6]);
    m.tail_pivots([0, 29, -shell_z + 7], [29, 35, -shell_z - 24]);
    for (side, fore, hind) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.hinge(fore, [side * (shell_x / 2), 28, 27]);
        m.hinge(hind, [side * (shell_x / 2), 28, -30]);
    }
    for p in ART.parts.iter().filter(|p| p.species == name) {
        let joint = owner(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed snapper sculpt");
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
    // Native separately animated eye line and brows, anatomically anchored at
    // the actual sculpted skull rather than duplicated frozen modeled eyeballs.
    let (spacing, y, z, r) = if adult {
        (18, 53, reach + 19, 7)
    } else {
        (14, 47, reach + 15, 6)
    };
    m.eyes(FACE, [0, y, z], spacing, r);
    m.hinge(LEFT_BROW, [-spacing, y + 7, z - 1]);
    m.hinge(RIGHT_BROW, [spacing, y + 7, z - 1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use std::collections::BTreeMap;
    #[test]
    fn native_snapper_exact_closed_geometry_jaw_feet_tail_and_palette() {
        for (name, adult) in [("mudnip", false), ("bankmaw", true)] {
            let selected = ART
                .parts
                .iter()
                .filter(|p| p.species == name)
                .collect::<Vec<_>>();
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "full dome carapace incised radial scutes")
                    .count(),
                1
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "raised hooked dorsal keel")
                    .count(),
                3
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "individual ivory curved claw")
                    .count(),
                12
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "tail dorsal sawtooth")
                    .count(),
                if adult { 4 } else { 0 }
            );
            assert_eq!(
                selected
                    .iter()
                    .filter(|p| p.name == "short ivory lower mouth cusp" && p.joint == "jaw")
                    .count(),
                if adult { 4 } else { 0 }
            );
            for p in &selected {
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(p.pigments.iter().all(|w| {
                    w.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001
                }));
                let mut edges = BTreeMap::new();
                for tri in p.indices.chunks_exact(3) {
                    let [a, b, c] =
                        [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(p.positions[i as usize]));
                    assert!(
                        (b - a).cross(c - a).length_squared() > 0.00000001,
                        "{name}: {} degenerate",
                        p.name
                    );
                    for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                        *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
                    }
                }
                assert!(edges.values().all(|&n| n == 2));
            }
            let mut m = Model::new(
                [[255; 3], [214, 189, 99], [33, 91, 99], [0; 3]],
                Gaze::for_species(name),
            );
            sculpt(&mut m, adult);
            assert_eq!(m.owners.len(), m.mesh.positions.len());
            for joint in [
                HEAD, JAW, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND, RIGHT, RIGHT_TIP,
            ] {
                assert!(m.owners.contains(&joint), "{name}: missing owner {joint}");
            }
            assert!(m.hinges[JAW].is_some() && m.tail.is_some() && !m.eyes.is_empty());
            for p in m.parts.iter().take(selected.len()) {
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|&i| i == m.owners[p.vertices.start])
                );
            }
            m.finish();
            assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
