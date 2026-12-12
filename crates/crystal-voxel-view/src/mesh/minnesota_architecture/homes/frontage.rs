//! A continuous weatherboard wall surrounds the original doorway. The
//! porch, projecting bay or enclosed wing shares its plinth and sill lines.

use super::walls::Wall;
use super::{Form, GLASS, Home, IRON, Structure, pane};

impl Home {
    pub(super) fn frontage(self, house: &mut Structure<'_>) {
        let [left, right] = self.entry;
        let wall = self.eave - 0.2;
        let d = self.back - 0.16;
        let end = self.width - 0.009;
        let broad = matches!(self.form, Form::Cabin | Form::Bungalow);
        let bay = self
            .free_span()
            .map(|[a, b]| ((a + b) * 0.5, ((b - a) * 0.5).min(2.21)));

        // Wrap the cladding into the original corner posts. The substrate
        // covers the old flat window paint, leaving the live doorway visible.
        for [a, b] in [[0.009, left], [right, end]] {
            if b <= a {
                continue;
            }
            house.block(
                [a, b],
                [0., wall],
                [d + 0.112, self.back + 0.065],
                self.siding,
            );
            house.block([a, b], [0., 0.41], [d - 0.041, self.back], IRON);
            house.block([a, b], [0.4, 0.49], [d - 0.063, self.back], self.trim);
            if broad
                && let Some((x, half)) = bay
                && (a..b).contains(&x)
            {
                let lower = if self.form == Form::Cabin { 1.16 } else { 0.78 };
                self.window_bay(
                    house,
                    [a, b],
                    [0.49, wall],
                    [x - half + 0.34, x + half - 0.34],
                    [lower, 2.72],
                    d,
                );
            } else {
                Wall::Street.boards(house, self, [a, b], [0.49, wall], d);
            }
        }
        if wall - self.opening > 0.28 {
            Wall::Street.boards(house, self, [left, right], [self.opening, wall], d);
            house.block(
                [left, right],
                [self.opening + 0.01, self.opening + 0.19],
                [d - 0.119, self.back],
                self.trim,
            );
        }
        for [a, b] in [[0.008, 0.28], [self.width - 0.28, self.width - 0.008]] {
            if b <= left || a >= right {
                house.block(
                    [a, b],
                    [0.485, wall],
                    [d - 0.047, self.back + 0.16],
                    self.trim,
                );
            }
        }
        // Keep the reveal open on all four sides of the live door. The
        // jamb stock ends behind the existing projecting lamp shades.
        for [a, b] in [[left - 0.34, left], [right, right + 0.34]] {
            if a > 0. && b < self.width {
                house.block(
                    [a, b],
                    [0., self.opening.min(wall)],
                    [d - 0.061, self.back + 0.029],
                    self.trim,
                );
            }
        }

        self.entry_roof(house, broad);

        if let Some((center, half)) = bay {
            match self.form {
                Form::Bay => self.bay(house, center, half),
                Form::Cabin | Form::Bungalow => {
                    let [a, b] = [center - half, center + half];
                    house.block([a, b], [0., 0.21], [0.062, self.back], self.siding);
                    if self.form == Form::Cabin {
                        house.block([a, b], [0.91, 1.04], [0.1, 0.28], self.trim);
                        for i in 0..=6 {
                            let u = a + 0.06 + (b - a - 0.12) * i as f32 / 6.;
                            house.block(
                                [u - 0.056, u + 0.056],
                                [0.18, 0.93],
                                [0.134, 0.251],
                                self.siding,
                            );
                        }
                    }
                }
                Form::Boathouse => self.wing(house, center, half),
            }
        }
    }

    fn window_bay(
        self,
        house: &mut Structure<'_>,
        [a, b]: [f32; 2],
        [bottom, top]: [f32; 2],
        [l, r]: [f32; 2],
        [sill, head]: [f32; 2],
        d: f32,
    ) {
        for (span, range) in [
            ([a, b], [bottom, sill]),
            ([a, b], [head, top]),
            ([a, l], [sill, head]),
            ([r, b], [sill, head]),
        ] {
            Wall::Street.boards(house, self, span, range, d);
        }
        Wall::Street.sash(house, self, [l, r], [sill, head], d);
    }

    fn bay(self, house: &mut Structure<'_>, x: f32, half: f32) {
        let back = self.back - 0.182;
        let head = (self.eave - 1.02).min(3.56);
        let outline = [
            [x - half, back],
            [x - half * 0.6, 0.14],
            [x + half * 0.6, 0.14],
            [x + half, back],
        ];
        // Parallel eaves and ridge edges keep the three hip panels planar.
        let hip = |[u, d]: [f32; 2]| {
            [
                x + (u - x) * 0.39,
                head + 0.56,
                back + 0.016 + (d - 0.14) * 0.39,
            ]
        };
        for (i, side) in outline.windows(2).enumerate() {
            let [[a, da], [b, db]] = [side[0], side[1]];
            let face = |bottom: f32, top: f32, lip: f32| {
                [
                    [a, bottom, da - lip],
                    [b, bottom, db - lip],
                    [b, top, db - lip],
                    [a, top, da - lip],
                ]
            };
            house.panel(face(0., 0.33, 0.), IRON);
            house.panel(face(0.33, 0.49, 0.), self.siding);
            house.panel(face(0.49, 0.63, 0.072), self.trim);
            let glass = face(0.63, head - 0.18, 0.);
            if i == 1 {
                pane(house, glass);
            } else {
                house.panel(glass, GLASS);
            }
            house.panel(face(head - 0.74, head - 0.65, 0.025), self.trim);
            house.panel(face(head - 0.18, head, 0.078), self.trim);
            let start = [a, head, da - 0.078];
            let end = [b, head, db - 0.078];
            house.panel([start, end, hip(side[1]), hip(side[0])], self.roof);
        }
        for [u, d] in outline.into_iter().chain([[x, 0.14]]) {
            house.block(
                [u - 0.055, u + 0.055],
                [0.58, head - 0.09],
                [d - 0.061, d + 0.049],
                self.trim,
            );
        }
    }

    // A projecting, boarded fish-house wing carries the shuttered
    // opening. Close both side cheeks from the plinth to the sloping cap.
    fn wing(self, house: &mut Structure<'_>, x: f32, half: f32) {
        let a = x - half;
        let b = x + half;
        let wall = self.back - 0.109;
        let head = 3.18;
        house.block([a, b], [0., 0.45], [0.172, wall], IRON);
        house.block([a, b], [0.45, head], [0.319, wall], self.siding);
        let frame = half * 0.52;
        self.window_bay(
            house,
            [a, b],
            [0.45, head],
            [x - frame, x + frame],
            [0.86, 2.81],
            0.213,
        );
        for [l, r] in [
            [a + 0.061, x - frame - 0.142],
            [x + frame + 0.142, b - 0.061],
        ] {
            house.block([l, r], [0.84, 2.85], [0.112, 0.29], self.roof);
            for y in [1.1, 2.46] {
                house.block([l, r], [y, y + 0.13], [0.054, 0.14], self.trim);
            }
        }
        for u in [a, b] {
            house.block([u - 0.07, u + 0.07], [0.42, head], [0.12, 0.34], self.trim);
        }
        self.shelter(house, [a - 0.09, b + 0.09], head, 0.62, 0.23);
    }
}
