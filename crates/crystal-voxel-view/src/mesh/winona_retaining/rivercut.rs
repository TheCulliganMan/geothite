//! Late placement for the partly occupied limestone metatiles by the rail and water.
use bevy::math::{IVec2, Vec3};
use crystal_core::northstar::{winter_scenery, winona_retaining_sites};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::Bluff;
use crate::mesh::{GridGeometry, TerrainMeshData, append_solid_quad};
use crate::minnesota::frame_snow_cover;

const MAP: &str = "MnWinona";

#[derive(Clone, Copy)]
struct Course {
    bed: Bluff,
    width: usize,
    depth: usize,
}

impl Course {
    fn at(p: IVec2) -> Self {
        let (bed, width, depth) = match p.to_array() {
            [40, 5] => (Bluff::Rail, 8, 3),
            [50, 8] => (Bluff::Narrows, 2, 8),
            [61, 13] => (Bluff::Pool, 3, 10),
            [61, 37] => (Bluff::Cut, 3, 10),
            [48, 48] => (Bluff::Elbow, 4, 3),
            _ => return Self::chip(p),
        };
        Self { bed, width, depth }
    }

    fn chip(p: IVec2) -> Self {
        let bed = if (p.x + p.y) % 2 == 0 { Bluff::Chip } else { Bluff::Flake };
        Self { bed, width: 1, depth: 1 }
    }

    fn cells(self, i: usize, stride: usize) -> impl Iterator<Item = (usize, IVec2)> {
        (0..self.depth).flat_map(move |y| {
            let first = usize::from(matches!(self.bed, Bluff::Elbow) && y == 2);
            (first..self.width).map(move |x| {
                (i + y * stride + x, IVec2::new(x as i32, y as i32))
            })
        })
    }
}

fn position(frame: &VisualWorldFrame, tile: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32)
}

fn native(frame: &VisualWorldFrame, tile: &VisualTile, p: IVec2) -> bool {
    let s = &tile.source;
    frame.scenery_map_at(tile.column, tile.row) == MAP
        && s.tileset_id.as_ref() == winona_retaining_sites::BANK
        && position(frame, tile) == p
        && i32::from(s.subtile_column) == p.x.rem_euclid(4)
        && i32::from(s.subtile_row) == p.y.rem_euclid(4)
        && (winter_scenery::winona_retaining(
            s.metatile_id,
            usize::from(s.subtile_row),
            usize::from(s.subtile_column),
            s.tile_index,
        ) || winona_retaining_sites::canal_edge(
            MAP,
            &s.tileset_id,
            p.to_array(),
            s.metatile_id,
            [usize::from(s.subtile_column), usize::from(s.subtile_row)],
            s.tile_index,
        ) == Some(winona_retaining_sites::CanalEdge::Stone))
}

pub(in crate::mesh) fn append_courses(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    g: &GridGeometry,
    buildings: &mut [bool],
    scenery: &mut [bool],
) {
    for (i, tile) in tiles.iter().enumerate() {
        let free = |j: usize| {
            !buildings[j] && !scenery[j] && mesh.authored_cells[j].is_none()
        };
        if !free(i) || tile.source.tileset_id.as_ref() != winona_retaining_sites::BANK {
            continue;
        }
        let p = position(frame, tile);
        if !native(frame, tile, p) {
            continue;
        }
        let height = mesh.footing_heights[i];
        let (left, top) = (i % g.width, i / g.width);
        let mut course = Course::at(p);
        // At a cropped map edge seat just this broken stone on its own datum.
        if left + course.width > g.width
            || top + course.depth > g.height
            || !course.cells(i, g.width).all(|(j, offset)| {
                free(j) && mesh.footing_heights[j] == height && native(frame, tiles[j], p + offset)
            })
        {
            course = Course::chip(p);
        }
        if !course.bed.ready() {
            continue;
        }
        let snow = frame_snow_cover(frame, MAP, p.as_vec2().to_array()) >= 0.5;
        for (j, _) in course.cells(i, g.width) {
            let (w, e, n, s) = g.bounds(j % g.width, j / g.width);
            append_solid_quad(
                &mut mesh.solid,
                [[w, height, n], [w, height, s], [e, height, s], [e, height, n]],
                Vec3::Y.to_array(),
                if snow { [0.77, 0.85, 0.89, 1.] } else { [0.36, 0.28, 0.18, 1.] },
            );
            buildings[j] = true;
            scenery[j] = true;
            mesh.authored_cells[j] = Some("northstar/winona-retaining-course");
        }
        let (west, _, _, south) = g.bounds(left, top + course.depth - 1);
        course.bed.append(&mut mesh.solid, g, Vec3::new(west, height, south), snow);
    }
}
