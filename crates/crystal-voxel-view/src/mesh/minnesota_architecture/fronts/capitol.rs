//! Limestone arcade below St Paul's existing banner poles and pediment.

use super::{CREAM, Civic, Elevation, Facade, GOLD, IRON, SPRUCE, STONE, Structure};

pub(super) fn finish(house: &mut Structure<'_>, site: Facade, street: Elevation) {
    // The west portico spans three bays. Leave a changed drawing alone.
    if site.style != Civic
        || (site.width, site.height, site.roof_rows, site.door) != (16, 16, 4, 4)
        || site.double
    {
        return;
    }
    let floor = street.wall / 3.;
    let back = street.setback;
    let ashlar = [0.62, 0.48, 0.32];
    let wall = [back - 0.12, back + 0.01];

    // Return the stone behind the standards. The center pier at x=8
    // separates the recessed entrance from the two broad east arches.
    for span in [[0.19, 2.], [14., 15.81]] {
        house.block(span, [floor, street.wall], wall, ashlar);
    }
    house.block([2., 14.], [floor, street.wall], wall, ashlar);
    for span in [[0.19, 4.], [6., 15.81]] {
        house.block(span, [0., floor], wall, ashlar);
        house.block(span, [0., 0.34], [back - 0.31, back], CREAM);
        house.block(span, [0.33, 0.42], [back - 0.34, back], STONE);
    }
    for x in [9.8, 13.] {
        house.window(x, 1.29, [0.59, floor - 0.19], back, STONE);
    }

    // The projecting pediment peaks at floor + 2.28. At either side
    // its sloping coping gives the shorter fanlights an extra half cell.
    for x in [3., 7.] {
        house.window(x, 0.71, [floor + 2.01, 2. * floor - 0.24], back, STONE);
    }
    let y = floor + 2.83;
    house.block(
        [4.48, 5.52],
        [y - 0.48, y + 0.48],
        [back - 0.23, back],
        CREAM,
    );
    for (radius, depth, paint) in [(0.41, 0.25, SPRUCE), (0.25, 0.28, GOLD)] {
        let d = back - depth;
        house.panel(
            [
                [5., y - radius, d],
                [5. + radius, y, d],
                [5., y + radius, d],
                [5. - radius, y, d],
            ],
            paint,
        );
    }

    // Recess the original two-cell door between bronze jambs. The
    // sidelights line up with the gaps between the paired stone columns.
    house.block([4., 6.], [2., floor], wall, ashlar);
    for x in [3.91, 6.09] {
        house.block(
            [x - 0.085, x + 0.085],
            [0., 2.21],
            [back - 0.36, back],
            SPRUCE,
        );
    }
    house.block(
        [5. - 1.28, 5. + 1.28],
        [2., 2.22],
        [back - 0.39, back],
        SPRUCE,
    );
    house.block([3.63, 6.37], [2.21, 2.31], [back - 0.43, back], GOLD);
    for x in [2.66, 7.34] {
        house.window(x, 0.37, [0.68, floor - 0.37], back, IRON);
    }
}

#[cfg(test)]
mod tests {
    use super::{Civic, Elevation, Facade, Structure, finish};
    use crate::city_lights;
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn six_recessed_lights_clear_the_live_west_door() {
        let site = Facade {
            left: 0,
            top: 0,
            width: 16,
            height: 16,
            roof_rows: 4,
            door: 4,
            double: false,
            west_sign: false,
            style: Civic,
        };
        let street = Elevation::new(site, "MnStPaul", [40, 11]);
        let grid = GridGeometry {
            width: 16,
            height: 16,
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
        finish(&mut house, site, street);
        assert_eq!(city_lights::collect(&surface).len(), 6);
        assert!(surface.indices.len() <= 3 * 1000);
        for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
            let triangle = [a, b, c].map(|i| surface.positions[i as usize]);
            assert!(triangle.iter().all(|&[x, y, z]| {
                (0.0..=128.).contains(&x)
                    && (0.0..=8. * street.wall).contains(&y)
                    && (-8. * (street.setback + 0.05)..=-8. * 0.86).contains(&z)
            }));
            assert!(
                triangle.iter().all(|p| p[0] <= 32.)
                    || triangle.iter().all(|p| p[0] >= 48.)
                    || triangle.iter().all(|p| p[1] >= 16.),
                "door covered by {triangle:?}"
            );
        }
    }
}
