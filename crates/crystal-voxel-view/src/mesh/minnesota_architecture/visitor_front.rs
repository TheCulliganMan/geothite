//! The west trail map, working canoe rack and porch at the Boundary
//! visitor center. Keep everything inside the 24-cell cedar hall lot.

use super::super::{COPPER, CREAM, GOLD, IRON, SPRUCE, STONE, Structure, TIMBER, mankato_canoe_art};
use crate::foliage::Tree;
use crate::scenery_finish::ATLAS_LIGHT_UV;

const BARK: [f32; 3] = [0.115, 0.042, 0.021];

pub(super) fn append(house: &mut Structure<'_>, snow: bool) {
    chart(house);
    rack(house, snow);
    for side in [-1., 1.] {
        let x = 12. + side * 2.74;
        house.block([x - 0.14, x + 0.14], [2.9, 3.8], [0.98, 1.85], BARK);
        let start = house.surface.uvs.len();
        house.block([x - 0.13, x + 0.13], [3., 3.66], [0.79, 1.03], [1., 0.58, 0.146]);
        house.surface.uvs[start..].fill([ATLAS_LIGHT_UV[0], 0.68]);
        for y in [2.96, 3.61] {
            house.block([x - 0.18, x + 0.18], [y, y + 0.1], [0.74, 1.19], GOLD);
        }

        let x = 12. + side * 11.08;
        let tree = if snow { Tree::SnowSpruce } else { Tree::Spruce };
        let cell = [if side < 0. { 45 } else { 66 }, 34];
        let w = house.grid.tile_width;
        let u = house.grid.tile_height;
        let p = house.west + x * w;
        let south = house.south;
        tree.append(
            house.surface,
            [p - w * 0.81, p + w * 0.81, south - u * 1.86, south - u * 0.13],
            0.,
            3.53 * u / tree.height(cell),
            cell,
            [false; 4],
        );
    }
}

// A raised blue chain of lakes, islands and red portage marks on birch.
fn chart(h: &mut Structure<'_>) {
    const LAKE: [f32; 3] = [0.053, 0.395, 0.57];
    for x in [2.43, 5.83] {
        h.block([x - 0.105, x + 0.105], [0., 3.5], [1.13, 1.37], BARK);
        h.block([x - 0.155, x + 0.155], [0., 0.31], [1.08, 1.42], IRON);
    }
    h.block([1.87, 6.39], [1.02, 3.58], [0.87, 1.16], TIMBER);
    h.block([2.01, 6.25], [1.16, 3.42], [0.83, 0.91], CREAM);
    h.block([1.77, 6.49], [3.55, 3.69], [0.69, 1.36], SPRUCE);
    for [x, y, w, rise] in [
        [2.32, 2.37, 0.72, 0.51], [2.83, 2.77, 0.61, 0.23],
        [3.19, 1.69, 0.62, 0.4], [3.53, 2.02, 0.52, 0.29],
        [4.62, 2.06, 0.61, 0.82], [5.13, 1.84, 0.53, 0.42],
        [5.27, 1.54, 0.71, 0.21],
    ] {
        h.panel(
            [[x, y, 0.8], [x + w, y + 0.09, 0.8], [x + w * 0.81, y + rise, 0.8],
                [x - 0.09, y + rise * 0.79, 0.8]],
            LAKE,
        );
    }
    for (x, y) in [(2.7, 1.8), (3.43, 2.62), (4.29, 2.28), (4.5, 1.83)] {
        h.block([x - 0.086, x + 0.086], [y, y + 0.13], [0.746, 0.84], [0.74, 0.078, 0.043]);
    }
    for (x, y) in [(2.39, 3.), (3.93, 1.43), (4.25, 2.76), (5.67, 2.59)] {
        h.block([x - 0.18, x + 0.18], [y, y + 0.24], [0.79, 0.85], SPRUCE);
    }
}

fn rack(h: &mut Structure<'_>, snow: bool) {
    for x in [18.53, 21.39] {
        h.block([x - 0.097, x + 0.097], [0., 2.94], [1.38, 1.59], TIMBER);
        for y in [0.81, 2.04] {
            h.block([x - 0.093, x + 0.093], [y - 0.13, y], [0.23, 1.55], BARK);
            h.block([x - 0.084, x + 0.084], [y - 0.12, y + 0.12], [0.23, 0.32], GOLD);
        }
    }
    for x in [10.32, 13.68] {
        h.block([x - 0.08, x + 0.08], [4.91, 5.43], [0.22, 0.49], BARK);
    }
    let boats = mankato_canoe_art::canoe();
    for (center, y, depth, length, size) in [
        (12., 4.87, 0.18, 1.12, 0.42),
        (19.96, 2.01, 0.85, 0.82, 1.2),
        (19.96, 0.78, 0.85, 0.82, 1.2),
    ] {
        for &(panel, color) in &boats {
            let p = panel.map(|[x, height, d]| [
                center + (x - 4.) * length,
                y + (height - 4.02) * 1.39,
                depth + (d - 0.48) * size,
            ]);
            let paint = if snow && color[1] > 0.44 {
                STONE
            } else if y < 1. && color[0] > 0.4 && color[1] < 0.2 {
                COPPER
            } else {
                color
            };
            h.panel(p, paint);
        }
    }
}
