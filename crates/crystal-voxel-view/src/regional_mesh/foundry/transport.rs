//! Snow removal, ore carts and Lake Superior shipping.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, RIGHT_CREST, SIDES, WHITE, visor};

fn authored_plow(m: &mut Model, name: &str) {
    let wide = name == "plowzer";
    let w = if wide { 46 } else { 32 };
    super::super::starter_sculpts::append(m, name);
    visor(m, 63, 39, 12);
    for (s, arm, _, _, _) in SIDES {
        let lamp = if s < 0 { CREST } else { RIGHT_CREST };
        m.hinge(lamp, [s * 18, 64, 11]);
        m.hinge(arm, [s * w / 2, 35, 19]);
        m.brow([s * 12, 70, 40], DARK, [12, 3, 5], s * if wide { 25 } else { 12 });
    }
}

pub(super) fn plow(m: &mut Model, name: &str) {
    if matches!(name, "scraplow" | "plowzer") {
        authored_plow(m, name);
        return;
    }
    let wide = name == "plowzer";
    let slush = name == "sludgeski";
    let w = if wide { 46 } else { 32 };
    m.block(BODY, DARK, [0, 39, -10], [w, 26, 32]);
    m.block(HEAD, LIGHT, [0, 56, 13], [30, 19, 26]);
    if slush {
        m.ball(HEAD, WHITE, [0, 69, 13], [32, 17, 30]);
        for i in -2..=2 {
            m.leaf(
                HEAD,
                WHITE,
                [i * 9, 78, 21],
                [i * 14, 68 - 3 * i * i, 45 - 2 * i * i],
                9,
                9,
            );
        }
    } else {
        if wide {
            m.tilt(HEAD, DARK, [0, 73, 24], [33, 9, 25], [8, 0, 0]);
            m.tilt(HEAD, WHITE, [0, 79, 23], [29, 6, 24], [8, 0, 0]);
            m.block(BODY, DARK, [0, 48, -43], [25, 20, 7]);
            m.pair(BODY, LIGHT, [19, 48, -49], [3, 16, 2]);
        } else {
            m.tilt(HEAD, WHITE, [-5, 74, 11], [7, 5, 28], [0, 0, -8]);
        }
        m.block(BODY, INK, [0, 41, -42], [14, 11, 3]);
        for y in [35, 41, 47] {
            m.block(BODY, LIGHT, [0, y, -45], [11, 1, 2]);
        }
        if wide {
            m.block(BODY, INK, [0, 49, -51], [13, 12, 3]);
            for x in -2..=2 {
                m.block(BODY, LIGHT, [x * 5, 49, -54], [1, 10, 2]);
            }
        }
    }
    visor(m, 63, 39, 12);
    m.block(BODY, LIGHT, [0, 33, -41], [w - 6, 4, 3]);
    m.pair(BODY, WHITE, [w - 9, 45, -41], [5, 5, 3]);
    for (s, arm, _, foot, hind) in SIDES {
        let lamp = if s < 0 { CREST } else { RIGHT_CREST };
        m.hinge(lamp, [s * 18, 64, 11]);
        m.hinge(
            arm,
            if slush {
                [s * 23, 59, 1]
            } else {
                [s * w / 2, 35, 19]
            },
        );
        m.brow(
            [s * 12, 70, 40],
            if slush { WHITE } else { DARK },
            [12, 3, 5],
            s * if wide { 25 } else { 12 },
        );
        m.block(foot, DARK, [s * (w - 5), 14, 19], [13, 14, 16]);
        m.block(hind, DARK, [s * (w - 5), 14, -29], [13, 14, 16]);
        if !slush {
            // Each half of the snow blade rides on its own sleeved ram.
            // Seat the inner end well inside the chassis as the arm lifts.
            let x = s * w / 2;
            m.taper(arm, DARK, [x, 35, -3], [x, 34, 54], 8, 8);
            m.taper(arm, LIGHT, [x, 35, 14], [x, 34, 30], 11, 10);
            m.taper(
                foot,
                DARK,
                [s * (w - 12), 41, 8],
                [s * (w - 5), 14, 19],
                10,
                9,
            );
            m.taper(
                hind,
                DARK,
                [s * (w - 12), 41, -19],
                [s * (w - 5), 14, -29],
                10,
                9,
            );
            // Sweep the rolled blade from the prow to the side.
            // The top curls forward and the cutting edge catches light.
            let [metal, edge, shade] = [LIGHT, WHITE, DARK].map(|i| m.pigment(i));
            m.surface(arm, "snow blade", [36, 36], |row, a| {
                let t = row as f32 / 36.;
                let (face, up) = a.sin_cos();
                let up = -s as f32 * up;
                let span = (36. * t.min(1. - t)).min(1.);
                let curl = up * span;
                let top = curl.max(0.);
                let scoop = if wide {
                    10. * top * t * t
                } else {
                    -5. * top * t
                };
                let sweep = if wide {
                    73. - 39. * t + 9. * t * t
                } else {
                    61. - 14. * t
                };
                let rib = if wide {
                    (6. * PI * t).cos().max(0.).powi(2)
                } else {
                    0.
                };
                let p = Vec3::new(
                    s as f32 * (-5. + (w + 19) as f32 * t + top * t * 4.),
                    31. + curl * (22. + 4. * t) + scoop,
                    sweep + 11. * curl * curl + (6. + 2. * rib) * face * span,
                );
                let tint = if up > 0.83 || up < -0.9 {
                    edge
                } else if (if wide { rib > 0.6 } else { row % 12 == 0 }) || up < -0.72 || face < 0.
                {
                    shade
                } else {
                    metal
                };
                (p, tint)
            });
            if wide {
                m.taper(lamp, DARK, [s * 18, 64, 11], [s * 28, 88, 11], 6, 8);
                m.taper(lamp, DARK, [s * 28, 88, 4], [s * 28, 88, 20], 11, 10);
                m.ball(lamp, WHITE, [s * 28, 88, 20], [8, 8, 4]);
                m.tilt(BODY, DARK, [s * 38, 37, 0], [14, 8, 41], [7, 0, 0]);
            } else {
                m.taper(lamp, DARK, [s * 18, 64, 11], [s * 21, 84, 7], 4, 4);
                m.block(lamp, DARK, [s * 21, 84, 7], [8, 8, 8]);
                m.block(lamp, WHITE, [s * 21, 85, 14], [6, 5, 3]);
            }
            m.taper(
                BODY,
                DARK,
                [s * (w - 6), 45, -31],
                [s * (w + 2), 70, -34],
                6,
                5,
            );
            m.taper(
                BODY,
                INK,
                [s * (w + 2), 68, -34],
                [s * (w + 2), 73, -34],
                5,
                5,
            );
            for (joint, z) in [(foot, 19), (hind, -29)] {
                // Tread blocks around the exposed shoulder of each tire.
                for i in -2..=2 {
                    let angle = i as f32 * PI / 5.;
                    let y = 14 + (13. * angle.cos()).round() as i32;
                    let depth = z + (13. * angle.sin()).round() as i32;
                    m.tilt(
                        joint,
                        DARK,
                        [s * (w + 2), y, depth],
                        [5, 3, 3],
                        [36 * i, 0, 0],
                    );
                }
                for (hub, r, c) in [(4, 14, INK), (9, 10, LIGHT), (11, 6, DARK)] {
                    m.taper(joint, c, [s * w, 14, z], [s * (w + hub), 14, z], r, r);
                }
            }
        } else {
            let [runner, cap] = [LIGHT, WHITE].map(|i| m.pigment(i));
            m.surface(foot, "ski", [20, 32], |row, theta| {
                let t = row as f32 / 32.;
                let r = (t * PI).sin().max(0.).powf(0.3);
                let (down, side) = theta.sin_cos();
                let lift = 19. * ((t - 0.72) / 0.28).max(0.).powi(2);
                let p = Vec3::new(
                    (s * 34) as f32 + 13. * r * side,
                    5. - 4. * down * r + lift,
                    105. * t - 34.,
                );
                (p, runner.lerp(cap, (side.abs() * 3. - 2.).clamp(0., 1.)))
            });
            m.leaf(arm, LIGHT, [s * 20, 64, 0], [s * 58, 16, 31], 15, 15);
            m.taper(HEAD, WHITE, [s * 10, 49, 37], [s * 13, 26, 43], 7, 0);
            m.leaf(HEAD, DARK, [s * 9, 71, 11], [s * 24, 100, -9], 9, 8);
            m.taper(HEAD, LIGHT, [s * 18, 89, -2], [s * 15, 105, -5], 6, 1);
            m.leaf(arm, WHITE, [s * 24, 73, -3], [s * 52, 34, 27], 17, 14);
            m.tilt(arm, DARK, [s * 50, 27, 23], [11, 9, 12], [18, 0, s * 22]);
            for x in -1..=1 {
                m.taper(
                    arm,
                    LIGHT,
                    [s * 50 + x * 6, 29, 30],
                    [s * 50 + x * 7, 15, 43 - x * x * 4],
                    4,
                    1,
                );
            }
            for i in 0..3 {
                m.leaf(
                    BODY,
                    LIGHT,
                    [s * 24, 61, -6 - 10 * i],
                    [s * (43 - i * 2), 28 + 3 * i, -23 - 12 * i],
                    10,
                    8,
                );
                m.leaf(
                    BODY,
                    WHITE,
                    [s * (8 + 9 * i), 68, -20],
                    [s * (15 + 9 * i), 37 - 5 * i, -51],
                    11,
                    9,
                );
            }
        }
        if wide || slush {
            for i in -1..=1 {
                m.ball(
                    BODY,
                    WHITE,
                    [s * (w - 8), 63, -15 + 19 * i],
                    [16, 17 - i * i * 5, 16],
                );
            }
        }
    }
}

pub(super) fn ship(m: &mut Model, name: &str) {
    if matches!(name,"tugget"|"lakernaut") {
        super::tug_authored::append(m,name);
        let large=name=="lakernaut";
        let w=if large {38}else{24};
        let cabin=if large {68}else{59};
        visor(m,cabin,31,if large {13}else{10});
        for (s,arm,tip,_,_) in SIDES {
            m.brow([s*11,cabin+8,31],LIGHT,[12,4,6],s*if large {19}else{8});
            m.hinge(arm,[s*(w-7),44,6]);
            m.hinge(tip,[s*(w+3),38,9]);
        }
        m.hinge(CREST,[if large {-15}else{0},cabin+4,-6]);
        if large {m.hinge(RIGHT_CREST,[15,cabin+4,-6]);}
        return;
    }
    let wreck = name == "wreckquiem";
    let large = name == "lakernaut";
    let w = if large { 38 } else { 24 };
    let [iron, brass, foam] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    // A broad transom and a narrow bow, riding higher out of the water
    // on the lake carrier. Broken planks catch light on the wreck.
    m.surface(BODY, "hull", [48, 32], |row, theta| {
        let t = row as f32 / 32.;
        let (bow, side) = theta.sin_cos();
        let r = (PI * t).sin().max(0.).powf(if large { 0.2 } else { 0.39 });
        let keel = 0.75 + 0.42 * t;
        let point = bow.max(0.).powi(4);
        let sheer = if large { 13. } else { 6. };
        let x = side * w as f32 * r * keel * (1. - point * 0.25);
        let z = r * (bow * 30. + point * if large { 12. } else { 4. });
        let list = if wreck {
            0.18 * x + 2.8 * (theta * 7.).cos() * r
        } else {
            0.
        };
        let y = 14. + 44. * t + sheer * t * point * r + list;
        let band = if wreck {
            ((theta * 9. + t * 3.).cos() - 0.6).max(0.)
        } else {
            ((0.07 - (t - 0.28).abs()) * 19.).clamp(0., 1.)
        };
        let seam = if wreck {
            0.85 + 0.15 * (t * PI * 12.).cos()
        } else {
            1.
        };
        (Vec3::new(x, y, z), iron.lerp(brass, band) * seam)
    });
    m.block(BODY, LIGHT, [0, 30, -25], [w - 3, 3, 6]);
    for i in -1_i32..=1 {
        let x = i * if large { 19 } else { 14 };
        let z = if large { -34 } else { -30 + i.abs() * 3 };
        m.taper(BODY, LIGHT, [x, 44, -15], [x, 44, z], 7, 6);
        m.ball(BODY, INK, [x, 44, z], [4, 4, 2]);
    }
    let cabin = if large { 68 } else { 59 };
    m.block(
        HEAD,
        DARK,
        [0, cabin, 9],
        [if large { 30 } else { 22 }, 16, 21],
    );
    visor(m, cabin, 31, if large { 13 } else { 10 });
    m.tilt(
        HEAD,
        LIGHT,
        [0, cabin + 13, 16],
        [if large { 34 } else { 24 }, 4, 21],
        [-8, 0, if wreck { 13 } else { 0 }],
    );
    m.hinge(CREST, [0, cabin + 5, -5]);
    if wreck {
        // The torn sail still clings to the yardarm.
        for i in -2..=2 {
            let x = -5 + i * 8;
            m.taper(
                CREST,
                LIGHT,
                [x, 85 + i * 2, 0],
                [x - 4, 69 + i * i * 2, -8],
                5,
                1,
            );
        }
        m.taper(CREST, DARK, [0, 64, 0], [-7, 98, -5], 5, 3);
        m.tilt(CREST, LIGHT, [-5, 85, 0], [22, 3, 3], [0, 0, 14]);
        m.tilt(CREST, LIGHT, [6, 91, -5], [11, 6, 2], [0, 0, 18]);
        m.tilt(BODY, LIGHT, [0, 48, -26], [7, 28, 6], [0, 0, -36]);
        m.tilt(BODY, LIGHT, [-3, 41, -27], [6, 24, 6], [0, 0, 45]);
        m.tilt(HEAD, INK, [0, 55, 27], [23, 3, 6], [0, 0, 11]);
    } else {
        if large {
            for x in [-31, -12, 12, 31] {
                m.taper(BODY, DARK, [x, 56, -29], [x, 70, -29], 3, 2);
            }
            m.taper(BODY, LIGHT, [-32, 69, -29], [32, 69, -29], 3, 3);
        } else {
            // Coiled towing cable winds around a short stern winch.
            m.taper(BODY, DARK, [0, 44, -21], [0, 63, -21], 8, 8);
            for y in [52, 56, 60] {
                m.taper(BODY, LIGHT, [0, y - 2, -21], [0, y + 2, -21], 11, 11);
            }
            m.taper(BODY, DARK, [0, 62, -21], [0, 65, -21], 13, 13);
        }
        for (s, stack) in [(-1, CREST), (1, RIGHT_CREST)] {
            if !large && s > 0 {
                continue;
            }
            let x = if large { 15 * s } else { 0 };
            m.hinge(stack, [x, cabin + 4, -6]);
            m.taper(
                stack,
                LIGHT,
                [x, cabin + 4, -6],
                [x, cabin + 30, -10],
                8,
                10,
            );
            m.taper(
                stack,
                INK,
                [x, cabin + 26, -10],
                [x, cabin + 32, -10],
                11,
                11,
            );
            m.taper(
                stack,
                LIGHT,
                [x, cabin + 19, -8],
                [x, cabin + 23, -8],
                11,
                11,
            );
            m.surface(stack, "steam", [20, 30], |row, theta| {
                let t = row as f32 / 30.;
                let r = (PI * t).sin().max(0.).powf(0.46) * (9. + 1.8 * (t * 15.).sin());
                let (z, side) = theta.sin_cos();
                let blow = if large { s as f32 * 21. } else { 22. };
                let p = Vec3::new(
                    x as f32 + blow * t * t + r * side,
                    (cabin + 29) as f32 + 24. * t,
                    -10. - 24. * t * t + r * z,
                );
                (p, foam.lerp(iron, 0.26 * t))
            });
        }
    }
    let nose = if large { 42 } else { 34 };
    let width = if large { 26 } else { 18 };
    m.block(BODY, LIGHT, [0, 36, nose - 4], [width, 14, 8]);
    m.block(BODY, INK, [0, 36, nose + 3], [width - 3, 11, 3]);
    for i in -2..=2 {
        m.tilt(
            BODY,
            LIGHT,
            [i * (width - 4) / 2, 36, nose + 6],
            [2, 11, 2],
            [0, 0, if wreck { i * 7 } else { 0 }],
        );
    }
    for (s, arm, tip, foot, _) in SIDES {
        m.brow(
            [s * 11, cabin + 8, 31],
            if wreck { DARK } else { LIGHT },
            [12, 4, 6],
            s * if large { 19 } else { 8 },
        );
        if wreck {
            m.leaf(arm, DARK, [s * 8, 34, 16], [s * 45, 81, 20], 19, 11);
            m.tilt(arm, LIGHT, [s * 33, 64, 23], [4, 17, 6], [0, 0, -s * 41]);
            m.taper(arm, DARK, [s * 20, 42, 8], [s * 50, 73, 11], 8, 2);
            m.taper(tip, DARK, [s * 31, 56, 12], [s * 46, 12, 13], 5, 4);
            for i in 0..5 {
                m.ball(tip, DARK, [s * (33 + 3 * i), 55 - i * 10, 12], [5, 7, 5]);
            }
            m.taper(tip, LIGHT, [s * 45, 22, 13], [s * 45, 3, 13], 4, 5);
            for side in [-1, 1] {
                m.taper(
                    tip,
                    DARK,
                    [s * 45, 6, 13],
                    [s * 45 + side * 14, 13, 13],
                    5,
                    3,
                );
                m.taper(
                    tip,
                    DARK,
                    [s * 45 + side * 14, 11, 13],
                    [s * 45 + side * 16, 22, 13],
                    5,
                    0,
                );
            }
        } else {
            m.hinge(arm, [s * (w - 7), 44, 6]);
            m.hinge(tip, [s * (w + 3), 38, 9]);
            if large {
                for z in [-4, 11, 24] {
                    m.taper(HEAD, LIGHT, [s * 25, cabin, z], [s * 31, cabin, z], 6, 6);
                    m.taper(HEAD, INK, [s * 30, cabin, z], [s * 33, cabin, z], 4, 4);
                }
                m.block(BODY, DARK, [s * 19, 52, -21], [16, 10, 12]);
                for z in [-29, -22, -15] {
                    m.block(BODY, LIGHT, [s * 19, 61, z], [15, 2, 2]);
                }
            }
            m.taper(HEAD, LIGHT, [s * 12, 63, 0], [s * 34, 69, -12], 4, 7);
            m.taper(HEAD, INK, [s * 30, 68, -10], [s * 35, 70, -12], 4, 5);
            m.tilt(
                HEAD,
                LIGHT,
                [s * 13, cabin - 12, 26],
                [14, 3, 5],
                [0, 0, 18 * s],
            );
            m.taper(foot, DARK, [s * 12, 46, 0], [s * 18, 9, 6], 9, 10);
            m.block(foot, LIGHT, [s * 18, 9, 7], [16, 9, 17]);
            m.ball(arm, DARK, [s * w, 43, 0], [15, 16, 17]);
            m.ball(
                tip,
                LIGHT,
                [s * (w + 6), 33, 11],
                [if large { 20 } else { 11 }, 15, 16],
            );
            m.block(foot, DARK, [s * 18, 5, 9], [17, 5, 18]);
            for i in [-1, 1] {
                m.block(foot, LIGHT, [s * 18 + i * 7, 7, 25], [4, 4, 3]);
            }
            m.taper(arm, LIGHT, [s * w, 43, 0], [s * (w + 14), 43, 0], 11, 10);
            m.taper(arm, INK, [s * (w + 12), 43, 0], [s * (w + 16), 43, 0], 7, 7);
            if large {
                m.taper(
                    tip,
                    DARK,
                    [s * (w + 6), 34, 22],
                    [s * (w + 6), 34, 34],
                    12,
                    10,
                );
                m.ball(tip, INK, [s * (w + 6), 34, 34], [7, 7, 2]);
            }
        }
    }
}

pub(super) fn cart(m: &mut Model, name: &str) {
    let ghost = name == "haulgeist";
    let [iron, ore, spark, shadow] = [DARK, LIGHT, WHITE, INK].map(|i| m.pigment(i));
    // Fold the rolled lip back inside a deep ore hopper. The wider
    // haunted cart has glowing seams that continue around the rear.
    let profile = [
        (0., 18., iron),
        (0.7, 18., iron),
        (0.77, 23., ore),
        (0.78, 26., ore),
        (0.8, 28., iron),
        (0.88, 38., iron),
        (0.95, 49., iron),
        (1., 51., ore),
        (1., 56., ore),
        (0.92, 58., ore),
        (0.86, 56., iron),
        (0.78, 39., shadow),
        (0., 38., shadow),
    ];
    m.surface(BODY, "hopper", [48, 12], |row, theta| {
        let (r, y, paint) = profile[row as usize];
        let (z, x) = theta.sin_cos();
        let bevel = |v: f32| v.signum() * v.abs().powf(0.34);
        let p = Vec3::new(
            bevel(x) * r * if ghost { 46. } else { 39. },
            y,
            bevel(z) * r * 32.,
        );
        let crack = if ghost && (3..7).contains(&row) {
            ((theta * 12. + (y * 0.19).cos()).cos() - 0.72).max(0.) * 2.7
        } else {
            0.
        };
        (p, paint.lerp(ore, crack))
    });
    m.block(HEAD, DARK, [0, 43, 25], [21, 15, 9]);
    visor(m, 44, 33, 10);
    m.hinge(CREST, [0, 55, 0]);
    m.hinge(RIGHT_CREST, [17, 55, 0]);
    if ghost {
        // Wisps grow together at the heap, then peel off in opposite
        // directions as the cart's hands open.
        for i in -2_i32..=2 {
            let joint = if i > 0 { RIGHT_CREST } else { CREST };
            let h = (63 - 10 * i.abs()) as f32;
            m.surface(joint, "wisp", [20, 36], |row, theta| {
                let t = row as f32 / 36.;
                let (z, x) = theta.sin_cos();
                let r = (PI * t).sin().max(0.).powf(0.59) * (16. - 8. * t);
                let wave = (t * 8. + i as f32 * 0.43).sin() * 8.;
                let p = Vec3::new(
                    i as f32 * (13. + 5. * t) + wave + r * x,
                    47. + h * t,
                    5. - 21. * t * t + r * z,
                );
                let core = (z - 0.43 - 0.22 * t).max(0.);
                (p, ore.lerp(spark, core).lerp(iron, 0.75 * t * t))
            });
        }
    } else {
        m.tilt(CREST, LIGHT, [0, 65, -4], [15, 18, 15], [0, 0, 35]);
        m.tilt(CREST, WHITE, [-4, 72, 7], [4, 7, 3], [0, 0, -35]);
    }
    m.block(BODY, LIGHT, [0, 27, -27], [29, 3, 3]);
    for (s, arm, tip, foot, hind) in SIDES {
        m.brow(
            [s * 11, 52, 34],
            LIGHT,
            [12, 3, 4],
            s * if ghost { 21 } else { 8 },
        );
        m.hinge(arm, [s * 29, 47, 0]);
        m.hinge(tip, [s * 49, 37, 7]);
        for (j, z) in [(foot, 19), (hind, -19)] {
            // Slanted axle brackets stay seated inside the chassis.
            m.taper(j, DARK, [s * 24, 42, z / 2], [s * 31, 13, z], 7, 8);
            m.taper(j, DARK, [s * 25, 13, z], [s * 43, 13, z], 13, 13);
            m.taper(j, INK, [s * 41, 13, z], [s * 44, 13, z], 10, 10);
            m.taper(j, LIGHT, [s * 42, 13, z], [s * 47, 13, z], 7, 4);
            for i in -1..=1 {
                m.tilt(j, DARK, [s * 44, 13, z], [2, 11, 2], [i * 60, 0, 0]);
            }
        }
        m.ball(BODY, DARK, [s * 15, 58, 0], [17, 11, 18]);
        m.tilt(BODY, LIGHT, [s * 30, 37, -27], [3, 15, 3], [0, 0, -s * 9]);
        m.tilt(BODY, LIGHT, [s * 30, 37, 26], [3, 15, 3], [0, 0, -s * 9]);
        m.tilt(BODY, LIGHT, [s * 17, 61, 9], [11, 12, 10], [0, 0, -s * 35]);
        m.tilt(BODY, DARK, [s * 21, 63, -12], [13, 13, 12], [0, 0, s * 41]);
        if !ghost {
            m.taper(BODY, LIGHT, [s * 22, 51, -29], [0, 26, -27], 4, 3);
            m.taper(BODY, DARK, [s * 17, 49, -26], [s * 17, 48, -39], 5, 4);
            let stalk = if s < 0 { CREST } else { RIGHT_CREST };
            m.taper(stalk, LIGHT, [s * 14, 53, 3], [s * 30, 82, -6], 6, 3);
            m.tilt(stalk, LIGHT, [s * 27, 85, -6], [5, 10, 5], [0, 0, s * 33]);
            m.tilt(stalk, WHITE, [s * 25, 87, -2], [2, 4, 2], [0, 0, s * 33]);
            m.tilt(arm, DARK, [s * 35, 36, 1], [8, 13, 10], [0, 0, s * 29]);
            m.tilt(arm, LIGHT, [s * 37, 31, 6], [8, 7, 11], [0, 0, s * 29]);
        }
        if ghost {
            // Ghost fire leaks through splits along the rear seam.
            m.taper(BODY, LIGHT, [s * 23, 53, -29], [s * 9, 42, -29], 4, 2);
            m.taper(BODY, LIGHT, [s * 9, 42, -29], [s * 15, 36, -28], 3, 2);
            m.taper(BODY, LIGHT, [s * 15, 36, -28], [s * 4, 26, -26], 3, 0);
            m.leaf(BODY, LIGHT, [s * 19, 51, -24], [s * 36, 77, -35], 8, 6);
            m.leaf(arm, DARK, [s * 27, 51, 0], [s * 58, 33, 7], 11, 12);
            m.taper(tip, DARK, [s * 50, 44, 6], [s * 55, 23, 15], 9, 8);
            for i in -1..=1 {
                m.leaf(
                    tip,
                    LIGHT,
                    [s * (55 + i * 4), 35, 11],
                    [s * (48 + i * 9), 9 + i * i * 3, 30],
                    5,
                    5,
                );
            }
        }
    }
}
