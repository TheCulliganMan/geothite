//! End elevations between the existing corner posts. Coordinates are
//! distance north from the entry, height and inset from the side lot line.

use super::{CREAM, Display, Front, GLASS, IRON, Paint, SKY, STONE, Shop, Structure};
use crate::city_lights;

// Match the street's window plan around the corner. Bow windows repeat
// in a broad center light flanked by two narrow ones. Corner shops open
// toward the sidewalk and leave the smaller light toward the rear.
pub(super) fn append(house: &mut Structure<'_>, shop: &Shop) {
    let openings: &[[f32; 2]] = match shop.display {
        Display::Recess => &[[1.67, 4.03], [4.71, 7.07]],
        Display::Corner => &[[1.47, 4.94], [5.36, 7.13]],
        Display::Bow => &[[1.51, 2.78], [3.11, 5.64], [5.97, 7.24]],
        Display::Bay => &[[1.48, 3.16], [3.54, 5.22], [5.60, 7.28]],
    };
    let owner = house.surface.positions.len();
    for east in [false, true] {
        let end = End { east, shop };
        // The wall itself is recessed 0.2. Seat the stone, cedar or metal
        // cladding just in front of it and return the sill into the jambs.
        let span = [1.19, 7.54];
        end.strip(house, span, [0., shop.top], 0.186, shop.pier);
        end.strip(house, span, [0., 0.40], 0.046, shop.frame);
        let [l, r] = span;
        end.face(
            house,
            [
                [l, 0.40, 0.046],
                [r, 0.40, 0.046],
                [r, 0.47, 0.186],
                [l, 0.47, 0.186],
            ],
            shop.frame,
        );
        end.strip(house, span, [shop.top - 0.18, shop.top], 0.058, shop.frame);
        for &opening in openings {
            end.window(house, opening, owner);
        }
    }
}

struct End<'a> {
    east: bool,
    shop: &'a Shop,
}

impl End<'_> {
    fn face(&self, house: &mut Structure<'_>, mut corners: [[f32; 3]; 4], color: Paint) {
        if !self.east {
            corners.reverse();
        }
        house.panel(
            corners.map(|[d, y, inset]| [if self.east { 8. - inset } else { inset }, y, d]),
            color,
        );
    }

    fn strip(
        &self,
        house: &mut Structure<'_>,
        [a, b]: [f32; 2],
        [lo, hi]: [f32; 2],
        inset: f32,
        color: Paint,
    ) {
        self.face(
            house,
            [
                [a, lo, inset],
                [b, lo, inset],
                [b, hi, inset],
                [a, hi, inset],
            ],
            color,
        );
    }

    fn window(&self, house: &mut Structure<'_>, span: [f32; 2], owner: usize) {
        let [a, b] = span;
        let width = b - a;
        let center = (a + b) * 0.5;
        let frame = self.shop.frame;
        let sill = if self.shop.market { 0.69 } else { 0.93 };
        let head = match self.shop.front {
            Front::Arcade | Front::Truss => 2.67,
            Front::Canopy => 3.15,
            Front::Pavilion => 3.49,
        };
        let first = house.surface.positions.len();
        self.strip(house, span, [sill, head], 0.159, GLASS);
        // These panes face east/west. Only the rectangular glass owns a
        // spill source, just like the side windows of the larger buildings.
        house.surface.uvs[first..].fill([owner as f32 / 16_777_216., city_lights::UV_BASE]);

        let ledge = if self.shop.market { CREAM } else { STONE };
        self.strip(
            house,
            [a - 0.12, b + 0.12],
            [sill - 0.17, sill - 0.04],
            0.016,
            ledge,
        );
        self.face(
            house,
            [
                [a - 0.12, sill - 0.04, 0.016],
                [b + 0.12, sill - 0.04, 0.016],
                [b + 0.12, sill, 0.174],
                [a - 0.12, sill, 0.174],
            ],
            ledge,
        );

        for (u, offset) in [(a, -0.10), (b, 0.10)] {
            let outer = u + offset;
            self.strip(
                house,
                [u.min(outer), u.max(outer)],
                [sill, head + 0.12],
                0.044,
                frame,
            );
            let mut reveal = [
                [u, sill, 0.044],
                [u, sill, 0.159],
                [u, head, 0.159],
                [u, head, 0.044],
            ];
            if offset > 0. {
                reveal.reverse();
            }
            self.face(house, reveal, frame.map(|c| c * 0.64));
        }
        if width > 1.5 {
            self.strip(
                house,
                [center - 0.045, center + 0.045],
                [sill, head],
                0.108,
                frame,
            );
        }
        let rail = match self.shop.front {
            Front::Arcade | Front::Truss => head - 0.08,
            _ => head - 0.59,
        };
        self.strip(house, span, [rail, rail + 0.08], 0.079, frame);
        self.face(
            house,
            [
                [a + 0.10, rail - 0.72, 0.15],
                [a + 0.23, rail - 0.72, 0.15],
                [a + 0.68, rail - 0.15, 0.15],
                [a + 0.55, rail - 0.15, 0.15],
            ],
            SKY,
        );

        match self.shop.front {
            Front::Arcade | Front::Truss => self.fanlight(house, span, head),
            Front::Canopy => {
                // A folded shed awning, with alternating canvas and an enamel valance.
                for i in 0..3 {
                    let l = a - 0.11 + (width + 0.22) * i as f32 / 3.;
                    let r = l + (width + 0.22) / 3.;
                    let color = if i == 1 { CREAM } else { self.shop.enamel };
                    self.face(
                        house,
                        [
                            [l, head, 0.016],
                            [r, head, 0.016],
                            [r, head + 0.57, 0.184],
                            [l, head + 0.57, 0.184],
                        ],
                        color,
                    );
                }
                self.strip(
                    house,
                    [a - 0.11, b + 0.11],
                    [head - 0.13, head],
                    0.016,
                    self.shop.enamel,
                );
            }
            Front::Pavilion => {
                self.strip(house, [a - 0.12, b + 0.12], [head, head + 0.18], 0.02, IRON);
                self.strip(
                    house,
                    span,
                    [rail + 0.08, rail + 0.17],
                    0.033,
                    self.shop.enamel,
                );
                for u in [a + width * 0.19, b - width * 0.19] {
                    self.strip(house, [u - 0.04, u + 0.04], [sill, head], 0.092, frame);
                }
            }
        }
    }

    fn fanlight(&self, house: &mut Structure<'_>, [a, b]: [f32; 2], head: f32) {
        let masonry = matches!(self.shop.front, Front::Arcade);
        let profile: &[[f32; 2]] = if masonry {
            &[
                [0., 0.10],
                [0.09, 0.59],
                [0.34, 0.87],
                [0.66, 0.87],
                [0.91, 0.59],
                [1., 0.10],
            ]
        } else {
            &[[0., 0.10], [0.5, 0.99], [1., 0.10]]
        };
        for (i, segment) in profile.windows(2).enumerate() {
            let point = |[t, h]: [f32; 2]| (a + (b - a) * t, head + h);
            let (l, y) = point(segment[0]);
            let (r, z) = point(segment[1]);
            let color = if masonry && i % 2 == 0 {
                CREAM
            } else {
                self.shop.frame
            };
            self.face(
                house,
                [
                    [l, head, 0.159],
                    [r, head, 0.159],
                    [r, z, 0.159],
                    [l, y, 0.159],
                ],
                GLASS,
            );
            self.face(
                house,
                [[l, y, 0.159], [r, z, 0.159], [r, z, 0.03], [l, y, 0.03]],
                IRON,
            );
            self.face(
                house,
                [
                    [l, y, 0.03],
                    [r, z, 0.03],
                    [r, z + 0.18, 0.03],
                    [l, y + 0.18, 0.03],
                ],
                color,
            );
            self.face(
                house,
                [
                    [l, y + 0.18, 0.03],
                    [r, z + 0.18, 0.03],
                    [r, z + 0.18, 0.186],
                    [l, y + 0.18, 0.186],
                ],
                color,
            );
        }
        if !masonry {
            let u = (a + b) * 0.5;
            self.strip(
                house,
                [u - 0.06, u + 0.06],
                [head, head + 0.99],
                0.07,
                self.shop.frame,
            );
        }
    }
}
