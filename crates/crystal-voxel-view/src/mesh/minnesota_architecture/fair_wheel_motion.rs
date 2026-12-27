//! The authored Fair wheel uses one immutable vertex-domain tag per model
//! part. The renderer rotates the original rigid wheel structure around its
//! center while translating every gondola by its suspension axle; cabin
//! axes and normals stay vertical. No gameplay or terrain rebuild is needed.
use bevy::math::{Vec2, Vec3};

pub(super) const CENTER: Vec2 = Vec2::new(4.0, 8.45);
pub(super) const RADIUS: f32 = 3.10;
pub(super) const ROTOR: f32 = 86500.;
pub(super) const ROTOR_LAMP: f32 = 86501.;
pub(in crate::mesh) const CABIN: f32 = 86502.;
pub(in crate::mesh) const CABIN_LAMP: f32 = 86503.;
const BIAS: f32 = 128.;
const STEP: f32 = 16.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Fixed,
    Rotor,
    Cabin(u8),
}

pub(super) fn role(name: &str) -> Part {
    if let Some(tail) = name.strip_prefix("Gondola ") {
        if let Some(index) = tail
            .get(..2)
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|i| *i < 16)
        {
            return Part::Cabin(index);
        }
    }
    if [
        "Mechanical base shoes",
        "Triangulated standing steel support",
        "Axle brass bearing",
        "Axle enamel disk",
        "Central decorative lamp",
        "Real wheel axle",
    ]
    .iter()
    .any(|p| name.starts_with(*p))
    {
        Part::Fixed
    } else {
        Part::Rotor
    }
}
pub(super) fn uv(part: Part, p: Vec3, scale: Vec3, light: bool) -> Option<[f32; 2]> {
    let tag = match (part, light) {
        (Part::Fixed, _) => return None,
        (Part::Rotor, false) => ROTOR,
        (Part::Rotor, true) => ROTOR_LAMP,
        (Part::Cabin(_), false) => CABIN,
        (Part::Cabin(_), true) => CABIN_LAMP,
    };
    let delta = match part {
        Part::Rotor => (p.truncate() - CENTER) * scale.truncate(),
        Part::Cabin(i) => {
            let a = f32::from(i) * std::f32::consts::TAU / 16.;
            Vec2::new(a.cos(), a.sin()) * RADIUS * scale.truncate()
        }
        Part::Fixed => unreachable!(),
    };
    pack(tag, delta)
}

fn pack(tag: f32, delta: Vec2) -> Option<[f32; 2]> {
    // 12-bit fixed point per component in one exactly representable
    // 24-bit float. Coordinates are mesh units, independent of the camera
    // or terrain chunk translation. A 1/16 px error is below native sampling.
    let code = ((delta + Vec2::splat(BIAS)) * STEP).round();
    if code.min_element() < 0. || code.max_element() > 4095. {
        return None;
    }
    let packed = (code.x as u32) | ((code.y as u32) << 12);
    Some([tag, packed as f32])
}

/// The source-authenticated miniature fair wheel on the Grandstand uses
/// the same renderer motion domain as the authored main ride. Existing
/// actual source positions are used directly; no additional object claims.
pub(in crate::mesh) fn mark_range(
    mesh: &mut crate::mesh::SurfaceMeshData,
    start: usize,
    center: Vec3,
    cabin: Option<Vec3>,
) {
    for (p, uv) in mesh.positions[start..].iter().zip(&mut mesh.uvs[start..]) {
        let lit =
            (crate::city_lights::UV_BASE..=crate::city_lights::UV_BASE + 0.25).contains(&uv[1]);
        let delta = (cabin.unwrap_or_else(|| Vec3::from_array(*p)) - center).truncate();
        let tag = match (cabin.is_some(), lit) {
            (true, true) => CABIN_LAMP,
            (true, false) => CABIN,
            (false, true) => ROTOR_LAMP,
            (false, false) => ROTOR,
        };
        if let Some(encoded) = pack(tag, delta) {
            *uv = encoded;
        }
    }
}
#[cfg(test)]
pub(in crate::mesh) fn decode(uv: [f32; 2]) -> Vec2 {
    let i = uv[1] as u32;
    Vec2::new((i & 4095) as f32, (i >> 12) as f32) / STEP - Vec2::splat(BIAS)
}
#[cfg(test)]
pub(super) fn offset_at(uv: [f32; 2], seconds: f32, still: bool) -> Vec2 {
    let p = decode(uv);
    let theta = if still {
        0.
    } else {
        seconds * std::f32::consts::TAU / 60.
    };
    let (s, c) = theta.sin_cos();
    Vec2::new(c * p.x - s * p.y, s * p.x + c * p.y) - p
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plate_tags_and_level_cabin_trajectory_are_camera_independent() {
        assert_eq!(
            role("Gondola 15 Tiny gondola lamp lens.001"),
            Part::Cabin(15)
        );
        assert_eq!(role("Mechanical base shoes.003"), Part::Fixed);
        assert_eq!(role("Lattice radial steel spokes.013"), Part::Rotor);
        let sc = Vec3::splat(8.);
        let a = uv(Part::Cabin(0), Vec3::ZERO, sc, false).unwrap();
        let b = uv(Part::Cabin(0), Vec3::new(6., 2., -5.), sc, false).unwrap();
        assert_eq!(
            a, b,
            "all vertices of each rigid cabin share its actual suspension axle"
        );
        let offset = offset_at(a, 15., false);
        assert!((offset - Vec2::new(-24.8, 24.8)).length() < 0.08);
        assert!(offset_at(a, 60., false).length() < 0.001);
        assert_eq!(offset_at(a, 15., true), Vec2::ZERO);
        // The paired support remains static; only rotor vertices carry
        // distinct angular displacement, rotated together around the center.
        assert!(uv(Part::Fixed, Vec3::ZERO, sc, false).is_none());
        let r = uv(Part::Rotor, Vec3::new(7.1, 8.45, -5.), sc, false).unwrap();
        assert!((offset_at(r, 15., false) - offset).length() < 0.001);
        let r2 = uv(Part::Rotor, Vec3::new(4., 11.55, -5.), sc, false).unwrap();
        assert!((offset_at(r2, 15., false) - Vec2::new(-24.8, -24.8)).length() < 0.08);
        assert_eq!(
            uv(Part::Cabin(0), Vec3::ZERO, sc, true).unwrap()[0],
            CABIN_LAMP
        );
    }
}
