//! Wetland residents with webbed feet, throat sacs and layered shells.

use bevy::prelude::Vec3;

use super::super::{BODY, DARK, HEAD, INK, LIGHT, Model, RIGHT, RIGHT_TIP, WHITE};
use super::{SIDES, eyes, mantle, mouth, sweep};

mod snapper;
pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "chorip" => chorus(m, false),
        "choirbog" => chorus(m, true),
        "pothollow" => basin(m),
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
fn basin(m: &mut Model) {
    let [dark, light, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 32, -7], [50, 24, 49], |p| {
        let reeds = (p.x * 17. + p.z * 12.).cos() - p.y.abs() * 1.6;
        dark.lerp(light, reeds.clamp(0., 1.))
    });
    // Rise up the outside of the banks, roll in at the lip, and descend
    // to a level pool. Reflected ripples are part of the water surface.
    let profile = [
        (0., 40., dark),
        (45., 44., dark),
        (52., 50., light),
        (54., 56., light),
        (53., 63., light),
        (49., 66., light),
        (47., 65., dark),
        (45., 64., dark),
        (44., 63., light),
        (41., 63., light),
        (38., 63., white),
        (35., 63., light),
        (26., 63., light),
        (22., 63., white),
        (18., 63., light),
        (0., 63., light),
    ];
    m.surface(BODY, "pond", [48, 15], |row, theta| {
        let (r, y, paint) = profile[row as usize];
        let (z, x) = theta.sin_cos();
        let ripple = (theta * 5.).sin();
        let rim = if row < 8 { 0.85 * ripple } else { 0. };
        let bank = 1. + 0.055 * (3. * theta).cos() + 0.025 * ripple;
        let p = Vec3::new(x * r * bank, y + rim, z * r * bank - 9.);
        let glint = if row == 10 || row == 13 {
            light.lerp(paint, (x - z).abs().min(1.))
        } else {
            paint
        };
        (p, glint)
    });
    mantle(m, HEAD, [0, 38, 42], [31, 20, 29], |p| {
        let waterline = (-p.y - 0.46 + (p.x * 8.).cos() * 0.08) * 7.;
        light.lerp(dark, waterline.clamp(0., 1.))
    });
    mouth(m, LIGHT, [34, 75], 22, 23, 5);
    m.pair(HEAD, DARK, [7, 46, 67], [3, 2, 3]);
    for (s, _, foot, hind) in SIDES {
        // A pair of folded gills fan out from the sides of the pool.
        for i in 0..3 {
            let z = 16 - i * 18;
            m.leaf(
                BODY,
                DARK,
                [s * 30, 44, z],
                [s * (51 - i), 28, z - 23],
                10,
                7,
            );
            m.leaf(
                BODY,
                LIGHT,
                [s * 37, 46, z],
                [s * (51 - i), 33, z - 20],
                6,
                7,
            );
        }
        m.taper(HEAD, DARK, [s * 11, 45, 42], [s * 20, 77, 45], 8, 5);
        m.ball(HEAD, LIGHT, [s * 20, 76, 46], [11, 13, 11]);
        for (joint, z) in [(foot, 19), (hind, -35)] {
            m.taper(joint, DARK, [s * 24, 38, z], [s * 41, 8, z + 8], 16, 11);
            m.ball(joint, LIGHT, [s * 41, 10, z + 8], [16, 10, 16]);
            for digit in -1..=1 {
                m.ball(joint, LIGHT, [s * 41 + digit * 9, 6, z + 18], [6; 3]);
            }
        }
    }
    eyes(m, [76, 53], 20, 7);
}

// Original Blender softshell juveniles. The native expression and
// opposed limb pivots remain identical to the previous geometric skin.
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
