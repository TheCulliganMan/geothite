//! Gill plates, fins and sensory organs of the Minnesota fish.
//! Swimmers use the foot joints as the two independent pectoral fins.

mod lutebrisk;
use std::f32::consts::{PI, TAU};

use bevy::prelude::Vec3;

use super::super::{
    BODY, CREST, DARK, HEAD, INK, LEFT_FOOT, LIGHT, Model, Point, RIGHT, RIGHT_FOOT, RIGHT_TIP,
    WHITE,
};
use super::{curve, eyes, mantle, mouth, point, sweep};

const FINS: [(i32, usize); 2] = [(-1, LEFT_FOOT), (1, RIGHT_FOOT)];

pub(super) fn sculpt(m: &mut Model, name: &str) -> bool {
    match name {
        "jiglet" => jiglet(m),
        "trollure" => lure(m, 2),
        "crappeller" => lure(m, 3),
        "lutebrisk" => lutebrisk::sculpt(m),
        "cinderfin" => whitefish(m, false),
        "brinebraze" => whitefish(m, true),
        "scutlet" => sturgeon(m, false),
        "barbelisk" => sturgeon(m, true),
        "pinglet" => paddlefish(m, false),
        "paddarray" => paddlefish(m, true),
        "rillbow" => trout(m, false),
        "torrout" => trout(m, true),
        "keypout" => burbot(m, false),
        "latchusk" => burbot(m, true),
        "pikeling" => pike(m, 1),
        "pikeman" => pike(m, 2),
        "musketunge" => musketunge(m),
        _ => return false,
    }
    true
}

/// Folded rays fan out behind the shoulder. Tail lobes spread vertically
/// while the pectoral fins present their wide faces to the camera above.
fn fin(m: &mut Model, joint: usize, colors: [usize; 2], from: Point, to: Point, width: i32) {
    let [base, edge] = colors.map(|i| m.pigment(i));
    let (root, tip) = (point(from), point(to));
    let axis = (tip - root).normalize();
    let side = axis.cross(Vec3::Y).normalize();
    let across = if joint == RIGHT_TIP {
        side.cross(axis)
    } else {
        side
    };
    let normal = across.cross(axis);
    if joint != RIGHT_TIP {
        let socket = root.lerp(tip, 0.24).round().to_array().map(|v| v as i32);
        m.hinge(joint, socket);
        // The first ray grows out of a muscular base tucked under the gill.
        let end = root.lerp(tip, 0.63).round().to_array().map(|v| v as i32);
        m.taper(joint, colors[0], from, end, 9, 4);
    }
    m.surface(joint, "fin", [36, 24], |row, angle| {
        let t = row as f32 / 24.;
        let radius = (PI * t).sin().max(0.).powf(0.84);
        let (z, x) = angle.sin_cos();
        let ray = (x * PI * 4.).cos();
        let fan = width as f32 * (0.45 + 1.24 * t);
        let rib = z * (6.2 - 4.6 * t + 0.67 * ray);
        let trail = (0.58 * x * x + 0.2 * ray) * t * radius;
        let bend = if joint == RIGHT_TIP {
            Vec3::Y * axis.y
        } else {
            Vec3::Z
        };
        let p = root.lerp(tip, t)
            + radius * (across * x * fan + normal * rib + 7. * bend)
            + axis * trail * 6.;
        let rim = ((t + 0.24 * x.abs() - 0.74) * 8.).clamp(0., 1.);
        (p, base.lerp(edge, rim) * (0.9 + 0.1 * ray))
    });
}

/// Curved opercula flare out just behind the cheek and shade a crescent
/// gill opening. Each cover flexes at the pectoral attachment below it.
fn gills(m: &mut Model, colors: [usize; 2], [x, y, z]: Point, height: i32) {
    let [base, edge, ink] = [colors[0], colors[1], INK].map(|i| m.pigment(i));
    for (s, joint) in FINS {
        m.surface(joint, "gill", [24, 20], |row, theta| {
            let (r, v) = (PI * row as f32 / 20.).sin_cos();
            let (front, side) = theta.sin_cos();
            let sweep = (v * v + 0.24 * v) * height as f32;
            let rim = ((0.03 - front) * 4.).clamp(0., 1.);
            let p = Vec3::new(
                s as f32 * (x as f32 - 4. * v * v - 2.8 * r * front) + 6. * side * r,
                y as f32 - v * height as f32,
                z as f32 + 0.72 * sweep + 10. * front * r,
            );
            let groove = ((-front - 0.54) * 5.).clamp(0., 1.);
            (p, base.lerp(edge, rim).lerp(ink, groove * 0.79))
        });
    }
}

/// One continuous caudal fan with a concave trailing edge. The unequal
/// lobes on the sturgeon turn the leading edge up into a long scythe.
fn fork(m: &mut Model, color: usize, center: Point, top: i32, bottom: i32) {
    let skin = m.pigment(color);
    let trim = m.pigment(if color == DARK { LIGHT } else { DARK });
    let root = point(center);
    let axis = Vec3::new(1., 0., -0.95).normalize();
    let across = axis.cross(Vec3::Y);
    m.surface(RIGHT_TIP, "tail fan", [32, 48], |row, theta| {
        let t = row as f32 / 24. - 1.;
        let height = if t > 0. { top } else { bottom };
        let lobes = t.abs();
        let r = (1. - t * t).max(0.).powf(0.77);
        let (side, back) = theta.sin_cos();
        let round = 1. - lobes;
        let fork = if top == 39 {
            1.3
        } else if top == bottom + 2 {
            2.1
        } else {
            1.6
        };
        let span = 7. + 36. * lobes.powf(fork) + r * back * (14. + 13. * lobes);
        let ribs = (t * PI * 8. - back * t * 3.).cos();
        let fold = side * r * (3.5 + 3. * round + 0.6 * ribs);
        let p = root + axis * span + across * fold + Vec3::Y * (height as f32 * t);
        let rim = ((back - 0.58 + 0.19 * lobes) * 4.).clamp(0., 1.);
        let band = (1. - (t.abs() - 0.71).abs() * 11.).max(0.) * 0.48;
        (p, skin.lerp(trim, rim.max(band)) * (0.92 + 0.08 * ribs))
    });
}

/// The first spine lifts the sail sharply. Each following ray trails
/// farther back and the membrane falls away in shallow scallops.
fn sail(
    m: &mut Model,
    joint: usize,
    colors: [usize; 2],
    base: Point,
    end: Point,
    height: i32,
    rays: i32,
) {
    let [skin, trim] = colors.map(|i| m.pigment(i));
    let from = point(base);
    let to = point(end);
    let side = Vec3::Y.cross(to - from).normalize();
    m.surface(joint, "dorsal sail", [20, 40], |row, theta| {
        let t = row as f32 / 40.;
        let r = (PI * t).sin().max(0.).powf(0.58);
        let (flank, up) = theta.sin_cos();
        let spine = (TAU * rays as f32 * t).cos();
        let rise = r * height as f32 * (1.32 - 0.75 * t) * (0.47 + 0.53 * up);
        let p = from.lerp(to, t)
            + Vec3::Y * (rise * (0.94 + 0.06 * spine))
            + side * (r * flank * (5.5 - 2.4 * up + spine))
            + Vec3::NEG_Z * rise * 0.42;
        let edge = ((up - 0.61) * 3.).clamp(0., 1.);
        (p, skin.lerp(trim, edge.max(spine.max(0.) * 0.38)))
    });
}


fn jiglet(m:&mut Model) {
    super::jiglet_authored::append(m,"jiglet");
    eyes(m,[46,33],12,9);
    mouth(m,LIGHT,[35,47],8,17,3);
    for (s,joint) in FINS {m.hinge(joint,[s*19,36,3]);}
    m.tail_pivots([4,42,-19],[32,45,-49]);
}

fn lure(m: &mut Model, stage: i32) {
    if stage > 1 {
        let species = if stage == 2 { "trollure" } else { "crappeller" };
        m.eye_joints(HEAD, 46, 8);
        m.jaw([0, 35, 30]);
        // Original pectoral fin pivot derived from the original native source.
        for (s, joint) in FINS {
            let x = if stage == 2 { 21 } else { 23 };
            let y = if stage == 2 { 35 } else { 34 };
            m.hinge(joint, [s*x, y, 3]);
        }
        m.hinge(CREST, [0, 58, 3]);
        m.tail_pivots([4, 42, -19], [32, 45, -49]);
        super::super::starter_sculpts::append(m, species);
        return;
    }
    let depth = 18 + 5 * stage;
    let height = 11 + 6 * stage;
    let [dark, gold, white] = [DARK, LIGHT, WHITE].map(|i| m.pigment(i));
    mantle(m, BODY, [0, 43, 0], [depth, height, 22 + stage * 8], |p| {
        let saddle = (p.y + 0.24 * (p.z * 9.).sin() - 0.64) * 7.;
        let flash = (p.y - 0.32 * p.z).abs();
        let stripe = ((0.17 - flash) * 8.).clamp(0., 1.);
        dark.lerp(gold, saddle.clamp(0., 1.).max(stripe * 0.76))
    });
    mantle(m, HEAD, [0, 43, 17], [depth - 1, height - 1, 23], |p| {
        let back = ((p.y - 0.46 - 0.32 * p.x.abs()) * 5.).clamp(0., 1.);
        let chin = ((-p.y - 0.37) * 6.).clamp(0., 1.);
        gold.lerp(white, back).lerp(dark, chin)
    });
    eyes(m, [46, 33], 10 + stage * 2, 9);
    m.taper(HEAD, LIGHT, [0, 39, 31], [0, 39, 44 + 3 * stage], 8, 2);
    mouth(m, LIGHT, [35, 44 + 3 * stage], 7 + stage, 14 + 3 * stage, 3);
    gills(m, [LIGHT, DARK], [depth - 1, 43, 13], 9 + 3 * stage);
    for (s, joint) in FINS {
        let end = [s * (40 + stage * 8), 24 - stage * 4, -8];
        let base = [s * 10, 41, 7];
        fin(m, joint, [LIGHT, DARK], base, end, 11 + stage);
        if stage > 1 {
            m.ball(
                joint,
                LIGHT,
                [s * (19 + stage * 6), 28 - stage, -1],
                [4, 4, 3],
            );
            m.ball(BODY, LIGHT, [s * (depth - 3), 46, -11], [4, 7, 7]);
        }
        if stage == 3 {
            m.tilt(BODY, LIGHT, [s * 21, 55, -24], [6, 13, 7], [28, 0, 0]);
            m.leaf(BODY, LIGHT, [s * 12, 61, 9], [s * 6, 53, -32], 11, 6);
            m.leaf(BODY, LIGHT, [s * 30, 55, 5], [s * 25, 31, -26], 5, 6);
        }
    }
    if stage > 1 {
        m.hinge(CREST, [0, 58, 3]);
        let crown = 65 + 6 * stage;
        m.taper(CREST, DARK, [0, 54, 3], [0, crown, 0], 6, 4);
        m.tilt(
            CREST,
            LIGHT,
            [0, crown, 0],
            [16 + stage * 5, 9, 15],
            [0, 0, 23],
        );
        m.tilt(
            CREST,
            DARK,
            [0, crown + 4, 1],
            [11 + stage * 5, 6, 13],
            [0, 0, 23],
        );
        m.ball(CREST, WHITE, [-4, crown + 7, 10], [4, 3, 4]);
    }
    let ring_y = 52 + stage * 5;
    sweep(
        m,
        HEAD,
        Vec3::Z,
        26,
        |t| {
            let (x, y) = ((t - 0.5) * 5.1).sin_cos();
            Vec3::new(6.5 * x, ring_y as f32 + 4. + 8. * y, 24. - y)
        },
        |_, z| (2.8, gold.lerp(white, 0.56 * z.max(0.))),
    );
    m.tail_pivots([4, 42, -19], [32, 45, -49]);
    sweep(
        m,
        RIGHT,
        Vec3::Y,
        30,
        |t| Vec3::new(35. * t, 42. + 3. * t, -13. - 39. * t),
        |t, z| {
            let reflection = ((z - 0.53) * 3.).clamp(0., 1.);
            let wraps = ((t * TAU * 3.).cos() * 2.).clamp(0., 1.);
            (
                13. - 9. * t,
                dark.lerp(gold, wraps).lerp(white, reflection * 0.54),
            )
        },
    );
    m.ball(RIGHT, LIGHT, [30, 45, -47], [8; 3]);
    for i in 0..stage {
        let delta = [0, 1, -1][i as usize];
        let height = 46 + delta * 16;
        let bend = point([57, height, -62]);
        m.taper(RIGHT_TIP, DARK, [32, 45, -49], [58, height, -63], 4, 3);
        sweep(
            m,
            RIGHT_TIP,
            Vec3::Z,
            18,
            |t| {
                let (x, y) = (t * 2.54).sin_cos();
                bend + Vec3::new(14. * x, 12. * (1. - y), -5. * x)
            },
            |_, z| (3., dark.lerp(white, 0.22 * z.max(0.))),
        );
        m.taper(
            RIGHT_TIP,
            WHITE,
            [67, height + 18, -63],
            [55, height + 23, -55],
            4,
            0,
        );
        m.taper(
            RIGHT_TIP,
            DARK,
            [62, height + 20, -60],
            [65, height + 13, -61],
            3,
            0,
        );
    }
}

fn whitefish(m: &mut Model, adult: bool) {
    super::whitefish_authored::append(m, if adult { "brinebraze" } else { "cinderfin" });
    eyes(m,[46,48],18,9);
    mouth(m,WHITE,[34,63],if adult {21}else{17},19,if adult {-2}else{3});
    for (s,joint) in FINS {
        m.brow([s*17,57,48],WHITE,[14,4,8],if adult {24*s}else{15*s});
        m.hinge(joint,[s*24,34,4]);
    }
    if adult {m.tail_pivots([9,45,-34],[34,54,-65]);}
    else {m.tail_pivots([8,45,-21],[26,46,-43]);}
}

fn sturgeon(m: &mut Model, adult: bool) {
    let length = if adult { 54 } else { 38 };
    let name = if adult { "barbelisk" } else { "scutlet" };
    // Actual sturgeon shape: flattened continuous long snout, tapered
    // body, four sensory barbels and a genuine unequal tail. The existing
    // swimming fins and caudal hinge ownership remain authoritative.
    m.tail_pivots([7, 40, -length / 2 - 9], [29, 45, -length - 22]);
    super::super::starter_sculpts::append(m, name);
    let mouth_start = m.mesh.positions.len();
    mouth(m, LIGHT, [28, 68], 16, 23, 2);
    if adult {
        // Mature sturgeon feeds with a shallow ventral mouth beneath
        // the shovel. Seat the actual existing jaw surface around its
        // original native pivot, rather than an open catfish smile.
        let pivot = Vec3::new(0., 28., 45.);
        let scale = Vec3::new(0.74, 0.52, 0.82);
        for i in mouth_start..m.mesh.positions.len() {
            let p = Vec3::from_array(m.mesh.positions[i]);
            let mut q = pivot + (p-pivot)*scale;
            // Raise only the forward lip into the lower shovel; the
            // physical jaw pivot stays put and no isolated mouth floats.
            let incline = 4.5/23.;
            q.y += incline*(p.z-pivot.z);
            m.mesh.positions[i] = q.to_array();
            let n = Vec3::from_array(m.mesh.normals[i])/scale;
            m.mesh.normals[i] = Vec3::new(n.x,n.y,n.z-incline*n.y/scale.z).normalize().to_array();
        }
    }
    gills(m, [LIGHT, DARK], [22, 38, 28], if adult { 17 } else { 14 });
    if adult {
        // Articulated blade fins start inside the armored shoulder.
        for (side, joint) in FINS { m.hinge(joint, [side * 14, 38, 22]); }
        // The original adult is a lateral-eyed armored sturgeon.
        // Mount the same live native gaze in each actual orbital side,
        // keeping both existing eye track radius and head envelope.
        use bevy::prelude::Quat;
        let first = m.mesh.positions.len();
        m.pair(HEAD, DARK, [16, 48, 45], [6, 5, 7]);
        eyes(m, [48, 51], 16, 6);
        let scale = Vec3::new(0.76, 1., 0.62);
        for side in [-1., 1.] {
            let old_center = Vec3::new(side*16., 48., 51.);
            let yaw = Quat::from_rotation_y(side*62_f32.to_radians());
            let transform = |p: Vec3| yaw*((p-old_center)*scale);
            let extent = m.mesh.positions[first..].iter()
                .filter(|p| p[0]*side>0.).map(|&p| transform(Vec3::from_array(p)).x*side)
                .fold(f32::NEG_INFINITY, f32::max);
            let center = Vec3::new(side*(22.9-extent),48.,46.);
            for i in first..m.mesh.positions.len() {
                let p=Vec3::from_array(m.mesh.positions[i]);
                if p.x*side <= 0. { continue; }
                m.mesh.positions[i]=(center+transform(p)).to_array();
                m.mesh.normals[i]=(yaw*(Vec3::from_array(m.mesh.normals[i])/scale)).normalize().to_array();
            }
        }
    } else {
        m.pair(HEAD, DARK, [16, 48, 45], [7, 8, 8]);
        eyes(m, [48, 51], 16, 7);
    }
}

fn paddlefish(m: &mut Model, adult: bool) {
    super::paddlefish_authored::append(m, if adult { "paddarray" } else { "pinglet" });
    // The original live eye and jaw controller remains on the new skull.
    eyes(m,[56,50],17,9);
    mouth(m,LIGHT,[27,58],if adult {19}else{14},17,3);
    for (s,joint) in FINS {m.hinge(joint,[s*19,35,-1]);}
    m.tail_pivots([8,47,-34],[28,53,-60]);
}

/// A juvenile trout has lateral, shallow eye lenses, not forward-facing
/// spherical doll eyes. Retain the original eyelid/pupil meshes and
/// blink/gaze line, but mount each actual closed surface in its cheek.
fn rillbow_eyes(m: &mut Model) {
    use bevy::prelude::Quat;
    let first = m.mesh.positions.len();
    let (lid,_) = m.eye_joints(HEAD,50,9);
    m.pair(lid,DARK,[19,50,54],[10,11,9]);
    let dark=m.pigment(DARK);
    let pale=m.pigment(WHITE);
    // A thin pale reflection on the seated orbital rim, not an exposed
    // white eyeball. The native iris/pupil and both catchlights remain.
    for i in first..m.mesh.positions.len() {
        let p=Vec3::from_array(m.mesh.positions[i]);
        let glint=((p.y-51.)/5.).clamp(0.,1.)*((p.z-55.)/5.).clamp(0.,1.);
        m.mesh.colors[i]=dark.lerp(pale,0.65*glint).extend(1.).to_array();
    }
    m.eyes(HEAD,[0,50,62],19,9);
    let scale = Vec3::new(0.78,0.76,0.42);
    // The original eye+head envelope is 58 source units wide. Preserve
    // that physical extent and the actual neck anchor while seating the
    // lateral optics farther back, with a shallower projecting lens.
    for side in [-1.,1.] {
        let old_center = Vec3::new(side*19.,50.,54.);
        let yaw = Quat::from_rotation_y(side*70_f32.to_radians());
        let transform = |p:Vec3| yaw*((p-old_center)*scale);
        let outer = m.mesh.positions[first..].iter()
            .filter(|p|p[0]*side>0.)
            .map(|&p| transform(Vec3::from_array(p)).x*side)
            .fold(f32::NEG_INFINITY,f32::max);
        let center = Vec3::new(side*(29.-outer),50.,48.);
        for i in first..m.mesh.positions.len() {
            let p=Vec3::from_array(m.mesh.positions[i]);
            if p.x*side<=0. {continue}
            m.mesh.positions[i]=(center+transform(p)).to_array();
            m.mesh.normals[i]=(yaw*(Vec3::from_array(m.mesh.normals[i])/scale)).normalize().to_array();
        }
    }
}

fn trout(m: &mut Model, adult: bool) {
    super::trout_authored::append(m, if adult { "torrout" } else { "rillbow" });
    // Keep both evolved/native eye tracks, jaw and fin hinges unchanged.
    // Only the juvenile's visible optics and short upper snout differ.
    if adult {
        // Mature trout's lateral eyes remain live, but seat their
        // narrow lenses against the real recessed cheek and preserve
        // the original 58-unit head+eye envelope.
        use bevy::prelude::Quat;
        let first=m.mesh.positions.len();
        let (lid,_)=m.eye_joints(HEAD,50,9);
        m.pair(lid,DARK,[19,50,54],[10,11,9]);
        let dark=m.pigment(DARK);
        let pale=m.pigment(WHITE);
        for i in first..m.mesh.positions.len() {
            let p=Vec3::from_array(m.mesh.positions[i]);
            let glint=((p.y-50.)/5.).clamp(0.,1.)*((p.z-55.)/5.).clamp(0.,1.);
            m.mesh.colors[i]=dark.lerp(pale,0.24+0.76*glint).extend(1.).to_array();
        }
        m.eyes(HEAD,[0,50,62],19,9);
        let scale=Vec3::new(0.82,0.79,0.44);
        for side in [-1.,1.] {
            let old=Vec3::new(side*19.,50.,54.);
            let yaw=Quat::from_rotation_y(side*64_f32.to_radians());
            let outer=m.mesh.positions[first..].iter().filter(|p|p[0]*side>0.)
                .map(|&p|(yaw*((Vec3::from_array(p)-old)*scale)).x*side)
                .fold(f32::NEG_INFINITY,f32::max);
            let center=Vec3::new(side*(29.-outer),50.,56.5);
            for i in first..m.mesh.positions.len() {
                let p=Vec3::from_array(m.mesh.positions[i]);
                if p.x*side<=0. {continue;}
                m.mesh.positions[i]=(center+yaw*((p-old)*scale)).to_array();
                m.mesh.normals[i]=(yaw*(Vec3::from_array(m.mesh.normals[i])/scale)).normalize().to_array();
            }
        }
    } else {
        rillbow_eyes(m);
    }
    mouth(m, if adult { WHITE } else { LIGHT }, [35, 66], if adult { 20 } else { 16 }, 21, if adult { -4 } else { 1 });
    m.pair(HEAD, DARK, [8, 44, 61], [2, 2, 3]);
    for (side, joint) in FINS {
        m.hinge(joint, [side * 20, 39, 13]);
    }
    m.tail_pivots([13, 52, -20], [49, 75, -52]);
}

fn burbot(m: &mut Model, adult: bool) {
    super::burbot_authored::append(m, if adult { "latchusk" } else { "keypout" });
    if adult {
        // A mature burbot has a narrow lateral orbital rim embedded in
        // its broad cheek, not two exposed forward-facing white globes.
        // Keep the same reactive eye line, pupil/blink tracks and owners.
        use bevy::prelude::Quat;
        let first=m.mesh.positions.len();
        let (lid,_)=m.eye_joints(HEAD,53,8);
        m.pair(lid,DARK,[22,53,61],[9,10,8]);
        let dark=m.pigment(DARK);
        let pale=m.pigment(WHITE);
        for i in first..m.mesh.positions.len() {
            let p=Vec3::from_array(m.mesh.positions[i]);
            let glint=((p.y-52.)/5.).clamp(0.,1.)*((p.z-62.)/5.).clamp(0.,1.);
            m.mesh.colors[i]=dark.lerp(pale,0.22+0.78*glint).extend(1.).to_array();
        }
        m.eyes(HEAD,[0,53,68],22,8);
        let scale=Vec3::new(0.84,0.76,0.47);
        for side in [-1.,1.] {
            let old=Vec3::new(side*22.,53.,61.);
            let center=Vec3::new(side*29.8,53.,61.);
            let yaw=Quat::from_rotation_y(side*63_f32.to_radians());
            for i in first..m.mesh.positions.len() {
                let p=Vec3::from_array(m.mesh.positions[i]);
                if p.x*side<=0. {continue;}
                m.mesh.positions[i]=(center+yaw*((p-old)*scale)).to_array();
                m.mesh.normals[i]=(yaw*(Vec3::from_array(m.mesh.normals[i])/scale)).normalize().to_array();
            }
        }
    } else {
        eyes(m,[53,61],22,9);
    }
    mouth(m,LIGHT,[42,76],if adult {26}else{21},21,-3);
    // The authored barbel is skinned directly to this original jaw hinge.
    for (s,joint) in FINS {m.hinge(joint,[s*21,39,22]);}
    m.tail_pivots([10,50,-23],[47,38,-53]);
}

/// Long source-authentic northern pike; native eye/jaw/fin/tail joints remain.
fn pike(m: &mut Model, stage: i32) {
    let (species,spacing,size,width) = if stage == 1 { ("pikeling",12,6,18) } else { ("pikeman",16,7,24) };
    super::pike_authored::append(m,species);
    m.jaw([0,33,44]);
    gills(m,[LIGHT,DARK],[width-3,43,26],13+2*stage);
    eyes(m,[52,51],spacing,size);
    for (s,joint) in FINS {
        m.brow([s*spacing,59,52],if stage==1 {DARK} else {LIGHT},[8,3,5],s*19);
        m.hinge(joint,[s*(width-7),37,12]);
    }
    m.tail_pivots([0,43,-46],[18,49,-89]);
}

/// A broad pressure muzzle, layered opercula, and real independent recoil fins.
fn musketunge(m: &mut Model) {
    use crate::regional_species::{LEFT_BROW, RIGHT_BROW};
    super::pike_authored::append(m, "musketunge");
    append_musketunge_carapace(m);
    m.jaw([0,34,47]);
    m.eye_joints(HEAD,58,9);
    m.hinge(LEFT_BROW,[-23,63,76]);
    m.hinge(RIGHT_BROW,[23,63,76]);
    for (s,joint) in FINS {
        m.hinge(joint,[s*25,38,20]);
    }
    m.tail_pivots([0,43,-46],[18,49,-89]);
}

#[derive(serde::Deserialize)]
struct Carapace {
    schema: u8,
    parts: Vec<CarapacePart>,
}

#[derive(serde::Deserialize)]
struct CarapacePart {
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

fn append_musketunge_carapace(m: &mut Model) {
    let asset: Carapace = serde_json::from_str(include_str!(
        "../../../models/northstar_species/musketunge-carapace.json"
    ))
    .expect("authored Musketunge surface");
    assert_eq!(asset.schema, 1);
    assert_eq!(asset.parts.len(), 12);
    for part in asset.parts {
        let joint = match part.joint.as_str() {
            "body" => BODY,
            "foot_left" => LEFT_FOOT,
            "foot_right" => RIGHT_FOOT,
            _ => panic!("unknown Musketunge skin attachment"),
        };
        let n = part.positions.len();
        assert_eq!(part.normals.len(), n);
        assert_eq!(part.pigments.len(), n);
        assert_eq!(part.indices.len(), 6 * (n - 2), "closed sculpt");
        assert!(part.indices.iter().all(|&i| (i as usize) < n));
        assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(part.positions);
        m.mesh.normals.extend(
            part.normals
                .into_iter()
                .map(|n| Vec3::from_array(n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(part.pigments.into_iter().map(|w| {
            let w = Vec3::from_array(w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(joint, n));
        m.mesh
            .indices
            .extend(part.indices.into_iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{joint}/{}-{}", part.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}

#[cfg(test)]
mod musketunge_shape_tests {
    use super::*;
    use crate::regional_mesh::Gaze;

    #[test]
    fn musketunge_actual_rib_roots_and_open_pressure_inlet_preserve_current_pike_art() {
        let mut m=Model::new([[255;3],[164,189,205],[74,82,65],[0;3]],Gaze::for_species("musketunge"));
        assert!(sculpt(&mut m,"musketunge"));
        let trunk=m.parts.iter().find(|p|p.name.contains("/long lateral line trunk-")).unwrap();
        let chambers:Vec<_>=m.parts.iter().filter(|p|p.name.contains("/pressure chamber-")).collect();
        let inside=|part:&crate::species_rig::Anatomy,v:[f32;3]| {
            let q=Vec3::from_array(v);let d=Vec3::new(0.214,0.955,0.24).normalize();
            let mut hit=0;
            for t in m.mesh.indices[part.indices.clone()].chunks_exact(3) {
                let [a,b,c]=[t[0],t[1],t[2]].map(|i|Vec3::from_array(m.mesh.positions[i as usize]));
                let u=b-a;let v=c-a;let h=d.cross(v);let det=u.dot(h);
                if det.abs()<1e-6 {continue;}
                let s=q-a;let x=s.dot(h)/det;let y=d.dot(s.cross(u))/det;let t=v.dot(s.cross(u))/det;
                if x>0.&&y>0.&&x+y<1.&&t>1e-5 {hit+=1;}
            }
            hit%2==1
        };
        for rib in m.parts.iter().filter(|p|p.name.contains("/segmented armor rib-")) {
            let contact=m.mesh.positions[rib.vertices.clone()].iter().filter(|&&v|
                inside(trunk,v)||chambers.iter().any(|t|inside(t,v))).count();
            assert!(contact>150,"actual rib must remain integrated into living chamber: {contact}");
        }
        let mouth=m.parts.iter().find(|p|p.name.contains("/pressure mouth-")).unwrap();
        let y=m.mesh.positions[mouth.vertices.clone()].iter().map(|p|p[1]);
        let lo=y.clone().fold(f32::INFINITY,f32::min);
        let hi=y.fold(f32::NEG_INFINITY,f32::max);
        assert!(hi-lo>13.5);
        assert!(m.mesh.positions[mouth.vertices.clone()].iter().zip(&m.mesh.colors[mouth.vertices.clone()])
            .any(|(p,w)|p[1]<31. && w[0]>0.35));
    }

    #[test]
    fn musketunge_has_two_ribbed_pressure_chambers_open_muzzle_and_recoil_fins() {
        let mut m = Model::new(
            [[255; 3], [74, 181, 255], [74, 57, 165], [0; 3]],
            Gaze::for_species("musketunge"),
        );
        assert!(sculpt(&mut m, "musketunge"));
        for (label, n) in [
            ("pressure chamber", 2),
            ("segmented armor rib", 6),
            ("pressure mouth", 1),
            ("recoil fin", 2),
            ("hinged pressure gill", 2),
            ("upper forked tail lobe", 1),
            ("lower forked tail lobe", 1),
        ] {
            assert_eq!(
                m.parts
                    .iter()
                    .filter(|p| p.name.contains(&format!("/{label}-")))
                    .count(),
                n
            );
        }
        let mouth = m
            .parts
            .iter()
            .find(|p| p.name.contains("/pressure mouth-"))
            .unwrap();
        let depth = m.mesh.positions[mouth.vertices.clone()]
            .iter()
            .map(|p| p[2])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), z| {
                (lo.min(z), hi.max(z))
            });
        assert!(depth.1 - depth.0 > 30.);
        let width = m.mesh.positions[mouth.vertices.clone()].iter()
            .map(|p| p[0].abs()).fold(0., f32::max) * 2.;
        assert!(width > 38., "pressure muzzle must remain broad");
        for label in ["pressure eye sclera ", "pressure eye pupil ", "pressure eye glint "] {
            assert_eq!(m.parts.iter().filter(|p| p.name.contains(label)).count(), 2);
        }
        for chamber in m.parts.iter().filter(|p| p.name.contains("/pressure chamber-")) {
            assert!(m.mesh.positions[chamber.vertices.clone()].iter().all(|p| p[0].abs() < 34.));
        }

        m.finish();
        assert!(m.mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }
}
