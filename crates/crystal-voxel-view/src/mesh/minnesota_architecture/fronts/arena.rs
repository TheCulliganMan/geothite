//! Paired glass doors and bronze transoms for the two native gym plans.

use super::{Elevation, Facade, GOLD, IRON, Paint, Structure, city_lights};

const BRONZE: Paint = [0.54, 0.246, 0.069];
const LAKE: Paint = [0.06, 0.31, 0.49];
const SKY: Paint = [0.38, 0.72, 0.81];

pub(super) fn entrance(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    frame: Paint,
) -> bool {
    // The Kanto drawing puts the door east of the center sign. The other
    // two sheets put it directly below GYM, with a cup on its right.
    if site.width != 12 || site.double || !matches!(site.door, 4 | 8) {
        return false;
    }
    let left = site.door as f32;
    let back = street.setback;
    let course = street.wall / (site.height - site.roof_rows) as f32;
    let head = 2. * course;
    doors(house, left, head, back);

    // Keep the deep part of the canopy over just the doorway. Its eastern
    // return would otherwise shade the cup when seen from above.
    let span = [left, left + 2.];
    house.block(span, [head + 0.04, head + 0.22], [0.09, back], frame);
    house.block(span, [head + 0.07, head + 0.14], [0.035, 0.11], GOLD);
    house.panel(
        [
            [left, head + 0.22, 0.09],
            [left + 2., head + 0.22, 0.09],
            [left + 2., head + 0.24, 0.09],
            [left, head + 0.24, 0.09],
        ],
        BRONZE,
    );
    house.panel(
        [
            [left, head + 0.24, 0.09],
            [left + 2., head + 0.24, 0.09],
            [left + 2., head + 0.36, back],
            [left, head + 0.36, back],
        ],
        BRONZE,
    );
    for x in span {
        let mut edge = [
            [x, head + 0.22, 0.09],
            [x, head + 0.22, back],
            [x, head + 0.36, back],
            [x, head + 0.24, 0.09],
        ];
        if x == left {
            edge.reverse();
        }
        house.panel(edge, BRONZE);
    }

    // A shallow glazed transom continues above the trophy case. Its
    // top follows the underside of the source lettering even on tall gyms.
    let panes = if site.door == 4 { 4 } else { 2 };
    let top = 3. * course;
    let bay = [left, left + panes as f32];
    house.block(bay, [head + 0.14, top], [back - 0.1, back], IRON);
    for i in 0..panes {
        let x = left + i as f32;
        light(
            house,
            [x + 0.07, x + 0.93],
            [head + 0.36, top - 0.1],
            back - 0.12,
        );
    }
    house.block(bay, [top - 0.1, top], [back - 0.22, back], BRONZE);
    if site.door == 4 {
        house.block(
            [6., 8.],
            [head + 0.18, head + 0.32],
            [back - 0.16, back],
            frame,
        );
        crest(house, course, back);
    }
    true
}

fn doors(house: &mut Structure<'_>, left: f32, head: f32, back: f32) {
    let span = [left, left + 2.];
    house.block(span, [0., head], [back - 0.025, back], IRON);
    for side in [-1., 1.] {
        let x = left + 1. + side * 0.5;
        let jamb = x + side * 0.43;
        let pull = x - side * 0.33;
        house.block(
            [jamb - 0.06, jamb + 0.06],
            [0., head],
            [back - 0.09, back],
            BRONZE,
        );
        light(
            house,
            [x - 0.37, x + 0.37],
            [0.27, head - 0.13],
            back - 0.045,
        );
        house.block(
            [x - 0.38, x + 0.38],
            [0.09, 0.24],
            [back - 0.06, back],
            BRONZE,
        );
        house.block(
            [pull - 0.052, pull + 0.052],
            [0.74, 1.33],
            [back - 0.095, back - 0.04],
            GOLD,
        );
        // Narrow reflections follow the same sky across both leaves.
        let d = back - 0.06;
        let y = head - 0.22;
        house.panel(
            [
                [x - 0.33, y - 0.53, d],
                [x - 0.2, y - 0.53, d],
                [x + 0.26, y, d],
                [x + 0.13, y, d],
            ],
            SKY,
        );
    }
    house.panel(
        [
            [left, 0.015, 0.05],
            [left + 2., 0.015, 0.05],
            [left + 2., 0.015, back],
            [left, 0.015, back],
        ],
        BRONZE,
    );
}

fn light(house: &mut Structure<'_>, [a, b]: [f32; 2], [lo, hi]: [f32; 2], d: f32) {
    let first = house.surface.positions.len();
    house.panel([[a, lo, d], [b, lo, d], [b, hi, d], [a, hi, d]], LAKE);
    city_lights::mark_window(house.surface, first..first + 4, first, false);
}

// Faceted north star on a recessed enamel panel, beside the live GYM type.
fn crest(house: &mut Structure<'_>, course: f32, back: f32) {
    let y = 3.5 * course;
    house.block(
        [6., 8.],
        [3. * course, 4. * course],
        [back - 0.14, back],
        IRON,
    );
    let d = back - 0.17;
    for side in [-1., 1.] {
        let x = 7. + 0.7 * side;
        house.block(
            [x - 0.23, x + 0.23],
            [y - 0.05, y + 0.05],
            [d, back - 0.12],
            BRONZE,
        );
    }
    // Each quadrant is a plane from the raised center to two adjacent points.
    let radius = 0.36 * course;
    let rim = back - 0.141;
    for (x, h) in [(radius, 0.), (0., radius), (-radius, 0.), (0., -radius)] {
        house.panel(
            [
                [7., y, rim - 0.15],
                [7. + x, y + h, rim],
                [7. + (x - h) * 0.32, y + (h + x) * 0.32, rim - 0.15 * 0.36],
                [7. - h, y + x, rim],
            ],
            GOLD,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::Gym;
    use super::{Elevation, Facade, IRON, Structure, city_lights, entrance};
    use crate::mesh::{GridGeometry, SurfaceMeshData};
    use bevy::prelude::Vec3;

    #[test]
    fn glazed_doors_follow_the_opening_and_leave_both_signs_clear() {
        for (town, door, height) in [
            ("MnMankato", 4, 8),
            ("MnBemidji", 4, 8),
            ("MnMinneapolis", 4, 12),
            ("MnStPaul", 8, 8),
        ] {
            let site = Facade {
                left: 0,
                top: 0,
                width: 12,
                height,
                roof_rows: 4,
                door,
                double: false,
                west_sign: false,
                style: Gym,
            };
            let street = Elevation::new(site, town, [0, 0]);
            let grid = GridGeometry {
                width: 12,
                height,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut surface = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            assert!(!entrance(
                &mut house,
                Facade {
                    double: true,
                    ..site
                },
                street,
                IRON
            ));
            assert!(house.surface.positions.is_empty());
            assert!(entrance(&mut house, site, street, IRON));
            assert!(surface.indices.len() <= 3 * 240);
            let lights = city_lights::collect(&surface);
            assert_eq!(lights.len(), if door == 4 { 6 } else { 4 });
            let course = street.wall / (height - 4) as f32;
            for offset in [0.5, 1.5] {
                assert!(lights.iter().any(|light| {
                    (light.position.x / 8. - door as f32 - offset).abs() < 0.01
                        && light.position.y / 8. < 2. * course
                }));
            }
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let tri = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]) / 8.);
                let [p, q, r] = tri;
                let normal = Vec3::from_array(surface.normals[a as usize]);
                assert!((q - p).cross(r - p).normalize().dot(normal) > 0.999);
                assert!(tri.iter().all(|v| (0.0..=street.setback).contains(&-v.z)));
                if door == 8 {
                    assert!(tri.iter().all(|v| v.x >= 8.));
                    continue;
                }
                // Project the lower fascia back to the wall along the 45° camera.
                assert!(
                    tri.iter().all(|v| v.x <= 6.)
                        || tri
                            .iter()
                            .all(|v| v.y - v.z - street.setback >= 2. * course),
                    "{town} shaded the cup: {tri:?}"
                );
                assert!(
                    tri.iter().all(|v| v.x >= 6.) || tri.iter().all(|v| v.y <= 3. * course),
                    "{town} covered GYM: {tri:?}"
                );
            }
        }
    }
}
