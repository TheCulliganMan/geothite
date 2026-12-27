//! Field birds, bats, prairie grasses and the insects of the upper Midwest.

mod birds;
mod caddis_authored;
mod insects;
mod bat_authored;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_HIND, LEFT_TIP, LIGHT, Model, Point, RIGHT,
    RIGHT_CREST, RIGHT_FOOT, RIGHT_HIND, RIGHT_TIP, WHITE,
};

const WINGS: [(i32, usize, usize); 2] = [(-1, LEFT, LEFT_TIP), (1, RIGHT, RIGHT_TIP)];
const FEET: [(i32, usize); 2] = [(-1, LEFT_FOOT), (1, RIGHT_FOOT)];
const EARS: [(i32, usize); 2] = [(-1, CREST), (1, RIGHT_CREST)];

#[derive(Clone, Copy)]
enum Planform {
    Feather,
    Fan,
    Sickle,
    Sail,
    Paddle,
}

// A cupped blade with a continuous raised shaft. Markings live on the
// surface itself, keeping both faces in register when a wing flexes.
fn vane(
    m: &mut Model,
    joint: usize,
    from: Point,
    to: Point,
    [width, depth]: [i32; 2],
    bend: Point,
    pattern: impl Fn(f32, f32) -> usize,
) {
    blade(
        m,
        joint,
        [from, to],
        [width, depth],
        bend,
        Planform::Feather,
        pattern,
    );
}

// Cross sections keep a positive radius between the two poles. Narrow
// inner vanes, broad paddles and pointed sails can consequently share the
// same articulation and the same markings on both faces.
fn blade(
    m: &mut Model,
    joint: usize,
    [from, to]: [Point; 2],
    [width, depth]: [i32; 2],
    bend: Point,
    shape: Planform,
    pattern: impl Fn(f32, f32) -> usize,
) {
    let vector = |p: Point| Vec3::from_array(p.map(|v| v as f32));
    let from = vector(from);
    let to = vector(to);
    let axis = (to - from).normalize();
    let across = axis.cross(Vec3::Z).normalize_or(Vec3::X);
    let normal = across.cross(axis);
    // Keep the sections in order even on strongly swept primaries.
    let bow = vector(bend) - axis * axis.dot(vector(bend));
    let colors = [WHITE, LIGHT, DARK, INK].map(|c| m.pigment(c));
    // The tile borders and chevrons on broad panels need finer sampling
    // than the short feathers around a folded wing.
    let [sides, rows] = if width >= 15 { [32, 24] } else { [20, 16] };
    m.surface(joint, "vane", [sides, rows], |row, angle| {
        let t = row as f32 / rows as f32;
        let wave = (t * PI).sin().max(0.);
        let radius = match shape {
            Planform::Feather => wave.powf(0.60) * (0.67 + 0.62 * t),
            Planform::Fan => wave.powf(0.39) * (0.28 + 1.20 * t),
            Planform::Sickle => wave.powf(0.82) * (1.24 - 0.62 * t),
            Planform::Sail => wave.powf(0.75) * (0.43 + 0.94 * t),
            Planform::Paddle => wave.sqrt() * (0.32 + 1.16 * t),
        };
        let (face, x) = angle.sin_cos();
        let ridge = (1. - 3. * x.abs()).max(0.);
        let relief = face * (0.78 + 0.36 * ridge) - 0.38 * x * x;
        let sweep = match shape {
            Planform::Sickle => 1.55 - 1.10 * t,
            Planform::Sail => 0.46 + 1.08 * t,
            _ => 1.,
        };
        let middle = from.lerp(to, t) + bow * (sweep * 4. * t * (1. - t));
        let point = middle
            + radius
                * (across * width as f32 * x + normal * depth as f32 * relief * (1.22 - t * 0.52));
        (point, colors[pattern(t, x)])
    });
}

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "rustlebee" | "patchebee" | "rivetqueen" => insects::bee(m, name),
        "mayquip" | "hatchrush" => insects::mayfly(m, name),
        "midgebit" | "skeeterex" => insects::mosquito_authored(m, name),
        "mosquitan" => insects::mosquitan_authored(m),
        "wrigglet" | "pupump" => insects::wriggler(m, name),
        "tussnip" | "silksod" | "dakotaskip" => insects::skipper(m, name),
        "clickit" | "windhopper" => insects::hopper(m, name),
        "tesslarv" | "mothosaic" => insects::caddis(m, name),
        "dewdant" | "barricant" => insects::ant(m, name),
        "skimnymph" | "rimefoil" => insects::dragonfly(m, name),
        "loobit" | "yodeloon" | "reverloon" => birds::loon(m, name),
        "tapduck" | "dartduck" | "greytag" => birds::duck(m, name),
        "pipboom" | "boomruff" | "prairondo" => birds::grouse(m, name),
        "vanechick" | "silohawk" => birds::hawk(m, name),
        "canalarm" => birds::canary(m),
        "owletch" | "hollowl" | "gloamowl" => birds::owl(m, name),
        "burrowbill" | "bankwing" => birds::swallow(m, name),
        "snowpip" | "squallfin" | "whitewhirl" => birds::bunting(m, name),
        "hushbat" | "deepulse" | "noctector" => bat(m, name),
        "bluestip" | "stembolt" | "prairion" => bluestem(m, name),
        _ => return false,
    }
    true
}

fn bat(m: &mut Model, name: &str) {
    let resting = name == "hushbat";
    let adult = name == "noctector";
    bat_authored::append(m, name);
    // The approved folded bat still has an open expressive eye; the same
    // existing gaze, blink and jaw tracks move the authored face.
    m.ball(HEAD, DARK, [0, 56, 36], [6, 4, 3]);
    m.pair(HEAD, INK, [3, 57, 39], [2; 3]);
    let jaw = m.jaw([0, 50, 28]);
    m.ball(jaw, INK, [0, 49, 34], [10, 3, 5]);
    m.ball(jaw, LIGHT, [0, 47, 36], [5, 2, 3]);
    m.ball(jaw, LIGHT, [0, 45, 32], [9, 3, 6]);
    let y = if resting { 64 } else { 65 };
    let eye = if resting { 6 } else { 7 };
    let (lid, _) = m.eye_joints(HEAD, y, eye);
    m.pair(lid, WHITE, [12, y, 31], [eye + 1, eye + 2, 4]);
    m.eyes(HEAD, [0, y, 34], 12, eye);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 15, 74, 11]);
        m.brow([s * 11, 69, 30], if adult { DARK } else { LIGHT },
            [10, 4, 4], if resting { -s * 9 } else { s * 23 });
        if !resting {
            m.taper(HEAD, WHITE, [8 * s, 51, 36], [8 * s, 45, 36], 2, 0);
        }
    }
    for (s, arm, tip) in WINGS {
        if resting {
            // The folded thumb grips the opposing panel over the belly.
            m.taper(tip, LIGHT, [s * 17, 36, 23], [s * 9, 32, 30], 5, 3);
            m.taper(tip, DARK, [s * 10, 33, 29], [s * 6, 26, 30], 3, 0);
        } else {
            let span = if adult { 104 } else { 77 };
            let wrist = [s * (span * 52) / 100, if adult { 85 } else { 81 }, -9];
            // Actual little wing thumb, anchored to the native shoulder/wrist.
            m.taper(arm, DARK, wrist, [wrist[0] + s * 3, wrist[1] + 7, -5], 5, 0);
            m.taper(arm, LIGHT, [wrist[0] + s, wrist[1] + 2, -7], [wrist[0] - s * 3, wrist[1] + 8, -4], 3, 0);
        }
    }
    for (s, foot) in FEET {
        m.ball(foot, DARK, [s * 9, 11, -2], [6, 9, 8]);
        for i in [-1, 1] {
            m.taper(
                foot,
                DARK,
                [s * 9 + i * 3, 4, 5],
                [s * 9 + i * 4, 1, 11],
                2,
                0,
            );
            m.taper(
                foot,
                LIGHT,
                [s * 9 + i * 3, 9, 2],
                [s * 9 + i * 3, 2, 7],
                3,
                1,
            );
        }
    }
}

fn bluestem(m: &mut Model, name: &str) {
    let sprout = name == "bluestip";
    let mature = name == "prairion";
    let y = if sprout { 47 } else { 64 };
    let width = if sprout { 20 } else { 15 };
    m.tilt(
        BODY,
        DARK,
        [0, y / 2 + 4, -3],
        [width - 3, y / 2, 13],
        [16, 0, 0],
    );
    m.ball(BODY, LIGHT, [0, y / 2 + 3, 6], [width - 6, y / 3, 10]);
    m.ball(HEAD, DARK, [0, y, 6], [width, 16, 16]);
    m.ball(HEAD, LIGHT, [0, y - 1, 11], [width - 1, 15, 14]);
    let (lid, _) = m.eye_joints(HEAD, y + 1, 6);
    m.pair(lid, WHITE, [width / 2, y + 1, 20], [6, 7, 5]);
    m.eyes(HEAD, [0, y + 1, 25], width / 2, 6);
    let jaw = m.jaw([0, y - 5, 17]);
    m.ball(jaw, DARK, [0, y - 6, 23], [5, 2, 2]);
    m.ball(jaw, LIGHT, [0, y - 8, 21], [7, 3, 4]);
    let rake = if mature { -32 } else { 0 };
    let stripe = |t: f32, u: f32| {
        if u.abs() > 0.80 || u.abs() < 0.16 && t < 0.74 {
            DARK
        } else {
            LIGHT
        }
    };
    blade(
        m,
        CREST,
        [[0, y + 8, 8], [rake, y + 45, -7]],
        [7, 4],
        [if mature { 14 } else { 4 }, 5, -1],
        Planform::Sickle,
        stripe,
    );
    for (s, ear) in EARS {
        m.hinge(ear, [0, y + 9, 7]);
        m.leaf(
            HEAD,
            LIGHT,
            [s * 6, y - 6, 21],
            [s * (width + 6), y - 1, 6],
            5,
            4,
        );
        if !mature {
            m.brow(
                [s * 9, y + 7, 21],
                LIGHT,
                [6, 2, 4],
                if sprout { -s * 8 } else { s * 15 },
            );
        }
        blade(
            m,
            ear,
            [[0, y + 8, 7], [rake + s * 27, y + 35 + 3 * s, -17]],
            [8, 5],
            [-s * 5, 5, 4],
            Planform::Sickle,
            stripe,
        );
        m.leaf(BODY, LIGHT, [s * 9, y - 9, 3], [-s * 5, 17, -16], 5, 5);
        m.leaf(BODY, DARK, [s * 10, y - 13, -3], [-s * 7, y / 2, 16], 5, 4);
        if mature {
            vane(
                m,
                ear,
                [0, y + 3, 2],
                [s * 39, y + 16, -29],
                [9, 5],
                [0, 8, 0],
                stripe,
            );
            m.leaf(HEAD, LIGHT, [s * 3, y + 2, 24], [s * 27, y + 10, 5], 5, 4);
            m.brow([s * 8, y + 6, 22], DARK, [8, 3, 4], s * 25);
        }
    }
    for (s, arm, tip) in WINGS {
        let elbow = [s * 29, y - 14, s * 7];
        if sprout {
            blade(
                m,
                arm,
                [[s * 8, 25, 2], [s * 42, 50 + 9 * s, 3]],
                [12, 5],
                [s * 7, -4, -4],
                Planform::Paddle,
                stripe,
            );
            continue;
        }
        m.taper(arm, DARK, [s * 5, 45, 0], elbow, 7, 5);
        m.ball(arm, LIGHT, elbow, [7; 3]);
        let wrist = [s * 44, if mature { 69 } else { 44 }, s * 11];
        m.taper(arm, DARK, elbow, wrist, 4, 5);
        let end = [s * 68, if mature { 21 } else { 30 }, s * 13 + 19];
        m.ball(arm, LIGHT, wrist, [6; 3]);
        blade(
            m,
            tip,
            [[s * 37, wrist[1], s * 9], end],
            [12, 6],
            [s * if mature { 16 } else { 10 }, 11, 3],
            Planform::Sickle,
            stripe,
        );
        m.leaf(
            tip,
            DARK,
            [s * 39, wrist[1], s * 10],
            [s * 56, wrist[1] + 8, s * 9],
            6,
            5,
        );
        for i in 0..=i32::from(mature) {
            m.leaf(
                BODY,
                LIGHT,
                [s * 4, 32, -4],
                [s * (17 + 10 * i), 56 - 14 * i, -39],
                7,
                5,
            );
        }
    }
    for (s, foot) in FEET {
        let x = if sprout { 16 } else { 27 };
        m.taper(foot, DARK, [s * 6, y / 2, 0], [s * x, 5, -3], 8, 4);
        m.taper(
            foot,
            LIGHT,
            [s * 10, y / 2 - 2, 5],
            [s * (x - 2), 5, -6],
            4,
            2,
        );
        m.taper(foot, DARK, [s * x, 5, -3], [s * (x + 4), 1, -16], 5, 1);
        for i in -1..=1 {
            m.taper(foot, LIGHT, [s * x, 5, -3], [s * x + i * 9, 2, 13], 4, 1);
        }
    }
}
