//! Exposed native fishing piers on Routes 1, 5, 6 and 7. Unlike a mixed bank
//! tile, these all-FLOOR authored blocks contain only the real wood drawing.
//! Preserve their original walking datum and the animation below/around them.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors,
    modeled_exteriors::bridge_craft_block, new_bark, prairie_timber,
};
use bevy::prelude::IVec2;
use std::sync::Arc;
use crystal_core::northstar::winter_scenery::{NorthTimber, fishing_pier, north_timber_source};
use crystal_render_api::{VisualTerraceDatum, VisualTile, VisualWorldFrame};

/// A dry approach is joined to open water on three sides. Shore fitting
/// lowers the outside corners of those planks, leaving a steep ridge down
/// the middle. Give each beam one height *before* publishing shared foot,
/// rail and board support. The first panel serves as the gangway.
pub(super) fn level_decks(
    regions: &[super::TerraceSourceRegion],
    datum: &mut Option<Arc<VisualTerraceDatum>>,
) {
    let Some(datum) = datum else { return };
    for region in regions {
        let Some(pier) = fishing_pier(&region.map, "mn_outdoor_headwaters_stairs")
            .or_else(|| fishing_pier(&region.map, "mn_outdoor_johto_stairs"))
        else {
            continue;
        };
        let Some(&(origin, _, _)) = region.cells.first() else { continue };
        let (tip, direction) = pier.tip();
        let shore = pier.shore * 4 + if direction < 0 { 4 } else { 0 };
        let far = tip + if direction > 0 { 1 } else { 0 };
        let start = IVec2::new(shore.min(far), pier.row * 4);
        let length = (far - shore).unsigned_abs() as usize;
        let width = region.cells.iter().take_while(|(p, _, _)| p.y == origin.y).count();
        let plot = |local: IVec2| {
            if local.min_element() < 0 || local.x as usize >= width {
                return None;
            }
            let i = local.y as usize * width + local.x as usize;
            let (position, s, land) = region.cells.get(i)?;
            let cell = *position - datum.origin;
            if *position != origin + local || cell.min_element() < 0
                || cell.as_uvec2().cmpge(datum.size).any()
                || s.subtile_column != local.x.rem_euclid(4) as u8
                || s.subtile_row != local.y.rem_euclid(4) as u8
            {
                return None;
            }
            let at = cell.y as usize * datum.size.x as usize + cell.x as usize;
            Some((at, s, *land))
        };
        let index = |local: IVec2| {
            let (at, s, _) = plot(local)?;
            let timber = north_timber_source(
                &region.map, &s.tileset_id, local.x, local.y, s.metatile_id, s.tile_index,
            );
            (timber == Some(NorthTimber::Pier)).then_some(at)
        };
        let Some(deck) = (0..4 * length).map(|i| {
            index(start + IVec2::new((i % length) as i32, (i / length) as i32))
        }).collect::<Option<Vec<_>>>() else { continue };
        let low = deck.iter().flat_map(|&i| datum.levels[i]).fold(f32::INFINITY, f32::min);
        let entry = if direction > 0 { 0 } else { length - 1 };
        let hinge = if direction > 0 { 0 } else { 3 };
        let high = datum.levels[deck[2 * length + entry]][hinge];
        if !low.is_finite() || !high.is_finite() {
            continue;
        }
        let level = |x: i32| {
            let progress = ((x - shore) * direction) as f32 / 4.;
            high + (low - high) * progress.clamp(0., 1.)
        };
        // A path can flank the first panel. Its outer corners originally
        // followed the water, leaving a triangular opening once the deck
        // was levelled. Share this edge with the ramp on the dry side only.
        let mut joins = Vec::new();
        let first = shore.min(shore + direction * 4);
        for (y, corners) in [(start.y - 1, [1, 2]), (start.y + 4, [0, 3])] {
            for x in first..first + 4 {
                let Some((i, source, true)) = plot(IVec2::new(x, y)) else { continue };
                if source.tile_index == 6
                    && new_bark::ground_material(source) == Some(new_bark::GroundMaterial::Path)
                {
                    joins.push((i, corners, x));
                }
            }
        }
        let levels = Arc::make_mut(&mut Arc::make_mut(datum).levels);
        for (i, [west, east], x) in joins {
            levels[i][west] = level(x);
            levels[i][east] = level(x + 1);
        }
        for (j, i) in deck.into_iter().enumerate() {
            let x = start.x + (j % length) as i32;
            levels[i] = [level(x), level(x), level(x + 1), level(x + 1)];
        }
    }
}

fn deck(surface: &mut SurfaceMeshData, b: [f32; 4], base: f32, p: IVec2, snow: bool, tip: i32) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let unit = u.min(v);
    let first = surface.positions.len();
    prairie_timber::cell(surface, b, p, snow);
    for vertex in &mut surface.positions[first..] {
        vertex[1] += base;
    }
    let timber = [0.40, 0.28, 0.17];
    let dark = [0.23, 0.16, 0.10];
    // Under-deck frame is shallow enough that the original waterline and
    // foot support are unchanged. Original deck glyphs alone own this mesh.
    // Recess the frame behind the mortised edge and the outer end cap.
    let w = if tip < 0 { w + 0.15 * unit } else { w };
    let e = if tip > 0 { e - 0.15 * unit } else { e };
    let n = if p.y.rem_euclid(4) == 0 { n + 0.15 * unit } else { n };
    let s = if p.y.rem_euclid(4) == 3 { s - 0.15 * unit } else { s };
    bridge_craft_block(
        surface,
        [w, e, base - 0.19 * unit, base - 0.018 * unit, n, s],
        0.012 * unit,
        timber,
        4.,
        unit,
    );
    if p.y.rem_euclid(4) == 0 || p.y.rem_euclid(4) == 3 {
        let edge = if p.y.rem_euclid(4) == 0 {
            [n, n + 0.15 * v]
        } else {
            [s - 0.15 * v, s]
        };
        bridge_craft_block(
            surface,
            [
                w,
                e,
                base - 0.40 * unit,
                base - 0.08 * unit,
                edge[0],
                edge[1],
            ],
            0.012 * unit,
            dark,
            4.,
            unit,
        );
        if p.x.rem_euclid(4) == 1 {
            bridge_craft_block(
                surface,
                [
                    w + 0.30 * u,
                    w + 0.72 * u,
                    base - 1.10 * unit,
                    base - 0.21 * unit,
                    edge[0],
                    edge[1],
                ],
                0.008 * unit,
                dark,
                4.,
                unit,
            );
        }
    }
    if snow {
        let [w, e, n, s] = b;
        // Powder sits just above the boards, broken at genuine seams and
        // high-traffic middle strips; no wall or obstacle over the deck.
        let drift = (p.x * 17 + p.y * 7).rem_euclid(6) as f32;
        for i in 0..3 {
            let x = w + (i as f32 / 3. + 0.025) * u;
            let right = w + ((i + 1) as f32 / 3. - 0.03) * u;
            let lo = n + (0.08 + 0.018 * drift) * v;
            let hi = s - (0.10 + 0.023 * drift) * v;
            let height = base + 0.018 * unit;
            let tone = if (p.x + i + p.y).rem_euclid(4) == 0 {
                [0.76, 0.85, 0.88, 1.]
            } else {
                [0.89, 0.94, 0.96, 1.]
            };
            append_quad_colors(
                surface,
                [
                    [x, height, lo],
                    [x, height, hi],
                    [right, height, hi],
                    [right, height, lo],
                ],
                [0., 1., 0.],
                [[0.; 2]; 4],
                [tone; 4],
            );
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for (i, t) in cells.iter().enumerate() {
        if claimed[i] || mesh.authored_cells[i].is_some() {
            continue;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let s = &t.source;
        if s.subtile_column != p.x.rem_euclid(4) as u8
            || s.subtile_row != p.y.rem_euclid(4) as u8
            || north_timber_source(map, &s.tileset_id, p.x, p.y, s.metatile_id, s.tile_index)
                != Some(NorthTimber::Pier)
        {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
        let base = mesh.footing_heights[i];
        let tip = fishing_pier(map, &s.tileset_id)
            .map(|pier| pier.tip())
            .filter(|&(x, _)| p.x == x)
            .map_or(0, |(_, sign)| sign);
        deck(
            &mut mesh.solid,
            g.bounds(i % g.width, i / g.width).into(),
            base,
            p,
            snow,
            tip,
        );
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/exposed-northstar-fishing-pier");
    }
}

#[cfg(test)]
#[test]
fn pier_deck_snow_is_source_local_and_datum_safe() {
    let mut clear = SurfaceMeshData::default();
    let mut snow = SurfaceMeshData::default();
    for (out, winter) in [(&mut clear, false), (&mut snow, true)] {
        deck(out, [0., 8., 0., 8.], 2., IVec2::new(29, 70), winter, 0);
        assert!(
            out.positions
                .iter()
                .all(|p| p[0] >= 0. && p[0] <= 8. && p[2] >= 0. && p[2] <= 8.)
        );
        assert!(out.positions.iter().all(|p| p[1] <= 2.15));
        assert!(out.positions.iter().any(|p| (p[1] - 2.).abs() < 0.001));
    }
    assert!(snow.positions.len() > clear.positions.len());
}
