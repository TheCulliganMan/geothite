//! Occupation equipment for the hand-inked road cast. Each prop is weighted
//! to torso/hips/head, so walking, turning and a trainer's battle cues keep
//! the original locomotion rig. No prop changes field collision.
use super::super::designs::Design;
use super::super::surface::{CHEST as C, Figure, HEAD as H, HIPS as B, SHOULDERS as S, Stitch};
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

// At the Fair, food-stall owners need a readable occupation even when
// reduced to a forty-pixel figure. A tailored bib and pocket follow body
// contours; no oversized utensils or repeated camp cook frying pan.
fn vendor_apron(m: &mut Figure, d: &Design, baker: bool) {
    let cloth = if baker { 0xf7eed9 } else { d.trim };
    let edge = if baker { d.accent } else { d.top };
    for side in [-1., 1.] {
        m.line(
            S,
            cloth,
            v(side * 0.18, 2.38, 0.24),
            v(side * 0.15, 2.19, 0.32),
            0.032,
        );
        m.line(
            C,
            cloth,
            v(side * 0.15, 2.19, 0.32),
            v(side * 0.13, 2.04, 0.37),
            0.028,
        );
    }
    // Larger lower half reads above the counter, with apron strings tied
    // on the rear so the side and rear view retain the silhouette.
    m.block(C, cloth, v(0., 1.93, 0.35), v(0.22, 0.23, 0.032));
    m.block(B, cloth, v(0., 1.48, 0.31), v(0.31, 0.30, 0.04));
    m.block(B, edge, v(0., 1.68, 0.36), v(0.32, 0.032, 0.026));
    m.block(B, edge, v(0.075, 1.47, 0.37), v(0.16, 0.095, 0.015));
    m.block(B, cloth, v(0.075, 1.49, 0.39), v(0.143, 0.064, 0.013));
    for side in [-1., 1.] {
        m.line(
            B,
            edge,
            v(side * 0.3, 1.68, 0.29),
            v(side * 0.32, 1.68, -0.12),
            0.026,
        );
        m.line(
            B,
            edge,
            v(side * 0.32, 1.68, -0.12),
            v(0., 1.69, -0.27),
            0.026,
        );
        m.line(
            B,
            edge,
            v(0., 1.69, -0.27),
            v(side * 0.15, 1.55, -0.31),
            0.024,
        );
    }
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

// Stow the two Rochester specimens on the belt so both hands remain free.
fn fossil_sample(m: &mut Figure, d: &Design) {
    let center = v(-0.36, 1.56, 0.27);
    match d.source {
        "mn_var_fossil_researcher_silver" => {
            // Spire Fossil. The two overlapping chambers rake away from the hood.
            let turn = Quat::from_rotation_z(-0.43);
            m.oval(B, 0x54405b, center, v(0.097, 0.105, 0.037));
            for (y, w, h, tint) in [(0.065, 0.043, 0.061, 0xe3b883), (0., 0.078, 0.055, 0xc08752)] {
                let p = center + turn * v(0., y, 0.045);
                m.turned(B, tint, p, v(w, h, 0.019), turn);
                m.line(B, 0xffdc9f, p + turn * v(-w, -h, 0.018),
                    p + turn * v(w, -h, 0.018), 0.009);
            }
            for sign in [-1., 1.] {
                m.line(B, 0xecd09d, center + v(0., -0.043, 0.04),
                    center + v(0.064 * sign, -0.093, 0.044), 0.017);
            }
        }
        "mn_var_fossil_researcher_copper" => {
            // Lens Fossil. A single broad visor runs beneath three ridges.
            m.oval(B, 0x977149, center, v(0.112, 0.096, 0.043));
            m.oval(B, 0x1d485b, center + v(0., -0.017, 0.039), v(0.101, 0.041, 0.017));
            for i in [-1., 0., 1.] {
                m.line(B, 0xffc168, center + v(i * 0.06 - 0.012, 0.004, 0.059),
                    center + v(i * 0.044 + 0.016, 0.071 - i * i * 0.017, 0.047), 0.018);
            }
            for sign in [-1., 1.] {
                m.oval(B, 0xe0f4eb, center + v(0.063 * sign, -0.02, 0.055),
                    v(0.014, 0.013, 0.006));
            }
        }
        _=>{
            m.turned(B,0xc7a97e,center,v(0.103,0.110,0.031),Quat::from_rotation_z(-0.13));
            for j in 0..5 {
                let y=-0.047+j as f32*0.021;
                m.line(B,0x8b6749,center+v(-0.03,y,0.035),center+v(0.043,y+0.009,0.035),0.009);
            }
        }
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

fn beekeeper(m: &mut Figure, d: &Design) {
    // The veil is swept behind the ears and gathered below the brim.
    // Keep the front open even when the head turns independently of the pack.
    let folds = [
        (2.595, 0.435, 0.410, 0.012, 0x987143),
        (2.623, 0.495, 0.465, 0.016, d.accent),
        (2.653, 0.510, 0.485, 0.018, d.trim),
        (2.686, 0.505, 0.476, 0.017, 0xbd9862),
        (2.751, 0.578, 0.525, 0.035, 0xd1ba8d),
        (2.897, 0.633, 0.596, 0.043, d.trim),
        (3.144, 0.667, 0.618, 0.032, d.trim),
        (3.314, 0.666, 0.612, 0.018, 0xd1ba8d),
        (3.378, 0.665, 0.605, 0.009, 0xa68455),
    ];
    let seam = |i: usize, j: usize| {
        let (y, width, depth, tuck, color) = folds[j];
        let t = (i as f32 - 16.) / 16.;
        let angle = std::f32::consts::PI + t * (1.12 + 0.045 * j as f32);
        let (sn, cs) = angle.sin_cos();
        let ripple = (t * 8. * std::f32::consts::PI + 0.14 * j as f32).cos();
        let drape = (1. - t * t) * 0.046;
        let p = v(
            sn * (width + tuck * ripple),
            y - drape,
            cs * (depth + tuck * ripple),
        );
        (p, color)
    };
    m.fabric(32, folds.len() - 1, false, |i, j| {
        let (p, color) = seam(i, j);
        Stitch::new(p, H, color)
    });
    for edge in [0, 32] {
        for j in 1..folds.len() {
            m.line(H, d.trim, seam(edge, j - 1).0, seam(edge, j).0, 0.019);
        }
        let tab = seam(edge, 7).0;
        m.oval(H, d.accent, tab, v(0.037, 0.046, 0.035));
    }
}

pub(super) fn build(m: &mut Figure, d: &Design) {
    if d.source == "mn_portrait_gentleman_wardrobe_faye" {
        // Slim, brass-clipped judging clipboard stowed at the hip; weighted
        // to the hips so the ordinary walking cycle can remain unchanged.
        m.block(B,0x78563c,v(-0.39,1.49,0.18),v(0.13,0.21,0.035));
        m.block(B,0xf3e6c5,v(-0.39,1.49,0.22),v(0.114,0.184,0.012));
        m.block(B,0x886b47,v(-0.39,1.68,0.23),v(0.047,0.024,0.014));
        for y in [1.56,1.50,1.44] {
            m.line(B,0xb39873,v(-0.46,y,0.234),v(-0.32,y,0.234),0.008);
        }
    }
    match d.semantic_source() {
        "mn_var_camp_cook" => {
            if !super::super::occupation_authored::cook(m, d) {
                cook(m, d);
            }
        }
        "mn_local_baker" => vendor_apron(m, d, true),
        "mn_local_snack_vendor" => vendor_apron(m, d, false),
        "mn_var_beekeeper" => beekeeper(m, d),
        "mn_var_canoe_guide" => life_paddle(m, d),
        "mn_var_night_naturalist"
        | "mn_var_field_ranger"
        | "mn_var_wildlife_ranger"
        | "mn_var_fire_lookout"
        | "mn_var_park_ranger"
        | "mn_var_backcountry_guide"
        | "mn_var_river_warden" => {
            if !super::super::occupation_authored::ranger(m, d) {
                binoculars(m, 0x38454c);
            }
        }
        "mn_var_miner"
        | "mn_var_quarry_worker"
        | "mn_var_tunnel_engineer"
        | "mn_var_harbor_mechanic"
        | "mn_var_smelter" => belt_tool(m, d, false),
        "mn_var_ore_surveyor"
        | "mn_var_rockhound"
        | "mn_var_prospector" => belt_tool(m,d,true),
        "mn_var_fossil_researcher" | "mn_var_fossil_researcher_silver"
        | "mn_var_fossil_researcher_copper" => {
            belt_tool(m,d,true);
            fossil_sample(m,d);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::northstar_people::Model;

    #[test]
    fn fair_vendor_wardrobes_retain_weighted_aprons() {
        for key in [
            "mn_local_baker",
            "mn_local_baker_wardrobe_gray",
            "mn_local_snack_vendor",
            "mn_local_snack_vendor_wardrobe_deep",
        ] {
            let model = Model::find(key).unwrap();
            let mut apron = Figure::default();
            build(&mut apron, model.design());
            assert!(
                !apron.positions.is_empty(),
                "{key} lost its occupation prop"
            );
            assert_eq!(apron.joints.len(), apron.positions.len());
            assert_eq!(apron.weights.len(), apron.positions.len());
        }
        let spectator = Model::find("mn_local_spectator_wardrobe_gold").unwrap();
        let mut figure = Figure::default();
        build(&mut figure, spectator.design());
        assert!(figure.positions.is_empty());
    }
}
