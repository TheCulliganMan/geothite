//! The lodge puts the tall frontispiece over the middle of the building.
//! Its recessed door is one cell east. Build the returns, fanlight and
//! frame around that opening, independently of the painted crest.

use std::f32::consts::PI;

use super::{BASALT, BRASS, CEDAR, CREAM, HONEY, Lodge, RED, SPRUCE, TEAL, WALL, WALNUT, Wood};
use crate::city_lights;

const BLUE: Wood = [0.046, 0.133, 0.183];
const OAK: Wood = [0.555, 0.235, 0.084];
const SUN: Wood = [0.906, 0.545, 0.257];

impl Lodge<'_> {
    // The upper panes pick up the sky. Mark only the glass for the dusk
    // transition so the wooden sash always interrupts the interior light.
    fn pane(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, paint: Wood) {
        let first = self.frame.mesh.solid.positions.len();
        self.frame.timber([x, y, z], [w, h, 0.045], paint);
        let out = &mut self.frame.mesh.solid;
        city_lights::mark_window(out, first..out.positions.len(), self.owner, false);
    }

    fn window(&mut self, x: f32, y: f32, upper: bool) {
        let z = WALL + 0.13;
        let glass = if upper { [0.262, 0.445, 0.472] } else { SUN };
        self.frame.timber([x, y, z - 0.07], [2.33, 2.54, 0.19], WALNUT);
        self.pane(x, y, z + 0.044, 2.05, 2.26, glass);
        self.pane(x, y + 0.77, z + 0.07, 2.05, 0.66, [0.596, 0.702, 0.672]);
        for dx in [-1.075, 1.075] {
            self.frame.timber([x + dx, y, z + 0.10], [0.125, 2.41, 0.11], RED);
        }
        for dx in [-0.52, 0., 0.52] {
            let width = if dx == 0. { 0.093 } else { 0.050 };
            self.frame.timber([x + dx, y, z + 0.112], [width, 2.34, 0.068], WALNUT);
        }
        self.frame.timber([x, y + 0.41, z + 0.132], [2.16, 0.083, 0.075], WALNUT);
        self.frame.timber([x, y + 1.24, z + 0.07], [2.55, 0.157, 0.32], RED);
        self.frame.timber([x, y + 1.332, z + 0.10], [2.70, 0.059, 0.37], OAK);
    }

    pub(super) fn frontage(&mut self) {
        for x in [6., 26.] {
            // Shiplap bands lose height below each projecting sill.
            for j in 0..21 {
                let tone = [CEDAR, OAK, [0.493, 0.178, 0.064], CEDAR, OAK][j % 5];
                let y = 0.68 + j as f32 * 0.35;
                self.frame.timber([x, y, WALL - 0.072], [11.82, 0.338, 0.21], tone);
            }
            for seat in [x - 4., x, x + 4.] {
                self.window(seat, 2.225, false);
                self.window(seat, 5.79, true);
            }
            // Continuous gallery. The handrail projects just past the bay
            // posts, keeping the cast shadow readable along the window row.
            self.frame.timber([x, 3.82, 14.93], [11.84, 0.18, 1.14], WALNUT);
            self.frame.timber([x, 3.93, 15.49], [11.86, 0.095, 0.13], HONEY);
            for i in 0..25 {
                let offset = (i as f32 - 12.) * 0.48;
                let wide = i % 4 == 0;
                let span = if wide { 0.119 } else { 0.062 };
                self.frame.timber([x + offset, 4.365, 15.32], [span, 0.90, span], WALNUT);
                if wide {
                    self.frame.timber([x + offset, 4.652, 15.32], [0.145, 0.087, 0.145], BRASS);
                }
            }
            self.frame.timber([x, 4.84, 15.32], [11.85, 0.135, 0.22], RED);
            self.frame.timber([x, 4.93, 15.32], [11.90, 0.062, 0.24], OAK);
        }
        // Take the two heavy returns to the recess without covering the
        // decorative panel above. No painted second door in the west bay.
        for (x, width) in [(14.0, 3.94), (19.0, 1.94)] {
            self.frame.timber([x, 1.81, 14.61], [width, 3.62, 0.78], WALNUT);
            self.frame.timber([x, 0.31, 14.78], [width, 0.62, 0.63], BASALT);
            for j in 0..9 {
                let y = 0.76 + 0.333 * j as f32;
                let tone = if j % 3 == 1 { CEDAR } else { OAK };
                self.frame.timber([x, y, 14.968], [width, 0.315, 0.16], tone);
            }
        }
        self.frame.timber([16., 3.99, 14.66], [7.87, 0.90, 0.79], WALNUT);
        self.frame.timber([16., 3.85, 15.11], [7.71, 0.10, 0.164], HONEY);
        self.frame.timber([17., 1.84, WALL], [2.06, 3.4, 0.24], BLUE);
        self.frame.timber([17., 1.78, 14.515], [1.76, 3.04, 0.14], TEAL);
        self.frame.timber([17., 0.71, 14.59], [1.34, 0.68, 0.10], SPRUCE);
        self.frame.timber([17., 0.71, 14.64], [1.20, 0.54, 0.05], TEAL);
        self.frame.timber([17., 0.33, 14.62], [1.65, 0.10, 0.10], BRASS);
        self.frame.timber([17., 2.12, 14.591], [1.46, 1.59, 0.13], WALNUT);
        self.pane(17., 2.08, 14.679, 1.28, 1.36, SUN);
        for offset in [-0.22, 0.22] {
            self.frame.timber([17. + offset, 2.10, 14.717], [0.05, 1.44, 0.06], BLUE);
        }
        self.frame.timber([17., 2.26, 14.73], [1.39, 0.072, 0.065], BLUE);
        self.frame.timber([17.76, 1.47, 14.66], [0.096, 0.50, 0.16], BRASS);
        self.fan(17., 2.79, 14.735, 0.64);
    }

    // Copper arch segments share a jamb. The same rosette is used on the
    // large pediment and the smaller door transom.
    fn fan(&mut self, x: f32, y: f32, z: f32, r: f32) {
        for i in 0..16 {
            let radial = |j: usize, scale: f32, depth| {
                let a = j as f32 * PI / 16.;
                [x + r * scale * a.cos(), y + r * scale * a.sin() * 0.80, z + depth]
            };
            for (a, b, tone, d) in [
                (0.06, 0.88, if i % 2 == 0 { SUN } else { HONEY }, 0.),
                (0.88, 1., BRASS, 0.018),
                (1., 1.13, WALNUT, 0.024),
            ] {
                self.frame.face(
                    [radial(i, a, d), radial(i, b, d), radial(i + 1, b, d), radial(i + 1, a, d)],
                    tone,
                );
            }
        }
        self.frame.timber([x, y, z], [r * 2.3, r * 0.134, 0.085], WALNUT);
    }

    pub(super) fn pediment(&mut self, x: f32, bottom: f32, z: f32, main: bool) {
        let span = if main { 3.67 } else { 1.48 };
        self.frame.timber([x, bottom, z], [span * 2.04, 0.14, 0.19], WALNUT);
        if main {
            for i in -6_i32..=6 {
                let h = (6 - i.abs()) as f32 * 0.489 + 0.30;
                self.frame.timber([x + i as f32 * 0.51, bottom + h / 2., z + 0.034],
                    [0.466, h, 0.067], CEDAR);
            }
            self.fan(x, bottom + 0.42, z + 0.095, 1.81);
            self.frame.timber([x, bottom + 2.68, z + 0.09], [0.185, 1.70, 0.09], HONEY);
        } else {
            self.pane(x, bottom - 0.60, z + 0.029, 2.55, 1.01, SUN);
            for offset in [-1.33, -0.69, 0., 0.69, 1.33] {
                self.frame.timber([x + offset, bottom - 0.62, z + 0.06], [0.091, 1.19, 0.09], WALNUT);
            }
            self.frame.timber([x, bottom - 0.43, z + 0.075], [2.71, 0.064, 0.10], WALNUT);
            self.fan(x, bottom + 0.20, z + 0.09, 0.60);
        }
    }
}
