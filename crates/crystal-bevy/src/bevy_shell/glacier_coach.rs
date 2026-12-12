//! A side view from a camera travelling alongside the Glacier Line.
//! Everything from the far shore to the sleepers shares the trip's odometer.

use crystal_render_api::glacier_line;

use super::glacier_ride::STOPS;
use super::northstar_journal;
use super::northstar_lcd::{CREAM, GOLD, Ink, NIGHT};
use super::{MagnetTrainBase, VisibleMagnetTrain};

#[path = "glacier_roadbed.rs"]
mod roadbed;

const WIDTH: i32 = 160;
const BOTTOM: i32 = 114;
const STEEL: Ink = [57, 84, 101];
const COPPER: Ink = [181, 81, 54];
const SPRUCE: Ink = [27, 83, 84];

struct View(Vec<u8>);

impl View {
    // Coordinates are signed so the whole platform can enter or leave on
    // either side. Never wrap an offscreen piece back onto the other edge.
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, [r, g, b]: Ink) {
        let left = x.max(0);
        let right = (x + w).min(WIDTH);
        if left >= right {
            return;
        }
        for row in y.max(0)..(y + h).min(BOTTOM) {
            let start = ((row * WIDTH + left) * 4) as usize;
            let end = ((row * WIDTH + right) * 4) as usize;
            for pixel in self.0[start..end].as_chunks_mut::<4>().0 {
                pixel.copy_from_slice(&[r, g, b, 255]);
            }
        }
    }

    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        self.rect(x, y, 1, 1, ink);
    }

    fn pine(&mut self, x: i32, foot: i32, h: i32, ink: Ink) {
        self.rect(x, foot - h, 1, h, ink);
        for row in 1..h - 1 {
            let half = (row / 5 + (row % 5) / 3).min(6);
            self.rect(x - half, foot - h + row, 2 * half + 1, 1, ink);
        }
    }

    fn skyline(&mut self, x: i32, stop: usize) {
        if stop == 3 {
            // The taller blocks and stepped crowns of the capital.
            for (dx, width, roof) in [
                (-77, 20, 29),
                (-59, 9, 21),
                (-49, 12, 28),
                (-30, 21, 25),
                (-12, 11, 13),
                (2, 16, 18),
                (22, 16, 27),
                (44, 10, 16),
                (57, 19, 28),
            ] {
                let left = x + dx;
                self.rect(left, roof, width, 47 - roof, [86, 122, 144]);
                self.rect(left, roof, 3, 47 - roof, [134, 154, 165]);
                self.rect(left + 2, roof - 2, width - 4, 2, [86, 122, 144]);
                for col in (left + 4..left + width - 1).step_by(3) {
                    for y in (roof + 2..45).step_by(4) {
                        self.rect(col, y, 1, 2, [255, 207, 133]);
                    }
                }
            }
        } else {
            // A stand of white pines mirrored in the lake.
            for i in -7_i32..=7 {
                let h = 11 + (i * i + 17 * i).rem_euclid(13);
                self.pine(x + 7 * i, 47, h, [50, 108, 109]);
                self.rect(x + 7 * i - 2, 47, 4, h / 3, [75, 144, 147]);
            }
        }
    }

    fn landscape(&mut self, travel: f32, station_x: &[f32; 5], position: [f32; 3]) {
        let [east, south, height] = position;
        for (y, h, ink) in [
            (0, 10, [90, 169, 193]),
            (10, 8, [121, 193, 202]),
            (18, 7, [163, 213, 209]),
            (25, 7, [245, 213, 166]),
            (32, 15, [255, 182, 124]),
            (47, 21, [87, 175, 180]),
            (68, 28, [56, 138, 159]),
            (96, 18, [43, 111, 141]),
        ] {
            self.rect(0, y, WIDTH, h, ink);
        }
        let sun = 117 - (travel * 0.025).round() as i32;
        for (row, r) in [3, 5, 6, 7, 7, 8, 8, 8, 8, 8, 8, 7, 7, 6, 5, 3]
            .into_iter()
            .enumerate()
        {
            self.rect(sun - r, 15 + row as i32, r * 2, 1, CREAM);
        }
        let clouds = (travel * 0.075).round() as i32;
        for i in clouds.div_euclid(72) - 1..=clouds.div_euclid(72) + 2 {
            let x = i * 72 + (i * 31).rem_euclid(20) - clouds;
            let y = 5 + (i * 11).rem_euclid(14);
            self.rect(x, y + 4, 39, 1, CREAM);
            self.rect(x + 5, y + 2, 22, 2, CREAM);
            self.rect(x + 10, y, 9, 2, CREAM);
            self.rect(x + 28, y + 3, 5, 1, CREAM);
            self.rect(x + 43, y + 4, 5, 1, CREAM);
        }
        // Bluffs deepen along the southward turn. Raise the horizon a little
        // on high spans, keeping the rail and the passenger fixed in frame.
        let far = (travel * 0.16).round() as i32;
        let rise = (south * 0.021).sin() * 3. + height * 1.6;
        for x in 0..WIDTH {
            let u = (x + far) as f32;
            let ridge = 31. - rise + 5. * (u * 0.056).sin() + 2. * (u * 0.14).sin();
            let y = ridge.round() as i32;
            self.rect(x, y, 1, 47 - y, [112, 141, 156]);
            self.rect(x, y + 3, 1, 2, [147, 161, 163]);
        }
        let forest = (travel * 0.32).round() as i32;
        for i in forest.div_euclid(4) - 2..=forest.div_euclid(4) + 42 {
            let x = 4 * i - forest;
            let h = 8 + (i * 13 + i * i).rem_euclid(7);
            self.pine(x, 47, h, [58, 118, 126]);
        }
        for (i, station) in station_x.iter().enumerate() {
            let center = 80 + ((station - travel) * 0.48).round() as i32;
            if (-80..240).contains(&center) {
                self.skyline(center, i);
            }
        }
        self.rect(0, 46, WIDTH, 1, [186, 227, 206]);
        let water = (travel * 0.51).round() as i32;
        for i in 0_i32..64 {
            let y = 48 + (i * 19).rem_euclid(66);
            let x = (i * 53 + i * i - water).rem_euclid(180) - 10;
            let ink = if (sun - x).abs() < 10 {
                CREAM
            } else {
                [121, 205, 201]
            };
            self.rect(x, y, 2 + i % 9, 1, ink);
        }
        let bank = (travel * 0.74).round() as i32;
        let crest = (height * 10. + 5. * (east * 0.067).sin()).round() as i32;
        for i in bank.div_euclid(8) - 1..=bank.div_euclid(8) + 21 {
            let x = 8 * i - bank;
            let y = 101 + crest + (13. * (i as f32 * 0.23).sin()) as i32;
            self.rect(x - 4, y, 8, 40, SPRUCE);
            self.pine(x, y + 3, 16 + (i * 19).rem_euclid(22), SPRUCE);
        }
    }

    fn dusk(&mut self, travel: f32) {
        // Light the lamp globes, signs and upper windows after sundown.
        for pixel in self.0[..(WIDTH * BOTTOM * 4) as usize]
            .as_chunks_mut::<4>()
            .0
        {
            if pixel[..3] != GOLD && pixel[..3] != CREAM && pixel[..3] != [255, 207, 133] {
                pixel[0] = 10 + pixel[0] / 3;
                pixel[1] = 6 + pixel[1] / 3;
                pixel[2] = 20 + pixel[2] / 2;
            }
        }
        let sky = (travel * 0.025).round() as i32;
        for i in 0_i32..22 {
            self.dot((i * 67 - sky).rem_euclid(160), 1 + i * 7 % 15, CREAM);
        }
    }

    fn depot(&mut self, x: i32, stop: usize) {
        let roof = [SPRUCE, COPPER, STEEL, [41, 109, 101], [144, 66, 56]][stop];
        // Different rooflines remain visible above the shared canopy.
        if stop == 3 {
            // Union Depot's clock tower.
            self.rect(x - 9, 6, 18, 14, NIGHT);
            self.rect(x - 8, 7, 16, 12, COPPER);
            for row in 0..6 {
                self.rect(x - 2 * row, 1 + row, 4 * row + 1, 1, roof);
            }
            self.rect(x - 4, 9, 9, 7, CREAM);
            self.rect(x - 3, 8, 7, 9, CREAM);
            self.rect(x, 9, 1, 4, NIGHT);
            self.rect(x, 12, 3, 1, NIGHT);
        } else if stop == 1 {
            // A trackside water tank at the junction.
            self.rect(x - 52, 6, 18, 13, NIGHT);
            for post in -51..-35 {
                self.rect(
                    x + post,
                    7,
                    1,
                    10,
                    if post % 4 == 0 { STEEL } else { COPPER },
                );
            }
            self.rect(x - 54, 5, 22, 2, NIGHT);
            self.rect(x - 52, 4, 18, 1, STEEL);
            self.rect(x - 48, 3, 10, 1, STEEL);
            self.rect(x - 52, 11, 18, 1, GOLD);
        } else {
            let chimneys: &[i32] = match stop {
                0 => &[-39],
                2 => &[-35, 29],
                _ => &[30],
            };
            for &dx in chimneys {
                self.rect(x + dx, 9, 7, 8, COPPER);
                self.rect(x + dx, 9, 2, 8, GOLD);
                self.rect(x + dx - 1, 8, 9, 2, NIGHT);
            }
        }
        self.rect(x - 60, 30, 120, 56, COPPER);
        for i in 0..10 {
            let post = x - 60 + 12 * i;
            self.rect(post, 34, 10, 30, NIGHT);
            self.rect(post + 1, 35, 8, 21, [203, 134, 79]);
            self.rect(post + 1, 35, 8, 5, GOLD);
            self.rect(post + 4, 35, 1, 20, STEEL);
            self.rect(post, 40, 10, 1, NIGHT);
        }
        for row in 0..11 {
            let half = 46 + 2 * row;
            self.rect(x - half, 16 + row, half * 2, 1, roof);
            if row % 4 == 0 {
                self.rect(x - half, 16 + row, half * 2, 1, NIGHT);
            }
        }
        for dx in [-64, -49, 49, 64] {
            self.rect(x + dx - 2, 32, 5, 54, NIGHT);
            self.rect(x + dx - 1, 32, 1, 54, GOLD);
            for row in 0..8 {
                self.rect(x + dx - 9 + row, 33 + row, 19 - row * 2, 1, STEEL);
            }
            self.rect(x + dx - 3, 41, 7, 7, NIGHT);
            self.rect(x + dx - 2, 42, 5, 5, GOLD);
            self.rect(x + dx - 1, 42, 3, 4, CREAM);
        }
        self.rect(x - 85, 26, 170, 8, NIGHT);
        self.rect(x - 83, 27, 166, 3, roof);
        self.rect(x - 84, 30, 168, 1, GOLD);
        let name = STOPS[stop].1;
        let half = 3 * name.len() as i32;
        self.rect(x - half - 6, 22, 2 * half + 12, 16, NIGHT);
        self.rect(x - half - 5, 23, 2 * half + 10, 14, GOLD);
        self.rect(x - half - 4, 24, 2 * half + 8, 12, NIGHT);
        for (i, letter) in name.bytes().enumerate() {
            for (row, bits) in northstar_journal::glyph(letter).into_iter().enumerate() {
                for column in 0..5 {
                    if bits & (16 >> column) != 0 {
                        self.dot(x - half + i as i32 * 6 + column, 26 + row as i32, CREAM);
                    }
                }
            }
        }
        // Leave the edge of the cut visible beyond the platform ends.
        self.rect(x - 72, 95, 144, 19, STEEL);
        self.rect(x - 72, 95, 144, 3, CREAM);
        self.rect(x - 72, 98, 144, 2, GOLD);
        for i in -4..=4 {
            let left = x + i * 16 - 7;
            self.rect(left, 101, 15, 8, [156, 144, 127]);
            self.rect(left, 101, 15, 1, [220, 196, 158]);
            self.rect(left, 112, 15, 2, [156, 144, 127]);
        }
    }

    fn coach(
        &mut self,
        base: &MagnetTrainBase,
        direction: i16,
        player: Option<(&[u8], bool)>,
        travel: f32,
    ) {
        // The end caps are drawn against a track in the native tilemap.
        // Follow the stepped contour instead of carrying a moving rectangle
        // of background. Trim two repeated centre panes to show both noses.
        const EDGE: [i32; 32] = [
            23, 19, 17, 15, 12, 11, 9, 8, 5, 4, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2,
            3, 8, 13, 16, 16,
        ];
        let angle = travel / 3.;
        for x in [28, 60, 100, 132] {
            self.rect(x - 5, 80, 10, 5, NIGHT);
            self.rect(x - 3, 81, 6, 5, NIGHT);
            self.rect(x - 2, 82, 4, 2, STEEL);
            self.dot(
                x + (1.5 * angle.cos()).round() as i32,
                83 + angle.sin().round() as i32,
                [145, 159, 155],
            );
        }
        for (y, edge) in EDGE.into_iter().enumerate() {
            for x in edge..144 - edge {
                let sx = if x < 72 { x } else { x + 16 };
                let index = (48 + y) * WIDTH as usize + sx as usize;
                let src = 4 * index;
                let mut ink = [base.rgba[src], base.rgba[src + 1], base.rgba[src + 2]];
                if base.palette_indices[index] == 3 {
                    ink = NIGHT;
                }
                self.dot(x + 8, 50 + y as i32, ink);
            }
        }
        // The teal and gold platform colours continue around the car.
        for x in [32, 106] {
            self.rect(x, 61, 22, 3, SPRUCE);
            self.rect(x, 64, 22, 1, GOLD);
        }
        self.rect(63, 73, 34, 2, GOLD);
        self.rect(63, 75, 34, 2, SPRUCE);
        // Give the passenger a full-height picture window, retaining the
        // original pillars, belt line and roof. Clip the sprite to the glass.
        self.rect(63, 62, 34, 11, NIGHT);
        self.rect(64, 63, 32, 9, STEEL);
        self.rect(64, 64, 32, 7, [137, 206, 210]);
        for x in [69, 91] {
            let reflection = ((travel * 0.046).sin() * 2.).round() as i32;
            for y in 0..7 {
                self.rect(x + reflection - y / 2, 64 + y, 2, 1, CREAM);
            }
        }
        if let Some((sprite, flip)) = player {
            for row in 0..9 {
                for col in 0..16 {
                    let source_col = if flip { 15 - col } else { col };
                    let src = ((row + 2) * 16 + source_col) * 4;
                    if sprite[src + 3] != 0 {
                        self.dot(
                            72 + col as i32,
                            63 + row as i32,
                            [sprite[src], sprite[src + 1], sprite[src + 2]],
                        );
                    }
                }
            }
        }
        for (x, leading) in [(10, direction < 0), (147, direction > 0)] {
            self.rect(x, 69, 3, 2, if leading { GOLD } else { COPPER });
        }
    }
}

fn panorama(distance: f32) -> (View, f32) {
    let stops = std::array::from_fn(glacier_line::station_distance);
    let travel = roadbed::project(distance);
    let station_x = stops.map(roadbed::project);
    let mut view = View(vec![0; 160 * 144 * 4]);
    view.landscape(travel, &station_x, glacier_line::sample(distance));
    view.woodland(travel.round() as i32);
    view.roadbed(travel.round() as i32);
    for (i, x) in station_x.into_iter().enumerate() {
        let center = 80 + x.round() as i32 - travel.round() as i32;
        if (-90..250).contains(&center) {
            view.depot(center, i);
        }
    }
    (view, travel)
}

/// Compose one native frame from the retained trip. The lower 30 pixels
/// belong to the route diagram, which uses the same distance fraction.
pub(super) fn draw(
    base: &MagnetTrainBase,
    animation: &VisibleMagnetTrain,
    player: Option<(&[u8], bool)>,
    from: usize,
    to: usize,
    progress: f32,
) -> Vec<u8> {
    let start = glacier_line::station_distance(from);
    let end = glacier_line::station_distance(to);
    let (mut view, travel) = panorama(start * (1. - progress) + end * progress);
    // The native roof's lightest shade is cool violet in the night bank.
    let roof = 4 * (50 * WIDTH as usize + 80);
    if base.rgba[roof + 2] > base.rgba[roof + 1] {
        view.dusk(travel);
    }
    view.coach(base, animation.direction, player, travel);
    view.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rail_continues_between_every_pair_of_platforms() {
        let stations: [f32; 5] = std::array::from_fn(glacier_line::station_distance);
        for [a, b] in stations.array_windows::<2>() {
            for (start, end) in [(*a, *b), (*b, *a)] {
                for step in 0..=16 {
                    let distance = start + (end - start) * step as f32 / 16.;
                    let (view, _) = panorama(distance);
                    let row = |y: usize| &view.0[y * 640..(y + 1) * 640];
                    // Both terminal buffers are outside the car. All four
                    // wheelsets stay on an unbroken rail right up to them.
                    assert!(
                        row(86)[8 * 4..152 * 4]
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .all(|pixel| pixel[..3] == CREAM)
                    );
                    assert!(view.0[114 * 640..].iter().all(|&byte| byte == 0));
                    if matches!(step, 0 | 8 | 16) {
                        assert_eq!(row(98)[320..323] == GOLD, step != 8);
                    }
                }
            }
        }
    }
}
