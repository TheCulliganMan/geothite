//! Model space is one source tile per unit. The pole is centered behind
//! the notice, with +Z facing the inscription and +Y pointing up.

use std::f32::consts::TAU;

use bevy::prelude::{Vec2, Vec3};

use super::super::{
    SurfaceMeshData, append_polygon, append_solid_quad, minnesota_gardens, modeled_interiors,
};
use super::Fixture;
use crate::city_lights;

type Paint = [f32; 3];
const IRON: Paint = [0.035, 0.085, 0.114];
const PATINA: Paint = [0.046, 0.325, 0.301];
const BRASS: Paint = [0.95, 0.521, 0.119];
const CREAM: Paint = [1.0, 0.912, 0.692];
const VERMILION: Paint = [0.97, 0.115, 0.041];
const CEDAR: Paint = [0.52, 0.21, 0.065];

pub(super) fn place(surface: &mut SurfaceMeshData, fixture: Fixture, origin: Vec3, scale: Vec3,snow:bool) {
    let mut model = Model {
        surface,
        origin,
        scale,snow,
    };
    match fixture {
        Fixture::Lanterns => model.lanterns(),
        Fixture::Clock => model.clock(),
        Fixture::Ring => model.lifebuoy(),
        Fixture::Banner(color) => model.banner(color),
        Fixture::Windsock => model.windsock(),
        Fixture::Flowers => model.flowers(),
        Fixture::Mailbox => model.mailbox(),
    }
}

struct Model<'a> {
    surface: &'a mut SurfaceMeshData,
    origin: Vec3,
    scale: Vec3,
    snow: bool,
}

impl Model<'_> {
    fn point(&self, p: Vec3) -> Vec3 {
        self.origin + p * self.scale
    }

    fn face(&mut self, corners: [Vec3; 4], [r, g, b]: Paint) {
        let points = corners.map(|v| self.point(v));
        let [a, b0, c, _] = points;
        let normal = (b0 - a).cross(c - a).normalize();
        append_solid_quad(
            self.surface,
            points.map(|v| v.to_array()),
            normal.to_array(),
            [r, g, b, 1.],
        );
    }

    fn block(&mut self, center: [f32; 3], size: [f32; 3], color: Paint) {
        let center = self.point(center.into());
        let half = Vec3::from_array(size) * self.scale * 0.5;
        let low = center - half;
        let high = center + half;
        modeled_interiors::architecture_box(
            self.surface,
            [low.x, high.x, low.y, high.y, low.z, high.z],
            color,
        );
    }

    fn glass(&mut self, center: [f32; 3], size: [f32; 3]) {
        let first = self.surface.positions.len();
        self.block(center, size, [1., 0.768, 0.359]);
        let end = self.surface.positions.len();
        city_lights::mark_window(self.surface, first..end, first, false);
    }

    fn post(&mut self, x: f32, height: f32, color: Paint) {
        self.block([x, 0.08, 0.], [0.47, 0.16, 0.47], IRON);
        self.block([x, 0.36, 0.], [0.31, 0.44, 0.31], color);
        self.block([x, 0.61, 0.], [0.36, 0.09, 0.36], BRASS);
        self.block(
            [x, (height + 0.6) * 0.5, 0.],
            [0.17, height - 0.6, 0.17],
            color,
        );
    }

    // Tapered copper cap and finial, standing clear of the four mullions.
    fn lamp(&mut self, x: f32, y: f32) {
        self.block([x, y, 0.], [0.55, 0.11, 0.55], BRASS);
        self.glass([x, y + 0.37, 0.], [0.43, 0.64, 0.43]);
        for dx in [-0.212, 0.212] {
            for dz in [-0.212, 0.212] {
                self.block([x + dx, y + 0.37, dz], [0.062, 0.65, 0.062], IRON);
            }
        }
        self.block([x, y + 0.71, 0.], [0.65, 0.09, 0.65], IRON);
        let peak = Vec3::new(x, y + 1., 0.);
        let edge = peak - Vec3::Y * 0.25;
        let corners = [
            Vec3::new(1., 0., 1.),
            Vec3::new(-1., 0., 1.),
            Vec3::new(-1., 0., -1.),
            Vec3::new(1., 0., -1.),
        ];
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            let roof=[edge+a*0.32,peak+a*0.066,peak+b*0.066,edge+b*0.32];
            self.face(roof,PATINA);
            if self.snow {
                // Powder on the existing copper roof only: preserve the
                // glass, frame, light emitter and exposed brass finial.
                self.face(roof.map(|p|p+Vec3::Y*0.019),[0.88,0.94,0.98]);
            }
        }
        self.block([x, y + 1.05, 0.], [0.144, 0.14, 0.144], BRASS);
    }

    fn lanterns(&mut self) {
        self.post(0., 3.13, IRON);
        self.block([0., 2.7, 0.], [0.33, 0.17, 0.33], PATINA);
        self.block([0., 3.05, 0.], [1.45, 0.14, 0.2], IRON);
        self.block([0., 3.23, 0.], [0.18, 0.23, 0.18], BRASS);
        for side in [-1., 1.] {
            self.block([side * 0.29, 2.87, 0.], [0.37, 0.23, 0.11], PATINA);
            self.lamp(side * 0.59, 3.17);
        }
    }

    // A vertical wheel around a horizontal axle. Each course joins two
    // circles in the radius/depth section, ordered from inner to outer.
    fn course(&mut self, [r0, z0]: [f32; 2], [r1, z1]: [f32; 2], striped: bool, paint: Paint) {
        for i in 0..16 {
            let a = radial(i, 16);
            let b = radial(i + 1, 16);
            let color = if striped && (i + 1) % 4 < 2 {
                CREAM
            } else {
                paint
            };
            self.face(
                [
                    wheel(a * r0, z0),
                    wheel(a * r1, z1),
                    wheel(b * r1, z1),
                    wheel(b * r0, z0),
                ],
                color,
            );
        }
    }

    fn lifebuoy(&mut self) {
        self.post(0., 3.75, CEDAR);
        self.block([0., 3.79, 0.], [0.31, 0.12, 0.31], CREAM);
        self.block([0., 3.56, 0.09], [0.125, 0.13, 0.37], IRON);
        // A hollow, faceted float with four bands continuing around its back.
        let section = [
            [0.4, 0.31],
            [0.5, 0.445],
            [0.68, 0.445],
            [0.79, 0.31],
            [0.68, 0.175],
            [0.5, 0.175],
            [0.4, 0.31],
        ];
        for ends in section.windows(2) {
            self.course(ends[0], ends[1], true, VERMILION);
        }
    }

    fn clock(&mut self) {
        self.post(0., 2.43, IRON);
        self.block([0., 2.24, 0.], [0.61, 0.19, 0.32], PATINA);
        self.block([0., 3.8, 0.], [0.23, 0.22, 0.23], BRASS);
        self.course([0.65, 0.235], [0.75, 0.235], false, BRASS);
        self.course([0.75, 0.235], [0.82, 0.15], false, PATINA);
        self.course([0.82, 0.15], [0.82, -0.17], false, IRON);
        for (z, color, normal) in [(0.228, CREAM, Vec3::Z), (-0.17, PATINA, Vec3::NEG_Z)] {
            let dial = std::array::from_fn::<_, 16, _>(|i| {
                let index = if z > 0. { i } else { 16 - i };
                let size = if z > 0. { 0.66 } else { 0.82 };
                (
                    self.point(wheel(radial(index, 16) * size, z)).to_array(),
                    [0.; 2],
                )
            });
            let first = self.surface.positions.len();
            append_polygon(
                self.surface,
                &dial,
                normal.to_array(),
                [color[0], color[1], color[2], 1.],
            );
            if z > 0. {
                let end = self.surface.positions.len();
                city_lights::mark_window(self.surface, first..end, first, false);
            }
        }
        for i in 0..12 {
            let p = wheel(radial(i, 12) * 0.555, 0.24);
            let size = if i % 3 == 0 { 0.125 } else { 0.072 };
            self.block(p.to_array(), [size, size, 0.035], IRON);
        }
        for (i, length) in [(1, 0.46), (5, 0.34)] {
            let arm = radial(i, 12);
            let width = arm.perp() * 0.048;
            self.face(
                [
                    wheel(-width, 0.264),
                    wheel(arm * length - width, 0.264),
                    wheel(arm * length + width, 0.264),
                    wheel(width, 0.264),
                ],
                IRON,
            );
        }
        self.block(
            wheel(Vec2::ZERO, 0.27).to_array(),
            [0.14, 0.14, 0.08],
            VERMILION,
        );
    }

    fn banner(&mut self, color: Paint) {
        self.post(-0.63, 3.42, IRON);
        self.lamp(-0.63, 3.46);
        self.block([0.1, 3.31, 0.], [1.67, 0.11, 0.115], BRASS);
        self.block([0.32, 2.75, 0.], [0.98, 1.1, 0.08], color);
        self.block([0.32, 2.31, 0.], [1., 0.075, 0.1], BRASS);
        // Four lozenges form a North Star on the hanging cloth.
        for side in [-1., 1.] {
            let center = Vec3::new(0.32, 2.82, side * 0.046);
            for i in 0..4 {
                let axis = radial(i, 4);
                let wing = axis.perp() * side * 0.105;
                self.face(
                    [
                        center,
                        center + (axis * 0.105 - wing).extend(0.),
                        center + (axis * 0.39).extend(0.),
                        center + (axis * 0.105 + wing).extend(0.),
                    ],
                    CREAM,
                );
            }
        }
    }

    fn windsock(&mut self) {
        self.post(-0.71, 3.81, IRON);
        self.block([-0.71, 3.84, 0.], [0.21, 0.15, 0.21], BRASS);
        self.block([-0.5, 3.51, 0.], [0.43, 0.075, 0.075], IRON);
        let point = |i, t: f32| {
            let p = radial(i, 8) * (0.32 - 0.2 * t);
            Vec3::new(-0.32 + 1.24 * t, 3.51 + p.x - t * t * 0.61, p.y)
        };
        for band in 0..5 {
            let a = band as f32 / 5.;
            let b = (band + 1) as f32 / 5.;
            for i in 0..8 {
                self.face(
                    [point(i, a), point(i + 1, a), point(i + 1, b), point(i, b)],
                    if band % 2 == 0 { VERMILION } else { CREAM },
                );
            }
        }
    }

    fn mailbox(&mut self) {
        const ENAMEL: Paint = [0.037, 0.209, 0.501];
        self.post(0., 2.18, CEDAR);
        self.block([0., 2.19, 0.], [1.28, 0.13, 1.12], CEDAR);
        self.block([0., 2.52, 0.], [1.04, 0.55, 1.04], ENAMEL);
        // Rolled top and a raised red pickup flag on the right cheek.
        let arch = |i, z| (radial(i, 16) * 0.52 + Vec2::Y * 2.79).extend(z);
        for i in 0..8 {
            self.face([arch(i,0.52),arch(i,-0.52),arch(i+1,-0.52),arch(i+1,0.52)],ENAMEL);
            if self.snow&&(2..6).contains(&i) {
                // Rolled blue enamel roof, snow only on its upper arcs.
                self.face([arch(i,0.5),arch(i,-0.5),arch(i+1,-0.5),arch(i+1,0.5)].map(|p|p+Vec3::Y*0.023),[0.89,0.95,0.99]);
            }
        }
        for side in [-1., 1.] {
            let cap = std::array::from_fn::<_, 9, _>(|i| {
                let p = arch(if side > 0. { i } else { 8 - i }, side * 0.52);
                (self.point(p).to_array(), [0.; 2])
            });
            append_polygon(
                self.surface,
                &cap,
                [0., 0., side],
                [ENAMEL[0], ENAMEL[1], ENAMEL[2], 1.],
            );
        }
        self.block([0., 2.79, 0.53], [0.79, 0.21, 0.05], BRASS);
        self.block([0., 2.78, 0.56], [0.68, 0.106, 0.024], IRON);
        self.block([0.57, 2.97, 0.11], [0.11, 0.97, 0.095], VERMILION);
        self.block([0.725, 3.36, 0.11], [0.42, 0.27, 0.11], VERMILION);
        self.block([0.57, 2.56, 0.11], [0.2, 0.18, 0.19], BRASS);
    }

    fn flowers(&mut self) {
        for x in [-0.63, 0.63] {
            self.block([x, 0.4, 0.], [0.15, 0.8, 0.36], IRON);
        }
        self.block([0., 1.01, 0.], [1.78, 0.49, 0.75], CEDAR);
        self.block([0., 1.24, 0.], [1.87, 0.11, 0.84], BRASS);
        self.block([0., 1.29, 0.], [1.66, 0.065, 0.69], [0.108, 0.047, 0.019]);
        if self.snow {
            self.block([0.,1.337,0.],[1.63,0.03,0.66],[0.94,0.97,0.99]);
            for (x,z) in [(-0.58,0.09),(0.,-0.07),(0.58,0.09)] {
                for (dx,h) in [(-0.07,0.18),(0.,0.28),(0.07,0.21)] {
                    self.block([x+dx,1.35+h*0.5,z],[0.028,h,0.028],[0.43,0.29,0.16]);
                }
            }
            return;
        }
        for (x, z, angle, color) in [
            (-0.58, 0.09, 0.5, [0.93, 0.026, 0.128, 1.]),
            (0., -0.07, 1.4, [1., 0.94, 0.78, 1.]),
            (0.58, 0.09, 3.1, [0.93, 0.026, 0.128, 1.]),
        ] {
            let root = self.point(Vec3::new(x, 1.32, z));
            minnesota_gardens::perennial(self.surface, root, self.scale.y * 0.82, angle, color);
        }
    }
}

fn radial(i: usize, n: usize) -> Vec2 {
    Vec2::from_angle(TAU * (i % n) as f32 / n as f32)
}

fn wheel(p: Vec2, z: f32) -> Vec3 {
    Vec3::new(p.x, p.y + 2.98, z)
}
