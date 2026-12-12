//! Finishes for the fixed-size Glacier Line drawings and cottages. The
//! station clock straddles the fold between roof and wall in the 2D art.

use bevy::prelude::Vec3;

use super::{
    COPPER, CREAM, GOLD, IRON, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure, TIMBER, Timber,
};
use crate::city_lights;
use crate::mesh::{self, BuildingPlacement, GridGeometry, SurfaceMeshData};

pub(in crate::mesh) mod station;

pub(in crate::mesh) fn dress(
    surface: &mut SurfaceMeshData,
    painting: &mut SurfaceMeshData,
    grid: &GridGeometry,
    site: BuildingPlacement,
    label: &str,
    wall: f32,
    rise: f32,
) {
    let (west, _, _, south) = grid.bounds(site.column, site.row + site.height - 1);
    let mut house = Structure {
        surface,
        grid,
        west,
        south,
    };
    let width = site.width as f32;
    let station = label == "northstar/glacier-station";
    let trim = if station { SPRUCE } else { TIMBER };
    house.brackets(width, wall, 0.55, trim);
    match label {
        "northstar/glacier-station" => {
            house.depot_clock(painting, site, wall);
            for x in [0.88, width - 0.88] {
                house.carriage_lamp(x, wall - 1.1, IRON);
            }
            if site.width == 12 {
                house.window_box(9., 3.22, wall * 0.22);
            }
        }
        "northstar/winter-hut" => {
            let depth = site.height as f32;
            house.snow_shelf(width, depth, wall + 0.16, rise, Timber);
            house.dormer(2.6, depth, wall + 0.16, rise, SLATE, true);
            for x in [1.52, 4.51] {
                house.carriage_lamp(x, 2.06, TIMBER);
            }
        }
        "northstar/winona-home" | "northstar/riverside-cottage" => {
            house.window_box(5.86, 2.14, wall * 0.21);
            house.carriage_lamp(1.49, 2.1, OXIDE);
        }
        "northstar/field-station" => {
            house.window_box(width - 2.28, 2.59, 0.86);
            house.carriage_lamp(3.41, 2.37, SPRUCE);
        }
        _ => {}
    }
}

impl Structure<'_> {
    fn depot_clock(&mut self, painting: &mut SurfaceMeshData, site: BuildingPlacement, wall: f32) {
        // Reunite precisely the two-by-two clock face on a vertical casing
        // above the door. No second clock texture or hardcoded hands.
        let y = wall + 0.08;
        self.block([1.86, 4.14], [y - 1.21, y + 1.19], [0.034, 1.08], SPRUCE);
        self.block([1.91, 4.09], [y - 1.07, y + 1.07], [0.019, 0.045], GOLD);
        self.block([1.67, 4.33], [y - 1.32, y - 1.17], [0.01, 0.67], IRON);
        self.block([1.74, 4.26], [y + 1.12, y + 1.23], [0.01, 1.24], CREAM);
        for (a, b, h0, h1) in [(1.52, 3., 1.19, 1.73), (3., 4.48, 1.73, 1.19)] {
            self.panel(
                [
                    [a, y + h0, 0.],
                    [b, y + h1, 0.],
                    [b, y + h1, 2.4],
                    [a, y + h0, 2.4],
                ],
                COPPER,
            );
            self.panel(
                [
                    [a, y + h0 - 0.11, 0.],
                    [b, y + h1 - 0.11, 0.],
                    [b, y + h1, 0.],
                    [a, y + h0, 0.],
                ],
                SPRUCE,
            );
        }
        self.panel(
            [
                [1.81, y + 1.22, 0.07],
                [4.19, y + 1.22, 0.07],
                [3.04, y + 1.65, 0.07],
                [2.96, y + 1.65, 0.07],
            ],
            TIMBER,
        );
        let (u0, _, v0, _) = self.grid.uv(site.column + 2, site.row + 3);
        let (_, u1, _, v1) = self.grid.uv(site.column + 3, site.row + 4);
        let unit = self.grid.tile_height;
        let [a, b] = [2., 4.].map(|x| self.west + x * self.grid.tile_width);
        let [lo, hi] = [y - 1., y + 1.].map(|h| h * unit);
        mesh::append_quad(
            painting,
            [
                [a, lo, self.south],
                [b, lo, self.south],
                [b, hi, self.south],
                [a, hi, self.south],
            ],
            Vec3::Z.to_array(),
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            mesh::TEXTURED_SHADE,
        );
    }

    fn carriage_lamp(&mut self, x: f32, y: f32, paint: Paint) {
        self.block(
            [x - 0.09, x + 0.09],
            [y - 0.12, y + 0.5],
            [0.27, 0.67],
            paint,
        );
        let start = self.surface.positions.len();
        self.block(
            [x - 0.15, x + 0.15],
            [y - 0.29, y + 0.23],
            [0.055, 0.36],
            GOLD,
        );
        city_lights::mark_window(
            self.surface,
            start..self.surface.positions.len(),
            start,
            false,
        );
        for h in [y - 0.32, y + 0.22] {
            self.block([x - 0.224, x + 0.224], [h, h + 0.097], [0.01, 0.47], IRON);
        }
    }

    fn window_box(&mut self, x: f32, width: f32, sill: f32) {
        let left = x - width * 0.5;
        let right = x + width * 0.5;
        self.block([left, right], [sill - 0.39, sill], [0.12, 0.71], OXIDE);
        self.block(
            [left - 0.08, right + 0.08],
            [sill - 0.11, sill],
            [0.04, 0.69],
            CREAM,
        );
        let count = (width * 3.1).round() as usize;
        for i in 0..count {
            let x = left + (i as f32 + 0.5) * width / count as f32;
            let y = sill + 0.07 * (i % 3) as f32;
            let d = 0.17 + (i % 2) as f32 * 0.16;
            self.block(
                [x - 0.19, x + 0.19],
                [sill - 0.02, y + 0.14],
                [d - 0.15, d + 0.19],
                SPRUCE,
            );
            self.block(
                [x - 0.105, x + 0.105],
                [y + 0.11, y + 0.29],
                [d - 0.12, d + 0.08],
                [GOLD, [0.96, 0.11, 0.085], STONE][i % 3],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BuildingPlacement, GridGeometry, SurfaceMeshData, dress};

    #[test]
    fn depot_clock_reunites_the_live_glyphs_without_crossing_the_walk() {
        let grid = GridGeometry {
            width: 32,
            height: 24,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -48.,
            origin_z: -32.,
        };
        for width in [8, 12] {
            let site = BuildingPlacement {
                column: 4,
                row: 5,
                width,
                height: 8,
                roof_rows: 4,
                ground_tile_index: 6,
            };
            let mut solids = SurfaceMeshData::default();
            let mut paint = SurfaceMeshData::default();
            dress(
                &mut solids,
                &mut paint,
                &grid,
                site,
                "northstar/glacier-station",
                4.16,
                2.32,
            );
            assert_eq!(
                paint.uvs,
                [
                    [6. / 32., 10. / 24.],
                    [8. / 32., 10. / 24.],
                    [8. / 32., 8. / 24.],
                    [6. / 32., 8. / 24.]
                ]
            );
            assert!(paint.normals.iter().all(|&n| n == [0., 0., 1.]));
            assert_eq!(crate::city_lights::collect(&solids).len(), 2);
            let (west, _, _, south) = grid.bounds(site.column, site.row + 7);
            for &[x, y, z] in solids.positions.iter().chain(&paint.positions) {
                assert!(x >= west && x <= west + width as f32 * 8. && z <= south && y >= 0.);
                assert!(x <= west + 16. || x >= west + 32. || y >= 16.);
            }
        }
    }
}
