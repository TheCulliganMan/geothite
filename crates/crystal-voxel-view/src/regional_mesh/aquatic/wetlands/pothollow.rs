use crate::regional_mesh::{DARK, Model};
use crate::regional_species::{BODY, HEAD, JAW, LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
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
        "../../../../models/northstar_species/pothollow.json"
    ))
    .expect("verified original Pothollow living pool");
    assert_eq!(a.schema, 1);
    a
});
fn owner(joint: &str) -> usize {
    match joint {
        "body" => BODY,
        "head" => HEAD,
        "jaw" => JAW,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("unknown Pothollow native joint"),
    }
}
pub(super) fn sculpt(m: &mut Model) {
    m.jaw([0, 34, 51]);
    for (s, foot, hind) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.hinge(foot, [s * 24, 38, 19]);
        m.hinge(hind, [s * 24, 38, -35]);
    }
    for p in ART.parts.iter().filter(|p| p.species == "pothollow") {
        let n = p.positions.len();
        let joint = owner(&p.joint);
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(
            p.indices.len(),
            6 * (n - 2),
            "closed Pothollow native anatomy"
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
    // Smaller, angular eye apertures inside the independent mineral prongs.
    // The actual eye track, parent and blink line stay at their old anchor.
    let first_eye = m.mesh.positions.len();
    m.eyes(HEAD, [0, 76, 53], 20, 7);
    for (p, n) in m.mesh.positions[first_eye..]
        .iter_mut()
        .zip(&mut m.mesh.normals[first_eye..])
    {
        p[1] = 76. + (p[1] - 76.) * 0.82;
        n[1] /= 0.82;
        *n = Vec3::from_array(*n).normalize().to_array();
    }
    m.pair(HEAD, DARK, [7, 46, 67], [3, 2, 3]);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pothollow_real_concave_shell_and_water_volume_preserve_native_owners() {
        let p = &ART.parts;
        assert_eq!(
            p.iter()
                .filter(|p| p.name.contains("continuous deep concave pothole shell")
                    && p.joint == "body")
                .count(),
            1
        );
        let shell = p
            .iter()
            .find(|p| p.name.contains("continuous deep concave pothole shell"))
            .unwrap();
        let water = p
            .iter()
            .find(|p| p.name.contains("reflecting water volume"))
            .unwrap();
        let rim = shell
            .positions
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let top = water
            .positions
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            rim - top > 8.,
            "water must be recessed below raised actual rim"
        );
        assert!(
            shell
                .positions
                .iter()
                .any(|p| p[0].abs() < 1. && (p[2] + 8.).abs() < 1. && p[1] > 30. && p[1] < 40.)
        );
        assert_eq!(
            p.iter()
                .filter(|p| p.name == "sculpted layered lake-bank gill fold")
                .count(),
            6
        );
        assert_eq!(p.iter().filter(|p| p.name == "webbed toe lobe").count(), 12);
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

    #[test]
    fn pothollow_angular_mineral_bank_has_connected_skull_gills_and_planted_legs() {
        let parts = &ART.parts;
        let shell = &parts[0];
        let skull = &parts[2];
        let inside = |part: &Part, v: [f32; 3]| {
            let q = Vec3::from_array(v);
            let d = Vec3::new(0.214, 0.955, 0.24).normalize();
            let mut count = 0;
            for triangle in part.indices.chunks_exact(3) {
                let [a, b, c] = [triangle[0], triangle[1], triangle[2]]
                    .map(|i| Vec3::from_array(part.positions[i as usize]));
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
                    count += 1;
                }
            }
            count % 2 == 1
        };
        let contact = |moving: &Part, support: &Part| {
            moving
                .positions
                .iter()
                .filter(|&&v| inside(support, v))
                .count()
        };
        assert!(contact(skull, shell) > 250);
        assert!(contact(&parts[3], skull) > 350);
        for i in [4, 19] {
            assert!(contact(&parts[i], skull) > 110);
            assert!(contact(&parts[i], &parts[i + 1]) > 160);
        }
        for i in [6, 7, 8, 21, 22, 23] {
            assert!(contact(&parts[i], shell) > 200);
        }
        for i in [9, 14, 24, 29] {
            assert!(contact(&parts[i], shell) > 200);
            assert!(contact(&parts[i], &parts[i + 1]) > 90);
            for toe in i + 2..i + 5 {
                assert!(contact(&parts[toe], &parts[i + 1]) > 60);
            }
        }
        let bottom = parts
            .iter()
            .flat_map(|p| p.positions.iter().map(|q| q[1]))
            .fold(f32::INFINITY, f32::min);
        assert!((bottom - 1.4724).abs() < 0.001);
        for p in parts {
            if p.positions.iter().any(|q| q[1] < bottom + 0.0001) {
                assert_eq!(p.name, "webbed toe lobe");
            }
        }
    }
}
