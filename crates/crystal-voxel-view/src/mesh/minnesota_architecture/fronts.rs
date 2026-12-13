//! Projecting ground-floor bays and entrance halls. Positions follow the
//! painted doorway even when the doorway is off the building's centerline.

mod arena;
mod capitol;
mod mills;
mod waterfront;

use std::f32::consts::PI;

use super::{
    COPPER, CREAM, Civic, Elevation, Facade, GOLD, Gym, Harbor, IRON, Mill, OXIDE, Paint, SLATE,
    SPRUCE, STONE, Structure, city_lights,
};

const GLASS: Paint = [0.055, 0.244, 0.325];

impl Facade {
    pub(super) fn book_arcade(self, town: &str) -> bool {
        town == "MnStPaul"
            && self.style == Civic
            && self.width == 12
            && self.height == 12
            && self.door == 4
    }
}

pub(super) fn finish(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    town: &str,
    door: [i32; 2],
) {
    if site.book_arcade(town) {
        house.reading_room(street);
        return;
    }
    let upper = match (town, site.style) {
        ("MnMinneapolis", Civic | Mill) => mills::finish(house, site, street, door),
        ("MnDuluth", Harbor | Mill) => waterfront::finish(house, site, street, door),
        _ => false,
    };
    if !upper {
        street.dress(house, site);
    }
    if site.style == Gym {
        house.arena(site, street, town);
        return;
    }
    if street.capitol {
        capitol::finish(house, site, street);
        return;
    }
    if !matches!(site.style, Mill | Harbor | Civic) || site.west_sign {
        return;
    }
    let width = site.width as f32;
    let left = site.door as f32;
    let right = left + if site.double { 4. } else { 2. };
    let (_, trim, accent) = site.style.finishes();
    let sill = if site.style == Harbor { COPPER } else { accent };
    let course = street.wall / (site.height - site.roof_rows) as f32;
    let upper = (course * 2. - 0.04).min(2.36);
    for (a, b) in [(0.44, left - 0.48), (right + 0.48, width - 0.44)] {
        let span = b - a;
        if span < 2.5 || upper < 1.41 {
            continue;
        }
        let count = (span / 3.1).ceil() as usize;
        let bay = span / count as f32;
        for i in 0..count {
            let x = a + bay * (i as f32 + 0.5);
            let half = (bay * 0.5 - 0.12).min(1.83);
            house.oriel(x, half, upper, street.setback, trim, sill);
        }
    }
}

impl Structure<'_> {
    // The two book arcades have an off-centre painted book above the
    // entrance. Leave its entire two-storey panel open behind the arch.
    fn reading_room(&mut self, street: Elevation) {
        let back = street.setback;
        let sill = street.wall * 0.5;
        let piers = [0.43, 3.32, 6.68, 9.12, 11.57];
        for x in piers {
            self.block([x - 0.13, x + 0.13], [0., sill], [0.13, back], CREAM);
            for y in [0., 2.16] {
                self.block([x - 0.23, x + 0.23], [y, y + 0.24], [0.065, back], STONE);
                self.block(
                    [x - 0.21, x + 0.21],
                    [y + 0.24, y + 0.31],
                    [0.084, back],
                    SPRUCE,
                );
            }
        }
        for (bay, pair) in piers.windows(2).enumerate() {
            let mid = (pair[0] + pair[1]) * 0.5;
            let r = (pair[1] - pair[0]) * 0.5;
            let entry = bay == 1;
            if !entry {
                self.oriel(mid, r - 0.21, 2.18, back, SPRUCE, GOLD);
            }
            let point = |i: usize, offset: f32, d: f32| {
                let (s, c) = (i as f32 * PI / 12.).sin_cos();
                let rise = if entry { 1.63 } else { 1.12 };
                [mid + c * (r + offset), 2.47 + s * (rise + offset), d]
            };
            for i in 0..12 {
                let a = point(i, -0.14, 0.10);
                let b = point(i + 1, -0.14, 0.10);
                self.panel(
                    [a, point(i, 0.1, 0.10), point(i + 1, 0.1, 0.10), b],
                    if i == 5 || i == 6 {
                        GOLD
                    } else if i % 2 == 0 {
                        CREAM
                    } else {
                        STONE
                    },
                );
                self.panel(
                    [a, b, point(i + 1, -0.14, 0.56), point(i, -0.14, 0.56)],
                    CREAM,
                );
            }
        }
        // Tall, paired lights above projecting copper ledges.
        for x in [2., 6., 10.] {
            self.block(
                [x - 1.83, x + 1.83],
                [sill + 0.09, street.wall],
                [0.39, back + 0.01],
                SPRUCE,
            );
            for pane in [x - 0.84, x + 0.84] {
                self.window(pane, 0.73, [sill + 0.53, street.wall - 0.27], 0.48, STONE);
            }
            self.block(
                [x - 1.94, x + 1.94],
                [sill + 0.14, sill + 0.37],
                [0.038, 0.50],
                COPPER,
            );
            self.block(
                [x - 1.84, x + 1.84],
                [sill + 0.11, sill + 0.18],
                [0.02, 0.28],
                GOLD,
            );
        }
        self.block(
            [0.15, 11.85],
            [sill - 0.08, sill + 0.11],
            [0.04, back],
            CREAM,
        );
    }

    // A double-height glazed lobby wraps around the actual gym sign. The
    // short halls have one bank of glass, the taller arenas have two.
    fn arena(&mut self, site: Facade, street: Elevation, town: &str) {
        let width = site.width as f32;
        let w = street.wall;
        let back = street.setback;
        let left = site.door as f32;
        let right = left + if site.double { 4. } else { 2. };
        let (stone, frame) = match town {
            "MnMinneapolis" => (OXIDE, IRON),
            "MnStPaul" => (STONE, SPRUCE),
            "MnRochester" => (STONE, COPPER),
            "MnDuluth" => (SLATE, IRON),
            "MnMankato" => (OXIDE, CREAM),
            "MnBemidji" => (CREAM, SLATE),
            _ => (SLATE, COPPER),
        };
        if matches!(town, "MnStPaul" | "MnBemidji") {
            for x in [1.61, width - 1.61] {
                self.turret(x, site.height as f32, [w + 0.2, w + 3.3], frame, GOLD);
            }
        }
        for (a, b) in [
            (0.18, left.min(width * 0.5 - 2.) - 0.25),
            (right.max(width * 0.5 + 2.) + 0.25, width - 0.18),
        ] {
            if b - a < 1.75 {
                continue;
            }
            self.block([a, b], [0., w], [0.48, back + 0.04], frame);
            self.block([a, b], [0., 0.62], [0.22, back], stone);
            let floors = ((site.height - site.roof_rows) / 4).max(1);
            let step = (w - 1.03) / floors as f32;
            for i in 0..floors {
                let y = 0.64 + i as f32 * step;
                let top = y + step - 0.17;
                let first = self.surface.positions.len();
                self.panel(
                    [
                        [a + 0.15, y, 0.43],
                        [b - 0.15, y, 0.43],
                        [b - 0.15, top, 0.43],
                        [a + 0.15, top, 0.43],
                    ],
                    GLASS,
                );
                city_lights::mark_window(self.surface, first..first + 4, first, false);
                self.block([a, b], [top - 0.53, top - 0.45], [0.32, 0.49], frame);
                self.block([a, b], [top, top + 0.17], [0.19, 0.52], stone);
            }
            for t in [0., 0.333, 0.667, 1.] {
                let x = a + 0.2 + t * (b - a - 0.4);
                let jamb = t == 0. || t == 1.;
                let half = if jamb { 0.19 } else { 0.047 };
                self.block(
                    [x - half, x + half],
                    [0.46, w],
                    [if jamb { 0.09 } else { 0.29 }, 0.51],
                    if jamb { stone } else { frame },
                );
            }
            self.block(
                [a - 0.11, b + 0.11],
                [w - 0.38, w - 0.08],
                [0.04, back],
                frame,
            );
            self.block(
                [a - 0.06, b + 0.06],
                [w - 0.18, w - 0.09],
                [0.01, 0.09],
                GOLD,
            );
        }
        if arena::entrance(self, site, street, frame) {
            return;
        }
        let lintel = 2. * w / (site.height - site.roof_rows) as f32;
        self.block(
            [(left - 0.62).max(0.), (right + 0.62).min(width)],
            [lintel + 0.08, lintel + 0.29],
            [0.03, back],
            frame,
        );
    }

    fn oriel(&mut self, x: f32, half: f32, top: f32, back: f32, frame: Paint, sill: Paint) {
        let near = 0.19;
        let inner = half * 0.63;
        // All three facets drain along the same slope. A level outer lip
        // twists the two short returns where the glass meets the wall.
        let lip = |depth: f32| top + 0.17 * (depth - near) / (back + 0.06 - near);
        let outline = [
            (x - half, back),
            (x - inner, near),
            (x + inner, near),
            (x + half, back),
        ];
        for pair in outline.windows(2) {
            let [(a, d), (b, e)] = [pair[0], pair[1]];
            for (lo, hi, dz, color) in [
                (0., 0.25, 0., frame),
                (0.25, 0.36, -0.045, sill),
                (0.36, top - 0.17, 0., GLASS),
                (top - 0.17, top - 0.09, -0.02, frame),
            ] {
                let first = self.surface.positions.len();
                self.panel(
                    [
                        [a, lo, d + dz],
                        [b, lo, e + dz],
                        [b, hi, e + dz],
                        [a, hi, d + dz],
                    ],
                    color,
                );
                if color == GLASS {
                    city_lights::mark_window(self.surface, first..first + 4, first, false);
                }
            }
            self.panel(
                [
                    [a, top - 0.09, d - 0.05],
                    [b, top - 0.09, e - 0.05],
                    [b, lip(e), e - 0.05],
                    [a, lip(d), d - 0.05],
                ],
                sill,
            );
            self.panel(
                [
                    [a, lip(d), d - 0.05],
                    [b, lip(e), e - 0.05],
                    [b, top + 0.17, back + 0.01],
                    [a, top + 0.17, back + 0.01],
                ],
                frame,
            );
        }
        for (a, d) in outline {
            self.block(
                [a - 0.052, a + 0.052],
                [0.23, top],
                [d - 0.082, d + 0.062],
                frame,
            );
        }
        let rail = top - 0.44;
        self.block(
            [x - inner, x + inner],
            [rail, rail + 0.065],
            [near - 0.061, near + 0.021],
            sill,
        );
        self.block(
            [x - 0.047, x + 0.047],
            [0.33, top - 0.06],
            [near - 0.074, near + 0.025],
            frame,
        );
        // Glazing catches two narrow streaks of sky at the upper left.
        for k in [0.09, 0.24] {
            let a = x - inner + k;
            self.panel(
                [
                    [a, rail - 0.39, 0.175],
                    [a + 0.06, rail - 0.39, 0.175],
                    [a + 0.34, rail - 0.08, 0.175],
                    [a + 0.28, rail - 0.08, 0.175],
                ],
                [0.27, 0.59, 0.72],
            );
        }
    }

    fn turret(&mut self, x: f32, depth: f32, [base, peak]: [f32; 2], cap: Paint, trim: Paint) {
        let top = peak + 0.31;
        let h = depth * 0.5;
        self.block(
            [x - 1.12, x + 1.12],
            [base - 0.03, top],
            [h - 1.12, h + 1.12],
            cap,
        );
        self.block(
            [x - 1.29, x + 1.29],
            [top - 0.14, top + 0.08],
            [h - 1.29, h + 1.29],
            trim,
        );
        for i in 0..4 {
            let face = |j: usize, r: f32, y| {
                let (s, c) = (j as f32 * PI * 0.5 + PI * 0.25).sin_cos();
                [x + c * r, y, h + s * r]
            };
            self.panel(
                [
                    face(i, 1.94, top + 0.08),
                    face(i + 1, 1.94, top + 0.08),
                    face(i + 1, 0.28, top + 1.38),
                    face(i, 0.28, top + 1.38),
                ],
                cap,
            );
        }
        self.block(
            [x - 0.22, x + 0.22],
            [top + 1.34, top + 1.58],
            [h - 0.22, h + 0.22],
            trim,
        );
    }
}
