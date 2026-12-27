//! Coils, scales and decoy tails of the prairie and river bluffs.

use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_HIND, LIGHT, Model, RIGHT, RIGHT_CREST,
    RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, WHITE,
};
use super::{eyes, mantle, mouth, sweep};
mod prairie_rattlers;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "hushiss" | "castanake" => prairie_rattlers::sculpt(m, name),
        "knotlet" => twine(m, 1),
        "lasserp" => twine(m, 2),
        "knotitan" => twine(m, 3),
        "rekink" => skink(m, false),
        "revertail" => skink(m, true),
        "riffbit" => runner(m, 1),
        "dynarill" => runner(m, 2),
        "cascavolt" => runner(m, 3),
        _ => return false,
    }
    true
}

fn twine(m: &mut Model, stage: i32) {
    let y = if stage == 1 { 51 } else { 83 };
    let [rope, shade] = [LIGHT, DARK].map(|i| m.pigment(i));
    let name = ["knotlet", "lasserp", "knotitan"][(stage - 1) as usize];
    m.tail_pivots([10, 32, -3], [58, 50, -37]);
    for (s, arm, crest) in [(-1, LEFT, CREST), (1, RIGHT, RIGHT_CREST)] {
        m.hinge(crest, [s * 12, y + 10, 18]);
        if stage >= 2 {
            m.hinge(arm, [s * 10, 48, 1]);
        }
    }
    // Genuine closed over-under trefoil, open lasso bight and physical
    // helical three-strand braid. Maintain the original dynamic native
    // mouth/tassels, eyes, crest owners, tail hinges and grounding.
    super::super::starter_sculpts::append(m, name);
    let knot = mouth(m, LIGHT, [y - 11, 52], 12 + stage, 18, 5 - stage * 2);
    if stage > 1 {
        // A twisted chin tassel is short on Lasserp and splits on Knotitan.
        for s in [-1, 1] {
            sweep(
                m,
                knot,
                Vec3::Z,
                18,
                |t| {
                    let fork = (stage - 2) as f32 * 6. * t * t;
                    Vec3::new(
                        s as f32 * (2. + fork + 1.4 * (t * TAU).sin()),
                        (y - 13) as f32 - 5. * stage as f32 * t,
                        43. + 6. * t,
                    )
                },
                |t, z| {
                    (
                        3.5 - 2. * t,
                        rope.lerp(shade, ((t * TAU + z).cos() * 0.8).max(0.)),
                    )
                },
            );
        }
    }
    m.pair(HEAD, DARK, [6, y - 4, 48], [2; 3]);
    eyes(m, [y + 4, 33], 13, 7);
    if stage >= 2 {
        for s in [-1, 1] {
            m.brow([s * 14, y + 10, 33], LIGHT, [11, 4, 8], s * 24);
        }
    }
}
fn skink(m: &mut Model, adult: bool) {
    m.tail_pivots([0, 32, -31], [57, 71, -30]);
    let [dark, stripe] = [DARK, LIGHT].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 31, -4], [25, 19, 51], |p| {
        let line = (p.y - 0.13 * p.z - 0.12 * (p.z * 8.).sin()).abs();
        let ridge = p.x.abs() + 0.16 * p.z * p.z;
        dark.lerp(stripe, ((0.21 - line.min(ridge)) * 8.).clamp(0., 1.))
    });
    m.ball(BODY, LIGHT, [0, 24, -1], [23, 15, 48]);
    mantle(m, HEAD, [0, 35, 42], [26, 18, 25], |p| {
        let blaze = (p.x.abs() - 0.29 + 0.25 * p.z).abs();
        dark.lerp(stripe, ((0.17 - blaze) * 9.).clamp(0., 1.))
    });
    m.ball(HEAD, LIGHT, [0, 30, 52], [23, 12, 26]);
    let jaw = mouth(m, LIGHT, [26, 82], 19, 24, 3);
    if adult {
        m.pair(jaw, WHITE, [13, 27, 72], [2, 4, 3]);
    }
    m.pair(HEAD, INK, [6, 34, 75], [2; 3]);
    eyes(m, [40, 57], 16, 7);
    for (s, front, hind) in [(-1, LEFT_FOOT, LEFT_HIND), (1, RIGHT_FOOT, RIGHT_HIND)] {
        m.leaf(BODY, LIGHT, [s * 17, 46, 36], [s * 12, 42, -45], 6, 5);
        if adult {
            m.brow([s * 16, 47, 56], LIGHT, [9, 4, 6], s * 18);
            m.taper(HEAD, DARK, [s * 14, 44, 39], [s * 15, 64, 14], 8, 1);
            m.leaf(HEAD, LIGHT, [s * 10, 44, 54], [s * 22, 57, 23], 6, 5);
        }
        for (joint, z) in [(front, 29), (hind, -32)] {
            m.taper(joint, DARK, [s * 9, 30, z], [s * 30, 19, z - 6], 11, 8);
            m.taper(joint, LIGHT, [s * 28, 22, z - 7], [s * 32, 4, z + 5], 8, 6);
            for i in -1..=1 {
                m.tilt(
                    joint,
                    LIGHT,
                    [s * 32 + i * 6, 4, z + 10],
                    [4, 4, 10],
                    [0, i * 22, 0],
                );
            }
        }
    }
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        56,
        |t| {
            Vec3::new(
                63. * (t * 2.01).sin(),
                32. + 39. * t * t,
                -31. - 32. * (t * PI).sin(),
            )
        },
        |t, z| {
            let pattern = ((0.2 - (z - 0.21).abs()) * 8.).clamp(0., 1.);
            let bands = (t * TAU * 4.).cos().max(0.) * t;
            (14. - 5. * t, dark.lerp(stripe, pattern.max(bands)))
        },
    );
    if adult {
        for s in [-1, 1] {
            m.tilt(
                RIGHT_TIP,
                DARK,
                [55 + s * 10, 83, -20],
                [11, 23, 7],
                [26, 0, -s * 35],
            );
            m.tilt(
                RIGHT_TIP,
                LIGHT,
                [55 + s * 10, 86, -13],
                [8, 13, 4],
                [26, 0, -s * 35],
            );
            m.eye(RIGHT_TIP, [55 + s * 11, 88, -10], 5);
            // Repeat the false eye on the back of each folded lobe.
            m.tilt(
                RIGHT_TIP,
                LIGHT,
                [55 + s * 11, 83, -26],
                [8, 14, 4],
                [26, 0, -s * 35],
            );
            m.tilt(
                RIGHT_TIP,
                DARK,
                [55 + s * 12, 84, -29],
                [4, 7, 3],
                [26, 0, -s * 35],
            );
        }
    } else {
        sweep(
            m,
            RIGHT_TIP,
            Vec3::Y,
            28,
            |t| {
                Vec3::new(
                    58. - 32. * t,
                    69. + 14. * (t * 2.).sin(),
                    -33. + 20. * t * t,
                )
            },
            |t, z| {
                (
                    12. - 11. * t,
                    dark.lerp(stripe, ((1. - z.abs() * 3.) + t * 0.35).clamp(0., 1.)),
                )
            },
        );
    }
}

fn runner(m: &mut Model, stage: i32) {
    let species = ["", "riffbit", "dynarill", "cascavolt"][stage as usize];
    let y = [0,47,76,96][stage as usize];
    m.brush([0,33,-19]);
    super::riff_authored::append(m, species);
    // The same live eye and jaw controllers as the original native dragon.
    mouth(m, WHITE, [y-8,57], 20, 19, 5-stage*2);
    m.pair(HEAD, INK, [6,y+1,52], [2,2,3]);
    eyes(m,[y+2,39],15,7);
    for (s,arm,crest) in [(-1,LEFT,CREST),(1,RIGHT,RIGHT_CREST)] {
        m.brow([s*14,y+12,42],LIGHT,[12,4,6],s*(10+stage*6));
        m.hinge(arm,[s*13,38+stage*4,11]);
        if stage>1 {m.hinge(crest,[s*6,y+11,24]);}
    }
}
