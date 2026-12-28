//! A small Ely kettle pond with a genuine sloping mineral shore, using the
//! exact 36 native WATER cells. Only sub-tile edges change shape. Collision,
//! wet actor footing, seasonal ice/holes and adjacent walking paths stay native.
use super::{GridGeometry, TerrainMeshData, VisualTile, append_quad_colors, outdoor_water};
use bevy::prelude::{IVec2, Vec3};
use crystal_core::northstar::{
    winter_scenery::{ely_pond_depth, ely_pond_glyph},
    winter_water,
};
use crystal_core::world::map::TilePosition;
use crystal_render_api::VisualWorldFrame;
const MAP: &str = "MnEly";

fn point(frame: &VisualWorldFrame, t: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
}
fn source(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    if frame.scenery_map_at(t.column, t.row) != MAP {
        return false;
    }
    let p = point(frame, t);
    let s = &t.source;
    if !(12..24).contains(&p.x) || !(16..28).contains(&p.y) {
        return false;
    }
    let raw = ely_pond_glyph(p.x, p.y, s.metatile_id, s.tile_index);
    match s.tileset_id.as_ref() {
        "mn_ely_snow" | "kanto" => raw,
        // Only the exact coordinate receipt plus a genuine collision-backed
        // seasonal alias may use a different painted donor glyph.
        "mn_live_ice" | "mn_live_ice_hole" | "mn_live_water" => {
            raw || [0x14, 0x31, 0x33, 0x54].contains(&s.tile_index)
        }
        _ => false,
    }
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let slots: Vec<_> = cells
        .iter()
        .enumerate()
        .filter(|(_, t)| source(frame, t))
        .collect();
    if slots.is_empty() {
        return;
    }
    let frozen = slots.iter().any(|(_, t)| {
        matches!(
            t.source.tileset_id.as_ref(),
            "mn_live_ice" | "mn_live_ice_hole"
        )
    });
    let mut levels: Vec<_> = slots
        .iter()
        .filter_map(|(i, t)| {
            let p = point(frame, t);
            ((15..=20).contains(&p.x) && (19..=24).contains(&p.y))
                .then(|| mesh.footing_heights.get(*i).copied())
                .flatten()
                .filter(|h| h.is_finite())
        })
        .collect();
    levels.sort_by(f32::total_cmp);
    let level = levels.get(levels.len() / 2).copied().unwrap_or(if frozen {
        0.
    } else {
        outdoor_water::level(g.tile_height)
    });
    // The original bank atlas creates angular water outlines. A sloped
    // mineral skin covers just the small irregular shoreline band, above the
    // existing animated sheet or ice; central faces and support are untouched.
    for (i, t) in slots {
        let p = point(frame, t);
        let position = TilePosition::new((p.x / 2) as i16, (p.y / 2) as i16);
        if frozen && winter_water::ice_hole(MAP, position, 40, 36) {
            continue;
        }
        let snow = crate::minnesota::frame_snow_cover(frame, MAP, [p.x as f32, p.y as f32]) >= 0.5;
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        let unit = g.tile_height;
        let height = |d: f32| {
            level
                + if frozen {
                    unit * (0.025 + (-d / 5.).clamp(0., 1.) * 0.10)
                } else {
                    unit * (0.012 + ((0.8 - d) / 4.).clamp(0., 1.) * 0.26)
                }
        };
        let color = |x: f32, y: f32, d: f32| {
            let grain = ((x * 2.17 + y * 1.23).sin() * 0.5 + 0.5) * 0.055;
            let c = if snow && d < -1.8 {
                [0.80, 0.89, 0.91]
            } else if d < -2.5 {
                [0.32, 0.42, 0.22]
            } else if d < 0.0 {
                [0.46, 0.49, 0.43]
            } else if frozen {
                [0.59, 0.76, 0.82]
            } else {
                [0.32, 0.37, 0.33]
            };
            [c[0] + grain, c[1] + grain, c[2] + grain, 1.]
        };
        for sy in 0..4 {
            for sx in 0..4 {
                let corners = [[sx, sy], [sx, sy + 1], [sx + 1, sy + 1], [sx + 1, sy]];
                let samples = corners.map(|[x, y]| {
                    let px = p.x as f32 * 8. + x as f32 * 2.;
                    let py = p.y as f32 * 8. + y as f32 * 2.;
                    (px, py, ely_pond_depth(px, py))
                });
                if samples.iter().all(|&(_, _, d)| d > 0.8) {
                    continue;
                }
                let pos = std::array::from_fn(|j| {
                    let [x, y] = corners[j];
                    [
                        w + (e - w) * x as f32 / 4.,
                        height(samples[j].2),
                        n + (s - n) * y as f32 / 4.,
                    ]
                });
                let [a, b, c, _] = pos.map(Vec3::from_array);
                let normal = (b - a).cross(c - a).normalize_or_zero();
                append_quad_colors(
                    &mut mesh.solid,
                    pos,
                    normal.to_array(),
                    [[0.; 2]; 4],
                    samples.map(|(x, y, d)| color(x, y, d)),
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn authentic_ely_pond_builds_rounded_bank_in_both_phases_without_changing_footing() {
    use super::super::tests as fixture;
    let mut sources = Vec::new();
    for y in 16..28 {
        for x in 12..24 {
            let (b, g) = [0x1d, 0x78, 0x1e, 0x65, 0x43, 0x64]
                .into_iter()
                .find_map(|b| {
                    [0x14, 0x31, 0x33, 0x54]
                        .into_iter()
                        .find_map(|g| ely_pond_glyph(x, y, b, g).then_some((b, g)))
                })
                .expect("exact native source bank");
            let mut source = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, g);
            source.tileset_id = "kanto".into();
            sources.push(source);
        }
    }
    let g = GridGeometry {
        width: 12,
        height: 12,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    for frozen in [false, true] {
        let mut f = fixture::frame(12, 12, sources.clone());
        f.map_id = MAP.into();
        f.grid_origin = IVec2::new(12, 16);
        f.snow_ground = Some(frozen);
        if frozen {
            for t in &mut f.tiles {
                t.source.tileset_id = "mn_live_ice".into();
            }
        }
        let cells = f.tiles.iter().collect::<Vec<_>>();
        assert_eq!(cells.iter().filter(|t| source(&f, t)).count(), 144);
        let feet = vec![if frozen { 0. } else { -2. }; 144];
        let mut mesh = TerrainMeshData {
            footing_heights: feet.clone(),
            authored_cells: vec![None; 144],
            ..Default::default()
        };
        finish(&mut mesh, &f, &cells, &g);
        assert_eq!(mesh.footing_heights, feet);
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[0] >= 0. && p[0] <= 96. && p[2] >= 0. && p[2] <= 96.)
        );
        // The centre of the native pond is untouched, including the two
        // actual legal 16px ice openings if frozen.
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| !(p[0] > 30. && p[0] < 66. && p[2] > 30. && p[2] < 66.))
        );
        if frozen {
            assert!(
                mesh.solid
                    .positions
                    .iter()
                    .all(|p| !(p[0] > 80. && p[2] > 32. && p[2] < 48.))
            );
        }
    }
}
