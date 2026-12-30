//! Lamp brackets and window boxes on northern cottages and Glacier Line stops.

use super::{CREAM, GOLD, IRON, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure, TIMBER, Timber};
use crate::city_lights;
use crate::mesh::{BuildingPlacement, GridGeometry, SurfaceMeshData};

pub(super) mod barrier;
pub(in crate::mesh) mod station;

pub(in crate::mesh) fn dress(
    surface: &mut SurfaceMeshData,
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
            for x in [0.88, width - 0.88] {
                house.carriage_lamp(x, wall - 1.1, IRON);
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
