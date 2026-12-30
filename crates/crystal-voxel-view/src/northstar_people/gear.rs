//! Recognizable field equipment. Attachment points stay clear of the wrists
//! so the same silhouette can run, ride or paddle without pinning either arm.
use super::clothes::{self, Bodice, GOLD, INK, WHITE};
use super::designs::{Cut, Design, Mark};
use super::detail::Layer;
use super::surface::{CHEST as C, Figure, HIPS as B, Ring, SHOULDERS as S, shade};
use bevy::math::{Quat, Vec3, vec3 as v};

#[path = "mantles.rs"]
mod mantles;
#[path = "trail_pack.rs"]
mod trail_pack;
#[path = "wardrobe_props.rs"]
mod wardrobe_props;
pub(super) fn cloak(m: &mut Figure, d: &Design) {
    mantles::build(m, d);
}
fn crossbody(m: &mut Figure, c: u32, r: f32, depth: f32) {
    let rings = [
        Ring::at(B, v(0.335, 1.421, depth - 0.042), r, 0.047),
        Ring::at(C, v(0.227, 1.583, depth + 0.018), r, 0.035).blend(B, 0.45),
        Ring::at(C, v(0.012, 1.911, depth + 0.068), r, 0.041),
        Ring::at(C, v(-0.146, 2.164, depth + 0.059), r, 0.035).blend(S, 0.5),
        Ring::at(S, v(-0.249, 2.344, depth + 0.012), r, 0.043),
        Ring::at(S, v(-0.279, 2.435, 0.163), r, 0.063),
        Ring::at(S, v(-0.28, 2.437, -0.19), r, 0.073),
    ];
    m.loft(c, Quat::IDENTITY, 10, 0.58, &rings);
}
fn bag(m: &mut Figure, d: &Design) {
    let c = if d.mark == Mark::Bag {
        d.accent
    } else if d.mark == Mark::Basket {
        0xd8a052
    } else {
        0x894422
    };
    crossbody(m, c, 0.047, 0.314);
    m.block(B, c, v(0.359, 1.318, 0.21), v(0.198, 0.207, 0.105));
    m.block(
        B,
        shade(c, 1.26),
        v(0.357, 1.422, 0.261),
        v(0.209, 0.092, 0.084),
    );
    m.block(B, GOLD, v(0.352, 1.337, 0.349), v(0.039, 0.05, 0.019));
    if d.mark == Mark::Basket {
        m.hoop(B, c, v(0.36, 1.48, 0.204), 0.161, 0.152, 0.024);
        for i in 0..4 {
            m.line(
                B,
                WHITE,
                v(0.198, 1.151 + 0.049 * i as f32, 0.313),
                v(0.52, 1.151 + 0.049 * i as f32, 0.313),
                0.011,
            );
        }
    }
}

// The ochre picnicker's authored 16px profile carries a sizeable wicker
// basket in her right hand, not a cross-body purse. Build it along the arm's
// bind-space axis so the actual right-hand joint carries the grip, handle,
// weave and lid together as the normal walk/right-arm rotations play.
fn picnicker_basket(m: &mut Figure, d: &Design) -> bool {
    if d.source != "mn_var_picnicker_ochre" { return false; }
    use super::surface::Stitch;
    const HAND: u16 = 10; // RightHand, not Hips or Chest.
    let center_y = 2.235;
    let center_z = 0.035;
    let point = |x: f32, ry: f32, rz: f32, angle: f32| {
        v(x, center_y + ry * angle.sin(), center_z + rz * angle.cos())
    };
    let rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    // Soft squared oval at the woven wall and a fitted flatter lid. Real
    // palette swatches from the exact ochre source: brown 7/8, ochre e/d.
    let rings = [(-1.765,0.275,0.234),(-1.825,0.281,0.238),(-1.955,0.267,0.218),(-2.056,0.225,0.18)]
        .map(|(x, ry, rz)| Ring::at(HAND, v(x,center_y,center_z), ry, rz));
    m.loft(0x6a3e3d, rot, 24, 0.94, &rings);
    let weave = [0xb56a41, 0xeeb174, 0xcf9977, 0xb56a41];
    m.fabric(32, 10, false, |i,j| {
        let t = j as f32 / 10.;
        let a = i as f32 * std::f32::consts::TAU / 32.;
        let ry = 0.28 - 0.053 * t*t;
        let rz = 0.24 - 0.058 * t*t;
        let relief = if (i+j)%2 == 0 { 0.011 } else { 0.003 };
        Stitch::new(point(-1.776 - 0.283*t, ry+relief, rz+relief, a), HAND, weave[(i+2*j)%weave.len()])
    });
    // Lid edge and bottom binding follow the elliptical rim; short twisted
    // segments give the basket a continuous warm outline instead of a box.
    for (x,ry,rz,color) in [(-1.762,0.282,0.241,0xffdc84),(-2.052,0.225,0.18,0x6a3e3d)] {
        for i in 0..24 {
            let a = i as f32 * std::f32::consts::TAU / 24.;
            let b = (i+1) as f32 * std::f32::consts::TAU / 24.;
            m.line(HAND,color,point(x,ry,rz,a),point(x,ry,rz,b),0.017);
        }
    }
    // Handle apex lies inside the existing real right palm (x=-1.329-
    // .772*.21). The arch endpoints enter the rim, not a disconnected loop.
    let handle = |t: f32| {
        let a=t*std::f32::consts::PI;
        v(-1.769 + 0.279*a.sin(), center_y + 0.236*a.cos(), center_z)
    };
    for i in 0..16 {
        m.line(HAND, if i%2==0 {0xeeb174} else {0xb56a41}, handle(i as f32/16.), handle((i+1) as f32/16.),0.027);
    }
    true
}

// Each ring of knots is offset half a stitch. The bag hangs back
// and down from the hoop, leaving open sky between the strands.
fn field_net(m: &mut Figure) {
    use std::f32::consts::TAU;

    use bevy::math::Vec3;

    use super::surface::Stitch;

    let rim = v(0.829, 2.941, -0.579);
    let socket = v(0.664, 2.694, rim.z);
    let base = v(-0.38, 1.203, -0.54);
    m.line(C, 0x9b5d34, base, socket, 0.034);
    m.line(C, GOLD, base.lerp(socket, 0.944), socket, 0.042);
    m.hoop(C, WHITE, rim, 0.281, 0.307, 0.029);
    let drop = v(-0.048, -0.175, -0.35);
    for i in 0..8 {
        for (twist, color) in [(-0.5, 0x98c4b8), (0.5, 0xd1e6ce)] {
            let knots: [_; 5] = std::array::from_fn(|row| {
                let width = [1., 0.87, 0.64, 0.35, 0.049][row];
                let angle = (i as f32 + twist * row as f32) * TAU / 8.;
                let t = row as f32 / 4.;
                rim + v(0.281 * angle.cos(), 0.307 * angle.sin(), 0.) * width
                    + v(drop.x * t, drop.y * t * t, drop.z * t)
            });
            m.fabric(4, 4, false, |side, j| {
                let line = (knots[(j + 1).min(4)] - knots[j.saturating_sub(1)]).normalize();
                let a = line.cross(Vec3::Y).normalize();
                let b = line.cross(a);
                let turn = side as f32 * TAU / 4.;
                let thread = (a * turn.cos() + b * turn.sin()) * 0.0055;
                Stitch::new(knots[j] + thread, C, color)
            });
        }
    }
    m.oval(C, 0x9cbfae, rim + drop, v(0.024, 0.023, 0.021));
}

// The clips attach to the daypack straps. Weight the camera to the chest so
// that the lens stays with the vest when Josie reaches out to give a command.
fn camera(m: &mut Figure) {
    for side in [-1., 1.] {
        m.line(
            C,
            INK,
            v(side * 0.223, 2.21, 0.288),
            v(side * 0.2, 1.99, 0.397),
            0.02,
        );
        m.block(
            C,
            GOLD,
            v(side * 0.223, 2.21, 0.288),
            v(0.039, 0.032, 0.019),
        );
    }
    m.block(C, INK, v(0., 1.89, 0.396), v(0.248, 0.134, 0.087));
    m.block(C, 0x53546a, v(0., 2.04, 0.391), v(0.093, 0.038, 0.069));
    m.block(C, WHITE, v(-0.165, 2.023, 0.392), v(0.036, 0.018, 0.036));
    m.line(C, 0x414357, v(0., 1.89, 0.465), v(0., 1.89, 0.585), 0.133);
    m.hoop(C, WHITE, v(0., 1.89, 0.591), 0.106, 0.101, 0.016);
    m.oval(C, 0x206779, v(0., 1.89, 0.591), v(0.091, 0.086, 0.032));
    m.oval(C, WHITE, v(-0.033, 1.926, 0.62), v(0.023, 0.021, 0.009));
}

pub(super) fn build(m: &mut Figure, d: &Design, body: &Bodice) {
    let first = m.positions.len();
    wardrobe_props::build(m, d);
    if matches!(d.mark, Mark::Cape | Mark::Monarch) || d.source == "mn_leader_orlis" {
        cloak(m, d);
    }
    m.finish(first, Layer::Leather);
    if matches!(d.mark, Mark::Pack | Mark::Net) || d.source == "mn_portrait_hiker" {
        let pack = m.positions.len();
        trail_pack::pack(m, d);
        m.finish(pack, Layer::Pack);
    }
    let rest = m.positions.len();
    accessories(m, d, body);
    m.finish(rest, Layer::Leather);
}

fn chain(m: &mut Figure, body: &Bodice, y: f32) {
    let first = m.positions.len();
    for side in [-1., 1.] {
        let point = |t: f32| {
            let x = side * (0.156 + 0.023 * t - 0.179 * t.powi(3));
            let h = 2.46 + (y + 0.054 - 2.46) * t;
            let depth = 0.016 - 0.026 * (1. - t).powi(6) + 0.014 * t.powi(4);
            body.front(x, h, depth)
        };
        let mut previous = point(0.);
        for i in 1..=6 {
            let next = point(i as f32 / 6.);
            m.line(C, GOLD, previous, next, 0.015);
            previous = next;
        }
    }
    // Drape the chain over the fitted chest. It bends with the cloth
    // while the pendant itself stays rigid at the end of the chain.
    for i in first..m.positions.len() {
        let (a, b, weight) = clothes::bind(m.positions[i][1]);
        m.joints[i] = [a, b, 0, 0];
        m.weights[i] = [1. - weight, weight, 0., 0.];
    }
}

fn accessories(m: &mut Figure, d: &Design, body: &Bodice) {
    let a = d.accent;
    if matches!(d.source, "mn_trail_photographer" | "mn_var_photographer") {
        camera(m);
    }
    if d.source == "mn_leader_norek" || d.source == "mn_leader_orlis" {
        for s in [-1., 1.] {
            for i in 0..5 {
                let t = i as f32;
                m.oval(
                    S,
                    d.trim,
                    v(s * (0.116 + 0.09 * t), 2.488 - 0.031 * t, 0.177 - 0.051 * t),
                    v(0.168, 0.127, 0.188),
                );
            }
        }
    }
    if d.source == "mn_prof_tamarack" {
        bag(m, d);
        m.block(C, 0x512717, v(-0.195, 1.964, 0.414), v(0.163, 0.229, 0.047));
        m.block(C, 0x915533, v(-0.195, 1.964, 0.462), v(0.141, 0.205, 0.012));
        m.block(C, 0xffe29b, v(-0.195, 1.982, 0.487), v(0.091, 0.063, 0.008));
        for i in 0..6 {
            let x = -0.306 + i as f32 * 0.044;
            m.line(C, GOLD, v(x, 2.158, 0.476), v(x, 2.21, 0.389), 0.011);
        }
    }
    if (d.cut == Cut::Police || d.mark == Mark::Badge) && crystal_render_api::northstar_cast::team_ice_source(d.source).is_none() {
        m.block(C, INK, v(0.22, 2.173, 0.261), v(0.098, 0.068, 0.036));
        m.block(C, WHITE, v(0.22, 2.18, 0.301), v(0.075, 0.037, 0.01));
        m.oval(C, GOLD, v(-0.211, 2.153, 0.29), v(0.081, 0.095, 0.029));
    }
    match d.mark {
        Mark::Watch if d.source == "mn_timekeeper" => {}
        // Ivy's portrait-specific flat collar clasp is fitted by major_outfit;
        // retain the independently authored gold bun pin, not a gold chain.
        Mark::Pin if d.source == "mn_story_ivy" => {}
        Mark::Whistle | Mark::Amulet | Mark::Watch | Mark::Pin | Mark::Star => {
            let y = if d.mark == Mark::Pin {
                2.291
            } else if d.mark == Mark::Whistle {
                2.065
            } else {
                2.02
            };
            chain(m, body, y);
            let center = body.front(0., y, 0.030);
            let z = center.z;
            let first = m.positions.len();
            if d.mark == Mark::Whistle {
                m.hoop(C, GOLD, v(0., y + 0.048, z), 0.026, 0.049, 0.009);
                m.oval(C, 0x9d5321, v(-0.015, y - 0.018, z), v(0.066, 0.066, 0.05));
                m.oval(
                    C,
                    GOLD,
                    v(-0.015, y - 0.012, z + 0.009),
                    v(0.06, 0.062, 0.053),
                );
                m.oval(
                    C,
                    0xffdb68,
                    v(-0.015, y - 0.012, z + 0.051),
                    v(0.038, 0.041, 0.015),
                );
                m.block(C, GOLD, v(0.058, y + 0.012, z), v(0.087, 0.031, 0.04));
                m.block(
                    C,
                    0x7f4325,
                    v(0.076, y + 0.012, z + 0.041),
                    v(0.019, 0.013, 0.003),
                );
            } else {
                m.oval(C, GOLD, v(0., y, z), v(0.091, 0.101, 0.046));
                m.oval(
                    C,
                    if d.mark == Mark::Watch { WHITE } else { a },
                    v(0., y, z + 0.036),
                    v(0.059, 0.065, 0.02),
                );
                if d.mark == Mark::Watch {
                    m.line(
                        C,
                        INK,
                        v(0., y, z + 0.059),
                        v(0.037, y + 0.023, z + 0.059),
                        0.009,
                    );
                    m.line(
                        C,
                        INK,
                        v(0., y, z + 0.06),
                        v(-0.016, y + 0.041, z + 0.06),
                        0.008,
                    );
                }
            }
            let slope = body.front(0., y + 0.08, 0.) - body.front(0., y - 0.08, 0.);
            let turn = Quat::from_rotation_x(slope.z.atan2(slope.y));
            for i in first..m.positions.len() {
                let offset = Vec3::from_array(m.positions[i]) - center;
                m.positions[i] = (center + turn * offset).to_array();
                m.normals[i] = (turn * Vec3::from_array(m.normals[i])).to_array();
            }
            clothes::fasten(m, first, y);
        }
        Mark::Spark => {
            for (p, q) in [
                ((0.086, 2.181), (-0.081, 1.975)),
                ((-0.081, 1.975), (0.078, 2.003)),
                ((0.078, 2.003), (-0.072, 1.794)),
            ] {
                m.line(C, a, v(p.0, p.1, 0.373), v(q.0, q.1, 0.373), 0.037);
            }
        }
        Mark::Scarf => mantles::scarf(m, a),
        Mark::Rescue => {
            for i in 0..3 {
                m.hoop(
                    B,
                    WHITE,
                    v(0.417, 1.31 + 0.054 * i as f32, 0.278),
                    0.157,
                    0.238,
                    0.033,
                );
            }
            m.line(
                C,
                INK,
                v(-0.296, 1.877, 0.321),
                v(0.296, 1.877, 0.321),
                0.043,
            );
            m.block(C, 0x717887, v(0., 1.88, 0.374), v(0.083, 0.054, 0.022));
        }
        Mark::Bow => {
            for s in [-1., 1.] {
                m.turned(
                    S,
                    a,
                    v(0.085 * s, 2.307, 0.304),
                    v(0.112, 0.072, 0.057),
                    Quat::from_rotation_z(s * 0.28),
                );
            }
            m.oval(
                S,
                shade(a, 0.79),
                v(0., 2.318, 0.359),
                v(0.06, 0.053, 0.031),
            );
        }
        Mark::Basket if picnicker_basket(m, d) => {}
        Mark::Bag | Mark::Satchel | Mark::Case | Mark::Basket => bag(m, d),
        // Reed's map is sewn into his fitted breast pocket by major_outfit;
        // do not attach the old stack of floating board-game tiles.
        Mark::Map if d.source == "mn_rival_reed" => {}
        Mark::Map => {
            for i in -1..=1 {
                let x = i as f32 * 0.109 - 0.252;
                let y = 1.908 + 0.036 * i as f32;
                let z = 0.483 - 0.025 * (i as f32).abs();
                m.block(
                    C,
                    if i == 0 { 0xe3d397 } else { 0xfff5de },
                    v(x, y, z),
                    v(0.059, 0.194, 0.022),
                );
                for j in -1..=1 {
                    let green = if (i + j) % 2 == 0 { 0x90b581 } else { 0xb2d5bf };
                    m.block(
                        C,
                        green,
                        v(x, y + 0.116 * j as f32, z + 0.025),
                        v(0.048, 0.047, 0.005),
                    );
                }
            }
        }
        Mark::Game | Mark::Radio => {
            let x = if d.mark == Mark::Radio { 0.279 } else { -0.276 };
            let color = INK;
            let extra = 0.;
            m.block(C, color, v(x, 1.785, 0.337 + extra), v(0.135, 0.186, 0.074));
            if d.mark == Mark::Radio {
                m.line(
                    C,
                    INK,
                    v(0.355, 1.893, 0.351),
                    v(0.355, 2.221, 0.351),
                    0.019,
                );
            }
            m.block(
                C,
                0x70babc,
                v(x, 1.838, 0.414 + extra),
                v(0.092, 0.076, 0.011),
            );
            m.block(
                C,
                d.accent,
                v(x, 1.687, 0.417 + extra),
                v(0.062, 0.024, 0.011),
            );
        }
        Mark::Medic if d.cut == Cut::Work => {}
        Mark::Medic => {
            m.block(C, a, v(-0.202, 2.116, 0.286), v(0.084, 0.026, 0.024));
            m.block(C, a, v(-0.202, 2.116, 0.288), v(0.026, 0.082, 0.024));
        }
        Mark::Sash => crossbody(m, d.trim, 0.091, 0.357),
        Mark::Guitar => {
            m.oval(C, 0xb52538, v(-0.26, 1.62, -0.432), v(0.368, 0.321, 0.115));
            m.oval(C, 0xcc2839, v(-0.103, 1.91, -0.43), v(0.293, 0.263, 0.105));
            m.line(
                C,
                0x62321f,
                v(-0.205, 1.672, -0.517),
                v(0.75, 2.947, -0.512),
                0.086,
            );
            m.taper(
                C,
                0xe2493b,
                v(0.63, 2.79, -0.507),
                v(0.827, 3.079, -0.512),
                0.114,
                0.069,
            );
            for y in [2.873, 2.943, 3.013] {
                let x = 0.682 + (y - 2.873) * 0.72;
                m.line(
                    C,
                    GOLD,
                    v(x - 0.116, y + 0.087, -0.499),
                    v(x + 0.116, y - 0.087, -0.499),
                    0.019,
                );
            }
            m.oval(C, INK, v(-0.193, 1.713, -0.546), v(0.148, 0.149, 0.027));
            m.oval(C, WHITE, v(-0.193, 1.713, -0.571), v(0.097, 0.094, 0.011));
            for s in [-1., 1.] {
                m.line(
                    C,
                    WHITE,
                    v(-0.251 + s * 0.024, 1.623, -0.614),
                    v(0.784 + s * 0.025, 3.015, -0.602),
                    0.009,
                );
            }
        }
        Mark::Net => field_net(m),
        Mark::Tackle | Mark::Cage => {
            if d.mark == Mark::Tackle && super::occupation_authored::angler(m, d) {
                return;
            }
            let color = if d.mark == Mark::Cage {
                0x528ad6
            } else {
                0x4d6563
            };
            for y in [1.062, 1.363] {
                m.oval(B, color, v(-0.345, y, 0.186), v(0.185, 0.042, 0.169));
            }
            for i in 0..9 {
                let t = i as f32 * 0.698;
                let x = -0.345 + 0.157 * t.cos();
                let z = 0.186 + 0.157 * t.sin();
                m.line(B, color, v(x, 1.059, z), v(x, 1.371, z), 0.019);
            }
            if d.mark == Mark::Tackle {
                m.block(
                    B,
                    shade(color, 0.83),
                    v(-0.344, 1.213, 0.186),
                    v(0.129, 0.144, 0.128),
                );
            }
        }
        Mark::Ball | Mark::Juggle => {
            for i in -1..=1 {
                let x = i as f32 * 0.197;
                m.oval(
                    B,
                    if i == 0 { a } else { d.top },
                    v(x, 1.4, 0.35 - 0.036 * (i as f32).abs()),
                    v(0.086, 0.086, 0.086),
                );
            }
        }
        Mark::Ski => {
            for s in [-1., 1.] {
                m.line(
                    C,
                    INK,
                    v(0.416 * s, 0.813, -0.388),
                    v(-0.596 * s, 2.882, -0.428),
                    0.029,
                );
                m.oval(
                    C,
                    d.accent,
                    v(-0.585 * s, 2.849, -0.428),
                    v(0.093, 0.06, 0.087),
                );
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod exact_source_tests {
    use super::*;
    use crate::northstar_people::Model;
    use super::super::surface::pigment;

    #[test]
    fn ochre_picnicker_basket_has_held_right_hand_grip_and_source_wicker() {
        let d = Model::find("mn_var_picnicker_ochre").unwrap().design();
        assert!(d.mark == Mark::Basket);
        let mut mesh = Figure::default();
        assert!(picnicker_basket(&mut mesh,d));
        assert!(!mesh.indices.is_empty());
        assert!(mesh.joints.iter().all(|j| j[0] == 10));
        assert!(mesh.weights.iter().all(|w| *w == [1.,0.,0.,0.]));
        assert!(mesh.colors.contains(&pigment(0xeeb174)) && mesh.colors.contains(&pigment(0xffdc84)));
        assert!(mesh.positions.iter().any(|p| p[0] > -1.52 && p[0] < -1.46 && (p[1]-2.235).abs() < 0.058 && (p[2]-0.035).abs() < 0.04));
        assert!(mesh.positions.iter().any(|p| p[0] < -2.04));
        // Check the actual assembled fitted mesh too, not just the raw prop:
        // hand-colored vertices and wicker grip must meet after grading.
        let fitted = Model::find("mn_var_picnicker_ochre").unwrap().figure();
        let p = |v: [f32;3]| bevy::math::Vec3::from_array(v);
        let grip: Vec<_> = fitted.positions.iter().enumerate().filter(|(i,q)| {
            fitted.joints[*i][0] == 10 && q[0] > -1.53 && q[0] < -1.45
                && (fitted.colors[*i] == pigment(0xeeb174) || fitted.colors[*i] == pigment(0xb56a41))
        }).map(|(_,q)|p(*q)).collect();
        let hand: Vec<_> = fitted.positions.iter().enumerate().filter(|(i,q)| {
            fitted.joints[*i][0] == 10 && q[0] > -1.62 && q[0] < -1.35
                && fitted.colors[*i] == pigment(d.skin)
        }).map(|(_,q)|p(*q)).collect();
        assert!(!grip.is_empty() && !hand.is_empty());
        assert!(grip.iter().any(|g|hand.iter().any(|h|g.distance(*h)<0.085)), "wicker grip must meet the actual hand after grading");        for source in ["mn_var_picnicker_cedar", "mn_var_forager", "mn_resident_granny_wardrobe_warm"] {
            let other = Model::find(source).unwrap().design();
            let mut untouched = Figure::default();
            assert!(!picnicker_basket(&mut untouched,other));
            assert!(untouched.positions.is_empty());
        }
    }
}
