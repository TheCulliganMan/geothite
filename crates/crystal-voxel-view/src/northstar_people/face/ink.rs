//! Inked adult portrait with tapered lids and a small reflected catchlight.
use super::super::surface::Stitch;
use super::H;
use super::ink_lid::Lid;
use super::{Design, Expression, Face, Figure, Gaze, INK, mix, v};

pub(super) fn face(m: &mut Figure, d: &Design, f: &Face, e: &Expression) {
    for side in [-1., 1.] {
        super::features::ear(m, d, side);
        eye(m, d, f, e, side);
    }
    nose(m, d, f);
    let lips = m.positions.len();
    let lip = mix(0x642332, d.skin, 0.28);
    // A held smile. The higher corner turns gently towards the cheek.
    f.panel(m, [lip, 0x481c2a], [-0.117, 0.121], 0.011, |t| {
        let u = t * 2. - 1.;
        let y = 2.795 + u * 0.014 + u * u * 0.019 + 0.003 * (t * 6.).sin();
        let h = (1. - u.powi(4)).max(0.);
        [y - 0.008 * h, y + 0.006 * h]
    });
    m.finish(lips, super::Layer::Lip);
    f.panel(
        m,
        [mix(d.skin, lip, 0.33), mix(d.skin, lip, 0.09)],
        [-0.064, 0.039],
        0.007,
        |t| {
            let y = 2.75 + 0.012 * (2. * t - 1.).powi(2);
            [y, y + 0.048 * t * (1. - t)]
        },
    );
}

pub(super) fn eye(m: &mut Figure, d: &Design, f: &Face, e: &Expression, s: f32) {
    // Sharp and Level used to route through one fixed upturned shape,
    // losing the authored expression tilt and making adult cast faces
    // read alike. Their curved lids now preserve the actual gaze intent.
    let sharp = e.gaze == Gaze::Sharp;
    let white = m.positions.len();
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
    f.panel(m, [0xfffbeb, 0xded6e0], [x(0.), x(1.)], 0.009, |t| {
        [low(t), top(t)]
    });
    m.finish(white, super::Layer::Eye);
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
    f.panel(m, [0x160f24, lash], [x(-0.04), x(outer)], 0.035, |t| {
        let a = t * (outer + 0.04) - 0.04;
        let q = top(a.min(0.897)) + (a - 0.897).max(0.) * lid.wing;
        let w = (0.024 * t + 0.006) * (1. - ((t - 0.79).max(0.) / 0.21).powi(2)).max(0.);
        [q - w * 0.43, q + w * 0.57]
    });
    m.finish(upper, super::Layer::Lash);
    let lower = m.positions.len();
    f.panel(m, [lash, lash], [x(0.82), x(1.112)], 0.031, |t| {
        let u = 0.82 + 0.292 * t;
        let q = low(u);
        [q - 0.004, q + 0.086 * t * (1. - t)]
    });
    f.panel(m, [fold, lash], [x(0.39), x(1.)], 0.017, |t| {
        let q = low(0.39 + 0.61 * t);
        [q - 0.008 * t, q + 0.007 * t]
    });
    m.finish(lower, super::Layer::Eye);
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

pub(super) fn nose(m: &mut Figure, d: &Design, f: &Face) {
    let skin = d.skin;
    let rows = [
        (2.876, 0.023, 0.0),
        (2.899, 0.047, 0.029),
        (2.921, 0.05, 0.068),
        (2.936, 0.046, 0.067),
        (2.994, 0.043, 0.034),
        (3.052, 0.051, 0.012),
        (3.114, 0.068, 0.0),
    ];
    let start = m.positions.len();
    m.fabric(8, rows.len() - 1, false, |i, j| {
        let (y, w, h) = rows[j];
        let t = (i as f32 - 4.) * 0.25;
        let x = t * w;
        let z = f.base(x, y) + h * (1. - t.abs()).powf(1.4) - 0.001;
        let shade = if j == 1 {
            0.54
        } else if j == 0 {
            0.28
        } else if i > 4 {
            0.134
        } else {
            0.
        };
        let c = mix(skin, 0x842a32, shade * (1. - t.abs()));
        Stitch::new(v(x, y, z), H, c)
    });
    for (j, n) in m.normals[start..].iter_mut().enumerate() {
        let normal = super::Vec3::from_array(*n);
        let strength = match j / 9 {
            1 => 0.59,
            2 | 3 => 0.37,
            _ => 0.14,
        };
        *n = v(0., 0.075, 1.)
            .lerp(normal, strength)
            .normalize()
            .to_array();
    }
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
