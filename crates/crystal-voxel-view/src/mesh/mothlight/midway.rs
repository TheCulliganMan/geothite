//! Select the game reached by the aisle, using the lobby's seat map.
//! The three art phases are decorations on the same cabinet bank.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};
use crystal_core::northstar::arcade::Cabinet;
use crystal_render_api::timber::{self, Drawing, Mount};
use crystal_render_api::VisualTileSource;

use super::{Joinery, Part};
use crate::mesh::housewares::{self, Suite};

#[derive(Clone, Copy)]
pub(super) struct Machine {
    suite: Suite,
    base: &'static str,
    table: Option<&'static str>,
    turn: f32,
    phase: u16,
}

impl Machine {
    pub(super) fn at(
        cell: &VisualTileSource,
        origin: [i32; 2],
        x: usize,
        z: usize,
    ) -> Option<Part> {
        let Drawing { name, mount: Mount::Single } = timber::drawing(cell.tile_index)? else {
            return None;
        };
        let cards = match name {
            "slotFace0" | "slotFace1" | "slotFace2" => false,
            "cardFace0" | "cardFace1" | "cardFace2" => true,
            _ => return None,
        };
        let column = origin[0].checked_add(i32::try_from(x).ok()?)?;
        let row = origin[1].checked_add(i32::try_from(z).ok()?)?;
        if column % 2 != 0 || row % 2 != 0 || !(12..=22).contains(&row) {
            return None;
        }
        let column = column / 2;
        let phase = cell.tile_index;
        let turn = match (cards, column) {
            (false, 6 | 12) | (true, 18 | 19) => -FRAC_PI_2,
            (false, 7) | (true, 13) => FRAC_PI_2,
            _ => return None,
        };
        if column == 19 {
            return Suite::Cardroom.has("Return").then_some(Part::Machine(Self {
                suite: Suite::Cardroom, base: "Return", table: None, turn, phase,
            }));
        }
        let game = Cabinet::seat(cards, (row / 2) as i16);
        let table = match game {
            Cabinet::Slots => "Slots",
            Cabinet::Blackjack => "Blackjack",
            Cabinet::Roulette => "Roulette",
            Cabinet::Dice => "Dice",
            Cabinet::CardFlip => "CardFlip",
            Cabinet::Poker => "Poker",
            Cabinet::Baccarat => "Baccarat",
            Cabinet::HighLow => "HighLow",
            Cabinet::LoobitLock => "LoobitLock",
            Cabinet::PartyRush => "PartyRush",
            Cabinet::Pinball => "Pinball",
            Cabinet::Pachinko => "Pachinko",
        };
        let (suite, base) = match game.position().0 / 2 {
            0 => (Suite::Cardroom, "Starlight"),
            1 => (Suite::Cardroom, "Aurora"),
            _ => (Suite::Midway, "Midway"),
        };
        (suite.has(base) && suite.has(table)).then_some(Part::Machine(Self {
            suite, base, table: Some(table), turn, phase,
        }))
    }

    pub(super) fn matches(self, cell: &VisualTileSource) -> bool {
        cell.tile_index == self.phase
    }

    pub(super) fn place(self, room: &mut Joinery<'_>) {
        let at = Vec3::from_array(room.point([1., 0., 1.]));
        let unit = housewares::unit(&room.grid);
        let yaw = Quat::from_rotation_y(self.turn);
        room.floor(2, 2);
        let out = &mut room.mesh.solid;
        let start = out.positions.len();
        self.suite.attach(out, self.base, at, unit, yaw);
        if let Some(table) = self.table {
            let rim = at + Vec3::Y * (8.519 * unit.y);
            self.suite.attach(out, table, rim, unit, yaw);
        }
        out.cutaway_ranges.push(start..out.positions.len());
    }
}
