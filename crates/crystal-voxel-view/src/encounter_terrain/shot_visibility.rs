//! Per-shot camera data shared by the blocker tree and backdrop scoring.
use bevy::prelude::{Quat, Transform, Vec2, Vec3};

use super::{BattleSceneLayout, Bounds, CAMERA_FOV};

impl Bounds {
    fn corner(self, index: usize) -> Vec3 {
        Vec3::new(
            if index & 1 == 0 { self.min.x } else { self.max.x },
            if index & 2 == 0 { self.min.y } else { self.max.y },
            if index & 4 == 0 { self.min.z } else { self.max.z },
        )
    }
}

pub(super) struct ShotFrustum {
    eye: Vec3,
    view: Quat,
    horizontal: f32,
    vertical: f32,
    far: f32,
}

impl ShotFrustum {
    pub(super) fn new(camera: Transform, viewport: Vec2, far: f32) -> Self {
        let vertical = (CAMERA_FOV * 0.5).tan();
        Self {
            eye: camera.translation,
            view: camera.rotation.inverse(),
            horizontal: vertical * viewport.x / viewport.y,
            vertical,
            far,
        }
    }

    /// A bounding box is outside only if a single plane excludes all eight
    /// corners. Once every plane has a witness, later corners cannot reject it.
    pub(super) fn visible(&self, bounds: Bounds) -> bool {
        let mut outside = 0b11_1111_u8;
        for index in 0..8 {
            let p = self.view * (bounds.corner(index) - self.eye);
            let depth = -p.z;
            let width = depth * self.horizontal;
            let height = depth * self.vertical;
            outside &= u8::from(depth < 0.1)
                | (u8::from(depth > self.far) << 1)
                | (u8::from(width + p.x < 0.0) << 2)
                | (u8::from(width - p.x < 0.0) << 3)
                | (u8::from(height + p.y < 0.0) << 4)
                | (u8::from(height - p.y < 0.0) << 5);
            if outside == 0 {
                return true;
            }
        }
        false
    }
}

/// Samples the upper portion of the visible frame behind both participants.
pub(super) struct BackdropGrid {
    eye: Vec3,
    forward: Vec3,
    minimum_depth: f32,
    columns: [f32; 8],
    rows: [f32; 4],
}

impl BackdropGrid {
    pub(super) fn new(layout: &BattleSceneLayout, pair_depth: f32) -> Self {
        let band = layout.visible_y_range();
        let top = band.x;
        let bottom = top + (band.y - top) * 0.60;
        Self {
            eye: layout.camera.translation,
            forward: *layout.camera.forward(),
            minimum_depth: pair_depth + 0.5,
            columns: std::array::from_fn(|i| 0.05 + (i as f32 + 0.5) * 0.90 / 8.0),
            rows: std::array::from_fn(|i| top + (i as f32 + 0.5) * (bottom - top) / 4.0),
        }
    }

    pub(super) fn behind_pair(&self, bounds: Bounds) -> bool {
        let center = (bounds.min + bounds.max) * 0.5;
        (center - self.eye).dot(self.forward) > self.minimum_depth
    }

    pub(super) fn cells(&self, bounds: Bounds, project: &impl Fn(Vec3) -> Vec2) -> u32 {
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for index in 0..8 {
            let point = bounds.corner(index);
            if (point - self.eye).dot(self.forward) <= 0.01 {
                return 0;
            }
            let uv = project(point);
            if !uv.is_finite() {
                return 0;
            }
            lo = lo.min(uv);
            hi = hi.max(uv);
        }
        // The projected rectangle covers the same columns in each matching
        // row. Preserve the inclusive sample boundaries and row-major bits.
        let mut columns = 0_u32;
        for (i, &x) in self.columns.iter().enumerate() {
            if x >= lo.x && x <= hi.x {
                columns |= 1 << i;
            }
        }
        if columns == 0 {
            return 0;
        }
        let mut cells = 0;
        for (i, &y) in self.rows.iter().enumerate() {
            if y >= lo.y && y <= hi.y {
                cells |= columns << (i * 8);
            }
        }
        cells
    }
}
