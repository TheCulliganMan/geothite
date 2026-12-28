//! Field birds, bats, prairie grasses and the insects of the upper Midwest.

mod birds;
mod caddis_authored;
mod canalarm_authored;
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
    let front = if adult { 5 } else { 0 };
    m.ball(HEAD, DARK, [0, 56, 36 + front], [6, 4, 3]);
    m.pair(HEAD, INK, [3, 57, 39 + front], [2; 3]);
    let jaw = m.jaw([0, 50, 28 + front]);
    let mouth_start=m.mesh.positions.len();
    m.ball(jaw, INK, [0, 49, 34 + front], [10, 3, 5]);
    m.ball(jaw, LIGHT, [0, 47, 36 + front], [5, 2, 3]);
    m.ball(jaw, LIGHT, [0, 45, 32 + front], [9, 3, 6]);
    if resting {
        for (p,n) in m.mesh.positions[mouth_start..].iter_mut()
            .zip(m.mesh.normals[mouth_start..].iter_mut()) {
            p[0]*=0.65;
            *n=Vec3::new(n[0]/0.65,n[1],n[2]).normalize().to_array();
        }
    }
    let y = if resting { 64 } else { 65 };
    let eye = if adult { 9 } else if resting { 6 } else { 7 };
    let spacing = if adult { 14 } else { 12 };
    let eye_start=m.mesh.positions.len();
    let (lid, _) = m.eye_joints(HEAD, y, eye);
    // The adult has a bold oblique white eye socket, with individually
    // rigged black pupils, on the real forward cheek rather than behind
    // the sculpted head. These stay absent from a true rear view.
    m.pair(lid, WHITE, [spacing, y, 31 + front], [eye + 1, eye + 2, 4]);
    m.eyes(HEAD, [0, y, 34 + front], spacing, eye);
    if resting {
        // Half-lidded wrap is the original sleeping juvenile pose, not
        // the adult's big staring eyes. Retain radius, track and blink
        // ownership while flattening the existing moving eye surfaces.
        for (p,n) in m.mesh.positions[eye_start..].iter_mut()
            .zip(m.mesh.normals[eye_start..].iter_mut()) {
            let side=p[0].signum();
            let x=p[0]-12.*side;
            p[1]=64.+(p[1]-64.)*0.36+side*x*0.10;
            *n=Vec3::new(n[0]-side*0.10*n[1]/0.36,n[1]/0.36,n[2]).normalize().to_array();
        }
    }
    for (s, ear) in EARS {
        m.hinge(ear, [s * 15, 74, 11]);
        let brow_start=m.mesh.positions.len();
        m.brow([s * spacing, if adult { 73 } else { 69 }, 30 + front], if adult || resting { DARK } else { LIGHT },
            if adult { [11, 3, 4] } else { [10, 4, 4] }, if resting { -s * 9 } else { s * 23 });
        if resting {
            for (p,n) in m.mesh.positions[brow_start..].iter_mut()
                .zip(m.mesh.normals[brow_start..].iter_mut()) {
                p[0]=12.*s as f32+(p[0]-12.*s as f32)*0.9;
                p[1]=69.+(p[1]-69.)*0.5;
                *n=Vec3::new(n[0]/0.9,n[1]/0.5,n[2]).normalize().to_array();
            }
        }
        if !resting {
            m.taper(HEAD, WHITE, [8 * s, 51, 36 + front], [8 * s, 45, 36 + front], 2, 0);
        }
    }
    for (s, arm, tip) in WINGS {
        if resting {
            // Mount the folded membranes at the actual upper mantle and
            // inner thumb roots. The ordinary lateral wing pivots lie part
            // way down this tightly wrapped bat's anatomy.
            m.hinge(arm, [s * 11, 62, -6]);
            m.hinge(tip, [s * 14, 56, 10]);
            // The folded thumb grips the opposing panel over the belly.
            m.taper(tip, LIGHT, [s * 17, 36, 23], [s * 9, 32, 30], 5, 3);
            m.taper(tip, DARK, [s * 10, 33, 29], [s * 6, 26, 30], 3, 0);
        } else {
            let span = if adult { 104 } else { 77 };
            let wrist = [s * (span * 52) / 100, if adult { 85 } else { 81 }, -9];
            // The patagium starts beside the chest, and the raised bony
            // ridge ends at the thumb. Do not let the generic broad-wing
            // pivots snap outward into the middle of the membrane.
            m.hinge(arm, [s * 12, if adult { 45 } else { 46 }, -2]);
            m.hinge(tip, [wrist[0], wrist[1], -10]);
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
    // Native roots, swept three-stem head signal and articulated sickle
    // blades are now original closed authored leaf anatomy. Preserve
    // native eyes, jaw, gaze, gait and exact attachment owner identities.
    for (_, ear) in EARS {
        m.hinge(ear, [0, y + 9, 7]);
    }
    for (s, arm, tip) in WINGS {
        if sprout {
            m.hinge(arm, [s * 8, 25, 2]);
        } else {
            m.hinge(arm, [s * 5, 45, 0]);
            m.hinge(tip, [s * 44, if mature { 69 } else { 44 }, s * 11]);
        }
    }
    super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, y + 1, 6);
    m.pair(lid, WHITE, [width / 2, y + 1, 20], [6, 7, 5]);
    m.eyes(HEAD, [0, y + 1, 25], width / 2, 6);
    let jaw = m.jaw([0, y - 5, 17]);
    m.ball(jaw, DARK, [0, y - 6, 23], [5, 2, 2]);
    m.ball(jaw, LIGHT, [0, y - 8, 21], [7, 3, 4]);
    for s in [-1, 1] {
        if mature {
            m.brow([s * 8, y + 6, 22], DARK, [8, 3, 4], s * 25);
        } else {
            m.brow(
                [s * 9, y + 7, 21],
                LIGHT,
                [6, 2, 4],
                if sprout { -s * 8 } else { s * 15 },
            );
        }
    }
}
