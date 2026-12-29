//! Small wind-powered sculptures. A unit is one 8px cell. Each piece is
//! built around its actual moving joint, with the plinth in a separate mesh.

use std::f32::consts::TAU;

use bevy::prelude::{Quat, Vec2, Vec3};

use crate::mesh::SurfaceMeshData;

#[derive(Clone, Copy)]
pub(super) enum Form {
    Mill(usize),
    Wheel(usize),
    Bloom(usize),
    Snowflake(usize),
    Sloop,
    Signals,
    Kite,
    WinonaKite,
    Glider,
    MilleLacsGlider,
    Balloon,
}

#[derive(Clone, Copy)]
pub(super) struct Design {
    pub(super) form: Form,
    pub(super) colors: [u32; 2],
}

const WINONA_KITE_SCALE: f32 = 0.55;
const MILLE_LACS_GLIDER_SCALE: f32 = 0.48;

const CREAM: u32 = 0xfff3cc;
const BRASS: u32 = 0xffb935;
const IRON: u32 = 0x203a52;
const BRONZE: u32 = 0xab572b;

impl Form {
    pub(super) fn pivot(self) -> Vec3 {
        match self {
            Self::Signals => Vec3::new(-0.78, 3.66, 0.),
            Self::Kite
            | Self::WinonaKite
            | Self::Glider
            | Self::MilleLacsGlider
            | Self::Balloon => Vec3::new(0.78, 1.76, 0.),
            _ => Vec3::new(0., 3.45, 0.49),
        }
    }

    pub(super) fn rotation(self, time: f32, phase: f32) -> Quat {
        let gust = (time * 1.26 + phase).sin();
        let breeze = (time * 0.71 + phase * 1.6).sin();
        match self {
            Self::Kite
            | Self::WinonaKite
            | Self::Glider
            | Self::MilleLacsGlider
            | Self::Balloon => {
                let lift = if matches!(self, Self::Balloon) {
                    0.07
                } else {
                    0.16
                };
                Quat::from_rotation_x(0.07 * breeze)
                    * Quat::from_rotation_z(0.11 + lift * gust)
                    * Quat::from_rotation_y(0.29 * breeze)
            }
            Self::Sloop => {
                // Swivel around the keel. The sail heels when the gust catches it.
                Quat::from_rotation_y(0.55 * breeze)
                    * Quat::from_rotation_x(0.17 * gust)
                    * Quat::from_rotation_z(0.08 * (time * 1.6 + phase).sin())
            }
            Self::Signals => {
                Quat::from_rotation_y(breeze * 0.27)
                    * Quat::from_rotation_z(-0.18 + gust * 0.16 + 0.05 * (4.1 * time + phase).sin())
            }
            _ => {
                let speed = match self {
                    Self::Mill(_) => TAU / 4.,
                    Self::Wheel(_) => 0.56,
                    Self::Snowflake(_) => 0.42,
                    _ => 0.82,
                };
                Quat::from_rotation_z(phase - speed * (time + 0.34 * gust + 0.46 * breeze))
            }
        }
    }

    pub(super) fn pedestal(self) -> SurfaceMeshData {
        let pivot = self.pivot();
        let foot = Vec3::X * pivot.x;
        let head = foot + Vec3::Y * pivot.y;
        let mut m = Sculpture::default();
        m.rod(foot, head, 0.068, IRON);
        m.rod(foot, foot + Vec3::Y * 0.45, 0.16, BRONZE);
        m.rod(head - Vec3::Y * 0.23, head + Vec3::Y * 0.08, 0.097, BRASS);
        if pivot.z > 0. {
            m.rod(head, pivot, 0.086, IRON);
        }
        m.0
    }
}

impl Design {
    /// Small glass bulbs follow the actual spokes, spars, seams and knots.
    /// Local offsets are relative to the same joint as the painted faces.
    pub(super) fn lights(self) -> SurfaceMeshData {
        let mut m = Sculpture::default();
        let mut lamp = |p: Vec3, color: u32| {
            let r = 0.107;
            let ring = [Vec3::Y, Vec3::X, Vec3::NEG_Y, Vec3::NEG_X, Vec3::Y];
            for pair in ring.windows(2) {
                for side in [-1., 1.] {
                    m.face(
                        [p + pair[0] * r, p + pair[1] * r, p + Vec3::Z * r * side],
                        color,
                    );
                }
            }
        };
        let [a, b] = self.colors;
        match self.form {
            Form::Kite | Form::WinonaKite => {
                let cross = Vec3::new(-0.34, 4.12, 0.);
                lamp(cross + Vec3::Z * 0.29, CREAM);
                lamp(cross + Vec3::Y * 0.94, CREAM);
                lamp(cross - Vec3::Y * 1.22, CREAM);
                for side in [-1., 1.] {
                    lamp(cross + Vec3::X * side * 0.86, b);
                }
            }
            Form::Balloon => {
                for (center, paint) in BALLOONS.into_iter().zip([a, BRASS, b]) {
                    lamp(center - Vec3::Y * 0.69, paint);
                    lamp(center + Vec3::new(0., 0.35, 0.41), CREAM);
                }
            }
            Form::Glider | Form::MilleLacsGlider => {
                let center = Vec3::new(-0.36, 3.67, 0.);
                lamp(center + Vec3::Y * 1.18, CREAM);
                for side in [-1., 1.] {
                    let wing = center + Vec3::new(1.36 * side, -0.49, -0.23);
                    lamp(wing, b);
                    lamp(wing.lerp(center + Vec3::Y * 1.18, 0.5), CREAM);
                }
            }
            Form::Sloop => {
                lamp(MASTHEAD, CREAM);
                for end in [STERN, BOW] {
                    lamp(end, BRASS);
                }
                for (tip, color) in [MAIN, JIB].into_iter().zip([b, a]) {
                    lamp(tip, color);
                }
            }
            Form::Signals => {
                for i in 0..=4 {
                    let x = i as f32 * 0.5;
                    lamp(
                        Vec3::new(x, 0.06 * x * x, 0.23 * (x * 3.7).sin()),
                        if i % 2 == 0 { CREAM } else { a },
                    );
                }
            }
            Form::Mill(n) | Form::Wheel(n) | Form::Snowflake(n) | Form::Bloom(n) => {
                for i in 0..n {
                    let rim = Vec2::from_angle(TAU * i as f32 / n as f32).extend(0.);
                    lamp(
                        rim * 0.91 + Vec3::Z * 0.04,
                        if i % 2 == 0 { CREAM } else { b },
                    );
                }
            }
        }
        self.compact_notice_art(m.0)
    }

    pub(super) fn moving(self) -> SurfaceMeshData {
        let [a, b] = self.colors;
        let mut m = Sculpture::default();
        match self.form {
            Form::Kite | Form::WinonaKite => m.kite(a, b),
            Form::Glider | Form::MilleLacsGlider => m.glider(a, b),
            Form::Sloop => m.sloop(a, b),
            Form::Signals => m.signals(a, b),
            Form::Balloon => {
                for (point, paint) in BALLOONS.into_iter().zip([a, BRASS, b]) {
                    m.balloon(point, paint);
                }
            }
            Form::Wheel(n) | Form::Mill(n) | Form::Snowflake(n) | Form::Bloom(n) => {
                for i in 0..n {
                    let angle = TAU * i as f32 / n as f32;
                    let u = Vec2::from_angle(angle);
                    let along = u.extend(0.);
                    let across = u.perp().extend(0.);
                    let color = if i % 2 == 0 { a } else { b };
                    let tip = along * 1.04;
                    match self.form {
                        Form::Mill(4) => m.mankato_vane(along, across, color),
                        Form::Mill(_) => {
                            // A folded vane catches light along its curled return.
                            let fold = along * 0.51 + across * 0.46 + Vec3::Z * 0.17;
                            let back = along * 0.79 - across * 0.17;
                            m.face([Vec3::ZERO, back, tip, fold], color);
                            m.face([Vec3::ZERO, fold, along * 0.16 + across * 0.36], CREAM);
                        }
                        Form::Bloom(_) => {
                            let width = across * (1.98 / n as f32);
                            let bud = tip * 0.75;
                            let root = along * 0.15 - Vec3::Z * 0.08;
                            let vein = tip * 0.62 + Vec3::Z * 0.12;
                            for side in [-1., 1.] {
                                let edge = bud + width * side;
                                m.face([root, edge, vein], color);
                                m.face([vein, edge, tip], if i % 2 == 0 { b } else { a });
                            }
                        }
                        Form::Snowflake(_) => {
                            m.rod(Vec3::ZERO, tip, 0.048, b);
                            for side in [-1., 1.] {
                                m.rod(tip * 0.51, tip * 0.78 + across * side * 0.23, 0.046, a);
                                m.face(
                                    [tip * 0.74, tip * 0.89 + across * 0.1 * side, tip * 1.08],
                                    a,
                                );
                            }
                        }
                        Form::Wheel(_) => {
                            let next = Vec2::from_angle(angle + TAU / n as f32).extend(0.);
                            m.rod(Vec3::ZERO, along * 0.87, 0.043, BRONZE);
                            m.rod(along * 0.76, next * 0.76, 0.055, BRASS);
                            let blade = along * 0.86;
                            let lip = across * 0.173;
                            let depth = Vec3::Z * 0.16 + along * 0.13;
                            m.face(
                                [
                                    blade - lip - depth,
                                    blade + lip - depth,
                                    blade + lip + depth,
                                    blade - lip + depth,
                                ],
                                color,
                            );
                            m.face(
                                [
                                    blade - lip + depth,
                                    blade + lip + depth,
                                    blade * 0.79 + lip + depth,
                                    blade * 0.79 - lip + depth,
                                ],
                                color,
                            );
                        }
                        _ => unreachable!("radial ornament"),
                    }
                }
                m.rod(-Vec3::Z * 0.18, Vec3::Z * 0.14, 0.24, IRON);
                m.rod(Vec3::Z * 0.14, Vec3::Z * 0.24, 0.17, BRASS);
            }
        }
        self.compact_notice_art(m.0)
    }
    /// Winona's dense notice square places the kite immediately foreground
    /// of the player. Keep its animated tether pivot and whole kite motif,
    /// but use a compact physical model instead of the huge town spectacle.
    /// Mille Lacs has similarly modest blue lake notices. Both moving
    /// sculptures and their lights share a compact local transform.
    fn compact_notice_art(self, mut mesh: SurfaceMeshData) -> SurfaceMeshData {
        let scale = match self.form {
            Form::WinonaKite => WINONA_KITE_SCALE,
            Form::MilleLacsGlider => MILLE_LACS_GLIDER_SCALE,
            _ => 1.,
        };
        if scale != 1. {
            for p in &mut mesh.positions {
                for v in p {
                    *v *= scale;
                }
            }
        }
        mesh
    }
}

const BALLOONS: [Vec3; 3] = [
    Vec3::new(-0.74, 3.35, -0.24),
    Vec3::new(0.16, 3.97, -0.07),
    Vec3::new(0.11, 2.85, 0.37),
];

// The two lake towns commission the same brass weather vane in local colors.
const STERN: Vec3 = Vec3::new(-1.06, 0.45, 0.);
const BOW: Vec3 = Vec3::new(1.12, 0.51, 0.);
const MASTHEAD: Vec3 = Vec3::new(0., 2.11, 0.);
const MAIN: Vec3 = Vec3::new(-0.96, 0.68, 0.);
const JIB: Vec3 = Vec3::new(0.87, 0.76, 0.);

#[derive(Default)]
struct Sculpture(SurfaceMeshData);

impl Sculpture {
    fn face<const N: usize>(&mut self, points: [Vec3; N], paint: u32) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        let index = self.0.positions.len() as u32;
        let [_, r, g, b] = paint.to_be_bytes();
        let bevy::color::LinearRgba {
            red: r,
            green: g,
            blue: b,
            ..
        } = bevy::color::Color::srgb_u8(r, g, b).to_linear();
        self.0.positions.extend(points.map(|p| p.to_array()));
        self.0.colors.extend([[r, g, b, 1.]; N]);
        self.0.normals.extend([normal.to_array(); N]);
        self.0.uvs.extend([[0., 0.]; N]);
        for i in 1..N as u32 - 1 {
            self.0.indices.extend([index, index + i, index + i + 1]);
        }
    }

    fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, color: u32) {
        let (u, v) = (b - a).normalize().any_orthonormal_pair();
        let circle = |i| {
            let (sin, cos) = (TAU * (i % 6) as f32 / 6.).sin_cos();
            radius * (cos * u + sin * v)
        };
        for i in 0..6 {
            let p = circle(i);
            let q = circle(i + 1);
            self.face([a + p, a + q, b + q, b + p], color);
            self.face([b, b + p, b + q], color);
        }
    }

    fn mankato_vane(&mut self, along: Vec3, across: Vec3, enamel: u32) {
        // Four-piece civic wind sculpture. The old two coplanar folds read
        // as cardboard. Give the authentic lilac/lemon vanes curved metal
        // across their width, rolled edges, a return and a spoke connection.
        // Every radial section stays inside the former rotating footprint.
        const RINGS: [(f32, f32, f32, f32); 7] = [
            (0.20, 0.02, 0.085, 0.028),
            (0.32, 0.09, 0.15, 0.070),
            (0.48, 0.15, 0.22, 0.115),
            (0.64, 0.16, 0.25, 0.126),
            (0.79, 0.08, 0.21, 0.084),
            (0.91, 0.0, 0.13, 0.040),
            (1.02, -0.06, 0.038, 0.012),
        ];
        let point = |(r, sweep, w, depth): (f32, f32, f32, f32), v: f32, front: bool| {
            // Curved cross-section: gentle cup on the main metal face,
            // returned trailing edge with increased depth as the vane curls.
            let curl = (1. - v * v) * 0.052 + v * 0.078;
            let z = depth + curl - 0.052 + if front { 0.009 } else { -0.009 };
            along * r + across * (sweep + w * v) + Vec3::Z * z
        };
        let cols = [-1., -0.62, 0., 0.62, 1.];
        for pair in RINGS.windows(2) {
            for c in cols.windows(2) {
                let p = point(pair[0], c[0], true);
                let q = point(pair[1], c[0], true);
                let r = point(pair[1], c[1], true);
                let s = point(pair[0], c[1], true);
                self.face([p, q, r, s], enamel);
                self.face(
                    [
                        point(pair[0], c[1], false),
                        point(pair[1], c[1], false),
                        point(pair[1], c[0], false),
                        point(pair[0], c[0], false),
                    ],
                    enamel,
                );
            }
            for edge in [-1., 1.] {
                let a = point(pair[0], edge, true);
                let b = point(pair[1], edge, true);
                let d = point(pair[0], edge, false);
                let c = point(pair[1], edge, false);
                self.face([a, b, c, d], BRONZE);
                // Narrow folded brass edge catches light without a giant gold
                // decoration; it is connected continuously along each return.
                self.rod(a, b, 0.014, BRASS);
            }
        }
        for ring in [RINGS[0], RINGS[6]] {
            for c in cols.windows(2) {
                self.face(
                    [
                        point(ring, c[0], true),
                        point(ring, c[1], true),
                        point(ring, c[1], false),
                        point(ring, c[0], false),
                    ],
                    BRONZE,
                );
            }
        }
        let mount = along * 0.20 + Vec3::Z * 0.027;
        self.rod(Vec3::ZERO, mount, 0.055, IRON);
        self.rod(mount, along * 0.91 + Vec3::Z * 0.04, 0.021, BRONZE);
    }
    fn kite(&mut self, a: u32, b: u32) {
        let cross = Vec3::new(-0.34, 4.12, 0.);
        let chest = cross + Vec3::Z * 0.28;
        let head = cross + Vec3::Y * 0.94;
        let tail = cross - Vec3::Y * 1.22;
        self.rod(Vec3::ZERO, chest, 0.018, CREAM);
        for (side, color, panel) in [(-1., a, b), (1., b, a)] {
            let wing = cross + Vec3::X * side * 0.86;
            self.face([head, wing, chest], color);
            self.face([tail, chest, wing], panel);
            self.rod(head, wing, 0.028, BRASS);
            self.rod(wing, tail, 0.026, BRASS);
            self.rod(chest, wing, 0.024, CREAM);
        }
        self.rod(head, chest, 0.024, CREAM);
        self.rod(chest, tail, 0.023, CREAM);
        let mut last = tail;
        for (i, color) in [a, CREAM, b, BRASS].into_iter().enumerate() {
            let point = last + Vec3::new(0.21 + 0.13 * (i as f32).sin(), -0.39, 0.04);
            self.rod(last, point, 0.018, IRON);
            for s in [-1., 1.] {
                let end = point + Vec3::new(0.19, 0.074, 0.) * s;
                self.face([point, end - Vec3::Y * 0.12, end + Vec3::Y * 0.12], color);
            }
            last = point;
        }
    }

    fn balloon(&mut self, center: Vec3, color: u32) {
        let knot = center - Vec3::Y * 0.72;
        self.rod(Vec3::ZERO, knot, 0.014, CREAM);
        self.rod(knot, knot + Vec3::Y * 0.11, 0.065, color);
        let rings = [
            (-0.64, 0.05),
            (-0.41, 0.31),
            (-0.08, 0.49),
            (0.26, 0.46),
            (0.5, 0.32),
            (0.61, 0.016),
        ];
        for pair in rings.windows(2) {
            let vertex = |index, (height, radius): (f32, f32)| {
                let (s, c) = (TAU * (index % 10) as f32 / 10.).sin_cos();
                center + Vec3::new(c * radius, height, s * radius)
            };
            for i in 0..10 {
                self.face(
                    [
                        vertex(i, pair[0]),
                        vertex(i, pair[1]),
                        vertex(i + 1, pair[1]),
                        vertex(i + 1, pair[0]),
                    ],
                    if i == 2 && pair[0].0 == 0.26 {
                        CREAM
                    } else {
                        color
                    },
                );
            }
        }
    }

    fn glider(&mut self, a: u32, b: u32) {
        let center = Vec3::new(-0.36, 3.67, 0.);
        let nose = center + Vec3::Y * 1.18;
        let ridge = center + Vec3::Z * 0.38;
        self.rod(Vec3::ZERO, ridge, 0.022, CREAM);
        for side in [-1., 1.] {
            let wing = center + Vec3::new(1.36 * side, -0.49, -0.23);
            let spar = wing.lerp(nose, 0.23) + Vec3::Y * 0.03;
            let keel = ridge + Vec3::new(side * 0.27, -0.43, -0.12);
            self.face([ridge, nose, spar], a);
            self.face([ridge, spar, wing], CREAM);
            self.face([ridge, wing, keel], b);
            self.rod(nose, wing, 0.03, BRASS);
            let mut last = wing;
            for i in 0..6 {
                let next = last + Vec3::new(0.16 * (i as f32 * 1.1 + side).sin(), -0.32, 0.05);
                let edge = Vec3::X * 0.11;
                self.face(
                    [last, last + edge, next + edge, next],
                    if i % 2 == 0 { a } else { b },
                );
                last = next;
            }
        }
    }

    // Two cloth signals on the same line, each folded along the wind.
    fn signals(&mut self, a: u32, b: u32) {
        let point = |i: usize, depth: f32| {
            let x = i as f32 * 0.25;
            Vec3::new(x, 0.06 * x * x - depth, 0.23 * (x * 3.7).sin())
        };
        for i in 0..8 {
            self.rod(point(i, 0.), point(i + 1, 0.), 0.023, BRASS);
            let hem = |j: usize| if j <= 4 { 0.92 } else { (8 - j) as f32 * 0.23 };
            for row in 0..2 {
                let cloth = |x, y| point(x, 0.06 + hem(x) * y as f32 * 0.5);
                let paint = if i < 4 {
                    if (i / 2 + row) % 2 == 0 { a } else { CREAM }
                } else if row == 0 {
                    b
                } else {
                    a
                };
                self.face(
                    [
                        cloth(i, row),
                        cloth(i, row + 1),
                        cloth(i + 1, row + 1),
                        cloth(i + 1, row),
                    ],
                    paint,
                );
            }
        }
    }

    fn sloop(&mut self, a: u32, b: u32) {
        // Cross sections run from the transom to the fine bow. Each side
        // rises from the keel through a painted strake to a narrow gold rail.
        let stations = [
            (STERN, 0.11),
            (Vec3::new(-0.58, 0.39, 0.), 0.24),
            (Vec3::new(0., 0.37, 0.), 0.27),
            (Vec3::new(0.54, 0.41, 0.), 0.19),
            (BOW, 0.024),
        ];
        let section = |(deck, width): (Vec3, f32), side: f32| {
            let beam = Vec3::Z * (width * side);
            [
                Vec3::new(deck.x * 0.72, deck.x * deck.x * 0.09, 0.),
                Vec3::new(deck.x * 0.88, deck.y * 0.47, 0.) + beam * 0.77,
                deck + beam - Vec3::Y * 0.07,
                deck + beam,
            ]
        };
        for pair in stations.windows(2) {
            for side in [-1., 1.] {
                let left = section(pair[0], side);
                let right = section(pair[1], side);
                for (i, color) in [IRON, b, BRASS].into_iter().enumerate() {
                    let mut plank = [left[i], right[i], right[i + 1], left[i + 1]];
                    if side < 0. {
                        plank.reverse();
                    }
                    self.face(plank, color);
                }
            }
            let [left, right] = [pair[0], pair[1]];
            self.face(
                [
                    left.0 + Vec3::Z * left.1,
                    right.0 + Vec3::Z * right.1,
                    right.0 - Vec3::Z * right.1,
                    left.0 - Vec3::Z * left.1,
                ],
                BRONZE,
            );
        }
        for (end, side) in [(stations[0], 1.), (stations[4], -1.)] {
            let p = section(end, side);
            let q = section(end, -side);
            self.face([p[0], p[1], q[1]], IRON);
            self.face([p[1], p[2], q[2], q[1]], b);
            self.face([p[2], p[3], q[3], q[2]], BRASS);
        }
        self.rod(Vec3::ZERO, MASTHEAD, 0.036, BRASS);
        self.face([MASTHEAD, Vec3::new(-0.49, 2.02, 0.08), Vec3::Y * 1.93], a);
        for (tip, end, head, color) in [(MAIN, STERN, 1.89, a), (JIB, BOW, 1.66, b)] {
            let top = Vec3::Y * head;
            let tack = Vec3::Y * (tip.y - 0.12);
            self.rod(tack, tip, 0.026, BRONZE);
            self.rod(tip, end, 0.016, CREAM);
            // Billow the fabric away from the spar. The panel seams narrow
            // toward the mast, ending at a single vertex with no folded face.
            let row = |t: f32| {
                let inner = tack.lerp(top, t);
                let outer = tip.lerp(top, t);
                let belly = inner.lerp(outer, 0.51) + Vec3::Z * (0.17 * (1. - t));
                [inner, belly, outer]
            };
            let mut hem = row(0.);
            for (t, paint) in [(0.22, color), (0.36, CREAM), (0.68, color)] {
                let next = row(t);
                for i in 0..2 {
                    self.face([hem[i], hem[i + 1], next[i + 1], next[i]], paint);
                }
                hem = next;
            }
            for i in 0..2 {
                self.face([hem[i], hem[i + 1], top], CREAM);
            }
        }
    }
}
