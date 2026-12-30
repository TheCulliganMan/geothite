use bevy::math::{Vec2, Vec3};

use super::{Facade, GridGeometry, Style, TerrainMeshData, append, dwellings, northstar};
use crate::mesh::BuildingPlacement;

const LOT: Facade = Facade {
    left: 0,
    top: 0,
    width: 8,
    height: 8,
    door: 2,
    double: false,
    roof_rows: 4,
    west_sign: false,
    style: Style::Timber,
};

fn grid(width: usize, height: usize) -> GridGeometry {
    GridGeometry {
        width,
        height,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: -16.,
        origin_z: -(height as f32 * 8.),
    }
}

#[test]
fn civic_fronts_fit_their_actual_parcels_in_both_seasons() {
    let select = super::civic::select;
    for (town, door, width, height, style) in [
        ("MnStateFairgrounds", [11, 17], 28, 8, Style::Fair),
        ("MnStateFairgrounds", [7, 51], 20, 8, Style::Fair),
        ("MnStateFairgrounds", [75, 51], 24, 8, Style::Fair),
        ("MnBoundaryWaters", [43, 19], 8, 6, Style::Timber),
        ("MnStPaul", [23, 41], 8, 8, Style::Civic),
        ("MnMankato", [9, 27], 8, 8, Style::Timber),
        ("MnMankato", [15, 27], 8, 8, Style::Timber),
        ("MnMankato", [21, 27], 8, 8, Style::Timber),
    ] {
        let site = Facade { width, height, style, ..LOT };
        let model = select(town, door, site).expect("matched street drawing");
        assert!(select(town, [door[0] + 1, door[1]], site).is_none());
        assert!(select(town, door, Facade { width: width - 4, ..site }).is_none());
        for snow in [false, true] {
            let mut surface = crate::mesh::SurfaceMeshData::default();
            assert!(model.place_street(&mut surface, Vec3::ZERO, Vec3::ONE, snow));
            assert!(surface.positions.len() > 4000);
            assert!(surface.positions.iter().all(|&[x, y, z]| {
                (0.0..=width as f32 * 8.).contains(&x)
                    && y.is_finite()
                    && (-(height as f32) * 8.0..=0.).contains(&z)
            }));
        }
    }
}

#[test]
fn mankato_square_keeps_the_two_entrances_and_only_the_hall_tells_time() {
    let site = Facade { width: 12, door: 4, style: Style::Gym, ..LOT };
    let select = super::civic::select;
    assert!(select("MnMankato", [32, 11], Facade { door: 8, ..site }).is_none());
    assert!(select("MnMankato", [10, 11], Facade { width: 8, ..site }).is_none());
    assert!(select("MnMankato", [14, 11], site).is_none());
    for (door, ceiling, dial) in [([10, 11], 51.2, false), ([32, 11], 60., true)] {
        let front = select("MnMankato", door, site).expect("Mankato civic building");
        let mut clear = 0;
        for snow in [false, true] {
            let mut out = crate::mesh::SurfaceMeshData::default();
            assert!(front.place_street(&mut out, Vec3::ZERO, Vec3::ONE, snow));
            assert!(out.positions.iter().all(|&[x, y, z]| {
                (0.0..=96.).contains(&x) && (0.0..ceiling).contains(&y) && (-64.0..=0.).contains(&z)
            }));
            assert!(out.normals.iter().flatten().all(|n| n.is_finite()));
            let clock = out.uvs.iter().filter(|p| {
                (p[0] - 86_800.).abs() <= 16.1 && (p[1] - 85_600.).abs() <= 16.1
            }).count();
            assert_eq!(clock > 0, dial);
            assert!(out.positions.len() > clear);
            clear = out.positions.len();
        }
    }
}

#[test]
fn clerk_house_is_confined_to_both_seasons_of_the_original_lot() {
    let town = "MnRochester";
    let door = [7, 7];
    let select = super::civic::select;
    assert!(select(town, [7, 17], LOT).is_none());
    assert!(select(town, door, Facade { width: 12, ..LOT }).is_none());
    assert!(select(town, door, Facade { door: 4, ..LOT }).is_none());
    let parts = select(town, door, LOT).expect("clerk house").parts().expect("lunch tins");
    for snow in [false, true] {
        let mut out = crate::mesh::SurfaceMeshData::default();
        assert!(super::shell(&mut out, parts, Vec3::ZERO, Vec3::ONE, snow, ["Street", "StreetSnow"]));
        assert!(out.positions.iter().all(|&[x, y, z]| {
            (0.0..=64.).contains(&x) && (0.0..=51.2).contains(&y) && (-64.0..=0.).contains(&z)
        }));
    }
}

#[test]
fn the_drawing_and_address_together_select_the_live_fittings() {
    let compass = Facade { height: 6, ..LOT };
    let tools = Facade { width: 12, door: 4, ..LOT };
    let mill = Facade { style: Style::Mill, width: 12, door: 6, ..LOT };
    for (owner, door, site, role) in [
        ("MnLeechLake", [9, 35], compass, 86_758.),
        ("MnR02C00R00", [52, 33], tools, 86_760.),
        ("MnR03C00R00", [31, 29], LOT, 86_753.),
        ("MnMinneapolis", [9, 11], mill, 86_757.),
    ] {
        for snow in [false, true] {
            let mut mesh = TerrainMeshData::default();
            let mut paint = northstar::Paintings::default();
            let grid = grid(site.width, site.height);
            assert!(append(&mut mesh, &grid, owner, door, site, &mut paint, snow));
            let doorway = Vec2::new((site.door + 1) as f32 * 8. - 16., -8.);
            let [building] = mesh.rigid_buildings.as_slice() else {
                panic!("expected one reveal group at {owner}");
            };
            assert_eq!(building.doorway, doorway);
            let fittings = &mesh.solid.uvs[building.vertices.clone()];
            assert!(fittings.iter().any(|uv| uv[0] == role), "{owner} snow={snow}");
            if owner == "MnLeechLake" {
                for direction in [1., -1.] {
                    assert!(fittings.contains(&[role, direction]));
                }
            }
            assert!(mesh.rigid_paint.is_empty() && mesh.cutaway_links.is_empty());
            for other in [Facade { double: true, ..site }, Facade { door: 0, ..site }] {
                assert!(!append(&mut mesh, &grid, owner, door, other, &mut paint, snow));
            }
            assert_eq!(mesh.rigid_buildings.len(), 1);
        }
    }
}

#[test]
fn the_border_pines_hut_is_addressed_in_the_roof_chunks_coordinates() {
    let site = BuildingPlacement {
        column: 0, row: 0, width: 12, height: 12, roof_rows: 4, ground_tile_index: 5,
    };
    let grid = grid(12, 12);
    for snow in [true, false] {
        let mut out = TerrainMeshData::default();
        let doorstep = Vec2::new(24., 88.);
        assert!(!dwellings::landmark(
            &mut out, &grid, "MnR17C00R01", [45, 1], site, doorstep, snow,
        ));
        assert!(out.solid.positions.is_empty());
        assert!(dwellings::landmark(
            &mut out, &grid, "MnR17C00R00", [45, 49], site, doorstep, snow,
        ));
        assert!(out.solid.positions.iter().any(|p| Vec3::from_array(*p).y > 74.));
        assert_eq!(out.flues.len(), usize::from(snow));
    }
}


#[test]
fn duluth_lots_with_different_sills_keep_their_own_doorway() {
    for (door, style, width, height, sill, role) in [
        ([72, 41], Style::Harbor, 12, 8, 4, Some(86_763.)),
        ([48, 31], Style::Gym, 12, 8, 4, None),
        ([18, 37], Style::Mill, 24, 12, 4, None),
        ([87, 77], Style::Timber, 8, 8, 6, None),
        ([51, 49], Style::Timber, 8, 4, 2, None),
        ([106, 83], Style::Harbor, 16, 12, 4, Some(86_742.)),
        ([100, 9], Style::Harbor, 12, 12, 4, Some(86_765.)),
    ] {
        let site = Facade {
            style,
            width,
            height,
            door: sill,
            roof_rows: if height == 4 { 2 } else { 4 },
            ..LOT
        };
        let grid = grid(width, height);
        for snow in [false, true] {
            let mut mesh = TerrainMeshData::default();
            let mut paint = northstar::Paintings::default();
            assert!(append(&mut mesh, &grid, "MnDuluth", door, site, &mut paint, snow));
            let [building] = mesh.rigid_buildings.as_slice() else {
                panic!("expected one Duluth cutaway at {door:?}");
            };
            assert_eq!(building.doorway, Vec2::new((sill + 1) as f32 * 8. - 16., -8.));
            if let Some(tag) = role {
                let fittings = &mesh.solid.uvs[building.vertices.clone()];
                assert!(fittings.iter().any(|uv| uv[0] == tag), "missing fitting at {door:?}");
            }
            let landing = [door[0], door[1] + 1];
            assert!(!append(&mut mesh, &grid, "MnDuluth", landing, site, &mut paint, snow));
            assert_eq!(mesh.rigid_buildings.len(), 1);
        }
    }
}

#[test]
fn weather_study_snow_leaves_the_bearing_free() {
    let site = Facade { style: Style::Harbor, width: 12, height: 12, door: 4, ..LOT };
    let porch = super::canal_fronts::select("MnDuluth", [100, 9], site)
        .expect("the weather study is at the uphill end of the pier");
    let mut snow = crate::mesh::SurfaceMeshData::default();
    let parts = porch.front.parts().expect("weather study is an authored lot");
    super::housewares::place(
        &mut snow, &parts["StreetSnow"], Vec3::ZERO, Vec3::ONE, super::Quat::IDENTITY, false,
    );
    let mut ring = 0;
    for [x, y, z] in snow.positions {
        let radius = (x - 57.819).hypot(z + 43.124);
        if radius < 10. && y >= 58.9 {
            assert!(radius > 7.1 && y < 59.74, "snow interferes with the telescope");
            ring += 1;
        }
    }
    assert!(ring >= 64);
}
