//! Marquees and lights anchored to the Fair's blocked shoulders and roofs.
//! These are scenery only. No additional source cells get claimed.

use bevy::prelude::Vec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::super::{GridGeometry, TerrainMeshData};
use super::{CHERRY, CREAM, GOLD, IRON, LAKE, MILK, Paint, STRIPES, SUN, Structure, TEAL};

const MAP: &str = "MnStateFairgrounds";
const FAIR: &str = "mn_state_fair_native";

pub(in super::super) fn hall(house: &mut Structure<'_>, width: usize, peak: f32) {
    let (label, paint) = match width {
        28 => ("GRANDSTAND", CHERRY),
        24 => ("DAIRY", LAKE),
        20 => ("BARN", CHERRY),
        _ => return,
    };
    let center = width as f32 * 0.5;
    let y = peak - 0.55;
    // Mount lettering on the front slope, leaving the windmill and the
    // Grandstand's flags visible behind the sign.
    house.marquee(label, Vec2::new(center, y), 0.38, 0.95, paint);
    for x in [center - 2., center + 2.] {
        house.brick(Vec2::new(x, y - 0.85), 1.15, [0.28, 1.82, 0.41], IRON);
    }
    for x in [2., width as f32 - 2.] {
        let p = Vec2::new(x, peak - 0.77);
        match label {
            "GRANDSTAND" => {
                // Paired fluted clearstory towers with three warm panes.
                house.brick(p + Vec2::Y * 1.02, 3.6, [2.8, 4.61, 3.25], CHERRY);
                for dy in [-0.44, 2.76] {
                    house.brick(p + Vec2::Y * dy, 3.6, [3.16, 0.26, 3.56], MILK);
                }
                for i in -1..=1 {
                    let pane = p + Vec2::new(i as f32 * 0.82, 1.27);
                    house.brick(pane, 1.94, [0.56, 1.97, 0.21], IRON);
                    for dy in [-0.55, 0., 0.55] {
                        house.bulb(pane + Vec2::Y * dy, 1.84, 0.4, SUN);
                    }
                }
                house.turned(p, 3.6, &[[3.24, 1.83], [4.26, 0.09]], TEAL);
                house.bulb(p + Vec2::Y * 4.37, 3.6, 0.45, SUN);
            }
            "BARN" => {
                // Red-banded grain silos beside the windmill.
                house.turned(p, 3.85, &[[-1.05, 1.40], [3.18, 1.4]], CREAM);
                for dy in [0.22, 1.78, 2.88] {
                    house.turned(p, 3.85, &[[dy, 1.43], [dy + 0.24, 1.43]], CHERRY);
                }
                house.turned(p, 3.85, &[[3.15, 1.56], [3.56, 1.25], [4.01, 0.05]], TEAL);
            }
            _ => {
                // Distinctive white dairy bottles with an enamel neck and cap.
                house.turned(
                    p,
                    3.8,
                    &[[-1.05, 1.17], [2.15, 1.17], [2.73, 0.68], [3.59, 0.67]],
                    MILK,
                );
                house.turned(p, 3.8, &[[0.54, 1.20], [1.91, 1.20]], LAKE);
                house.turned(p, 3.8, &[[3.49, 0.79], [3.88, 0.79], [3.91, 0.01]], CHERRY);
                house.brick(p + Vec2::Y * 1.22, 2.6, [0.81, 0.26, 0.16], MILK);
                house.brick(p + Vec2::Y * 1.22, 2.6, [0.26, 0.81, 0.16], MILK);
            }
        }
    }
}

// The avenue can be part of a neighboring map's connected frame. Require
// intact, owned source blocks on both sides before hanging an entire span.
pub(in super::super) fn crossing(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
) {
    if tile.source.tileset_id.as_ref() != FAIR {
        return;
    }
    let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
    let x = tile.column as i32;
    let z = tile.row as i32;
    let address = [(origin.x + x).div_euclid(2), (origin.y + z).div_euclid(2)];
    let block = |xx: i32, zz: i32, id: u16| {
        if xx < 0 || zz < 0 || xx + 4 > grid.width as i32 || zz + 4 > grid.height as i32 {
            return false;
        }
        let (xx, zz) = (xx as usize, zz as usize);
        (0..4).all(|dz| {
            (0..4).all(|dx| {
                let t = cells[(zz + dz) * grid.width + xx + dx];
                t.source.metatile_id == id
                    && usize::from(t.source.subtile_column) == dx
                    && usize::from(t.source.subtile_row) == dz
                    && frame.scenery_map_at(t.column, t.row) == MAP
                    && (t.source.tileset_id.as_ref() == FAIR
                        || (matches!(id, 5 | 0x49 | 0x1f | 0x19)
                            && t.source.tileset_id.as_ref() == "johto"))
            })
        })
    };
    if !block(x, z, 0x71) {
        return;
    }
    let (west, _, north, _) = grid.bounds(x as usize, z as usize);
    let unit = grid.tile_height;
    let mut span = |along_z: bool, gate: bool, center: [f32; 2], radius: f32| {
        let start = mesh.solid.positions.len();
        let mut structure = Structure {
            surface: &mut mesh.solid,
            grid,
            west: 0.,
            south: 0.,
        };
        structure.garland(radius, gate, if address[1] >= 60 { TEAL } else { CHERRY });
        // Rotate the entire rigid assembly around Y including face normals.
        let end = mesh.solid.positions.len();
        for i in start..end {
            let [mut a, h, mut b] = mesh.solid.positions[i];
            if along_z {
                (a, b) = (-b, a);
                let [nx, ny, nz] = mesh.solid.normals[i];
                mesh.solid.normals[i] = [-nz, ny, nx];
            }
            mesh.solid.positions[i] =
                [west + unit * center[0] + a, h, north + unit * center[1] + b];
        }
        mesh.solid.cutaway_ranges.push(start..end);
        mesh.depth_coverage_solid_ranges.push(start..end);
    };
    let pair = |xx, zz| block(xx, zz - 4, 0x85) && block(xx, zz + 4, 0x85);
    if pair(x, z) {
        span(true, false, [3., 2.], 4.);
    } else if address == [94, 64] && block(x, z - 4, 5) && block(x, z + 4, 5) {
        span(true, true, [0.85, 2.], 2.98);
    } else if block(x - 4, z, 0x85) && block(x + 4, z, 0x85) {
        span(false, false, [3., 2.], 4.);
    } else {
        // Follow the actual counter end caps, rear rails and southern pine
        // line. The two sides of these established streets aren't symmetric.
        match address {
            [56 | 64, 64]
                if block(x, z + 12, 5)
                    && block(x, z - 4, if address[0] == 56 { 0x82 } else { 0x81 })
                    && block(x, z - 8, if address[0] == 56 { 0x1f } else { 0x19 }) =>
            {
                span(
                    true,
                    false,
                    [if address[0] == 56 { 0.79 } else { 3.21 }, 4.],
                    9.,
                );
            }
            [78 | 86, 64]
                if block(x, z + 12, 5) && block(x, z - 12, 0x80) && block(x, z - 16, 0x49) =>
            {
                span(true, false, [0.79, 0.], 13.);
            }
            [20, 24] if block(x - 4, z - 4, 0x49) && block(x + 4, z - 4, 0x49) => {
                span(false, false, [2., -1.], 2.76);
            }
            [48, 62] if block(x - 4, z, 0x81) && block(x + 8, z, 0x80) => {
                span(false, false, [4., -1.], 4.76);
            }
            [20, 20] if block(x - 8, z, 0x86) && block(x + 8, z, 0x86) => {
                span(false, false, [2., 0.78], 7.08);
            }
            _ => {}
        }
    }
}

impl Structure<'_> {
    fn garland(&mut self, radius: f32, gate: bool, paint: Paint) {
        let height = if gate { 7.3 } else { 6.2 };
        for x in [-radius, radius] {
            let p = Vec2::new(x, 0.);
            self.brick(
                p + Vec2::Y * (height * 0.5),
                0.,
                [0.32, height, 0.32],
                paint,
            );
            for dy in [0.52, 1.63, height - 0.64, height] {
                self.brick(p + Vec2::Y * dy, 0., [0.57, 0.24, 0.57], GOLD);
            }
            self.bulb(p + Vec2::Y * (height + 0.39), 0., 0.62, SUN);
            if gate {
                self.brick(p + Vec2::Y * 2.45, 0., [0.91, 4.9, 0.91], CHERRY);
                for dy in [0.45, 3.8, 4.77] {
                    self.brick(p + Vec2::Y * dy, 0., [1.12, 0.26, 1.12], MILK);
                }
            } else {
                // A two-tone vertical swallowtail on the landward side.
                self.brick(p + Vec2::Y * 3.63, 0.21, [1.18, 2.97, 0.15], paint);
                for dx in [-0.4, 0.4] {
                    self.brick(p + Vec2::new(dx, 2.28), 0.21, [0.34, 1.14, 0.14], paint);
                }
                for s in [-1., 1.] {
                    self.brick(
                        p + Vec2::Y * 3.76,
                        0.21 + s * 0.081,
                        [0.77, 0.21, 0.05],
                        MILK,
                    );
                    self.brick(
                        p + Vec2::Y * 3.76,
                        0.21 + s * 0.081,
                        [0.21, 0.97, 0.05],
                        MILK,
                    );
                }
            }
        }
        let links = if radius > 10. {
            24
        } else if radius > 6. {
            16
        } else {
            10
        };
        let cable = |i: usize| {
            let t = i as f32 / links as f32;
            Vec2::new(
                radius * (2. * t - 1.),
                height - (if gate { 1.42 } else { 0.34 }) - 2.86 * t * (1. - t),
            )
        };
        for i in 0..links {
            let (a, b) = (cable(i), cable(i + 1));
            self.bar(a, b, 0., 0.076, IRON);
            if i % 2 == 0 {
                self.bulb(a.lerp(b, 0.5), 0., 0.28, SUN);
            } else {
                let flag = STRIPES[(i / 2) % STRIPES.len()];
                let tip = a.lerp(b, 0.5) - Vec2::Y * 0.85;
                let face = [
                    [a.x, a.y, 0.],
                    [tip.x, tip.y, -0.17],
                    [tip.x + 0.055, tip.y, -0.17],
                    [b.x, b.y, 0.],
                ];
                self.panel(face, flag);
                self.panel([face[3], face[2], face[1], face[0]], flag);
            }
        }
        if gate {
            self.marquee("FAIR", Vec2::new(0., 6.87), 0.31, 0.0, TEAL);
            for x in [-radius, radius] {
                self.brick(Vec2::new(x, 6.39), 0., [0.57, 3.15, 0.62], TEAL);
                self.bulb(Vec2::new(x, 8.16), 0., 0.56, SUN);
            }
        }
    }
    fn marquee(&mut self, label: &str, center: Vec2, unit: f32, depth: f32, background: Paint) {
        // One short run of enameled three-by-five letters on each side.
        let width = (label.len() * 4 - 1) as f32 * unit;
        self.brick(center, depth, [width + 1.11, unit * 5. + 0.86, 0.42], IRON);
        self.brick(
            center,
            depth,
            [width + 0.78, unit * 5. + 0.54, 0.5],
            background,
        );
        for side in [-1., 1.] {
            let offset = Vec2::Y * side * (unit * 2.5 + 0.34);
            self.brick(center + offset, depth, [width + 1.02, 0.11, 0.56], GOLD);
            for i in 0..=label.len() * 2 {
                let x = (i as f32 / (label.len() * 2) as f32 - 0.5) * width;
                self.bulb(center + offset + Vec2::X * x, depth - 0.29, 0.13, SUN);
            }
        }
        for (index, c) in label.chars().enumerate() {
            let mask: [u8; 5] = match c {
                'A' => [2, 5, 7, 5, 5],
                'B' => [6, 5, 6, 5, 6],
                'D' => [6, 5, 5, 5, 6],
                'F' => [7, 4, 6, 4, 4],
                'G' => [7, 4, 5, 5, 7],
                'I' => [7, 2, 2, 2, 7],
                'N' => [5, 7, 7, 7, 5],
                'R' => [6, 5, 6, 5, 5],
                'S' => [7, 4, 7, 1, 7],
                'T' => [7, 2, 2, 2, 2],
                'Y' => [5, 5, 2, 2, 2],
                _ => continue,
            };
            for (row, bits) in mask.into_iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) == 0 {
                        continue;
                    }
                    let x = (index * 4 + col) as f32 * unit - (width - unit) * 0.5;
                    let y = (2. - row as f32) * unit;
                    for sign in [-1., 1.] {
                        let p = center + Vec2::new(x * sign, y);
                        let first = self.surface.positions.len();
                        self.brick(
                            p,
                            depth - sign * 0.28,
                            [unit * 0.97, unit * 0.97, 0.085],
                            MILK,
                        );
                        self.surface.uvs[first..].fill([0., crate::city_lights::UV_BASE + 2.]);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FAIR, GridGeometry, MAP, TerrainMeshData, crossing};
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::IVec2;

    #[test]
    fn fair_avenue_keeps_the_lanes_clear_and_requires_both_supports() {
        let grid = GridGeometry {
            width: 12,
            height: 12,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (gate, along_z) in [(true, true), (false, true), (false, false)] {
            let mut scene = frame(
                12,
                12,
                (0..144)
                    .map(|i| {
                        let x = i % 12;
                        let z = i / 12;
                        let (axis, cross) = if along_z { (z, x) } else { (x, z) };
                        let id = match (axis / 4, cross / 4) {
                            (1, 1) => 0x71,
                            (_, 1) if gate => 5,
                            (_, 1) => 0x85,
                            _ => 1,
                        };
                        let mut source = source_with_tile(id, x % 4, z % 4, 0x06);
                        if id >= 0x71 {
                            source.tileset_id = FAIR.into();
                        }
                        source
                    })
                    .collect(),
            );
            scene.map_id = MAP.into();
            if gate {
                scene.grid_origin = IVec2::new(184, 124);
            }
            let build = |view: &crystal_render_api::VisualWorldFrame| {
                let cells = view.tiles.iter().collect::<Vec<_>>();
                let mut mesh = TerrainMeshData::default();
                crossing(&mut mesh, view, &cells, &grid, cells[52]);
                mesh
            };
            let mesh = build(&scene);
            assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
            assert!(mesh.solid.normals.iter().flatten().all(|n| n.is_finite()));
            for &[x, y, z] in &mesh.solid.positions {
                let along = if along_z { z } else { x };
                if (4.0..8.0).contains(&along) {
                    assert!(y > 4.0);
                }
            }
            scene.tiles[if along_z { 4 } else { 48 }].source.metatile_id = 1;
            assert!(build(&scene).solid.positions.is_empty());
        }
    }
}
