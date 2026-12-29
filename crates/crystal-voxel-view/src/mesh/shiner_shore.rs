//! Original Shiner lake land-facing stone lip. The runtime's generated
//! all-WATER bank blocks now keep exact source provenance instead of
//! painting unrecognized Kanto stone as flat foreign Johto atlas cards.
//! Convert only existing zero-datum caps and true adjacent-water faces.
use super::*;
use crystal_render_api::shiner_shore as source;
const MAP: &str = "MnR15C00R00";
const LABEL: &str = "northstar/shiner-native-shore";
fn owned(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    let s = &t.source;
    if t.priority
        || s.tileset_id.as_ref() != source::BANK
        || frame.source_map_at(t.column, t.row) != MAP
        || !source::bank_phase(s.metatile_id, s.subtile_column, s.subtile_row, s.tile_index)
    {
        return false;
    }
    let p = frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32);
    p.x.rem_euclid(4) == i32::from(s.subtile_column)
        && p.y.rem_euclid(4) == i32::from(s.subtile_row)
        && source::site(s.metatile_id, p.x, p.y)
}
// The remaining black/gold line is the dry WALL edge of a genuine ledge
// beside the already modeled water band. Preserve its original flat support.
fn dry_rim(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    let s = &t.source;
    if t.priority
        || s.tileset_id.as_ref() != source::DRY_RIM
        || frame.source_map_at(t.column, t.row) != MAP
        || !source::dry_rim_phase(s.metatile_id, s.subtile_column, s.subtile_row, s.tile_index)
    {
        return false;
    }
    let p = frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32);
    source::dry_rim_site(p.x, p.y)
        && p.x.rem_euclid(4) == i32::from(s.subtile_column)
        && p.y.rem_euclid(4) == i32::from(s.subtile_row)
}
fn stone(
    out: &mut SurfaceMeshData,
    p: [[f32; 3]; 4],
    n: [f32; 3],
    g: &GridGeometry,
    origin: [i32; 2],
    palette: [[f32; 3]; 2],
) {
    // Moderate the high LCD contrast without replacing the live source's
    // clock palette by a fixed golden-yellow or gray stone. The native
    // fractures retain the original level seams and submerged contact.
    let palette = palette.map(|c| {
        let lum = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
        std::array::from_fn(|i| (c[i] * 0.46 + lum * [1.11, 1.01, 0.86][i] * 0.54) * 0.82)
    });
    let first = out.positions.len();
    new_bark::ledge_finish::append_shore(out, p, n, g, origin, palette);
    let bottom = p.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min);
    let top = p.iter().map(|v| v[1]).fold(f32::NEG_INFINITY, f32::max);
    for ((point, ink), uv) in out.positions[first..]
        .iter()
        .zip(&mut out.colors[first..])
        .zip(&mut out.uvs[first..])
    {
        // Proven source paint (the same common bedrock grain as Kanto).
        // Wet vertical stone darkens toward the real water plane.
        *uv = [
            88000. + (point[0] - g.origin_x + origin[0] as f32 * g.tile_width) / 8.,
            -70000. - (point[2] - g.origin_z + origin[1] as f32 * g.tile_height) / 8.,
        ];
        if n[1].abs() < 0.001 {
            let wet = ((point[1] - bottom) / (top - bottom).max(0.001)).clamp(0., 1.);
            for v in &mut ink[..3] {
                *v *= 0.62 + 0.38 * wet;
            }
        }
    }
}
pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    images: &TerrainImageSamples,
) {
    if g.width == 0
        || cells.len() != g.width * g.height
        || shapes.len() != cells.len()
        || mesh.authored_cells.len() != cells.len()
    {
        return;
    }
    // No generated marker is emitted over frozen WATER or a fishing hole:
    // those retain the live ice projection. Reject every unrelated map.
    let accepted = (0..cells.len())
        .map(|i| {
            mesh.authored_cells[i].is_none()
                && ((shapes[i] == CellShape::ShoreBand && owned(frame, cells[i]))
                    || (shapes[i] == CellShape::Flat && dry_rim(frame, cells[i])))
        })
        .collect::<Vec<_>>();
    if !accepted.iter().any(|v| *v) {
        return;
    }
    let old = &mesh.textured;
    if old.positions.len() % 4 != 0
        || old.indices.len() != old.positions.len() / 4 * 6
        || old.indices.chunks_exact(6).enumerate().any(|(q, i)| {
            let b = (q * 4) as u32;
            i != [b, b + 1, b + 2, b, b + 2, b + 3]
        })
    {
        return;
    }
    let mut faces = vec![Vec::new(); cells.len()];
    for (q, uv) in old.uvs.chunks_exact(4).enumerate() {
        let Some(i) = new_bark::sampled_cell(uv, g) else {
            continue;
        };
        if !accepted[i] {
            continue;
        }
        let p = &old.positions[q * 4..q * 4 + 4];
        let n = old.normals[q * 4];
        if (!dry_rim(frame, cells[i]) || n == [0., 1., 0.])
            && kanto_shore::native_face(p, n, uv, i, shapes, g)
            && old.normals[q * 4..q * 4 + 4].iter().all(|v| *v == n)
        {
            faces[i].push(q);
        }
    }
    let mut removed = std::collections::HashSet::new();
    for i in 0..cells.len() {
        let mut unique = std::collections::HashSet::new();
        if !accepted[i]
            || faces[i]
                .iter()
                .filter(|&&q| old.normals[q * 4] == [0., 1., 0.])
                .count()
                != 1
            || faces[i].iter().any(|&q| {
                !unique.insert(old.normals[q * 4].map(f32::to_bits))
                    || mesh
                        .cutaway_links
                        .iter()
                        .any(|&(_, anchor)| anchor / 4 == q)
            })
        {
            continue;
        }
        // Validate the exact Kanto rock's 8x8 indexed sample and live
        // palette. A foreign image or unrelated borrowed texture cannot
        // be consumed by this pass, even with a matching phase ID.
        let Some(palette) = kanto_shore::palette(cells, &[i], images) else {
            continue;
        };
        let t = cells[i];
        let origin = frame.source_grid_origin_at(t.column, t.row).to_array();
        for &q in &faces[i] {
            let first = mesh.solid.positions.len();
            stone(
                &mut mesh.solid,
                old.positions[q * 4..q * 4 + 4].try_into().unwrap(),
                old.normals[q * 4],
                g,
                origin,
                palette,
            );
            if dry_rim(frame, t)
                && crate::minnesota::snow_at(
                    frame.snow_ground,
                    MAP,
                    [
                        (origin[0] + t.column as i32) as f32,
                        (origin[1] + t.row as i32) as f32,
                    ],
                ) >= 0.5
            {
                // Keep the material's subdued seams and a light winter cap,
                // while the adjacent open/frozen lake remains independently owned.
                for ink in &mut mesh.solid.colors[first..] {
                    for (v, snow) in ink[..3].iter_mut().zip([0.52, 0.61, 0.69]) {
                        *v = *v * 0.36 + snow * 0.64;
                    }
                }
            }
            removed.insert(q);
        }
        mesh.authored_cells[i] = Some(LABEL);
    }
    if removed.is_empty() {
        return;
    }
    let old = std::mem::take(&mut mesh.textured);
    for (_, anchor) in &mut mesh.cutaway_links {
        *anchor -= removed.iter().filter(|&&q| q < *anchor / 4).count() * 4;
    }
    let mut marked = vec![false; old.positions.len()];
    for r in &old.cutaway_ranges {
        marked[r.clone()].fill(true);
    }
    let mut remap = vec![u32::MAX; old.positions.len()];
    mesh.textured = select_surface_indices(
        &old,
        &marked,
        &mut remap,
        old.indices
            .chunks_exact(6)
            .enumerate()
            .filter(|(q, _)| !removed.contains(q))
            .flat_map(|(_, i)| i.iter().copied()),
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_shiner_dry_ledge_caps_only_flat_original_wall_strip() {
        use bevy::prelude::IVec2;
        let mut raw = vec![super::super::tests::source_with_tile(0x35, 0, 0, 0x14); 9];
        let mut bank = super::super::tests::source_with_tile(0x47, 3, 0, 0x24);
        bank.tileset_id = source::DRY_RIM.into();
        raw[4] = bank;
        let mut frame = super::super::tests::frame(3, 3, raw);
        frame.map_id = MAP.into();
        frame.grid_origin = IVec2::new(50, 19);
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut handles = bevy::prelude::Assets::<bevy::prelude::Image>::default();
        let texture = handles.add(bevy::prelude::Image::default());
        frame.tiles[4].texture = texture.clone();
        let pat = [
            "30313233", "23032333", "23313331", "23331313", "22313131", "23231323", "23313133",
            "33131323",
        ];
        let pal = [
            [245, 232, 206, 255],
            [224, 181, 99, 255],
            [182, 118, 40, 255],
            [57, 41, 24, 255],
        ];
        let mut samples = TerrainImageSamples::default();
        samples.pixels.insert(
            texture.id(),
            TileImageSample::Rgba(
                pat.iter()
                    .flat_map(|s| s.bytes())
                    .flat_map(|b| pal[usize::from(b - b'0')])
                    .collect(),
            ),
        );
        let run = |frame: &VisualWorldFrame| {
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| shape_for_source(&t.source))
                .collect::<Vec<_>>();
            assert_eq!(shapes[4], CellShape::Flat);
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: shapes.iter().map(|s| s.surface_height(8.)).collect(),
                ..Default::default()
            };
            for (i, s) in shapes.iter().enumerate() {
                append_top(
                    &mut mesh.textured,
                    g.bounds(i % 3, i / 3).into(),
                    s.surface_height(8.),
                    g.uv(i % 3, i / 3),
                );
            }
            let before = mesh.footing_heights.clone();
            finish(&mut mesh, frame, &cells, &shapes, &g, &samples);
            assert_eq!(mesh.footing_heights, before);
            assert_eq!(mesh.footing_heights[4], 0.);
            mesh
        };
        frame.snow_ground = Some(false);
        let clear = run(&frame);
        assert_eq!(clear.authored_cells[4], Some(LABEL));
        assert_eq!(clear.textured.quad_count(), 8);
        frame.snow_ground = Some(true);
        let winter = run(&frame);
        assert_eq!(winter.authored_cells[4], Some(LABEL));
        assert_eq!(winter.solid.positions, clear.solid.positions);
        assert_ne!(winter.solid.colors, clear.solid.colors);
        frame.grid_origin = IVec2::new(50, 15);
        assert!(run(&frame).solid.positions.is_empty());
        frame.grid_origin = IVec2::new(50, 19);
        frame.map_id = "MnBrainerd".into();
        assert!(run(&frame).solid.positions.is_empty());
    }

    #[test]
    fn generated_shiner_south_bank_keeps_real_water_and_footing() {
        use bevy::prelude::IVec2;
        // Runtime $f1 at block(20,16): its south row y67 holds original
        // $33 native rock, while y66 is genuine water. A neighboring private
        // dry plot and its visual support remain completely independent.
        let mut raw = vec![super::super::tests::source_with_tile(0x35, 0, 0, 0x14); 9];
        let mut bank = super::super::tests::source_with_tile(0xf1, 0, 3, 0x33);
        bank.tileset_id = source::BANK.into();
        raw[4] = bank;
        let mut frame = super::super::tests::frame(3, 3, raw);
        frame.map_id = MAP.into();
        frame.grid_origin = IVec2::new(79, 66);
        let g = GridGeometry {
            width: 3,
            height: 3,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut handles = bevy::prelude::Assets::<bevy::prelude::Image>::default();
        let texture = handles.add(bevy::prelude::Image::default());
        frame.tiles[4].texture = texture.clone();
        let mut samples = TerrainImageSamples::default();
        let palette = [
            [245, 232, 206, 255],
            [224, 181, 99, 255],
            [182, 118, 40, 255],
            [57, 41, 24, 255],
        ];
        let pattern = [
            "32222223", "13222231", "21322312", "22133122", "32333132", "23311323", "33132332",
            "31323223",
        ];
        samples.pixels.insert(
            texture.id(),
            TileImageSample::Rgba(
                pattern
                    .iter()
                    .flat_map(|s| s.bytes())
                    .flat_map(|b| palette[usize::from(b - b'0')])
                    .collect(),
            ),
        );
        let run = |frame: &VisualWorldFrame| {
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            let shapes = cells
                .iter()
                .map(|t| shape_for_source(&t.source))
                .collect::<Vec<_>>();
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 9],
                footing_heights: shapes.iter().map(|s| s.surface_height(8.)).collect(),
                ..Default::default()
            };
            for (i, s) in shapes.iter().enumerate() {
                append_top(
                    &mut mesh.textured,
                    g.bounds(i % 3, i / 3).into(),
                    s.surface_height(8.),
                    g.uv(i % 3, i / 3),
                );
            }
            if shapes[4] == CellShape::ShoreBand {
                append_textured_shoreline(
                    &mut mesh.textured,
                    &g,
                    1,
                    1,
                    Direction::North,
                    g.bounds(1, 1).into(),
                    shapes[1].surface_height(8.),
                    0.,
                );
            }
            let before = mesh.footing_heights.clone();
            finish(&mut mesh, frame, &cells, &shapes, &g, &samples);
            assert_eq!(mesh.footing_heights, before);
            mesh
        };
        frame.snow_ground = Some(false);
        let mesh = run(&frame);
        assert_eq!(mesh.authored_cells[4], Some(LABEL));
        assert_eq!(mesh.textured.quad_count(), 8);
        assert!(mesh.solid.positions.len() > 4);
        assert_eq!(mesh.footing_heights[4], 0.);
        assert!(mesh.solid.positions.iter().all(|p| p[0] >= 8. - 0.5
            && p[0] <= 16. + 0.5
            && p[2] >= 8. - 1.5
            && p[2] <= 16. + 0.5
            && p[1] < 0.9));
        let old = frame.tiles[4].source.clone();
        frame.tiles[4].source.tileset_id = "mn_live_ice".into();
        frame.snow_ground = Some(true);
        let winter = run(&frame);
        assert_eq!(winter.authored_cells[4], None);
        assert!(winter.solid.positions.is_empty());
        assert_eq!(winter.textured.quad_count(), 9);
        frame.tiles[4].source = old;
        frame.map_id = "MnBrainerd".into();
        let foreign = run(&frame);
        assert!(foreign.solid.positions.is_empty());
        assert_eq!(foreign.textured.quad_count(), 10);
    }
}
