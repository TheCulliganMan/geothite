//! Flush source-authenticated cargo deck seams and Detroit rescue crosses.
//! Explicit vertex-color geometry, retained in both overworld and witnessed
//! battle terrain; does not depend on a camera-specific pixel overlay.
use super::*;
const DETROIT: &str = "MnWcnDetroitShorecraftExchange";
const CROSS: [(usize, usize); 4] = [(6, 8), (6, 6), (9, 6), (9, 8)];
const PAINT_UV: [[f32; 2]; 4] = [crate::scenery_finish::ATLAS_PAINT_UV; 4];
/// A rectangle in actual map pixels, clipped to the admitted native 8px
/// source tile. No generated line can bleed onto a crate, grille or warp.
pub(super) fn rect(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    col: usize,
    row: usize,
    sx: usize,
    sz: usize,
    mark: [f32; 4],
    y: f32,
    paint: Paint,
) {
    let u = sx as f32 * 8.;
    let v = sz as f32 * 8.;
    let [x0, x1, z0, z1] = mark;
    let a = (x0 - u).clamp(0., 8.);
    let b = (x1 - u).clamp(0., 8.);
    let c = (z0 - v).clamp(0., 8.);
    let d = (z1 - v).clamp(0., 8.);
    if b <= a || d <= c {
        return;
    }
    let (w, e, n, s) = g.bounds(col, row);
    let dx = (e - w) / 8.;
    let dz = (s - n) / 8.;
    append_quad(
        &mut mesh.solid,
        [
            [w + a * dx, y, n + c * dz],
            [w + a * dx, y, n + d * dz],
            [w + b * dx, y, n + d * dz],
            [w + b * dx, y, n + c * dz],
        ],
        [0., 1., 0.],
        PAINT_UV,
        [paint[0], paint[1], paint[2], 1.],
    );
}
/// Only called after the existing $48 full glyph/bank/phase and support
/// proof succeeds. Distinct welded panel courses, two painted handling
/// corridors and actual room service lanes. No hazard is newly walk-blocked.
pub(super) fn cargo(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    col: usize,
    row: usize,
    sx: usize,
    sz: usize,
) {
    let y = 0.138 * g.tile_height / 8.;
    let u = sx as f32 * 8.;
    let v = sz as f32 * 8.;
    let px = (u / 32.).floor() * 32.;
    let pz = (v / 32.).floor() * 32.;
    let seam = [0.11, 0.17, 0.21];
    let weld = [0.48, 0.61, 0.65];
    let bolt = [0.17, 0.24, 0.29];
    // A recessed joint at each real core metatile edge, not repeated
    // poster/decals. Its companion seam catches directional light.
    for x in [px, px + 32.] {
        rect(
            mesh,
            g,
            col,
            row,
            sx,
            sz,
            [x - 0.76, x + 0.76, v, v + 8.],
            y,
            seam,
        );
        rect(
            mesh,
            g,
            col,
            row,
            sx,
            sz,
            [x + 0.90, x + 1.62, v, v + 8.],
            y,
            weld,
        );
    }
    for z in [pz, pz + 32.] {
        rect(
            mesh,
            g,
            col,
            row,
            sx,
            sz,
            [u, u + 8., z - 0.76, z + 0.76],
            y,
            seam,
        );
        rect(
            mesh,
            g,
            col,
            row,
            sx,
            sz,
            [u, u + 8., z + 0.90, z + 1.62],
            y,
            weld,
        );
    }
    for x in [px + 3., px + 29.] {
        for z in [pz + 3., pz + 29.] {
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                [x - 1.0, x + 1.0, z - 1.0, z + 1.0],
                y + 0.002 * g.tile_height / 8.,
                bolt,
            );
        }
    }
    // Durable muted safety-yellow dashed travel lanes are grounded in the
    // native open rows/columns. Crossing fragments stop at the exact source
    // furniture/rail boundary because rect never admits other metatiles.
    let amber = [0.80, 0.57, 0.21];
    let faded = [0.36, 0.28, 0.16];
    for z in [12usize * 16 + 3, 14 * 16 - 4, 8 * 16 + 3, 10 * 16 - 4] {
        let z = z as f32;
        let x = (u / 16.).floor() * 16.;
        if x >= 6. * 16. && x < 16. * 16. {
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                [x + 2., x + 12., z, z + 2.60],
                y + 0.004 * g.tile_height / 8.,
                faded,
            );
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                [x + 2.7, x + 11.3, z + 0.38, z + 2.16],
                y + 0.006 * g.tile_height / 8.,
                amber,
            );
        }
    }
    for x in [4usize * 16 + 3, 6 * 16 - 4, 12 * 16 + 3, 14 * 16 - 4] {
        let x = x as f32;
        let z = (v / 16.).floor() * 16.;
        if z >= 4. * 16. && z < 16. * 16. {
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                [x, x + 2.60, z + 2., z + 12.],
                y + 0.004 * g.tile_height / 8.,
                faded,
            );
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                [x + 0.38, x + 2.16, z + 2.7, z + 11.3],
                y + 0.006 * g.tile_height / 8.,
                amber,
            );
        }
    }
}
fn source_cross(p: &Plan, x: usize, z: usize) -> bool {
    p.map == DETROIT && CROSS.contains(&(x, z)) && p.cell(x, z) == Some((0, b'.'))
}
pub(super) fn detroit(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    if frame.map_id.as_ref() != DETROIT {
        return;
    }
    let Some(p) = plans().iter().find(|p| p.map == DETROIT) else {
        return;
    };
    if !frame
        .source_map_size_core_tiles
        .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
    {
        return;
    }
    for tile in &frame.tiles {
        let col = tile.column as usize;
        let row = tile.row as usize;
        if col >= g.width || row >= g.height || tile.priority {
            continue;
        }
        let (sx, sz) = (
            frame.grid_origin.x + col as i32,
            frame.grid_origin.y + row as i32,
        );
        if sx < 0 || sz < 0 {
            continue;
        }
        let (sx, sz) = (sx as usize, sz as usize);
        let (x, z) = (sx / 2, sz / 2);
        if !source_cross(p, x, z) {
            continue;
        }
        let s = &tile.source;
        if s.tileset_id.as_ref() != p.bank
            || s.metatile_id != 0
            || s.tile_index != 16
            || usize::from(s.subtile_column) != sx % 4
            || usize::from(s.subtile_row) != sz % 4
            || frame
                .boundary_warps
                .iter()
                .any(|w| w.x == x as i32 && w.y == z as i32)
        {
            continue;
        }
        let idx = row * g.width + col;
        if !matches!(
            mesh.authored_cells.get(idx).copied().flatten(),
            None | Some("special-room:surface-timber" | "special-room:surface-live-inlay")
        ) || mesh
            .footing_heights
            .get(idx)
            .is_some_and(|h| h.abs() > 0.05 * g.tile_height)
        {
            continue;
        }
        let cx = x as f32 * 16. + 8.;
        let cz = z as f32 * 16. + 8.;
        let y = 0.16 * g.tile_height / 8.;
        // Same four dark joinery crosses the host refers to in actual 2D.
        // Broaden their small markings so they stay visible at the 3D angle.
        for mark in [
            [cx - 5.0, cx + 5.0, cz - 1.45, cz + 1.45],
            [cx - 1.45, cx + 1.45, cz - 5.0, cz + 5.0],
        ] {
            rect(mesh, g, col, row, sx, sz, mark, y, [0.16, 0.088, 0.054]);
        }
        for mark in [
            [cx - 4.7, cx + 4.7, cz - 0.45, cz + 0.45],
            [cx - 0.45, cx + 0.45, cz - 4.7, cz + 4.7],
        ] {
            rect(
                mesh,
                g,
                col,
                row,
                sx,
                sz,
                mark,
                y + 0.002 * g.tile_height / 8.,
                [0.46, 0.27, 0.13],
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_authored_rescue_locations_do_not_claim_a_fifth_cross() {
        let p = plans().iter().find(|p| p.map == DETROIT).unwrap();
        assert_eq!((p.width, p.height), (16, 12));
        let got: Vec<_> = (0..p.height)
            .flat_map(|z| (0..p.width).filter_map(move |x| source_cross(p, x, z).then_some((x, z))))
            .collect();
        assert_eq!(got, vec![(6, 6), (9, 6), (6, 8), (9, 8)]);
        assert!(!source_cross(p, 8, 11));
    }
    #[test]
    fn crosses_render_in_live_source_pixels_and_leave_footing_untouched() {
        use bevy::prelude::{IVec2, UVec2};
        use crystal_render_api::VisualTileSource;
        let p = plans().iter().find(|p| p.map == DETROIT).unwrap();
        for (x, z) in CROSS {
            let mut frame = VisualWorldFrame {
                map_id: DETROIT.into(),
                source_map_size_core_tiles: Some(UVec2::new(p.width as u32, p.height as u32)),
                grid_origin: IVec2::new((x * 2) as i32, (z * 2) as i32),
                grid_size: UVec2::splat(2),
                tiles: (0..4)
                    .map(|i| VisualTile {
                        column: (i % 2) as u32,
                        row: (i / 2) as u32,
                        source: VisualTileSource {
                            tileset_id: p.bank.as_str().into(),
                            metatile_id: 0,
                            subtile_column: (2 * (x % 2) + i % 2) as u8,
                            subtile_row: (2 * (z % 2) + i / 2) as u8,
                            tile_index: 16,
                        },
                        texture: Default::default(),
                        animation_frames: None,
                        priority: false,
                    })
                    .collect(),
                ..Default::default()
            };
            let grid = GridGeometry {
                width: 2,
                height: 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 4],
                authored_cells: vec![None; 4],
                ..Default::default()
            };
            detroit(&mut mesh, &frame, &grid);
            assert_eq!(mesh.solid.positions.len(), 64);
            assert_eq!(mesh.footing_heights, vec![0.; 4]);
            assert_eq!(mesh.authored_cells, vec![None; 4]);
            frame.tiles[0].source.tile_index = 17;
            let mut mesh = TerrainMeshData {
                footing_heights: vec![0.; 4],
                authored_cells: vec![None, None, None, Some("custom")],
                ..Default::default()
            };
            detroit(&mut mesh, &frame, &grid);
            assert_eq!(mesh.solid.positions.len(), 32);
            assert_eq!(mesh.authored_cells[3], Some("custom"));
        }
    }
    #[test]
    fn cargo_marks_are_clipped_to_admitted_tile_and_zero_footing() {
        let g = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut m = TerrainMeshData {
            footing_heights: vec![0.],
            authored_cells: vec![None],
            ..Default::default()
        };
        cargo(&mut m, &g, 0, 0, 12, 24);
        assert!(!m.solid.positions.is_empty());
        assert!(
            m.solid
                .positions
                .iter()
                .all(|v| (0.0..=8.).contains(&v[0]) && (0.0..=8.).contains(&v[2]) && v[1] < 0.16)
        );
        assert_eq!(m.footing_heights, vec![0.]);
        assert_eq!(m.authored_cells, vec![None]);
    }
}
