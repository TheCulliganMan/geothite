//! A continuous scalp from the fringe to the nape. The grooves, highlights
//! and irregular lower hairline are part of the same indexed surface.
use super::super::surface::Stitch;
use super::sculpt::{pigment, vertex};
use super::{Design, Face, Figure, H, Hair, INK, Vec3, mix, v};
use std::f32::consts::TAU;

// Heights and horizontal cross sections in the bind pose. Each row gives
// the radius at the temple and the front and back distances from the ears.
const PROFILE: [[f32; 4]; 12] = [
    [2.54, 0.265, 0.19, 0.267],
    [2.69, 0.407, 0.29, 0.471],
    [2.805, 0.494, 0.35, 0.573],
    [3.012, 0.564, 0.429, 0.638],
    [3.187, 0.577, 0.494, 0.645],
    [3.325, 0.57, 0.503, 0.615],
    [3.45, 0.543, 0.489, 0.569],
    [3.56, 0.495, 0.439, 0.492],
    [3.647, 0.418, 0.372, 0.424],
    [3.714, 0.304, 0.276, 0.321],
    [3.759, 0.175, 0.164, 0.19],
    [3.78, 0., 0., 0.],
];

fn radius(y: f32) -> Vec3 {
    let i = PROFILE
        .partition_point(|row| row[0] < y)
        .clamp(1, PROFILE.len() - 1);
    let [y0, x0, f0, b0] = PROFILE[i - 1];
    let [y1, x1, f1, b1] = PROFILE[i];
    let t = ((y - y0) / (y1 - y0)).clamp(0., 1.);
    v(x0, f0, b0).lerp(v(x1, f1, b1), t)
}

/// Keep the grooves above the superelliptic skull, including when the
/// fabric of a hat compresses the hair. The tucked return at the hairline
/// is the only row that is meant to intersect the head.
fn fit(face: &Face, p: Vec3) -> Vec3 {
    let (width, depth, center) = face.section(p.y);
    let clearance = 0.032;
    let u = (p.x / (width + clearance)).abs();
    let v = ((p.z - center) / (depth + clearance)).abs();
    let radius = (u.powf(2. / 0.90) + v.powf(2. / 0.90)).powf(0.45);
    let axis = Vec3::new(0., p.y, center);
    axis + (p - axis) / radius.clamp(0.65, 1.)
}

pub(super) fn draw(m: &mut Figure, d: &Design, face: &Face, covered: bool) {
    let c = d.hair_color;
    let swept = matches!(d.hair, Hair::Wave | Hair::Shag | Hair::Windswept);
    let crop = matches!(d.hair, Hair::Crop | Hair::Hawk | Hair::Fringe);
    let tied = matches!(d.hair, Hair::Bun | Hair::Pony | Hair::Braids | Hair::Puffs);
    let part = match d.source {
        "mn_leader_varel" | "mn_leader_avrin" => 0.153,
        "mn_elite_fern" | "mn_rival_reed" | "mn_resident_receptionist" => -0.135,
        _ if tied => -0.061,
        _ if swept => 0.073,
        _ => 0.,
    };
    let ridges = if swept {
        9
    } else if crop {
        13
    } else {
        11
    };
    let cols = 6 * ridges;
    let rows = if covered { 8 } else { 13 };
    let first = m.positions.len() as u32;
    let shade = mix(c, INK, 0.51);
    let highlight = mix(
        c,
        if c & 255 > c >> 16 {
            0xc4deff
        } else {
            0xffddaf
        },
        0.27,
    );
    let fall = match d.hair {
        Hair::Bob | Hair::Mane => 2.703,
        Hair::Crop | Hair::Hawk => 2.8,
        Hair::Braids | Hair::Bun | Hair::Pony => 2.785,
        _ => 2.748,
    };
    for i in 0..cols {
        let a = i as f32 * TAU / cols as f32;
        let (sin, cos) = a.sin_cos();
        let rear = (-cos * 1.86).clamp(0., 1.);
        let side = 1. - cos.abs();
        let front = cos.max(0.);
        let lock = (a * ridges as f32 + 0.45 * (a * 3.).cos() + 0.33 * (a * 2.).sin()).cos();
        let peak = (1. - lock) * 0.5;
        let irregular = 0.68 + 0.22 * (3. * a).sin() + 0.10 * (5. * a).cos();
        let temple = 3.017 + 0.065 * side;
        let neck = temple + (fall - temple) * rear;
        let brow = if covered { 3.302 } else { 3.362 };
        let hairline = neck + (brow - neck) * (front * 1.62).min(1.) - part * sin * front;
        let point = peak
            * peak
            * irregular
            * (1. - 0.76 * front)
            * (if crop {
                0.071
            } else if tied {
                0.058
            } else {
                0.116
            });
        for j in 0..rows {
            let t = (j as f32 - 1.).max(0.) / (rows - 1) as f32;
            let (height, depth) = if covered { (3.56, 0.966) } else { (3.78, 1.) };
            let rise = (t * std::f32::consts::FRAC_PI_2).sin();
            let y = hairline + (height - hairline) * rise - point * (1. - rise).powi(5)
                + if j == 0 { 0.063 } else { 0. };
            // Top rows converge at the part. At the ear the flow turns
            // toward a hair tie or sweeps outward into the loose ends.
            let drift = if tied {
                -0.54
            } else if swept {
                0.422
            } else {
                0.23
            };
            let twist = (sin * drift + part * 2.14) * rise * (1. - 0.27 * rise);
            let spiral = if tied {
                -0.53
            } else if swept {
                0.7
            } else {
                0.41
            };
            let angle = a
                + twist
                + spiral * rise
                + 0.103 * (a * 3. + rise * 2.).sin()
                + 0.048 * (a * 5. - rise * 2.).cos();
            let (sn, cs) = angle.sin_cos();
            let dims = radius(y);
            let groove = (1. - peak).powi(3);
            let volume = if crop {
                0.019
            } else if swept {
                0.042
            } else {
                0.028
            };
            let puff = volume
                * (peak - 0.16 * groove)
                * (1. - rise * rise)
                * (0.67 + 0.16 * rear + 0.224 * irregular);
            // Return the inner rim beneath the narrower jaw at the ear.
            // The front still meets the fringe on the original contour.
            let shrink = if j == 0 { 0.39 + 0.29 * front } else { 1. };
            let x = (dims.x + puff) * sn * shrink + part * 0.59 * rise.powi(3);
            let z = ((dims.y + dims.z) * cs + (dims.y - dims.z)) * 0.5 + puff * cs;
            let p = v(x * depth, y, z * shrink * depth);
            let p = if j == 0 { p } else { fit(face, p) };
            let band = (0.604 + 0.109 * (a * 3. + 0.26).sin() + 0.043 * lock) - rise;
            let glint = (1. - 8.2 * band.abs()).max(0.) * peak.powi(2) * irregular;
            let bevel = 0.47 + 0.22 * rise + (0.195 * peak - 0.29 * groove) * (1. - rise.powi(3));
            let base = mix(shade, c, if j == 0 { 0.07 } else { bevel });
            let color = mix(base, highlight, glint * if crop { 0.55 } else { 0.88 });
            vertex(m, p, Vec3::Y, pigment(color));
        }
    }
    let top = m.positions.len() as u32;
    vertex(
        m,
        v(0.59 * part, if covered { 3.56 } else { 3.78 }, 0.),
        Vec3::Y,
        pigment(c),
    );
    let idx = |i: u32, j: u32| first + (i % cols) * rows + j;
    for i in 0..cols {
        for j in 0..rows {
            let p = |i, j| Vec3::from_array(m.positions[idx(i, j) as usize]);
            let lateral = p(i + 1, j) - p(i + cols - 1, j);
            let up = if j == 0 {
                p(i, 1) - p(i, 0)
            } else if j + 1 == rows {
                Vec3::from_array(m.positions[top as usize]) - p(i, j - 1)
            } else {
                p(i, j + 1) - p(i, j - 1)
            };
            // Light the crown as one mass. Preserve the lower silhouette
            // and the short, staggered highlights painted on the grooves.
            let n = lateral.cross(up).normalize_or(Vec3::Y);
            let dome = (p(i, j) - v(0., 3.145, -0.044)).normalize_or(n);
            let weight = 0.53 * n.dot(dome).clamp(0., 1.);
            m.normals[idx(i, j) as usize] = n.lerp(dome, weight).normalize_or(n).to_array();
            let a = idx(i, j);
            let b = idx(i + 1, j);
            if j + 1 < rows {
                m.indices.extend([a, b, a + 1, b, b + 1, a + 1]);
            } else {
                m.indices.extend([a, b, top]);
            }
        }
    }
}

// The shorter silver fringe hugs the bare scalp. Pull both edges under
// the skull to give a clean outline where it meets the temples.
pub(super) fn nape(m: &mut Figure, d: &Design) {
    let cols = 42;
    m.fabric(cols, 8, false, |i, j| {
        let t = j as f32 / 8.;
        let a = 1.121 + (TAU - 2.242) * i as f32 / cols as f32;
        let (sn, cs) = a.sin_cos();
        let back = (-cs * 1.54).clamp(0., 1.);
        let wave = (a * 13. + 0.81 * t).cos();
        let base = 3.036 - 0.274 * back + 0.029 * wave;
        let top = 3.391 + 0.042 * (2. * a).cos();
        let y = base + (top - base) * t;
        let r = radius(y);
        let tuck = if i == 0 || i == cols || j == 0 || j == 8 {
            0.712
        } else {
            1.
        };
        let p = v(
            sn * (r.x + 0.012 * wave) * tuck,
            y,
            cs * (0.91 * r.z + 0.017 * wave) * tuck,
        );
        let shade = 0.07 + 0.057 * (1. - wave) + 0.21 * (1. - t);
        Stitch::new(p, H, mix(d.hair_color, INK, shade))
    });
}
