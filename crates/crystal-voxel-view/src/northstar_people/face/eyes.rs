//! Curved eye artwork and expression-specific line weights. Parameters
//! along the lid run from the tear duct (-1) to the outer corner (+1).
use super::{Design, Expression, Face, Figure, Gaze, INK, WHITE, mix, v};

pub(super) fn eye(m: &mut Figure, d: &Design, f: &Face, e: &Expression, s: f32) {
    if !f.young
        && d.source != "mn_portrait_ice_enforcer"
        && matches!(e.gaze, Gaze::Sharp | Gaze::Level)
    {
        super::ink::eye(m, d, f, e, s);
        return;
    }
    let fierce = matches!(e.gaze, Gaze::Sharp | Gaze::Bold | Gaze::Level);
    let wink = e.gaze == Gaze::Wink && s < 0.;
    let closed = wink || e.gaze == Gaze::Closed;
    let x = e.spacing;
    let y = f.eye
        + if e.gaze == Gaze::Curious && s < 0. {
            0.015
        } else {
            0.
        };
    let (w, h) = match e.gaze {
        Gaze::Sharp if d.source == "mn_leader_varel" => (0.132, 0.078),
        Gaze::Sharp if d.source == "mn_leader_avrin" => (0.135, 0.083),
        Gaze::Sharp => (0.132, 0.079),
        Gaze::Level => (0.132, 0.069),
        Gaze::Quiet => (0.137, 0.081),
        Gaze::Wise => (0.124, 0.058),
        Gaze::Bright => (0.12, 0.117),
        Gaze::Bold => (0.128, 0.097),
        Gaze::Kind if d.source == "mn_elite_fern" => (0.121, 0.095),
        // Orlis's heavy mane and beard need a warm, shallow eye aperture
        // rather than the wide, generic youthful stare.
        Gaze::Kind if d.source == "mn_leader_orlis" => (0.129, 0.075),
        Gaze::Kind => (0.124, if f.mature { 0.086 } else { 0.098 }),
        _ => (0.123, if f.young { 0.115 } else { 0.092 }),
    };
    // Make the outer contour legible in the pitched field camera without
    // changing the gaze, spacing or expression of the portrait.
    let (w, h) = if closed {
        (w, h)
    } else {
        (w * 1.065, h * if f.young { 1.036 } else { 0.967 })
    };
    // Preserve the different gaze shapes but shorten the lids and
    // highlights in proportion to the longer cheek and nose bridge.
    let (w, h) = if f.young || closed || d.source.starts_with("mn_player_") {
        (w, h)
    } else {
        (w * 0.926, h * if f.mature { 0.9 } else { 0.796 })
    };
    // Hero eyes retain selectable expression and iris. Increase their
    // visible white/iris aperture for the actual pitched game camera.
    let (w, h) = if !closed && d.source.starts_with("mn_player_") {
        (w * 1.065, h * 1.033)
    } else {
        (w, h)
    };
    let (w, h) = if !closed {
        super::super::everyday_portraits::profile(d)
            .map_or((w, h), |p| (w * p[3].sqrt(), h * p[3]))
    } else { (w, h) };
    let (w,h) = if !closed && crystal_render_api::northstar_cast::team_ice_source(d.source).is_some() {
        (w*1.08,h*1.24)
    } else {(w,h)};
    let line = match d.source {
        "mn_leader_varel" => 0.039,
        "mn_leader_torven" | "mn_portrait_pokefan_m" => 0.035,
        "mn_leader_avrin" | "mn_portrait_beauty" | "mn_resident_beauty" => 0.039,
        _ if d.female => 0.034,
        _ if f.mature || f.angular => 0.026,
        _ => 0.024,
    };
    let bounds = |u: f32| {
        let a = (1. - u * u).max(0.);
        let mid = y + e.tilt * u + if fierce { 0.006 * (1. - u * u) } else { 0. };
        let top = if closed {
            y + 0.054 * a - 0.014 + u * if wink { -0.016 } else { 0.004 }
        } else {
            let arch = match e.gaze {
                Gaze::Level | Gaze::Wise => 0.31,
                Gaze::Bold | Gaze::Sharp => 0.55,
                Gaze::Quiet => 0.61,
                _ => 0.54,
            };
            mid + h * a.powf(arch) * (1. + if fierce { 0.205 * u } else { -0.065 * u })
        };
        let bottom = mid - h * a.powf(if fierce { 0.49 } else { 0.56 });
        [bottom, top]
    };
    let at = |u: f32| (x + w * u) * s;
    let edge = mix(INK, e.iris, 0.11);
    let crease = mix(d.skin, 0x661b30, if f.mature { 0.48 } else { 0.34 });
    if !closed {
        f.aperture(m, d.skin, [WHITE, 0xe5dff0], [at(-1.), at(1.)], |t| {
            bounds(2. * t - 1.)
        });
        let iris_start = m.positions.len();
        let iris = if d.source == "mn_leader_varel" {
            0.483
        } else if f.young {
            0.64
        } else if d.source.starts_with("mn_player_") {
            0.61
        } else if d.female {
            0.574
        } else if fierce {
            0.48
        } else {
            0.546
        };
        let center = -0.074
            + s * match d.source {
                "mn_leader_avrin" | "mn_resident_gym_guide" | "mn_portrait_teacher" => 0.129,
                "mn_leader_orlis" | "mn_prof_tamarack" | "mn_portrait_ice_operative" => -0.104,
                _ if e.gaze == Gaze::Quiet => 0.124,
                _ => 0.,
            };
        let warm = (e.iris >> 16) > (e.iris & 255);
        let rim = mix(e.iris, if warm { 0xffd673 } else { 0x64f3ff }, 0.62);
        for (k, rx, cy, ry, c1, c2) in [
            (0.014, iris, 0.077, 1.042, edge, INK),
            (
                0.019,
                iris * 0.842,
                0.074,
                0.923,
                rim,
                mix(e.iris, INK, 0.29),
            ),
            (0.024, iris * 0.596, 0.244, 0.723, edge, 0x130e23),
        ] {
            f.panel(m, [c1, c2], [at(center - rx), at(center + rx)], k, |t| {
                let u = t * 2. - 1.;
                let [lo, hi] = bounds(center + u * rx);
                let dy = h * ry * (1. - u * u).max(0.).sqrt();
                let yy = y + h * cy;
                [(yy - dy).max(lo + 0.002), (yy + dy).min(hi)]
            });
        }
        let px = at(center);
        let shine = if d.source.starts_with("mn_player_") {
            0.021
        } else if !f.young || fierce && !d.female {
            0.015
        } else {
            0.021
        };
        // A clear arc in the lower iris contrasts with the dark upper lid.
        let r = iris * w;
        f.panel(
            m,
            [mix(rim, WHITE, 0.51), rim],
            [px - r * 0.61, px + r * 0.56],
            0.026,
            |t| {
                let a = 4. * t * (1. - t);
                let lo = y - h * (0.483 + 0.276 * a);
                [lo, lo + 0.019 * a]
            },
        );
        f.spot(
            m,
            0xffffff,
            v(px - 0.022, y + h * 0.356, 0.031),
            shine,
            shine * 1.14,
        );
        f.spot(m, 0xfff8cf, v(px + 0.025, y - h * 0.37, 0.03), 0.01, 0.011);
        if !f.mature && d.female {
            f.spot(
                m,
                0xffffff,
                v(px + 0.011, y + h * 0.54, 0.031),
                0.007,
                0.007,
            );
        }
        m.finish(iris_start, super::Layer::Iris);
        let lower_lid = m.positions.len();
        f.panel(
            m,
            [mix(d.skin, edge, 0.57), edge],
            [at(-0.71), at(0.994)],
            0.039,
            |t| {
                let [lo, _] = bounds(-0.71 + 1.704 * t);
                let line = if f.mature {
                    0.009
                } else if d.female {
                    0.012
                } else {
                    0.008
                };
                let width = line * t * (1.74 - 0.74 * t);
                [lo - width, lo + 0.41 * width]
            },
        );
        m.finish(lower_lid, super::Layer::Waterline);
        if !f.young {
            f.panel(m, [crease; 2], [at(-0.806), at(0.915)], 0.013, |t| {
                let q = bounds(-0.806 + 1.721 * t)[1] + 0.031 + 0.008 * t;
                [q, q + 0.034 * t * (1. - t)]
            });
        }
    }
    let lashes = m.positions.len();
    let outer = if closed {
        1.055
    } else if d.female {
        1.31
    } else {
        1.076
    };
    let end = if closed { 1. } else { 0.886 };
    f.panel(m, [INK, edge], [at(-1.), at(outer)], 0.040, |t| {
        let u = t * (1. + outer) - 1.;
        let tail = (u - end).max(0.);
        let y = bounds(u.min(end))[1] + tail * if closed { 0.02 } else { 0.076 };
        let a = (1. - (t * 2. - 1.).powi(4)).max(0.).sqrt();
        let width = line * a * if closed { 1.06 } else { 0.64 + 0.74 * t };
        [y - width * 0.44, y + width * 0.62]
    });
    if d.female && !f.mature && !closed {
        let tall = matches!(
            d.source,
            "mn_leader_avrin"
                | "mn_elite_fern"
                | "mn_portrait_lass"
                | "mn_portrait_beauty"
                | "mn_resident_beauty"
        );
        for (a, b, dy) in [(0.68, 1.014, 0.041), (0.838, 1.201, 0.039)] {
            if !tall && a < 0.7 {
                continue;
            }
            let y = bounds(a)[1];
            f.panel(m, [edge, INK], [at(a), at(b)], 0.037, |t| {
                let q = y + dy * t;
                [q - 0.011 * (1. - t), q + 0.012 * (1. - t)]
            });
        }
    }
    if !closed {
        m.finish(lashes, super::Layer::Lash);
    }
    let (rise, arch, weight, peak, asymmetry) = match d.source {
        "mn_leader_torven" => (0.055, 0.052, 0.068, 0.687, 0.),
        "mn_leader_norek" => (0.048, 0.021, 0.056, 0.620, 0.008),
        "mn_leader_brannic" | "mn_portrait_ice_enforcer" => {
            (0.087, 0.018, 0.069, 0.687, 0.)
        }
        "mn_leader_varel" => (0.080, 0.032, 0.030, 0.640, 0.012),
        "mn_leader_avrin" => (0.084, 0.026, 0.036, 0.656, 0.013),
        "mn_leader_orlis" => (0.021, 0.039, 0.044, 0.641, 0.012),
        "mn_rival_reed" => (0.053, 0.042, 0.051, 0.687, 0.019),
        "mn_elite_fern" | "mn_prof_tamarack" => (0.009, 0.038, 0.022, 0.594, 0.009),
        "mn_elite_flint" => (0.080, 0.018, 0.064, 0.622, -0.010),
        "mn_elite_halden" | "mn_casey" | "mn_portrait_super_nerd" => {
            (0.092, 0.027, 0.052, 0.656, -0.007)
        }
        "mn_elite_veil" | "mn_resident_granny" => (-0.025, 0.018, 0.037, 0.356, -0.009),
        "mn_portrait_pokefan_m" | "mn_resident_gramps" => (0.017, 0.069, 0.055, 0.531, 0.),
        _ => {
            let slope = if fierce {
                0.063
            } else if e.gaze == Gaze::Wise {
                0.027
            } else if e.gaze == Gaze::Kind {
                -0.014
            } else {
                0.018
            };
            let width = if d.female || f.young {
                0.026
            } else if f.angular || f.mature {
                0.045
            } else {
                0.034
            };
            (slope, if fierce { 0.023 } else { 0.038 }, width, 0.56, 0.)
        }
    };
    let lift = if e.gaze == Gaze::Curious && s < 0. {
        0.035
    } else if wink {
        -0.012
    } else {
        0.
    };
    let height = y + if closed { 0.111 } else { h + 0.062 } + lift + asymmetry * s;
    let brows = m.positions.len();
    let brow = mix(
        d.hair_color,
        INK,
        if d.hair_color > 0xb00000 { 0.57 } else { 0.36 },
    );
    f.panel(
        m,
        [mix(brow, INK, 0.39), brow],
        [s * (x - 0.135), s * (x + 0.143)],
        0.018,
        |t| {
            let arch_t = if t < peak {
                t / peak
            } else {
                (1. - t) / (1. - peak)
            };
            let mut q = height + (t - 0.55) * rise;
            q += arch
                * if fierce || weight > 0.056 {
                    arch_t
                } else {
                    arch_t * (2. - arch_t)
                };
            let root = (t * 15.).clamp(0., 1.);
            let r = weight * root * (1.14 + 0.21 * t) * (1. - t).sqrt() * 0.60;
            [q - r, q + r]
        },
    );
    m.finish(brows, super::Layer::Brow);
    if f.mature || closed && !f.young {
        let q = y - if closed { 0.023 } else { h + 0.026 };
        f.panel(m, [crease; 2], [at(0.047), at(1.023)], 0.008, |t| {
            let lo = q + t * t * 0.044;
            [lo, lo + (1. - t) * t * 0.037]
        });
        if f.mature {
            for (dy, slant) in [(0., -0.013), (-0.029, -0.028)] {
                f.panel(m, [crease; 2], [at(1.036), at(1.419)], 0.008, |t| {
                    let p = y - 0.012 + dy + slant * t;
                    [p, p + (1. - t) * 0.011]
                });
            }
        }
    }
}
