//! Lake birds, prairie chickens and North Shore fliers.

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, EARS, FEET, HEAD, INK, LEFT_FOOT, LIGHT, Model, Planform, RIGHT_CREST,
    WHITE, WINGS, blade, vane,
};

fn toes(m: &mut Model, color: usize, spacing: i32, depth: i32) {
    for (s, foot) in FEET {
        let x = s * spacing;
        m.taper(foot, color, [x, 31, depth - 5], [x, 6, depth], 6, 4);
        m.tilt(foot, color, [x, 6, depth + 2], [7, 5, 8], [0, s * 12, 0]);
        // The toe pads bear the weight. Short curved nails clear the
        // ground even where the middle digit extends past the others.
        for i in -1_i32..=1 {
            let reach = depth + 16 - 4 * i.abs();
            let pad = [x + 8 * i, 4, reach];
            m.taper(foot, color, [x, 6, depth], pad, 4, 3);
            m.tilt(foot, color, pad, [3, 4, 5], [-8, 24 * i, 0]);
            let nail = if color == LIGHT { DARK } else { INK };
            m.taper(
                foot,
                nail,
                [pad[0], 5, reach + 2],
                [pad[0] + 2 * i, 1, reach + 8],
                3,
                0,
            );
        }
        m.taper(foot, color, [x, 6, depth], [x, 3, depth - 10], 4, 2);
        m.taper(
            foot,
            INK,
            [x, 4, depth - 7],
            [x - 3 * s, 1, depth - 14],
            2,
            0,
        );
    }
}

// Sweep a ridged upper bill and a separately hinged lower mandible.
// The lower edge follows the curve up to the hook, leaving the tip free.
fn bill(m: &mut Model, color: usize, [y, z]: [i32; 2], [length, width, height, hook]: [i32; 4]) {
    let jaw = m.jaw([0, y - 1, z + 2]);
    let ink = m.pigment(INK);
    let shell = m.pigment(color);
    let ridge = shell.lerp(m.pigment(WHITE), 0.12);
    let reach = if hook >= 6 { 0.78 } else { 0.94 };
    for (joint, stop) in [(HEAD, 1.), (jaw, reach)] {
        m.surface(joint, "bill", [20, 14], |row, angle| {
            let t = row as f32 / 14.;
            let along = stop * t;
            let (down, x) = angle.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.62) * (1.26 - 0.73 * t);
            let depth = if joint == HEAD {
                if down < 0. {
                    1. + 0.19 * (1. - x.abs())
                } else {
                    0.16
                }
            } else if down > 0. {
                0.60
            } else {
                0.17
            };
            let edge = if joint == HEAD { down } else { -down };
            let pigment = if edge > 0.24 {
                ink
            } else if joint == HEAD && x.abs() < 0.22 {
                ridge
            } else {
                shell
            };
            let point = Vec3::new(
                width as f32 * r * x,
                y as f32
                    - hook as f32 * along.powi(4)
                    - down * height as f32 * depth * r
                    - if joint == HEAD { 0. } else { 1.8 },
                z as f32 + length as f32 * along,
            );
            (point, pigment)
        });
    }
    let nares = [width / 2, y + 4 * height / 5, z + 2 * length / 5];
    m.pair(HEAD, INK, nares, [1, 1, 2]);
}

pub(super) fn loobit_family(m: &mut Model, name: &str) {
    let chick = name == "loobit";
    let y = if chick { 61 } else { 83 };
    let radius = if chick { 17 } else { 13 };
    let z = if chick { 18 } else { 25 };

    // Approved F014 family, sculpted curved neck, closed bell resonator,
    // articulated coverts/primaries and physically webbed feet. These
    // are the same owners as the original live wing and walking rig.
    super::super::starter_sculpts::append(m, name);

    // The actual native face hinges and bill are retained, so calling,
    // blinking, gaze and beak opening remain animated.
    let reach = if chick { 28 } else { 39 };
    bill(m, DARK, [y - 2, z + 9], [reach, 6, 4, 0]);
    let (lid, _) = m.eye_joints(HEAD, y + 2, 5);
    m.pair(lid, WHITE, [radius - 6, y + 2, z + 10], [6, 6, 5]);
    m.eyes(HEAD, [0, y + 2, z + 14], radius - 6, 5);
    for (s, _, _) in WINGS {
        m.brow(
            [s * (radius - 6), y + 7, z + 11],
            DARK,
            [6, 2, 4],
            s * if chick { 3 } else { 16 },
        );
    }
    for (s, foot) in FEET {
        m.taper(foot, DARK, [s * 10, 24, -1], [s * 11, 5, 4], 7, 5);
        for i in -1..=1 {
            m.taper(
                foot,
                DARK,
                [s * 11, 7, 5],
                [s * 14 + i * 8, 3, 26 - 3 * i * i],
                4,
                2,
            );
        }
    }
}
pub(super) fn duck(m: &mut Model, name: &str) {
    let baby = name == "tapduck";
    // Original one/two/four signal crests, wing feathers and pivoting
    // webbed feet are now real authored geometry. Keep native wing and
    // wrist owners at their actual sculpted shoulder and folded wrist.
    for (s, arm, tip) in WINGS {
        let wrist = if baby { [28 * s, 44, 13] } else { [31 * s, 45 + s * 5, -s * 18] };
        m.hinge(arm, [s * 10, 42, 0]);
        m.hinge(tip, wrist);
        m.hinge(if s < 0 { CREST } else { RIGHT_CREST }, [s * if baby { 0 } else { 3 }, 77, 18]);
    }
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 71, 6);
    m.pair(lid, WHITE, [10, 71, 33], [6, 7, 4]);
    m.eyes(HEAD, [0, 71, 37], 10, 6);
    let jaw = m.jaw([0, 60, 32]);
    m.ball(jaw, INK, [0, 59, 42], [12, 2, 11]);
    m.ball(jaw, DARK, [0, 57, 39], [12, 3, 13]);
    m.ball(jaw, LIGHT, [0, 60, 46], [8, 1, 6]);
    m.pair(HEAD, INK, [5, 66, 43], [1, 1, 2]);
    for s in [-1, 1] {
        m.brow(
            [s * 11, if baby { 80 } else { 78 }, 32],
            if baby { LIGHT } else { DARK },
            [8, 2, 4],
            s * if baby { 1 } else { 18 },
        );
    }
}
pub(super) fn grouse(m: &mut Model, name: &str) {
    let chick = name == "pipboom";
    // Actual original raised tail fan, barred overlapping wing feathers,
    // paired booming resonators and stamping toes now form the authored
    // skin. Keep the native head, beak, eyes, display crest and wing joints.
    for (s, ear) in EARS {
        m.hinge(ear, [s * 8, 74, 7]);
    }
    for (s, arm, _) in WINGS {
        m.hinge(arm, [s * 20, 49, 6]);
    }
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 68, 6);
    m.pair(lid, WHITE, [10, 68, 31], [6, 7, 4]);
    m.eyes(HEAD, [0, 68, 35], 10, 6);
    bill(m, DARK, [61, 29], [19, 9, 6, 4]);
    for s in [-1, 1] {
        m.brow(
            [s * 10, 74, 32],
            if chick { LIGHT } else { DARK },
            [8, 3, 4],
            if chick { s * 4 } else { s * 22 },
        );
    }
}
pub(super) fn hawk(m: &mut Model, name: &str) {
    let adult = name == "silohawk";
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 69, 6);
    m.pair(lid, WHITE, [12, 69, 28], [7, 7, 5]);
    m.eyes(HEAD, [0, 69, 33], 12, 6);
    bill(m, LIGHT, [61, 27], [if adult { 25 } else { 21 }, 9, 8, 11]);
    for (s, ear) in EARS {
        m.hinge(ear, [s * 10, 76, 22]);
        m.brow(
            [s * 11, 75, 30],
            LIGHT,
            [10, 3, 5],
            s * if adult { 26 } else { 13 },
        );
    }
    toes(m, LIGHT, 13, 4);
}

pub(super) fn canary(m:&mut Model) {
    super::canalarm_authored::append(m,"canalarm");
    let (lid,_)=m.eye_joints(HEAD,66,7);
    m.pair(lid,WHITE,[11,66,25],[8,10,5]);
    m.eyes(HEAD,[0,66,28],11,7);
    m.jaw([0,56,25]);
    for (s,_,_) in WINGS {m.brow([s*10,74,25],DARK,[8,3,4],-s*6);}
}

pub(super) fn owl(m: &mut Model, name: &str) {
    let chick = name == "owletch";
    let ghost = name == "gloamowl";
    let y = if ghost { 59 } else { 69 };
    m.eye_joints(HEAD, y, if chick { 11 } else { 8 });
    m.jaw([0, y - 9, 33]); // exact bill helper anchor from original
    for (s, ear) in EARS {
        let brow = if s < 0 {
            crate::regional_species::LEFT_BROW
        } else {
            crate::regional_species::RIGHT_BROW
        };
        m.hinge(brow, [s * 13, y + if chick { 14 } else { 10 }, 35]);
        if !chick {
            m.hinge(ear, [s * 12, y + 11, 4]);
        }
    }
    super::super::starter_sculpts::append(m, name);
}

pub(super) fn swallow(m: &mut Model, name: &str) {
    let flying = name == "bankwing";
    super::super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, 60, 6);
    if flying {
        m.pair(lid, WHITE, [11, 60, 36], [7, 7, 5]);
        m.eyes(HEAD, [0, 60, 41], 11, 6);
    } else {
        // Seat the juvenile's eye assembly in its rounded facial cheek,
        // turning both white + iris tracks outward onto the head rather
        // than projecting the original sphere stack straight ahead.
        let start = m.mesh.positions.len();
        m.pair(lid, WHITE, [11, 60, 34], [7, 7, 3]);
        m.eyes(HEAD, [0, 60, 37], 11, 6);
        for (point, normal) in m.mesh.positions[start..].iter_mut()
            .zip(&mut m.mesh.normals[start..])
        {
            let p = Vec3::from_array(*point);
            let side = p.x.signum();
            let (sn, cs) = (side * 0.23).sin_cos();
            let center = Vec3::new(side * 11., 60., 35.);
            let d = p - center;
            *point = (center + Vec3::new(cs * d.x + sn * d.z, d.y, -sn * d.x + cs * d.z)).to_array();
            let n = Vec3::from_array(*normal);
            *normal = Vec3::new(cs * n.x + sn * n.z, n.y, -sn * n.x + cs * n.z).normalize().to_array();
        }
    }
    bill(m, DARK, [53, 33], [if flying { 29 } else { 22 }, 8, 5, 2]);
    for (s, _, _) in WINGS {
        let start = m.mesh.positions.len();
        m.brow(
            [s * 11, 66, 38],
            DARK,
            [8, 3, 4],
            s * if flying { 22 } else { 5 },
        );
        if !flying {
            // Retain original native brow hinge; compress only the
            // visible eyebrow geometry into a clean feathered rim.
            for (p, n) in m.mesh.positions[start..].iter_mut()
                .zip(&mut m.mesh.normals[start..])
            {
                p[1] = 66. + (p[1] - 66.) * (2. / 3.);
                p[2] = 34. + (p[2] - 38.) * 0.75;
                *n = Vec3::new(n[0], n[1] * 1.5, n[2] / 0.75).normalize().to_array();
            }
        }
    }
    toes(m, DARK, 12, 7);
    // Bank excavators have longer curved claws than the burrow chicks.
    for (s, foot) in FEET {
        m.ball(foot, DARK, [s * 12, 6, 14], [11, 5, 10]);
        for toe in -1..=1 {
            let x = s * 12 + toe * 8;
            m.taper(
                foot,
                LIGHT,
                [x, 5, 17],
                [x + toe * 2, 1, if flying { 33 } else { 26 }],
                4,
                0,
            );
        }
    }
}

pub(super) fn bunting(m: &mut Model, name: &str) {
    let small = name == "snowpip";
    let spiral = name == "whitewhirl";
    let y = if spiral { 58 } else if small { 48 } else { 52 };
    // Actual compact snow bunting, two anatomical feather fans and
    // three attached tail feathers. Each moving wing keeps native owners.
    for (s, arm, tip) in WINGS {
        m.hinge(arm, [s * 12, 36, 1]);
        let up = if spiral { s } else { 1 };
        m.hinge(tip, [s * if small { 22 } else { 40 }, if small { 35 } else { 42 + up * 18 }, -5]);
    }
    super::super::starter_sculpts::append(m, name);
    if spiral {
        // Three long swept weather vanes join the bird here. The existing
        // body-local brush hinge becomes their aerodynamic base.
        m.brush([0, 33, -11]);
    }
    let (size,spacing,forward) = if spiral { (9,15,6) } else { (7,11,0) };
    let (lid, _) = m.eye_joints(HEAD, y, size);
    m.pair(lid, WHITE, [spacing, y, 24+forward], [size-1, size, 5]);
    m.eyes(HEAD, [0, y, 27+forward], spacing, size);
    bill(m, DARK, [y - 6, 22+forward], if spiral { [17,7,6,2] } else { [17,6,5,2] });
    for s in [-1, 1] {
        m.brow(
            [s * (spacing-1), y + if small { 9 } else if spiral { 10 } else { 7 }, 25+forward],
            if small { WHITE } else { DARK },
            if spiral { [9,2,4] } else { [7,2,4] },
            s * if small { 4 } else { 16 },
        );
    }
}

#[cfg(test)]
#[test]
fn burrowbill_eye_assembly_is_seated_without_moving_original_hinges() {
    use crate::regional_species::{EYES, LEFT_BROW, RIGHT_BROW};
    let mut m = Model::new([[255; 3], [255, 123, 65], [32, 82, 180], [0; 3]], super::super::gaze::Gaze::for_species("burrowbill"));
    swallow(&mut m, "burrowbill");
    let gaze = m.mesh.positions.iter().zip(&m.owners).filter(|(_,j)| **j >= EYES)
        .map(|(p,_)|p).collect::<Vec<_>>();
    assert!(gaze.iter().all(|p| p[2] < 43.0));
    assert!(gaze.iter().any(|p| p[2] > 40.0));
    assert_eq!(m.eyes[0].radius, 6.);
    assert_eq!(m.hinges[LEFT_BROW], Some(Vec3::new(-11.,66.,38.)));
    assert_eq!(m.hinges[RIGHT_BROW], Some(Vec3::new(11.,66.,38.)));
}
