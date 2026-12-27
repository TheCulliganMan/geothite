//! Street elevation details. Coordinates are local to one matched building,
//! in source cells measured from the front left corner of its lot.

use std::f32::consts::PI;

use super::{
    COPPER, CREAM, Civic, Clinic, Facade, Fair, GOLD, Gym, Harbor, IRON, Lighthouse, Lodge, Market,
    Mill, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure, Style, TIMBER, Timber, Warehouse,
};
use crate::city_lights;

const FROST: Paint = [0.87, 0.931, 0.97];
const LAKE: Paint = [0.029, 0.25, 0.44];
const CORAL: Paint = [0.79, 0.132, 0.071];
const PANES: Paint = [0.095, 0.268, 0.331];

#[derive(Clone, Copy)]
pub(super) struct Elevation {
    pub(super) wall: f32,
    pub(super) rise: f32,
    pub(super) setback: f32,
    pub(super) capitol: bool,
    pub(super) roof_tint: [f32; 4],
    pub(super) wall_tint: [f32; 4],
    pub(super) snowy: bool,
}

impl Elevation {
    pub(super) fn new(site: Facade, town: &str, door: [i32; 2]) -> Self {
        Self::new_ground(site, town, door, None)
    }
    pub(super) fn new_ground(site: Facade, town: &str, door: [i32; 2], ground: Option<bool>) -> Self {
        let capitol = town == "MnStPaul" && door == [40, 11];
        let snowy = crate::minnesota::snow_at(ground, town, [0.,0.]) >= 0.5;
        let upper = (site.height - site.roof_rows).saturating_sub(4) as f32;
        let wall = match site.style {
            Lighthouse => 10.25,
            Fair => 4.55,
            Lodge => 6.4,
            Mill | Civic | Harbor | Warehouse => 4.45 + upper * 0.78,
            Gym => 4.94 + upper * 0.77,
            _ => 4.16 + upper * 0.71,
        };
        let rise = match site.style {
            Timber | Lodge if snowy => 3.1,
            Timber | Lodge => 2.52,
            Clinic | Market if snowy => 2.36,
            Clinic | Market => 1.92,
            Fair | Gym => 1.84,
            Harbor => 1.64,
            Civic if capitol => 1.13,
            Civic => 1.44,
            Mill | Lighthouse | Warehouse => 0.52,
        };
        let setback = match site.style {
            Clinic | Market => 1.1,
            Civic if capitol => 1.36,
            Civic | Mill | Warehouse => 0.93,
            Harbor | Fair => 1.04,
            Timber if site.west_sign => 0.44,
            Timber if site.height < 6 => 0.92,
            Timber => 1.48,
            _ => 0.87,
        };
        // Tint the live shingles. Service emblems and custom illustrations
        // retain the pack palette. All colours are linear here.
        let tint = match town {
            "MnMinneapolis" => [0.52, 0.61, 0.65],
            "MnStPaul" => [0.24, 0.81, 0.71],
            "MnDuluth" => [0.42, 0.66, 0.87],
            "MnGrandMarais" => [0.98, 0.51, 0.37],
            "MnWinona" => [0.95, 0.67, 0.54],
            "MnRochester" => [0.42, 0.88, 0.95],
            "MnStCloud" => [0.63, 0.55, 0.65],
            "MnMankato" | "MnMoorhead" => [0.95, 0.57, 0.32],
            "MnStateFairgrounds" => [1., 0.69, 0.49],
            "MnLeechLake" | "MnBrainerd" => [0.48, 0.76, 1.],
            "MnDetroitLakes" => [0.62, 0.78, 0.97],
            "MnEly" | "MnInternationalFalls" => [0.59, 0.81, 1.],
            "MnBemidji" | "MnGrandRapids" => [0.95, 0.59, 0.48],
            _ => [0.46, 0.83, 0.62],
        };
        let tint = match site.style {
            Clinic | Market | Lighthouse | Lodge | Gym => [1.; 3],
            _ => tint,
        };
        let wall_tint = match site.style {
            Mill | Warehouse => [0.98, 0.61, 0.48, 1.],
            Civic => [0.98, 0.94, 0.84, 1.],
            Harbor => [0.77, 0.9, 1., 1.],
            _ => [1.; 4],
        };
        Self {
            wall,
            rise,
            setback,
            capitol,
            snowy,
            roof_tint: [tint[0], tint[1], tint[2], 1.],
            wall_tint,
        }
    }

    pub(super) fn dress(self, house: &mut Structure<'_>, site: Facade) {
        let width = site.width as f32;
        let depth = site.height as f32;
        let eave = self.wall + 0.2;
        if site.style == Fair {
            house.seams(width, depth, eave, self.rise, CORAL);
        }
        if self.snowy && matches!(site.style, Lodge | Lighthouse | Fair) {
            house.snow_shelf(width, depth, eave, self.rise, site.style);
        }
        match site.style {
            Civic | Mill | Harbor => {
                self.bays(house, site);
                if self.capitol {
                    for x in [1., width - 1.] {
                        house.standard(x, self.wall, self.setback, SPRUCE, GOLD);
                    }
                }
            }
            Fair => house.bunting(width, self.wall, self.setback),
            Lodge => house.brackets(width, self.wall, self.setback, TIMBER),
            _ => {}
        }
    }

    fn bays(self, house: &mut Structure<'_>, site: Facade) {
        let floors = (site.height - site.roof_rows) / 4;
        let height = self.wall / floors as f32;
        let center = site.door as f32 + if site.double { 2. } else { 1. };
        let bay_width = if site.style == Civic { 2 } else { 4 };
        let masonry = match site.style {
            Mill => OXIDE,
            Harbor => SLATE,
            _ => STONE,
        };
        // Start on the second storey. Ground-level murals and door signs
        // stay on the atlas even on a narrow three-bay mill.
        for floor in 1..floors {
            let base = floor as f32 * height;
            for left in (0..site.width).step_by(bay_width) {
                let x = left as f32 + bay_width as f32 * 0.5;
                if self.capitol
                    && (x < 2.
                        || x > site.width as f32 - 2.
                        || (floor == 1 && (x - center).abs() < 3.7))
                {
                    continue;
                }
                let half = if site.style == Civic { 0.71 } else { 1.46 };
                if site.style == Civic {
                    house.block(
                        [x - 1., x + 1.],
                        [base + 0.04, base + height - 0.02],
                        [self.setback - 0.14, self.setback + 0.018],
                        [0.62, 0.48, 0.32],
                    );
                }
                house.window(
                    x,
                    half,
                    [base + 0.47, base + height - 0.24],
                    self.setback,
                    masonry,
                );
            }
        }
    }
}

impl Structure<'_> {
    // Standing seams run over both slopes, meeting at the covered ridge.
    fn seams(&mut self, width: f32, depth: f32, eave: f32, rise: f32, color: Paint) {
        let count = (width / 1.65).round() as usize;
        for i in 0..=count {
            let x = 0.09 + i as f32 * (width - 0.18) / count as f32;
            for (a, b, low, high) in [
                (0., depth * 0.5, eave, eave + rise),
                (depth * 0.5, depth, eave + rise, eave),
            ] {
                for (left, right, h0, h1, gain) in [
                    (x - 0.08, x, 0.014, 0.09, 0.7),
                    (x, x + 0.08, 0.09, 0.014, 1.22),
                ] {
                    self.panel(
                        [
                            [left, low + h0, a],
                            [right, low + h1, a],
                            [right, high + h1, b],
                            [left, high + h0, b],
                        ],
                        color.map(|v| v * gain),
                    );
                }
            }
        }
    }

    pub(super) fn window(
        &mut self,
        x: f32,
        half: f32,
        [bottom, top]: [f32; 2],
        back: f32,
        stone: Paint,
    ) {
        let first = self.surface.positions.len();
        let spring = top - half * 0.53;
        let d = back - 0.23;
        self.block(
            [x - half, x + half],
            [bottom, spring],
            [d + 0.04, back + 0.01],
            IRON,
        );
        let glass = self.surface.positions.len();
        self.panel(
            [
                [x - half + 0.12, bottom + 0.09, d],
                [x + half - 0.12, bottom + 0.09, d],
                [x + half - 0.12, spring, d],
                [x - half + 0.12, spring, d],
            ],
            PANES,
        );
        city_lights::mark_window(self.surface, glass..glass + 4, first, false);
        // Keep one pane for the light collector. Project the framing in
        // front of it so the mullions remain dark after sundown.
        let mid = (bottom + spring) * 0.5;
        if stone == OXIDE {
            for col in [-0.5, 0.5] {
                let m = x + col * half;
                self.block(
                    [m - 0.038, m + 0.038],
                    [bottom + 0.1, spring],
                    [d - 0.073, d + 0.01],
                    IRON,
                );
            }
        }
        if stone == SLATE {
            self.block(
                [x - half, x + half],
                [mid - 0.11, mid + 0.03],
                [d - 0.13, d + 0.04],
                GOLD,
            );
        } else {
            self.block(
                [x - half, x + half],
                [mid - 0.044, mid + 0.044],
                [d - 0.08, d + 0.01],
                if stone == STONE { CREAM } else { IRON },
            );
        }
        // Elliptical fanlight and cut-stone arch. A thin inner curve
        // avoids degenerate faces at the center of the fan.
        let point = |i: usize, r: f32, depth: f32| {
            let (s, c) = (PI * i as f32 / 10.).sin_cos();
            [x + r * c, spring + r * 0.53 * s, depth]
        };
        for i in 0..10 {
            let face = |r0, r1, depth| {
                [
                    point(i, r0, depth),
                    point(i, r1, depth),
                    point(i + 1, r1, depth),
                    point(i + 1, r0, depth),
                ]
            };
            self.panel(face(0.02, half, d), PANES);
            self.panel(
                face(half - 0.09, half + 0.12, d - 0.055),
                stone.map(|v| if i % 2 == 0 { v } else { v * 0.81 }),
            );
        }
        let span = [x - half - 0.17, x + half + 0.17];
        self.block(
            span,
            [bottom - 0.09, bottom + 0.1],
            [d - 0.16, back + 0.04],
            CREAM,
        );
        self.block(
            [x - half, x + half],
            [spring - 0.08, spring + 0.02],
            [d - 0.07, d + 0.09],
            IRON,
        );
        for pos in [-1., 0., 1.] {
            let at = x + pos * half;
            self.block(
                [at - 0.058, at + 0.058],
                [bottom + 0.06, spring],
                [d - 0.06, d + 0.08],
                if pos == 0. { IRON } else { stone },
            );
        }
    }

    // Paired braces, joined at the outer eave and fastened into the post.
    pub(super) fn brackets(&mut self, width: f32, height: f32, back: f32, paint: Paint) {
        for (x, sign) in [(0.54, 1.), (width - 0.54, -1.)] {
            self.block(
                [x - 0.12, x + 0.12],
                [0., height],
                [0.19, back + 0.04],
                paint,
            );
            self.block([x - 0.21, x + 0.21], [0., 0.52], [0.12, back + 0.07], CREAM);
            self.block(
                [x - 0.21, x + 0.21],
                [height - 0.37, height],
                [0.13, back + 0.07],
                CREAM,
            );
            for d in [0.27, 0.38] {
                let end = x + sign * 1.05;
                let mut points = [
                    [x, height - 1.28, d],
                    [end, height - 0.23, d],
                    [end, height - 0.06, d],
                    [x, height - 1.11, d],
                ];
                if (sign < 0.) != (d > 0.3) {
                    points.reverse();
                }
                self.panel(points, paint);
            }
        }
    }

    // An inset gable meets the pitch along two valleys. At the back the
    // cheeks disappear into the roof plane, never through the painted wall.
    pub(super) fn dormer(
        &mut self,
        x: f32,
        depth: f32,
        eave: f32,
        rise: f32,
        trim: Paint,
        snowy: bool,
    ) {
        let d = 0.52;
        let base = eave + rise * 2. * d / depth;
        let sill = base + 0.09;
        let top = base + 0.94;
        let rear = (top + 0.58 - eave) / rise * depth * 0.5;
        self.block(
            [x - 0.88, x + 0.88],
            [base - 0.09, top],
            [d, rear - 0.03],
            trim,
        );
        self.block(
            [x - 0.77, x + 0.77],
            [sill, top - 0.08],
            [d - 0.06, d + 0.02],
            CREAM,
        );
        let lamp = self.surface.positions.len();
        self.block(
            [x - 0.65, x + 0.65],
            [sill + 0.09, top - 0.17],
            [d - 0.09, d],
            PANES,
        );
        city_lights::mark_window(
            self.surface,
            lamp..self.surface.positions.len(),
            lamp,
            false,
        );
        self.block([x - 0.05, x + 0.05], [sill, top], [d - 0.14, d], STONE);
        self.block(
            [x - 0.9, x + 0.9],
            [base - 0.03, sill],
            [d - 0.23, d + 0.15],
            STONE,
        );
        self.panel(
            [
                [x - 0.91, top, d],
                [x + 0.91, top, d],
                [x + 0.04, top + 0.54, d],
                [x - 0.04, top + 0.54, d],
            ],
            trim,
        );
        for (a, b, y, z) in [
            (x - 1.12, x, top - 0.06, top + 0.59),
            (x, x + 1.12, top + 0.59, top - 0.06),
        ] {
            self.panel(
                [
                    [a, y, d - 0.24],
                    [b, z, d - 0.24],
                    [b, z, rear],
                    [a, y, rear],
                ],
                if snowy { FROST } else { trim },
            );
            self.panel(
                [
                    [a, y - 0.11, d - 0.24],
                    [b, z - 0.11, d - 0.24],
                    [b, z, d - 0.24],
                    [a, y, d - 0.24],
                ],
                STONE,
            );
        }
    }

    // White ridges and scalloped drifts leave any center emblem visible.
    pub(super) fn snow_shelf(
        &mut self,
        width: f32,
        depth: f32,
        eave: f32,
        rise: f32,
        style: Style,
    ) {
        let ridge = depth * 0.5;
        self.block(
            [0., width],
            [eave + rise + 0.03, eave + rise + 0.19],
            [ridge - 0.19, ridge + 0.19],
            FROST,
        );
        let pieces = (width * 1.5) as usize;
        let edge = |i: usize| {
            let x = i as f32 * width / pieces as f32;
            let drift = [
                0.63, 0.54, 0.17, 0.28, 0.51, 0.56, 0.82, 0.73, 0.27, 0.15, 0.29,
            ][i % 11];
            let h = if matches!(style, Clinic | Market) && (x - width * 0.5).abs() < 1.7 {
                0.09
            } else {
                drift
            };
            [x, eave + h * rise / ridge + 0.076, h]
        };
        for i in 0..pieces {
            let a = edge(i);
            let b = edge(i + 1);
            self.panel(
                [[a[0], eave + 0.076, 0.], [b[0], eave + 0.076, 0.], b, a],
                FROST,
            );
            let bottom = |p: [f32; 3]| [p[0], eave - p[2] * 0.23, 0.];
            self.panel(
                [
                    bottom(a),
                    bottom(b),
                    [b[0], eave + 0.076, 0.],
                    [a[0], eave + 0.076, 0.],
                ],
                FROST,
            );
        }
    }

    // Brass finial, hanging cloth and a four-point star.
    fn standard(&mut self, x: f32, top: f32, back: f32, paint: Paint, gold: Paint) {
        self.block(
            [x - 0.76, x + 0.76],
            [top - 0.48, top - 0.36],
            [0.07, back + 0.03],
            GOLD,
        );
        let high = top - 0.43;
        let low = high - 2.03;
        self.block([x - 0.54, x + 0.54], [low, high], [0.11, 0.18], paint);
        for side in [-1., 1.] {
            let xx = x + side * 0.447;
            self.block([xx - 0.035, xx + 0.035], [low, high], [0.075, 0.12], gold);
            let end = x + side * 0.54;
            let mut tip = [
                [x, low - 0.01, 0.11],
                [end, low - 0.39, 0.11],
                [end, low, 0.11],
                [x, low, 0.11],
            ];
            if side < 0. {
                tip.reverse();
            }
            self.panel(tip, paint);
        }
        for (w, h, d) in [(0.19, 0.82, 0.064), (0.39, 0.24, 0.056)] {
            let y = high - 1.04;
            self.panel(
                [[x - w, y, d], [x, y - h, d], [x + w, y, d], [x, y + h, d]],
                gold,
            );
        }
    }

    fn bunting(&mut self, width: f32, top: f32, back: f32) {
        let count = (width * 0.83).round() as usize;
        let step = (width - 0.8) / count as f32;
        let d = back * 0.47;
        let y = |i: usize| top + 0.24 - 0.58 * (PI * i as f32 * 2. / count as f32).sin().abs();
        for k in [0., 0.5, 1.] {
            let x = 0.4 + k * (width - 0.8);
            self.block(
                [x - 0.08, x + 0.08],
                [top - 0.24, top + 0.57],
                [d - 0.08, d + 0.08],
                TIMBER,
            );
            self.block(
                [x - 0.13, x + 0.13],
                [top + 0.55, top + 0.74],
                [d - 0.13, d + 0.13],
                GOLD,
            );
        }
        for i in 0..count {
            let x = 0.4 + i as f32 * step;
            let (a, b) = (y(i), y(i + 1));
            self.panel(
                [
                    [x, a, d],
                    [x + step, b, d],
                    [x + step, b + 0.06, d],
                    [x, a + 0.06, d],
                ],
                IRON,
            );
            let point = (a + b) * 0.5 - 0.73;
            self.panel(
                [
                    [x + step * 0.47, point, d],
                    [x + step * 0.53, point, d],
                    [x + step * 0.87, b, d],
                    [x + step * 0.13, a, d],
                ],
                [CORAL, GOLD, LAKE, STONE, COPPER][i % 5],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Civic, Clinic, Elevation, Facade, Fair, Gym, Harbor, Market, Mill, Structure, Timber,
    };
    use crate::mesh::{GridGeometry, SurfaceMeshData};
    use bevy::prelude::Vec3;

    #[test]
    fn street_projections_stay_within_the_building_and_above_the_door() {
        let grid = GridGeometry {
            width: 40,
            height: 28,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (map, door, style, width, height, column) in [
            ("MnStPaul", [40, 11], Civic, 16, 16, 4),
            ("MnStPaul", [34, 9], Civic, 12, 12, 4),
            ("MnMinneapolis", [22, 9], Mill, 20, 16, 8),
            ("MnMinneapolis", [57, 9], Civic, 16, 12, 10),
            ("MnMinneapolis", [73, 53], Civic, 16, 12, 10),
            ("MnMinneapolis", [17, 51], Civic, 16, 12, 10),
            ("MnMinneapolis", [53, 59], Civic, 16, 12, 10),
            ("MnMinneapolis", [66, 9], Mill, 20, 16, 8),
            ("MnMinneapolis", [54, 35], Mill, 20, 28, 8),
            ("MnDuluth", [72, 41], Harbor, 12, 8, 4),
            ("MnStateFairgrounds", [11, 17], Fair, 28, 8, 10),
            ("MnMinneapolis", [54, 51], Timber, 8, 8, 4),
            ("MnEly", [25, 13], Civic, 16, 16, 8),
            ("MnMoorhead", [25, 11], Market, 8, 8, 2),
            ("MnBemidji", [12, 17], Clinic, 8, 8, 2),
            ("MnStCloud", [8, 27], Gym, 12, 8, 4),
        ] {
            let mut mesh = SurfaceMeshData::default();
            let site = Facade {
                left: 0,
                top: 0,
                width,
                height,
                roof_rows: 4,
                door: column,
                double: false,
                west_sign: false,
                style,
            };
            let street = Elevation::new(site, map, door);
            let mut house = Structure {
                surface: &mut mesh,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            match style {
                Timber => super::super::homes::finish(
                    &mut house,
                    site,
                    street,
                    map,
                    door,
                    &mut SurfaceMeshData::default(),
                ),
                Market | Clinic => {
                    super::super::shopfronts::finish(&mut house, site, street, map, door)
                }
                _ => super::super::fronts::finish(&mut house, site, street, map, door),
            }
            assert!(!mesh.positions.is_empty(), "{map}");
            for &[x, y, z] in &mesh.positions {
                let on_wall = -z >= 8. * (street.setback - 0.11);
                if matches!(style, Clinic | Market) && y < 16. && !on_wall {
                    let sign = 8. * (column + 2) as f32;
                    assert!(
                        x < sign || x >= sign + 16.,
                        "{map} obscured sign at {x} {y}"
                    );
                }
                assert!(
                    (0.0..=8. * width as f32).contains(&x)
                        && (-8. * height as f32..=0.).contains(&z)
                        && y >= 0.,
                    "{map}: {x} {y} {z}"
                );
                assert!(
                    x <= 8. * column as f32
                        || x >= 8. * (column + 2) as f32
                        || y >= 8. * 2.
                        // Rear casements can line up with the front door.
                        || -z >= 8. * street.setback
                        // Gym door leaves include bronze jambs and handles
                        // in the same shallow relief as the shopfronts.
                        || (matches!(style, Gym) && on_wall)
                        // The projecting stone tread lies flush with the ground.
                        || (matches!(style, Clinic | Market) && (on_wall || y <= 8. * 0.02)),
                    "{map} door at {x} {y} {z}"
                );
            }
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let n = Vec3::from_array(mesh.normals[a as usize]);
                assert!((q - p).cross(r - p).dot(n) > 0., "{map} bad face at {p:?}");
            }
        }
    }
}
