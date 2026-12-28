//! Original Blender-authored blooming rose/boxwood planting. The full
//! native park $06 source guard and connected curbs remain in route_art.
//! Mesh is opaque native geometry, no sprite cards, texture dependency or
//! new traversable terrain.
use crate::{
    mesh::SurfaceMeshData,
    model_storage::{self, include_model},
};
use bevy::prelude::{IVec2, Quat, Vec3};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Model {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl Model {
    fn checked(src: model_storage::Source<'_>) -> Option<Self> {
        let m: Self = model_storage::parse(src).ok()?;
        let count = m.positions.len();
        let valid = count > 800
            && count < 3800
            && m.normals.len() == count
            && m.colors.len() == count
            && m.indices.len().is_multiple_of(3)
            && m.indices.len() <= 3700 * 3
            && m.indices.iter().all(|&i| (i as usize) < count)
            && m.positions.iter().all(|p| {
                p.iter().all(|v| v.is_finite())
                    && (-0.5..0.5).contains(&p[0])
                    && (0.0..0.28).contains(&p[1])
                    && (-0.5..0.5).contains(&p[2])
            })
            && m.normals
                .iter()
                .all(|&n| Vec3::from_array(n).is_normalized())
            && m.colors.iter().flatten().all(|v| (0.0..=1.0).contains(v));
        valid.then_some(m)
    }
}
fn model(winter: bool) -> Option<&'static Model> {
    static SUMMER: OnceLock<Option<Model>> = OnceLock::new();
    static WINTER: OnceLock<Option<Model>> = OnceLock::new();
    if winter {
        WINTER
            .get_or_init(|| {
                Model::checked(include_model!(
                    "models/park_scenery/rose_parterre_winter.mesh.json"
                ))
            })
            .as_ref()
    } else {
        SUMMER
            .get_or_init(|| {
                Model::checked(include_model!(
                    "models/park_scenery/rose_parterre.mesh.json"
                ))
            })
            .as_ref()
    }
}
/// Fit into the actual inset planting bounds and keep seasonal height near
/// the old shrubs. Stable map-local quarter turns break cloned patterns
/// without spilling outside the original blocked bed.
pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    unit: f32,
    point: IVec2,
    winter: bool,
) -> bool {
    let Some(m) = model(winter) else {
        return false;
    };
    if unit <= 0. || b[1] <= b[0] || b[3] <= b[2] {
        return false;
    }
    let root = Vec3::new((b[0] + b[1]) * 0.5, unit * 0.18, (b[2] + b[3]) * 0.5);
    let scale = Vec3::new(b[1] - b[0], unit * 3.40, b[3] - b[2]);
    let turn = (point.x.div_euclid(4).wrapping_mul(71) ^ point.y.div_euclid(4).wrapping_mul(39))
        .rem_euclid(4);
    let rotation = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_2);
    let start = mesh.positions.len() as u32;
    for i in 0..m.positions.len() {
        let local = Vec3::from_array(m.positions[i]) - Vec3::Y * 0.014;
        mesh.positions
            .push((root + (rotation * local) * scale).to_array());
        mesh.normals.push(
            ((rotation * Vec3::from_array(m.normals[i])) / scale)
                .normalize()
                .to_array(),
        );
        let mut color=m.colors[i];
        if winter && m.positions[i][1]>0.055 && m.normals[i][1]>0.20 {
            let mix=(m.normals[i][1]*0.65+0.18).clamp(0.,0.83);
            for k in 0..3 {color[k]=color[k]*(1.-mix)+[0.87,0.93,0.96][k]*mix;}
        }
        mesh.colors.push(color);
        mesh.uvs.push([0.; 2]);
    }
    mesh.indices.extend(m.indices.iter().map(|&i| start + i));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_seasons_hold_native_shrubs_shape_budget_and_real_rose_pigment() {
        for winter in [false, true] {
            let m = model(winter).expect("actual Blender-exported rose bed must load");
            let red = m
                .colors
                .iter()
                .filter(|p| p[0] > 0.5 && p[1] < 0.3 && p[2] > 0.02)
                .count();
            if winter {
                assert_eq!(red, 0);
            } else {
                assert!(red > 100);
            }
            assert!(m.indices.len() / 3 > 1600 && m.indices.len() / 3 < 3700);
            for p in [
                IVec2::ZERO,
                IVec2::new(32, 40),
                IVec2::new(36, 32),
                IVec2::new(48, 12),
            ] {
                let mut mesh = SurfaceMeshData::default();
                assert!(append(&mut mesh, [1.2, 31., 2., 30.], 8., p, winter));
                assert_eq!(mesh.positions.len(), m.positions.len());
                assert!(mesh.positions.iter().all(|p| p[0] >= 1.2
                    && p[0] <= 31.
                    && p[2] >= 2.
                    && p[2] <= 30.
                    && p[1] >= 1.44
                    && p[1] <= 8.7));
                assert!(
                    mesh.normals
                        .iter()
                        .all(|&n| Vec3::from_array(n).is_normalized())
                );
            }
        }
    }
}
