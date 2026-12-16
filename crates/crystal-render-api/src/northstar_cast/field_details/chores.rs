//! All three props hinge at a hand, so the bristles, spout and rod can
//! move without changing the character's position on the ground.

use super::{Canvas, Facing};

// Draw with the near hand on screen left. The back view uses the other
// side of the frame. The field renderer mirrors profiles as a whole.
fn finish(art: &mut Canvas, prop: Canvas, mirror: bool) {
    for (y, row) in prop.0.into_iter().enumerate() {
        for (x, ink) in row.into_iter().enumerate() {
            if ink != b'.' {
                art.0[y][if mirror { 15 - x } else { x }] = ink;
            }
        }
    }
}

pub(super) fn sweep(art: &mut Canvas, facing: Facing, stroke: u8) {
    let mut prop = Canvas([[b'.'; 16]; 16]);
    let (tip, grip, straw) = match stroke {
        0 => (3, 4, 3),
        1 => (4, 3, 2),
        _ => (4, 3, 1),
    };
    prop.layer(tip, 8, &["#e", ".e"]);
    prop.layer(grip, 10, &["#ls#", "e#vcC#", "e.#CC#"]);
    prop.layer(straw, 12, &[".e#", "#pp#", "#ggg#", "gege"]);
    if stroke >= 2 {
        prop.layer(0, 12, &["k", ".", "g"]);
    }
    finish(art, prop, facing == Facing::Back);
}

pub(super) fn water(art: &mut Canvas, facing: Facing, tilt: u8) {
    let mut prop = Canvas([[b'.'; 16]; 16]);
    match tilt {
        0 => prop.layer(1, 10, &["..#ls#vc#", "#m#nn#c#", ".mwmqn#", "..mqmn#", "..####"]),
        1 => prop.layer(0, 9, &["....#ls#v", "...#nn#cC#", "#m#wmqq#", ".qmmqn#", "..####"]),
        _ => {
            prop.layer(0, 9, &["....#ls#vc", "...#nn#cC#", "..#wmqn#", "#mmmqn#", "...##"]);
            if tilt == 2 {
                prop.layer(0, 13, &["m", ".w", "m"]);
            } else {
                prop.layer(0, 13, &[".w", "m", ".m.w"]);
            }
        }
    }
    finish(art, prop, facing == Facing::Back);
}

pub(super) fn fish(art: &mut Canvas, facing: Facing, lift: u8) {
    let mut prop = Canvas([[b'.'; 16]; 16]);
    let shaft: &[usize] = match lift {
        0 => &[3, 2, 1, 0],
        1 => &[3, 2, 2, 1, 1, 0],
        2 => &[3, 2, 2, 1, 1, 1, 1, 0],
        _ => &[3, 3, 3, 2, 2, 2, 2, 1, 0],
    };
    for (rise, &x) in shaft.iter().enumerate() {
        prop.0[10 - rise][x] = if rise % 3 == 0 { b'g' } else { b'e' };
    }
    let y = if lift > 1 { 10 } else { 11 };
    prop.layer(2, y, &["#gs#vC", "#nlsC#", ".##"]);
    if lift == 3 {
        prop.layer(1, 9, &[".w", "g", ".g"]);
    }
    finish(art, prop, facing == Facing::Front);
}
