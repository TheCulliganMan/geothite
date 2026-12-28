//! Minnesota floor inlays and water markings, fitted after terrain and water settle.

use bevy::color::ColorToComponents;
use bevy::prelude::{Color, IVec2, Vec2, Vec3};
use crystal_render_api::minnesota_places::{self, Print};
use crystal_render_api::{VisualSourceRegion, VisualTile, VisualWorldFrame};

use super::terraces::Field;
use super::{GridGeometry, SOURCE_TILE_PIXELS, SurfaceMeshData, TerrainMeshData};
use crate::profile::{CellShape, SOURCE_TILE_HEIGHT, WATER_HEIGHT};

#[path = "mankato_prints.rs"]
mod mankato_prints;
#[path = "prairie_thistle.rs"]
mod prairie_thistle;
#[path = "room_fittings.rs"]
mod room_fittings;

const CELL: i32 = SOURCE_TILE_PIXELS as i32;
// Measured in source pixels. Leave the support used by actors untouched.
const INK_LIFT: f32 = 0.045;

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    room_fittings::append(&mut mesh.solid, frame, cells, shapes, grid);
    let field = (!frame.jump_ledges.is_empty() || frame.terrace_datum.is_some()).then(|| {
        Field::with_source(
            &frame.jump_ledges,
            grid,
            frame.grid_origin.to_array(),
            cells,
        )
        .with_datum(frame.terrace_datum.as_deref())
    });
    let surface = Surface {
        frame,
        grid,
        field,
        shapes,
        heights: &mesh.footing_heights,
    };
    if frame.source_regions.is_empty() {
        minnesota_places::draw(&frame.map_id, &mut |print| {
            if !mankato_prints::append(&surface, &mut mesh.solid, cells, None, print)
                && !prairie_thistle::append(&surface,&mut mesh.solid,cells,None,print) {
                surface.paint(&mut mesh.solid, None, print);
            }
        });
        return;
    }
    for region in frame.source_regions.iter() {
        let start = region.origin - frame.grid_origin;
        if start.cmpge(frame.grid_size.as_ivec2()).any()
            || (start + region.size.as_ivec2()).cmple(IVec2::ZERO).any()
        {
            continue;
        }
        minnesota_places::draw(&region.map_id, &mut |print| {
            if !mankato_prints::append(&surface, &mut mesh.solid, cells, Some(region), print)
                && !prairie_thistle::append(&surface,&mut mesh.solid,cells,Some(region),print) {
                surface.paint(&mut mesh.solid, Some(region), print);
            }
        });
    }
}

struct Surface<'a> {
    frame: &'a VisualWorldFrame,
    grid: &'a GridGeometry,
    field: Option<Field<'a>>,
    shapes: &'a [CellShape],
    heights: &'a [f32],
}

impl Surface<'_> {
    fn paint(&self, out: &mut SurfaceMeshData, region: Option<&VisualSourceRegion>, print: Print) {
        // Source regions are positioned in 8px cells. Runs already contain the
        // 16px anchor, so translation only depends on the owning map and crop.
        let origin = region.map_or(IVec2::ZERO, |r| r.origin);
        let crop = (self.frame.grid_origin - origin) * CELL;
        let mut limit = crop + self.frame.grid_size.as_ivec2() * CELL;
        if let Some(region) = region {
            limit = limit.min(region.size.as_ivec2() * CELL);
        } else if let Some(size) = self.frame.source_map_size_core_tiles {
            limit = limit.min(size.as_ivec2() * (2 * CELL));
        }
        let start = IVec2::new(print.x, print.y) * (2 * CELL);
        let size = IVec2::new(
            print.art.first().map_or(0, |row| row.len()) as i32,
            print.art.len() as i32,
        );
        if start.cmpge(limit).any() || (start + size).cmple(crop).any() {
            return;
        }
        let inks = print
            .inks
            .map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
        print.runs(|left, right, row, ink| {
            if row < crop.y.max(0) || row >= limit.y {
                return;
            }
            let y = row - crop.y;
            let mut x = left.max(crop.x).max(0) - crop.x;
            let end = right.min(limit.x) - crop.x;
            while x < end {
                let col = x / CELL;
                let next = end.min((col + 1) * CELL);
                if self.frame.source_region_at(col as u32, (y / CELL) as u32) == region {
                    let i = (y / CELL) as usize * self.grid.width + col as usize;
                    self.strip(out, i, x % CELL, next - col * CELL, y % CELL, inks[ink]);
                }
                x = next;
            }
        });
    }

    fn strip(
        &self,
        out: &mut SurfaceMeshData,
        i: usize,
        left: i32,
        right: i32,
        row: i32,
        ink: [f32; 4],
    ) {
        let g = self.grid;
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        let unit = g.tile_height / SOURCE_TILE_HEIGHT;
        let shape = self.shapes[i];
        let water = matches!(
            shape,
            CellShape::Water
                | CellShape::PlaneAt {
                    height: WATER_HEIGHT
                }
        );
        // The moving Superior surface and moored boats supply their own
        // whitecaps and wakes. Keep the LCD ink on the classic map and all
        // dry-land inlays, including the compass on the keeper's approach.
        if water
            && super::atlas_harbor::superior(
                self.frame
                    .source_map_at((i % g.width) as u32, (i / g.width) as u32),
            )
        {
            return;
        }
        // Outdoor water fitting lowers the support and the liquid together.
        // The liquid remains half a source pixel below the actor contact.
        let surface = self.heights[i] + if water { unit * WATER_HEIGHT } else { 0. };
        let base = surface + unit * INK_LIFT;
        let grade = self.field.as_ref().filter(|_| !water);
        let center = Vec2::new((w + e) * 0.5, (n + s) * 0.5);
        let middle = grade.map_or(0., |f| f.height(center));
        let point = |x: i32, y: i32| {
            let u = x as f32 / SOURCE_TILE_HEIGHT;
            let v = y as f32 / SOURCE_TILE_HEIGHT;
            let p = Vec2::new(w + u * g.tile_width, n + v * g.tile_height);
            let ramp = match shape {
                CellShape::RampNorth {
                    north_height,
                    south_height,
                } => (v - 0.5) * (south_height - north_height),
                CellShape::RampEast {
                    west_height,
                    east_height,
                } => (u - 0.5) * (east_height - west_height),
                _ => 0.,
            };
            // Sample just inside the owning side of a discontinuous ledge.
            let rise = grade.map_or(0., |f| f.height(p.lerp(center, 0.0002)) - middle);
            Vec3::new(p.x, base + unit * ramp + rise, p.y)
        };
        let mut face = |a, b| {
            let corners = [
                point(a, row),
                point(a, row + 1),
                point(b, row + 1),
                point(b, row),
            ];
            let normal = (corners[2] - corners[0])
                .cross(corners[3] - corners[1])
                .normalize();
            super::append_solid_quad(out, corners.map(|p| p.to_array()), normal.to_array(), ink);
        };
        // The terrace field interpolates on two triangles per cell, split NW
        // to SE. Isolate the crossing pixel so its own diagonal coincides.
        if grade.is_some() && left <= row && row < right {
            if left < row {
                face(left, row);
            }
            face(row, row + 1);
            if row + 1 < right {
                face(row + 1, right);
            }
        } else {
            face(left, right);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::{VisualSourceRegion, VisualTerraceDatum, minnesota_places};

    use super::{
        CellShape, Field, GridGeometry, INK_LIFT, Print, Surface, SurfaceMeshData, TerrainMeshData,
    };
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::profile::JUMP_LEDGE_HEIGHT;

    const GRID: GridGeometry = GridGeometry {
        width: 3,
        height: 1,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };

    #[test]
    fn bedroom_floor_covers_the_authored_ink_without_changing_support() {
        let grid = GridGeometry {
            width: 16,
            height: 12,
            ..GRID
        };
        let count = grid.width * grid.height;
        let mut view = frame(16, 12, vec![source_with_tile(1, 0, 0, 5); count]);
        view.map_id = "MnWinonaHome2F".into();
        view.source_map_size_core_tiles = Some(UVec2::new(8, 6));
        let mut mesh = TerrainMeshData {
            footing_heights: vec![2.; count],
            ..Default::default()
        };
        let mut pixels = 0;
        minnesota_places::draw(&view.map_id, &mut |print| {
            print.runs(|left, right, _, _| pixels += right - left);
        });
        let cells = view.tiles.iter().collect::<Vec<_>>();
        super::append(
            &mut mesh,
            &view,
            &cells,
            &vec![CellShape::Flat; count],
            &grid,
        );
        let area: f32 = mesh
            .solid
            .positions
            .chunks_exact(4)
            .map(|p| (p[2][0] - p[0][0]) * (p[2][2] - p[0][2]))
            .sum();
        assert!(pixels > 0);
        assert_eq!(area, pixels as f32);
        assert_eq!(mesh.footing_heights, vec![2.; count]);
        assert!(mesh.solid.positions.iter().all(|p| p[1] == 2. + INK_LIFT));
    }

    #[test]
    fn superior_separates_the_live_water_from_the_printed_approach() {
        let mut view = frame(3, 1, vec![source_with_tile(0x35, 0, 0, 0x14); 3]);
        view.map_id = "MnGrandMarais".into();
        let surface = Surface {
            frame: &view,
            grid: &GRID,
            field: None,
            shapes: &[CellShape::Water, CellShape::Flat, CellShape::Water],
            heights: &[-1.5, 0., -1.5],
        };
        let mut out = SurfaceMeshData::default();
        for i in 0..3 {
            surface.strip(&mut out, i, 0, 8, 0, [1.; 4]);
        }
        assert_eq!(out.quad_count(), 1);
        assert_eq!(out.positions[0], [8., INK_LIFT, 0.]);
    }

    #[test]
    fn connection_only_paints_the_owned_water_cell_at_its_recessed_height() {
        let mut view = frame(3, 1, vec![source_with_tile(0x35, 0, 0, 0x14); 3]);
        view.grid_origin = IVec2::new(2, 0);
        view.source_regions = [
            VisualSourceRegion {
                map_id: view.map_id.clone(),
                origin: IVec2::ZERO,
                size: UVec2::new(3, 1),
            },
            VisualSourceRegion {
                map_id: "MnWinona".into(),
                origin: IVec2::new(2, 0),
                size: UVec2::new(2, 1),
            },
        ]
        .into();
        let surface = Surface {
            frame: &view,
            grid: &GRID,
            field: None,
            shapes: &[CellShape::Water; 3],
            heights: &[0., -1.5, 0.],
        };
        let mut out = SurfaceMeshData::default();
        let print = Print {
            x: 0,
            y: 0,
            art: &["111111112222222233333333"],
            inks: [[0; 3], [255; 3], [128, 0, 255], [0; 3]],
        };
        surface.paint(&mut out, view.source_regions.get(1), print);
        // The west cell belongs to the base map. The east one is border fill.
        assert_eq!(out.quad_count(), 1);
        assert_eq!(out.positions[0], [8., -2. + INK_LIFT, 0.]);
        assert_eq!(out.positions[2], [16., -2. + INK_LIFT, 1.]);
        assert!((out.colors[0][0] - 0.21586).abs() < 0.0001);
        assert_eq!(out.normals[0], [0., 1., 0.]);
    }

    #[test]
    fn cropped_row_tracks_both_triangles_of_the_terrace() {
        let mut view = frame(1, 1, vec![source_with_tile(1, 0, 0, 5)]);
        view.grid_origin = IVec2::new(3, 4);
        let datum = VisualTerraceDatum {
            origin: view.grid_origin,
            size: UVec2::ONE,
            levels: vec![[0., 0., 2., 0.]].into(),
            walkable_mineral: Default::default(),
            water_barriers: Default::default(),
            open_water: None,
        };
        let grid = GridGeometry { width: 1, ..GRID };
        let surface = Surface {
            frame: &view,
            grid: &grid,
            field: Some(
                Field::new(&[], &grid, view.grid_origin.to_array()).with_datum(Some(&datum)),
            ),
            shapes: &[CellShape::Flat],
            heights: &[JUMP_LEDGE_HEIGHT],
        };
        let mut out = SurfaceMeshData::default();
        surface.paint(
            &mut out,
            None,
            Print {
                x: 1,
                y: 2,
                art: &[
                    "................",
                    "................",
                    "................",
                    "0000000000000000",
                ],
                inks: [[255; 3]; 4],
            },
        );
        assert_eq!(out.quad_count(), 3);
        for &[x, y, z] in &out.positions {
            let ground = x.min(z) * JUMP_LEDGE_HEIGHT / 4.;
            assert!((y - ground - INK_LIFT).abs() < 0.005);
        }
        assert!(out.normals.iter().all(|n| n[1] > 0.));
    }
}
