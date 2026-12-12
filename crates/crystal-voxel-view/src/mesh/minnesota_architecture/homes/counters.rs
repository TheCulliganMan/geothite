//! One-storey counters share a painted door and a roof badge. Their
//! selling bay occupies the right-hand half of the short drawing.

use std::f32::consts::PI;

use super::walls::Wall;
use super::{
    BLUE, COPPER, CREAM, Facade, Form, GLASS, HONEY, Home, IRON, OXIDE, SLATE, SPRUCE, STONE,
    Structure, TIMBER, pane,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Counter {
    Lantern,
    Arcade,
    Steps,
}

#[derive(Clone, Copy)]
enum Trade {
    Tickets,
    Books,
    Cheese,
    Wharf,
}

pub(super) fn finish(
    house: &mut Structure<'_>,
    mut home: Home,
    site: Facade,
    town: &str,
    door: [i32; 2],
) -> bool {
    use Counter::{Arcade, Lantern, Steps};
    use Trade::{Books, Cheese, Tickets, Wharf};

    if (site.width, site.height, site.door, site.roof_rows) != (8, 4, 2, 2)
        || site.double
        || site.west_sign
    {
        return false;
    }
    let (counter, trade, roof, siding, trim) = match (town, door) {
        ("MnStPaul", [11, 9]) => (Lantern, Tickets, COPPER, OXIDE, STONE),
        ("MnStPaul", [17, 13]) => (Steps, Tickets, OXIDE, SPRUCE, CREAM),
        ("MnStPaul", [11, 13]) => (Arcade, Tickets, BLUE, TIMBER, STONE),
        ("MnStPaul", [17, 25]) => (Lantern, Tickets, SLATE, SPRUCE, CREAM),
        ("MnStPaul", [21, 19]) => (Arcade, Tickets, OXIDE, BLUE, CREAM),
        ("MnStPaul", [5, 11]) => (Arcade, Cheese, OXIDE, TIMBER, CREAM),
        ("MnStPaul", [59, 17]) => (Steps, Books, COPPER, OXIDE, CREAM),
        ("MnStPaul", [5, 39]) => (Steps, Tickets, SLATE, OXIDE, STONE),
        ("MnStPaul", [11, 63]) => (Arcade, Wharf, BLUE, TIMBER, CREAM),
        ("MnStPaul", [45, 61]) => (Lantern, Wharf, COPPER, BLUE, STONE),
        ("MnDuluth", [51, 49]) => (Lantern, Wharf, OXIDE, BLUE, CREAM),
        ("MnDuluth", [99, 77]) => (Lantern, Wharf, COPPER, TIMBER, STONE),
        ("MnDuluth", [19, 9]) => (Arcade, Wharf, BLUE, OXIDE, STONE),
        ("MnDuluth", [23, 81]) => (Arcade, Wharf, OXIDE, SLATE, CREAM),
        ("MnDuluth", [53, 15]) => (Steps, Wharf, SLATE, BLUE, STONE),
        ("MnDuluth", [97, 83]) => (Lantern, Wharf, BLUE, SPRUCE, CREAM),
        _ => return false,
    };
    home.roof = roof;
    home.siding = siding;
    home.trim = trim;
    home.form = match counter {
        Lantern => Form::Bay,
        Arcade => Form::Bungalow,
        Steps => Form::Boathouse,
    };
    home.returns(house);
    home.entry_roof(house, false);
    counter.roof(house, home);
    counter.front(house, home);
    trade.display(house, home);
    true
}

impl Counter {
    fn front(self, house: &mut Structure<'_>, home: Home) {
        let wall = home.eave - 0.2;
        let d = home.back - 0.107;
        for [a, b] in [[0.02, 2.], [4., 7.98]] {
            house.block([a, b], [0., 0.38], [d - 0.069, home.back + 0.031], IRON);
            Wall::Street.boards(house, home, [a, b], [0.38, wall], d);
        }
        // A recessed night shutter and a brass kick plate in the narrow
        // west bay. Leave the two wall lamps visible beside the open door.
        house.block(
            [0.28, 1.46],
            [0.98, 3.23],
            [d - 0.059, home.back],
            home.trim,
        );
        house.block([0.39, 1.35], [1.1, 3.11], [d - 0.117, d], IRON);
        for i in 0..7 {
            let y = 1.19 + i as f32 * 0.266;
            house.panel(
                [
                    [0.4, y, d - 0.225],
                    [1.34, y, d - 0.225],
                    [1.34, y + 0.177, d - 0.13],
                    [0.4, y + 0.177, d - 0.13],
                ],
                home.siding,
            );
        }
        house.block([0.56, 1.18], [0.92, 1.08], [d - 0.232, d - 0.05], HONEY);

        // The selling shelf is carried by the same base as the window.
        house.block([4.49, 7.6], [0., 1.13], [0.245, home.back], home.siding);
        house.block([4.45, 7.64], [0., 0.31], [0.167, home.back], IRON);
        for x in [4.65, 5.55, 6.5, 7.42] {
            house.block(
                [x - 0.064, x + 0.064],
                [0.31, 1.14],
                [0.151, 0.32],
                home.trim,
            );
        }
        house.block([4.37, 7.69], [1.09, 1.237], [0.045, home.back], home.trim);
        house.block([4.43, 7.62], [1.236, 1.31], [0.068, home.back], TIMBER);

        match self {
            Self::Lantern => {
                // Canted glazed returns meet the ticket window at two
                // narrow bronze mullions under a projecting bell cap.
                let points = [[4.49, d], [4.96, 0.43], [7.08, 0.43], [7.6, d]];
                for (i, side) in points.windows(2).enumerate() {
                    let [[a, near], [b, far]] = [side[0], side[1]];
                    let glass = [
                        [a, 1.31, near],
                        [b, 1.31, far],
                        [b, 3.33, far],
                        [a, 3.33, near],
                    ];
                    if i == 1 {
                        pane(house, glass);
                    } else {
                        house.panel(glass, GLASS);
                    }
                }
                for [x, depth] in points {
                    house.block(
                        [x - 0.07, x + 0.07],
                        [1.3, 3.43],
                        [depth - 0.12, depth + 0.04],
                        home.trim,
                    );
                }
                house.block([4.91, 7.13], [2.71, 2.805], [0.331, 0.46], HONEY);
                for x in [5.34, 5.79, 6.24, 6.69] {
                    house.block(
                        [x - 0.033, x + 0.033],
                        [2.76, 3.39],
                        [0.349, 0.47],
                        home.trim,
                    );
                }
                home.shelter(house, [4.39, 7.71], 3.5, 0.313, 0.262);
            }
            Self::Arcade => {
                Wall::Street.sash(house, home, [4.75, 7.36], [1.35, 3.05], 0.54);
                for x in [4.56, 7.53] {
                    house.block([x - 0.107, x + 0.107], [1.3, 3.13], [0.14, 0.74], home.trim);
                }
                // Alternating fabric panels follow a quarter-circle
                // section. The shorter drops expose the serving window.
                for i in 0..9 {
                    let a = 4.337 + i as f32 * 0.38;
                    let b = a + 0.38;
                    let color = if i % 2 == 0 { home.roof } else { home.trim };
                    let section = |u, j: usize| {
                        let t = j as f32 * PI / 10.;
                        [u, 3.05 + 0.73 * t.sin(), 0.779 - 0.742 * t.cos()]
                    };
                    for j in 0..5 {
                        house.panel(
                            [
                                section(a, j),
                                section(b, j),
                                section(b, j + 1),
                                section(a, j + 1),
                            ],
                            color,
                        );
                    }
                    house.panel(
                        [
                            [a + 0.046, 2.87, 0.037],
                            [b - 0.046, 2.87, 0.037],
                            section(b, 0),
                            section(a, 0),
                        ],
                        color,
                    );
                }
            }
            Self::Steps => {
                // Masonry cheeks and a projecting stone lintel frame the
                // deep, square opening in the stepped brick shopfront.
                Wall::Street.sash(house, home, [4.99, 7.06], [1.35, 3.26], 0.596);
                for x in [4.691, 7.36] {
                    house.block(
                        [x - 0.196, x + 0.196],
                        [1.3, 3.45],
                        [0.185, home.back],
                        home.siding,
                    );
                    for y in [1.32, 1.92, 2.52, 3.12] {
                        house.block(
                            [x - 0.225, x + 0.225],
                            [y, y + 0.116],
                            [0.136, 0.38],
                            home.trim,
                        );
                    }
                }
                house.block([4.395, 7.681], [3.34, 3.58], [0.151, home.back], home.trim);
                house.block([4.331, 7.74], [3.56, 3.704], [0.055, home.back], home.roof);
                house.block([5.796, 6.26], [3.203, 3.712], [0.02, 0.23], HONEY);
            }
        }
    }

    fn roof(self, house: &mut Structure<'_>, home: Home) {
        // Keep the entire two-cell native symbol between x=2 and x=4
        // exposed from the eave all the way back to the original ridge.
        let h = home.eave;
        let x = 6.;
        let rear = home.depth * 0.47;
        let top = h + home.rise * 0.89;
        match self {
            Self::Lantern => {
                // A lantern on a glazed drum, with a tented copper cap.
                house.block([4.61, 7.39], [h, h + 1.16], [0.28, rear], home.siding);
                for (y, half) in [(h + 0.06, 1.49), (h + 1.14, 1.58)] {
                    house.block(
                        [x - half, x + half],
                        [y - 0.066, y + 0.075],
                        [0.12, rear],
                        home.trim,
                    );
                }
                let ring = |w: f32, y, d| {
                    [
                        [x - w, y, d],
                        [x + w, y, d],
                        [x + w, y, 2.12 - d],
                        [x - w, y, 2.12 - d],
                    ]
                };
                let skirt = ring(1.72, h + 1.19, 0.044);
                let crown = ring(0.44, top, 0.78);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    house.panel([skirt[i], skirt[j], crown[j], crown[i]], home.roof);
                }
                house.block(
                    [5.52, 6.48],
                    [top - 0.04, top + 0.09],
                    [0.73, 1.39],
                    home.trim,
                );
                house.block(
                    [5.895, 6.105],
                    [top + 0.04, top + 0.52],
                    [0.96, 1.16],
                    HONEY,
                );
                clerestory(house, home, [4.83, 7.17], [h + 0.2, h + 1.], 4);
            }
            Self::Arcade => {
                // A glazed eyebrow, carried back until the vault passes
                // into the main pitch. Its ribs follow the same ellipse.
                let edge = |i: usize, y, d| {
                    let angle = PI * i as f32 / 12.;
                    [x - angle.cos() * 1.72, h + 0.31 + 1.39 * angle.sin() + y, d]
                };
                for i in 0..12 {
                    let front = edge(i, 0., 0.038);
                    let next = edge(i + 1, 0., 0.038);
                    house.panel(
                        [front, next, edge(i + 1, 0., rear), edge(i, 0., rear)],
                        home.roof,
                    );
                    house.panel(
                        [
                            [front[0], h, 0.31],
                            [next[0], h, 0.31],
                            edge(i + 1, 0., 0.31),
                            edge(i, 0., 0.31),
                        ],
                        home.siding,
                    );
                    house.panel(
                        [
                            edge(i, -0.17, 0.038),
                            edge(i + 1, -0.17, 0.038),
                            next,
                            front,
                        ],
                        home.trim,
                    );
                }
                clerestory(house, home, [5.06, 6.94], [h + 0.18, h + 1.12], 3);
            }
            Self::Steps => {
                // The public face steps up in masonry, with the ridge
                // and the two shoulders each finished in projecting stone.
                for (i, half) in [1.76, 1.43, 1.09, 0.64].into_iter().enumerate() {
                    let y = h + 0.61 + i as f32 * 0.53;
                    let depth = 0.28 - i as f32 * 0.025;
                    house.block([x - half, x + half], [h, y], [depth, rear], home.siding);
                    house.block(
                        [x - half - 0.067, x + half + 0.067],
                        [y - 0.07, y + 0.073],
                        [0.084, rear],
                        home.trim,
                    );
                }
                clerestory(house, home, [5.21, 6.79], [h + 0.18, h + 1.39], 2);
                house.block([5.73, 6.27], [h + 1.73, h + 2.02], [0.083, 0.29], HONEY);
            }
        }
    }
}

impl Trade {
    fn display(self, house: &mut Structure<'_>, home: Home) {
        match self {
            Self::Tickets => {
                // Brass grille around a low transaction opening. The
                // ticket books on the counter have contrast paper edges.
                for i in 0..9 {
                    let x = 5.237 + i as f32 * 0.198;
                    let bottom = if (3..=5).contains(&i) { 1.99 } else { 1.31 };
                    house.block(
                        [x - 0.029, x + 0.029],
                        [bottom, 2.46],
                        [0.245, 0.319],
                        HONEY,
                    );
                }
                house.block([5.15, 6.91], [2.42, 2.539], [0.19, 0.349], home.trim);
                house.block([5.57, 6.48], [1.929, 2.025], [0.21, 0.33], HONEY);
                for (i, color) in [OXIDE, CREAM, BLUE].into_iter().enumerate() {
                    let y = 1.31 + i as f32 * 0.096;
                    house.block([6.66, 7.21], [y, y + 0.095], [0.078, 0.326], color);
                }
            }
            Self::Books => {
                for (i, color) in [SPRUCE, OXIDE, HONEY, SLATE, BLUE, CREAM, OXIDE]
                    .into_iter()
                    .enumerate()
                {
                    let x = 5.115 + i as f32 * 0.247;
                    let y = 2.12 - (i % 3) as f32 * 0.126;
                    house.block([x, x + 0.23], [1.31, y], [0.127, 0.528], color);
                    house.block([x, x + 0.23], [y - 0.167, y - 0.096], [0.098, 0.162], CREAM);
                }
            }
            Self::Cheese => {
                for (x, y) in [(5.51, 1.31), (6.53, 1.31), (6.02, 1.702)] {
                    house.block(
                        [x - 0.456, x + 0.456],
                        [y, y + 0.396],
                        [0.134, 0.548],
                        HONEY,
                    );
                    house.block(
                        [x - 0.36, x + 0.36],
                        [y + 0.054, y + 0.304],
                        [0.123, 0.18],
                        [0.99, 0.71, 0.18],
                    );
                }
            }
            Self::Wharf => {
                // A framed round port in the base below the counter.
                for i in 0..12 {
                    let point = |j: usize, r: f32| {
                        let (s, c) = (j as f32 * PI / 6.).sin_cos();
                        [6.03 + r * c, 0.694 + r * s, 0.087]
                    };
                    house.panel(
                        [
                            point(i, 0.369),
                            point(i + 1, 0.369),
                            point(i + 1, 0.216),
                            point(i, 0.216),
                        ],
                        if i % 3 == 0 { OXIDE } else { STONE },
                    );
                }
            }
        }
    }
}

fn clerestory(
    house: &mut Structure<'_>,
    home: Home,
    [a, b]: [f32; 2],
    [lo, hi]: [f32; 2],
    panes: usize,
) {
    house.block(
        [a - 0.095, b + 0.095],
        [lo - 0.07, hi + 0.077],
        [0.079, 0.32],
        IRON,
    );
    pane(
        house,
        [
            [a, lo, 0.071],
            [b, lo, 0.071],
            [b, hi, 0.071],
            [a, hi, 0.071],
        ],
    );
    for i in 0..=panes {
        let u = a + (b - a) * i as f32 / panes as f32;
        house.block(
            [u - 0.048, u + 0.048],
            [lo - 0.044, hi + 0.04],
            [0.023, 0.112],
            home.trim,
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::{Facade, Home, Structure, finish};
    use crate::mesh::minnesota_architecture::{Elevation, Timber};
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn short_counters_leave_the_trade_mark_and_full_height_entry_clear() {
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 4,
            roof_rows: 2,
            door: 2,
            double: false,
            west_sign: false,
            style: Timber,
        };
        let grid = GridGeometry {
            width: 8,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut silhouettes = Vec::new();
        for (town, door) in [
            ("MnStPaul", [11, 9]),
            ("MnStPaul", [11, 13]),
            ("MnStPaul", [17, 13]),
            ("MnStPaul", [17, 25]),
            ("MnStPaul", [21, 19]),
            ("MnStPaul", [5, 11]),
            ("MnStPaul", [59, 17]),
            ("MnStPaul", [5, 39]),
            ("MnStPaul", [11, 63]),
            ("MnStPaul", [45, 61]),
            ("MnDuluth", [19, 9]),
            ("MnDuluth", [23, 81]),
            ("MnDuluth", [51, 49]),
            ("MnDuluth", [53, 15]),
            ("MnDuluth", [97, 83]),
            ("MnDuluth", [99, 77]),
        ] {
            let mut mesh = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut mesh,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            let street = Elevation::new(site, town, door);
            let home = Home::new(site, street, town, door);
            assert!(finish(&mut house, home, site, town, door));
            let mut roof = Vec::new();
            for &[x, y, z] in &mesh.positions {
                assert!((0.0..=64.).contains(&x) && (-32.0..=0.).contains(&z) && y >= 0.);
                if x > 16. && x < 32. {
                    assert!(
                        y >= 8. * street.wall || z <= -8. * street.setback,
                        "{door:?} doorway"
                    );
                    assert!(y <= 8. * home.eave || z <= -16., "{door:?} roof paint");
                }
                if x >= 32. && y > 8. * home.eave && z > -16. {
                    roof.push([x, y, z]);
                }
            }
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let n = Vec3::from_array(mesh.normals[a as usize]);
                assert!(
                    (q - p).cross(r - p).normalize().dot(n) > 0.999,
                    "{door:?} {p:?}"
                );
            }
            if !silhouettes.contains(&roof) {
                silhouettes.push(roof);
            }
        }
        assert_eq!(silhouettes.len(), 3);
    }
}
