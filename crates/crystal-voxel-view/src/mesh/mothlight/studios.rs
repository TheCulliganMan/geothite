//! Source-pixel joinery. The origin is the centre of the occupied floor.
//! Props and supporting furniture share a single camera cutaway range.
use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::{Quilt, residence::Fitting};

use crate::mesh::SurfaceMeshData;
use crate::mesh::housewares::{Model, Suite};
use crate::mesh::modeled_interiors::architecture_box;
use crate::scenery_finish::ATLAS_PAINT_UV;

#[path = "studios/instruments.rs"]
mod instruments;
#[path = "studios/shops.rs"]
mod shops;
#[path = "studios/textiles.rs"]
mod textiles;

type Paint = [f32; 3];
const DARK: Paint = [0.047, 0.016, 0.014];
const IRON: Paint = [0.014, 0.024, 0.045];
const OAK: Paint = [0.38, 0.122, 0.042];
const MAPLE: Paint = [0.7, 0.33, 0.099];
const WALNUT: Paint = [0.161, 0.045, 0.018];
const GOLD: Paint = [0.94, 0.512, 0.093];
const CREAM: Paint = [0.98, 0.843, 0.593];
const WHITE: Paint = [0.996, 0.969, 0.882];
const TEAL: Paint = [0.016, 0.215, 0.224];
const AQUA: Paint = [0.126, 0.607, 0.547];
const RED: Paint = [0.702, 0.055, 0.043];
const WINE: Paint = [0.307, 0.023, 0.064];
const BLUE: Paint = [0.031, 0.093, 0.203];

pub(super) fn install(piece: Fitting, out: &mut SurfaceMeshData, at: Vec3, unit: Vec3) {
    let mut s = Studio { out, at, unit };
    match piece {
        Fitting::Net => s.net(),
        Fitting::Easel => s.easel(),
        Fitting::Quilt => s.quilt(),
        Fitting::Loom => s.loom(),
        Fitting::Clock => s.clock(),
        Fitting::Piano => s.piano(28.),
        Fitting::Duet => s.piano(42.),
        Fitting::Bicycle => s.bicycle(),
        Fitting::Railway => s.railway(),
        Fitting::Galley => s.galley(),
        Fitting::Repairs => s.repairs(),
        Fitting::Bed => {
            if let Some(bed) = Model::bed(Quilt::Lake) {
                bed.put(s.out, at, unit * Vec3::new(1.48, 1., 1.), Quat::IDENTITY);
            }
        }
    }
}

pub(super) fn shop(
    display: crystal_render_api::timber::storefront::Display,
    address: [usize; 2],
    out: &mut SurfaceMeshData,
    at: Vec3,
    unit: Vec3,
) {
    Studio { out, at, unit }.display(display, address);
}

struct Studio<'a> {
    out: &'a mut SurfaceMeshData,
    at: Vec3,
    unit: Vec3,
}

impl Studio<'_> {
    fn prop(&mut self, kit: Suite, node: &str, pos: [f32; 3], scale: f32, angle: f32) {
        kit.attach(
            self.out,
            node,
            self.at + self.unit * Vec3::from_array(pos),
            self.unit * scale,
            Quat::from_rotation_y(angle),
        );
    }

    fn block(&mut self, center: [f32; 3], size: [f32; 3], paint: Paint) {
        let p = self.at + Vec3::from_array(center) * self.unit;
        let r = Vec3::from_array(size) * self.unit * 0.5;
        let a = p - r;
        let b = p + r;
        let start = self.out.positions.len();
        architecture_box(self.out, [a.x, b.x, a.y, b.y, a.z, b.z], paint);
        self.out.uvs[start..].fill(ATLAS_PAINT_UV);
    }

    fn rod(&mut self, a: [f32; 3], b: [f32; 3], width: f32, paint: Paint) {
        let (a, b) = (Vec3::from_array(a), Vec3::from_array(b));
        let v = b - a;
        let center = (a + b) * 0.5;
        let p = self.at + center * self.unit;
        let rotation = Quat::from_rotation_arc(Vec3::Y, v.normalize());
        let start = self.out.positions.len();
        self.block(center.to_array(), [width, v.length(), width], paint);
        for pos in &mut self.out.positions[start..] {
            *pos = (p + (rotation * ((Vec3::from_array(*pos) - p) / self.unit)) * self.unit)
                .to_array();
        }
        for n in &mut self.out.normals[start..] {
            *n = ((rotation * Vec3::from_array(*n)) / self.unit)
                .normalize()
                .to_array();
        }
    }

    fn rim(&mut self, [x, y, z]: [f32; 3], radius: f32, width: f32, paint: Paint) {
        let at = |i| {
            let a = TAU * i as f32 / 24.;
            [x + radius * a.cos(), y + radius * a.sin(), z]
        };
        for i in 0..24 {
            self.rod(at(i), at(i + 1), width, paint);
        }
    }

    // A two-drawer work surface. The four shoulders fit under the top.
    fn desk(&mut self, x: f32, z: f32, w: f32, d: f32, color: Paint) {
        for sign in [-1., 1.] {
            let side = x + sign * (w / 2. - 2.);
            for dz in [z - d / 2. + 2., z + d / 2. - 2.] {
                self.block([side, 4.3, dz], [1.7, 8.6, 1.7], WALNUT);
                self.block([side, 1., dz], [1.85, 0.6, 1.85], color);
            }
            self.block([side, 2.5, z], [1.1, 1.1, d - 4.], OAK);
            let front = z + d / 2. - 1.;
            self.block(
                [x + sign * (w / 4. - 0.7), 7.25, front],
                [w / 2. - 1.9, 2.2, 0.5],
                color,
            );
            self.block(
                [x + sign * (w / 4. - 0.7), 7.25, front + 0.4],
                [2.3, 0.5, 0.5],
                GOLD,
            );
        }
        self.block([x, 7.3, z], [w - 2.5, 2.9, d - 2.5], DARK);
        self.block([x, 9.1, z], [w, 1.4, d], OAK);
        self.block([x, 9.88, z], [w - 0.3, 0.24, d - 0.3], MAPLE);
    }

    fn stool(&mut self, x: f32, z: f32, w: f32, color: Paint) {
        for dx in [1. - w / 2., w / 2. - 1.] {
            for dz in [-2.1, 2.1] {
                self.block([x + dx, 2.2, z + dz], [1., 4.4, 1.], WALNUT);
            }
        }
        self.block([x, 4.5, z], [w, 1.2, 6.5], OAK);
        self.block([x, 5.45, z], [w - 0.5, 0.8, 6.], color);
        self.block([x, 5.2, z + 3.], [w - 0.5, 0.18, 0.1], GOLD);
    }

    fn galley(&mut self) {
        // Keep the flue at the back and the cold storage under the sink.
        // Both corners of the unit stay below the neighbouring bed or loom.
        self.prop(Suite::Kiln, "stove", [-7., 0., -2.], 0.89, 0.);
        self.prop(
            Suite::Stoneware,
            "kettle",
            [-3.64, 10.07, -1.17],
            0.62,
            TAU / 2.,
        );
        self.block([7.5, 5., -2.], [14.8, 10., 14.], TEAL);
        self.block([7.5, 5., 5.1], [13.6, 8.5, 0.4], DARK);
        for x in [4.1, 10.9] {
            self.block([x, 5., 5.5], [6.45, 8., 0.5], TEAL);
            self.block([x, 7.7, 6.], [3., 0.46, 0.6], GOLD);
        }
        self.block([7.5, 10.1, -2.], [15.6, 1.1, 15.], CREAM);
        self.block([6., 10.7, -1.], [8., 0.2, 7.], IRON);
        self.block([6., 10.84, -1.], [7.3, 0.15, 6.3], BLUE);
        self.block([6., 12.5, -5.5], [0.7, 4., 0.7], GOLD);
        self.block([6., 14.2, -4.1], [0.7, 0.7, 3.4], GOLD);
        self.prop(Suite::Stoneware, "cup", [12.4, 10.65, 1.], 0.45, 0.28);
        self.block([11., 8., 6.4], [3., 4.4, 0.3], CREAM);
        self.block([11., 6.6, 6.6], [3., 0.55, 0.2], RED);
        self.block([7.5, 16., -10.], [15., 1., 6.], WALNUT);
        for x in [1.5, 13.5] {
            self.block([x, 8., -11.8], [1., 16., 1.4], OAK);
        }
        self.prop(Suite::Stoneware, "jar", [4., 16.5, -10.], 0.46, 0.);
        self.prop(Suite::Florist, "leaf", [11., 16.5, -10.], 0.5, 0.);
        self.block([0., 0.22, 10.], [23., 0.3, 6.5], WINE);
        for x in [-10., 10.] {
            self.block([x, 0.4, 10.], [0.6, 0.12, 6.5], GOLD);
        }
    }

    fn repairs(&mut self) {
        self.desk(0., -2., 29., 21., BLUE);
        self.block([-2., 10.1, 0.], [19., 0.16, 13.], TEAL);
        self.prop(Suite::Study, "clock", [-8., 10.2, -3.], 0.61, 0.1);
        self.prop(Suite::BenchTools, "gear", [2., 10.2, 2.], 0.51, -0.15);
        self.prop(Suite::Study, "lamp", [10., 10., -7.], 0.69, -0.31);
        self.prop(Suite::Library, "paper", [10., 10., 2.], 0.46, 0.);
        for (x, z) in [(-9., 4.), (-4., 2.), (3., -4.)] {
            self.block([x, 10.42, z], [1.35, 0.42, 1.35], GOLD);
            self.block([x, 10.66, z], [0.53, 0.13, 0.53], DARK);
        }
        self.stool(-2., 12., 11., TEAL);
    }

    fn net(&mut self) {
        self.desk(0., 1., 29., 19., TEAL);
        for x in [-13., 13.] {
            self.block([x, 11., -9.], [1.3, 22., 1.6], WALNUT);
            self.block([x, 21.8, -9.], [1.9, 0.8, 2.1], GOLD);
        }
        self.block([0., 20.8, -9.], [28., 1., 1.2], OAK);
        // Open mesh. The lower edge curves forward over the bench.
        let knot = |i: usize, j: usize| {
            let x = -12. + (i * 2 + j % 2) as f32 * 1.15;
            let drop = 1. - (x / 13.).powi(2);
            [
                x,
                20.45 - 1.7 * j as f32 - drop,
                -8.18 + 0.08 * (j * j) as f32,
            ]
        };
        for j in 0..5 {
            for i in 0..10 {
                for s in 0..=1 {
                    self.rod(
                        knot(i + if j % 2 == 0 { s } else { 0 }, j),
                        knot(i + if j % 2 == 0 { 0 } else { s }, j + 1),
                        0.19,
                        CREAM,
                    );
                }
            }
        }
        for i in 0..6 {
            let [x, y, z] = knot(i * 2, 0);
            self.block(
                [x, y, z],
                [1.7, 1.56, 1.3],
                if i % 2 == 0 { RED } else { GOLD },
            );
            self.block([x, y, z + 0.04], [0.51, 1.59, 1.32], WHITE);
        }
        self.prop(Suite::Outfitter, "reel", [-8., 10., 2.], 0.58, 0.33);
        self.prop(Suite::Outfitter, "bait", [7.6, 10., 3.], 0.73, -0.18);
        self.prop(Suite::Stoneware, "jar", [10., 10., -3.8], 0.49, 0.);
        self.rod([-3., 10.35, 6.], [2., 10.35, 1.], 0.66, CREAM);
        self.stool(-4., 12., 9., TEAL);
    }

    fn easel(&mut self) {
        self.desk(8., 0., 13., 20., TEAL);
        self.prop(Suite::Stoneware, "paint", [8., 10., 4.], 0.69, 0.2);
        self.prop(Suite::Stoneware, "brushes", [10., 10., -5.], 0.83, 0.);
        for x in [-14., 0.] {
            self.rod([x, 0., 3.], [-7., 23., -2.], 1.3, OAK);
        }
        self.rod([-7., 0., -12.], [-7., 23., -2.], 1.25, WALNUT);
        self.block([-7., 8., 2.], [17., 1., 3.], MAPLE);
        self.block([-7., 15., 1.2], [15., 13., 1.4], CREAM);
        self.block([-7., 15., 1.99], [13.9, 12., 0.2], [0.95, 0.42, 0.204]);
        self.block([-7., 16.1, 2.18], [4., 4., 0.24], CREAM);
        self.block([-7., 11.8, 2.22], [13.9, 5.6, 0.22], TEAL);
        for i in 0..7 {
            let x = -13. + 2. * i as f32;
            let h = [3., 2.2, 1.6, 0.6, 0.7, 1.9, 2.7][i];
            self.block([x, 14. + h / 2., 2.4], [1.96, h, 0.2], BLUE);
        }
        for x in [-12., -10., -2.] {
            self.rod([x, 13., 2.65], [x, 18., 2.65], 0.48, IRON);
            for j in 0..3 {
                self.block(
                    [x, 17. - j as f32, 2.64],
                    [0.84 + j as f32 * 0.68, 1., 0.2],
                    IRON,
                );
            }
        }
        for (i, w) in [3., 5., 2.5, 1.5].into_iter().enumerate() {
            self.block([-7., 13.5 - i as f32, 2.58], [w, 0.334, 0.2], GOLD);
        }
        self.stool(-7., 10., 8.5, RED);
    }
}
