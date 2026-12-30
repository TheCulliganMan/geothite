//! Planted benches in the Boundary Preserve. The portage and water at
//! the edge of each overlook stay low. The steps and the grassy walking
//! surface reach a common height, even on the two-stage Northwind trail.

use bevy::math::{IVec2, Vec2};

#[derive(Clone, Copy)]
pub(super) enum Bluff {
    Northwind,
    Palisade,
    EaglePoint,
}

fn rise(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Bluff {
    /// Extents in eight-pixel terrain cells, including the mineral edge.
    pub(super) fn rim(self, p: IVec2) -> bool {
        let inside = |w, n, e, s| (w..=e).contains(&p.x) && (n..=s).contains(&p.y);
        match self {
            Self::Northwind => {
                inside(48, 24, 68, 40)
                    || inside(60, 40, 72, 52)
                    || inside(28, 44, 60, 56)
                    || inside(80, 48, 100, 68)
            }
            Self::Palisade => inside(56, 0, 88, 16) || inside(60, 16, 88, 24),
            Self::EaglePoint => {
                inside(60, 44, 72, 60)
                    || inside(72, 48, 80, 68)
                    || inside(80, 52, 92, 68)
                    || inside(68, 60, 72, 68)
            }
        }
    }

    /// Follow the inside edge of each stone drawing. A pair of isolated
    /// boulders on the upper lawn stands on that lawn too.
    pub(super) fn soil(self, x: i32, z: i32) -> bool {
        match self {
            Self::Northwind => match z {
                6 => (10..15).contains(&x),
                7..=8 => (10..18).contains(&x),
                10 => x == 14,
                11 => (7..15).contains(&x),
                12 => (8..14).contains(&x),
                13 => (21..23).contains(&x),
                14..=15 => (21..24).contains(&x),
                _ => false,
            },
            Self::Palisade => match z {
                1..=2 => (14..21).contains(&x),
                3 => (16..21).contains(&x),
                4 => (16..21).contains(&x),
                _ => false,
            },
            Self::EaglePoint => match z {
                12 => (14..18).contains(&x),
                13 => (16..20).contains(&x),
                14 => (17..22).contains(&x),
                15 => (18..22).contains(&x),
                _ => false,
            },
        }
    }

    // Open ends of the grassy runs taper under the neighboring trees.
    // Keep the stone faces themselves free to follow the rim profile.
    pub(super) fn skirt(self, p: IVec2) -> f32 {
        let x = p.x as f32;
        let z = p.y as f32;
        match self {
            Self::Palisade if (72..=84).contains(&p.x) && (0..4).contains(&p.y) => {
                rise(z * 0.25)
            }
            Self::Palisade if (52..56).contains(&p.x) && (4..=12).contains(&p.y) => 1.,
            Self::EaglePoint if (56..=60).contains(&p.x) && (44..48).contains(&p.y) => {
                rise((z - 44.) * 0.25)
            }
            Self::Northwind if (40..=60).contains(&p.x) && (20..24).contains(&p.y) => 1.,
            Self::Northwind if (68..=72).contains(&p.x) && (24..28).contains(&p.y) => {
                rise((z - 24.) * 0.25)
            }
            Self::Northwind if (68..=72).contains(&p.x) && (36..=40).contains(&p.y) => {
                // These pines stand beside the upper flight. Follow it
                // down to the middle landing before falling to the lake.
                rise((72. - x) * 0.25)
            }
            Self::Northwind if (24..=44).contains(&p.x) && (40..=48).contains(&p.y) => {
                rise((x - 24.) * 0.25) * rise((z - 40.) * 0.25)
            }
            Self::Northwind if (44..56).contains(&p.x) && (40..44).contains(&p.y) => {
                rise((z - 40.) * 0.25)
            }
            _ => 0.,
        }
    }

    /// Fade the corners of the rock drawings over several courses, much
    /// farther down the long axis of the ledge than across its face.
    /// These are exposed ends, not the inside bends against a trail.
    pub(super) fn exposure(self, p: Vec2) -> f32 {
        let tips: &[[f32; 4]] = match self {
            Self::Northwind if p.x > 76. => &[
                [80., 48., 6., 7.5], [92., 48., 5., 5.], [100., 52., 7., 8.],
                [80., 68., 6., 6.], [100., 68., 4.5, 6.],
            ],
            Self::Northwind => &[
                [48., 40., 7.5, 5.], [72., 44., 5.5, 4.], [28., 56., 6., 7.],
                [64., 52., 7., 6.],
            ],
            Self::Palisade => &[
                [56., 0., 5., 6.], [72., 0., 6., 4.5], [88., 0., 5., 8.],
                [56., 16., 5., 6.], [60., 24., 7., 6.], [88., 20., 5.5, 6.],
            ],
            Self::EaglePoint => &[
                [60., 44., 6., 6.], [72., 44., 6., 5.], [80., 48., 6., 5.],
                [92., 52., 8., 8.5], [60., 60., 6., 6.], [68., 68., 7., 6.],
                [92., 68., 5., 7.],
            ],
        };
        let mut wear = 0.0_f32;
        for &[x, z, along, across] in tips {
            let d = p - Vec2::new(x, z);
            let r = Vec2::new((d.x + 0.23 * d.y) / along, (d.y - 0.18 * d.x) / across);
            wear = wear.max(rise(1. - r.length()));
        }
        wear
    }

    /// The retaining face beside each flight must stay on the side of
    /// its treads. A horizontal setback there exposes the stair underside.
    pub(super) fn beside_steps(self, p: IVec2) -> bool {
        let edge = |x, y| (p.x == x || p.x == x + 2) && (y..=y + 2).contains(&p.y);
        match self {
            Self::Northwind => edge(66, 38) || edge(54, 54) || edge(94, 66),
            Self::Palisade => edge(82, 22),
            Self::EaglePoint => edge(86, 66),
        }
    }

    /// At the upper Northwind flight the lower bench is itself raised.
    /// Keep the rock beneath the stringer at full height and let the
    /// normal slope return over the next two columns west of the rail.
    pub(super) fn retaining_face(self, p: IVec2) -> f32 {
        if matches!(self, Self::Northwind)
            && (65..=66).contains(&p.x) && (38..=40).contains(&p.y)
        {
            (p.x - 64) as f32 * 0.5
        } else {
            0.
        }
    }

    pub(super) fn height(self, p: IVec2, roll: f32) -> f32 {
        let wear = self.exposure(p.as_vec2());
        self.crest(p, roll) * (1. - 0.64 * wear)
    }

    fn crest(self, p: IVec2, roll: f32) -> f32 {
        let x = p.x as f32;
        let z = p.y as f32;
        match self {
            // The small, separate bench just above Granite Camp.
            Self::Northwind if x >= 80. => 1.97 + 0.46 * roll + 0.032 * (64. - z),
            Self::Northwind => {
                // Two flights, with a narrow grassy landing below the
                // upper one. The western trail walks onto both shelves.
                let lower = 1.73 + 0.52 * roll;
                if z >= 40. {
                    return lower;
                }
                let ramp = rise((x - 40.) / 16.) * rise((z - 20.) / 9.);
                let high = (3.42 + 0.59 * roll) * ramp * rise((73. - x) / 5.);
                high + (lower - high) * rise((z - 38.) / 2.)
            }
            Self::Palisade => {
                // The north portage is flat on the adjoining map. Only
                // the grassy return behind the sign climbs from it.
                let ramp = rise((x - 52.) / 9.);
                (2.45 + 0.63 * roll + 0.022 * (17. - z)) * ramp
            }
            Self::EaglePoint => {
                // The west end is open all the way to the lake. Roll
                // down the long axis so the viewpoint meets the shore.
                (2.31 + 0.49 * roll + 0.029 * (64. - z)) * rise((x - 56.) / 13.)
            }
        }
    }
}
