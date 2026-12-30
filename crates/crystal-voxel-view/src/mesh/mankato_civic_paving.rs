//! The upper limestone and brick shopping streets in the original Mankato
//! LCD painter have physical material in the dimensional view as well.
use super::*;
use crystal_render_api::mankato::campus_block;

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
    if let Some(block) = campus_block(p[0].div_euclid(2), p[1].div_euclid(2)) {
        let glyph = if block == 1 { 6 } else { 5 };
        if s.metatile_id != block || s.tile_index != glyph
            || [s.subtile_column, s.subtile_row] != p.map(|c| c.rem_euclid(4) as u8)
        {
            return false;
        }
        let snow = crate::minnesota::frame_snow_cover(frame, "MnMankato", p.map(|c| c as f32 + 0.5));
        let bounds = g.bounds(index % g.width, index / g.width);
        new_bark::minnesota_mosaic::campus::append(&mut mesh.solid, bounds.into(), p, snow);
        mesh.authored_cells[index] = Some("northstar/mankato-campus-court");
        return true;
    }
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
    if mat == material::Material::Gravel && (16..48).contains(&p[0]) && (56..60).contains(&p[1]) {
        workshop_grit(&mut mesh.solid, p, [w, e, n, d], snow);
    }
    mesh.authored_cells[index] = Some("northstar/mankato-civic-courses");
    true
}

// Embed small limestone chips at the edge of the workshop lane.
// Neither the walking height nor the sign in the next block moves.
fn workshop_grit(
    surface: &mut SurfaceMeshData,
    [x, z]: [i32; 2],
    [w, e, n, s]: [f32; 4],
    snow: f32,
) {
    use bevy::math::Vec3;

    let shoulder = z == 56 || z == 59;
    let samples = if shoulder { 6 } else { 2 };
    for i in 0..samples {
        let seed = (x * 71 + z * 157 + x * z * 43 + i * 107) as f32;
        let u = 0.5 + 0.369 * (seed * 1.13).cos();
        let mut v = 0.5 + 0.366 * (seed * 0.97).sin();
        if shoulder {
            v = 0.067 + 0.48 * v;
            if z == 59 {
                v = 1. - v;
            }
        }
        let p = Vec3::new(w + (e - w) * u, 0., n + (s - n) * v);
        let light = 0.55 + 0.29 * (seed * 3.43).sin();
        let chip = Vec3::new(0.88, 0.765, 0.618) * light;
        let tint = chip.lerp(Vec3::new(0.64, 0.76, 0.85), snow);
        let radius = (e - w) * (0.069 + 0.031 * seed.cos());
        new_bark::pebble(surface, p, radius, seed.sin() * 3., tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};

    #[test]
    fn campus_hall_mosaic_covers_every_source_cell_without_raising_the_walk() {
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for z in 24..32 {
            for x in 60..72 {
                let block = campus_block(x / 2, z / 2).expect("installed Campus Hall paving");
                let glyph = if block == 1 { 6 } else { 5 };
                let t = source_with_tile(block, (x % 4) as u8, (z % 4) as u8, glyph);
                let mut view = frame(1, 1, vec![t]);
                view.map_id = "MnMankato".into();
                view.grid_origin = bevy::math::IVec2::new(x, z);
                view.source_map_size_core_tiles = Some(bevy::math::UVec2::new(48, 36));
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None],
                    footing_heights: vec![0.],
                    ..Default::default()
                };
                assert!(append(&mut mesh, &view, &view.tiles[0], &g, 0, CellShape::Flat));
                assert_eq!(mesh.footing_heights, [0.]);
                let art = &mesh.solid;
                assert!(art.positions.iter().all(|v| v[1] == 0.));
                let area: f32 = art.indices.chunks_exact(3).map(|indices| {
                    let [a, b, c] = [indices[0], indices[1], indices[2]]
                        .map(|i| bevy::math::Vec3::from_array(art.positions[i as usize]));
                    (b - a).cross(c - a).y * 0.5
                }).sum();
                assert!((area - 64.).abs() < 0.001, "court cell ({x}, {z}) covers {area}");
            }
        }
    }

    #[test]
    fn actual_mankato_gravel_owners_keep_floor_and_existing_flower_cutout() {
        for (p, block, glyph) in [([24, 44], 1, 6), ([28, 44], 2, 5), ([25, 53], 4, 3), ([53, 53], 1, 6)] {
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
