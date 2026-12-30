//! North Shore water panels use the same Loobit and Rillbow as the field
//! and aquarium. They leave the pool, its collision and encounters intact.

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame, north_shore_water};

use super::shore_ecology::ROOTED_WATER_UV;
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad};
use crate::profile::CellShape;
use crate::regional_mesh::residents;

pub(crate) fn source(s: &VisualTileSource) -> bool {
    s.tileset_id.as_ref() == north_shore_water::SHEET
        && north_shore_water::mark(s.metatile_id, s.subtile_column, s.subtile_row)
            == Some(s.tile_index)
}

const SILVER: [f32; 4] = [0.75, 0.88, 0.88, 1.];

struct Pool<'a> {
    out: &'a mut SurfaceMeshData,
    base: Vec3,
    unit: f32,
    phase: f32,
}

impl Pool<'_> {
    fn wake(&mut self, x: f32, scale: f32) {
        for (r, color) in [(0.53, [0.175, 0.54, 0.68, 1.]), (0.78, SILVER)] {
            let arc = |i: usize, radius: f32| {
                let a = i as f32 * TAU / 32. + r * 0.8;
                let p = Vec3::new(x + a.cos() * radius * scale, 0.015, a.sin() * radius * 0.65 * scale);
                (self.base + p * self.unit).to_array()
            };
            for i in 0..32 {
                if matches!(i, 0..=3 | 9 | 16..=18 | 24..=25) {
                    continue;
                }
                let edge = r + 0.02 + 0.017 * (i as f32 * 0.43).sin();
                let points = [arc(i, r), arc(i + 1, r), arc(i + 1, edge), arc(i, edge)];
                append_quad(self.out, points, Vec3::Y.to_array(), [[ROOTED_WATER_UV, self.phase]; 4], color);
            }
        }
    }

    fn paddle(&mut self) {
        self.wake(-0.11, 1.15);
        let first = self.out.positions.len();
        residents::paddling_loobit(self.out, self.base, self.unit);
        self.out.uvs[first..].fill([ROOTED_WATER_UV, self.phase]);
    }

    fn leap(&mut self, offset: i32) {
        self.wake(-0.28, 1.07);
        let first = self.out.positions.len();
        residents::leaping_rillbow(self.out, self.base, self.unit);
        // Store a lever about the center of mass in visual cells. Five
        // phase bits and two signed offsets fit exactly in one f32.
        let encode = |v: f32| (v * 256. + 256.).round().clamp(0., 511.) as u32;
        for i in first..self.out.positions.len() {
            let p = (Vec3::from_array(self.out.positions[i]) - self.base) / self.unit;
            let lever = encode(p.x) | (encode(p.y - 0.42) << 9) | ((offset as u32) << 18);
            self.out.uvs[i] = [ROOTED_WATER_UV, -16. - lever as f32];
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if s.subtile_row != 1 || !source(s) {
            continue;
        }
        let Some((left, width, art)) = north_shore_water::drawing(s.metatile_id) else {
            continue;
        };
        let (col, row) = (i % grid.width, i / grid.width);
        let w = width as usize;
        if s.subtile_column != left || col + w > grid.width || row + art.len() / w > grid.height {
            continue;
        }
        let map = frame.scenery_map_at(tile.column, tile.row);
        let complete = art.iter().enumerate().all(|(n, &glyph)| {
            let j = i + n / w * grid.width + n % w;
            let t = cells[j];
            !t.priority
                && mesh.authored_cells[j].is_none()
                && shapes[j] == CellShape::Water
                && frame.scenery_map_at(t.column, t.row) == map
                && t.source.metatile_id == s.metatile_id
                && source(&t.source)
                && t.source.tile_index == glyph
        });
        if !complete || !crate::minnesota::outdoors(map) {
            continue;
        }
        let (west, _, north, _) = grid.bounds(col, row);
        let y = mesh.footing_heights[i] + CellShape::Water.surface_height(grid.tile_height);
        let local = frame.scenery_grid_origin_at(tile.column, tile.row);
        let offset = (local.x + col as i32 + 3 * (local.y + row as i32)).rem_euclid(23);
        let mut pool = Pool {
            out: &mut mesh.solid,
            base: Vec3::new(
                west + w as f32 * 0.5 * grid.tile_width, y,
                north + (art.len() / w) as f32 * 0.5 * grid.tile_height,
            ),
            unit: grid.tile_height,
            phase: -1. - offset as f32 * TAU / 23.,
        };
        match s.metatile_id {
            0xb7 => pool.leap(offset),
            0x9a => pool.paddle(),
            0x98 => {
                pool.unit *= 0.64;
                pool.paddle();
            }
            _ => pool.wake(0., 0.74),
        }
    }
}
