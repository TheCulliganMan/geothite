//! The hearth and hutch are continuous runs of cabinets. A changed square
//! disqualifies its run without disturbing any other wall or the worktable.

use std::f32::consts::FRAC_PI_2;

use bevy::math::Quat;
use crystal_render_api::timber::{Farm, Quilt};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Fitting, GridGeometry, Model, Suite};

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Fitting> {
    let mut found = Vec::new();
    let Some(farm) = Farm::kitchen(&frame.map_id) else { return found };
    if cells.len() != grid.width * grid.height || cells.len() != reserved.len() {
        return found;
    }
    let corner = |x: i32, y: i32| -> Option<(usize, usize)> {
        let column = usize::try_from(x * 2 - frame.grid_origin.x).ok()?;
        let row = usize::try_from(y * 2 - frame.grid_origin.y).ok()?;
        Some((column, row))
    };
    let owns = |i: usize| {
        let s = &cells[i].source;
        let x = (i % grid.width) as i32 + frame.grid_origin.x;
        let y = (i / grid.width) as i32 + frame.grid_origin.y;
        i32::from(s.subtile_column) == x.rem_euclid(4)
            && i32::from(s.subtile_row) == y.rem_euclid(4)
            && farm.owns(&s.tileset_id, x, y, s.metatile_id)
    };
    let (x, y) = farm.boards();
    let Some((fc, fr)) = corner(x, y) else { return found };
    let floor = fr * grid.width + fc;
    if fc + 2 > grid.width || fr + 2 > grid.height
        || !(0..4).all(|i| owns(floor + i / 2 * grid.width + i % 2))
    {
        return found;
    }
    let mut set = |x, y, w: usize, h: usize, angle: f32, piece: Option<Model>| {
        let (Some((column, row)), Some(model)) = (corner(x, y), piece) else { return };
        if column + w * 2 > grid.width || row + h * 2 > grid.height {
            return;
        }
        let item = Fitting {
            model, column, row, floor, width: w * 2, height: h * 2,
            inset: h as f32 * 8., turn: Quat::from_rotation_y(angle),
            owner: "northstar/farm-kitchen",
        };
        if item.cells(grid.width).any(|i| reserved[i] || !owns(i)) {
            return;
        }
        for i in item.cells(grid.width) {
            reserved[i] = true;
        }
        found.push(item);
    };
    let kitchen = |name| Model::single(Suite::Homestead, name);
    let table = |name| Model::single(Suite::Farmtables, name);
    let east = i32::from(farm.size().0) * 2 - 1;
    set(east, 1, 1, 1, 0., table("Radio"));
    set(0, 2, 1, 3, FRAC_PI_2, kitchen("Hearth"));
    match farm {
        Farm::Nelson => {
            set(0, 5, 1, 2, FRAC_PI_2, kitchen("Kindling"));
            set(0, 7, 1, 1, 1.19, kitchen("Pail"));
            set(east, 2, 1, 3, -FRAC_PI_2, kitchen("Hutch"));
            set(east, 5, 1, 1, -FRAC_PI_2, kitchen("Lamplight"));
            set(east, 6, 1, 2, 0., Model::bed(Quilt::Rose));
            set(east, 8, 1, 1, -FRAC_PI_2, Model::single(Suite::Heirlooms, "Dower"));
            set(5, 5, 2, 2, 0., table("Harvest"));
        }
        Farm::Lind => {
            set(east, 2, 1, 2, 0., Model::bed(Quilt::Pine));
            set(east, 4, 1, 1, -FRAC_PI_2, Model::single(Suite::Heirlooms, "Dower"));
            set(3, 5, 2, 2, 0., table("SeedBench"));
        }
    }
    found
}
