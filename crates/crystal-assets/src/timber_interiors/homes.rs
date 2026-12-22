//! Room-specific furniture and movement on installed private home sheets.
use anyhow::{Context, Result, ensure};

use super::{Cell, Collection, Interior, Room, drawings};
use crate::GameDataSet;

mod broad;
mod business;
mod compact;
mod saint_paul;
mod town;
mod urban;

struct Plan<'a> {
    width: usize,
    height: usize,
    cells: &'a mut [Option<Cell>],
    art: &'static Collection,
    openings: Vec<u8>,
    missing: Option<&'static str>,
    changed: bool,
}

impl Plan<'_> {
    fn palette(&mut self, key: &'static str) {
        if let Some(palette) = self.art.palettes.get(key) {
            for cell in self.cells.iter_mut().flatten() {
                cell.palette = palette;
            }
            self.changed = true;
        } else {
            self.missing = Some(key);
        }
    }

    fn tile(&self, x: usize, y: usize) -> &'static str {
        self.cells[y * self.width + x].map_or("", |cell| cell.name)
    }

    fn paint(&mut self, x: usize, y: usize, name: &'static str) {
        if let (Some(cell), Some(tile)) = (
            &mut self.cells[y * self.width + x],
            self.art.tiles.get(name),
        ) {
            cell.name = name;
            cell.tile = tile;
            self.changed = true;
        } else {
            self.missing = Some(name);
        }
    }

    fn classic(&mut self, x: usize, y: usize, name: &'static str) {
        let cell = &mut self.cells[y * self.width + x];
        if cell
            .as_mut()
            .and_then(|c| c.set_finish(self.art, name, c.palette))
            .is_none()
        {
            self.missing = Some(name);
        }
    }

    fn open(&mut self, x: usize, y: usize, name: &'static str) {
        self.paint(x, y, name);
        self.openings[y / 2 * (self.width / 2) + x / 2] |= 1 << (2 * (y % 2) + x % 2);
    }
}

pub(super) fn furnish(
    art: &'static Collection,
    interior: &mut Interior,
    name: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<Vec<u8>>> {
    let mut plan = Plan {
        width: width * 2,
        height: blocks.len() / width * 2,
        cells: &mut interior.cells,
        art,
        openings: vec![0; blocks.len()],
        missing: None,
        changed: false,
    };
    compact::furnish(name, &mut plan);
    town::furnish(name, &mut plan);
    broad::furnish(name, &mut plan);
    urban::furnish(name, &mut plan);
    business::furnish(name, &mut plan);
    saint_paul::furnish(name, &mut plan);
    if let Some(tile) = plan.missing {
        anyhow::bail!("missing {name} illustration {tile}");
    }
    if !plan.changed {
        return Ok(None);
    }
    for (i, cell) in plan.cells.iter_mut().enumerate() {
        let index = i / plan.width / 2 * width + i % plan.width / 2;
        if plan.openings[index] != 0
            && let Some(cell) = cell
        {
            cell.block = blocks[index];
        }
    }
    Ok(Some(plan.openings))
}

// The empty surround repeats a single solid block. Each combination of
// opened quadrants gets its own unused collision slot in that home's bank.
const SURROUND: u16 = 51;
const FURNITURE: u16 = 60;
// Private sheets reserve the final 13 base addresses before the first
// illustration split. Repeated tables and cabinets need only one open
// variant each. Surround variants are allocated in scan order.
const REPEATED: [u16; 4] = [1, 2, 6, 7];

fn shadow(room: &Room) -> Option<u16> {
    room.blocks.iter().find_map(|(key, names)| {
        names
            .iter()
            .all(|name| name == "shadow")
            .then(|| u16::from_str_radix(key, 16).ok())
            .flatten()
    })
}

pub(super) fn project(
    art: &'static Collection,
    room: &Room,
    name: &str,
    bank: &str,
    width: usize,
    blocks: &[u16],
) -> Result<Option<(Interior, Vec<u8>)>> {
    let sheet = room.sheet_id(name);
    let installed = Some(bank) == sheet.strip_suffix("_timber");
    if !installed && bank != sheet {
        return Ok(room
            .project(art, name, bank, width, blocks)
            .map(|room| (room, vec![])));
    }
    let mut original = blocks.to_vec();
    for block in &mut original {
        if (SURROUND..FURNITURE).contains(block) {
            let Some(id) = shadow(room) else {
                return Ok(None);
            };
            *block = id;
        } else if (FURNITURE..64).contains(block) {
            *block = REPEATED[usize::from(*block - FURNITURE)];
        }
    }
    let exact = room.project(art, name, bank, width, &original);
    let fallback = exact.is_none();
    let mut interior = if let Some(exact) = exact {
        exact
    } else if installed && let Some(legacy) = relocated(art, room, sheet, width, &original) {
        legacy
    } else {
        return Ok(None);
    };
    match furnish(art, &mut interior, name, width, blocks)? {
        Some(mask) => Ok(Some((interior, mask))),
        None if fallback => {
            // Relocated splits only had a native pack image before the
            // classic finish. Keep that image for the modeled view.
            if !interior.cells.iter().flatten().any(|cell| cell.has_finish()) {
                return Ok(None);
            }
            for cell in interior.cells.iter_mut().flatten() {
                *cell = cell.into_classic();
            }
            Ok(Some((interior, vec![])))
        }
        None => Ok(Some((interior, vec![]))),
    }
}

// A few apartments reuse private split IDs at new addresses. Follow the
// actual installed ID, never the drawing formerly at that coordinate.
fn relocated(
    art: &'static Collection,
    room: &Room,
    sheet: String,
    width: usize,
    blocks: &[u16],
) -> Option<Interior> {
    let first = if room.source == "house" { 65 } else { 64 };
    let mut cells = vec![None; blocks.len() * 4];
    for (index, &id) in blocks.iter().enumerate() {
        let names = if id < first {
            room.blocks.get(&format!("{id:02x}"))?
        } else {
            &room.details.get(usize::from(id - first))?.3
        };
        for (q, name) in names.iter().enumerate() {
            let x = index % width * 2 + q % 2;
            let y = index / width * 2 + q / 2;
            cells[y * width * 2 + x] = Some(art.cell(name, id, &room.palette)?);
        }
    }
    Some(Interior {
        sheet: Some(sheet),
        cells,
    })
}

/// Open only former walls in dedicated residential sheets. Existing
/// walkable positions, interactive collisions and event coordinates survive.
///
/// # Errors
/// Returns an error for missing artwork or malformed private collision data.
pub fn open_residential_aisles(data: &mut GameDataSet) -> Result<()> {
    for (name, map) in &mut data.maps {
        let bank = &map.attributes.tileset_name;
        if !bank.starts_with("mn_home_") {
            continue;
        }
        let art = drawings()?;
        let Some(room) = art.rooms.get(name) else {
            continue;
        };
        let width = usize::from(map.attributes.width);
        if width == 0 || map.blocks.is_empty() || !map.blocks.len().is_multiple_of(width) {
            continue;
        }
        let Some((_, masks)) = project(art, room, name, bank, width, &map.blocks)? else {
            continue;
        };
        let collision = &mut data
            .tilesets
            .get_mut(bank)
            .context("home tileset")?
            .collision;
        let surround = shadow(room);
        let mut variants = Vec::new();
        for (index, mask) in masks.into_iter().enumerate().filter(|(_, m)| *m != 0) {
            let id = map.blocks[index];
            let mut cells = collision
                .get(&format!("{id:02x}"))
                .with_context(|| format!("{name} block {id}"))?
                .clone();
            ensure!(cells.len() == 4, "invalid collision in {name}");
            for (q, cell) in cells.iter_mut().enumerate() {
                if mask & (1 << q) != 0 && cell == "WALL" {
                    *cell = "FLOOR".into();
                }
            }
            if Some(id) == surround {
                if !variants.contains(&mask) {
                    variants.push(mask);
                }
                let slot = variants
                    .iter()
                    .position(|m| *m == mask)
                    .context("missing surround")?;
                ensure!(
                    slot < usize::from(FURNITURE - SURROUND),
                    "too many surrounds in {name}"
                );
                map.blocks[index] = SURROUND + slot as u16;
            } else if let Some(slot) = REPEATED.iter().position(|block| *block == id) {
                map.blocks[index] = FURNITURE + slot as u16;
            }
            collision.insert(format!("{:02x}", map.blocks[index]), cells);
        }
    }
    Ok(())
}
