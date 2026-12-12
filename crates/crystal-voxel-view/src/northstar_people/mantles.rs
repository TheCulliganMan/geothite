//! Scalloped monarch wings, fur mantle and lined champion cape.
use super::super::surface::Stitch;
use super::{C, Design, Figure, GOLD, INK, Mark, Quat, S, WHITE, shade, v};
use std::f32::consts::PI;

pub(super) fn build(m: &mut Figure, d: &Design) {
    let wings = d.mark == Mark::Monarch;
    let wool = d.source == "mn_leader_orlis";
    let champion = d.mark == Mark::Cape;
    let c = if wings { INK } else { d.trim };
    let n = if wings { 100 } else { 60 };
    let folds = if wings { 10. } else { 6. };
    let vertical = if wings {
        1.636
    } else if wool {
        1.43
    } else if champion {
        1.981
    } else {
        1.349
    };
    let width = if wings {
        1.522
    } else if wool {
        0.958
    } else if champion {
        1.239
    } else {
        0.889
    };
    let surface = |i: usize, j: usize, inside: bool| {
        let u = i as f32 / n as f32;
        let t = j as f32 / 20.;
        let s = 2. * u - 1.;
        let a = s * if wings {
            1.291
        } else if wool {
            0.793
        } else {
            0.96
        };
        let element = folds * u;
        let scallop = (element * PI).sin().abs();
        let fold = if wings {
            0.048 * (1. - scallop)
        } else {
            0.102 * (element * 2. * PI + 0.58 * t).cos()
        };
        let x = s * 0.306 * (1. - t)
            + (if wings { a.sin() } else { s }) * width * t
            + if champion { 0.085 * t * t } else { 0. };
        let drop = if wings {
            a.cos() * (vertical + 0.175 * scallop)
        } else {
            vertical * (1. - 0.273 * s * s) + fold * 0.717
        };
        let y = 2.433 - t * drop - 0.067 * s * s;
        let z = -0.237
            - (if champion || wool { 0.553 } else { 0.351 }) * t.sqrt()
            - fold * (0.32 + t * 0.92)
            - 0.144 * s.abs() * (t * 0.623)
            + if inside { 0.012 } else { -0.012 };
        let light = if wings {
            0.939 + 0.177 * scallop
        } else {
            0.982 + fold * 1.981
        };
        let color = if wings {
            if i.is_multiple_of(10)
                || !(2..18).contains(&j)
                || ((14..=15).contains(&j) && (i % 10 < 3 || i % 10 > 7))
            {
                INK
            } else if j >= 14 {
                0xffb424
            } else if j < 5 {
                0xbe4420
            } else {
                0xf5760c
            }
        } else if wool {
            if inside { 0xcc9b61 } else { WHITE }
        } else if j >= 17 || i <= 1 || i >= n - 1 {
            d.accent
        } else if inside {
            shade(c, 0.746)
        } else {
            c
        };
        Stitch::new(v(x, y, z), S, color)
            .blend(C, (t * 1.686).min(0.964))
            .lit(light)
    };
    // Columns travel from left to right. Rows travel down the back.
    for inside in [false, true] {
        m.fabric(n, 20, inside, |i, j| surface(i, j, inside));
    }
    for j in [0, 20] {
        m.fabric(n, 1, j == 0, |i, k| surface(i, j, k == 1));
    }
    for i in [0, n] {
        m.fabric(1, 20, i == 0, |k, j| surface(i, j, k == 1));
    }
    if wings {
        for i in (0..10).flat_map(|k| [k * 10 + 2, k * 10 + 5, k * 10 + 8]) {
            let p = surface(i, 19, true).p;
            let r = if i % 10 == 5 { 0.041 } else { 0.029 };
            m.oval(C, WHITE, p, v(r, r, 0.054));
        }
        for i in (10..100).step_by(10) {
            let p = |j| surface(i, j, true).p;
            for j in [3, 7, 11, 15] {
                m.line(C, INK, p(j), p(j + 4), 0.019);
            }
        }
    }
    for s in [-1., 1.] {
        let fur = if wool { 0.154 } else { 0.082 };
        m.turned(
            S,
            c,
            v(0.274 * s, 2.429, -0.061),
            v(0.278, fur, 0.31),
            Quat::from_rotation_z(-0.361 * s),
        );
        let hem = if wings { 0xfa8526 } else { d.accent };
        if !wool {
            m.taper(
                S,
                hem,
                v(0.168 * s, 2.393, 0.317),
                v(0.491 * s, 2.313, 0.036),
                0.031,
                0.017,
            );
        }
        if champion {
            let p = v(0.201 * s, 2.324, 0.334);
            m.oval(S, 0x863919, p, v(0.124, 0.121, 0.042));
            m.oval(S, GOLD, p + v(0., 0.007, 0.016), v(0.113, 0.112, 0.048));
            m.oval(S, 0xffda5b, p + v(0., 0.01, 0.054), v(0.074, 0.071, 0.025));
            m.oval(S, WHITE, p + v(0.018, 0.044, 0.076), v(0.027, 0.017, 0.007));
            for y in [2.351, 2.271] {
                m.line(
                    S,
                    GOLD,
                    v(0.149 * s, y, 0.357),
                    v(0., y - 0.063, 0.392),
                    0.024,
                );
            }
        }
    }
    if wool {
        for s in [-1., 1.] {
            for i in 0..3 {
                let p = v(0.053 * s, 2.18 + i as f32 * 0.076, 0.379);
                m.turned(
                    S,
                    GOLD,
                    p,
                    v(0.052, 0.112, 0.045),
                    Quat::from_rotation_z(-0.913 * s),
                );
            }
        }
        m.oval(S, 0xffc756, v(0., 2.366, 0.379), v(0.056, 0.112, 0.04));
    } else if !champion {
        m.oval(S, GOLD, v(0., 2.356, 0.301), v(0.108, 0.098, 0.064));
        m.oval(S, 0xfdce54, v(0., 2.373, 0.356), v(0.067, 0.062, 0.032));
    }
}
pub(super) fn scarf(m: &mut Figure, a: u32) {
    m.oval(S, a, v(0., 2.517, -0.002), v(0.406, 0.117, 0.326));
    m.oval(
        S,
        shade(a, 0.91),
        v(0.077, 2.445, 0.093),
        v(0.335, 0.106, 0.258),
    );
    for k in [0., 1.] {
        for back in [false, true] {
            m.fabric(20, 6, back, |i, j| {
                let t = i as f32 / 20.;
                let u = j as f32 / 6.;
                let x = -0.156 - t * (1.207 - k * 0.162) + 0.042 * (u * PI).sin();
                let y = 2.513 - (0.223 + k * 0.329) * t
                    + 0.097 * (5.51 * t + k * 2.05).sin()
                    + (0.152 + 0.113 * t) * (u - 0.5);
                let z = -0.125 - t * 0.434 - 0.096 * (t * PI).sin() + 0.042 * (u * PI).sin();
                let color = if j == 0 || i == 19 { 0xe38614 } else { a };
                Stitch::new(v(x, y, z), S, color).lit(1.05 - k * 0.186 - 0.244 * (u - 0.703).abs())
            });
        }
    }
}
