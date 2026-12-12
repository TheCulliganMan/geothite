//! Prairie flowers, forest spirits and the northern lights.

mod botany;
mod orchids;
mod sky;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, LIGHT, Model, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_TIP, WHITE,
};

const SIDES: [(i32, usize, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, CREST, LEFT_FOOT),
    (1, RIGHT, RIGHT_TIP, RIGHT_CREST, RIGHT_FOOT),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "pouchid" => super::pouchid::sculpt(m),
        "slipperina" => orchids::slipperina(m),
        "cyprielle" => orchids::cyprielle(m),
        "riceling" | "reedraft" | "zizalith" => rice(m, name),
        "pinit" | "pitchwick" | "pyropine" => pine(m, name),
        "oatlet" | "millimp" | "flourgeist" => mill(m, name),
        "sparkveil" | "aurorill" | "polarisma" => sky::star(m, name),
        "crispip" | "cidermaw" | "bitterry" => fruit(m, name),
        "pasquib" | "thawbonnet" | "vernacape" => crocus(m, name),
        "podlet" | "flossail" | "parafloss" => milkweed(m, name),
        "crowscare" | "bunjant" | "vergloom" => woodsman(m, name),
        "loomlet" | "inverveil" | "kettlurk" => sky::mirage(m, name),
        "zapsap" | "tapacitor" | "beetynamo" => beet(m, name),
        "burrbud" | "burroot" => acorn(m, name),
        _ => return false,
    }
    true
}

fn rice(m: &mut Model, name: &str) {
    let small = name == "riceling";
    let adult = name == "zizalith";
    let r = if small { 21 } else { 28 };
    let gold = m.pigment(LIGHT);
    let reed = m.pigment(DARK);
    // Crossing bands of plaited reed cradle the grain at the back.
    m.surface(BODY, "woven-husk", [56, 24], |row, a| {
        let t = row as f32 / 24.;
        let (f, x) = a.sin_cos();
        let crossed = (8. * a + 11. * t).sin() * (8. * a - 11. * t).cos();
        let span = (PI * t).sin().max(0.).sqrt() * (1. + 0.07 * crossed);
        let p = Vec3::new(
            (r + 6) as f32 * span * x,
            7. + 38. * t,
            -3. + span * r as f32 * f,
        );
        (p, reed.lerp(gold, 0.26 * (0.5 + 0.5 * crossed).powi(2)))
    });
    // A ribbed grain broadens into a hollow reed lodge. The last sections
    // turn inward through the rim, with the doorway recessed into the hull.
    m.surface(HEAD, "grain", [48, 30], |row, angle| {
        let t = row as f32 / 30.;
        let (up, across) = angle.sin_cos();
        let (z, radius) = (PI * t).sin_cos();
        let z = z.max(0.);
        let flare = if small { 1. - 0.17 * up * z } else { 1. };
        let seam = (12. * angle + t * 1.7).cos();
        let width = r as f32 * z * flare * (1. + 0.014 * seam);
        let point = Vec3::new(
            width * across,
            39. - 25. * up * z,
            5. - (r - 3) as f32 * radius,
        );
        (
            point,
            gold.lerp(reed, 0.12 * (0.5 + 0.5 * seam).powi(4) * z),
        )
    });
    let y = if adult { 50 } else { 42 };
    let z = if adult { 25 } else { r - 1 };
    let (lid, _) = m.eye_joints(HEAD, y, 5);
    m.pair(lid, WHITE, [11, y, z - 2], [7, 6, 5]);
    m.eyes(HEAD, [0, y, z + 1], 10, 5);
    if adult {
        let ink = m.pigment(INK);
        let rim = [
            (17., 0.),
            (23., 16.),
            (29., 16.),
            (34., 14.),
            (35., 12.),
            (34., 10.),
            (31., 9.),
            (29., 0.),
        ];
        m.surface(HEAD, "doorway", [32, 7], |row, angle| {
            let (z, width) = rim[row as usize];
            let (up, across) = angle.sin_cos();
            let shade = match row {
                0..=2 => reed,
                3..=4 => gold,
                _ => ink,
            };
            (Vec3::new(width * across, 30. - width * up, z), shade)
        });
    } else {
        botany::mouth(m, [35, r + 1], [if small { 4. } else { 7. }, 2.3]);
    }
    for (s, arm, _, _, foot) in SIDES {
        if small {
            botany::blade(m, arm, DARK, [s * 8, 32, 0], [s * 43, 11, 6], [8, 7, 4]);
        } else {
            botany::blade(m, arm, DARK, [0, 19, 0], [s * (r + 20), 48, 5], [12, 9, -2]);
        }
        botany::branch(m, foot, DARK, [s * 8, 41, -2], [s * 15, 9, 3], [8, 7, -2]);
        m.ball(foot, DARK, [s * 15, 9, 3], [11, 9, 12]);
        if !small {
            m.tilt(HEAD, LIGHT, [30 * s, 41, -6], [15, 19, 18], [0, 0, s * 23]);
            for i in [-1, 1] {
                botany::blade(
                    m,
                    foot,
                    DARK,
                    [12 * s, 18, i * 4],
                    [s * 52, 7, i * 31],
                    [10, 13, i * 5],
                );
            }
            botany::blade(
                m,
                HEAD,
                DARK,
                [0, y + 5, 18],
                [32 * s, y + 17, 7],
                [8, 7, 2],
            );
        }
    }
    let count = if adult {
        5
    } else if small {
        1
    } else {
        2
    };
    // The single seed head grows on the right, unlike the paired
    // stalks which spread to both sides of the grain.
    m.hinge(CREST, [if small { 5 } else { -5 }, 48, -8]);
    if !small {
        m.hinge(RIGHT_CREST, [5, 48, -8]);
    }
    for i in 0..count {
        let side = if i * 2 < count - 1 { -1. } else { 1. };
        let spread = (2 * i - count + 1) as f32;
        let x = if small {
            25.
        } else {
            spread * 10. + side * 10.
        };
        let y = 92. - spread * spread * 0.85 + side * 3.;
        // Each plume bends as a unit. Its hanging kernels grow from
        // the curved end, on the same hinge as their supporting stalk.
        let stem = if side < 0. || small {
            CREST
        } else {
            RIGHT_CREST
        };
        m.surface(stem, "panicle", [12, 20], |row, angle| {
            let t = row as f32 / 20.;
            let bend = PI * 0.68 * t;
            let (front, across) = angle.sin_cos();
            let width = (3.6 - t) * (7. * (PI * t).sin()).clamp(0., 1.);
            let point = Vec3::new(
                x * (0.21 + 0.52 * (1. - bend.cos())) + width * across * bend.cos(),
                48. + (y - 48.) * bend.sin() - width * across * side * bend.sin(),
                -8. + 3. * t + front * width,
            );
            (point, reed)
        });
        for j in 0..2 {
            let reach = if j == 0 { 1. } else { 0.63 };
            // A folded hull runs the length of the hanging kernel.
            let white = m.pigment(WHITE);
            m.surface(stem, "kernel", [16, 12], |row, a| {
                let t = row as f32 / 12.;
                let (f, u) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.68);
                let point = Vec3::new(
                    x * reach + side * 4. * (1. - 2. * t) + 5. * u * span,
                    y - 22. - 3. * j as f32 + 24. * t,
                    -4. + span * (4.4 * f + 1.2 * u.abs()),
                );
                (
                    point,
                    gold.lerp(white, 0.33 * span * (1. - 4. * u.abs()).max(0.)),
                )
            });
        }
    }
}

fn pine(m: &mut Model, name: &str) {
    let bud = name == "pinit";
    let old = name == "pyropine";
    m.taper(
        BODY,
        if bud { DARK } else { LIGHT },
        [0, 9, 0],
        [0, 66, 0],
        18,
        10,
    );
    m.ball(HEAD, DARK, [0, 39, 2], [24, 26, 23]);
    let (lid, _) = m.eye_joints(HEAD, 41, 6);
    m.pair(lid, WHITE, [11, 41, 21], [7, 7, 5]);
    m.eyes(HEAD, [0, 41, 23], 10, 6);
    for side in [-1, 1] {
        if !bud {
            m.brow(
                [side * 11, 48, 20],
                DARK,
                [9, 3, 5],
                side * if old { 27 } else { 11 },
            );
        }
    }
    // Alternating whorls sweep around the back of the living trunk.
    let bark = m.pigment(DARK);
    let pitch = m.pigment(LIGHT);
    m.surface(BODY, "heartwood", [40, 24], |row, angle| {
        let t = row as f32 / 24.;
        let (front, across) = angle.sin_cos();
        let ridge = (8. * angle + t * 4.).cos();
        let r = (PI * t).sin().max(0.).powf(0.45) * (20. + 1.6 * ridge);
        let sap = if bud {
            0.
        } else {
            0.78 * (1. - 3. * (across - 0.4 * (6. * t).sin()).abs()).max(0.)
        };
        (
            Vec3::new(r * across, 5. + 59. * t, r * front - 6.),
            bark.lerp(pitch, sap),
        )
    });
    for i in 0..if bud {
        2
    } else if old {
        4
    } else {
        3
    } {
        let y = if bud { 51 } else { 53 } + i * 12;
        let w = if bud { 26 - i * 5 } else { 38 - i * 6 };
        for (x, z) in [
            (10, 0),
            (7, 7),
            (-7, 7),
            (-10, 0),
            (-7, -7),
            (7, -7),
            (0, -10),
        ] {
            botany::blade(
                m,
                CREST,
                DARK,
                [0, y + 14, 0],
                [
                    w * x / 10 + i * 2,
                    y - 8 + (i + x).rem_euclid(5),
                    w * z / 10,
                ],
                [10, 9, z / 3],
            );
        }
    }
    for (s, arm, tip, _, foot) in SIDES {
        if bud || old {
            let height = if bud { 41 } else { 50 };
            m.taper(foot, DARK, [s * 5, height, 0], [s * 17, 10, 7], 7, 8);
        }
        m.leaf(foot, DARK, [0, 19, 0], [33 * s, 1, 13], 10, 11);
        if old {
            // Fork the torch-bearing branch into the trunk well above the
            // wrist so the elbow can swing clear of the lower boughs.
            m.taper(arm, DARK, [3 * s, 42, 0], [20 * s, 28, 1], 9, 8);
        }
        botany::branch(
            m,
            arm,
            DARK,
            [12 * s, 22, 0],
            [40 * s, if bud { 18 } else { 42 }, 4],
            [9, 5, 4],
        );
        botany::branch(m, foot, DARK, [s * 7, 13, 2], [s * 19, 2, 24], [7, 2, 4]);
        if !bud {
            m.hinge(tip, [s * 38, 40, 4]);
            flame(m, tip, [39 * s, 34, 4], s);
            botany::blade(m, arm, DARK, [s * 12, 23, 0], [s * 48, 38, -3], [8, 10, -3]);
        }
    }
    if old {
        flame(m, CREST, [4, 82, -4], -1);
    } else if bud {
        for s in [-1, 1] {
            botany::blade(m, CREST, LIGHT, [0, 62, 0], [s * 29, 88, -4], [7, 4, 1]);
        }
        m.taper(RIGHT_CREST, LIGHT, [0, 60, 0], [16, 87, 4], 5, 3);
        m.ball(RIGHT_CREST, LIGHT, [16, 87, 4], [8, 8, 7]);
    }
    if !bud {
        // A live resin seam emerges below the whorls at the root.
        m.surface(BODY, "sap", [18, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, x) = a.sin_cos();
            let w = (PI * t).sin().max(0.).sqrt();
            let point = Vec3::new(
                5. * (7. * t).sin() + w * 6. * x,
                7. + 28. * t,
                9. + w * (6. * f + 7.) + 10. * t,
            );
            (point, pitch)
        });
    }
}

fn flame(m: &mut Model, joint: usize, [x, y, z]: [i32; 3], side: i32) {
    let amber = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    m.surface(joint, "resin", [32, 22], |row, angle| {
        let t = row as f32 / 22.;
        let (front, across) = angle.sin_cos();
        let r = (PI * t).sin().max(0.).powf(0.7) * (20. - 17. * t);
        let point = Vec3::new(
            x as f32 + side as f32 * (6. * t * (7. * t).sin()) + across * r,
            y as f32 + 39. * t,
            z as f32 + front * r,
        );
        let core = ((0.67 - t - 0.56 * across.abs()) * 7.).clamp(0., 1.);
        (point, amber.lerp(white, core))
    });
}

fn mill(m: &mut Model, name: &str) {
    let small = name == "oatlet";
    let ghost = name == "flourgeist";
    m.tilt(
        BODY,
        if ghost { WHITE } else { LIGHT },
        [0, 39, 0],
        [20, 28, 19],
        [0, 0, -15],
    );
    m.ball(
        HEAD,
        if ghost { WHITE } else { LIGHT },
        [0, 63, 6],
        [21, 24, 18],
    );
    m.eyes(HEAD, [0, 63, 21], 9, 6);
    botany::mouth(
        m,
        [56, 23],
        [if ghost { 7. } else { 5. }, if small { 2. } else { -0.6 }],
    );
    if name == "millimp" {
        // Two swept awns, the larger one curling over the smaller.
        botany::blade(m, CREST, LIGHT, [-8, 68, 10], [23, 106, -13], [12, 10, 5]);
        botany::blade(m, CREST, LIGHT, [3, 67, 4], [32, 94, -14], [8, 7, -2]);
    } else {
        for i in -1..=1 {
            botany::blade(
                m,
                CREST,
                if ghost { WHITE } else { LIGHT },
                [i * 5, 66, 7],
                [16 + i * 11, 104 - i * i * 9, 2],
                [9, 8, -2],
            );
        }
    }
    for (s, arm, tip, _, foot) in SIDES {
        botany::blade(m, arm, LIGHT, [8 * s, 37, 2], [44 * s, 54, 7], [12, 11, 4]);
        if small {
            botany::blade(
                m,
                arm,
                LIGHT,
                [8 * s, 33, 1],
                [40 * s, 39 + 4 * s, 7],
                [8, 6, -3],
            );
        }
        if !small {
            m.hinge(tip, [s * 26, 51, 0]);
            let dark = m.pigment(DARK);
            let light = m.pigment(if ghost { WHITE } else { LIGHT });
            // Lay radial furrows across the face of each turning millstone.
            let profile = [
                (18., 0.),
                (19., 17.),
                (22., 22.),
                (35., 23.),
                (43., 22.),
                (46., 20.),
                (47., 8.),
                (44., 6.),
                (43., 0.),
            ];
            m.surface(tip, "millstone", [64, 8], |row, a| {
                let (x, r) = profile[row as usize];
                let (front, across) = a.sin_cos();
                let tooth = (12. * a + 0.08 * r).cos();
                let r = r * (1. + if ghost { 0.038 } else { 0.012 } * tooth);
                let color = if !ghost {
                    // Expose the sandy stone grain through the lighter
                    // outer edge and leave a dark socket for the axle.
                    let pits = (0.5 + 0.5 * (13. * a + r * 0.71).sin()).powi(7);
                    let rim = match row {
                        3 => 0.5,
                        4..=6 => 0.78,
                        _ => 0.19,
                    };
                    dark.lerp(light, rim * (1. - 0.64 * pits))
                } else if !(4..=6).contains(&row) {
                    dark.lerp(light, 0.19 * (0.5 + 0.5 * tooth).powi(3))
                } else {
                    light.lerp(dark, 0.68 + 0.3 * (0.5 + 0.5 * tooth).powi(3))
                };
                (
                    Vec3::new(
                        s as f32 * (x + 0.55 * tooth),
                        51. - s as f32 * r * across,
                        r * front,
                    ),
                    color,
                )
            });
            if !ghost {
                let spindle = [
                    (39., 0.),
                    (42., 6.),
                    (47., 6.),
                    (54., 5.5),
                    (55., 4.5),
                    (55., 0.),
                ];
                m.surface(tip, "axle", [24, 5], |row, a| {
                    let (x, r) = spindle[row as usize];
                    let (f, u) = a.sin_cos();
                    let radius = r / (f.powi(4) + u.powi(4)).sqrt().sqrt();
                    let p = Vec3::new(s as f32 * x, 51. - s as f32 * radius * u, radius * f);
                    (p, dark.lerp(light, if row == 3 { 0.72 } else { 0.24 }))
                });
            }
        }
        if ghost {
            botany::branch(m, tip, LIGHT, [39 * s, 51, 3], [62 * s, 34, 11], [8, 5, -3]);
            botany::blade(m, tip, LIGHT, [60 * s, 39, 11], [49 * s, 14, 16], [6, 6, 6]);
        } else {
            m.taper(foot, DARK, [7 * s, 34, 0], [19 * s, 9, 3], 8, 10);
            m.ball(foot, LIGHT, [21 * s, 7, 8], [13, 7, 16]);
        }
    }
    if ghost {
        let flour = m.pigment(WHITE);
        let shade = m.pigment(LIGHT);
        m.surface(BODY, "flour", [36, 38], |row, a| {
            let t = row as f32 / 38.;
            let (f, x) = a.sin_cos();
            let curl = 15. * t + 3. * a;
            let r = (PI * t).sin().max(0.).powf(0.56) * (8. + 33. * t + 3. * curl.sin());
            (
                Vec3::new(11. * (11. * t).sin() + r * x, 57. * t, r * f),
                flour.lerp(shade, 0.48 + 0.44 * curl.cos()),
            )
        });
    } else if small {
        for side in [-1, 1] {
            botany::blade(
                m,
                BODY,
                LIGHT,
                [0, 17, -4],
                [side * 18, 76, -12],
                [13, 8, -6],
            );
        }
    } else {
        // The overlapping husks cross the spine diagonally. Their
        // raised edges continue down the back between the stone wheels.
        let oat = m.pigment(LIGHT);
        let groove = m.pigment(DARK);
        for (i, side) in [1., -1.].into_iter().enumerate() {
            m.surface(BODY, "oat-husk", [36, 24], |row, a| {
                let t = row as f32 / 24.;
                let (f, u) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.66);
                let crease = (1. - 7. * (u - side * (t - 0.48)).abs()).max(0.);
                let p = Vec3::new(
                    side * (27. * t - 11.) + 19. * u * span,
                    16. + i as f32 * 27. + 39. * t - 6. * u * span * side,
                    -9. + span * (10. * f - 10. + 5. * u.abs() + 1.7 * crease),
                );
                let shade = 0.47 * (1. - t).powi(2) + 0.43 * crease * span;
                (p, oat.lerp(groove, shade))
            });
        }
    }
}

fn fruit(m: &mut Model, name: &str) {
    let tree = name == "bitterry";
    let sour = name == "cidermaw";
    if tree {
        m.ball(HEAD, DARK, [0, 30, 1], [35, 19, 27]);
        for [x, y, z] in [
            [0, 80, 0],
            [-21, 61, 0],
            [21, 61, 0],
            [0, 57, 20],
            [0, 56, -19],
        ] {
            let skin = m.pigment(LIGHT);
            let white = m.pigment(WHITE);
            m.surface(CREST, "berry", [28, 16], |row, a| {
                let t = row as f32 / 16.;
                let (f, u) = a.sin_cos();
                let (span, h) = (PI * t).sin_cos();
                let ridge = (5. * a + 0.1 * x as f32).cos();
                let r = span * (20. + 0.86 * ridge);
                let p = Vec3::new(
                    x as f32 + r * u,
                    y as f32 - h * (16. + 11. * span),
                    z as f32 + r * f,
                );
                let shine = (1. - ((t - 0.64) * 8.).powi(2) - ((u + 0.37) * 4.).powi(2)).max(0.);
                (p, skin.lerp(white, 0.94 * shine))
            });
            for s in [-1, 1] {
                botany::blade(
                    m,
                    CREST,
                    DARK,
                    [x, y + 12, z],
                    [x + 13 * s, y + 23, z + 4],
                    [5, 5, 1],
                );
            }
        }
    } else {
        let flesh = m.pigment(LIGHT);
        let white = m.pigment(WHITE);
        m.surface(HEAD, "apple", [56, 32], |row, a| {
            let t = row as f32 / 32.;
            let (f, x) = a.sin_cos();
            let (span, height) = (PI * t).sin_cos();
            let ridge = (5. * a + 0.45).cos();
            let w = span.max(0.).powf(0.76) * (35. + 6. * t + 1.3 * ridge);
            let point = Vec3::new(
                w * x,
                44. - height * (24. + 10. * span + ridge * span),
                0.92 * w * f,
            );
            let glint = (1. - ((t - 0.76) * 8.).powi(2) - ((x + 0.56) * 4.).powi(2)).max(0.);
            let lenticel = (0.5 + 0.5 * (13. * a + 7. * t).cos()).powi(8)
                * (0.5 + 0.5 * (43. * t + a).sin()).powi(6);
            (
                point,
                flesh.lerp(white, (0.85 * glint).max(0.29 * lenticel)),
            )
        });
        m.hinge(CREST, [0, 65, 0]);
        m.hinge(RIGHT_CREST, [0, 66, 0]);
        botany::branch(m, CREST, DARK, [0, 58, 0], [-8, 94, -4], [6, 3, 4]);
        botany::blade(m, CREST, DARK, [0, 66, -1], [-19, 78, -12], [6, 4, 1]);
        // The leaf has its own petiole down into the stem socket.
        m.taper(RIGHT_CREST, DARK, [0, 63, 0], [-3, 84, 0], 4, 3);
        botany::blade(m, RIGHT_CREST, DARK, [-5, 78, 0], [32, 96, 3], [10, 5, 3]);
    }
    let (y, z) = if tree { (31, 26) } else { (48, 34) };
    let (lid, _) = m.eye_joints(HEAD, y, 7);
    if tree || sour {
        for s in [-1, 1] {
            m.tilt(lid, WHITE, [13 * s, y, z - 2], [9, 6, 4], [0, 0, s * 32]);
        }
    }
    m.eyes(HEAD, [0, y, z], 12, 7);
    let jaw = m.jaw([0, y - 7, z - 7]);
    m.ball(jaw, INK, [0, y - 11, z], [if sour { 18 } else { 5 }, 6, 4]);
    m.ball(
        jaw,
        DARK,
        [0, y - 14, z + 3],
        [if sour { 10 } else { 3 }, 2, 2],
    );
    for (s, arm, _, _, foot) in SIDES {
        m.taper(foot, DARK, [s * 12, 23, 1], [s * 20, 7, 9], 8, 6);
        m.tilt(foot, DARK, [s * 21, 8, 9], [11, 8, 16], [0, 25 * s, 0]);
        botany::blade(m, arm, DARK, [s * 14, 42, 2], [s * 53, 21, 10], [12, 9, 5]);
        if tree {
            for i in [-1, 1] {
                botany::blade(
                    m,
                    arm,
                    DARK,
                    [0, 51, 10 * i],
                    [s * 47, 31, 32 * i],
                    [10, 8, 5 * i],
                );
            }
        }
        if sour {
            m.brow([s * 13, y + 8, z - 4], DARK, [9, 3, 4], s * 24);
            // Fermentation freckles lie within the inflated cheek.
            let fruit = m.pigment(LIGHT);
            let fizz = m.pigment(DARK);
            let white = m.pigment(WHITE);
            m.surface(arm, "cider", [36, 24], |row, a| {
                let t = row as f32 / 24.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).sqrt();
                let point = Vec3::new(
                    s as f32 * 34. + 16. * x * span,
                    20. + 39. * t,
                    17. + 16. * f * span,
                );
                let bubble = (0.5 + 0.5 * (7. * a + 3. * t).cos()).powi(4)
                    * (0.5 + 0.5 * (25. * t).sin()).powi(3);
                (
                    point,
                    fruit
                        .lerp(fizz, 0.26 + 0.7 * bubble)
                        .lerp(white, 0.35 * bubble),
                )
            });
            m.taper(
                HEAD,
                WHITE,
                [s * 9, y - 7, z + 2],
                [s * 8, y - 16, z + 5],
                4,
                0,
            );
        }
    }
}

fn crocus(m: &mut Model, name: &str) {
    let open = name != "pasquib";
    let cape = name == "vernacape";
    m.ball(BODY, DARK, [0, 34, 0], [17, 21, 16]);
    m.ball(HEAD, INK, [0, 60, 0], [23, 24, 21]);
    let (_, gaze) = m.eye_joints(HEAD, 60, 6);
    m.pair(gaze, WHITE, [9, 60, 19], [3, 6, 3]);
    botany::blade(m, CREST, WHITE, [0, 74, 7], [1, 103, -8], [17, 12, -1]);
    for (s, arm, tip, crest, foot) in SIDES {
        m.leaf(foot, DARK, [0, 33, 0], [17 * s, 0, 6], 7, 9);
        let light = m.pigment(LIGHT);
        let dark = m.pigment(DARK);
        let white = m.pigment(WHITE);
        let side = s as f32;
        // Cupped bonnet with a snowy scalloped edge. The bud holds
        // the two tips together until its lateral petals unfold.
        m.surface(crest, "bonnet", [36, 26], |row, a| {
            let t = row as f32 / 26.;
            let (f, x) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.67);
            let spread = if cape {
                24. * t
            } else if open {
                11. * t
            } else {
                0.
            };
            let point = Vec3::new(
                side * (17. * span + spread) + 16. * span * x,
                37. + (63. + side * 3.) * t,
                -5. + span * (18. * f - 6. * (5. * x).cos()) + 8. * t,
            );
            let frost = ((t - 0.68 + 0.09 * (6. * x).cos()) * 8.).clamp(0., 1.);
            let vein = span * (1. - 7. * (x.abs() - 0.53 * t).abs()).max(0.);
            (
                point,
                dark.lerp(light, (1.5 * t).min(1.))
                    .lerp(white, frost.max(0.42 * vein)),
            )
        });
        botany::blade(m, crest, LIGHT, [0, 44, -5], [s * 8, 94, -14], [17, 10, -9]);
        botany::blade(
            m,
            arm,
            LIGHT,
            [-s * 4, 28, 5],
            [
                s * (if open { 49 } else { 34 }),
                if open { 40 } else { 65 },
                11,
            ],
            if open { [13, 10, 6] } else { [11, 9, 2] },
        );
        botany::blade(
            m,
            BODY,
            LIGHT,
            [0, 22, -4],
            [s * if open { 28 } else { 15 }, 51, -22],
            [10, 6, -3],
        );
        if open {
            botany::blade(m, crest, LIGHT, [0, 45, -8], [s * 48, 76, -3], [14, 12, 3]);
        }
        if cape {
            for i in 0..3 {
                botany::blade(
                    m,
                    tip,
                    DARK,
                    [s * 2, 47, -2],
                    [s * (66 - 16 * i), 7 + i * 3, -13 - i * 11],
                    [15, 10, -4],
                );
                botany::blade(
                    m,
                    tip,
                    WHITE,
                    [s * 5, 44, -1],
                    [s * (62 - 16 * i), 12 + i * 3, -5 - i * 11],
                    [3, 3, -2],
                );
            }
            m.leaf(BODY, LIGHT, [s * 5, 39, 5], [s * 27, 3, 14], 13, 7);
            m.leaf(arm, WHITE, [s * 6, 48, 11], [s * 34, 33, 20], 7, 5);
        }
    }
}

fn milkweed(m: &mut Model, name: &str) {
    let stage = match name {
        "podlet" => 0,
        "flossail" => 1,
        _ => 2,
    };
    m.taper(BODY, DARK, [0, 7, 0], [0, 40, 0], 7, 18);
    m.ball(HEAD, LIGHT, [0, 32, 2], [18, 22, 17]);
    m.eyes(HEAD, [0, 32, 17], 8, 5);
    botany::mouth(m, [25, 18], [4.5, if stage == 0 { 1.2 } else { 2.6 }]);
    for (s, arm, tip, crest, foot) in SIDES {
        m.ball(foot, DARK, [8 * s, 8, 0], [7, 7, 9]);
        botany::blade(m, arm, DARK, [7 * s, 34, 0], [s * 37, 18, 6], [10, 8, 4]);
        botany::blade(m, BODY, DARK, [0, 12, -2], [s * 16, 41, -15], [9, 6, -4]);
        if stage == 0 {
            m.taper(foot, DARK, [s * 3, 32, 0], [s * 8, 8, 0], 6, 5);
            botany::blade(m, crest, DARK, [s * 9, 10, -4], [8, 76, 3], [16, 13, -9]);
            botany::blade(m, crest, LIGHT, [s * 13, 23, 4], [8, 76, 3], [12, 9, 3]);
        } else {
            m.hinge(crest, [3 * s, 58, 0]);
            m.taper(crest, DARK, [0, 43, 0], [5 * s, 79, 0], 4, 2);
            for j in [-1, 0, 1] {
                m.leaf(crest, DARK, [0, 62, 0], [s * 28, 77, j * 14], 3, 3);
            }
            let floss = m.pigment(WHITE);
            let shade = m.pigment(LIGHT);
            let side = s as f32;
            // A shallow radial canopy with a distinct rolled hem and
            // a contrasting underside. The first sail is triangular.
            m.surface(crest, "sail", [44, 26], |row, a| {
                let t = row as f32 / 26.;
                let (f, x) = a.sin_cos();
                let width = (PI * t)
                    .sin()
                    .max(0.)
                    .powf(if stage == 1 { 0.83 } else { 0.52 });
                let ridge = (12. * f + (4. * t).sin()).cos();
                let length = if stage == 1 { 52. } else { 63. };
                let point = Vec3::new(
                    side * (length * t - 6. + 2.8 * ridge * width * t),
                    74. + 14. * width - 9. * t - width * (7. * x * side + 7. * f * f + 2.6 * ridge),
                    37. * width * f,
                );
                let underside = (0.63 + side * x * 0.62 + 0.21 * ridge).clamp(0., 1.);
                let silk = (0.5 + 0.5 * ridge).powi(4);
                (point, floss.lerp(shade, underside.max(silk * 0.4)))
            });
            m.taper(arm, DARK, [s * 2, 34, 0], [s * 24, 26, 3], 8, 6);
            if stage == 2 {
                botany::blade(m, tip, LIGHT, [s * 17, 26, 2], [s * 42, 9, 11], [7, 6, -3]);
            }
        }
    }
}

fn woodsman(m: &mut Model, name: &str) {
    let straw = name == "crowscare";
    let moss = name == "vergloom";
    let w = if straw { 14 } else { 29 };
    let bark = m.pigment(DARK);
    let leaf = m.pigment(LIGHT);
    m.surface(BODY, "mantle", [44, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let ridge = (12. * a + 2. * (6. * t).sin()).cos();
        let width = (PI * t).sin().max(0.).powf(0.46) * (w as f32 + 2. * ridge + 7. * t);
        let point = Vec3::new(width * x, 11. + 58. * t, width * f);
        let marking = if straw || moss {
            0.12 * (1. + ridge)
        } else {
            0.27 + 0.27 * (8. * a).sin() * (19. * t).sin()
        };
        (point, bark.lerp(leaf, marking))
    });
    m.ball(
        HEAD,
        if moss { DARK } else { LIGHT },
        [0, 72, 1],
        [21, 22, 20],
    );
    m.eyes(HEAD, [0, 74, 20], 9, 5);
    for (s, arm, tip, crest, foot) in SIDES {
        m.hinge(arm, [s * (w - 6), 54, 1]);
        m.hinge(tip, [s * (w + 14), 37, 10]);
        m.brow(
            [s * 10, 81, 17],
            if straw { INK } else { DARK },
            [8, 3, 5],
            s * if straw { 18 } else { 29 },
        );
        if straw {
            for i in 0..3 {
                m.leaf(
                    HEAD,
                    LIGHT,
                    [s * 6, 62, 4 * i],
                    [s * (27 + i * 3), 58 - i * 3, 5 * i],
                    4,
                    3,
                );
            }
        }
        if moss {
            // Frame the eyes with uneven locks. The tips reach past the
            // beard but the strand stays at the temple when the head dips.
            botany::blade(
                m,
                crest,
                LIGHT,
                [s * 13, 92, 2],
                [s * 26, 45 + s * 16, 27],
                [6, 5, 5],
            );
        }
        let hip = if straw {
            [s * 5, 49, 0]
        } else {
            [s * w / 2, 32, 0]
        };
        m.taper(foot, DARK, hip, [s * (w - 4), 5, 4], w / 3, w / 2);
        m.ball(foot, LIGHT, [s * (w - 4), 6, 9], [w / 2, 6, 16]);
        botany::branch(
            m,
            arm,
            DARK,
            [s * (w - 5), 56, 1],
            [s * (w + 16), 37, 10],
            [w / 2, w / 3, 6],
        );
        if straw {
            // A binding of straw around the wrist overlaps the swinging palm.
            m.taper(arm, LIGHT, [s * 27, 40, 9], [s * 33, 31, 13], 5, 6);
            m.taper(tip, LIGHT, [s * 27, 40, 9], [s * 32, 32, 12], 4, 5);
        }
        m.ball(tip, LIGHT, [s * (w + 18), 32, 12], [w / 2, w / 2, w / 2]);
        for i in -1..=1 {
            botany::branch(
                m,
                tip,
                DARK,
                [s * (w + 18 + i * 5), 33, 14],
                [s * (w + 21 + i * 8), 12 + 5 * i * i, 23],
                [5, 1, 6],
            );
            if !straw {
                botany::blade(
                    m,
                    crest,
                    if moss { LIGHT } else { DARK },
                    [s * (20 + 5 * i), 87, -2],
                    [s * (28 + 5 * i), if moss { 25 } else { 49 }, 18],
                    [9, 8, 4],
                );
                botany::blade(
                    m,
                    crest,
                    LIGHT,
                    [s * (11 + 6 * i), 88, -3],
                    [
                        s * (18 + 9 * i),
                        if moss { 10 + s * 4 + 3 * i } else { 33 + i * 6 },
                        -32,
                    ],
                    [12, 11, -9],
                );
            }
        }
        if !straw {
            for i in -2..=2 {
                m.leaf(
                    arm,
                    LIGHT,
                    [s * (w - 4), 69, 7 * i],
                    [s * (w + 17), if moss { 19 } else { 40 }, 10 * i],
                    9,
                    7,
                );
            }
        }
    }
    if straw {
        // The crow shadow perches on the straw head, folded flight
        // feathers reaching back from the brim on one side.
        m.tilt(CREST, INK, [13, 94, -8], [13, 10, 16], [-14, 15, 20]);
        m.taper(CREST, INK, [6, 96, -5], [-17, 94, 5], 7, 0);
        m.ball(CREST, WHITE, [6, 98, 1], [2; 3]);
        for i in 0..4 {
            botany::blade(
                m,
                CREST,
                INK,
                [9, 91, -7],
                [33 + i * 6, 124 - i * 6, -18],
                [7, 5, -3],
            );
        }
        m.tilt(CREST, LIGHT, [0, 84, 0], [21, 5, 20], [0, 0, -10]);
        m.taper(HEAD, INK, [0, 69, 16], [0, 65, 34], 7, 0);
    } else {
        for side in [-1, 1] {
            m.taper(CREST, DARK, [side * 7, 87, 1], [side * 17, 112, -10], 7, 2);
            m.taper(
                CREST,
                DARK,
                [side * 12, 98, -4],
                [side * 29, 108, -11],
                5,
                1,
            );
        }
        for i in -2..=2 {
            m.leaf(
                CREST,
                LIGHT,
                [i * 8, 71, -9],
                [i * 10, 106 - i * i * 3, 0],
                8,
                11,
            );
            m.leaf(
                HEAD,
                DARK,
                [i * 5, 68, 14],
                [i * 9, 33 + i * i * 3, 28],
                8,
                9,
            );
        }
    }
}

fn beet(m: &mut Model, name: &str) {
    let root = name == "zapsap";
    let old = name == "beetynamo";
    let light = m.pigment(LIGHT);
    let vein = m.pigment(DARK);
    if old {
        // Two arched root lobes meet beneath the crown. The lower
        // junction is hollow so the background shows through the bulb.
        for s in [-1., 1.] {
            m.surface(BODY, "root-ring", [32, 24], |row, a| {
                let t = row as f32 / 24.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.);
                let w = span.powf(0.51) * (15. + 4. * t);
                let point = Vec3::new(s * (8. + 23. * span) + w * x, 8. + 54. * t, w * f);
                (
                    point,
                    light.lerp(vein, 0.13 * (0.5 + 0.5 * (7. * a + 4. * t).sin()).powi(3)),
                )
            });
        }
        m.tilt(BODY, LIGHT, [0, 13, -2], [23, 7, 9], [0, 0, 0]);
        m.tilt(HEAD, LIGHT, [0, 64, 1], [17, 19, 15], [0, 0, -7]);
        m.eyes(HEAD, [0, 65, 15], 7, 4);
        botany::mouth(m, [59, 15], [4., -0.8]);
    } else {
        m.surface(HEAD, "bulb", [44, 26], |row, a| {
            let t = row as f32 / 26.;
            let (front, across) = a.sin_cos();
            let width = (PI * t).sin().max(0.).powf(0.67) * (17. + 21. * t);
            let rib = (7. * a + 1.6 * t).cos();
            let point = Vec3::new(
                across * width,
                8. + 64. * t,
                (0.91 + 0.025 * rib) * width * front + 2.,
            );
            (point, light.lerp(vein, 0.11 * (0.5 + 0.5 * rib).powi(3)))
        });
        m.eyes(HEAD, [0, 43, 26], 11, 6);
        botany::mouth(m, [36, 26], [5., if root { 1.1 } else { 2.4 }]);
        m.pair(HEAD, WHITE, [16, 36, 22], [4, 2, 3]);
    }
    for (s, arm, tip, crest, foot) in SIDES {
        if !old {
            botany::branch(m, foot, DARK, [9 * s, 40, -3], [17 * s, 10, 7], [9, 7, -4]);
        }
        m.leaf(foot, LIGHT, [13 * s, 24, 0], [27 * s, 1, 16], 10, 12);
        if old {
            m.taper(foot, LIGHT, [27 * s, 28, 0], [16 * s, 8, 8], 11, 6);
        }
        for i in 0..if old {
            3
        } else if root {
            1
        } else {
            2
        } {
            m.taper(
                crest,
                DARK,
                [0, 60, 0],
                [s * 21, 88 - 10 * i, 12 * i - 6],
                4,
                4,
            );
            let side = s as f32;
            let layer = i as f32;
            m.surface(crest, "beet-leaf", [28, 22], |row, a| {
                let t = row as f32 / 22.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.68);
                let lobe = 1. + 0.18 * (7. * PI * t + layer).sin();
                let point = Vec3::new(
                    side * (3. + 51. * t),
                    64. + if root {
                        26. * t
                    } else {
                        31. * span - 10. * t - 13. * layer
                    } - side * x * 11. * span * lobe,
                    -7. + layer * 9. + span * (7. * f + 4. * x.abs()),
                );
                let stripe = (1. - 5. * x.abs()).max(0.);
                let fork = (0.5 + 0.5 * (19. * t - 6. * x.abs()).cos()).powi(5);
                (
                    point,
                    vein.lerp(light, 0.58 * stripe.max(span * fork * 0.54)),
                )
            });
        }
        if !root {
            botany::branch(
                m,
                arm,
                LIGHT,
                [s * 20, 38, 0],
                [s * 37, 23, 10],
                [10, if old { 15 } else { 8 }, 3],
            );
            for i in -1..=1 {
                botany::branch(
                    m,
                    tip,
                    LIGHT,
                    [s * (35 + 6 * i), 26, 11],
                    [s * (41 + 10 * i), 5 + i * i * 4, 25],
                    [7, 1, 6],
                );
            }
        }
    }
}

fn acorn(m: &mut Model, name: &str) {
    let oak = name == "burroot";
    m.ball(HEAD, LIGHT, [0, 47, 9], [23, 21, 20]);
    m.eyes(HEAD, [0, 46, 27], 10, 5);
    botany::mouth(m, [39, 27], [6., if oak { -1. } else { 2. }]);
    let cap = m.pigment(DARK);
    let burr = m.pigment(LIGHT);
    m.surface(BODY, "nut", [48, 24], |row, a| {
        let t = row as f32 / 24.;
        let (f, x) = a.sin_cos();
        let ridge = (10. * a + 1.3 * t).cos();
        let span = (PI * t).sin().max(0.).powf(0.57) * (0.89 + 0.25 * t + 0.035 * ridge);
        let width = if oak { 35. } else { 23. };
        let p = Vec3::new(x * width * span, 6. + 50. * t, 24. * f * span);
        (p, burr.lerp(cap, 0.24 * (0.5 + 0.5 * ridge).powi(4) * span))
    });
    m.surface(CREST, "acorn-cup", [60, 20], |row, a| {
        let t = row as f32 / 20.;
        let (f, x) = a.sin_cos();
        let fringe = (15. * a + 3. * t).cos();
        let span = (PI * t).sin().max(0.).powf(0.54);
        let radius = (30. + 2. * fringe) * span;
        let point = Vec3::new(
            x * radius,
            54. + 20. * t + span * fringe * 2.,
            3. + radius * f,
        );
        let scale = (0.5 + 0.5 * (31. * t + 2. * fringe).cos()).powi(4);
        (point, cap.lerp(burr, 0.12 * (1. + fringe) + 0.21 * scale))
    });
    for (s, arm, tip, crest, foot) in SIDES {
        m.taper(foot, LIGHT, [s * 10, 27, 2], [s * 18, 6, 8], 10, 7);
        for i in 0..if oak { 3 } else { 1 } {
            let side = s as f32;
            m.surface(crest, "oak-leaf", [24, 24], |row, a| {
                let t = row as f32 / 24.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.64);
                let lobe = span * (11. + 3.5 * (6. * PI * t).cos());
                let point = Vec3::new(
                    side * (45. + i as f32 * 6.) * t,
                    66. + (31. - 13. * i as f32) * t - side * lobe * x + 9. * span,
                    3. - 12. * i as f32 * t + span * (6. * f + 4. * x.abs()),
                );
                (point, cap.lerp(burr, 0.48 * (1. - 5. * x.abs()).max(0.)))
            });
        }
        if oak {
            botany::blade(m, crest, DARK, [0, 64, -4], [s * 18, 82, -40], [15, 10, -3]);
            m.leaf(arm, DARK, [0, 40, -7], [s * 57, 48, -21], 14, 14);
            for i in -1..=1 {
                botany::branch(
                    m,
                    tip,
                    LIGHT,
                    [s * 24, 24, 4 * i],
                    [s * (49 - i * i * 7), 6, 23 * i],
                    [11, 3, 5 * i],
                );
            }
        } else {
            m.taper(arm, LIGHT, [5 * s, 40, 2], [22 * s, 31, 10], 8, 7);
            m.ball(arm, LIGHT, [s * 22, 31, 10], [8, 10, 9]);
        }
    }
}
