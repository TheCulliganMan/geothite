//! The service changes along the two rows of tables. The four places,
//! raspberry plate and chair positions all belong to the original drawing.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::mothlight::{Linen, Setting};

use super::Joinery;
use crate::mesh::housewares::{self, Prop, Suite};

// The gilt rims of the plates leave a circle of radius 6.56 at the center.
// Turn spouts toward the gap between plates.
fn centerpiece(setting: Setting) -> Prop {
    let (suite, name, angle, scale) = match setting {
        Setting::Lamp => (Suite::Supper, "Lamp", 0., 1.),
        Setting::Tea => (Suite::Stoneware, "teapot", 0.12, 0.96),
        Setting::Daisies => (Suite::Florist, "potdaisy", -0.35, 0.88),
        Setting::Waffles => (Suite::Pantry, "waffle", 0.18, 1.1),
        Setting::Bread => (Suite::Pantry, "bread", -0.36, 1.),
        Setting::Fruit => (Suite::Pantry, "fruit", 0.53, 1.2),
        Setting::Pie => (Suite::Pantry, "pie", -0.25, 1.08),
        Setting::Pitcher => (Suite::Stoneware, "pitcher", -0.14, 1.12),
    };
    Prop::new(suite, name, [0.; 3]).turned(angle, scale)
}

fn dye(colors: &mut [[f32; 4]], linen: Linen) {
    // Only the blue linen in the table model changes. Preserve the folds,
    // white porcelain, teal rims, gold embroidery and walnut pedestal.
    for [r, g, b, _] in colors {
        if *b > 1.5 * *r && *b > 1.25 * *g {
            [*r, *g, *b] = match linen {
                Linen::Spruce => [*r, *b * 0.78, *b * 0.61],
                Linen::Cranberry => [*b, *r, *g * 0.67],
                Linen::Midnight => continue,
            };
        }
    }
}

impl Joinery<'_> {
    pub(super) fn dining(&mut self, setting: Setting, clue: bool, napkins: bool) {
        self.floor(8, 8);
        let at = Vec3::from_array(self.point([4., 0., 4.]));
        let unit = housewares::unit(&self.grid);
        let out = &mut self.mesh.solid;
        let set = Suite::Supper;
        let first = out.positions.len();
        set.attach(out, "Linen", at, unit, Quat::IDENTITY);
        dye(&mut out.colors[first..], setting.linen());
        let cloth = at + unit * Vec3::Y * 14.781;
        let centerpiece = centerpiece(setting);
        if centerpiece.ready() {
            centerpiece.install(out, cloth, unit);
        } else {
            set.attach(out, "Lamp", cloth, unit, Quat::IDENTITY);
        }
        if clue {
            // The northwest plate sits on the read event at (3, 13).
            let plate = cloth + unit * Vec3::new(-7.26, 0., -7.26);
            set.attach(out, "Raspberry", plate, unit, Quat::IDENTITY);
        } else if napkins {
            set.attach(out, "Napkins", cloth, unit, Quat::IDENTITY);
        }
        out.cutaway_ranges.push(first..out.positions.len());
        // Chairs occupy the four offset wall squares. Leave all corners open.
        for (x, z, yaw) in [
            (-8., -24., 0.),
            (24., -8., -FRAC_PI_2),
            (8., 24., PI),
            (-24., 8., FRAC_PI_2),
        ] {
            let start = out.positions.len();
            let chair = at + unit * Vec3::new(x, 0., z);
            set.attach(out, "Bentwood", chair, unit, Quat::from_rotation_y(yaw));
            out.cutaway_ranges.push(start..out.positions.len());
        }
    }
}
