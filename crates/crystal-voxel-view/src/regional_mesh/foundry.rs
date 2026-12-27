//! Taconite, frost, shipping and the machinery of the Iron Range.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, LIGHT, Model, RIGHT,
    RIGHT_CREST, RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, WHITE,
};

mod agate;
mod frost;
mod molten;
mod transport;
mod tug_authored;
mod wreck_authored;

const SIDES: [(i32, usize, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, LEFT_FOOT, LEFT_HIND),
    (1, RIGHT, RIGHT_TIP, RIGHT_FOOT, RIGHT_HIND),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "cindore" | "pelletor" | "mesablast" => molten::furnace(m, name),
        "agatot" | "bandrake" | "fortigard" => agate::agate(m, name),
        "pucklet" | "skatuff" | "goalossus" => frost::hockey(m, name),
        "hatchit" | "doublehex" => timber(m, name),
        "wickit" | "splitbeam" => beacon(m, name),
        "scraplow" | "plowzer" | "sludgeski" => transport::plow(m, name),
        "wreckquiem" => wreck_authored::sculpt(m),
        "tugget" | "lakernaut" => transport::ship(m,name),
        "taconib" | "pelletank" | "taconarch" => dragon(m, name),
        "driftpeg" | "fencicle" | "rimeguard" => frost::fence(m, name),
        "cartick" | "haulgeist" => transport::cart(m, name),
        "emberm" | "smoulden" | "cinderfen" => molten::peat(m, name),
        "kensigard" => runestone(m),
        _ => return false,
    }
    true
}

fn visor(m: &mut Model, y: i32, z: i32, span: i32) {
    // The upper rim turns around the temples. Narrow the lower edge
    // toward the nose so a side view still shows the face inset.
    let [glass, metal] = [INK, DARK].map(|i| m.pigment(i));
    m.surface(HEAD, "bezel", [32, 20], |row, angle| {
        let (height, r) = (PI * (row as f32 / 20. - 0.5)).sin_cos();
        let (front, x) = angle.sin_cos();
        let bevel = |v: f32| v.signum() * v.abs().powf(0.44);
        let x = bevel(x * r);
        let h = bevel(height);
        let p = Vec3::new(
            x * (span + 8) as f32 * (1. + 0.11 * h),
            y as f32 + 8.5 * h + 1.8 * x * x,
            z as f32 + 5. * bevel(front * r) - 3. * x * x,
        );
        let lip = ((h.abs() + 0.14 * x * x - 0.85) * 7.).clamp(0., 1.);
        let sky = Vec3::X * (0.018 + 0.07 * h.max(0.).powi(3));
        (p, (glass + sky).lerp(metal, lip))
    });
    let (lid, pupil) = m.eye_joints(HEAD, y, 4);
    for s in [-1, 1] {
        // A tapered inner canthus and a higher, rounded outer corner
        // give the machinery a distinct gaze even at field scale.
        let enamel = m.pigment(WHITE);
        m.surface(lid, "enamel", [12, 14], |i, a| {
            let t = i as f32 / 14.;
            let (front, x) = a.sin_cos();
            let span_y = (PI * t).sin().max(0.).powf(0.68);
            let p = Vec3::new(
                s as f32 * (span as f32 + 14. * t - 7.),
                y as f32 + 4.6 * t - 2.3 - s as f32 * x * span_y * (2.5 + 2.8 * t),
                (z + 5) as f32 + span_y * front * 3.4 - 1.7 * t * t,
            );
            (p, enamel * (0.85 + 0.15 * front.max(0.) * span_y))
        });
        let iris = (span - 1) * s;
        m.tilt(pupil, INK, [iris, y, z + 7], [3, 4, 2], [0, 0, s * 16]);
        m.ball(pupil, WHITE, [iris - 1, y + 1, z + 9], [1; 3]);
        m.tilt(
            lid + 2,
            INK,
            [s * span, y + 4, z + 7],
            [8, 1, 1],
            [0, s * 7, s * 20],
        );
    }
}

fn timber(m: &mut Model, name: &str) {
    m.taper(BODY, DARK, [0, 14, 0], [0, 96, 0], 6, 8);
    let enchanted = name == "doublehex";
    // Knots and sapwood break up the long trunk. One eye of the
    // grain is on the back where the walking roots branch.
    for (x, y, z, r) in [(2, 34, -6, 6), (-2, 58, 6, 5)] {
        m.tilt(BODY, LIGHT, [x, y, z], [r, 8, 3], [0, 0, 18]);
        m.tilt(
            BODY,
            DARK,
            [x, y, z + 2 * z.signum()],
            [r - 2, 5, 2],
            [0, 0, 18],
        );
    }
    let [bark, grain] = [DARK, LIGHT].map(|i| m.pigment(i));
    m.surface(BODY, "grain", [28, 25], |i, a| {
        let t = i as f32 / 25.;
        let (front, x) = a.sin_cos();
        let r = (12. - 6. * (PI * t).sin().powi(2)) * (12. * t.min(1. - t)).min(1.);
        let p = Vec3::new(x * r + 3. * (6. * t).sin(), 12. + 85. * t, r * front);
        let line = ((5. * a + 0.8 * (t * 12.).sin()).sin() - 0.68).max(0.);
        (p, bark.lerp(grain, line))
    });
    m.ball(HEAD, DARK, [0, 70, 1], [13, 14, 11]);
    let (lid, _) = m.eye_joints(HEAD, 71, 4);
    m.pair(lid, WHITE, [6, 71, 10], [4, 6, 3]);
    m.eyes(HEAD, [0, 71, 13], 6, 4);
    let jaw = m.jaw([0, 64, 4]);
    m.tilt(jaw, INK, [0, 63, 10], [6, 2, 2], [0, 0, 13]);
    for (s, arm, tip, foot, _) in SIDES {
        // Two rootlets branch from each knee.
        m.taper(foot, DARK, [s * 2, 45, 0], [s * 6, 19, 2], 5, 6);
        m.taper(foot, DARK, [s * 2, 25, 0], [s * 22, 4, 7], 7, 3);
        m.hinge(arm, [s * 4, 44, 0]);
        m.hinge(tip, [s * 21, 50, 7]);
        m.surface(arm, "bough", [16, 18], |row, a| {
            let t = row as f32 / 18.;
            let (front, x) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.38) * (6.5 - 2.5 * t);
            let p = Vec3::new(
                s as f32 * (2. + 24. * t),
                43. + 7. * t + 4. * (PI * t).sin() - s as f32 * x * r,
                7. * t + front * r,
            );
            let streak = (3. * a + 3. * t).sin().max(0.).powi(4);
            (p, bark.lerp(grain, 0.56 * streak))
        });
        m.taper(tip, DARK, [s * 24, 45, 8], [s * 37, 38, 15], 4, 1);
        m.taper(foot, DARK, [s * 12, 14, 4], [s * 15, 3, -12], 5, 2);
        m.taper(foot, DARK, [s * 16, 9, 5], [s * 26, 3, 15], 4, 1);
        if enchanted {
            m.leaf(BODY, LIGHT, [s * 6, 36, 0], [s * 23, 55, -17], 5, 4);
            m.leaf(tip, LIGHT, [s * 23, 44, 10], [s * 38, 39, 9], 4, 4);
            m.taper(tip, LIGHT, [s * 30, 38, 12], [s * 40, 29, 17], 4, 1);
            m.ball(BODY, DARK, [s * 5, 45, 0], [7, 9, 7]);
            m.ball(arm, DARK, [s * 22, 50, 7], [5; 3]);
        }
        m.leaf(tip, DARK, [s * 18, 52, 6], [s * 31, 33, 14], 6, 5);
        if s < 0 || enchanted {
            m.taper(HEAD, LIGHT, [s * 6, 77, 0], [s * 26, 77, 0], 8, 14);
            let ivory = m.pigment(WHITE);
            m.surface(HEAD, "crescent", [28, 28], |i, a| {
                let t = i as f32 / 28.;
                let (front, x) = a.sin_cos();
                let r = (PI * t).sin().max(0.).powf(0.52);
                let p = Vec3::new(
                    s as f32 * (32. + 8. * r - 16. * (PI * t).sin()) + 17. * r * x,
                    49. + 56. * t,
                    6. * r * front,
                );
                let edge = (4. * (s as f32 * x - 0.52)).clamp(0., 1.);
                (p, grain.lerp(ivory, edge))
            });
            m.tilt(HEAD, DARK, [s * 22, 77, 6], [5, 8, 3], [0, 0, s * 23]);
            m.tilt(HEAD, WHITE, [s * 23, 79, 9], [2, 3, 2], [0, 0, s * 23]);
        }
    }
}

fn beacon(m: &mut Model, name: &str) {
    if name == "wickit" {
        m.ball(BODY, LIGHT, [0, 22, 0], [25, 20, 24]);
        // The wax lip folds in to a pool at the base of the wick.
        let [wax, pool] = [WHITE, LIGHT].map(|i| m.pigment(i));
        m.surface(HEAD, "wax", [36, 30], |row, a| {
            let (f, x) = a.sin_cos();
            let t = row as f32 / 30.;
            let lip = (14. * (t - 0.57)).clamp(0., PI).sin().max(0.);
            let r = (9. * t).min(1.) * (3.5 * (1. - t)).min(1.) * (19. + 2.6 * lip);
            let y = 24. + 47. * t.min(0.75) - 17. * (t - 0.75).max(0.)
                + lip * (2.1 * (a * 4.).cos() + (a * 7.).sin());
            let cream = (1. - 7. * (t - 0.70).abs()).clamp(0., 1.);
            (Vec3::new(x * r, y, f * r), pool.lerp(wax, cream))
        });
        m.eyes(HEAD, [0, 38, 18], 8, 6);
        let lip = m.jaw([0, 33, 13]);
        m.ball(lip, DARK, [0, 31, 18], [4, 3, 3]);
        for s in [-1, 1] {
            m.tilt(HEAD, WHITE, [s * 12, 32, 15], [3, 1, 2], [0, 39 * s, 0]);
        }
        for (x, y) in [(-8, 47), (5, 42), (14, 50)] {
            let z = if x == 14 { -13 } else { -17 };
            m.tilt(HEAD, WHITE, [x, y, z], [4, 10, 3], [0, -2 * x, 8]);
        }
        m.taper(CREST, DARK, [0, 57, 0], [-4, 70, 0], 3, 2);
        m.hinge(CREST, [0, 58, 0]);
        let [bright, fire] = [WHITE, LIGHT].map(|i| m.pigment(i));
        m.surface(CREST, "flicker", [24, 30], |i, a| {
            let t = i as f32 / 30.;
            let (front, x) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.62) * (17. - 15. * t);
            let p = Vec3::new(
                -4. - 7. * (t * 7.).sin() + r * x,
                65. + 38. * t,
                r * front - 6. * t * t,
            );
            let core = ((0.59 - t - 0.31 * x.abs()) * 10.).clamp(0., 1.);
            (p, fire.lerp(bright, core))
        });
        for (s, arm, _, foot, _) in SIDES {
            m.leaf(
                HEAD,
                WHITE,
                [s * 12, 60, 10],
                [s * 16, 35 - 9 * s, 14],
                5,
                6,
            );
            m.leaf(
                HEAD,
                WHITE,
                [s * 8, 59, -16],
                [s * 11, 32 + 6 * s, -19],
                7,
                5,
            );
            m.taper(arm, LIGHT, [s * 12, 33, 0], [s * 31, 8, 8], 10, 7);
            m.ball(arm, LIGHT, [s * 31, 9, 7], [11, 6, 11]);
            m.taper(foot, LIGHT, [s * 7, 27, 0], [s * 14, 8, 13], 10, 8);
            m.ball(foot, DARK, [s * 14, 7, 12], [14, 7, 16]);
            m.leaf(foot, LIGHT, [s * 8, 22, 9], [s * 18, 5, 29], 10, 7);
        }
        return;
    }
    m.taper(BODY, DARK, [0, 11, 0], [0, 71, 0], 28, 14);
    m.taper(BODY, LIGHT, [0, 24, 0], [0, 30, 0], 27, 25);
    m.taper(BODY, LIGHT, [0, 51, 0], [0, 56, 0], 21, 20);
    // The balcony wraps the back of the light. The negative space
    // between its posts separates the lantern room from the tower.
    for i in -3..=3 {
        let theta = i as f32 * PI / 7.;
        let (x, z) = theta.sin_cos();
        let post = |angle: f32| {
            [
                (26. * angle.sin()).round() as i32,
                65,
                (-26. * angle.cos()).round() as i32,
            ]
        };
        let top = post(theta);
        m.taper(BODY, DARK, [top[0], 53, top[2]], top, 2, 1);
        m.taper(
            BODY,
            LIGHT,
            [(17. * x) as i32, 50, (-17. * z) as i32],
            [top[0], 54, top[2]],
            3,
            2,
        );
        if i < 3 {
            m.taper(BODY, LIGHT, top, post(theta + PI / 7.), 2, 2);
        }
    }
    for (r, c) in [(21, DARK), (18, LIGHT), (14, INK), (10, LIGHT)] {
        m.taper(HEAD, c, [0, 41, 32 - r], [0, 41, 51 - r], r, r);
    }
    let (_, beam) = m.eye_joints(HEAD, 41, 8);
    // Concentric ridges on the moving lens catch the light from the side.
    let [gold, beam_color] = [LIGHT, WHITE].map(|i| m.pigment(i));
    m.surface(beam, "lens", [28, 22], |row, a| {
        let t = row as f32 / 22.;
        let (up, x) = a.sin_cos();
        let band = (PI * t * 6.).cos();
        let r = (PI * t).sin().max(0.) * (8.7 + 0.55 * band);
        let p = Vec3::new(-r * x, 41. + r * up, 35. + 12. * t);
        (p, gold.lerp(beam_color, 0.63 + 0.32 * band))
    });
    for i in 0..8 {
        let (dy, dx) = (i as f32 * PI / 4.).sin_cos();
        m.ball(
            HEAD,
            WHITE,
            [(15. * dx) as i32, 41 + (15. * dy) as i32, 34],
            [2; 3],
        );
    }
    for (s, arm, _, foot, _) in SIDES {
        m.taper(foot, DARK, [s * 12, 37, 0], [s * 21, 5, 7], 10, 15);
        m.block(foot, DARK, [s * 21, 6, 8], [18, 6, 18]);
        m.tilt(foot, LIGHT, [s * 20, 17, 8], [16, 3, 15], [0, 0, s * 26]);
        m.tilt(arm, DARK, [s * 29, 49, 0], [15, 14, 17], [0, 0, -s * 36]);
        m.tilt(arm, LIGHT, [s * 32, 54, 6], [14, 6, 15], [0, 0, -s * 36]);
        m.taper(arm, DARK, [s * 26, 51, 3], [s * 45, 36, 3], 12, 4);
        m.taper(HEAD, LIGHT, [s * 14, 79, 0], [s * 34, 79, 0], 8, 5);
        m.taper(HEAD, INK, [s * 28, 79, 0], [s * 42, 79, 1], 9, 9);
        m.ball(HEAD, LIGHT, [s * 42, 79, 1], [5, 6, 6]);
    }
    // Four concave arcs and a raised central ridge form the lantern star.
    let [sky, sun, glint] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    m.surface(HEAD, "lantern star", [64, 20], |i, a| {
        let t = i as f32 / 20.;
        let (y, x) = a.sin_cos();
        let rim = 1. - (2. * t - 1.).abs();
        let r = rim * 37. / (x.abs().powf(0.63) + y.abs().powf(0.63)).powf(1. / 0.63);
        let p = Vec3::new(-1.18 * x * r, 79. + y * r, (2. * t - 1.) * 23. + 4.);
        let color = if x.abs().min(y.abs()) < 0.08 {
            glint
        } else if x * y < 0. {
            sun
        } else {
            sky
        };
        (p, color)
    });
}

fn dragon(m: &mut Model, name: &str) {
    let n = match name {
        "taconib" => 1,
        "pelletank" => 2,
        _ => 3,
    };
    m.ball(BODY, DARK, [0, 34, -9], [25 + n * 3, 25, 43]);
    m.ball(HEAD, LIGHT, [0, 53, 32], [24, 23, 25]);
    // Broad, shortened snout leaves the eye sockets clear from above.
    let (lid, _) = m.eye_joints(HEAD, 58, 5);
    m.pair(lid, WHITE, [14, 58, 51], [8, 7, 5]);
    m.eyes(HEAD, [0, 58, 55], 13, 5);
    let jaw = m.jaw([0, 40, 41]);
    m.block(jaw, DARK, [0, 36, 53], [16, 7, 17]);
    m.block(HEAD, LIGHT, [0, 46, 56], [19, 8, 18]);
    m.block(HEAD, INK, [0, 39, 63], [16, 2, 10]);
    m.tilt(jaw, LIGHT, [0, 37, 66], [11, 2, 6], [-10, 0, 0]);
    m.pair(HEAD, INK, [8, 49, 73], [3, 2, 2]);
    // The forehead seam grows into a fluted ore crown.
    for side in [-1, 1] {
        m.leaf(HEAD, DARK, [0, 63, 56], [side * (10 + 3 * n), 75, 30], 5, 5);
        if n > 1 {
            m.leaf(HEAD, LIGHT, [side * 5, 68, 49], [side * 9, 75, 21], 4, 4);
        }
    }
    let tail = m.brush([0, 30, -36]);
    m.taper(tail, DARK, [0, 31, -30], [16, 18, -85], 19, 7);
    m.leaf(tail, LIGHT, [12, 21, -74], [34, 46, -103], 10, 10);
    for i in 0..n {
        m.tilt(
            tail,
            LIGHT,
            [6 + i * 4, 32 - i * 3, -49 - 11 * i],
            [13 - i * 2, 9, 8],
            [-31, 0, 0],
        );
    }
    for i in 0..=n {
        let y = 54 - i * 4;
        let z = 10 - i * 17;
        // Each overlapping plate wraps down the ribs and ends in a
        // bevel. Mature armor has a taller ridge along the spine.
        let [iron, edge] = [DARK, LIGHT].map(|i| m.pigment(i));
        m.surface(BODY, "scute", [28, 20], |row, angle| {
            let (front, x) = angle.sin_cos();
            let (t, r) = (PI * (row as f32 / 20. - 0.5)).sin_cos();
            let flank = (r * x).abs();
            let rise = (1. - flank).powi(3) * n as f32;
            let p = Vec3::new(
                x * r * (27. + 2. * n as f32),
                y as f32 + 11. * t - 13. * flank * flank + rise - front * r * 6.,
                z as f32 - 5. * t + 15. * front * r,
            );
            let seam = ((t - 0.38 - 0.5 * flank) * 7.).clamp(0., 1.);
            (p, edge.lerp(iron, seam))
        });
        if n == 3 {
            m.taper(BODY, LIGHT, [0, y + 6, z], [0, y + 16, z - 17], 11, 2);
        }
    }
    for (s, arm, _, foot, hind) in SIDES {
        m.brow([s * 13, 65, 50], DARK, [13, 4, 6], s * 22);
        m.taper(HEAD, WHITE, [s * 11, 41, 68], [s * 11, 32, 69], 3, 0);
        m.tilt(HEAD, DARK, [s * 19, 50, 36], [7, 12, 14], [19, s * 24, 0]);
        m.leaf(HEAD, LIGHT, [s * 18, 51, 43], [s * 25, 69, 18], 7, 7);
        // The ore horns grow directly from the skull. The large crest
        // of Taconarch can flex independently.
        m.taper(
            if n == 3 { CREST } else { HEAD },
            DARK,
            [s * 14, 66, 25],
            [s * (16 + n * 4), 78 + n * 5, 14],
            8,
            0,
        );
        m.ball(arm, DARK, [s * 23, 37, 16], [17; 3]);
        if n >= 2 {
            m.ball(BODY, LIGHT, [s * 25, 43, -28], [15; 3]);
            m.ball(arm, LIGHT, [s * 30, 42, 18], [14; 3]);
        }
        if n == 3 {
            m.leaf(CREST, LIGHT, [s * 12, 61, 25], [s * 46, 79, -23], 12, 10);
            m.tilt(
                CREST,
                DARK,
                [s * 29, 75, -2],
                [18, 4, 12],
                [0, s * 38, s * 13],
            );
            m.taper(CREST, LIGHT, [s * 11, 75, 35], [s * 26, 94, -8], 11, 3);
        }
        for (j, z) in [(foot, 24), (hind, -34)] {
            m.taper(
                j,
                LIGHT,
                [s * 23, 37, z],
                [s * 28, 8, z + 4],
                10 + n * 2,
                12,
            );
            m.block(j, DARK, [s * 28, 8, z + 10], [15, 8, 17]);
            for toe in -1..=1 {
                m.taper(
                    j,
                    WHITE,
                    [s * 28 + toe * 8, 7, z + 21],
                    [s * 28 + toe * 10, 3, z + 33 - toe * toe * 4],
                    4,
                    1,
                );
            }
            m.tilt(j, DARK, [s * 32, 24, z + 4], [9, 5, 14], [-12, 0, -s * 19]);
        }
        if n == 3 {
            m.leaf(BODY, LIGHT, [s * 21, 30, -3], [s * 43, 64, -22], 13, 12);
        }
    }
}

fn runestone(m: &mut Model) {
    m.block(BODY, DARK, [0, 50, -5], [28, 42, 23]);
    // A chipped slab. Keep the inscription plane flat while breaking up
    // the contour of the cut stone around the shoulders.
    let [slate, sandstone] = [DARK, LIGHT].map(|i| m.pigment(i));
    m.surface(HEAD, "stele", [32, 26], |row, a| {
        let (d, x) = a.sin_cos();
        let t = row as f32 / 26.;
        let bevel = (t.min(1. - t) * 12.).min(1.);
        let k = 1. / x.abs().max(d.abs());
        let chip = (8. * t + 3. * a).cos() + (17. * t - a).sin();
        let r = bevel * k * (1. - 0.07 * t + 0.04 * chip);
        let p = Vec3::new(27. * r * x, 16. + 78. * t, 11. + 17. * k * bevel * d);
        let cut = (k - 1.22).max(0.) + 0.07 * chip.abs();
        (p, sandstone.lerp(slate, cut))
    });
    m.tilt(HEAD, LIGHT, [0, 90, 1], [24, 8, 21], [0, 0, 12]);
    m.tilt(HEAD, WHITE, [0, 94, 17], [20, 3, 4], [0, 0, 12]);
    m.block(BODY, LIGHT, [0, 54, -25], [24, 36, 5]);
    visor(m, 72, 27, 12);
    for (s, arm, _, foot, _) in SIDES {
        m.block(foot, DARK, [s * 22, 10, 4], [15, 10, 18]);
        m.taper(foot, LIGHT, [s * 22, 19, 4], [s * 25, 4, 7], 9, 16);
        m.tilt(arm, DARK, [s * 34, 43, 2], [14, 20, 16], [0, 0, -15 * s]);
        m.tilt(arm, LIGHT, [s * 37, 42, 13], [9, 15, 7], [0, 0, -15 * s]);
        m.tilt(arm, WHITE, [s * 36, 53, 14], [7, 3, 6], [0, 0, -s * 21]);
        m.tilt(HEAD, LIGHT, [s * 11, 81, 29], [12, 3, 3], [0, 0, s * 18]);
        for (y, to) in [(32, 43), (54, 43)] {
            m.taper(HEAD, INK, [0, y, 29], [s * 10, to, 29], 2, 2);
        }
        m.taper(HEAD, INK, [s * 8, 43, 29], [s * 16, 43, 29], 2, 2);
        m.taper(BODY, DARK, [s * 19, 38, -30], [s * 10, 43, -30], 1, 1);
        m.taper(BODY, DARK, [s * 12, 43, -30], [s * 6, 40, -30], 1, 1);
        m.taper(BODY, DARK, [s * 17, 69, -29], [s * 24, 65, -29], 1, 2);
    }
    m.block(HEAD, INK, [0, 30, 28], [2, 9, 2]);
    m.block(HEAD, INK, [0, 55, 28], [2, 6, 2]);
    m.block(HEAD, INK, [0, 43, 29], [2, 2, 2]);
    // Faceted spalls at the broken corner, with the fracture trace
    // continuing across the rear slab.
    m.tilt(HEAD, DARK, [20, 86, 24], [4, 8, 4], [0, 0, 27]);
    for (a, b) in [
        ([-18, 87, -30], [-13, 70, -30]),
        ([-13, 70, -30], [-3, 66, -30]),
        ([-3, 66, -30], [-7, 55, -30]),
        ([-13, 70, -30], [-23, 59, -30]),
    ] {
        m.taper(BODY, DARK, a, b, 2, 1);
    }
    for s in [-1, 1] {
        m.tilt(HEAD, DARK, [s * 22, 39, 26], [5, 3, 3], [0, 0, 31 * s]);
        m.tilt(HEAD, LIGHT, [s * 23, 37, 27], [4, 2, 3], [0, 0, 31 * s]);
    }
}
