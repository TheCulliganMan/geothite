//! The river line follows connected, solid 16px BUOY squares. A
//! missing quadrant, a public slip, or a reserved tile breaks the rope.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{FloatPose, float_posed};
use crate::mesh::{GridGeometry, TerrainMeshData, housewares};
use crate::model_storage::{include_model, pieces};

#[derive(Default)]
pub(super) struct Line {
    cells: BTreeSet<usize>,
    floats: Vec<(usize, Vec3, f32, [[f32; 2]; 2], FloatPose)>,
}

impl Line {
    pub(super) fn accepts(map: &str) -> bool {
        matches!(map, "MnMoorhead" | "MnStCloud" | "MnBemidji" | "MnDetroitLakes" | "MnMinneapolis")
    }

    pub(super) fn add(
        &mut self,
        index: usize,
        center: Vec3,
        radius: f32,
        paint: [[f32; 2]; 2],
        pose: FloatPose,
    ) {
        self.cells.insert(index);
        self.floats.push((index, center, radius, paint, pose));
    }

    fn whole(&self, at: usize, cells: &[&VisualTile], g: &GridGeometry) -> bool {
        if at % g.width + 1 >= g.width || at / g.width + 1 >= g.height {
            return false;
        }
        let a = &cells[at].source;
        if a.subtile_column % 2 != 0 || a.subtile_row % 2 != 0 {
            return false;
        }
        for offset in [0, 1, g.width, g.width + 1] {
            let b = &cells[at + offset].source;
            if !self.cells.contains(&(at + offset))
                || a.metatile_id != b.metatile_id
                || a.tileset_id != b.tileset_id
                || b.subtile_column != a.subtile_column + (offset % g.width) as u8
                || b.subtile_row != a.subtile_row + (offset / g.width) as u8
            {
                return false;
            }
        }
        true
    }

    pub(super) fn append(
        &self,
        mesh: &mut TerrainMeshData,
        frame: &VisualWorldFrame,
        cells: &[&VisualTile],
        g: &GridGeometry,
    ) {
        if self.cells.is_empty() {
            return;
        }
        static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let kit = KIT.get_or_init(|| {
            let parts = pieces::read(include_model!("models/northstar_furnishings/swimline.glb"), 8_000)?;
            ["Line", "End", "Cork"].iter().all(|&k| parts.contains_key(k)).then_some(parts)
        });
        let unit = housewares::unit(g);
        let across = Quat::IDENTITY;
        let down = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        for &(i, center, radius, paint, pose) in &self.floats {
            let tile = cells[i];
            let a = i.checked_sub((tile.source.subtile_row % 2) as usize * g.width)
                .and_then(|j| j.checked_sub((tile.source.subtile_column % 2) as usize));
            let Some((parts, at)) = kit.as_ref().zip(a.filter(|&j| self.whole(j, cells, g))) else {
                float_posed(&mut mesh.textured, center, radius, g.tile_height, paint, pose);
                continue;
            };
            if at != i {
                continue;
            }
            let owner = frame.scenery_map_at(tile.column, tile.row);
            let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
            let x = i % g.width;
            let y = i / g.width;
            let neighbor = |dx, dy| {
                let Some(c) = x.checked_add_signed(dx) else { return false };
                let Some(r) = y.checked_add_signed(dy) else { return false };
                c < g.width && r < g.height && self.whole(r * g.width + c, cells, g)
                    && frame.scenery_map_at(c as u32, r as u32) == owner
                    && frame.scenery_grid_origin_at(c as u32, r as u32) == origin
            };
            let (west, east) = (neighbor(-2, 0), neighbor(2, 0));
            let (north, south) = (neighbor(0, -2), neighbor(0, 2));
            let (_, cx, _, cz) = g.bounds(x, y);
            let p = Vec3::new(cx, center.y, cz);
            // Emit each link once. Never draw through a gap in the course.
            for (connected, turn) in [(east, across), (south, down)] {
                if connected {
                    housewares::place(&mut mesh.solid, &parts["Line"], p, unit, turn, false);
                }
            }
            let u = (origin.x + x as i32).div_euclid(2);
            let v = (origin.y + y as i32).div_euclid(2);
            let vertical = north || south;
            let along = if vertical { v } else { u };
            if west != east || north != south || !(west || north) || along.rem_euclid(7) == 3 {
                housewares::place(&mut mesh.solid, &parts["End"], p, unit, across, false);
            } else {
                let turn = if vertical { down } else { across };
                housewares::place(&mut mesh.solid, &parts["Cork"], p, unit, turn, false);
            }
        }
    }
}
