//! Upper floors along the Minneapolis mill streets. Keep the original
//! ground-floor sign course and recessed entrances below the first beam.

use super::super::Paint;
use super::{
    COPPER, CREAM, Civic, Elevation, Facade, GLASS, GOLD, Mill, OXIDE, SLATE, SPRUCE, STONE,
    Structure, city_lights,
};

const AQUA: Paint = [0.093, 0.45, 0.54];
const BRONZE: Paint = [0.42, 0.20, 0.055];
const TEAL: Paint = [0.026, 0.13, 0.16];

pub(super) fn finish(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    door: [i32; 2],
) -> bool {
    let h = street.wall;
    match (door, site.style, site.width, site.height) {
        ([57, 9], Civic, 16, 12) => house.music_room(h),
        ([73, 53], Civic, 16, 12) => house.office(h, false),
        ([17, 51] | [53, 59], Civic, 16, 12) => house.hotel(h, door[0] == 17),
        ([66, 9], Mill, 20, 16) => house.library(h),
        ([54, 35], Mill, 20, 28) => {
            street.dress(house, site);
            // The vertical corner pavilions flank the original water tank.
            for x in [2., 18.] {
                house.stair_tower(x, h / 6., h, 1.97, OXIDE);
            }
        }
        _ => return false,
    }
    true
}

impl Structure<'_> {
    // One emitting surface per bay. Keep the brass rails and the fins
    // outside that surface so they stay opaque when the windows light up.
    fn glazing(&mut self, [a, b]: [f32; 2], [lo, hi]: [f32; 2], z: f32, shade: Paint) {
        let start = self.surface.positions.len();
        self.panel([[a, lo, z], [b, lo, z], [b, hi, z], [a, hi, z]], shade);
        city_lights::mark_window(self.surface, start..start + 4, start, false);
    }

    // The native Music Room's central marquee and narrow warm lights
    // distinguish a public theatre from the generic blue office block.
    fn music_room(&mut self, h: f32) {
        const PLUM: Paint = [0.29, 0.10, 0.21];
        const VELVET: Paint = [0.16, 0.055, 0.12];
        let floor = h * 0.46;
        self.block([0.1, 15.9], [floor, h], [0.37, 0.96], PLUM);
        for i in 0..7 {
            let x = 1.25 + i as f32 * 2.25;
            self.block([x - 0.16, x + 0.16], [floor, h], [0.10, 0.39], BRONZE);
            self.block([x - 0.20, x + 0.20], [h - 0.21, h], [0.08, 0.4], GOLD);
            if i != 3 {
                self.block(
                    [x - 0.50, x + 0.50],
                    [floor + 0.3, h - 0.54],
                    [0.29, 0.38],
                    VELVET,
                );
                self.glazing([x - 0.37, x + 0.37], [floor + 0.48, h - 0.68], 0.27, GLASS);
            }
        }
        let mid = 8.;
        // A bronze set of organ pipes is legible at street scale.
        self.block(
            [mid - 2.53, mid + 2.53],
            [floor + 0.26, h - 0.34],
            [0.075, 0.35],
            VELVET,
        );
        for i in -2i32..=2 {
            let x = mid + i as f32 * 0.59;
            let top = h - 0.62 - i.abs() as f32 * 0.33;
            self.block(
                [x - 0.22, x + 0.22],
                [floor + 0.61, top],
                [0.04, 0.22],
                GOLD,
            );
            self.block([x - 0.15, x + 0.15], [top - 0.13, top], [0.025, 0.1], CREAM);
        }
        self.block(
            [0.09, 15.91],
            [floor - 0.03, floor + 0.15],
            [0.018, 0.44],
            BRONZE,
        );
        self.block([0.08, 15.92], [h - 0.18, h + 0.01], [0.017, 0.43], GOLD);
    }

    fn office(&mut self, h: f32, west: bool) {
        let floor = h * 0.5;
        // A folded curtain wall hangs ahead of the original square piers.
        // Its blue glass turns through alternating shallow and deep bays.
        self.block([0.08, 15.92], [floor, h], [0.29, 0.95], TEAL);
        for i in 0..8 {
            let a = 0.16 + 1.96 * i as f32;
            let b = a + 1.96;
            let z = if (i % 2 == 0) == west { 0.17 } else { 0.27 };
            self.glazing(
                [a, b],
                [floor + 0.16, h - 0.21],
                z,
                if i % 3 == 1 { AQUA } else { GLASS },
            );
            let y = floor + 0.27;
            self.panel(
                [
                    [a + 0.12, y, z - 0.01],
                    [a + 0.34, y, z - 0.01],
                    [b - 0.12, h - 0.37, z - 0.01],
                    [b - 0.34, h - 0.37, z - 0.01],
                ],
                [0.19, 0.54, 0.62],
            );
            self.block([a - 0.061, a + 0.061], [floor, h], [0.044, 0.36], STONE);
        }
        self.block([15.78, 15.92], [floor, h], [0.044, 0.36], STONE);
        for (y, metal) in [(floor, COPPER), (h - 1.13, TEAL), (h - 0.23, STONE)] {
            self.block([0.018, 15.982], [y, y + 0.17], [0.018, 0.42], metal);
        }
        // The west and east offices mirror their projecting stair bays.
        let a = if west { 0.37 } else { 13.74 };
        self.block(
            [a, a + 1.89],
            [floor - 0.47, h + 0.74],
            [0.031, 1.13],
            STONE,
        );
        for i in 0..3 {
            let x = a + 0.22 + i as f32 * 0.52;
            self.glazing([x, x + 0.39], [floor - 0.12, h + 0.55], 0.019, TEAL);
        }
        self.block([9.44, 12.56], [2.18, 2.32], [0.02, 0.96], COPPER);
        self.block([9.48, 12.52], [2.22, 2.28], [0.007, 0.06], STONE);
    }

    // Recess the guest rooms between two different-height stair towers.
    fn hotel(&mut self, h: f32, tall_west: bool) {
        let floor = h * 0.5;
        self.block([2.32, 13.68], [floor, h], [0.37, 0.96], CREAM);
        for i in 0..5 {
            let a = 2.96 + i as f32 * 2.16;
            let b = a + 1.44;
            self.block(
                [a - 0.09, b + 0.09],
                [floor + 0.32, h - 0.25],
                [0.282, 0.42],
                TEAL,
            );
            self.glazing([a, b], [floor + 0.42, h - 0.34], 0.25, GLASS);
            self.block(
                [a + 0.68, a + 0.76],
                [floor + 0.4, h - 0.33],
                [0.18, 0.31],
                BRONZE,
            );
            self.block([a, b], [h - 1.12, h - 1.02], [0.16, 0.31], GOLD);
            // A shallow balcony on alternating rooms.
            if (i % 2 == 0) == tall_west {
                self.block(
                    [a - 0.19, b + 0.19],
                    [floor + 0.19, floor + 0.34],
                    [0.02, 0.5],
                    STONE,
                );
                for j in 0..6 {
                    let x = a - 0.08 + j as f32 * 0.32;
                    self.block(
                        [x - 0.032, x + 0.032],
                        [floor + 0.34, floor + 1.01],
                        [0.061, 0.125],
                        SPRUCE,
                    );
                }
                self.block(
                    [a - 0.13, b + 0.13],
                    [floor + 0.96, floor + 1.07],
                    [0.031, 0.16],
                    BRONZE,
                );
            }
        }
        for (x, tall) in [(1.51, tall_west), (14.49, !tall_west)] {
            self.stair_tower(x, floor, h, if tall { 3.42 } else { 1.38 }, SPRUCE);
        }
        for (i, metal) in [SPRUCE, GOLD, TEAL].into_iter().enumerate() {
            let y = 2.11 + i as f32 * 0.15;
            let half = 1.74 - i as f32 * 0.19;
            self.block(
                [11. - half, 11. + half],
                [y, y + 0.15],
                [0.03 + i as f32 * 0.061, 0.98],
                metal,
            );
        }
    }

    fn stair_tower(&mut self, x: f32, base: f32, h: f32, rise: f32, stone: Paint) {
        let top = h + rise;
        self.block([x - 1.35, x + 1.35], [base, top], [0.21, 2.86], stone);
        for i in -1..=1 {
            let c = x + 0.76 * i as f32;
            let peak = if i == 0 { top + 0.67 } else { top };
            self.block(
                [c - 0.38, c + 0.38],
                [base + 0.13, peak],
                [0.124, 2.97],
                stone,
            );
            self.glazing(
                [c - 0.235, c + 0.235],
                [base + 0.55, peak - 0.37],
                0.105,
                TEAL,
            );
            for side in [c - 0.29, c + 0.29] {
                self.block(
                    [side - 0.052, side + 0.052],
                    [base + 0.27, peak - 0.16],
                    [0.063, 0.26],
                    CREAM,
                );
            }
            self.block(
                [c - 0.37, c + 0.37],
                [peak - 0.17, peak + 0.03],
                [0.04, 3.03],
                GOLD,
            );
            let floors = ((h - base) / 3.45).round().max(1.) as usize;
            for floor in 1..=floors {
                let y = base + (h - base) * floor as f32 / floors as f32;
                self.block(
                    [c - 0.24, c + 0.24],
                    [y - 0.06, y + 0.06],
                    [0.073, 0.18],
                    BRONZE,
                );
            }
        }
        self.block(
            [x - 1.42, x + 1.42],
            [base - 0.07, base + 0.18],
            [0.025, 1.07],
            STONE,
        );
    }

    fn library(&mut self, h: f32) {
        let floor = h / 3.;
        // A double-height reading room, with a mezzanine of open shelves.
        // Keep only the window heads arched so the stacks stay legible.
        for i in 0..5 {
            let x = 2. + 4. * i as f32;
            self.block([x - 1.94, x + 1.94], [floor + 0.1, h], [0.36, 0.96], SPRUCE);
            self.window(x, 1.61, [floor + 0.39, h - 0.27], 0.48, STONE);
            let shelf = 2. * floor - 0.07;
            self.block(
                [x - 1.54, x + 1.54],
                [shelf - 0.11, shelf + 0.71],
                [0.13, 0.37],
                TEAL,
            );
            for (j, shade) in [
                CREAM, OXIDE, GOLD, COPPER, SLATE, OXIDE, CREAM, BRONZE, COPPER, GOLD, CREAM,
            ]
            .into_iter()
            .enumerate()
            {
                let a = x - 1.46 + 0.27 * j as f32;
                self.block(
                    [a, a + 0.213],
                    [shelf, shelf + 0.39 + (j * 7 % 5) as f32 * 0.066],
                    [0.082, 0.15],
                    shade,
                );
            }
        }
        for i in 0..=5 {
            let x = (i as f32 * 4.).clamp(0.28, 19.72);
            self.block([x - 0.17, x + 0.17], [floor, h], [0.079, 0.63], STONE);
        }
        for y in [floor, 2. * floor - 0.21] {
            self.block([0.07, 19.93], [y, y + 0.16], [0.038, 0.56], BRONZE);
            self.block([0.12, 19.88], [y + 0.13, y + 0.19], [0.018, 0.15], GOLD);
        }
    }
}
