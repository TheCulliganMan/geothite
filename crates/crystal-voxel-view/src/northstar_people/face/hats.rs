use super::super::surface::Stitch;
use super::Vec3;
use super::sculpt::{arc, pigment, side, vertex};
use super::{Design, Figure, H, Hat, INK, Mark, Quat, Ring, WHITE, shade, v};
use super::{GOLD, mix};
use crystal_render_api::{PlayerHair, PlayerStyle};

// Exact original field hat-band swatch #673f29 for the forager; the
// default straw designs keep their own established blue accents.
fn straw_band(source: &str) -> u32 {
    if source == "mn_var_forager" { 0x673f29 } else { 0x25488f }
}

pub(super) fn draw(
    m: &mut Figure,
    d: &Design,
    style: Option<PlayerStyle>,
    cap_front: Option<u32>,
) {
    let accent = style.map(|_| d.accent);
    // A selectable cap can sit over any of the longer hairstyles. Give it
    // enough room at the back while keeping the bill and badge in place.
    let ease = if accent.is_some() { 0.046 } else { 0. };
    let c = accent.unwrap_or(match d.hat {
        Hat::Bucket | Hat::Straw if d.source.starts_with("mn_var_") => d.trim,
        Hat::Hardhat if d.source == "mn_var_smelter" => d.trim,
        Hat::Hardhat if d.source.starts_with("mn_var_") => {
            if d.source == "mn_var_ore_surveyor" {
                0xfff0cf
            } else {
                d.accent
            }
        }
        Hat::Cycle if matches!(d.source, "mn_city_cyclist_f_wardrobe_braid" | "mn_city_cyclist_f_wardrobe_basket") => d.accent,
        Hat::Alpine if matches!(d.source, "mn_var_park_ranger" | "mn_var_river_warden_wardrobe_noah") => d.top,
        Hat::Hardhat if d.mark != Mark::Lamp => WHITE,
        Hat::Nurse | Hat::Alpine => WHITE,
        Hat::Straw => 0xe5ad59,
        Hat::Bucket => 0x188983,
        Hat::Band if d.mark == Mark::Wrap => WHITE,
        Hat::Band => d.accent,
        Hat::Sailor => 0x20335e,
        Hat::Visor if d.source == "mn_portrait_executive_m" => INK,
        Hat::Turban => 0x41318a,
        _ => d.top,
    });
    let start = m.positions.len();
    if style.is_none()
        && matches!(
            d.source,
            "mn_resident_nurse_wardrobe_blue" | "mn_resident_nurse_wardrobe_deep"
        )
    {
        scrub_cap(m, d);
    } else if style.is_none() && super::super::occupation_authored::hardhat(m, d, c) {
        if d.mark != Mark::Lamp {
            badge(m, d);
        }
    } else {
        match d.hat {
            Hat::None | Hat::Goggles => {}
            Hat::Band => band(m, c),
            Hat::Nurse => {
                m.block(H, c, v(0., 3.765, 0.218), v(0.363, 0.151, 0.225));
                m.block(H, d.accent, v(0., 3.792, 0.451), v(0.091, 0.028, 0.012));
                m.block(H, d.accent, v(0., 3.792, 0.452), v(0.028, 0.088, 0.012));
            }
            Hat::Hood => hood(m, d, c),
            _ => {
                let wrap = matches!(
                    d.hat,
                    Hat::Bucket | Hat::Alpine | Hat::Top | Hat::Straw | Hat::Hardhat
                );
                let ranger = d.semantic_source() == "mn_var_field_ranger";
                if d.hat == Hat::Cap && (style.is_some() || ranger) {
                    super::super::authored_wardrobe::cap(m, d, c, ranger, cap_front);
                } else {
                    crown(m, d, c, ease);
                    if wrap
                        || matches!(
                            d.hat,
                            Hat::Cap | Hat::Backcap | Hat::Visor | Hat::Cycle | Hat::Sailor
                        )
                    {
                        let brim_ink = match d.source {
                            "mn_var_smelter" => 0x6b2e28,
                            "mn_var_picnicker_ochre" => d.accent,
                            _ => c,
                        };
                        brim(m, d, brim_ink, wrap, ease);
                    }
                    if matches!(d.hat, Hat::Hardhat | Hat::Cycle) {
                        helmet(m, d, c, ease);
                    }
                }
                // The ponytail's tie occupies the pompom opening.
                if d.hat == Hat::Knit && style.is_none_or(|s| s.haircut != PlayerHair::HighPony) {
                    m.oval(H, d.accent, v(0., 3.936, 0.), v(0.142, 0.152, 0.142));
                }
                if d.mark == Mark::Lamp {
                    m.oval(H, INK, v(0., 3.583, 0.589), v(0.182, 0.171, 0.086));
                    m.oval(H, 0xffe898, v(0., 3.583, 0.646), v(0.138, 0.132, 0.053));
                } else if d.hat == Hat::Cap && (style.is_some() || ranger) {
                    cap_patch(m, d.accent, cap_front.is_some());
                } else {
                    badge(m, d);
                }
            }
        }
    }
    if matches!(
        d.hat,
        Hat::Visor
            | Hat::Cap
            | Hat::Sailor
            | Hat::Cycle
            | Hat::Bucket
            | Hat::Top
            | Hat::Straw
            | Hat::Alpine
            | Hat::Hardhat
    ) {
        // The avatar's larger anime face needs an unobscured brows/eyes
        // silhouette at the native steep camera. Set the cap back slightly,
        // without tipping every occupational helmet or character costume.
        let tilt = Quat::from_rotation_x(if style.is_some() && d.hat == Hat::Cap {
            -0.155
        } else {
            -0.076
        });
        let pivot = v(0., 3.37, 0.);
        for (p, n) in m.positions[start..].iter_mut().zip(&mut m.normals[start..]) {
            *p = (pivot + tilt * (Vec3::from_array(*p) - pivot)).to_array();
            *n = (tilt * Vec3::from_array(*n)).to_array();
        }
    }
    if d.hat == Hat::Goggles || d.mark == Mark::Goggles {
        let y = if d.hat == Hat::Goggles { 3.468 } else { 3.546 };
        m.line(H, INK, v(-0.33, y, 0.554), v(0.33, y, 0.554), 0.055);
        for s in [-1., 1.] {
            let p = v(0.211 * s, y, 0.568);
            m.oval(H, INK, p, v(0.204, 0.173, 0.072));
            m.oval(
                H,
                if d.mark == Mark::Goggles {
                    d.accent
                } else {
                    0x1a9fc0
                },
                p + v(0., 0., 0.039),
                v(0.166, 0.135, 0.068),
            );
            m.oval(
                H,
                0xb3f9ff,
                p + v(-0.045, 0.043, 0.099),
                v(0.065, 0.027, 0.018),
            );
            m.turned(
                H,
                0xd8ffff,
                p + v(0.054, 0.011, 0.104),
                v(0.019, 0.053, 0.012),
                Quat::from_rotation_z(-0.615),
            );
            m.hoop(
                H,
                if d.hat == Hat::Goggles {
                    0x377da1
                } else {
                    0x654799
                },
                p + v(0., 0., 0.061),
                0.162,
                0.132,
                0.012,
            );
        }
    }
}

/// Sew both colors into one curved surface. The outline folds into the
/// six-panel dome so even the tips stay attached in a full profile turn.
fn cap_patch(m: &mut Figure, backing: u32, starter: bool) {
    let (points, radius, thread) = if starter {
        (5, 0.137, GOLD)
    } else {
        (4, 0.112, WHITE)
    };
    let sectors = points * 2;
    let half = std::f32::consts::PI / sectors as f32;
    let tip = 0.81 * radius;
    let inset = if starter { 0.43 } else { 0.27 };
    m.fabric(4 * sectors, 6, false, |i, row| {
        let theta = i as f32 * half * 0.5;
        let (x, y) = theta.sin_cos();
        // Intersect this ray with the straight edge of a star point.
        let angle = i % 8;
        let a = angle.min(8 - angle) as f32 * half * 0.5;
        let edge = tip * inset * (2. * half).sin()
            / (a.sin() + inset * (2. * half - a).sin());
        let (r, height, color) = match row {
            0 => (0., 0.018, thread),
            1 => (0.56 * edge, 0.018, thread),
            2 => (edge, 0.016, thread),
            3 => (edge + 0.004, 0.012, backing),
            4 => (0.5 * (edge + radius), 0.012, backing),
            5 => (radius - 0.004, 0.010, backing),
            _ => (radius, -0.008, backing),
        };
        // Profile fitted through the front seam of the authored crown.
        let x = x * r;
        let y = y * r * 0.81;
        let z = 0.501 - y * (0.61 + y * (2.41 + 5.30 * y)) - 0.58 * x * x;
        Stitch::new(v(x, 3.585 + y, z + height), H, color)
    });
}

// Capture the cap silhouette before applying the individual uniform insignia.
fn crown(m: &mut Figure, d: &Design, c: u32, ease: f32) {
    let peaked = matches!(d.hat, Hat::Visor | Hat::Sailor);
    let rows = match d.hat {
        Hat::Top => [
            (3.342, 0.587),
            (3.398, 0.603),
            (3.585, 0.573),
            (3.808, 0.592),
            (4.006, 0.622),
            (4.054, 0.606),
            (4.062, 0.525),
        ],
        Hat::Visor | Hat::Sailor => [
            (3.332, 0.598),
            (3.427, 0.628),
            (3.491, 0.677),
            (3.571, 0.724),
            (3.657, 0.686),
            (3.737, 0.544),
            (3.782, 0.218),
        ],
        Hat::Straw | Hat::Bucket | Hat::Alpine => [
            (3.342, 0.621),
            (3.397, 0.623),
            (3.54, 0.606),
            (3.69, 0.589),
            (3.791, 0.53),
            (3.853, 0.438),
            (3.855, 0.31),
        ],
        Hat::Knit => [
            (3.342, 0.599),
            (3.412, 0.637),
            (3.57, 0.614),
            (3.678, 0.554),
            (3.815, 0.417),
            (3.893, 0.254),
            (3.938, 0.115),
        ],
        _ => [
            (3.345, 0.615),
            (3.398, 0.641),
            (3.553, 0.629),
            (3.687, 0.567),
            (3.787, 0.446),
            (3.858, 0.288),
            (3.89, 0.102),
        ],
    };
    if matches!(d.hat, Hat::Cap | Hat::Backcap) {
        cap(m, c, ease, &rows);
    } else {
        let rings = rows.map(|(y, w)| Ring::at(H, v(0., y, -ease), w, w * 0.935 + ease));
        m.loft(c, Quat::IDENTITY, 28, 1., &rings);
    }
    if peaked {
        let band = if d.source == "mn_leader_norek" {
            0xf6ab21
        } else if d.source == "mn_portrait_ice_agent" {
            WHITE
        } else {
            mix(c, INK, 0.58)
        };
        let rows = [
            (3.347, 0.62),
            (3.365, 0.641),
            (3.423, 0.656),
            (3.442, 0.643),
        ]
        .map(|(y, z)| Ring::at(H, v(0., y, 0.), z, z * 0.96));
        m.loft(band, Quat::IDENTITY, 28, 1., &rows);
        for s in [-1., 1.] {
            m.oval(H, GOLD, v(s * 0.518, 3.403, 0.387), v(0.047, 0.044, 0.035));
        }
    } else if matches!(
        d.hat,
        Hat::Knit | Hat::Straw | Hat::Alpine | Hat::Top | Hat::Bucket
    ) {
        let band = match d.hat {
            Hat::Straw => straw_band(d.source),
            Hat::Alpine => d.top,
            Hat::Bucket => 0x193457,
            Hat::Top => GOLD,
            _ => d.trim,
        };
        let rings = [
            (3.358, 0.625),
            (3.387, 0.651),
            (3.471, 0.655),
            (3.49, 0.621),
        ]
        .map(|(y, w)| Ring::at(H, v(0., y, -ease), w, w * 0.94 + ease));
        if d.hat != Hat::Knit {
            m.loft(band, Quat::IDENTITY, 26, 1., &rings);
        } else {
            knit(m, c, band, ease);
            let rings = [(3.596, 0.621), (3.648, 0.601)]
                .map(|(y, w)| Ring::at(H, v(0., y, -ease), w, w * 0.951 + ease));
            m.loft(d.accent, Quat::IDENTITY, 28, 1., &rings);
        }
    }
    if matches!(d.hat, Hat::Cap | Hat::Backcap) {
        let dir = if d.hat == Hat::Backcap { -1. } else { 1. };
        m.oval(H, d.accent, v(0., 3.891, -ease), v(0.068, 0.045, 0.063));
        if dir < 0. {
            m.oval(H, INK, v(0., 3.41, 0.576), v(0.205, 0.139, 0.049));
            m.block(H, d.accent, v(0., 3.365, 0.608), v(0.229, 0.039, 0.025));
            for j in -2..=2 {
                m.oval(
                    H,
                    INK,
                    v(0.065 * j as f32, 3.368, 0.632),
                    v(0.012, 0.012, 0.008),
                );
            }
        }
    }
}

fn badge(m: &mut Figure, d: &Design) {
    let navy = 0x122542;
    let captain = d.source == "mn_leader_norek";
    if captain || d.hat == Hat::Sailor {
        let z = 0.695;
        m.hoop(H, GOLD, v(0., 3.649, z), 0.034, 0.034, 0.013);
        m.line(H, GOLD, v(0., 3.627, z), v(0., 3.49, z), 0.016);
        m.line(H, GOLD, v(-0.063, 3.587, z), v(0.063, 3.587, z), 0.012);
        arc(
            m,
            GOLD,
            [v(-0.103, 3.55, z), v(0., 3.435, z), v(0.103, 3.55, z)],
            0.016,
        );
        for s in [-1., 1.] {
            m.taper(
                H,
                GOLD,
                v(s * 0.081, 3.542, z),
                v(s * 0.111, 3.579, z),
                0.025,
                0.002,
            );
        }
    } else if d.source == "mn_portrait_ice_agent" {
        for i in 0..3 {
            let a = i as f32 * std::f32::consts::PI / 3.;
            let p = v(0., 3.58, 0.686);
            let delta = v(0.107 * a.sin(), 0.107 * a.cos(), 0.);
            m.line(H, WHITE, p - delta, p + delta, 0.014);
        }
    } else if d.hat == Hat::Visor {
        let shield = [
            (3.492, 0.018),
            (3.539, 0.087),
            (3.658, 0.105),
            (3.671, 0.083),
        ]
        .map(|(y, r)| Ring::at(H, v(0., y, 0.681), r, 0.019));
        m.loft(GOLD, Quat::IDENTITY, 12, 0.68, &shield);
        m.turned(
            H,
            navy,
            v(0., 3.591, 0.704),
            v(0.038, 0.049, 0.009),
            Quat::from_rotation_z(0.41),
        );
    } else if matches!(d.hat, Hat::Cap | Hat::Turban) {
        m.oval(H, d.accent, v(0., 3.585, 0.569), v(0.114, 0.112, 0.044));
        for (x, y) in [(0.067, 0.018), (0.017, 0.083)] {
            m.oval(H, WHITE, v(0., 3.588, 0.616), v(x, y, 0.011));
        }
    }
}

// One continuous reflective stripe follows the crown, including its back.
fn helmet(m: &mut Figure, d: &Design, base: u32, ease: f32) {
    let hard = d.hat == Hat::Hardhat;
    let stripe = if d.source == "mn_leader_torven" {
        d.accent
    } else if hard {
        shade(base, 0.79)
    } else {
        d.accent
    };
    let first = m.positions.len() as u32;
    let profile = [
        (3.401, 0.598),
        (3.554, 0.589),
        (3.687, 0.531),
        (3.788, 0.419),
        (3.859, 0.269),
        (3.891, 0.096),
        (3.891, -0.096),
        (3.859, -0.269),
        (3.788, -0.419),
        (3.687, -0.531),
        (3.554, -0.589),
        (3.401, -0.598),
    ];
    let size = if hard { 0.091 } else { 0.066 };
    let paint = [
        shade(stripe, 0.57),
        shade(stripe, 0.91),
        stripe,
        shade(stripe, 0.93),
        shade(stripe, 0.61),
    ];
    for (j, (y, z)) in profile.into_iter().enumerate() {
        let n = v(0., y - 3.385, z * 0.85).normalize();
        let z = z + ease * (z / 0.598 - 1.);
        for (i, color) in paint.into_iter().enumerate() {
            let u = i as f32 * 0.5 - 1.;
            let p = v(u * size, y, z) + n * (0.014 - 0.013 * u * u);
            vertex(m, p, n, pigment(color));
            if i < 4 && j + 1 < profile.len() {
                let a = first + (j * 5 + i) as u32;
                m.indices.extend([a, a + 1, a + 5, a + 1, a + 6, a + 5]);
            }
        }
    }
    for s in [-1., 1.] {
        if hard {
            m.oval(
                H,
                shade(base, 0.66),
                v(s * 0.565, 3.471, 0.257),
                v(0.038, 0.042, 0.035),
            );
        } else {
            // These recessed marks follow the helmet's curved panels.
            for angle in [0.47_f32, 0.974] {
                let base = m.positions.len() as u32;
                let color = pigment(shade(d.top, 0.27));
                for j in 0..=12 {
                    let t = j as f32 / 12.;
                    let y = 3.502 + t * 0.288;
                    let w = if y <= 3.553 {
                        0.629 + (3.553 - y) * 0.078
                    } else if y <= 3.687 {
                        0.629 - (y - 3.553) * 0.4627
                    } else {
                        0.567 - (y - 3.687) * 1.21
                    };
                    for side in [-1., 1.] {
                        let a = s * (angle + (t - 0.50) * 0.19)
                            + side * (0.001 + 0.067 * (4. * t * (1. - t)).sqrt());
                        let n = v(a.sin(), 0.28 + t * 0.81, a.cos()).normalize();
                        let p = v(
                            (w + 0.009) * a.sin(),
                            y,
                            (w * 0.935 + ease + 0.009) * a.cos() - ease,
                        );
                        vertex(m, p, n, color);
                    }
                    if j < 12 {
                        let a = base + 2 * j;
                        m.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
                    }
                }
            }
        }
    }
}

fn hood(m: &mut Figure, d: &Design, c: u32) {
    m.oval(H, c, v(0., 3.262, -0.246), v(0.69, 0.729, 0.564));
    m.oval(H, c, v(0., 3.66, 0.036), v(0.55, 0.286, 0.427));
    let rim = if d.source == "mn_elite_veil" {
        GOLD
    } else {
        d.trim
    };
    for s in [-1., 1.] {
        m.turned(
            H,
            c,
            v(0.523 * s, 3.165, 0.046),
            v(0.178, 0.637, 0.448),
            Quat::from_rotation_z(0.194 * s),
        );
        for (t, color, r) in [
            (-0.052, shade(c, 0.68), 0.069),
            (0., c, 0.083),
            (0.012, rim, 0.034),
        ] {
            let z = if r < 0.05 { 0.544 } else { 0.466 };
            arc(
                m,
                color,
                side(
                    s,
                    [
                        [0.598 + t, 2.624, z - 0.085],
                        [0.598 + t, 3.279, z],
                        [0.443 + t, 3.548, z],
                    ],
                ),
                r,
            );
            arc(
                m,
                color,
                side(
                    s,
                    [
                        [0.443 + t, 3.548, z],
                        [0.287 + t, 3.772, z],
                        [0., 3.794 + t, z],
                    ],
                ),
                r,
            );
        }
    }
}

// A rolled lip around a full brim, or a shorter, curved visor. Under the
// field camera the edge stays above the eyes. Its underside still meets
// the crown and reads as a separate shadow from a low angle.
fn brim(m: &mut Figure, d: &Design, c: u32, wrap: bool, ease: f32) {
    let turned = d.hat == Hat::Backcap;
    let straw = d.hat == Hat::Straw;
    let rim = if straw { 0xcb873b } else { mix(c, INK, 0.26) };
    let stitch = if straw { 0xffce79 } else { mix(c, WHITE, 0.18) };
    let base = if !wrap && d.source != "mn_var_picnicker_ochre" { shade(c, 0.78) } else { c };
    let rows = [
        (0., 0.012, base),
        (0.65, 0.018, base),
        (0.80, 0.017, stitch),
        (0.86, 0.015, base),
        (0.978, 0.011, base),
        (1., -0.004, rim),
        (0.984, -0.021, shade(rim, 0.87)),
        (0., -0.025, shade(rim, 0.78)),
    ];
    let cols = if wrap { 40 } else { 20 };
    m.fabric(cols, rows.len() - 1, !turned, |i, j| {
        let s = i as f32 / cols as f32;
        let (t, h, color) = rows[j];
        let (x, y, z) = if wrap {
            let (sn, cs) = (s * std::f32::consts::TAU).sin_cos();
            let outer = if straw {
                0.862
            } else if d.hat == Hat::Hardhat {
                0.725
            } else {
                0.738
            };
            let a = 0.544 + t * (outer - 0.544);
            let b = 0.498 + t * (if straw { 0.753 } else { 0.692 } - 0.498);
            let roll = if straw {
                0.021 * (3. * s * std::f32::consts::TAU).cos()
            } else {
                0.
            };
            (a * sn, 3.389 + h + t * (0.039 * cs.max(0.) + roll), b * cs)
        } else {
            let (sn, cs) = ((s - 0.5) * std::f32::consts::PI).sin_cos();
            let x = sn * (0.45 + 0.052 * t);
            let z = 0.287 + 0.162 * cs + t * (0.049 + 0.232 * cs);
            let y = 3.364 + h + cs * cs * (0.037 + 0.042 * t);
            (x, y, if turned { -z - 2. * ease } else { z })
        };
        Stitch::new(v(x, y, z), H, color)
    });
}

// A six-panel crown with an inset stitch at each join. The relief is
// formed by neighboring columns, so all seams meet at the button.
fn cap(m: &mut Figure, c: u32, ease: f32, rows: &[(f32, f32)]) {
    let seam = shade(c, 0.69);
    let high = mix(c, WHITE, 0.105);
    let count = 48;
    let first = m.positions.len();
    for (j, &(y, w)) in rows.iter().enumerate() {
        for i in 0..count {
            let k = i % 8;
            let centered = (i as f32 - 4.) * std::f32::consts::TAU / count as f32;
            let a = centered
                + match k {
                    1 => -0.083,
                    7 => 0.083,
                    _ => 0.,
                };
            let (sn, cs) = a.sin_cos();
            let r = w + if k == 0 { -0.006 } else { 0. };
            let pos = v(r * sn, y, (r * 0.935 + ease) * cs - ease);
            let col = match k {
                0 => seam,
                1 => high,
                7 => mix(c, INK, 0.06),
                _ => c,
            };
            let col = if j == 0 { shade(col, 0.72) } else { col };
            let n = v(sn, [0., 0.046, 0.16, 0.56, 1.51, 2.63, 6.2][j], cs).normalize();
            vertex(m, pos, n, pigment(col));
            if j + 1 < rows.len() {
                let p = (first + j * count + i) as u32;
                let q = (first + j * count + (i + 1) % count) as u32;
                let u = count as u32;
                m.indices.extend([p, q, p + u, q, q + u, p + u]);
            }
        }
    }
    let top = m.positions.len() as u32;
    vertex(m, v(0., 3.891, -ease), Vec3::Y, pigment(high));
    for i in 0..count as u32 {
        let a = top - count as u32;
        m.indices.extend([a + i, a + (i + 1) % count as u32, top]);
    }
}

fn knit(m: &mut Figure, c: u32, band: u32, ease: f32) {
    let rows = [
        (3.358, 0.625),
        (3.377, 0.645),
        (3.4, 0.651),
        (3.465, 0.651),
        (3.486, 0.648),
        (3.497, 0.621),
    ];
    let cols = 72;
    let seam = mix(band, c, 0.23);
    m.fabric(cols, rows.len() - 1, false, |i, j| {
        let (y, w) = rows[j];
        let a = i as f32 * std::f32::consts::TAU / cols as f32;
        let groove = i % 3 == 0;
        let r = w + if groove { -0.006 } else { 0.004 };
        let p = v(r * a.sin(), y, (r * 0.94 + ease) * a.cos() - ease);
        Stitch::new(p, H, if groove { seam } else { band }).lit(if j == 0 {
            0.64
        } else if i % 3 == 1 {
            1.09
        } else {
            1.
        })
    });
}

// Wrap under the front bangs and sit above the occipital hair. The two
// tapered ends twist out from a knot instead of piercing the rear curls.
/// The native 2D civilian wardrobe explicitly overlays a fitted surgical
/// cap for these two nominally Hat::None nurses. Use the same top swatch
/// and canonical white/red sewn patch, with the existing bob/puffs left
/// exposed at the edges. The shape belongs to the normal head joint.
fn scrub_cap(m: &mut Figure, d: &Design) {
    let rows = [
        (3.386, 0.497, 0.444),
        (3.400, 0.585, 0.528),
        (3.444, 0.605, 0.550),
        (3.550, 0.569, 0.516),
        (3.656, 0.425, 0.407),
        (3.738, 0.256, 0.255),
        (3.771, 0.038, 0.042),
    ]
    .map(|(y, x, z)| Ring::at(H, v(0., y, -0.024), x, z));
    m.loft(d.top, Quat::IDENTITY, 32, 0.91, &rows);
    let hem = [
        (3.380, 0.570, 0.515),
        (3.398, 0.600, 0.543),
        (3.432, 0.609, 0.556),
        (3.445, 0.603, 0.551),
    ]
    .map(|(y, x, z)| Ring::at(H, v(0., y, -0.024), x, z));
    m.loft(shade(d.top, 0.80), Quat::IDENTITY, 32, 0.91, &hem);
    // A raised sewn field patch, not a floating cross on the forehead.
    m.turned(
        H,
        0xfffafa,
        v(-0.147, 3.516, 0.516),
        v(0.090, 0.056, 0.019),
        Quat::from_rotation_y(-0.24),
    );
    m.turned(
        H,
        0xe5464b,
        v(-0.173, 3.516, 0.539),
        v(0.049, 0.034, 0.009),
        Quat::from_rotation_y(-0.24),
    );
}

fn band(m: &mut Figure, c: u32) {
    let shadow = mix(c, INK, 0.24);
    let light = mix(c, WHITE, 0.22);
    let cross = [
        (0.528, -0.046, shadow),
        (0.624, -0.058, shadow),
        (0.64, -0.042, c),
        (0.645, 0.017, c),
        (0.635, 0.051, light),
        (0.548, 0.047, shadow),
    ];
    m.fabric(40, cross.len() - 1, false, |i, j| {
        let a = i as f32 * std::f32::consts::TAU / 40.;
        let (sn, cs) = a.sin_cos();
        let (radius, h, color) = cross[j];
        let w = radius - 0.034;
        let p = v(
            w * sn,
            3.369 + h - 0.049 * sn + 0.029 * cs + 0.023 * (a * 3.).cos(),
            (w * 0.96 + 0.033) * cs - 0.033,
        );
        Stitch::new(p, H, color)
    });
    let knot = v(0.38, 3.323, -0.52);
    for s in [-1., 1.] {
        m.fabric(4, 8, false, |i, j| {
            let t = j as f32 / 8.;
            let (a, b) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
            let lift = 0.127 * s * t + (t * 3.63).sin() * 0.051 * s - 0.039 * t;
            let angle = s * t * 0.79;
            let width = 0.059 - 0.021 * t;
            let p = knot
                + v(
                    t * 0.469 + b * 0.013,
                    lift + b * width * angle.cos() - a * 0.013 * angle.sin(),
                    -t * 0.235 + a * 0.013 * angle.cos() + b * width * angle.sin(),
                );
            Stitch::new(
                p,
                H,
                if i == 2 {
                    shadow
                } else if i == 0 || i == 4 {
                    light
                } else {
                    c
                },
            )
        });
    }
    m.oval(H, c, knot, v(0.095, 0.087, 0.103));
}

#[cfg(test)]
mod clinical_tests {
    use super::*;
    #[test]
    fn field_scrub_cap_survives_hat_none_and_preserves_native_patch() {
        for id in [
            "mn_resident_nurse_wardrobe_deep",
            "mn_resident_nurse_wardrobe_blue",
        ] {
            let model = super::super::super::Model::find(id).expect("native nurse");
            let d = model.design();
            assert!(d.hat == Hat::None);
            let mut m = Figure::default();
            draw(&mut m, d, None, None);
            assert!(m.positions.len() > 250);
            assert!(m.joints.iter().all(|j| j[0] == H));
            assert!(m.colors.iter().any(|c| *c == pigment(d.top)));
            assert!(m.colors.iter().any(|c| *c == pigment(0xe5464b)));
            assert!(m.positions.iter().all(|p| p[1] > 3.3));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forager_straw_band_uses_original_wardrobe_pigment_only() {
        assert_eq!(straw_band("mn_var_forager"), 0x673f29);
        assert_eq!(straw_band("mn_var_orchard_keeper"), 0x25488f);
    }
}

#[cfg(test)]
mod exact_source_tests {
    use super::*;
    use crate::northstar_people::Model;

    #[test]
    fn ochre_picnicker_cap_retains_its_warm_native_brim_without_recoloring_other_caps() {
        let d = Model::find("mn_var_picnicker_ochre").unwrap().design();
        assert!(d.hat == Hat::Cap && d.top == 0xb56a41 && d.accent == 0xffdc84);
        let mut cap = Figure::default();
        draw(&mut cap, d, None, None);
        assert!(cap.colors.contains(&pigment(0xffdc84)));
        assert!(cap.colors.contains(&pigment(0xb56a41)) || cap.colors.contains(&pigment(mix(0xb56a41, WHITE, 0.105))));
        assert!(cap.joints.iter().all(|j| j[0] == H));
        let other = Model::find("mn_var_picnicker_cedar").unwrap().design();
        let mut unchanged = Figure::default();
        draw(&mut unchanged, other, None, None);
        assert!(!unchanged.colors.contains(&pigment(0xffdc84)));
    }
}
