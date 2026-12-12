//! Furniture footprints in the four residential families and the retail bank.
//! The 16px quadrants belong to the parent blocks. A split copy has the same
//! role but carries its own illustrated top or display.

use crystal_render_api::VisualTileSource;

use super::{BRASS, CEDAR, CREAM, HONEY, Joinery, Part, TEAL, WALNUT};

#[derive(Clone, Copy)]
pub(super) enum Piece {
    Panel,
    Display,
    Table,
    Counter,
    Chest,
    Bed,
    Planter,
}

pub(super) fn part(cell: &VisualTileSource) -> Option<Part> {
    use Piece::{Bed, Chest, Counter, Display, Panel, Planter, Table};
    let n = cell.tileset_id.as_ref();
    let q = cell.subtile_column / 2 + cell.subtile_row / 2 * 2;
    let address = (cell.metatile_id, q);
    let item = if n.starts_with("mn_home_house_") {
        match address {
            (
                0x04 | 0x08 | 0x09 | 0x05 | 0x1a | 0x1e | 0x1d | 0x03 | 0x0e | 0x16 | 0x29 | 0x1c
                | 0x32,
                0 | 1,
            ) => Panel,
            (0x01 | 0x14, 3) | (0x02 | 0x15, 2) | (0x0c | 0x18, 1) | (0x0d | 0x19, 0) => Table,
            (0x04 | 0x1a, 2 | 3)
            | (0x09 | 0x1d | 0x1c, 3)
            | (0x1e, 2)
            | (0x2d, 0 | 1)
            | (0x07, 3) => Display,
            (0x06, 2) | (0x1f, 0) => Chest,
            (0x27, 1 | 3) | (0x21 | 0x40, 1 | 3) | (0x22, 0 | 2) => Counter,
            (0x06, 0)
            | (0x07, 1)
            | (0x30, 0 | 2)
            | (0x31, 1 | 3)
            | (0x32, 2 | 3)
            | (0x2c, _)
            | (0x2f, 0 | 1 | 3) => Planter,
            _ => return None,
        }
    } else if n.starts_with("mn_home_traditional_house_") {
        match address {
            (0x01 | 0x02 | 0x03 | 0x08 | 0x09 | 0x13 | 0x14 | 0x25 | 0x2d, 0 | 1) => Panel,
            (0x0a, 1 | 3) | (0x0b, 0 | 2) => Bed,
            (0x15 | 0x18, 1) | (0x11 | 0x19, 0) | (0x1b, 3) | (0x1c, 2) => Table,
            (0x02 | 0x09 | 0x13 | 0x26, 2 | 3) | (0x01, 2) | (0x1a, _) => Display,
            (0x2c, 2 | 3) | (0x2e, 0) | (0x2f, 1) | (0x30, 0 | 1) | (0x12, 0 | 2) => Counter,
            (0x29, 0 | 2 | 3) => Chest,
            _ => return None,
        }
    } else if n.starts_with("mn_home_players_house_") {
        match address {
            (0x01 | 0x05 | 0x07 | 0x11 | 0x1b | 0x1a, 0 | 1) | (0x0a | 0x0b, 0) => Panel,
            (0x08, 3) | (0x09, 2) | (0x0c, 1) | (0x0d, 0) => Table,
            (0x1c, 0 | 2) => Bed,
            (0x11 | 0x1b, 2 | 3) | (0x07, 2 | 3) | (0x1a, 2) | (0x0f, _) => Display,
            (0x22, 0 | 2) => Chest,
            _ => return None,
        }
    } else if n.starts_with("mn_home_game_corner_") {
        match address {
            (0x02 | 0x04 | 0x0e | 0x13 | 0x1c | 0x2b | 0x2f | 0x30 | 0x15, 0 | 1) => Panel,
            (0x07 | 0x0b, _)
            | (0x0e | 0x15, 2 | 3)
            | (0x1c | 0x2b | 0x2f, 3)
            | (0x30 | 0x2a, 2) => Display,
            (0x13, 2)
            | (0x14 | 0x17, 0 | 2 | 3)
            | (0x16, 0 | 2)
            | (0x08 | 0x09 | 0x27, 2 | 3)
            | (0x1b, 1..=3) => Counter,
            (0x2a, 0) => Planter,
            _ => return None,
        }
    } else if n.starts_with("mn_shop_") {
        match address {
            (0x03 | 0x08..=0x0a | 0x13 | 0x14 | 0x17 | 0x26 | 0x27, 0 | 1)
            | (0x18 | 0x01, 1)
            | (0x19 | 0x02, 0) => Panel,
            (0x07 | 0x12 | 0x28, 1 | 3)
            | (0x0b | 0x23, 0 | 2)
            | (0x13 | 0x14, 2 | 3)
            | (0x15, _)
            | (0x27 | 0x2c, 3)
            | (0x2d, 1) => Display,
            (0x08 | 0x17, 3)
            | (0x10 | 0x11 | 0x1a | 0x1b | 0x40 | 0x41 | 0x2c, 0 | 1)
            | (0x0a | 0x10 | 0x1a | 0x22 | 0x27 | 0x2e, 2)
            | (0x1b | 0x2e, 3)
            | (0x22, 0)
            | (0x2d, 2 | 3)
            | (0x0d, 0 | 1)
            | (0x0c, 1)
            | (0x0e, 0) => Counter,
            (0x29, 0) => Planter,
            _ => return None,
        }
    } else {
        return None;
    };
    Some(Part::Room(item))
}

impl Joinery<'_> {
    pub(super) fn furnish(&mut self, piece: Piece) {
        let whole = [0., 0., 2., 2.];
        match piece {
            Piece::Panel => {
                self.timber([1., 1.92, 0.67], [2., 3.84, 1.32], WALNUT);
                self.panel(
                    whole,
                    [
                        [0., 3.8, 1.34],
                        [0., 0., 1.98],
                        [2., 0., 1.98],
                        [2., 3.8, 1.34],
                    ],
                );
                self.timber([1., 3.81, 1.34], [2., 0.18, 0.36], HONEY);
                self.timber([1., 0.23, 1.97], [2., 0.18, 0.16], CEDAR);
            }
            Piece::Display => {
                self.timber([1., 1.02, 0.91], [2., 2.04, 1.81], WALNUT);
                self.panel(
                    whole,
                    [
                        [0., 2., 1.83],
                        [0., 0., 1.99],
                        [2., 0., 1.99],
                        [2., 2., 1.83],
                    ],
                );
                self.timber([1., 2.06, 0.97], [2., 0.11, 1.94], CEDAR);
                self.timber([1., 2.06, 1.95], [2., 0.09, 0.04], HONEY);
            }
            Piece::Table => {
                for x in [0.24, 1.76] {
                    for z in [0.24, 1.76] {
                        self.timber([x, 0.52, z], [0.17, 1.04, 0.17], WALNUT);
                    }
                }
                self.timber([1., 1., 1.], [2., 0.32, 2.], CEDAR);
                self.mat(whole, 1.17, whole);
                self.timber([1., 0.95, 1.99], [2., 0.046, 0.038], BRASS);
            }
            Piece::Chest | Piece::Counter => {
                self.timber([1., 0.56, 1.], [1.96, 1.12, 1.86], WALNUT);
                self.timber([1., 0.56, 1.94], [1.79, 0.73, 0.07], CEDAR);
                self.timber([1., 0.78, 1.99], [0.32, 0.1, 0.04], BRASS);
                self.timber([1., 1.14, 1.], [2., 0.16, 2.], HONEY);
                self.mat(whole, 1.23, whole);
            }
            Piece::Bed => {
                self.timber([1., 0.42, 1.], [1.92, 0.84, 2.], CEDAR);
                self.timber([1., 0.87, 1.], [1.88, 0.26, 2.], CREAM);
                self.mat([0.02, 0., 1.98, 2.], 1.01, whole);
            }
            Piece::Planter => {
                self.timber([1., 0.43, 1.], [1., 0.86, 1.], CEDAR);
                self.timber([1., 0.79, 1.], [1.22, 0.25, 1.22], HONEY);
                self.timber([1., 1.33, 1.], [0.84, 0.96, 0.84], TEAL);
                self.panel(
                    whole,
                    [
                        [0., 2.17, 0.88],
                        [0., 0., 1.72],
                        [2., 0., 1.72],
                        [2., 2.17, 0.88],
                    ],
                );
            }
        }
    }
}
