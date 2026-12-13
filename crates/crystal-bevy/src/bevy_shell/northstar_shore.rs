//! Faceted basalt and spruce on the opening's three riverbanks. The distant
//! sky, island lights, ripples and reeds stay in the native scene compositor.
//! Each bank is authored from back to front, with the near cap drawn last.

use image::{Rgba, RgbaImage};

use super::keepsakes_lake;

type Ink = Rgba<u8>;
type Point = [f32; 2];

const ROCK: [Ink; 3] = [
    Rgba([20, 40, 65, 255]),
    Rgba([33, 62, 88, 255]),
    Rgba([62, 102, 125, 255]),
];
const SPRUCE: [Ink; 3] = [
    Rgba([11, 31, 51, 255]),
    Rgba([26, 95, 95, 255]),
    Rgba([60, 142, 138, 255]),
];
const DAWN: [Ink; 3] = [
    Rgba([34, 40, 67, 255]),
    Rgba([81, 65, 86, 255]),
    Rgba([152, 94, 94, 255]),
];

struct Bank<'a> {
    out: &'a mut RgbaImage,
    pan: f32,
    baseline: f32,
}

impl Bank<'_> {
    fn project(&self, [x, y, z]: [f32; 3]) -> Point {
        let perspective = 112.0 / (112.0 + z);
        [
            80.0 + (x - self.pan) * perspective,
            self.baseline - 18.0 + (18.0 - y) * perspective,
        ]
    }

    fn facet(&mut self, [a, b, c, d]: [Point; 4], color: Ink) {
        let start = a[1].min(b[1]).min(c[1]).min(d[1]).floor().max(0.0) as u32;
        let end = a[1].max(b[1]).max(c[1]).max(d[1]).ceil().min(144.0) as u32;
        for y in start..end {
            let scan = y as f32 + 0.5;
            let mut left = 160.0_f32;
            let mut right = 0.0_f32;
            for (u, v) in [(a, b), (b, c), (c, d), (d, a)] {
                if (u[1] > scan) != (v[1] > scan) {
                    let x = u[0] + (v[0] - u[0]) * (scan - u[1]) / (v[1] - u[1]);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            for x in left.round().max(0.0) as u32..right.round().min(160.0) as u32 {
                self.out.put_pixel(x, y, color);
            }
        }
    }

    /// Top and bottom rings share a vertical axis. For the side banks,
    /// always place the light-catching face toward the open water.
    fn taper(&mut self, [x, y, z]: [f32; 3], height: f32, radius: f32, cap: f32, inks: [Ink; 3]) {
        let ring = |h: f32, r: f32| {
            [
                self.project([x - r, h, z]),
                self.project([x, h, z + 0.55 * r]),
                self.project([x + r, h, z]),
                self.project([x, h, z - 0.55 * r]),
            ]
        };
        let [a, _, b, c] = ring(y, radius);
        let top = ring(y + height, cap);
        let [d, _, e, f] = top;
        let lit = usize::from(x > self.pan);
        self.facet([a, c, f, d], inks[lit]);
        self.facet([c, b, e, f], inks[1 - lit]);
        if cap > 0.0 && y + height < 18.0 {
            self.facet(top, inks[2]);
        }
    }

    fn spruce(&mut self, [x, y, z]: [f32; 3], h: f32, inks: [Ink; 3]) {
        self.taper([x, y, z], h * 0.3, 1.3, 0.7, inks);
        for tier in 0..3 {
            let t = tier as f32;
            let radius = h * (0.25 - 0.058 * t);
            let mut light = inks;
            for face in &mut light[..2] {
                for c in &mut face.0[..3] {
                    *c = c.saturating_add(tier * 6);
                }
            }
            self.taper(
                [x, y + h * (0.14 + t * 0.22), z],
                0.42 * h,
                radius,
                0.0,
                light,
            );
        }
    }
}

pub(super) fn falls(out: &mut RgbaImage, frame: u32) {
    let angle = frame as f32 * std::f32::consts::TAU / 480.0;
    aurora(out, angle);
    // The distant spruce trunks project to row 114. Join them to the dark
    // bank before reflecting it in the water between the two falls.
    for y in 112..122 {
        keepsakes_lake::bar(out, 0, y, 160, ROCK[0]);
    }
    let mut bank = Bank {
        out,
        pan: angle.sin() * 1.2,
        baseline: 120.0,
    };
    for i in 0..23 {
        let x = (i * 10 - 110) as f32;
        let h = 17.0 + (i * 11 % 19) as f32;
        bank.spruce([x, 0.0, 54.0], h, ROCK);
    }
    for (x, h) in [(-70.0, 36.0), (68.0, 50.0)] {
        bank.taper([x, 0.0, 0.0], h, 15.0, 10.0, ROCK);
        bank.spruce([x + x.signum() * 6.0, h, 0.0], 20.0, SPRUCE);
        bank.taper([x * 0.88, 0.0, -4.0], h * 0.51, 11.0, 7.0, ROCK);
        bank.spruce([x * 0.88, h * 0.51, -4.0], 14.0, SPRUCE);
        bank.taper([x, 0.0, -10.0], 9.0, 16.0, 10.0, ROCK);
    }
    for y in 122..133 {
        let drift = ((y as f32 * 7.0 + angle * 4.0).sin() * 3.0) as i32;
        for x in 0..160 {
            let source = (x + drift).clamp(0, 159) as u32;
            let [r, g, b, _] = out.get_pixel(source, 121 - (y - 122) * 3).0;
            let reflection = Rgba([r / 2 + 8, g / 2 + 12, b / 2 + 26, 255]);
            out.put_pixel(x as u32, y, reflection);
        }
    }
}

/// Two moving bands of polar light, behind the flag star and lettering.
/// The low arc over the lake brightens toward the horizon.
fn aurora(out: &mut RgbaImage, angle: f32) {
    for x in 0..160 {
        let u = x as f32 / 160.0;
        let high = 57.0 + 15.0 * (u * 8.0 + angle.sin() * 0.6).sin();
        let low = 71.0 + 14.0 * (u * 6.0 + 2.0 + angle.cos() * 0.9).sin();
        let rays = 0.84 + 0.16 * (u * 141.0 + angle * 2.0).sin();
        for y in 0..122 {
            let pixel = out.get_pixel_mut(x, y);
            if !matches!(pixel.0, [16, 32, 57, _] | [30, 62, 82, _]) {
                continue;
            }
            let altitude = y as f32;
            let band = |edge: f32| {
                let distance = edge - altitude;
                let t = if distance > 0.0 {
                    1.0 - distance / 37.0
                } else {
                    1.0 + distance / 6.0
                };
                t.max(0.0).powi(2) * rays
            };
            let violet = band(high);
            let green = band(low);
            // Carry the film's last strip of sunset down to the far treeline.
            let glow = (altitude / 97.0).min(1.0).powi(5);
            let night = 0.5 + altitude / 255.0;
            *pixel = Rgba([
                (f32::from(pixel[0]) * night + 58.0 * violet + 147.0 * glow) as u8,
                (f32::from(pixel[1]) * night + 93.0 * green + 47.0 * glow) as u8,
                (f32::from(pixel[2]) * night + 83.0 * violet + 49.0 * green + 66.0 * glow) as u8,
                255,
            ]);
        }
    }
    for i in 0..36 {
        let x = (i * 71 + 9) % 160;
        let y = (i * i * 13 + 3 * i + 11) % 57;
        if !(22..=137).contains(&x) || !(4..=42).contains(&y) {
            let glint = 0.5 + 0.5 * (angle * 2.0 + i as f32).cos();
            let color = Rgba([
                62,
                (82.0 + 92.0 * glint) as u8,
                (134.0 + 84.0 * glint) as u8,
                255,
            ]);
            out.put_pixel(x, y, color);
        }
    }
}

pub(super) fn shore(out: &mut RgbaImage, tick: i32) {
    let pan = if tick < 156 {
        12.0 - tick as f32 * 0.15
    } else {
        (tick - 890) as f32 * 0.048
    };
    let mut bank = Bank {
        out,
        pan,
        baseline: 88.0,
    };
    for side in [-1.0, 1.0] {
        bank.taper([side * 78.0, 0.0, 4.0], 7.0, 31.0, 25.0, ROCK);
        for (x, h, z) in [
            (75.0, 37.0, 9.0),
            (68.0, 24.0, 5.0),
            (58.0, 15.0, 1.0),
            (71.0, 32.0, -2.0),
        ] {
            bank.spruce([side * x, 7.0, z], h, SPRUCE);
        }
        bank.taper([side * 61.0, 0.0, -12.0], 5.0, 17.0, 11.0, ROCK);
    }
}

// These trees grow from the far bank. Keep their roots above the waterline
// on scanline 72 while the trail and the reeds pass the camera.
pub(super) fn river(out: &mut RgbaImage) {
    let mut bank = Bank {
        out,
        pan: 0.0,
        baseline: 83.0,
    };
    for (index, x) in [
        -224, -191, -170, -54, -32, 1, 150, 175, 312, 348, 480, 537, 562,
    ]
    .into_iter()
    .enumerate()
    {
        let z = 197.0 + (index % 3) as f32 * 12.0;
        if (x as f32 - bank.pan).abs() < 280.0 {
            bank.spruce([x as f32, 0.0, z], 56.0 + (index % 4) as f32 * 19.0, DAWN);
        }
    }
}

/// The welcome is framed from the dock looking toward the cabin. Its
/// backdrop stays still while the player's dialogue printer is running.
pub(super) fn welcome() -> RgbaImage {
    let mut out = RgbaImage::new(160, 144);
    keepsakes_lake::shore(&mut out, 64);
    shore(&mut out, 64);
    let mut dock = Bank {
        out: &mut out,
        pan: 0.0,
        baseline: 91.0,
    };
    for i in 0..14 {
        let z = 39.0 - i as f32 * 9.0;
        let corners = [[-41.0, z], [41.0, z], [41.0, z - 8.5], [-41.0, z - 8.5]];
        dock.facet(
            corners.map(|[x, depth]| dock.project([x, 0.0, depth])),
            DAWN[1 + i % 2],
        );
    }
    for x in [-39.0, 39.0] {
        dock.taper([x, -3.0, 36.0], 15.0, 3.0, 3.0, DAWN);
        dock.taper([x, -6.0, -28.0], 16.0, 3.0, 3.0, DAWN);
    }
    for dy in -2i32..=2 {
        let half = 18 - 3 * dy.abs();
        keepsakes_lake::bar(&mut out, 80 - half, 88 + dy, half * 2, DAWN[0]);
    }
    out
}
