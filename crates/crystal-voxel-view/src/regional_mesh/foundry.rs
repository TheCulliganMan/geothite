//! Taconite, frost, shipping and the machinery of the Iron Range.

mod taconite_dragons;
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
mod beacon_authored;
mod cart_authored;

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
        "wickit" | "splitbeam" => beacon_authored::sculpt(m,name),
        "scraplow" | "plowzer" | "sludgeski" => transport::plow(m, name),
        "wreckquiem" => wreck_authored::sculpt(m),
        "tugget" | "lakernaut" => transport::ship(m,name),
        "taconib" | "pelletank" | "taconarch" => taconite_dragons::sculpt(m, name),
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
    visor_eyes(m,y,z,span);
}

/// The original moving enamel/iris/upper edge surfaces, shared by the
/// existing glass bezels and the real carved sandstone eye recesses.
fn visor_eyes(m:&mut Model,y:i32,z:i32,span:i32) {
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
    let enchanted = name == "doublehex";
    super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 71, 4);
    m.pair(lid, WHITE, [6, 71, 10], [4, 6, 3]);
    m.eyes(HEAD, [0, 71, 13], 6, 4);
    let jaw = m.jaw([0, 64, 4]);
    m.tilt(jaw, INK, [0, 63, 10], [6, 2, 2], [0, 0, 13]);
    for (s, arm, tip, _, _) in SIDES {
        m.hinge(arm, [s * 4, 44, 0]);
        m.hinge(tip, [s * 21, 50, 7]);
        if s < 0 || enchanted {
            m.tilt(HEAD, DARK, [s * 22, 77, 6], [5, 8, 3], [0, 0, s * 23]);
            m.tilt(HEAD, WHITE, [s * 23, 79, 9], [2, 3, 2], [0, 0, s * 23]);
        }
    }
}


fn runestone(m: &mut Model) {
    super::starter_sculpts::append(m, "kensigard");
    // Kensigard's eyes belong inside two separate rock recesses. Keep the
    // exact animated eyes, but do not put a robot glass bezel across the
    // natural stone nose or conceal the carved tablet face.
    visor_eyes(m, 72, 27, 12);
}
