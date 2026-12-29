//! Exact Iron Descent sediment finish. Original triangles, supporting
//! plateau, canyon aperture and registered seasonal material stay intact.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, mountain_flanks::iron_shelves};
use crate::profile::CellShape;
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

const WEST: &str = "MnR10C00R00";
const EAST: &str = "MnR10C01R00";
fn region(map: &str) -> bool {
    matches!(map, WEST | EAST)
}
fn owner(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    p: Vec3,
    wall_like: bool,
) -> Option<(usize, IVec2, bool)> {
    let x = ((p.x - g.origin_x) / g.tile_width).floor() as i32;
    let z = ((p.z - g.origin_z) / g.tile_height).floor() as i32;
    if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
        return None;
    }
    let i = z as usize * g.width + x as usize;
    let t = cells[i];
    let map = frame.scenery_map_at(t.column, t.row);
    let local = frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(x, z);
    (region(map)
        && !t.priority
        && super::outdoor_mountains::permanent(&t.source, shapes[i])
        && (iron_shelves::site(map, local.to_array(), &t.source)
            || (wall_like
                && frame
                    .terrace_datum
                    .as_ref()
                    .is_some_and(|d| !d.walkable_mineral.is_empty())
                && iron_shelves::mine_wall_site(map, local.to_array(), &t.source)
                && !super::outdoor_mountains::walking_surface(
                    frame,
                    bevy::prelude::UVec2::new(x as u32, z as u32),
                ))))
    .then_some((i, local, map == EAST))
}

// Preserve original canyon coordinates and seasonal payload. A disjoint
// negative tag retains mineral projection and the gameplay body aperture.
const IRON_SEDIMENT_OFFSET: f32 = 200_000.;
fn mark_sediment(uv: [f32; 2]) -> [f32; 2] {
    [uv[0] - IRON_SEDIMENT_OFFSET, uv[1]]
}
fn append_triangle(surface: &mut SurfaceMeshData, ids: [usize; 3], indices: &mut Vec<u32>) {
    let start = surface.positions.len() as u32;
    for i in ids {
        surface.positions.push(surface.positions[i]);
        surface.normals.push(surface.normals[i]);
        surface.colors.push(surface.colors[i]);
        surface.uvs.push(mark_sediment(surface.uvs[i]));
    }
    indices.extend([start, start + 1, start + 2]);
}

pub(super) fn finish(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    if !region(&frame.map_id) && !frame.source_regions.iter().any(|r| region(&r.map_id)) {
        return;
    }
    if cells.len() != g.width * g.height || shapes.len() != cells.len() {
        return;
    }
    let unit = g.tile_width.min(g.tile_height);
    let surface = &mut mesh.solid;
    let old = std::mem::take(&mut surface.indices);
    let mut indices = Vec::with_capacity(old.len());
    for tri in old.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if ids.iter().any(|&i| {
            surface.uvs[i][0] >= -9000. || surface.cutaway_ranges.iter().any(|r| r.contains(&i))
        }) {
            indices.extend_from_slice(tri);
            continue;
        }
        let p = ids.map(|i| Vec3::from_array(surface.positions[i]));
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let center = (p[0] + p[1] + p[2]) / 3.;
        if n.length_squared() < 0.5 || n.y < -0.20 || center.y <= 0.04 * unit {
            indices.extend_from_slice(tri);
            continue;
        }
        let inside = if n.y.abs() < 0.7 {
            center - Vec3::new(n.x, 0., n.z) * unit * 0.18
        } else {
            center
        };
        let wall_like = n.y.abs() < 0.8;
        if owner(frame, cells, shapes, g, inside, wall_like)
            .or_else(|| owner(frame, cells, shapes, g, center, wall_like))
            .is_none()
        {
            indices.extend_from_slice(tri);
            continue;
        }
        // Ordinary canyon or its registered winter counterpart only.
        if ids.iter().any(|&i| {
            let v = surface.uvs[i][1];
            !((-50_000.0..-30_000.0).contains(&v) || (-90_000.0..-70_000.0).contains(&v))
        }) {
            indices.extend_from_slice(tri);
            continue;
        }
        append_triangle(surface, ids, &mut indices);
    }
    surface.indices = indices;
}

#[cfg(test)]
#[test]
fn mineral_tag_retains_exact_source_phase() {
    for uv in [[-10500., -40000.], [-10500., -80000.]] {
        let tag = mark_sediment(uv);
        assert_eq!(tag, [uv[0] - 200_000., uv[1]]);
        assert_eq!(tag[0] + 200_000., uv[0]);
        assert!(tag[0] < -200_000.);
    }
}

#[cfg(test)]
#[test]
fn mine_wall_strata_tags_only_original_blocked_faces_in_both_seasons() {
    use crate::mesh::tests::{frame, source_with_tile};
    use bevy::prelude::{IVec2, UVec2};
    let mut f = frame(
        4,
        4,
        (0..16)
            .map(|i| {
                source_with_tile(
                    0x72,
                    (i % 4) as u8,
                    (i / 4) as u8,
                    if i / 4 < 2 { 60 } else { 76 },
                )
            })
            .collect(),
    );
    f.map_id = WEST.into();
    f.grid_origin = IVec2::new(76, 32);
    // Native $a0 donor $72 at block (19,8), original upper two rows
    // FLOOR and lower two WALL. No new cap or actor height is admitted.
    f.terrace_datum = Some(std::sync::Arc::new(
        crystal_render_api::VisualTerraceDatum {
            origin: f.grid_origin,
            size: UVec2::new(4, 4),
            levels: vec![[0.; 4]; 16].into(),
            water_barriers: Default::default(),
            walkable_mineral: (0..8)
                .map(|i| f.grid_origin + IVec2::new(i % 4, i / 4))
                .collect::<Vec<_>>()
                .into(),
            open_water: None,
        },
    ));
    let g = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let draw = |frame: &VisualWorldFrame, original: &TerrainMeshData| {
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| crate::profile::shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let mut m = original.clone();
        finish(&mut m, frame, &cells, &shapes, &g);
        m
    };
    for (snow, phase) in [(false, -40_000.), (true, -80_000.)] {
        f.snow_ground = Some(snow);
        let mut original = TerrainMeshData {
            footing_heights: vec![16.; 16],
            authored_cells: vec![None; 16],
            ..Default::default()
        };
        for (p, n) in [
            (
                [[0., 0., 16.], [0., 0., 24.], [0., 16., 24.], [0., 16., 16.]],
                [-1., 0., 0.],
            ),
            (
                [[0., 16., 0.], [0., 16., 8.], [8., 16., 8.], [8., 16., 0.]],
                [0., 1., 0.],
            ),
            (
                [
                    [0., 16., 16.],
                    [0., 16., 24.],
                    [8., 16., 24.],
                    [8., 16., 16.],
                ],
                [0., 1., 0.],
            ),
        ] {
            super::append_quad_colors(
                &mut original.solid,
                p,
                n,
                [[-10_500., phase]; 4],
                [[0.35, 0.245, 0.12, 1.]; 4],
            );
        }
        let finished = draw(&f, &original);
        assert_eq!(finished.footing_heights, original.footing_heights);
        assert_eq!(finished.authored_cells, original.authored_cells);
        assert_eq!(finished.solid.indices.len(), original.solid.indices.len());
        for (count, (&before, &after)) in original
            .solid
            .indices
            .iter()
            .zip(&finished.solid.indices)
            .enumerate()
        {
            let (before, after) = (before as usize, after as usize);
            assert_eq!(
                original.solid.positions[before],
                finished.solid.positions[after]
            );
            assert_eq!(
                original.solid.normals[before],
                finished.solid.normals[after]
            );
            assert_eq!(original.solid.colors[before], finished.solid.colors[after]);
            assert_eq!(
                finished.solid.uvs[after],
                if count < 6 {
                    mark_sediment(original.solid.uvs[before])
                } else {
                    original.solid.uvs[before]
                }
            );
        }
        let mut no_datum = f.clone();
        no_datum.terrace_datum = None;
        assert_eq!(draw(&no_datum, &original).solid, original.solid);
        let mut wrong = f.clone();
        wrong.tiles[8..12]
            .iter_mut()
            .for_each(|t| t.source.tile_index = 0xff);
        assert_eq!(draw(&wrong, &original).solid, original.solid);
        // A repacked map may retain the old pixels but grant new walking
        // permission. The authenticated live support list takes precedence.
        let mut walk = f.clone();
        let origin = walk.grid_origin;
        let datum = std::sync::Arc::make_mut(walk.terrace_datum.as_mut().unwrap());
        datum.walkable_mineral = (0..16)
            .map(|i| origin + IVec2::new(i % 4, i / 4))
            .collect::<Vec<_>>()
            .into();
        assert_eq!(draw(&walk, &original).solid, original.solid);
    }
}

#[cfg(test)]
#[test]
fn exact_native_shelf_finish_preserves_source_ownership_and_actor_feet() {
    use crate::mesh::tests::{frame, source_with_tile};
    let mut f = frame(
        4,
        4,
        (0..16)
            .map(|i| source_with_tile(0x71, (i % 4) as u8, (i / 4) as u8, 60))
            .collect(),
    );
    f.map_id = EAST.into();
    f.grid_origin = IVec2::new(4, 36);
    let g = GridGeometry {
        width: 4,
        height: 4,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut original = TerrainMeshData {
        footing_heights: vec![16.; 16],
        authored_cells: vec![None; 16],
        ..Default::default()
    };
    for (p, n) in [
        (
            [[0., 0., 0.], [0., 0., 8.], [0., 16., 8.], [0., 16., 0.]],
            [-1., 0., 0.],
        ),
        (
            [[0., 16., 0.], [0., 16., 8.], [8., 16., 8.], [8., 16., 0.]],
            [0., 1., 0.],
        ),
    ] {
        super::append_quad_colors(
            &mut original.solid,
            p,
            n,
            [[-10500., -40000.]; 4],
            [[0.35, 0.245, 0.12, 1.]; 4],
        );
    }
    let original_positions = original.solid.positions.clone();
    let draw = |view: &VisualWorldFrame| {
        let cells = view.tiles.iter().collect::<Vec<_>>();
        let shapes = cells
            .iter()
            .map(|t| crate::profile::shape_for_source(&t.source))
            .collect::<Vec<_>>();
        let mut m = original.clone();
        finish(&mut m, view, &cells, &shapes, &g);
        m
    };
    f.snow_ground = Some(false);
    let clear = draw(&f);
    f.snow_ground = Some(true);
    let snow = draw(&f);
    assert_eq!(clear.footing_heights, original.footing_heights);
    assert_eq!(snow.footing_heights, original.footing_heights);
    assert_eq!(clear.authored_cells, original.authored_cells);
    assert_eq!(clear.solid.positions, snow.solid.positions);
    assert_eq!(clear.solid.indices, snow.solid.indices);
    assert_eq!(clear.solid.colors, snow.solid.colors);
    assert_eq!(clear.solid.uvs, snow.solid.uvs);
    assert_eq!(
        clear.solid.positions[..original_positions.len()],
        original_positions
    );
    assert_eq!(clear.solid.indices.len(), original.solid.indices.len());
    for (old, new) in original.solid.indices.iter().zip(&clear.solid.indices) {
        assert_eq!(
            original.solid.positions[*old as usize],
            clear.solid.positions[*new as usize]
        );
        assert_eq!(
            original.solid.normals[*old as usize],
            clear.solid.normals[*new as usize]
        );
        assert_eq!(
            original.solid.colors[*old as usize],
            clear.solid.colors[*new as usize]
        );
        assert_eq!(
            clear.solid.uvs[*new as usize],
            mark_sediment(original.solid.uvs[*old as usize])
        );
    }
    assert!(clear.solid.positions.iter().all(|p| p[0] >= 0.
        && p[1] >= 0.
        && p[1] <= 16.
        && p[2] >= 0.
        && p[2] <= 8.));
    f.tiles.iter_mut().for_each(|t| t.source.tile_index = 0xff);
    let changed = draw(&f);
    assert_eq!(changed.solid, original.solid);
}
