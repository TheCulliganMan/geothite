use std::sync::Arc;

use crystal_render_api::{VisualTile, VisualTileSource};

use super::{GridGeometry, TerrainMeshData, append};
use crate::scenery_finish::{ATLAS_LIGHT_UV, ATLAS_PAINT_UV, ATLAS_VIEW_UV};

pub(super) fn assert_surfaces(mesh: &TerrainMeshData) {
    for surface in [&mesh.solid, &mesh.textured] {
        assert!(surface.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(surface.normals.iter().flatten().all(|v| v.is_finite()));
        assert!(surface.uvs.iter().flatten().all(|v| v.is_finite()));
    }
    assert!(mesh.textured.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
    assert!(mesh.solid.uvs.iter().all(|&[u, v]| {
        [u, v] == ATLAS_PAINT_UV
            || (u == ATLAS_LIGHT_UV[0] && v.abs() <= 1.24)
            || (u == ATLAS_VIEW_UV[0] && (0.0..=1.0).contains(&v))
            || ((84_050.0..85_074.0).contains(&u) && (37_648.0..40_720.0).contains(&v))
            || ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v))
    }));
}

fn build(
    map: &str,
    sheet: &str,
    width: usize,
    blocks: &[u16],
    reserved: Option<usize>,
) -> TerrainMeshData {
    let grid = GridGeometry {
        width: 4 * width,
        height: 4 * blocks.len() / width,
        tile_width: 1.,
        tile_height: 1.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let size = grid.width * grid.height;
    let tiles: Vec<_> = (0..size)
        .map(|i| {
            let (x, z) = (i % grid.width, i / grid.width);
            VisualTile {
                column: x as u32,
                row: z as u32,
                source: VisualTileSource {
                    tileset_id: Arc::from(sheet),
                    metatile_id: blocks[z / 4 * width + x / 4],
                    subtile_column: (x % 4) as u8,
                    subtile_row: (z % 4) as u8,
                    tile_index: 0,
                },
                texture: Default::default(),
                animation_frames: None,
                priority: false,
            }
        })
        .collect();
    let mut mesh = TerrainMeshData {
        authored_cells: vec![None; size],
        ..Default::default()
    };
    let mut protected = vec![false; size];
    if let Some(i) = reserved {
        protected[i] = true;
    }
    let mut claimed = vec![false; size];
    append(
        &mut mesh,
        map,
        [0, 0],
        None,
        &tiles.iter().collect::<Vec<_>>(),
        &grid,
        &mut claimed,
        &protected,
    );
    for (cell, claimed) in mesh.authored_cells.iter().zip(claimed) {
        assert_eq!(cell.is_some(), claimed);
    }
    assert_surfaces(&mesh);
    mesh
}

#[test]
fn cookbook_shelves_leave_the_northern_aisle_clear() {
    let mesh = build("MnMothlightLodge", "mn_mothlight", 2, &[0x51, 0x43], None);
    assert!(mesh.authored_cells[..16].iter().all(Option::is_none));
    assert!(mesh.authored_cells[16..].iter().all(Option::is_some));
    assert!(mesh.solid.positions.iter().all(|p| p[2] >= 2.0));
}

#[test]
fn dining_groups_require_all_four_quarters_and_free_seats() {
    let hall =
        |blocks: &[u16], reserved| build("MnMothlightLodge", "mn_mothlight", 2, blocks, reserved);
    let table = [0x42, 0x6a, 0x65, 0x66];
    let complete = hall(&table, None);
    assert!(complete.authored_cells.iter().all(Option::is_some));
    assert!(!complete.solid.positions.is_empty());
    assert!(hall(&table[..2], None).solid.positions.is_empty());
    assert!(hall(&table, Some(63)).solid.positions.is_empty());
    assert!(
        hall(&[0x42, 0x6a, 0x65, 0], None)
            .solid
            .positions
            .is_empty()
    );
}

#[test]
fn quilts_use_the_paired_bed_only_in_the_loft() {
    let loft = |map, blocks: &[u16]| build(map, "mn_mothlight_loft", 1, blocks, None);
    for head in [0x43, 0x46, 0x48] {
        let bed = [head, head + 1];
        let mesh = loft("MnMothlightLoft", &bed);
        assert!(mesh.authored_cells.iter().all(Option::is_some));
        assert!(!mesh.textured.positions.is_empty());
        assert!(loft("MnMothlightLodge", &bed).solid.positions.is_empty());
        assert!(
            loft("MnMothlightLoft", &[head, 0])
                .solid
                .positions
                .is_empty()
        );
    }
}

#[test]
fn private_tables_do_not_extend_onto_floor_or_shared_house_sheets() {
    let home = |name| build("MnMinneapolisAnglerHome", name, 1, &[1], None);
    let private = home("mn_home_house_angler");
    for (i, cell) in private.authored_cells.iter().enumerate() {
        assert_eq!(cell.is_some(), i % 4 >= 2 && i / 4 >= 2);
    }
    assert!(!private.textured.positions.is_empty());
    assert!(home("house").solid.positions.is_empty());
}
