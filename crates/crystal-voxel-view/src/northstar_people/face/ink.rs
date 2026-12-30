//! Inked adult portrait with tapered lids and a small reflected catchlight.
use super::super::surface::Stitch;
use super::H;
use super::ink_lid::Lid;
use super::{Design, Expression, Face, Figure, Gaze, INK, mix, v};

pub(super) fn face(m: &mut Figure, d: &Design, f: &Face, e: &Expression) {
    for side in [-1., 1.] {
        let ear = m.positions.len();
        super::features::ear(m, d, side);
        m.finish(ear, super::Layer::Skin);
        eye(m, d, f, e, side);
    }
    nose(m, d, f);
    let lips = m.positions.len();
    let lip = mix(0x642332, d.skin, 0.28);
    // A held smile. The higher corner turns gently towards the cheek.
    let edge = |t: f32| {
        let u = t * 2. - 1.;
        let y = 2.795 + u * 0.014 + u * u * 0.019 + 0.003 * (t * 6.).sin();
        let h = (1. - u.powi(4)).max(0.);
        [y - 0.008 * h, y + 0.006 * h]
    };
    f.panel(m, [lip, 0x481c2a], [-0.117, 0.121], 0.004, edge);
    m.finish(lips, super::Layer::Lip);
    super::features::inner_lip(m, f, 0.119, edge);
    let highlight = m.positions.len();
    f.panel(
        m,
        [mix(d.skin, lip, 0.33), mix(d.skin, lip, 0.09)],
        [-0.064, 0.039],
        0.004,
        |t| {
            let y = 2.75 + 0.012 * (2. * t - 1.).powi(2);
            [y, y + 0.048 * t * (1. - t)]
        },
    );
    m.finish(highlight, super::Layer::LowerLip);
}

pub(super) fn eye(m: &mut Figure, d: &Design, f: &Face, e: &Expression, s: f32) {
    // Sharp and Level used to route through one fixed upturned shape,
    // losing the authored expression tilt and making adult cast faces
    // read alike. Their curved lids now preserve the actual gaze intent.
    let sharp = e.gaze == Gaze::Sharp;
    let y = f.eye + 0.013 + 0.003 * s;
    let lid = Lid::new(sharp, e.tilt, y, s);
    let lid = if crystal_render_api::northstar_cast::team_ice_source(d.source).is_some() {
        lid.field_ice()
    } else { lid };
    let x = |t: f32| lid.x(e.spacing, s, t);
    let top = |t: f32| lid.top(t);
    let low = |t: f32| lid.low(t);
    let lash = 0x201329;
    let fold = mix(d.skin, 0x692034, 0.47);
    f.aperture(m, d.skin, [0xfffbeb, 0xded6e0], [x(0.), x(1.)], |t| {
        [low(t), top(t)]
    });
    let iris = m.positions.len();
    // The upper lid occludes the iris. Start the lower crescent above the
    // lash line, leaving a fine wedge of sclera on both sides.
    let center = lid.center;
    let iris_y = lid.iris_y();
    let accent = if (e.iris >> 16) > (e.iris & 255) {
        0xffcf87
    } else {
        0x7efadf
    };
    let ice = mix(e.iris, accent, 0.42);
    for (r, h, offset, colors) in [
        // Keep the coloured ring from the exact authored iris palette;
        // the centre pupil is neutral black on every hue, not lake-blue.
        (
            0.229,
            lid.iris_height,
            0.014,
            [mix(e.iris, INK, 0.62), 0x170f26],
        ),
        (
            0.183,
            lid.iris_height * 0.90,
            0.019,
            [ice, mix(e.iris, INK, 0.76)],
        ),
        (
            lid.pupil_radius,
            lid.iris_height * 0.72,
            0.024,
            [0x15121c, 0x0b0c14],
        ),
    ] {
        f.panel(m, colors, [x(center - r), x(center + r)], offset, |t| {
            let u = 2. * t - 1.;
            let dy = h * (1. - u * u).max(0.).sqrt();
            let p = center + r * u;
            [(iris_y - dy).max(low(p) + 0.002), (iris_y + dy).min(top(p))]
        });
    }
    f.spot(
        m,
        0xffffff,
        v(x(center) - 0.013, iris_y + 0.013, 0.028),
        0.015,
        0.014,
    );
    f.spot(
        m,
        mix(ice, 0xfff8e9, 0.62),
        v(x(center) + 0.018, iris_y - 0.019, 0.029),
        0.006,
        0.007,
    );
    m.finish(iris, super::Layer::Iris);
    let upper = m.positions.len();
    // A single calligraphic stroke, turning sharply at the wing.
    let outer = if sharp { 1.16 } else { 1.085 };
    f.panel(m, [0x160f24, lash], [x(-0.04), x(outer)], 0.040, |t| {
        let a = t * (outer + 0.04) - 0.04;
        let q = top(a.min(0.897)) + (a - 0.897).max(0.) * lid.wing;
        let w = (0.024 * t + 0.006) * (1. - ((t - 0.79).max(0.) / 0.21).powi(2)).max(0.);
        [q - w * 0.43, q + w * 0.57]
    });
    m.finish(upper, super::Layer::Lash);
    let lower = m.positions.len();
    f.panel(m, [lash, lash], [x(0.82), x(1.112)], 0.039, |t| {
        let u = 0.82 + 0.292 * t;
        let q = low(u);
        [q - 0.004, q + 0.086 * t * (1. - t)]
    });
    f.panel(m, [fold, lash], [x(0.39), x(1.)], 0.039, |t| {
        let q = low(0.39 + 0.61 * t);
        [q - 0.008 * t, q + 0.007 * t]
    });
    m.finish(lower, super::Layer::Waterline);
    f.panel(m, [fold; 2], [x(0.057), x(0.89)], 0.009, |t| {
        let q = top(0.057 + t * 0.833) + 0.034 - 0.01 * t;
        [q, q + 0.028 * t * (1. - t)]
    });
    let brows = m.positions.len();
    let brow = mix(INK, d.hair_color, 0.45);
    f.panel(m, [INK, brow], [x(-0.067), x(1.074)], 0.015, |t| {
        let q = y + 0.079 + lid.brow_rise * t - (0.07 + 1.2 * lid.brow_rise) * (t - 0.705).max(0.)
            + 0.008 * s;
        let r = lid.brow_inner * (1. - t).powf(0.57) * (1.02 + 0.119 * t);
        [q - r, q + r]
    });
    m.finish(brows, super::Layer::Brow);
}

/// Blend the bridge, rounded tip and underside into the same curved skin
/// as the cheeks. The outside row tucks under the face on every profile.
pub(super) fn nose(m: &mut Figure, d: &Design, f: &Face) {
    let size = match d.source {
        "mn_portrait_ice_enforcer" => 1.29,
        "mn_rival_reed" => 1.03,
        "mn_story_ivy" => 0.83,
        _ if f.young => 0.68,
        _ if f.mature => 1.09,
        _ if d.female => 0.81,
        _ => 0.92,
    };
    let rows = [
        // Height from tip, half-width, relief, warmth.
        (-0.048, 0.037, 0.000, 0.02),
        (-0.033, 0.055, 0.017, 0.18),
        (-0.021, 0.062, 0.041, 0.25),
        (-0.009, 0.061, 0.056, 0.10),
        (0.006, 0.056, 0.061, 0.03),
        (0.023, 0.047, 0.052, 0.04),
        (0.058, 0.041, 0.026, 0.03),
        (0.105, 0.047, 0.009, 0.02),
        (0.134, 0.064, 0.000, 0.00),
    ];
    let start = m.positions.len();
    const STEPS: usize = 10;
    m.fabric(STEPS, rows.len() - 1, false, |i, j| {
        let (dy, width, height, warmth) = rows[j];
        let u = i as f32 * 2. / STEPS as f32 - 1.;
        let x = u * width * size;
        let y = 2.928 + size * dy;
        let arch = (1. - u * u).powi(2);
        let z = f.base(x, y) + height * arch * size - 0.002;
        let tint = mix(d.skin, 0x933638, warmth * arch);
        let light = if j == 4 { 0.22 * arch } else { 0. };
        Stitch::new(v(x, y, z), H, mix(tint, 0xffe5ca, light))
    });
    for (i, n) in m.normals[start..].iter_mut().enumerate() {
        let point = m.positions[start + i];
        let cheek = v(1.22 * point[0], 0.12 + (point[1] - 3.04) * 0.69, 1.).normalize();
        let u = (i % (STEPS + 1)) as f32 * 2. / STEPS as f32 - 1.;
        let strength = match i / (STEPS + 1) {
            1 | 2 => 0.24,
            3..=5 => 0.31,
            _ => 0.22,
        };
        *n = cheek
            .lerp(super::Vec3::from_array(*n), strength * (1. - u * u))
            .normalize_or(cheek)
            .to_array();
    }
    m.finish(start, super::Layer::Skin);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::northstar_people::{Model, surface::pigment};

    #[test]
    fn inked_eyes_keep_distinct_actual_meshes_and_black_pupils_across_iris_palettes() {
        let d = Model::find("mn_leader_varel").unwrap().design();
        let f = Face::new(d);
        let mut e = Expression::for_design(d);
        let mut sharp = Figure::default();
        eye(&mut sharp, d, &f, &e, 1.);
        e.gaze = Gaze::Level;
        let mut level = Figure::default();
        eye(&mut level, d, &f, &e, 1.);
        assert_ne!(sharp.positions, level.positions);

        // Keep the skull/expression fixed and change only the iris paint.
        // A warm iris must not retain the former hardcoded blue pupil rim.
        e.iris = 0xad5c23;
        let mut honey = Figure::default();
        eye(&mut honey, d, &f, &e, 1.);
        assert_eq!(honey.positions, level.positions);
        assert_ne!(honey.colors, level.colors);
        for m in [&sharp, &level, &honey] {
            assert!(m.positions.iter().flatten().all(|p| p.is_finite()));
            assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len()));
            assert!(m.joints.iter().all(|j| j[0] == H));
            assert!(m.colors.contains(&pigment(0x0b0c14)), "missing dark pupil");
            assert!(
                m.colors.contains(&pigment(0xffffff)),
                "missing eye catchlight"
            );
        }
    }
}
