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
    let first_eye = m.mesh.positions.len();
    m.eyes(HEAD, [0, y, 7], 11, 6);
    if n == 3 {
        // Recallisk's angular paper mask has short stern ink eyes,
        // rather than bead-like spheres. Preserve the original live
        // eye parent, blink line and joint owners.
        for (p, normal) in m.mesh.positions[first_eye..]
            .iter_mut()
            .zip(&mut m.mesh.normals[first_eye..])
        {
            let side = p[0].signum();
            let center = side * 11.;
            let dx = p[0] - center;
            p[0] = center + 1.14 * dx;
            p[1] = y as f32 + 0.76 * (p[1] - y as f32) + side * 0.22 * dx;
            p[2] = 8.5 + 0.78 * (p[2] - 7.);
            normal[0] = (normal[0] - side * 0.22 * normal[1] / 0.76) / 1.14;
            normal[1] /= 0.76;
            normal[2] /= 0.78;
            *normal = Vec3::from_array(*normal).normalize().to_array();
        }
    }
    let first_mouth = m.mesh.positions.len();
    super::super::smile(m, [y - 8, 8], 5. + n as f32, 2.2 - n as f32);
    if n == 3 {
        for (p, normal) in m.mesh.positions[first_mouth..]
            .iter_mut()
            .zip(&mut m.mesh.normals[first_mouth..])
        {
            p[1] = (y - 8) as f32 + 0.68 * (p[1] - (y - 8) as f32);
            normal[1] /= 0.68;
            *normal = Vec3::from_array(*normal).normalize().to_array();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recallisk_seven_primary_notes_show_ivory_on_both_faces_and_green_folds() {
        let p: Vec<_> = ART
            .parts
            .iter()
            .filter(|p| p.species == "recallisk")
            .collect();
        let primary: Vec<_> = p
            .iter()
            .filter(|p| {
                matches!(
                    p.name.as_str(),
                    "single folded rectangular front note face"
                        | "raised overlapping upper guardian note"
                        | "outer bent reminder hand page"
                        | "broad folded base note"
                )
            })
            .collect();
        assert_eq!(primary.len(), 7);
        assert_eq!(p.len(), 15);
        assert_eq!(p.iter().map(|p| p.positions.len()).sum::<usize>(), 9690);
        for joint in [
            "body",
            "head",
            "crest",
            "left",
            "right",
            "left_tip",
            "right_tip",
            "foot_left",
            "foot_right",
        ] {
            assert!(
                p.iter().any(|p| p.joint == joint),
                "original animated paper owner {joint}"
            );
        }
        for page in primary {
            let pale = page.pigments.iter().filter(|w| w[1] > 0.72).count();
            assert!(
                pale > page.pigments.len() / 2,
                "{} must read as pale cream paper",
                page.name
            );
            assert!(
                page.pigments.iter().any(|w| w[2] > 0.55),
                "{} must retain green fold shade",
                page.name
            );
            // Native closed sheet rings have faces on both halves of
            // every cross-section. Never tint the rear a solid green.
            let sides = 28;
            for face in [0, 1] {
                let n = (1..24)
                    .flat_map(|r| {
                        (0..sides)
                            .filter(move |a| {
                                if face == 0 {
                                    *a > 0 && *a < 14
                                } else {
                                    *a > 14
                                }
                            })
                            .map(move |a| 1 + (r - 1) * sides + a)
                    })
                    .filter(|&i| page.pigments[i][1] > 0.72)
                    .count();
                assert!(n > 120, "{} pale outer paper face on both views", page.name);
            }
        }
    }

    #[test]
    fn jotlet_shows_a_pale_paper_reverse_and_real_curled_lower_corners() {
        let pages: Vec<_> = ART.parts.iter().filter(|p| p.species == "jotlet").collect();
        assert_eq!(pages.len(), 9);
        let face = pages
            .iter()
            .find(|p| p.name == "single folded rectangular front note face")
            .unwrap();
        let backing = pages
            .iter()
            .find(|p| p.name == "underfolded dark backing support")
            .unwrap();
        for page in [face, backing] {
            let pale_reverse = (1..24)
                .flat_map(|r| (15..28).map(move |a| 1 + (r - 1) * 28 + a))
                .filter(|&i| page.pigments[i][1] > 0.72)
                .count();
            assert!(
                pale_reverse > 200,
                "{} reverse is yellow note paper",
                page.name
            );
            assert!(
                page.pigments.iter().filter(|w| w[2] > 0.55).count() > 60,
                "{} retains a real dark folded seam",
                page.name
            );
        }
        let width = |p: &Part| {
            p.positions
                .iter()
                .map(|v| v[0])
                .fold(f32::NEG_INFINITY, f32::max)
                - p.positions
                    .iter()
                    .map(|v| v[0])
                    .fold(f32::INFINITY, f32::min)
        };
        assert!(
            width(backing) < width(face) * 0.48,
            "folded diagonal strip rather than a second board"
        );
        let sample = |row: usize, side: usize| face.positions[1 + (row - 1) * 28 + side][2];
        assert!(sample(4, 2) - sample(4, 7) > 2.0);
        assert!(sample(4, 12) - sample(4, 7) > 2.0);
        assert!(sample(4, 16) - sample(4, 21) > 2.0);
        assert!(sample(4, 26) - sample(4, 21) > 2.0);
    }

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

    #[test]
    fn recallisk_real_curled_hand_pages_and_guardian_spine_are_attached() {
        let p: Vec<_> = ART
            .parts
            .iter()
            .filter(|p| p.species == "recallisk")
            .collect();
        let inside = |part: &Part, v: [f32; 3]| {
            let q = Vec3::from_array(v);
            let d = Vec3::new(0.214, 0.955, 0.24).normalize();
            let mut hits = 0;
            for t in part.indices.chunks_exact(3) {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| Vec3::from_array(part.positions[i as usize]));
                let u = b - a;
                let v = c - a;
                let h = d.cross(v);
                let det = u.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let s = q - a;
                let x = s.dot(h) / det;
                let y = d.dot(s.cross(u)) / det;
                let t = v.dot(s.cross(u)) / det;
                if x > 0. && y > 0. && x + y < 1. && t > 1e-5 {
                    hits += 1
                }
            }
            hits % 2 == 1
        };
        let contact = |a: &Part, b: &Part| a.positions.iter().filter(|&&v| inside(b, v)).count();
        let core = p
            .iter()
            .find(|p| p.name == "underfolded dark backing support")
            .unwrap();
        let face = p
            .iter()
            .find(|p| p.name == "single folded rectangular front note face")
            .unwrap();
        assert!(contact(core, face) > 60 && contact(face, core) > 35);
        for page in p
            .iter()
            .filter(|p| p.name == "raised overlapping upper guardian note")
        {
            assert!(contact(page, core) > 90);
        }
        for (side, tip, foot) in [
            ("left", "left_tip", "foot_left"),
            ("right", "right_tip", "foot_right"),
        ] {
            let page = p
                .iter()
                .find(|p| p.joint == side && p.name == "outer bent reminder hand page")
                .unwrap();
            let root = p
                .iter()
                .find(|p| p.joint == side && p.name == "articulated accordion paper upper arm")
                .unwrap();
            let finger = p
                .iter()
                .find(|p| p.joint == tip && p.name == "movable curled lower hand tip")
                .unwrap();
            assert!(contact(root, page) > 100 && contact(root, core) > 160);
            assert!(
                contact(finger, page) > 100,
                "previously disconnected animated paper tip now overlaps the actual parent page"
            );
            let base = p
                .iter()
                .find(|p| p.joint == foot && p.name == "broad folded base note")
                .unwrap();
            let toe = p
                .iter()
                .find(|p| p.joint == foot && p.name == "flat upturned paper toe")
                .unwrap();
            assert!(contact(base, core) > 110 && contact(toe, base) > 10);
        }
        let (lo, hi) = crate::species_rig::point_bounds(
            p.iter()
                .flat_map(|p| p.positions.iter().copied().map(Vec3::from_array)),
        );
        assert!(lo.abs_diff_eq(Vec3::new(-59.20905, -2.85017, -21.55675), 0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(59.20905, 91.38114, 24.64448), 0.0001));

        // The exposed rear fold remains ivory paper, not a solid dark
        // rectangular backing. Both active ink eyes must remain visible
        // in the natural oblique opposing camera, not float off the mask.
        let rear_pale = (1..24)
            .flat_map(|r| (15..28).map(move |a| 1 + (r - 1) * 28 + a))
            .filter(|&i| core.pigments[i][1] > 0.55)
            .count();
        assert!(rear_pale > 170);
        let mut m = Model::new(
            [[255; 3], [239, 222, 181], [66, 148, 123], [0; 3]],
            crate::regional_mesh::Gaze::for_species("recallisk"),
        );
        sculpt(&mut m, "recallisk");
        assert_eq!(m.eyes.len(), 1);
        assert_eq!(m.eyes[0].parent, HEAD);
        assert_eq!(m.eyes[0].height, 53.);
        m.finish();
        let eye_base = crate::regional_species::EYES;
        for side in [-1., 1.] {
            let direction = Vec3::new(side * 0.866, 0.25, 0.5).normalize();
            let mut visible = 0;
            for (i, (&v, &n)) in m.mesh.positions.iter().zip(&m.mesh.normals).enumerate() {
                if m.owners[i] < eye_base
                    || v[0] * side <= 0.
                    || Vec3::from_array(n).dot(direction) < 0.3
                {
                    continue;
                }
                let q = Vec3::from_array(v) + direction * 0.00025;
                let blocked = m.mesh.indices.chunks_exact(3).any(|t| {
                    if t.iter().any(|&j| m.owners[j as usize] >= eye_base) {
                        return false;
                    }
                    let [a, b, c] =
                        [t[0], t[1], t[2]].map(|j| Vec3::from_array(m.mesh.positions[j as usize]));
                    let u = b - a;
                    let v = c - a;
                    let h = direction.cross(v);
                    let det = u.dot(h);
                    if det.abs() < 1e-8 {
                        return false;
                    }
                    let s = q - a;
                    let x = s.dot(h) / det;
                    let y = direction.dot(s.cross(u)) / det;
                    let t = v.dot(s.cross(u)) / det;
                    x >= 0. && y >= 0. && x + y <= 1. && t > 1e-5
                });
                if !blocked {
                    visible += 1
                }
                if visible >= 12 {
                    break;
                }
            }
            assert_eq!(visible, 12, "ink gaze must appear from both oblique views");
        }
    }
}
