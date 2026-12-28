//! Split glacial fieldstone for complete, dry Minnesota boundary plots.
//! The live drawing supplies the pigment and its original two-cell footing.

use bevy::prelude::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{SurfaceMeshData, append_quad_colors};
use crate::minnesota;
use crate::scenery_finish::SOURCE_STONE_UV;

fn variation(seed: u32, index: u32) -> f32 {
    let value = seed ^ index.wrapping_mul(0x7feb_352d);
    let mixed = (value ^ (value >> 16)).wrapping_mul(0x846c_a68b);
    (mixed >> 16) as f32 / 65535.
}

pub(super) fn append(
    surface: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    source: &[&VisualTile],
    [west, east, north, south]: [f32; 4],
    base: f32,
    paint: [[f32; 4]; 3],
) -> bool {
    let [first, ..] = source else { return false };
    let map = frame.source_map_at(first.column, first.row);
    if !minnesota::outdoors(map)
        || source.len() != 4
        || source
            .iter()
            .any(|tile| frame.source_map_at(tile.column, tile.row) != map)
    {
        return false;
    }
    let at = frame.source_grid_origin_at(first.column, first.row)
        + IVec2::new(first.column as i32, first.row as i32);
    let seed = (at.x as u32).wrapping_mul(0x9e37_79b9) ^ (at.y as u32).wrapping_mul(0x85eb_ca6b);
    let unit = |i| variation(seed, i);
    let center = Vec3::new((west + east) * 0.5, base, (north + south) * 0.5);
    let half = Vec3::new(east - west, south - north, south - north) * 0.5;
    let garden = !minnesota::route(map);
    // Native Route2 and Rochester mineral plots receive transient snowfall
    // even though their legacy authored climate is Clear. The exact same
    // source stone and seeded fractured geometry must retain its winter cap
    // until live thaw, just like the surrounding terrain.
    let snow = minnesota::frame_snow_cover(frame, map, (at.as_vec2() + Vec2::ONE).to_array());

    // In the planted beds the back course rises behind lower foreground
    // slabs. Leave room for the spires in the seam of the four quadrants.
    let height = if garden {
        let course = if first.source.subtile_row == 0 {
            0.87
        } else {
            0.59
        };
        course + 0.57 * unit(1)
    } else {
        1.12 + 0.81 * unit(1)
    };
    let side = if unit(2) < 0.5 { -1. } else { 1. };
    let front = if unit(3) < 0.5 { -1. } else { 1. };
    let companion = unit(4) < 0.63;
    let offset = if companion { 0.19 } else { 0.07 };
    let radius = Vec3::new(0.98 - offset, height, 0.59 + 0.23 * unit(6));
    let tint = match (unit(7) * 4.) as u32 {
        0 => Vec3::new(1.18, 0.89, 0.76),
        1 => Vec3::new(0.79, 0.92, 1.03),
        2 => Vec3::new(1.05, 0.99, 0.81),
        _ => Vec3::new(0.92, 0.91, 0.91),
    };
    let mineral = |ink: [f32; 4]| {
        let color = Vec3::new(ink[0], ink[1], ink[2]);
        let light = color.dot(Vec3::new(0.2126, 0.7152, 0.0722));
        color.lerp(Vec3::splat(light), 0.58) * tint * (0.78 + unit(8) * 0.25)
    };
    let stone = Stone {
        low: mineral(paint[1]),
        high: mineral(paint[2]),
        snow,
    };
    stone.append(
        surface,
        center - half * Vec3::new(side * offset, 0., front * 0.15),
        half * radius,
        seed,
    );
    if companion {
        // A lower, differently fractured piece seats into the shoulder.
        stone.append(
            surface,
            center + half * Vec3::new(side * 0.58, 0., front * 0.52),
            half * Vec3::new(0.39, 0.27 + 0.3 * unit(9), 0.34 + 0.12 * unit(10)),
            seed ^ 0x67f4_20cd,
        );
    }
    true
}

struct Stone {
    low: Vec3,
    high: Vec3,
    snow: f32,
}

impl Stone {
    fn append(&self, surface: &mut SurfaceMeshData, center: Vec3, scale: Vec3, seed: u32) {
        let unit = |i| variation(seed, i);
        // Four broken corners of unequal length. Fit the turned outline
        // once so an oblique slab can never reach into an adjoining path.
        let cut = |i| 0.18 + 0.53 * unit(i);
        let turn = Vec2::from_angle((unit(11) - 0.5) * 1.39);
        let points = [
            [1., -cut(12)],
            [cut(13), -1.],
            [-cut(14), -1.],
            [-1., -cut(15)],
            [-1., cut(16)],
            [-cut(17), 1.],
            [cut(18), 1.],
            [1., cut(19)],
        ]
        .map(|p| turn.rotate(Vec2::from_array(p)));
        let bounds = points.iter().fold(Vec2::ZERO, |span, p| span.max(p.abs()));
        let tilt = Vec2::new(unit(20) - 0.5, unit(21) - 0.5) * 0.32;
        let crown = 0.4 + unit(22) * 0.37;
        let ring = |reach: f32, height: f32| {
            points.map(|p| {
                let v = p / bounds * reach;
                let y = height * (1. + v.dot(tilt));
                center + scale * Vec3::new(v.x, y, v.y)
            })
        };
        let rings = [
            ring(0.89, 0.),
            ring(1., 0.21 + 0.17 * unit(23)),
            ring(0.78 + 0.18 * unit(24), 0.67 + 0.16 * unit(25)),
            ring(crown, 1.),
        ];
        let pigment = |amount: f32, snow: f32| {
            self.low
                .lerp(self.high, amount)
                .lerp(Vec3::new(0.78, 0.89, 0.97), self.snow * snow)
        };
        let colors = [
            pigment(0.04, 0.) * 0.58,
            pigment(0.18, 0.),
            pigment(0.31, 0.12),
            pigment(0.57, 0.94),
        ];
        let mut face = |p: [Vec3; 4], colors: [Vec3; 4]| {
            let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize();
            append_quad_colors(
                surface,
                p.map(|point| point.to_array()),
                normal.to_array(),
                [SOURCE_STONE_UV; 4],
                colors.map(|c| c.extend(1.).to_array()),
            );
        };
        for k in 0..3 {
            let (low, high) = (rings[k], rings[k + 1]);
            let (a, b) = (colors[k], colors[k + 1]);
            for i in 0..8 {
                let j = (i + 1) % 8;
                face([low[i], low[j], high[j], high[i]], [a, a, b, b]);
            }
        }
        // The sloping table and flat contact share all eight rim edges.
        for i in (0..8).step_by(2) {
            let j = (i + 2) % 8;
            face(
                [center, rings[0][j], rings[0][i + 1], rings[0][i]],
                [colors[0]; 4],
            );
            face(
                [
                    center + Vec3::Y * scale.y,
                    rings[3][i],
                    rings[3][i + 1],
                    rings[3][j],
                ],
                [colors[3]; 4],
            );
        }
    }
}
