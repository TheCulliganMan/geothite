//! Local 16-pixel models. Keep geometry in drawing space until the caller
//! supplies the live atlas and the grid's world transform.

use std::f32::consts::TAU;

use bevy::prelude::Vec3;

pub(super) type Paint = [f32; 3];
type Point = [f32; 3];

pub(super) enum Finish {
    Pigment(Paint),
    Drawing([f32; 4]),
}

pub(super) struct Facet {
    pub points: [Point; 4],
    pub finish: Finish,
}

#[derive(Default)]
pub(super) struct Model {
    pub faces: Vec<Facet>,
}

impl Model {
    pub(super) fn face(&mut self, points: [Point; 4], paint: Paint) {
        self.faces.push(Facet {
            points,
            finish: Finish::Pigment(paint),
        });
    }

    pub(super) fn block(&mut self, center: Point, extent: Point, paint: Paint) {
        let center = Vec3::from_array(center);
        let half = Vec3::from_array(extent) * 0.5;
        let [a, b, c] = (center - half).to_array();
        let [d, e, f] = (center + half).to_array();
        self.face([[a, e, c], [a, e, f], [d, e, f], [d, e, c]], paint);
        self.face([[a, b, f], [a, b, c], [d, b, c], [d, b, f]], paint);
        self.face([[a, e, f], [a, b, f], [d, b, f], [d, e, f]], paint);
        self.face([[d, e, c], [d, b, c], [a, b, c], [a, e, c]], paint);
        self.face([[a, e, c], [a, b, c], [a, b, f], [a, e, f]], paint);
        self.face([[d, e, f], [d, b, f], [d, b, c], [d, e, c]], paint);
    }

    pub(super) fn taper(
        &mut self,
        base: Point,
        bottom: f32,
        top: f32,
        height: f32,
        sides: usize,
        paint: Paint,
    ) {
        let start = Vec3::from_array(base);
        self.turn(start, start + Vec3::Y * height, [bottom, top], sides, paint);
    }

    pub(super) fn rod(&mut self, start: Point, end: Point, radius: f32, paint: Paint) {
        self.turn(
            Vec3::from_array(start),
            Vec3::from_array(end),
            [radius; 2],
            8,
            paint,
        );
    }

    fn turn(&mut self, a: Vec3, b: Vec3, [r, s]: [f32; 2], sides: usize, paint: Paint) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let rim = |i: usize| {
            let (sin, cos) = (TAU * (i % sides) as f32 / sides as f32).sin_cos();
            let n = u * cos + v * sin;
            [(a + n * r).to_array(), (b + n * s).to_array()]
        };
        let [lo, hi] = rim(0);
        let mut prev = [lo, hi];
        for i in 1..=sides {
            let [low, high] = rim(i);
            self.face([prev[0], low, high, prev[1]], paint);
            // Pair adjacent fan triangles on each cap. An odd triangle is
            // represented using the terrain renderer's four-vertex convention.
            if i >= 2 && i < sides && (i % 2 == 1 || i + 1 == sides) {
                let [l, h] = if i % 2 == 1 { rim(i - 2) } else { prev };
                self.face(
                    [hi, h, if i % 2 == 1 { prev[1] } else { high }, high],
                    paint,
                );
                self.face([lo, low, prev[0], l], paint);
            }
            prev = [low, high];
        }
    }

    // A source drawing may straddle an atlas cell boundary. Each sub-quad
    // samples one glyph and shares the exact edge of its neighbour.
    pub(super) fn panel(&mut self, [x, z, right, bottom]: [f32; 4], corners: [Point; 4]) {
        let [a, b, c, d] = corners.map(Vec3::from_array);
        let at = |i: f32, j: f32| {
            let u = (i - x) / (right - x);
            let v = (j - z) / (bottom - z);
            a.lerp(d, u).lerp(b.lerp(c, u), v).to_array()
        };
        for (w, e) in [(x, right.min(8.)), (x.max(8.), right)] {
            for (n, s) in [(z, bottom.min(8.)), (z.max(8.), bottom)] {
                if w < e && n < s {
                    self.faces.push(Facet {
                        points: [at(w, n), at(w, s), at(e, s), at(e, n)],
                        finish: Finish::Drawing([w, n, e, s]),
                    });
                }
            }
        }
    }

    pub(super) fn print(&mut self, source: [f32; 4], [w, n, e, s]: [f32; 4], y: f32) {
        self.panel(source, [[w, y, n], [w, y, s], [e, y, s], [e, y, n]]);
    }

    pub(super) fn wall(&mut self, timber: Paint, trim: Paint, accent: Paint) {
        self.block([8., 11.7, 1.2], [16., 23.4, 2.4], timber);
        for x in [0.57, 15.43] {
            self.block([x, 11.9, 1.52], [1.14, 23.8, 3.04], trim);
            for y in [2.2, 21.] {
                self.block([x, y, 3.04 + 0.1], [0.62, 0.62, 0.25], accent);
            }
        }
        for y in [0.65, 5.1, 22.85] {
            self.block([8., y, 1.78], [16., 1.3, 3.56], trim);
        }
        for x in [2.8, 6.3, 9.7, 13.2] {
            self.block([x, 3., 2.52], [0.36, 3.36, 0.42], trim);
        }
        self.block([8., 21.82, 2.71], [13.7, 0.38, 0.88], accent);
        self.block([8., 5.86, 2.76], [13.7, 0.3, 0.82], accent);
        self.panel(
            [0., 0., 16., 16.],
            [
                [1.1, 21.67, 2.47],
                [1.1, 5.95, 2.47],
                [14.9, 5.95, 2.47],
                [14.9, 21.67, 2.47],
            ],
        );
    }
}
