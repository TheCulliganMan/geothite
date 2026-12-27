//! Exact actor IDs retain independent designed colors, clothing and joints.
//! Distinct everyday grooms use original editable Blender geometry.
use super::designs::Design;
use super::surface::{Figure, HEAD, pigment, shade};
use bevy::math::Vec3;

#[derive(serde::Deserialize)]
struct Portraits {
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
    /// Authored subtle pigment response for the continuous sculpted scalp.
    #[serde(default)]
    tone: Option<Vec<f32>>,
}
static ASSET: std::sync::LazyLock<Portraits> = std::sync::LazyLock::new(|| {
    let a: Portraits = serde_json::from_str(include_str!(
        "../../models/northstar_wardrobe/everyday-portraits.json"
    )).expect("checked native everyday grooming");
    assert_eq!(a.schema, 1);
    a
});

// jaw width, upper cheek width, forehead depth, eye aperture. These
// exact-ID choices are character sculpt direction, not pigment-derived.
const LOOKS: [(&str, &str, [f32; 4]); 12] = [
    ("mn_var_schoolboy_copper", "boy-copper", [1.035, 1.02, 1.02, 1.05]),
    ("mn_var_schoolboy_moss", "boy-moss", [0.96, 1.04, 1.02, 1.02]),
    ("mn_var_schoolboy_sky", "boy-sky", [0.95, 0.98, 0.98, 1.10]),
    ("mn_var_schoolboy_maroon", "boy-maroon", [1.07, 1.035, 1.025, 0.96]),
    ("mn_var_schoolboy_teal", "boy-teal", [1.03, 0.965, 1.01, 1.04]),
    ("mn_var_schoolboy_sand", "boy-sand", [0.99, 1.06, 0.99, 1.06]),
    ("mn_resident_scientist_wardrobe_gray", "scientist-gray", [1.04, 0.96, 1.045, 0.94]),
    ("mn_resident_scientist_wardrobe_teal", "scientist-teal", [0.98, 1.04, 1.02, 1.05]),
    ("mn_resident_nurse_wardrobe_blue", "nurse-blue", [0.98, 1.05, 1.01, 1.03]),
    ("mn_resident_nurse_wardrobe_deep", "nurse-deep", [1.06, 1.02, 0.99, 1.08]),
    ("mn_resident_gentleman_wardrobe_bronze", "gentleman-bronze", [1.07, 1.02, 1.04, 0.98]),
    ("mn_duty_ranger_b_wardrobe_deep", "ranger-deep", [1.02, 0.98, 1.035, 1.00]),
];

pub(super) fn profile(d: &Design) -> Option<[f32; 4]> {
    LOOKS.iter().find(|x| x.0 == d.source).map(|x| x.2)
}

pub(super) fn draw(m: &mut Figure, d: &Design) -> bool {
    let Some((_, group, _)) = LOOKS.iter().find(|x| x.0 == d.source) else { return false; };
    for p in ASSET.parts.iter().filter(|p| p.group == *group) {
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "{}", p.name);
        assert!(p.indices.iter().all(|&i| (i as usize) < n), "{}", p.name);
        let color = match p.role.as_str() {
            "hair" => d.hair_color,
            "hair-light" => shade(d.hair_color, 1.16),
            "hair-shadow" => shade(d.hair_color, 0.70),
            _ => panic!("invalid everyday grooming pigment"),
        };
        let first = m.positions.len() as u32;
        m.positions.extend(&p.positions);
        m.normals.extend(p.normals.iter().map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()));
        if let Some(tones)=&p.tone {
            assert_eq!(tones.len(), n, "{} scalp tone", p.name);
            assert!(tones.iter().all(|t| (0.84..=1.15).contains(t)),"{} authored tone",p.name);
            m.colors.extend(tones.iter().map(|&t| pigment(shade(color,t))));
        } else {
            m.colors.extend(std::iter::repeat_n(pigment(color), n));
        }
        m.joints.extend(std::iter::repeat_n([HEAD, 0, 0, 0], n));
        m.weights.extend(std::iter::repeat_n([1., 0., 0., 0.], n));
        m.indices.extend(p.indices.iter().map(|i| first + i));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twelve_everyday_grooms_are_distinct_native_visible_actor_meshes() {
        let mut ids = std::collections::BTreeSet::new();
        let mut signatures = std::collections::BTreeSet::new();
        for (source, group, _) in LOOKS {
            let model = super::super::Model::find(source).expect("live actor id");
            let mut m = Figure::default();
            assert!(ids.insert(source));
            assert!(draw(&mut m, model.design()));
            assert!(ASSET.parts.iter().any(|p| p.group == group));
            assert!(m.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(m.joints.iter().all(|j| j[0] == HEAD));
            let cap=ASSET.parts.iter().find(|p|p.group==group && p.name=="continuous styled scalp").unwrap();
            let limit=5200; // existing geometry plus only 688 new scalp vertices; braids remain separately authored.
            assert!(cap.positions.len()<limit);
            let tone=cap.tone.as_ref().expect("physical scalp's continuous pigment shading");
            assert!(tone.iter().all(|t| (0.84..=1.15).contains(t)));
            assert_eq!(tone.len(),cap.positions.len());
            assert!(tone.iter().any(|&t|t<0.91)&&tone.iter().any(|&t|t>1.04));
            // The actual rear/side silhouette now contains a hand-sculpted
            // graded nape cut and mild pigment response, not a horizontal
            // helmet edge. The front of the head stays in the source palette.
            assert!(cap.positions.iter().zip(tone).any(|(p,t)|p[2]< -0.35&&p[1]<3.15&&*t<0.93));
            assert!(cap.positions.iter().zip(tone).filter(|(p,_)|p[2]>0.35).all(|(_,t)|(*t-1.).abs()<0.035));
            let signature = m.positions.iter().flatten().fold(0_u64, |a, x| a.rotate_left(5) ^ x.to_bits() as u64);
            assert!(signatures.insert(signature), "{source} uses indistinguishable geometry");
        }
        assert_eq!(ids.len(), 12);
    }
}
