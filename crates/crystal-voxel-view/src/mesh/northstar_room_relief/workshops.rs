//! One six-by-four plan per room places the tables, the backing shelves and the
//! walkable aisles in both views. Each model starts at its southwest corner.

use std::fmt::Write;
use std::sync::OnceLock;

use bevy::prelude::{Quat, Vec3};
use crystal_core::northstar::workshops::{self, BANK, WORKSHOPS};

use super::trade_walls::{paint, prop, station, turned};
use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, link, plans};
use crate::mesh::housewares::{self, Suite};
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
        if plan.map == "MnR01NelsonPress" && part == "East" && z == 4 {
            station(mesh, grid, plots, b'D', [x, z, width, depth], cider_casks);
            continue;
        }
        let Some(piece) = parts.get(part) else { continue };
        if link::group(mesh, grid, plots, b'D', [x, z, width, depth]).is_none() {
            continue;
        }
        let (west, _, _, south) = grid.bounds(plot.column, plot.row + depth * 2 - 1);
        let start = mesh.solid.positions.len();
        let anchor = Vec3::new(west, 0., south);
        housewares::place(&mut mesh.solid, piece, anchor, scale, Quat::IDENTITY, false);
        mesh.solid.cutaway_ranges.push(start..mesh.solid.positions.len());
        // These sideboards share an eight-pixel top. Keep the tools and
        // stock on that ledge with the working faces toward the aisle.
        if matches!(part, "West" | "East") && matches!(plan.map.as_str(), "MnR01NelsonPress" | "MnRochesterChimeRoom") {
            station(mesh, grid, plots, b'D', [x, z, width, depth], |k| {
                let (u, angle) = if part == "West" {
                    (4.5, std::f32::consts::FRAC_PI_2)
                } else {
                    (11.5, -std::f32::consts::FRAC_PI_2)
                };
                let mut ledge = |suite, name, d, scale| turned(k, suite, name, [u, 13.45, d], angle, scale);
                match (plan.map.as_str(), part, z) {
                    ("MnR01NelsonPress", "West", 2) => {
                        ledge(Suite::Pantry, "farmApples", 10., 0.73);
                        ledge(Suite::Pantry, "farmApples", 23., 0.68);
                    }
                    ("MnR01NelsonPress", "West", 4) => {
                        ledge(Suite::Stoneware, "pitcher", 10., 0.96);
                        ledge(Suite::Pantry, "farmCups", 23., 0.8);
                    }
                    ("MnR01NelsonPress", "East", 2) => {
                        for d in [6., 15., 24.] {
                            ledge(Suite::Stoneware, "bottle", d, 1.);
                        }
                    }
                    ("MnRochesterChimeRoom", "West", 4) => {
                        ledge(Suite::BenchTools, "gear", 10., 1.15);
                        ledge(Suite::BenchTools, "mallet", 23., 0.85);
                    }
                    ("MnRochesterChimeRoom", "East", 2) => {
                        ledge(Suite::Study, "clock", 12., 1.2);
                        ledge(Suite::Library, "stack", 24., 0.84);
                    }
                    ("MnRochesterChimeRoom", "East", 4) => {
                        ledge(Suite::Library, "ledger", 10., 0.8);
                        ledge(Suite::Stationery, "quill", 24., 1.03);
                    }
                    (_, "West", 6) => ledge(Suite::Stationery, "lanternShelf", 15., 1.),
                    _ => {}
                }
            });
        }
    }
}

fn cider_casks(k: &mut Kit<'_>) {
    let oak = [0.42, 0.135, 0.035];
    let ash = [0.68, 0.29, 0.064];
    let iron = [0.038, 0.059, 0.073];
    paint(k, |k| {
        for d in [8., 24.] {
            k.ring([8., d], &[
                (6.1, 0.12, iron), (6.4, 1.4, oak), (7.1, 5., iron), (7.2, 6., oak),
                (7.4, 9., ash), (7.2, 12., iron), (7., 13., oak), (6.4, 16., iron),
                (6.3, 17., ash), (5.6, 17., oak), (5.6, 16.6, ash), (0., 16.6, ash),
            ]);
            k.block([0.25, 1.6, 8., 10., d - 1., d + 1.], [0.93, 0.59, 0.09]);
        }
    });
    prop(k, Suite::Pantry, "farmApples", [8., 16.5, 8.], 0.91);
}
