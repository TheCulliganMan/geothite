//! Weighted hair masses, pointed locks and narrow highlights. The foremost
//! sections are silhouettes traced in the portrait plane. Rear tufts use the
//! same curves with their normals facing the nape.
use super::super::surface::Stitch;
use super::sculpt::{lock, side, sweep};
use super::{Design, Figure, H, Hair, Hat, INK, Mark, Quat, Vec3, mix, v};

fn strand(m: &mut Figure, c: u32, xyz: [[f32; 3]; 3], w: f32) {
    lock(m, c, xyz.map(Vec3::from_array), w);
}
// The exposed forelocks in the battle portraits sweep against the
// direction of the body. Grouped tips give each part a different rhythm.
fn portrait_fringe(m: &mut Figure, d: &Design) -> bool {
    let c = d.hair_color;
    let dark = mix(c, 0x130c29, 0.42);
    let rim = mix(c, 0xffcd9c, 0.12);
    let locks: &[(u32, f32, [[f32; 3]; 3])] = match d.source {
        "mn_elite_fern" => &[
            (
                c,
                0.154,
                [
                    [-0.141, 3.595, 0.29],
                    [0.183, 3.804, 0.296],
                    [0.421, 3.633, 0.114],
                ],
            ),
            (
                c,
                0.162,
                [
                    [-0.123, 3.554, 0.34],
                    [-0.331, 3.746, 0.18],
                    [-0.58, 3.284, 0.067],
                ],
            ),
            (
                dark,
                0.19,
                [
                    [-0.135, 3.583, 0.24],
                    [-0.625, 3.61, 0.338],
                    [-0.579, 3.009, 0.205],
                ],
            ),
            (
                c,
                0.168,
                [
                    [-0.081, 3.608, 0.272],
                    [-0.567, 3.63, 0.422],
                    [-0.53, 3.088, 0.333],
                ],
            ),
            (
                rim,
                0.116,
                [
                    [-0.073, 3.627, 0.293],
                    [-0.441, 3.548, 0.441],
                    [-0.391, 3.117, 0.405],
                ],
            ),
            (
                c,
                0.141,
                [
                    [-0.077, 3.632, 0.328],
                    [-0.319, 3.52, 0.481],
                    [-0.275, 3.239, 0.446],
                ],
            ),
            (
                dark,
                0.174,
                [
                    [-0.154, 3.636, 0.207],
                    [0.091, 3.556, 0.567],
                    [0.468, 3.161, 0.271],
                ],
            ),
            (
                c,
                0.172,
                [
                    [-0.155, 3.576, 0.322],
                    [0.064, 3.638, 0.513],
                    [0.469, 3.207, 0.328],
                ],
            ),
            (
                rim,
                0.112,
                [
                    [-0.182, 3.557, 0.326],
                    [0.083, 3.425, 0.579],
                    [0.359, 3.326, 0.394],
                ],
            ),
            (
                c,
                0.161,
                [
                    [-0.139, 3.672, 0.22],
                    [0.187, 3.805, 0.21],
                    [0.516, 3.19, 0.175],
                ],
            ),
            (
                c,
                0.117,
                [
                    [0.323, 3.512, 0.312],
                    [0.558, 3.327, 0.188],
                    [0.44, 2.98, 0.212],
                ],
            ),
        ],
        "mn_leader_torven" | "mn_leader_norek" | "mn_portrait_hiker" => &[
            (
                dark,
                0.113,
                [
                    [-0.296, 3.39, 0.347],
                    [-0.52, 3.363, 0.248],
                    [-0.514, 3.152, 0.188],
                ],
            ),
            (
                c,
                0.121,
                [
                    [0.337, 3.336, 0.32],
                    [0.547, 3.334, 0.271],
                    [0.495, 3.063, 0.196],
                ],
            ),
            (
                c,
                0.137,
                [
                    [0.108, 3.403, 0.4],
                    [-0.153, 3.31, 0.484],
                    [-0.321, 3.298, 0.387],
                ],
            ),
            (
                c,
                0.11,
                [
                    [0.211, 3.393, 0.376],
                    [0.188, 3.293, 0.448],
                    [0.304, 3.252, 0.391],
                ],
            ),
        ],
        "mn_leader_saven" => &[
            (
                c,
                0.178,
                [
                    [0.116, 3.602, 0.208],
                    [-0.385, 3.506, 0.41],
                    [-0.697, 3.28, 0.18],
                ],
            ),
            (
                rim,
                0.143,
                [
                    [0.081, 3.574, 0.313],
                    [-0.429, 3.443, 0.502],
                    [-0.49, 3.01, 0.244],
                ],
            ),
            (
                c,
                0.142,
                [
                    [0.151, 3.587, 0.411],
                    [-0.055, 3.384, 0.519],
                    [-0.243, 3.258, 0.466],
                ],
            ),
            (
                c,
                0.157,
                [
                    [0.14, 3.613, 0.323],
                    [0.201, 3.365, 0.481],
                    [0.569, 3.099, 0.152],
                ],
            ),
            (
                c,
                0.087,
                [
                    [0.228, 3.493, 0.355],
                    [0.407, 3.323, 0.401],
                    [0.386, 3.12, 0.372],
                ],
            ),
            (
                c,
                0.176,
                [
                    [-0.18, 3.581, 0.206],
                    [-0.589, 3.42, 0.19],
                    [-0.796, 3.673, 0.123],
                ],
            ),
        ],
        "mn_casey" => &[
            (
                c,
                0.194,
                [
                    [-0.241, 3.578, 0.285],
                    [0.128, 3.592, 0.543],
                    [0.506, 3.755, 0.153],
                ],
            ),
            (
                rim,
                0.145,
                [
                    [-0.261, 3.526, 0.336],
                    [0.072, 3.461, 0.606],
                    [0.391, 3.72, 0.294],
                ],
            ),
            (
                c,
                0.149,
                [
                    [-0.07, 3.52, 0.25],
                    [-0.4, 3.453, 0.541],
                    [-0.653, 3.294, 0.249],
                ],
            ),
            (
                c,
                0.17,
                [
                    [-0.238, 3.547, 0.247],
                    [0.075, 3.325, 0.516],
                    [0.535, 3.622, 0.362],
                ],
            ),
            (
                rim,
                0.129,
                [
                    [-0.3, 3.514, 0.283],
                    [-0.056, 3.234, 0.572],
                    [0.447, 3.476, 0.384],
                ],
            ),
            (
                c,
                0.103,
                [
                    [-0.316, 3.512, 0.281],
                    [-0.179, 3.314, 0.547],
                    [0.084, 3.173, 0.477],
                ],
            ),
            (
                c,
                0.115,
                [
                    [0.37, 3.548, 0.29],
                    [0.463, 3.268, 0.24],
                    [0.496, 3.021, 0.245],
                ],
            ),
            (
                c,
                0.142,
                [
                    [-0.016, 3.574, 0.258],
                    [0.492, 3.58, 0.402],
                    [0.71, 3.761, 0.054],
                ],
            ),
        ],
        "mn_rival_reed" => &[
            (
                c,
                0.172,
                [
                    [0.281, 3.545, 0.319],
                    [-0.12, 3.608, 0.569],
                    [-0.519, 3.592, 0.342],
                ],
            ),
            (
                c,
                0.174,
                [
                    [0.158, 3.548, 0.346],
                    [0.076, 3.483, 0.517],
                    [-0.473, 3.424, 0.449],
                ],
            ),
            (
                c,
                0.192,
                [
                    [-0.072, 3.582, 0.314],
                    [-0.595, 3.348, 0.266],
                    [-0.68, 3.021, 0.051],
                ],
            ),
            (
                rim,
                0.141,
                [
                    [0.06, 3.591, 0.373],
                    [0.357, 3.316, 0.486],
                    [0.652, 3.314, 0.15],
                ],
            ),
            (
                c,
                0.162,
                [
                    [0.121, 3.553, 0.29],
                    [0.372, 3.429, 0.47],
                    [0.445, 3.005, 0.271],
                ],
            ),
            (
                c,
                0.173,
                [
                    [-0.11, 3.555, 0.319],
                    [0.183, 3.331, 0.457],
                    [0.247, 3.437, 0.466],
                ],
            ),
            (
                c,
                0.13,
                [
                    [-0.123, 3.61, 0.319],
                    [-0.434, 3.335, 0.461],
                    [-0.308, 3.115, 0.395],
                ],
            ),
            (
                rim,
                0.106,
                [
                    [0.029, 3.571, 0.368],
                    [-0.131, 3.454, 0.591],
                    [-0.097, 3.252, 0.505],
                ],
            ),
        ],
        // Voss' native portrait has slick charcoal hair swept back from
        // his eyes, with a single silver stripe. Veil's loose fringe is
        // the opposite silhouette; never recycle it for the captain.
        "mn_portrait_ice_enforcer" => &[
            (
                0x222938,
                0.155,
                [[-0.43, 3.42, 0.34], [-0.21, 3.68, 0.39], [0.39, 3.59, 0.04]],
            ),
            (
                0x41485c,
                0.123,
                [
                    [-0.32, 3.44, 0.455],
                    [-0.04, 3.64, 0.43],
                    [0.39, 3.58, 0.13],
                ],
            ),
            (
                0x222938,
                0.131,
                [[-0.11, 3.46, 0.49], [0.23, 3.60, 0.42], [0.46, 3.54, 0.04]],
            ),
            (
                0x8a96ac,
                0.057,
                [[-0.39, 3.49, 0.38], [-0.17, 3.67, 0.41], [0.34, 3.63, 0.17]],
            ),
            (
                0x41485c,
                0.105,
                [[0.32, 3.52, 0.36], [0.46, 3.42, 0.20], [0.51, 3.20, 0.11]],
            ),
            (
                0x222938,
                0.087,
                [
                    [-0.43, 3.43, 0.26],
                    [-0.52, 3.31, 0.13],
                    [-0.50, 3.15, 0.03],
                ],
            ),
        ],
        "mn_elite_veil" => &[
            (
                c,
                0.186,
                [
                    [0.175, 3.491, 0.325],
                    [-0.27, 3.582, 0.458],
                    [-0.511, 3.052, 0.23],
                ],
            ),
            (
                c,
                0.138,
                [
                    [0.091, 3.521, 0.399],
                    [-0.147, 3.472, 0.54],
                    [-0.316, 3.231, 0.402],
                ],
            ),
            (
                c,
                0.15,
                [
                    [0.123, 3.527, 0.329],
                    [0.342, 3.483, 0.426],
                    [0.436, 3.147, 0.316],
                ],
            ),
            (
                rim,
                0.096,
                [
                    [0.21, 3.498, 0.342],
                    [0.367, 3.314, 0.391],
                    [0.483, 3.272, 0.289],
                ],
            ),
            (
                c,
                0.099,
                [
                    [0.081, 3.671, 0.2],
                    [-0.283, 3.552, 0.42],
                    [-0.382, 3.562, 0.412],
                ],
            ),
        ],
        _ => return false,
    };
    for &(color, width, points) in locks {
        strand(m, color, points, width);
    }
    true
}

fn varel(m: &mut Figure, c: u32) {
    // The fringe is a fan of broad swept planes. Each lock runs between two
    // independently drawn contour curves, with a dark return under its lip.
    let ink = 0x100e26;
    let shadow = mix(c, ink, 0.55);
    let light = mix(c, 0x59bdd5, 0.72);
    // Tuck a dark inner layer under the flipped ends. This closes the
    // silhouette behind the ear when viewed along the cheek in profile.
    let lining = [
        (2.627, 0.184, 0.101, -0.304),
        (2.699, 0.359, 0.179, -0.273),
        (2.819, 0.438, 0.242, -0.243),
        (2.981, 0.488, 0.265, -0.222),
        (3.240, 0.419, 0.235, -0.227),
    ]
    .map(|(y, x, z, center)| super::Ring::at(H, v(0., y, center), x, z));
    m.loft(shadow, Quat::IDENTITY, 20, 0.98, &lining);
    let mut cut =
        |reverse: bool, base: u32, depth: f32, shine: f32, a: [[f32; 3]; 4], b: [[f32; 3]; 4]| {
            let profile = [
                (0., 0., 0.05),
                (0.045, 0.29, 0.49),
                (0.19, 0.83, 0.96),
                (0.241, 0.902, 1.),
                (0.268, 0.93, 1.),
                (0.339, 0.97, 0.94),
                (0.668, 0.75, 0.92),
                (0.915, 0.39, 0.64),
                (0.966, 0.22, 0.19),
                (1., 0., 0.04),
                (0.885, -0.54, 0.13),
                (0.551, -1., 0.23),
                (0.145, -0.651, 0.22),
                (0., 0., 0.05),
            ];
            let a = a.map(Vec3::from_array);
            let b = b.map(Vec3::from_array);
            m.fabric(profile.len() - 1, 16, reverse, |i, j| {
                let t = j as f32 / 16.;
                let u = 1. - t;
                let curve = |p: [Vec3; 4]| {
                    p[0] * u.powi(3) + 3. * u * t * (p[1] * u + p[2] * t) + p[3] * t.powi(3)
                };
                let (w, r, dye) = profile[i];
                let center = curve(a).lerp(curve(b), w);
                let normal =
                    v(0.83 * center.x, 0.19 * (center.y - 3.28), a[0].z.signum()).normalize();
                let p = center + normal * r * depth * (0.533 * u + 3. * t * u + 0.009);
                let color = mix(ink, base, dye);
                let line = match (i, j) {
                    (4, 5) | (4, 8) => 0.39,
                    (4, 6) | (4, 7) => 0.79,
                    (3, 6) | (3, 7) | (5, 7) => 0.24,
                    (4, 10) | (4, 11) => 0.35,
                    _ => 0.,
                };
                Stitch::new(p, H, mix(color, light, shine * line))
            });
        };
    // The underlayer picks up the nape in back view. Each side tucks
    // inward first, then flares beyond the ear above a split tip.
    for s in [-1., 1.] {
        let rail = |points: [[f32; 3]; 4]| points.map(|[x, y, z]| [s * x, y, z]);
        cut(
            s > 0.,
            mix(c, ink, 0.11),
            0.097,
            0.36,
            rail([
                [0.097, 3.682, -0.143],
                [0.648, 3.623, -0.244],
                [0.537, 3.18, -0.203],
                [0.707, 2.878 + 0.04 * s, -0.18],
            ]),
            rail([
                [0.05, 3.62, -0.193],
                [0.445, 3.391, -0.601],
                [0.348, 2.803, -0.434],
                [0.705, 2.88 + 0.04 * s, -0.187],
            ]),
        );
        cut(
            s > 0.,
            mix(c, 0x29627e, 0.146),
            0.124,
            0.42,
            rail([
                [0.053, 3.726, -0.143],
                [0.564, 3.646, -0.465],
                [0.581, 3.172, -0.451],
                [0.441, 2.741 + 0.048 * s, -0.388],
            ]),
            rail([
                [0.007, 3.647, -0.277],
                [0.048, 3.405, -0.784],
                [0.116, 2.862, -0.719],
                [0.437, 2.745 + 0.048 * s, -0.393],
            ]),
        );
    }
    cut(
        true,
        mix(c, 0x266789, 0.1),
        0.105,
        0.5,
        [
            [0.149, 3.758, -0.018],
            [0.396, 3.704, -0.637],
            [0.287, 3.018, -0.877],
            [-0.27, 2.708, -0.46],
        ],
        [
            [-0.075, 3.687, -0.274],
            [-0.198, 3.409, -0.762],
            [-0.426, 3.015, -0.745],
            [-0.273, 2.713, -0.456],
        ],
    );
    // Back-combed jawline, tucked behind the earring.
    cut(
        true,
        shadow,
        0.112,
        0.14,
        [
            [0.044, 3.62, 0.04],
            [-0.59, 3.61, -0.184],
            [-0.72, 3.006, -0.151],
            [-0.491, 2.777, -0.11],
        ],
        [
            [0.04, 3.57, 0.188],
            [-0.371, 3.68, 0.416],
            [-0.432, 3.03, 0.28],
            [-0.486, 2.78, -0.11],
        ],
    );
    cut(
        false,
        c,
        0.095,
        0.09,
        [
            [0.183, 3.665, 0.052],
            [0.537, 3.649, -0.176],
            [0.722, 3.034, -0.189],
            [0.441, 2.76, -0.106],
        ],
        [
            [0.172, 3.525, 0.168],
            [0.432, 3.566, 0.264],
            [0.47, 3.061, 0.215],
            [0.439, 2.764, -0.104],
        ],
    );
    // Part above the right brow. A narrow dark lock turns under the main curl.
    cut(
        false,
        shadow,
        0.092,
        0.15,
        [
            [0.16, 3.64, 0.237],
            [0.393, 3.525, 0.263],
            [0.605, 3.35, 0.166],
            [0.463, 2.961, 0.241],
        ],
        [
            [0.113, 3.536, 0.294],
            [0.171, 3.283, 0.523],
            [0.471, 3.271, 0.334],
            [0.461, 2.966, 0.241],
        ],
    );
    cut(
        false,
        mix(c, 0x286580, 0.28),
        0.099,
        0.89,
        [
            [0.107, 3.691, 0.211],
            [0.474, 3.739, 0.225],
            [0.71, 3.328, 0.109],
            [0.631, 3.029, -0.008],
        ],
        [
            [0.097, 3.597, 0.422],
            [0.12, 3.317, 0.636],
            [0.647, 3.304, 0.362],
            [0.629, 3.021, 0.006],
        ],
    );
    // Broken outer edge, with a single high kick behind the left temple.
    cut(
        true,
        c,
        0.114,
        0.41,
        [
            [0.097, 3.704, 0.103],
            [-0.248, 3.742, 0.185],
            [-0.43, 3.334, 0.241],
            [-0.599, 3.61, 0.123],
        ],
        [
            [0.122, 3.502, 0.227],
            [-0.109, 3.143, 0.482],
            [-0.64, 2.893, 0.242],
            [-0.597, 3.607, 0.128],
        ],
    );
    cut(
        true,
        shadow,
        0.114,
        0.19,
        [
            [0.007, 3.586, 0.182],
            [-0.362, 3.682, 0.205],
            [-0.821, 3.214, 0.143],
            [-0.583, 2.804, 0.141],
        ],
        [
            [-0.061, 3.338, 0.424],
            [-0.364, 3.253, 0.457],
            [-0.484, 3.012, 0.287],
            [-0.58, 2.809, 0.147],
        ],
    );
    cut(
        true,
        c,
        0.089,
        0.23,
        [
            [0.093, 3.545, 0.372],
            [-0.278, 3.473, 0.461],
            [-0.64, 3.317, 0.229],
            [-0.735, 3.314, 0.201],
        ],
        [
            [0.108, 3.393, 0.465],
            [-0.1, 3.155, 0.548],
            [-0.524, 3.046, 0.308],
            [-0.733, 3.306, 0.211],
        ],
    );
    // Broad diagonal fringe crosses the temple, finishing below the cheek.
    cut(
        true,
        mix(c, 0x256580, 0.38),
        0.103,
        1.,
        [
            [0.165, 3.765, 0.123],
            [-0.197, 3.844, 0.316],
            [-0.423, 3.36, 0.617],
            [-0.68, 3.106, 0.317],
        ],
        [
            [0.199, 3.627, 0.314],
            [0.101, 3.236, 0.795],
            [-0.324, 3.163, 0.618],
            [-0.676, 3.102, 0.324],
        ],
    );
}

fn lengths(m: &mut Figure, d: &Design, s: f32) {
    let c = d.hair_color;
    let dark = mix(c, INK, 0.31);
    let short = d.hair == Hair::Bob;
    let swept = d.source == "mn_leader_orlis";
    for j in 0..4 {
        let t = j as f32;
        let start = 0.336 + t * 0.033;
        let low = if short {
            2.68 + t * 0.058
        } else if swept {
            2.428 + t * 0.122
        } else {
            2.132 + t * 0.139
        };
        let end = if short {
            0.372 + 0.079 * t
        } else {
            0.487 + 0.105 * t
        };
        let z = -0.411 + 0.145 * t;
        lock(
            m,
            mix(dark, c, 0.12 + t * 0.28),
            side(
                s,
                [
                    [start, 3.565 - 0.039 * t, z * 0.61],
                    [0.688 + 0.029 * t, 3.025, z],
                    [end, low, z - 0.112],
                ],
            ),
            0.188,
        );
    }
    if short {
        lock(
            m,
            c,
            side(
                s,
                [
                    [0.382, 3.466, 0.226],
                    [0.645, 3.091, 0.218],
                    [0.45, 2.721, 0.14],
                ],
            ),
            0.131,
        );
    } else {
        for j in 0..3 {
            let t = j as f32;
            let p = if swept {
                3.143 - t * 0.211
            } else {
                2.943 - t * 0.277
            };
            lock(
                m,
                mix(c, INK, t * 0.10),
                side(
                    s,
                    [
                        [0.393, p + 0.353, 0.131 - t * 0.16],
                        [0.663, p - 0.058, 0.167 - t * 0.14],
                        [0.812, p + 0.106 - t * 0.102, 0.061 - t * 0.10],
                    ],
                ),
                0.145,
            );
        }
    }
}

// Beck's original field art has short woven braids beside the collar.
// A connected helical three-lobe surface keeps that silhouette, rather
// than the generic waist-length zigzag sweeps that resembled spare arms
// in the actual Route16 rear view.
fn beck_braid(m: &mut Figure, d: &Design, side_sign: f32) {
    let c = d.hair_color;
    let dark = mix(c, INK, 0.28);
    let light = mix(c, 0xffd7aa, 0.18);
    const SIDES: usize = 16;
    const LENGTH: usize = 40;
    m.fabric(SIDES, LENGTH, side_sign < 0.0, |i, j| {
        let t = j as f32 / LENGTH as f32;
        let theta = std::f32::consts::TAU * i as f32 / SIDES as f32;
        let twist = theta * 3.0 + std::f32::consts::TAU * t * 6.0;
        let lobe = (twist.cos() + 1.0) * 0.5;
        let center_x = 0.445 + 0.062 * (std::f32::consts::PI * t).sin();
        let center_y = 3.10 - 0.69 * t;
        let center_z = -0.335 - 0.112 * t;
        let radius = (0.105 - 0.037 * t) * (0.82 + 0.18 * lobe);
        let p = v(side_sign * (center_x + radius * theta.cos()),
            center_y, center_z + 0.86 * radius * theta.sin());
        let ink = mix(dark, light, 0.18 + 0.79 * lobe);
        Stitch::new(p, H, ink)
    });
    // Original rust-colored tie and a short gathered end by the collar.
    m.oval(H, d.accent, v(0.445 * side_sign, 2.405, -0.447), v(0.076, 0.052, 0.075));
    lock(m, c, side(side_sign, [[0.446, 2.405, -0.447],
        [0.458, 2.345, -0.448], [0.432, 2.282, -0.463]]), 0.061);
}

fn style(m: &mut Figure, d: &Design) {
    let c = d.hair_color;
    let dark = mix(c, INK, 0.34);
    let color = if d.mark == Mark::Spark { 0x9a37c4 } else { c };
    let tied = matches!(d.hair, Hair::Pony | Hair::Bun | Hair::Braids);
    for s in [-1., 1.] {
        match d.hair {
            Hair::Mane | Hair::Bob => lengths(m, d, s),
            Hair::Braids if d.source == "mn_var_field_ranger_wardrobe_beck" => {
                beck_braid(m, d, s);
            }
            Hair::Braids => {
                for j in 0..8 {
                    let t = j as f32;
                    let x = 0.4 + 0.237 * (0.393 * t).sin();
                    let y = 3.035 - 0.139 * t;
                    let dx = if j % 2 == 0 { 0.073 } else { -0.073 };
                    let p = side(
                        s,
                        [
                            [x - dx, y + 0.116, -0.364],
                            [x + dx, y + 0.008, -0.36],
                            [x + dx * 0.64, y - 0.10, -0.32],
                        ],
                    );
                    sweep(
                        m,
                        if j % 2 == 0 {
                            c
                        } else {
                            mix(c, 0xfcd7aa, 0.09)
                        },
                        p,
                        [0.051, 0.148 - 0.006 * t, 0.037],
                        0.81,
                        Vec3::Z,
                    );
                }
                m.oval(
                    H,
                    d.accent,
                    v(0.465 * s, 2.004, -0.334),
                    v(0.086, 0.058, 0.091),
                );
                lock(
                    m,
                    c,
                    side(
                        s,
                        [
                            [0.45, 2.005, -0.31],
                            [0.546, 1.895, -0.356],
                            [0.545, 1.783, -0.387],
                        ],
                    ),
                    0.083,
                );
            }
            Hair::Puffs => {
                let long = d.source == "mn_portrait_lass";
                for j in 0..8 {
                    let a = j as f32 * std::f32::consts::FRAC_PI_4;
                    let p = if long { 3.22 } else { 3.387 };
                    m.oval(
                        H,
                        mix(c, 0xefa7da, 0.086 + 0.07 * a.sin()),
                        v(
                            s * (0.573 + 0.139 * a.cos()),
                            p + 0.175 * a.sin(),
                            -0.194 + 0.042 * (a * 2.).sin(),
                        ),
                        v(0.155, 0.186, 0.178),
                    );
                }
                if long {
                    for j in 0..3 {
                        let t = j as f32;
                        lock(
                            m,
                            c,
                            side(
                                s,
                                [
                                    [0.594, 3.213 - t * 0.163, -0.126],
                                    [0.678, 2.757 - t * 0.134, -0.087],
                                    [0.807 - t * 0.051, 2.983 - t * 0.272, -0.184],
                                ],
                            ),
                            0.126,
                        );
                    }
                }
                for j in [-1., 1.] {
                    m.turned(
                        H,
                        d.accent,
                        v(s * (0.513 + j * 0.061), 3.479 + j * 0.057, 0.049),
                        v(0.118, 0.066, 0.055),
                        Quat::from_rotation_z(0.786 * s),
                    );
                }
                m.oval(
                    H,
                    d.trim,
                    v(0.505 * s, 3.486, 0.103),
                    v(0.048, 0.049, 0.036),
                );
            }
            _ => {}
        }
        if tied || matches!(d.hair, Hair::Shag | Hair::Crop | Hair::Hawk | Hair::Puffs) {
            let y = if tied { 2.955 } else { 3.008 };
            lock(
                m,
                dark,
                side(
                    s,
                    [
                        [0.418, 3.436, 0.199],
                        [0.549, 3.209, 0.154],
                        [0.48, y, 0.238],
                    ],
                ),
                0.094,
            );
        }
    }
    if d.hair == Hair::Bun {
        let high = matches!(d.source, "mn_portrait_firebreather" | "mn_story_ivy");
        let y = if high {
            3.796
        } else if d.source == "mn_prof_tamarack" {
            3.143
        } else {
            3.582
        };
        let z = if high { -0.162 } else { -0.537 };
        m.oval(H, c, v(0., y, z), v(0.305, 0.264, 0.274));
        for s in [-1., 1.] {
            lock(
                m,
                mix(c, 0xffe6cc, 0.113),
                side(
                    s,
                    [
                        [0.19, y - 0.194, z - 0.079],
                        [0.301, y + 0.181, z - 0.201],
                        [0.035, y + 0.248, z - 0.103],
                    ],
                ),
                0.102,
            );
        }
        m.oval(
            H,
            d.accent,
            v(0., y - 0.1, z + 0.126),
            v(0.273, 0.076, 0.168),
        );
    }
    if d.source == "mn_story_ivy" {
        // Ivy's gold hairpin peeks out beside the high chestnut knot.
        m.line(
            H,
            0xffcc4b,
            v(0.13, 3.58, -0.05),
            v(0.37, 3.77, -0.07),
            0.029,
        );
        m.oval(H, 0xffcc4b, v(0.37, 3.77, -0.07), v(0.065, 0.061, 0.055));
    }
    if d.hair == Hair::Pony {
        pony(m, d);
    }
    if d.hair == Hair::Hawk {
        for j in 0..6 {
            let a = j as f32 / 5.;
            lock(
                m,
                mix(c, 0x8e6da2, 0.19 * a),
                [
                    v(-0.036, 3.502, 0.375 - 0.72 * a),
                    v(-0.093, 3.884, 0.392 - 0.792 * a),
                    v(
                        -0.347 + 0.321 * a,
                        3.909 + 0.166 * (std::f32::consts::PI * a).sin(),
                        0.17 - 0.811 * a,
                    ),
                ],
                0.193,
            );
        }
    }
    if matches!(d.hair, Hair::Wave | Hair::Windswept | Hair::Shag)
        || matches!(d.mark, Mark::Guitar | Mark::Spark)
    {
        let uniform = matches!(d.hat, Hat::None | Hat::Band | Hat::Goggles);
        let wide = matches!(d.hair, Hair::Windswept | Hair::Wave);
        let slope = if d.source == "mn_elite_halden" {
            0.148
        } else {
            0.
        };
        let wild = matches!(
            d.source,
            "mn_rival_reed" | "mn_casey" | "mn_portrait_pokemaniac"
        );
        for s in [-1., 1.] {
            if d.mark == Mark::Spark && s > 0. {
                continue;
            }
            for i in 0..3 {
                let t = i as f32;
                let h = 3.126 + t * 0.147;
                let x = if wild {
                    0.732 + t * 0.026
                } else if wide {
                    0.743
                } else {
                    0.646
                };
                let end = if uniform {
                    h + 0.06 + 0.145 * t + slope
                } else {
                    h - 0.157
                };
                lock(
                    m,
                    mix(dark, c, 0.3 * t + 0.31),
                    side(
                        s,
                        [
                            [0.367, h + 0.095, 0.074],
                            [0.521, h - 0.029, 0.067 - 0.109 * t],
                            [x, end, -0.053 - t * 0.088],
                        ],
                    ),
                    0.169,
                );
            }
        }
        if uniform {
            // Lift the crest out of the scalp and point it into the side layers.
            let dir = if wild && d.source != "mn_rival_reed" {
                1.
            } else {
                -1.
            };
            for (x, w) in [(-0.151, 0.156), (0.023, 0.195), (0.229, 0.164)] {
                let top = if d.source == "mn_rival_reed" {
                    3.772
                } else if wild {
                    3.979
                } else {
                    3.84
                };
                lock(
                    m,
                    c,
                    side(
                        dir,
                        [
                            [x, 3.452, 0.311],
                            [x + 0.115, 3.726, 0.282],
                            [x + 0.344, top + 0.077 * (x * 16.).cos(), -0.018],
                        ],
                    ),
                    w,
                );
            }
            for i in 0..4 {
                let t = i as f32;
                let x = -0.283 + t * 0.171;
                let dir = if wild && i % 2 == 1 { 0.224 } else { -0.206 };
                lock(
                    m,
                    mix(c, 0xffc1ad, t * 0.04),
                    [
                        v(x, 3.501, 0.235),
                        v(x + dir, 3.691, 0.141 - 0.079 * t),
                        v(
                            x + dir * 1.76,
                            3.77 + 0.135 * (2.39 * t).sin() + slope,
                            -0.12 - 0.094 * t,
                        ),
                    ],
                    0.174,
                );
            }
        }
    }
    if portrait_fringe(m, d) {
        return;
    }
    // The more swept styles have an off-axis fringe with a second undercut.
    let punk = matches!(d.mark, Mark::Spark | Mark::Guitar);
    if punk
        || matches!(
            d.hair,
            Hair::Pony
                | Hair::Bob
                | Hair::Mane
                | Hair::Braids
                | Hair::Wave
                | Hair::Bun
                | Hair::Puffs
        )
    {
        let mirrored = matches!(
            d.source,
            "mn_resident_mom"
                | "mn_resident_receptionist"
                | "mn_portrait_teacher"
                | "mn_prof_tamarack"
        );
        let dir = if mirrored { -1. } else { 1. };
        let h = if d.hat == Hat::None || d.hat == Hat::Nurse {
            0.
        } else {
            -0.142
        };
        let end = if punk {
            2.969
        } else if d.hair == Hair::Wave {
            3.139
        } else {
            3.036
        };
        lock(
            m,
            c,
            side(
                dir,
                [
                    [0.036, 3.602 + h, 0.383],
                    [0.31, 3.57 + h, 0.416],
                    [0.536, 3.143, 0.133],
                ],
            ),
            0.144,
        );
        lock(
            m,
            dark,
            side(
                dir,
                [
                    [0.052, 3.61 + h, 0.348],
                    [-0.147, 3.581 + h, 0.538],
                    [-0.569, end - 0.012, 0.246],
                ],
            ),
            0.186,
        );
        lock(
            m,
            color,
            side(
                dir,
                [
                    [0.062, 3.61 + h, 0.423],
                    [-0.208, 3.569 + h, 0.535],
                    [-0.536, end, 0.364],
                ],
            ),
            0.158,
        );
        lock(
            m,
            color,
            side(
                dir,
                [
                    [0.038, 3.621 + h, 0.414],
                    [-0.106, 3.557 + h, 0.541],
                    [-0.336, end + 0.107, 0.482],
                ],
            ),
            0.143,
        );
        if h == 0. && d.hat != Hat::Nurse {
            // Forelocks turn over the forehead and break the silhouette of the part.
            let tips = match d.source {
                "mn_prof_tamarack"
                | "mn_resident_granny"
                | "mn_elite_fern"
                | "mn_resident_receptionist" => 0.352,
                "mn_resident_mom"
                | "mn_leader_orlis"
                | "mn_portrait_teacher"
                | "mn_portrait_lass" => 0.10,
                _ => -0.087,
            };
            lock(
                m,
                mix(c, INK, 0.21),
                side(
                    dir,
                    [
                        [0.033, 3.647, 0.21],
                        [0.43, 3.603, 0.371],
                        [0.508, 3.011, 0.215],
                    ],
                ),
                0.103,
            );
            lock(
                m,
                c,
                side(
                    dir,
                    [
                        [0.069, 3.645, 0.329],
                        [0.166, 3.443, 0.523],
                        [tips, 3.207, 0.489 - 0.62 * tips * tips],
                    ],
                ),
                0.111,
            );
            lock(
                m,
                color,
                side(
                    dir,
                    [
                        [0.029, 3.602, 0.311],
                        [-0.28, 3.465, 0.462],
                        [-0.215, 3.21, 0.46],
                    ],
                ),
                0.116,
            );
            if matches!(
                d.source,
                "mn_leader_orlis" | "mn_elite_fern" | "mn_portrait_lass" | "mn_portrait_beauty"
            ) {
                lock(
                    m,
                    c,
                    side(
                        dir,
                        [
                            [0.281, 3.535, 0.294],
                            [0.509, 3.24, 0.361],
                            [0.40, 2.897, 0.306],
                        ],
                    ),
                    0.102,
                );
            }
        }
        if punk {
            lock(
                m,
                color,
                side(
                    dir,
                    [
                        [-0.178, 3.481, 0.466],
                        [-0.342, 3.118, 0.527],
                        [-0.759, 3.26, 0.249],
                    ],
                ),
                0.154,
            );
            if d.mark == Mark::Spark {
                for z in [3.174, 3.277, 3.38] {
                    lock(
                        m,
                        mix(d.skin, c, 0.29),
                        [
                            [0.405, z, 0.319],
                            [0.572, z + 0.153, 0.299],
                            [0.596, z + 0.109, -0.054],
                        ]
                        .map(Vec3::from_array),
                        0.027,
                    );
                }
            }
        }
    } else if !(matches!(d.hair, Hair::Crop | Hair::Hawk) && d.hat == Hat::None) {
        let capped = !matches!(d.hat, Hat::None | Hat::Goggles | Hat::Band);
        let h = if capped { -0.142 } else { 0. };
        for i in 0..5 {
            let t = i as f32;
            let x = -0.347 + t * 0.171;
            let sway = if d.hair == Hair::Crop {
                -0.03
            } else if i < 2 {
                -0.187
            } else if i == 2 {
                -0.070
            } else {
                0.134
            };
            let y = if d.hair == Hair::Shag { 3.164 } else { 3.23 };
            let sway = match d.source {
                "mn_rival_reed" | "mn_portrait_schoolboy" | "mn_resident_clerk" => {
                    -0.101 + 0.053 * t
                }
                "mn_casey" | "mn_resident_youngster" => -sway * 0.33 + 0.085,
                _ => sway,
            };
            let z = 0.456 - 0.73 * x * x;
            lock(
                m,
                mix(c, 0xffcca2, 0.035 * (t % 3.)),
                [
                    v(x * 0.78, 3.59 + h, z - 0.129),
                    v(x + sway * 0.068, 3.427 + h, z + 0.147),
                    v(x + sway, y + 0.076 * (t * 2.31).sin(), z + 0.034),
                ],
                0.123 + 0.036 * (t * 2.31).cos(),
            );
        }
    }
}

pub(super) fn draw(m: &mut Figure, d: &Design) {
    if super::super::major_portraits::draw(m, d) || super::super::everyday_portraits::draw(m, d) {
        return;
    }
    let c = d.hair_color;

    let bald = d.hair == Hair::Fringe
        && !matches!(d.hat, Hat::Hood)
        && d.source != "mn_portrait_ice_enforcer";
    let cap = !matches!(d.hat, Hat::None | Hat::Band | Hat::Goggles | Hat::Nurse);
    if bald {
        super::coif::nape(m, d);
    } else {
        super::coif::draw(m, d, cap);
    }
    if d.source == "mn_leader_varel" {
        varel(m, c);
        return;
    }
    for s in [-1., 1.] {
        if bald {
            m.turned(
                H,
                c,
                v(0.474 * s, 3.217, -0.064),
                v(0.136, 0.195, 0.297),
                Quat::from_rotation_z(0.357 * s),
            );
            lock(
                m,
                c,
                side(
                    s,
                    [
                        [0.48, 3.239, 0.163],
                        [0.536, 3.263, 0.196],
                        [0.636, 3.394, -0.054],
                    ],
                ),
                0.114,
            );
        }
    }
    if bald {
        if matches!(
            d.source,
            "mn_portrait_scientist" | "mn_portrait_gentleman" | "mn_leader_brannic"
        ) {
            for s in [-1., 1.] {
                for i in 0..3 {
                    let t = i as f32;
                    lock(
                        m,
                        mix(c, INK, 0.065 * t),
                        side(
                            s,
                            [
                                [0.463, 3.281 - 0.05 * t, 0.083],
                                [0.607, 3.236 - 0.073 * t, 0.169],
                                [0.689 - 0.053 * t, 3.416 - 0.148 * t, -0.024],
                            ],
                        ),
                        0.088,
                    );
                }
            }
        }
        return;
    }
    if d.hat == Hat::Swim {
        m.oval(H, c, v(0., 2.919, -0.596), v(0.255, 0.245, 0.247));
        return;
    }
    if !cap && d.hat != Hat::Nurse {
        temples(m, d);
    }
    let start = m.positions.len();
    style(m, d);
    if cap {
        // Compress only the roots under the fabric. Leave behind-the-ear
        // ponytails and curls outside the cap at full volume.
        for [x, y, z] in &mut m.positions[start..] {
            if *z < -0.19 || *y <= 3.262 {
                continue;
            }
            let allowed = 0.662 - ((*y - 3.262) * 1.36).min(0.126);
            let radius = x.hypot(*z / 0.935);
            if radius > allowed {
                *x *= allowed / radius;
                *z *= allowed / radius;
            }
        }
    }
}

// Sweep the side planes over the ear and into the nape. The tips
// overlap in profile but leave the front outline of the jaw visible.
fn temples(m: &mut Figure, d: &Design) {
    let c = d.hair_color;
    let flared = matches!(
        d.hair,
        Hair::Shag | Hair::Wave | Hair::Windswept | Hair::Hawk
    );
    let short = matches!(d.hair, Hair::Crop | Hair::Hawk);
    for s in [-1., 1.] {
        if d.mark == Mark::Spark && s > 0. {
            continue;
        }
        if !short {
            let side_tip = if flared { 0.626 } else { 0.493 };
            let back = if flared { -0.304 } else { -0.365 };
            for (i, (y, z)) in [(3.357, 0.331), (3.493, 0.248)].into_iter().enumerate() {
                if i == 1 && !flared {
                    continue;
                }
                let f = i as f32;
                let h = if flared {
                    3.33 + 0.208 * f
                } else {
                    2.951 + 0.188 * f
                };
                lock(
                    m,
                    mix(c, INK, 0.074 * f),
                    side(
                        s,
                        [
                            [0.333, y + 0.012, z],
                            [0.65, 3.286 + f * 0.284, 0.104 - f * 0.16],
                            [side_tip, h, back - 0.106 * f],
                        ],
                    ),
                    0.149,
                );
            }
        }
    }
}

// Start each lock at the tie, then extend the same section through the
// curve. The highlight and surface stay continuous across the bend.
fn pony(m: &mut Figure, d: &Design) {
    let drop = if matches!(d.hat, Hat::Cap | Hat::Knit) {
        -0.224
    } else {
        0.
    };
    let tie = v(0.138, 3.544 + drop, -0.531);
    m.oval(H, d.accent, tie, v(0.192, 0.157, 0.169));
    for i in 0..5 {
        let strand = i as f32;
        let x = 0.738 - 0.151 * strand;
        let y = 2.319 + 0.156 * strand + drop;
        let z = -0.876 - 0.023 * strand;
        let c = mix(d.hair_color, 0xaaa3dc, 0.031 * strand);
        let glint = mix(c, 0xffebd7, 0.143);
        let dark = mix(c, INK, 0.37);
        let a = tie + v(0.011 * (2. - strand), 0., -0.025);
        let b = v(x * 0.83, 3.954 + drop, -0.834);
        let q = v(x + 0.124, y + 0.049, z - 0.108);
        let end = v(x - 0.188 + 0.051 * strand, y, z - 0.101);
        m.fabric(9, 13, false, |i, j| {
            let t = j as f32 / 13.;
            let u = 1. - t;
            let center = a * u.powi(3) + 3. * t * u * (u * b + t * q) + t.powi(3) * end;
            let axis = ((b - a) * u * u + 2. * u * t * (q - b) + (end - q) * t * t).normalize();
            let side = axis.cross(Vec3::NEG_Z).normalize();
            let back = side.cross(axis);
            let (sn, cs) = (i as f32 * std::f32::consts::TAU / 9. - 0.43 * t).sin_cos();
            let width = 0.115 * u + 0.127 * (std::f32::consts::PI * t).sin() + 0.009 * t;
            let p = center + width * (sn * side + cs * back * 0.81);
            let light = (1. - (t - 0.396).abs() * 4.81).max(0.) * cs.max(0.);
            let base = mix(dark, c, 0.714 + 0.226 * cs);
            Stitch::new(p, H, mix(base, glint, light))
        });
    }
}

#[cfg(test)]
mod beck_tests {
    use super::*;

    #[test]
    fn beck_native_braids_are_continuous_short_head_bound_collar_strands() {
        let d = super::super::super::Model::find("mn_var_field_ranger_wardrobe_beck")
            .unwrap().design();
        assert!(d.hair == Hair::Braids);
        for sign in [-1.0, 1.0] {
            let mut m = Figure::default();
            beck_braid(&mut m, d, sign);
            let braid_vertices = 17 * 41;
            assert!(m.positions.len() > braid_vertices);
            assert_eq!(m.indices[..16*40*6].iter().copied().max(), Some((braid_vertices-1) as u32));
            for j in 0..41 {
                let row = &m.positions[j*17..j*17+17];
                // Shared closed cross-section and continuous length: no
                // separated, capped zigzag segment spanning each row.
                assert!((Vec3::from_array(row[0])-Vec3::from_array(row[16])).length() < 0.0001);
                if j > 0 {
                    for i in 0..17 {
                        let prior = Vec3::from_array(m.positions[(j-1)*17+i]);
                        assert!((Vec3::from_array(row[i])-prior).length() < 0.15);
                    }
                }
            }
            assert!(m.positions.iter().all(|p| p[0] * sign > 0.25
                && p[0].abs() < 0.66 && p[1] >= 2.26 && p[1] <= 3.12));
            assert!(m.joints.iter().all(|joint| joint[0] == H));
        }
    }
}
