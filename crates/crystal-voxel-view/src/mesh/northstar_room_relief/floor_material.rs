//! High-resolution analytic room floor finishes. Source glyph footprints
//! and exact live source signatures remain authoritative. No gameplay or
//! footing changes: a sub-pixel surface replaces only the raster appearance.
use super::*;
use std::collections::BTreeMap;

type FloorMap = BTreeMap<String, Vec<String>>;
fn floors() -> &'static FloorMap {
    static DATA: OnceLock<FloorMap> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("floor_material_plans.json"))
            .expect("reviewed original Northstar floor material plan")
    })
}
const UV_START: f32 = 84050.;
const UV_Y: f32 = 10000.;
const UV_STRIDE: f32 = 1024.;

fn material(name: &str, x: usize, z: usize) -> Option<u8> {
    let c = *floors().get(name)?.get(z)?.as_bytes().get(x)?;
    (b'a'..=b'o').contains(&c).then(|| c - b'a')
}
fn uv(kind: u8, x: f32, z: f32) -> [f32; 2] {
    [UV_START + x, UV_Y + UV_STRIDE * f32::from(kind) + z]
}
pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    let Some(p) = plans().iter().find(|p| p.map == frame.map_id.as_ref()) else {
        return;
    };
    if !floors().contains_key(&p.map)
        || !frame
            .source_map_size_core_tiles
            .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
    {
        return;
    }
    for tile in frame.tiles.iter() {
        let (col, row) = (tile.column as usize, tile.row as usize);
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
        let (x, z) = (sx as usize / 2, sz as usize / 2);
        let Some(kind) = material(&p.map, x, z) else {
            continue;
        };
        let Some((expected, b'.')) = p.cell(x, z) else {
            continue;
        };
        let source = &tile.source;
        if source.tileset_id.as_ref() != p.bank
            || source.metatile_id != expected
            || source.subtile_column as usize != sx as usize % 4
            || source.subtile_row as usize != sz as usize % 4
            || frame
                .boundary_warps
                .iter()
                .any(|w| w.x == x as i32 && w.y == z as i32)
        {
            continue;
        }
        let i = row * g.width + col;
        // A model's actual raised platform, threshold, chair and other
        // collision/footing envelope is not a floor finish. Existing flat
        // ceramic/timber/inlay surface claims are safe to resurface.
        if !matches!(
            mesh.authored_cells.get(i).copied().flatten(),
            None | Some(
                "special-room:surface-ceramic"
                    | "special-room:surface-timber"
                    | "special-room:surface-stone"
                    | "special-room:surface-live-inlay"
            )
        ) || mesh
            .footing_heights
            .get(i)
            .is_some_and(|h| h.abs() > 0.05 * g.tile_height)
        {
            continue;
        }
        let (w, e, n, s) = g.bounds(col, row);
        let y = 0.12 * g.tile_height / 8.;
        let u = sx as f32 * 8.;
        let v = sz as f32 * 8.;
        append_quad(
            &mut mesh.solid,
            [[w, y, n], [w, y, s], [e, y, s], [e, y, n]],
            [0., 1., 0.],
            [
                uv(kind, u, v),
                uv(kind, u, v + 8.),
                uv(kind, u + 8., v + 8.),
                uv(kind, u + 8., v),
            ],
            [1.; 4],
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_floor_materials_match_exact_native_unclaimed_plans() {
        let mut cells = 0;
        for (name, rows) in floors() {
            let p = plans().iter().find(|p| p.map == *name).unwrap();
            assert_eq!(rows.len(), p.height);
            for (z, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), p.width);
                for x in 0..p.width {
                    if let Some(k) = material(name, x, z) {
                        assert!(k <= 14 && p.role(x, z) == b'.');
                        cells += 1;
                    }
                }
            }
        }
        assert!(cells > 1000);
        assert_eq!(material("Pokecenter2F", 13, 11), Some(9));
        assert_eq!(material("MnDuluthManorHall", 11, 6), Some(3));
        assert_eq!(material("MnDuluthManorHall", 20, 2), None);
    }
}
