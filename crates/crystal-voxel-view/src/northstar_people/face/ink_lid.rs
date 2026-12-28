//! Geometry for the inked adult eyes, independently testable from Bevy's
//! mesh layer. The local axis always runs from tear duct to outer corner.

#[derive(Clone, Copy)]
pub(super) struct Lid {
    width: f32,
    inner: f32,
    cant: f32,
    upper: f32,
    lower: f32,
    pub(super) center: f32,
    pub(super) iris_height: f32,
    pub(super) pupil_radius: f32,
    pub(super) wing: f32,
    pub(super) brow_rise: f32,
    pub(super) brow_inner: f32,
}

impl Lid {
    pub(super) fn new(sharp: bool, tilt: f32, y: f32, side: f32) -> Self {
        let tilt = tilt.clamp(-0.04, 0.04);
        if sharp {
            // The outer corner has a visible rise, but the lower lid
            // remains full. This reads determined rather than squinting.
            Self {
                width: 0.261,
                inner: y - 0.020,
                cant: 0.018 + 1.06 * tilt,
                upper: 0.201,
                lower: 0.171,
                center: 0.455 - 0.013 * side,
                iris_height: 0.066,
                pupil_radius: 0.114,
                wing: 0.121,
                brow_rise: 0.076,
                brow_inner: 0.0137,
            }
        } else {
            // Level eyes are calm, deliberately straighter, and have a
            // slightly deeper lower edge. No generic swept-up lash wing.
            Self {
                width: 0.256,
                inner: y - 0.014,
                cant: 0.005 + 0.46 * tilt,
                upper: 0.158,
                lower: 0.180,
                center: 0.50 - 0.009 * side,
                iris_height: 0.059,
                pupil_radius: 0.116,
                wing: 0.035,
                brow_rise: 0.022,
                brow_inner: 0.0129,
            }
        }
    }

    pub(super) fn field_ice(mut self) -> Self {
        // Same original eye center and cant, just broader iris aperture
        // for the steep native field camera. Pupils remain neutral black.
        self.width *= 1.075;
        self.upper *= 1.18;
        self.lower *= 1.24;
        self.iris_height *= 1.16;
        self.pupil_radius *= 1.08;
        self
    }

    pub(super) fn x(self, spacing: f32, side: f32, t: f32) -> f32 {
        side * (spacing + self.width * (t - 0.5))
    }

    pub(super) fn top(self, t: f32) -> f32 {
        let u = t.clamp(0., 1.);
        self.inner + self.cant * u + self.upper * u * (1. - u) * (0.92 + 0.16 * u)
    }

    pub(super) fn low(self, t: f32) -> f32 {
        let u = t.clamp(0., 1.);
        self.inner + self.cant * u - self.lower * u * (1. - u)
    }

    pub(super) fn iris_y(self) -> f32 {
        // Keep gaze centered between the two actual lid arcs rather than
        // a fixed height shared by every expression.
        (self.top(self.center) + self.low(self.center)) * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharp_and_level_eyes_have_different_authored_cant_and_aperture() {
        let sharp = Lid::new(true, 0.025, 3.05, 1.);
        let level = Lid::new(false, 0.025, 3.05, 1.);
        assert!(sharp.top(1.) - sharp.top(0.) > 2.0 * (level.top(1.) - level.top(0.)));
        assert!(sharp.top(0.5) - sharp.low(0.5) > level.top(0.5) - level.low(0.5));
        assert!(sharp.wing > level.wing && sharp.brow_rise > 3.0 * level.brow_rise);
        let different = Lid::new(true, 0.010, 3.05, 1.);
        assert!(sharp.top(0.9) > different.top(0.9) + 0.01);
    }

    #[test]
    fn ink_lids_close_exactly_at_corners_and_clip_pupil_to_the_aperture() {
        for sharp in [false, true] {
            for tilt in [-0.04, 0., 0.04] {
                for side in [-1., 1.] {
                    for ice in [false, true] {
                    let lid = Lid::new(sharp, tilt, 3.05, side);
                    let lid = if ice { lid.field_ice() } else { lid };
                    assert_eq!(lid.top(0.), lid.low(0.));
                    assert_eq!(lid.top(1.), lid.low(1.));
                    for step in 1..100 {
                        let t = step as f32 * 0.01;
                        assert!(lid.low(t) < lid.top(t));
                        assert!(lid.x(0.22, side, t).abs() <= 0.36);
                    }
                    for step in 0..=20 {
                        let u = step as f32 * 0.1 - 1.;
                        let t = lid.center + lid.pupil_radius * u;
                        let dy = lid.iris_height * 0.72 * (1. - u * u).max(0.).sqrt();
                        let lo = (lid.iris_y() - dy).max(lid.low(t) + 0.002);
                        let hi = (lid.iris_y() + dy).min(lid.top(t));
                        assert!(hi >= lo, "pupil cut outside lid: {sharp} {tilt} {side} {u}");
                    }
                    let world = lid.x(0.22, side, lid.center);
                    assert!((side * world - 0.22).abs() < 0.025);
                    }
                }
            }
        }
    }
}
