//! Paddle-tailed voyageurs and the fire-to-frost lynx line.

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT, LEFT_FOOT, LIGHT, Model, RIGHT, RIGHT_CREST, WHITE,
};
use super::LEGS;

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "birchit" => birchit(m),
        "portabeau" => portabeau(m),
        "voyagear" => voyagear(m),
        "kindlit" => kindlit(m),
        "rimepelt" => rimepelt(m),
        "borealynx" => borealynx(m),
        _ => return false,
    }
    true
}

fn birchit(m: &mut Model) {
    // An upturned birch-bark paddle with three dark lenticels.
    let paddle = m.brush([0, 19, -11]);
    m.taper(paddle, DARK, [0, 19, -11], [30, 26, -33], 10, 11);
    super::super::starter_sculpts::append(m, "birchit");
    m.pair(LEFT_FOOT, LIGHT, [21, 19, -6], [14, 15, 17]);
    for (s, foot, _) in LEGS {
        m.tilt(foot, DARK, [s * 21, 7, 7], [14, 7, 17], [0, s * 21, 0]);
        for toe in [-1, 0, 1] {
            m.ball(
                foot,
                DARK,
                [s * (25 + toe * 7), 5, 20 - toe * toe * 2],
                [5, 5, 8],
            );
        }
    }
    for (s, arm) in [(-1, LEFT), (1, RIGHT)] {
        m.taper(arm, LIGHT, [s * 25, 39, 7], [s * 22, 33, 21], 10, 8);
        m.tilt(arm, DARK, [s * 20, 33, 24], [10, 8, 10], [0, -s * 20, 0]);
        for y in [31, 36] {
            m.ball(arm, DARK, [s * 17, y, 30], [6, 3, 4]);
        }
        m.leaf(BODY, LIGHT, [s * 14, 50, -18], [s * 27, 27, -25], 8, 7);
    }
    super::head(m, super::Skull::Pouched, LIGHT, [0, 62, 9], [33, 27, 28]);
    m.pair(HEAD, DARK, [25, 82, 5], [11, 10, 8]);
    m.pair(HEAD, INK, [25, 82, 11], [6, 5, 3]);
    m.pair(HEAD, DARK, [25, 80, 12], [5, 4, 3]);
    let (lid, _) = m.eye_joints(HEAD, 66, 7);
    for s in [-1, 1] {
        let start = m.mesh.positions.len();
        m.tilt(lid, WHITE, [s * 12, 66, 32], [6, 8, 5], [0, s * 22, -s * 9]);
        m.eye(HEAD, [s * 11, 66, 36], 7);
        // The first-partner's expressive eyes fit the actual round cheek.
        // The original eye track and hinge remain unchanged; only visible
        // orbital depth and yaw are refined.
        let pivot=Vec3::new(s as f32*12.,66.,32.);
        let (sn,cs)=(s as f32*0.15).sin_cos();
        for (p,n) in m.mesh.positions[start..].iter_mut().zip(&mut m.mesh.normals[start..]) {
            let d=Vec3::from_array(*p)-pivot;
            let z=d.z*0.74;
            *p=(pivot+Vec3::new(cs*d.x+sn*z,d.y,-sn*d.x+cs*z)).to_array();
            let normal=Vec3::new(n[0],n[1],n[2]/0.74);
            *n=Vec3::new(cs*normal.x+sn*normal.z,normal.y,-sn*normal.x+cs*normal.z).normalize().to_array();
        }
        m.tilt(HEAD, LIGHT, [s * 17, 55, 26], [14, 10, 9], [0, 0, s * 15]);
        m.leaf(HEAD, LIGHT, [s * 16, 52, 25], [s * 36, 56, 14], 7, 7);
        m.tilt(HEAD, LIGHT, [s * 13, 76, 28], [6, 2, 4], [0, s * 20, s * 6]);
        m.tilt(HEAD, LIGHT, [s * 25, 81, 13], [3, 2, 2], [0, 0, s * 24]);
    }
    muzzle(m, 57, 39);
}

fn forelock(m: &mut Model, z: i32) {
    m.tilt(HEAD, WHITE, [-1, 87, z], [10, 7, 15], [-6, 0, 0]);
    m.taper(HEAD, WHITE, [1, 88, z + 8], [-5, 73, z + 26], 9, 0);
    m.taper(HEAD, WHITE, [-5, 85, z + 3], [2, 99, z - 8], 8, 0);
    m.taper(HEAD, WHITE, [2, 86, z + 5], [15, 94, z - 6], 7, 0);
    m.leaf(HEAD, WHITE, [-4, 91, z - 6], [1, 78, z - 23], 6, 6);
}

fn muzzle(m: &mut Model, y: i32, z: i32) {
    m.pair(HEAD, LIGHT, [8, y - 3, z - 6], [12, 9, 8]);
    for s in [-1, 1] {
        super::whiskers(m, DARK, [13, y - 3, z - 2], 21);
        // A pair of whisker roots and a tapering cheek, clear of the jaw.
        m.ball(HEAD, INK, [s * 10, y - 2, z + 2], [1; 3]);
        m.ball(HEAD, INK, [s * 14, y - 3, z + 1], [1; 3]);
        m.taper(
            HEAD,
            DARK,
            [s * 16, y - 4, z - 3],
            [s * 25, y - 2, z - 1],
            2,
            0,
        );
        m.tilt(
            HEAD,
            INK,
            [s * 7, y - 6, z + 1],
            [7, 1, 2],
            [0, s * 12, s * 16],
        );
    }
    // Lower lip and tongue move beneath the fixed upper incisors.
    let jaw = m.jaw([0, y - 6, z - 7]);
    m.block(jaw, INK, [0, y - 11, z - 2], [10, 7, 5]);
    m.ball(jaw, LIGHT, [0, y - 16, z], [7, 2, 3]);
    m.ball(jaw, DARK, [0, y - 18, z - 4], [10, 3, 5]);
    for s in [-1, 1] {
        m.block(HEAD, WHITE, [s * 4, y - 11, z + 2], [3, 5, 2]);
    }
    super::nose(m, [y, z + 2], 6);
}

fn voyageur(m: &mut Model, width: i32, ear: usize, _chevrons: &[i32]) {
    // A low, flat tail attached at the haunches. Its raised ridges continue
    // under the pack so the silhouette reads from the rear battle camera.
    m.brush([5, 16, -14]);
    super::super::starter_sculpts::append(m, if width == 29 { "portabeau" } else { "voyagear" });
    m.pair(LEFT_FOOT, LIGHT, [width - 7, 20, -3], [16, 16, 18]);
    m.pair(LEFT_FOOT, DARK, [width - 7, 8, 5], [15, 8, 18]);
    for (s, foot, _) in LEGS {
        m.leaf(
            foot,
            DARK,
            [s * (width - 2), 22, -12],
            [s * (width + 5), 8, 13],
            6,
            7,
        );
        for i in [-1, 0, 1] {
            m.taper(
                foot,
                DARK,
                [s * (width - 6) + i * 6, 7, 13],
                [s * (width - 3) + i * 9, 4, 30 - i * i * 3],
                6,
                2,
            );
        }
    }
    for side in [-1, 1] {
        m.leaf(HEAD, LIGHT, [side * 12, 57, 19], [side * 31, 60, 6], 9, 9);
    }
    super::head(m, super::Skull::Pouched, LIGHT, [0, 66, 6], [27, 24, 23]);
    m.pair(HEAD, ear, [21, 82, 3], [8, 8, 7]);
    m.pair(HEAD, DARK, [21, 82, 8], [4, 5, 3]);
    // Recess the outer corners in the curved cheek. The upper lid should
    // cover the entire socket at full blink, including in profile.
    let (lid, _) = m.eye_joints(HEAD, 67, 5);
    for s in [-1, 1] {
        m.tilt(lid, WHITE, [s * 11, 67, 25], [5, 6, 5], [0, s * 18, s * 24]);
        m.eye(HEAD, [s * 11, 67, 31], 5);
        m.brow([s * 12, 72, 27], DARK, [10, 3, 5], s * 25);
    }
    muzzle(m, 61, 33);
}

fn portabeau(m: &mut Model) {
    voyageur(m, 29, LIGHT, &[-8, 8]);
    forelock(m, 3);
    m.pair(BODY, DARK, [20, 54, 0], [6, 14, 25]);
    // Keep the cross strap and its buckle on the pack as the paws lift.
    m.taper(BODY, DARK, [-15, 40, 25], [12, 49, 26], 4, 4);
    m.taper(BODY, DARK, [12, 49, 26], [22, 61, 12], 4, 5);
    m.block(BODY, WHITE, [12, 48, 27], [4, 4, 3]);
    m.block(BODY, DARK, [12, 48, 30], [2, 2, 1]);
    for (s, arm) in [(-1, LEFT), (1, RIGHT)] {
        // The authored rounded pack tapers to z=-39.5 here, not the
        // old flat block's z=-46 back. Seat the buckle through the actual
        // curved canvas, with its inset sharing the white buckle volume.
        // Both remain on BODY, so no tail/arm motion can separate them.
        m.block(BODY, WHITE, [s * 17, 51, -41], [5, 4, 4]);
        m.block(BODY, DARK, [s * 17, 51, -44], [3, 2, 2]);
        m.tilt(arm, LIGHT, [s * 29, 48, 6], [12, 14, 14], [20, 0, s * 18]);
        m.taper(arm, LIGHT, [s * 31, 44, 7], [s * 27, 49, 25], 10, 10);
        m.taper(BODY, DARK, [s * 24, 61, 13], [s * 18, 42, 24], 6, 4);
        m.ball(arm, DARK, [s * 24, 50, 22], [9, 10, 8]);
        m.ball(arm, DARK, [s * 24, 51, 26], [7, 8, 5]);
        for y in [48, 53] {
            m.tilt(arm, DARK, [s * 24, y, 29], [6, 3, 4], [0, s * 7, -s * 16]);
        }
    }
}

fn voyagear(m: &mut Model) {
    voyageur(m, 34, DARK, &[-16, 0, 16]);
    m.leaf(HEAD, WHITE, [1, 84, 25], [-3, 68, 31], 6, 3);
    for z in [-20, 20] {
        m.tilt(BODY, DARK, [0, 50, z], [34, 6, 11], [0, 0, 24]);
        m.tilt(BODY, DARK, [5, 43, z], [31, 2, 10], [0, 0, 24]);
    }
    for (s, arm) in [(-1, LEFT), (1, RIGHT)] {
        m.tilt(arm, DARK, [s * 31, 57, 6], [16, 12, 15], [0, 0, -s * 22]);
        m.taper(arm, DARK, [s * 33, 58, 12], [s * 48, 47, 9], 10, 0);
        m.taper(arm, DARK, [s * 28, 57, 13], [s * 35, 45, 20], 8, 0);
    }
    m.ball(RIGHT, LIGHT, [32, 47, 2], [15, 17, 15]);
    m.taper(RIGHT, LIGHT, [34, 46, 8], [35, 32, 21], 12, 10);
    m.ball(RIGHT, DARK, [34, 34, 20], [12, 10, 10]);
    m.ball(RIGHT, DARK, [34, 29, 24], [10, 10, 10]);
    m.ball(RIGHT, WHITE, [34, 23, 25], [8, 5, 8]);
    for i in [-1, 0, 1] {
        m.tilt(
            RIGHT,
            DARK,
            [34 + i * 5, 29, 31 - i * i],
            [4, 6, 4],
            [-7, 0, 12],
        );
    }
    // The entire straight paddle shares the gripping arm. Moving its
    // blade on a second joint would shear the shaft.
    m.ball(LEFT, LIGHT, [-31, 48, 6], [15, 16, 15]);
    m.taper(LEFT, LIGHT, [-37, 43, 7], [-43, 59, -6], 12, 11);
    m.tilt(LEFT, DARK, [-43, 62, -8], [13, 11, 14], [-30, 0, 0]);
    m.ball(LEFT, DARK, [-39, 70, -17], [11, 10, 11]);
    m.tilt(LEFT, DARK, [-45, 72, -10], [7, 7, 9], [19, 0, -18]);
    for i in [-1, 0, 1] {
        m.tilt(
            LEFT,
            DARK,
            [-39 + i * 5, 72, -24 - i],
            [4, 7, 5],
            [-18, 0, -9],
        );
    }
}

fn whisker_spots(m: &mut Model, y: i32, z: i32) {
    super::whiskers(m, WHITE, [11, y, z - 2], 23);
    m.pair(HEAD, INK, [10, y, z], [1, 1, 2]);
    m.pair(HEAD, INK, [14, y + 1, z - 2], [1, 1, 2]);
}

fn kindlit(m: &mut Model) {
    m.brush([0, 44, -31]);
    m.hinge(CREST, [-15, 67, 27]);
    m.hinge(RIGHT_CREST, [15, 67, 27]);
    super::super::starter_sculpts::append(m, "kindlit");
    // Authored skull and complete four snowshoe legs replace the old
    // round thigh/paw/toe clusters. Existing eye and jaw tracks stay native.
    for s in [-1, 1] {
        m.tilt(HEAD, INK, [s * 4, 44, 56], [5, 1, 1], [0, 0, s * 17]);
    }
    let jaw = m.jaw([0, 44, 48]);
    m.ball(jaw, INK, [0, 43, 54], [7, 2, 3]);
    m.ball(jaw, WHITE, [0, 40, 51], [9, 3, 5]);
    // Flatten the existing white eyeball rim into the new curved socket.
    // Keep the exact eye line, pupil position, brow center and hinge tracks.
    let (lid, _) = m.eye_joints(HEAD, 57, 6);
    for s in [-1, 1] {
        m.tilt(lid, WHITE, [s * 13, 57, 51], [10, 8, 3], [0, 0, s * 19]);
        // Same eye assembly, blink axis and pupil/catchlight owners, but
        // grade its relief to fit the new sculpted orbital plane. This is
        // the kindlit-only face fit, not a shared model/gaze rule.
        let first = m.mesh.positions.len();
        m.eye(HEAD, [s * 12, 57, 57], 6);
        let front = m.mesh.positions[first..].iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
        use bevy::prelude::{Mat3, Vec3};
        let side = s as f32;
        let center_x = side * 12.;
        for i in first..m.mesh.positions.len() {
            let owner = m.owners[i];
            let (pivot, depth) = if owner == lid + 1 {
                // The moving pupil and tiny white catchlights share the
                // outer face of the original relief, not bulbous globes.
                (front, 0.29)
            } else if owner == lid + 2 {
                (59.5, 0.40)
            } else {
                (59., 0.48)
            };
            let p = Vec3::from_array(m.mesh.positions[i]);
            let x = p.x - center_x;
            // Readable anime outer-corner lift and orbital turn, with the
            // pupil, glints, iris and closing rim following one local fit.
            // A normal is transformed by the inverse transpose of this
            // affine adjustment, never by the position transform.
            let warp = Mat3::from_cols(Vec3::new(1.19, side * 0.12, -side * 0.24),
                Vec3::new(0., 1.09, 0.), Vec3::new(0., 0., depth));
            let origin = Vec3::new(center_x, 57., pivot);
            let local = Vec3::new(x, p.y - 57., p.z - pivot);
            m.mesh.positions[i] = (origin + warp * local).to_array();
            let normal = Vec3::from_array(m.mesh.normals[i]);
            m.mesh.normals[i] = (warp.inverse().transpose() * normal).normalize().to_array();
        }
        let seated_front = m.mesh.positions[first..].iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
        for p in &mut m.mesh.positions[first..] { p[2] += front - seated_front; }
        m.brow([s * 13, 63, 52], DARK, [9, 1, 3], s * 21);
    }
    whisker_spots(m, 47, 56);
    super::nose(m, [49, 56], 5);
}

fn rimepelt(m: &mut Model) {
    m.brush([0, 46, -40]);
    m.hinge(CREST, [-15, 70, 38]);
    m.hinge(RIGHT_CREST, [15, 70, 38]);
    super::super::starter_sculpts::append(m, "rimepelt");
    for (s, front, hind) in LEGS {
        m.ball(hind, DARK, [s * 21, 34, -29], [14, 19, 19]);
        super::leg(m, hind, DARK, [s * 21, 35, -27], [s * 25, 10, -39], [11, 8]);
        m.tilt(hind, LIGHT, [s * 24, 19, -35], [11, 5, 12], [-19, 0, 0]);
        super::leg(m, front, DARK, [s * 18, 46, 18], [s * 25, 11, 32], [14, 10]);
        m.tilt(front, LIGHT, [s * 23, 22, 28], [13, 5, 13], [18, 0, 0]);
        m.leaf(front, LIGHT, [s * 28, 20, 35], [s * 33, 35, 21], 4, 4);
        super::paw(m, front, WHITE, WHITE, [s * 25, 36], 13);
        super::paw(m, hind, WHITE, WHITE, [s * 25, -35], 12);
        m.taper(HEAD, WHITE, [s * 16, 51, 53], [s * 33, 54, 43], 9, 0);
        m.taper(HEAD, WHITE, [s * 16, 48, 51], [s * 28, 42, 41], 8, 0);
        m.leaf(HEAD, DARK, [s * 18, 53, 59], [s * 29, 56, 45], 3, 4);
    }
    super::head(m, super::Skull::Lynx, DARK, [0, 58, 39], [26, 21, 23]);
    m.ball(HEAD, WHITE, [0, 51, 54], [23, 14, 13]);
    m.taper(HEAD, LIGHT, [0, 78, 39], [0, 75, 53], 6, 8);
    m.taper(HEAD, LIGHT, [0, 75, 51], [0, 58, 65], 8, 2);
    super::glare(m, [12, 62, 60], 7, DARK);
    let jaw = m.jaw([0, 47, 58]);
    m.ball(jaw, INK, [0, 44, 64], [10, 7, 6]);
    m.ball(jaw, LIGHT, [0, 41, 68], [6, 3, 2]);
    m.ball(jaw, WHITE, [0, 38, 62], [10, 4, 5]);
    for s in [-1, 1] {
        m.taper(HEAD, WHITE, [s * 7, 49, 67], [s * 6, 43, 69], 3, 0);
    }
    whisker_spots(m, 51, 66);
    super::nose(m, [54, 68], 4);
}

/// One contiguous fur volume rolls from the shoulder into the frosted
/// ankle. Colors track the original charcoal leg/cyan ankle transition;
/// the existing independent paw, toes and native motion owner remain.
fn borealynx_flowing_limb(m:&mut Model, joint:usize, side:f32, hind:bool) {
    // (height, lateral center, fore-aft center, width, depth)
    let rings: &[[f32;5]] = if hind {
        &[[8.,28.,-39.,0.,0.],[10.,28.,-38.,11.,12.],
          [16.,28.,-36.,14.,15.],[22.,26.,-34.,13.5,14.],
          [30.,24.,-31.,15.,17.],[38.,23.,-31.,17.,18.],
          [45.,22.,-29.,14.,15.],[54.,23.,-31.,0.,0.]]
    } else {
        &[[9.,29.,32.,0.,0.],[12.,29.,32.,12.,13.],
          [18.,29.,31.,16.,17.],[24.,28.,29.,14.4,15.],
          [33.,26.,25.,13.,14.5],[43.,24.,21.,15.8,17.],
          [52.,23.,20.,17.2,16.],[60.,23.,20.,11.,11.],
          [65.45,24.,20.,0.,0.]]
    };
    let dark=m.pigment(INK);
    let ice=m.pigment(DARK);
    m.surface(joint,"continuous frost-pelt leg",[28,24],|row,angle| {
        let v=row as f32/24.*(rings.len()-1)as f32;
        let i=(v.floor()as usize).min(rings.len()-2);
        let t=v-i as f32;
        let smooth=t*t*(3.-2.*t);
        let [y,x,z,w,d]=std::array::from_fn(|k|rings[i][k]+(rings[i+1][k]-rings[i][k])*smooth);
        let (front,across)=angle.sin_cos();
        let fold=(0.5+0.5*(7.*angle+0.08*y).cos()).powi(4);
        let point=Vec3::new(side*x+w*across*(1.+0.025*fold),y,z+d*front);
        // The narrow irregular frost hem follows real fur tissue rather
        // than a separately stacked ring/cuff above the white pad.
        let stop=(if hind {29.}else{33.})+1.6*(4.*angle+0.3).cos();
        let frost=((stop-y)/6.).clamp(0.,1.);
        let color=dark.lerp(ice,0.13*front.max(0.)+0.83*frost);
        (point,color)
    });
}

fn borealynx(m: &mut Model) {
    m.brush([0, 49, -39]);
    m.hinge(CREST, [-15, 73, 40]);
    m.hinge(RIGHT_CREST, [15, 73, 40]);
    super::super::starter_sculpts::append(m, "borealynx");
    for (s, front, hind) in LEGS {
        borealynx_flowing_limb(m, front, s as f32, false);
        borealynx_flowing_limb(m, hind, s as f32, true);
        // Keep the actual planted native pads, toes and individual claw
        // endpoints. Only the upper pelt/ankle surfaces are reauthored.
        super::paw(m, front, WHITE, WHITE, [s * 29, 34], 18);
        super::paw(m, hind, WHITE, WHITE, [s * 28, -36], 16);
        for claw in [-1, 1] {
            m.taper(
                front,
                DARK,
                [s * 29 + claw * 5, 12, 48],
                [s * 29 + claw * 5, 6, 58],
                2,
                1,
            );
        }
    }
    super::head(m, super::Skull::Lynx, INK, [0, 61, 42], [30, 23, 24]);
    m.ball(HEAD, WHITE, [0, 54, 56], [25, 16, 15]);
    for s in [-1, 1] {
        m.taper(HEAD, DARK, [s * 16, 54, 55], [s * 39, 51, 43], 11, 0);
        m.taper(HEAD, WHITE, [s * 16, 58, 53], [s * 35, 60, 45], 8, 0);
        m.leaf(HEAD, DARK, [s * 14, 56, 65], [s * 30, 60, 50], 4, 4);
        m.leaf(HEAD, WHITE, [s * 14, 52, 61], [s * 32, 47, 50], 5, 5);
    }
    m.taper(HEAD, LIGHT, [0, 83, 41], [0, 79, 55], 6, 8);
    m.taper(HEAD, LIGHT, [0, 79, 55], [0, 59, 69], 8, 2);
    super::glare(m, [13, 66, 65], 8, INK);
    let jaw = m.jaw([0, 51, 60]);
    // Neutral expression rests the lower lip closer to the muzzle;
    // the same jaw still opens in the attack clip.
    m.ball(jaw, INK, [0, 48, 67], [13, 6, 8]);
    m.ball(jaw, LIGHT, [0, 45, 72], [8, 2, 3]);
    m.ball(jaw, WHITE, [0, 41, 65], [12, 4, 6]);
    for s in [-1, 1] {
        m.taper(HEAD, WHITE, [s * 9, 53, 72], [s * 7, 46, 75], 3, 0);
        m.taper(jaw, WHITE, [s * 9, 41, 71], [s * 8, 45, 73], 2, 0);
    }
    whisker_spots(m, 55, 70);
    super::nose(m, [58, 71], 5);
}
