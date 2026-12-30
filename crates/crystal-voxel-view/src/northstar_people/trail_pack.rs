//! Soft packs modeled around the chest bone. The cap, bellows and leather
//! facing share one yoke above the pocket. The harness stays on the coat.
use super::super::surface::Stitch;
use super::{C, Design, Figure, GOLD, INK, Mark, Quat, Ring, WHITE, shade, v};

pub(super) fn pack(m: &mut Figure, d: &Design) {
    let hiker = d.source == "mn_portrait_hiker";
    let canvas = if d.mark == Mark::Pack {
        d.accent
    } else {
        0x975630
    };
    let tape = if d.mark == Mark::Pack {
        0x392834
    } else {
        0x472b22
    };
    let bottom = shade(canvas, 0.64);
    let top = shade(canvas, 1.14);
    let panel = |m: &mut Figure, color: u32, rows: &[(f32, f32, f32, f32)]| {
        let section: Vec<_> = rows
            .iter()
            .map(|&(y, w, z, depth)| Ring::at(C, v(0., y, z), w, depth))
            .collect();
        m.loft(color, Quat::IDENTITY, 16, 0.51, &section);
    };
    if matches!(d.source, "mn_player_m" | "mn_player_f") {
        super::super::authored_wardrobe::pack(m, canvas, tape);
    } else {
        panel(
            m,
            canvas,
            &[
                (1.434, 0.309, -0.405, 0.19),
                (1.487, 0.385, -0.411, 0.225),
                (1.655, 0.396, -0.414, 0.231),
                (2.144, 0.375, -0.417, 0.225),
                (2.311, 0.332, -0.391, 0.198),
                (2.371, 0.251, -0.386, 0.159),
            ],
        );
        panel(
            m,
            tape,
            &[
                (1.429, 0.311, -0.409, 0.193),
                (1.469, 0.389, -0.411, 0.223),
                (1.524, 0.398, -0.415, 0.236),
            ],
        );
        panel(
            m,
            bottom,
            &[
                (1.558, 0.29, -0.631, 0.08),
                (1.61, 0.347, -0.632, 0.105),
                (1.899, 0.326, -0.631, 0.112),
                (1.94, 0.303, -0.631, 0.079),
            ],
        );
        panel(
            m,
            top,
            &[
                (1.889, 0.319, -0.636, 0.108),
                (1.923, 0.346, -0.632, 0.122),
                (2.025, 0.358, -0.611, 0.113),
                (2.076, 0.344, -0.592, 0.092),
            ],
        );
        // Separate raised seam under the folded rain hood.
        panel(
            m,
            shade(canvas, 0.6),
            &[
                (2.049, 0.368, -0.445, 0.229),
                (2.091, 0.396, -0.449, 0.249),
                (2.145, 0.399, -0.441, 0.242),
            ],
        );
        panel(
            m,
            top,
            &[
                (2.101, 0.396, -0.449, 0.251),
                (2.158, 0.402, -0.445, 0.249),
                (2.336, 0.351, -0.41, 0.211),
                (2.402, 0.289, -0.39, 0.17),
            ],
        );
    }
    if !hiker {
        m.line(
            C,
            tape,
            v(-0.105, 2.438, -0.413),
            v(0.105, 2.438, -0.413),
            0.027,
        );
    }
    for s in [-1., 1.] {
        let x = 0.217 * s;
        if !hiker {
            m.line(
                C,
                tape,
                v(0.104 * s, 2.439, -0.413),
                v(0.115 * s, 2.358, -0.415),
                0.024,
            );
        }
        // Each fastening conforms to the flap so it reads from the side as well.
        let tape_rows = [
            (1.583, -0.724),
            (1.661, -0.746),
            (1.885, -0.753),
            (1.946, -0.761),
            (2.024, -0.729),
            (2.119, -0.697),
            (2.206, -0.691),
            (2.349, -0.609),
        ];
        m.fabric(5, tape_rows.len() - 1, true, |i, j| {
            let (y, z) = tape_rows[j];
            let u = [-1., -0.91, -0.33, 0.33, 0.91, 1.][i];
            let depth = if i == 0 || i == 5 { 0.058 } else { 0. };
            let light = [0.75, 1.67, 1., 1., 1.67, 0.75][i];
            Stitch::new(v(x + u * 0.0375, y, z + depth), C, tape).lit(light)
        });
        let buckle = v(x, 1.824, -0.761);
        m.block(C, GOLD, buckle, v(0.061, 0.062, 0.017));
        m.block(C, tape, buckle + v(0., 0., -0.022), v(0.038, 0.031, 0.01));
        m.block(
            C,
            WHITE,
            buckle + v(0., 0.026, -0.034),
            v(0.041, 0.008, 0.008),
        );
        m.block(
            C,
            canvas,
            v(s * 0.375, 1.796, -0.413),
            v(0.078, 0.171, 0.165),
        );
        m.block(
            C,
            bottom,
            v(s * 0.378, 1.951, -0.409),
            v(0.084, 0.042, 0.17),
        );
    }
    // Four points, with a split highlight worked in contrasting thread.
    for (width, height, z, col) in [
        (0.128, 0.027, -0.755, WHITE),
        (0.031, 0.142, -0.76, WHITE),
        (0.064, 0.024, -0.766, GOLD),
    ] {
        m.fabric(2, 2, true, |i, j| {
            let w = if j == 1 { width } else { 0.002 };
            Stitch::new(
                v((i as f32 - 1.) * w, 1.793 + (j as f32 - 1.) * height, z),
                C,
                col,
            )
        });
    }
    if hiker {
        let q = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2);
        let wrap = |m: &mut Figure, c: u32, lo: f32, hi: f32, r: f32| {
            m.loft(
                c,
                q,
                14,
                1.,
                &[lo, hi].map(|x| Ring::at(C, v(x, 2.417, -0.48), r, r)),
            );
        };
        wrap(m, 0x8eb49e, -0.567, 0.567, 0.17);
        for s in [-1., 1.] {
            wrap(m, INK, s * 0.303 - 0.04, s * 0.303 + 0.04, 0.181);
            wrap(m, 0x426b62, s * 0.571 - 0.004, s * 0.571 + 0.004, 0.147);
            wrap(m, 0xa9d1ad, s * 0.58 - 0.006, s * 0.58 + 0.006, 0.099);
        }
    }
}
