//! Original native Electric/Dragon river family. Existing articulated paddle,
//! crest, tail, jaw, eyes and physical scale remain live in native gameplay.
use super::super::{BODY, CREST, HEAD, LEFT, LEFT_FOOT, Model, RIGHT, RIGHT_CREST, RIGHT_FOOT};
use crate::regional_species::BRUSH;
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
        "../../../models/northstar_species/riff-family.json"
    ))
    .expect("native authored river dragon family");
    assert_eq!(family.schema, 1);
    family
});
pub(super) fn append(m: &mut Model, species: &str) {
    for p in FAMILY.parts.iter().filter(|p| p.species == species) {
        let joint = match p.joint.as_str() {
            "body" => BODY,
            "head" => HEAD,
            "crest" => CREST,
            "crest_right" => RIGHT_CREST,
            "left" => LEFT,
            "right" => RIGHT,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            "brush" => BRUSH,
            _ => panic!("unknown electric river dragon skin attachment"),
        };
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed original dragon surface"
        );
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional_mesh::Gaze;
    use crate::regional_species::{EYE_TRACKS, EYES, Gait, gait};
    #[test]
    fn river_dragon_distinct_native_crouch_prongs_paddles_coil_and_canonical_joints() {
        for (species, stage) in [("riffbit", 1), ("dynarill", 2), ("cascavolt", 3)] {
            let parts: Vec<_> = FAMILY
                .parts
                .iter()
                .filter(|p| p.species == species)
                .collect();
            assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 16500);
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name == "continuous live curled tail" && p.joint == "brush")
                    .count(),
                1
            );
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("curled tail gold scute"))
                    .count(),
                stage + 1
            );
            let paddles: Vec<_> = parts
                .iter()
                .filter(|p| p.name.starts_with("broad grounded paddle hand"))
                .collect();
            if stage == 2 {
                assert_eq!(
                    parts
                        .iter()
                        .filter(|p| p.name.starts_with("three-pronged webbed hand"))
                        .count(),
                    6
                );
                assert!(paddles.is_empty());
            } else {
                assert_eq!(paddles.len(), 2);
                assert!(
                    paddles
                        .iter()
                        .all(|p| p.positions.iter().all(|v| v[1] > 7.))
                );
            }
            assert_eq!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("webbed toe"))
                    .count(),
                6
            );
            assert!(
                parts
                    .iter()
                    .filter(|p| p.name.starts_with("webbed toe"))
                    .all(|p| p.positions.iter().any(|v| v[1].abs() < 0.0001))
            );
            for p in parts {
                assert!(p.positions.iter().flatten().all(|x| x.is_finite()));
                assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
                assert!(
                    p.pigments
                        .iter()
                        .all(|c| c.iter().all(|x| (0.0..=1.0).contains(x))
                            && c.iter().sum::<f32>() <= 1.0001)
                );
            }
            let mut m = Model::new(
                [[255; 3], [255, 206, 82], [49, 90, 165], [0; 3]],
                Gaze::for_species(species),
            );
            assert!(super::super::sculpt(&mut m, species));
            for j in [LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT, BRUSH] {
                assert!(m.owners.contains(&j));
            }
            assert_eq!(m.hinges[BRUSH], Some(Vec3::new(0., 33., -19.)));
            assert!(!m.eyes.is_empty());
            assert!(
                m.owners
                    .iter()
                    .all(|&j| j < EYES + EYE_TRACKS * m.eyes.len())
            );
            assert!(gait(species) == Some(Gait::Step));
            m.finish();
            let ymin = m
                .mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            let ymax = m
                .mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(ymin.abs() < 0.0001 && (ymax - 1.).abs() < 0.0001);
        }
    }

    #[test]
    fn cascavolt_adult_gold_armour_swept_crown_and_paddles_have_live_roots() {
        let parts = FAMILY
            .parts
            .iter()
            .filter(|p| p.species == "cascavolt")
            .collect::<Vec<_>>();
        let trunk = parts
            .iter()
            .find(|p| p.name == "continuous upright dragon torso")
            .unwrap();
        let head = parts
            .iter()
            .find(|p| p.name == "crested river dragon muzzle")
            .unwrap();
        let tail = parts
            .iter()
            .find(|p| p.name == "continuous live curled tail")
            .unwrap();
        let inside = |part: &Part, v: [f32; 3]| {
            let q = Vec3::from_array(v);
            let d = Vec3::new(0.214, 0.955, 0.24).normalize();
            let mut count = 0;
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
                    count += 1
                }
            }
            count % 2 == 1
        };
        let contact = |a: &Part, b: &Part| a.positions.iter().filter(|&&v| inside(b, v)).count();
        assert!(contact(head, trunk) > 40 && contact(tail, trunk) > 185);
        assert!(
            trunk.pigments.iter().filter(|w| w[1] > 0.8).count() > 230,
            "native gold chest and neck planes"
        );
        assert!(head.pigments.iter().filter(|w| w[1] > 0.8).count() > 95);
        assert!(head.pigments.iter().filter(|w| w[2] > 0.8).count() > 550);
        for p in parts.iter().filter(|p| {
            p.name.starts_with("swept gold crest prong")
                || p.name.starts_with("outer crown ridge")
                || p.name == "central swept lightning crown"
        }) {
            assert!(contact(p, head) > 90);
            assert!(p.pigments.iter().filter(|w| w[1] > 0.8).count() > 170);
        }
        for arm in parts
            .iter()
            .filter(|p| p.name.starts_with("strong river-runner upper arm"))
        {
            assert!(contact(arm, trunk) > 80);
            let paddle = parts
                .iter()
                .find(|p| p.joint == arm.joint && p.name.starts_with("broad grounded paddle hand"))
                .unwrap();
            assert!(contact(paddle, arm) > 65);
            assert!(paddle.positions.iter().all(|v| v[1] > 7.));
        }
        for p in parts.iter().filter(|p| {
            p.name.starts_with("curled tail gold scute") || p.name == "terminal curled tail blade"
        }) {
            assert!(contact(p, tail) > 100);
        }
        let (lo, hi) = crate::species_rig::point_bounds(
            parts
                .iter()
                .flat_map(|p| p.positions.iter().copied().map(Vec3::from_array)),
        );
        assert!(lo.abs_diff_eq(Vec3::new(-62.79845, 0., -47.13697), 0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(96.61693, 149., 60.2393), 0.0001));

        // Existing eye parent/line remains live and both opposing
        // camera directions see the actual iris geometry.
        let mut m = Model::new(
            [[255; 3], [214, 198, 99], [25, 74, 165], [0; 3]],
            Gaze::for_species("cascavolt"),
        );
        assert!(super::super::sculpt(&mut m, "cascavolt"));
        assert_eq!(m.eyes.len(), 1);
        assert_eq!(m.eyes[0].parent, HEAD);
        assert_eq!(m.eyes[0].height, 98.);
        m.finish();
        for side in [-1., 1.] {
            let direction = Vec3::new(side, 0.25, 0.).normalize();
            let mut visible = 0;
            for (i, (&v, &n)) in m.mesh.positions.iter().zip(&m.mesh.normals).enumerate() {
                if m.owners[i] < EYES
                    || (v[0] - m.neck.x) * side <= 0.
                    || Vec3::from_array(n).dot(direction) < 0.3
                {
                    continue;
                }
                let q = Vec3::from_array(v) + direction * 0.00025;
                let blocked = m.mesh.indices.chunks_exact(3).any(|t| {
                    if t.iter().any(|&j| m.owners[j as usize] >= EYES) {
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
            assert_eq!(visible, 12, "adult river dragon gaze visible from side");
        }
    }
}
