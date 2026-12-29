//! The upper limestone and brick shopping streets in the original Mankato
//! LCD painter have physical material in the dimensional view as well.
use super::*;
#[path = "mankato_civic_material.rs"]
mod material;
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || t.priority
        || t.source.tileset_id.as_ref() != "johto"
        || frame.source_map_at(t.column, t.row) != "MnMankato"
        || !matches!(
            shape,
            CellShape::Flat
                | CellShape::PlaneAt { height: 0. }
                | CellShape::Cutout {
                    solid: SolidKind::Flower,
                    ..
                }
        )
    {
        return false;
    }
    let size = frame.source_region_at(t.column, t.row).map_or_else(
        || frame.source_map_size_core_tiles.map(|v| v * 2),
        |r| Some(r.size),
    );
    if size != Some(bevy::prelude::UVec2::new(96, 72)) {
        return false;
    }
    let p = (frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32))
    .to_array();
    let s = &t.source;
    let Some(mat) = material::receipt(
        p,
        s.metatile_id,
        s.tile_index,
        [s.subtile_column, s.subtile_row],
    ) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(
        frame,
        "MnMankato",
        [p[0] as f32 + 0.5, p[1] as f32 + 0.5],
    );
    let (w, e, n, d) = g.bounds(index % g.width, index / g.width);
    material::patches(p, mat, snow, |[a, b, c, f], color| {
        let [a, b, c, f] = [
            w + (e - w) * a,
            w + (e - w) * b,
            n + (d - n) * c,
            n + (d - n) * f,
        ];
        append_quad_colors(
            &mut mesh.solid,
            [[a, 0., c], [a, 0., f], [b, 0., f], [b, 0., c]],
            [0., 1., 0.],
            [[0.; 2]; 4],
            color,
        );
    });
    mesh.authored_cells[index] = Some("northstar/mankato-civic-courses");
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};

    #[test]
    fn actual_mankato_gravel_owners_keep_floor_and_existing_flower_cutout() {
        for (p, block, glyph) in [([24, 44], 1, 6), ([28, 44], 2, 5), ([53, 53], 4, 3)] {
            let mut f = frame(
                1,
                1,
                vec![source_with_tile(
                    block,
                    (p[0] % 4) as u8,
                    (p[1] % 4) as u8,
                    glyph,
                )],
            );
            f.map_id = "MnMankato".into();
            f.grid_origin = bevy::prelude::IVec2::from_array(p);
            f.source_map_size_core_tiles = Some(bevy::prelude::UVec2::new(48, 36));
            let g = GridGeometry {
                width: 1,
                height: 1,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let shape = if glyph == 3 {
                CellShape::Cutout {
                    solid: SolidKind::Flower,
                    ground_tile_index: 5,
                }
            } else {
                CellShape::Flat
            };
            let render = |f: &VisualWorldFrame| {
                let mut m = TerrainMeshData {
                    authored_cells: vec![None],
                    footing_heights: vec![0.],
                    ..Default::default()
                };
                let ok = append(&mut m, f, &f.tiles[0], &g, 0, shape);
                (ok, m)
            };
            f.snow_ground = Some(false);
            let (ok, clear) = render(&f);
            assert!(ok);
            assert_eq!(
                clear.authored_cells,
                vec![Some("northstar/mankato-civic-courses")]
            );
            assert_eq!(clear.footing_heights, vec![0.]);
            assert_eq!(clear.solid.positions.len(), 64);
            assert!(clear.solid.positions.iter().all(|p| p[1] == 0.));
            f.snow_ground = Some(true);
            let (ok, winter) = render(&f);
            assert!(ok);
            assert_eq!(clear.solid.positions, winter.solid.positions);
            assert_ne!(clear.solid.colors, winter.solid.colors);
            f.tiles[0].source.tile_index ^= 1;
            assert!(!render(&f).0);
        }
    }
}
