//! Facial features and accessories share the same head-local profile.
use super::super::surface::Stitch;
use super::Layer;
use super::sculpt::{arc, lock, side, sweep};
use super::{
    Design, Expression, Face, Figure, GOLD, H, INK, Mark, Mouth, Quat, Ring, Vec3, WHITE, mix, v,
};
use crystal_render_api::{PlayerGlasses, PlayerMarks, PlayerStyle};
use std::f32::consts::TAU;

pub(super) fn draw(
    m: &mut Figure,
    d: &Design,
    f: &Face,
    e: &Expression,
    style: Option<PlayerStyle>,
) {
    if d.source == "mn_leader_varel" {
        return super::ink::face(m, d, f, e);
    }
    for s in [-1., 1.] {
        let ear_start = m.positions.len();
        ear(m, d, s);
        m.finish(ear_start, Layer::Skin);
        super::eyes::eye(m, d, f, e, s);
        let cheeks = m.positions.len();
        cheek(m, d, f, s, style.map(|s| s.marks));
        m.finish(cheeks, Layer::Skin);
    }
    mouth(m, d, f, e.mouth, style.is_some());
    let beard = m.positions.len();
    facial_hair(m, d);
    m.finish(beard, Layer::Hair);
    if d.source == "mn_rival_reed" {
        for (x, y) in [(-0.089, 2.727), (-0.032, 2.711), (0.032, 2.711), (0.089, 2.727)] {
            f.spot(m, mix(d.hair_color, d.skin, 0.30), v(x, y, 0.012), 0.008, 0.011);
        }
    }
    super::ink::nose(m, d, f);
    let specs = m.positions.len();
    match style.map(|s| s.glasses) {
        Some(PlayerGlasses::None) => {}
        Some(PlayerGlasses::Visor) => super::player::visor(m, d, f),
        Some(frame) => glasses(m, d, f, e.spacing, Some(frame)),
        // The native forager portrait has broad, square dark frames even
        // though the field equipment mark is Basket. Preserve both.
        None if d.source == "mn_var_forager" => {
            glasses(m, d, f, e.spacing, Some(PlayerGlasses::Square))
        }
        None if d.mark == Mark::Spectacles => glasses(m, d, f, e.spacing, None),
        None => {}
    }
    m.finish(specs, Layer::Frames);
}

pub(super) fn ear(m: &mut Figure, d: &Design, s: f32) {
    // A single hollow ear cup. The helix rolls into a shaded concha,
    // then folds over the small inner ridge towards the jaw.
    let skin = d.skin;
    let inner = mix(skin, 0x73283b, 0.31);
    let shadow = mix(skin, 0x481d34, 0.43);
    let rim = mix(skin, 0xffdab9, 0.16);
    let long = matches!(
        d.source,
        "mn_leader_norek"
            | "mn_leader_brannic"
            | "mn_resident_granny"
            | "mn_prof_tamarack"
            | "mn_resident_gramps"
    );
    let height = if long {
        0.136
    } else if d.height < 1.22 {
        0.107
    } else {
        0.119
    };
    let width = if d.width > 1.08 { 0.109 } else { 0.083 };
    let p = v(s * 0.526, 2.996, 0.022);
    let n = v(s * 0.663, 0., 0.749);
    let u = v(0.749 * s, 0., -0.663);
    let rows = [
        (0.032, -0.071, inner),
        (0.76, -0.051, skin),
        (1., 0.002, skin),
        (0.92, 0.036, rim),
        (0.732, 0.052, rim),
        (0.557, 0.026, inner),
        (0.33, 0.027, shadow),
        (0.247, 0.034, inner),
        (0.024, 0.037, inner),
    ];
    m.fabric(14, rows.len() - 1, s < 0., |i, j| {
        let a = i as f32 * TAU / 14.;
        let (x, y) = a.sin_cos();
        let (r, h, base) = rows[j];
        let dx = width * r * (y * (1. + 0.16 * x) + 0.245 * x);
        let dy = height * x * r;
        let depth = h + 0.013 * (1. - x);
        Stitch::new(p + u * dx + Vec3::Y * dy + n * depth, H, base)
    });
    if matches!(
        d.mark,
        Mark::Earrings | Mark::Spark | Mark::Monarch | Mark::Juggle
    ) {
        m.oval(H, GOLD, v(0.566 * s, 2.899, 0.076), v(0.032, 0.035, 0.025));
        m.hoop(H, GOLD, v(0.567 * s, 2.809, 0.082), 0.059, 0.078, 0.014);
        if d.mark == Mark::Monarch {
            m.oval(
                H,
                d.accent,
                v(0.567 * s, 2.733, 0.094),
                v(0.03, 0.054, 0.024),
            );
        }
    } else if d.female && !matches!(d.mark, Mark::Medic | Mark::Ski) {
        m.oval(
            H,
            d.accent,
            v(0.558 * s, 2.897, 0.073),
            v(0.024, 0.027, 0.019),
        );
    }
}

fn cheek(m: &mut Figure, d: &Design, f: &Face, s: f32, marks: Option<PlayerMarks>) {
    if matches!(d.mark, Mark::Beard | Mark::Mustache) || f.mature {
        return;
    }
    if let Some(marks) = marks {
        super::player::paint(m, d, f, s, marks);
    }
    if marks == Some(PlayerMarks::Blush) {
        let pink = mix(d.skin, 0xde4845, if f.young { 0.51 } else { 0.33 });
        f.spot(m, pink, v(0.334 * s, 2.899, 0.007), 0.066, 0.022);
    }
    let freckles = matches!(
        d.source,
        "mn_portrait_bug_catcher"
            | "mn_rival_reed"
            | "mn_resident_lass"
            | "mn_leader_saven"
            | "mn_player_m"
            | "mn_portrait_picnicker"
    );
    if marks.map_or(freckles, |m| m == PlayerMarks::Specks) {
        for (x, y) in [(0.296, 2.905), (0.345, 2.911), (0.325, 2.883)] {
            f.spot(
                m,
                mix(d.skin, 0x6c231f, 0.65),
                v(x * s, y, 0.011),
                0.009,
                0.009,
            );
        }
    }
    if s > 0.
        && matches!(
            d.source,
            "mn_portrait_beauty" | "mn_leader_avrin" | "mn_resident_kimono_girl"
        )
    {
        f.spot(m, INK, v(0.308, 2.911, 0.012), 0.011, 0.012);
    }
}
/// A fine warm edge inside a resting mouth. Its upper row separates from
/// the lip as the jaw opens, revealing a sliver of the tongue in speech.
pub(super) fn inner_lip(m: &mut Figure, f: &Face, width: f32, edge: impl Fn(f32) -> [f32; 2]) {
    let start = m.positions.len();
    let half = width * 0.66;
    f.panel(m, [0xbe5460, 0x8a344c], [-half, half], 0.008, |t| {
        let y = edge(0.17 + 0.66 * t)[0] + 0.004;
        [y, y + 0.001]
    });
    m.finish(start, Layer::Tongue);
}

fn mouth(m: &mut Figure, d: &Design, f: &Face, pose: Mouth, custom: bool) {
    let (w, lift, gap, cant) = match pose {
        Mouth::Smile => (0.121, 0.037, 0., 0.),
        Mouth::Grin if custom => (0.134, 0.036, 0.057, 0.014),
        Mouth::Grin if d.source == "mn_leader_torven" => (0.202, 0.031, 0.133, 0.),
        Mouth::Grin => (if d.width > 1.07 { 0.179 } else { 0.156 }, 0.024, 0.096, 0.),
        Mouth::Laugh => (0.133, 0.033, 0.067, 0.),
        Mouth::Smirk => (0.119, 0.031, 0.006, 0.014),
        Mouth::Calm if d.source == "mn_leader_varel" => (0.110, 0.024, 0., 0.011),
        Mouth::Calm => (0.09, 0.019, 0., 0.005),
        Mouth::Scowl => (0.115, -0.027, 0., 0.),
        Mouth::Set => (
            0.115,
            -0.008,
            if d.mark == Mark::Tackle { 0.052 } else { 0. },
            0.,
        ),
        Mouth::Call => (0.108, 0.013, 0.084, -0.003),
        Mouth::Pout => (0.062, -0.017, 0., 0.),
        Mouth::Wonder => (0.048, 0., 0.076, 0.),
    };
    let y = if gap > 0.04 {
        2.795
    } else if d.source == "mn_leader_varel" {
        2.838
    } else if f.young {
        2.818
    } else {
        2.794
    };
    let edge = |t: f32| {
        let x = t * 2. - 1.;
        let u = (1. - x * x).max(0.);
        let c = y + lift * x * x + cant * x;
        let h = (if gap < 0.01 { 0.010 + gap * 0.5 } else { 0.013 + gap * 0.5 })
            * u.powf(if pose == Mouth::Grin { 0.42 } else { 0.60 });
        [c - h, c + h]
    };
    let lip = if d.mark == Mark::Earrings {
        0x942843
    } else {
        mix(0x48192b, INK, 0.22)
    };
    let lips = m.positions.len();
    f.panel(m, [lip, INK], [-w, w], 0.004, edge);
    m.finish(lips, Layer::Lip);
    if gap > 0.032 {
        let teeth = matches!(pose, Mouth::Grin | Mouth::Set);
        if !teeth {
            let tongue = m.positions.len();
            f.panel(
                m,
                [0xfe8173, 0xcd4d65],
                [-w * 0.706, w * 0.706],
                0.008,
                |t| {
                    let a = t * 0.706 + 0.147;
                    let [lo, _] = edge(a);
                    [lo + 0.009, lo + 0.009 + t * (1. - t) * gap * 1.32]
                },
            );
            m.finish(tongue, Layer::Tongue);
        }
        if pose != Mouth::Wonder {
            let enamel = m.positions.len();
            f.panel(m, [WHITE, 0xf7edf2], [-w * 0.885, w * 0.885], 0.010, |t| {
                let [lo, hi] = edge(t * 0.885 + 0.0575);
                [if teeth { lo + 0.011 } else { hi - 0.030 }, hi - 0.010]
            });
            m.finish(enamel, Layer::Teeth);
        }
    } else {
        inner_lip(m, f, w, edge);
        if d.mark == Mark::Earrings {
            let highlight = m.positions.len();
            f.spot(m, 0xc15355, v(0., y - 0.024, 0.004), 0.044, 0.013);
            m.finish(highlight, Layer::LowerLip);
        }
    }
}

fn facial_hair(m: &mut Figure, d: &Design) {
    let c = if d.source == "mn_portrait_executive_m" {
        0xaba1a4
    } else {
        d.hair_color
    };
    let pointed = matches!(
        d.source,
        "mn_elite_veil" | "mn_elite_flint" | "mn_portrait_executive_m"
    );
    if pointed {
        let len = 2.529;
        for s in [-1., 1.] {
            lock(
                m,
                c,
                side(
                    s,
                    [
                        [0.08, 2.732, 0.399],
                        [0.064, 2.646, 0.444],
                        [0.021, len, 0.378],
                    ],
                ),
                0.074,
            );
        }
    }
    if d.source == "mn_portrait_ice_enforcer" {
        for s in [-1., 1.] {
            lock(
                m,
                c,
                side(
                    s,
                    [
                        [0.503, 3.297, 0.164],
                        [0.511, 3.207, 0.167],
                        [0.482, 3.087, 0.172],
                    ],
                ),
                0.055,
            );
        }
    }
    if d.mark == Mark::Beard || matches!(d.source,"mn_var_miner"|"mn_var_fossil_researcher"|"mn_var_river_warden_wardrobe_noah") {
        let r = [
            (2.516, 0.097, 0.146, 0.15),
            (2.60, 0.345, 0.328, 0.117),
            (2.71, 0.473, 0.407, 0.061),
            (2.762, 0.462, 0.389, 0.04),
        ]
        .map(|(y, x, z, f)| Ring::at(H, v(0., y, f), x, z));
        m.loft(mix(c, INK, 0.33), Quat::IDENTITY, 22, 0.85, &r);
        for s in [-1., 1.] {
            lock(
                m,
                c,
                side(
                    s,
                    [
                        [0.499, 3.056, 0.164],
                        [0.496, 2.719, 0.283],
                        [0.116, 2.547, 0.319],
                    ],
                ),
                0.145,
            );
            let long = d.source == "mn_leader_torven";
            let bottom = if long {
                2.428
            } else if matches!(d.source,"mn_var_miner"|"mn_var_fossil_researcher") {
                2.55
            } else if d.source == "mn_leader_norek" {
                2.512
            } else {
                2.477
            };
            // Set each tuft back a little farther along the jaw.
            for (i, (x, w)) in [
                (0.089, 0.115),
                (0.197, 0.139),
                (0.314, 0.104),
                (0.417, 0.106),
            ]
            .into_iter()
            .enumerate()
            {
                let t = i as f32;
                let tip = if long { x + 0.094 } else { x - 0.064 };
                lock(
                    m,
                    mix(c, INK, 0.054 * t),
                    side(
                        s,
                        [
                            [x, 2.717 + 0.068 * t, 0.39 - 0.042 * t],
                            [x - 0.028, 2.61 + 0.051 * t, 0.572 - 0.051 * t],
                            [tip, bottom + 0.057 * t, 0.416 - 0.041 * t],
                        ],
                    ),
                    w,
                );
            }
        }
        if d.source == "mn_leader_torven" {
            lock(
                m,
                c,
                [
                    v(0., 2.708, 0.429),
                    v(0.05, 2.585, 0.542),
                    v(-0.069, 2.407, 0.459),
                ],
                0.129,
            );
        }
    }
    if matches!(d.mark, Mark::Beard | Mark::Mustache | Mark::Case)
        || matches!(
            d.source,
            "mn_portrait_scientist" | "mn_portrait_executive_m" | "mn_var_camp_cook" | "mn_var_miner" | "mn_var_fossil_researcher" | "mn_var_river_warden_wardrobe_noah"
        )
    {
        let big = matches!(
            d.source,
            "mn_leader_norek" | "mn_resident_gramps" | "mn_portrait_gentleman"
        );
        for s in [-1., 1.] {
            let up = matches!(d.mark, Mark::Mustache | Mark::Case) || d.source=="mn_var_camp_cook";
            let tip = if d.source == "mn_leader_torven" {
                2.934
            } else if up {
                2.931
            } else if big {
                2.759
            } else {
                2.813
            };
            sweep(
                m,
                c,
                side(
                    s,
                    [
                        [
                            0.006,
                            if d.source == "mn_leader_torven" {
                                2.901
                            } else {
                                2.878
                            },
                            0.518,
                        ],
                        [0.13, if up { 2.818 } else { 2.944 }, 0.534],
                        [
                            if big { 0.357 } else { 0.283 },
                            tip,
                            if big { 0.414 } else { 0.437 },
                        ],
                    ],
                ),
                [0.029, if big { 0.127 } else { 0.068 }, 0.009],
                0.86,
                Vec3::Z,
            );
        }
    }
}

fn glasses(m: &mut Figure, d: &Design, f: &Face, x: f32, frame: Option<PlayerGlasses>) {
    let square = matches!(
        d.source,
        "mn_portrait_teacher"
            | "mn_portrait_super_nerd"
            | "mn_resident_super_nerd"
            | "mn_portrait_scientist"
    );
    let rectangular = frame.map_or(square, |p| {
        matches!(p, PlayerGlasses::Square | PlayerGlasses::Shades)
    });
    let shape = if rectangular { 0.52 } else { 1. };
    let c = match d.source {
        "mn_portrait_teacher" => 0x942238,
        "mn_resident_granny" => 0xae7743,
        "mn_resident_scientist" => 0x1e5472,
        _ => INK,
    };
    let y = f.eye
        + if d.source == "mn_resident_granny" {
            -0.047
        } else {
            0.
        };
    // Place both rims from the wearer's bridge and eye socket. Leave
    // enough space for the lashes on the narrower side of each lens.
    let depth = (f.base(x, y) + 0.078).max(f.base(0., y) + 0.032);
    let inner = x - 0.162;
    let bridge = depth + 0.162 * 0.236;
    for s in [-1., 1.] {
        let point = |i: usize| {
            let t = i as f32 * TAU / 20.;
            let p = |q: f32| q.signum() * q.abs().powf(shape);
            let u = 0.162 * p(t.cos());
            v(
                s * (x + u),
                y + (if rectangular { 0.116 } else { 0.143 }) * p(t.sin()),
                depth - u * 0.236,
            )
        };
        // Transport one continuous frame along the lens outline. Shared
        // tangent samples keep the corners smooth at portrait distance.
        let gauge = if d.source == "mn_var_forager" {
            // Actual PAT dialogue uses thick dark rims; they must remain
            // readable at the ordinary field camera, not just close-up.
            0.027
        } else if d.source == "mn_portrait_super_nerd" {
            0.023
        } else {
            0.015
        };
        let n = v(0.236 * s, 0., 1.).normalize();
        m.fabric(20, 6, s < 0., |i, j| {
            let i = i % 20;
            let tangent = point((i + 1) % 20) - point((i + 19) % 20);
            let radial = tangent.cross(n).normalize() * s;
            let a = TAU * j as f32 / 6.;
            let normal = radial * a.cos() + n * a.sin();
            let glint = if (5..=8).contains(&i) && j == 2 {
                0.29
            } else if j == 1 {
                0.047
            } else {
                0.
            };
            Stitch::new(point(i) + gauge * normal, H, mix(c, WHITE, glint))
        });
        if frame == Some(PlayerGlasses::Shades) {
            super::player::lens(m, point, s);
        }
        arc(
            m,
            c,
            [
                point(0),
                v(0.546 * s, 3.12, 0.345),
                v(0.546 * s, 3.069, 0.036),
            ],
            0.014,
        );
        m.oval(H, GOLD, point(0) + v(0., 0., 0.011), v(0.013, 0.013, 0.011));
    }
    arc(
        m,
        c,
        [
            v(-inner, y + 0.018, bridge),
            v(0., y + 0.063, bridge + 0.025),
            v(inner, y + 0.018, bridge),
        ],
        0.014,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forager_native_spectacles_keep_basket_and_add_two_head_bound_frames() {
        let d = super::super::super::Model::find("mn_var_forager").unwrap().design();
        assert!(d.mark == Mark::Basket);
        let control = Design { source: "mn_var_forager_test_control", ..*d };
        let f = Face::new(d);
        let e = Expression::for_design(d);
        let mut plain = Figure::default();
        let mut faithful = Figure::default();
        draw(&mut plain, &control, &f, &e, None);
        draw(&mut faithful, d, &f, &e, None);
        let first = plain.positions.len();
        assert_eq!(faithful.positions[..first], plain.positions);
        assert_eq!(faithful.joints[..first], plain.joints);
        assert_eq!(faithful.weights[..first], plain.weights);
        assert!(faithful.positions.len() > first + 240);
        // The newly appended head-local rims are on both sides of the face,
        // not a single floating eyewear prop.
        assert!(faithful.joints[first..].iter().all(|j| j[0] == H));
        for side in [-1.0, 1.0] {
            assert!(faithful.positions[first..].iter()
                .filter(|p| p[0] * side > 0.12 && p[2] > 0.5).count() > 40);
        }
    }
}
