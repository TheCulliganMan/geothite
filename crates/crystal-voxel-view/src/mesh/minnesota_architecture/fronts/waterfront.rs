//! Upper floors along Duluth's waterfront. The awning and the complete
//! four-row painting below it belong to the original storefront.

use std::f32::consts::TAU;

use super::{
    COPPER, CREAM, Elevation, Facade, GLASS, GOLD, Harbor, IRON, Mill, OXIDE, Paint, SLATE, SPRUCE,
    STONE, Structure, city_lights,
};

const CEDAR: Paint = [0.52, 0.23, 0.081];
const NAVY: Paint = [0.035, 0.113, 0.223];
const VERMILION: Paint = [0.8, 0.092, 0.037];

pub(super) fn finish(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    door: [i32; 2],
) -> bool {
    if site.door != 4 || site.double || site.west_sign || site.roof_rows != 4 {
        return false;
    }
    let wall = street.wall;
    let back = street.setback;
    let base = wall * 0.5 + 0.82;
    let top = wall - 0.16;
    match (site.style, site.width, site.height, door) {
        // The Lookout Lodge has a projecting timber bay under its red
        // ridge. The weather station has an enclosed observation deck.
        (Harbor, 12, 12, [8, 9]) => {
            for x in [1.87, 10.13] {
                house.window(x, 1.25, [base + 0.12, top - 0.08], back, SLATE);
            }
            gallery(house, [3.44, 8.56], [base, top], back, CEDAR, 3);
            gable(house, 6., wall, CEDAR, VERMILION);
        }
        (Harbor, 12, 12, [100, 9]) => {
            gallery(house, [0.35, 11.65], [base, top], back, NAVY, 7);
            for x in [0.74, 11.26] {
                house.block([x - 0.09, x + 0.09], [base, top], [0.13, 0.82], STONE);
            }
            port(house, 6., wall + 1.64, 0.96, 0.21);
        }
        // Reading Hall. Paired, narrow lights between copper pilasters.
        (Harbor, 16, 12, [46, 9]) => {
            for i in 0..4 {
                let x = i as f32 * 4. + 2.;
                for dx in [-0.79, 0.79] {
                    house.window(x + dx, 0.59, [base + 0.19, top - 0.13], back, STONE);
                }
                let span = [x - 1.75, x + 1.75];
                house.block(span, [base, base + 0.16], [0.21, back], COPPER);
                house.block(span, [top - 0.1, top + 0.04], [0.18, back], COPPER);
            }
            for x in [0.23, 4., 8., 12., 15.77] {
                house.block(
                    [x - 0.14, x + 0.14],
                    [base, top],
                    [0.3, back + 0.03],
                    SPRUCE,
                );
                house.block([x - 0.21, x + 0.21], [top - 0.32, top], [0.2, 0.55], GOLD);
            }
        }
        (Harbor, 16, 12, [72, 9]) => {
            // Individual balconies at the Hillside Hostel.
            for (i, trim) in [VERMILION, COPPER, OXIDE, NAVY].into_iter().enumerate() {
                let x = i as f32 * 4. + 2.;
                house.window(x, 1.29, [base + 0.16, top - 0.11], back, trim);
                balcony(house, [x - 1.73, x + 1.73], base, trim);
            }
        }
        (Harbor, 16, 12, [20, 69]) => {
            house.block([0.22, 15.78], [base, top], [0.39, back + 0.03], NAVY);
            for x in [2., 6., 10., 14.] {
                port(house, x, (base + top) * 0.5, 1.21, 0.38);
            }
            for y in [base, top - 0.12] {
                house.block([0.14, 15.86], [y, y + 0.12], [0.28, 0.51], STONE);
            }
        }
        (Harbor, 16, 12, [106, 83]) => {
            gallery(house, [0.31, 15.69], [base, top], back, COPPER, 8);
            balcony(house, [3.68, 12.32], base + 0.04, NAVY);
        }
        (Mill, 20, 12, [6, 29]) => {
            // Union Hall's fanlight sits on a projecting limestone bay.
            for x in [2., 6., 14., 18.] {
                house.window(x, 1.32, [base + 0.09, top - 0.06], back, OXIDE);
            }
            house.block([8.01, 11.99], [base, wall], [0.49, back + 0.05], STONE);
            house.window(10., 1.46, [base + 0.07, top - 0.18], 0.48, SPRUCE);
            gable(house, 10., wall, SPRUCE, STONE);
        }
        (Mill, 24, 12, [18, 37]) => {
            // Braced pairs of sliding shutters below the ore crane.
            for x in [2., 6., 18., 22.] {
                house.window(x, 1.39, [base + 0.09, top - 0.14], back, OXIDE);
            }
            loading_bay(house, base, top, back);
        }
        (Harbor, 24, 24, [106, 57]) => {
            // Maritime Co-op. Stagger the ship-like galleries around a
            // central stack of brass lights running up to the bridge.
            let step = wall / 5.;
            house.block(
                [10.28, 13.72],
                [step + 0.81, wall],
                [0.39, back + 0.02],
                NAVY,
            );
            for floor in 1usize..5 {
                let low = step * floor as f32 + if floor == 1 { 0.83 } else { 0.19 };
                let high = step * (floor + 1) as f32 - 0.12;
                port(house, 12., (high + low) * 0.5, 1.01, 0.38);
                for (i, span) in [[0.38, 10.23], [13.77, 23.62]].into_iter().enumerate() {
                    if floor == 4 || floor % 2 == i {
                        gallery(house, span, [low, high], back, COPPER, 5);
                    } else {
                        let mid = (span[0] + span[1]) * 0.5;
                        for offset in [-3.17, 0., 3.17] {
                            house.window(
                                mid + offset,
                                1.26,
                                [low + 0.11, high - 0.12],
                                back,
                                SLATE,
                            );
                        }
                    }
                }
            }
        }
        _ => return false,
    }
    true
}

// Angled returns carry the glazing back to the original painted wall.
fn gallery(
    house: &mut Structure<'_>,
    [a, b]: [f32; 2],
    [low, high]: [f32; 2],
    back: f32,
    trim: Paint,
    count: usize,
) {
    let left = a + 0.64;
    let right = b - 0.64;
    let front = 0.28;
    let start = house.surface.positions.len();
    let corners = [(a, back), (left, front), (right, front), (b, back)];
    for pair in corners.windows(2) {
        let [(x, d), (xx, dd)] = [pair[0], pair[1]];
        for (bottom, top, color) in [
            (low, low + 0.31, trim),
            (low + 0.31, high - 0.26, GLASS),
            (high - 0.26, high, trim),
        ] {
            let first = house.surface.positions.len();
            house.panel(
                [[x, bottom, d], [xx, bottom, dd], [xx, top, dd], [x, top, d]],
                color,
            );
            if color == GLASS {
                city_lights::mark_window(house.surface, first..first + 4, start, false);
            }
        }
    }
    // Close both angled returns with a single sloping sheet of flashing.
    house.panel(
        [
            [left, high, front],
            [right, high, front],
            [b, high + 0.12, back],
            [a, high + 0.12, back],
        ],
        trim,
    );
    for i in 0..=count {
        let x = left + (right - left) * i as f32 / count as f32;
        house.block([x - 0.069, x + 0.069], [low, high], [0.18, 0.33], CREAM);
    }
    house.block([left, right], [high - 0.8, high - 0.72], [0.17, 0.31], IRON);
    for y in [low, high - 0.18] {
        house.block(
            [left - 0.2, right + 0.2],
            [y, y + 0.18],
            [0.12, back + 0.04],
            trim,
        );
    }
    house.block(
        [left - 0.19, right + 0.19],
        [low + 0.04, low + 0.112],
        [0.083, 0.15],
        GOLD,
    );
}

fn balcony(house: &mut Structure<'_>, [a, b]: [f32; 2], y: f32, trim: Paint) {
    house.block([a, b], [y, y + 0.16], [0.041, 1.06], trim);
    let rails = ((b - a) / 0.53).round() as usize;
    for i in 0..=rails {
        let x = a + 0.07 + (b - a - 0.14) * i as f32 / rails as f32;
        house.block(
            [x - 0.045, x + 0.045],
            [y + 0.15, y + 0.88],
            [0.08, 0.16],
            CREAM,
        );
    }
    house.block([a, b], [y + 0.84, y + 0.96], [0.02, 0.19], trim);
}

fn port(house: &mut Structure<'_>, x: f32, y: f32, r: f32, d: f32) {
    let point = |i: usize, scale: f32, depth: f32| {
        let (s, c) = (i as f32 * TAU / 16.).sin_cos();
        [x + r * scale * c, y + r * scale * s, depth]
    };
    let first = house.surface.positions.len();
    // Keep one contiguous pane for the city light collector. The brass
    // bezel surrounds its corners, with the bars in front of the glass.
    let half = r * 0.52;
    let face = d - 0.017;
    house.panel(
        [
            [x - half, y - half, face],
            [x + half, y - half, face],
            [x + half, y + half, face],
            [x - half, y + half, face],
        ],
        GLASS,
    );
    city_lights::mark_window(house.surface, first..first + 4, first, false);
    for i in 0..16 {
        for (inner, outer, near, far, color) in [
            (0.5, 0.78, d - 0.01, d - 0.01, GLASS),
            (0.78, 0.88, d - 0.02, d - 0.13, GOLD),
            (0.88, 1., d - 0.13, d + 0.02, CEDAR),
        ] {
            house.panel(
                [
                    point(i, inner, near),
                    point(i, outer, far),
                    point(i + 1, outer, far),
                    point(i + 1, inner, near),
                ],
                color,
            );
        }
    }
    let span = 0.78 * r;
    house.block(
        [x - 0.055, x + 0.055],
        [y - span, y + span],
        [d - 0.1, d],
        IRON,
    );
    house.block(
        [x - span, x + span],
        [y - 0.055, y + 0.055],
        [d - 0.09, d],
        IRON,
    );
}

fn gable(house: &mut Structure<'_>, x: f32, y: f32, wall: Paint, trim: Paint) {
    let low = y + 0.2;
    let high = low + 1.25;
    for (a, b, ya, yb) in [(x - 2.32, x, low, high), (x, x + 2.32, high, low)] {
        house.panel(
            [
                [a, low, 0.085],
                [b, low, 0.085],
                [b, yb + 0.08, 0.085],
                [a, ya + 0.08, 0.085],
            ],
            wall,
        );
        house.panel(
            [
                [a, ya, 0.025],
                [b, yb, 0.025],
                [b, yb + 0.18, 0.025],
                [a, ya + 0.18, 0.025],
            ],
            trim,
        );
        house.panel(
            [
                [a, ya + 0.18, 0.025],
                [b, yb + 0.18, 0.025],
                [b, yb + 0.18, 0.58],
                [a, ya + 0.18, 0.58],
            ],
            trim,
        );
    }
    house.block([x - 0.078, x + 0.078], [low, high], [0.04, 0.14], CREAM);
}

fn loading_bay(house: &mut Structure<'_>, low: f32, high: f32, back: f32) {
    house.block([8.62, 15.38], [low, high], [0.48, back + 0.02], IRON);
    for i in 0..12 {
        let x = 8.91 + i as f32 * 0.515;
        house.block(
            [x, x + 0.48],
            [low + 0.18, high - 0.18],
            [0.37, 0.52],
            CEDAR,
        );
    }
    for x in [9., 12.] {
        let (a, b) = (x + 0.09, x + 2.91);
        let (lo, hi) = (low + 0.26, high - 0.41);
        for (y, yy, d) in [(lo, hi, 0.29), (hi, lo, 0.28)] {
            house.panel(
                [[a, y, d], [b, yy, d], [b, yy + 0.16, d], [a, y + 0.16, d]],
                CREAM,
            );
        }
    }
    for x in [9., 12., 15.] {
        house.block([x - 0.08, x + 0.08], [low, high], [0.24, 0.53], IRON);
    }
    for y in [low, high - 0.19] {
        house.block([8.45, 15.55], [y, y + 0.19], [0.085, back], IRON);
        for x in [9., 10., 11., 12., 13., 14., 15.] {
            house.block(
                [x - 0.055, x + 0.055],
                [y + 0.05, y + 0.14],
                [0.04, 0.12],
                GOLD,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::{Elevation, Facade, Harbor, Mill, Structure, finish};
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn waterfront_galleries_leave_the_painted_storey_and_awning_clear() {
        let grid = GridGeometry {
            width: 24,
            height: 24,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (style, width, height, door) in [
            (Harbor, 12, 12, [8, 9]),
            (Harbor, 12, 12, [100, 9]),
            (Harbor, 16, 12, [46, 9]),
            (Harbor, 16, 12, [72, 9]),
            (Harbor, 16, 12, [20, 69]),
            (Harbor, 16, 12, [106, 83]),
            (Mill, 20, 12, [6, 29]),
            (Mill, 24, 12, [18, 37]),
            (Harbor, 24, 24, [106, 57]),
        ] {
            let site = Facade {
                left: 0,
                top: 0,
                width,
                height,
                roof_rows: 4,
                door: 4,
                double: false,
                west_sign: false,
                style,
            };
            let street = Elevation::new(site, "MnDuluth", door);
            let mut mesh = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut mesh,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            assert!(!finish(&mut house, site, street, [0, 0]));
            assert!(!finish(
                &mut house,
                Facade { height: 8, ..site },
                street,
                door
            ));
            assert!(house.surface.positions.is_empty());
            assert!(finish(&mut house, site, street, door));
            assert!(!mesh.indices.is_empty());
            let awning = street.wall * 4. / (height - site.roof_rows) as f32 + 0.74;
            for &[x, y, z] in &mesh.positions {
                assert!((0.0..=width as f32 * 8.).contains(&x), "{door:?}");
                assert!((-9.0..=0.).contains(&z), "{door:?}");
                assert!(y >= awning * 8., "{door:?} descends to {y}");
            }
            for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                let n = Vec3::from_array(mesh.normals[a as usize]);
                assert!((q - p).cross(r - p).dot(n) > 0., "{door:?} at {p:?}");
            }
        }
    }
}
