//! State Fair food, winter clothing, paper sculpture and rhythm.

mod crafts;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, LIGHT, Model, RIGHT, RIGHT_FOOT,
    RIGHT_TIP, WHITE,
};

const SIDES: [(i32, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, LEFT_FOOT),
    (1, RIGHT, RIGHT_TIP, RIGHT_FOOT),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "flapip" | "stackajack" => griddle(m, name),
        "totlit" | "casserogre" => hotdish(m, name),
        "curdlet" | "squeakurd" => curd(m, name),
        "berryboo" | "muffiend" => muffin(m, name),
        "mitwist" | "mispair" | "shawlter" => crafts::mittens(m, name),
        "jotlet" | "memofold" | "recallisk" => crafts::paper(m, name),
        "doughlin" | "crumcone" | "pailbaron" => cookies(m, name),
        "pipulse" | "cadenset" | "valorythm" => rhythm(m, name),
        "chislet" | "buttermuse" => crafts::butter(m, name),
        "pipcorn" | "pufflare" | "popummel" => popcorn(m, name),
        _ => return false,
    }
    true
}

fn stance(m: &mut Model, span: i32) {
    let light = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    for (s, _, _, foot) in SIDES {
        m.taper(foot, DARK, [s * span / 2, 30, 0], [s * span, 8, 5], 9, 8);
        // A low, flared toe rolls up to meet a much narrower ankle.
        let side = s as f32;
        m.surface(foot, "toe", [32, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.46) * (1.16 - 0.36 * t);
            let dx = 11.8 * u * r * (1. + 0.22 * f);
            let dz = 17. * f * r + 8. - 10. * t;
            let p = Vec3::new(
                side * span as f32 + 0.92 * dx + 0.39 * side * dz,
                t * (17. - 4. * f * r),
                8. + 0.92 * dz - 0.39 * side * dx,
            );
            (p, light.lerp(dark, 0.44 * (1. - 4. * t).max(0.)))
        });
    }
}

fn face(m: &mut Model, y: i32, z: i32, [width, bend]: [f32; 2]) {
    m.eyes(HEAD, [0, y, z], 11, 6);
    smile(m, [y - 8, z], width, bend);
}

fn smile(m: &mut Model, [y, z]: [i32; 2], width: f32, bend: f32) {
    let lip = m.jaw([0, y, z - 3]);
    let ink = m.pigment(INK);
    let tint = m.pigment(LIGHT);
    m.surface(lip, "mouth", [18, 14], |row, a| {
        let t = row as f32 / 14.;
        let (f, x) = a.sin_cos();
        let w = (PI * t).sin().max(0.).powf(0.63);
        let point = Vec3::new(
            width * (2. * t - 1.),
            y as f32 + 1.5 * (t - 0.5) - w * (bend + 2.7 * x),
            z as f32 - 2. + w * (2.6 + 2.6 * f),
        );
        let tongue = ((x - 0.3) * 2.3).clamp(0., 1.) * w;
        (point, ink.lerp(tint, 0.68 * tongue))
    });
}

fn griddle(m: &mut Model, name: &str) {
    let tall = name == "stackajack";
    let syrup = m.pigment(DARK);
    let cake = m.pigment(LIGHT);
    let butter = m.pigment(WHITE);
    stance(m, 22);
    for layer in 0..if tall { 3 } else { 1 } {
        let joint = if layer == 2 || !tall { HEAD } else { BODY };
        // Flapip balances on its edge. Its evolution stacks the same
        // round cakes flat and spills a scalloped ribbon of syrup.
        m.surface(joint, "pancake", [56, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let phase = layer as f32 * 1.74;
            let rim = (1. - (2. * t - 1.).powi(6)).max(0.).powf(0.37);
            let drip = (0.5 + 0.5 * (9. * a + phase).cos()).powi(6);
            let crumb = (17. * a + phase).sin() * (19. * t - 3. * a).cos();
            let radius = rim * (39. + 1.3 * (7. * a + phase).cos() + 0.62 * crumb + 1.65 * drip);
            let point = if tall {
                Vec3::new(
                    radius * x + 1.6 * phase.sin(),
                    15. + layer as f32 * 21. + 23. * t + 1.4 * x * rim * phase.cos(),
                    radius * f,
                )
            } else {
                let edge = 2.1 * drip + 0.54 * crumb;
                Vec3::new(
                    radius * x,
                    50. - radius * f,
                    29. * t - 12. - edge * rim * (1. - t),
                )
            };
            let toasted = if tall {
                t < 0.24 || t > 0.87 - 0.43 * drip
            } else {
                t < 0.21
            };
            let edge = (1. - 10. * (t - 0.31).abs()).max(0.);
            let batter = cake
                .lerp(syrup, 0.09 + 0.09 * crumb)
                .lerp(butter, 0.32 * edge);
            let toast = if tall {
                syrup
            } else {
                let dapple = (0.5 + 0.5 * (11. * a + 5. * rim).cos()).powi(4) * rim;
                syrup.lerp(cake, 0.07 + 0.35 * dapple + 0.5 * (1. - rim))
            };
            (point, if toasted { toast } else { batter })
        });
    }
    let y = if tall { 69 } else { 52 };
    let z = if tall { 37 } else { 17 };
    m.block(
        CREST,
        WHITE,
        [3, if tall { 81 } else { 88 }, 2],
        [12, 4, 10],
    );
    for (s, arm, tip, _) in SIDES {
        m.leaf(arm, LIGHT, [s * 25, 43, 1], [s * 55, 37, 9], 12, 10);
        m.surface(tip, "syrup-curl", [24, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, x) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.53);
            let p = Vec3::new(
                s as f32 * (54. - 13. * t + 5. * span) + 9. * span * x,
                21. + 29. * t,
                10. + span * (10. * f + 2. * (7. * x).cos()),
            );
            let edge = (1. - 5. * (x - 0.38).abs()).max(0.);
            (p, syrup.lerp(cake, 0.56 * edge * span))
        });
        if tall {
            m.brow([s * 12, 76 + s, 34], WHITE, [10, 4, 6], s * 20 - 6);
        }
    }
    if tall {
        m.surface(HEAD, "syrup-beard", [36, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, x) = a.sin_cos();
            let span = (PI * t).sin().max(0.).powf(0.51);
            let point = Vec3::new(
                span * x * 23.,
                24. + 36. * t,
                34. + span * (8. * f + 3. * (12. * x).cos() - 3. * x * x),
            );
            (point, syrup.lerp(butter, 0.12 * span * (1. - x.abs())))
        });
    }
    face(m, y, z, if tall { [9., -0.7] } else { [8., 3.4] });
}

fn hotdish(m: &mut Model, name: &str) {
    let large = name == "casserogre";
    let w = if large { 32 } else { 21 };
    stance(m, w - 4);
    let crust = m.pigment(DARK);
    let gold = m.pigment(LIGHT);
    m.surface(BODY, "crust", [48, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let seam = (8. * a + 9. * t).cos() * (5. * a - 16. * t).sin();
        let fleck = (0.5 + 0.5 * (17. * a + 7. * t).cos()).powi(3)
            * (0.5 + 0.5 * (39. * t - 4. * a).cos()).powi(3);
        let r = (PI * t).sin().max(0.).powf(0.52) * (w as f32 + 6. + 3. * seam + 3.5 * fleck);
        let point = Vec3::new(r * x, 8. + 66. * t, r * f);
        (
            point,
            crust.lerp(gold, (t + 0.21 * seam + 0.55 * fleck).clamp(0., 1.)),
        )
    });
    m.tilt(
        HEAD,
        LIGHT,
        [0, 54, 6],
        [w + 1, 27, w],
        [0, 0, if large { 0 } else { 14 }],
    );
    if large {
        m.eyes(HEAD, [0, 56, w + 5], 11, 6);
    } else {
        face(m, 56, w + 5, [7., 2.5]);
    }
    for (s, arm, tip, _) in SIDES {
        if large {
            m.hinge(tip, [s * 36, 37, 8]);
            m.brow([s * 12, 64, 34], DARK, [10, 3, 5], s * 27);
            m.tilt(arm, LIGHT, [s * w, 43, 0], [16, 25, 17], [0, 0, 31 * s]);
            m.tilt(
                tip,
                DARK,
                [s * (w + 9), 30, 11],
                [14, 17, 15],
                [0, 0, -23 * s],
            );
        } else {
            m.leaf(arm, LIGHT, [s * 11, 39, -3], [s * 30, 32, 13], 9, 8);
            m.tilt(tip, DARK, [s * 26, 35, 6], [5, 7, 6], [0, 0, -16 * s]);
        }
        for i in 0..3 {
            // A few unbroken potato ridges stand proud of the crust.
            m.surface(HEAD, "crisp", [20, 14], |row, a| {
                let t = row as f32 / 14.;
                let (f, u) = a.sin_cos();
                let cut = (6. * a + 3. * t + i as f32).cos();
                let r = (1. - (2. * t - 1.).powi(4)).max(0.).sqrt() * (9. + 1.3 * cut);
                let point = Vec3::new(
                    s as f32 * (w as f32 - 6. * t - 3.) + r * u,
                    (34 + 12 * i) as f32 + 21. * t,
                    -12. + r * f + (3 * s * i) as f32,
                );
                (point, gold.lerp(crust, 0.21 * (1. - cut)))
            });
            if large {
                // Irregular edges and a toasted top on each baked tot.
                m.surface(CREST, "tot", [24, 16], |row, a| {
                    let t = row as f32 / 16.;
                    let (f, x) = a.sin_cos();
                    let ridge = (6. * a + 13. * t + i as f32).sin();
                    let r = (1. - (2. * t - 1.).powi(6)).max(0.).powf(0.42) * (10.8 + 0.9 * ridge);
                    let point = Vec3::new(
                        (s * (12 + i * 5)) as f32 + 3. * s as f32 * t + x * r,
                        (67 - i * 6) as f32 + 27. * t,
                        (1 - i * 13) as f32 + r * f,
                    );
                    (
                        point,
                        gold.lerp(crust, 0.11 * (1. + ridge) + 0.43 * t.powi(4)),
                    )
                });
                m.ball(tip, LIGHT, [s * (w + 2 + 6 * i), 26, 24], [5, 9, 5]);
            }
        }
    }
    if large {
        let jaw = m.jaw([0, 50, 30]);
        m.block(jaw, INK, [0, 44, 37], [16, 7, 4]);
        for x in [-12, -4, 4, 12] {
            m.taper(HEAD, WHITE, [x, 51, 41], [x, 44, 41], 4, 0);
        }
    }
}

fn curd(m: &mut Model, name: &str) {
    let fighter = name == "squeakurd";
    stance(m, if fighter { 27 } else { 15 });
    let cheese = m.pigment(LIGHT);
    let crust = m.pigment(DARK);
    m.surface(BODY, "curd", [36, 24], |row, a| {
        let t = row as f32 / 24.;
        let (f, x) = a.sin_cos();
        let lump = (3. * a + 6. * t).cos();
        let w = (PI * t).sin().max(0.).powf(0.5) * (23. + 4. * lump);
        (
            Vec3::new(x * w + 5. * (6. * t).sin(), 12. + 52. * t, f * w),
            cheese.lerp(crust, 0.27 * (1. - t)),
        )
    });
    m.tilt(HEAD, LIGHT, [0, 60, 4], [27, 19, 23], [0, 0, -12]);
    for s in [-1, 1] {
        // The asymmetrical cheese pulls hook back toward the brow.
        m.surface(CREST, "cheese-pull", [32, 22], |row, a| {
            let t = row as f32 / 22.;
            let (f, u) = a.sin_cos();
            let fold = (3. * a + 4. * t).cos();
            let span = (PI * t).sin().max(0.).powf(0.54);
            let r = span * (13. + 1.8 * fold);
            let point = Vec3::new(
                s as f32 * (7. + 20. * t + 6. * span) + r * u,
                55. + (36. - 4. * s as f32) * t,
                -3. + 13. * t * t + r * f,
            );
            let toast = (1. - 5. * (u - s as f32 * 0.62).abs()).max(0.);
            (
                point,
                cheese.lerp(crust, span * (0.52 * toast + 0.09 * (1. + fold))),
            )
        });
        m.leaf(HEAD, WHITE, [s * 4, 68, 24], [s * 20, 73, 15], 3, 3);
    }
    face(m, 60, 25, if fighter { [8., -1.] } else { [6., 2.7] });
    m.leaf(BODY, LIGHT, [3, 25, 0], [38, 40, -21], 9, 8);
    for (s, arm, tip, _) in SIDES {
        if fighter {
            m.hinge(tip, [s * 33, 38, 9]);
            m.taper(arm, DARK, [14 * s, 41, 0], [37 * s, 38, 10], 8, 10);
            m.surface(tip, "batter", [32, 22], |row, a| {
                let t = row as f32 / 22.;
                let (f, x) = a.sin_cos();
                let ridge = (4. * a + 2. * t).sin();
                let fold = (1. - 10. * (t - 0.33 + 0.12 * f).abs()).max(0.);
                let w = (PI * t).sin().max(0.).powf(0.47) * (18. + 2.6 * ridge - 2.1 * fold);
                (
                    Vec3::new(
                        s as f32 * 42. + x * w,
                        23. + 4. * s as f32 + 38. * t,
                        17. + f * w,
                    ),
                    crust.lerp(cheese, (t + 0.18 * ridge - 0.45 * fold).clamp(0., 1.)),
                )
            });
        } else {
            m.tilt(arm, LIGHT, [21 * s, 39, 3], [11, 17, 12], [0, 0, -35 * s]);
        }
    }
}

fn muffin(m: &mut Model, name: &str) {
    let baked = name == "muffiend";
    stance(m, 19);
    if baked {
        let paper = m.pigment(LIGHT);
        let berry = m.pigment(DARK);
        m.surface(BODY, "wrapper", [64, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, x) = a.sin_cos();
            let pleat = (16. * a).cos();
            let r =
                (23. + 12. * t + 1.8 * pleat) * (1. - (2. * t - 1.).powi(18)).max(0.).powf(0.37);
            (
                Vec3::new(x * r, 14. + 42. * t + 2.8 * pleat * t, f * r),
                paper.lerp(berry, 0.53 * (0.5 + 0.5 * pleat)),
            )
        });
        m.surface(HEAD, "split-top", [52, 26], |row, a| {
            let t = row as f32 / 26.;
            let (f, x) = a.sin_cos();
            let ridge = (6. * a + 2. * t).sin();
            let span = (PI * t).sin().max(0.).powf(0.6);
            let point = Vec3::new(
                x * span * (42. + 2. * ridge),
                39. + 47. * t + span * ridge * 3.,
                f * span * 35.,
            );
            let freckle = (0.5 + 0.5 * (11. * a + 5. * t).cos()).powi(5)
                * (0.5 + 0.5 * (21. * t - 2. * a).sin()).powi(4);
            (
                point,
                paper.lerp(berry, 0.11 * (1. + ridge) + 0.7 * freckle),
            )
        });
        let jaw = m.jaw([0, 58, 28]);
        m.tilt(jaw, INK, [0, 55, 33], [22, 7, 4], [0, 0, -5]);
        for s in [-1, 1] {
            m.brow([s * 14, 75 + s, 25], DARK, [9, 3, 6], s * 23 - 6);
        }
        for i in -2..=2 {
            m.taper(HEAD, WHITE, [i * 8, 60, 35], [i * 8, 52, 35], 4, 0);
            m.ball(CREST, DARK, [i * 14, 80 - i * i * 2, 8 - i * i * 6], [9; 3]);
        }
        m.eyes(HEAD, [0, 69, 31], 13, 5);
    } else {
        let blue = m.pigment(LIGHT);
        let indigo = m.pigment(DARK);
        let white = m.pigment(WHITE);
        m.surface(HEAD, "blueberry", [44, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let span = (PI * t).sin().max(0.).sqrt();
            let r = span * (32.7 + 0.9 * (6. * a).cos());
            let point = Vec3::new(x * r, 12. + 66. * t, r * f);
            let bloom = (1. - ((t - 0.8) * 14.).powi(2) - ((x + 0.54) * 5.).powi(2)).max(0.);
            (
                point,
                blue.lerp(indigo, 0.78 * (1. - t).powi(3))
                    .lerp(white, 0.88 * bloom),
            )
        });
        for s in [-1, 1] {
            m.tilt(BODY, DARK, [s * 12, 29, -18], [16, 20, 15], [0, 0, -s * 31]);
            m.leaf(CREST, DARK, [0, 64, 0], [s * 22, 88, -5], 7, 7);
        }
        face(m, 46, 31, [6., 2.4]);
        for i in -2..=2 {
            m.leaf(
                CREST,
                DARK,
                [0, 68, 0],
                [i * 11, 91 - 4 * i * i, i * 6],
                8,
                9,
            );
        }
    }
    let bloom = m.pigment(LIGHT);
    let berry = m.pigment(DARK);
    for (s, arm, tip, _) in SIDES {
        m.hinge(tip, [36 * s, 36, 12]);
        m.taper(arm, DARK, [s * 20, 36, 4], [s * 42, 36, 16], 7, 9);
        // A five-lobed calyx folds into the end of each blueberry.
        m.surface(tip, "calyx", [40, 20], |row, a| {
            let t = row as f32 / 20.;
            let (f, u) = a.sin_cos();
            let span = (PI * t).sin().max(0.);
            let crown = (0.5 + 0.5 * (5. * a).cos()).powi(2);
            let r = (12. + 1.5 * crown) * span;
            let p = Vec3::new(
                s as f32 * (39. + 5. * t) + u * r,
                36. - f * r,
                19. - 10. * (PI * t).cos() + span * (3. + 2. * crown),
            );
            let star = ((t - 0.79) * 10. + 1.4 * crown).clamp(0., 1.);
            (p, berry.lerp(bloom, 0.8 * star))
        });
    }
}

fn cookies(m: &mut Model, name: &str) {
    let cone = name != "doughlin";
    let pail = name == "pailbaron";
    if cone {
        let cream = m.pigment(WHITE);
        let gold = m.pigment(LIGHT);
        m.surface(BODY, "container", [52, 28], |row, a| {
            let t = row as f32 / 28.;
            let (f, x) = a.sin_cos();
            let base = if pail { 27. } else { 3. };
            let seam = (a * 3. + 8. * t).cos().max(0.).powi(14);
            let radius = (base + (37. - base) * t + 1.3 * seam)
                * (1. - (2. * t - 1.).powi(24)).max(0.).powf(0.32);
            let point = Vec3::new(radius * x, 5. + 63. * t, radius * f);
            (point, cream.lerp(gold, 0.45 * seam))
        });
        // Roll the paper over a deep hollow between the cookies.
        let rim = [
            (52., 0.),
            (54., 32.),
            (58., 38.),
            (63., 40.),
            (66., 40.),
            (67., 38.),
            (66., 36.),
            (60., 34.),
            (58., 0.),
        ];
        m.surface(BODY, "rim", [48, 8], |row, a| {
            let (y, r) = rim[row as usize];
            let (f, x) = a.sin_cos();
            let fold = (12. * a).cos();
            (
                Vec3::new(x * r, y + 0.7 * fold, f * r),
                cream.lerp(gold, if row >= 6 { 0.24 } else { 0.05 }),
            )
        });
        // The lowest cookies are wedged into the rolled lip. Their
        // upper rims support the taller pile as it bobs.
        for s in [-1, 1] {
            m.tilt(CREST, LIGHT, [s * 10, 65, 0], [18, 10, 15], [0, 0, 16 * s]);
        }
        let z = if pail { 32 } else { 25 };
        m.tilt(
            HEAD,
            WHITE,
            [0, 43, z - 3],
            [19, 17, 11],
            [if pail { 8 } else { 27 }, 0, 0],
        );
        m.eyes(HEAD, [0, 43, z + 5], 10, 6);
        let lip = m.jaw([0, 35, z - 1]);
        m.ball(lip, INK, [0, 34, z + 3], [5, 4, 4]);
        m.ball(lip, LIGHT, [0, 33, z + 5], [3, 2, 2]);
    } else {
        let vanilla = m.pigment(LIGHT);
        let chocolate = m.pigment(DARK);
        m.surface(BODY, "dough", [48, 26], |row, a| {
            let t = row as f32 / 26.;
            let (f, x) = a.sin_cos();
            let chip = (0.5 + 0.5 * (5. * a + 7. * t).sin()).powi(5)
                * (0.5 + 0.5 * (16. * t + a).cos()).powi(4);
            let r =
                (PI * t).sin().max(0.).sqrt() * (23. + 2. * chip + 1.6 * (4. * a + 3. * t).cos());
            (
                Vec3::new(x * r, 11. + 46. * t, f * r),
                vanilla.lerp(chocolate, (chip * 2.).min(1.)),
            )
        });
        m.ball(HEAD, LIGHT, [0, 58, 5], [30, 23, 26]);
        face(m, 57, 29, [7., 3.1]);
    }
    let dough = m.pigment(LIGHT);
    let chocolate = m.pigment(DARK);
    for i in 0..if pail { 5 } else { 2 } {
        let x = if cone {
            (i % 3) * 17 - 13
        } else {
            -12 + i * 14
        };
        let y = if cone { 71 + i % 2 * 8 } else { 73 + i * 11 };
        let z = if i < 2 { 3 } else { -8 };
        // Concentrate rings on the two broad faces so each chocolate
        // chip is rounded and has a shallow indentation in the dough.
        m.surface(CREST, "cookie", [40, 28], |row, a| {
            let t = 0.5 - 0.5 * (PI * row as f32 / 28.).cos();
            let (up, u) = a.sin_cos();
            let r =
                (1. - (2. * t - 1.).powi(6)).max(0.).powf(0.48) * (17. + (8. * a + i as f32).sin());
            let dx = r * u;
            let dy = -r * up;
            let chip = [(-6., 5.), (4., -5.), (6., 8.), (-8., -7.)]
                .into_iter()
                .any(|(cx, cy)| (dx - cx).powi(2) + (dy - cy).powi(2) < 13.);
            let color = if chip {
                chocolate
            } else {
                dough.lerp(chocolate, 0.25 * (1. - (2. * t - 1.).abs()))
            };
            (
                Vec3::new(
                    x as f32 + dx,
                    y as f32 + dy,
                    z as f32 + 18. * t - 7.
                        + dx * (0.31 - 0.2 * i as f32)
                        + if chip { 1. - 2. * t } else { 0. },
                ),
                color,
            )
        });
    }
    for (s, arm, tip, foot) in SIDES {
        m.taper(arm, LIGHT, [s * 6, 41, 0], [s * 30, 37, 0], 8, 7);
        m.hinge(tip, [s * 30, 37, 1]);
        m.surface(tip, "cookie-palm", [32, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, x) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.54) * (12. + 1.4 * (5. * a).sin());
            let p = Vec3::new(
                s as f32 * (31. + 5. * t) + x * r,
                37. - r * f,
                -11. + 24. * t,
            );
            let chip = ((t - 0.77) * 10.).clamp(0., 1.);
            (p, dough.lerp(chocolate, chip))
        });
        m.taper(foot, DARK, [s * 6, 31, 0], [s * 15, 9, 5], 7, 8);
        m.ball(foot, DARK, [s * 15, 9, 7], [12, 9, 14]);
        if pail {
            // The bail is riveted to the rim. The cookies can jiggle inside it.
            m.ball(BODY, DARK, [s * 36, 58, 0], [6, 6, 6]);
        }
    }
    if pail {
        let white = m.pigment(WHITE);
        m.surface(BODY, "handle", [16, 36], |row, a| {
            let t = row as f32 / 36.;
            let (f, x) = a.sin_cos();
            let (rise, reach) = (PI * t).sin_cos();
            let width = (8. * rise).clamp(0., 1.).sqrt();
            let point = Vec3::new(
                (36. + 4. * x * width) * reach,
                56. + (52. + 4. * x * width) * rise,
                4. * f * width,
            );
            (point, white.lerp(chocolate, 0.12))
        });
    }
}

fn rhythm(m: &mut Model, name: &str) {
    let n = match name {
        "pipulse" => 1,
        "cadenset" => 2,
        _ => 3,
    };
    let y = if n == 1 { 52 } else { 69 };
    stance(m, 13 + n * 4);
    m.ball(BODY, DARK, [0, 35, 0], [20, 27, 16]);
    let white = m.pigment(WHITE);
    let gold = m.pigment(LIGHT);
    let blue = m.pigment(DARK);
    // The alternating pulse stripe travels from breast to nape.
    m.surface(BODY, "pulse", [48, 24], |row, a| {
        let t = row as f32 / 24.;
        let (f, x) = a.sin_cos();
        let span = (PI * t).sin().max(0.).sqrt();
        let point = Vec3::new(22. * span * x, 12. + 46. * t, 3. + 19. * span * f);
        let line = (t - 0.55 - 0.13 * (6. * a).sin()).abs();
        let color = if line < 0.09 {
            gold
        } else if f > 0.2 {
            white
        } else {
            blue
        };
        (point, color)
    });
    m.surface(HEAD, "cowl", [48, 26], |row, a| {
        let t = row as f32 / 26.;
        let (f, x) = a.sin_cos();
        let span = (PI * t).sin().max(0.).sqrt();
        let point = Vec3::new(
            22. * span * x,
            y as f32 - 21. + 42. * t,
            5. + span * 21. * f - 8. * t.powi(3),
        );
        let chevron = (1. - 14. * (t - 0.28 - 0.43 * x.abs()).abs()).max(0.);
        (point, blue.lerp(gold, 0.86 * chevron * (-f).max(0.)))
    });
    m.tilt(HEAD, WHITE, [0, y - 2, 19], [20, 15, 9], [0, 0, 0]);
    m.eyes(HEAD, [0, y, 26], 12, 6);
    let jaw = m.jaw([0, y - 6, 23]);
    m.taper(jaw, DARK, [0, y - 6, 24], [0, y - 9, 30], 4, 2);
    m.hinge(CREST, [4, y + 12, 3]);
    if n > 1 {
        for side in [-1, 1] {
            m.brow([side * 12, y + 7, 23], LIGHT, [8, 2, 4], side * 18);
        }
    }
    m.surface(CREST, "sweep", [32, 28], |row, a| {
        let t = row as f32 / 28.;
        let (f, x) = a.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.68);
        let point = Vec3::new(
            1. + t * (19. + 10. * n as f32),
            y as f32 + 8. + 23. * t + span * (21. - 11. * x) - (n - 1) as f32 * t.powi(3) * 6.,
            5. - 25. * t + 11. * span * f,
        );
        (
            point,
            if f < -0.2 {
                blue
            } else {
                gold.lerp(white, 0.95 * (1. - x.abs()))
            },
        )
    });
    for (s, arm, tip, _) in SIDES {
        m.hinge(arm, [s * 12, 41, 0]);
        m.hinge(tip, [s * 33, if n == 1 { 30 } else { 37 }, 8]);
        for i in 0..n {
            let h = if n == 1 {
                30 + 4 * s
            } else {
                21 + i * 19 + s * 3
            };
            m.surface(arm, "beat", [20, 16], |row, a| {
                let t = row as f32 / 16.;
                let (f, u) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.36);
                let p = Vec3::new(
                    s as f32 * (10. + 28. * t),
                    42. + (h - 42) as f32 * t - 7. * span * s as f32 * u,
                    10. * t * t + 7. * span * f,
                );
                (p, blue.lerp(gold, (1. - 12. * (t - 0.56).abs()).max(0.)))
            });
            m.tilt(tip, LIGHT, [s * 38, h, 11], [12, 10, 10], [0, 0, s * 34]);
            // A bevel and a recessed pulse pad on the end of each limb.
            let profile = [
                (14., 0.),
                (15., 8.),
                (20., 9.),
                (23., 7.),
                (24., 5.),
                (22., 4.),
                (22., 0.),
            ];
            m.surface(tip, "pad", [24, 6], |row, a| {
                let (z, r) = profile[row as usize];
                let (v, u) = a.sin_cos();
                let point = Vec3::new(
                    s as f32 * (38. + 0.26 * (z - 14.)) + r * u,
                    h as f32 - r * v,
                    z,
                );
                (point, if row >= 5 { blue } else { white })
            });
            if i == 0 {
                m.taper(BODY, DARK, [0, 29, -8], [s * 19, 23, -25], 7, 5);
                m.leaf(BODY, LIGHT, [s * 14, 24, -22], [s * 32, 40, -38], 7, 8);
            }
        }
    }
}

fn popcorn(m: &mut Model, name: &str) {
    let stage = match name {
        "pipcorn" => 0,
        "pufflare" => 1,
        _ => 2,
    };
    let seed = m.pigment(LIGHT);
    let white = m.pigment(WHITE);
    let husk = m.pigment(DARK);
    for (s, arm, tip, foot) in SIDES {
        let spread = 18 + stage * 6;
        m.taper(foot, DARK, [s * 8, 36, 1], [s * spread, 9, 5], 7, 6);
        m.leaf(
            foot,
            DARK,
            [s * (spread - 7), 15, 1],
            [s * (spread + 16), 0, 16],
            10,
            11,
        );
        if stage == 0 {
            m.leaf(arm, DARK, [s * 9, 35, 1], [s * 26, 25, 8], 8, 6);
        } else {
            m.hinge(tip, [s * 28, 43, 6]);
            m.tilt(arm, WHITE, [s * 25, 45, 3], [14, 18, 15], [0, 0, s * 31]);
            let side = s as f32;
            m.surface(tip, "hull", [36, 22], |row, a| {
                let t = row as f32 / 22.;
                let (f, x) = a.sin_cos();
                let span = (PI * t).sin().max(0.).powf(0.48);
                let point = Vec3::new(
                    side * (29. + 16. * t) + 17. * x * span,
                    26. + 35. * t + side * 4.,
                    12. + span * (17. * f + 2.6 * (9. * x - 2. * t).cos()),
                );
                let stripe = (1. - 5. * (x - 0.3 * side).abs()).max(0.);
                let color = if s < 0 && stage == 1 {
                    white.lerp(seed, 0.2)
                } else {
                    let crack = (1. - 14. * (t - 0.36 - 0.15 * x.abs()).abs()).max(0.);
                    husk.lerp(seed, 0.8 * stripe.max(crack * 0.62))
                };
                (point, color)
            });
        }
    }
    m.taper(
        BODY,
        if stage == 0 { DARK } else { WHITE },
        [0, 14, 0],
        [0, 46, 0],
        10,
        21,
    );
    m.surface(HEAD, "kernel", [48, 28], |row, a| {
        let t = row as f32 / 28.;
        let (f, x) = a.sin_cos();
        let lobes = (5. * a + 3. * t).cos();
        let w = (PI * t).sin().max(0.).powf(0.65) * (30. - 13. * t + stage as f32 * 2. * lobes);
        let point = Vec3::new(9. * t * t + x * w, 23. + 60. * t, 3. + w * f);
        let color = if stage == 0 {
            let shine = (1. - ((x + 0.5) * 4.).powi(2) - ((t - 0.7) * 8.).powi(2)).max(0.);
            seed.lerp(white, 0.91 * shine)
        } else {
            let seam = (1. - 8. * (t - 0.48 + 0.18 * x.abs()).abs()).max(0.);
            white.lerp(seed, 0.17 + 0.16 * lobes + 0.46 * seam)
        };
        (point, color)
    });
    face(m, 49, 25, [5. + stage as f32, 2. - stage as f32 * 1.55]);
    if stage == 2 {
        for side in [-1, 1] {
            m.brow([side * 11, 57, 23], DARK, [8, 2, 4], side * 32);
        }
    }
    if stage > 0 {
        for i in -stage..=stage {
            let side = i as f32;
            m.surface(CREST, "pop", [24, 16], |row, a| {
                let t = row as f32 / 16.;
                let (f, x) = a.sin_cos();
                let seam = (3. * a + 1.5 * t).cos();
                let w = (PI * t).sin().max(0.).sqrt() * (15. + 3. * seam);
                let point = Vec3::new(
                    12. * side + x * w,
                    56. + 34. * t - 4. * side * side,
                    -6. + w * f - 7. * t * (1. - 0.25 * side * side),
                );
                (point, white.lerp(seed, 0.21 * (1. + seam)))
            });
        }
    } else {
        m.leaf(CREST, LIGHT, [0, 59, 2], [18, 89, -4], 12, 11);
    }
}
