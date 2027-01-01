use bevy::prelude::{IVec2, UVec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame, timber};

use super::{Room, bake};
use crate::mesh::modeled_interiors::{append_room_perimeter, architecture_box};
use crate::mesh::{GridGeometry, TerrainMeshData, append_solid_quad, mothlight};

fn kitchen() -> (VisualWorldFrame, GridGeometry) {
    let grid = GridGeometry {
        width: 28,
        height: 24,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: -32.,
        origin_z: -32.,
    };
    let tiles = (0..grid.width * grid.height)
        .map(|i| {
            let (x, z) = (i % grid.width, i / grid.width);
            VisualTile {
                column: x as u32,
                row: z as u32,
                texture: Default::default(),
                priority: false,
                animation_frames: None,
                source: VisualTileSource {
                    tileset_id: "mn_echo_kitchen".into(),
                    metatile_id: match (x / 4, z / 4) {
                        (3, 1) => 0x11,
                        (4, 1) => 0x40,
                        (5, 1) => 0x41,
                        _ => 0x42,
                    },
                    subtile_column: (x % 4) as u8,
                    subtile_row: (z % 4) as u8,
                    tile_index: 0,
                },
            }
        })
        .collect();
    let frame = VisualWorldFrame {
        map_id: "MnWinonaHome1F".into(),
        source_map_size_core_tiles: Some(UVec2::new(10, 8)),
        grid_origin: IVec2::splat(-4),
        grid_size: UVec2::new(grid.width as u32, grid.height as u32),
        tiles,
        ..Default::default()
    };
    (frame, grid)
}

#[test]
fn mounted_lake_window_projects_onto_the_counter_before_the_floor() {
    let (frame, grid) = kitchen();
    let cells: Vec<_> = frame.tiles.iter().collect();
    let mut mesh = TerrainMeshData::default();
    append_room_perimeter(&mut mesh, &frame, &cells, &grid, &[], &[], None, None);
    let mut room = Room::new(&frame, &grid).expect("complete padded room");
    room.contact(&mesh);
    super::sources::add(&mut room, &mesh, &frame, &cells, &grid, &[]);
    room.finish();
    let floor = room.sample(Vec3::new(16., 0., 5.));
    let counter = room.sample(Vec3::new(16., 1.25, 5.));
    let sun = room.sample(Vec3::new(18., 0., 8.));
    let shade = room.sample(Vec3::new(4., 0., 8.));
    let lamp = room.sample(Vec3::new(11., 1.25, 4.));
    assert!(counter.x > floor.x + 0.4);
    assert!(sun.x > shade.x + 0.6 && sun.x > sun.z);
    assert!(shade.x < shade.z);
    assert!(lamp.x > lamp.z + 0.45);

    // The painted tile alone is insufficient on an older, unmounted sheet.
    mesh.camera_wall_textured_ranges.clear();
    let mut unmounted = Room::new(&frame, &grid).expect("unchanged room");
    super::sources::add(&mut unmounted, &mesh, &frame, &cells, &grid, &[]);
    assert!(!unmounted.windows);
}

#[test]
fn winona_trim_belongs_to_the_cutaway_and_respects_the_exit_and_stairwell() {
    let (mut frame, grid) = kitchen();
    frame.boundary_warps = vec![IVec2::new(4, 7)].into();
    let cells: Vec<_> = frame.tiles.iter().collect();
    let mut mesh = TerrainMeshData {
        footing_heights: vec![0.; cells.len()],
        ..Default::default()
    };
    append_room_perimeter(&mut mesh, &frame, &cells, &grid, &[], &[], None, None);
    let before = mesh.clone();
    bake(&mut mesh, &frame, &cells, &grid, &[]);
    let old = before.camera_wall_solid_ranges.len();
    let trim = &mesh.camera_wall_solid_ranges[old..];
    assert!(!trim.is_empty());
    assert_eq!(mesh.textured.positions, before.textured.positions);
    assert_eq!(mesh.textured.uvs, before.textured.uvs);
    assert_eq!(mesh.footing_heights, before.footing_heights);
    assert_eq!(mesh.authored_cells, before.authored_cells);
    let mut first = before.solid.positions.len();
    for (range, plane) in trim {
        assert_eq!(range.start, first);
        assert!(mesh.solid.cutaway_ranges.contains(range));
        assert!(
            before
                .camera_wall_solid_ranges
                .iter()
                .any(|(_, face)| face == plane)
        );
        let points = &mesh.solid.positions[range.clone()];
        assert!(
            points.len() <= 24 * (4 + 2 * 12),
            "bounded joinery per wall"
        );
        for &[x, y, z] in points {
            assert!(y > 0. && y < 33.);
            assert!(!(z > 126. && x > 64. && x < 80.), "exit blocked at {x},{z}");
            assert!(
                !(x > 144. && x < 158. && z > 2. && z < 16.),
                "landing blocked at {x},{z}"
            );
        }
        first = range.end;
    }
    assert_eq!(first, mesh.solid.positions.len());
}

#[test]
fn daylight_comes_only_from_boundary_exits_and_room_finishes_have_distinct_tones() {
    let (mut frame, grid) = kitchen();
    let draw = |frame: &VisualWorldFrame, sheet: &str| {
        let mut room = Room::new(frame, &grid).expect("whole indoor map");
        let mut mesh = TerrainMeshData::default();
        architecture_box(&mut mesh.solid, [0., 160., 0., 32., -3., 0.], [1.; 3]);
        mesh.camera_wall_solid_ranges
            .push((0..mesh.solid.positions.len(), [0., 1., 0.]));
        super::minnesota_interiors::finish(&mut room, &mut mesh, frame, sheet);
        room.finish();
        room.sample(Vec3::new(9., 0., 15.))
    };
    let wood = draw(&frame, "house");
    let clinic = draw(&frame, "pokecenter");
    assert!(wood.x > clinic.x && wood.z < clinic.z);
    frame.boundary_warps = vec![IVec2::new(4, 5)].into();
    assert_eq!(
        wood,
        draw(&frame, "house"),
        "internal stairs cast no entrance light"
    );
    frame.boundary_warps = vec![IVec2::new(4, 7)].into();
    let spill = draw(&frame, "house") - wood;
    assert!(spill.x > 0.1 && spill.z > spill.x);
}

#[test]
fn furniture_contacts_are_soft_and_only_change_static_rgb() {
    let (frame, grid) = kitchen();
    let cells: Vec<_> = frame.tiles.iter().collect();
    let mut mesh = TerrainMeshData {
        footing_heights: vec![0.; cells.len()],
        ..Default::default()
    };
    architecture_box(&mut mesh.solid, [48., 80., 0., 10., 40., 64.], [1.; 3]);
    for x in [80., 88., 96.] {
        append_solid_quad(
            &mut mesh.textured,
            [
                [x, 0., 56.],
                [x, 0., 64.],
                [x + 8., 0., 64.],
                [x + 8., 0., 56.],
            ],
            [0., 1., 0.],
            [1., 1., 1., 0.65],
        );
    }
    mesh.solid
        .cutaway_ranges
        .push(0..mesh.solid.positions.len());
    mesh.animated_solid = mesh.solid.clone();
    let before = mesh.clone();
    bake(&mut mesh, &frame, &cells, &grid, &[]);
    let color = &mesh.textured.colors;
    assert!(color[0][0] < color[3][0] && color[3][0] < color[11][0]);
    assert!(color[0][0] > 0.38 && color[0][0] + 0.2 < mesh.solid.colors[2][0]);
    assert!(color.iter().all(|c| c[3] == 0.65));
    assert_eq!(color[3], color[4], "shared floor edge");
    assert_eq!(color[11], [1., 1., 1., 0.65]);
    mesh.textured.colors.clone_from(&before.textured.colors);
    mesh.solid.colors.clone_from(&before.solid.colors);
    assert_eq!(mesh, before);
}

#[test]
fn hearth_lights_only_a_complete_claimed_fixture() {
    let (mut frame, grid) = kitchen();
    frame.map_id = "MnRyansHouse".into();
    let count = frame.tiles.len();
    // The rear hearth spans the top half of the second 0x08 block.
    for z in 4..6 {
        for x in 16..20 {
            let s = &mut frame.tiles[z * grid.width + x].source;
            s.tileset_id = "mn_home_traditional_house_ryanshouse_timber".into();
            s.metatile_id = 0x08;
            s.tile_index = timber::furniture(if x < 18 { "hearthNW" } else { "hearthNE" })
                .expect("timber hearth drawing");
        }
    }
    let cells: Vec<_> = frame.tiles.iter().collect();
    let mut mesh = TerrainMeshData {
        authored_cells: vec![None; count],
        ..Default::default()
    };
    let mut room = Room::new(&frame, &grid).expect("complete room");
    let near = Vec3::new(14., 0., 3.);
    super::sources::add(&mut room, &mesh, &frame, &cells, &grid, &[]);
    assert_eq!(room.sample(near), Vec3::ZERO);
    mothlight::append(
        &mut mesh,
        &frame.map_id,
        frame.grid_origin.to_array(),
        frame.source_map_size_core_tiles,
        &cells,
        &grid,
        &mut vec![false; count],
        &vec![false; count],
    );
    super::sources::add(&mut room, &mesh, &frame, &cells, &grid, &[]);
    let glow = room.sample(near);
    assert!(glow.x > 0.7 && glow.x > glow.y && glow.y > glow.z);
    assert_eq!(room.sample(Vec3::new(8., 0., 3.)), Vec3::ZERO);
}

#[test]
fn crops_outdoors_caves_and_other_regions_are_unchanged() {
    let (mut frame, grid) = kitchen();
    let mut mesh = TerrainMeshData::default();
    architecture_box(&mut mesh.solid, [48., 80., 0., 10., 40., 64.], [1.; 3]);
    let before = mesh.clone();
    let cells: Vec<_> = frame.tiles.iter().collect();
    for id in [
        "MnWinona",
        "MnR14C00R01",
        "MnVoyageursIce1F",
        "PlayersHouse1F",
    ] {
        frame.map_id = id.into();
        bake(&mut mesh, &frame, &cells, &grid, &[]);
        assert_eq!(mesh, before);
    }
    frame.map_id = "MnWinonaHome1F".into();
    frame.grid_origin.x = 1;
    bake(&mut mesh, &frame, &cells, &grid, &[]);
    assert_eq!(mesh, before);
}
