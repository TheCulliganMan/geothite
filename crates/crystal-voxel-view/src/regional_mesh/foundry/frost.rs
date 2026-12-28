//! Lake-ice skaters and prairie snow fences.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{BODY, CREST, DARK, HEAD, INK, LIGHT, Model, SIDES, WHITE, visor};

pub(super) fn hockey(m: &mut Model, name: &str) {
    super::super::starter_sculpts::append(m, name);
    if name == "pucklet" {
        visor(m, 30, 41, 11);
        for (s, arm, tip, _, _) in SIDES {
            m.hinge(arm, [s * 34, 30, 0]);
            m.hinge(tip, [s * 49, 25, 1]);
        }
        return;
    }
    let goalie = name == "goalossus";
    visor(m, 83, if goalie { 39 } else { 36 }, 10);
    m.hinge(CREST, [0, 96, 7]);
    for (s, arm, tip, _, _) in SIDES {
        let x = if goalie { 43 } else { 29 };
        m.hinge(arm, [s * (x - 10), 62, 3]);
        m.hinge(tip, [s * (x + 8), 49, 9]);
        if goalie {
            m.brow([s * 10, 92, 37], WHITE, [13, 3, 4], s * 9);
        }
    }
}

pub(super) fn fence(m: &mut Model, name: &str) {
    let rails = match name { "driftpeg" => 1, "fencicle" => 2, _ => 3 };
    let neck = 36 + 3 * rails;
    m.eye_joints(HEAD, neck + 2, 6);
    m.jaw([0, neck - 9, 40]);
    for (s, arm, _, _, foot) in SIDES {
        // The entire original ice fence family is quadrupedal.
        // Each real front/hind foot follows its grown post and its
        // existing native gait, while the shelter rails stay BODY.
        let (x,front,hind_z)=match rails {1=>(20,17,-23),2=>(23,19,-48),_=>(26,21,-59)};
        m.hinge(arm,[s*x,25,front]);
        m.hinge(foot,[s*x,21,front]);
        let hind=if s<0 {crate::regional_species::LEFT_HIND} else {crate::regional_species::RIGHT_HIND};
        m.hinge(hind,[s*x,21,hind_z]);
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 11, neck + 10, 43]);
    }
    super::super::starter_sculpts::append(m, name);
}

fn frost_head(m: &mut Model, y: i32, rails: i32) {
    let [ice, shade, snow] = [LIGHT, DARK, WHITE].map(|i| m.pigment(i));
    let width = (17 + 2 * rails) as f32;
    // A sloping white brow runs into the cap. The eyes and nose sit low
    // on the front of the peg, clear of the snow packed onto the rails.
    m.surface(HEAD, "frost cap", [24, 24], |row, theta| {
        let t = row as f32 / 24.;
        let r = (PI * t).sin().max(0.).powf(0.61);
        let (down, side) = theta.sin_cos();
        let p = Vec3::new(
            width * side * r,
            y as f32 + 9. - 13. * t - 17. * down * r,
            9. + 41. * t,
        );
        let cap = ((0.08 - down) * 5.).clamp(0., 1.);
        let jaw = ((down - 0.38) * 2.1).clamp(0., 1.);
        (p, ice.lerp(snow, cap).lerp(shade, jaw))
    });
    for s in [-1, 1] {
        m.tilt(HEAD, WHITE, [s * 8, y + 15, 27], [12, 8, 20], [16, 0, 0]);
        if rails == 1 {
            m.tilt(
                HEAD,
                LIGHT,
                [s * 16, y + 14, 23],
                [9, 12, 8],
                [18, 0, -s * 24],
            );
            m.tilt(
                HEAD,
                DARK,
                [s * 19, y + 15, 29],
                [5, 7, 4],
                [18, 0, -s * 24],
            );
        } else {
            m.taper(
                HEAD,
                LIGHT,
                [s * 13, y + 9, 24],
                [s * (14 + 5 * rails), y + 19 + 3 * rails, 11],
                9,
                1,
            );
        }
        if rails == 3 {
            m.leaf(
                HEAD,
                LIGHT,
                [s * 10, y + 1, 24],
                [s * 32, y - 16, 24],
                11,
                7,
            );
            m.taper(HEAD, WHITE, [s * 14, y, 38], [s * 21, y - 21, 42], 6, 1);
        }
        m.taper(HEAD, WHITE, [s * 14, y + 6, 35], [s * 16, y - 11, 34], 5, 1);
        m.brow(
            [s * 11, y + 10, 43],
            if rails == 3 { LIGHT } else { WHITE },
            [10, 4, 5],
            s * (11 * rails - 8),
        );
    }
    let (lid, _) = m.eye_joints(HEAD, y + 2, 6);
    m.pair(lid, DARK, [11, y + 2, 43], [8, 8, 6]);
    m.eyes(HEAD, [0, y + 2, 47], 11, 6);
    m.tilt(HEAD, WHITE, [0, y - 5, 46], [12, 8, 11], [10, 0, 0]);
    m.block(HEAD, DARK, [0, y - 3, 55], [5, 3, 4]);
    m.pair(HEAD, WHITE, [2, y - 2, 58], [1, 1, 1]);
    let jaw = m.jaw([0, y - 9, 40]);
    m.ball(jaw, INK, [0, y - 10, 48], [9, 2, 7]);
    m.ball(jaw, LIGHT, [0, y - 12, 44], [11, 4, 10]);
}
