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
        0.877
    } else if young {
        0.924
    } else if d.female {
        0.797
    } else {
        0.834
    };
    let head = if young {
        0.932
    } else if broad {
        0.842
    } else {
        0.826
    };
    for i in 0..m.positions.len() {
        let [x, y, z] = m.positions[i];
        let s = x.signum();
        let bone = m.joints[i][0];
        let pos = v(x, y, z);
        let normal = Vec3::from_array(m.normals[i]);
        let (pivot, scale, shift) = match bone {
            HEAD => {
                let tip = ((2.57 - y) * 1.89).clamp(0., 1.);
                let k = head + (1. - head) * tip;
                (v(0., 2.626, 0.03), v(k, k * 1.03, k), Vec3::ZERO)
            }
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
                let shrink = 1. - adult * (0.173 - 0.031 * wrist);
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
                let rise = ((y - 0.37) * 1.077).clamp(0., 1.);
                let taper = 1. - adult * (0.185 - 0.052 * a);
                let hip = ((y - 1.027) * 2.5).clamp(0., 1.);
                let draw_in = hip * hip * (3. - 2. * hip);
                (
                    center,
                    v(taper - 0.065 * draw_in, 1., 1. - adult * 0.183),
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
                let w = width + neck * 0.045;
                (
                    Vec3::ZERO,
                    v(w, 1., 1. - adult * 0.213),
                    v(0., lift * 0.198 * adult, 0.),
                )
            }
        };
        m.positions[i] = (pivot + (pos - pivot) * scale + shift).to_array();
        m.normals[i] = (normal / scale).normalize_or(normal).to_array();
    }
}
