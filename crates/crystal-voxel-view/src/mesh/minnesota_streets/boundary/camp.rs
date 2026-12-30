//! A two-person tent pitched a little back from the edge of the landing.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::Vec3;

use super::{BIRCH, IVORY, LAKE, Model, Paint, shade};

const FLY: Paint = [0.94, 0.135, 0.018];
const SUN: Paint = [1., 0.339, 0.029];
const RUSSET: Paint = [0.57, 0.054, 0.017];
const WEBBING: Paint = [0.021, 0.029, 0.042];
const SNOW: Paint = [0.86, 0.93, 0.97];

// Height, half-width of the fly and half-width of the arched entrance.
// The pole sleeves share the four corners of each course of fabric.
const DOME: [[f32; 3]; 8] = [
    [0., 1.46, 0.69],
    [0.16, 1.48, 0.69],
    [0.76, 1.39, 0.66],
    [1.10, 1.23, 0.53],
    [1.31, 1.09, 0.27],
    [1.62, 0.82, 0.24],
    [1.85, 0.47, 0.15],
    [1.96, 0.17, 0.06],
];

fn fabric([y, w, door]: [f32; 3]) -> [Vec3; 8] {
    let d = w * 0.82;
    let front = d + 0.18 * w;
    // Clockwise from the back left. The vestibule projects south, with a
    // crease along the zipper and a slight bulge in the rear panel.
    [
        (-w, -d),
        (-w, d),
        (-door, front),
        (0., front + 0.07 * w),
        (door, front),
        (w, d),
        (w, -d),
        (0., -0.90 * w),
    ]
    .map(|(x, z)| Vec3::new(x - 0.13, y, z - 0.23))
}

impl Model<'_> {
    /// Place the tent, lines and dry bag within the single reserved plot.
    pub(super) fn camp(&mut self) {
        let panels = [SUN, FLY, FLY, FLY, FLY, RUSSET, RUSSET, FLY];
        let mut low = fabric(DOME[0]);
        for (row, section) in DOME.iter().enumerate().skip(1) {
            let high = fabric(*section);
            for (i, paint) in panels.into_iter().enumerate() {
                let j = (i + 1) % panels.len();
                let color = match (row, i) {
                    (1, _) => WEBBING,
                    (2..=4, 2) => [0.061, 0.079, 0.098],
                    (2..=4, 3) => [0.032, 0.047, 0.054],
                    (7, _) | (6, 0 | 6 | 7) if self.snow => SNOW,
                    _ => paint,
                };
                self.face([low[i], low[j], high[j], high[i]], color);
            }
            for i in [0, 1, 5, 6] {
                self.stave(low[i].to_array(), high[i].to_array(), [0.034; 2], IVORY);
            }
            if (2..=4).contains(&row) {
                for i in [2, 4] {
                    self.stave(low[i].to_array(), high[i].to_array(), [0.032; 2], WEBBING);
                }
                self.stave(low[3].to_array(), high[3].to_array(), [0.019; 2], BIRCH);
            }
            low = high;
        }
        let cap = if self.snow { SNOW } else { SUN };
        for indices in [[0, 1, 2, 7], [7, 2, 3, 4], [7, 4, 5, 6]] {
            self.face(indices.map(|i| low[i]), cap);
        }
        for (a, b) in [(0, 5), (1, 6)] {
            self.stave(low[a].to_array(), low[b].to_array(), [0.034; 2], IVORY);
        }

        let arch = fabric(DOME[4]);
        for i in [2, 3] {
            self.stave(arch[i].to_array(), arch[i + 1].to_array(), [0.032; 2], WEBBING);
        }
        let pull = fabric(DOME[3])[3];
        let tab = pull + Vec3::new(0.08, -0.17, 0.14);
        self.stave(pull.to_array(), tab.to_array(), [0.042; 2], SUN);
        let shoulder = fabric(DOME[3]);
        for (i, x, z) in [
            (0, -1.88, -1.82),
            (1, -1.88, 1.58),
            (5, 1.87, 1.13),
            (6, 1.87, -1.82),
        ] {
            let peg = [x, 0.11, z];
            self.stave(shoulder[i].to_array(), peg, [0.016; 2], BIRCH);
            self.stave([x * 0.97, 0., z], peg, [0.044; 2], WEBBING);
        }
        self.dry_bag();
    }

    // The two straps compress the roll. Its ends taper into folded seams.
    fn dry_bag(&mut self) {
        let ring = |x: f32, radius: f32| {
            std::array::from_fn::<_, 8, _>(|i| {
                let (s, c) = (FRAC_PI_4 * i as f32).sin_cos();
                Vec3::new(x, 0.27 + c * radius, 1.53 + s * radius)
            })
        };
        let mut left = ring(0.48, 0.11);
        for (x, radius, color) in [
            (0.60, 0.27, LAKE),
            (0.74, 0.24, LAKE),
            (0.83, 0.24, WEBBING),
            (1.07, 0.28, LAKE),
            (1.30, 0.24, LAKE),
            (1.39, 0.24, WEBBING),
            (1.53, 0.27, LAKE),
            (1.64, 0.11, LAKE),
        ] {
            let right = ring(x, radius);
            for i in 0..8 {
                let j = (i + 1) % 8;
                let tone = if (2..6).contains(&i) { 0.62 } else { 1. };
                self.face([left[i], left[j], right[j], right[i]], shade(color, tone));
            }
            left = right;
        }
        for x in [0.48, 1.64] {
            self.stave([x, 0.27, 1.46], [x, 0.27, 1.60], [0.11; 2], WEBBING);
        }
    }
}
