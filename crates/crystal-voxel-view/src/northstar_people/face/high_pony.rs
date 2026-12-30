//! The tail crosses from the head to the coat in the fitted player mesh.

use std::f32::consts::TAU;

use super::super::surface::{CHEST, SHOULDERS, Stitch};
use super::{Design, Figure, GOLD, H, INK, Vec3, mix, v};

pub(in crate::northstar_people) fn high_pony(m: &mut Figure, d: &Design) {
    // Start at the crown or the opening in the hat. Keep the shaved sides
    // and the back of the skull completely uncovered.
    let top = m.positions.iter().zip(&m.joints)
        .filter(|(point, ids)| ids[0] == H && point[0].abs() < 0.10 && point[2].abs() < 0.16)
        .map(|(point, _)| point[1])
        .reduce(f32::max)
        .expect("the fitted head precedes the ponytail");
    let crown = v(0., top - 0.015, -0.028);
    let lift = crown.y - 3.269;
    let tie = crown + v(0.009, 0.086, -0.026);
    m.oval(H, d.hair_color, crown, v(0.087, 0.051, 0.082));
    m.taper(H, d.accent, crown, tie, 0.068, 0.054);
    m.taper(H, GOLD, tie - Vec3::Y * 0.034, tie, 0.059, 0.056);

    // A single arched lock rolls forward past the ear and curls back in
    // across the chest. Only the upper arc rises with the hat.
    let path = [
        (tie - Vec3::Y * 0.012, 0.045),
        (v(0.030, 3.421 + lift, -0.099), 0.071),
        (v(0.096, 3.481 + lift, -0.132), 0.089),
        (v(0.194, 3.503 + lift, -0.148), 0.099),
        (v(0.292, 3.476 + lift, -0.145), 0.107),
        (v(0.374, 3.407 + lift * 0.88, -0.127), 0.111),
        (v(0.447, 3.284 + lift * 0.54, -0.101), 0.108),
        (v(0.466, 3.125 + lift * 0.22, -0.044), 0.101),
        (v(0.445, 2.983, 0.034), 0.095),
        (v(0.408, 2.867, 0.109), 0.089),
        (v(0.367, 2.770, 0.190), 0.088),
        (v(0.328, 2.673, 0.274), 0.092),
        (v(0.303, 2.561, 0.346), 0.105),
        (v(0.305, 2.420, 0.403), 0.111),
        (v(0.333, 2.242, 0.436), 0.099),
        (v(0.355, 2.098, 0.442), 0.080),
        (v(0.333, 1.969, 0.435), 0.057),
        (v(0.266, 1.862, 0.426), 0.035),
        (v(0.161, 1.804, 0.413), 0.003),
    ];
    let last = path.len() - 1;
    let mut front = Vec3::Z;
    let mut side = Vec3::X;
    let shadow = mix(d.hair_color, INK, 0.52);
    let shine = mix(d.hair_color, 0xffeed4, 0.42);
    m.fabric(18, last, false, |i, j| {
        let (center, radius) = path[j];
        if i == 0 {
            // Transport the same cross section through the crest so the
            // ridges continue smoothly when the hair turns downward.
            let tangent = (path[(j + 1).min(last)].0 - path[j.saturating_sub(1)].0).normalize();
            side = tangent.cross(front).normalize();
            front = side.cross(tangent);
        }
        let angle = TAU * i as f32 / 18. - 0.069 * j as f32;
        let (x, z) = angle.sin_cos();
        let groove = i % 6 == 3;
        let width = if groove { radius * 0.85 } else { radius };
        let point = center + width * (side * x + front * (0.86 * z));
        let color = if groove {
            shadow
        } else if matches!(j, 4 | 12) && matches!(i % 6, 0 | 1) {
            shine
        } else {
            mix(shadow, d.hair_color, 0.73 + 0.27 * z)
        };
        // The knot follows head turns. Let the lower lock rest against
        // the shoulder and chest as the arms swing during the stride.
        if center.y > 2.51 {
            Stitch::new(point, H, color).blend(SHOULDERS, ((2.94 - center.y) / 0.43).clamp(0., 1.))
        } else {
            Stitch::new(point, SHOULDERS, color)
                .blend(CHEST, ((2.51 - center.y) / 0.39).clamp(0., 1.))
        }
    });
}
