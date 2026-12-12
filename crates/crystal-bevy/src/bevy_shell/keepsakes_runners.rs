//! Side-on running cels for the three Northstar starters. Ground travel is
//! measured in trail pixels. The foot tracks use that same unit so a stance
//! moves a paw back exactly one pixel per pixel of camera and body travel.

use image::{Rgba, RgbaImage};

use super::northstar_volume::Model;

mod birchit;
mod kindlit;
mod pouchid;

type Point = (i32, i32);
type Ink = [u8; 3];
const LINE: Ink = [17, 14, 25];
const WHITE: Ink = [255, 252, 230];
const CREAM: Ink = [255, 231, 172];
const GOLD: Ink = [255, 191, 60];
const WIDTH: usize = 52;
const BASE: i32 = 47;

#[derive(Clone, Copy)]
pub(super) enum Runner {
    Pouchid,
    Kindlit,
    Birchit,
}

impl Runner {
    fn cycle(self) -> (i32, i32) {
        // Stride length and last supporting paw before flight.
        match self {
            Self::Pouchid => (32, 10),
            Self::Kindlit => (32, 23),
            Self::Birchit => (22, 11),
        }
    }
}

const AIR: i32 = 48;

#[derive(Clone, Copy)]
pub(super) struct Step {
    runner: Runner,
    phase: i32,
    flight: i32,
}

impl Step {
    /// Distance is zero at the center of the fallen trunk. Between takeoff
    /// and touchdown, use one long bound with its own reach and tuck.
    pub(super) fn at(runner: Runner, distance: i32) -> Self {
        let (stride, push) = runner.cycle();
        let flight = (distance + AIR / 2).clamp(0, AIR);
        let phase = if flight == 0 {
            (distance + AIR / 2 + push).rem_euclid(stride)
        } else if flight == AIR {
            (distance - AIR / 2).rem_euclid(stride)
        } else {
            push + (flight * (stride - push) + AIR / 2) / AIR
        };
        Self {
            runner,
            phase: phase % stride,
            flight,
        }
    }

    fn airborne(self) -> bool {
        (1..AIR).contains(&self.flight)
    }

    fn index(self) -> usize {
        if self.airborne() {
            (self.runner.cycle().0 + self.flight - 1) as usize
        } else {
            self.phase as usize
        }
    }

    fn lift(self) -> i32 {
        let height = match self.runner {
            Runner::Pouchid => 23,
            Runner::Kindlit => 24,
            Runner::Birchit => 29,
        };
        (height * self.flight * (AIR - self.flight) + 288) / 576
    }

    fn draw(self, cel: &mut Cel<'_>) {
        match self.runner {
            Runner::Kindlit => kindlit::draw(cel, self),
            Runner::Birchit => birchit::draw(cel, self),
            Runner::Pouchid => pouchid::draw(cel, self),
        }
    }

    pub(super) fn draw_on(self, out: &mut RgbaImage, x: i32, models: Option<&Runners>) {
        self.draw_lifted(out, x, models, self.lift());
    }

    /// Pick the last supporting footfall near the ridge. The center must be
    /// AIR + push + a whole number of strides so the approach never slips.
    fn at_ridge(runner: Runner, distance: i32) -> Self {
        let center = match runner {
            Runner::Kindlit => 327,
            Runner::Birchit => 323,
            Runner::Pouchid => 314,
        };
        Self::at(runner, distance - center)
    }

    /// The low ice ridge needs a flatter arc than the fallen birch.
    pub(super) fn cross_ridge(
        runner: Runner,
        distance: i32,
        out: &mut RgbaImage,
        x: i32,
        models: Option<&Runners>,
    ) -> i32 {
        let step = Self::at_ridge(runner, distance);
        let height = step.lift() * 3 / 5;
        step.draw_lifted(out, x, models, height);
        height
    }

    fn draw_lifted(self, out: &mut RgbaImage, x: i32, models: Option<&Runners>, lift: i32) {
        if !(-26..=186).contains(&x) {
            return;
        }

        let mut cel = Cel { out, x, y: 120 };
        let (radius, age, toe) = match self.runner {
            Runner::Kindlit => (14, (self.phase - 23).rem_euclid(32), -10),
            Runner::Birchit => (11, (self.phase - 11).rem_euclid(22), -9),
            Runner::Pouchid => (10, (self.phase - 10).rem_euclid(16), -5),
        };
        let r = radius - lift / 4;
        for dx in -r..=r {
            cel.dot(dx, 1, [111, 55, 61]);
            if dx.abs() < r - 3 && lift < 6 {
                cel.dot(dx, 0, [78, 41, 58]);
            }
        }
        if !self.airborne() && (1..=9).contains(&age) {
            let dx = toe - age;
            let dy = -age * (10 - age) / 6;
            cel.dot(dx - 2, dy, CREAM);
            cel.dot(dx, dy + 1, GOLD);
            if age < 6 {
                cel.dot(dx - 1, dy, CREAM);
                cel.dot(dx - 4, dy + 2, WHITE);
            }
        }
        cel.y -= lift;
        if let Some(models) = models {
            let model = &models.poses[self.runner as usize][self.index()];
            // A shallow, fixed profile keeps planted toes still in both views.
            // A deeper turn widens Pouchid's near eye by a pixel on landing.
            let yaw = match self.runner {
                Runner::Pouchid => 0.045,
                Runner::Kindlit | Runner::Birchit => 0.065,
            };
            model.draw(cel.out, x - WIDTH as i32 / 2, cel.y - BASE, yaw);
        } else {
            self.draw(&mut cel);
        }
    }
}

pub(super) struct Runners {
    poses: [Vec<Model>; 3],
}

impl Runners {
    pub(super) fn new() -> Self {
        let poses = [Runner::Pouchid, Runner::Kindlit, Runner::Birchit].map(|runner| {
            let n = runner.cycle().0;
            (0..n + AIR - 1)
                .map(|index| {
                    let distance = if index < n {
                        AIR / 2 + index
                    } else {
                        index - n + 1 - AIR / 2
                    };
                    let step = Step::at(runner, distance);
                    debug_assert_eq!(step.index(), index as usize);
                    let mut pixels = RgbaImage::new(WIDTH as u32, (BASE + 2) as u32);
                    step.draw(&mut Cel {
                        out: &mut pixels,
                        x: WIDTH as i32 / 2,
                        y: BASE,
                    });
                    Model::new(WIDTH, &pixels).with_ink(LINE)
                })
                .collect()
        });
        Self { poses }
    }
}

// Author separate x and y tracks together, rounding only at the pixel grid.
pub(super) fn track(time: i32, keys: &[(i32, i32, i32)]) -> Point {
    for w in keys.windows(2) {
        let [(a, x, y), (b, u, v)] = [w[0], w[1]];
        if time <= b {
            let span = b - a;
            let at = (time - a).max(0);
            let mix = |p: i32, q: i32| (p * (span - at) + q * at + span / 2).div_euclid(span);
            return (mix(x, u), mix(y, v));
        }
    }
    let &(_, x, y) = keys.last().expect("a joint has at least one key");
    (x, y)
}

struct Cel<'a> {
    out: &'a mut RgbaImage,
    x: i32,
    y: i32,
}

impl Cel<'_> {
    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        if let Some(px) = self
            .out
            .get_pixel_mut_checked((x + self.x) as u32, (y + self.y) as u32)
        {
            *px = Rgba([ink[0], ink[1], ink[2], 255]);
        }
    }

    fn stamp(&mut self, x: i32, y: i32, colors: &[Ink], rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, mark) in row.bytes().enumerate() {
                let ink = match mark {
                    b'#' => LINE,
                    b'w' => WHITE,
                    b'+' => CREAM,
                    b'a'..=b'h' => colors[(mark - b'a') as usize],
                    _ => continue,
                };
                self.dot(x + i as i32, y + j as i32, ink);
            }
        }
    }

    fn oval(&mut self, (x, y): Point, rx: i32, ry: i32, color: Ink) {
        for v in -ry..=ry {
            for u in -rx..=rx {
                if (2 * u * (2 * ry + 1)).pow(2) + (2 * v * (2 * rx + 1)).pow(2)
                    <= ((2 * rx + 1) * (2 * ry + 1)).pow(2)
                {
                    self.dot(x + u, y + v, color);
                }
            }
        }
    }

    fn stroke(&mut self, from: Point, to: Point, radius: i32, color: Ink) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let count = dx.abs().max(dy.abs()).max(1);
        for i in 0..=count {
            let x = from.0 + (i * dx + count / 2).div_euclid(count);
            let y = from.1 + (i * dy + count / 2).div_euclid(count);
            self.oval((x, y), radius, radius, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BASE, Cel, Runner, Step, WIDTH};
    use image::{RgbaImage, imageops};

    #[test]
    fn ridge_lead_in_preserves_the_last_trail_footfall() {
        for runner in [Runner::Kindlit, Runner::Pouchid, Runner::Birchit] {
            let (stride, push) = runner.cycle();
            for distance in 36..=400 {
                let step = Step::at_ridge(runner, distance);
                if step.flight == 0 {
                    assert_eq!(step.phase, Step::at(runner, distance).phase);
                } else if step.flight == 1 {
                    assert_eq!(Step::at_ridge(runner, distance - 1).phase, push);
                } else if step.flight == super::AIR {
                    assert_eq!(
                        step.phase,
                        (Step::at_ridge(runner, distance + 1).phase + stride - 1) % stride
                    );
                }
            }
        }
    }

    #[test]
    fn every_pose_fits_the_model_and_clips_at_the_screen_edge() {
        for runner in [Runner::Kindlit, Runner::Pouchid, Runner::Birchit] {
            let (stride, _) = runner.cycle();
            for dx in -24..(24 + stride) {
                let step = Step::at(runner, dx);
                let mut large = RgbaImage::new(80, 64);
                step.draw(&mut Cel {
                    out: &mut large,
                    x: 40,
                    y: 50,
                });
                for (x, y, p) in large.enumerate_pixels() {
                    if p[3] != 0 {
                        assert!(
                            (14..14 + WIDTH as u32).contains(&x)
                                && (50 - BASE as u32..=50).contains(&y),
                            "{x}, {y} on {dx}"
                        );
                    }
                }
                let mut small = RgbaImage::new(24, 20);
                step.draw(&mut Cel {
                    out: &mut small,
                    x: 0,
                    y: 16,
                });
                assert_eq!(small, imageops::crop_imm(&large, 40, 34, 24, 20).to_image());
            }
        }
    }
}
