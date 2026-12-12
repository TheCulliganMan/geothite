//! Wetland residents with webbed feet, throat sacs and layered shells.

use bevy::prelude::Vec3;

use super::super::{BODY, DARK, HEAD, INK, LIGHT, Model, RIGHT, RIGHT_TIP, WHITE};
use super::{SIDES, eyes, mantle, mouth, sweep};

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "chorip" => chorus(m, false),
        "choirbog" => chorus(m, true),
        "pothollow" => basin(m),
        "hissip" => spout(m, false),
        "crosspout" => spout(m, true),
        "contrakett" => softshell(m),
        "mudnip" => snapper(m, false),
        "bankmaw" => snapper(m, true),
        _ => return false,
    }
    true
}

fn chorus(m: &mut Model, adult: bool) {
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 39, -5], [37, 30, 35], |p| {
        let spots = (p.x * 9.).cos() * (p.y * 10. - p.z * 3.).sin();
        let stripes = (0.3 + p.y * 0.23 - p.x.abs()).abs();
        dark.lerp(
            light,
            ((spots - 0.56) * 3.)
                .clamp(0., 1.)
                .max((1. - 9. * stripes).max(0.)),
        )
    });
    mantle(m, HEAD, [0, 57, 12], [37, 21, 27], |p| {
        let lip = ((-p.y - 0.16 + 0.45 * p.x.abs()) * 6.).clamp(0., 1.);
        dark.lerp(light, lip)
    });
    m.pair(HEAD, DARK, [21, 74, 20], [15, 16, 15]);
    eyes(m, [75, 30], 21, 10);
    m.pair(HEAD, INK, [5, 63, 38], [2; 3]);
    mouth(m, LIGHT, [56, 46], if adult { 30 } else { 25 }, 24, 7);
    mantle(m, HEAD, [0, 35, 30], [26, 25, 22], |p| {
        let folds = (p.x * 12.).cos() * (1. - p.z.abs());
        let shine = (p.y * 0.55 + p.z * 0.4 - 0.32).max(0.);
        light.lerp(white, shine) * (0.92 + 0.08 * folds)
    });
    m.ball(HEAD, WHITE, [-9, 46, 48], [5, 4, 2]);
    for (s, arm, foot, _) in SIDES {
        // Low dorsolateral folds carry the stripe over the haunches.
        sweep(
            m,
            BODY,
            Vec3::Y,
            32,
            |t| {
                Vec3::new(
                    s as f32 * (18. + 6. * (t * 3.5).sin()),
                    59. - 22. * t * t,
                    11. - 46. * t,
                )
            },
            |t, z| {
                let spot = (18. * t).cos().max(0.);
                (
                    5.6 - 1.8 * t + spot,
                    dark.lerp(light, (0.62 * z + 0.47 * spot).clamp(0., 1.)),
                )
            },
        );
        if adult {
            m.tilt(BODY, LIGHT, [s * 13, 49, -32], [6, 8, 6], [-18, 0, s * 13]);
            m.tilt(BODY, DARK, [s * 14, 52, -34], [4, 5, 5], [-18, 0, s * 13]);
        }
        // Paired tympana behind the eyes, surrounded by the cheek stripe.
        m.tilt(HEAD, LIGHT, [s * 34, 60, 11], [5, 10, 10], [18, 0, s * 12]);
        m.tilt(HEAD, DARK, [s * 36, 60, 11], [4, 7, 7], [18, 0, s * 12]);
        m.hinge(arm, [s * 27, 45, 4]);
        if adult {
            m.brow([s * 21, 84, 29], DARK, [12, 4, 6], s * 9);
        }
        mantle(m, foot, [s * 37, 26, -13], [19, 22, 24], |p| {
            let knee = ((p.y + 0.54 * p.z + 0.06) * 6.).sin();
            dark.lerp(light, (knee - 0.58).max(0.) * 1.7)
        });
        m.tilt(foot, DARK, [s * 35, 13, 4], [13, 10, 26], [12, 0, 0]);
        m.ball(foot, LIGHT, [s * 35, 6, 19], [16, 6, 19]);
        if adult {
            let size = if s < 0 { 17 } else { 13 };
            m.ball(HEAD, LIGHT, [s * 30, 41, 26], [size; 3]);
            m.ball(HEAD, WHITE, [s * 30 - 5, 48, 24 + size], [4, 3, 2]);
            m.taper(arm, DARK, [s * 32, 48, 2], [s * 50, 31, 10], 11, 9);
            m.taper(arm, DARK, [s * 49, 34, 8], [s * 49, 9, 25], 10, 7);
            m.ball(BODY, LIGHT, [s * 28, 47, -23], [6; 3]);
        } else {
            m.taper(arm, DARK, [s * 22, 45, 5], [s * 28, 15, 32], 9, 6);
            m.leaf(HEAD, LIGHT, [s * 28, 60, 10], [s * 48, 73, -10], 9, 5);
        }
        for digit in -1..=1 {
            let x = if adult { 49 } else { 28 };
            m.ball(
                arm,
                LIGHT,
                [s * x + digit * 10, 9, 41 - digit * digit],
                [5, 3, 5],
            );
            m.tilt(
                arm,
                LIGHT,
                [s * x + digit * 6, 10, 32],
                [4, 4, 11],
                [10, digit * 25, 0],
            );
            m.ball(foot, LIGHT, [s * 35 + digit * 9, 4, 32], [5, 4, 8]);
        }
    }
}

fn basin(m: &mut Model) {
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 32, -7], [50, 24, 49], |p| {
        let reeds = (p.x * 17. + p.z * 12.).cos() - p.y.abs() * 1.6;
        dark.lerp(light, reeds.clamp(0., 1.))
    });
    // Rise up the outside of the banks, roll in at the lip, and descend
    // to a level pool. Reflected ripples are part of the water surface.
    let profile = [
        (0., 40., dark),
        (45., 44., dark),
        (52., 50., light),
        (54., 56., light),
        (53., 63., light),
        (49., 66., light),
        (47., 65., dark),
        (45., 64., dark),
        (44., 63., light),
        (41., 63., light),
        (38., 63., white),
        (35., 63., light),
        (26., 63., light),
        (22., 63., white),
        (18., 63., light),
        (0., 63., light),
    ];
    m.surface(BODY, "pond", [48, 15], |row, theta| {
        let (r, y, paint) = profile[row as usize];
        let (z, x) = theta.sin_cos();
        let ripple = (theta * 5.).sin();
        let rim = if row < 8 { 0.85 * ripple } else { 0. };
        let bank = 1. + 0.055 * (3. * theta).cos() + 0.025 * ripple;
        let p = Vec3::new(x * r * bank, y + rim, z * r * bank - 9.);
        let glint = if row == 10 || row == 13 {
            light.lerp(paint, (x - z).abs().min(1.))
        } else {
            paint
        };
        (p, glint)
    });
    mantle(m, HEAD, [0, 38, 42], [31, 20, 29], |p| {
        let waterline = (-p.y - 0.46 + (p.x * 8.).cos() * 0.08) * 7.;
        light.lerp(dark, waterline.clamp(0., 1.))
    });
    mouth(m, LIGHT, [34, 75], 22, 23, 5);
    m.pair(HEAD, DARK, [7, 46, 67], [3, 2, 3]);
    for (s, _, foot, hind) in SIDES {
        // A pair of folded gills fan out from the sides of the pool.
        for i in 0..3 {
            let z = 16 - i * 18;
            m.leaf(
                BODY,
                DARK,
                [s * 30, 44, z],
                [s * (51 - i), 28, z - 23],
                10,
                7,
            );
            m.leaf(
                BODY,
                LIGHT,
                [s * 37, 46, z],
                [s * (51 - i), 33, z - 20],
                6,
                7,
            );
        }
        m.taper(HEAD, DARK, [s * 11, 45, 42], [s * 20, 77, 45], 8, 5);
        m.ball(HEAD, LIGHT, [s * 20, 76, 46], [11, 13, 11]);
        for (joint, z) in [(foot, 19), (hind, -35)] {
            m.taper(joint, DARK, [s * 24, 38, z], [s * 41, 8, z + 8], 16, 11);
            m.ball(joint, LIGHT, [s * 41, 10, z + 8], [16, 10, 16]);
            for digit in -1..=1 {
                m.ball(joint, LIGHT, [s * 41 + digit * 9, 6, z + 18], [6; 3]);
            }
        }
    }
    eyes(m, [76, 53], 20, 7);
}

fn spout(m: &mut Model, adult: bool) {
    let height = if adult { 70 } else { 57 };
    let reach = if adult { 75 } else { 58 };
    let [light, dark, white, ink] = [LIGHT, DARK, WHITE, INK].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 37, -3], [35, 32, 33], |p| {
        let arch = p.y + (if adult { 1.22 } else { 0.72 }) * p.x.abs();
        let edge = (arch - 0.68) * 5.;
        let seam = (0.08 - p.x.abs()) * 8.;
        dark.lerp(light, edge.max(seam).clamp(0., 1.))
    });
    // The arch follows the kettle's back. A small raised loop on the
    // hatchling matures into the much wider turned rim of Crosspout.
    let lift = if adult { 27. } else { 23. };
    sweep(
        m,
        BODY,
        Vec3::X,
        38,
        |t| {
            let (rear, y) = (t * std::f32::consts::PI).sin_cos();
            Vec3::new(
                0.,
                39. + lift * y,
                -9. - rear * if adult { 44. } else { 35. },
            )
        },
        |t, z| {
            let brass = ((t - 0.55).abs() * 13. - 2.).clamp(0., 1.);
            (
                if adult { 6.5 } else { 5.3 },
                dark.lerp(light, (brass + 0.24 * z).clamp(0., 1.)),
            )
        },
    );
    if adult {
        for s in [-1, 1] {
            m.tilt(
                BODY,
                LIGHT,
                [s * 18, 39, -28],
                [13, 4, 5],
                [0, -35 * s, 23 * s],
            );
        }
    }
    mantle(m, BODY, [0, 39, 10], [33, 31, 29], |p| {
        let seam = (p.y + 0.55 + 0.12 * p.x.abs()).abs();
        light.lerp(dark, ((0.1 - seam) * 8.).clamp(0., 1.))
    });
    m.ball(HEAD, LIGHT, [0, height, 19], [26, 25, 22]);
    // Flared hollow kettle spout, with a beveled rim and dark throat.
    let bell = [
        (0., 0., light),
        (0.07, 11., light),
        (0.4, 8., light),
        (0.7, 6., light),
        (0.88, 7., light),
        (0.97, 8., light.lerp(dark, 0.32)),
        (1., 7., light.lerp(white, 0.3)),
        (1., 5., dark),
        (0.96, 4., ink),
        (0.78, 3., ink),
        (0.74, 0., ink),
    ];
    m.surface(HEAD, "spout", [28, 10], |row, theta| {
        let (t, r, paint) = bell[row as usize];
        let (down, x) = theta.sin_cos();
        (
            Vec3::new(
                r * x,
                height as f32 - 5. + t * t * 6. - r * down,
                29. + (reach - 29) as f32 * t,
            ),
            paint,
        )
    });
    eyes(m, [height + 7, 34], 16, 7);
    for (s, arm, foot, _) in SIDES {
        m.brow(
            [s * 16, height + 14, 35],
            DARK,
            [11, 3, 5],
            s * if adult { 23 } else { 13 },
        );
        m.hinge(arm, [s * 23, 42, 11]);
        m.tilt(arm, LIGHT, [s * 29, 34, 15], [10, 16, 11], [34, 0, s * 22]);
        m.ball(foot, DARK, [s * 21, 16, 2], [11, 16, 13]);
        let size = if adult { 27 } else { 18 };
        m.tilt(foot, LIGHT, [s * 29, 7, 9], [15, 7, size], [0, s * 56, 0]);
        m.tilt(
            foot,
            DARK,
            [s * 32, 13, 12],
            [4, 2, size - 9],
            [0, s * 56, 0],
        );
    }
    mouth(
        m,
        LIGHT,
        [height - 12, 42],
        13,
        14,
        if adult { -4 } else { 3 },
    );
    if adult {
        m.pair(BODY, DARK, [9, 39, 37], [3, 8, 3]);
        sweep(
            m,
            HEAD,
            Vec3::Z,
            28,
            |t| {
                Vec3::new(
                    (t * 5.7).sin() * 3.5,
                    height as f32 + 6. + 24. * t,
                    reach as f32 - 3.,
                )
            },
            |t, _| (2. + 2.2 * t, white.lerp(light, 0.23 * (1. - t))),
        );
    }
}

fn webbing(m: &mut Model, clawed: bool) {
    for (s, _, foot, hind) in SIDES {
        for (joint, z) in [(foot, 25), (hind, -31)] {
            m.taper(joint, DARK, [s * 24, 32, z], [s * 52, 16, z], 15, 11);
            m.taper(joint, LIGHT, [s * 50, 19, z], [s * 45, 6, z + 16], 12, 9);
            m.ball(joint, LIGHT, [s * 47, 7, z + 19], [16, 7, 13]);
            for i in -1..=1 {
                let x = s * 47 + i * 9;
                if clawed {
                    m.taper(
                        joint,
                        WHITE,
                        [x, 7, z + 25],
                        [x, 2, z + 38 - i * i * 4],
                        5,
                        0,
                    );
                } else {
                    m.tilt(joint, LIGHT, [x, 5, z + 30], [5, 5, 10], [0, i * 19, 0]);
                }
            }
        }
    }
}

/// Overhanging marginal scutes curl down into a flexible, smooth rim on
/// the softshell and break into steeper serrations on snapping turtles.
fn carapace(m: &mut Model, y: i32, depth: i32, points: i32) {
    let [back, edge] = [DARK, LIGHT].map(|i| m.pigment(i));
    let rings = [
        (0., -8., back),
        (0.88, -9., back),
        (0.97, -5., edge),
        (1., 0., edge),
        (0.97, 3., edge),
        (0.88, 6., back),
        (0.68, 8., back),
        (0., 9., back),
    ];
    m.surface(BODY, "marginal scutes", [96, 7], |row, theta| {
        let (r, h, paint) = rings[row as usize];
        let (z, x) = theta.sin_cos();
        let cut = (theta * points as f32).cos();
        let notch = if points == 0 {
            0.
        } else {
            (0.5 + 0.5 * cut).powi(3)
        };
        let radius = r * (1. + 0.062 * notch);
        let p = Vec3::new(
            57. * x * radius,
            y as f32 + h - 4. * notch * r,
            z * radius * depth as f32 - 3.,
        );
        (p, paint.lerp(back, notch * 0.63))
    });
}

fn softshell(m: &mut Model) {
    webbing(m, false);
    m.ball(BODY, DARK, [0, 32, -4], [55, 19, 62]);
    carapace(m, 40, 67, 0);
    let [dark, light] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 44, -5], [53, 15, 57], |p| {
        let ridge = (p.x.abs() - 0.38 + 0.16 * p.z).abs();
        let vent = (p.x.abs() - 0.78).abs() + (p.z * 9.).sin().abs() * 0.22;
        dark.lerp(light, ((0.15 - ridge.min(vent)) * 10.).clamp(0., 1.))
    });
    for s in [-1, 1] {
        m.tilt(
            BODY,
            LIGHT,
            [s * 44, 47, -9],
            [10, 13, 30],
            [-11, 0, 24 * s],
        );
        m.tilt(BODY, DARK, [s * 50, 47, -6], [7, 7, 22], [-11, 0, 24 * s]);
        for z in [-14, -5, 4] {
            m.tilt(
                BODY,
                INK,
                [s * 56, 47 + (z + 5) / 5, z],
                [2, 4, 2],
                [-11, 0, 24 * s],
            );
        }
        m.leaf(BODY, LIGHT, [s * 11, 55, 37], [s * 23, 55, -40], 7, 4);
    }
    let tail = m.brush([0, 33, -50]);
    m.taper(tail, LIGHT, [0, 33, -45], [0, 25, -81], 10, 2);
    m.taper(BODY, LIGHT, [0, 32, 24], [0, 31, 69], 19, 15);
    m.taper(HEAD, LIGHT, [0, 32, 43], [0, 34, 70], 17, 14);
    m.ball(HEAD, LIGHT, [0, 35, 68], [23, 16, 21]);
    m.taper(HEAD, LIGHT, [0, 35, 73], [0, 40, 113], 11, 5);
    m.tilt(HEAD, LIGHT, [0, 40, 112], [7, 6, 4], [-12, 0, 0]);
    m.pair(HEAD, DARK, [3, 41, 115], [2, 3, 2]);
    m.pair(HEAD, DARK, [15, 43, 76], [10, 7, 9]);
    eyes(m, [43, 82], 15, 7);
    mouth(m, LIGHT, [28, 91], 15, 17, 2);
    for s in [-1, 1] {
        m.brow([s * 15, 49, 81], DARK, [10, 4, 6], s * 23);
    }
}

fn snapper(m: &mut Model, adult: bool) {
    webbing(m, true);
    let h = if adult { 39 } else { 25 };
    m.ball(BODY, DARK, [0, 35, 0], [53, h, 55]);
    carapace(m, 35, 58, if adult { 16 } else { 12 });
    let [shell, edge] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 39, 0], [54, h - 4, 56], |p| {
        let plate = (p.x * 6.).cos().abs();
        let seams = ((p.z * 7. + 0.75 * plate).cos().abs() - 0.8) * 6.;
        shell.lerp(edge, seams.max((0.24 - plate) * 5.).clamp(0., 1.))
    });
    for i in -1_i32..=1 {
        let y = 35 + h - i.abs() * 6;
        m.tilt(
            BODY,
            LIGHT,
            [i * 26, y - 7, 0],
            [10, 10, 39],
            [0, 0, -25 * i],
        );
        for j in -1_i32..=1 {
            m.taper(
                BODY,
                DARK,
                [i * 26, y - 4 - j.abs() * 7, 24 * j],
                [i * 31, y + 11 - j.abs() * 5, 24 * j - 9],
                9,
                1,
            );
        }
    }
    let z = if adult { 70 } else { 49 };
    m.taper(BODY, LIGHT, [0, 36, 23], [0, 38, z], 24, 18);
    m.ball(HEAD, DARK, [0, 41, z], [31, 24, 28]);
    let jaw = m.jaw([0, 34, z + 6]);
    m.ball(jaw, LIGHT, [0, 28, z + 11], [29, 14, 26]);
    m.ball(
        jaw,
        LIGHT,
        [0, if adult { 21 } else { 27 }, z + 25],
        [23, 6, 16],
    );
    m.ball(
        HEAD,
        INK,
        [0, 34, z + 18],
        [25, if adult { 12 } else { 4 }, 23],
    );
    m.ball(HEAD, LIGHT, [0, 45, z + 17], [27, 11, 24]);
    m.taper(HEAD, LIGHT, [0, 47, z + 31], [0, 30, z + 46], 11, 1);
    eyes(m, [52, z + 16], 20, 7);
    m.pair(HEAD, DARK, [5, 49, z + 39], [2, 2, 3]);
    for s in [-1, 1] {
        m.brow(
            [s * 20, 59, z + 16],
            DARK,
            [12, 4, 8],
            s * if adult { 30 } else { 13 },
        );
        m.tilt(
            HEAD,
            LIGHT,
            [s * 26, 42, z + 3],
            [6, 11, 15],
            [34, 0, s * 15],
        );
        m.leaf(HEAD, DARK, [s * 9, 54, z + 28], [s * 30, 69, z - 5], 8, 6);
        if adult {
            for i in 0..2 {
                m.taper(
                    jaw,
                    WHITE,
                    [s * (10 + i * 7), 22, z + 37 - 4 * i],
                    [s * (10 + i * 7), 29, z + 38 - 4 * i],
                    4,
                    1,
                );
            }
            m.taper(
                HEAD,
                WHITE,
                [s * 14, 44, z + 35],
                [s * 14, 32, z + 35],
                4,
                0,
            );
            m.taper(HEAD, LIGHT, [s * 23, 39, z + 6], [s * 33, 25, z + 9], 8, 0);
        }
    }
    m.tail_pivots([6, 34, -36], [27, 31, -68]);
    m.taper(RIGHT, DARK, [0, 35, -27], [31, 30, -73], 18, 9);
    m.taper(
        RIGHT_TIP,
        LIGHT,
        [24, 32, -64],
        [if adult { 85 } else { 51 }, 44, -78],
        10,
        1,
    );
    if adult {
        for i in 0..5 {
            m.taper(
                RIGHT_TIP,
                DARK,
                [26 + i * 10, 34 + i * 2, -68 - i * 2],
                [31 + i * 10, 51, -68 - i * 2],
                7 - i,
                0,
            );
        }
    }
}
