//! Local light and broken reflections sampled from the scene above the floor.
use super::{HEIGHT, Ink, Scene, WIDTH};

impl Scene {
    pub(super) fn glow(&mut self, x: i32, y: i32, radius: i32, ink: Ink) {
        for r in [radius, radius * 2 / 3, radius / 3] {
            for dy in -r..=r {
                let w = (r * r - dy * dy).isqrt();
                self.wash(y + dy, x - w, w * 2 + 1, ink, 5);
            }
        }
    }

    pub(super) fn reflect(&mut self, base: i32, water: bool) {
        let cols = self.columns();
        let stride = cols.end - cols.start;
        let depth = if water { 25 } else { 39 };
        for d in 0..depth {
            let dy = if water { d + d / 2 } else { d };
            let ripple = if water { self.drift(d * 7) } else { 0 };
            let step = if water { 4 } else { 2 };
            let weight = if water { 12 - d / 2 } else { 10 - d / 4 };
            for x in self.repeats(step) {
                let sample = (x + ripple).clamp(cols.start, cols.end - 1);
                let index = (base - 1 - dy) * stride + sample - cols.start;
                let [r, g, b, _] = self.0[index as usize];
                let ink = Ink::from_be_bytes([0, r, g, b]);
                let bright = i32::from(r > 210 && g > 165);
                self.wash(base + d, x, step, ink, weight + bright * weight);
            }
        }
    }

    pub(super) fn interior_light(&mut self, base: i32, shade: Ink, sun: Ink) {
        self.reflect(base, false);
        for y in 0..HEIGHT {
            let distance = (y - base).abs();
            let ambient = if y < base { (9 - y / 3).max(0) } else { (distance / 7).min(11) };
            self.wash(y, 0, WIDTH, shade, ambient + (9 - distance * 2).max(0));
            // Window light breaks across the seams in a few broad oblique bands.
            for (origin, width) in [(19, 15), (43, 4), (94, 23), (121, 6)] {
                let x = origin - y / 3;
                self.wash(y, x, width, sun, if y < base { 3 } else { 5 });
            }
            for (edge, amount) in [(55, 4), (78, 5), (108, 5)] {
                let left = self.columns().start;
                let w = (80 - edge - left + distance / 6).max(0);
                self.wash(y, left, w, shade, amount);
                self.wash(y, WIDTH - left - w, w, shade, amount);
            }
        }
    }

    pub(super) fn lantern(&mut self, x: i32, y: i32, brass: Ink, dark: Ink) {
        self.post(x, 0, 1, y, dark);
        self.glow(x, y, 13, 0xffaa54);
        self.post(x - 3, y - 4, 7, 9, dark);
        self.post(x - 2, y - 3, 5, 6, brass);
        self.post(x - 1, y - 2, 3, 5, 0xffe197);
        self.post(x, y - 2, 1, 4, 0xfff9d0);
        self.span(x - 4, y - 4, 9, brass);
        self.span(x - 2, y + 4, 5, brass);
    }

    pub(super) fn boards(&mut self, y0: i32, plank: Ink, grain: Ink, seam: Ink) {
        self.band(y0, HEIGHT - y0, plank);
        let mut y = y0;
        let mut row = 0;
        while y < HEIGHT {
            let h = 4 + (y - y0) / 6;
            self.band(y, 1, seam);
            self.band(y + 1, 1, grain);
            for x in self.repeats(h * 5) {
                let joint = x + row % 2 * h * 2;
                self.post(joint, y, 1, h, seam);
                self.span(joint + 2, y + 2, 1, seam);
                self.wash(y + 3, joint + h, 2 * h, grain, 14);
                self.wash(y + h - 1, joint + 2 * h, 2 * h, seam, 8);
            }
            y += h;
            row += 1;
        }
    }
}
