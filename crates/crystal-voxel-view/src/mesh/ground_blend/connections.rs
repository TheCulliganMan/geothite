//! Touching outdoor maps can have different soil, noise origins and snow.
//! On the common edge evaluate both drawings in their own map coordinates.
//! Never change the geometry, the material, or which map owns a cell.

use crystal_render_api::VisualWorldFrame;

use super::{GridGeometry, GroundBlend, GroundMaterial, Palette, ground_color_with_path_palette, same_ground};

const REACH: f32 = 6.0; // Three walking squares on each side.

#[derive(Clone)]
struct Side {
    origin: [i32; 2],
    palette: Palette,
}

#[derive(Clone)]
pub(super) struct Connection {
    axis: usize,
    line: f32,
    span: [f32; 2],
    sides: [Side; 2],
}

impl GroundBlend {
    pub(in super::super) fn connect(&mut self, frame: &VisualWorldFrame, grid: &GridGeometry) {
        if frame.source_regions.len() < 2 {
            return;
        }
        let regions = &frame.source_regions;
        for (i, a) in regions.iter().enumerate() {
            for b in &regions[i + 1..] {
                if same_ground(&a.map_id, &b.map_id) {
                    continue;
                }
                let (Some(pa), Some(pb)) = (
                    Palette::for_ground(&a.map_id, frame.snow_ground).filter(|p| p.regional),
                    Palette::for_ground(&b.map_id, frame.snow_ground).filter(|p| p.regional),
                ) else {
                    continue;
                };
                let left = a.origin - frame.grid_origin;
                let right = b.origin - frame.grid_origin;
                let low = left.max(right);
                let high = (left + a.size.as_ivec2()).min(right + b.size.as_ivec2());
                let axis = match (high - low).to_array() {
                    [0, h] if h > 0 => 0,
                    [w, 0] if w > 0 => 1,
                    _ => continue,
                };
                let along = 1 - axis;
                let extent = [grid.width as f32, grid.height as f32];
                let line = low[axis] as f32;
                let span = [low[along] as f32, high[along] as f32];
                if line < -REACH || line > extent[axis] + REACH
                    || span[0] >= extent[along] || span[1] <= 0.
                {
                    continue;
                }
                self.connections.push(Connection {
                    axis,
                    line,
                    span,
                    sides: [
                        Side { origin: (-left).to_array(), palette: pa },
                        Side { origin: (-right).to_array(), palette: pb },
                    ],
                });
            }
        }
    }

    pub(in super::super) fn soften_connection(
        &self,
        point: [f32; 3],
        grid: &GridGeometry,
        origin: [i32; 2],
        material: GroundMaterial,
        color: &mut [f32; 4],
    ) {
        if self.connections.is_empty() {
            return;
        }
        let cell = [
            (point[0] - grid.origin_x) / grid.tile_width,
            (point[2] - grid.origin_z) / grid.tile_height,
        ];
        let mut nearest = None;
        let mut distance = REACH;
        for edge in &self.connections {
            let across = (cell[edge.axis] - edge.line).abs();
            if across >= distance {
                continue;
            }
            let along = cell[1 - edge.axis];
            if !(edge.span[0]..=edge.span[1]).contains(&along) {
                continue;
            }
            let [a, b] = &edge.sides;
            let opposite = if a.origin == origin {
                b
            } else if b.origin == origin {
                a
            } else {
                continue;
            };
            // Brick and cut stone keep their own crisp, paved threshold.
            if material == GroundMaterial::Path && !(a.palette.gravel() && b.palette.gravel()) {
                continue;
            }
            distance = across;
            nearest = Some(opposite);
        }
        let Some(other) = nearest else { return };
        let local = [
            point[0] - grid.origin_x + other.origin[0] as f32 * grid.tile_width,
            point[1],
            point[2] - grid.origin_z + other.origin[1] as f32 * grid.tile_height,
        ];
        let palette = Some(other.palette);
        let neighbor = self.color_with_path_palette(point, grid, other.origin, palette)
            .unwrap_or_else(|| ground_color_with_path_palette(material, local, grid, palette));
        // Half of each pigment exactly at the handoff. The slope reaches
        // zero where the surface returns to the unmodified local palette.
        let t = distance / REACH;
        let weight = 0.5 - t * (0.75 - t * t * 0.25);
        for k in 0..3 {
            color[k] += (neighbor[k] - color[k]) * weight;
        }
    }
}
