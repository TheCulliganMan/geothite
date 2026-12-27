//! Gill plates, fins and sensory organs of the Minnesota fish.
//! Swimmers use the foot joints as the two independent pectoral fins.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, Point, RIGHT, RIGHT_FOOT, RIGHT_TIP,
    WHITE,
};
use super::{curve, eyes, mantle, mouth, point, sweep};

const FINS: [(i32, usize); 2] = [(-1, LEFT_FOOT), (1, RIGHT_FOOT)];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "jiglet" => lure(m, 1),
        "trollure" => lure(m, 2),
        "crappeller" => lure(m, 3),
        "lutebrisk" => cod(m),
        "cinderfin" => whitefish(m, false),
        "brinebraze" => whitefish(m, true),
        "scutlet" => sturgeon(m, false),
        "barbelisk" => sturgeon(m, true),
        "pinglet" => paddlefish(m, false),
        "paddarray" => paddlefish(m, true),
        "rillbow" => trout(m, false),
        "torrout" => trout(m, true),
        "keypout" => burbot(m, false),
        "latchusk" => burbot(m, true),
        "pikeling" => pike(m, 1),
        "pikeman" => pike(m, 2),
        "musketunge" => musketunge(m),
        _ => return false,
    }
    true
}

/// Folded rays fan out behind the shoulder. Tail lobes spread vertically
/// while the pectoral fins present their wide faces to the camera above.
fn fin(m: &mut Model, joint: usize, colors: [usize; 2], from: Point, to: Point, width: i32) {
    let [base, edge] = colors.map(|i| m.pigment(i));
    let (root, tip) = (point(from), point(to));
    let axis = (tip - root).normalize();
    let side = axis.cross(Vec3::Y).normalize();
    let across = if joint == RIGHT_TIP {
        side.cross(axis)
    } else {
        side
    };
    let normal = across.cross(axis);
    if joint != RIGHT_TIP {
        let socket = root.lerp(tip, 0.24).round().to_array().map(|v| v as i32);
        m.hinge(joint, socket);
        // The first ray grows out of a muscular base tucked under the gill.
        let end = root.lerp(tip, 0.63).round().to_array().map(|v| v as i32);
        m.taper(joint, colors[0], from, end, 9, 4);
    }
    m.surface(joint, "fin", [36, 24], |row, angle| {
        let t = row as f32 / 24.;
        let radius = (PI * t).sin().max(0.).powf(0.84);
        let (z, x) = angle.sin_cos();
        let ray = (x * PI * 4.).cos();
        let fan = width as f32 * (0.45 + 1.24 * t);
        let rib = z * (6.2 - 4.6 * t + 0.67 * ray);
        let trail = (0.58 * x * x + 0.2 * ray) * t * radius;
        let bend = if joint == RIGHT_TIP {
            Vec3::Y * axis.y
        } else {
            Vec3::Z
        };
        let p = root.lerp(tip, t)
            + radius * (across * x * fan + normal * rib + 7. * bend)
            + axis * trail * 6.;
        let rim = ((t + 0.24 * x.abs() - 0.74) * 8.).clamp(0., 1.);
        (p, base.lerp(edge, rim) * (0.9 + 0.1 * ray))
    });
}

/// Curved opercula flare out just behind the cheek and shade a crescent
/// gill opening. Each cover flexes at the pectoral attachment below it.
fn gills(m: &mut Model, colors: [usize; 2], [x, y, z]: Point, height: i32) {
    let [base, edge, ink] = [colors[0], colors[1], INK].map(|i| m.pigment(i));
    for (s, joint) in FINS {
        m.surface(joint, "gill", [24, 20], |row, theta| {
            let (r, v) = (PI * row as f32 / 20.).sin_cos();
            let (front, side) = theta.sin_cos();
            let sweep = (v * v + 0.24 * v) * height as f32;
            let rim = ((0.03 - front) * 4.).clamp(0., 1.);
            let p = Vec3::new(
                s as f32 * (x as f32 - 4. * v * v - 2.8 * r * front) + 6. * side * r,
                y as f32 - v * height as f32,
                z as f32 + 0.72 * sweep + 10. * front * r,
            );
            let groove = ((-front - 0.54) * 5.).clamp(0., 1.);
            (p, base.lerp(edge, rim).lerp(ink, groove * 0.79))
        });
    }
}

/// One continuous caudal fan with a concave trailing edge. The unequal
/// lobes on the sturgeon turn the leading edge up into a long scythe.
fn fork(m: &mut Model, color: usize, center: Point, top: i32, bottom: i32) {
    let skin = m.pigment(color);
    let trim = m.pigment(if color == DARK { LIGHT } else { DARK });
    let root = point(center);
    let axis = Vec3::new(1., 0., -0.95).normalize();
    let across = axis.cross(Vec3::Y);
    m.surface(RIGHT_TIP, "tail fan", [32, 48], |row, theta| {
        let t = row as f32 / 24. - 1.;
        let height = if t > 0. { top } else { bottom };
        let lobes = t.abs();
        let r = (1. - t * t).max(0.).powf(0.77);
        let (side, back) = theta.sin_cos();
        let round = 1. - lobes;
        let fork = if top == 39 {
            1.3
        } else if top == bottom + 2 {
            2.1
        } else {
            1.6
        };
        let span = 7. + 36. * lobes.powf(fork) + r * back * (14. + 13. * lobes);
        let ribs = (t * PI * 8. - back * t * 3.).cos();
        let fold = side * r * (3.5 + 3. * round + 0.6 * ribs);
        let p = root + axis * span + across * fold + Vec3::Y * (height as f32 * t);
        let rim = ((back - 0.58 + 0.19 * lobes) * 4.).clamp(0., 1.);
        let band = (1. - (t.abs() - 0.71).abs() * 11.).max(0.) * 0.48;
        (p, skin.lerp(trim, rim.max(band)) * (0.92 + 0.08 * ribs))
    });
}

/// The first spine lifts the sail sharply. Each following ray trails
/// farther back and the membrane falls away in shallow scallops.
fn sail(
    m: &mut Model,
    joint: usize,
    colors: [usize; 2],
    base: Point,
    end: Point,
    height: i32,
    rays: i32,
) {
    let [skin, trim] = colors.map(|i| m.pigment(i));
    let from = point(base);
    let to = point(end);
    let side = Vec3::Y.cross(to - from).normalize();
    m.surface(joint, "dorsal sail", [20, 40], |row, theta| {
        let t = row as f32 / 40.;
        let r = (PI * t).sin().max(0.).powf(0.58);
        let (flank, up) = theta.sin_cos();
        let spine = (TAU * rays as f32 * t).cos();
        let rise = r * height as f32 * (1.32 - 0.75 * t) * (0.47 + 0.53 * up);
        let p = from.lerp(to, t)
            + Vec3::Y * (rise * (0.94 + 0.06 * spine))
            + side * (r * flank * (5.5 - 2.4 * up + spine))
            + Vec3::NEG_Z * rise * 0.42;
        let edge = ((up - 0.61) * 3.).clamp(0., 1.);
        (p, skin.lerp(trim, edge.max(spine.max(0.) * 0.38)))
    });
}

fn lure(m: &mut Model, stage: i32) {
    let depth = 18 + 5 * stage;
    let height = 11 + 6 * stage;
    let [dark, gold, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 43, 0], [depth, height, 22 + stage * 8], |p| {
        let saddle = (p.y + 0.24 * (p.z * 9.).sin() - 0.64) * 7.;
        let flash = (p.y - 0.32 * p.z).abs();
        let stripe = ((0.17 - flash) * 8.).clamp(0., 1.);
        dark.lerp(gold, saddle.clamp(0., 1.).max(stripe * 0.76))
    });
    mantle(m, HEAD, [0, 43, 17], [depth - 1, height - 1, 23], |p| {
        let back = ((p.y - 0.46 - 0.32 * p.x.abs()) * 5.).clamp(0., 1.);
        let chin = ((-p.y - 0.37) * 6.).clamp(0., 1.);
        gold.lerp(white, back).lerp(dark, chin)
    });
    eyes(m, [46, 33], 10 + stage * 2, 9);
    m.taper(HEAD, LIGHT, [0, 39, 31], [0, 39, 44 + 3 * stage], 8, 2);
    mouth(m, LIGHT, [35, 44 + 3 * stage], 7 + stage, 14 + 3 * stage, 3);
    gills(m, [LIGHT, DARK], [depth - 1, 43, 13], 9 + 3 * stage);
    for (s, joint) in FINS {
        let end = [s * (40 + stage * 8), 24 - stage * 4, -8];
        let base = [s * 10, 41, 7];
        fin(m, joint, [LIGHT, DARK], base, end, 11 + stage);
        if stage > 1 {
            m.ball(
                joint,
                LIGHT,
                [s * (19 + stage * 6), 28 - stage, -1],
                [4, 4, 3],
            );
            m.ball(BODY, LIGHT, [s * (depth - 3), 46, -11], [4, 7, 7]);
        }
        if stage == 3 {
            m.tilt(BODY, LIGHT, [s * 21, 55, -24], [6, 13, 7], [28, 0, 0]);
            m.leaf(BODY, LIGHT, [s * 12, 61, 9], [s * 6, 53, -32], 11, 6);
            m.leaf(BODY, LIGHT, [s * 30, 55, 5], [s * 25, 31, -26], 5, 6);
        }
    }
    if stage > 1 {
        m.hinge(CREST, [0, 58, 3]);
        let crown = 65 + 6 * stage;
        m.taper(CREST, DARK, [0, 54, 3], [0, crown, 0], 6, 4);
        m.tilt(
            CREST,
            LIGHT,
            [0, crown, 0],
            [16 + stage * 5, 9, 15],
            [0, 0, 23],
        );
        m.tilt(
            CREST,
            DARK,
            [0, crown + 4, 1],
            [11 + stage * 5, 6, 13],
            [0, 0, 23],
        );
        m.ball(CREST, WHITE, [-4, crown + 7, 10], [4, 3, 4]);
    }
    let ring_y = 52 + stage * 5;
    sweep(
        m,
        HEAD,
        Vec3::Z,
        26,
        |t| {
            let (x, y) = ((t - 0.5) * 5.1).sin_cos();
            Vec3::new(6.5 * x, ring_y as f32 + 4. + 8. * y, 24. - y)
        },
        |_, z| (2.8, gold.lerp(white, 0.56 * z.max(0.))),
    );
    m.tail_pivots([4, 42, -19], [32, 45, -49]);
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        30,
        |t| Vec3::new(35. * t, 42. + 3. * t, -13. - 39. * t),
        |t, z| {
            let reflection = ((z - 0.53) * 3.).clamp(0., 1.);
            let wraps = ((t * TAU * 3.).cos() * 2.).clamp(0., 1.);
            (
                13. - 9. * t,
                dark.lerp(gold, wraps).lerp(white, reflection * 0.54),
            )
        },
    );
    m.ball(RIGHT, LIGHT, [30, 45, -47], [8; 3]);
    for i in 0..stage {
        let delta = [0, 1, -1][i as usize];
        let height = 46 + delta * 16;
        let bend = point([57, height, -62]);
        m.taper(RIGHT_TIP, DARK, [32, 45, -49], [58, height, -63], 4, 3);
        sweep(
            m,
            RIGHT_TIP,
            Vec3::Z,
            18,
            |t| {
                let (x, y) = (t * 2.54).sin_cos();
                bend + Vec3::new(14. * x, 12. * (1. - y), -5. * x)
            },
            |_, z| (3., dark.lerp(white, 0.22 * z.max(0.))),
        );
        m.taper(
            RIGHT_TIP,
            WHITE,
            [67, height + 18, -63],
            [55, height + 23, -55],
            4,
            0,
        );
        m.taper(
            RIGHT_TIP,
            DARK,
            [62, height + 20, -60],
            [65, height + 13, -61],
            3,
            0,
        );
    }
}

fn cod(m: &mut Model) {
    m.tilt(BODY, WHITE, [5, 44, -6], [31, 28, 49], [0, -12, 0]);
    let [white, blue, butter] = [WHITE, DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, HEAD, [0, 46, 29], [30, 25, 27], |p| {
        let stripe = ((0.15 - (p.y + 0.21 - p.z * 0.16).abs()) * 9.).clamp(0., 1.);
        white
            .lerp(blue, stripe * p.x.abs())
            .lerp(butter, (-p.y - 0.55).max(0.))
    });
    eyes(m, [49, 48], 17, 8);
    let jaw = mouth(m, LIGHT, [36, 59], 17, 19, 3);
    gills(m, [WHITE, LIGHT], [30, 45, 17], 18);
    curve(
        m,
        jaw,
        DARK,
        2,
        &[[0, 33, 55], [0, 22, 56], [6, 19, 57], [10, 24, 57]],
    );
    for (s, joint) in FINS {
        fin(
            m,
            joint,
            [WHITE, DARK],
            [s * 11, 46, 20],
            [s * 53, 9, -8],
            14,
        );
        m.leaf(BODY, LIGHT, [s * 9, 57, 19], [s * 26, 61, -29], 7, 6);
        m.ball(BODY, LIGHT, [s * 29, 46, 0], [9, 15, 17]);
        m.leaf(BODY, LIGHT, [s * 34, 44, 9], [s * 22, 35, -43], 8, 6);
        m.tilt(BODY, WHITE, [s * 27, 53, 16], [5, 14, 7], [30, 0, 0]);
    }
    for i in 0..3 {
        sail(
            m,
            BODY,
            [DARK, WHITE],
            [5 * i, 58, 21 - i * 21],
            [5 * i, 54, -5 - i * 21],
            37 - i * 4,
            3,
        );
    }
    m.tail_pivots([14, 44, -30], [39, 45, -59]);
    m.taper(RIGHT, WHITE, [8, 44, -22], [40, 45, -61], 22, 9);
    fork(m, DARK, [39, 45, -59], 29, 27);
}

fn whitefish(m: &mut Model, adult: bool) {
    let length = if adult { 54 } else { 32 };
    let [skin, coal, white] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 44, -5], [30, 30, length], |p| {
        let curl = p.z - 0.21 * p.y - 0.17 * (p.y * 4.).cos();
        let bars = (curl * 13.).cos();
        let underside = ((-p.y - 0.43) * 4.).clamp(0., 1.);
        coal.lerp(skin, ((bars - 0.07) * 1.36).clamp(0., 1.))
            .lerp(white, underside)
    });
    mantle(m, HEAD, [0, 44, 29], [31, 28, 27], |p| {
        let blaze = (0.19 - p.x.abs() + 0.25 * p.y) * 8.;
        let mask = (p.x.abs() - 0.71 + 0.15 * (p.y * 7.).sin()) * 5.;
        skin.lerp(coal, mask.clamp(0., 1.))
            .lerp(white, blaze.clamp(0., 1.))
    });
    m.ball(HEAD, WHITE, [0, 34, 37], [28, 16, 22]);
    eyes(m, [46, 48], 18, 9);
    mouth(
        m,
        WHITE,
        [34, 63],
        if adult { 21 } else { 17 },
        19,
        if adult { -2 } else { 3 },
    );
    gills(m, [LIGHT, WHITE], [31, 44, 17], if adult { 22 } else { 17 });
    for (s, joint) in FINS {
        m.brow(
            [s * 17, 57, 48],
            WHITE,
            [14, 4, 8],
            if adult { 24 * s } else { 15 * s },
        );
        m.leaf(HEAD, WHITE, [s * 12, 54, 49], [s * 29, 69, 29], 7, 6);
        fin(
            m,
            joint,
            [LIGHT, DARK],
            [s * 15, 42, 9],
            [s * 51, 9, -12],
            14,
        );
        if adult {
            m.leaf(HEAD, WHITE, [s * 20, 42, 46], [s * 31, 25, 8], 9, 7);
            m.tilt(joint, DARK, [s * 35, 24, -2], [4, 12, 5], [20, 0, 41 * s]);
        }
    }
    let count = if adult { 3 } else { 1 };
    for i in 0..count {
        m.tilt(
            BODY,
            LIGHT,
            [0, 46, 10 - 16 * i],
            [34 - i * 2, 31 - i, 12],
            [24, 0, 0],
        );
        m.tilt(
            BODY,
            DARK,
            [0, 46, 6 - 16 * i],
            [34 - i * 2, 30 - i, 8],
            [24, 0, 0],
        );
    }
    sail(
        m,
        BODY,
        [LIGHT, DARK],
        [0, 63, 16],
        [1, 60, if adult { -32 } else { -22 }],
        if adult { 33 } else { 26 },
        4,
    );
    if adult {
        m.tail_pivots([9, 45, -34], [34, 54, -65]);
        m.tilt(RIGHT, DARK, [20, 49, -48], [22, 17, 36], [14, -40, 0]);
        m.taper(RIGHT_TIP, DARK, [33, 50, -69], [64, 80, -80], 15, 5);
        fin(
            m,
            RIGHT_TIP,
            [DARK, LIGHT],
            [48, 64, -74],
            [83, 99, -87],
            11,
        );
        fin(
            m,
            RIGHT_TIP,
            [DARK, LIGHT],
            [48, 64, -74],
            [88, 63, -99],
            12,
        );
    } else {
        m.tail_pivots([8, 45, -21], [26, 46, -43]);
        m.taper(RIGHT, DARK, [0, 45, -12], [27, 46, -43], 18, 10);
        fork(m, DARK, [26, 46, -43], 29, 18);
    }
}

fn sturgeon(m: &mut Model, adult: bool) {
    let plates = if adult { 5 } else { 3 };
    let length = plates * 8 + 14;
    let [light, dark] = [LIGHT, DARK].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 39, -7], [29, 21, length], |p| {
        let mottling = (p.z * 14. + 0.7 * (p.y * 11.).sin()).sin() * (p.y * 11.).cos();
        let bar = (0.14 - (p.y + 0.3).abs()) * 8.;
        dark.lerp(light, ((mottling - 0.05) * 1.4).max(bar).clamp(0., 1.))
    });
    m.block(HEAD, LIGHT, [0, 39, 30], [29, 16, 30]);
    mantle(m, HEAD, [0, 39, 52], [30, 10, 24], |p| {
        let chevron = ((0.19 - (p.z + 0.75 * p.x.abs() - 0.62).abs()) * 8.).clamp(0., 1.);
        light.lerp(dark, chevron * p.y.max(0.))
    });
    mouth(m, LIGHT, [28, 68], 16, 23, 2);
    gills(m, [LIGHT, DARK], [29, 38, 28], if adult { 17 } else { 14 });
    m.pair(HEAD, DARK, [19, 49, 42], [13, 11, 13]);
    eyes(m, [48, 51], 20, 8);
    for x in [-21_i32, -7, 7, 21] {
        m.taper(
            HEAD,
            LIGHT,
            [x, 35, 56],
            [x, if adult { 7 } else { 17 }, 68 - x.abs() / 3],
            5,
            2,
        );
    }
    for (s, joint) in FINS {
        fin(
            m,
            joint,
            [DARK, LIGHT],
            [s * 14, 40, 20],
            [s * 58, if adult { 14 } else { 9 }, -10],
            16,
        );
        m.leaf(BODY, DARK, [s * 12, 38, -16], [s * 34, 22, -length], 10, 5);
    }
    for i in 0..plates {
        let z = 19 - i * 14;
        let h = if adult { 86 - 6 * i } else { 67 - 4 * i };
        m.taper(BODY, LIGHT, [0, 48, z], [0, h, z - 13], 12 - i, 1);
        for (s, _) in FINS {
            m.leaf(
                BODY,
                LIGHT,
                [s * (16 - i), 45, z + 9],
                [s * (26 - i), 60 - i, z - 10],
                9 - i,
                6,
            );
            m.leaf(
                BODY,
                LIGHT,
                [s * (20 - i), 32, z + 10],
                [s * (34 - i), 40, z - 10],
                8,
                6,
            );
        }
    }
    let stock = point([0, 39, -length / 2]);
    let tip = point([30, 46, -length - 22]);
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        36,
        |t| stock.lerp(tip, t),
        |t, z| {
            let spots = (t * 17. + 1.71 * z).cos() * (z * 8.).sin();
            (
                21. - 12. * t,
                dark.lerp(light, ((spots - 0.12) * 1.8).clamp(0., 1.)),
            )
        },
    );
    m.tail_pivots([7, 40, -length / 2 - 9], [29, 45, -length - 22]);
    fork(m, DARK, [29, 45, -length - 22], 39, 17);
}

fn paddlefish(m: &mut Model, adult: bool) {
    let [gold, blue] = [LIGHT, DARK].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 44, -7], [29, 24, 48], |p| {
        let waves = (p.y - 0.42 * p.z - 0.07 * (p.z * 10.).cos()).abs();
        let back = (p.x.abs() - 0.45 + 0.22 * p.z).abs();
        let flash = waves.min(back + (-p.y).max(0.));
        blue.lerp(gold, ((0.18 - flash) * 8.).clamp(0., 1.))
    });
    m.ball(HEAD, LIGHT, [0, 42, 30], [28, 22, 30]);
    m.pair(HEAD, DARK, [17, 55, 43], [12, 13, 12]);
    eyes(m, [56, 50], 17, 9);
    mouth(m, LIGHT, [27, 58], if adult { 19 } else { 14 }, 17, 3);
    gills(m, [LIGHT, DARK], [28, 44, 18], 17);
    let spread = if adult { 29 } else { 13 };
    for (s, joint) in FINS {
        fin(
            m,
            joint,
            [DARK, LIGHT],
            [s * 9, 42, 3],
            [s * 50, 14, -13],
            14,
        );
        m.taper(HEAD, LIGHT, [s * 3, 39, 51], [s * spread, 36, 81], 7, 10);
        mantle(m, HEAD, [s * spread, 36, 83], [15, 8, 20], |p| {
            let sensor = p.x * p.x + (p.z - 0.21).powi(2) * 0.66;
            let ring = ((0.13 - (sensor - 0.31).abs()) * 12.).clamp(0., 1.);
            gold.lerp(blue, ring.max(((0.13 - sensor) * 11.).clamp(0., 1.)))
        });
        m.leaf(HEAD, LIGHT, [s * 21, 52, 39], [s * 32, 42, 3], 9, 5);
    }
    m.tail_pivots([8, 47, -34], [28, 53, -60]);
    m.taper(RIGHT, DARK, [0, 44, -25], [29, 54, -61], 17, 9);
    fork(m, LIGHT, [28, 53, -60], 30, 23);
    if adult {
        m.ball(HEAD, LIGHT, [0, 35, 78], [12, 7, 30]);
        m.ball(HEAD, DARK, [0, 41, 93], [7, 3, 11]);
        for i in 0..3 {
            m.tilt(
                BODY,
                DARK,
                [0, 45, 9 - 10 * i],
                [35 - i, 29 - i, 10],
                [20, 0, 0],
            );
            m.tilt(
                BODY,
                LIGHT,
                [0, 45, 7 - 10 * i],
                [36 - i, 29 - i, 5],
                [20, 0, 0],
            );
        }
        fin(
            m,
            RIGHT_TIP,
            [LIGHT, DARK],
            [25, 54, -56],
            [73, 58, -94],
            10,
        );
    } else {
        m.ball(BODY, LIGHT, [0, 34, -3], [25, 17, 39]);
        sail(m, BODY, [DARK, LIGHT], [0, 58, 10], [0, 53, -35], 22, 3);
    }
}

fn trout(m: &mut Model, adult: bool) {
    let width = if adult { 34 } else { 27 };
    let [back, flank, belly] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 50, 0], [width, 26, 40], |p| {
        let wave = p.y + 0.19 * (p.z * TAU).sin();
        let speckle = ((p.z * 15.).cos() * (p.y * 14.).sin() - 0.6).max(0.);
        let bar = ((0.18 - (wave - 0.25).abs()) * 7.).clamp(0., 1.);
        back.lerp(flank, bar).lerp(belly, speckle)
    });
    m.ball(BODY, LIGHT, [0, 41, 5], [width - 2, 20, 38]);
    m.ball(HEAD, LIGHT, [0, 46, 33], [width, 27, 30]);
    mantle(m, HEAD, [0, 56, 32], [width, 20, 27], |p| {
        let eyebrow = (p.y - 0.19 + 0.55 * p.z).abs();
        let cheek = (p.x.abs() - 0.55 + 0.38 * p.z).abs();
        back.lerp(flank, ((0.16 - eyebrow.min(cheek)) * 7.).clamp(0., 1.))
    });
    eyes(m, [50, 54], 19, 10);
    mouth(
        m,
        LIGHT,
        [35, 66],
        width - 8,
        21,
        if adult { -4 } else { 4 },
    );
    gills(m, [DARK, LIGHT], [width, 47, 21], 18);
    m.pair(HEAD, DARK, [8, 44, 61], [2, 2, 3]);
    for (s, joint) in FINS {
        fin(
            m,
            joint,
            [DARK, WHITE],
            [s * 11, 43, 20],
            [s * 50, 25, -9],
            13,
        );
        m.tilt(
            BODY,
            LIGHT,
            [s * (width - 2), 57, 0],
            [5, 10, 5],
            [25, 0, 0],
        );
        m.ball(BODY, LIGHT, [s * (width - 5), 54, -16], [5, 6, 5]);
        if adult {
            m.tilt(HEAD, DARK, [s * 24, 43, 21], [12, 24, 11], [30, 0, 0]);
        }
    }
    m.tail_pivots([13, 52, -20], [49, 75, -52]);
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        48,
        |t| Vec3::new(11. + 38. * t, 49. + 26. * t * t, -19. - 33. * t),
        |t, z| {
            let stripe = (z - 0.32 + 0.21 * (t * TAU).sin()).abs();
            let spot = ((t * 22.).cos() * (z * 14.).sin() - 0.42).max(0.);
            (
                20. - 7. * t,
                back.lerp(flank, ((0.27 - stripe) * 5.).clamp(0., 1.))
                    .lerp(belly, spot),
            )
        },
    );
    fin(
        m,
        RIGHT_TIP,
        [DARK, LIGHT],
        [43, 61, -46],
        [63, 104, -61],
        16,
    );
    fin(
        m,
        RIGHT_TIP,
        [DARK, WHITE],
        [43, 66, -46],
        [75, 77, -74],
        11,
    );
    sail(
        m,
        BODY,
        [DARK, LIGHT],
        [0, 67, 15],
        [22, 63, -38],
        if adult { 39 } else { 31 },
        5,
    );
    curve(
        m,
        BODY,
        LIGHT,
        4,
        &[[0, 65, 10], [2, 78, 3], [9, 86, -14], [17, 85, -28]],
    );
    // A continuous pale keel curls up into the tail. The adult carries
    // its much deeper belly below the waterline of the flank.
    let drop = if adult { 23. } else { 14. };
    sweep(
        m,
        BODY,
        Vec3::X,
        48,
        |t| {
            let (y, z) = (t * PI).sin_cos();
            Vec3::new(3. + 32. * t, 33. + 19. * t * t - drop * y, 41. * z)
        },
        |t, z| {
            let band = (0.72 - z.abs()) * 2.;
            let radius = 11. + 6. * (t * PI).sin();
            (radius, flank.lerp(belly, band.clamp(0., 1.)))
        },
    );
}

fn burbot(m: &mut Model, adult: bool) {
    let [dark, light] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, HEAD, [0, 51, 39], [37, 19, 31], |p| {
        let band = (p.z - p.x.abs() * 0.63 - 0.21 * p.y).abs();
        dark.lerp(light, ((0.25 - band) * 6.).clamp(0., 1.))
    });
    m.ball(HEAD, LIGHT, [0, 43, 44], [34, 13, 28]);
    eyes(m, [53, 61], 22, 9);
    let lip = mouth(m, LIGHT, [42, 76], if adult { 26 } else { 21 }, 21, -3);
    gills(m, [DARK, LIGHT], [32, 48, 26], 13);
    sweep(
        m,
        lip,
        Vec3::Z,
        24,
        |t| Vec3::new(5. - 5. * (t * PI).cos(), 38. - 27. * t, 61. + 6. * t),
        |t, _| (5. - t, light.lerp(dark, (t * PI * 3.).sin().max(0.) * 0.45)),
    );
    if adult {
        m.block(lip, LIGHT, [18, 15, 66], [6, 9, 4]);
        m.block(lip, DARK, [22, 17, 68], [3, 3, 3]);
    }
    mantle(m, BODY, [0, 51, 4], [27, 21, 48], |p| {
        let mottling = (p.z * 12. + 1.8 * (p.y * 6.).sin()).cos() * (p.x * 13.).sin().abs();
        let belly = (-p.y - 0.42) * 4.;
        dark.lerp(light, ((mottling - 0.27) * 2.).max(belly).clamp(0., 1.))
    });
    m.tail_pivots([10, 50, -23], [47, 38, -53]);
    m.tilt(RIGHT, DARK, [25, 45, -35], [17, 14, 41], [-15, -52, 0]);
    m.tilt(RIGHT_TIP, DARK, [65, 48, -48], [16, 12, 27], [30, -105, 0]);
    fin(
        m,
        RIGHT_TIP,
        [LIGHT, DARK],
        [70, 44, -46],
        [91, 77, -31],
        17,
    );
    for (s, joint) in FINS {
        fin(
            m,
            joint,
            [LIGHT, DARK],
            [s * 13, 44, 28],
            [s * 48, 24, 3],
            12,
        );
        m.ball(BODY, LIGHT, [s * 23, 53, 19], [6; 3]);
        m.ball(BODY, LIGHT, [s * 24, 46, -5], [5; 3]);
    }
    sail(
        m,
        BODY,
        [LIGHT, DARK],
        [0, 63, 27],
        [
            if adult { 12 } else { 0 },
            59,
            if adult { -38 } else { -19 },
        ],
        if adult { 32 } else { 22 },
        if adult { 7 } else { 4 },
    );
    if adult {
        for i in 0..6 {
            let x = (i - 2).max(0) * 6;
            let z = 21 - i * 11;
            m.tilt(BODY, LIGHT, [x, 34 - i * 2, z], [7, 14, 13], [-25, 0, 0]);
        }
    }
}

fn pike(m: &mut Model, stage: i32) {
    let jaw = if stage == 3 { 78 } else { 78 + stage * 10 };
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 45, -1], [27, 23, 53], |p| {
        let bars = ((p.z * 14. + p.y * 3.).cos() - 0.28) * 1.7;
        let mask = ((0.78 - p.y.abs()) * 4.).clamp(0., 1.);
        let chin = ((-p.y - 0.25) * 3.).clamp(0., 1.);
        dark.lerp(light, bars.clamp(0., 1.) * mask)
            .lerp(white, chin)
    });
    mantle(m, HEAD, [0, 44, 35], [30, 26, 32], |p| {
        let mask = ((0.22 - (p.y - 0.44 * p.z).abs()) * 7.).clamp(0., 1.);
        let chin = ((-p.y - 0.09) * 4.).clamp(0., 1.);
        dark.lerp(light, mask).lerp(white, chin)
    });
    let lip = m.jaw([0, 39, 46]);
    gills(
        m,
        [LIGHT, DARK],
        [if stage == 3 { 36 } else { 29 }, 44, 18],
        13 + 3 * stage,
    );
    m.tilt(lip, WHITE, [0, 36, 56], [22, 9, jaw - 51], [6, 0, 0]);
    if stage < 3 {
        m.taper(HEAD, LIGHT, [0, 48, 44], [0, 44, jaw], 18, 3);
        m.tilt(lip, INK, [0, 41, 64], [21, 4, jaw - 67], [8, 0, 0]);
    } else {
        m.block(HEAD, DARK, [0, 44, 66], [22, 14, 13]);
        m.block(HEAD, LIGHT, [0, 47, 78], [20, 11, 5]);
        m.block(HEAD, INK, [0, 44, 80], [16, 5, 4]);
        m.pair(HEAD, DARK, [10, 54, 81], [4, 3, 3]);
        m.block(lip, LIGHT, [0, 38, 76], [19, 3, 8]);
        for i in 0..3 {
            m.pair(HEAD, LIGHT, [25, 46, 12 + i * 9], [13, 20, 7]);
        }
    }
    eyes(m, [51, 54], 22, 8);
    for (s, joint) in FINS {
        m.brow(
            [s * 21, 60, 54],
            if stage == 1 { DARK } else { LIGHT },
            [11, 4, 7],
            s * 23,
        );
        if stage > 1 {
            for i in 0..3 {
                let z = 55 + 6 * i;
                m.taper(
                    lip,
                    WHITE,
                    [s * (17 - i), 36, z],
                    [s * (18 - i), 45 - i, z + 2],
                    3,
                    0,
                );
            }
        }
        m.leaf(HEAD, DARK, [s * 10, 58, 63], [s * 32, 73, 27], 8, 7);
        fin(
            m,
            joint,
            [LIGHT, DARK],
            [s * 18, 43, 16],
            [s * (38 + 7 * stage), 10, -20],
            13 + stage,
        );
        if stage > 1 {
            m.leaf(
                HEAD,
                LIGHT,
                [s * 12, 58, 24],
                [s * (18 + stage * 6), 76, -20],
                11,
                7,
            );
        }
    }
    m.tail_pivots([10, 48, -29], [38, 56, -63]);
    m.taper(RIGHT, DARK, [2, 45, -19], [39, 57, -64], 23, 7);
    sail(
        m,
        RIGHT,
        [LIGHT, DARK],
        [7, 54, -26],
        [29, 57, -62],
        19 + 4 * stage,
        stage + 3,
    );
    fork(m, DARK, [38, 56, -63], 26, 28);
}

/// Squat, living pressure-chamber muskellunge, from the reviewed native
/// front/rear sprite. Do not reuse the northern pike's long lance face.
fn musketunge(m: &mut Model) {
    let [blue, violet, white, ink] = [LIGHT, DARK, WHITE, INK].map(|c| m.pigment(c));
    mantle(m, BODY, [0, 42, -9], [30, 27, 42], |p| {
        blue.lerp(violet, (0.12 + 0.68 * (-p.y).max(0.)).clamp(0., 1.))
    });
    // Blender-authored, hand-shaped closed pressure plates and bracing
    // fins. The imported cage is never retained as a separate render.
    // Every point is part of the same native skin, palette and clip rig.
    append_musketunge_carapace(m);
    // A broad sloped skull and broad hollow water-launching mouth.
    m.surface(HEAD, "sloped muzzle skull", [32, 24], |row, a| {
        let t = row as f32 / 24.;
        let (f, u) = a.sin_cos();
        let span = (PI * t).sin().max(0.).powf(0.47);
        let p = Vec3::new(
            24. * span * u,
            48. + 15. * (1. - t) + span * (14. * f - 5. * t),
            3. + 65. * t,
        );
        let stripe = (1. - 6. * (u.abs() - 0.34).abs()).max(0.) * f.max(0.);
        (
            p,
            blue.lerp(violet, 0.48 * (-f).max(0.))
                .lerp(white, stripe * 0.48),
        )
    });
    // The quadrilateral opening is a genuine recessed throat with thick
    // organic lips, not nostrils in an opaque cuboid.
    let rings = [
        (36., 0., 0.),
        (46., 14., 9.),
        (59., 23., 14.),
        (68., 24., 15.),
        (72., 21., 12.),
        (71., 16., 8.),
        (59., 13., 7.),
        (48., 0., 0.),
    ];
    m.surface(HEAD, "pressure mouth", [40, 7], |row, a| {
        let (z, w, h) = rings[row as usize];
        let (f, u) = a.sin_cos();
        let square = |v: f32| v.signum() * v.abs().powf(0.40);
        let p = Vec3::new(w * square(u), 40. + h * square(f), z);
        let color = match row {
            0..=2 => blue,
            3..=4 => white,
            5 => violet,
            _ => ink,
        };
        (p, color)
    });
    let lip = m.jaw([0, 34, 47]);
    m.tilt(lip, LIGHT, [0, 25, 62], [20, 5, 15], [0, 0, 0]);
    // Compact fierce near-side eyes frame the slopes under the armored cheeks.
    eyes(m, [53, 48], 19, 8);
    for (s, joint) in FINS {
        m.brow([s * 18, 61, 53], LIGHT, [11, 3, 6], s * 24);
        m.hinge(joint, [s * 15, 30, 5]);
    }
    m.tail_pivots([4, 49, -32], [22, 74, -59]);
    m.taper(RIGHT, DARK, [3, 47, -27], [22, 74, -59], 18, 7);
    fork(m, LIGHT, [22, 74, -59], 23, 23);
}

#[derive(serde::Deserialize)]
struct Carapace {
    schema: u8,
    parts: Vec<CarapacePart>,
}

#[derive(serde::Deserialize)]
struct CarapacePart {
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

fn append_musketunge_carapace(m: &mut Model) {
    let asset: Carapace = serde_json::from_str(include_str!(
        "../../../models/northstar_species/musketunge-carapace.json"
    ))
    .expect("authored Musketunge surface");
    assert_eq!(asset.schema, 1);
    assert_eq!(asset.parts.len(), 10);
    for part in asset.parts {
        let joint = match part.joint.as_str() {
            "body" => BODY,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            _ => panic!("unknown Musketunge skin attachment"),
        };
        let n = part.positions.len();
        assert_eq!(part.normals.len(), n);
        assert_eq!(part.pigments.len(), n);
        assert_eq!(part.indices.len(), 6 * (n - 2), "closed sculpt");
        assert!(part.indices.iter().all(|&i| (i as usize) < n));
        assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(part.positions);
        m.mesh.normals.extend(
            part.normals
                .into_iter()
                .map(|n| Vec3::from_array(n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(part.pigments.into_iter().map(|w| {
            let w = Vec3::from_array(w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(part.indices.into_iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", part.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}

#[cfg(test)]
mod musketunge_shape_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    #[test]
    fn musketunge_has_two_ribbed_pressure_chambers_open_muzzle_and_recoil_fins() {
        let mut m = Model::new(
            [[255; 3], [74, 181, 255], [74, 57, 165], [0; 3]],
            Gaze::for_species("musketunge"),
        );
        assert!(sculpt(&mut m, "musketunge"));
        for (label, n) in [
            ("pressure chamber", 2),
            ("segmented armor rib", 6),
            ("pressure mouth", 1),
            ("recoil fin", 2),
            ("tail fan", 1),
        ] {
            assert_eq!(
                m.parts
                    .iter()
                    .filter(|p| p.name.contains(&format!("/{label}-")))
                    .count(),
                n
            );
        }
        let mouth = m
            .parts
            .iter()
            .find(|p| p.name.contains("/pressure mouth-"))
            .unwrap();
        let depth = m.mesh.positions[mouth.vertices.clone()]
            .iter()
            .map(|p| p[2])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), z| {
                (lo.min(z), hi.max(z))
            });
        assert!(depth.1 - depth.0 > 30.);
        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }
}
