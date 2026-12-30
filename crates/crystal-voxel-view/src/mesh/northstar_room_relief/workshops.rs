//! One six-by-four plan per room places the tables, the backing shelves and the
//! walkable aisles in both views. Each model starts at its southwest corner.

use std::fmt::Write;
use std::sync::OnceLock;

use bevy::prelude::{Quat, Vec3};
use crystal_core::northstar::workshops::{self, BANK, WORKSHOPS};

use super::{GridGeometry, Plan, Plot, TerrainMeshData, link, plans};
use crate::mesh::housewares;
use crate::model_storage::{Source, include_model, pieces};

struct Fittings {
    model: Source<'static>,
    floor: u8,
    parts: OnceLock<Option<pieces::Collection>>,
}

impl Fittings {
    const fn new(model: Source<'static>, floor: u8) -> Self {
        Self { model, floor, parts: OnceLock::new() }
    }
}

static BOTTLING: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/fizzroom.glb"), 5,
);
static LAMPS: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/flameroom.glb"), 2,
);
static FLOUR: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/dressingfloor.glb"), 0,
);
static RIGGING: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/splicebench.glb"), 1,
);
static CLOCK: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/goingtrain.glb"), 2,
);
static PRESS: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/ciderpress.glb"), 0,
);

static RETURNS: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/coatcheck.glb"), 1,
);
static SUPPER: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/tomatosoup.glb"), 0,
);
static PLAYER: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/pianoparlor.glb"), 2,
);
static MILLINER: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/millinery.glb"), 1,
);

static POTTERY: Fittings = Fittings::new(
    include_model!("models/northstar_furnishings/kilnroom.glb"), 2,
);

fn fittings(map: &str) -> Option<&'static Fittings> {
    Some(match map {
        "MnMinneapolisFoundDesk" => &RETURNS,
        "MnMinneapolisSupperHouse" => &SUPPER,
        "MnMinneapolisPianoFlat" => &PLAYER,
        "MnMinneapolisHatShop" => &MILLINER,
        "MnMinneapolisPottery" => &POTTERY,
        "MnMinneapolisSodaWorks" => &BOTTLING,
        "MnMinneapolisLampRepair" => &LAMPS,
        "MnMinneapolisFlourMill" => &FLOUR,
        "MnDuluthRiggingLoft" => &RIGGING,
        "MnRochesterChimeRoom" => &CLOCK,
        "MnR01NelsonPress" => &PRESS,
        _ => return None,
    })
}

pub(super) fn floor(map: &str, x: usize, z: usize) -> Option<u8> {
    // The two woven chevrons belong only on the exit row. Continue the
    // floor all the way to their edge, including the passive entry point.
    if (2..4).contains(&x) && z == 7 {
        return None;
    }
    fittings(map).map(|shop| shop.floor)
}

/// Collect the eight-pixel tiles admitted by the floor material pass. All
/// four quarters of every square must be intact, including at the frame edge.
pub(super) struct FloorInlay {
    layout: workshops::Inlay,
    covered: u64,
    southwest: (usize, usize),
}

impl FloorInlay {
    pub(super) fn for_room(map: &str) -> Option<Self> {
        Some(Self {
            layout: workshops::inlay(map)?,
            covered: 0,
            southwest: (0, 0),
        })
    }

    pub(super) fn cover(&mut self, sx: usize, sz: usize, col: usize, row: usize) {
        let Some(x) = sx.checked_sub(self.layout.x * 2) else { return };
        let Some(z) = sz.checked_sub(self.layout.y * 2) else { return };
        let width = self.layout.width * 2;
        let height = self.layout.height * 2;
        if x >= width || z >= height {
            return;
        }
        if x == 0 && z + 1 == height {
            self.southwest = (col, row);
        }
        self.covered |= 1 << (z * width + x);
    }

    pub(super) fn place(self, mesh: &mut TerrainMeshData, grid: &GridGeometry) {
        if self.covered.count_ones() as usize != self.layout.width * self.layout.height * 4 {
            return;
        }
        static INLAYS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
        let parts = INLAYS.get_or_init(|| {
            pieces::read(include_model!("models/northstar_furnishings/trade_inlays.glb"), 40_000)
        });
        let Some(piece) = parts.as_ref().and_then(|parts| parts.get(self.layout.name)) else {
            return;
        };
        let (west, _, _, south) = grid.bounds(self.southwest.0, self.southwest.1);
        housewares::place(
            &mut mesh.solid,
            piece,
            Vec3::new(west, 0., south),
            housewares::unit(grid),
            Quat::IDENTITY,
            false,
        );
    }
}

fn fixture(block: u16, x: usize, z: usize) -> bool {
    match block {
        0x04 => true,
        0x05 => z % 2 == 0,
        0x06 => x % 2 == 0,
        0x07 => x % 2 == 1,
        0x01 => x % 2 == 1 && z % 2 == 1,
        0x02 => x % 2 == 0 && z % 2 == 1,
        0x0c => x % 2 == 1 && z % 2 == 0,
        0x0d => x % 2 == 0 && z % 2 == 0,
        _ => false,
    }
}

pub(super) fn extend(all: &mut Vec<Plan>) {
    for shop in WORKSHOPS {
        let mut rows = Vec::with_capacity(8);
        for z in 0..8 {
            let mut row = String::with_capacity(36);
            for x in 0..12 {
                let block = shop.floor[z / 2 * 6 + x / 2];
                let role = if fixture(block, x, z) { 'D' } else { '.' };
                write!(row, "{block:02x}{role}").expect("writing a row into a String");
            }
            rows.push(row);
        }
        all.push(Plan {
            map: shop.room.to_owned(),
            bank: BANK.to_owned(),
            width: 12,
            height: 8,
            style: "workshop".to_owned(),
            rows,
        });
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, grid: &GridGeometry, plots: &[Plot]) {
    let Some(plan) = plots.first().map(|p| &plans()[p.plan]) else { return };
    let Some(shop) = fittings(&plan.map) else { return };
    let Some(parts) = shop.parts.get_or_init(|| pieces::read(shop.model, 350_000)) else {
        return;
    };
    let display_x = workshops::display(&plan.map).map(|(x, _)| usize::from(x));
    let scale = housewares::unit(grid);
    for plot in plots {
        let (x, z) = (plot.x, plot.z);
        let Some((block, b'D')) = plan.cell(x, z) else { continue };
        let (part, width, depth) = match block {
            0x04 if plan.map == "MnMinneapolisPianoFlat" && (x, z) == (6, 4) => ("Bench", 2, 2),
            0x04 if plan.map == "MnMinneapolisPianoFlat" && z == 0 && (6..10).contains(&x) => {
                if x != 6 {
                    continue;
                }
                ("Piano", 4, 2)
            }
            0x04 if plan.map == "MnMinneapolisSupperHouse" && z == 0 && x < 4 => {
                if x != 0 {
                    continue;
                }
                ("Kitchen", 4, 2)
            }
            0x04 if z == 0 && x >= 8 && plan.map == "MnMinneapolisPottery" => {
                if x != 8 {
                    continue;
                }
                ("Kiln", 4, 2)
            }
            0x04 if z == 0 && display_x == Some(x) => ("Display", 2, 2),
            0x04 if x % 2 == 0 && z == 0 => {
                (if x % 4 == 0 { "Stock" } else { "Tools" }, 2, 2)
            }
            0x05 if x % 2 == 0 => {
                // The sill spans the entire run. One skyline and one pair
                // of curtains, even in the broad three-bay rooms.
                if x > 0 && plan.cell(x - 1, z) == Some((0x05, b'D')) {
                    continue;
                }
                let width = (x..plan.width)
                    .take_while(|&u| plan.cell(u, z) == Some((0x05, b'D')))
                    .count();
                ("Window", width, 1)
            }
            0x06 if z % 2 == 0 => ("West", 1, 2),
            0x07 if z % 2 == 0 => ("East", 1, 2),
            0x01 if x == 3 && plan.map == "MnMinneapolisFoundDesk" => ("Umbrellas", 2, 2),
            0x01 if x == 1 && plan.map == "MnMinneapolisFlourMill" => ("Stone", 2, 2),
            0x01 if x == 7 && plan.map == "MnMinneapolisPottery" => ("Crack", 2, 2),
            0x01 => ("Bench", 2, 2),
            _ => continue,
        };
        let Some(piece) = parts.get(part) else { continue };
        if link::group(mesh, grid, plots, b'D', [x, z, width, depth]).is_none() {
            continue;
        }
        let (west, _, _, south) = grid.bounds(plot.column, plot.row + depth * 2 - 1);
        let start = mesh.solid.positions.len();
        let anchor = Vec3::new(west, 0., south);
        housewares::place(&mut mesh.solid, piece, anchor, scale, Quat::IDENTITY, false);
        mesh.solid.cutaway_ranges.push(start..mesh.solid.positions.len());
    }
}
