//! Signs and rides carried by the Fair's original counters. Everything here
//! belongs to the same cutaway as the stall, including its night lighting.

use std::f32::consts::TAU;

use bevy::prelude::Vec2;

use super::{CREAM, GOLD, IRON, Paint, Structure};

pub(super) mod avenue;
mod vendors;

const CHERRY: Paint = [0.94, 0.055, 0.078];
const LAKE: Paint = [0.028, 0.26, 0.73];
const TEAL: Paint = [0.014, 0.55, 0.47];
const SUN: Paint = [1., 0.58, 0.035];
const PLUM: Paint = [0.39, 0.074, 0.53];
const MILK: Paint = [1., 0.94, 0.80];
const STRIPES: [Paint; 6] = [CHERRY, TEAL, SUN, LAKE, PLUM, CHERRY];

pub(super) fn stripe([x, y]: [i32; 2], bay: usize) -> Option<Paint> {
    if let Some(ink) = vendors::stripe([x, y]) {
        return Some(ink);
    }
    match (x, y) {
        (54, 10) | (28, 16) | (36 | 52, 62) => Some(STRIPES[bay % STRIPES.len()]),
        (8, 24) | (80, 22) => Some(CHERRY),
        (16, 24) | (56, 22) => Some(SUN),
        (24, 24) | (72, 22) => Some(TEAL),
        (32, 24) | (64, 22) | (20, 64) => Some(LAKE),
        _ => None,
    }
}

/// Exact Wheel/QUIZ booth: native 80/81 front course has four COUNTER
/// cells south and two COUNTER returns north; the two middle northern
/// movement cells are FLOOR and hold the standing quiz host at (9,24).
/// The U-shaped joinery replaces the oversized blank straight plank.
pub(super) fn quiz_counter(h: &mut Structure<'_>) {
    let cedar = [0.37, 0.17, 0.095];
    let lacquer = [0.67, 0.082, 0.093];
    let enamel = [0.045, 0.22, 0.43];
    // All ground-supported pieces stay within the authentic U footprint.
    for (x, d) in [([0.12, 7.88], [0.12, 1.62]), ([0.12, 1.82], [1.62, 3.76]),
                   ([6.18, 7.88], [1.62, 3.76])] {
        h.block(x, [0., 0.46], d, cedar);
        h.block([x[0]-0.04, x[1]+0.04], [0.46, 0.59], [d[0]-0.04, d[1]+0.04], CREAM);
    }
    // Painted recessed joinery, split into four panels so the frontage
    // reads as an actual fitted service counter, not a plain timber wall.
    for i in 0..4 {
        let x = i as f32 * 2.;
        h.block([x+0.23, x+1.77], [0.08, 0.42], [0.09, 0.14], lacquer);
        h.block([x+0.40, x+1.60], [0.14, 0.36], [0.055, 0.091], enamel);
        for xx in [x+0.25, x+1.75] {
            h.block([xx, xx+0.055], [0.115, 0.39], [0.025, 0.09], GOLD);
        }
    }
    // Prize-token tray on each actual blocked return, never in the
    // attendant's two middle standing tiles.
    for x in [0.92, 7.08] {
        h.block([x-0.48,x+0.48],[0.60,0.65],[2.28,3.26],cedar);
        for i in 0..3 {
            let d=2.42+i as f32*0.31;
            h.block([x-0.27,x+0.27],[0.65,0.71],[d,d+0.19],GOLD);
        }
    }
    // Shallow inset enamel fascia, low enough for hands and face to remain
    // visible. A second real sign mounts on the existing rear canopy.
    h.block([2.28,5.72],[0.10,0.43],[0.02,0.10],enamel);
    for (i,c) in b"QUIZ".iter().copied().enumerate() {
        vendors::paint_letter(h,c,Vec2::new(3.15+i as f32*0.46,0.15),
            Vec2::new(0.087,0.039),0.018,CREAM,false);
    }
    vendors::label(h,"QUIZ",enamel,Vec2::new(4.,2.25),4.12);
}

pub(super) fn append(stand: &mut Structure<'_>, address: [i32; 2], width: usize, snowy: bool) {
    if vendors::append(stand, address, width) {
        vendors::countercraft(stand, address, width);
        return;
    }
    match (address, width) {
        ([8, 24], 8) => {
            // Existing whole counter source authenticates this exact rear
            // wheel mount; keep its ground and service lane unchanged.
            use super::south_districts::mobility_authored::{self, Asset};
            if !mobility_authored::append(
                Asset::Wheel,
                stand.surface,
                stand.grid,
                stand.west,
                stand.south,
                snowy,
            ) {
                stand.wheel();
            }
        }
        ([16, 24], 8) => stand.ring_toss(),
        ([24, 24], 8) => stand.balloons(),
        ([32, 24] | [20, 64], 8) => stand.rosette(),
        ([54, 10], 64) => {
            stand.festoons(width);
            stand.food_row();
        }
        ([28, 16], 32) | ([36, 62], 24) | ([52, 62], 28) => stand.festoons(width),
        _ => {}
    }
}

/// Eight genuine Food Hall counters use the exact classic headings,
/// each framed around a service bay. All posts and menu backing sit in
/// the blocked rear building row; the pedestrian/worker lane stays open.
pub(super) fn food_pavilion(h: &mut Structure<'_>, address: [i32; 2], width: usize, snowy: bool) {
    if address != [54, 10] || width != 64 {
        return;
    }
    for (i, name) in [
        "COOKIE", "CORN", "PRETZ", "CURDS", "ROOT", "CREAM", "PICKLE", "KETTLE",
    ]
    .into_iter()
    .enumerate()
    {
        let x = i as f32 * 8.;
        let ink = STRIPES[i % STRIPES.len()];
        // Framed cedar back panel behind the native vendor row.
        h.block(
            [x + 0.12, x + 7.88],
            [0.12, 2.46],
            [5.79, 5.97],
            [0.35, 0.18, 0.077],
        );
        h.block([x + 0.27, x + 7.73], [0.48, 1.51], [5.71, 5.82], CREAM);
        h.block([x + 0.39, x + 7.61], [0.58, 1.42], [5.65, 5.74], ink);
        for j in 0..7 {
            let left = x + 0.42 + j as f32 * 1.05;
            h.block([left, left + 0.07], [0.12, 2.47], [5.62, 5.81], CREAM);
        }
        for a in [x + 0.22, x + 7.78] {
            h.block([a - 0.13, a + 0.13], [0., 2.84], [4.65, 5.86], IRON);
            h.block([a - 0.17, a + 0.17], [2.68, 2.87], [1.5, 5.04], ink);
        }
        // Traditional segmented fabric vault, enough headroom under
        // the open front. Alternating strips show material, not bare sand.
        for j in 0..8 {
            let a = x + j as f32;
            let b = a + 1.;
            let c = if j % 2 == 0 { ink } else { CREAM };
            h.panel(
                [
                    [a, 2.77, 1.55],
                    [b, 2.77, 1.55],
                    [b, 3.09, 4.05],
                    [a, 3.09, 4.05],
                ],
                c,
            );
            h.panel(
                [
                    [a, 2.53, 1.55],
                    [b, 2.53, 1.55],
                    [b, 2.77, 1.55],
                    [a, 2.77, 1.55],
                ],
                c,
            );
            if snowy {
                h.panel(
                    [
                        [a + 0.04, 2.80, 1.64],
                        [b - 0.04, 2.80, 1.64],
                        [b - 0.04, 3.12, 4.02],
                        [a + 0.04, 3.12, 4.02],
                    ],
                    [0.86, 0.93, 0.97],
                );
            }
        }
        vendors::label(h, name, ink, Vec2::new(x + 4., 3.13), 1.37);
        // Warm row of globe lights in front of each menu.
        for j in [1.15, 2.55, 5.45, 6.85] {
            h.bulb(Vec2::new(x + j, 2.50), 1.49, 0.13, MILK);
        }
    }
}

fn radial(index: usize, count: usize) -> Vec2 {
    let (sin, cos) = (TAU * (index % count) as f32 / count as f32).sin_cos();
    Vec2::new(sin, cos)
}

impl Structure<'_> {
    fn brick(&mut self, p: Vec2, depth: f32, [w, h, d]: [f32; 3], paint: Paint) {
        self.block(
            [p.x - w * 0.5, p.x + w * 0.5],
            [p.y - h * 0.5, p.y + h * 0.5],
            [depth - d * 0.5, depth + d * 0.5],
            paint,
        );
    }

    fn bulb(&mut self, point: Vec2, depth: f32, size: f32, color: Paint) {
        // Use the existing colored marquee material. Each tiny bulb glows
        // after sundown without spending a street light allocation.
        let first = self.surface.positions.len();
        self.brick(point, depth, [size; 3], color);
        self.surface.uvs[first..].fill([0., crate::city_lights::UV_BASE + 2.]);
    }

    // Lay a rectangular beam in the vertical plane of the counter.
    fn bar(&mut self, a: Vec2, b: Vec2, d: f32, width: f32, paint: Paint) {
        let side = (b - a).normalize().perp() * (width * 0.5);
        let profile = [a - side, b - side, b + side, a + side];
        let front = profile.map(|p| [p.x, p.y, d - width * 0.5]);
        let back = profile.map(|p| [p.x, p.y, d + width * 0.5]);
        self.panel(front, paint);
        self.panel([back[3], back[2], back[1], back[0]], paint);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.panel([front[i], back[i], back[j], front[j]], paint);
        }
    }

    fn hoop(&mut self, p: Vec2, d: f32, radius: f32, width: f32, paint: Paint) {
        for i in 0..16 {
            self.bar(
                p + radial(i, 16) * radius,
                p + radial(i + 1, 16) * radius,
                d,
                width,
                paint,
            );
        }
    }

    fn wheel(&mut self) {
        // The two trestles stand on the rear wall. The paired rims straddle
        // the hanging cars. Their lowest seat clears the striped canopy.
        const CARS: usize = 16;
        let hub = Vec2::new(4., 8.88);
        for side in [-1., 1.] {
            let d = 5. + side * 0.57;
            for i in 0..CARS {
                let arm = radial(i, CARS);
                let next = radial(i + 1, CARS);
                let rim = hub + arm * 4.62;
                let joint = hub + radial(2 * i + 1, CARS * 2) * 4.62;
                self.bar(hub, rim, d, 0.09, MILK);
                self.bar(rim, joint, d, 0.16, CHERRY);
                self.bar(joint, hub + next * 4.62, d, 0.16, CHERRY);
                self.bar(hub + arm * 3.87, joint, d, 0.086, GOLD);
                self.bar(hub + next * 3.87, joint, d, 0.086, GOLD);
                self.bulb(joint, d + side * 0.1, 0.224, SUN);
            }
            self.hoop(hub, d, 3.87, 0.11, LAKE);
            self.hoop(hub, d, 1.87, 0.13, TEAL);
            for x in [0.61, 7.39] {
                let foot = Vec2::new(x, 2.94);
                self.brick(foot, 5. + side * 0.76, [0.89, 0.4, 0.43], IRON);
                self.bar(foot, hub, 5. + side * 0.81, 0.30, LAKE);
            }
            self.brick(hub, 5. + side * 0.78, [1.14, 1.14, 0.32], CHERRY);
            self.hoop(hub, 5. + side * 0.9, 0.84, 0.18, SUN);
            self.bulb(hub, 5. + side * 0.71, 0.55, SUN);
        }
        self.brick(hub, 5., [0.46, 0.46, 1.65], IRON);
        for i in 0..CARS {
            let pin = hub + radial(i, CARS) * 4.62;
            let paint = [TEAL, CHERRY, SUN, LAKE][i % 4];
            self.brick(pin, 5., [0.17, 0.17, 1.34], IRON);
            self.brick(pin - Vec2::Y * 0.16, 5., [1.22, 0.16, 0.97], paint);
            for x in [-0.43, 0.43] {
                self.brick(pin + Vec2::new(x, -0.48), 5., [0.075, 0.57, 0.8], IRON);
            }
            self.brick(pin - Vec2::Y * 0.77, 5., [1.13, 0.16, 0.93], MILK);
            self.brick(pin - Vec2::Y * 1.01, 5., [1.06, 0.37, 0.87], paint);
        }
    }

    fn ring_toss(&mut self) {
        for (x, height, paint) in [(1.57, 4.78, TEAL), (4., 5.88, CHERRY), (6.43, 4.78, LAKE)] {
            let center = Vec2::new(x, height);
            self.bar(Vec2::new(x, 2.77), center, 5.4, 0.24, IRON);
            self.brick(center, 5., [0.26, 0.26, 0.95], GOLD);
            self.hoop(center, 4.94, 1.13, 0.26, paint);
            self.hoop(center, 4.94, 0.71, 0.23, MILK);
            self.bulb(center, 4.61, 0.47, paint);
        }
    }

    fn rosette(&mut self) {
        let center = Vec2::new(4., 5.21);
        for side in [-1., 1.] {
            self.bar(
                center,
                center + Vec2::new(side * 1.14, -2.39),
                5.4,
                0.67,
                LAKE,
            );
        }
        for i in 0..16 {
            let dir = radial(i, 16);
            let petal = if i % 2 == 0 { LAKE } else { TEAL };
            self.bar(center + dir * 0.81, center + dir * 1.86, 5., 0.52, petal);
            self.bulb(center + dir * 1.64, 4.69, 0.18, SUN);
        }
        self.brick(center, 5., [1.71, 1.71, 0.32], SUN);
        self.hoop(center, 4.69, 1.03, 0.28, MILK);
        self.brick(center, 4.59, [0.23, 1.04, 0.14], CHERRY);
        self.brick(center - Vec2::Y * 0.43, 4.59, [0.65, 0.17, 0.14], CHERRY);
        self.bar(
            center + Vec2::new(-0.35, 0.25),
            center + Vec2::Y * 0.51,
            4.59,
            0.16,
            CHERRY,
        );
    }
    // A turned surface around a vertical axis, with coordinates in the same
    // north-positive depth convention as the wall and canopy.
    fn turned(&mut self, center: Vec2, d: f32, profile: &[[f32; 2]], color: Paint) {
        let point = |index, [y, radius]: [f32; 2]| {
            let delta = radial(index, 18) * radius;
            [center.x + delta.x, center.y + y, d - delta.y]
        };
        for pair in profile.windows(2) {
            for i in 0..18 {
                self.panel(
                    [
                        point(i, pair[0]),
                        point(i + 1, pair[0]),
                        point(i + 1, pair[1]),
                        point(i, pair[1]),
                    ],
                    color,
                );
            }
        }
    }

    fn balloons(&mut self) {
        let ties = Vec2::new(4., 2.81);
        let depth = 5.;
        for (x, y, color) in [
            (1.41, 5.45, PLUM),
            (2.78, 6.77, SUN),
            (4., 8.39, CHERRY),
            (5.22, 6.77, LAKE),
            (6.59, 5.45, TEAL),
            (4., 5.28, CHERRY),
        ] {
            let center = Vec2::new(x, y);
            self.bar(ties, center - Vec2::Y * 0.88, depth, 0.07, IRON);
            self.turned(
                center,
                depth,
                &[
                    [-1.03, 0.15],
                    [-0.91, 0.08],
                    [-0.57, 0.49],
                    [-0.1, 0.77],
                    [0.44, 0.76],
                    [0.79, 0.51],
                    [0.93, 0.01],
                ],
                color,
            );
            self.bulb(center + Vec2::new(-0.32, 0.41), depth - 0.68, 0.22, MILK);
        }
    }

    fn festoons(&mut self, width: usize) {
        // The supports are behind the clerk row. A flexible string hangs in
        // each bay with four two-sided cloth pennants and four globe lamps.
        let bays = width.div_ceil(8);
        let step = (width as f32 - 0.8) / bays as f32;
        for bay in 0..=bays {
            let x = 0.4 + bay as f32 * step;
            self.brick(Vec2::new(x, 4.32), 5.70, [0.13, 3.15, 0.13], IRON);
            self.bulb(Vec2::new(x, 5.99), 5.70, 0.35, SUN);
            if bay == bays {
                break;
            }
            let cable = |i: usize| {
                let t = i as f32 / 8.;
                Vec2::new(x + t * step, 5.71 - 2.65 * t * (1. - t))
            };
            for i in 0..8 {
                let a = cable(i);
                let b = cable(i + 1);
                self.bar(a, b, 5.70, 0.071, IRON);
                if i % 2 == 1 {
                    let color = STRIPES[(bay + i / 2) % STRIPES.len()];
                    let tip = a.lerp(b, 0.46) - Vec2::Y * 0.90;
                    let face = [
                        [a.x, a.y, 5.70],
                        [tip.x, tip.y, 5.48],
                        [tip.x + 0.06, tip.y, 5.48],
                        [b.x, b.y, 5.70],
                    ];
                    self.panel(face, color);
                    self.panel([face[3], face[2], face[1], face[0]], color);
                } else {
                    self.bulb(a.lerp(b, 0.5), 5.70, 0.24, MILK);
                }
            }
        }
    }

    // Bevel a little street-facing bas-relief disc; all faces are
    // true geometry (salt crystals, chocolate chips, round cheese eyes).
    fn food_disc(&mut self, p: Vec2, d: f32, r: f32, edge: Paint, face: Paint) {
        for i in 0..20 {
            let a = radial(i, 20);
            let b = radial(i + 1, 20);
            let at = |v: Vec2, r0: f32, z: f32| [p.x + v.x * r0, p.y + v.y * r0, z];
            self.panel(
                [
                    at(a, r * 0.87, d - 0.07),
                    at(b, r * 0.87, d - 0.07),
                    at(b, r, d + 0.05),
                    at(a, r, d + 0.05),
                ],
                edge,
            );
            self.panel(
                [
                    at(a, r * 0.045, d - 0.07),
                    at(b, r * 0.045, d - 0.07),
                    at(b, r * 0.87, d - 0.07),
                    at(a, r * 0.87, d - 0.07),
                ],
                face,
            );
        }
        self.brick(p, d - 0.065, [r * 0.07, r * 0.07, 0.012], face);
    }

    fn food_row(&mut self) {
        // Painted silhouettes above the eight vendors, west to east.
        const COCOA: Paint = [0.22, 0.055, 0.022];
        const CRUST: Paint = [0.83, 0.28, 0.047];
        const RIND: Paint = [0.13, 0.48, 0.065];

        // Rolled enamel pails with fluted bodies and gently rounded
        // cookie medallions. Their signs are smaller and less block-like
        // than the old cube stacks, yet still legible from the avenue.
        for (x, color) in [(4., CHERRY), (60., LAKE)] {
            let p = Vec2::new(x, 2.84);
            self.turned(
                p,
                5.0,
                &[[0., 0.70], [0.10, 0.74], [1.31, 0.90], [1.40, 0.91]],
                color,
            );
            self.turned(p, 5.0, &[[0.04, 0.75], [0.17, 0.76]], CREAM);
            self.turned(
                p,
                5.0,
                &[[1.37, 0.89], [1.43, 0.93], [1.50, 0.92], [1.53, 0.83]],
                MILK,
            );
            for i in -2i32..=2 {
                let dx = i as f32;
                let top = p + Vec2::new(dx * 0.39, 1.65 + (2. - dx.abs()) * 0.14);
                if color == CHERRY {
                    self.food_disc(top, 4.76, 0.43, COCOA, CRUST);
                    for (u, v) in [(-0.12, 0.08), (0.16, 0.14), (0.06, -0.19)] {
                        self.food_disc(top + Vec2::new(u, v), 4.61, 0.055, COCOA, COCOA);
                    }
                } else {
                    self.turned(
                        top - Vec2::Y * 0.18,
                        5.0,
                        &[[0., 0.17], [0.11, 0.27], [0.26, 0.22], [0.39, 0.09]],
                        MILK,
                    );
                    self.food_disc(top + Vec2::new(0.09, 0.02), 4.72, 0.16, GOLD, SUN);
                }
            }
            // Flush emblem centered on the curved enamel face.
            self.food_disc(p + Vec2::Y * 0.71, 4.23, 0.40, GOLD, CREAM);
            let y = 3.49;
            self.bar(
                Vec2::new(x - 0.15, y - 0.03),
                Vec2::new(x, y + 0.20),
                4.075,
                0.065,
                color,
            );
            self.bar(
                Vec2::new(x, y + 0.20),
                Vec2::new(x + 0.17, y - 0.03),
                4.075,
                0.065,
                color,
            );
        }
        // Sweet corn, a salted pretzel and a block of holey cheese.
        let corn = Vec2::new(12., 2.94);
        self.turned(
            corn,
            5.0,
            &[
                [0., 0.20],
                [0.23, 0.42],
                [1.82, 0.52],
                [2.13, 0.38],
                [2.21, 0.09],
            ],
            GOLD,
        );
        for i in 0..6 {
            let row = corn + Vec2::Y * (0.35 + i as f32 * 0.29);
            for j in -1i32..=1 {
                let p = row + Vec2::X * j as f32 * 0.27;
                self.food_disc(
                    p,
                    4.49 + (j.abs() as f32) * 0.055,
                    0.14,
                    CRUST,
                    if (i + j) % 2 == 0 { SUN } else { GOLD },
                );
            }
        }
        for s in [-1., 1.] {
            let a = corn + Vec2::new(s * 0.12, 0.04);
            let b = corn + Vec2::new(s * 0.57, 0.77);
            let c = corn + Vec2::new(s * 1.09, 1.54);
            let fold = corn + Vec2::new(s * 0.36, 0.69);
            for (q, ink) in [
                (
                    [
                        [a.x, a.y, 4.71],
                        [b.x, b.y, 4.50],
                        [c.x, c.y, 4.68],
                        [fold.x, fold.y, 4.42],
                    ],
                    RIND,
                ),
                (
                    [
                        [a.x, a.y, 4.71],
                        [fold.x, fold.y, 4.42],
                        [c.x, c.y, 4.68],
                        [c.x - s * 0.22, c.y - 0.32, 4.86],
                    ],
                    TEAL,
                ),
            ] {
                self.panel(q, ink);
                self.panel([q[3], q[2], q[1], q[0]], ink);
            }
            let loop_center = Vec2::new(20. + s * 0.85, 4.11);
            self.hoop(loop_center, 5., 1.14, 0.39, CRUST);
            self.bar(
                loop_center + Vec2::new(-s * 0.22, -0.98),
                loop_center + Vec2::new(-s * 2.19, 0.92),
                4.62,
                0.39,
                CRUST,
            );
            for i in 0..4 {
                self.brick(
                    loop_center + radial(2 * i + 1, 8) * 1.14,
                    4.78,
                    [0.15; 3],
                    MILK,
                );
            }
        }
        // A sculpted wedge of fair cheese with rounded inset holes.
        let [a, b, c, d] = [
            [26.48, 2.89, 4.34],
            [29.50, 2.89, 4.34],
            [29.18, 4.59, 4.34],
            [26.48, 3.42, 4.34],
        ];
        self.panel([a, b, c, d], SUN);
        let back = |p: [f32; 3]| [p[0], p[1], 5.65];
        self.panel([back(d), back(c), back(b), back(a)], GOLD);
        self.panel([d, c, back(c), back(d)], GOLD);
        self.panel([b, back(b), back(c), c], CRUST);
        self.panel([a, d, back(d), back(a)], CRUST);
        self.panel([back(a), back(b), b, a], CRUST);
        for (dx, dy, r) in [
            (-0.80, -0.16, 0.17),
            (-0.24, 0.04, 0.20),
            (0.55, 0.53, 0.27),
            (0.87, -0.39, 0.18),
        ] {
            self.food_disc(Vec2::new(28. + dx, 3.53 + dy), 4.25, r, GOLD, CRUST);
        }
        // Root beer with a foam head, a twist cone and a pickle on a stick.
        let cup = Vec2::new(36., 2.86);
        self.turned(
            cup,
            5.0,
            &[[0., 0.64], [0.12, 0.71], [1.64, 0.75], [1.75, 0.82]],
            COCOA,
        );
        self.turned(cup, 5.0, &[[0.0, 0.70], [0.13, 0.74]], CREAM);
        self.turned(
            cup,
            5.0,
            &[
                [1.67, 0.80],
                [1.83, 0.84],
                [2.04, 0.73],
                [2.15, 0.48],
                [2.18, 0.07],
            ],
            MILK,
        );
        self.hoop(Vec2::new(36.83, 3.92), 5.0, 0.49, 0.20, CREAM);
        self.food_disc(Vec2::new(36., 3.69), 4.25, 0.34, GOLD, CREAM);
        let cone = Vec2::new(44., 2.78);
        self.turned(cone, 5., &[[0., 0.11], [1.79, 0.75], [1.93, 0.79]], CRUST);
        self.turned(
            cone,
            5.,
            &[
                [1.83, 0.77],
                [2.13, 0.94],
                [2.42, 0.71],
                [2.57, 0.79],
                [2.89, 0.53],
                [3.03, 0.61],
                [3.49, 0.01],
            ],
            MILK,
        );
        let pickle = Vec2::new(52., 2.80);
        self.brick(pickle + Vec2::Y * 0.57, 5., [0.19, 1.15, 0.21], CREAM);
        self.turned(
            pickle,
            5.,
            &[[0.65, 0.10], [0.95, 0.63], [3.06, 0.68], [3.49, 0.01]],
            RIND,
        );
        for i in 0..5 {
            let p = pickle
                + Vec2::new(
                    if i % 2 == 0 { 0.21 } else { -0.24 },
                    1.12 + i as f32 * 0.44,
                );
            self.brick(p, 4.40, [0.18; 3], TEAL);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Structure, append};
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn food_pavilion_has_open_service_aisles_and_front_legible_labels() {
        let grid = GridGeometry {
            width: 64,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            let mut surface = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            super::food_pavilion(&mut h, [54, 10], 63, snow);
            assert!(h.surface.positions.is_empty());
            super::food_pavilion(&mut h, [54, 10], 64, snow);
            assert!(surface.positions.iter().all(|&[x, y, z]| x >= 0.
                && x <= 64.
                && y >= 0.
                && z >= -6.
                && z <= 0.));
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|&[_, y, z]| y >= 2.40 || z <= -4.6)
            );
            assert!(surface.normals.iter().flatten().all(|n| n.is_finite()));
            assert!(
                surface
                    .colors
                    .iter()
                    .zip(&surface.positions)
                    .any(|(c, p)| c[..3]==[0.94,0.85,0.68]
                        && p[2] > -1.6
                        && p[1] > 2.7)
            );
        }
    }

    #[test]
    fn fair_midway_preserves_the_service_lane_and_finite_lighting() {
        let grid = GridGeometry {
            width: 64,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (address, width) in [
            ([8, 24], 8),
            ([16, 24], 8),
            ([24, 24], 8),
            ([32, 24], 8),
            ([54, 10], 64),
            ([28, 16], 32),
            ([36, 62], 24),
            ([52, 62], 28),
        ] {
            let mut surface = SurfaceMeshData::default();
            let mut stand = Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            append(&mut stand, address, width - 1, false);
            assert!(stand.surface.positions.is_empty());
            append(&mut stand, address, width, false);
            assert!(!surface.positions.is_empty());
            assert!(surface.normals.iter().flatten().all(|n| n.is_finite()));
            assert!(
                surface.positions.iter().all(|&[x, y, z]| {
                    (-6.0..=-4.0).contains(&z)
                        && y > 2.5
                        && ((0.0..=width as f32).contains(&x) || (address == [8, 24] && y > 4.))
                }),
                "{address:?}"
            );
            if address == [8, 24] {
                assert_eq!(surface.indices.len() * 4, surface.positions.len() * 3);
                assert!(surface.positions.iter().all(|p| (0.0..=8.).contains(&p[0])));
            } else {
                assert_eq!(surface.indices.len() * 2, surface.positions.len() * 3);
            }
            assert!(crate::city_lights::collect(&surface).is_empty());
        }
    }
}
