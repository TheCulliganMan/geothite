//! Exact Cedar Approach plaza plots beside Mothlight Lodge. The actual 2D
//! source has five blocked furniture blocks, while the intervening stone
//! promenade, shore gate warps and all actor squares stay native.
use super::*;
use bevy::prelude::{UVec2, Vec2};

const MAP: &str = "MnMaraisCedarApproach";
const BANK: &str = "mn_mothlight_exterior";
// 32px native metatile addresses, not gameplay movement coordinates.
const PLOTS: [([i32; 2], u16); 5] = [
    ([11, 5], 0xa9),
    ([12, 5], 0xaa),
    ([18, 5], 0xa9),
    ([18, 6], 0xaa),
    ([18, 7], 0xa9),
];
const PLANTER: [u16; 16] = [
    133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148,
];
const BENCH: [u16; 16] = [
    131, 132, 131, 132, 149, 150, 150, 151, 152, 153, 154, 155, 132, 131, 132, 131,
];
const PAVING: [u16; 16] = [
    131, 132, 131, 132, 132, 131, 132, 131, 131, 132, 131, 132, 132, 131, 132, 131,
];

fn owner_at(frame: &VisualWorldFrame, t: &VisualTile, at: [i32; 2]) -> bool {
    if frame.scenery_map_at(t.column, t.row) != MAP {
        return false;
    }
    let o = frame.scenery_grid_origin_at(t.column, t.row);
    [o.x + t.column as i32, o.y + t.row as i32] == at
}
fn glyphs(tile: &VisualTile, block: u16, pattern: &[u16; 16]) -> bool {
    let s = &tile.source;
    let i = usize::from(s.subtile_row) * 4 + usize::from(s.subtile_column);
    s.tileset_id.as_ref() == BANK
        && s.metatile_id == block
        && s.subtile_column < 4
        && s.subtile_row < 4
        && pattern.get(i) == Some(&s.tile_index)
}
fn donor(frame: &VisualWorldFrame, cells: &[&VisualTile]) -> Option<usize> {
    if frame.map_id.as_ref() == MAP && frame.source_map_size_core_tiles != Some(UVec2::new(50, 24))
    {
        return None;
    }
    cells.iter().position(|t| {
        frame.scenery_map_at(t.column, t.row) == MAP && !t.priority && glyphs(t, 0xa8, &PAVING)
    })
}
fn plot(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    at: [i32; 2],
    block: u16,
) -> Option<[usize; 2]> {
    let at = at.map(|v| v * 4);
    let first = cells.iter().find(|t| owner_at(frame, t, at))?;
    let (left, top) = (first.column as usize, first.row as usize);
    if left + 4 > g.width || top + 4 > g.height {
        return None;
    }
    let pattern = if block == 0xa9 { &PLANTER } else { &BENCH };
    (0..4)
        .all(|y| {
            (0..4).all(|x| {
                let t = cells[(top + y) * g.width + left + x];
                glyphs(t, block, pattern)
                    && t.source.subtile_column == x as u8
                    && t.source.subtile_row == y as u8
                    && owner_at(frame, t, [at[0] + x as i32, at[1] + y as i32])
            })
        })
        .then_some([left, top])
}
fn model(bench: bool, snow: bool) -> &'static crate::interior_models::Model {
    use crate::model_storage::include_model;
    use std::sync::OnceLock;
    static BENCH_GREEN: OnceLock<crate::interior_models::Model> = OnceLock::new();
    static PLANTER_GREEN: OnceLock<crate::interior_models::Model> = OnceLock::new();
    static BENCH_SNOW: OnceLock<crate::interior_models::Model> = OnceLock::new();
    static PLANTER_SNOW: OnceLock<crate::interior_models::Model> = OnceLock::new();
    let (cache, source) = match (bench, snow) {
        (true, false) => (
            &BENCH_GREEN,
            include_model!("models/northstar_landmarks/cedar_plaza_bench.mesh.json"),
        ),
        (false, false) => (
            &PLANTER_GREEN,
            include_model!("models/northstar_landmarks/cedar_plaza_planter.mesh.json"),
        ),
        (true, true) => (
            &BENCH_SNOW,
            include_model!("models/northstar_landmarks/cedar_plaza_bench_snow.mesh.json"),
        ),
        (false, true) => (
            &PLANTER_SNOW,
            include_model!("models/northstar_landmarks/cedar_plaza_planter_snow.mesh.json"),
        ),
    };
    cache.get_or_init(|| {
        crate::interior_models::Model::parse(source).expect("original Cedar plaza furniture")
    })
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    if donor(frame, cells).is_none() {
        return;
    }
    for (at, block) in PLOTS {
        let Some([left, top]) = plot(frame, cells, g, at, block) else {
            continue;
        };
        if (0..4).any(|y| {
            reserved[(top + y) * g.width + left..(top + y) * g.width + left + 4].contains(&true)
        }) {
            continue;
        }
        for y in 0..4 {
            reserved[(top + y) * g.width + left..(top + y) * g.width + left + 4].fill(true);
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
    let Some(t) = donor(frame, cells) else {
        return;
    };
    let uv = g.uv(cells[t].column as usize, cells[t].row as usize);
    for (at, block) in PLOTS {
        let Some([left, top]) = plot(frame, cells, g, at, block) else {
            continue;
        };
        if (0..4).any(|y| {
            (0..4).any(|x| {
                let i = (top + y) * g.width + left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        }) {
            continue;
        }
        // The native pavers are continued under the original blocked lot as
        // one level surface. No path is widened, raised or occupied.
        for y in 0..4 {
            for x in 0..4 {
                let c = left + x;
                let r = top + y;
                let (w, e, n, s) = g.bounds(c, r);
                super::super::append_top(&mut mesh.textured, [w, e, n, s], 0., uv);
                claimed[r * g.width + c] = true;
            }
        }
        let (w, _, n, _) = g.bounds(left, top);
        let (_, e, _, s) = g.bounds(left + 3, top + 3);
        let snow = crate::minnesota::snow_at(
            mesh.snow_ground,
            MAP,
            [at[0] as f32 * 4. + 2., at[1] as f32 * 4. + 2.],
        ) >= 0.5;
        let bench = block == 0xaa;
        let before = mesh.solid.positions.len();
        model(bench, snow).append_fitted(
            &mut mesh.solid,
            [
                w + 0.18 * g.tile_width,
                e - 0.18 * g.tile_width,
                n + 1.05 * g.tile_height,
                s - 0.68 * g.tile_height,
            ],
            0.,
            g.tile_height * if bench { 1.55 } else { 1.12 },
        );
        let range = before..mesh.solid.positions.len();
        mesh.solid.cutaway_ranges.push(range.clone());
        mesh.rigid_buildings
            .push(super::super::rigid_buildings::Building {
                vertices: range,
                doorway: Vec2::new((w + e) * 0.5, (n + s) * 0.5),
            });
        super::super::mark_authored_rect(
            mesh,
            g,
            [left, top, 4, 4],
            "northstar/cedar-plaza-furniture",
        );
    }
}

#[cfg(test)]
#[test]
fn exact_cedar_plaza_furniture_preserves_all_walkable_native_cells() {
    use crate::mesh::tests as fixture;
    let width = 100;
    let height = 48;
    let mut sources = (0..width * height)
        .map(|i| {
            let x = i % width;
            let y = i / width;
            let p = [(x / 4) as i32, (y / 4) as i32];
            let phase = (y % 4) * 4 + x % 4;
            let b = PLOTS
                .iter()
                .find(|&&(at, _)| at == p)
                .map(|&(_, b)| b)
                .unwrap_or(0xa8);
            let glyph = if b == 0xa9 {
                PLANTER[phase]
            } else if b == 0xaa {
                BENCH[phase]
            } else {
                PAVING[phase]
            };
            let mut s = fixture::source_with_tile(b, (x % 4) as u8, (y % 4) as u8, glyph);
            s.tileset_id = BANK.into();
            s
        })
        .collect::<Vec<_>>();
    for snow in [false, true] {
        let mut f = fixture::frame(width as u32, height as u32, sources.clone());
        f.map_id = MAP.into();
        f.source_map_size_core_tiles = Some(UVec2::new(50, 24));
        f.snow_ground = Some(snow);
        let g = GridGeometry {
            width,
            height,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mut mesh = TerrainMeshData {
            snow_ground: Some(snow),
            authored_cells: vec![None; width * height],
            footing_heights: vec![0.; width * height],
            ..Default::default()
        };
        let mut reserved = vec![false; width * height];
        let mut claimed = reserved.clone();
        reserve(&f, &cells, &g, &mut reserved);
        append(&mut mesh, &f, &cells, &g, &mut claimed);
        assert_eq!(claimed, reserved);
        assert_eq!(claimed.iter().filter(|&&b| b).count(), 80);
        assert_eq!(mesh.footing_heights, vec![0.; width * height]);
        assert_eq!(mesh.rigid_buildings.len(), 5);
        assert_eq!(mesh.solid.cutaway_ranges.len(), 5);
        assert_eq!(mesh.textured.quad_count(), 80);
        for ((at, _), building) in PLOTS.iter().zip(&mesh.rigid_buildings) {
            let [x, z] = at.map(|q| q as f32 * 32.);
            assert!(
                mesh.solid.positions[building.vertices.clone()]
                    .iter()
                    .all(|&[u, y, v]| u > x
                        && u < x + 32.
                        && v > z
                        && v < z + 32.
                        && y >= 0.
                        && y < 13.)
            );
        }
    }
    // A single mutated panel phase rejects the entire bench, reserving none
    // of it; the other authenticated plots still render.
    sources[20 * width + 48].tile_index = 99;
    let mut f = fixture::frame(width as u32, height as u32, sources);
    f.map_id = MAP.into();
    f.source_map_size_core_tiles = Some(UVec2::new(50, 24));
    let cells = f.tiles.iter().collect::<Vec<_>>();
    let g = GridGeometry {
        width,
        height,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut reserved = vec![false; width * height];
    reserve(&f, &cells, &g, &mut reserved);
    assert_eq!(reserved.iter().filter(|&&b| b).count(), 64);
}
