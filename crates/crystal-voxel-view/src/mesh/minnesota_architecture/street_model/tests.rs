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
