//! Occupation equipment for the hand-inked road cast. Each prop is weighted
//! to torso/hips/head, so walking, turning and a trainer's battle cues keep
//! the original locomotion rig. No prop changes field collision.
use super::super::designs::Design;
use super::super::surface::{CHEST as C, Figure, HEAD as H, HIPS as B, SHOULDERS as S};
use bevy::math::{Quat, vec3 as v};

fn cook(m: &mut Figure, d: &Design) {
    // Canvas apron with a fitted bib, working pocket and hip-level skillet.
    let canvas = 0xf2d6a1;
    let hem = 0xcaa26b;
    let iron = 0x424452;
    for side in [-1., 1.] {
        m.line(
            S,
            hem,
            v(side * 0.17, 2.43, 0.22),
            v(side * 0.18, 2.22, 0.32),
            0.035,
        );
        m.line(
            C,
            hem,
            v(side * 0.18, 2.22, 0.32),
            v(side * 0.12, 2.08, 0.38),
            0.035,
        );
    }
    m.block(C, canvas, v(0., 1.91, 0.34), v(0.245, 0.31, 0.033));
    m.block(B, canvas, v(0., 1.41, 0.30), v(0.30, 0.30, 0.038));
    m.block(B, hem, v(0., 1.63, 0.35), v(0.31, 0.034, 0.024));
    m.block(B, hem, v(0.08, 1.38, 0.346), v(0.135, 0.105, 0.018));
    m.block(B, canvas, v(0.08, 1.42, 0.365), v(0.12, 0.065, 0.015));
    m.oval(B, iron, v(-0.39, 1.34, 0.18), v(0.175, 0.18, 0.047));
    m.oval(B, 0x8992a1, v(-0.39, 1.34, 0.219), v(0.129, 0.134, 0.018));
    m.line(B, iron, v(-0.41, 1.49, 0.18), v(-0.50, 1.72, 0.18), 0.043);
    m.line(
        B,
        d.accent,
        v(-0.50, 1.70, 0.18),
        v(-0.51, 1.75, 0.18),
        0.047,
    );
}

fn binoculars(m: &mut Figure, body: u32) {
    for side in [-1., 1.] {
        m.line(
            S,
            0x332b31,
            v(side * 0.18, 2.42, 0.28),
            v(side * 0.10, 2.12, 0.40),
            0.017,
        );
        let x = side * 0.102;
        m.oval(C, body, v(x, 2.01, 0.386), v(0.081, 0.117, 0.091));
        m.line(C, body, v(x, 2.01, 0.413), v(x, 2.01, 0.487), 0.073);
        m.hoop(C, 0x6e7885, v(x, 2.01, 0.505), 0.066, 0.071, 0.015);
        m.oval(C, 0x315a72, v(x, 2.01, 0.506), v(0.053, 0.056, 0.015));
    }
    m.block(C, body, v(0., 2.01, 0.42), v(0.045, 0.045, 0.028));
}

fn belt_tool(m: &mut Figure, d: &Design, survey: bool) {
    // A compact ore sample case or a tool pouch. These are distinct from the
    // common character satchel and can stay attached during a battle.
    let c = if survey { 0x594d3a } else { 0x48424b };
    m.block(B, c, v(-0.36, 1.41, 0.13), v(0.135, 0.15, 0.10));
    m.block(B, 0xa1a9a9, v(-0.36, 1.52, 0.19), v(0.139, 0.025, 0.076));
    m.block(B, d.accent, v(-0.36, 1.41, 0.236), v(0.043, 0.038, 0.012));
    if survey {
        m.oval(B, 0x998574, v(-0.36, 1.52, 0.132), v(0.063, 0.055, 0.060));
        m.oval(B, 0xb67a45, v(-0.40, 1.54, 0.16), v(0.035, 0.036, 0.038));
    } else {
        m.line(
            B,
            0xa0a8aa,
            v(-0.39, 1.49, 0.18),
            v(-0.43, 1.71, 0.18),
            0.03,
        );
        m.turned(
            B,
            0x87939b,
            v(-0.43, 1.72, 0.18),
            v(0.053, 0.034, 0.022),
            Quat::from_rotation_z(0.48),
        );
    }
}

fn life_paddle(m: &mut Figure, d: &Design) {
    // A stowed canoe paddle gives the guide a recognizable silhouette without
    // locking the hands or swinging through other actors.
    let wood = 0xb98a58;
    m.line(
        C,
        0x655041,
        v(-0.33, 1.47, -0.34),
        v(0.32, 2.73, -0.35),
        0.036,
    );
    m.line(C, wood, v(-0.33, 1.46, -0.37), v(0.32, 2.77, -0.37), 0.026);
    m.turned(
        S,
        wood,
        v(0.37, 2.80, -0.37),
        v(0.078, 0.18, 0.026),
        Quat::from_rotation_z(-0.41),
    );
    m.block(S, d.accent, v(0.18, 2.36, -0.39), v(0.10, 0.027, 0.035));
}

fn beekeeper(m: &mut Figure) {
    // A lightly framed veil, rather than an opaque faceplate. The lower
    // face and eyes remain readable from the front and three-quarter view.
    let frame = 0x716542;
    for (y, radius) in [(3.57, 0.60), (2.92, 0.57)] {
        for i in 0..20 {
            let a = i as f32 * std::f32::consts::TAU / 20.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 20.;
            m.line(
                H,
                frame,
                v(a.cos() * radius, y, a.sin() * radius),
                v(b.cos() * radius, y, b.sin() * radius),
                0.012,
            );
        }
    }
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.;
        let x = angle.cos() * 0.59;
        let z = angle.sin() * 0.59;
        m.line(H, frame, v(x, 3.55, z), v(x * 0.95, 2.94, z * 0.95), 0.008);
    }
}

pub(super) fn build(m: &mut Figure, d: &Design) {
    match d.source {
        "mn_var_camp_cook" => cook(m, d),
        "mn_var_beekeeper" => beekeeper(m),
        "mn_var_canoe_guide" => life_paddle(m, d),
        "mn_var_night_naturalist"
        | "mn_var_field_ranger"
        | "mn_var_wildlife_ranger"
        | "mn_var_fire_lookout"
        | "mn_var_park_ranger"
        | "mn_var_backcountry_guide"
        | "mn_var_river_warden" => binoculars(m, 0x38454c),
        "mn_var_miner"
        | "mn_var_quarry_worker"
        | "mn_var_tunnel_engineer"
        | "mn_var_harbor_mechanic"
        | "mn_var_smelter" => belt_tool(m, d, false),
        "mn_var_ore_surveyor"
        | "mn_var_rockhound"
        | "mn_var_prospector"
        | "mn_var_fossil_researcher" => belt_tool(m, d, true),
        _ => {}
    }
}
