//! The high platforms are part of the depots. Their last cell projects
//! beyond the rear wall, above the verge between the depot and the rails.

use bevy::prelude::Vec3;
use crystal_render_api::glacier_line;

use super::{CREAM, GOLD, IRON, Paint, SLATE, STONE, Station, Structure, city_lights};

const GLASS: Paint = [0.047, 0.233, 0.311];
const EDGE: f32 = 9.;

#[derive(Clone, Copy)]
pub(super) enum Gallery {
    DetroitLakes,
    StCloud,
}

impl Gallery {
    fn floor(self) -> f32 {
        let index = match self {
            Self::DetroitLakes => 0,
            Self::StCloud => 2,
        };
        // Convert the alignment to source cells. Rail head plus the
        // vestibule step puts the coping just below the carriage door.
        4. * glacier_line::station_height(index) + 0.14 + 0.65
    }

    pub(super) fn append(self, house: &mut Structure<'_>, station: &Station, wall: f32) {
        let floor = self.floor();
        let (lift, span, enamel) = match self {
            Self::DetroitLakes => (1.49, [2.6, 11.84], [0.018, 0.143, 0.129]),
            Self::StCloud => (10.51, [0.16, 9.4], station.trim),
        };
        let [left, _] = span;
        let eave = floor + 2.91;

        // Carry the outer end down to the existing platform post and
        // track wall. Leave the winged wheel and signal gantry in the
        // open span between this frame and the lift shaft.
        let post = if lift < 6. { 11.47 } else { 0.53 };
        for d in [5.1, 7.62] {
            house.block(
                [post - 0.15, post + 0.15],
                [wall - 0.1, floor - 0.3],
                [d - 0.15, d + 0.15],
                enamel,
            );
            house.block(
                [post - 0.24, post + 0.24],
                [floor - 0.96, floor - 0.44],
                [d - 0.24, d + 0.24],
                CREAM,
            );
            let inner = if post < 6. { post + 1.9 } else { post - 1.9 };
            brace(
                house,
                [post, floor - 2.58, d],
                [inner, floor - 0.44, d],
                0.12,
                enamel,
            );
        }
        house.block(
            [0.17, 11.83],
            [floor - 0.65, floor - 0.25],
            [5.01, 7.78],
            IRON,
        );
        house.block(
            [0.08, 11.92],
            [floor - 0.31, floor],
            [4.95, EDGE - 0.25],
            station.siding,
        );
        house.block(
            [0.08, 11.92],
            [floor - 0.31, floor],
            [EDGE - 0.25, EDGE],
            GOLD,
        );
        for x in [0.53, 3.28, 6., 8.72, 11.47] {
            brace(
                house,
                [x, floor - 0.61, 7.63],
                [x, floor - 0.29, 8.88],
                0.083,
                SLATE,
            );
        }
        self.lift(house, station, enamel, lift, wall);
        shelter(house, span, eave, enamel);

        // A continuous rail on the street side. Keep the full train side
        // open, including the two cab-end vestibules.
        for (y, color) in [(0.19, enamel), (0.97, GOLD)] {
            house.block(span, [floor + y, floor + y + 0.088], [4.96, 5.09], color);
            house.block(
                [post - 0.055, post + 0.055],
                [floor + y, floor + y + 0.088],
                [5.08, 7.96],
                color,
            );
        }
        for d in [6.61, 7.9] {
            house.block(
                [post - 0.062, post + 0.062],
                [floor, floor + 1.05],
                [d - 0.06, d + 0.06],
                enamel,
            );
        }
        for i in 0..3 {
            let a = left + 0.24 + 2.92 * i as f32;
            let b = a + 2.92;
            for (x, end) in [(a, b), (b, a)] {
                brace(
                    house,
                    [x, floor + 0.23, 5.04],
                    [end, floor + 0.99, 5.04],
                    0.045,
                    CREAM,
                );
            }
        }
    }

    fn lift(self, house: &mut Structure<'_>, station: &Station, enamel: Paint, x: f32, wall: f32) {
        let floor = self.floor();
        let top = floor + 3.28;
        let width = [x - 1.17, x + 1.17];
        // The shaft rises from inside the waiting room through the rear
        // pitch. Glazing on the street face follows the two landings.
        house.block(width, [wall - 0.2, top], [4.68, 7.1], station.siding);
        for col in [x - 0.98, x + 0.98] {
            house.block(
                [col - 0.13, col + 0.13],
                [wall, top],
                [4.54, 4.77],
                station.trim,
            );
        }
        for [low, high] in [[6.54, floor - 0.86], [floor + 0.42, top - 0.42]] {
            let first = house.surface.positions.len();
            house.panel(
                [
                    [x - 0.71, low, 4.64],
                    [x + 0.71, low, 4.64],
                    [x + 0.71, high, 4.64],
                    [x - 0.71, high, 4.64],
                ],
                GLASS,
            );
            city_lights::mark_window(house.surface, first..first + 4, first, false);
            house.block([x - 0.045, x + 0.045], [low, high], [4.57, 4.69], CREAM);
            house.block(
                [x - 0.83, x + 0.83],
                [high - 0.53, high - 0.45],
                [4.55, 4.69],
                CREAM,
            );
            house.block(
                [x - 0.86, x + 0.86],
                [low - 0.11, low + 0.03],
                [4.49, 4.72],
                STONE,
            );
        }
        for y in [floor - 0.29, top - 0.21] {
            house.block([x - 1.27, x + 1.27], [y, y + 0.24], [4.42, 7.21], enamel);
            house.block([x - 1.3, x + 1.3], [y + 0.19, y + 0.27], [4.39, 7.25], GOLD);
        }
        // Paired bronze lift doors open north onto the boarding apron.
        house.block(
            [x - 0.86, x + 0.86],
            [floor, floor + 2.48],
            [7.06, 7.19],
            IRON,
        );
        for col in [x - 0.39, x + 0.39] {
            house.block(
                [col - 0.36, col + 0.36],
                [floor, floor + 2.34],
                [7.18, 7.23],
                enamel,
            );
            house.block(
                [col - 0.22, col + 0.22],
                [floor + 1.39, floor + 2.18],
                [7.22, 7.26],
                GOLD,
            );
        }
        match self {
            Self::DetroitLakes => {
                // Hipped boathouse roof with a brass cap over the lake end.
                let corners = |r: f32, y| {
                    [
                        [x - r, y, 5.86 + r],
                        [x + r, y, 5.86 + r],
                        [x + r, y, 5.86 - r],
                        [x - r, y, 5.86 - r],
                    ]
                };
                let base = corners(1.37, top + 0.04);
                let peak = corners(0.18, top + 1.08);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    house.panel([base[i], peak[i], peak[j], base[j]], station.roof);
                }
                house.block(
                    [x - 0.21, x + 0.21],
                    [top + 1.06, top + 1.26],
                    [5.65, 6.07],
                    GOLD,
                );
            }
            Self::StCloud => {
                // Stepped granite crown with flutes at the flying-wheel depot.
                for (r, y, color) in [(1.18, 0., CREAM), (0.92, 0.27, enamel), (0.63, 0.54, STONE)]
                {
                    house.block(
                        [x - r, x + r],
                        [top + y, top + y + 0.3],
                        [5.86 - r, 5.86 + r],
                        color,
                    );
                }
                for offset in [-0.37, 0., 0.37] {
                    let col = x + offset;
                    house.block(
                        [col - 0.07, col + 0.07],
                        [top + 0.05, top + 0.83 - offset.abs()],
                        [4.61, 5.36],
                        GOLD,
                    );
                }
            }
        }
    }
}

fn shelter(house: &mut Structure<'_>, span: [f32; 2], eave: f32, enamel: Paint) {
    let [left, right] = span;
    for i in 0..4 {
        let x = left + 0.24 + 2.92 * i as f32;
        house.block(
            [x - 0.088, x + 0.088],
            [eave - 2.91, eave],
            [4.97, 5.16],
            enamel,
        );
        house.block(
            [x - 0.13, x + 0.13],
            [eave - 0.24, eave],
            [4.84, 7.91],
            CREAM,
        );
        brace(
            house,
            [x, eave - 1.42, 5.1],
            [x, eave - 0.16, 7.28],
            0.078,
            enamel,
        );
        for sign in [-1., 1.] {
            if (i == 0 && sign < 0.) || (i == 3 && sign > 0.) {
                continue;
            }
            brace(
                house,
                [x, eave - 0.91, 5.05],
                [x + sign * 0.92, eave - 0.09, 5.05],
                0.07,
                CREAM,
            );
        }
    }
    house.block(span, [eave - 0.12, eave + 0.06], [4.72, 8.], enamel);
    house.block(span, [eave - 0.16, eave - 0.08], [4.68, 4.86], GOLD);
    for (a, b, h, k) in [(4.72, 6.36, 0.04, 0.58), (6.36, 8., 0.58, 0.04)] {
        house.panel(
            [
                [left, eave + h, a],
                [right, eave + h, a],
                [right, eave + k, b],
                [left, eave + k, b],
            ],
            enamel,
        );
    }
    for (x, side) in [(left, -1.), (right, 1.)] {
        house.panel(
            [
                [x, eave, 6.36 - side * 1.64],
                [x, eave, 6.36 + side * 1.64],
                [x, eave + 0.58, 6.36 + side * 0.04],
                [x, eave + 0.58, 6.36 - side * 0.04],
            ],
            CREAM,
        );
    }
    house.block(span, [eave + 0.52, eave + 0.67], [6.27, 6.45], GOLD);
}

// Both ends bury into a post or a girder. Drop the two hidden end faces.
fn brace(house: &mut Structure<'_>, from: [f32; 3], to: [f32; 3], radius: f32, color: Paint) {
    let a = Vec3::from_array(from);
    let b = Vec3::from_array(to);
    let u = if a.x == b.x { Vec3::X } else { Vec3::Z } * radius;
    let v = (b - a).cross(u).normalize() * radius;
    let ring = [-u - v, u - v, u + v, v - u];
    for i in 0..4 {
        let j = (i + 1) % 4;
        house.panel(
            [a + ring[i], b + ring[i], b + ring[j], a + ring[j]].map(|p| p.to_array()),
            color,
        );
    }
}
