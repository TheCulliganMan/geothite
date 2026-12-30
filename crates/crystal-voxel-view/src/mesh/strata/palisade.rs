//! The North Shore Trail's jointed rock faces, from the high red columns
//! behind the Palisade grass to the two broken reefs out in Superior.

use bevy::math::{IVec2, Quat, UVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Seat, pigment, specimen, talus};
use crate::mesh::mountain_flanks::iron_shelves;
use crate::mesh::new_bark::{crevice_plant, lattice, pebble};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, outdoor_mountains};
use crate::minnesota;
use crate::minnesota::habitat::{self, Habitat};
use crate::profile::CellShape;
use crate::scenery_finish::ATLAS_STONE_UV;

#[derive(Clone, Copy)]
enum Formation {
    Palisade(f32),
    Basalt,
    Beach,
    Reef,
    Forest,
}

// MN_R11.layout.json is one chart of 32px blocks. The inland outcrops
// use complete basalt blocks. On the islands only the individual WALL
// quadrants of a cliff are available, never the walking shelf between them.
fn formation(block: [i32; 2], id: u16) -> Option<Formation> {
    match (block, id) {
        ([8, 23], 0x0a) => Some(Formation::Palisade(3.1)),
        ([9, 23], 0x0a) => Some(Formation::Palisade(4.4)),
        ([10, 23], 0x0a) => Some(Formation::Palisade(3.7)),
        ([21, 16] | [23, 17] | [24, 14], 0x0a) => Some(Formation::Beach),
        ([20, 25..=27] | [21, 26] | [22, 25] | [16..=17, 83], 0x0a) => {
            Some(Formation::Basalt)
        }
        ([38..=40, 44..=46] | [42..=44, 76..=78], 0x68..=0x72) => Some(Formation::Reef),
        (_, 0x68..=0x6d | 0x72) => Some(Formation::Forest),
        _ => None,
    }
}

/// Replace loose stones at a complete, blocked mineral seat after the
/// mountain and terrace passes have resolved its actual elevation.
pub(super) fn place(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
    i: usize,
    seat: Seat,
) -> bool {
    let tile = cells[i];
    let map = frame.scenery_map_at(tile.column, tile.row);
    if minnesota::chunk(map) != Some("MnR11") {
        return false;
    }
    let local = frame.scenery_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    let chart = local + Vec2::from_array(habitat::origin(map)).as_ivec2();
    let id = tile.source.metatile_id;
    let Some(site) = formation((chart / 4).to_array(), id) else {
        return false;
    };
    let radius = if matches!(site, Formation::Reef | Formation::Forest) { 1 } else { 2 };
    let (x, z) = (i % grid.width, i / grid.width);
    if x < radius || z < radius || x + radius > grid.width || z + radius > grid.height {
        return false;
    }
    let size = (radius * 2) as i32;
    if chart.x.rem_euclid(size) != radius as i32 || chart.y.rem_euclid(size) != radius as i32 {
        return false;
    }
    for row in z - radius..z + radius {
        for col in x - radius..x + radius {
            let j = row * grid.width + col;
            let t = cells[j];
            let s = &t.source;
            let cell = IVec2::new(t.column as i32, t.row as i32);
            let at = frame.scenery_grid_origin_at(t.column, t.row) + cell;
            if t.priority
                || frame.scenery_map_at(t.column, t.row) != map
                || s.tileset_id.as_ref() != "johto"
                || s.metatile_id != id
                || [s.subtile_column, s.subtile_row] != at.to_array().map(|a| a.rem_euclid(4) as u8)
                || (id != 0x0a && !iron_shelves::blocked_wall(s))
                || !matches!(mesh.authored_cells[j], None | Some("dungeon:connected-rock-terrain"))
                || !outdoor_mountains::permanent(s, shapes[j])
                || outdoor_mountains::walking_surface(frame, UVec2::new(t.column, t.row))
            {
                return false;
            }
        }
    }
    let unit = grid.tile_width.min(grid.tile_height);
    let span = (radius as f32 - seat.offset - 0.04) * unit;
    let snow = minnesota::frame_snow_cover(frame, map, local.as_vec2().to_array());
    let age = lattice(chart.x, chart.y);
    let (height, mineral) = match site {
        Formation::Palisade(h) => (h, Vec3::new(0.36, 0.144, 0.105)),
        Formation::Basalt => (0.77 + age * 0.95, Vec3::new(0.102, 0.121, 0.154)),
        Formation::Beach => (0.24 + age * 0.23, Vec3::new(0.209, 0.178, 0.175)),
        Formation::Reef => (0.43 + age * 1.53, Vec3::new(0.19, 0.169, 0.185)),
        Formation::Forest => {
            // A pair of blocked rows can carry a projecting rib. The
            // woodland has to touch its edge, not just a diagonal corner.
            let trees = |dx, dz| {
                let (Some(a), Some(b)) = (x.checked_add_signed(dx), z.checked_add_signed(dz)) else {
                    return false;
                };
                if a >= grid.width || b >= grid.height {
                    return false;
                }
                let j = b * grid.width + a;
                talus::grove(cells[j], shapes[j], mesh.authored_cells[j])
            };
            if ![-1, 0].into_iter().any(|d| {
                trees(-2, d) || trees(1, d) || trees(d, -2) || trees(d, 1)
            }) {
                return false;
            }
            return forest_edge(mesh, seat, chart, span, age, snow);
        }
    };
    // The broken fins share one strike. Shorter buttresses step down the
    // lake face. Their buried skirts meet the slope beneath the whole foot.
    let first = mesh.solid.positions.len();
    for (index, [dx, dz, width, depth, lift]) in [
        [-0.53, -0.19, 0.43, 0.62, 0.79],
        [0.08, -0.17, 0.46, 0.75, 1.],
        [0.64, 0.05, 0.33, 0.65, 0.59],
        [-0.25, 0.53, 0.53, 0.43, 0.36],
    ]
    .into_iter()
    .enumerate()
    {
        let grain = lattice(chart.x + index as i32, chart.y - 13);
        let root = seat.point + Vec3::new(dx, 0., dz) * span;
        let reach = Vec3::new(width * span, lift * height * unit, depth * span);
        let color = mineral.lerp(Vec3::new(0.29, 0.29, 0.32), grain * 0.66);
        column(&mut mesh.solid, root, reach, span, color, grain, snow);
        if matches!(site, Formation::Beach) {
            let top = root + Vec3::Y * reach.y;
            let pink = Vec3::new(0.54, 0.269, 0.191);
            let gray = Vec3::new(0.235, 0.27, 0.32);
            for (offset, size, tint) in [(-0.39, 0.28, pink), (0.16, 0.38, gray), (0.48, 0.21, pink)] {
                let center = top + reach * Vec3::new(offset, -0.036, offset * 0.39);
                let paint = tint.lerp(Vec3::new(0.83, 0.89, 0.95), snow * 0.82);
                pebble(&mut mesh.solid, center, size * reach.x, grain * 5., paint);
            }
        }
    }
    let range = first..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range);
    true
}

// Short broken ribs emerge from the folded cap along the tree line.
// Bury them against the measured slope and reserve the wider gaps for
// bunchberry and fern. Both fit within the same blocked plot.
fn forest_edge(
    mesh: &mut TerrainMeshData,
    seat: Seat,
    chart: IVec2,
    span: f32,
    age: f32,
    snow: f32,
) -> bool {
    let drift = lattice(chart.y + 13, chart.x - 47);
    if age < 0.31 {
        let shade = if drift > 0.48 { Habitat::Pine } else { Habitat::Superior };
        crevice_plant(&mut mesh.solid, shade, seat.point, seat.up, span * 0.87, drift, snow);
        return true;
    }
    let Some(piece) = specimen(Habitat::Superior, age < 0.60) else { return false };
    let width = (0.49 + age * 0.34) * span / piece.radius();
    let scale = Vec3::new(width, width * (0.52 + drift * 0.41), width * 0.83);
    let root = seat.point - Vec3::Y * (width * 0.17);
    let up = Vec3::Y.lerp(seat.up, 0.55).normalize_or_zero();
    let turn = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(0.43 + drift * 1.9);
    let first = mesh.solid.positions.len();
    piece.append(&mut mesh.solid, root, scale, turn, |p, n, rgb, _| {
        let height = p.dot(up) / scale.y;
        let color = pigment(rgb, n, height, snow);
        (color, ATLAS_STONE_UV)
    });
    let range = first..mesh.solid.positions.len();
    mesh.solid.cutaway_ranges.push(range.clone());
    mesh.depth_coverage_solid_ranges.push(range);
    true
}

// Tilt the cap and the iron-stained joint together. The bottom course is
// wider and darker in the crevices between adjacent columns.
fn column(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    reach: Vec3,
    span: f32,
    mineral: Vec3,
    grain: f32,
    snow: f32,
) {
    let rim = [[-0.91, -0.37], [-0.44, -1.], [0.83, -0.74], [1., 0.49], [0.36, 1.], [-1., 0.73]];
    let ring = |height: f32, width: f32| {
        rim.map(|[x, z]| {
            let dip = reach.y * (0.12 * x * (grain - 0.47) - 0.087 * z);
            root + Vec3::new(reach.x * x * width, height + dip, reach.z * z * width)
        })
    };
    let mut low = ring(-1.63 * span, 1.);
    let seam = 0.37 + grain * 0.26;
    for (h, width, shade) in [
        (seam, 0.93, mineral * 0.65),
        (seam + 0.06, 0.88, mineral * 1.21 + Vec3::new(0.061, 0.037, 0.013)),
        (0.91, 0.87, mineral),
        (1., 0.74, mineral * 1.25),
    ] {
        let high = ring(reach.y * h, width);
        for i in 0..6 {
            let j = (i + 1) % 6;
            let face = [low[i], high[i], high[j], low[j]];
            let normal = (face[1] - face[0]).cross(face[2] - face[0]).normalize_or_zero();
            let side = shade * [0.74, 0.84, 1.03, 0.93, 1.09, 0.82][i];
            append_quad_colors(
                mesh,
                face.map(|p| p.to_array()),
                normal.to_array(),
                [ATLAS_STONE_UV; 4],
                [0.69, 1., 1., 0.69].map(|v| (side * v).extend(1.).to_array()),
            );
        }
        low = high;
    }
    let cap = (mineral * 1.39).lerp(Vec3::new(0.8, 0.88, 0.95), snow);
    for indices in [[0, 5, 4, 3], [0, 3, 2, 1]] {
        let face = indices.map(|i| low[i]);
        let normal = (face[1] - face[0]).cross(face[2] - face[0]).normalize_or_zero();
        append_quad_colors(
            mesh,
            face.map(|p| p.to_array()),
            normal.to_array(),
            [ATLAS_STONE_UV; 4],
            [cap.extend(1.).to_array(); 4],
        );
    }
}
