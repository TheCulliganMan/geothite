//! Equipment, shutters and paired transfer pads in the Minneapolis headquarters.

use bevy::math::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{AMBER, IRON, Machine, Paint, RED, STEEL, block};
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

mod holding;
mod workstations;

const SHEET: &str = "mn_ice_headquarters";
const CYAN: Paint = [0.12, 0.97, 1.];
const GOLD: Paint = [1., 0.71, 0.28];
const PAPER: Paint = [1., 0.94, 0.73];

// The four runs of floor, divider, trim and perimeter drawings use this order.
#[derive(Clone, Copy)]
enum Room {
    Operations,
    Maintenance,
    Records,
    Transfer,
    Cargo,
    Relay,
}

impl Room {
    fn paint(self) -> (Paint, Paint) {
        match self {
            Self::Operations => ([0.045, 0.28, 0.32], CYAN),
            Self::Maintenance => ([0.22, 0.25, 0.26], AMBER),
            Self::Records => ([0.39, 0.11, 0.15], GOLD),
            Self::Transfer => ([0.2, 0.33, 0.49], RED),
            Self::Cargo => ([0.48, 0.22, 0.09], AMBER),
            Self::Relay => ([0.12, 0.25, 0.33], RED),
        }
    }

    // NW corner in walking squares. The evidence is on the next square
    // east and south of this corner, on the near side of the bench.
    fn workstation(self) -> [i32; 2] {
        match self {
            Self::Operations => [8, 8],
            Self::Maintenance => [6, 8],
            Self::Records => [10, 14],
            Self::Transfer => [10, 10],
            Self::Cargo => [12, 14],
            Self::Relay => [12, 8],
        }
    }
}

// Full native ordinary and sealed cargo wall metatile drawings. A borrowed
// glyph or a changed phase may retain the legacy model, but cannot acquire
// the new detailed Cargo Basement-only physical panel.
fn cargo_crate_recipe(id:u16,glyph:impl Fn(usize)->u16)->bool {
    let art=match id {
        0x0b=>[67,68,67,68,83,84,83,84,67,68,67,68,83,84,83,84],
        0x57=>[181,138,138,181,137,136,136,137,137,139,139,137,181,138,138,181],
        _=>return false
    };
    art.into_iter().enumerate().all(|(i,v)|glyph(i)==v)
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    use Room::{Cargo, Maintenance, Operations, Records, Relay, Transfer};
    let room = match frame.map_id.as_ref() {
        "MnIceOperations" => Operations,
        "MnIceMaintenance" => Maintenance,
        "MnIceRecords" => Records,
        "MnIceTransfer" => Transfer,
        "MnIceCargoBasement" => Cargo,
        "MnIceRelayFloor" => Relay,
        _ => return,
    };
    // The old floor plans also have facility shutters. Only install the
    // new fittings if a complete drawing from the new sheet is present.
    if !cells.iter().enumerate().any(|(i, tile)| {
        let s = &tile.source;
        let (sheet, ids) = match room {
            Cargo => ("underground", 0x55..=0x58),
            Relay => ("facility", 0x7d..=0x7d),
            _ => (SHEET, 0x57..=0x76),
        };
        ids.contains(&s.metatile_id)
            && s.subtile_column == 0
            && s.subtile_row == 0
            && block(cells, grid, sheet, i % grid.width, i / grid.width).is_some()
    }) {
        return;
    }
    let scale = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / SOURCE_TILE_HEIGHT;
    let (body, light) = room.paint();
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        if s.subtile_column != 0 || s.subtile_row != 0 {
            continue;
        }
        let (x, z) = (i % grid.width, i / grid.width);
        let corner = [
            frame.grid_origin.x + x as i32,
            frame.grid_origin.y + z as i32,
        ];
        if corner.iter().any(|v| *v < 0 || v % 4 != 0) {
            continue;
        }
        let pos = corner.map(|v| v / 2);
        let sheet = s.tileset_id.as_ref();
        let Some(id) = block(cells, grid, sheet, x, z) else {
            continue;
        };
        let (west, _, north, _) = grid.bounds(x, z);
        let first = mesh.solid.positions.len();
        let mut m = Machine {
            out: &mut mesh.solid,
            center: Vec3::new(
                west + 2. * grid.tile_width,
                0.,
                north + 2. * grid.tile_height,
            ),
            scale,
        };
        match (sheet, id) {
            ("underground", 0x0b | 0x57) => {
                let rich=matches!(room,Cargo) && cargo_crate_recipe(id,|i| {
                    cells[(z+i/4)*grid.width+x+i%4].source.tile_index
                });
                holding::crate_stack(&mut m,id==0x57,rich);
            }
            ("underground", 0x55)
                if pos == room.workstation()
                    && block(cells, grid, sheet, x + 4, z) == Some(0x56) =>
            {
                m.center.x += 16. * scale.x;
                workstations::draw(&mut m, room);
            }
            ("underground", 0x38) if pos == [8, 16] => m.shutter(false),
            ("underground", 0x38) if pos == [22, 6] => m.shutter(true),
            ("underground", 0x38) => m.plate([0., 6., 0.], [32., 12., 32.], STEEL),
            ("underground", 0x2b) if pos == [22, 16] => holding::control(&mut m, false),
            ("facility", 0x28) if pos == [20, 2] => holding::control(&mut m, true),
            ("facility", 0x7d) if pos == room.workstation() => workstations::draw(&mut m, room),
            (SHEET, 0x67 | 0x70..=0x76) => {
                let letter = if id == 0x67 { 0 } else { id - 0x6f };
                pad(&mut m, letter as usize);
                continue;
            }
            (SHEET, id) if id == 0x5b + room as u16 => divider(&mut m, body, light),
            (SHEET, id) if id == 0x6c + room as u16 => perimeter(&mut m, pos, body, light),
            // The original gear-marked control cabinet ($47) still uses
            // its donor's upright texture. Build the matching case behind it.
            ("facility", 0x02) if crate::facility::shape(s).is_some() => {
                cabinet(&mut m, body, light)
            }
            (SHEET, id)
                if id == 0x5f + 2 * room as u16
                    && pos == room.workstation()
                    && block(cells, grid, SHEET, x + 4, z) == Some(id + 1) =>
            {
                m.center.x += 16. * scale.x;
                workstations::draw(&mut m, room);
            }
            // An unmodified shutter may project to the donor sheet. Both
            // identities vanish when the live script installs floor $07.
            (SHEET | "facility", 0x19) => match (room, pos) {
                (Operations, [6, 8]) => m.shutter(true),
                (Operations, [16, 14])
                | (Maintenance, [14, 6])
                | (Records, [18, 16])
                | (Transfer, [16, 6] | [20, 16]) => m.shutter(false),
                _ => continue,
            },
            _ => continue,
        }
        m.out.cutaway_ranges.push(first..m.out.positions.len());
    }
}

fn perimeter(m: &mut Machine<'_>, [x, z]: [i32; 2], body: Paint, light: Paint) {
    m.plate([0., 8., 0.], [32., 16., 31.], IRON);
    m.plate([0., 9., 0.], [31., 11., 32.], body);
    m.plate([0., 16.5, 0.], [32., 1., 32.], STEEL);
    m.plate([0., 17.3, 0.], [31., 0.6, 29.], body);
    // Carry the stripe around the inside edge of the 32 by 24 square plan.
    if matches!(x, 0 | 30) {
        let edge = if x == 0 { 12. } else { -12. };
        m.plate([edge, 17.8, 0.], [1.25, 0.4, 32.], light);
    } else {
        let edge = if z == 0 { 12. } else { -12. };
        m.plate([0., 17.8, edge], [32., 0.4, 1.25], light);
    }
}

fn cabinet(m: &mut Machine<'_>, body: Paint, light: Paint) {
    // The full 32px fascia folds at z = 16. A low rear step joins the
    // neighboring dividers and keeps the tall section back from the aisle.
    m.plate([0., 7., -6.], [31.5, 14., 20.], body);
    m.plate([0., 15., 6.], [31.5, 30., 19.5], IRON);
    m.plate([0., 30.5, 6.], [31.5, 1., 19.5], body);
    for x in [-8., 8.] {
        for z in [1., 4., 7.] {
            m.plate([x, 31.2, z], [10., 0.4, 1.4], STEEL);
        }
        m.plate([x, 31.2, 12.], [11., 0.4, 2.], light);
    }
}

fn divider(m: &mut Machine<'_>, body: Paint, light: Paint) {
    m.plate([0., 6., 0.], [32., 12., 31.], IRON);
    for x in [-8., 8.] {
        m.plate([x, 7., 0.], [14.5, 10., 32.], body);
        m.plate([x, 12.75, 0.], [15., 1.5, 31.], STEEL);
        m.plate([x, 13.75, 0.], [14., 0.5, 29.], body);
        for z in [-8., -5., -2.] {
            m.plate([x, 14.2, z], [9., 0.4, 1.5], IRON);
        }
        m.plate([x, 14.2, 10.], [11., 0.4, 2.], light);
    }
}

// Each link owns one raised, backlit letter on the NE square. Leave the
// diagonally opposite landing and both approach squares completely clear.
fn pad(m: &mut Machine<'_>, letter: usize) {
    const LETTERS: [[u8; 5]; 8] = [
        [2, 5, 7, 5, 5], // A
        [6, 5, 6, 5, 6], // B
        [7, 4, 4, 4, 7], // C
        [6, 5, 5, 5, 6], // D
        [7, 4, 7, 4, 7], // E
        [7, 4, 7, 4, 4], // F
        [7, 4, 5, 5, 7], // G
        [5, 5, 7, 5, 5], // H
    ];
    m.plate([8., 0.18, -8.], [16., 0.36, 16.], IRON);
    m.plate([8., 0.45, -8.], [15., 0.18, 15.], CYAN);
    m.plate([8., 0.6, -8.], [12., 0.12, 12.], [0.01, 0.09, 0.19]);
    for (row, &bits) in LETTERS[letter].iter().enumerate() {
        for col in 0..3 {
            if bits & (4_u8 >> col) != 0 {
                let x = 5.5 + col as f32 * 2.5;
                let z = -12. + row as f32 * 2.;
                m.plate([x, 0.78, z], [2.5, 0.24, 2.], [0.9, 1., 1.]);
            }
        }
    }
}


#[cfg(test)]
mod cargo_tests {
    use super::*;
    #[test]
    fn cargo_relief_requires_every_native_crate_glyph() {
        let a=[67,68,67,68,83,84,83,84,67,68,67,68,83,84,83,84];
        let b=[181,138,138,181,137,136,136,137,137,139,139,137,181,138,138,181];
        assert!(cargo_crate_recipe(0x0b,|i|a[i]));
        assert!(cargo_crate_recipe(0x57,|i|b[i]));
        for phase in 0..16 {
            assert!(!cargo_crate_recipe(0x0b,|i|if i==phase{a[i]^1}else{a[i]}));
            assert!(!cargo_crate_recipe(0x57,|i|if i==phase{b[i]^1}else{b[i]}));
        }
        assert!(!cargo_crate_recipe(0x48,|i|a[i]));
    }
}
