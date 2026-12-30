//! Move an existing disturbance with the local river, independently of its
//! wave speed. The current never wakes the field or supplies new energy.
use std::f32::consts::TAU;
use std::sync::LazyLock;

use bevy::prelude::{Image, Vec2};
use bevy::render::render_resource::TextureFormat;

use super::{Field, SAMPLES, Window};

// Convert between the actor's cells/s and the curl's cells per source step.
// Only the source clock advances either the curl or the retained heights.
pub(super) const DRIFT_INTERVAL: f32 = 0.038;
const RIVER_STEP: f32 = 1.35 * SAMPLES as f32 * DRIFT_INTERVAL;
const BEARINGS: LazyLock<[Vec2; 127]> =
    LazyLock::new(|| std::array::from_fn(|i| Vec2::from_angle(i as f32 * (TAU / 127.))));

/// One backwards trace into the neighboring wet samples, in row order.
/// Only flowing samples need this second stencil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Transport {
    index: u16,
    upstream: [u16; 2],
    delta: [i8; 2],
    next_velocity: f32,
}

impl Field {
    pub(super) fn register_current(&mut self, window: Window, shore: &Image, mask: Option<&Image>) {
        self.current.clear();
        let Some(mask) = mask else { return };
        if !crate::minnesota::outdoors(&self.basis.map_id)
            || mask.texture_descriptor.format != TextureFormat::Rgba8Unorm
            || Some(mask.width()) != shore.width().checked_mul(2)
            || Some(mask.height()) != shore.height().checked_mul(2)
        {
            return;
        }
        let Some(data) = mask.data.as_deref() else { return };
        let mask = data.as_chunks::<4>().0;
        let stride = shore.width() as usize;
        let rows = shore.height() as usize;
        let shore = shore.data.as_deref().expect("validated shore").as_chunks::<4>().0;
        if mask.len() != shore.len() * 4 {
            return;
        }
        let base = window.offset * SAMPLES as u32;
        for sample in &self.stencil {
            let i = usize::from(sample.index);
            let x = base.x as usize + i % self.width;
            let y = base.y as usize + i / self.width;
            // The mask is twice the shore resolution. Low bearings mark
            // submerged crossings and water that borrows another tile's UV.
            let [bearing, fall, _, alpha] = mask[(2 * y + 1) * (2 * stride) + 2 * x + 1];
            if fall != 0 || (matches!(bearing, 0 | 255) && alpha == 255) {
                continue;
            }
            let heading = match bearing {
                1..=127 => BEARINGS[usize::from(bearing - 1)],
                128..=254 => BEARINGS[usize::from(bearing - 128)],
                _ => Vec2::ZERO,
            };
            // Only Minnesota's outdoor whitewater has this inverse-alpha
            // plume. Its chutes descend toward +Y, then fan into the pool.
            let plunge = f32::from(255 - alpha) / 255.;
            let mut delta = (heading * RIVER_STEP).lerp(Vec2::Y * 0.64, plunge * plunge);
            let at = y * stride + x;
            if shore[at][0] < 164 {
                // Match the shader's bank tangent and sheltered lee. The
                // contact distance includes little rocks and pier posts.
                let distance = |x: usize, y: usize| f32::from(shore[y * stride + x][0]);
                let wall = ((164. - distance(x, y)) / 35.).clamp(0., 1.);
                let wall = wall * wall * (3. - 2. * wall);
                let normal = Vec2::new(
                    distance((x + 1).min(stride - 1), y) - distance(x.saturating_sub(1), y),
                    distance(x, (y + 1).min(rows - 1)) - distance(x, y.saturating_sub(1)),
                )
                .normalize_or_zero();
                let across = normal.dot(delta);
                let lee = wall * ((across / RIVER_STEP - 0.35) / 0.6).clamp(0., 1.);
                delta = (delta - normal * (across * wall)) * (1. - 0.8 * lee);
            }
            let [left, right, north, south] = sample.neighbors;
            let upstream = [
                if delta.x > 0. { left } else { right },
                if delta.y > 0. { north } else { south },
            ];
            let mut delta = delta.to_array().map(|v| (127. * v).round() as i8);
            for axis in 0..2 {
                if upstream[axis] == sample.index {
                    delta[axis] = 0;
                }
            }
            if delta != [0, 0] {
                self.current.push(Transport {
                    index: sample.index,
                    upstream,
                    delta,
                    next_velocity: 0.,
                });
            }
        }
    }

    /// Resolve at most the hull, blade and four live curls per step.
    pub(super) fn drift_at(&self, point: Vec2) -> Vec2 {
        if self.current.is_empty() {
            return Vec2::ZERO;
        }
        let Some(i) = self.wet_index(point) else { return Vec2::ZERO };
        let Ok(k) = self.current.binary_search_by_key(&i, |t| usize::from(t.index)) else {
            return Vec2::ZERO;
        };
        Vec2::from_array(self.current[k].delta.map(f32::from)) / (127. * SAMPLES as f32)
    }

    pub(super) fn advect(&mut self) {
        // Backtrace less than one sample using a convex combination. Both
        // vertical velocity and height move together. Reuse the wave scratch
        // for height and stage velocity until every upstream read is done.
        for t in &mut self.current {
            let i = usize::from(t.index);
            let [x, y] = t.upstream.map(usize::from);
            let [u, v] = t.delta.map(|d| f32::from(d).abs() / 127.);
            let pull = |a: &[f32]| a[i] + u * (a[x] - a[i]) + v * (a[y] - a[i]);
            self.scratch[i] = pull(&self.heights);
            t.next_velocity = pull(&self.velocity);
        }
        for t in &self.current {
            let i = usize::from(t.index);
            self.heights[i] = self.scratch[i];
            self.velocity[i] = t.next_velocity;
        }
    }
}
