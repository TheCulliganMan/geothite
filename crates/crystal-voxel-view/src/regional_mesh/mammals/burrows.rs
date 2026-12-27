//! Burrowing mammals of the prairie, peatlands and river bluffs.

use bevy::prelude::Vec3;

use super::super::{BODY, CREST, DARK, HEAD, INK, LEFT, LIGHT, Model, RIGHT, RIGHT_CREST, WHITE};
use super::LEGS;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "castorock" => fossil(m, false),
        "castoroar" => fossil(m, true),
        "nibbin" => nibbin(m),
        "cacheek" => squirrel(m, false),
        "furrowbank" => squirrel(m, true),
        "flurrit" => hare(m, false),
        "hareskift" => hare(m, true),
        "tactunnel" => mole(m),
        "pendulop" => mouse(m),
        "settkit" => badger(m, 0),
        "braclaw" => badger(m, 1),
        "riftmaul" => badger(m, 2),
        _ => return false,
    }
    true
}

fn fossil(m: &mut Model, adult: bool) {
    let r = if adult { 37 } else { 29 };
    let gap = if adult { 31 } else { 21 };
    m.ball(BODY, DARK, [0, 42, 0], [r, 31, r + 13]);
    // Keep the entire stone paddle above the floor on its downstroke.
    let brush = m.brush([0, 34, -gap]);
    m.taper(brush, DARK, [0, 34, -gap], [19, 25, -gap - 33], 13, 9);
    // The paddle broadens into interlocking stone scales. A groove in
    // the upper and lower faces follows each slanted row of scales.
    let [stone, seam] = [LIGHT, DARK].map(|i| m.pigment(i));
    m.surface(brush, "paddle", [36, 40], |row, angle| {
        let t = row as f32 / 40.;
        let (up, x) = angle.sin_cos();
        let r = (std::f32::consts::PI * t).sin().max(0.).sqrt();
        let count = if adult { 5. } else { 3. };
        let scale = (std::f32::consts::PI * (count * t + 0.72 * x.abs()))
            .sin()
            .abs();
        let ridge = ((scale - 0.23) * 3.).clamp(0., 1.);
        let w = r * (13. + 15. * t);
        let p = Vec3::new(
            12. + 25. * t + x * w,
            23. + 10. * t * t + up * r * (7. + 3. * ridge),
            -gap as f32 - 12. - 51. * t + x * w * 0.43,
        );
        (
            p,
            seam.lerp(stone, ridge * ((1. - x.abs()) * 8.).clamp(0., 1.)),
        )
    });
    for (s, front, hind) in LEGS {
        for (joint, z) in [(front, gap), (hind, -gap)] {
            let x = s * (r - 5);
            super::leg(m, joint, DARK, [x, 43, z], [x + s * 4, 10, z], [14, 10]);
            super::paw(m, joint, DARK, LIGHT, [x + s * 4, z + 5], 13);
        }
        super::plume(
            m,
            BODY,
            [LIGHT, DARK],
            [
                [s * 4, 63, -17],
                [s * 10, 81, -gap - 10],
                [s * (r - 6), 53, -gap - 25],
                [s * (r - 10), 32, -gap - 13],
            ],
            [14, 10],
            Vec3::X,
        );
        for i in 0..3 {
            let z = 22 - i * 19;
            // Overlapping stone plates run from spine to flank. The old
            // fossil has a narrow pale fracture along each exposed edge.
            super::plume(
                m,
                BODY,
                [LIGHT, if adult { WHITE } else { LIGHT }],
                [
                    [s * 2, 65, z + 3],
                    [s * (r - 7), 90, z - 4],
                    [s * (r + 16), 53, z - 8],
                    [s * r, 24, z - 18],
                ],
                [13, 11],
                Vec3::Z,
            );
        }
    }
    for z in [-21, 0, 21] {
        m.taper(
            BODY,
            LIGHT,
            [0, 62, z],
            [0, if adult { 91 } else { 75 }, z - 10],
            11,
            if adult { 4 } else { 8 },
        );
    }
    super::head(
        m,
        super::Skull::Burrower,
        LIGHT,
        [0, 56, gap + 13],
        [24, 21, 24],
    );
    m.pair(HEAD, LIGHT, [17, 72, gap + 6], [7, 8, 7]);
    m.pair(HEAD, DARK, [17, 73, gap + 11], [4, 5, 4]);
    m.ball(HEAD, DARK, [0, 49, gap + 33], [18, 10, 13]);
    super::glare(m, [12, 59, gap + 33], 5, LIGHT);
    super::nose(m, [53, gap + 44], 7);
    super::chin(m, DARK, [44, gap + 44], 12);
    for s in [-1, 1] {
        let tip = if adult { 10 } else { 15 };
        super::plume(
            m,
            HEAD,
            [WHITE, WHITE],
            [
                [s * 7, 51, gap + 38],
                [s * 7, 33, gap + 55],
                [s * 10, tip, gap + 51],
                [s * 13, tip, gap + 41],
            ],
            [6, 7],
            Vec3::X,
        );
        m.tilt(
            HEAD,
            DARK,
            [s * 12, 64, gap + 30],
            [9, 3, 6],
            [0, s * 32, s * 22],
        );
    }
}

fn nibbin(m: &mut Model) {
    // Original editable continuous seed-cheek torso, ears, curled striped
    // brush and independent grasping forearms replace the old stacked ovals.
    m.brush([0, 23, -14]);
    m.hinge(LEFT, [-12, 45, 12]);
    m.hinge(RIGHT, [12, 45, 12]);
    super::super::starter_sculpts::append(m, "nibbin");
    // The live native eye, jaw, teeth and whisker functions retain their
    // original source coordinates and motion clip ownership.
    m.eyes(HEAD, [0, 68, 32], 11, 6);
    m.pair(HEAD, WHITE, [2, 54, 34], [2, 5, 2]);
    super::nose(m, [60, 35], 5);
    super::chin(m, WHITE, [53, 34], 9);
    super::whiskers(m, DARK, [16, 57, 29], 18);
    for s in [-1, 1] {
        m.brow([s * 10, 77, 28], DARK, [5, 2, 2], s * 16);
    }
}

fn squirrel(m: &mut Model, adult: bool) {
    let gap = if adult { 30 } else { 20 };
    let species = if adult { "furrowbank" } else { "cacheek" };
    // Cacheek's continuous cache shell has the original pair of ochre
    // disks. Furrowbank substitutes three broad curved armor bands, grounded
    // digging claws and a mature curled brush. All geometry uses the same
    // native body/head/limb/brush joints as the earlier regional rig.
    m.brush([0, 35, -gap - 2]);
    super::super::starter_sculpts::append(m, species);
    super::glare(m, [13, 55, gap + 30], 7, DARK);
    super::nose(m, [47, gap + 36], 5);
    super::chin(m, WHITE, [39, gap + 36], 11);
    super::whiskers(m, DARK, [13, 45, gap + 32], 27);
    m.pair(HEAD, WHITE, [3, 39, gap + 35], [3, 6, 2]);
}

fn hare(m: &mut Model, adult: bool) {
    let length = if adult { 38 } else { 27 };
    let end = if adult { -33 } else { 3 };
    m.ball(BODY, LIGHT, [0, 34, 0], [24, 21, length + 4]);
    m.ball(BODY, WHITE, [0, 31, 5], [23, 20, length]);
    let brush = m.brush([0, 41, 7 - length]);
    m.ball(brush, WHITE, [0, 44, -length - 3], [13, 12, 13]);
    for (s, front, hind) in LEGS {
        m.ball(hind, LIGHT, [s * 18, 25, -length + 10], [15, 20, 17]);
        m.tilt(
            hind,
            WHITE,
            [s * 22, 8, -length + 15],
            [17, 8, 25],
            [0, -s * 14, 0],
        );
        m.taper(
            front,
            WHITE,
            [s * 12, 32, length - 6],
            [s * 15, 7, length + 6],
            8,
            6,
        );
        m.ball(front, WHITE, [s * 16, 5, length + 11], [10, 5, 14]);
        m.leaf(
            hind,
            DARK,
            [s * 22, 29, 9 - length],
            [s * 30, 14, 5 - length],
            4,
            4,
        );
        if adult {
            m.leaf(BODY, WHITE, [s * 10, 46, 22], [s * 26, 57, -26], 11, 8);
            m.leaf(
                hind,
                WHITE,
                [s * 20, 9, -length + 16],
                [s * 42, 11, -length - 13],
                10,
                7,
            );
            m.leaf(brush, WHITE, [s * 5, 43, -30], [s * 16, 67, -63], 12, 9);
        }
    }
    super::head(
        m,
        super::Skull::Burrower,
        WHITE,
        [0, 43, length + 4],
        [21, 18, 18],
    );
    m.ball(HEAD, WHITE, [0, 37, length + 17], [14, 10, 11]);
    m.pair(HEAD, LIGHT, [15, 38, length + 13], [7, 5, 6]);
    m.eyes(HEAD, [0, 45, length + 20], 10, 5);
    super::nose(m, [39, length + 27], 4);
    super::chin(m, WHITE, [33, length + 27], 8);
    m.pair(HEAD, WHITE, [2, 32, length + 28], [2, 3, 2]);
    super::whiskers(m, LIGHT, [10, 37, length + 24], 17);
    for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
        m.hinge(joint, [s * 9, 49, length + 4]);
        // Taper the ear around a recessed coloured center. Both the rim
        // and tip belong to the same hinge, including the wind-swept form.
        let [snow, lining, tip] = [WHITE, LIGHT, DARK].map(|i| m.pigment(i));
        m.surface(joint, "ear", [32, 26], |i, angle| {
            let t = i as f32 / 26.;
            let (front, x) = angle.sin_cos();
            let arch = (std::f32::consts::PI * t).sin().max(0.);
            let span = arch.powf(0.64) * (0.74 + 0.58 * t);
            let a = s as f32;
            let p = Vec3::new(
                a * (9. + 18. * t + 3. * arch) + 12. * span * x,
                49. + 52. * t + arch * (8. - 4. * a * x),
                (length + 4) as f32
                    + t * (end - length - 4) as f32
                    + span * (front * 6. + 4. * x * x),
            );
            let inset = ((front - 0.66) * 5.).clamp(0., 1.);
            let cap = ((t - 0.78) * 14. + x * 0.6).clamp(0., 1.);
            (p, snow.lerp(lining, inset).lerp(tip, cap))
        });
        m.leaf(
            HEAD,
            LIGHT,
            [s * 7, 54, length + 6],
            [s * 12, 45, length - 14],
            6,
            4,
        );
    }
}

fn mole(m: &mut Model) {
    let [fur, mark] = [DARK, LIGHT].map(|i| m.pigment(i));
    super::coat(m, BODY, [0, 50, -6], [41, 39, 47], |p| {
        let stripe = (p.x.abs() - 0.46 - 0.18 * (p.z * 4.).sin()).abs();
        let fork = (p.x.abs() - 0.69 + 0.64 * p.y).abs();
        let stripe = if p.z < -0.48 {
            stripe.min(fork)
        } else {
            stripe
        };
        fur.lerp(
            mark,
            ((0.19 - stripe) * 11.).clamp(0., 1.) * (p.y * 4. + 0.74).clamp(0., 1.),
        )
    });
    let brush = m.brush([0, 47, -40]);
    super::plume(
        m,
        brush,
        [DARK, DARK],
        [[0, 46, -34], [0, 41, -58], [19, 48, -73], [23, 58, -78]],
        [9, 8],
        Vec3::X,
    );
    super::head(m, super::Skull::Burrower, DARK, [0, 44, 30], [32, 26, 29]);
    m.ball(HEAD, INK, [0, 34, 48], [24, 16, 21]);
    super::glare(m, [16, 49, 53], 8, DARK);
    for (s, front, hind) in LEGS {
        super::leg(
            m,
            hind,
            DARK,
            [s * 21, 41, -20],
            [s * 28, 12, -28],
            [16, 10],
        );
        m.ball(hind, INK, [s * 28, 12, -25], [14, 12, 17]);
        super::leg(m, front, DARK, [s * 25, 50, 5], [s * 48, 22, 32], [16, 17]);
        m.ball(front, DARK, [s * 46, 22, 32], [20, 15, 21]);
        for d in -1..=1 {
            m.leaf(
                front,
                LIGHT,
                [s * 42 + d * 8, 36, 29],
                [s * 49 + d * 9, 28, 47],
                4,
                4,
            );
        }
        m.leaf(HEAD, LIGHT, [s * 7, 54, 51], [s * 13, 65, 24], 5, 5);
        for i in [-1, 0, 1] {
            m.taper(
                front,
                WHITE,
                [s * 45 + i * 11, 24, 43],
                [s * 42 + i * 15, 1, 68 - i * i * 5],
                8,
                2,
            );
        }
    }
    m.ball(HEAD, LIGHT, [0, 32, 67], [10, 8, 6]);
    for (x, y) in [
        (15, 0),
        (11, 10),
        (5, 14),
        (-5, 14),
        (-11, 10),
        (-15, 0),
        (-11, -10),
        (-5, -12),
        (5, -12),
        (11, -10),
    ] {
        m.taper(HEAD, LIGHT, [0, 32, 66], [x, 32 + y, 69], 4, 2);
        m.ball(HEAD, LIGHT, [x, 32 + y, 69], [3; 3]);
    }
    super::chin(m, INK, [25, 68], 11);
    m.pair(HEAD, INK, [4, 32, 73], [2; 3]);
}

fn mouse(m: &mut Model) {
    m.tail_pivots([0, 30, -29], [36, 80, 41]);
    m.ball(BODY, DARK, [0, 34, -7], [24, 22, 35]);
    m.ball(BODY, LIGHT, [0, 26, 1], [20, 17, 31]);
    for z in [-22, -6] {
        m.tilt(BODY, LIGHT, [0, 40, z], [24, 13, 5], [-24, 0, 0]);
    }
    super::head(m, super::Skull::Burrower, DARK, [0, 40, 24], [22, 19, 23]);
    m.ball(HEAD, LIGHT, [0, 32, 38], [18, 12, 19]);
    m.pair(HEAD, DARK, [18, 57, 16], [11, 12, 7]);
    m.pair(HEAD, LIGHT, [18, 58, 20], [7, 8, 5]);
    super::glare(m, [11, 41, 43], 6, DARK);
    super::nose(m, [35, 56], 5);
    super::chin(m, LIGHT, [27, 56], 10);
    super::whiskers(m, LIGHT, [12, 32, 51], 18);
    for (s, foot, _) in LEGS {
        m.ball(foot, DARK, [s * 17, 22, -17], [15, 19, 19]);
        m.tilt(foot, LIGHT, [s * 22, 7, 3], [10, 7, 28], [0, s * 14, 0]);
        m.taper(BODY, LIGHT, [s * 10, 25, 17], [s * 10, 9, 31], 6, 4);
    }
    // The stone and the full return curve swing on a single tail joint.
    let gold = m.pigment(LIGHT);
    m.surface(RIGHT, "loop", [12, 48], |i, a| {
        let t = i as f32 / 48.;
        let (rise, reach) = (t * 4.39 - 1.17).sin_cos();
        let (across, side) = a.sin_cos();
        let r = 2.35 * (48. * t).min(48. - 48. * t).min(1.);
        let p = Vec3::new(
            36. * (1. - (1. - t).powi(3)) - r * side,
            62. + (36. + r * across) * rise,
            -9. - (51. + r * across) * reach,
        );
        (p, gold)
    });
    m.tilt(RIGHT, DARK, [38, 65, 43], [7, 11, 7], [0, 0, 16]);
    m.ball(RIGHT, WHITE, [36, 69, 49], [2; 3]);
    m.pair(HEAD, LIGHT, [13, 47, 41], [6, 2, 3]);
}

fn badger(m: &mut Model, stage: i32) {
    let gap = 22 + stage * 6;
    let width = 30 + stage * 4;
    let depth = gap + 17;
    m.ball(BODY, DARK, [0, 39, 0], [width, 30, depth]);
    let [hide, ridge, blaze] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    super::coat(m, BODY, [0, 47, -4], [width + 1, 27, depth - 2], |p| {
        let edge = (p.x.abs() - 0.48 - 0.16 * (p.z * 5.).cos()).abs();
        let bars = ((0.21 - edge) * 10.).clamp(0., 1.) * (p.y * 3.).clamp(0., 1.);
        let line = ((0.14 - p.x.abs()) * 14.).clamp(0., 1.) * (p.y * 2.).clamp(0., 1.);
        hide.lerp(ridge, bars).lerp(blaze, line)
    });
    let brush = m.brush([0, 33, -gap]);
    // The facial stripes continue over the shoulder blades and meet
    // above a short brush. Each evolution gains a heavier guard ridge.
    let reach = depth + 20 + stage * 4;
    super::plume(
        m,
        brush,
        [LIGHT, DARK],
        [
            [0, 36, -gap],
            [1, 35, -depth - 8],
            [8, 27, -reach],
            [11, 22, -reach],
        ],
        [12 + stage, 11],
        Vec3::X,
    );
    for s in [-1, 1] {
        super::plume(
            m,
            BODY,
            [DARK, LIGHT],
            [
                [s * 12, 63, 9],
                [s * (width - 7), 86, -12],
                [s * width, 57, -depth + 4],
                [s * 16, 39, -depth - 6],
            ],
            [7 + stage, 7 + stage],
            Vec3::X,
        );
        for i in 0..=stage {
            let offset = i * 10;
            super::plume(
                m,
                BODY,
                [LIGHT, DARK],
                [
                    [s * 3, 65, -6 - offset],
                    [s * 12, 83 - offset / 2, -12 - offset],
                    [s * (width + 6), 61 - offset / 2, -19 - offset],
                    [s * (width - 5), 36, -27 - offset],
                ],
                [8, 7],
                Vec3::Z,
            );
        }
    }
    for row in 0..stage {
        let z = 17 - row * 17;
        m.tilt(BODY, DARK, [0, 52, z], [width + 4, 25, 10], [22, 0, 0]);
        m.tilt(BODY, LIGHT, [0, 56, z - 3], [width + 4, 25, 10], [22, 0, 0]);
    }
    for (s, front, hind) in LEGS {
        super::leg(
            m,
            hind,
            DARK,
            [s * 23, 42, -gap],
            [s * 29, 9, -gap - 6],
            [14, 10],
        );
        m.ball(hind, DARK, [s * 29, 7, -gap], [14, 7, 17]);
        super::leg(
            m,
            front,
            LIGHT,
            [s * (width - 7), 51, gap - 6],
            [s * (width + 7), 15, gap + 13],
            [16, 14 + stage * 3],
        );
        m.ball(
            front,
            DARK,
            [s * (width + 7), 14, gap + 14],
            [17 + stage * 3, 13, 18],
        );
        for i in [-1, 0, 1] {
            m.taper(
                front,
                WHITE,
                [s * (width + 7) + i * 9, 16, gap + 24],
                [s * (width + 7) + i * 11, 2, gap + 38 + stage * 4],
                7,
                3,
            );
        }
        for i in 0..stage {
            m.tilt(
                front,
                LIGHT,
                [s * (width + 4), 29 + i * 11, gap + 6 - i * 7],
                [19, 8, 19],
                [22, 0, s * 16],
            );
        }
    }
    super::head(
        m,
        super::Skull::Burrower,
        LIGHT,
        [0, 48, gap + 11],
        [27, 23, 26],
    );
    m.pair(HEAD, LIGHT, [20, 64, gap + 6], [7, 8, 7]);
    for s in [-1, 1] {
        super::plume(
            m,
            HEAD,
            [DARK, LIGHT],
            [
                [s * 12, 60, gap + 29],
                [s * 16, 70, gap + 14],
                [s * 12, 71, gap],
                [s * 15, 64, gap - 15],
            ],
            [7, 6],
            Vec3::X,
        );
        for i in 0..=stage {
            m.leaf(
                HEAD,
                if i == 0 { WHITE } else { DARK },
                [s * 14, 44 + i * 6, gap + 30],
                [s * (31 + stage * 3), 35 + i * 9, gap + 9],
                6,
                6,
            );
        }
    }
    m.pair(HEAD, DARK, [20, 64, gap + 11], [4, 5, 4]);
    m.ball(HEAD, WHITE, [0, 37, gap + 30], [20, 12, 19]);
    m.tilt(HEAD, WHITE, [0, 56, gap + 25], [9, 9, 24], [44, 0, 0]);
    for s in [-1, 1] {
        m.tilt(
            HEAD,
            DARK,
            [s * 13, 49, gap + 31],
            [11, 7, 15],
            [-32, s * 10, s * 24],
        );
        m.eye(HEAD, [s * 12, 49, gap + 42], 5);
    }
    super::nose(m, [39, gap + 48], 7);
    super::chin(m, WHITE, [30, gap + 47], 13);
    super::whiskers(m, DARK, [15, 37, gap + 41], 17);
}
