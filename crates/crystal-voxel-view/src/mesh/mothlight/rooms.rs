//! Furniture footprints in the four residential families and the retail bank.
//! The 16px quadrants belong to the parent blocks. A split copy has the same
//! role but carries its own illustrated top or display.

use bevy::math::{Quat, Vec3};
use crystal_render_api::timber::{self, Mount};
use crystal_render_api::{VisualTile, VisualTileSource};

use super::{BRASS, CEDAR, CREAM, HONEY, Joinery, Part, TEAL, WALNUT};
use crate::mesh::housewares::{self, Model};
use crate::mesh::{GridGeometry, TerrainMeshData};

pub(super) fn bed(
    mesh: &mut TerrainMeshData,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
    index: usize,
    underlay: Option<super::parquet::Deck>,
) -> bool {
    let (x, z) = (index % grid.width, index / grid.width);
    let top = &cells[index].source;
    if x + 2 > grid.width || z + 4 > grid.height
        || !timber::drawing(top.tile_index).is_some_and(|d| d.name == "pillow")
    {
        return false;
    }
    let foot = &cells[index + 2 * grid.width].source;
    let Some(pattern) = timber::quilt(foot.tile_index) else {
        return false;
    };
    let area = (0..8).map(|i| (i, index + i / 2 * grid.width + i % 2));
    if area.clone().any(|(i, j)| {
        let s = &cells[j].source;
        let half = if i < 4 { top } else { foot };
        reserved[j] || claimed[j] || mesh.authored_cells[j].is_some()
            || s.tileset_id != top.tileset_id || s.metatile_id != half.metatile_id
            || s.subtile_column != top.subtile_column + (i % 2) as u8
            || s.subtile_row != (top.subtile_row + (i / 2) as u8) % 4
            || s.tile_index != half.tile_index
            || !matches!(part(s), Some(Part::Room(Piece::Bed)))
    }) {
        return false;
    }
    let Some(bed) = Model::bed(pattern) else { return false };
    for (_, j) in area {
        claimed[j] = true;
        mesh.authored_cells[j] = Some("northstar/mothlight");
    }
    let mut room = Joinery { mesh, grid: *grid, x, z, underlay };
    room.floor(2, 4);
    let at = Vec3::from_array(room.point([1., 0., 2.]));
    bed.put(&mut room.mesh.solid, at, housewares::unit(grid), Quat::IDENTITY);
    true
}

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
    if !n.starts_with("mn_home_") && !n.starts_with("mn_shop_") {
        return None;
    }
    if timber::open(cell.tile_index) || timber::outside(cell.tile_index) {
        return None;
    }
    if n.starts_with("mn_shop_")
        && let Some((piece, at, offset)) = timber::storefront::section(cell.tile_index)
    {
        return (offset == [0, 0]).then_some(Part::Assembly(
            super::assemblies::Assembly::Shop(piece, at),
        ));
    }
    if let Some((piece, x, z)) = timber::residence::Fitting::section(cell.tile_index) {
        return (x == 0 && z == 0).then_some(Part::Assembly(
            super::assemblies::Assembly::Fitted(piece),
        ));
    }
    if timber::pane(cell.tile_index).is_some() {
        return Some(Part::Room(Panel));
    }
    if let Some(drawing) = timber::drawing(cell.tile_index) {
        if matches!(drawing.mount, Mount::Case(..) | Mount::Marquee(_))
            || matches!(drawing.name, "benchL" | "benchR" | "press" | "keys")
        {
            return super::assemblies::Assembly::assemble(drawing).map(Part::Assembly);
        }
        // A family can put a new piece in the old, solid margin of a
        // room. The original block alone cannot identify that furniture.
        let piece = match (drawing.mount, drawing.name) {
            (Mount::Bench(..), _) => Some(Table),
            (Mount::Shelf | Mount::Stock, _) => Some(Display),
            (Mount::Frieze, _) => Some(Panel),
            (Mount::Trough, _) => Some(Planter),
            (_, "storeLedger" | "storeTill" | "storeCounter" | "storeBell" | "storeFern"
                | "storeEnd" | "storeWriting" | "storeClear" | "storeRegister" | "storeChime"
                | "storeSprig") => Some(Counter),
            (_, "storeFlasks" | "storeHarvest" | "storePreserves" | "storeBread"
                | "storeLantern" | "storeFlowers" | "storeRolls" | "storePack" | "storeChest"
                | "storeLetters") => Some(Display),
            (_, "pillow" | "bedSpread2" | "bedSpread3" | "bedSpread4" | "bedSpread5"
                | "bedSpread7") => Some(Bed),
            (_, "travelChest" | "sideboard" | "walnutDrawers" | "flourBin") => Some(Chest),
            (_, "potleaf" | "potiris" | "potdaisy" | "potrose" | "potagave" | "flowers") => Some(Planter),
            (_, "lanternShelf" | "mixedBooks" | "orchidShelf" | "nets" | "oars" | "souvenirShelf"
                | "pickles" | "hymnals" | "cardFile" | "spools" | "books" | "folders"
                | "farmPail" | "farmCups" | "farmSheaf" | "farmApples") => Some(Display),
            (_, "counter" | "ledger" | "receiver" | "screen" | "pitcher" | "flame" | "stove" | "dispatch"
                | "paper" | "folio" | "note" | "book" | "stack" | "letters" | "sheet" | "loom"
                | "loobit" | "rillbow" | "owletch" | "keyboard") => Some(Counter),
            (_, "bricks" | "lantern" | "chart" | "calendar" | "grille" | "rail" | "portrait") => {
                Some(Panel)
            }
            (_, "hay" | "toolsTable") => Some(Chest),
            _ => None,
        };
        if let Some(piece) = piece {
            return Some(Part::Room(piece));
        }
    }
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
