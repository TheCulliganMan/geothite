//! Commercial and public roof sections. The cap at half depth is the
//! bearing for skyline geometry, independent of the visible street ridge.

use super::super::{Facade, SurfaceMeshData};
use super::{BLUE, COPPER, GLASS, Paint, Roof, SLATE, STONE, Structure};

impl Roof {
    /// Recreate the Classic theatre's terraced Art Deco front as actual
    /// receding roof volumes. Gold coping follows each tier; winter adds
    /// snow on horizontal roof decks but never changes the skyline shape.
    pub(super) fn deco(self, house: &mut Structure<'_>, snowy: bool) {
        let w = self.width;
        let d = self.depth;
        let h = self.eave;
        for i in 0..5 {
            let t = i as f32;
            let inset = 0.08 + t * w * 0.077;
            let back = 0.12 + t * d * 0.042;
            let low = h + self.rise * t / 5.;
            let high = h + self.rise * (t + 1.) / 5.;
            house.block(
                [inset, w - inset],
                [low, high - 0.12],
                [back, d - back],
                self.metal.map(|v| v * (1.0 + 0.08 * t)),
            );
            let cap_top = if snowy { high - 0.045 } else { high };
            house.block(
                [inset - 0.04, w - inset + 0.04],
                [high - 0.12, cap_top],
                [back - 0.04, d - back + 0.04],
                self.trim,
            );
            if snowy {
                house.block(
                    [inset - 0.035, w - inset + 0.035],
                    [cap_top, high],
                    [back - 0.035, d - back + 0.035],
                    super::SNOW,
                );
            }
        }
    }

    // Stepped storefront with an inset top floor. The stair returns
    // continue back down the end walls and enclose the lower side roofs.
    pub(super) fn parapet(self, house: &mut Structure<'_>, stone: Paint) {
        let w = self.width;
        let d = self.depth;
        let h = self.eave;
        let high = h + self.rise;
        let ledge = h + 0.56;
        let inset = if w > 10. { w * 0.16 } else { 0.82 };
        let setback = d * 0.28;
        house.block([0., w], [h - 0.02, h + 0.25], [0., d], SLATE);
        house.block(
            [inset, w - inset],
            [h + 0.21, high - 0.12],
            [setback, d - setback],
            stone,
        );
        house.block(
            [inset - 0.19, w - inset + 0.19],
            [high - 0.16, high],
            [setback - 0.17, d - setback + 0.17],
            self.metal,
        );
        if self.st_paul_frost || self.mankato_frost {
            // The actual hall roof and lower stepped roof return collect
            // separate snow slabs; leave coping, glazing and facade exposed.
            house.block([inset - 0.09, w - inset + 0.09],
                [high, high + 0.095], [setback - 0.07, d - setback + 0.07], super::SNOW);
            for x in [[0.44, inset - 0.03], [w - inset + 0.03, w - 0.44]] {
                house.block(x, [h + 0.25, h + 0.34], [0.1, d - 0.1], super::SNOW);
            }
            if self.mankato_frost {
                // The actual clinic has exposed front/rear lower deck
                // between the upper parapet and vertical sign. Keep crest
                // and side gallery intact; snow only flat structural tops.
                for z in [[0.84,setback-0.02],[d-setback+0.02,d-0.12]] {
                    if z[1]>z[0] {
                        house.block([inset+0.02,w-inset-0.02],
                            [h+0.25,h+0.34],z,super::SNOW);
                    }
                }
            }
        }
        let bays = ((w - 2. * inset) / 1.35).round() as usize;
        let step = (w - 2. * inset - 0.26) / bays as f32;
        for i in 0..bays {
            let a = inset + 0.13 + step * i as f32;
            for (z, sign) in [(setback, 1.), (d - setback, -1.)] {
                let mut pane = [
                    [a + 0.08, ledge, z],
                    [a + step - 0.08, ledge, z],
                    [a + step - 0.08, high - 0.32, z],
                    [a + 0.08, high - 0.32, z],
                ];
                for p in &mut pane {
                    p[2] -= sign * 0.025;
                }
                if sign < 0. {
                    pane.reverse();
                }
                house.panel(pane, if i % 3 == 1 { GLASS } else { BLUE });
            }
        }
        for (edge, sign) in [(0., 1.), (w, -1.)] {
            let x = |lo: f32, hi: f32| {
                if sign > 0. {
                    [edge + lo, edge + hi]
                } else {
                    [edge - hi, edge - lo]
                }
            };
            for (start, end, top) in [
                (0.1, 1.16, h + 1.09),
                (1.16, 2.32, h + 0.81),
                (2.32, d - 0.06, ledge),
            ] {
                house.block(x(0.05, 0.33), [h + 0.18, top], [start, end], stone);
                house.block(
                    x(0., 0.4),
                    [top - 0.014, top + 0.1],
                    [start, end],
                    self.trim,
                );
                if self.st_paul_frost || self.mankato_frost {
                    house.block(x(0.04, 0.36), [top + 0.1, top + 0.18],
                        [start + 0.025, end - 0.025], super::SNOW);
                }
            }
        }
        let center = if self.emblem { 3. } else { w * 0.5 };
        let shoulders = if self.emblem { 1.29 } else { w * 0.22 };
        let crest = if self.emblem { h + 2.25 } else { high - 0.19 };
        house.block(
            [0.09, w - 0.09],
            [h - 0.12, ledge + 0.19],
            [0.065, 0.54],
            stone,
        );
        house.block(
            [0., w],
            [ledge + 0.17, ledge + 0.28],
            [0.025, 0.57],
            self.trim,
        );
        for (half, top, z) in [
            (shoulders + 0.62, ledge + 0.65, 0.12),
            (shoulders, crest, 0.08),
        ] {
            house.block(
                [center - half, center + half],
                [h + 0.32, top],
                [z, 0.76 - z],
                stone,
            );
            house.block(
                [center - half - 0.094, center + half + 0.094],
                [top - 0.05, top + 0.1],
                [0.025, 0.7],
                self.trim,
            );
            if self.st_paul_frost || self.mankato_frost {
                house.block([center - half - 0.05, center + half + 0.05],
                    [top + 0.1, top + 0.18], [0.08, 0.63], super::SNOW);
            }
        }
        if !self.emblem {
            house.block(
                [center - shoulders + 0.22, center + shoulders - 0.22],
                [ledge + 0.37, crest - 0.17],
                [0.052, 0.11],
                self.metal,
            );
        }
        if let Some(clinic)=self.moorhead_frost {
            // The greenhouse sits directly on the upper clinic deck. Its
            // vertical glass base stays clean; cover only the narrow exposed
            // rim. The market has two wing galleries and the center mill.
            let mut snow=|x:[f32;2],y:f32,z:[f32;2]| {
                if x[1]>x[0]&&z[1]>z[0] {house.block(x,[y,y+0.07],z,super::SNOW);}
            };
            let deck_x=[inset-0.09,w-inset+0.09];let deck_z=[setback-0.07,d-setback+0.07];
            if clinic {
                snow([deck_x[0],1.02],high,deck_z);
                snow([6.98,deck_x[1]],high,deck_z);
                snow([1.02,6.98],high,[deck_z[0],2.26]);
                snow([1.02,6.98],high,[5.74,deck_z[1]]);
            }else{
                snow([1.61,3.12],high,deck_z);snow([4.88,6.39],high,deck_z);
            }
            for side in [[0.44,inset-0.03],[w-inset+0.03,w-0.44]] {
                if clinic {snow(side,h+0.25,[0.10,d-0.1]);}
                else {snow(side,h+0.25,[0.12,0.70]);snow(side,h+0.25,[6.02,d-0.1]);}
            }
            // Coat only the actual exposed coping tops. All red/cream side
            // bands and the letters on their front faces remain untouched.
            for (start,end,top) in [(0.1,1.16,h+1.09),(1.16,2.32,h+0.81),(2.32,d-0.06,ledge)] {
                for x in [[0.045,0.355],[w-0.355,w-0.045]] {snow(x,top+0.10,[start+0.025,end-0.025]);}
            }
            snow([0.10,w-0.10],ledge+0.28,[0.07,0.53]);
            for (half,top) in [(shoulders+0.62,ledge+0.65),(shoulders,crest)] {
                snow([center-half-0.05,center+half+0.05],top+0.10,[0.08,0.63]);
            }
        }
    }

    // The profile changes both the gable ends and the long sloping
    // surfaces. Beams follow each pitch break from front to back.
    pub(super) fn hall(self, house: &mut Structure<'_>, butterfly: bool) {
        let w = self.width;
        let d = self.depth;
        let h = self.eave;
        let r = self.rise;
        let mid = w * 0.5;
        let section = if butterfly {
            [
                (0., r + 1.47),
                (0.12 * w, r + 1.25),
                (0.29 * w, r + 0.7),
                (mid - 0.54, r),
                (mid + 0.54, r),
                (0.71 * w, r + 0.7),
                (0.88 * w, r + 1.25),
                (w, r + 1.47),
            ]
        } else {
            [
                (0., 0.38),
                (0.085 * w, 0.66),
                (0.21 * w, 0.78 * r),
                (mid - 0.42, r),
                (mid + 0.42, r),
                (0.79 * w, 0.78 * r),
                (0.915 * w, 0.66),
                (w, 0.38),
            ]
        };
        let frame = if butterfly { COPPER } else { self.trim };
        // A folded roof sits behind the vertical stone end piers. Carry
        // its cornice into the piers, clear of the exposed lancet glass.
        let front = if butterfly { 0.12 } else { 0. };
        let rim = if butterfly {
            STONE
        } else {
            self.metal.map(|v| v * 0.8)
        };
        for (i, pair) in section.windows(2).enumerate() {
            let [(a, low), (b, high)] = [pair[0], pair[1]];
            let ya = h + low;
            let yb = h + high;
            let skin = |near, far, y| {
                [
                    [a, ya + y, near],
                    [b, yb + y, near],
                    [b, yb + y, far],
                    [a, ya + y, far],
                ]
            };
            house.panel(
                skin(front, d, 0.),
                self.metal
                    .map(|v| if i == 1 || i == 5 { v * 0.87 } else { v }),
            );
            for (end, sign) in [(front, 1.), (d, -1.)] {
                let face = |mut points: [[f32; 3]; 4], inset| {
                    for point in &mut points {
                        point[2] = end + sign * inset;
                    }
                    if sign < 0. {
                        points.reverse();
                    }
                    points
                };
                let material = if i == 0 || i == 6 {
                    frame
                } else if i < 3 {
                    GLASS
                } else {
                    BLUE
                };
                house.panel(
                    face([[a, h, 0.], [b, h, 0.], [b, yb, 0.], [a, ya, 0.]], 0.33),
                    material,
                );
                house.panel(
                    face(
                        [
                            [a, ya - 0.25, 0.],
                            [b, yb - 0.25, 0.],
                            [b, yb, 0.],
                            [a, ya, 0.],
                        ],
                        0.,
                    ),
                    frame,
                );
                house.panel(
                    face(
                        [
                            [a, ya - 0.074, 0.],
                            [b, yb - 0.074, 0.],
                            [b, yb, 0.],
                            [a, ya, 0.],
                        ],
                        0.0,
                    )
                    .map(|[x, y, z]| [x, y + 0.074, z]),
                    rim,
                );
                let mut soffit = skin(end, end + sign * 0.33, -0.25);
                if sign > 0. {
                    soffit.reverse();
                }
                house.panel(soffit, frame);
            }
            if i > 0 {
                house.block(
                    [a - 0.054, a + 0.054],
                    [h, ya - 0.13],
                    [front + 0.075, front + 0.37],
                    frame,
                );
                house.block(
                    [a - 0.047, a + 0.047],
                    [h, ya - 0.13],
                    [d - 0.37, d - 0.075],
                    frame,
                );
            }
            for z in [0.22, d - 0.31] {
                house.panel(skin(z, z + 0.09, 0.014), rim);
            }
        }
        let side = section[0].1;
        for a in [0., w - 0.18] {
            house.block(
                [a, a + 0.18],
                [h, h + side - 0.024],
                [0.07, d - 0.07],
                frame,
            );
        }
        let rail = if butterfly { 0.71 } else { 0.43 };
        house.block(
            [w * 0.1, w * 0.9],
            [h + rail - 0.08, h + rail + 0.04],
            [front + 0.086, front + 0.36],
            frame,
        );
        if butterfly {
            for x in [w * 0.21, w * 0.79] {
                house.block(
                    [x - 0.09, x + 0.09],
                    [h, h + r + 0.72],
                    [front + 0.055, front + 0.39],
                    COPPER,
                );
            }
        } else {
            // Timber king post rises from the collar tie to the crown.
            house.block(
                [mid - 0.106, mid + 0.106],
                [h + 0.09, h + r - 0.19],
                [0.08, 0.28],
                frame,
            );
            let y = h + r * 0.62;
            // The collar tie passes behind the clock and any trade sign.
            house.block(
                [0.2 * w, 0.8 * w],
                [y - 0.07, y + 0.07],
                [0.066, 0.31],
                frame,
            );
        }
    }

    // Commercial roofs that turn toward the street carry the native
    // two-cell emblem on the vertical end instead of the roof slope.
    pub(super) fn end_sign(
        self,
        house: &mut Structure<'_>,
        site: Facade,
        paint: &mut SurfaceMeshData,
    ) {
        if !self.emblem {
            return;
        }
        let y = self.eave + 0.13;
        let right = site.door as f32 + 2.;
        house.block(
            [right - 2.02, right + 0.02],
            [y - 0.06, y + 1.97],
            [0.013, 0.36],
            self.trim,
        );
        house.trade_sign(
            paint,
            [site.left + site.door, site.top + site.roof_rows - 2],
            [right - 1.94, right - 0.06],
            [y, y + 1.88],
            0.005,
        );
    }
}
