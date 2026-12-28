//! Original evaluated Blender snapping turtle surfaces and exact native
//! joint attachment. Normal/shiny coloration remains the runtime art bank.
use crate::regional_mesh::{HEAD as FACE, Model};
use crate::regional_species::{
    BODY, HEAD, JAW, LEFT_BROW, LEFT_FOOT, LEFT_HIND, RIGHT, RIGHT_BROW, RIGHT_FOOT, RIGHT_HIND,
    RIGHT_TIP,
};
use bevy::prelude::{Quat, Vec3};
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
    if adult {
        // Snapping turtles carry a lateral gaze just under the angular
        // hood. Keep the original eye line, origin and every blink owner,
        // but turn each little orbit to face its real exposed cheek.
        for side in [-1, 1] {
            let x = side * spacing;
            let start = m.mesh.positions.len();
            m.eye(FACE, [x, y, z], r);
            let center = Vec3::new(x as f32, y as f32, z as f32);
            let turn = Quat::from_rotation_y(side as f32 * 0.92);
            let cheek = Vec3::new(side as f32 * 1.6, 0., 0.2);
            for (p, n) in m.mesh.positions[start..]
                .iter_mut()
                .zip(&mut m.mesh.normals[start..])
            {
                *p = (center + cheek + turn * (Vec3::from_array(*p) - center)).to_array();
                *n = (turn * Vec3::from_array(*n)).to_array();
            }
        }
    } else {
        m.eyes(FACE, [0, y, z], spacing, r);
    }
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

    #[test]
    fn bankmaw_actual_six_exposed_armour_plates_and_lower_cusps_are_rooted() {
        let parts = ART
            .parts
            .iter()
            .filter(|p| p.species == "bankmaw")
            .collect::<Vec<_>>();
        let shell = parts
            .iter()
            .find(|p| p.name == "full dome carapace incised radial scutes")
            .unwrap();
        let trunk = parts
            .iter()
            .find(|p| p.name == "continuous low armored trunk")
            .unwrap();
        let head = parts
            .iter()
            .find(|p| p.name == "hooked snapping beak and solid cranial hood")
            .unwrap();
        let jaw = parts
            .iter()
            .find(|p| p.name == "independently hinged broad lower beak")
            .unwrap();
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
        for plate in parts
            .iter()
            .filter(|p| p.name == "overlapping sculpted lateral scute")
        {
            let count = contact(plate, shell);
            assert!(
                count > 85 && plate.positions.len() - count > 110,
                "the real flank armour base is inside the shell while its visible face projects outward"
            );
        }
        for crest in parts
            .iter()
            .filter(|p| p.name == "raised hooked dorsal keel")
        {
            assert!(contact(crest, shell) > 160);
        }
        assert!(
            contact(
                parts
                    .iter()
                    .find(|p| p.name == "recurved upper keratin beak")
                    .unwrap(),
                head
            ) > 320
        );
        assert!(contact(jaw, head) > 160);
        for cusp in parts
            .iter()
            .filter(|p| p.name == "short ivory lower mouth cusp")
        {
            assert!(contact(cusp, jaw) > 35);
        }
        for leg in parts
            .iter()
            .filter(|p| p.name == "muscular folded four-foot limb")
        {
            assert!(contact(leg, trunk) > 35);
            let pad = parts
                .iter()
                .find(|p| p.joint == leg.joint && p.name == "broad planted webbed toe pad")
                .unwrap();
            assert!(contact(leg, pad) > 60);
        }
        let points = parts
            .iter()
            .flat_map(|p| p.positions.iter().copied().map(Vec3::from_array));
        let (lo, hi) = crate::species_rig::point_bounds(points);
        assert!(lo.abs_diff_eq(Vec3::new(-67.71094, 1., -101.25537), 0.0001));
        assert!(hi.abs_diff_eq(Vec3::new(67.71094, 93., 119.00001), 0.0001));

        // Native blink/focus remains on its original parent and height.
        // The real outward-facing pupils must not be buried behind the
        // sharpened skull or cheek in the two opposing battle views.
        let mut model = Model::new(
            [[255; 3], [99, 189, 140], [25, 74, 99], [0; 3]],
            Gaze::for_species("bankmaw"),
        );
        sculpt(&mut model, true);
        assert_eq!(model.eyes.len(), 1);
        assert_eq!(model.eyes[0].parent, HEAD);
        assert_eq!(model.eyes[0].height, 53.);
        model.finish();
        let eye_base = crate::regional_species::EYES;
        for side in [-1., 1.] {
            let direction = Vec3::new(side, 0.25, 0.).normalize();
            let mut visible = 0;
            for (i, (&v, &n)) in model
                .mesh
                .positions
                .iter()
                .zip(&model.mesh.normals)
                .enumerate()
            {
                if model.owners[i] < eye_base
                    || v[0] * side <= 0.
                    || Vec3::from_array(n).dot(direction) < 0.3
                {
                    continue;
                }
                let q = Vec3::from_array(v) + direction * 0.00025;
                let blocked = model.mesh.indices.chunks_exact(3).any(|t| {
                    if t.iter().any(|&j| model.owners[j as usize] >= eye_base) {
                        return false;
                    }
                    let [a, b, c] = [t[0], t[1], t[2]]
                        .map(|j| Vec3::from_array(model.mesh.positions[j as usize]));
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
                    visible += 1;
                }
                if visible >= 12 {
                    break;
                }
            }
            assert_eq!(visible, 12, "lateral native gaze must remain visible");
        }
    }
}
