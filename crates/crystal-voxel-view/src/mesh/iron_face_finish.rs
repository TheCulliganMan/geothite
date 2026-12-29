//! Final weathering of exactly the authenticated Iron Descent mesas. The
//! native plateau and actor-support geometry are already finished. Keep
//! the original triangle perimeter, including walkable cap and cliff toe;
//! only the interior of an exposed side receives shallow mineral cleavage.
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
        && iron_shelves::site(map, local.to_array(), &t.source))
    .then_some((i, local, map == EAST))
}

// Wide dark subhorizontal beds, interrupted by vertical cleavages. Use
// authored-chart coordinates and actual up-facing normal; snow lodges on
// upper exposed rock only, never paints the face into a single white wall.
fn paint(p: Vec3, n: Vec3, chart: [f32; 2], unit: f32, snow: bool) -> [f32; 4] {
    let y = p.y / unit;
    let [x, z] = chart;
    let noise = super::new_bark::meadow_noise;
    let grain = noise(x * 7.1 + y * 6.3, z * 5.8 - y * 3.7);
    let broad = noise(x * 0.65 + 13., z * 0.52 - y * 0.43);
    let bed = (y * 15.0 + x * 0.57 - z * 0.31 + broad * 2.1).sin().abs();
    let cleft = (x * 7.7 + z * 6.1 - y * 1.4 + noise(x * 1.8, z * 1.4) * 1.7)
        .sin()
        .abs();
    let seam =
        ((bed - 0.08) / 0.38).clamp(0., 1.) * 0.71 + ((cleft - 0.06) / 0.42).clamp(0., 1.) * 0.29;
    let dark = Vec3::new(0.095, 0.11, 0.125);
    let stone = Vec3::new(0.35, 0.285, 0.235)
        .lerp(Vec3::new(0.25, 0.295, 0.32), (broad + 0.5).clamp(0., 1.));
    let crown = n.y.clamp(0., 1.);
    let rock = dark.lerp(
        stone,
        (0.28 + seam * 0.58 + grain * 0.14 + crown * 0.11).clamp(0., 1.),
    );
    let cover = if snow {
        if crown > 0.70 {
            (0.78 + broad * 0.35 + grain * 0.2 + seam * 0.10).clamp(0.52, 0.96)
        } else {
            (crown * crown * (0.40 + 0.18 * broad)).clamp(0., 0.22)
        }
    } else {
        0.
    };
    rock.lerp(Vec3::new(0.74, 0.82, 0.86) * (0.91 + grain * 0.13), cover)
        .extend(1.)
        .to_array()
}

fn fan(p: [Vec3; 3], normal: Vec3, unit: f32, chart: [f32; 2]) -> Vec<[Vec3; 3]> {
    if normal.y.abs() > 0.55 {
        return vec![p];
    }
    let center = (p[0] + p[1] + p[2]) / 3.;
    let horizontal = Vec3::new(normal.x, 0., normal.z).normalize_or_zero();
    let shortest = (p[0] - p[1])
        .length()
        .min((p[1] - p[2]).length())
        .min((p[2] - p[0]).length());
    let variation =
        super::new_bark::meadow_noise(chart[0] * 2.4 + center.y / unit * 5.7, chart[1] * 2.7) + 0.5;
    // Recess only the inside of an already-existing exposed facet.
    // Triangle edges, cap support, and the exact water-side toe never move.
    let inset = (unit * (0.036 + variation * 0.065)).min(shortest * 0.22);
    let middle = center - horizontal * inset;
    vec![
        [p[0], p[1], middle],
        [p[1], p[2], middle],
        [p[2], p[0], middle],
    ]
}

fn append_triangle(
    surface: &mut SurfaceMeshData,
    p: [Vec3; 3],
    chart: impl Fn(Vec3) -> [f32; 2],
    unit: f32,
    snow: bool,
    indices: &mut Vec<u32>,
) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    let start = surface.positions.len() as u32;
    for v in p {
        surface.positions.push(v.to_array());
        surface.normals.push(n.to_array());
        surface.colors.push(paint(v, n, chart(v), unit, snow));
        surface.uvs.push(crate::scenery_finish::ATLAS_PAINT_UV);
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
    let mut surface = &mut mesh.solid;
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
        let Some((i, local, east)) = owner(frame, cells, shapes, g, inside)
            .or_else(|| owner(frame, cells, shapes, g, center))
        else {
            indices.extend_from_slice(tri);
            continue;
        };
        let (w, _, no, _) = g.bounds(i % g.width, i / g.width);
        let chart = |q: Vec3| {
            [
                (q.x - w) / g.tile_width + local.x as f32 + if east { 128. } else { 0. },
                (q.z - no) / g.tile_height + local.y as f32,
            ]
        };
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            if east { EAST } else { WEST },
            local.as_vec2().to_array(),
        ) > 0.45;
        for patch in fan(p, n, unit, chart(center)) {
            append_triangle(&mut surface, patch, chart, unit, snow, &mut indices);
        }
    }
    surface.indices = indices;
}

#[cfg(test)]
#[test]
fn iron_shelf_face_has_same_boundary_and_snow_topology_with_inward_cleavage() {
    let p = [
        Vec3::new(0., 0., 0.),
        Vec3::new(0., 8., 0.),
        Vec3::new(0., 8., 8.),
    ];
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    let faces = fan(p, n, 8., [92., 57.]);
    assert_eq!(faces.len(), 3);
    for (i, face) in faces.iter().enumerate() {
        assert_eq!(face[0], p[i]);
        assert_eq!(face[1], p[(i + 1) % 3]);
        assert!((face[2].x) < 0. && face[2].x > -0.82);
        assert_eq!(face[2].y, (p[0].y + p[1].y + p[2].y) / 3.);
    }
    let chart = |q: Vec3| [q.x / 8. + 92., q.z / 8. + 57.];
    let draw = |snow| {
        let mut s = SurfaceMeshData::default();
        let mut indices = Vec::new();
        for f in &faces {
            append_triangle(&mut s, *f, chart, 8., snow, &mut indices);
        }
        s.indices = indices;
        s
    };
    let clear = draw(false);
    let snow = draw(true);
    assert_eq!(clear.positions, snow.positions);
    assert_eq!(clear.indices, snow.indices);
    assert!(
        clear
            .colors
            .iter()
            .all(|c| c[0] < 0.4 && c[1] < 0.4 && c[2] < 0.4)
    );
    assert!(
        snow.colors
            .iter()
            .all(|c| c[0] < 0.4 && c[1] < 0.4 && c[2] < 0.4)
    );
    let cap = [
        Vec3::new(0., 16., 0.),
        Vec3::new(0., 16., 8.),
        Vec3::new(8., 16., 8.),
    ];
    assert_eq!(fan(cap, Vec3::Y, 8., [92., 57.]), vec![cap]);
    let cold = paint(cap[0], Vec3::Y, chart(cap[0]), 8., true);
    let warm = paint(cap[0], Vec3::Y, chart(cap[0]), 8., false);
    assert!(cold[0] > warm[0] + 0.25 && cold[2] > warm[2] + 0.30);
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
    assert_ne!(clear.solid.colors, snow.solid.colors);
    assert_eq!(
        clear.solid.positions[..original_positions.len()],
        original_positions
    );
    assert_eq!(clear.solid.indices.len(), 24);
    assert!(clear.solid.positions.iter().all(|p| p[0] >= 0.
        && p[1] >= 0.
        && p[1] <= 16.
        && p[2] >= 0.
        && p[2] <= 8.));
    f.tiles.iter_mut().for_each(|t| t.source.tile_index = 0xff);
    let changed = draw(&f);
    assert_eq!(changed.solid, original.solid);
}
