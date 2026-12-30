//! Northstar portraits in the shared bind space. The jaw profile drives the
//! skull and the curved layers of the face, including the eyelids and lips.
#[path = "face/coif.rs"]
mod coif;
#[path = "face/expression.rs"]
mod expression;
#[path = "face/eyes.rs"]
mod eyes;
#[path = "face/features.rs"]
mod features;
#[path = "face/hair.rs"]
mod hair;
#[path = "face/hats.rs"]
mod hats;
#[path = "face/ink.rs"]
mod ink;
#[path = "face/ink_lid.rs"]
mod ink_lid;
#[path = "player_face.rs"]
mod player;
#[path = "face/high_pony.rs"]
mod ponytail;
#[path = "face/sculpt.rs"]
mod sculpt;

use super::designs::{Design, Hair, Hat, Mark};
use super::detail::Layer;
use super::surface::{Figure, HEAD as H, Ring, shade};
use bevy::math::{Quat, Vec3, vec3 as v};
use crystal_render_api::{PlayerHair, PlayerStyle};
use expression::{Expression, Gaze, Mouth};
pub(super) use ponytail::high_pony;
use sculpt::{mix, pigment, vertex};

const INK: u32 = 0x211b30;
const WHITE: u32 = 0xfffbec;
const GOLD: u32 = 0xffc447;

// y, half-width, half-depth, centre. The lower face and temples are shaped
// separately so broad jaws and narrow chins share a common hat fitting.
const SKULL_SECTIONS: usize = 40;
struct Face {
    rows: [[f32; 4]; 12],
    eye: f32,
    young: bool,
    mature: bool,
    angular: bool,
}
impl Face {
    fn new(d: &Design) -> Self {
        let young = d.height < 1.22;
        let mature = matches!(d.source, "mn_city_cyclist_m_wardrobe_amber" | "mn_city_cyclist_f_wardrobe_basket" | "mn_portrait_gentleman_wardrobe_faye" | "mn_var_river_warden_wardrobe_noah") || matches!(
            d.semantic_source(),
            "mn_leader_brannic"
                | "mn_leader_norek"
                | "mn_elite_veil"
                | "mn_elite_halden"
                | "mn_prof_tamarack"
                | "mn_portrait_scientist"
                | "mn_portrait_executive_m"
                | "mn_portrait_gentleman"
                | "mn_portrait_ice_enforcer"
                | "mn_resident_gramps"
                | "mn_resident_granny"
                | "mn_resident_fishing_guru"
                | "mn_resident_gentleman"
                | "mn_var_camp_cook" | "mn_var_fossil_researcher" | "mn_var_fossil_researcher_silver"
        );
        let angular = matches!(
            d.semantic_source(),
            "mn_elite_flint"
                | "mn_leader_brannic"
                | "mn_elite_halden"
                | "mn_casey"
                | "mn_portrait_ice_enforcer"
                | "mn_portrait_executive_m"
                | "mn_portrait_blackbelt_t"
                | "mn_resident_black_belt"
                | "mn_elite_veil"
        );
        let heavy = d.width > 1.08;
        // Shape the underside, jaw and temples as a single arc. The
        // chin projects forward without pulling the whole jaw along.
        let [chin, jaw, cheek] = if young {
            [0.286, 0.435, 0.528]
        } else if heavy {
            [0.328, 0.467, 0.535]
        } else if angular {
            [0.271, 0.408, 0.476]
        } else if d.female {
            [0.211, 0.359, 0.458]
        } else {
            [0.247, 0.392, 0.488]
        };
        let dy = if young {
            0.023
        } else if angular || mature {
            -0.030
        } else {
            0.
        };
        let rows = [
            [2.635 + dy, chin * 0.28, 0.064, 0.306],
            [2.657 + dy, chin * 0.68, 0.184, 0.232],
            [2.710 + dy, chin, 0.31, 0.128],
            [2.799 + dy * 0.65, jaw, 0.427, 0.052],
            [2.87 + dy * 0.32, jaw * 0.34 + cheek * 0.66, 0.463, 0.037],
            [2.957, cheek, 0.495, 0.018],
            [
                3.060,
                if young || heavy { 0.548 } else { 0.516 },
                0.502,
                0.008,
            ],
            [3.173, 0.551, 0.488, 0.001],
            [3.314, 0.539, 0.485, -0.006],
            [3.478, 0.492, 0.446, -0.011],
            [3.601, 0.354, 0.339, -0.015],
            [3.669, 0.139, 0.159, -0.015],
        ];
        let rows = if d.source == "mn_leader_varel" {
            [
                [2.603, 0.031, 0.047, 0.308],
                [2.626, 0.084, 0.171, 0.225],
                [2.683, 0.193, 0.316, 0.105],
                [2.784, 0.321, 0.424, 0.039],
                [2.864, 0.375, 0.451, 0.025],
                [2.965, 0.445, 0.475, 0.017],
                [3.056, 0.482, 0.461, 0.009],
                [3.165, 0.507, 0.481, 0.001],
                [3.314, 0.517, 0.476, -0.006],
                [3.478, 0.481, 0.448, -0.011],
                [3.601, 0.351, 0.334, -0.015],
                [3.669, 0.139, 0.159, -0.015],
            ]
        } else {
            rows
        };
        // The three named major portraits have distinct bone silhouettes,
        // not only different hair and palette. Keep the same skull rows so
        // the existing eye/lip overlays continue to follow the actual skin.
        let mut rows = rows;
        match d.source {
            "mn_rival_reed" => {
                for row in &mut rows[2..6] {
                    row[1] *= 1.045;
                    row[3] += 0.013;
                }
                rows[6][2] += 0.018;
                rows[7][1] *= 1.045;
            }
            "mn_portrait_ice_enforcer" => {
                rows[2][1] *= 1.12;
                rows[3][1] *= 1.10;
                rows[4][1] *= 1.08;
                rows[5][2] += 0.020;
                rows[6][2] += 0.028;
                rows[7][2] += 0.025;
            }
            "mn_story_ivy" => {
                rows[2][1] *= 0.96;
                rows[3][1] *= 0.97;
                rows[5][1] *= 1.045;
                rows[6][2] += 0.012;
                rows[7][1] *= 1.025;
            }
            _ => {}
        }
        if let Some([jaw, cheek, forehead, _]) = super::everyday_portraits::profile(d) {
            for row in &mut rows[2..5] {
                row[1] *= jaw;
            }
            rows[5][1] *= cheek;
            rows[6][1] *= cheek;
            rows[7][2] *= forehead;
            rows[8][2] *= forehead;
        }
        let eye = if young {
            3.018
        } else if mature {
            3.057
        } else if angular {
            3.045
        } else {
            3.043
        };
        Self {
            rows,
            eye,
            young,
            mature,
            angular,
        }
    }
    // The face paint and the cap under the hair need the same skull
    // section, including the individually shaped temples and forehead.
    fn section(&self, y: f32) -> (f32, f32, f32) {
        let i = self
            .rows
            .partition_point(|r| r[0] < y)
            .clamp(1, self.rows.len() - 1);
        let [ya, xa, za, ca] = self.rows[i - 1];
        let [yb, xb, zb, cb] = self.rows[i];
        let t = ((y - ya) / (yb - ya)).clamp(0., 1.);
        (xa + (xb - xa) * t, za + (zb - za) * t, ca + (cb - ca) * t)
    }

    fn base(&self, x: f32, y: f32) -> f32 {
        let (width, depth, center) = self.section(y);
        let q = (x.abs() / width).min(1.);
        center + depth * (1. - q.powf(2. / 0.90)).powf(0.45)
    }

    // A shallow common plane carries the expression. Turn the light
    // gradually over the outer cheek instead of across the pupils.
    fn portrait_normal(&self, x: f32, y: f32) -> Vec3 {
        let edge = ((x.abs() - 0.19) / 0.27).clamp(0., 1.);
        let lateral = x * (0.74 + 0.91 * edge * edge);
        v(lateral, 0.204 + (y - self.eye) * 0.64, 1.).normalize()
    }

    fn draw(&self, m: &mut Figure, color: u32) {
        let first = m.positions.len();
        let rings = self.rows.map(|[y, w, z, f]| Ring::at(H, v(0., y, f), w, z));
        m.loft(color, Quat::IDENTITY, SKULL_SECTIONS, 0.90, &rings);
        for i in first..m.positions.len() {
            let [x, y, z] = m.positions[i];
            // Swing the lower edge of the mandible up toward the ear. Keep
            // the portrait plane fixed where the mouth and eyes attach.
            let rear = ((0.361 - z) * 2.36).clamp(0., 1.);
            let lift = (2.958 - y).clamp(0., 0.3) * rear * rear * (3. - 2. * rear);
            m.positions[i][1] += 0.336 * lift;
            // The cheek planes face the viewer up to the turn of the jaw.
            // A broad continuous lighting normal keeps the planes from
            // drawing a diagonal band through the mouth in side light.
            let front = ((z - 0.072) * 3.45).clamp(0., 1.);
            let jaw = ((y - self.rows[0][0]) * 9.8).clamp(0., 1.);
            let fade = front * jaw * ((3.51 - y) * 4.).clamp(0., 1.);
            let actual = Vec3::from_array(m.normals[i]);
            let canvas = self.portrait_normal(x, y);
            m.normals[i] = actual
                .lerp(canvas, fade * 0.88)
                .normalize_or(actual)
                .to_array();

            let blush = (1. - ((x.abs() - 0.298) * 4.95).powi(2)
                - ((y - self.eye + 0.123) * 8.3).powi(2))
                .max(0.)
                * front;
            let temple = (y - 3.132).clamp(0., 0.34) * 0.52;
            let underside = (2.84 - y).max(0.) * 0.82;
            let warm = mix(color, 0xea5f51, blush * 0.42);
            let shadow = 0.139 * (1. - front) + temple + underside;
            m.colors[i] = pigment(mix(warm, 0x812f3a, shadow));
        }
    }
    // Narrow strips on the skull produce crisp lines that continue around
    // the cheek. Keep all vertices in the head's local palette.
    fn panel(
        &self,
        m: &mut Figure,
        colors: [u32; 2],
        span: [f32; 2],
        offset: f32,
        edge: impl Fn(f32) -> [f32; 2],
    ) {
        let [left, right] = span;
        let steps = if (right - left).abs() > 0.119 { 18 } else { 8 };
        // The chord between the two lids cuts through a convex cheek.
        // Follow the face vertically as well as horizontally on tall paint
        // layers. Narrow ink strokes still need only one strip.
        let [bottom, top] = edge(0.5);
        let rows = ((top - bottom) / 0.060).ceil().clamp(1., 4.) as u32;
        let stride = rows + 1;
        let start = m.positions.len() as u32;
        let colors = colors.map(pigment);
        let relief = if offset <= 0.04 {
            offset.min(0.009) + (offset - 0.009).max(0.) * 0.5
        } else {
            offset
        };
        for i in 0..=steps {
            // Concentrate samples at the tapered corners of the lids.
            let t = 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / steps as f32).cos();
            let x = left + (right - left) * t;
            let [lo, hi] = edge(t);
            for j in 0..=rows {
                let u = j as f32 / rows as f32;
                let y = lo + (hi - lo).max(0.001) * u;
                let c = std::array::from_fn(|k| colors[0][k] * (1. - u) + colors[1][k] * u);
                let p = v(x, y, self.base(x, y) + relief);
                let n = self.portrait_normal(x, y);
                vertex(m, p, n, c);
                if i == steps || j == rows {
                    continue;
                }
                let k = start + i * stride + j;
                let next = k + stride;
                m.indices.extend(if left < right {
                    [k, next, k + 1, next, next + 1, k + 1]
                } else {
                    [k, k + 1, next, next, k + 1, next + 1]
                });
            }
        }
    }
    /// The whites and both eyelid margins share an aperture. At rest
    /// the folds tuck under the ink. At closure one edge remains fixed
    /// while the other glides over the iris to the opposite lid.
    fn aperture(
        &self,
        m: &mut Figure,
        skin: u32,
        whites: [u32; 2],
        span: [f32; 2],
        edge: impl Fn(f32) -> [f32; 2],
    ) {
        let white = m.positions.len();
        self.panel(m, whites, span, 0.009, &edge);
        m.finish(white, Layer::Eye);
        let upper = m.positions.len();
        self.panel(m, [mix(skin, 0x863f43, 0.16), skin], span, 0.035, |t| {
            let y = edge(t)[1];
            [y - 0.002, y + 0.003]
        });
        m.finish(upper, Layer::UpperLid);
        let lower = m.positions.len();
        self.panel(m, [mix(skin, 0xea5f51, 0.12), skin], span, 0.035, |t| {
            let y = edge(t)[0];
            [y - 0.003, y + 0.001]
        });
        m.finish(lower, Layer::LowerLid);
    }

    fn spot(&self, m: &mut Figure, color: u32, at: Vec3, w: f32, h: f32) {
        self.panel(m, [color; 2], [at.x - w, at.x + w], at.z, |t| {
            let r = (4. * t * (1. - t)).sqrt() * h;
            [at.y - r, at.y + r]
        })
    }
}
// Seat the jaw over the collar. The eyes, accessories and skull share
// one transform relative to the original neck pivot in bind space.
pub(super) const PORTRAIT_PIVOT: Vec3 = v(0., 2.638, 0.032);

pub(super) fn portrait_origin(d: &Design) -> Vec3 {
    if crystal_render_api::northstar_cast::team_ice_source(d.source).is_some() {
        return PORTRAIT_PIVOT;
    }
    v(0., 2.551, 0.059)
}

pub(super) fn portrait_scale(d: &Design) -> Vec3 {
    // Match the authentic oversized 16px ICE heads, but grade the actual
    // native skull and head-owned clothing exactly once around the same
    // neck pivot. Never change field world scale or the animation skeleton.
    if let Some(source)=crystal_render_api::northstar_cast::team_ice_source(d.source) {
        return match source {
            "mn_portrait_ice_agent" => v(0.627,0.704,0.685),
            "mn_portrait_ice_operative" => v(0.616,0.702,0.677),
            "mn_portrait_ice_enforcer" => v(0.601,0.684,0.652),
            "mn_ice_dax" => v(0.617,0.698,0.671),
            "mn_ice_tova" => v(0.624,0.704,0.676),
            "mn_ice_bell" => v(0.614,0.698,0.675),
            _ => unreachable!(),
        };
    }
    let young = d.height < 1.22;
    let broad = d.width > 1.08;
    if young {
        v(0.774, 0.878, 0.799)
    } else if broad {
        v(0.669, 0.779, 0.718)
    } else if d.height >= 1.49 {
        v(0.639, 0.752, 0.696)
    } else {
        v(0.687, 0.797, 0.738)
    }
}

/// Head-weighted costume pieces added by gear (e.g. the beekeeper's veil)
/// must use the same silhouette as its skull, rather than float around a
/// doubly-shrunken portrait. Preserve the original bones and weights.
pub(super) fn fit_head_equipment(m: &mut Figure, d: &Design, first: usize) {
    let scale = portrait_scale(d);
    let origin = portrait_origin(d);
    for i in first..m.positions.len() {
        if m.joints[i][0] != H {
            continue;
        }
        let p = Vec3::from_array(m.positions[i]);
        let n = Vec3::from_array(m.normals[i]);
        m.positions[i] = (origin + (p - PORTRAIT_PIVOT) * scale).to_array();
        m.normals[i] = (n / scale).normalize_or(n).to_array();
    }
}

// Exact route-variety smelter field body wears a protective orange shell, not
// an uncovered scalp with blue lenses. Only its 3D head changes; the packed
// 16x16 sprite and its wardrobe/body definition stay authoritative.
fn source_head_design(d: &Design) -> Design {
    Design {
        hat: if d.source == "mn_var_smelter" { Hat::Hardhat } else { d.hat },
        ..*d
    }
}
pub(super) fn build(m: &mut Figure, d: &Design) {
    let fitted = source_head_design(d);
    let d = &fitted;
    let first = m.positions.len();
    let locks = face(m, d, None, None);
    // Fit the entire portrait together exactly once, including hats, hair
    // and facial features; player customization has its own matching fit.
    let size = portrait_scale(d);
    let origin = portrait_origin(d);
    let flare = v(1.008, 1.064, 1.065) - size;
    for (i, (point, normal)) in m.positions[first..]
        .iter_mut()
        .zip(&mut m.normals[first..])
        .enumerate()
    {
        let p = Vec3::from_array(*point);
        let n = Vec3::from_array(*normal);
        // Long locks return to full length and clear the shoulder seam.
        let tip = if i + first >= locks && !matches!(d.hair, Hair::Bob | Hair::Crop | Hair::Fringe)
        {
            ((2.84 - p.y) * 2.15).clamp(0., 1.)
        } else {
            0.
        };
        let scale = size + flare * tip * tip * (3. - 2. * tip);
        let local = p - PORTRAIT_PIVOT;
        *point = (origin + local * scale).to_array();
        let mut facing = n / scale;
        if tip > 0. && tip < 1. {
            // Inverse transpose of the changing cross-section below the nape.
            let slope = flare * local * (-2.15 * 6. * tip * (1. - tip));
            facing.y = (n.y - slope.x * facing.x - slope.z * facing.z) / (scale.y + slope.y);
        }
        *normal = facing.normalize_or(n).to_array();
    }
}

pub(super) fn face(
    m: &mut Figure,
    d: &Design,
    style: Option<PlayerStyle>,
    cap_front: Option<u32>,
) -> usize {
    let mut f = Face::new(d);
    let mut e = Expression::for_design(d);
    if let Some(style) = style {
        player::portrait(&mut f, &mut e, d, style);
    }
    let skull = m.positions.len();
    f.draw(m, d.skin);
    m.finish(skull, Layer::Skin);
    features::draw(m, d, &f, &e, style);
    if style.is_none() && matches!(d.source, "mn_portrait_ice_agent" | "mn_portrait_ice_operative" | "mn_ice_dax") {
        // Curved knitted face covering, head-joint bound, below the eyes.
        f.panel(m, [0x242720, 0x394035], [-0.45, 0.45], 0.075, |t| {
            let x = (2. * t - 1.).abs();
            [2.70 + 0.105*x, 2.914 + 0.028*x]
        });
        f.panel(m, [0x293027, 0x535b48], [-0.43, 0.43], 0.081, |t| {
            let x = (2. * t - 1.).abs();
            [2.898 + 0.028*x, 2.916 + 0.028*x]
        });
    }
    let locks = m.positions.len();
    if let Some(look) = style
        && matches!(look.haircut, PlayerHair::Bald | PlayerHair::HighPony)
    {
        // Leave both the scalp and nape exposed. The high ponytail crosses
        // the shoulder, so it is fitted after the head and coat are sized.
        hats::draw(m, d, style, cap_front);
        return locks;
    }
    let hair_finish = m.finishes.len();
    // Player curls sit on a short crop. The cast's puffs have two tied
    // bunches that would hide the individual curls around the crown.
    if style.is_some() && d.hair == Hair::Puffs {
        hair::draw(
            m,
            &Design {
                hair: Hair::Crop,
                ..*d
            },
            &f,
        );
    } else {
        hair::draw(m, d, &f);
    }
    if style.is_some() {
        player::fringe(m, d);
    }
    // Keep the more specific tied strands above the base hair finish.
    m.finishes.insert(hair_finish, (locks..m.positions.len(), Layer::Hair));
    hats::draw(m, d, style, cap_front);
    locks
}

#[cfg(test)]
mod tests {
    use super::super::designs::CAST;
    use super::*;

    fn skull_height(d: &Design) -> std::ops::Range<f32> {
        if crystal_render_api::northstar_cast::team_ice_source(d.source).is_some() {
            // These six have an independent, larger field fit.
            0.70..0.75
        } else if d.height < 1.22 {
            0.87..0.91
        } else {
            0.77..0.86
        }
    }

    #[test]
    fn native_smelter_head_uses_its_orange_protective_shell_not_blue_lenses() {
        use crate::northstar_people::Model;
        let original = Model::find("mn_var_smelter").unwrap().design();
        assert!(original.hat == Hat::Goggles);
        assert_eq!(original.trim, 0xf9915b);
        let fitted = source_head_design(original);
        assert!(fitted.hat == Hat::Hardhat);
        assert_eq!(fitted.skin, original.skin);
        assert_eq!(fitted.hair_color, original.hair_color);
        assert_eq!(fitted.top, original.top);
        assert_eq!(fitted.bottom, original.bottom);
        assert_eq!(fitted.boots, original.boots);
        let mut mesh = Figure::default();
        hats::draw(&mut mesh, &fitted, None, None);
        let color = super::super::surface::pigment;
        assert!(mesh.colors.contains(&color(0xf9915b)), "source orange shell");
        assert!(!mesh.colors.contains(&color(0x1a9fc0)) && !mesh.colors.contains(&color(0x377da1)));
        assert!(mesh.joints.iter().all(|j| j[0] == H));
        assert!(mesh.positions.iter().any(|p| p[1] > 3.78));
        for source in ["mn_var_harbor_mechanic", "mn_var_miner", "mn_var_quarry_worker"] {
            let other = Model::find(source).unwrap().design();
            let unchanged = source_head_design(other);
            assert!(unchanged.hat == other.hat);
            assert_eq!(unchanged.hair_color, other.hair_color);
        }
    }
    #[test]
    fn fitted_heads_keep_age_proportions_and_reach_the_neck() {
        use super::super::{Model, surface::SHOULDERS};
        for d in CAST {
            let m = Model::find(d.source).expect("catalogued").figure();
            // The skull rings precede all the detail on the head joint.
            // Measure after wardrobe fitting, including the starter path.
            let start = m.joints.iter().position(|j| j[0] == H).expect("head");
            let skull = &m.positions[start..start + Face::new(d).rows.len() * SKULL_SECTIONS];
            let (mut chin, mut crown) = (f32::INFINITY, f32::NEG_INFINITY);
            for &[_, y, _] in skull {
                chin = chin.min(y);
                crown = crown.max(y);
            }
            let height = crown - chin;
            let range = match d.source {
                "mn_player_m" | "mn_player_f" => 0.85..0.90,
                _ => skull_height(d),
            };
            assert!(
                range.contains(&height),
                "{} skull height {height}",
                d.source
            );
            let overlap = m
                .positions
                .iter()
                .zip(&m.joints)
                .any(|(&[x, y, z], joint)| {
                    joint[0] == SHOULDERS && x.abs() < 0.15 && z.abs() < 0.18 && y > chin + 0.05
                });
            assert!(overlap, "{} has a gap above the neck", d.source);
        }
    }

    #[test]
    fn ice_field_skulls_have_compact_readable_anime_proportions() {
        use super::super::Model;
        for source in ["mn_portrait_ice_agent", "mn_portrait_ice_operative",
            "mn_portrait_ice_enforcer", "mn_ice_dax", "mn_ice_tova", "mn_ice_bell"] {
            let model = Model::find(source).expect("catalogued ICE role");
            let d = model.design();
            let mut m = Figure::default();
            build(&mut m, d);
            let skull = &m.positions[..Face::new(d).rows.len() * SKULL_SECTIONS];
            let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for point in skull.iter().copied().map(Vec3::from_array) {
                lo = lo.min(point);
                hi = hi.max(point);
            }
            let size = hi - lo;
            // Player-quality adult chibi, not a uniformly stretched character.
            assert!((0.65..0.71).contains(&size.x), "{source}: head width {}", size.x);
            assert!((0.70..0.75).contains(&size.y), "{source}: head height {}", size.y);
            assert!((0.90..0.98).contains(&(size.x / size.y)), "{source}: skull aspect");
            assert!(m.normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
            assert!(m.joints[..skull.len()].iter().all(|j| j[0] == H));
        }
    }

    #[test]
    fn skull_proportions_and_neck_contact_survive_different_costumes() {
        for d in CAST {
            let mut m = Figure::default();
            build(&mut m, d);
            // Measure only the skull. A crown, hood, beard or ponytail can
            // legitimately change the full silhouette without changing age.
            let skull = &m.positions[..Face::new(d).rows.len() * SKULL_SECTIONS];
            let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for point in skull.iter().copied().map(Vec3::from_array) {
                lo = lo.min(point);
                hi = hi.max(point);
            }
            let span = hi - lo;
            let width = span.x / span.y;
            assert!((0.8..1.).contains(&width), "{}", d.source);
            assert!((lo.y - portrait_origin(d).y).abs() < 0.04, "{}", d.source);
            assert!(skull_height(d).contains(&span.y), "{}", d.source);
            assert!(
                m.normals
                    .iter()
                    .all(|n| Vec3::from_array(*n).is_normalized()),
                "{}",
                d.source
            );
        }
    }
}
