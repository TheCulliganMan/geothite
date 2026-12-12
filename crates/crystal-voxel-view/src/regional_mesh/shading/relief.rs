//! Shape the painted light on a curved surface, in pigment space. The
//! underlying ramp is common to the field, battle and alternate palettes.
use bevy::prelude::Vec3;

#[derive(Clone, Copy)]
pub(super) struct Relief {
    width: f32,
    rim: f32,
}

fn ramp(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

impl Relief {
    pub(super) fn new(name: &str, count: usize) -> Self {
        // Tiny expression lines and deliberately flat spots keep their
        // unbroken colors. Larger cheeks, shells and wings turn into shadow.
        // Slippers have a hand-painted throat and lip. Their second
        // pigment belongs to the leaves, even in the alternate palette.
        let width = if name.contains("/slipper-") {
            0.
        } else {
            ramp((count as f32 - 42.) / 99.)
        };
        let rim = if name.contains("/leaf-") {
            0.36
        } else if name.contains("/block-") {
            0.52
        } else {
            1.
        };
        Self { width, rim }
    }

    pub(super) fn paint(self, color: &mut [f32; 4], n: Vec3, shadow: f32) {
        let [paper, light, dark, _] = *color;
        let pigment = light + dark;
        let mut base = Vec3::new(paper, light, dark);
        if self.width > 0. && pigment > 0.001 {
            // Turn the lower plane toward the second pigment. Pure black
            // gives harsh gray shadows on pale yellows and flower petals.
            let lower = ramp((0.03 - n.y) * 3.6) * self.width;
            let turn = light * 0.245 * lower;
            base.y -= turn;
            base.z += turn;
            base *= 1. - 0.11 * lower;

            // A tilted band at the top softens the shape of the light
            // source. Keep the facing plane and narrow outlines clean.
            let up = n.x.mul_add(-0.28, n.y.mul_add(0.94, n.z * 0.19));
            let crown = ramp((up - 0.28) * 1.72);
            let edge = ramp(1. - (up - 0.89).abs() * 6.8);
            let glaze = self.width * (1. - shadow * 2.5).max(0.);
            let wash = glaze * (0.045 * crown + 0.099 * edge * self.rim);
            let reflected = dark * (0.096 * crown + 0.066 * edge * self.rim) * glaze;
            base.y += reflected;
            base.z -= reflected;
            base = base.lerp(Vec3::X, wash * pigment.min(1.));
        }
        color[..3].copy_from_slice(&(base * (1. - shadow)).to_array());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_stay_crisp_and_the_paint_fits_in_four_inks() {
        let detail = Relief::new("2/oval-4", 42);
        let dome = Relief::new("2/oval-6", 298);
        for swatch in [
            [1., 0., 0., 1.],
            [0., 1., 0., 1.],
            [0., 0., 1., 1.],
            [0., 0., 0., 1.],
            [0.12, 0.63, 0.25, 1.],
        ] {
            let mut pencil = swatch;
            detail.paint(&mut pencil, Vec3::Y, 0.);
            assert_eq!(pencil, swatch);
            for k in -40..=40 {
                let (a, b) = (k as f32 * 0.1).sin_cos();
                for shade in [0., 0.09, 0.33] {
                    let mut c = swatch;
                    dome.paint(&mut c, Vec3::new(a, b, 0.), shade);
                    assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
                    assert!(c[0] + c[1] + c[2] <= 1.00001);
                    assert_eq!(c[3], 1.);
                }
            }
        }
    }
    #[test]
    fn a_shell_reads_from_above_and_in_profile() {
        let shell = Relief::new("1/oval-12", 298);
        let mut crown = [0., 1., 0., 1.];
        let mut belly = crown;
        shell.paint(&mut crown, Vec3::Y, 0.);
        shell.paint(&mut belly, Vec3::NEG_Y, 0.);
        assert!(crown[0] > 0.08 && belly[2] > 0.18);
    }
}
