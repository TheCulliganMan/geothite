//! Consecutive occupied tiles form one bench. Each bank owns both its
//! worktop and the adjacent plain floor used under the new furniture.

use bevy::math::Quat;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{Fitting, GridGeometry, Model, Suite};

struct Station {
    bank: &'static str,
    name: &'static str,
    // In 16px movement squares. A pair of ids spans a four-square run
    // on the lower half of the blocks. A single id occupies a full block.
    origin: [i32; 2],
    blocks: &'static [u16],
    boards: [i32; 2],
    floor: u16,
}

impl Station {
    fn at(map: &str) -> Option<Self> {
        Some(match map {
            "MnBoundaryWatersSurveyShelter" => Self {
                bank: "mn_echo_shelter",
                name: "Infirmary",
                origin: [2, 9],
                blocks: &[0x28, 0x29],
                boards: [6, 8],
                floor: 0x1d,
            },
            "MnBrainerdRangerStation" => Self {
                bank: "mn_echo_ranger",
                name: "TrailStores",
                origin: [2, 9],
                blocks: &[0x56, 0x57],
                boards: [6, 8],
                floor: 0x51,
            },
            "MnDuluthHarborWorkshop" => Self {
                bank: "mn_echo_harbor",
                name: "Weather",
                origin: [12, 6],
                blocks: &[0x50],
                boards: [10, 6],
                floor: 0x4f,
            },
            "MnGrandRapidsSurveyDepot" => Self {
                bank: "mn_echo_depot",
                name: "Archive",
                origin: [6, 4],
                blocks: &[0x45],
                boards: [4, 4],
                floor: 0x52,
            },
            _ => return None,
        })
    }
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Option<Fitting> {
    let station = Station::at(&frame.map_id)?;
    if cells.len() != g.width * g.height || cells.len() != reserved.len() {
        return None;
    }
    let corner = |[x, y]: [i32; 2]| -> Option<(usize, usize)> {
        let column = usize::try_from(2 * x - frame.grid_origin.x).ok()?;
        let row = usize::try_from(2 * y - frame.grid_origin.y).ok()?;
        Some((column, row))
    };
    let (column, row) = corner(station.origin)?;
    let (fx, fy) = corner(station.boards)?;
    let width = 4 * station.blocks.len();
    let height = if station.blocks.len() == 1 { 4 } else { 2 };
    if column + width > g.width || row + height > g.height || fx + 2 > g.width || fy + 2 > g.height {
        return None;
    }
    let native = |i: usize, id: u16| {
        let s = &cells[i].source;
        let x = frame.grid_origin.x + (i % g.width) as i32;
        let y = frame.grid_origin.y + (i / g.width) as i32;
        s.tileset_id.as_ref() == station.bank && s.metatile_id == id
            && i32::from(s.subtile_column) == x.rem_euclid(4)
            && i32::from(s.subtile_row) == y.rem_euclid(4)
    };
    let floor = fy * g.width + fx;
    if !(0..4).all(|i| native(floor + i / 2 * g.width + i % 2, station.floor)) {
        return None;
    }
    let item = Fitting {
        model: Model::single(Suite::Worktops, station.name)?,
        column,
        row,
        floor,
        width,
        height,
        inset: height as f32 * 4.,
        turn: Quat::IDENTITY,
        owner: "northstar/station",
    };
    if item.cells(g.width).any(|i| {
        let block = station.blocks[(i % g.width - column) / 4];
        reserved[i] || !native(i, block)
    }) {
        return None;
    }
    for i in item.cells(g.width) {
        reserved[i] = true;
    }
    Some(item)
}
