//! Outfit pieces and surface patterns in the same bind space as the rig.
#[path = "embroidery.rs"]
mod embroidery;
#[path = "hems.rs"]
mod hems;
#[path = "limbs.rs"]
mod limbs;
use super::designs::{Cut, Design, Mark};
use super::detail::Layer;
use super::surface::{CHEST, Figure, HIPS, Ring, SHOULDERS, SIDES, SPINE, Stitch, shade};
use bevy::math::{Quat, Vec3, vec3 as v};
use crystal_render_api::PlayerBottoms;
pub(super) const INK: u32 = 0x242039;
pub(super) const WHITE: u32 = 0xfff5dc;
pub(super) const GOLD: u32 = 0xf3af38;

pub(super) fn build(m: &mut Figure, d: &Design) -> Bodice {
    let body = outfit(m, d, None);
    if crystal_render_api::northstar_cast::team_ice_source(d.source).is_some() {
        ice_winter_layers(m, d, &body);
        ice_frost_badges(m, &body);
    }
    // All inlays follow fitted bodice skin weights, rather than floating
    // shoulder panels. These three ordinary trainers carry real role clothing.
    match d.source {
        "mn_portrait_gentleman_wardrobe_faye" => {
            // Wine rosette with gold center and two ribbon tails on the blazer.
            body.paint(m, d.trim, 1., 0.025, &[(2.04,0.17,0.29),(2.16,0.15,0.31),(2.25,0.18,0.29)]);
            body.paint(m, d.accent, 1., 0.036, &[(2.12,0.20,0.26),(2.18,0.20,0.26)]);
            body.paint(m, d.trim, 1., 0.028, &[(1.91,0.15,0.21),(2.04,0.18,0.24)]);
        }
        "mn_var_river_warden_wardrobe_noah" => {
            for side in [-1.,1.] {
                body.paint(m,d.trim,side,0.035,&[(1.58,0.055,0.34),(1.82,0.052,0.375),(2.13,0.075,0.30),(2.33,0.135,0.25)]);
                body.paint(m,INK,side,0.048,&[(1.78,0.07,0.35),(1.82,0.07,0.35)]);
                body.paint(m,INK,side,0.048,&[(2.04,0.08,0.31),(2.08,0.08,0.31)]);
            }
        }
        "mn_portrait_pokefan_m_wardrobe_max" => {
            // Lavender between denim suspenders. A stitched pocket and
            // restrained brass buckles restore the actual bib silhouette.
            body.paint(m,d.trim,1.,0.025,&[(2.02,-0.28,0.28),(2.31,-0.32,0.32),(2.40,-0.20,0.20)]);
            for side in [-1.,1.] {
                body.paint(m,d.top,side,0.037,&[(2.01,0.13,0.26),(2.30,0.17,0.29),(2.40,0.15,0.22)]);
                body.paint(m,d.accent,side,0.048,&[(2.15,0.16,0.23),(2.21,0.16,0.23)]);
            }
            body.paint(m,d.accent,1.,0.041,&[(1.76,-0.17,0.17),(1.79,-0.17,0.17)]);
        }
        _ => {}
    }
    body
}

// Padded jacket and pocket seams remain on the actual fitted coat surface
// and inherit its skin weights. No shoulder props or fake tactical gear.
fn ice_winter_layers(m:&mut Figure,d:&Design,body:&Bodice) {
    let trim = shade(d.top,1.13);
    let lining=0x34372e;
    let pale=shade(d.trim,1.09);
    let mid=shade(d.top,0.80);
    // A broad charcoal inner collar and khaki zipper contrast with olive.
    if matches!(d.source, "mn_portrait_ice_agent" | "mn_portrait_ice_operative" | "mn_ice_dax") {
        // A narrow insulated stand collar on masked field operatives.
        // Named unmasked officers retain their existing lapels and shirts.
        body.paint(m,lining,1.,0.041,&[(2.35,-0.045,0.045),(2.42,-0.105,0.105),(2.49,-0.13,0.13)]);
        body.paint(m,pale,1.,0.035,&[(1.47,-0.014,0.014),(1.92,-0.014,0.014),(2.15,-0.014,0.014)]);
    }
    // Agent has a short jacket, operative an asymmetric long radio coat,
    // while Voss's exposed long greatcoat reads with dark folded lapels.
    for side in [-1.,1.] {
        let offset=if d.source=="mn_portrait_ice_operative" && side>0. {0.07} else {0.};
        body.paint(m,mid,side,0.025,&[(1.57,0.105,0.30),(1.78+offset,0.105,0.32),(1.86+offset,0.13,0.31)]);
        body.paint(m,trim,side,0.034,&[(1.80+offset,0.094,0.34),(1.87+offset,0.11,0.32)]);
        body.paint(m,pale,side,0.039,&[(1.80+offset,0.155,0.175),(1.85+offset,0.155,0.175)]);
        if matches!(d.source, "mn_portrait_ice_agent" | "mn_portrait_ice_operative" | "mn_ice_dax") {
            body.paint(m,lining,side,0.038,&[(2.26,0.06,0.072),(2.36,0.105,0.132),(2.45,0.13,0.16)]);
        }
    }
}

// Embroidered chest crystal and a larger back patch sit on the actual coat
// curve. They share the underlying garment's skin weights; no floating
// police badge, projection plane, or rigid attachments across the shoulders.
fn ice_frost_badges(m: &mut Figure, body: &Bodice) {
    for (color, scale, rise) in [(INK, 1., 0.018), (0xc0a36b, 0.84, 0.024), (0xe6d1a2, 0.42, 0.030)] {
        let (cx, cy) = (0.18, 2.16);
        let rows = [
            (cy - 0.105 * scale, cx - 0.008 * scale, cx + 0.008 * scale),
            (cy, cx - 0.073 * scale, cx + 0.073 * scale),
            (cy + 0.105 * scale, cx - 0.008 * scale, cx + 0.008 * scale),
        ];
        body.paint(m, color, 1., rise, &rows);
        let (cy, dy, dx) = (2.14, 0.165 * scale, 0.137 * scale);
        let rows = [(cy-dy, 0.009), (cy, dx), (cy+dy, 0.009)];
        m.fabric(8, 2, true, |i, j| {
            let (y, half) = rows[j];
            let x = half * (i as f32 * 0.25 - 1.);
            let (w,z,p) = body.at(y);
            let sag = (1. - (x/w).abs().min(0.993).powf(2.36)).powf(0.424);
            let (a,b,weight) = bind(y);
            Stitch::new(v(x,y,p-z*sag-rise), a, color).blend(b,weight)
        });
    }
}
pub(super) struct Bodice {
    sections: [(f32, f32, f32, f32); 11],
}

impl Bodice {
    fn new(d: &Design, slim: bool) -> Self {
        let strong = matches!(d.mark, Mark::Armor | Mark::Cuffs)
            || matches!(d.source, "mn_leader_orlis" | "mn_portrait_sailor");
        let padded = matches!(d.cut, Cut::Jacket | Cut::Peacoat | Cut::Robe);
        let heavy = d.width > 1.085;
        let waist = if d.mark == Mark::Map {
            0.481
        } else if strong {
            0.369
        } else if heavy {
            0.427
        } else if slim {
            0.293
        } else {
            0.342
        };
        let chest = if strong {
            0.493
        } else if heavy {
            0.46
        } else if padded {
            0.437
        } else if slim {
            0.366
        } else {
            0.402
        };
        let z = if heavy {
            0.324
        } else if padded {
            0.295
        } else {
            0.268
        };
        let gut = if d.mark == Mark::Map {
            0.158
        } else if heavy && !strong {
            0.055
        } else {
            0.
        };
        let top = if strong { 0.468 } else { chest - 0.032 };
        Self {
            sections: [
                (1.32, waist + 0.04, z - 0.018, 0.017),
                (1.372, waist + 0.056, z + 0.009, 0.022),
                (1.508, waist + 0.009, z + gut * 0.34, 0.025 + gut * 0.34),
                (1.62, waist, z + gut * 0.5, 0.019 + gut * 0.5),
                (
                    1.83,
                    waist * 0.53 + chest * 0.47,
                    z + gut * 0.47,
                    0.011 + gut * 0.47,
                ),
                (
                    1.969,
                    chest - 0.018,
                    z + 0.012 + gut * 0.23,
                    0.013 + gut * 0.23,
                ),
                (2.132, chest, z + 0.031, 0.01),
                (2.261, chest + 0.008, z + 0.014, 0.008),
                (2.364, top + 0.025, z - 0.016, 0.004),
                (2.445, top - 0.049, 0.211, -0.001),
                (2.514, 0.191, 0.157, -0.013),
            ],
        }
    }
    pub(super) fn at(&self, y: f32) -> (f32, f32, f32) {
        let i = self.sections.partition_point(|a| a.0 < y).clamp(1, 10);
        let (y0, x, z, p) = self.sections[i - 1];
        let (y1, a, b, c) = self.sections[i];
        let t = ((y - y0) / (y1 - y0)).clamp(0., 1.);
        (x + t * (a - x), z + t * (b - z), p + t * (c - p))
    }
    fn contour(&self, x: f32, y: f32) -> (f32, f32) {
        let (w, z, p) = self.at(y);
        let sag = (1. - (x / w).abs().min(0.993).powf(2.36)).powf(0.424);
        (p, z * sag)
    }
    pub(super) fn front(&self, x: f32, y: f32, h: f32) -> Vec3 {
        let (p, depth) = self.contour(x, y);
        v(x, y, p + depth + h)
    }
    // All inlays follow the same curves and skin weights as the coat.
    pub(super) fn paint(
        &self,
        m: &mut Figure,
        c: u32,
        side: f32,
        rise: f32,
        rows: &[(f32, f32, f32)],
    ) {
        // Lapels and inset panels turn back into the shell, including at
        // their tapered points. Keep narrow piping on top of those folds.
        let folded = rows.iter().any(|&(_, l, r)| (r - l).abs() > 0.074);
        m.fabric(8, rows.len() - 1, side < 0., |i, j| {
            let (y, l, r) = rows[j];
            let edge = i == 0 || i == 8;
            let t = if folded {
                [0., 0.037, 0.16, 0.33, 0.5, 0.67, 0.84, 0.963, 1.][i]
            } else {
                i as f32 / 8.
            };
            let h = if folded && edge {
                -0.003
            } else {
                rise + 0.009 * (t * std::f32::consts::PI).sin()
            };
            let p = self.front((l + (r - l) * t) * side, y, h);
            let (a, b, w) = bind(y);
            Stitch::new(p, a, c)
                .blend(b, w)
                .lit(if edge { 0.82 } else { 1. })
        });
    }
    pub(super) fn band(&self, m: &mut Figure, c: u32, y: f32, h: f32, thick: f32) {
        let rings = [(-1., 0.48), (-0.82, 1.), (0.78, 1.), (1., 0.65)].map(|(k, r)| {
            let y = y + k * h;
            let (x, z, p) = self.at(y);
            let (a, b, t) = bind(y);
            Ring::at(a, v(0., y, p), x + thick * r, z + thick * r).blend(b, t)
        });
        m.loft(c, Quat::IDENTITY, 24, 0.84, &rings);
    }
}
pub(super) fn bind(y: f32) -> (u16, u16, f32) {
    if y < 1.718 {
        (HIPS, SPINE, ((y - 1.415) / 0.303).clamp(0., 1.))
    } else if y < 2.05 {
        (SPINE, CHEST, (y - 1.718) / 0.332)
    } else {
        (CHEST, SHOULDERS, ((y - 2.05) / 0.224).clamp(0., 1.))
    }
}

// Keep the entire fastener rigid at the cloth's attachment point, even
// where a button or clasp straddles the transition between spine joints.
pub(super) fn fasten(m: &mut Figure, first: usize, y: f32) {
    let (a, b, t) = bind(y);
    m.joints[first..].fill([a, b, 0, 0]);
    m.weights[first..].fill([1. - t, t, 0., 0.]);
}

pub(super) fn outfit(m: &mut Figure, d: &Design, bottoms: Option<PlayerBottoms>) -> Bodice {
    let slim = if bottoms.is_some() {
        d.width < 0.95
    } else {
        d.female && d.width < 1.
    };
    let body = Bodice::new(d, slim);
    let torso = body.sections.map(|(y, x, z, p)| {
        let (a, b, t) = bind(y);
        Ring::at(a, v(0., y, p), x, z).blend(b, t)
    });
    if super::authored_body::uses_torso(d) {
        super::authored_body::torso(m, d, &body, "torso");
    } else {
        m.loft(d.top, Quat::IDENTITY, 24, 0.847, &torso);
    }
    // Flare into the collar, then narrow below the ears. The upper
    // section overlaps the skull as the head turns on its own joint.
    let neck_width = if d.width > 1.08 {
        0.146
    } else if d.female {
        0.110
    } else {
        0.124
    };
    let neck_rings = [
        (2.393, 1.46, 0.0),
        (2.486, 1.17, 0.004),
        (2.574, 1.0, 0.008),
        (2.659, 1.03, 0.014),
        (2.788, 1.16, 0.023),
    ]
    .map(|(y, r, z)| {
        Ring::at(
            SHOULDERS,
            v(0., y, z),
            neck_width * r,
            neck_width * r * 0.97,
        )
    });
    let neck = m.positions.len();
    m.loft(d.skin, Quat::IDENTITY, 16, 0.96, &neck_rings);
    for (p, color) in m.positions[neck..].iter().zip(&mut m.colors[neck..]) {
        let under_chin = ((p[1] - 2.41) * 4.8).clamp(0., 1.);
        for channel in &mut color[..3] {
            *channel *= 0.90 - 0.30 * under_chin;
        }
    }
    m.finish(neck, Layer::Skin);
    // On the male player, carry one smooth trouser panel across both thighs.
    // Adding the same amount to centre and depth leaves the rear unchanged.
    let waistband = (!d.female && bottoms.is_some_and(|b| b != PlayerBottoms::Skirt))
        .then_some(body.sections[0].1 - 0.012);
    let seat = [
        (1.103, 0.151_f32, 0.138, 0.018),
        (1.17, 0.324, 0.201, 0.026),
        (1.28, 0.389, 0.243, 0.011),
        (1.38, 0.364, 0.23, 0.0),
    ]
    .map(|(y, x, z, extra)| {
        let offset = if waistband.is_some() { extra } else { 0. };
        // Keep the waistband just inside the jacket, even on the slim build.
        let width = waistband.map_or(x, |limit| x.min(limit));
        Ring::at(HIPS, v(0., y, 0.009 + offset), width, z + offset)
    });
    let waist = m.positions.len();
    m.loft(d.bottom, Quat::IDENTITY, 18, 0.81, &seat);
    if waistband.is_some() {
        smooth_trouser_front(m, waist);
    }
    hems::build(m, d, &body, bottoms);
    if !super::authored_body::major_outfit(m, d, &body) {
        jacket(m, d, &body, bottoms == Some(PlayerBottoms::Skirt));
        if super::authored_body::uses_torso(d) && d.cut == Cut::Jacket {
            super::authored_body::torso(m, d, &body, "parka");
        }
        embroidery::sew(m, d, &body);
    }
    for (s, arm, leg) in SIDES {
        limbs::sleeve(m, d, s, arm);
        let first = m.positions.len();
        limbs::trousers(m, d, s, leg, bottoms, waistband);
        // Fit upper, sole and trim to the same last. Keep the ankle centre
        // and sole height fixed so the walk cycle still plants the foot.
        let width = if d.width > 1.08 {
            0.94
        } else if d.female {
            0.827
        } else {
            0.877
        };
        for i in first..m.positions.len() {
            let foot = m.joints[i][0] == leg + 2;
            let [x, y, z] = m.positions[i];
            let taper = if foot {
                1.
            } else {
                ((0.58 - y) * 3.8).clamp(0., 1.)
            };
            if taper > 0. {
                let scale = v(1. + (width - 1.) * taper, 1., 1. - taper * 0.105);
                let center = v(0.303 * s, 0., -0.132);
                m.positions[i] = (center + (v(x, y, z) - center) * scale).to_array();
                m.normals[i] = (Vec3::from_array(m.normals[i]) / scale)
                    .normalize()
                    .to_array();
            }
        }
    }
    body
}

// The hip and leg lofts overlap. Give them the same fabric normal across the
// rise so directional light doesn't draw a hard seam over each thigh.
fn smooth_trouser_front(m: &mut Figure, start: usize) {
    for (p, n) in m.positions[start..].iter().zip(&mut m.normals[start..]) {
        let [x, y, z] = *p;
        if y <= 0.94 || z <= 0.03 {
            continue;
        }
        let blend = ((y - 0.94) / 0.18).min(1.) * ((z - 0.03) / 0.11).min(1.);
        let front = v(x * 1.6, -0.08, 1.).normalize();
        *n = Vec3::from_array(*n)
            .lerp(front, blend)
            .normalize()
            .to_array();
    }
}

fn jacket(m: &mut Figure, d: &Design, b: &Bodice, tucked: bool) {
    if d.cut == Cut::Work && d.mark == Mark::Medic {
        clinical_scrubs(m, d, b);
        return;
    }
    let varel = d.mark == Mark::Whistle;
    let lapel = matches!(d.cut, Cut::Peacoat | Cut::Formal | Cut::Coat | Cut::Blazer);
    let strap = matches!(d.mark, Mark::Pack | Mark::Rescue) || d.cut == Cut::Work;
    let open = matches!(d.cut, Cut::Jacket | Cut::Coat | Cut::Blazer | Cut::Shirt)
        || matches!(d.mark, Mark::Armor | Mark::Spark | Mark::Guitar);
    let active = matches!(d.cut, Cut::Jersey | Cut::Shorts | Cut::Track | Cut::Race);
    let buttons = if d.source == "mn_leader_brannic" {
        0xd6d3dd
    } else {
        GOLD
    };
    let piping = match d.mark {
        Mark::Spark | Mark::Cape | Mark::Armor | Mark::Star | Mark::Watch => d.accent,
        _ => d.trim,
    };
    // These exact white-coated designs share a tan cuff/collar swatch;
    // the actual native lab silhouette has slate clothing beneath the coat.
    let lab_layer = matches!(
        d.source,
        "mn_resident_scientist_wardrobe_gray"
            | "mn_local_botanist_wardrobe_silver"
            | "mn_local_pharmacist_wardrobe_silver"
    );
    let (neck, neckline) = if lab_layer {
        (d.bottom, Layer::Cloth)
    } else if matches!(
        d.mark,
        Mark::Armor | Mark::Watch | Mark::Earrings | Mark::Cuffs
    ) || matches!(d.cut, Cut::Gi | Cut::Race)
    {
        (d.skin, Layer::Skin)
    } else {
        (d.trim, Layer::Cloth)
    };
    let wide = if varel {
        0.182
    } else if lapel {
        0.18
    } else {
        0.149
    };
    let base = if d.mark == Mark::Map {
        0.221
    } else if open {
        0.156
    } else {
        0.004
    };
    let panel = [
        (1.351, -base, base),
        (1.398, -base, base),
        (1.52, -base, base),
        (1.659, -base * 0.88, base * 0.88),
        (1.83, -base * 0.833, base * 0.833),
        (1.97, -base * 0.77, base * 0.77),
        (2.137, -base * 0.64, base * 0.64),
        (2.24, -wide * 0.62, wide * 0.62),
        (2.36, -wide * 0.87, wide * 0.87),
        (2.44, -wide, wide),
        (2.487, -0.156, 0.156),
    ];
    if open || lapel || varel || d.cut == Cut::Gi || d.cut == Cut::Vest || d.cut == Cut::Shirt {
        let (color, layer) = if d.mark == Mark::Armor {
            (INK, Layer::Cloth)
        } else if d.cut == Cut::Shirt && d.mark != Mark::Map {
            (shade(d.trim, 0.97), Layer::Cloth)
        } else {
            (neck, neckline)
        };
        let first = m.positions.len();
        b.paint(
            m,
            color,
            1.,
            0.016,
            if open { &panel[..] } else { &panel[6..] },
        );
        m.finish(first, layer);
    }
    if varel || open || lapel || active {
        let (color, layer) = if d.mark == Mark::Watch || matches!(d.cut, Cut::Race | Cut::Jersey) {
            (d.skin, Layer::Skin)
        } else if lapel && d.cut != Cut::Coat {
            (WHITE, Layer::Cloth)
        } else {
            (neck, neckline)
        };
        let first = m.positions.len();
        b.paint(
            m,
            color,
            1.,
            0.026,
            &[
                (2.323, -0.015, 0.015),
                (2.379, -0.094, 0.094),
                (2.448, -0.141, 0.141),
                (2.501, -0.144, 0.144),
            ],
        );
        m.finish(first, layer);
    }
    let belt = matches!(
        d.cut,
        Cut::Tunic
            | Cut::Work
            | Cut::Gi
            | Cut::Police
            | Cut::Robe
            | Cut::Peacoat
            | Cut::Coat
            | Cut::Formal
            | Cut::Dress
            | Cut::Skirt
    ) || matches!(
        d.mark,
        Mark::Armor | Mark::Juggle | Mark::Cuffs | Mark::Scarf
    );
    if belt {
        let color = match d.cut {
            Cut::Skirt => d.bottom,
            Cut::Robe | Cut::Dress => d.accent,
            Cut::Gi => d.trim,
            Cut::Coat => shade(d.top, 0.7),
            _ => {
                if d.mark == Mark::Beard {
                    0x50312c
                } else {
                    INK
                }
            }
        };
        let y = if matches!(d.cut, Cut::Skirt | Cut::Dress | Cut::Robe) {
            1.621
        } else {
            1.519
        };
        b.band(
            m,
            color,
            y,
            if d.cut == Cut::Robe { 0.11 } else { 0.065 },
            0.06,
        );
        if d.cut == Cut::Gi {
            for (s, _, _) in SIDES {
                m.taper(
                    HIPS,
                    INK,
                    v(0., y, 0.407),
                    v(0.113 * s, 1.216 + 0.05 * s, 0.43),
                    0.05,
                    0.038,
                );
            }
            m.block(HIPS, INK, b.front(0., y, 0.113), v(0.072, 0.062, 0.047));
        } else {
            let first = m.positions.len();
            m.block(
                HIPS,
                if matches!(d.cut, Cut::Coat | Cut::Formal) {
                    d.accent
                } else {
                    buttons
                },
                b.front(0., y, 0.076),
                v(0.094, 0.076, 0.034),
            );
            m.block(HIPS, color, b.front(0., y, 0.111), v(0.055, 0.042, 0.007));
            m.block(
                HIPS,
                buttons,
                b.front(-0.038, y, 0.121),
                v(0.037, 0.011, 0.008),
            );
            fasten(m, first, y);
        }
    } else {
        b.band(m, shade(d.top, 0.82), 1.36, 0.034, 0.009);
    }
    if matches!(
        d.cut,
        Cut::Jacket | Cut::Track | Cut::Police | Cut::Tunic | Cut::Robe | Cut::Peacoat
    ) || varel
    {
        let c = if varel {
            WHITE
        } else if d.mark == Mark::Cape {
            d.top
        } else {
            d.trim
        };
        let neckband = [
            (2.391, 0.29, 0.242),
            (2.467, 0.282, 0.216),
            (2.557, 0.231, 0.196),
            (2.571, 0.202, 0.176),
        ]
        .map(|(y, x, z)| Ring::at(SHOULDERS, v(0., y, -0.032), x, z));
        m.loft(c, Quat::IDENTITY, 18, 0.86, &neckband);
    }
    if d.cut == Cut::Robe || d.cut == Cut::Gi {
        for s in [1., -1.] {
            let c = if d.cut == Cut::Gi {
                shade(d.top, 0.83)
            } else {
                d.trim
            };
            let rows = [
                (1.632, -0.239, -0.154),
                (1.842, -0.116, -0.027),
                (1.973, -0.049, 0.059),
                (2.135, 0.041, 0.141),
                (2.28, 0.125, 0.222),
                (2.414, 0.178, 0.264),
                (2.463, 0.168, 0.23),
            ];
            b.paint(m, c, s, if s > 0. { 0.019 } else { 0.044 }, &rows);
            if d.cut == Cut::Robe {
                b.paint(
                    m,
                    d.accent,
                    s,
                    if s > 0. { 0.028 } else { 0.055 },
                    &rows.map(|(y, l, _)| (y, l, l + 0.02)),
                );
            }
        }
    }
    if d.source == "mn_leader_brannic"
        || d.cut == Cut::Blazer
        || d.source == "mn_portrait_executive_m"
    {
        b.paint(
            m,
            d.accent,
            1.,
            0.047,
            &[
                (1.865, -0.006, 0.006),
                (1.94, -0.063, 0.063),
                (2.139, -0.039, 0.039),
                (2.327, -0.022, 0.022),
                (2.371, -0.055, 0.055),
            ],
        );
        m.block(
            SHOULDERS,
            shade(d.accent, 0.88),
            b.front(0., 2.362, 0.069),
            v(0.057, 0.047, 0.027),
        );
    }
    for (s, _, _) in SIDES {
        if open {
            let edge = if matches!(d.mark, Mark::Spark | Mark::Scarf | Mark::Star | Mark::Ski) {
                WHITE
            } else {
                shade(d.top, 0.68)
            };
            b.paint(
                m,
                edge,
                s,
                0.028,
                &panel.map(|(y, _, x)| (y, x - 0.011, x + 0.012)),
            );
        }
        if strap {
            braces(m, d, b, s);
        } else if active {
            let zig = d.mark == Mark::Spark || d.mark == Mark::Star;
            let rows = [
                (1.396, 0.263, 0.299),
                (1.568, 0.193, 0.24),
                (1.826, 0.243, 0.289),
                (1.967, 0.276, 0.332),
                (2.146, 0.301, 0.354),
                (2.283, 0.302, 0.358),
                (2.399, 0.267, 0.322),
            ];
            // A pleated skirt sits over the last section of a track stripe.
            b.paint(m, d.trim, s, 0.021, &rows[usize::from(tucked)..]);
            if zig {
                b.paint(m, piping, s, 0.029, &rows.map(|(y, _, r)| (y, r - 0.02, r)));
            }
        } else if lapel
            || varel
            || matches!(
                d.cut,
                Cut::Jacket | Cut::Shirt | Cut::Vest | Cut::Police | Cut::Skirt | Cut::Dress
            )
        {
            let edge = if varel {
                shade(d.top, 0.72)
            } else if lapel || d.mark == Mark::Scarf {
                d.trim
            } else {
                shade(d.top, 1.14)
            };
            let w = if lapel { 0.332 } else { 0.291 };
            let rows = [
                (
                    if lapel { 1.816 } else { 2.063 },
                    base + 0.007,
                    base + 0.025,
                ),
                (2.137, base * 0.67 + 0.006, 0.178),
                (2.24, 0.112, 0.244),
                (2.31, 0.146, w),
                (2.346, 0.17, w - 0.079),
                (2.384, 0.166, w - 0.006),
                (2.47, 0.141, 0.193),
            ];
            b.paint(m, edge, s, 0.043, &rows);
            if lapel || varel {
                b.paint(
                    m,
                    if d.source == "mn_elite_halden" {
                        WHITE
                    } else {
                        shade(d.top, 1.075)
                    },
                    s,
                    0.051,
                    &rows.map(|(y, l, r)| (y, l, r - 0.016)),
                );
            }
            if !lapel || d.cut == Cut::Blazer {
                let collar = if varel || d.mark == Mark::Scarf {
                    WHITE
                } else if d.cut == Cut::Vest || d.cut == Cut::Dress {
                    d.trim
                } else {
                    shade(d.top, 1.21)
                };
                b.paint(
                    m,
                    collar,
                    s,
                    0.068,
                    &[
                        (2.24, 0.134, 0.144),
                        (2.359, 0.062, 0.225),
                        (2.435, 0.126, 0.224),
                        (2.501, 0.143, 0.156),
                    ],
                );
            }
        }
        let double = matches!(d.cut, Cut::Formal | Cut::Peacoat);
        if double
            || (!open
                && s < 0.
                && matches!(
                    d.cut,
                    Cut::Work
                        | Cut::Tunic
                        | Cut::Police
                        | Cut::Vest
                        | Cut::Skirt
                        | Cut::Shirt
                        | Cut::Dress
                ))
        {
            for i in 0..if double { 4 } else { 3 } {
                let x = if double { 0.188 * s } else { 0. };
                let y = if double {
                    2.118 - i as f32 * 0.178
                } else {
                    2.018 - i as f32 * 0.16
                };
                let first = m.positions.len();
                let p = b.front(x, y, 0.035);
                let (bone, _, _) = bind(y);
                let size = if double { 0.052 } else { 0.041 };
                m.oval(
                    bone,
                    shade(d.top, 0.54),
                    p - v(0., 0.006, 0.014),
                    v(size * 1.15, size * 1.21, 0.033),
                );
                m.oval(bone, buttons, p, v(size, size, 0.029));
                m.oval(
                    bone,
                    WHITE,
                    p + v(0.012, 0.013, 0.025),
                    v(0.012, 0.009, 0.005),
                );
                fasten(m, first, y);
            }
        }
        if varel {
            let rows = [
                (1.289, 0.126, 0.151),
                (1.389, 0.011, 0.291),
                (1.506, 0.005, 0.283),
                (1.645, 0.002, 0.237),
                (1.826, 0.002, 0.201),
                (2.095, 0.016, 0.154),
            ];
            b.paint(m, shade(d.top, 0.755), s, 0.014, &rows);
            b.paint(
                m,
                d.top,
                s,
                0.024,
                &rows.map(|(y, l, r)| (y + 0.017, l + 0.009, r - 0.006)),
            );
        } else if matches!(
            d.cut,
            Cut::Jacket | Cut::Coat | Cut::Police | Cut::Vest | Cut::Work | Cut::Shirt
        ) && d.mark != Mark::Rescue
        {
            let y = if matches!(d.cut, Cut::Work | Cut::Police) {
                2.056
            } else {
                1.7
            };
            let p = b.front(0.231 * s, y, 0.015);
            let joint = if y > 2. { CHEST } else { SPINE };
            m.turned(
                joint,
                shade(d.top, 0.67),
                p,
                v(0.091, 0.028, 0.031),
                Quat::from_rotation_z(-0.31 * s),
            );
            m.turned(
                joint,
                if d.mark == Mark::Scarf {
                    d.trim
                } else {
                    shade(d.top, 1.149)
                },
                p + v(0., 0.018, 0.003),
                v(0.097, 0.023, 0.031),
                Quat::from_rotation_z(-0.31 * s),
            );
        }
    }
}

/// `civilian_looks::scrubs` draws clinical workwear, not a tradesman's
/// suspenders. Preserve the chosen garment colors and the underlying body,
/// and translate the actual V neck, dark chart pocket and medical pin into
/// fitted fabric. All seams follow the same native chest/hip blends.
fn clinical_scrubs(m: &mut Figure, d: &Design, b: &Bodice) {
    let edge = shade(d.top, 0.72);
    for (side, _, _) in SIDES {
        b.paint(
            m,
            d.trim,
            side,
            0.025,
            &[
                (2.255, 0.004, 0.037),
                (2.340, 0.054, 0.096),
                (2.430, 0.107, 0.150),
                (2.500, 0.128, 0.165),
            ],
        );
        b.paint(
            m,
            edge,
            side,
            0.027,
            &[
                (2.255, 0.037, 0.051),
                (2.340, 0.096, 0.106),
                (2.430, 0.150, 0.160),
                (2.500, 0.165, 0.172),
            ],
        );
        // Hip-level cloth pockets, not chest tool-loop buckles.
        let pocket = [
            (1.441, 0.080, 0.251),
            (1.480, 0.070, 0.271),
            (1.625, 0.074, 0.267),
            (1.650, 0.080, 0.259),
        ];
        b.paint(m, edge, side, 0.019, &pocket);
        b.paint(
            m,
            shade(d.top, 1.05),
            side,
            0.031,
            &pocket.map(|(y, l, r)| (y + 0.006, l + 0.012, r - 0.012)),
        );
        b.paint(
            m,
            d.trim,
            side,
            0.038,
            &[(1.630, 0.086, 0.246), (1.642, 0.086, 0.246)],
        );
    }
    // Native 2D scrubs use n (indigo), m (cyan) and g (gold) on
    // the chest pocket. Keep the same exact accessory inks in 3D.
    b.paint(
        m,
        0x293153,
        -1.,
        0.033,
        &[(1.948, 0.122, 0.257), (2.094, 0.122, 0.257)],
    );
    b.paint(
        m,
        0x79d5f2,
        -1.,
        0.041,
        &[(2.047, 0.142, 0.237), (2.087, 0.142, 0.237)],
    );
    // A sewn cross on the opposite chest remains readable during both walks
    // and reaches. No floating rigid prop or arbitrary organization mark.
    b.paint(
        m,
        d.trim,
        1.,
        0.035,
        &[(1.980, 0.142, 0.246), (2.098, 0.142, 0.246)],
    );
    b.paint(
        m,
        d.accent,
        1.,
        0.042,
        &[(2.025, 0.154, 0.234), (2.051, 0.154, 0.234)],
    );
    b.paint(
        m,
        d.accent,
        1.,
        0.043,
        &[(1.998, 0.181, 0.207), (2.077, 0.181, 0.207)],
    );
    // The loose top sits over the trousers without a belt or brass buckle.
    b.band(m, shade(d.top, 0.86), 1.362, 0.028, 0.010);
}

fn braces(m: &mut Figure, d: &Design, b: &Bodice, s: f32) {
    let life = d.mark == Mark::Rescue;
    let pack = d.mark == Mark::Pack;
    let c = if life {
        d.accent
    } else if pack {
        0x623b2d
    } else {
        d.trim
    };
    let r = if life { 0.137 } else { 0.054 };
    let rows = [
        (1.539, 0.182),
        (1.62, 0.191),
        (1.71, 0.197),
        (1.831, 0.204),
        (1.969, 0.219),
        (2.132, 0.234),
        (2.261, 0.237),
        (2.364, 0.232),
        (2.434, 0.222),
    ];
    // Roll both edges into the underlying coat. Carry the highlight over
    // the shoulder on the same strip, with the garment's own skin weights.
    let first = m.positions.len();
    let shoulder = rows.len() - 1;
    let (lower, wrap) = if pack { (3, 13) } else { (0, 0) };
    let parka = pack && d.cut == Cut::Jacket && super::authored_body::uses_torso(d);
    let length = wrap + shoulder - lower + if pack { 8 } else { 6 };
    m.fabric(8, length, s < 0., |i, row| {
        let j = lower + row.saturating_sub(wrap);
        let (mut y, mid) = rows[j.min(shoulder)];
        let offset = [-1., -0.94, -0.81, -0.67, 0., 0.69, 0.84, 0.96, 1.][i];
        let edge = [0.026, 0.058, 0.066, 0.067, 0.070, 0.067, 0.065, 0.056, 0.026][i];
        let light = [0.54, 0.81, 1.39, 1.02, 1., 0.97, 1.11, 0.82, 0.54][i];
        let x = (mid + r * offset) * s;
        let mut rise = if j == 0 { edge * 0.36 } else { edge };
        if parka && j == lower {
            // Clear the raised front seam between the buckle and the pocket.
            rise += 0.026;
        }
        let mut point = b.front(x, y, rise);
        if row < wrap {
            // Continue the webbing below the adjuster, around the ribs
            // and into the bag. Turn the width of the strap up as it
            // rounds the side seam, following the same coat sections.
            let t = (wrap - row) as f32 / wrap as f32;
            let side = (2.6 * t).min(1.);
            let side = side * side * (3. - 2. * side);
            y += -0.235 * t + (0.045 * offset - 0.045) * side;
            let (w, depth, center) = b.at(y);
            let u = ((mid + r * offset * (1. - side)) / w).min(1.);
            let front = u.powf(1. / 0.847).asin();
            let (sin, cos) = (front + (2.62 - front) * t).sin_cos();
            // Match the front strip's +Z offset at the buckle and rotate
            // the padding onto the side of the torso as the webbing turns.
            let pad = rise * (1. - 0.56 * side);
            point = v(
                s * (w + pad * side) * sin.powf(0.847),
                y,
                center + (depth + pad * side) * cos.signum() * cos.abs().powf(0.847)
                    + pad * (1. - side)
                    - 0.097 * t.powi(4),
            );
        } else if j > shoulder {
            let turn = std::f32::consts::PI * (j - shoulder).min(6) as f32 / 6.;
            let (_, _, center) = b.at(y);
            point.y += (0.034 + rise - 0.017 * offset) * turn.sin();
            point.z = center + (point.z - center) * turn.cos();
            if j > shoulder + 6 {
                // Sew the free end into the upper seam of the pack.
                let tail = (j - shoulder - 6) as f32 * 0.5;
                point.y -= 0.142 * tail;
                point.z -= 0.114 * tail;
                y = point.y;
            }
        }
        let (a, b, weight) = bind(y);
        Stitch::new(point, a, c).blend(b, weight).lit(light)
    });
    if pack {
        m.finish(first, Layer::Leather);
        // The webbing runs from the front buckle around the ribs into
        // the bottom of the pack. When the rider folds over the bars,
        // follow the bag at that seam and the coat near the buckle.
        let stride = 9;
        for row in 0..wrap {
            let t = (1. - row as f32 / (0.70 * wrap as f32)).max(0.);
            let weight = t * t * (3. - 2. * t);
            for i in first + row * stride..first + (row + 1) * stride {
                if row == 0 {
                    m.joints[i] = [CHEST, 0, 0, 0];
                    m.weights[i] = [1., 0., 0., 0.];
                } else {
                    m.joints[i][2] = CHEST;
                    m.weights[i][0] *= 1. - weight;
                    m.weights[i][1] *= 1. - weight;
                    m.weights[i][2] = weight;
                }
            }
        }
        m.finishes.push((first..first + stride, Layer::Pack));
    }
    let p = if pack {
        b.front(0.213 * s, 1.935, if parka { 0.095 } else { 0.081 })
    } else {
        b.front(0.218 * s, 1.976, 0.085)
    };
    let clasp = m.positions.len();
    m.block(
        CHEST,
        if life { INK } else { GOLD },
        p,
        v(r + 0.015, 0.068, 0.018),
    );
    let keeper = m.positions.len();
    m.block(CHEST, c, p + v(0., 0., 0.018), v(r * 0.69, 0.039, 0.009));
    fasten(m, clasp, p.y);
    if pack {
        m.finish(keeper, Layer::Keeper);
    }
    if life {
        b.paint(
            m,
            WHITE,
            s,
            0.084,
            &[(2.157, 0.102, 0.348), (2.195, 0.104, 0.351)],
        );
    }
    if d.cut == Cut::Work || life {
        // Wrap the straps around the actual back profile. Straight straps
        // would disappear inside the shoulder blades during a reach.
        let rows = [1.535, 1.621, 1.83, 1.969, 2.132, 2.261, 2.364, 2.427];
        m.fabric(6, rows.len() - 1, s > 0., |i, j| {
            let y = rows[j];
            let mid = if life {
                0.204
            } else {
                -0.167 + (y - 1.535) * 0.438
            };
            let x = (mid + r * (i as f32 / 3. - 1.)) * s;
            let (w, z, p) = b.at(y);
            let sag = (1. - (x / w).abs().min(0.993).powf(2.36)).powf(0.424);
            let depth = p - z * sag - if s > 0. { 0.038 } else { 0.024 };
            let (a, b, t) = bind(y);
            Stitch::new(v(x, y, depth), a, c)
                .blend(b, t)
                .lit(if i == 0 || i == 6 { 0.719 } else { 1. })
        });
    }
}

#[cfg(test)]
mod medical_tests {
    use super::*;
    #[test]
    fn clinical_workwear_is_not_tradesman_suspenders() {
        for id in [
            "mn_resident_nurse_wardrobe_deep",
            "mn_resident_nurse_wardrobe_blue",
            "mn_resident_scientist_wardrobe_scrubs",
            "mn_resident_scientist_wardrobe_young",
        ] {
            let model = super::super::Model::find(id).expect("native clinic wardrobe");
            let d = model.design();
            assert!(d.cut == Cut::Work);
            assert!(d.mark == Mark::Medic);
            let b = Bodice::new(d, d.female && d.width < 1.);
            let mut m = Figure::default();
            jacket(&mut m, d, &b, false);
            assert!(m.positions.len() > 100);
            assert!(m.positions.iter().flatten().all(|v| v.is_finite()));
            // Only the hem goes around the back; a full cream X across the
            // shoulders wrongly turned scrubs into industrial overalls.
            assert!(m.positions.iter().all(|p| p[2] >= 0. || p[1] < 1.42));
            assert!(m.joints.iter().all(|j| j[0] <= SHOULDERS));
            assert!(
                m.weights
                    .iter()
                    .all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001)
            );
        }
    }
}
