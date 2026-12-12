//! The window openings are gaps in the siding. Coordinate u runs towards
//! the viewer's right on each elevation, with depth increasing indoors.

use super::{Form, GLASS, Home, IRON, Paint, Structure};
use crate::city_lights;

#[derive(Clone, Copy)]
pub(super) enum Wall {
    Street,
    West,
    East(f32),
    North(f32),
}

impl Wall {
    fn point(self, u: f32, y: f32, d: f32) -> [f32; 3] {
        match self {
            Self::Street => [u, y, d],
            Self::West => [d, y, -u],
            Self::East(width) => [width - d, y, u],
            Self::North(depth) => [-u, y, depth - d],
        }
    }

    fn face(self, [a, b]: [f32; 2], [lo, hi]: [f32; 2], d: f32) -> [[f32; 3]; 4] {
        [
            self.point(a, lo, d),
            self.point(b, lo, d),
            self.point(b, hi, d),
            self.point(a, hi, d),
        ]
    }

    fn ledge(
        self,
        house: &mut Structure<'_>,
        [a, b]: [f32; 2],
        y: f32,
        [near, far]: [f32; 2],
        paint: Paint,
    ) {
        house.panel(
            [
                self.point(a, y, near),
                self.point(b, y, near),
                self.point(b, y, far),
                self.point(a, y, far),
            ],
            paint,
        );
    }

    pub(super) fn boards(
        self,
        house: &mut Structure<'_>,
        home: Home,
        span: [f32; 2],
        [lo, hi]: [f32; 2],
        d: f32,
    ) {
        let [a, b] = span;
        if b <= a || hi <= lo {
            return;
        }
        let vertical = home.form == Form::Boathouse;
        let thickness = match home.form {
            Form::Bay => 0.31,
            Form::Bungalow => 0.47,
            Form::Boathouse => 0.36,
            Form::Cabin => 0.48,
        };
        // Use a common datum so clapboards line up on both sides of a
        // casement, and short pieces run into the jambs without a seam.
        let (start, stop) = if vertical { (a, b) } else { (lo, hi) };
        for i in (start / thickness).floor() as i32..(stop / thickness).ceil() as i32 {
            let left = start.max(i as f32 * thickness);
            let right = stop.min((i + 1) as f32 * thickness);
            if right - left < 0.0001 {
                continue;
            }
            let tone = if i % 2 == 0 { 0.87 } else { 1. };
            let color = home.siding.map(|v| v * tone);
            if vertical {
                house.panel(self.face([left, right], [lo, hi], d), color);
                if right - left > 0.09 {
                    house.panel(
                        self.face([left, left + 0.05], [lo, hi], d - 0.025),
                        home.siding.map(|v| v * 0.6),
                    );
                }
            } else {
                house.panel(
                    [
                        self.point(a, left, d),
                        self.point(b, left, d),
                        self.point(b, right, d + 0.03),
                        self.point(a, right, d + 0.03),
                    ],
                    color,
                );
            }
        }
    }

    // One continuous run of sill and head boards spans all bays. Between
    // the two, only the piers get siding. The glass sits behind the jambs.
    pub(super) fn bays(
        self,
        house: &mut Structure<'_>,
        home: Home,
        [a, b]: [f32; 2],
        count: usize,
    ) {
        let rear = matches!(self, Self::North(_));
        let d = if rear { 0.221 } else { 0.111 };
        let height = home.eave - 0.2;
        let stories = (height / 2.7).floor().max(1.) as usize;
        let floor = height / stories as f32;
        let width = (b - a) / count as f32;
        let ratio = match home.form {
            Form::Bay => 0.42,
            Form::Bungalow => 0.68,
            Form::Boathouse => 0.54,
            Form::Cabin => 0.52,
        };
        let half = (width * ratio * 0.5).min(1.15);
        house.panel(self.face([a, b], [0., 0.4], d - 0.034), IRON);
        house.panel(self.face([a, b], [0.4, 0.49], d - 0.047), home.trim);
        self.ledge(house, [a, b], 0.49, [d - 0.047, d + 0.04], home.trim);
        for story in 0..stories {
            let base = story as f32 * floor;
            let sill = base + floor * if home.form == Form::Cabin { 0.32 } else { 0.25 };
            let head = base + floor * if home.form == Form::Bay { 0.83 } else { 0.75 };
            self.boards(house, home, [a, b], [base.max(0.49), sill], d);
            self.boards(house, home, [a, b], [head, base + floor], d);
            let mut start = a;
            for i in 0..count {
                let x = a + width * (i as f32 + 0.5);
                let l = x - half;
                let r = x + half;
                self.boards(house, home, [start, l], [sill, head], d);
                self.sash(house, home, [l, r], [sill, head], d);
                start = r;
            }
            self.boards(house, home, [start, b], [sill, head], d);
        }
    }

    pub(super) fn sash(
        self,
        house: &mut Structure<'_>,
        home: Home,
        [l, r]: [f32; 2],
        [lo, hi]: [f32; 2],
        d: f32,
    ) {
        let glass = d + 0.068;
        let frame = d - 0.04;
        let first = house.surface.positions.len();
        house.panel(self.face([l, r], [lo, hi], glass), GLASS);
        if !matches!(self, Self::North(_)) {
            // Only the outward glass rectangle emits, including on returns.
            house.surface.uvs[first..first + 4]
                .fill([first as f32 / 16_777_216., city_lights::UV_BASE]);
        }
        for (u, side) in [(l, -1.), (r, 1.)] {
            let mut jamb = [
                self.point(u, lo, frame),
                self.point(u, lo, glass),
                self.point(u, hi, glass),
                self.point(u, hi, frame),
            ];
            if side > 0. {
                jamb.reverse();
            }
            house.panel(jamb, IRON);
            house.panel(
                self.face([u - 0.076, u + 0.076], [lo, hi], frame),
                home.trim,
            );
        }
        let lip = (d - 0.094).max(0.01);
        self.ledge(house, [l - 0.16, r + 0.16], lo, [lip, glass], home.trim);
        house.panel(
            self.face([l - 0.16, r + 0.16], [lo - 0.13, lo], lip),
            home.trim,
        );
        house.panel(
            self.face(
                [l - 0.12, r + 0.12],
                [hi - 0.025, hi + 0.124],
                frame - 0.017,
            ),
            home.trim,
        );
        self.ledge(
            house,
            [l - 0.12, r + 0.12],
            hi + 0.124,
            [frame - 0.017, d + 0.032],
            home.trim,
        );
        let rail = hi - (hi - lo) * if home.form == Form::Bay { 0.46 } else { 0.29 };
        house.panel(
            self.face([l, r], [rail - 0.047, rail + 0.047], d + 0.011),
            home.trim,
        );
        if r - l > 1.32 {
            let center = (l + r) * 0.5;
            house.panel(
                self.face([center - 0.05, center + 0.05], [lo, hi], d - 0.009),
                home.trim,
            );
        }
    }
}
