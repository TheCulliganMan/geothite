use bevy::prelude::Vec3;

use super::{Elevation, Facade, Structure, finish};
use crate::city_lights;
use crate::mesh::minnesota_architecture::Timber;
use crate::mesh::{GridGeometry, SurfaceMeshData};

fn render(town: &str, door: [i32; 2], site: Facade) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let grid = GridGeometry {
        width: site.width,
        height: site.height,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut home = Structure {
        surface: &mut mesh,
        grid: &grid,
        west: 0.,
        south: 0.,
    };
    let street = Elevation::new(site, town, door);
    finish(
        &mut home,
        site,
        street,
        town,
        door,
        &mut SurfaceMeshData::default(),
    );
    mesh
}

const HOUSE: Facade = Facade {
    left: 0,
    top: 0,
    width: 8,
    height: 8,
    roof_rows: 4,
    door: 4,
    double: false,
    west_sign: false,
    style: Timber,
};

#[test]
fn porch_plates_reuse_the_emblem_above_the_original_door() {
    let grid = GridGeometry {
        width: 48,
        height: 48,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    for (town, door, height, roof_rows, column, rows) in [
        ("MnDetroitLakes", [33, 27], 8, 4, 2, 4),
        ("MnDetroitLakes", [41, 27], 6, 4, 2, 4),
        ("MnLeechLake", [11, 13], 6, 4, 2, 4),
        ("MnDuluth", [111, 9], 8, 4, 2, 4),
        ("MnBrainerd", [23, 15], 8, 4, 2, 6),
        ("MnBemidji", [33, 17], 8, 4, 2, 6),
        ("MnMinneapolis", [53, 17], 6, 2, 2, 4),
        ("MnMinneapolis", [74, 17], 8, 4, 4, 4),
        ("MnMinneapolis", [7, 45], 6, 4, 6, 4),
        ("MnRochester", [7, 7], 8, 4, 2, 0),
    ] {
        let site = Facade {
            left: 16,
            top: 8,
            height,
            roof_rows,
            door: column,
            width: if column == 6 { 12 } else { 8 },
            ..HOUSE
        };
        let mut solid = SurfaceMeshData::default();
        let mut paint = SurfaceMeshData::default();
        let mut house = Structure {
            surface: &mut solid,
            grid: &grid,
            west: 0.,
            south: 0.,
        };
        let street = Elevation::new(site, town, door);
        finish(&mut house, site, street, town, door, &mut paint);
        if rows == 0 {
            assert!(paint.uvs.is_empty());
            continue;
        }
        let col = site.left + column;
        let row = site.top + height - rows;
        let (u0, _, v0, _) = grid.uv(col, row);
        let (_, u1, _, v1) = grid.uv(col + 1, row + 1);
        assert_eq!(
            paint.uvs,
            [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
            "{town}"
        );
        let lintel = street.wall * 2. / (height - roof_rows) as f32;
        for [x, y, z] in paint.positions {
            assert!((column as f32 * 8. ..=(column + 2) as f32 * 8.).contains(&x));
            assert!(y > lintel * 8. && (-0.1..0.).contains(&z), "{town}");
        }
    }
}

#[test]
fn house_forms_differ_in_profile_and_keep_two_front_windows() {
    let mut roofs = Vec::new();
    for (town, door) in [
        ("MnStPaul", [15, 33]),
        ("MnMinneapolis", [53, 17]),
        ("MnDuluth", [39, 51]),
        ("MnBoundaryWaters", [43, 19]),
    ] {
        let mesh = render(town, door, HOUSE);
        let lights = city_lights::collect(&mesh);
        assert_eq!(lights.len(), 6, "{town}");
        for direction in [Vec3::X, Vec3::NEG_X, Vec3::Z] {
            assert_eq!(
                lights
                    .iter()
                    .filter(|light| light.direction.truncate() == direction)
                    .count(),
                2,
                "{town} {direction}"
            );
        }
        // Compare the actual street-facing ridge coordinates, without
        // relying on paint, course count or the house's side trim.
        let mut rim: Vec<_> = mesh
            .positions
            .iter()
            .filter(|[_, y, z]| *y > 37. && *z >= -0.25)
            .map(|[x, y, _]| [(x * 16.) as i32, (y * 16.) as i32])
            .collect();
        rim.sort_unstable();
        rim.dedup();
        assert!(!rim.is_empty() && !roofs.contains(&rim), "{town}");
        roofs.push(rim);
    }
}

#[test]
fn short_deep_and_signed_lots_keep_their_doors_and_valid_faces() {
    for (town, door, width, height, column, double, sign) in [
        ("MnStPaul", [15, 33], 4, 4, 2, false, false),
        ("MnStPaul", [23, 41], 8, 4, 2, false, false),
        ("MnMinneapolis", [62, 59], 12, 8, 8, false, true),
        ("MnMinneapolis", [53, 17], 8, 8, 4, false, false),
        ("MnMankato", [10, 11], 8, 4, 2, false, false),
        ("MnBemidji", [7, 15], 8, 10, 2, false, false),
        ("MnBoundaryWaters", [43, 19], 8, 6, 2, false, false),
        ("MnDuluth", [41, 31], 8, 8, 2, false, false),
        ("MnDuluth", [39, 51], 8, 4, 4, false, false),
        ("MnLeechLake", [9, 35], 8, 6, 2, true, false),
        ("MnBrainerd", [23, 15], 8, 8, 2, false, false),
        ("MnDetroitLakes", [25, 3], 8, 8, 2, false, false),
        ("MnDetroitLakes", [33, 27], 8, 8, 2, false, false),
        ("MnDetroitLakes", [41, 27], 8, 6, 2, false, false),
        ("MnRochester", [7, 7], 8, 8, 2, false, false),
        ("MnRochester", [7, 17], 8, 8, 2, false, false),
    ] {
        let site = Facade {
            width,
            height,
            roof_rows: if height == 4 { 2 } else { 4 },
            door: column,
            double,
            west_sign: sign,
            ..HOUSE
        };
        let mesh = render(town, door, site);
        let street = Elevation::new(site, town, door);
        // A sign reserves the whole bay. A plain entrance needs its
        // two painted rows clear up to the underside of the transom.
        let clearance = if sign {
            street.wall
        } else {
            street.wall * 2. / (height - site.roof_rows) as f32
        };
        let left = if sign { 0. } else { column as f32 };
        let right = column as f32 + if double { 4. } else { 2. };
        for &[x, y, z] in &mesh.positions {
            assert!((0.0..=8. * width as f32).contains(&x));
            assert!((-8. * height as f32..=0.).contains(&z));
            assert!(y >= 0.);
            assert!(
                z <= -street.setback * 8.
                    || y >= clearance * 8.
                    || x <= left * 8.
                    || x >= right * 8.,
                "{town} obstructed doorway or sign at {x}, {y}, {z}"
            );
        }
        for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
            let n = Vec3::from_array(mesh.normals[a as usize]);
            assert!(
                (q - p).cross(r - p).normalize().dot(n) > 0.999,
                "{town} bad face at {p:?}"
            );
        }
    }
}

#[test]
fn brainerd_outfitter_keeps_its_painted_roof_badge() {
    let site = Facade {
        height: 4,
        roof_rows: 2,
        door: 2,
        ..HOUSE
    };
    let mesh = render("MnBrainerd", [51, 23], site);
    let peak = Elevation::new(site, "MnBrainerd", [51, 23]).wall + 0.2;
    for &[x, y, z] in &mesh.positions {
        assert!(y <= peak * 8. || z <= -16. || !(16.0..32.0).contains(&x));
    }
}

#[test]
fn porch_shelters_the_door_without_entering_the_sign_or_rear_lane() {
    let site = Facade { door: 2, ..HOUSE };
    for (town, door) in [
        ("MnRochester", [7, 7]),
        ("MnRochester", [7, 17]),
        ("MnDetroitLakes", [33, 27]),
        ("MnBrainerd", [23, 15]),
    ] {
        let street = Elevation::new(site, town, door);
        let mesh = render(town, door, site);
        let roof = mesh.positions.as_chunks::<4>().0.iter().any(|face| {
            let spans = |test: fn(&[f32; 3]) -> bool| face.iter().any(test);
            spans(|p| p[0] <= 24.)
                && spans(|p| p[0] >= 24.)
                && spans(|p| p[2] > -1.)
                && face.iter().any(|p| p[2] <= -8. * street.setback)
                && face.iter().all(|p| p[1] > 16. && p[1] < street.wall * 8.)
        });
        assert!(roof, "{town} {door:?} no porch cover");
        // Casements in the rear wall stay under the overhang and cannot
        // emit into the adjacent lane.
        for &[_, y, z] in &mesh.positions {
            assert!(y >= street.wall * 8. || z >= -8. * (site.height as f32 - 0.12));
        }
    }
    let lab = render("MnRochester", [23, 9], site);
    let street = Elevation::new(site, "MnRochester", [23, 9]);
    assert!(
        lab.positions
            .iter()
            .all(|&[_, y, z]| y >= street.wall * 8. || z <= -8. * street.setback)
    );
}
