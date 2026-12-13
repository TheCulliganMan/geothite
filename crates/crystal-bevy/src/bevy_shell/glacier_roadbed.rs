//! Side elevation of the same graded track used by the outdoor views.

use std::sync::LazyLock;

use crystal_render_api::glacier_line;

use super::{BOTTOM, COPPER, CREAM, GOLD, NIGHT, SPRUCE, STEEL, View, WIDTH};

// Keep the screen scale constant through every leg. The shortest run
// still has room for the train to clear one canopy before the next.
const SCALE: f32 = 5.;
const CENTER: i32 = WIDTH / 2;
const RAIL: i32 = 86;
// Leave four pixels between the 144-pixel car and each end stop. These
// coordinates stay fixed on the platform while the camera pulls away.
const BUFFER: i32 = 4;

fn last_stop() -> f32 {
    glacier_line::station_distance(glacier_line::STATIONS.len() - 1)
}

pub(super) fn project(distance: f32) -> f32 {
    SCALE * (distance - glacier_line::station_distance(0))
}

#[derive(Clone, Copy)]
struct Column {
    ground: i32,
    bridge: bool,
}

// The camera stays level with the wheels. It is the ground below them
// that falls away. Decide where the steel begins before rounding to pixels.
static BANK: LazyLock<Vec<Column>> = LazyLock::new(|| {
    let start = glacier_line::station_distance(0);
    let width = project(last_stop()).ceil() as i32 + WIDTH;
    (0..width)
        .map(|column| {
            let distance = start + (column - CENTER) as f32 / SCALE;
            let point = glacier_line::sample(distance);
            // Measure the drop to the boarding deck at elevated stations.
            // Sampling clamps to Detroit's platform beyond the west buffer,
            // so the gravel continues under the end stop and out of frame.
            let height = if glacier_line::raised_platform(point) {
                0.
            } else {
                point[2]
            };
            Column {
                ground: RAIL + 5 + (height * 11.).round() as i32,
                bridge: height >= glacier_line::BRIDGE_HEIGHT,
            }
        })
        .collect()
});

impl View {
    pub(super) fn roadbed(&mut self, shift: i32) {
        let west = BUFFER - shift;
        let east = project(last_stop()).round() as i32 + WIDTH - BUFFER - shift;
        // Trestles use the same blocked plots as the 3D mesh. Draw behind
        // the approaches so a cap disappears into the bank at either end.
        for &pier in glacier_line::pier_distances() {
            let x = CENTER + project(pier).round() as i32 - shift;
            if (-9..WIDTH + 9).contains(&x) {
                self.pier(x);
            }
        }
        for x in 0..WIDTH {
            let world = x + shift;
            let Column { ground, bridge } = BANK[world as usize];
            if ground < BOTTOM {
                self.bank(x, world, ground);
            }
            if !(west..east).contains(&x) {
                continue;
            }
            if bridge {
                // Riveted girders and diagonal bracing over the open water.
                let rib = (world.rem_euclid(12) - 6).abs();
                self.rect(x, RAIL + 5, 1, 5, NIGHT);
                self.dot(x, RAIL + 6 + rib / 2, STEEL);
                self.dot(x, RAIL + 9, SPRUCE);
                if rib == 6 {
                    self.rect(x, RAIL + 5, 1, 5, [118, 145, 144]);
                }
            } else {
                // Continue the packed bed all the way from the underside
                // of the sleepers to the gravel shoulder on a low grade.
                self.rect(x, RAIL + 5, 1, ground - RAIL - 5, [76, 83, 85]);
            }
            self.dot(x, RAIL, CREAM);
            self.dot(x, RAIL + 1, STEEL);
            let tie = world % 18;
            self.rect(x, RAIL + 2, 1, 3, NIGHT);
            if tie < 11 {
                self.dot(x, RAIL + 2, [190, 137, 94]);
                if tie != 2 && tie != 8 {
                    self.dot(x, RAIL + 3, [116, 66, 54]);
                }
                self.dot(x, RAIL + 4, [116, 66, 54]);
            }
        }
        for (x, side) in [(west - 1, 1), (east, -1)] {
            self.rect(x - 1, RAIL - 10, 3, 14, NIGHT);
            self.rect(x, RAIL - 8, 1, 12, STEEL);
            for row in 0..6 {
                self.rect(x + side * (row / 2) - 1, RAIL - 6 + row, 2, 1, STEEL);
            }
            self.rect(x - 2, RAIL - 11, 5, 5, NIGHT);
            self.rect(x - 1, RAIL - 10, 3, 3, COPPER);
            self.dot(x, RAIL - 10, GOLD);
        }
    }

    // A second treeline follows the far side of each cutting. Trees stand
    // behind the car and stay on their own bank as the camera moves away.
    pub(super) fn woodland(&mut self, shift: i32) {
        let first = (shift - 12).div_euclid(9);
        let last = (shift + WIDTH + 12).div_euclid(9);
        for i in first..=last {
            let seed = (i as u32).wrapping_mul(0x9e3779b9);
            let column = i * 9 + ((seed >> 12) % 5) as i32;
            let Some(&Column { ground, bridge }) = BANK.get(column as usize) else {
                continue;
            };
            if bridge {
                continue;
            }
            let x = column - shift;
            let tall = 39 + (seed % 25) as i32;
            let foot = ground - 3;
            self.pine(x, foot, tall, [45, 104, 87]);
            self.pine(x + 2, foot, tall - 4, [27, 75, 73]);
            self.pine(x + 5, foot, 22 + (seed >> 24) as i32 % 14, SPRUCE);
        }
    }

    fn pier(&mut self, x: i32) {
        self.rect(x - 3, 94, 7, 20, NIGHT);
        self.rect(x - 2, 94, 5, 20, STEEL);
        self.rect(x - 2, 94, 1, 20, [145, 159, 155]);
        for row in 0..5 {
            self.rect(x - 8 + row, 96 + row, 17 - row * 2, 1, NIGHT);
            self.dot(x - 7 + row, 96 + row, [145, 159, 155]);
            self.dot(x + 7 - row, 96 + row, STEEL);
        }
        self.rect(x - 4, 109, 9, 2, NIGHT);
        self.rect(x - 4, 109, 8, 1, STEEL);
    }

    fn bank(&mut self, x: i32, world: i32, y: i32) {
        let h = (world as u32).wrapping_mul(0x9e3779b9);
        let chip = (h ^ (h >> 13)) % 19;
        // Broken stone against the ties, a pale lip, then the grass verge.
        self.rect(x, y, 1, BOTTOM - y, [50, 105, 79]);
        self.rect(x, y, 1, 4, STEEL);
        self.dot(x, y + (chip % 4) as i32, [156, 161, 146]);
        self.dot(x, y + 4, [213, 178, 123]);
        self.rect(x, y + 5, 1, 2, [130, 100, 66]);
        self.rect(x, y + 7, 1, 3 + (chip % 3) as i32, [153, 181, 98]);
        self.dot(x, y + 12 + (chip % 5) as i32, [105, 151, 83]);
        if chip < 5 {
            self.rect(x, y + 16 - chip as i32, 1, 4, SPRUCE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BANK, BOTTOM, CENTER, GOLD, RAIL, View, WIDTH, last_stop, project};
    use crystal_render_api::glacier_line;

    fn section(shift: i32) -> Vec<u8> {
        let mut view = View(vec![0; 160 * 144 * 4]);
        view.roadbed(shift);
        view.0
    }

    #[test]
    fn only_the_outer_platforms_have_end_stops() {
        for i in 0..glacier_line::STATIONS.len() {
            let pixels = section(project(glacier_line::station_distance(i)).round() as i32);
            let lit = |x| {
                let offset = (((RAIL - 10) * WIDTH + x) * 4) as usize;
                pixels[offset..offset + 3] == GOLD
            };
            assert_eq!(lit(3), i == 0);
            assert_eq!(lit(156), i == 4);
            let rail = |x| pixels[((RAIL * WIDTH + x) * 4 + 3) as usize] == 255;
            assert_eq!(rail(0), i != 0);
            assert_eq!(rail(159), i != 4);
            assert!((8..152).all(rail));
        }
    }

    #[test]
    fn upper_station_beds_and_the_west_buffer_have_solid_footing() {
        for stop in [0, 2] {
            let shift = project(glacier_line::station_distance(stop)).round() as i32;
            let pixels = section(shift);
            let west = if stop == 0 { 0 } else { CENTER - 20 };
            for x in west..CENTER + 20 {
                for y in RAIL + 5..BOTTOM {
                    let alpha = pixels[((y * WIDTH + x) * 4 + 3) as usize];
                    assert_eq!(alpha, 255, "gap below station {stop} at {x},{y}");
                }
            }
            // Out past the platform the high spans still clear the ground.
            let open = BANK[(shift + CENTER + 30) as usize];
            assert!(open.bridge && open.ground >= BOTTOM);
        }
    }

    #[test]
    fn all_seven_low_grades_are_solid_and_water_crossings_are_open() {
        for (x, y, solid) in [
            (21, 0, true),
            (56, 18, true),
            (52, 42, false),
            (52, 54, true),
            (82, 77, true),
            (82, 86, false),
            (82, 102, true),
            (147, 150, true),
            (147, 160, false),
            (147, 181, true),
        ] {
            let i = glacier_line::path()
                .iter()
                .position(|p| p[0].floor() as i32 == x && p[1].floor() as i32 == y)
                .expect("crossing on the line");
            let pixels = section(project(glacier_line::distances()[i]).round() as i32);
            let opaque = |row: i32| pixels[((row * WIDTH + CENTER) * 4 + 3) as usize] == 255;
            assert!((86..95).all(opaque), "broken track at {x},{y}");
            assert_eq!((103..114).all(opaque), solid, "bank at {x},{y}");
        }
    }

    #[test]
    fn ties_and_piers_scroll_through_both_edges_without_popping() {
        let mut left = section(0);
        let mut start = 0;
        let last = project(last_stop()).round() as i32;
        assert!(last + WIDTH <= BANK.len() as i32);
        while start < last {
            let shift = (start + 7).min(last);
            let right = section(shift);
            let advance = 4 * (shift - start) as usize;
            for row in 75..114 {
                let first = row * 640;
                let end = first + 640;
                assert_eq!(
                    left[first + advance..end],
                    right[first..end - advance],
                    "track moved independently at {shift} on row {row}"
                );
            }
            start = shift;
            left = right;
        }
    }
}
