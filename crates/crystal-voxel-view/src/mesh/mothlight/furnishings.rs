//! An illustrated object sits on the rim of its own piece of furniture.
//! Stage all components before covering the source square. An unavailable
//! mesh leaves the complete live drawing available to the image fallback.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, UVec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource};
use crystal_render_api::timber::{self, Drawing, Mount};

use super::Joinery;
use super::rooms::Piece;
use crate::mesh::GridGeometry;
use crate::mesh::housewares::{self, Suite};

type Part = (Suite, &'static str);

#[derive(Clone, Copy)]
pub(super) struct Placement {
    turn: Quat,
    low: bool,
    wall_display: bool,
}

/// Face a side-wall run into its aisle. Use a low support where a tall
/// back would cover a second object in the next row. A cropped neighbour
/// cannot prove an outside wall or a piece of furniture.
pub(super) fn placement(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    index: usize,
    piece: Piece,
    [column, row]: [i32; 2],
    room_size: Option<UVec2>,
) -> Placement {
    let mut placement = Placement { turn: Quat::IDENTITY, low: false, wall_display: false };
    if !matches!(piece, Piece::Display | Piece::Panel) {
        return placement;
    }
    let here = &cells[index].source;
    let (x, z) = (index % grid.width, index / grid.width);
    let at = |dx, dz| {
        let x = x.checked_add_signed(dx)?;
        let z = z.checked_add_signed(dz)?;
        if x + 1 >= grid.width || z + 1 >= grid.height {
            return None;
        }
        let i = z * grid.width + x;
        let other = &cells[i].source;
        [0, 1, grid.width, grid.width + 1].into_iter().all(|offset| {
            let s = &cells[i + offset].source;
            s.tileset_id == here.tileset_id && s.metatile_id == other.metatile_id
                && s.metatile_id != u16::MAX && s.tile_index == other.tile_index
        }).then_some(other.tile_index)
    };
    if here.tileset_id.starts_with("mn_shop_") {
        let north = at(0, -2);
        placement.low = north.and_then(timber::pane).is_some();
        placement.wall_display = north.and_then(timber::drawing).is_some_and(|d| {
            d.mount == Mount::Frieze && (d.name == "OilLamp" || d.name.starts_with("Picture"))
        });
        return placement;
    }
    let occupied = |tile| timber::drawing(tile).is_some() || timber::pane(tile).is_some()
        || timber::section(tile).is_some();
    let west = at(-2, 0);
    let east = at(2, 0);
    let north = at(0, -2);
    let south = at(0, 2);
    let west_wall = column == 0 || west.is_some_and(timber::outside);
    let east_wall = room_size.is_some_and(|size| column + 1 == size.x as i32)
        || east.is_some_and(timber::outside);
    let front_wall = room_size.is_some_and(|size| row + 1 == size.y as i32)
        || south.is_some_and(timber::outside);
    // A bookcase needs an aisle on the side with the spines. Prefer a
    // known walkable neighbour over an assumed opening beyond the crop.
    if timber::drawing(here.tile_index).is_some_and(|d| matches!(d.name,
        "books" | "mixedBooks" | "folders" | "hymnals" | "cardFile" | "souvenirShelf"
    )) && (front_wall || south.is_some_and(occupied) || west_wall || east_wall)
    {
        let facing = [
            (west_wall && east.is_some_and(timber::open), FRAC_PI_2),
            (east_wall && west.is_some_and(timber::open), -FRAC_PI_2),
            (south.is_some_and(timber::open), 0.),
            (north.is_some_and(timber::open), PI),
            (east.is_some_and(timber::open), FRAC_PI_2),
            (west.is_some_and(timber::open), -FRAC_PI_2),
        ];
        if let Some((_, angle)) = facing.into_iter().find(|&(clear, _)| clear) {
            placement.turn = Quat::from_rotation_y(angle);
            placement.low = angle == 0. && north.is_some_and(occupied);
            return placement;
        }
    }
    let in_run = south.and_then(timber::drawing).is_some_and(|d| d.mount == Mount::Shelf);
    let turn = (row > 0 && !north.is_some_and(timber::outside)) || in_run;
    if turn && west_wall != east_wall
        && (in_run || east.is_some_and(timber::open) || west.is_some_and(timber::open))
    {
        placement.turn = Quat::from_rotation_y(if west_wall { FRAC_PI_2 } else { -FRAC_PI_2 });
    } else {
        placement.low = north.is_some_and(occupied);
    }
    placement
}

pub(super) fn kiln_cell(cell: &VisualTileSource, x: usize, z: usize) -> bool {
    let name = ["bricks", "bricks", "pitcher", "flame"][z / 2 * 2 + x / 2];
    timber::drawing(cell.tile_index) == Some(Drawing { mount: Mount::Single, name })
        && Suite::Kiln.has("Kiln") && Suite::Kiln.has("Throwing") && Suite::Kiln.has("Finishing")
        && Suite::Stoneware.has("pitcher")
}

fn standalone(name: &'static str) -> Option<Part> {
    match name {
        "sideboard" | "walnutDrawers" | "travelChest" => Some((Suite::Cabinetry, name)),
        "counter" => Some((Suite::Cabinetry, "Counter")),
        "bricks" | "flame" | "stove" => Some((Suite::Kiln, name)),
        "books" | "mixedBooks" | "folders" | "hymnals" | "cardFile" => Some((Suite::Library, name)),
        "lantern" | "calendar" | "chart" => Some((Suite::Study, name)),
        "potleaf" | "potiris" | "potdaisy" | "potrose" | "potagave" => Some((Suite::Florist, name)),
        "flowers" => Some((Suite::Florist, "potdaisy")),
        "flourBin" => Some((Suite::Pantry, name)),
        "nets" | "oars" => Some((Suite::Outfitter, name)),
        "toolsTable" | "grille" | "hay" => Some((Suite::BenchTools, name)),
        "souvenirShelf" | "rail" | "portrait" => Some((Suite::Fairday, name)),
        _ => None,
    }
}

fn subject(drawing: Drawing) -> Option<Part> {
    let name = drawing.name;
    match name {
        "bottle" | "bowl" | "brushes" | "crock" | "cup" | "jar" | "kettle" | "mug"
        | "paint" | "pitcher" | "teapot" => Some((Suite::Stoneware, name)),
        "book" | "stack" | "ledger" | "paper" | "note" | "letters" | "folio" | "dispatch"
        | "sheet" => Some((Suite::Library, name)),
        "lamp" | "clock" | "receiver" | "screen" => Some((Suite::Study, name)),
        "lanternShelf" | "keyboard" | "log" | "stamp" | "quill" | "bell" | "permit"
        | "ticket" => Some((Suite::Stationery, name)),
        "rose" | "daisy" | "pine" | "leaf" | "wheat" | "sprouts" => Some((Suite::Florist, name)),
        "orchidShelf" => Some((Suite::Florist, name)),
        "farmSheaf" => Some((Suite::Florist, "wheat")),
        "bread" | "pie" | "fruit" | "waffle" | "layer" | "farmPail" | "pickles" | "farmApples"
        | "farmCups" => Some((Suite::Pantry, name)),
        "loom" if drawing.mount == Mount::Single => Some((Suite::Sewing, "FloorLoom")),
        "loom" | "thread" | "cloth" | "spools" | "mitten" | "canvas" => Some((Suite::Sewing, name)),
        "bait" | "boat" | "boots" | "float" | "paddle" | "reel" => Some((Suite::Outfitter, name)),
        "box" | "gear" | "spade" | "mallet" => Some((Suite::BenchTools, name)),
        "train" | "prize" | "question" => Some((Suite::Fairday, name)),
        "tent" | "snow" | "sun" | "wind" | "house" | "camera" | "map" | "glass" | "rock" => {
            Some((Suite::FieldKit, name))
        }
        "loobit" => Some((Suite::Plaques, "Loobit")),
        "owletch" => Some((Suite::Plaques, "Owletch")),
        "rillbow" => Some((Suite::Plaques, "Rillbow")),
        _ => None,
    }
}

fn support(map: &str, drawing: Drawing, piece: Piece) -> (&'static str, Vec3) {
    if let Mount::Bench(x, z) = drawing.mount {
        // Centred on the linen, inside its stitched border.
        let name = match (x, z) {
            (0, 0) => "BenchNW",
            (1, 0) => "BenchNE",
            (0, 1) => "BenchSW",
            _ => "BenchSE",
        };
        let dx = if x == 0 { 0.867 } else { -0.867 };
        let dz = if z == 0 { 0.863 } else { -0.863 };
        return (name, Vec3::new(dx, 9.997, dz));
    }
    if matches!(piece, Piece::Display | Piece::Panel) {
        let water = ["MnDuluth", "MnLake", "MnNorthShore", "MnGrandMarais", "MnDetroitLakes"]
            .iter().any(|prefix| map.starts_with(prefix));
        let hutch = if water { "Mariner" } else { "Hutch" };
        (hutch, Vec3::new(0., 10.022, 1.219))
    } else {
        ("Counter", Vec3::new(0., 10.022, 0.))
    }
}

impl Joinery<'_> {
    pub(super) fn kiln(&mut self, second: bool) {
        let at = Vec3::from_array(self.point([2., 0., 2.]));
        let unit = housewares::unit(&self.grid);
        self.floor(4, 4);
        let out = &mut self.mesh.solid;
        let first = out.positions.len();
        let wheel = if second { "Finishing" } else { "Throwing" };
        for (suite, node, offset) in [
            (Suite::Kiln, "Kiln", Vec3::ZERO),
            (Suite::Kiln, wheel, Vec3::new(-8.565, 0., 8.283)),
            (Suite::Stoneware, "pitcher", Vec3::new(-8.711, 13.473, -4.734)),
        ] {
            suite.attach(out, node, at + unit * offset, unit, Quat::IDENTITY);
        }
        out.cutaway_ranges.push(first..out.positions.len());
    }

    pub(super) fn sculpt(
        &mut self,
        map: &str,
        cell: &VisualTileSource,
        piece: Piece,
        placement: Placement,
        row: i32,
    ) -> bool {
        let Some(drawing) = timber::drawing(cell.tile_index) else { return false };
        if cell.tileset_id.starts_with("mn_shop_") && drawing.mount == Mount::Frieze {
            return self.shop_wall(drawing.name);
        }
        if cell.tileset_id.starts_with("mn_shop_")
            && (drawing.name.starts_with("store") || drawing.mount == Mount::Stock)
        {
            let back = row == 1 && !placement.low && !placement.wall_display;
            let side = matches!(cell.metatile_id, 0x0b | 0x07 | 0x12 | 0x23 | 0x28);
            let low = !side && !placement.wall_display && (drawing.mount == Mount::Stock || row % 2 == 1);
            return self.stock(map, cell, drawing.name, back, low);
        }
        if drawing.mount == Mount::Single
            && let Some((suite, node)) = standalone(drawing.name)
        {
            let node = match (placement.low, node) {
                (true, "books") => "LowBooks",
                (true, "mixedBooks") => "LowMixed",
                _ => node,
            };
            return self.cabinet(suite, node, placement.turn);
        }
        let Some((suite, node)) = subject(drawing) else { return false };
        let stand = if placement.low { Piece::Counter } else { piece };
        let (base, mut offset) = support(map, drawing, stand);
        if !suite.has(node) || !Suite::Cabinetry.has(base) {
            return false;
        }
        let mut scale = housewares::unit(&self.grid);
        let mut turn = Quat::IDENTITY;
        // Keep some linen visible around each place setting. Scale about
        // the contact point so the pieces stay on their original supports.
        if cell.tileset_id.starts_with("mn_home_") {
            scale *= match (drawing.mount, node) {
                (Mount::Bench(..), "kettle" | "teapot" | "mug" | "clock" | "gear" | "camera") => 0.64,
                (Mount::Bench(..), _) => 0.77,
                (Mount::Shelf, "gear" | "clock" | "teapot" | "thread" | "mug" | "bait") => 0.72,
                _ => 1.,
            };
        }
        if matches!(suite, Suite::Plaques) {
            if matches!(base, "Mariner" | "Hutch") {
                offset = Vec3::new(0., 16.618, -5.46);
                scale *= 0.893;
            } else {
                turn = Quat::from_rotation_x(-FRAC_PI_2);
                scale *= 0.839;
            }
        }
        let at = Vec3::from_array(self.point([1., 0., 1.]));
        let unit = housewares::unit(&self.grid);
        self.floor(2, 2);
        let out = &mut self.mesh.solid;
        let first = out.positions.len();
        let yaw = placement.turn;
        Suite::Cabinetry.attach(out, base, at, unit, yaw);
        suite.attach(out, node, at + (yaw * offset) * unit, scale, yaw * turn);
        out.cutaway_ranges.push(first..out.positions.len());
        true
    }

    fn cabinet(&mut self, suite: Suite, node: &str, turn: Quat) -> bool {
        if !suite.has(node) || (node == "rail" && !Suite::Fairday.has("train")) {
            return false;
        }
        let at = Vec3::from_array(self.point([1., 0., 1.]));
        self.floor(2, 2);
        let out = &mut self.mesh.solid;
        let first = out.positions.len();
        let unit = housewares::unit(&self.grid);
        suite.attach(out, node, at, unit, turn);
        if node == "stove" {
            let burner = at + (turn * Vec3::new(3.782, 11.308, 0.932)) * unit;
            Suite::Stoneware.attach(out, "kettle", burner, unit * 0.92, turn * Quat::from_rotation_y(PI));
        } else if node == "rail" {
            let rail = at + (turn * Vec3::new(0., 15.028, 3.824)) * unit;
            Suite::Fairday.attach(out, "train", rail, unit, turn);
        }
        out.cutaway_ranges.push(first..out.positions.len());
        true
    }
}
