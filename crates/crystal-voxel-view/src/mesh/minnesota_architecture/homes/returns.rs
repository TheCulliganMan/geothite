//! Gable ends and the rear wall share the same siding and sash reveals.

use super::walls::Wall;
use super::{Home, IRON, Structure};

impl Home {
    pub(super) fn returns(self, house: &mut Structure<'_>) {
        for sign in [-1., 1.] {
            let edge = if sign < 0. { 0. } else { self.width };
            let plane = |inset: f32, points: [[f32; 2]; 4]| {
                let mut face = points.map(|[d, y]| [edge - sign * inset, y, d]);
                if sign < 0. {
                    face.reverse();
                }
                face
            };
            let h = self.eave;
            let a = self.back + 0.08;
            let b = self.depth - 0.42;
            let windows = (self.depth as usize / 4).clamp(1, 3);
            if sign < 0. {
                Wall::West.bays(house, self, [-b, -a], windows);
            } else {
                Wall::East(self.width).bays(house, self, [a, b], windows);
            }
            let mid = self.depth * 0.5;
            let peak = h + self.rise;
            // Carry the actual siding color up to the rake. The pitched
            // substrate sits behind this panel and still closes the roof.
            house.panel(
                plane(
                    0.146,
                    [
                        [0.04, h],
                        [self.depth - 0.04, h],
                        [mid + 0.054, peak - 0.054],
                        [mid - 0.054, peak - 0.054],
                    ],
                ),
                self.siding,
            );
            house.panel(
                plane(
                    0.041,
                    [[a, h - 0.36], [b, h - 0.36], [b, h - 0.215], [a, h - 0.215]],
                ),
                self.trim,
            );
            // A recessed attic vent sits within the roof overhang. Tilt
            // each louver down towards the outside to shed water.
            let low = h + 0.48;
            for (span, d, color) in [(0.55, 0.13, self.trim), (0.44, 0.11, IRON)] {
                let bottom = low + 0.55 - span;
                let top = low + 0.55 + span;
                house.panel(
                    plane(
                        d,
                        [
                            [mid - span, bottom],
                            [mid + span, bottom],
                            [mid + span, top],
                            [mid - span, top],
                        ],
                    ),
                    color,
                );
            }
            for i in 0..4 {
                let y = low + 0.18 + i as f32 * 0.2;
                let mut slat = [
                    [edge - sign * 0.019, y, mid - 0.45],
                    [edge - sign * 0.019, y, mid + 0.45],
                    [edge - sign * 0.12, y + 0.095, mid + 0.45],
                    [edge - sign * 0.12, y + 0.095, mid - 0.45],
                ];
                if sign < 0. {
                    slat.reverse();
                }
                house.panel(slat, self.trim);
            }
            for (l, r, y, z) in [(0., mid, h, peak), (mid, self.depth, peak, h)] {
                house.panel(
                    plane(
                        0.01,
                        [
                            [l, y - 0.105],
                            [r, z - 0.105],
                            [r, z + 0.076],
                            [l, y + 0.076],
                        ],
                    ),
                    self.trim,
                );
                let mut cap = [
                    [edge - sign * 0.01, y + 0.076, l],
                    [edge - sign * 0.01, z + 0.076, r],
                    [edge - sign * 0.135, z + 0.076, r],
                    [edge - sign * 0.135, y + 0.076, l],
                ];
                if sign < 0. {
                    cap.reverse();
                }
                house.panel(cap, self.trim);
            }
        }
        Wall::North(self.depth).bays(
            house,
            self,
            [0.24 - self.width, -0.24],
            (self.width as usize / 4).max(1),
        );
        house.block(
            [0.18, self.width - 0.18],
            [self.eave - 0.358, self.eave - 0.216],
            [self.depth - 0.34, self.depth - 0.123],
            self.trim,
        );
    }
}
