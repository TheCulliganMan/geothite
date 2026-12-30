//! Fitted yokes, league insignia and field-club patches. Preserve the
//! sprite's front silhouette even on a small, rear-facing field model.
use super::{Bodice, Cut, Design, Figure, Mark, Stitch, WHITE, bind, shade, v};

struct Tailor<'a> {
    coat: &'a Bodice,
    mesh: &'a mut Figure,
}
impl Tailor<'_> {
    // Turn the thread into the cloth at both edges. The center of a
    // patch keeps its own relief even where two colors cross.
    fn stitch(coat: &Bodice, x: f32, y: f32, color: u32, rise: f32, edge: bool) -> Stitch {
        let (center, depth) = coat.contour(x, y);
        let h = if edge { -0.003 } else { rise * 0.65 };
        let (a, b, t) = bind(y);
        Stitch::new(v(x, y, center - depth - h), a, color).blend(b, t)
    }

    // Each panel follows the coat cross section and its spine blend.
    fn panel(&mut self, c: u32, rise: f32, rows: &[(f32, f32, f32)]) {
        let coat = self.coat;
        self.mesh.fabric(8, rows.len() - 1, true, |i, j| {
            let (y, l, r) = rows[j];
            let u = [0., 0.045, 0.17, 0.33, 0.5, 0.67, 0.83, 0.955, 1.][i];
            let edge = i == 0 || i == 8;
            Self::stitch(coat, l + (r - l) * u, y, c, rise, edge)
                .lit(if edge { 0.846 } else { 1. })
        });
    }
    // Thin strips are split along their length to avoid cutting across
    // the convex surface, particularly in running and cycling poses.
    fn bar(&mut self, c: u32, rise: f32, (x, y): (f32, f32), (u, v2): (f32, f32), r: f32) {
        let x0 = x;
        let y0 = y;
        let dx = u - x;
        let dy = v2 - y;
        let len = dx.hypot(dy);
        let coat = self.coat;
        self.mesh.fabric(4, 5, true, |i, j| {
            let d = [-1., -0.85, 0., 0.85, 1.][i] * r / len;
            let t = j as f32 * 0.2;
            let x = x0 + dx * t + dy * d;
            let y = y0 + dy * t - dx * d;
            Self::stitch(coat, x, y, c, rise, i == 0 || i == 4)
                .lit(if i == 2 { 1.12 } else { 0.84 })
        });
    }
    fn star(&mut self, c: u32, center: f32, r: f32) {
        for (width, height, z) in [(r, 0.235 * r, 0.030), (0.203 * r, r * 1.188, 0.035)] {
            self.panel(
                c,
                z,
                &[
                    (center - height, -0.004, 0.004),
                    (center, -width, width),
                    (center + height, -0.004, 0.004),
                ],
            );
        }
    }
    fn ridge(&mut self, c: u32, y: f32, r: f32) {
        for s in [-1., 1.] {
            self.bar(c, 0.031, (s * r, y), (0., y + r * 0.69), 0.019);
        }
    }
    fn water(&mut self, c: u32, y: f32) {
        for s in [-1., 1.] {
            self.bar(c, 0.031, (0., y), (0.084 * s, y + 0.028), 0.014);
            self.bar(c, 0.032, (0.084 * s, y + 0.028), (0.17 * s, y), 0.014);
        }
    }
    fn bloom(&mut self, c: u32, seed: u32) {
        for i in 0..5 {
            let a = i as f32 * std::f32::consts::TAU / 5.;
            let (x, y) = a.sin_cos();
            self.bar(
                c,
                0.027,
                (x * 0.031, 2.052 + y * 0.031),
                (x * 0.112, 2.052 + y * 0.112),
                0.029,
            );
        }
        self.panel(
            seed,
            0.038,
            &[
                (2.004, -0.013, 0.013),
                (2.052, -0.054, 0.054),
                (2.1, -0.013, 0.013),
            ],
        );
    }
}
pub(super) fn sew(mesh: &mut Figure, d: &Design, coat: &Bodice) {
    if matches!(d.mark, Mark::Monarch | Mark::Cape | Mark::Guitar) || d.source == "mn_leader_orlis"
    {
        return;
    }
    let mut p = Tailor { coat, mesh };
    let sport = matches!(d.cut, Cut::Race | Cut::Track | Cut::Jersey);
    let dress = matches!(d.cut, Cut::Skirt | Cut::Dress | Cut::Robe);
    let uniform = matches!(
        d.cut,
        Cut::Peacoat | Cut::Police | Cut::Formal | Cut::Blazer | Cut::Coat
    );
    let seam = shade(d.top, 0.685);
    let cloth = shade(d.top, 1.135);
    let edge = if sport || d.mark == Mark::Whistle {
        d.trim
    } else {
        seam
    };
    let c = if d.top == d.accent { WHITE } else { d.accent };
    // Cut a shallow saddle into the shoulder panel. Coats have a vent
    // below the yoke, dresses tuck high under the shoulder blades.
    if !matches!(d.cut, Cut::Work) && d.mark != Mark::Rescue {
        for s in [-1., 1.] {
            let h = if sport {
                2.193
            } else if dress {
                2.263
            } else {
                2.242
            };
            let tip = (s * 0.31, 2.328);
            p.bar(edge, 0.014, (0., h), tip, if sport { 0.037 } else { 0.018 });
            p.bar(cloth, 0.017, (0., h + 0.034), (s * 0.31, 2.357), 0.014);
            if uniform || dress {
                p.bar(seam, 0.012, (s * 0.152, 1.607), (s * 0.258, 2.292), 0.011);
                p.bar(cloth, 0.013, (s * 0.17, 1.606), (s * 0.276, 2.29), 0.008);
            } else if sport {
                p.bar(d.trim, 0.017, (s * 0.263, 1.553), (s * 0.323, 1.951), 0.026);
                p.bar(c, 0.018, (s * 0.323, 1.951), (s * 0.285, 2.024), 0.023);
            }
        }
    }
    if matches!(d.mark, Mark::Net | Mark::Pack) || d.cut == Cut::Work {
        return;
    }
    match d.source {
        "mn_leader_varel" => {
            p.star(c, 2.07, 0.117);
            p.water(WHITE, 1.927);
            p.water(d.accent, 1.853);
        }
        "mn_leader_avrin" => {
            p.panel(
                c,
                0.03,
                &[
                    (1.844, 0.084, 0.092),
                    (2.054, -0.11, 0.038),
                    (2.066, -0.097, 0.071),
                ],
            );
            p.panel(
                c,
                0.032,
                &[
                    (2.019, -0.062, 0.102),
                    (2.043, -0.036, 0.122),
                    (2.184, -0.099, -0.021),
                ],
            );
        }
        "mn_leader_brannic" | "mn_elite_halden" | "mn_elite_veil" => {
            p.star(c, 2.039, 0.134);
            for s in [-1., 1.] {
                p.bar(d.trim, 0.029, (s * 0.142, 1.972), (0., 1.844), 0.016);
            }
        }
        "mn_leader_saven" | "mn_portrait_skier" | "mn_portrait_boarder" => {
            p.ridge(WHITE, 2.006, 0.182);
            p.ridge(c, 1.904, 0.118);
        }
        "mn_leader_sivren" => {
            p.bar(WHITE, 0.026, (0., 1.927), (0., 2.17), 0.036);
            p.bar(WHITE, 0.028, (-0.099, 2.05), (0.099, 2.05), 0.037);
        }
        "mn_leader_norek" | "mn_portrait_sailor" | "mn_resident_sailor" => {
            p.star(c, 2.075, 0.089);
            p.water(d.trim, 1.932);
        }
        "mn_prof_tamarack" | "mn_resident_fishing_guru" | "mn_portrait_hiker" => {
            for y in [1.911, 1.999, 2.09] {
                p.ridge(d.trim, y, (2.25 - y) * 0.41);
            }
            p.bar(c, 0.034, (0., 1.841), (0., 1.966), 0.014);
        }
        _ if d.source.contains("_ice_") => {
            for i in 0..3 {
                let (x, y) = (i as f32 * std::f32::consts::PI / 3.).sin_cos();
                p.bar(
                    0xb9e6f9,
                    0.029,
                    (x * 0.141, 2.023 + y * 0.141),
                    (-x * 0.141, 2.023 - y * 0.141),
                    0.021,
                );
            }
        }
        _ if sport
            || matches!(
                d.mark,
                Mark::Star | Mark::Watch | Mark::Sport | Mark::Juggle
            ) =>
        {
            p.star(c, 2.016, 0.12);
        }
        _ if d.cut == Cut::Police || d.mark == Mark::Badge => {
            p.ridge(d.trim, 2.042, 0.121);
            p.ridge(c, 1.954, 0.121);
        }
        _ if dress || d.mark == Mark::Pin => p.bloom(d.trim, c),
        _ if d.cut == Cut::Gi => {
            p.panel(
                shade(d.top, 0.63),
                0.019,
                &[
                    (1.864, -0.153, 0.153),
                    (2.1, -0.154, 0.154),
                    (2.2, -0.153, 0.153),
                ],
            );
            p.star(c, 2.034, 0.107);
        }
        _ if uniform => {
            p.bar(seam, 0.012, (0., 1.593), (0., 2.22), 0.01);
            p.bar(cloth, 0.013, (0.019, 1.593), (0.019, 2.22), 0.008);
        }
        _ => {
            p.panel(
                cloth,
                0.015,
                &[(2.026, -0.076, 0.076), (2.075, -0.075, 0.075)],
            );
            p.panel(c, 0.019, &[(2.036, -0.051, 0.051), (2.062, -0.051, 0.051)]);
        }
    }
}
