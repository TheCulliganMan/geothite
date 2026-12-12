//! Paddle-tailed voyageurs and the fire-to-frost lynx line.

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
    m.tilt(paddle, DARK, [39, 43, -36], [23, 34, 10], [-10, 0, -25]);
    for side in [-1, 1] {
        m.tilt(
            paddle,
            WHITE,
            [39, 43, -36 + side * 5],
            [20, 29, 6],
            [-10, 0, -25],
        );
        for (x, y, r) in [(31, 32, 11), (45, 46, 12), (42, 57, 9)] {
            m.tilt(
                paddle,
                INK,
                [x, y, -36 + side * 10 - (y - 43) / 6],
                [r, 3, 3],
                [0, 0, -16],
            );
        }
        // Short broken bark lines interrupt the smooth edge on either face.
        m.tilt(
            paddle,
            INK,
            [31, 48, -37 + side * 9],
            [4, 2, 2],
            [0, 0, -16],
        );
        m.tilt(
            paddle,
            INK,
            [53, 55, -38 + side * 9],
            [4, 2, 2],
            [0, 0, -16],
        );
    }
    m.tilt(BODY, LIGHT, [0, 33, -3], [34, 30, 29], [13, 0, 0]);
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
    forelock(m, 9);
    let (lid, _) = m.eye_joints(HEAD, 66, 7);
    for s in [-1, 1] {
        m.tilt(lid, WHITE, [s * 12, 66, 32], [6, 8, 5], [0, s * 22, -s * 9]);
        m.eye(HEAD, [s * 11, 66, 36], 7);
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

fn voyageur(m: &mut Model, width: i32, ear: usize, chevrons: &[i32]) {
    // A low, flat tail attached at the haunches. Its raised ridges continue
    // under the pack so the silhouette reads from the rear battle camera.
    let paddle = m.brush([5, 16, -14]);
    m.tilt(paddle, DARK, [16, 14, -35], [21, 10, 33], [5, -25, 0]);
    for (x, y, z, length) in [(15, 21, -33, 17), (20, 21, -43, 16), (25, 20, -53, 13)] {
        m.tilt(paddle, INK, [x, y + 2, z], [length, 2, 2], [0, -25, 0]);
    }
    m.tilt(BODY, LIGHT, [0, 36, 0], [width, 32, 26], [15, 0, 0]);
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
    // The sash must stand clear of the round belly at both hems.
    m.ball(BODY, DARK, [0, 34, 0], [width + 3, 13, 28]);
    m.ball(BODY, WHITE, [0, 34, 0], [width + 4, 10, 30]);
    // Run the chevrons in one direction around the waist. Each outer
    // stitch sits a little deeper than its point on the curved sash.
    for face in [-1, 1] {
        for &x in chevrons {
            let start = x - 4;
            let tip = x + 4;
            let point = [face * tip, 34, face * (30 - tip * tip / 90)];
            for y in [29, 39] {
                let stitch = [face * start, y, face * (27 - start * start / 90)];
                m.taper(BODY, DARK, stitch, point, 3, 3);
            }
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
    m.block(BODY, LIGHT, [0, 50, -26], [27, 22, 14]);
    m.block(BODY, DARK, [0, 61, -29], [29, 10, 15]);
    // Cinches press a roll of canvas into the top of the canoe pack.
    // The exposed core on each side shows the folded material in profile.
    m.taper(BODY, LIGHT, [-30, 67, -31], [30, 67, -31], 14, 14);
    m.tilt(BODY, WHITE, [0, 73, -43], [29, 2, 3], [-18, 0, 0]);
    m.pair(BODY, DARK, [30, 67, -31], [2, 9, 9]);
    m.pair(BODY, LIGHT, [31, 67, -31], [2, 6, 6]);
    m.pair(BODY, DARK, [32, 67, -31], [2, 3, 3]);
    m.pair(BODY, DARK, [17, 53, -40], [4, 24, 7]);
    m.pair(BODY, DARK, [17, 67, -31], [5, 16, 16]);
    m.block(BODY, DARK, [0, 43, -40], [11, 8, 2]);
    m.block(BODY, LIGHT, [0, 42, -42], [10, 6, 2]);
    m.pair(BODY, DARK, [20, 54, 0], [6, 14, 25]);
    // Keep the cross strap and its buckle on the pack as the paws lift.
    m.taper(BODY, DARK, [-15, 40, 25], [12, 49, 26], 4, 4);
    m.taper(BODY, DARK, [12, 49, 26], [22, 61, 12], 4, 5);
    m.block(BODY, WHITE, [12, 48, 27], [4, 4, 3]);
    m.block(BODY, DARK, [12, 48, 30], [2, 2, 1]);
    for (s, arm) in [(-1, LEFT), (1, RIGHT)] {
        m.block(BODY, WHITE, [s * 17, 51, -46], [5, 4, 2]);
        m.block(BODY, DARK, [s * 17, 51, -47], [3, 2, 2]);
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
    // The turned brim follows the slope of the soft wool crown.
    m.tilt(HEAD, LIGHT, [0, 90, 1], [27, 16, 23], [-17, 0, -7]);
    m.tilt(HEAD, DARK, [0, 84, 5], [30, 8, 27], [-6, 0, -7]);
    m.tilt(HEAD, DARK, [0, 81, 5], [30, 7, 27], [-6, 0, -7]);
    m.leaf(HEAD, WHITE, [1, 84, 25], [-3, 68, 31], 6, 3);
    for s in [-1, 1] {
        m.tilt(
            HEAD,
            LIGHT,
            [s * 10, 94 - s, -9],
            [11, 7, 12],
            [15, 0, s * 18],
        );
        m.leaf(HEAD, LIGHT, [s * 6, 105, -3], [s * 21, 90, 17], 6, 5);
        for z in [-1, 1] {
            m.tilt(
                HEAD,
                DARK,
                [s * 16, 83 - 2 * s + 2 * z, 5 + 22 * z],
                [4, 6, 3],
                [-6, s * z * 30, -9],
            );
        }
    }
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
    m.taper(LEFT, WHITE, [-61, 70, -14], [72, 70, -41], 3, 3);
    m.block(LEFT, WHITE, [-60, 70, -14], [3, 6, 6]);
    m.taper(LEFT, LIGHT, [36, 70, -34], [52, 70, -37], 4, 6);
    m.tilt(LEFT, LIGHT, [65, 70, -39], [23, 12, 5], [0, 11, 0]);
    m.tilt(LEFT, LIGHT, [76, 70, -41], [11, 12, 5], [0, 11, 0]);
    m.tilt(LEFT, WHITE, [64, 70, -39], [24, 2, 7], [0, 11, 0]);
}

fn lynx_ears(m: &mut Model, y: i32, z: i32, fire: i32) {
    for (s, joint) in [(-1, CREST), (1, RIGHT_CREST)] {
        // Flick the ear from its broad base. The flame and the narrow
        // ear tip must travel together even when the head recoils.
        m.taper(
            joint,
            INK,
            [s * 15, y - 2, z],
            [s * 23, y + 24, z - 6],
            14,
            2,
        );
        m.tilt(
            joint,
            DARK,
            [s * 17, y + 5, z - 8],
            [10, 14, 5],
            [-11, 0, -s * 20],
        );
        m.taper(
            joint,
            WHITE,
            [s * 16, y + 1, z + 10],
            [s * 22, y + 18, z + 2],
            8,
            0,
        );
        // Blend the root into the ear and fork its flame into a long
        // swept tip and a smaller tongue facing the crown.
        let h = y + 23 + fire;
        m.taper(
            joint,
            LIGHT,
            [s * 22, y + 19, z - 5],
            [s * 26, y + 29, z - 9],
            4,
            6,
        );
        m.taper(
            joint,
            LIGHT,
            [s * 25, y + 27, z - 8],
            [s * 33, h + 11, z - 20],
            6,
            0,
        );
        m.taper(
            joint,
            LIGHT,
            [s * 24, y + 25, z - 7],
            [s * 19, h + 7, z - 9],
            4,
            0,
        );
        // A pale core follows the curve of the tuft on the ear itself.
        m.leaf(
            joint,
            WHITE,
            [s * 22, y + 20, z - 3],
            [s * 29, h + 4, z - 10],
            3,
            3,
        );
        m.leaf(
            joint,
            INK,
            [s * 14, y + 2, z - 9],
            [s * 28, y + 21, z - 12],
            5,
            4,
        );
    }
}

fn whisker_spots(m: &mut Model, y: i32, z: i32) {
    super::whiskers(m, WHITE, [11, y, z - 2], 23);
    m.pair(HEAD, INK, [10, y, z], [1, 1, 2]);
    m.pair(HEAD, INK, [14, y + 1, z - 2], [1, 1, 2]);
}

fn kindlit(m: &mut Model) {
    m.ball(BODY, DARK, [0, 31, -3], [27, 20, 34]);
    m.tilt(BODY, LIGHT, [0, 40, -8], [28, 22, 35], [15, 0, 0]);
    let tail = m.brush([0, 44, -31]);
    m.ball(tail, LIGHT, [0, 52, -39], [12, 11, 12]);
    m.ball(tail, DARK, [0, 56, -42], [12, 11, 11]);
    m.taper(tail, DARK, [0, 58, -45], [6, 68, -51], 8, 1);
    m.tilt(BODY, WHITE, [0, 62, -17], [10, 3, 6], [-5, 0, 0]);
    m.ball(BODY, WHITE, [0, 35, 21], [21, 21, 17]);
    m.ball(BODY, LIGHT, [0, 26, 36], [5, 6, 4]);
    m.taper(BODY, LIGHT, [0, 26, 36], [4, 35, 38], 5, 0);
    for (s, front, hind) in LEGS {
        m.ball(hind, LIGHT, [s * 20, 30, -23], [15, 20, 18]);
        m.leaf(hind, DARK, [s * 23, 44, -35], [s * 36, 27, -26], 5, 4);
        super::leg(m, hind, DARK, [s * 21, 24, -25], [s * 24, 8, -20], [12, 9]);
        super::leg(m, front, LIGHT, [s * 17, 40, 14], [s * 24, 12, 24], [12, 9]);
        m.leaf(front, WHITE, [s * 14, 42, 23], [s * 28, 29, 27], 7, 6);
        m.tilt(front, DARK, [s * 22, 22, 22], [12, 9, 12], [28, 0, s * 15]);
        m.taper(front, DARK, [s * 23, 22, 30], [s * 30, 32, 23], 5, 0);
        super::paw(m, front, DARK, DARK, [s * 24, 31], 14);
        super::paw(m, hind, DARK, DARK, [s * 24, -18], 12);
    }
    super::head(m, super::Skull::Lynx, LIGHT, [0, 55, 29], [31, 23, 25]);
    lynx_ears(m, 67, 27, 3);
    m.pair(HEAD, WHITE, [9, 47, 46], [15, 10, 10]);
    m.pair(HEAD, LIGHT, [21, 50, 36], [11, 8, 10]);
    for s in [-1, 1] {
        m.taper(HEAD, LIGHT, [s * 24, 52, 34], [s * 36, 55, 20], 8, 0);
        m.taper(HEAD, WHITE, [s * 18, 47, 43], [s * 31, 48, 35], 7, 0);
        m.leaf(HEAD, DARK, [s * 28, 56, 37], [s * 21, 53, 49], 3, 3);
        m.tilt(HEAD, INK, [s * 4, 44, 56], [5, 1, 1], [0, 0, s * 17]);
    }
    let jaw = m.jaw([0, 44, 48]);
    m.ball(jaw, INK, [0, 43, 54], [7, 2, 3]);
    m.ball(jaw, WHITE, [0, 40, 51], [9, 3, 5]);
    super::glare(m, [13, 57, 51], 8, LIGHT);
    m.leaf(HEAD, WHITE, [-9, 67, 48], [4, 76, 40], 4, 3);
    m.leaf(HEAD, WHITE, [-3, 66, 49], [8, 73, 43], 2, 3);
    whisker_spots(m, 47, 56);
    super::nose(m, [49, 56], 5);
}

fn rimepelt(m: &mut Model) {
    m.ball(BODY, DARK, [0, 41, -7], [25, 24, 46]);
    let tail = m.brush([0, 46, -40]);
    m.ball(tail, WHITE, [0, 56, -51], [12, 12, 12]);
    m.tilt(tail, DARK, [0, 52, -51], [12, 10, 13], [-12, 0, 0]);
    m.taper(tail, WHITE, [0, 60, -52], [7, 72, -62], 8, 1);
    m.ball(BODY, LIGHT, [0, 49, 18], [31, 29, 26]);
    m.tilt(BODY, LIGHT, [0, 62, 2], [27, 15, 24], [-15, 0, 0]);
    for (s, front, hind) in LEGS {
        m.taper(BODY, LIGHT, [s * 13, 68, 13], [s * 9, 71, -29], 13, 0);
        m.tilt(
            BODY,
            LIGHT,
            [s * 23, 49, 18],
            [14, 17, 16],
            [-17, 0, s * 15],
        );
        m.taper(BODY, LIGHT, [s * 22, 57, 15], [s * 36, 68, -21], 15, 0);
        m.taper(BODY, LIGHT, [s * 25, 52, 16], [s * 42, 46, -9], 12, 0);
        m.taper(BODY, LIGHT, [s * 24, 46, 23], [s * 36, 31, 18], 11, 0);
        m.leaf(BODY, DARK, [s * 12, 61, -22], [s * 31, 63, 3], 4, 6);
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
    lynx_ears(m, 70, 38, 8);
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

fn borealynx(m: &mut Model) {
    // A single low snow shelf caps the broad orange chest. The blue
    // underside continues into the cheek wedges and snowshoe paws.
    m.ball(BODY, INK, [0, 40, -8], [31, 25, 46]);
    let tail = m.brush([0, 49, -39]);
    m.ball(tail, INK, [0, 54, -50], [13, 13, 13]);
    m.ball(tail, WHITE, [0, 59, -54], [12, 11, 11]);
    m.taper(tail, WHITE, [0, 62, -56], [7, 73, -66], 8, 1);
    m.ball(BODY, LIGHT, [0, 44, 23], [39, 32, 30]);
    m.tilt(BODY, DARK, [0, 56, -14], [42, 20, 42], [-9, 0, 0]);
    m.tilt(BODY, WHITE, [0, 63, -14], [40, 17, 41], [-9, 0, 0]);
    m.taper(BODY, WHITE, [0, 45, 48], [0, 22, 51], 11, 0);
    for (s, front, hind) in LEGS {
        m.taper(BODY, DARK, [s * 27, 56, -30], [s * 37, 33, -43], 11, 0);
        m.taper(BODY, DARK, [s * 33, 59, -13], [s * 43, 32, -21], 11, 0);
        m.taper(BODY, WHITE, [s * 20, 65, -31], [s * 25, 49, -46], 10, 0);
        m.taper(BODY, WHITE, [s * 30, 63, -16], [s * 41, 47, -25], 10, 0);
        m.leaf(BODY, DARK, [s * 9, 76, -31], [s * 28, 62, -38], 4, 5);
        m.taper(BODY, LIGHT, [s * 19, 64, 21], [s * 25, 81, -4], 15, 0);
        m.taper(BODY, LIGHT, [s * 28, 54, 21], [s * 45, 63, -9], 15, 0);
        m.taper(BODY, LIGHT, [s * 23, 51, 30], [s * 31, 34, 45], 12, 0);
        m.ball(hind, INK, [s * 23, 33, -31], [17, 21, 20]);
        super::leg(m, hind, DARK, [s * 24, 32, -30], [s * 28, 8, -39], [13, 14]);
        super::leg(m, front, INK, [s * 24, 47, 20], [s * 29, 12, 32], [16, 15]);
        m.ball(front, DARK, [s * 29, 19, 30], [17, 11, 17]);
        super::paw(m, front, WHITE, WHITE, [s * 29, 34], 18);
        super::paw(m, hind, WHITE, WHITE, [s * 28, -36], 16);
        m.tilt(front, DARK, [s * 29, 19, 39], [16, 6, 13], [15, 0, 0]);
        m.tilt(hind, DARK, [s * 28, 17, -32], [15, 6, 13], [15, 0, 0]);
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
    lynx_ears(m, 73, 40, 9);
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
    m.ball(jaw, INK, [0, 46, 67], [13, 9, 8]);
    m.ball(jaw, LIGHT, [0, 42, 72], [8, 4, 3]);
    m.ball(jaw, WHITE, [0, 38, 65], [12, 4, 6]);
    for s in [-1, 1] {
        m.taper(HEAD, WHITE, [s * 9, 53, 72], [s * 7, 46, 75], 3, 0);
        m.taper(jaw, WHITE, [s * 9, 41, 71], [s * 8, 45, 73], 2, 0);
    }
    whisker_spots(m, 55, 70);
    super::nose(m, [58, 71], 5);
}
