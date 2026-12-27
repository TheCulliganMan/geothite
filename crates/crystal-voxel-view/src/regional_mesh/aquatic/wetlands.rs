//! Wetland residents with webbed feet, throat sacs and layered shells.

mod pothollow;
use bevy::prelude::Vec3;

use super::super::{BODY, DARK, HEAD, INK, LIGHT, Model, RIGHT, RIGHT_TIP, WHITE};
use super::{SIDES, eyes, mantle, mouth, sweep};

mod snapper;
pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "chorip" => chorus(m, false),
        "choirbog" => chorus(m, true),
        "pothollow" => pothollow::sculpt(m),
        "hissip" => spout(m, false),
        "crosspout" => spout(m, true),
        "contrakett" => softshell(m),
        "mudnip" => snapper::sculpt(m, false),
        "bankmaw" => snapper::sculpt(m, true),
        _ => return false,
    }
    true
}

fn chorus(m: &mut Model, adult: bool) {
    // Closed authored skin retains the raised orbital crests, large
    // resonator(s), folded haunches, webbed limbs and existing native joints.
    // Facial expressions are still the dynamic native lid, pupil and jaw.
    for (s, arm, _, _) in SIDES {
        m.hinge(arm, [s * 27, 45, 4]);
    }
    super::super::starter_sculpts::append(m, if adult { "choirbog" } else { "chorip" });
    eyes(m, [75, 30], 21, 10);
    m.pair(HEAD, INK, [5, 63, 38], [2; 3]);
    mouth(m, LIGHT, [56, 46], if adult { 30 } else { 25 }, 24, 7);
    if adult {
        for s in [-1, 1] {
            m.brow([s * 21, 84, 29], DARK, [12, 4, 6], s * 9);
        }
    }
}

// Original Blender softshell juveniles retain native expression and opposed limb pivots.
fn spout(m: &mut Model, adult: bool) {
    super::super::starter_sculpts::append(m, if adult { "crosspout" } else { "hissip" });
    let height = if adult { 70 } else { 57 };
    eyes(m, [height + 7, 34], 16, 7);
    for (s, arm, _, _) in SIDES {
        m.brow(
            [s * 16, height + 14, 35],
            DARK,
            [11, 3, 5],
            s * if adult { 23 } else { 13 },
        );
        m.hinge(arm, [s * 23, 42, 11]);
    }
    mouth(m, LIGHT, [height - 12, 42], 13, 14, if adult { -4 } else { 3 });
}

fn webbing(m: &mut Model, clawed: bool) {
    for (s, _, foot, hind) in SIDES {
        for (joint, z) in [(foot, 25), (hind, -31)] {
            m.taper(joint, DARK, [s * 24, 32, z], [s * 52, 16, z], 15, 11);
            m.taper(joint, LIGHT, [s * 50, 19, z], [s * 45, 6, z + 16], 12, 9);
            m.ball(joint, LIGHT, [s * 47, 7, z + 19], [16, 7, 13]);
            for i in -1..=1 {
                let x = s * 47 + i * 9;
                if clawed {
                    m.taper(
                        joint,
                        WHITE,
                        [x, 7, z + 25],
                        [x, 2, z + 38 - i * i * 4],
                        5,
                        0,
                    );
                } else {
                    m.tilt(joint, LIGHT, [x, 5, z + 30], [5, 5, 10], [0, i * 19, 0]);
                }
            }
        }
    }
}

/// Overhanging marginal scutes curl down into a flexible, smooth rim on
/// the softshell and break into steeper serrations on snapping turtles.
fn carapace(m: &mut Model, y: i32, depth: i32, points: i32) {
    let [back, edge] = [DARK, LIGHT].map(|i| m.pigment(i));
    let rings = [
        (0., -8., back),
        (0.88, -9., back),
        (0.97, -5., edge),
        (1., 0., edge),
        (0.97, 3., edge),
        (0.88, 6., back),
        (0.68, 8., back),
        (0., 9., back),
    ];
    m.surface(BODY, "marginal scutes", [96, 7], |row, theta| {
        let (r, h, paint) = rings[row as usize];
        let (z, x) = theta.sin_cos();
        let cut = (theta * points as f32).cos();
        let notch = if points == 0 {
            0.
        } else {
            (0.5 + 0.5 * cut).powi(3)
        };
        let radius = r * (1. + 0.062 * notch);
        let p = Vec3::new(
            57. * x * radius,
            y as f32 + h - 4. * notch * r,
            z * radius * depth as f32 - 3.,
        );
        (p, paint.lerp(back, notch * 0.63))
    });
}

// The mature turtle has four separately bound paddles, living shell vents
// and a native flexible tail. Preserve the real brush pivot and gaze.
fn softshell(m: &mut Model) {
    super::super::starter_sculpts::append(m, "contrakett");
    m.brush([0, 33, -50]);
    eyes(m, [43, 82], 15, 7);
    mouth(m, LIGHT, [28, 91], 15, 17, 2);
    for s in [-1, 1] {
        m.brow([s * 15, 49, 81], DARK, [10, 4, 6], s * 23);
    }
}
