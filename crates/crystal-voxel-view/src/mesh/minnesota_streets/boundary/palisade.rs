//! The two rock plots on the south face of the preserve's east ridge.

use bevy::math::Vec3;

use super::Model;
use crate::mesh::{append_polygon, append_quad};

impl Model<'_> {
    pub(super) fn palisade(&mut self) {
        // Overlapping shelves step down to the lake. Keep the back wall
        // broad enough to see the diagonal joints through the foreground.
        self.granite_shelf(106., [-0.11, -0.56], [1.82, 4.72, 1.30], 0.61);
        self.granite_shelf(106., [0.83, -0.51], [1.10, 5.34, 1.01], -0.84);
        self.granite_shelf(106., [-0.53, 0.53], [1.42, 2.98, 1.14], -0.34);
        self.granite_shelf(106., [0.76, 0.75], [1.16, 1.52, 1.18], 0.94);
    }

    pub(super) fn crag(&mut self) {
        self.granite_shelf(110., [-0.12, -0.23], [1.85, 3.46, 1.60], -0.53);
        self.granite_shelf(110., [1.02, 0.17], [0.91, 1.96, 1.37], 0.73);
        self.granite_shelf(110., [0.09, 1.06], [1.64, 0.82, 0.90], 0.21);
    }

    // The high, polished shoulder dips toward the water. Cut the exposed
    // face along a joint and pull the broken lip back into the upper rock.
    fn granite_shelf(
        &mut self,
        source_x: f32,
        [x, z]: [f32; 2],
        [width, height, depth]: [f32; 3],
        shear: f32,
    ) {
        let rim = |lift: f32, size: f32, tilt: f32| {
            [
                [-0.94, -0.43],
                [-0.43, -0.91],
                [0.57, -0.98],
                [0.96, -0.37],
                [0.99, 0.57],
                [0.41, 0.84],
                [-0.59, 0.99],
                [-1., 0.62],
            ]
            .map(|[u, v]| {
                let dx = size * u + shear * 0.23 * lift;
                let dz = size * v - 0.29 * lift;
                let dy = lift + tilt * (shear * u - 0.73 * v);
                Vec3::new(x + width * dx, height * dy, z + depth * dz)
            })
        };
        // Register the native granite, quartz and lichen material in the
        // owning plot's source cells so it stays fixed across map seams.
        let vertex = |p: Vec3| {
            let at = (Vec3::new(source_x, 0., 74.) + p) * self.scale;
            let uv = [-10_000. - at.x, -80_000. - at.z];
            ((self.origin + p * self.scale).to_array(), uv)
        };
        let mut low = rim(0., 1., 0.);
        for (lift, size, tilt, light) in [
            (0.14, 0.99, 0.046, 0.28),
            (0.49, 0.86, -0.118, 0.50),
            (0.51, 0.91, -0.118, 0.19),
            (0.79, 0.80, 0.051, 0.46),
            (0.94, 0.66, 0.082, 0.53),
            (1., 0.48, 0.060, 0.61),
        ] {
            let high = rim(lift, size, tilt);
            for i in 0..low.len() {
                let j = (i + 1) % low.len();
                let face = [low[i], high[i], high[j], low[j]];
                let normal = (high[j] - low[i]).cross(low[j] - high[i]).normalize();
                let snow = if self.snow {
                    (normal.y * 1.6 - 0.45).clamp(0., 1.)
                } else {
                    0.
                };
                let corners = face.map(vertex);
                append_quad(
                    self.mesh,
                    corners.map(|v| v.0),
                    normal.to_array(),
                    corners.map(|v| v.1),
                    [light, snow, 0.75, 1.],
                );
            }
            low = high;
        }
        low.reverse();
        let normal = (low[1] - low[0]).cross(low[2] - low[0]).normalize();
        if self.snow {
            let cap = low.map(|p| ((self.origin + p * self.scale).to_array(), [0.; 2]));
            append_polygon(self.mesh, &cap, normal.to_array(), [0.86, 0.93, 0.98, 1.]);
        } else {
            append_polygon(self.mesh, &low.map(vertex), normal.to_array(), [0.61, 0., 0.75, 1.]);
        }
    }
}
