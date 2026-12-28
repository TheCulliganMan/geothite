//! State Fair food, winter clothing, paper sculpture and rhythm.

mod crafts;

use std::f32::consts::PI;

use bevy::prelude::Vec3;

use super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LEFT_TIP, LIGHT, Model, RIGHT, RIGHT_FOOT,
    RIGHT_TIP, WHITE,
};

const SIDES: [(i32, usize, usize, usize); 2] = [
    (-1, LEFT, LEFT_TIP, LEFT_FOOT),
    (1, RIGHT, RIGHT_TIP, RIGHT_FOOT),
];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "flapip" | "stackajack" => griddle(m, name),
        "totlit" | "casserogre" => hotdish(m, name),
        "curdlet" | "squeakurd" => curd(m, name),
        "berryboo" | "muffiend" => muffin(m, name),
        "mitwist" | "mispair" | "shawlter" => crafts::mittens(m, name),
        "jotlet" | "memofold" | "recallisk" => crafts::paper(m, name),
        "doughlin" | "crumcone" | "pailbaron" => cookies(m, name),
        "pipulse" | "cadenset" | "valorythm" => rhythm(m, name),
        "chislet" | "buttermuse" => crafts::butter(m, name),
        "pipcorn" | "pufflare" | "popummel" => popcorn(m, name),
        _ => return false,
    }
    true
}

fn stance(m: &mut Model, span: i32) {
    let light = m.pigment(LIGHT);
    let dark = m.pigment(DARK);
    for (s, _, _, foot) in SIDES {
        m.taper(foot, DARK, [s * span / 2, 30, 0], [s * span, 8, 5], 9, 8);
        // A low, flared toe rolls up to meet a much narrower ankle.
        let side = s as f32;
        m.surface(foot, "toe", [32, 18], |row, a| {
            let t = row as f32 / 18.;
            let (f, u) = a.sin_cos();
            let r = (PI * t).sin().max(0.).powf(0.46) * (1.16 - 0.36 * t);
            let dx = 11.8 * u * r * (1. + 0.22 * f);
            let dz = 17. * f * r + 8. - 10. * t;
            let p = Vec3::new(
                side * span as f32 + 0.92 * dx + 0.39 * side * dz,
                t * (17. - 4. * f * r),
                8. + 0.92 * dz - 0.39 * side * dx,
            );
            (p, light.lerp(dark, 0.44 * (1. - 4. * t).max(0.)))
        });
    }
}

fn face(m: &mut Model, y: i32, z: i32, [width, bend]: [f32; 2]) {
    m.eyes(HEAD, [0, y, z], 11, 6);
    smile(m, [y - 8, z], width, bend);
}

fn smile(m: &mut Model, [y, z]: [i32; 2], width: f32, bend: f32) {
    let lip = m.jaw([0, y, z - 3]);
    let ink = m.pigment(INK);
    let tint = m.pigment(LIGHT);
    m.surface(lip, "mouth", [18, 14], |row, a| {
        let t = row as f32 / 14.;
        let (f, x) = a.sin_cos();
        let w = (PI * t).sin().max(0.).powf(0.63);
        let point = Vec3::new(
            width * (2. * t - 1.),
            y as f32 + 1.5 * (t - 0.5) - w * (bend + 2.7 * x),
            z as f32 - 2. + w * (2.6 + 2.6 * f),
        );
        let tongue = ((x - 0.3) * 2.3).clamp(0., 1.) * w;
        (point, ink.lerp(tint, 0.68 * tongue))
    });
}

fn griddle(m: &mut Model, name: &str) {
    let tall = name == "stackajack";
    // Actual baked porous crumb, irregular toasted rims and maple
    // syrup drape on three offset cake layers. Keep original native
    // arm/wrist, butter crest, feet and facial expression owners.
    for (s, arm, tip, _) in SIDES {
        m.hinge(arm, [s * 25, 43, 1]);
        m.hinge(tip, [s * 55, 37, 9]);
    }
    super::starter_sculpts::append(m, name);
    let y = if tall { 69 } else { 52 };
    let z = if tall { 37 } else { 17 };
    if tall {
        for s in [-1, 1] {
            m.brow([s * 12, 76 + s, 34], WHITE, [10, 4, 6], s * 20 - 6);
        }
    }
    if tall {
        face(m,y,z,[9.,-0.7]);
    } else {
        // The youthful Flapip has white-rimmed lively eyes and open
        // delighted mouth in its actual native front art. Place the
        // sclera under the original animated pupils, not on top.
        let (lid,_) = m.eye_joints(HEAD,y,6);
        m.pair(lid,WHITE,[11,y,z-1],[7,8,2]);
        m.eyes(HEAD,[0,y,z],11,6);
        smile(m,[y-8,z],8.,5.0);
    }
}
fn hotdish(m: &mut Model, name: &str) {
    let large = name == "casserogre";
    m.eye_joints(HEAD, 56, 6);
    m.jaw(if large { [0, 50, 30] } else { [0, 48, 23] });
    if large {
        for (s, _, tip, _) in SIDES {
            m.hinge(tip, [s * 36, 37, 8]);
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s * 12, 64, 34]);
        }
    }
    super::starter_sculpts::append(m, name);
}

fn curd(m: &mut Model, name: &str) {
    let fighter = name == "squeakurd";
    // Authored pressed dairy curds have actual uneven folds and pores;
    // the adult batter fists grow thumb, knuckle and crust relief. Native
    // jaw/eyes and the original stance, arm, tip and crest owners remain.
    if fighter {
        for (s, _, tip, _) in SIDES {
            m.hinge(tip, [s * 33, 38, 9]);
        }
    }
    super::starter_sculpts::append(m, name);
    face(m, 60, 25, if fighter { [8., -1.] } else { [6., 2.7] });
}
fn muffin(m: &mut Model, name: &str) {
    let baked = name == "muffiend";
    stance(m, 19);
    super::starter_sculpts::append(m, name);
    if baked {
        let jaw = m.jaw([0, 58, 28]);
        let mouth_start=m.mesh.positions.len();
        m.tilt(jaw, INK, [0, 55, 33], [22, 7, 4], [0, 0, -5]);
        // The baked monster's broad serrated cavity follows the
        // rounded crust surface; keep its actual animated jaw owner.
        for (p,n) in m.mesh.positions[mouth_start..].iter_mut().zip(&mut m.mesh.normals[mouth_start..]) {
            let v=Vec3::from_array(*p);
            let a=v.x/22.;
            let wave=(a*3.5*std::f32::consts::PI).sin();
            let slope=2.1*3.5*std::f32::consts::PI/22.*(a*3.5*std::f32::consts::PI).cos();
            let z_slope=-5.6*a/22.;
            *p=Vec3::new(v.x*1.16,55.+(v.y-55.)*1.18+2.1*wave,v.z-2.8*a*a).to_array();
            *n=Vec3::new((n[0]-slope*n[1]/1.18-z_slope*n[2])/1.16,n[1]/1.18,n[2])
                .normalize().to_array();
        }
        for s in [-1, 1] {
            m.brow([s * 14, 75 + s, 25], DARK, [9, 3, 6], s * 23 - 6);
        }
        m.eyes(HEAD, [0, 69, 31], 13, 5);
    } else {
        face(m, 46, 31, [6., 2.4]);
    }
    for (s, _, tip, _) in SIDES {
        m.hinge(tip, [36 * s, 36, 12]);
    }
}

fn cookies(m: &mut Model, name: &str) {
    let cone = name != "doughlin";
    let pail = name == "pailbaron";
    if cone {
        let z = if pail { 32 } else { 25 };
        m.eye_joints(HEAD, 43, 6);
        m.jaw([0, 35, z - 1]);
    } else {
        m.eye_joints(HEAD, 57, 6);
        m.jaw([0, 49, 26]);
    }
    for (s, _, tip, _) in SIDES {
        m.hinge(tip, [s * 30, 37, 1]);
    }
    super::starter_sculpts::append(m, name);
}

fn rhythm(m: &mut Model, name: &str) {
    let n = match name {
        "pipulse" => 1,
        "cadenset" => 2,
        _ => 3,
    };
    let y = if n == 1 { 52 } else { 69 };
    // The exact source evolution owns one/two beat paddles, two/four
    // arms and a living paired-lobe body. All mesh parts remain bound
    // to the same native pulse gesture, gaze and moving hand joints.
    for (s, arm, tip, _) in SIDES {
        m.hinge(arm, [s * 15, 44, 0]);
        m.hinge(tip, [s * 34, 35, 9]);
    }
    m.hinge(CREST, [4, y + 12, 3]);
    super::starter_sculpts::append(m, name);
    let (lid, _) = m.eye_joints(HEAD, y, 6);
    let first=m.mesh.positions.len();
    m.pair(lid, WHITE, [12, y, 20], [7, 8, 5]);
    m.eyes(HEAD, [0, y, 26], 12, 6);
    if n==3 {
        // Adult's alert angular eyes instead of infant circles. Keep
        // exact width and forward eye envelope, live blink and pupil.
        for (p, normal) in m.mesh.positions[first..].iter_mut().zip(&mut m.mesh.normals[first..]) {
            let side=p[0].signum();
            let slope=side*0.16;
            p[1]=(y as f32)+(p[1]-(y as f32))*0.76+slope*(p[0]-side*12.);
            *normal=Vec3::new(normal[0]-slope*normal[1]/0.76,normal[1]/0.76,normal[2]).normalize().to_array();
        }
    }
    let jaw = m.jaw([0, y - 6, 23]);
    m.taper(jaw, DARK, [0, y - 6, 24], [0, y - 9, 30], 4, 2);
    if n > 1 {
        for side in [-1, 1] {
            m.brow([side * 12, y + 7, 23], LIGHT, [8, 2, 4], side * 18);
        }
    }
}

fn popcorn(m: &mut Model, name: &str) {
    let stage = match name { "pipcorn" => 0, "pufflare" => 1, _ => 2 };
    m.eye_joints(HEAD, 49, 6);
    m.jaw([0, 41, 22]); // exact original face(m,49,25) -> smile pivot
    for (s, _, tip, _) in SIDES {
        if stage > 0 { m.hinge(tip, [s * 28, 43, 6]); }
        if stage == 2 {
            let brow = if s < 0 {
                crate::regional_species::LEFT_BROW
            } else {
                crate::regional_species::RIGHT_BROW
            };
            m.hinge(brow, [s * 11, 57, 23]);
        }
    }
    super::starter_sculpts::append(m, name);
}

#[cfg(test)]
mod native_identity_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    fn model(name: &str) -> Model {
        let mut m = Model::new(
            [[255, 255, 255], [247, 194, 91], [34, 75, 146], [0, 0, 0]],
            Gaze::for_species(name),
        );
        assert!(sculpt(&mut m, name));
        m.finish();
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
        m
    }

    fn count(m: &Model, label: &str) -> usize {
        m.parts
            .iter()
            .filter(|p| p.name.contains(&format!("/{label}-")))
            .count()
    }

    #[test]
    fn rhythm_native_hand_counts_and_counterweights_match_art() {
        for (name, arms, hands, weights) in [
            ("pipulse", 2, 0, 1),
            ("cadenset", 2, 2, 2),
            ("valorythm", 4, 4, 2),
        ] {
            let m = model(name);
            assert_eq!(count(&m, "rhythm arm"), arms, "{name}");
            assert_eq!(count(&m, "electrode palm"), hands, "{name}");
            assert_eq!(count(&m, "beat counterweight"), weights, "{name}");
            for p in m
                .parts
                .iter()
                .filter(|p| p.name.contains("/electrode palm-"))
            {
                assert!(
                    m.owners[p.vertices.clone()]
                        .iter()
                        .all(|owner| matches!(*owner, LEFT_TIP | RIGHT_TIP))
                );
            }
        }
    }

    #[test]
    fn haunted_knit_line_has_complete_cuffs_and_only_native_faces() {
        for (name, mittens, folds) in [("mitwist", 1, 0), ("mispair", 2, 0), ("shawlter", 2, 1)] {
            let m = model(name);
            assert_eq!(count(&m, "mitten"), mittens, "{name}");
            assert_eq!(count(&m, "knit cuff"), mittens, "{name}");
            assert_eq!(count(&m, "thumb"), mittens, "{name}");
            assert_eq!(count(&m, "smiling fold"), folds, "{name}");
            // Each mitten has just one face (no extra face on shawl).
            assert_eq!(m.eyes.len(), mittens, "{name}");
        }
    }
}
