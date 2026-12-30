//! Grade the garment patterns in bind space around the original joint lines.
//! The same vertex groups therefore retain their clips and skin weights.
use super::designs::Design;
use super::surface::{Figure, HEAD};
use bevy::math::{Vec3, vec3 as v};

pub(super) fn fit(m: &mut Figure, d: &Design) {
    let young = d.height < 1.22;
    let broad = d.width > 1.08;
    let adult = if young {
        0.42
    } else if broad {
        0.85
    } else {
        1.
    };
    let width = if broad {
        0.923
    } else if young {
        0.948
    } else if d.female {
        0.855
    } else {
        0.881
    };
    let ice = crystal_render_api::northstar_cast::team_ice_source(d.source);
    let padded = match ice {
        Some("mn_portrait_ice_agent") => 0.052,
        Some("mn_portrait_ice_operative") => 0.038,
        Some("mn_portrait_ice_enforcer") => 0.062,
        Some("mn_ice_dax") => 0.053,
        Some("mn_ice_tova") => 0.047,
        Some("mn_ice_bell") => 0.056,
        _ => 0.,
    };
    for i in 0..m.positions.len() {
        let [x, y, z] = m.positions[i];
        let s = x.signum();
        let bone = m.joints[i][0];
        let pos = v(x, y, z);
        let normal = Vec3::from_array(m.normals[i]);
        let (pivot, scale, shift) = match bone {
            // The full face (including gear head pieces) is already graded
            // around the head joint. Never shrink it a second time here.
            HEAD => (Vec3::ZERO, Vec3::ONE, Vec3::ZERO),
            5..=10 => {
                let t = x.abs();
                let a = ((t - 0.336) / 0.469).clamp(0., 1.);
                let b = ((t - 0.805) / 0.524).clamp(0., 1.);
                let center = v(
                    x,
                    2.359 - 0.042 * a - 0.041 * b,
                    0.017 - 0.013 * a + 0.036 * b,
                );
                let wrist = ((t - 1.20) * 7.).clamp(0., 1.);
                let shrink = 1. - adult * (0.141 - 0.025 * wrist) + padded * (1. - 0.62*wrist);
                (
                    center,
                    v(1., shrink, shrink),
                    v(-s * 0.034 * (1. - a), 0., 0.),
                )
            }
            11..=16 => {
                let u = ((y - 0.193) / 0.587).clamp(0., 1.);
                let a = ((y - 0.78) / 0.521).clamp(0., 1.);
                let center = v(
                    s * (0.303 - 0.029 * u - 0.072 * a),
                    y,
                    -0.149 + 0.16 * u + 0.02 * a,
                );
                // Grade the rise above the knee. Moving the kneecap up
                // the thigh left the flexing joint halfway down the calf.
                let rise = a;
                let taper = 1. - adult * (0.143 - 0.043 * a);
                let hip = ((y - 1.027) * 2.5).clamp(0., 1.);
                let draw_in = hip * hip * (3. - 2. * hip);
                (
                    center,
                    v(taper - 0.065 * draw_in + padded*rise, 1., 1. - adult * 0.151 + padded*rise),
                    v(
                        -s * (0.068 * draw_in + 0.012 * rise) * adult,
                        0.198 * rise * adult,
                        0.,
                    ),
                )
            }
            _ => {
                let lift = ((2.492 - y) * 0.843).clamp(0., 1.);
                let neck = ((y - 2.39) * 4.).clamp(0., 1.);
                let w = width + neck * 0.045 + padded*(1.-neck);
                (
                    Vec3::ZERO,
                    v(w, 1., 1. - adult * 0.213 + padded*(1.-neck)),
                    v(0., lift * 0.198 * adult, 0.),
                )
            }
        };
        m.positions[i] = (pivot + (pos - pivot) * scale + shift).to_array();
        m.normals[i] = (normal / scale).normalize_or(normal).to_array();
    }
}
