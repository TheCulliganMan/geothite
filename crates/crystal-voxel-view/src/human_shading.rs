//! Soft contact shadows for painted people. The external paintings carry
//! features, while the finished bind surface supplies the depth around them.

use bevy::prelude::Vec3;

use crate::mesh::SurfaceMeshData;
use crate::open_people::PersonRig;

/// Approximate the projected solid angle of a rounded form above the
/// tangent plane. A collar facing the head loses more light than a cheek
/// facing outwards. The soft horizon also covers grazing surfaces.
fn coverage(offset: Vec3, normal: Vec3, radius: f32) -> f32 {
    let distance_sq = offset.length_squared().max(radius * radius);
    let facing = ((offset.dot(normal) + 0.3 * radius) / distance_sq.sqrt()).clamp(0., 1.);
    facing * radius * radius / distance_sq
}

/// Bake once, before the appearance crosses the worker boundary. Separate
/// uniform layers keep their exact authored palette.
pub(crate) fn apply(rig: &PersonRig, mesh: &mut SurfaceMeshData) {
    apply_contact(rig, mesh, false);
}

/// Northstar's hand-inked hero and NPC meshes already have layered painted
/// face geometry. At native field distance, applying the full painted-body
/// contact pass to the face again buries the expression under caps at night.
/// Keep a softer local face pass without flattening clothing or body shadows.
pub(crate) fn apply_northstar(rig: &PersonRig, mesh: &mut SurfaceMeshData) {
    apply_contact(rig, mesh, true);
}

fn contact_strength(northstar: bool, y: f32, head_y: f32, scale: f32) -> f32 {
    if northstar {
        // Smooth transition from the neck to the head, preserving the
        // existing physical body/shoe grounding and all directional light.
        let head = ((y - (head_y - scale * 0.22)) / (scale * 0.18)).clamp(0., 1.);
        0.34 - 0.14 * head * head * (3. - 2. * head)
    } else {
        0.34
    }
}

fn apply_contact(rig: &PersonRig, mesh: &mut SurfaceMeshData, northstar: bool) {
    let joint = |id: usize| rig.inverse_binds[id].inverse().w_axis.truncate();
    let head = joint(rig.head_joint);
    let hips = joint(rig.hips_joint);
    let chest = joint(rig.chest_joint);
    let scale = head.y - hips.y;
    let crown = head + Vec3::Y * (0.33 * scale);
    let shoulders = chest.lerp(head, 0.45);
    let knees = rig.leg_joints.map(|leg| joint(leg[1]));
    for ((point, normal), color) in mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .zip(&mut mesh.colors)
    {
        let p = Vec3::from_array(*point);
        let n = Vec3::from_array(*normal);
        let mut shade = coverage(crown - p, n, 0.31 * scale)
            + coverage(shoulders - p, n, 0.23 * scale)
            + coverage(hips - p, n, 0.22 * scale);
        if p.y < hips.y {
            // Fall off towards the hip and sole so both ends of the
            // inside seam join smoothly across a skirt or short trousers.
            let knee = knees[usize::from(p.x > hips.x)];
            let distance = (p.y - knee.y).abs() / (hips.y - knee.y);
            shade += (1. - distance * distance).max(0.) * coverage(knee - p, n, 0.16 * scale);
        }
        let floor = (1. - (p.y - rig.floor) / (0.17 * scale)).clamp(0., 1.);
        let light = 1.
            - contact_strength(northstar, p.y, head.y, scale) * shade.min(1.)
            - 0.26 * floor * floor;
        for channel in &mut color[..3] {
            *channel *= light;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Vec3, coverage};

    #[test]
    fn northstar_face_contact_fill_does_not_change_body_or_other_actor_shading() {
        let f = super::contact_strength;
        assert_eq!(f(true, 1.0, 3.0, 2.0), 0.34);
        assert_eq!(f(false, 3.0, 3.0, 2.0), 0.34);
        assert!((f(true, 3.0, 3.0, 2.0) - 0.20).abs() < 1e-6);
        assert!(f(true, 2.75, 3.0, 2.0) < 0.34);
    }
    #[test]
    fn exposed_paint_stays_clear_while_contact_shading_softens_with_distance() {
        let mut previous = 1.;
        for i in 5..=40 {
            let offset = Vec3::Y * i as f32 * 0.1;
            let shadow = coverage(offset, Vec3::Y, 0.5);
            assert!((0.0..=previous).contains(&shadow));
            assert_eq!(coverage(offset, Vec3::NEG_Y, 0.5), 0.);
            assert!(coverage(offset, Vec3::X, 0.5) <= shadow);
            previous = shadow;
        }
        assert!(previous < 0.02);
    }

    #[test]
    #[ignore = "requires supplied human rigs"]
    fn painted_rigs_keep_geometry_and_receive_local_contact_shading() {
        for name in ["human-male", "human-female"] {
            let rig = crate::open_people::get(name).expect("supplied human rig");
            let mut mesh = rig.mesh.clone();
            super::apply(rig, &mut mesh);
            assert_eq!(mesh.positions, rig.mesh.positions);
            assert_eq!(mesh.uvs, rig.mesh.uvs);
            assert_eq!(mesh.normals, rig.mesh.normals);
            assert!(mesh.colors.iter().any(|c| c[0] < 0.8));
            assert!(mesh.colors.iter().any(|c| c[0] > 0.99));
            for c in mesh.colors {
                assert!((0.39..=1.).contains(&c[0]));
                assert_eq!(c, [c[0], c[0], c[0], 1.]);
            }
        }
    }
}
