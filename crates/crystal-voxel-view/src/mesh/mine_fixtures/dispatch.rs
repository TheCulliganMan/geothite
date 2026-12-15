//! The dispatch office partition follows the live latch and its restored state.

use bevy::math::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{AMBER, IRON, Machine, Paint, RED, RIM, STEEL, block};
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    let origin = IVec2::new(12, 2) * 2 - frame.grid_origin;
    let (Ok(x), Ok(z)) = (usize::try_from(origin.x), usize::try_from(origin.y)) else {
        return;
    };
    // Verify the L-shaped run, including both repaint and base drawings.
    let panel = |dx: usize, dz: usize| block(cells, grid, "mn_northstar_holding", x + dx, z + dz);
    if !matches!(panel(0, 0), Some(0x40 | 0x47))
        || !matches!(panel(0, 4), Some(0x40 | 0x47))
        || !matches!(panel(0, 12), Some(0x42 | 0x49))
        || !matches!(panel(4, 12), Some(0x41 | 0x4a))
        || !matches!(panel(8, 12), Some(0x41 | 0x4a))
    {
        return;
    }
    let open = match panel(0, 8) {
        Some(0x38) => false,
        Some(5) => true,
        None if block(cells, grid, "underground", x, z + 8) == Some(5) => true,
        _ => return,
    };
    let (west, _, north, _) = grid.bounds(x, z + 8);
    let mut frame = Machine {
        out: &mut mesh.solid,
        center: Vec3::new(west, 0., north),
        scale: Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / SOURCE_TILE_HEIGHT,
    };
    // Positive Z points south. Leave the two full squares at (12,6) and
    // (12,7) unobstructed when the gate has retracted alongside the rear bars.
    for z in [-48., -16., 48.] {
        side_panel(&mut frame, 12., z, STEEL);
    }
    for z in [-62., -32., -2., 34., 56.] {
        frame.plate([12., 9., z], [3., 18., 3.], IRON);
        frame.plate([12., 18., z], [3.5, 1., 3.5], RIM);
    }
    // Keep the south rail below the waist so Ellis is visible as he leaves.
    for x in [14., 40., 66., 94.] {
        frame.plate([x, 4.7, 56.], [3., 9.4, 3.], IRON);
        frame.plate([x, 9.5, 56.], [3.2, 0.8, 3.2], RIM);
    }
    for i in 0..15 {
        frame.plate([19. + 5. * i as f32, 4.5, 56.], [1.15, 7., 1.3], STEEL);
    }
    frame.plate([54., 1., 56.], [82., 2., 2.5], IRON);
    frame.plate([54., 8., 56.], [82., 1.6, 2.5], STEEL);
    frame.plate([54., 8.9, 56.], [82., 0.4, 2.6], RIM);

    let slide = if open { -32. } else { 0. };
    side_panel(&mut frame, 8.5, slide + 16., IRON);
    for z in [slide + 1.5, slide + 30.5] {
        frame.plate([8.5, 8.4, z], [2.4, 16.8, 2.4], STEEL);
    }
    // The lever projects toward the approaching player's hand.
    let z = slide + 8.;
    frame.plate([7., 9., z], [3., 7., 7.], IRON);
    frame.plate([5.3, 9., z], [1., 5.4, 5.4], STEEL);
    let signal = if open { [0.13, 0.88, 0.52] } else { RED };
    frame.plate([6.5, 12.7, z], [2.5, 1., 4.], signal);
    let y = if open { 4.5 } else { 14. };
    frame.pipe([5., 9., z], [2., y, z], 1.7, RIM);
    frame.pipe([2., y, z - 4.], [2., y, z + 4.], 2.6, AMBER);
}

fn side_panel(frame: &mut Machine<'_>, x: f32, z: f32, paint: Paint) {
    for offset in [-12., -6., 0., 6., 12.] {
        frame.plate([x, 8., z + offset], [1.5, 14., 1.2], STEEL);
    }
    for y in [1., 15.5] {
        frame.plate([x, y, z], [2.3, 2., 32.], paint);
    }
    frame.plate([x, 16.6, z], [2.4, 0.5, 32.], RIM);
}
