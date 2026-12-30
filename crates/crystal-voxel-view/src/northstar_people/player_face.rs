//! Fit the trainer's chin, lashes and fringe to the same curved portrait
//! surface used by the rest of the cast.
use super::super::player::color;
use super::Layer;
use super::sculpt::{arc, lock, pigment, side, sweep, vertex};
use super::{Design, Expression, Face, Figure, GOLD, Gaze, Hair, Hat, INK, Mouth, Vec3, mix, v};
use crystal_render_api::{PlayerExpression, PlayerEyes, PlayerMarks, PlayerStyle};

pub(super) fn portrait(f: &mut Face, e: &mut Expression, d: &Design, style: PlayerStyle) {
    // The point of the chin turns forward below the lower lip, then sweeps
    // back under the jaw. The temples still match the cast's hat and ears.
    let breadth = if d.width > 1.08 {
        0.034
    } else if d.female {
        -0.017
    } else {
        0.
    };
    f.rows[..7].copy_from_slice(&[
        [2.605, 0.097, 0.144, 0.154],
        [2.631, 0.152 + breadth * 0.5, 0.259, 0.124],
        [2.669, 0.239 + breadth, 0.329, 0.092],
        [2.806, 0.382 + breadth, 0.433, 0.060],
        [2.872, 0.456 + breadth, 0.463, 0.042],
        [2.932, 0.485 + breadth, 0.479, 0.036],
        [3.049, 0.532 + breadth * 0.38, 0.502, 0.012],
    ]);
    f.young = false;
    f.angular = true;
    f.eye = if d.female { 3.044 } else { 3.053 };
    e.spacing = if d.female { 0.210 } else { 0.204 };
    e.iris = color(style.iris);
    (e.gaze, e.tilt) = match style.eyes {
        PlayerEyes::Open => (Gaze::Curious, 0.024),
        PlayerEyes::Soft => (Gaze::Kind, -0.008),
        PlayerEyes::Bold => (Gaze::Sharp, 0.038),
        PlayerEyes::Wink => (Gaze::Wink, 0.018),
        PlayerEyes::Happy => (Gaze::Closed, 0.003),
    };
    e.mouth = match style.expression {
        PlayerExpression::Smile => Mouth::Smirk,
        PlayerExpression::Grin => Mouth::Grin,
        PlayerExpression::Calm => Mouth::Calm,
        PlayerExpression::Focus => Mouth::Set,
        PlayerExpression::Wow => Mouth::Wonder,
    };
}

pub(super) fn tailored_sweep(d: &Design) -> bool {
    matches!(d.source, "mn_player_m" | "mn_player_f") && d.hat == Hat::Cap && d.hair == Hair::Shag
}

/// Additional locks break up the scalp silhouette and draw the part down
/// to one brow. Keep the upper tufts underneath the bill of a fitted hat.
pub(super) fn fringe(m: &mut Figure, d: &Design) {
    let c = d.hair_color;
    let dark = mix(c, INK, 0.46);
    let light = mix(
        c,
        if c & 255 > c >> 16 {
            0xb6deff
        } else {
            0xffdda1
        },
        0.25,
    );
    let covered = matches!(d.hat, Hat::Cap | Hat::Knit);
    for s in [-1., 1.] {
        // The nape stays visible during travel. Layer the locks over the
        // rear skull, with the highlight facing towards the trailing camera.
        for i in 0..3 {
            let t = i as f32;
            let x = 0.075 + t * 0.15;
            let end = match d.hair {
                Hair::Bob => 2.609,
                Hair::Shag => 2.653 + 0.082 * t,
                Hair::Crop => 2.733 + 0.076 * t,
                _ => 2.75 + 0.052 * t,
            };
            let skew = if d.hair == Hair::Shag { 0.097 } else { 0.036 };
            sweep(
                m,
                mix(dark, c, 0.51 + t * 0.18),
                side(
                    s,
                    [
                        [
                            x * 0.61,
                            if covered { 3.362 } else { 3.651 - 0.04 * t },
                            -0.262 + 0.46 * x * x,
                        ],
                        [x * 1.26, 3.101, -0.846 + 1.14 * x * x],
                        [x + skew, end, -0.391 + 0.41 * x * x],
                    ],
                ),
                [0.066, 0.193, 0.009],
                0.67,
                Vec3::NEG_Z,
            );
        }
        lock(
            m,
            dark,
            side(
                s,
                [
                    [0.43, 3.345, 0.191],
                    [0.556, 3.139, 0.221],
                    [0.484, 2.954, 0.183],
                ],
            ),
            0.079,
        );
        if matches!(d.hair, Hair::Shag | Hair::Crop | Hair::Bob) {
            for (k, w) in [(0., 0.108), (0.121, 0.079)] {
                lock(
                    m,
                    mix(dark, c, 0.63),
                    side(
                        s,
                        [
                            [0.37, 3.126 + k, -0.358],
                            [0.532, 2.951 + k, -0.373],
                            [0.639 - k, 2.882 + k, -0.303],
                        ],
                    ),
                    w,
                );
            }
        }
    }
    if d.hair == Hair::Puffs {
        // Stagger the ringlets over the short base, lowering those in
        // front of the temples. Caps expose only the small side locks.
        for s in [-1., 1.] {
            m.oval(
                super::H,
                dark,
                v(0.487 * s, 3.227, 0.174),
                v(0.097, 0.138, 0.121),
            );
        }
        if !covered {
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.;
                let (x, z) = a.sin_cos();
                let tint = [c, mix(c, light, 0.47), mix(c, dark, 0.31)][i % 3];
                m.oval(
                    super::H,
                    tint,
                    v(
                        0.449 * x,
                        3.462 + 0.037 * (3. * a).sin() - 0.061 * z,
                        0.424 * z,
                    ),
                    v(0.177, 0.164, 0.177),
                );
            }
            for (x, y, z) in [
                (-0.262, 3.643, 0.127),
                (-0.047, 3.706, 0.18),
                (0.192, 3.636, 0.105),
                (0.109, 3.633, -0.134),
                (-0.158, 3.669, -0.12),
            ] {
                m.oval(
                    super::H,
                    mix(c, light, 0.34),
                    v(x, y, z),
                    v(0.211, 0.167, 0.210),
                );
            }
        }
    }
    let direction = if matches!(d.hair, Hair::Bob | Hair::Braids | Hair::Pony) {
        -1.
    } else {
        1.
    };
    let mut curl = |col, p, w| lock(m, col, side(direction, p), w);
    if tailored_sweep(d) {
        // Sweep away from the part under the brim. Keep a smaller second
        // tip over the temple so that the two eyes have a clear outline.
        sweep(
            m,
            c,
            [
                v(0.116, 3.466, 0.381),
                v(0.058, 3.296, 0.606),
                v(-0.112, 3.145, 0.510),
            ],
            [0.071, 0.162, 0.004],
            0.57,
            Vec3::Z,
        );
        lock(
            m,
            mix(c, dark, 0.34),
            [
                v(0.064, 3.468, 0.390),
                v(0.156, 3.296, 0.569),
                v(0.240, 3.211, 0.467),
            ],
            0.092,
        );
        super::super::authored_wardrobe::sweep_fringe(m, d.hair_color);
        return;
    }
    if covered {
        // Separate the wisps at the temples from the dark shadow cast by the cap.
        curl(
            c,
            [
                [-0.212, 3.409, 0.391],
                [-0.333, 3.281, 0.498],
                [-0.449, 3.123, 0.315],
            ],
            0.086,
        );
        curl(
            dark,
            [
                [0.276, 3.377, 0.326],
                [0.402, 3.237, 0.378],
                [0.435, 3.069, 0.268],
            ],
            0.066,
        );
        return;
    }
    match d.hair {
        Hair::Shag => {
            curl(
                c,
                [
                    [-0.287, 3.531, 0.158],
                    [-0.259, 3.883, 0.082],
                    [0.328, 3.924, -0.083],
                ],
                0.182,
            );
            curl(
                dark,
                [
                    [0.025, 3.539, 0.053],
                    [0.311, 3.715, 0.099],
                    [0.621, 3.754, -0.073],
                ],
                0.136,
            );
            curl(
                c,
                [
                    [-0.177, 3.683, 0.302],
                    [0.102, 3.762, 0.389],
                    [0.531, 3.446, 0.303],
                ],
                0.188,
            );
            curl(
                light,
                [
                    [-0.31, 3.566, 0.319],
                    [-0.188, 3.755, 0.425],
                    [0.239, 3.651, 0.438],
                ],
                0.074,
            );
            curl(
                c,
                [
                    [-0.195, 3.625, 0.396],
                    [0.112, 3.481, 0.683],
                    [-0.091, 3.116, 0.513],
                ],
                0.156,
            );
            curl(
                dark,
                [
                    [0.123, 3.596, 0.361],
                    [0.278, 3.398, 0.562],
                    [0.164, 3.207, 0.472],
                ],
                0.083,
            );
        }
        Hair::Crop => {
            for (j, x) in [-0.369, -0.198, -0.035, 0.139, 0.294]
                .into_iter()
                .enumerate()
            {
                let h = 3.712 - 1.31 * x * x;
                curl(
                    [dark, c, light, c, dark][j],
                    [
                        [x - 0.103, h - 0.229, 0.258],
                        [x - 0.061, h + 0.079, 0.362],
                        [x + 0.239, h + 0.132, 0.059],
                    ],
                    0.133,
                );
                curl(
                    c,
                    [
                        [x - 0.053, h - 0.171, 0.331],
                        [x - 0.091, 3.448, 0.629 - x * x],
                        [x + 0.104, 3.201 - 0.13 * x, 0.487 - x * x],
                    ],
                    0.123,
                );
            }
        }
        Hair::Puffs => {
            for s in [-1., 1.] {
                for (x, y, z) in [
                    (0.328, 3.537, 0.194),
                    (0.411, 3.387, 0.043),
                    (0.119, 3.636, 0.158),
                ] {
                    curl(
                        c,
                        [
                            [s * x, y - 0.21, z],
                            [s * (x + 0.125), y + 0.186, z + 0.273],
                            [s * (x + 0.228), y - 0.155, z + 0.138],
                        ],
                        0.162,
                    );
                }
            }
            curl(
                light,
                [
                    [0.074, 3.632, 0.345],
                    [-0.419, 3.575, 0.647],
                    [-0.159, 3.253, 0.521],
                ],
                0.105,
            );
        }
        Hair::Pony | Hair::Braids | Hair::Bob => {
            let point = match d.hair {
                Hair::Pony => 0.029,
                Hair::Braids => 0.237,
                _ => 0.386,
            };
            curl(
                dark,
                [
                    [-0.126, 3.651, 0.227],
                    [0.137, 3.516, 0.592],
                    [point, 3.099, 0.485 - point * point],
                ],
                0.148,
            );
            curl(
                c,
                [
                    [-0.164, 3.682, 0.217],
                    [0.123, 3.527, 0.639],
                    [point - 0.049, 3.161, 0.521 - point * point],
                ],
                0.127,
            );
            curl(
                c,
                [
                    [-0.043, 3.635, 0.24],
                    [-0.582, 3.478, 0.531],
                    [-0.533, 2.918, 0.237],
                ],
                0.133,
            );
            curl(
                light,
                [
                    [-0.053, 3.71, 0.184],
                    [-0.422, 3.651, 0.461],
                    [-0.5, 3.272, 0.344],
                ],
                0.063,
            );
        }
        _ => {}
    }
    if d.hair == Hair::Pony {
        let locks = m.positions.len();
        for s in [-1., 1.] {
            sweep(
                m,
                c,
                side(
                    s,
                    [
                        [0.032, 3.524, -0.513],
                        [0.333, 3.327, -1.032],
                        [0.376, 2.62, -0.777],
                    ],
                ),
                [0.074, 0.198, 0.003],
                0.68,
                Vec3::X,
            );
        }
        m.finish(locks, Layer::TiedHair);
    }
}

pub(super) fn paint(m: &mut Figure, d: &Design, f: &Face, side: f32, mark: PlayerMarks) {
    match mark {
        PlayerMarks::Stripe => {
            f.panel(m, [d.accent; 2], [0.276 * side, 0.397 * side], 0.012, |t| {
                [2.841 + t * 0.070, 2.876 + t * 0.056]
            });
        }
        PlayerMarks::Star if side > 0. => {
            // The narrow points are inlaid on the skin like the cast's freckles.
            let fill = [GOLD, 0xfff3bd];
            f.panel(m, fill, [0.275, 0.389], 0.012, |t| {
                let a = (t * 2. - 1.).abs();
                [2.820 + 0.059 * a, 2.880 + 0.006 * a]
            });
            f.panel(m, fill, [0.295, 0.369], 0.013, |t| {
                let a = (t * 2. - 1.).abs();
                [2.838 - 0.019 * a, 2.921 - 0.10 * a]
            });
        }
        _ => {}
    }
}

pub(super) fn visor(m: &mut Figure, d: &Design, f: &Face) {
    let y = f.eye;
    for (w, h, z, c) in [
        (0.518, 0.147, 0.094, [d.accent; 2]),
        (0.488, 0.116, 0.103, [0x195b75, INK]),
    ] {
        f.panel(m, c, [-w, w], z, |t| {
            let x = (t * 2. - 1.).abs();
            [
                y - h * (1. - x.powi(6) * 0.51),
                y + h * (1. - x.powi(8) * 0.28),
            ]
        });
    }
    f.panel(m, [0xacfcff; 2], [-0.37, -0.093], 0.116, |t| {
        [y + 0.049 + t * 0.022, y + 0.061 + t * 0.021]
    });
    for s in [-1., 1.] {
        arc(
            m,
            d.accent,
            [
                v(0.502 * s, y, 0.308),
                v(0.556 * s, y + 0.036, 0.21),
                v(0.546 * s, y + 0.035, 0.036),
            ],
            0.038,
        );
    }
}

/// Fill the native square frame using its own contour, tilted with the temple.
pub(super) fn lens(m: &mut Figure, point: impl Fn(usize) -> Vec3, s: f32) {
    let start = m.positions.len() as u32;
    let normal = v(s * 0.236, 0., 1.).normalize();
    for i in 0..20 {
        let p = point(i);
        let tint = ((p.y - 2.875) / 0.302).clamp(0., 1.);
        vertex(m, p, normal, pigment(mix(0x17234a, 0x457086, tint)));
        if i >= 2 {
            let k = start + i as u32;
            m.indices.extend(if s > 0. {
                [start, k - 1, k]
            } else {
                [start, k, k - 1]
            });
        }
    }
    let a = point(7).lerp(point(17), 0.18) + normal * 0.006;
    let b = point(9).lerp(point(19), 0.18) + normal * 0.006;
    m.line(super::H, 0xc8f3fc, a, b, 0.008);
}
