//! Small-screen field tailoring for six ordinary ICE rank silhouettes.
//! The shared battle figure, model dimensions, animation and foot positions
//! remain untouched. This operates in the original human rig's bind space.
use bevy::math::{Mat3, Vec3, vec3 as v};

#[derive(Clone, Copy)]
struct Tailoring {
    head: Vec3,
    shoulder: f32,
    sleeve: f32,
}

fn tailoring(source: &str) -> Option<Tailoring> {
    let (head, shoulder, sleeve) =
        match crystal_render_api::northstar_cast::team_ice_source(source)? {
            "mn_portrait_ice_agent" => (v(1.24, 1.16, 1.19), 0.142, 0.126),
            "mn_portrait_ice_operative" => (v(1.23, 1.15, 1.17), 0.112, 0.105),
            "mn_portrait_ice_enforcer" => (v(1.18, 1.12, 1.16), 0.156, 0.129),
            "mn_ice_dax" => (v(1.20, 1.14, 1.17), 0.132, 0.116),
            "mn_ice_tova" => (v(1.24, 1.15, 1.19), 0.112, 0.102),
            "mn_ice_bell" => (v(1.19, 1.13, 1.16), 0.148, 0.120),
            _ => return None,
        };
    Some(Tailoring {
        head,
        shoulder,
        sleeve,
    })
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn warp(p: Vec3, slot: u8, fit: Tailoring) -> Vec3 {
    let [x, y, z] = p.to_array();
    let side = x.signum();
    let (pivot, scale) = match slot {
        4 => {
            // Whole skull, eyes, mask, hat/hair move as a single fitted
            // chibi head. Grading fades below the nape, where long locks
            // and hood hems overlap their shoulder. Neck remains fitted.
            let strength = smooth((y - 2.43) / 0.23);
            (v(0., 2.638, 0.032), Vec3::ONE.lerp(fit.head, strength))
        }
        0..=3 => {
            // Broader padded shoulder/coat through the waist, tapered
            // back at the neck and at the swinging lower coat hem.
            let bodice = smooth((y - 0.90) / 0.52) * (1. - smooth((y - 2.36) / 0.23));
            (
                Vec3::ZERO,
                v(
                    1. + fit.shoulder * bodice,
                    1.,
                    1. + 0.80 * fit.shoulder * bodice,
                ),
            )
        }
        5 | 6 | 8 | 9 => {
            // Preserve the upper/lower arm's centerline and hand pivot.
            // Only the actual padded sleeve cross-section gains volume.
            let t = x.abs();
            let a = ((t - 0.336) / 0.469).clamp(0., 1.);
            let b = ((t - 0.805) / 0.524).clamp(0., 1.);
            let cuff = 1. - smooth((t - 1.11) / 0.24);
            let center = v(
                x,
                2.359 - 0.042 * a - 0.041 * b,
                0.017 - 0.013 * a + 0.036 * b,
            );
            (
                center,
                v(1., 1. + fit.sleeve * cuff, 1. + fit.sleeve * cuff),
            )
        }
        11 | 12 | 14 | 15 if y > 0.49 => {
            // Pant knees/thighs, not shoes. Keep exactly the source boot
            // envelope and sole contacts below 0.49, as well as all y.
            let u = ((y - 0.193) / 0.587).clamp(0., 1.);
            let a = ((y - 0.78) / 0.521).clamp(0., 1.);
            let center = v(
                side * (0.303 - 0.029 * u - 0.072 * a),
                y,
                -0.149 + 0.16 * u + 0.02 * a,
            );
            let padding = 0.070 * smooth((y - 0.49) / 0.34);
            (center, v(1. + padding, 1., 1. + padding))
        }
        _ => return p,
    };
    let mut out = pivot + (p - pivot) * scale;
    if slot == 4 {
        // The field camera is steep. Advance the real facial plane, not
        // the whole head pose; the eyes, cheek, mouth and mask remain glued
        // to each other while the upper helmet/hood stays over the brow.
        let aperture = smooth((z - 0.14) / 0.20)
            * smooth((y - 2.64) / 0.14)
            * (1. - smooth((y - 3.04) / 0.12));
        out += v(0., 0.018, 0.062) * aperture;
    }
    out
}

/// Grade only vertices already owned by the existing body joints. No actor
/// scale, rig matrix, joint ownership, palette or walking stride changes.
/// Return the maximum displacement radius for the independent field AABB.
pub(crate) fn grade(
    source: &str,
    positions: &mut [[f32; 3]],
    normals: &mut [[f32; 3]],
    joints: &[[u16; 4]],
    bone_ids: &[u16; super::BONES.len()],
) -> Option<f32> {
    let fit = tailoring(source)?;
    assert_eq!(positions.len(), normals.len());
    assert_eq!(positions.len(), joints.len());
    let mut reach = 0_f32;
    // Invert the small native semantic map once. Skin IDs retain their
    // original rig palette meaning, including independent hand and foot IDs.
    let mut semantic = [u8::MAX; 256];
    for (slot, &id) in bone_ids.iter().enumerate() {
        if let Some(entry) = semantic.get_mut(id as usize) {
            *entry = slot as u8;
        }
    }
    for ((point, normal), joint) in positions.iter_mut().zip(normals).zip(joints) {
        let p = Vec3::from_array(*point);
        let n = Vec3::from_array(*normal);
        let slot = semantic.get(joint[0] as usize).copied().unwrap_or(u8::MAX);
        let next = warp(p, slot, fit);
        if next == p {
            continue;
        }
        reach = reach.max(next.distance(p));
        *point = next.to_array();
        // The taper/facial aperture changes along the surface. Use the
        // full local Jacobian of the fitted geometry, not a translation
        // disguised as a normal. This runs once at GPU upload only.
        let h = 0.001;
        let derivative =
            |axis: Vec3| (warp(p + h * axis, slot, fit) - warp(p - h * axis, slot, fit)) / (2. * h);
        let jacobian = Mat3::from_cols(
            derivative(Vec3::X),
            derivative(Vec3::Y),
            derivative(Vec3::Z),
        );
        *normal = (jacobian.inverse().transpose() * n)
            .normalize_or(n)
            .to_array();
    }
    Some(reach)
}
