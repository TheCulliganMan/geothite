//! Porch roofs bear on independent front posts. A short drawing can use
//! the entire wall height for the doorway, so its porch meets the main
//! eave directly instead of introducing a second lintel across the door.

use super::{Form, Home, IRON, Structure};

impl Home {
    pub(super) fn entry_roof(self, house: &mut Structure<'_>, broad: bool) {
        let [l, r] = self.entry;
        let wall = self.eave - 0.2;
        let sheltered = self.opening + 1.12 < wall;
        let span = if broad {
            [0.057, self.width - 0.057]
        } else {
            [(l - 0.36).max(0.04), (r + 0.36).min(self.width - 0.04)]
        };
        let seat = if sheltered {
            let (top, rise, crown) = match self.form {
                Form::Bay => (3.04, 0.34, 0.46),
                Form::Bungalow => (3.19, 0.54, 0.),
                Form::Boathouse => (3.07, 0.61, 0.),
                Form::Cabin => (3.16, 0.43, 0.42),
            };
            self.shelter(house, span, top, rise, crown);
            top - 0.15
        } else {
            house.block(
                span,
                [wall + 0.002, wall + 0.15],
                [0.008, self.back],
                self.trim,
            );
            wall
        };

        // A pair of narrow jamb posts frames a recessed opening. On a
        // longer veranda the outer end posts carry the same continuous beam.
        let inner = if broad { 0.37 } else { 0.21 };
        for (u, sign) in [(l - inner, -1.), (r + inner, 1.)] {
            if u < 0.18 || u > self.width - 0.18 {
                continue;
            }
            self.post(house, u, seat, broad);
            if broad {
                let outer = if sign < 0. { 0.36 } else { self.width - 0.36 };
                if (outer - u).abs() > 1.06 {
                    self.post(house, outer, seat, true);
                }
                if self.form == Form::Cabin {
                    for (base, dir) in [(u, sign), (outer, -sign)] {
                        if (outer - u).abs() < 1.61 {
                            continue;
                        }
                        let tip = base + dir * 0.68;
                        let mut knee = [
                            [base, seat - 0.89, 0.086],
                            [tip, seat - 0.17, 0.086],
                            [tip, seat + 0.025, 0.086],
                            [base, seat - 0.67, 0.086],
                        ];
                        if dir < 0. {
                            knee.reverse();
                        }
                        house.panel(knee, self.trim);
                    }
                }
            }
            // Tie each post back to the facade, leaving the opening and
            // its two wall lanterns free even when the door is doubled.
            let half = if broad { 0.124 } else { 0.096 };
            house.block(
                [u - half, u + half],
                [seat - 0.2, seat + 0.035],
                [0.125, self.back],
                self.siding,
            );
        }
    }

    fn post(self, house: &mut Structure<'_>, x: f32, top: f32, broad: bool) {
        let base = if broad { 0.232 } else { 0.146 };
        let knee = match self.form {
            Form::Bungalow => 1.12,
            Form::Cabin => 0.61,
            _ => 0.47,
        };
        house.block([x - base, x + base], [0., knee], [0.061, 0.42], IRON);
        house.block(
            [x - base - 0.032, x + base + 0.032],
            [knee - 0.04, knee + 0.118],
            [0.026, 0.46],
            self.trim,
        );
        let bottom = base * 0.81;
        let shaft = match self.form {
            Form::Bungalow => 0.106,
            Form::Bay => 0.074,
            _ => bottom,
        };
        let corners = |y, r: f32| {
            [
                [x - r, y, 0.24 - r],
                [x + r, y, 0.24 - r],
                [x + r, y, 0.24 + r],
                [x - r, y, 0.24 + r],
            ]
        };
        let bottom = corners(knee + 0.09, bottom);
        let head = corners(top, shaft);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let color = if self.form == Form::Bay {
                self.trim
            } else {
                self.siding
            };
            house.panel([bottom[i], bottom[j], head[j], head[i]], color);
        }
        house.block(
            [x - base, x + base],
            [top - 0.17, top + 0.011],
            [0.048, 0.42],
            self.trim,
        );
    }

    // A pitched center over the entry meets a sloping shed roof on either
    // side. Each panel has parallel eaves and is closed below by its fascia.
    pub(super) fn shelter(
        self,
        house: &mut Structure<'_>,
        [a, b]: [f32; 2],
        seat: f32,
        rise: f32,
        crown: f32,
    ) {
        let front = 0.024;
        let rear = self.back + 0.012;
        let entry = (self.entry[0] + self.entry[1]) * 0.5;
        let center = if self.form == Form::Cabin {
            entry.clamp(a + 1.41, b - 1.41)
        } else {
            (a + b) * 0.5
        };
        let half = 1.36_f32.min((b - a) * 0.44);
        let profile: &[[f32; 2]] = if crown > 0. {
            &[
                [a, seat],
                [center - half, seat],
                [center - 0.048, seat + crown],
                [center + 0.048, seat + crown],
                [center + half, seat],
                [b, seat],
            ]
        } else {
            &[[a, seat], [b, seat]]
        };
        house.block(
            [a, b],
            [seat - 0.193, seat - 0.021],
            [0.053, rear],
            self.siding,
        );
        for points in profile.windows(2) {
            let [[l, low], [r, high]] = [points[0], points[1]];
            house.panel(
                [
                    [l, low, front],
                    [r, high, front],
                    [r, high + rise, rear],
                    [l, low + rise, rear],
                ],
                self.roof,
            );
            house.panel(
                [
                    [l, seat - 0.089, 0.051],
                    [r, seat - 0.089, 0.051],
                    [r, high, 0.051],
                    [l, low, 0.051],
                ],
                self.siding,
            );
            house.panel(
                [
                    [l, low - 0.114, front],
                    [r, high - 0.114, front],
                    [r, high, front],
                    [l, low, front],
                ],
                self.trim,
            );
        }
        for edge in [a, b] {
            let mut cheek = [
                [edge, seat - 0.02, front],
                [edge, seat - 0.02, rear],
                [edge, seat + rise, rear],
                [edge, seat, front],
            ];
            if edge == a {
                cheek.reverse();
            }
            house.panel(cheek, self.siding);
        }
    }
}
