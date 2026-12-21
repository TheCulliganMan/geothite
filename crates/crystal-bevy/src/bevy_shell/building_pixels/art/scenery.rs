//! Large outdoor details use the same clock, edge clipping and battle copy as
//! occupied buildings. Their footprints are checked in the street plan.

mod clock_tower;
mod harbor;
mod logging;
mod midway;
mod outcrops;
mod river;
mod windpump;
mod farm;
mod headwaters;
mod northern;

use super::super::Street;
use super::{
    BERRY, BRICK, CEDAR, CLAY, COPPER, IVORY, Ink, Kind, LAKE, LINE, PAVING, PINE, PLUM, Plot,
    Ramp, SLATE, STONE, Sprite,
};
use crate::bevy_shell::minnesota_field_ink::tractor_night_palette;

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
        // All the openings in a truss or between the spokes show the original
        // shaded trees and stone. A doorless structure has no paved forecourt.
        if let Some(street) = street {
            let stride = usize::from(street.map.attributes.width);
            let night_orchard = self.night
                && plot.kind == Kind::Tractor
                && street.map.map_name == "MnR02C00R00"
                && street.tileset.tileset_id == "mn_prairie_kanto";
            for y in 0..plot.height {
                for x in 0..plot.width {
                    let u = (x + plot.x) as usize;
                    let v = (y + plot.y) as usize;
                    let block = street.map.blocks[v / 4 * stride + u / 4];
                    let index = usize::from(block) * 16 + v % 4 * 4 + u % 4;
                    let Some(&glyph) = street.layout.get(index) else {
                        continue;
                    };
                    let Some(tile) = street.tiles.get(usize::from(glyph)) else {
                        continue;
                    };
                    let palette = if night_orchard {
                        tractor_night_palette(glyph, tile)
                    } else {
                        tile.palette
                    };
                    for (i, &ink) in tile.indices.iter().enumerate() {
                        let [r, g, b] = palette[usize::from(ink)];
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
            Kind::FlourMill => self.flour_mill(),
            Kind::WaterTower => self.water_tower(),
            Kind::ClockTower => self.clock_tower(),
            Kind::NelsonFarm => self.nelson_farm(),
            Kind::LogSled => self.logging_exhibit(),
            Kind::WindPump => self.wind_pump(morning),
            Kind::Paddock => self.paddock(),
            Kind::Tractor => self.tractor(),
            Kind::PressureRidge => self.pressure_ridge(plot.x),
            Kind::Granite => self.granite(plot.x + plot.y),
            Kind::Portage => self.portage(plot.x == 24 || plot.x == 68),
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

    fn girder(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), ink: Ink) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot((x * (n - i) + u * i + n / 2) / n, (y * (n - i) + v * i + n / 2) / n, ink);
        }
    }

    fn brace(&mut self, (x, y): (i32, i32), (u, v): (i32, i32), metal: Ramp) {
        let (dx, dy) = if (v - y).abs() > (u - x).abs() { (1, 0) } else { (0, 1) };
        for (i, ink) in [LINE, metal[4], metal[2], LINE].into_iter().enumerate() {
            let shift = i as i32 - 1;
            let a = dx * shift;
            let b = dy * shift;
            self.girder((x + a, y + b), (u + a, v + b), ink);
        }
    }
}
