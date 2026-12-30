//! Editable Blender tailoring. The renderer remains one native Figure and
//! one original human skin. These named semantic material groups preserve
//! player's selected coat, trim, hair and shoe colors, not preview RGB.
use super::designs::Design;
use super::detail::Layer;
use super::surface::{BONES, Figure, pigment, shade};
use bevy::math::{Quat, Vec3, vec3 as v};

#[derive(serde::Deserialize)]
struct Wardrobe {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    group: String,
    name: String,
    bone: String,
    role: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static WARDROBE: std::sync::LazyLock<Wardrobe> = std::sync::LazyLock::new(|| {
    let kit: Wardrobe = serde_json::from_str(include_str!(
        "../../models/northstar_wardrobe/hero-wardrobe.json"
    ))
    .expect("checked native hero tailoring");
    assert_eq!(kit.schema, 1);
    kit
});

fn add(m: &mut Figure, p: &Part, color: u32) {
    let n = p.positions.len();
    assert_eq!(p.normals.len(), n);
    assert!(p.indices.iter().all(|&i| (i as usize) < n));
    let bone = BONES
        .iter()
        .position(|&b| b == p.bone)
        .expect("native tailoring joint") as u16;
    let offset = m.positions.len() as u32;
    m.positions.extend(&p.positions);
    m.normals.extend(
        p.normals
            .iter()
            .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
    );
    m.colors.extend(std::iter::repeat_n(pigment(color), n));
    m.joints.extend(std::iter::repeat_n([bone, 0, 0, 0], n));
    m.weights.extend(std::iter::repeat_n([1., 0., 0., 0.], n));
    m.indices.extend(p.indices.iter().map(|i| offset + i));
}

fn light_mixed(a: u32, b: u32, amount: f32) -> u32 {
    let ch = |shift| {
        let x = (a >> shift) & 255u32;
        let y = (b >> shift) & 255u32;
        ((x as f32 + (y as f32 - x as f32) * amount).round() as u32) << shift
    };
    ch(16) | ch(8) | ch(0)
}

pub(super) fn cap(m: &mut Figure, d: &Design, cloth: u32, ranger: bool, front: Option<u32>) {
    for p in &WARDROBE.parts {
        let bill = p.name.contains("bill");
        if !(p.group == "cap" && (!ranger || !bill) || ranger && p.group == "ranger") {
            continue;
        }
        let color = match p.role.as_str() {
            "cloth" => cloth,
            "shade" if ranger => shade(d.trim, 0.72),
            "shade" => shade(cloth, 0.66),
            "edge" => light_mixed(cloth, 0xfff3da, 0.21),
            "stitch" => light_mixed(if ranger { d.trim } else { cloth }, 0xfff3da, 0.43),
            _ => panic!("unexpected hat material"),
        };
        let start = m.positions.len();
        add(m, p, color);
        if let Some(panel) = front.filter(|_| p.role == "cloth") {
            // Use the original six-panel dome. The front two seams sit
            // thirty degrees either side of the crown's receding center.
            let panel = light_mixed(panel, 0xe2f1ff, 0.58);
            for (&[x, y, z], ink) in p.positions.iter().zip(&mut m.colors[start..]) {
                let depth = z + 0.035 + 0.083 * (y - 3.345);
                let edge = 0.63 * depth - x.abs();
                let inside = (0.5 + edge / 0.036).clamp(0., 1.);
                *ink = pigment(light_mixed(cloth, panel, inside));
            }
        }
    }
}

pub(super) fn sweep_fringe(m: &mut Figure, hair: u32) {
    for p in WARDROBE.parts.iter().filter(|p| p.group == "sweep") {
        let color = match p.role.as_str() {
            "hair" => hair,
            "hair-shadow" => shade(hair, 0.71),
            "hair-glint" => light_mixed(hair, 0xffdbb2, 0.17),
            _ => panic!("unexpected swept fringe material"),
        };
        add(m, p, color);
    }
}

pub(super) fn pack(m: &mut Figure, canvas: u32, tape: u32) {
    for p in WARDROBE.parts.iter().filter(|p| p.group == "pack") {
        let c = match p.role.as_str() {
            "cloth" => canvas,
            "shade" => tape,
            "edge" => shade(canvas, 1.19),
            "hardware" => 0xdcb66c,
            _ => panic!("unexpected backpack material"),
        };
        add(m, p, c);
    }
}

pub(super) fn shoe(m: &mut Figure, d: &Design, side: f32) {
    let group = if side > 0. { "shoe_left" } else { "shoe_right" };
    let x = 0.317 * side;
    let mut foot = None;
    for p in WARDROBE.parts.iter().filter(|p| p.group == group) {
        let c = match p.role.as_str() {
            "sole" => 0x211c29,
            "rubber" => 0xffebce,
            "leather" => d.boots,
            "shade" => shade(d.boots, 0.70),
            "stitch" => 0xfff5df,
            "accent" => d.accent,
            _ => panic!("unexpected sneaker material"),
        };
        let first = m.positions.len();
        add(m, p, c);
        foot = Some(m.joints[first][0]);
        if p.role == "accent" {
            // Sew the two rows onto the outside of the leather quarters.
            for point in &mut m.positions[first..] {
                point[0] += 0.016 * (point[0] - x).signum();
            }
        }
        if matches!(p.role.as_str(), "leather" | "shade") {
            m.finish(first, Layer::Leather);
        }
    }
    let foot = foot.expect("fitted sneaker requires the authored foot binding");
    // The kit leaves room between the crossed laces and the upper. Pad
    // that space with a tongue and tuck the ends into the two facings.
    let first = m.positions.len();
    m.turned(
        foot,
        shade(d.boots, 0.78),
        v(x, 0.218, 0.122),
        v(0.113, 0.040, 0.164),
        Quat::from_rotation_x(0.434),
    );
    for edge in [-1., 1.] {
        m.taper(
            foot,
            shade(d.boots, 1.12),
            v(x + edge * 0.087, 0.192, 0.243),
            v(x + edge * 0.086, 0.282, 0.049),
            0.022,
            0.027,
        );
    }
    m.finish(first, Layer::Leather);
}

#[cfg(test)]
mod tests {
    use super::super::Model;
    use super::*;
    #[test]
    fn authored_native_wardrobe_all_groups_have_geometry_and_original_joint_binding() {
        let player = Model::find("mn_player_m").unwrap();
        let d = player.design();
        for (group, expected) in [
            ("cap", "Head"),
            ("ranger", "Head"),
            ("sweep", "Head"),
            ("pack", "Chest"),
            ("shoe_left", "LeftFoot"),
            ("shoe_right", "RightFoot"),
        ] {
            let mut f = Figure::default();
            let parts: Vec<_> = WARDROBE.parts.iter().filter(|p| p.group == group).collect();
            assert!(!parts.is_empty());
            for p in parts {
                assert_eq!(p.bone, expected);
                assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(
                    p.normals
                        .iter()
                        .all(|n| (Vec3::from_array(*n).length() - 1.).abs() < 0.0001)
                );
                add(&mut f, p, d.top);
            }
            let joint = BONES.iter().position(|&b| b == expected).unwrap() as u16;
            assert!(f.joints.iter().all(|b| b[0] == joint));
            assert!(f.weights.iter().all(|w| w[0] == 1.));
            assert!(f.indices.iter().all(|&i| (i as usize) < f.positions.len()));
        }
        // The authored cap retains a perceptible raised baseball bill.
        let mut f = Figure::default();
        cap(&mut f, d, d.accent, false, None);
        let max_z = f.positions.iter().map(|p| p[2]).fold(0., f32::max);
        assert!(max_z > 0.82 && max_z < 1.0);
        let mut f = Figure::default();
        shoe(&mut f, d, 1.);
        let floor = f.positions.iter().map(|p| p[1]).fold(1., f32::min);
        assert!(floor.abs() < 0.00001);
    }
}
