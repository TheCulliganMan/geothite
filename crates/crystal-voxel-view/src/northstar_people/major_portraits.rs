//! Three original sculpted named-cast hair silhouettes share the native
//! head bone, selection colors and portrait sizing. No sidecar rendering.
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
static CAST: std::sync::LazyLock<Portraits> = std::sync::LazyLock::new(|| {
    let asset: Portraits = serde_json::from_str(include_str!(
        "../../models/northstar_wardrobe/major-portraits.json"
    ))
    .expect("checked native major cast grooming");
    assert_eq!(asset.schema, 1);
    asset
});

pub(super) fn draw(m: &mut Figure, d: &Design) -> bool {
    let group = match d.source {
        "mn_rival_reed" => "reed",
        "mn_portrait_ice_enforcer" => "voss",
        "mn_story_ivy" => "ivy",
        _ => return false,
    };
    for p in CAST.parts.iter().filter(|p| p.group == group) {
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "{}", p.name);
        assert!(p.indices.iter().all(|&i| (i as usize) < n), "{}", p.name);
        let base = d.hair_color;
        let c = match p.role.as_str() {
            "hair" => base,
            "hair-light" if group == "voss" => 0x343331,
            "hair-light" => shade(base, 1.19),
            "hair-shadow" => shade(base, 0.68),
            "silver" => 0x8a96ac,
            "gold" => 0xffcc4b,
            _ => panic!("invalid major-cast pigment"),
        };
        let first = m.positions.len() as u32;
        m.positions.extend(&p.positions);
        m.normals.extend(
            p.normals.iter().map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        if let Some(tones)=&p.tone {
            assert_eq!(tones.len(), n, "{} scalp tone", p.name);
            assert!(tones.iter().all(|t| (0.84..=1.15).contains(t)),"{} authored tone",p.name);
            m.colors.extend(tones.iter().map(|&t| pigment(shade(c,t))));
        } else {
            m.colors.extend(std::iter::repeat_n(pigment(c), n));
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
    fn signature_portraits_have_closed_distinct_native_head_geometry() {
        for (source, count) in [("mn_rival_reed", 10), ("mn_portrait_ice_enforcer", 9), ("mn_story_ivy", 11)] {
            let model = super::super::Model::find(source).expect("named cast");
            let mut m = Figure::default();
            assert!(draw(&mut m, model.design()));
            let group = match source {
                "mn_rival_reed" => "reed",
                "mn_portrait_ice_enforcer" => "voss",
                _ => "ivy",
            };
            assert_eq!(CAST.parts.iter().filter(|p| p.group == group).count(), count);
            if group == "ivy" {
                assert_eq!(CAST.parts.iter().filter(|p| p.group == "ivy" && p.role == "gold").count(), 2);
                assert!(CAST.parts.iter().any(|p| p.group == "ivy" && p.name == "slender golden pin"));
                assert!(CAST.parts.iter().any(|p| p.group == "ivy" && p.name == "gold pin head"));
            }
            assert!(m.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(m.joints.iter().all(|j| j[0] == HEAD));
            let cap=CAST.parts.iter().find(|p|p.group==group && p.name=="continuous sculpted scalp").unwrap();
            assert!(cap.positions.len()<=3300);
            let tone=cap.tone.as_ref().expect("physical scalp's continuous pigment shading");
            assert!(tone.iter().all(|t| (0.84..=1.15).contains(t)));
            assert_eq!(tone.len(),cap.positions.len());
            assert!(tone.iter().any(|&t|t<0.91)&&tone.iter().any(|&t|t>1.04));
            // The actual rear/side silhouette now contains a hand-sculpted
            // graded nape cut and mild pigment response, not a horizontal
            // helmet edge. The front of the head stays in the source palette.
            assert!(cap.positions.iter().zip(tone).any(|(p,t)|p[2]< -0.35&&p[1]<3.15&&*t<0.93));
            assert!(cap.positions.iter().zip(tone).filter(|(p,_)|p[2]>0.35).all(|(_,t)|(*t-1.).abs()<0.035));
        }
    }
}
