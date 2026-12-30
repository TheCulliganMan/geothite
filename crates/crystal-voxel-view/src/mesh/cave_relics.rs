//! Low relief on inspection squares and the matching unmarked stones.

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::cave_formations::{Kit, Mount};
use super::{GridGeometry, TerrainMeshData};

#[path = "spring_ledge.rs"]
mod spring_ledge;
pub(super) use spring_ledge::fit as fit_springs;

/// Match a complete blocked inspection square without claiming its adjacent
/// walking surface. Shared between the river traces and the basin controls.
pub(super) fn drawing(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    [x, z]: [i32; 2],
    block: u16,
    glyphs: [u16; 4],
) -> Option<Vec3> {
    let col = usize::try_from((x * 2).checked_sub(frame.grid_origin.x)?).ok()?;
    let row = usize::try_from((z * 2).checked_sub(frame.grid_origin.y)?).ok()?;
    if col + 2 > g.width || row + 2 > g.height {
        return None;
    }
    for (i, glyph) in glyphs.into_iter().enumerate() {
        let s = &cells.get((row + i / 2) * g.width + col + i % 2)?.source;
        if s.tileset_id.as_ref() != "cave"
            || s.metatile_id != block
            || s.tile_index != glyph
            || s.subtile_column != (x % 2) as u8 * 2 + (i % 2) as u8
            || s.subtile_row != (z % 2) as u8 * 2 + (i / 2) as u8
        {
            return None;
        }
    }
    let (west, _, north, _) = g.bounds(col, row);
    Some(Vec3::new(west + g.tile_width, 0., north + g.tile_height))
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let sites: &[(i32, i32, u16, [u16; 4])] = match frame.map_id.as_ref() {
        "MnDriftlessLampGallery" => &[(14, 8, 0x4b, [0x4c, 0x4d, 0x4e, 0x4f])],
        "MnR03Cave1F" => &[
            // The waterline event is on the upper shelf. Its engraved
            // lower face occupies the next square south.
            (10, 18, 0x4d, [1, 5, 5, 0x15]),
            (26, 6, 0x4e, [0x54, 0x55, 0x56, 0x57]),
            (33, 25, 0x4f, [0x58, 0x59, 0x5a, 0x5b]),
        ],
        "MnR10Cave1F" => &[(17, 13, 0x4f, [0x58, 0x59, 0x5a, 0x5b])],
        "MnR12Cave1F" => &[(20, 12, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        // The cache is on the neighbouring rock. Only lift the branch
        // drawing beside it, preserving the unmarked inspection square.
        "MnR13Cave1F" => &[(15, 7, 0x4f, [0x58, 0x59, 0x5a, 0x5b])],
        "MnR17Cave1F" => &[(18, 6, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        "MnR20Cave1F" => &[(24, 10, 0x4e, [0x54, 0x55, 0x56, 0x57])],
        _ => return,
    };
    let river = frame.map_id.as_ref() == "MnR03Cave1F";
    for &(x, z, id, art) in sites {
        let Some(root) = drawing(frame, cells, g, [x, z], id, art) else { continue };
        if id == 0x4d
            && let Some(foot) = drawing(frame, cells, g, [x, z + 1], id, [0x50, 0x51, 0x52, 0x53])
            && let Some(trace) = super::modeled_dungeons::cave_hatch::stonework("FloodTrace")
        {
            let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) / 8.;
            trace.append_finished(
                &mut mesh.solid,
                foot,
                scale,
                Quat::IDENTITY,
                |_, normal, paint, _, finish| (paint * (0.75 + 0.31 * normal.y), finish),
            );
        }
        let name = match (id, river) {
            (0x4b, _) => "ChamberCast",
            (0x4d, _) => "Waterline",
            (0x4e, true) => "Pillar",
            (0x4e, false) => "Ledge",
            (0x4f, true) => "Stripped",
            (0x4f, false) => "Driftwood",
            _ => continue,
        };
        Mount {
            root,
            scale: Vec3::new(g.tile_width, g.tile_height, g.tile_height),
            turn: Quat::IDENTITY,
            light: Vec3::new(0.94, 0.76, 0.53),
        }.place(&mut mesh.solid, Kit::Outcrop, name);
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::IVec2;
    use crystal_render_api::VisualTileSource;

    use super::*;
    use crate::mesh::tests as fixtures;

    #[test]
    fn shared_pillar_keeps_the_gunflint_cache_unmarked() {
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let draw = |map: &str, x, z, glyph: u16| {
            let mut frame = fixtures::frame(
                2,
                2,
                (0..4)
                    .map(|i| VisualTileSource {
                        tileset_id: "cave".into(),
                        metatile_id: 0x4e,
                        subtile_column: i % 2,
                        subtile_row: i / 2,
                        tile_index: glyph + u16::from(i),
                    })
                    .collect(),
            );
            frame.map_id = map.into();
            frame.grid_origin = IVec2::new(x, z) * 2;
            let mut mesh = TerrainMeshData::default();
            append(
                &mut mesh,
                &frame,
                &frame.tiles.iter().collect::<Vec<_>>(),
                &g,
            );
            mesh.solid
        };
        let cache = draw("MnR12Cave1F", 20, 12, 0x54);
        let seep = draw("MnR20Cave1F", 24, 10, 0x54);
        let crown = draw("MnR17Cave1F", 18, 6, 0x54);
        assert_eq!(cache.positions, seep.positions);
        assert_eq!(cache.positions, crown.positions);
        let pillar = draw("MnR03Cave1F", 26, 6, 0x54);
        assert!(!cache.indices.is_empty() && cache.indices.len() < pillar.indices.len());
        assert!(draw("MnR03Cave1F", 20, 12, 0x54).positions.is_empty());
        assert!(draw("MnR03Cave1F", 26, 6, 0x55).positions.is_empty());
    }
}
