//! A spatial partition of the completed window. A rejected stand skips
//! individual camera and shadow projections without changing residency.

use std::ops::Range;

use bevy::prelude::{Vec3, Vec4};

use super::CameraKey;

pub(super) const CAPACITY: usize = 32;

struct Stand {
    members: Range<usize>,
    low: Vec3,
    high: Vec3,
}

pub(super) struct Stands {
    indices: Vec<usize>,
    groups: Vec<Stand>,
}

impl Stands {
    pub(super) fn new(bounds: &[(Vec3, Vec3)]) -> Self {
        let mut indices: Vec<_> = (0..bounds.len()).collect();
        let mut groups = Vec::new();
        partition(&mut groups, &mut indices, 0, bounds);
        Self { indices, groups }
    }

    pub(super) fn visit(
        &self,
        bounds: &[(Vec3, Vec3)],
        key: CameraKey,
        mut update: impl FnMut(usize, bool),
    ) {
        for stand in &self.groups {
            let candidate = stand.may_draw(key);
            for &index in &self.indices[stand.members.clone()] {
                update(index, candidate && key.draws(bounds[index]));
            }
        }
    }
}

// Split the longest ground axis at its median. This keeps sparse forest
// margins local even when source order crosses a long river or a map seam.
fn partition(
    groups: &mut Vec<Stand>,
    indices: &mut [usize],
    start: usize,
    bounds: &[(Vec3, Vec3)],
) {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for &i in indices.iter() {
        let (a, b) = bounds[i];
        if !a.is_finite() || !b.is_finite() || a.cmpgt(b).any() {
            // Unknown bounds keep this entire subtree on the exact path.
            low = Vec3::splat(f32::NEG_INFINITY);
            high = Vec3::splat(f32::INFINITY);
            break;
        }
        low = low.min(a);
        high = high.max(b);
    }
    if indices.len() <= CAPACITY || !low.is_finite() {
        groups.push(Stand {
            members: start..start + indices.len(),
            low,
            high,
        });
        return;
    }
    let span = high - low;
    let axis = if span.x > span.z { 0 } else { 2 };
    let middle = indices.len() / 2;
    let center = |i: usize| bounds[i].0[axis] + bounds[i].1[axis];
    indices.select_nth_unstable_by(middle, |&a, &b| center(a).total_cmp(&center(b)));
    let (left, right) = indices.split_at_mut(middle);
    partition(groups, left, start, bounds);
    partition(groups, right, start + middle, bounds);
}

impl Stand {
    fn may_draw(&self, key: CameraKey) -> bool {
        let low = self.low + key.offset;
        let high = self.high + key.offset;
        if !low.is_finite() || !high.is_finite() {
            return true;
        }
        // Both projection into clip coordinates and the sweep to the ground
        // plane are affine. A separating plane for these extreme points
        // excludes every enclosed tree and its full projected shadow.
        let corners = super::corners(low, high);
        let mut points = [Vec4::ZERO; 16];
        let mut scale = low.abs().max(high.abs());
        for (point, corner) in points.iter_mut().zip(corners) {
            *point = key.matrix * corner.extend(1.);
        }
        let count = if let Some(sun) = key.sun {
            if !sun.is_finite() || sun.y <= 0.001 || !key.ground.is_finite() {
                return true;
            }
            for (point, corner) in points[8..].iter_mut().zip(corners) {
                let cast = corner - sun * ((corner.y - key.ground) / sun.y);
                *point = key.matrix * cast.extend(1.);
            }
            scale += sun.abs() * ((scale.y + key.ground.abs()) / sun.y);
            16
        } else {
            8
        };
        // Allow for roundoff before cancellation at large map coordinates.
        let m = key.matrix;
        let magnitude = m.x_axis.abs() * scale.x
            + m.y_axis.abs() * scale.y
            + m.z_axis.abs() * scale.z
            + m.w_axis.abs();
        let points = &points[..count];
        if !magnitude.is_finite() || points.iter().any(|p| !p.is_finite()) {
            return true;
        }
        let slack = magnitude.max_element().max(1.) * 0.0001;
        !super::outside_clip(points, super::VIEW_MARGIN, slack)
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::proj;
    use bevy::prelude::{Mat4, Vec3};

    use super::{CameraKey, Stands};
    use crate::grove_stream;

    // Original two-stage projection, independent of clip coordinate reuse
    // and stand rejection. A shadow-only tree must still reach this camera.
    fn individual(key: CameraKey, (low, high): (Vec3, Vec3)) -> bool {
        let source = grove_stream::corners(low + key.offset, high + key.offset);
        if grove_stream::visible_points(source, key.matrix) {
            return true;
        }
        let Some(sun) = key.sun else {
            return false;
        };
        if sun.y <= 0.001 {
            return true;
        }
        let swept = std::array::from_fn::<_, 16, _>(|i| {
            let p = source[i % 8];
            if i < 8 {
                p
            } else {
                p - sun * ((p.y - key.ground) / sun.y)
            }
        });
        grove_stream::visible_points(swept, key.matrix)
    }

    #[test]
    fn moving_stands_match_exact_camera_and_shadow_selection() {
        let bounds: Vec<_> = (0..60 * 64)
            .map(|i| {
                let x = (i % 60) as f32 * 8. - 240.;
                let z = (i / 60) as f32 * 8. - 256.;
                let low = Vec3::new(x, (i % 4) as f32 - 4., z);
                let high = low + Vec3::new(9., 8. + (i % 27) as f32, 7.);
                (low, high)
            })
            .collect();
        let stands = Stands::new(&bounds);
        let mut shadows = 0;
        for step in 0..12 {
            let projection = if step % 2 == 0 {
                proj::orthographic(-48., 48., -32., 32., 0.1, 400.)
            } else {
                proj::perspective(1., 1.5, 0.1, 400.)
            };
            let view = Mat4::from_translation(Vec3::new(0., -8., -60.))
                * Mat4::from_rotation_x(-0.42)
                * Mat4::from_rotation_y(step as f32 * 0.51);
            let key = CameraKey {
                matrix: projection * view,
                offset: Vec3::new(3. * step as f32, 0., -4.),
                sun: match step % 3 {
                    0 => None,
                    1 => Some(Vec3::new(0.9, 0.5, 0.4)),
                    _ => Some(Vec3::new(-0.7, 0.8, 0.3)),
                },
                ground: -7. - step as f32,
            };
            let mut selected = vec![None; bounds.len()];
            stands.visit(&bounds, key, |i, draw| {
                assert_eq!(selected[i].replace(draw), None, "duplicate tree {i}");
            });
            for (i, &(low, high)) in bounds.iter().enumerate() {
                let expected = individual(key, (low, high));
                assert_eq!(selected[i], Some(expected), "view {step}, tree {i}");
                if expected
                    && !grove_stream::visible(low + key.offset, high + key.offset, key.matrix)
                {
                    shadows += 1;
                }
            }
            if step == 0 {
                let candidates: usize = stands
                    .groups
                    .iter()
                    .filter(|stand| stand.may_draw(key))
                    .map(|stand| stand.members.len())
                    .sum();
                assert!(
                    candidates < bounds.len() / 2,
                    "distant stands should skip exact projection"
                );
            }
        }
        assert!(shadows > 0, "the fixture must exercise off-camera casters");
    }

    #[test]
    fn unknown_and_grazing_bounds_stay_conservative() {
        let mut bounds = vec![(Vec3::splat(300.), Vec3::splat(325.)); 128];
        bounds[0] = (Vec3::splat(-1.), Vec3::splat(1.));
        let key = CameraKey {
            matrix: proj::perspective(1., 1., 0.1, 100.),
            offset: Vec3::ZERO,
            sun: Some(Vec3::X),
            ground: 0.,
        };
        Stands::new(&bounds).visit(&bounds, key, |_, draw| assert!(draw));
        bounds[50].0 = Vec3::NAN;
        let key = CameraKey { sun: None, ..key };
        Stands::new(&bounds).visit(&bounds, key, |i, draw| {
            assert_eq!(draw, individual(key, bounds[i]));
        });
    }
}
