//! Shelled crawlers, bellows and lake-bottom fossils.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT_TIP, LIGHT, Model, RIGHT_CREST, RIGHT_TIP, WHITE,
};
use super::{SIDES, curve, eyes, mantle, mouth, point, sweep};

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "snugslug" => snail(m, 1),
        "mantlsnail" => snail(m, 2),
        "cloisterra" => snail(m, 3),
        "clinklaw" => crayfish(m, false),
        "trapnack" => crayfish(m, true),
        "driptip" => limestone(m, 1),
        "sinknook" => limestone(m, 2),
        "karstalker" => limestone(m, 3),
        "trilume" => trilobite(m, false),
        "panoplite" => trilobite(m, true),
        "siphlet" => cephalopod(m, false),
        "obelurk" => cephalopod(m, true),
        "leechimp" => leech(m, false),
        "leechurge" => leech(m, true),
        "rondive" => whirligig(m),
        _ => return false,
    }
    true
}

fn snail(m: &mut Model, stage: i32) {
    let width = 19 + 7 * stage;
    let height = 26 + 6 * stage;
    // Broad muscular foot with an undulating margin below the mantle.
    let [foot, rim] = [LIGHT, DARK].map(|i| m.pigment(i));
    m.surface(BODY, "mantle fringe", [48, 22], |row, theta| {
        let t = row as f32 / 22.;
        let (z, x) = theta.sin_cos();
        let wave = (theta * 14.).cos();
        let r = (t * PI).sin().max(0.).powf(0.46) * (1. + wave * 0.045);
        let p = Vec3::new(
            x * r * (width + 4) as f32,
            28. * t + wave * r * 1.3,
            z * r * (45 + stage * 5) as f32 - 1.,
        );
        (p, foot.lerp(rim, ((0.43 - t) * 3.).clamp(0., 1.)))
    });
    let [shell, band, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(
        m,
        BODY,
        [0, height + 10, -9],
        [width + 1, height, 32 + 6 * stage],
        |p| {
            let growth = (p.z * 10. + p.y * 7. + p.x.abs() * 8.).cos();
            let rim = (p.y * 0.87 + p.z * 0.32 - 0.53)
                .abs()
                .min((p.y - 0.28 * (p.x * 6.).cos() + 0.09 * stage as f32).abs());
            let gleam = ((p.y - p.z * 0.4 - 0.76) * 2.4).clamp(0., 0.69);
            shell.lerp(band, (1. - 7. * rim).max(0.)).lerp(white, gleam) * (0.94 + growth * 0.06)
        },
    );
    m.ball(HEAD, LIGHT, [0, 32, 36], [24, 21, 20]);
    let jaw = mouth(m, LIGHT, [26, 60], 13, 16, 5 - stage);
    for (s, arm, _, _) in SIDES {
        m.hinge(arm, [s * (width - 9), 21, 11]);
        // Short tactile tentacles curve out below the long eye stalks.
        sweep(
            m,
            jaw,
            Vec3::Y,
            20,
            |t| {
                Vec3::new(
                    s as f32 * (11. + (8. + stage as f32 * 2.) * t),
                    26. + 6. * t * t,
                    46. + 17. * t,
                )
            },
            |t, _| (4. - 2. * t + 1.7 * t.powi(7), band.lerp(shell, t.powi(3))),
        );
        let eye_y = if stage == 3 { 42 } else { 60 };
        m.taper(HEAD, LIGHT, [s * 11, 33, 44], [s * 15, eye_y, 49], 6, 4);
        m.ball(HEAD, LIGHT, [s * 15, eye_y, 49], [10, 11, 9]);
        m.tilt(
            arm,
            LIGHT,
            [s * (width - 5), 17, 26],
            [13, 10, 27],
            [13, -22 * s, 0],
        );
        // Both flanks carry a spiral in relief.
        sweep(
            m,
            BODY,
            Vec3::X,
            88,
            |t| {
                let (a, b) = (t * TAU * 1.46).sin_cos();
                let r = 0.12 + 0.68 * t;
                let x = (1. - r * r).sqrt() * (width + 1) as f32;
                Vec3::new(
                    s as f32 * x,
                    height as f32 * (1. + r * a) + 10.,
                    (32 + 6 * stage) as f32 * r * b - 9.,
                )
            },
            |t, z| {
                let seam = (z * s as f32).max(0.);
                (2.1 + 3.6 * t, band.lerp(shell, 0.78 * seam))
            },
        );
    }
    eyes(m, [if stage == 3 { 42 } else { 60 }, 54], 15, 6);
    if stage >= 2 {
        m.tilt(
            BODY,
            LIGHT,
            [0, height + 10, -30 - 6 * stage],
            [width - 11, 6, 9],
            [14, 0, 0],
        );
        m.tilt(BODY, LIGHT, [0, 56, 12], [width + 3, 14, 29], [-22, 0, 0]);
        m.tilt(BODY, DARK, [0, 61, 10], [width, 14, 30], [-22, 0, 0]);
        m.pair(BODY, LIGHT, [15, 75, -6], [7, 4, 9]);
    }
    if stage == 3 {
        m.tilt(BODY, LIGHT, [0, 63, 28], [49, 10, 33], [11, 0, 0]);
        m.tilt(BODY, DARK, [0, 69, 24], [46, 11, 33], [11, 0, 0]);
        m.ball(BODY, DARK, [0, 71, -4], [32, 20, 31]);
        m.pair(BODY, LIGHT, [13, 88, -3], [9, 5, 8]);
        m.ball(BODY, LIGHT, [0, 82, 18], [7; 3]);
    }
}

fn crayfish(m: &mut Model, trapped: bool) {
    m.ball(BODY, DARK, [0, 41, -3], [36, 28, 51]);
    let [armor, ivory] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, HEAD, [0, 43, 32], [30, 21, 27], |p| {
        let seam = (p.z + 0.63 * p.x.abs() - 0.6).abs();
        ivory.lerp(armor, (1. - seam * 7.).max(0.))
    });
    let jaw = mouth(m, LIGHT, [37, 63], 14, 18, 3);
    for (s, arm, foot, hind) in SIDES {
        m.taper(HEAD, LIGHT, [s * 12, 49, 37], [s * 20, 78, 41], 6, 4);
        m.ball(HEAD, LIGHT, [s * 20, 78, 41], [11; 3]);
        let feeler = if s < 0 { CREST } else { RIGHT_CREST };
        m.hinge(feeler, [s * 7, 46, 51]);
        sweep(
            m,
            feeler,
            Vec3::Z,
            28,
            |t| {
                let reach = if trapped { 51. } else { 35. };
                Vec3::new(
                    s as f32 * (7. + (reach - 7.) * t * (0.75 + 0.25 * t)),
                    45. + 23. * (t * 1.91).sin(),
                    51. + 27. * t,
                )
            },
            |t, _| (3.6 - 2.4 * t, ivory.lerp(armor, t.powi(2))),
        );
        // Folded mouthparts under the rostrum move with the lower jaw.
        m.taper(jaw, DARK, [s * 13, 39, 52], [s * 6, 32, 64], 5, 2);
        m.taper(HEAD, LIGHT, [s * 10, 50, 52], [s * 7, 41, 63], 5, 2);
        for (joint, z) in [(foot, 21), (foot, 0), (hind, -23)] {
            m.taper(joint, DARK, [s * 15, 38, z], [s * 38, 27, z], 9, 7);
            m.taper(joint, LIGHT, [s * 36, 31, z], [s * 45, 0, z + 14], 8, 1);
        }
        let claw = if s < 0 { LEFT_TIP } else { RIGHT_TIP };
        m.hinge(arm, [s * 19, 47, 24]);
        m.hinge(claw, [s * 41, 43, 46]);
        m.taper(arm, LIGHT, [s * 12, 48, 19], [s * 47, 42, 51], 12, 9);
        let r = if trapped { 21 } else { 16 };
        m.ball(claw, DARK, [s * 49, 43, 53], [r, r, r]);
        // Arch both fingers over a tapered gap. The cutting edges remain
        // visible from above as the claw rolls with the forearm.
        for finger in [-1., 1.] {
            sweep(
                m,
                claw,
                Vec3::X,
                28,
                |t| {
                    let x = 49. + 7. * finger + 6. * (t * PI).sin() - 13. * t;
                    let y = 47. + finger * (6. + 9. * (t * 2.57).sin());
                    Vec3::new(s as f32 * x, y, 53. + 37. * t)
                },
                |t, z| {
                    let edge = ((t - 0.65) * 4. + 0.53 * (z * s as f32)).clamp(0., 1.);
                    ((r - 4) as f32 * (1. - t) + 2., armor.lerp(ivory, edge))
                },
            );
        }
        for i in 0..2 {
            m.taper(
                claw,
                LIGHT,
                [s * (46 - i * 3), 36, 69 + i * 8],
                [s * (48 - i * 3), 44, 72 + i * 8],
                4,
                0,
            );
        }
        if trapped {
            m.taper(claw, LIGHT, [s * 48, 57, 74], [s * 40, 46, 77], 6, 0);
        }
    }
    eyes(m, [78, 47], 20, 7);
    for i in 0..if trapped { 5 } else { 3 } {
        m.ball(
            BODY,
            LIGHT,
            [0, 41 - i * 2, 16 - 14 * i],
            [39 - 2 * i, 30 - i, 9],
        );
    }
    if trapped {
        m.pair(BODY, DARK, [21, 59, -6], [6, 8, 40]);
        m.tilt(BODY, DARK, [0, 67, -6], [6, 7, 39], [-7, 0, 0]);
    }
    let tail = m.brush([0, 33, -35]);
    // Abdominal plates telescope towards the fan, the last hugging
    // the tail stem so the joint is hidden as the fan turns.
    for i in 0..4 {
        let size = 27 - i * 4;
        let z = -30 - i * 11;
        m.tilt(tail, LIGHT, [0, 36, z], [size, size - 3, 11], [-18, 0, 0]);
        m.tilt(
            tail,
            DARK,
            [0, 37, z - 3],
            [size - 1, size - 3, 9],
            [-18, 0, 0],
        );
    }
    m.taper(tail, DARK, [0, 33, -27], [0, 32, -68], 23, 10);
    for x in [-34, -17, 0, 17, 34] {
        m.leaf(tail, LIGHT, [0, 31, -55], [x, 45, -87], 14, 8);
        m.leaf(tail, DARK, [0, 35, -58], [x, 48, -82], 5, 6);
    }
}

fn limestone(m: &mut Model, stage: i32) {
    let width = 27 + 6 * stage;
    let crown = if stage == 3 { 68 } else { 43 };
    m.block(BODY, DARK, [0, 30, -2], [width - 6, 18, 17 + stage * 5]);
    for i in -stage..=stage {
        let x = i * 10;
        let z = -17 - stage * 5 + i.abs() * 2;
        let peak = 48 + stage * 3;
        m.taper(
            BODY,
            LIGHT,
            [x, peak, z],
            [x + 3, 21 + 4 * i.abs(), z - 5],
            9,
            1,
        );
        m.taper(
            BODY,
            DARK,
            [x, peak - 1, z - 3],
            [x + 2, 30 + 3 * i.abs(), z - 7],
            6,
            1,
        );
    }
    for (s, arm, foot, hind) in SIDES {
        let stance = if stage == 1 { width - 11 } else { width };
        m.taper(
            foot,
            LIGHT,
            [s * (width - 11), 33, 16],
            [s * stance, 2, 25],
            10,
            12,
        );
        m.block(foot, LIGHT, [s * stance, 6, 28], [13, 6, 15]);
        if stage >= 2 {
            m.taper(
                hind,
                LIGHT,
                [s * (width - 11), 35, -15],
                [s * width, 0, -30],
                11,
                14,
            );
            m.block(BODY, LIGHT, [s * (width - 2), 41, -10], [12, 8, 36]);
        }
        if stage == 3 {
            m.taper(arm, DARK, [s * 27, 34, 11], [s * 48, 67, 30], 15, 12);
            m.taper(arm, LIGHT, [s * 47, 58, 26], [s * 38, 51, 54], 10, 3);
        }
    }
    if stage == 1 {
        m.taper(HEAD, LIGHT, [0, 44, 0], [4, 82, -10], 28, 2);
        m.tilt(HEAD, LIGHT, [0, 52, 0], [34, 8, 31], [0, 0, 9]);
        m.taper(HEAD, DARK, [1, 57, -3], [2, 60, -4], 21, 17);
    } else {
        m.tilt(
            HEAD,
            DARK,
            [0, crown + 10, -6],
            [width + 1, 6, 47],
            [-4, 0, -5],
        );
        m.tilt(
            HEAD,
            LIGHT,
            [0, crown + 16, -8],
            [width + 4, 11, 47],
            [-4, 0, -5],
        );
        m.tilt(
            HEAD,
            WHITE,
            [-11, crown + 24, -18],
            [15, 4, 26],
            [-4, 21, -5],
        );
        m.tilt(HEAD, LIGHT, [9, crown + 21, 3], [17, 8, 31], [-4, 16, -5]);
    }
    // Faceted limestone ledges with a dark bedding plane and a pale,
    // overhanging rim. The outcrop projects farther over the mouth with age.
    let [stone, shadow, white] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    let strata = [
        (0., -9., shadow),
        (0.78, -9., shadow),
        (0.99, -5., stone),
        (0.94, -2., stone),
        (0.91, 0., shadow),
        (1., 2., stone),
        (1.02, 6., stone),
        (0.91, 10., white.lerp(stone, 0.56)),
        (0., 12., stone),
    ];
    m.surface(HEAD, "limestone", [40, 8], |row, theta| {
        let (r, y, paint) = strata[row as usize];
        let (z, x) = theta.sin_cos();
        let fracture = (8. * theta + 0.17 * y).cos().max(0.).powi(4);
        let flake = 1. + 0.09 * (5. * theta).sin() - 0.13 * fracture;
        let ledge = Vec3::new(
            (width + 9) as f32 * x,
            5. * x + 3. * z - 5. * fracture,
            (stage * 11 + 24) as f32 * z,
        );
        (
            Vec3::new(0., crown as f32 + y, 8.) + ledge * r * flake,
            paint.lerp(shadow, 0.69 * fracture * r),
        )
    });
    // Drips grow on the low corners of the ledge, lengthening into
    // the outer fangs of the adult's cavern mouth.
    for s in [-1, 1] {
        let x = s * (width - 6);
        let z = 13 + 9 * stage;
        m.taper(
            HEAD,
            LIGHT,
            [x, crown + 1, z],
            [x - 3 * s, crown - 10 - 5 * stage, z + 4],
            8,
            1,
        );
        m.taper(
            HEAD,
            LIGHT,
            [x - 7 * s, crown + 1, z + 2],
            [x - 9 * s, crown - 8 - 2 * stage, z + 6],
            5,
            1,
        );
    }
    if stage == 3 {
        m.block(HEAD, INK, [0, 38, 35], [34, 29, 19]);
        let hinge = m.jaw([0, 12, 47]);
        m.block(hinge, LIGHT, [0, 17, 46], [39, 7, 23]);
        m.block(hinge, DARK, [0, 23, 44], [32, 5, 18]);
        for x in [-25, 0, 25] {
            m.taper(
                HEAD,
                LIGHT,
                [x, 72, 52],
                [x, if x == 0 { 42 } else { 48 }, 57],
                8,
                2,
            );
            m.taper(
                hinge,
                LIGHT,
                [x, 17, 59],
                [x, if x == 0 { 31 } else { 37 }, 58],
                8,
                2,
            );
        }
        eyes(m, [46, 54], 13, 6);
        for s in [-1, 1] {
            m.brow([s * 13, 53, 54], DARK, [11, 3, 6], s * 24);
            m.taper(hinge, LIGHT, [s * 34, 18, 53], [s * 35, 35, 47], 7, 2);
        }
    } else {
        m.ball(HEAD, DARK, [0, 30, 24], [25, 14, 16]);
        eyes(m, [30, 36], 11, 6);
        mouth(m, DARK, [21, 43], 11, 12, 4);
        if stage == 1 {
            m.tilt(HEAD, LIGHT, [8, 63, 8], [14, 5, 15], [-17, 0, -20]);
            m.tilt(HEAD, DARK, [6, 60, 8], [15, 3, 15], [-17, 0, -20]);
        }
        if stage == 2 {
            m.pair(HEAD, LIGHT, [17, 28, 34], [4, 4, 5]);
            for s in [-1, 1] {
                m.taper(HEAD, LIGHT, [s * 26, 41, 36], [s * 23, 24, 35], 7, 2);
            }
        }
    }
}

fn trilobite(m: &mut Model, adult: bool) {
    // Overlapping pleura narrow towards the tail. Keep the soft underside
    // below them so the central ridge reads all the way down the back.
    m.ball(BODY, DARK, [0, 32, -4], [34, 21, 42]);
    for s in [-1, 1] {
        // The genal spines grow back alongside the ribs, enclosing the
        // tail fan in the heavier adult.
        m.leaf(
            BODY,
            LIGHT,
            [s * 31, 48, 5],
            [s * 22, 25, if adult { -78 } else { -59 }],
            10,
            7,
        );
        m.leaf(
            BODY,
            DARK,
            [s * 28, 53, 4],
            [s * 19, 30, if adult { -70 } else { -49 }],
            6,
            6,
        );
    }
    m.leaf(BODY, LIGHT, [0, 41, -23], [0, 27, -71], 15, 8);
    let [shield, edge] = [LIGHT, DARK].map(|i| m.pigment(i));
    for (z, y, width, pitch) in [
        (16, 48, 46, -8),
        (0, 47, 45, -14),
        (-16, 45, 42, -21),
        (-31, 40, 36, -30),
        (-43, 34, 27, -44),
    ] {
        // Each rib wraps down and back around its neighbors. A raised
        // pale central plate is set off by the dark trailing bevel.
        m.surface(BODY, "pleura", [24, 32], |row, theta| {
            let (radius, side) = (row as f32 * PI / 32.).sin_cos();
            let (back, up) = theta.sin_cos();
            let rib = radius.max(0.).powf(0.74);
            let w = side * side;
            let p = Vec3::new(
                side * width as f32,
                y as f32 + 20. * up * rib - 14. * w,
                z as f32 + 12. * back * rib - 17. * w + 5. * up * rib,
            );
            let line = ((0.1 - (side.abs() - 0.4).abs()) * 10.).clamp(0., 1.);
            let lip = ((-back - 0.71) * 2.).clamp(0., 0.46);
            (p, shield.lerp(edge, line.max(lip)))
        });
        m.tilt(
            BODY,
            if adult { DARK } else { LIGHT },
            [0, y + 21, z - 4],
            [width / 3, 8, 11],
            [pitch, 0, 0],
        );
    }
    m.block(HEAD, DARK, [0, 43, 34], [38, 20, 20]);
    m.block(HEAD, INK, [0, 45, 50], [35, 14, 9]);
    // The glabella rises from the last thoracic plate and drops to a
    // point between the eyes. The adult's median keel splits the shield.
    m.surface(HEAD, "glabella", [36, 40], |row, theta| {
        let t = row as f32 / 40.;
        let r = (PI * t).sin().max(0.).powf(0.53);
        let (down, side) = theta.sin_cos();
        let width = if adult { 22. } else { 16. };
        let crest = if adult { 16. } else { 10. };
        let keel = (1. - side.abs()).powi(3);
        let height = 13. + crest * keel * (-down).max(0.);
        let p = Vec3::new(
            width * side * r * (1.42 - t),
            60. - 12. * t.powi(4) - down * r * height,
            4. + 61. * t,
        );
        let groove = ((0.18 - (side.abs() - 0.52).abs()) * 9.).clamp(0., 1.);
        let line = if adult {
            keel.max(groove * 0.7)
        } else {
            groove * 0.57
        };
        (p, shield.lerp(edge, line))
    });
    let (_, gaze) = m.eye_joints(HEAD, 44, 6);
    let jaw = m.jaw([0, 33, 45]);
    m.tilt(jaw, DARK, [0, 30, 48], [22, 7, 11], [8, 0, 0]);
    for (s, arm, foot, hind) in SIDES {
        m.hinge(arm, [s * 25, 40, 25]);
        let slant = if adult { 24 } else { 9 };
        m.brow([s * 17, 53, 56], LIGHT, [17, 5, 6], s * slant);
        m.taper(
            jaw,
            LIGHT,
            [s * 18, 33, 51],
            [s * 8, if adult { 17 } else { 22 }, 61],
            6,
            1,
        );
        m.taper(HEAD, DARK, [s * 22, 31, 36], [s * 29, 22, 59], 6, 2);
        m.tilt(
            gaze,
            WHITE,
            [s * 18, 44, 59],
            [12, if adult { 5 } else { 7 }, 3],
            [0, 0, s * slant],
        );
        m.tilt(HEAD, LIGHT, [s * 22, 60, 36], [21, 9, 27], [12, 0, s * 16]);
        // The cheek guard wraps around the eye socket and sweeps back
        // to a spur behind the head. A dark bevel follows its underside.
        sweep(
            m,
            HEAD,
            Vec3::Y,
            32,
            |t| {
                let arc = (1.8 * t).sin();
                let span = if adult { 28. } else { 20. };
                Vec3::new(
                    s as f32 * (27. + span * arc),
                    62. - 13. * arc + 8. * t * t,
                    49. - 46. * t * t,
                )
            },
            |t, z| {
                let thickness = if adult { 13. } else { 9. };
                let lip = ((-z - 0.45) * 3.).clamp(0., 1.);
                (2. + thickness * (1. - t * t), shield.lerp(edge, lip))
            },
        );
        for (joint, z) in [(foot, 14), (hind, -12), (hind, -32)] {
            m.taper(joint, LIGHT, [s * 23, 32, z], [s * 42, 0, z + 7], 10, 4);
        }
        if adult {
            m.leaf(HEAD, DARK, [s * 17, 62, 34], [s * 39, 80, 52], 10, 7);
            m.leaf(HEAD, LIGHT, [s * 16, 60, 39], [s * 36, 78, 54], 9, 6);
            m.taper(jaw, LIGHT, [s * 21, 32, 53], [s * 24, 20, 67], 6, 4);
            m.taper(jaw, LIGHT, [s * 24, 20, 67], [s * 12, 25, 76], 5, 0);
            m.ball(arm, DARK, [s * 39, 35, 25], [17, 18, 18]);
            m.tilt(arm, LIGHT, [s * 42, 22, 48], [17, 12, 29], [37, 0, 0]);
            m.tilt(arm, DARK, [s * 42, 27, 51], [5, 11, 22], [32, 0, 0]);
            m.tilt(HEAD, LIGHT, [s * 33, 39, 47], [5, 16, 10], [15, 0, 19 * s]);
        } else {
            sweep(
                m,
                jaw,
                Vec3::Y,
                24,
                |t| {
                    Vec3::new(
                        s as f32 * (11. + 22. * t * t),
                        32. - 9. * (3.6 * t).sin(),
                        51. + 28. * (1.8 * t).sin(),
                    )
                },
                |t, _| (4.2 - 2.7 * t, edge.lerp(shield, t)),
            );
            m.leaf(arm, LIGHT, [s * 19, 38, 30], [s * 48, 11, 48], 10, 8);
        }
    }
}

fn cephalopod(m: &mut Model, adult: bool) {
    let end = if adult { [42, 123, -35] } else { [14, 91, -10] };
    let [skin, line] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 33, 0], [28, 27, 29], |p| {
        let chevron = (p.y - 0.73 * p.x.abs() + 0.49).abs();
        skin.lerp(line, ((0.22 - chevron) * 7.).clamp(0., 1.))
    });
    m.ball(HEAD, INK, [0, 40, 12], [24, 16, 21]);
    eyes(m, [40, 28], 11, 7);
    let jaw = mouth(m, DARK, [30, 37], 13, 15, 4);
    m.taper(HEAD, LIGHT, [0, 35, 30], [0, 28, 39], 6, 1);
    m.taper(jaw, LIGHT, [0, 25, 29], [0, 29, 38], 5, 1);
    let [shell, edge, white] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    let base = point([0, 46, 0]);
    let axis = (point(end) - base).normalize();
    let across = axis.cross(Vec3::Z).normalize();
    let levels = if adult { 4. } else { 2. };
    m.surface(HEAD, "spire", [40, 64], |row, theta| {
        let t = ((row as f32 - 1.) / 63.).max(0.);
        let ridge = (TAU * levels * t - theta).cos();
        let lip = if row <= 2 {
            1.
        } else {
            ((ridge - 0.37) * 2.4).clamp(0., 1.)
        };
        let flute = (theta * 11. + t * TAU).cos();
        let r = if row == 0 {
            0.
        } else {
            (35. + 5.2 * lip + 1.4 * flute) * (1. - t).powf(0.79)
        };
        let (z, x) = theta.sin_cos();
        let p = base.lerp(point(end), t) + r * (across * x + across.cross(axis) * z);
        let nacre = (x * 0.64 + z * 0.77 - 0.7).max(0.);
        (
            p,
            shell
                .lerp(white, nacre + 0.18 * flute.max(0.))
                .lerp(edge, lip),
        )
    });
    for (s, arm, foot, hind) in SIDES {
        m.hinge(arm, [s * 20, 26, -4]);
        if adult {
            m.brow([s * 11, 47, 27], DARK, [10, 4, 5], s * 22);
        }
        m.tilt(
            arm,
            LIGHT,
            [s * 29, 24, -1],
            [13, 10, 27],
            [27, -27 * s, -10 * s],
        );
        // The adult's spire puts the old arm bases below the hip blend.
        // Root the walking tentacles inside the mantle so the tips can
        // clear a full stride without pulling away from the body.
        if adult {
            m.taper(foot, DARK, [s * 9, 45, 6], [s * 15, 14, 24], 11, 8);
            m.taper(hind, DARK, [s * 9, 44, -6], [s * 21, 13, -18], 11, 8);
        }
        curve(
            m,
            foot,
            DARK,
            8,
            &[[s * 10, 24, 15], [s * 16, 9, 27], [s * 24, 10, 37]],
        );
        for i in 0..3 {
            m.ball(foot, LIGHT, [s * (19 + i * 4), 12, 31 + i * 5], [5, 4, 4]);
            m.ball(foot, DARK, [s * (20 + i * 4), 14, 33 + i * 5], [3, 2, 3]);
        }
        curve(
            m,
            hind,
            DARK,
            7,
            &[[s * 13, 26, -11], [s * 22, 9, -19], [s * 35, 7, -20]],
        );
        if adult {
            m.taper(HEAD, DARK, [s * 18, 43, 3], [s * 42, 70, 0], 12, 2);
            m.leaf(arm, DARK, [s * 22, 33, -3], [s * 53, 16, -45], 20, 9);
        }
    }
}

fn leech(m: &mut Model, adult: bool) {
    let rings = if adult { 6 } else { 3 };
    // A second, smaller sucker forms the trailing anchor.
    let [ring, body, inside] = [LIGHT, DARK, INK].map(|i| m.pigment(i));
    let section = [
        (0., 9., body),
        (15., 10., body),
        (21., 21., ring),
        (18., 29., ring),
        (14., 32., ring),
        (11., 30., body),
        (9., 26., inside),
        (0., 24., inside),
    ];
    m.surface(BODY, "rear sucker", [32, 7], |row, theta| {
        let (r, d, c) = section[row as usize];
        let (y, x) = theta.sin_cos();
        let radius = r * (0.94 + 0.06 * (theta * 8.).cos());
        (Vec3::new(x * radius, 25. + y * radius, -10. - d), c)
    });
    for i in 0..rings {
        let center = [0, 26 + i * 8, -14 + i * 8];
        m.tilt(
            BODY,
            if i % 2 == 0 { DARK } else { LIGHT },
            center,
            [25, 24, 13],
            [-42, 0, 0],
        );
    }
    let y = 23 + rings * 8;
    let z = -9 + rings * 8;
    m.ball(HEAD, DARK, [0, y, z], [27, 25, 25]);
    eyes(m, [y + 8, z + 14], 20, 8);
    // A corrugated feeding funnel turns inward behind a rounded lip.
    let [mouth, rim, ink] = [DARK, LIGHT, INK].map(|i| m.pigment(i));
    let cup = [
        (0., 9., mouth),
        (17., 12., mouth),
        (21., 18., rim),
        (22., 25., rim),
        (20., 30., rim),
        (17., 32., rim),
        (15., 31., mouth),
        (13., 29., ink),
        (10., 27., ink),
        (0., 26., ink),
    ];
    let jaw = m.jaw([0, y - 3, z + 12]);
    m.surface(jaw, "sucker", [48, 9], |row, theta| {
        let (radius, depth, paint) = cup[row as usize];
        let (down, x) = theta.sin_cos();
        let pleat = (theta * 8.).cos();
        let petal = if adult { 0.11 } else { 0.038 };
        let r = radius * (1. + petal * pleat);
        let fringe = if adult && (2..=6).contains(&row) {
            3.5 * pleat
        } else {
            0.
        };
        (
            Vec3::new(x * r, (y - 3) as f32 - down * r, z as f32 + depth + fringe),
            paint * (0.9 + 0.1 * pleat),
        )
    });
    for (dx, dy) in [
        (0, 15),
        (0, -15),
        (15, 0),
        (-15, 0),
        (10, 10),
        (-10, 10),
        (10, -10),
        (-10, -10),
    ] {
        m.taper(
            jaw,
            if adult { LIGHT } else { DARK },
            [dx, y - 3 + dy, z + 27],
            [dx / 3, y - 3 + dy / 3, z + 33],
            3,
            1,
        );
    }
    for (s, arm, foot, hind) in SIDES {
        m.hinge(arm, [s * 17, 37, -4]);
        if adult {
            m.brow([s * 19, y + 16, z + 14], LIGHT, [10, 4, 5], s * 24);
        }
        m.taper(
            arm,
            DARK,
            [s * 14, 37, -4],
            [s * 39, if adult { 23 } else { 48 }, 15],
            10,
            7,
        );
        let hand = if adult { 23 } else { 48 };
        m.ball(arm, LIGHT, [s * 39, hand, 15], [12, 12, 9]);
        m.ball(arm, INK, [s * 39, hand, 21], [8, 8, 4]);
        m.taper(foot, DARK, [s * 9, 26, -7], [s * 19, 6, 9], 11, 7);
        m.ball(foot, LIGHT, [s * 21, 5, 11], [16, 5, 15]);
        if adult {
            m.taper(hind, DARK, [s * 13, 26, -13], [s * 29, 4, -29], 12, 8);
            m.ball(hind, LIGHT, [s * 30, 5, -26], [17, 5, 13]);
        }
    }
}

fn whirligig(m: &mut Model) {
    m.ball(BODY, DARK, [0, 46, -8], [41, 30, 50]);
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    for s in [-1, 1] {
        mantle(m, BODY, [s * 17, 55, -13], [24, 23, 46], |p| {
            let stripe = (p.x * s as f32 - 0.44 - 0.25 * p.z).abs();
            let glint = ((0.13 - stripe) * 4.).clamp(0., 1.) * p.y.max(0.);
            let border = ((0.36 - p.y - 0.28 * p.z) * 6.).clamp(0., 1.);
            light.lerp(white, glint).lerp(dark, border)
        });
    }
    m.ball(BODY, DARK, [0, 50, -10], [4, 27, 48]);
    for s in [-1, 1] {
        m.leaf(BODY, LIGHT, [s * 12, 69, 6], [s * 14, 52, -66], 13, 7);
        m.leaf(BODY, DARK, [s * 7, 68, 2], [s * 10, 54, -62], 6, 6);
    }
    for y in [32, 57] {
        m.ball(HEAD, DARK, [0, y, 33], [32, 17, 20]);
        eyes(m, [y, 47], 14, 9);
    }
    m.block(HEAD, LIGHT, [0, 45, 39], [34, 3, 17]);
    let jaw = m.jaw([0, 26, 38]);
    m.ball(jaw, DARK, [0, 23, 43], [16, 7, 11]);
    for (s, arm, foot, hind) in SIDES {
        let crest = if s < 0 { CREST } else { RIGHT_CREST };
        m.taper(jaw, LIGHT, [s * 13, 26, 41], [s * 6, 21, 57], 5, 2);
        m.hinge(crest, [s * 10, 64, 29]);
        m.hinge(arm, [s * 29, 44, 5]);
        m.taper(crest, LIGHT, [s * 10, 64, 29], [s * 25, 88, 16], 4, 2);
        m.ball(crest, LIGHT, [s * 25, 86, 17], [5; 3]);
        m.leaf(arm, LIGHT, [s * 26, 45, 7], [s * 66, 21, -16], 12, 8);
        m.leaf(arm, DARK, [s * 34, 42, 5], [s * 70, 20, -25], 6, 6);
        m.tilt(foot, LIGHT, [s * 25, 18, 26], [10, 6, 23], [36, 29 * s, 0]);
        m.tilt(
            hind,
            LIGHT,
            [s * 33, 21, -21],
            [11, 7, 23],
            [-27, -32 * s, 0],
        );
    }
}
