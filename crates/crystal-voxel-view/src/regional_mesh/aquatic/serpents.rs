//! Coils, scales and decoy tails of the prairie and river bluffs.

use std::f32::consts::{PI, TAU};

use bevy::prelude::{Quat, Vec3};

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

#[path = "skink_sculpt.rs"]
mod skink_sculpt;

fn skink(m: &mut Model, adult: bool) {
    m.tail_pivots([0, 32, -31], [57, 71, -30]);
    skink_sculpt::append(m, if adult { "revertail" } else { "rekink" });
    let jaw = mouth(m, LIGHT, [26, 82], 19, 24, 3);
    if adult {
        m.pair(jaw, WHITE, [13, 27, 72], [2, 4, 3]);
    }
    m.pair(HEAD, INK, [6, 34, 75], [2; 3]);
    let (lid, _) = m.eye_joints(HEAD, 40, 5);
    m.pair(lid, WHITE, [16, 40, 57], [6, 5, 4]);
    m.eyes(HEAD, [0, 40, 61], 16, 5);
    if adult {
        for s in [-1, 1] {
            m.brow([s * 16, 47, 56], LIGHT, [8, 2, 4], s * 18);
            m.eye(RIGHT_TIP, [55 + s * 11, 88, -10], 5);
        }
    }
}

fn runner(m: &mut Model, stage: i32) {
    let species = ["", "riffbit", "dynarill", "cascavolt"][stage as usize];
    let y = [0,47,76,96][stage as usize];
    m.brush([0,33,-19]);
    super::riff_authored::append(m, species);
    // The same live eye and jaw controllers as the original native dragon.
    mouth(m, if stage==3 {LIGHT} else {WHITE}, [y-8,57], 20, 19, 5-stage*2);
    m.pair(HEAD, INK, [6,y+1,52], [2,2,3]);
    let first_eye = m.mesh.positions.len();
    eyes(m,[y+2,39],15,7);
    if stage == 3 {
        // Narrow, side-readable adult river-dragon eyes, anchored to the
        // exact existing blink height and original head parent.
        for (p, n) in m.mesh.positions[first_eye..]
            .iter_mut()
            .zip(&mut m.mesh.normals[first_eye..])
        {
            let side = p[0].signum();
            let center = Vec3::new(side * 15., (y+2) as f32, 44.);
            let rotation = Quat::from_rotation_y(side * 0.72);
            let seat = Vec3::new(side*1.3, 0., 1.0);
            let mut local = Vec3::from_array(*p) - center;
            local.y *= 0.90;
            let mut normal = Vec3::from_array(*n);
            normal.y /= 0.90;
            *p = (center + seat + rotation * local).to_array();
            *n = (rotation * normal.normalize()).to_array();
        }
    }
    for (s,arm,crest) in [(-1,LEFT,CREST),(1,RIGHT,RIGHT_CREST)] {
        m.brow([s*14,y+12,42],LIGHT,[12,4,6],s*(10+stage*6));
        m.hinge(arm,[s*13,38+stage*4,11]);
        if stage>1 {m.hinge(crest,[s*6,y+11,24]);}
    }
}
