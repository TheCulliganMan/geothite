//! The hero Blender garment is installed into the actual native bind skin.
//! Authoring cages are retargeted to live jacket/body and leg geometry,
//! including selected body size, clothing colors and animation blends.
use super::clothes::{Bodice, bind};
use super::designs::{Cut, Design};
use super::surface::{Figure, HIPS, pigment, shade};
use bevy::math::{Vec3, vec3 as v};

#[derive(serde::Deserialize)]
struct HeroBody {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    group: String,
    name: String,
    role: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static BODY: std::sync::LazyLock<HeroBody> = std::sync::LazyLock::new(|| {
    let body: HeroBody = serde_json::from_str(include_str!(
        "../../models/northstar_wardrobe/hero-body.json"
    ))
    .expect("authored hero body");
    assert_eq!(body.schema, 1);
    body
});

static MAJOR_TAILORING: std::sync::LazyLock<HeroBody> = std::sync::LazyLock::new(|| {
    let body: HeroBody = serde_json::from_str(include_str!(
        "../../models/northstar_wardrobe/major-tailoring.json"
    ))
    .expect("authored named-cast tailoring");
    assert_eq!(body.schema, 1);
    body
});

fn major_group(d: &Design) -> Option<&'static str> {
    match d.source {
        "mn_rival_reed" => Some("reed"),
        "mn_portrait_ice_enforcer" => Some("voss"),
        "mn_story_ivy" => Some("ivy"),
        _ => None,
    }
}

pub(super) fn major_outfit(m: &mut Figure, d: &Design, b: &Bodice) -> bool {
    let Some(group) = major_group(d) else { return false; };
    for part in MAJOR_TAILORING.parts.iter().filter(|p| p.group == group) {
        let color = match part.role.as_str() {
            "coat" => d.top,
            "lining" => d.trim,
            "paper" => 0xeadebc,
            "paper-fold" => 0x9d956f,
            "clinic-pin" => 0xc08a32,
            "clinic-pin-face" => d.accent,
            "seam" => shade(d.top, 1.14),
            "edge" => shade(d.top, 0.54),
            "metal" if group == "voss" => d.accent,
            "metal" => 0xe5c78b,
            "belt" => d.boots,
            "buckle" => 0xf4efe1,
            "pants" => d.bottom,
            _ => panic!("unknown major-cast textile pigment"),
        };
        emit(m, part, color, |p, n| {
            let [x, z, c] = sample_profile(&REF, p.y);
            let (w, depth, center) = b.at(p.y);
            let scale = v(w / x, 1., depth / z);
            let shaped = v(p.x * scale.x, p.y, center + (p.z - c) * scale.z);
            let (a, b, t) = bind(p.y);
            (shaped, n / scale, [a, b], t)
        });
    }
    true
}

pub(super) fn uses_torso(d: &Design) -> bool {
    major_group(d).is_some()
        || matches!(d.source, "mn_player_m" | "mn_player_f") && matches!(d.cut, Cut::Jacket | Cut::Track)
}

fn emit(
    m: &mut Figure,
    p: &Part,
    color: u32,
    fit: impl Fn(Vec3, Vec3) -> (Vec3, Vec3, [u16; 2], f32),
) {
    let n = p.positions.len();
    assert_eq!(p.normals.len(), n);
    assert!(p.indices.iter().all(|&i| (i as usize) < n), "{}", p.name);
    let first = m.positions.len() as u32;
    for (&pos, &normal) in p.positions.iter().zip(&p.normals) {
        let (point, normal, bones, w) = fit(Vec3::from_array(pos), Vec3::from_array(normal));
        m.positions.push(point.to_array());
        m.normals.push(normal.normalize_or(Vec3::Y).to_array());
        m.colors.push(pigment(color));
        m.joints.push([bones[0], bones[1], 0, 0]);
        let w = w.clamp(0., 1.);
        m.weights.push([1. - w, w, 0., 0.]);
    }
    m.indices.extend(p.indices.iter().map(|i| first + i));
}

// Same medium authored parka profile as the Blender rig. Runtime fit
// maps this cage through Bodice::at to preserve every selectable build.
const REF: [[f32; 4]; 11] = [
    [1.32, 0.382, 0.277, 0.017],
    [1.372, 0.398, 0.304, 0.022],
    [1.508, 0.351, 0.295, 0.025],
    [1.62, 0.342, 0.295, 0.019],
    [1.83, 0.38665, 0.295, 0.011],
    [1.969, 0.419, 0.307, 0.013],
    [2.132, 0.437, 0.326, 0.010],
    [2.261, 0.445, 0.309, 0.008],
    [2.364, 0.430, 0.279, 0.004],
    [2.445, 0.356, 0.211, -0.001],
    [2.514, 0.191, 0.157, -0.013],
];

fn sample_profile(table: &[[f32; 4]], y: f32) -> [f32; 3] {
    let i = table
        .partition_point(|p| p[0] < y)
        .clamp(1, table.len() - 1);
    let [lo, x, z, c] = table[i - 1];
    let [hi, x1, z1, c1] = table[i];
    let t = ((y - lo) / (hi - lo)).clamp(0., 1.);
    [x + (x1 - x) * t, z + (z1 - z) * t, c + (c1 - c) * t]
}

pub(super) fn torso(m: &mut Figure, d: &Design, b: &Bodice, group: &str) {
    for part in BODY.parts.iter().filter(|p| p.group == group) {
        let color = match part.role.as_str() {
            "coat" => d.top,
            "lining" => d.trim,
            "seam" => shade(d.top, 1.21),
            "edge" => shade(d.top, 0.61),
            "metal" => 0xe5c78b,
            _ => panic!("unknown hero jacket pigment"),
        };
        emit(m, part, color, |p, n| {
            let [x, z, c] = sample_profile(&REF, p.y);
            let (w, depth, center) = b.at(p.y);
            let scale = v(w / x, 1., depth / z);
            let shaped = v(p.x * scale.x, p.y, center + (p.z - c) * scale.z);
            let (a, b, t) = bind(p.y);
            (shaped, n / scale, [a, b], t)
        });
    }
}

// Authored trouser reference profile: y, radius, center z, center x.
// The authored crease shape is scaled, not reinterpreted by the animator.
const LEG_REF: [[f32; 4]; 13] = [
    [0.176, 0.139, -0.145, 0.303],
    [0.30, 0.173, -0.117, 0.297],
    [0.39, 0.190, -0.096, 0.291],
    [0.51, 0.207, -0.061, 0.287],
    [0.61, 0.208, -0.035, 0.282],
    [0.69, 0.193, -0.013, 0.277],
    [0.76, 0.172, 0.004, 0.274],
    [0.80, 0.174, 0.012, 0.271],
    [0.885, 0.186, 0.014, 0.257],
    [1.007, 0.206, 0.018, 0.242],
    [1.14, 0.229, 0.024, 0.225],
    [1.27, 0.236, 0.030, 0.207],
    [1.39, 0.216, 0.037, 0.189],
];

pub(super) fn trousers(
    m: &mut Figure,
    d: &Design,
    s: f32,
    leg: u16,
    radius: f32,
    calf: f32,
    waistband: Option<f32>,
) {
    let group = if s > 0. { "leg_left" } else { "leg_right" };
    for part in BODY.parts.iter().filter(|p| p.group == group) {
        let color = if part.role == "denim-fold" {
            shade(d.bottom, 0.72)
        } else {
            d.bottom
        };
        emit(m, part, color, |p, n| {
            let [r, cz, cx] = sample_profile(&LEG_REF, p.y);
            let lower = ((p.y - 0.193) / 0.587).clamp(0., 1.);
            let upper = ((p.y - 0.78) / 0.521).clamp(0., 1.18);
            let knee_blend = ((p.y - 0.69) / 0.18).clamp(0., 1.);
            let base_scale = (calf / 0.199) * (1. - knee_blend) + (radius / 0.218) * knee_blend;
            let mut scale = v(base_scale, 1., base_scale);
            let center_x = s * (0.303 - 0.029 * lower - 0.072 * upper);
            let mut center_z = -0.149 + 0.16 * lower + 0.020 * upper;
            if let Some(limit) = waistband {
                // Keep upper seam beneath the existing jacket/hip panel.
                let draw = ((upper - 0.75) / 0.28).clamp(0., 1.);
                let excess = (center_x.abs() + r * scale.x - limit).max(0.);
                scale.x = (scale.x - excess * draw / r).max(0.30);
                let depth = r * 1.085 * scale.z;
                let inset = 0.5 * (depth - 0.182).max(0.) * ((upper - 0.36) / 0.38).clamp(0., 1.);
                center_z -= inset;
                scale.z = (scale.z - inset / (r * 1.085)).max(0.30);
            }
            let pos = v(
                center_x + (p.x - s * cx) * scale.x,
                p.y,
                center_z + (p.z - cz) * scale.z,
            );
            let (a, b, w) = if p.y < 0.78 {
                (
                    leg + 1,
                    if lower > 0.5 { leg } else { leg + 2 },
                    if lower > 0.5 {
                        ((lower - 0.759) * 2.).max(0.)
                    } else {
                        (0.5 - lower * 2.2).max(0.)
                    },
                )
            } else {
                (
                    leg,
                    if upper > 0.56 { HIPS } else { leg + 1 },
                    if upper > 0.56 {
                        ((upper - 0.744) * 1.617).clamp(0., 0.805)
                    } else {
                        (0.49 - upper * 2.).max(0.)
                    },
                )
            };
            (pos, n / scale, [a, b], w)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::Model;
    use super::*;
    #[test]
    fn named_cast_tailoring_preserves_weighted_native_animation_skin() {
        for (source, group, count) in [("mn_rival_reed", "reed", 15), ("mn_portrait_ice_enforcer", "voss", 13), ("mn_story_ivy", "ivy", 11)] {
            let model = Model::find(source).expect("named cast");
            assert_eq!(major_group(model.design()), Some(group));
            assert_eq!(MAJOR_TAILORING.parts.iter().filter(|p| p.group == group).count(), count);
            let f = model.figure();
            assert_eq!(f.positions.len(), f.weights.len());
            assert!(f.positions.iter().flatten().all(|x| x.is_finite()));
            assert!(f.weights.iter().all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001));
            assert!(f.joints.iter().zip(&f.weights).any(|(j, w)| j[0] != j[1] && w[1] > 0.1));
        }
    }
    #[test]
    fn reed_chart_is_fitted_inside_the_breast_pocket_not_a_floating_grid() {
        let model = Model::find("mn_rival_reed").unwrap();
        let d = model.design();
        let original = super::super::CAST.iter().find(|x| x.source == d.source).unwrap();
        assert_eq!((d.height, d.width, d.female), (original.height, original.width, original.female));
        assert_eq!(d.top, 0xa52952);
        let chart = MAJOR_TAILORING.parts.iter().find(|p| p.group == "reed" && p.role == "paper").unwrap();
        assert!(chart.positions.iter().all(|p| (-0.32..=-0.20).contains(&p[0]) && (2.14..=2.25).contains(&p[1])));
        let f = model.figure();
        assert!(f.colors.contains(&pigment(0xeadebc)));
        assert!(!f.colors.contains(&pigment(0x90b581)));
        assert!(!f.colors.contains(&pigment(0xb2d5bf)));
        assert!(f.weights.iter().all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001));
    }
    #[test]
    fn ivy_has_the_approved_pointed_clinic_collar_and_flat_gold_clasp() {
        let model = Model::find("mn_story_ivy").unwrap();
        let d = model.design();
        let parts: Vec<_> = MAJOR_TAILORING.parts.iter().filter(|p| p.group == "ivy").collect();
        let collars: Vec<_> = parts.iter().filter(|p| p.name == "pointed white clinic collar").collect();
        assert_eq!(collars.len(), 2);
        assert!(collars.iter().all(|p| p.positions.iter().any(|v| v[1] < 2.20)));
        assert!(collars.iter().all(|p| p.positions.iter().any(|v| v[0].abs() > 0.24)));
        let clasp = parts.iter().find(|p| p.role == "clinic-pin-face").unwrap();
        assert!(clasp.positions.iter().all(|p| p[0].abs() <= 0.04 && (2.23..=2.30).contains(&p[1])));
        let f = model.figure();
        assert!(f.colors.contains(&pigment(d.trim)) && f.colors.contains(&pigment(d.accent)));
        assert!(f.weights.iter().all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001));
    }
    #[test]
    fn hero_body_authored_mesh_is_layered_and_retargeted_to_live_native_skin() {
        let d = Model::find("mn_player_m").unwrap();
        let f = d.figure();
        let mut groups = std::collections::BTreeSet::new();
        for p in &BODY.parts {
            groups.insert(p.group.as_str());
            assert!(!p.name.is_empty());
            assert!(p.positions.iter().flatten().all(|x| x.is_finite()));
            assert_eq!(p.positions.len(), p.normals.len());
            assert!(p.indices.iter().all(|&i| (i as usize) < p.positions.len()));
        }
        assert_eq!(
            groups,
            ["leg_left", "leg_right", "parka", "torso"]
                .into_iter()
                .collect()
        );
        assert_eq!(f.positions.len(), f.weights.len());
        assert!(
            f.weights
                .iter()
                .all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001)
        );
        assert!(
            f.joints
                .iter()
                .zip(&f.weights)
                .any(|(j, w)| j[0] == 11 && j[1] == 12 && w[1] > 0.03)
        );
        assert!(f.positions.iter().any(|p| p[1] == 0.));
    }
}
