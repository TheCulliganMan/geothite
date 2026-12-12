//! Cross roofs end inside the front pitch. Their ridges stop short of the
//! parent ridge so the original chimney and the rooftop landmarks stay clear.

use super::{Form, GLASS, Home, IRON, Paint, Structure, pane};

impl Home {
    pub(super) fn loft(self, house: &mut Structure<'_>) {
        let middle = self.width * 0.5;
        let (x, half) = match self.form {
            Form::Bay => {
                let x = self.free_span().map_or(middle, |[a, b]| (a + b) * 0.5);
                (x, 2.1_f32.min(x.min(self.width - x) - 0.17))
            }
            Form::Bungalow => (middle, (middle - 0.28).min(2.96)),
            Form::Boathouse => (middle, (middle - 0.24).min(3.36)),
            Form::Cabin => {
                let [a, b] = self.entry;
                let half = (middle - 0.19).min(2.51);
                let x = ((a + b) * 0.5).clamp(half + 0.14, self.width - half - 0.14);
                (x, half)
            }
        };
        let h = self.eave;
        let peak = h + self.rise * 0.91;
        // At 47% of the lot depth the parent pitch has reached 94% of
        // its rise. Bury each roof's far edge there to form a clean valley.
        let rear = self.depth * 0.47;
        let edge = match self.form {
            Form::Bungalow => h + 1.48,
            Form::Boathouse => h + 0.49,
            _ => h + 0.32,
        };
        let a = x - half;
        let b = x + half;
        let profile: &[[f32; 2]] = match self.form {
            Form::Bungalow => &[[a, edge], [b, edge]],
            // A gambrel has a second, shallower pitch above its break.
            Form::Boathouse => &[
                [a, edge],
                [x - half * 0.69, h + self.rise * 0.68],
                [x - 0.08, peak],
                [x + 0.08, peak],
                [x + half * 0.69, h + self.rise * 0.68],
                [b, edge],
            ],
            _ => &[[a, edge], [x - 0.06, peak], [x + 0.06, peak], [b, edge]],
        };
        for pair in profile.windows(2) {
            let [[l, low], [r, high]] = [pair[0], pair[1]];
            let back = |y| if self.form == Form::Bungalow { peak } else { y };
            let top = [
                [l, low, 0.03],
                [r, high, 0.03],
                [r, back(high), rear],
                [l, back(low), rear],
            ];
            house.panel(top, self.roof);
            house.panel(
                [[l, h, 0.31], [r, h, 0.31], [r, high, 0.31], [l, low, 0.31]],
                self.siding,
            );
            for (offset, depth, color) in [(0.22, 0.08, IRON), (0.15, 0.03, self.trim)] {
                house.panel(
                    [
                        [l, low - offset, depth],
                        [r, high - offset, depth],
                        [r, high, depth],
                        [l, low, depth],
                    ],
                    color,
                );
            }
            // Raised standing seams follow each roof plane down to the valley.
            if r - l > 0.32 {
                let count = ((r - l) / 0.58).ceil() as usize;
                for i in 1..count {
                    let point = |t: f32, far| {
                        let y = low + (high - low) * t;
                        let z = if far { rear } else { 0.035 };
                        [l + (r - l) * t, (if far { back(y) } else { y }) + 0.022, z]
                    };
                    let t = i as f32 / count as f32;
                    let u = t + 0.042 / (r - l);
                    house.panel(
                        [
                            point(t, false),
                            point(u, false),
                            point(u, true),
                            point(t, true),
                        ],
                        self.roof.map(|c| c * 0.69),
                    );
                }
            }
        }
        let tail = if self.form == Form::Bungalow {
            peak
        } else {
            edge
        };
        // The shed roof begins ahead of its cheek walls. Interpolate the
        // height where the wall meets the slope to close the side profile.
        let cheek = edge + (tail - edge) * (0.31 - 0.03) / (rear - 0.03);
        for x in [a, b] {
            let mut points = [
                [x, h, 0.31],
                [x, h, rear],
                [x, tail, rear],
                [x, cheek, 0.31],
            ];
            if x == a {
                points.reverse();
            }
            house.panel(points, self.siding);
        }
        house.block(
            [a - 0.09, b + 0.09],
            [h - 0.036, h + 0.12],
            [0.044, 0.38],
            self.trim,
        );
        match self.form {
            Form::Bay => self.roundel(house, x),
            Form::Bungalow => self.casement(house, x, half - 0.29, 1.19, 5),
            Form::Boathouse => {
                self.casement(house, x, half * 0.46, 1.49, 3);
                for side in [-1., 1.] {
                    let x = x + side * half * 0.575;
                    house.block(
                        [x - 0.067, x + 0.067],
                        [h + 0.11, h + 1.63],
                        [0.19, 0.33],
                        self.trim,
                    );
                }
            }
            Form::Cabin => {
                self.casement(house, x, half * 0.34, 1.35, 2);
                house.block(
                    [x - 0.089, x + 0.089],
                    [h + 1.37, peak - 0.12],
                    [0.17, 0.32],
                    self.trim,
                );
            }
        }
    }

    fn casement(self, house: &mut Structure<'_>, x: f32, half: f32, head: f32, panes: usize) {
        let lo = self.eave + 0.29;
        let hi = self.eave + head;
        let a = x - half;
        let b = x + half;
        house.block(
            [a - 0.1, b + 0.1],
            [lo - 0.09, hi + 0.077],
            [0.216, 0.34],
            IRON,
        );
        pane(
            house,
            [[a, lo, 0.21], [b, lo, 0.21], [b, hi, 0.21], [a, hi, 0.21]],
        );
        house.block(
            [a - 0.15, b + 0.15],
            [lo - 0.12, lo + 0.038],
            [0.09, 0.29],
            self.trim,
        );
        for i in 0..=panes {
            let center = a + (b - a) * i as f32 / panes as f32;
            house.block(
                [center - 0.045, center + 0.045],
                [lo, hi + 0.055],
                [0.15, 0.23],
                self.trim,
            );
        }
        house.block([a, b], [hi - 0.31, hi - 0.244], [0.163, 0.235], self.trim);
    }

    fn roundel(self, house: &mut Structure<'_>, x: f32) {
        let y = self.eave + 1.01;
        let octagon = |house: &mut Structure<'_>, r: f32, d, color: Paint| {
            let l = x - r;
            let u = x + r;
            let k = r * 0.415;
            let mid = [[l, y - k, d], [u, y - k, d], [u, y + k, d], [l, y + k, d]];
            if color == GLASS {
                pane(house, mid);
            } else {
                house.panel(mid, color);
            }
            house.panel(
                [[x - k, y - r, d], [x + k, y - r, d], mid[1], mid[0]],
                color,
            );
            house.panel(
                [mid[3], mid[2], [x + k, y + r, d], [x - k, y + r, d]],
                color,
            );
        };
        octagon(house, 0.69, 0.26, IRON);
        octagon(house, 0.62, 0.22, self.trim);
        octagon(house, 0.48, 0.18, GLASS);
        house.block(
            [x - 0.045, x + 0.045],
            [y - 0.5, y + 0.5],
            [0.13, 0.23],
            self.trim,
        );
        house.block(
            [x - 0.5, x + 0.5],
            [y - 0.045, y + 0.045],
            [0.12, 0.2],
            self.trim,
        );
    }
}
