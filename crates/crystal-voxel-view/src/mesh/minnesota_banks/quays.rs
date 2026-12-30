//! River masonry below the St. Cloud stone works, at the Minneapolis
//! boathouse and on the mill spillway. Follow the finished liquid level
//! without changing the block or the footing on either side.

use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, housewares};
use crate::minnesota;
use crate::model_storage::{include_model, pieces};
use crate::profile::CellShape;

fn stonework() -> &'static pieces::Collection {
    static PARTS: OnceLock<pieces::Collection> = OnceLock::new();
    PARTS.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/quays.glb"), 48_000)
            .expect("the river wall kit must contain dressed stone and winter caps")
    })
}

/// A four-cell course of dressed limestone on either side of St. Anthony.
/// Fit the same coping as the lower landing, using the actual heights of
/// the wet edge. Adjacent courses share the same level at their joint.
pub(super) fn spillway(
    solid: &mut SurfaceMeshData,
    heights: &[f32],
    edge: impl Fn(usize) -> bool,
    grid: &GridGeometry,
    start: usize,
    bank: isize,
    snow: bool,
) {
    if start / grid.width + 4 > grid.height || !(0..4).all(|row| edge(start + row * grid.width)) {
        return;
    }
    let unit = grid.tile_height;
    let water = CellShape::Water.surface_height(unit);
    let levels: [f32; 5] = std::array::from_fn(|row| {
        let i = start + row * grid.width;
        let above = i.checked_sub(grid.width).filter(|&j| edge(j));
        let below = (i < heights.len() && edge(i)).then_some(i);
        let a = above.unwrap_or(start);
        let b = below.unwrap_or(a);
        (heights[a] + heights[b]) * 0.5 + water
    });
    let (west, east, north, _) = grid.bounds(start % grid.width, start / grid.width);
    let (x, z, turn) = if bank < 0 {
        (west, north + 4. * unit, FRAC_PI_2)
    } else {
        (east, north, -FRAC_PI_2)
    };
    let first = solid.positions.len();
    let parts = stonework();
    let mut place = |name: &str| {
        housewares::place(
            solid,
            &parts[name],
            Vec3::new(x, -0.36 * unit, z),
            Vec3::new(unit / 8., 1.07 * unit / 16., 0.86 * grid.tile_width / 8.),
            Quat::from_rotation_y(turn),
            false,
        );
    };
    place("Limestone");
    if snow {
        place("Snow");
    }
    // Shear the course down the bank. Use the inverse transpose for its
    // normals so the coping catches light all the way down the incline.
    for (p, n) in solid.positions[first..].iter_mut().zip(&mut solid.normals[first..]) {
        let t = ((p[2] - north) / unit).clamp(0., 4.);
        let row = (t as usize).min(3);
        let rise = levels[row + 1] - levels[row];
        p[1] += levels[row] + rise * (t - row as f32);
        n[2] -= n[1] * rise / unit;
        *n = Vec3::from_array(*n).normalize_or_zero().to_array();
    }
}

struct Reach {
    town: &'static str,
    start: IVec2,
    length: usize,
    stone: &'static str,
}

const REACHES: [Reach; 3] = [
    Reach {
        town: "MnStCloud",
        start: IVec2::new(8, 32),
        length: 35,
        stone: "Granite",
    },
    Reach {
        town: "MnStCloud",
        start: IVec2::new(53, 32),
        length: 39,
        stone: "Granite",
    },
    Reach {
        town: "MnMinneapolis",
        start: IVec2::new(12, 76),
        length: 16,
        stone: "Limestone",
    },
];

impl Reach {
    fn spans(&self) -> impl Iterator<Item = (usize, usize)> {
        (0..self.length)
            .step_by(4)
            .map(|x| (x, (self.length - x).min(4)))
    }

    fn face(&self, frame: &VisualWorldFrame, t: &VisualTile, offset: usize, wet: bool) -> bool {
        let p = self.start + IVec2::new(offset as i32, i32::from(wet));
        let s = &t.source;
        frame.scenery_map_at(t.column, t.row) == self.town
            && frame.scenery_grid_origin_at(t.column, t.row)
                + IVec2::new(t.column as i32, t.row as i32) == p
            && matches!(s.tileset_id.as_ref(), "johto" | "johto_modern")
            && matches!(s.metatile_id, 0x54 | 0x55 | 0x76)
            && s.tile_index == (if wet { 0x14 } else { 0x4c })
            && i32::from(s.subtile_row) == p.y % 4
            && i32::from(s.subtile_column) == p.x % 4
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    grid: &GridGeometry,
) {
    for reach in REACHES {
        if frame.map_id.as_ref() != reach.town
            && !frame.source_regions.iter().any(|region| region.map_id.as_ref() == reach.town)
        {
            continue;
        }
        // Work from each visible stretch, including when the west end of a
        // reach is outside the view. The joint pattern stays fixed on pans.
        let mut offsets = vec![None; reach.length];
        for (index, tile) in cells.iter().enumerate() {
            if shapes[index] != CellShape::ShoreBand || index + grid.width >= cells.len() {
                continue;
            }
            let p = frame.scenery_grid_origin_at(tile.column, tile.row)
                + IVec2::new(tile.column as i32, tile.row as i32);
            let Ok(offset) = usize::try_from(p.x - reach.start.x) else {
                continue;
            };
            if offset >= reach.length || !reach.face(frame, tile, offset, false) {
                continue;
            }
            let wet = index + grid.width;
            if shapes[wet] == CellShape::Water
                && mesh.authored_cells[wet].is_none()
                && reach.face(frame, cells[wet], offset, true)
            {
                offsets[offset] = Some(index);
            }
        }
        for (offset, width) in reach.spans() {
            let Some(i) = offsets[offset] else { continue };
            // ShoreBand is sampled halfway down the bevel. Use the crest
            // one cell inland for the cap. St Cloud's contour moves by a
            // fraction of a pixel across a block, even beside level water.
            let Some(north) = i.checked_sub(grid.width) else { continue };
            let level = mesh.footing_heights[i + grid.width];
            let water = level + CellShape::Water.surface_height(grid.tile_height);
            let mut crest = mesh.footing_heights[north];
            if !(0..width).all(|x| {
                if offsets[offset + x] != Some(i + x)
                    || (mesh.footing_heights[i + x + grid.width] - level).abs() > 0.001
                    || (mesh.footing_heights[north + x] - mesh.footing_heights[north]).abs()
                        > 0.12 * grid.tile_height
                {
                    return false;
                }
                crest = crest.max(mesh.footing_heights[north + x]);
                true
            }) {
                continue;
            }
            // At the timber landing the planks are nearly flush with
            // the river. Expose one course and its cap below the planks.
            let height = (crest - water).max(0.29 * grid.tile_height);
            if height > 4. * grid.tile_height || crest < water {
                continue;
            }
            let water = crest - height;
            let (west, _, _, south) = grid.bounds(i % grid.width, i / grid.width);
            let scale = Vec3::new(
                width as f32 * grid.tile_width / 32.,
                height / 16.,
                grid.tile_height / 8.,
            );
            let parts = stonework();
            let mut place = |name: &str| {
                housewares::place(
                    &mut mesh.solid,
                    &parts[name],
                    Vec3::new(west, water, south),
                    scale,
                    Quat::IDENTITY,
                    false,
                );
            };
            place(reach.stone);
            if height > 0.84 * grid.tile_height {
                match offset / 4 % 6 {
                    0 | 4 => place("Mooring"),
                    2 => place("Spillway"),
                    _ => {}
                }
            }
            let p = reach.start + IVec2::new(offset as i32, 0);
            if minnesota::frame_snow_cover(frame, reach.town, p.as_vec2().to_array()) > 0.45 {
                place("Snow");
            }
        }
    }
}
