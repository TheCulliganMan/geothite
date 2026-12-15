//! Draw on a 48×32 grid. Large cels span four HORN objects. Small cels sample
//! the same outlines at half size, before inking the final one-pixel contour.

pub(super) type Point = (i32, i32);

pub(super) struct Drawing {
    ink: [[u8; 48]; 32],
}

impl Drawing {
    pub(super) fn new() -> Self {
        Self { ink: [[0; 48]; 32] }
    }

    fn dot(&mut self, (x, y): Point, color: u8) {
        if let Some(p) = self
            .ink
            .get_mut((y + 16) as usize)
            .and_then(|r| r.get_mut((x + 24) as usize))
        {
            *p = color;
        }
    }

    pub(super) fn oval(&mut self, (cx, cy): Point, (w, h): Point, color: u8) {
        for y in -h..=h {
            for x in -w..=w {
                if x * x * h * h + y * y * w * w <= w * w * h * h {
                    self.dot((cx + x, cy + y), color);
                }
            }
        }
    }

    pub(super) fn line(&mut self, (x, y): Point, (u, v): Point, radius: i32, color: u8) {
        let steps = (x - u).abs().max((y - v).abs()).max(1);
        for i in 0..=steps {
            let p = (x + (u - x) * i / steps, y + (v - y) * i / steps);
            self.oval(p, (radius, radius), color);
        }
    }

    pub(super) fn stroke(&mut self, path: &[Point], width: i32, color: u8) {
        for ends in path.windows(2) {
            self.line(ends[0], ends[1], width, color);
        }
    }

    pub(super) fn polygon(&mut self, points: &[Point], color: u8) {
        let mut cuts = Vec::new();
        for y in -16..16 {
            cuts.clear();
            let mut a = points[points.len() - 1];
            for &b in points {
                if (a.1 <= y) != (b.1 <= y) {
                    cuts.push(a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1));
                }
                a = b;
            }
            cuts.sort_unstable();
            for pair in cuts.chunks_exact(2) {
                self.line((pair[0], y), (pair[1], y), 0, color);
            }
        }
    }

    // Dark edge, midtone body, hard highlight. Keep the silhouette legible
    // against the white field as well as patterned creature portraits.
    pub(super) fn jewel(&mut self, (x, y): Point, (a, b): Point) {
        self.oval((x, y), (a, b), 2);
        self.oval(
            (x - a / 4, y - b / 3),
            ((a * 2 / 3).max(1), (b / 2).max(1)),
            1,
        );
        if a >= 6 {
            self.line((x - a / 2, y - b / 2), (x - a / 4, y - b * 2 / 3), 1, 1);
        }
    }

    pub(super) fn star(&mut self, (x, y): Point, a: i32, b: i32) {
        let dx = (a / 4).max(2);
        let dy = (b / 4).max(2);
        self.polygon(
            &[
                (x - a, y),
                (x - dx, y - dy),
                (x, y - b),
                (x + dx, y - dy),
                (x + a, y),
                (x + dx, y + dy),
                (x, y + b),
                (x - dx, y + dy),
            ],
            2,
        );
        self.line((x - a / 2, y), (x + a / 2, y), 0, 1);
        self.line((x, y - b * 2 / 3), (x, y + b * 2 / 3), 1, 1);
    }

    pub(super) fn tiles(&self, large: bool) -> Vec<[u8; 384]> {
        let scale = if large { 1 } else { 2 };
        let (width, height) = (48 / scale, 32 / scale);
        let mut out = vec![[0; 384]; if large { 4 } else { 1 }];
        let sample = |x: usize, y: usize| {
            if x >= width || y >= height {
                return 0;
            }
            let (x, y) = (x * scale, y * scale);
            let ink = self.ink[y][x];
            if ink != 0 || large {
                return ink;
            }
            // Retain one-pixel lines when reducing a drawing.
            [
                self.ink[y + 1][x],
                self.ink[y][x + 1],
                self.ink[y + 1][x + 1],
            ]
            .into_iter()
            .find(|i| *i != 0)
            .unwrap_or(0)
        };
        for y in 0..height {
            for x in 0..width {
                let mut ink = sample(x, y);
                if ink == 0
                    && [
                        sample(x.wrapping_sub(1), y),
                        sample(x + 1, y),
                        sample(x, y.wrapping_sub(1)),
                        sample(x, y + 1),
                    ]
                    .iter()
                    .any(|&i| i != 0)
                {
                    ink = 3;
                }
                out[y / 16 * 2 + x / 24][y % 16 * 24 + x % 24] = ink;
            }
        }
        out
    }
}
