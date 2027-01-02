//! Large outdoor details use the same clock, edge clipping and battle copy as
//! occupied buildings. Their footprints are checked in the street plan.

mod camp;
mod clock_tower;
mod harbor;
mod logging;
mod midway;
mod outcrops;
mod sugar_loaf;
mod river;
mod windpump;
mod farm;
mod headwaters;
mod northern;
mod ore_carrier;

use super::super::Street;
use super::{
    BERRY, BRICK, CEDAR, CLAY, COPPER, IVORY, Ink, Kind, LAKE, LINE, PAVING, PINE, PLUM, Plot,
    Ramp, SLATE, STONE, Sprite,
};

// Keep the roof colors of clinics, markets and other service signs uniform.
// Houses echo the building materials of their own part of town.
pub(super) fn district(map: &str, plot: Plot, roof: &mut Ramp, wall: &mut Ramp) {
    if !matches!(plot.kind, Kind::House | Kind::Lodge | Kind::Hall | Kind::Inn) {
        return;
    }
    let accent = plot.seed % 3;
    (*roof, *wall) = match map {
        "MnWinona" if plot.kind == Kind::House => (BERRY, IVORY),
        "MnMinneapolis" if plot.x < 64 => ([SLATE, CLAY, COPPER][accent], BRICK),
        "MnMinneapolis" => ([PINE, COPPER, PLUM][accent], [IVORY, STONE, BRICK][accent]),
        "MnDuluth" if plot.y < 80 => ([CLAY, SLATE, BERRY][accent], [STONE, BRICK, IVORY][accent]),
        "MnDuluth" => ([COPPER, LAKE, SLATE][accent], [IVORY, CEDAR, BRICK][accent]),
        "MnStPaul" => ([PLUM, PINE, COPPER][accent], [BRICK, STONE, IVORY][accent]),
        "MnBemidji" | "MnBrainerd" | "MnDetroitLakes" => ([PINE, BERRY, SLATE][accent], CEDAR),
        "MnRochester" => ([SLATE, PINE, COPPER][accent], IVORY),
        _ => return,
    };
}

impl Sprite {
    pub(super) fn scenery(&mut self, plot: Plot, street: Option<&Street<'_>>, morning: bool) {
        // Open water and true truss clearances retain original scenery. A
        // portage rack, barn, water-tower yard or other authenticated clearing
        // instead uses the surrounding floor sampled by the normal backdrop
        // pass. Repeating its raw collision-donor canopy here sliced trunks
        // under the canoe/tower and reintroduced the summer tree in winter.
        if let Some(street) = street.filter(|_| !plot.replaces_forest()) {
            let stride = usize::from(street.map.attributes.width);
            for y in 0..plot.height {
                for x in 0..plot.width {
                    let u = (x + plot.x) as usize;
                    let v = (y + plot.y) as usize;
                    // The ship's solid collision blocks carry tree glyphs.
                    // Continue Duluth's open-water metatile under its rigging.
                    let block = if plot.kind == Kind::OreCarrier {
                        0x35
                    } else {
                        street.map.blocks[v / 4 * stride + u / 4]
                    };
                    let index = usize::from(block) * 16 + v % 4 * 4 + u % 4;
                    let Some(tile) = street.layout.get(index).and_then(|&g| street.tiles.get(usize::from(g))) else {
                        continue;
                    };
                    for (i, &ink) in tile.indices.iter().enumerate() {
                        let [r, g, b] = tile.palette[usize::from(ink)];
                        self.dot(
                            x * 8 + i as i32 % 8,
                            y * 8 + i as i32 / 8,
                            Ink::from_be_bytes([0, r, g, b]) | PAVING,
                        );
                    }
                }
            }
        }
        self.depth = super::EAVE;
        match plot.kind {
            Kind::OreCarrier => {
                self.ore_carrier();
                let width = plot.width as usize;
                self.fixtures.carrier_water = (0..width * plot.height as usize)
                    .map(|cell| {
                        let left = cell % width * 8;
                        let top = cell / width * 8 + plot.crop as usize;
                        (0..64).fold(0u64, |bits, i| {
                            let ink = self.pixels[(top + i / 8) * width * 8 + left + i % 8];
                            bits | (u64::from(ink & !0xffffff == PAVING) << i)
                        })
                    })
                    .collect();
            }
            Kind::FlourMill => self.flour_mill(),
            Kind::WaterTower => self.water_tower(),
            Kind::ClockTower => self.clock_tower(),
            Kind::NelsonFarm => self.nelson_farm(),
            Kind::LogSled => self.logging_exhibit(),
            Kind::WindPump => self.wind_pump(morning),
            Kind::Paddock => self.paddock(),
            Kind::PressureRidge => self.pressure_ridge(plot.x),
            Kind::Granite if plot.width == 4 => {
                if let Some(site) = crystal_core::northstar::tree_seasons::boundary::outcrop(
                    "MnBoundaryWaters", plot.x, plot.y,
                ) {
                    self.island_ledge(site);
                }
            }
            Kind::Granite => self.granite(plot.x + plot.y),
            Kind::Portage => self.portage(plot.x == 24 || plot.x == 68),
            Kind::Tent => self.camp(),
            Kind::FallenCedar => self.fallen_cedar(),
            Kind::HeadwatersPost => self.headwaters_post(),
            Kind::Crossing => self.stepping_stones(),
            Kind::SugarLoaf => self.bluff(),
            Kind::GiantWheel => self.midway(),
            Kind::Headframe => self.hoist(),
            Kind::LiftBridge => self.lift(),
            Kind::Counterweight => self.counterweight(),
            _ => {}
        }
    }

    pub(super) fn girder(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), ink: Ink) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot((x * (n - i) + u * i + n / 2) / n, (y * (n - i) + v * i + n / 2) / n, ink);
        }
    }

    pub(super) fn brace(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), metal: Ramp) {
        let (dx, dy) = if (v - y).abs() > (u - x).abs() { (1, 0) } else { (0, 1) };
        for (i, ink) in [LINE, metal[4], metal[2], LINE].into_iter().enumerate() {
            let shift = i as i32 - 1;
            let a = dx * shift;
            let b = dy * shift;
            self.girder((x + a, y + b), (u + a, v + b), ink);
        }
    }
}
