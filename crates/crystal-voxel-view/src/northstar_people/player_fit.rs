//! Local garment shaping in the original bind space. Keep the joint lines
//! fixed so the same running, cycling and paddling clips can drive the mesh.

use super::super::surface::{BONES, HEAD};
use super::{Figure, PlayerBag, PlayerBuild, PlayerStyle};
use bevy::math::{Vec3, vec3 as v};

fn falloff(x: f32, centre: f32, radius: f32) -> f32 {
    let t = (1. - (x - centre).abs() / radius).max(0.);
    t * t * (3. - 2. * t)
}

pub(super) fn tailor(m: &mut Figure, style: PlayerStyle) {
    let slim = style.build == PlayerBuild::Slim;
    let broad = style.build == PlayerBuild::Broad;
    let head_width = if broad {
        0.745
    } else if slim {
        0.712
    } else {
        0.731
    };
    for i in 0..m.positions.len() {
        let p = Vec3::from_array(m.positions[i]);
        let normal = Vec3::from_array(m.normals[i]);
        let bone = m.joints[i][0];
        debug_assert!((bone as usize) < BONES.len());
        let side = p.x.signum();
        let mut shift = Vec3::ZERO;
        let mut shade = 1.;
        let (pivot, scale) = match bone {
            HEAD => {
                // Fit the skull, face paint, glasses and hat together. The
                // long locks flare away from the pack at the nape.
                let tip = ((2.673 - p.y) * 1.55).clamp(0., 1.);
                shift = v(0., -0.074, 0.028);
                if p.z < -0.17 && style.bag == PlayerBag::Pack {
                    shift.z -= 0.214 * tip;
                    shift.x += side * 0.159 * tip;
                }
                (
                    v(0., 2.639, 0.032),
                    v(
                        head_width + 0.16 * tip,
                        0.822 + 0.097 * tip,
                        0.774 + 0.19 * tip,
                    ),
                )
            }
            5..=10 => {
                // Narrow the forearm below the elbow and let the sleeve
                // gather above the cuff. The hand retains its own pivot.
                let span = p.x.abs();
                let upper = (span - 0.336) / 0.469;
                let lower = (span - 0.805) / 0.524;
                let axis = if upper < 1. {
                    v(p.x, 2.359 - 0.042 * upper, 0.017 - 0.013 * upper)
                } else {
                    v(p.x, 2.317 - 0.041 * lower, 0.004 + 0.036 * lower)
                };
                let elbow = falloff(span, 0.815, 0.215);
                let cuff = falloff(span, 1.241, 0.153);
                let shoulder = falloff(span, 0.445, 0.192);
                let radius = if span > 1.33 {
                    0.915
                } else {
                    0.953 + 0.098 * shoulder - 0.087 * elbow - 0.10 * cuff
                        + 0.038 * falloff(span, 1.101, 0.129)
                };
                shade -= 0.129 * elbow + 0.126 * falloff(span, 1.163, 0.035);
                (axis, v(1., radius, radius))
            }
            11..=16 => {
                let t = ((p.y - 0.193) / 0.587).clamp(0., 1.);
                let u = ((p.y - 0.78) / 0.521).clamp(0., 1.);
                let knee = falloff(p.y, 0.766, 0.212);
                let ankle = falloff(p.y, 0.395, 0.153);
                let extent = falloff(p.y, 0.802, 0.54);
                let calf = falloff(p.y, 0.535, 0.25);
                let radius = 1. + 0.034 * knee - 0.122 * calf - 0.099 * ankle
                    - extent * if slim { 0.106 } else { 0.056 };
                shade -= 0.076 * falloff(p.y, 0.743, 0.061) + 0.118 * ankle;
                (
                    v(
                        side * (0.303 - 0.029 * t - 0.072 * u),
                        p.y,
                        -0.149 + 0.160 * t + 0.020 * u,
                    ),
                    v(radius, 1., radius),
                )
            }
            _ => {
                let waist = falloff(p.y, 1.642, 0.603);
                let collar = falloff(p.y, 2.46, 0.189);
                let neck = ((p.y - 2.48) / 0.17).clamp(0., 1.);
                let taper = waist * if broad { 0.049 } else { 0.094 };
                let hip = falloff(p.y, 1.314, 0.157);
                shade -= neck * 0.34 + collar * 0.092 + 0.107 * falloff(p.y, 1.35, 0.107);
                (
                    Vec3::ZERO,
                    v(
                        1. - taper - 0.184 * neck + 0.117 * hip,
                        1.,
                        1. - 0.039 * waist - 0.119 * neck,
                    ),
                )
            }
        };
        if p.y > 0.02 {
            m.positions[i] = (pivot + (p - pivot) * scale + shift).to_array();
            m.normals[i] = (normal / scale).normalize_or(normal).to_array();
        }
        for channel in &mut m.colors[i][..3] {
            *channel *= shade;
        }
    }
}
