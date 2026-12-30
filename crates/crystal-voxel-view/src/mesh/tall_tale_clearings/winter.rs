//! Stillroot Grove. A trail of soft impressions leads to three snow shelves.

use std::f32::consts::TAU;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::minnesota_places::stillroot::{Clue, TRACKS};

use super::{ATLAS_PAINT_UV, Clearing, GridGeometry, TerrainMeshData, radial};

const ICE: Vec3 = Vec3::new(0.405, 0.61, 0.72);
const SNOW: Vec3 = Vec3::new(0.87, 0.943, 0.987);
const SHALE: Vec3 = Vec3::new(0.162, 0.212, 0.274);
const MOSS: Vec3 = Vec3::new(0.019, 0.316, 0.194);

pub(super) fn trail(mesh: &mut TerrainMeshData, origin: IVec2, grid: &GridGeometry, scale: Vec3) {
    for &(x, y, side) in TRACKS {
        let Ok(u) = usize::try_from(x / 8 - origin.x) else {
            continue;
        };
        let Ok(v) = usize::try_from(y / 8 - origin.y) else {
            continue;
        };
        if u >= grid.width || v >= grid.height {
            continue;
        }
        let base = mesh.footing_heights[v * grid.width + u];
        if !base.is_finite() {
            continue;
        }
        let (w, _, n, _) = grid.bounds(u, v);
        let mut mark = Clearing {
            mesh: &mut mesh.solid,
            anchor: Vec3::new(w, base, n),
            scale,
            snow: 1.,
        };
        mark.track(
            Vec3::new((x % 8) as f32, 0.23, (y % 8) as f32),
            0.58,
            side as f32,
        );
    }
}

impl Clearing<'_> {
    pub(super) fn stone(&mut self, kind: Clue) {
        let (height, phase) = match kind {
            Clue::Timber => (8.4, 0.3),
            Clue::Cast => (6.7, 1.2),
            Clue::Moss => (16.9, 2.7),
        };
        // Flat enough for a clear track, with a chipped lower edge and
        // a soft overhang of snow on the shoulder.
        let top = Vec3::new(16., height, 16.);
        for i in 0..20 {
            let section = |k: i32| {
                let a = TAU * k as f32 / 20.;
                let v = radial(a);
                let shoulder = 1. + 0.064 * (3. * a + phase).cos();
                let rim = Vec3::new(v.x * 13.7, 0., v.z * 12.6) * shoulder;
                let chip = 1.04 + 0.049 * (7. * a - phase).sin();
                let at = |p: Vec3, h| top + p + Vec3::Y * h;
                [
                    at(rim * chip, -height - 0.71),
                    at(
                        rim * (chip + 0.015),
                        -height * (0.55 + 0.19 * (a + phase).sin()),
                    ),
                    at(rim * 0.92, -2.2 + 0.49 * (5. * a).sin()),
                    at(rim * 0.97, -1.36),
                    at(rim * 0.83, 0.),
                    top,
                ]
            };
            let left = section(i);
            let right = section(i + 1);
            let face = left[1] - top + right[1] - top;
            let grain = 0.93 + 0.16 * (i as f32 * 8.27).cos();
            let rows = [SHALE * 0.51, SHALE, SHALE * 1.34, ICE, SNOW, SNOW];
            for j in 0..5 {
                let k = if j < 2 { grain } else { 1. };
                let lo = rows[j] * k;
                let hi = rows[j + 1] * k;
                self.face(
                    [left[j], right[j], right[j + 1], left[j + 1]],
                    Vec3::new(face.x, 4., face.z),
                    [lo, lo, hi, hi],
                    ATLAS_PAINT_UV,
                );
            }
        }
        match kind {
            Clue::Cast => self.track(top + Vec3::new(2.66, 0.17, 3.4), 1.27, 1.),
            Clue::Timber => {
                self.birch(
                    top + Vec3::new(-10., 4.6, -8.),
                    top + Vec3::new(9., 4.1, 8.),
                    5.1,
                );
                self.birch(
                    top + Vec3::new(-1., 6.6, 0.),
                    top + Vec3::new(3., 12., -4.),
                    1.48,
                );
            }
            Clue::Moss => self.drape(top),
        }
    }

    fn track(&mut self, at: Vec3, size: f32, side: f32) {
        let deep = if size > 1. {
            Vec3::new(0.027, 0.253, 0.266)
        } else {
            SHALE * 1.64
        };
        let turn = Quat::from_rotation_y(-side * 0.127);
        let mut dent = |center: Vec3, w: f32, d: f32| {
            let mid = at + turn * center * size;
            let edge = |i: i32| {
                let (s, c) = (TAU * i as f32 / 12.).sin_cos();
                mid + turn * Vec3::new(w * c, 0.26 + 0.073 * s, d * s) * size
            };
            for i in 0..12 {
                let a = edge(i);
                let b = edge(i + 1);
                self.face(
                    [mid, a, b, mid],
                    Vec3::Y,
                    [deep, ICE, ICE, deep],
                    ATLAS_PAINT_UV,
                );
                let lip = |v: Vec3| mid.lerp(v, 1.23) - Vec3::Y * (size * 0.29);
                self.face(
                    [a, b, lip(b), lip(a)],
                    Vec3::Y,
                    [ICE, ICE, SNOW, SNOW],
                    ATLAS_PAINT_UV,
                );
            }
        };
        dent(Vec3::ZERO, 4.1, 3.23);
        for i in -2..=2 {
            let a = i as f32 * 0.49;
            dent(Vec3::new(6. * a.sin(), 0., -6. * a.cos()), 0.87, 1.28);
        }
    }

    fn birch(&mut self, start: Vec3, end: Vec3, radius: f32) {
        let bark = Vec3::new(0.734, 0.744, 0.693);
        let eye = Vec3::new(0.048, 0.048, 0.052);
        let grain = Vec3::new(0.82, 0.384, 0.124);
        let axis = (end - start).normalize();
        let turn = Quat::from_rotation_arc(Vec3::Y, axis);
        let side = |i| {
            let a = TAU * i as f32 / 16.;
            turn * radial(a) * radius * (1. + 0.05 * (a * 3.).sin())
        };
        for i in 0..16 {
            let a = side(i);
            let b = side(i + 1);
            let color = if a.y > 0.67 * radius { SNOW } else { bark };
            self.face(
                [start + a, start + b, end + b * 0.88, end + a * 0.88],
                a + b,
                [color * 0.82, color, color, color * 0.88],
                ATLAS_PAINT_UV,
            );
            if radius > 2. {
                for j in 0..3 {
                    let t = 0.11 + 0.31 * j as f32 + 0.016 * ((i * 13 + j) % 7) as f32;
                    let at = |f: f32, v: Vec3| start.lerp(end, f) + v * (1.031 - 0.12 * f);
                    self.face(
                        [
                            at(t, a),
                            at(t + 0.019, b),
                            at(t + 0.034, b),
                            at(t + 0.059, a),
                        ],
                        a + b,
                        [eye, SHALE, SHALE, eye],
                        ATLAS_PAINT_UV,
                    );
                }
            }
            self.face(
                [start, start + a, start + b, start],
                -axis,
                [SHALE; 4],
                ATLAS_PAINT_UV,
            );
            for (r, s, tint) in [
                (0., 0.16, grain * 0.49),
                (0.16, 0.39, grain),
                (0.39, 0.46, grain * 0.67),
                (0.46, 0.73, grain * 1.21),
                (0.73, 0.81, grain),
                (0.81, 0.88, eye),
            ] {
                self.face(
                    [end + a * r, end + b * r, end + b * s, end + a * s],
                    axis,
                    [tint; 4],
                    ATLAS_PAINT_UV,
                );
            }
        }
    }

    fn drape(&mut self, top: Vec3) {
        for (i, length) in [9., 14., 10., 8.].into_iter().enumerate() {
            let a = 1.29 + 0.34 * i as f32;
            let dir = radial(a);
            let right = dir.cross(Vec3::Y);
            let root = top + dir * 8. + Vec3::Y * 0.34;
            let limb = |t: f32| {
                top + dir * (13.51 + 1.51 * t) - Vec3::Y * (length * t - 0.22)
                    + right * (0.77 * (t * 7. + a).sin())
            };
            let mut last = root;
            for j in 0..=8 {
                let t = j as f32 / 8.;
                let next = limb(t);
                let wide = right * (1.92 - 1.4 * t);
                let color = MOSS * (1.46 - 0.84 * t);
                self.face(
                    [
                        last - wide,
                        last + wide,
                        next + wide * 0.93,
                        next - wide * 0.93,
                    ],
                    if j == 0 { Vec3::Y } else { dir },
                    [color, color * 1.33, color, color * 0.68],
                    ATLAS_PAINT_UV,
                );
                if j != 0 {
                    let tip = next + dir * 1.1 + wide * if j % 2 == 0 { 1.45 } else { -1.45 };
                    self.face(
                        [last, tip + Vec3::Y * 0.46, tip, next],
                        dir + Vec3::Y,
                        [MOSS, MOSS * 2.16, color, color],
                        ATLAS_PAINT_UV,
                    );
                }
                last = next;
            }
        }
    }
}
