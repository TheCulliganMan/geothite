//! Skirts and split coat tails. Each half follows the corresponding thigh,
//! with a soft transition back to the hip along the centre of each pleat.
use super::{Bodice, Cut, Design, Figure, GOLD, HIPS, Mark, PlayerBottoms, Stitch, bind, shade, v};
use std::f32::consts::TAU;

// Fit the cloth across the front of each thigh without pulling the center
// pleat sideways. Use the same panel coordinates on the lining and trim.
fn knee_panel(sin: f32, cos: f32) -> f32 {
    let ease = |x: f32| {
        let t = x.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    ease(sin.abs() / 0.32) * ease((cos - 0.12) / 0.52)
}

pub(super) fn build(m: &mut Figure, d: &Design, b: &Bodice, bottoms: Option<PlayerBottoms>) {
    let skirt = d.cut == Cut::Skirt || bottoms == Some(PlayerBottoms::Skirt);
    let gown = matches!(d.cut, Cut::Dress | Cut::Robe);
    let coat = matches!(d.cut, Cut::Coat | Cut::Peacoat | Cut::Formal | Cut::Tunic);
    if !(skirt || gown || coat) {
        return;
    }
    let voss = d.source == "mn_portrait_ice_enforcer";
    let flare = match d.cut {
        Cut::Dress => 0.664,
        Cut::Robe => 0.612,
        Cut::Formal => 0.696,
        Cut::Coat => 0.623,
        Cut::Peacoat if voss => 0.575,
        Cut::Peacoat => 0.538,
        _ if skirt => 0.594,
        _ => 0.526,
    };
    let base = match d.cut {
        Cut::Robe => 0.429,
        Cut::Dress => 0.819,
        Cut::Formal => 0.813,
        Cut::Tunic => 1.079,
        Cut::Coat => 0.89,
        Cut::Peacoat if voss => 0.68,
        _ => 0.968,
    };
    let split = coat && (d.cut != Cut::Peacoat || voss);
    let paint = if skirt { d.bottom } else { d.top };
    let lining = match d.source {
        "mn_leader_brannic" => 0x992540,
        "mn_elite_halden" => 0xffd291,
        _ => shade(paint, 0.612),
    };
    let border = if d.cut == Cut::Robe || d.mark == Mark::Cape {
        GOLD
    } else if skirt || d.cut == Cut::Dress {
        d.trim
    } else {
        shade(paint, 0.683)
    };
    let (w, z, p) = b.at(1.52);
    let steps = [0., 0.034, 0.069, 0.131, 0.344, 0.671, 0.881, 1.];
    let arc = if skirt || gown { 64 } else { 48 };
    let long = d.cut == Cut::Formal || d.cut == Cut::Robe;
    let point = |i: usize, j: usize, inside: bool| {
        let t = steps[j];
        let drop = 1. - t;
        let angle = if voss { 0.012 + drop * 0.095 } else if split { 0.066 + drop * 0.304 } else { 0. };
        let a = angle + (TAU - 2. * angle) * i as f32 / arc as f32;
        let (sin, cos) = a.sin_cos();
        let knee = if skirt || d.cut == Cut::Dress {
            knee_panel(sin, cos)
        } else {
            0.
        };
        let pleat = (a * if skirt {
            16.
        } else if gown {
            12.
        } else {
            8.
        })
        .cos();
        let fold = drop * pleat * if skirt { 0.044 } else { 0.024 };
        let wave = if long {
            0.067 * (a * 4.).sin() + 0.026 * pleat
        } else {
            0.017 * pleat
        };
        let tail = if split {
            (0.5 - 0.5 * cos) * if long { 0.326 } else { 0.137 }
        } else {
            0.
        };
        // Tuck the top ring under the raised waistband. The outer fabric
        // and its lining share the belt's weights at the seam.
        let waist = if skirt || gown { 1.589 } else { 1.54 };
        let y = (base + wave - tail) * drop + waist * t;
        let tuck = if (skirt || gown) && j + 1 == steps.len() {
            0.026
        } else {
            0.
        };
        let layer = if inside { -0.014 } else { 0. } - tuck;
        let x = sin * (w + 0.039 + (flare - w - 0.039) * drop + fold + layer)
            + if d.source == "mn_elite_halden" {
                0.286 * drop * drop + 0.242 * sin * drop
            } else {
                0.
            };
        let depth = z
            + 0.036
            + drop
                * (if long {
                    0.218
                } else if coat {
                    0.151
                } else {
                    0.096
                })
            + fold
            + layer;
        // Leave room over the thigh, where the fabric must clear both
        // the bent joint and the transition to the stationary waistband.
        let ease = knee * drop * (0.223 - 0.136 * drop);
        let center = p - 0.036 * drop - tail * 0.47 + ease;
        let color = if inside {
            lining
        } else if (1..=2).contains(&j) || split && (i <= 1 || i + 1 >= arc) {
            border
        } else {
            paint
        };
        let leg = if sin >= 0. { 11 } else { 14 };
        let drape = (drop * 0.854) * (sin.abs() * 2.82).min(1.) * (0.865 + 0.132 * cos);
        // Keep tension along the whole front seam. Rotating the fabric
        // above the hip with the thigh folds it through the waistband.
        let lift = drop * (0.55 + 0.20 * drop);
        let follow = drape + (lift - drape) * knee;
        let point = v(x, y, center + cos * depth);
        let stitch = if tuck > 0. {
            let (a, b, weight) = bind(y);
            Stitch::new(point, a, color).blend(b, weight)
        } else {
            Stitch::new(point, HIPS, color).blend(leg, follow)
        };
        stitch.lit(0.916 + pleat * drop * 0.165)
    };
    for inside in [false, true] {
        m.fabric(arc, steps.len() - 1, inside, |i, j| point(i, j, inside));
    }
    m.fabric(arc, 1, false, |i, j| point(i, 0, j == 0));
    if split {
        for i in [0, arc] {
            m.fabric(1, steps.len() - 1, i == arc, |k, j| point(i, j, k == 0));
        }
    }
    if d.source == "mn_resident_kimono_girl" {
        for s in [-1., 1.] {
            for j in 0..5 {
                let a = j as f32 * TAU / 5.;
                m.oval(
                    HIPS,
                    d.trim,
                    v(
                        (0.263 + a.sin() * 0.048) * s,
                        1.211 + a.cos() * 0.048,
                        0.359,
                    ),
                    v(0.036, 0.033, 0.015),
                );
            }
            m.oval(
                HIPS,
                GOLD,
                v(0.263 * s, 1.211, 0.376),
                v(0.037, 0.039, 0.014),
            );
        }
    }
}
