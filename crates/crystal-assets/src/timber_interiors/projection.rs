//! Resolve the same illustrated floor plan on native, Mothlight and timber
//! sheets. A different footprint or split order keeps the pack's own artwork.

use anyhow::{Context, Result, ensure};

use super::{Collection, Palette, PublicRoom, Room, Tile, drawings};
use crate::minnesota_talk::mankato_valley::interiors;
use crate::minnesota_talk::neighborhood_homes::interiors as neighborhood;

mod mankato;
mod neighborhood_homes;
mod shop;
mod station;
mod visitor;
mod workshops;

/// Matching furniture and floor cells in row-major order at movement resolution.
pub struct Interior {
    /// Virtual sheet for a complete home. Public interiors retain their own shapes.
    pub sheet: Option<String>,
    /// Unpainted cells continue to use the installed art, including animations.
    pub cells: Vec<Option<Cell>>,
}

/// One 16-pixel illustration and the original geometry beneath the artwork.
#[derive(Clone, Copy)]
pub struct Cell {
    /// Tile drawing, used to identify shaped furniture in the 3D view.
    pub name: &'static str,
    /// Original metatile before a room-specific drawing split.
    pub block: u16,
    pub(super) tile: &'static Tile,
    pub(super) palette: &'static Palette,
    chair_back: Option<&'static Tile>,
    classic: Classic,
}

#[derive(Clone, Copy)]
enum Classic {
    Shared,
    Only,
    Replacement {
        name: &'static str,
        tile: &'static Tile,
        palette: &'static Palette,
    },
}

/// A native 8-pixel tile with its four RGB555 colors.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
pub struct Glyph {
    /// Row-major two-bit pixel indices.
    pub indices: [u8; 64],
    /// Four RGB triples in 5-bit component space.
    pub colors: [u8; 12],
}

impl Cell {
    /// Whether the modeled view should retain the underlying pack tile.
    pub fn classic_only(self) -> bool {
        matches!(self.classic, Classic::Only)
    }

    /// Whether this cell has a distinct flat illustration.
    pub fn has_finish(self) -> bool {
        matches!(self.classic, Classic::Replacement { .. })
    }

    pub(super) fn into_classic(self) -> Self {
        Self {
            classic: Classic::Only,
            ..self.classic()
        }
    }

    pub(super) fn set_classic(
        &mut self,
        art: &'static Collection,
        name: &str,
        palette: &str,
    ) -> Option<()> {
        self.set_finish(art, name, art.palettes.get(palette)?)
    }

    pub(super) fn set_finish(
        &mut self,
        art: &'static Collection,
        name: &str,
        palette: &'static Palette,
    ) -> Option<()> {
        let (name, tile) = art.tiles.get_key_value(name)?;
        if self.classic_only() {
            self.name = name;
            self.tile = tile;
            self.palette = palette;
        } else {
            self.classic = Classic::Replacement { name, tile, palette };
        }
        self.chair_back = None;
        Some(())
    }

    /// The flat drawing for this location. The original cell retains the
    /// fixture and floor geometry used by the modeled view.
    pub fn classic(self) -> Self {
        match self.classic {
            Classic::Replacement { name, tile, palette } => Self {
                name,
                tile,
                palette,
                classic: Classic::Only,
                ..self
            },
            _ => self,
        }
    }

    /// The four 8-pixel drawings in top-left, top-right, bottom-left, bottom-right order.
    pub fn glyphs(self) -> [Glyph; 4] {
        std::array::from_fn(|i| {
            let ink = self.tile.inks.as_bytes()[i] - b'0';
            Glyph {
                colors: self.palette[usize::from(ink)],
                indices: std::array::from_fn(|p| {
                    let row = &self.tile.rows[i / 2 * 8 + p / 8];
                    row.as_bytes()[i % 2 * 8 + p % 8] - b'0'
                }),
            }
        })
    }

    /// Narrow edge of a walkable floor in the classic cutaway view.
    /// A solid post can use the same drawing, so callers check collision first.
    pub fn walkable_border(self) -> Option<[Glyph; 4]> {
        let (west, east, south) = match self.name {
            "oakWest" | "oakWestShade" | "galleryWest" | "galleryWestShade" => (true, false, false),
            "oakEast" | "oakEastShade" | "galleryEast" | "galleryEastShade" => (false, true, false),
            "oakWestCorner" | "galleryWestCorner" => (true, false, true),
            "oakEastCorner" | "galleryEastCorner" => (false, true, true),
            "joistsSW" | "joistsSE" | "hallRail" => (false, false, true),
            _ => return None,
        };
        Some(std::array::from_fn(|i| Glyph {
            colors: self.palette[usize::from(self.name.starts_with("oak") || self.name.starts_with("joists"))],
            indices: std::array::from_fn(|p| {
                let x = i % 2 * 8 + p % 8;
                let y = i / 2 * 8 + p / 8;
                if west && x == 0 || east && x == 15 || south && y == 15 {
                    3
                } else if west && x == 1 || east && x == 14 || south && y == 14 || y == 7 {
                    2
                } else {
                    1
                }
            }),
        }))
    }

    /// The bottom two glyphs when a chair overlaps this cell in classic view.
    /// Index zero leaves actors visible. The 3D view uses the bare floor
    /// and the actual height of the neighbouring furniture instead.
    pub fn overhang(self) -> Option<[Glyph; 2]> {
        let tile = self.chair_back?;
        let [_, _, mut left, mut right] = Self { tile, ..self }.glyphs();
        // In the background pass the transparent ink is visible floor.
        // Keep the room's own plank colour between the chair posts.
        let wood = self.palette[usize::from(self.tile.inks.as_bytes()[2] - b'0')];
        for glyph in [&mut left, &mut right] {
            glyph.colors[..3].copy_from_slice(&wood[3..6]);
        }
        Some([left, right])
    }
}

impl Collection {
    pub(super) fn classic_cell(
        &'static self,
        name: &str,
        block: u16,
        palette: &str,
    ) -> Option<Cell> {
        let mut cell = self.cell(name, block, palette)?;
        cell.classic = Classic::Only;
        Some(cell)
    }

    pub(super) fn cell(&'static self, name: &str, block: u16, palette: &str) -> Option<Cell> {
        let (name, tile) = self.tiles.get_key_value(name)?;
        Some(Cell {
            name,
            block,
            tile,
            palette: self.palettes.get(palette)?,
            chair_back: None,
            classic: Classic::Shared,
        })
    }

    // The three service sheets split the mural, nurse's plant and counter
    // in different orders. Paint only the shared lobby, leaving the local
    // panorama, enamel emblem, regional equipment, seating and exits intact.
    fn clinic_lobby(&'static self, blocks: &[u16], cells: &mut [Option<Cell>]) -> Option<()> {
        let (plan, []) = blocks.as_chunks::<5>() else {
            return Some(());
        };
        let [wall, counter, seal, door] = plan else {
            return Some(());
        };
        let split = match (*wall, *counter) {
            ([1, 2, 3, 0x40, 0x41], [5, 6, 7, 4, 12]) => 0x42,
            ([1, 2, 0x40, 0x41, 0x42], [5, 6, 7, 4, 12]) => 0x43,
            ([1, 2, 0x40, 0x41, 0x42], [0x43, 0x44, 0x45, 4, 12]) => 0x46,
            _ => return Some(()),
        };
        if *seal != [4, split, split + 1, split + 2, 0x2f]
            || *door != [0x12, 0x11, 0x27, 0x2e, 0x2f]
        {
            return Some(());
        }
        for (index, slot) in cells.iter_mut().enumerate() {
            let (x, y) = (index % 10, index / 10);
            let (name, palette) = match (x, y) {
                (2, 0) => ("pulseLeft", "clinicPorcelain"),
                (3, 0) => ("heartLeft", "clinicPorcelain"),
                (4, 0) => ("heartRight", "clinicPorcelain"),
                (5, 0) => ("pulseRight", "clinicPorcelain"),
                (9, 0) => ("clinicMonitor", "clinicDesk"),
                (9, 1) => ("clinicKeyboard", "clinicDesk"),
                (2, 1) => ("clinicConsole", "clinicDesk"),
                (3 | 4 | 6..=8, 1) => ("porcelainWall", "clinicPorcelain"),
                // Only the unsplit bank has the stock plant. The other banks
                // put local kit (mittens, books, tools) on this return.
                (5, 1) if wall[2] == 3 => ("deskPlanter", "clinicDesk"),
                (0, 2) => ("deskLeft", "clinicDesk"),
                (1, 2) => ("deskTray", "clinicDesk"),
                (2, 2) => ("deskRegister", "clinicDesk"),
                (3, 2) => ("deskFront", "clinicDesk"),
                (4, 2) => ("deskBell", "clinicDesk"),
                (5, 2) => ("deskEnd", "clinicDesk"),
                (0..=4, 3) => ("porcelainShade", "clinicPorcelain"),
                (5, 3) => ("porcelainEnd", "clinicPorcelain"),
                (3 | 4, 4 | 5) | (0 | 3 | 4, 7) => continue,
                (_, 2..=7) if slot.is_none() => ("porcelain", "clinicPorcelain"),
                _ => continue,
            };
            *slot = Some(self.cell(name, plan[y / 2][x / 2], palette)?);
        }
        Some(())
    }
}

impl Interior {
    // A pair of chairs tucked under a dining table. The seat stays inside
    // the existing table collision. Only the back rises into the aisle.
    fn seat_tables(&mut self, stride: usize, chair: &'static Tile) {
        for index in stride..self.cells.len() - 1 {
            if (index + 1).is_multiple_of(stride) {
                continue;
            }
            let [Some(left), Some(right)] = &self.cells[index..index + 2] else {
                continue;
            };
            let (left, right) = (left.classic(), right.classic());
            let dining = left.name.starts_with("leftBench") && right.name.starts_with("rightBench");
            if !dining && (left.name, right.name) != ("winonaTableNW", "winonaTableNE") {
                continue;
            }
            // Workbenches, rugs and built-in counters can also directly
            // adjoin a table. Leave both halves clear in those arrangements.
            let aisle = &mut self.cells[index - stride..index - stride + 2];
            if aisle
                .iter()
                .all(|slot| slot.is_some_and(|cell| is_plank(cell.classic().name)))
            {
                for floor in aisle.iter_mut().flatten() {
                    floor.chair_back = Some(chair);
                }
            }
        }
    }
}

fn is_plank(name: &str) -> bool {
    matches!(
        name,
        "oakBoard"
            | "oakJoin"
            | "oakShade"
            | "oakShadeJoin"
            | "pine"
            | "ash"
            | "pineShade"
            | "ashShade"
            | "pavers"
            | "paversShade"
            | "herringbone"
            | "herringboneShade"
            | "winonaMapleA"
            | "winonaMapleB"
            | "winonaMapleC"
            | "winonaMapleD"
    )
}

impl Room {
    pub(super) fn project(
        &self,
        art: &'static Collection,
        map: &str,
        tileset: &str,
        width: usize,
        blocks: &[u16],
    ) -> Option<Interior> {
        let sheet = self.sheet_id(map);
        // The two preview editions predate source-qualified names and forked
        // only a subset of the same addresses, in the same authored order.
        let preview = tileset
            .strip_prefix("mn_home_")
            .is_some_and(|id| id.eq_ignore_ascii_case(map.trim_start_matches("Mn")));
        let splits = if tileset == self.source {
            0
        } else if tileset == sheet {
            self.details.len()
        } else if preview || Some(tileset) == sheet.strip_suffix("_timber") {
            self.original_splits
        } else {
            return None;
        };
        // The house family has one extra collision block before the private
        // artwork. The other three families have the original 64 blocks.
        let mut next_split = if self.source == "house" { 65 } else { 64 };
        let mut layout = vec![None; blocks.len()];
        for (i, (x, y, key, quadrants)) in self.details.iter().enumerate() {
            if *x >= width || *y >= blocks.len() / width {
                return None;
            }
            let index = y * width + x;
            let base = u16::from_str_radix(key, 16).ok()?;
            let expected = if i < splits && (!preview || blocks[index] != base) {
                let split = next_split;
                next_split += 1;
                split
            } else {
                base
            };
            if blocks[index] != expected || layout[index].replace((base, quadrants)).is_some() {
                return None;
            }
        }
        let mut cells = vec![None; blocks.len() * 4];
        for (index, &id) in blocks.iter().enumerate() {
            let (block, names) = match layout[index] {
                Some(detail) => detail,
                None => (id, self.blocks.get(&format!("{id:02x}"))?),
            };
            for (q, name) in names.iter().enumerate() {
                let x = index % width * 2 + q % 2;
                let y = index / width * 2 + q / 2;
                cells[y * width * 2 + x] = Some(art.cell(name, block, &self.palette)?);
            }
        }
        Some(Interior {
            sheet: Some(sheet),
            cells,
        })
    }
}

impl PublicRoom {
    fn project(
        &self,
        art: &'static Collection,
        tileset: &str,
        width: usize,
        blocks: &[u16],
        layout: &[u8],
    ) -> Option<Interior> {
        if self.source != tileset && self.legacy.as_deref() != Some(tileset) {
            return None;
        }
        let mut cells = vec![None; blocks.len() * 4];
        // The original clinic already has the recessed 16x16 bay used by
        // the six healing sprites and the 3D enclosure. Give the repainted
        // cabinet the same opening and lamp strip on installed sheets.
        if tileset.starts_with("mn_clinic_") && blocks[0] == 1 {
            for (index, name) in [
                (0, "clinicMachineNW"),
                (1, "clinicMachineNE"),
                (width * 2, "clinicMachineSW"),
                (width * 2 + 1, "clinicMachineSE"),
            ] {
                cells[index] = Some(art.cell(name, 1, "clinicDesk")?);
            }
        }
        // Preserve the local finish on the wall and use the full merchandise
        // palette on the sales floor, including the department counters.
        let details = self.details.iter().map(|p| (p, self.palette.as_str()));
        let stock = self.stock.iter().map(|p| (p, "generalStore"));
        for ((x, y, address, name), palette) in details.chain(stock) {
            if *x >= width * 2 || *y >= blocks.len() / width * 2 {
                return None;
            }
            let block = blocks[y / 2 * width + x / 2];
            let matches = address
                .split('/')
                .any(|id| u16::from_str_radix(id, 16) == Ok(block));
            let slot = &mut cells[y * width * 2 + x];
            if !matches || slot.is_some() {
                return None;
            }
            *slot = Some(art.cell(name, block, palette)?);
        }
        for (x, y, address, name, palette) in &self.palette_details {
            if *x >= width * 2 || *y >= blocks.len() / width * 2 {
                return None;
            }
            let block = blocks[y / 2 * width + x / 2];
            let matches = address.split('/').any(|id| u16::from_str_radix(id, 16) == Ok(block));
            let slot = &mut cells[y * width * 2 + x];
            if !matches || slot.is_some() {
                return None;
            }
            *slot = Some(art.cell(name, block, palette)?);
        }
        if !self.stock.is_empty() {
            shop::furnish(art, width, blocks, layout, &mut cells, self.side_counter)?;
            if let Some(finish) = &self.floor_palette {
                let palette = art.palettes.get(finish)?;
                for cell in cells.iter_mut().flatten() {
                    if cell.name.starts_with("storeOak") {
                        cell.palette = palette;
                    }
                }
            }
        }
        if width == 5 && tileset.starts_with("mn_clinic_") {
            art.clinic_lobby(blocks, &mut cells)?;
        }
        Some(Interior { sheet: None, cells })
    }
}

/// Match an immutable room to the current pack's metatiles, without changing
/// map data, player positions, collision or the pack's save identity.
/// Pass the sheet's 4×4 metatile bytes in `layout` so boards can follow the
/// original floor through mixed blocks. Other interiors accept an empty slice.
/// Returns `None` when a different edition uses another layout.
///
/// # Errors
/// Returns an error if the built-in drawing collection is malformed.
pub fn resolve(
    map: &str, tileset: &str, width: usize, blocks: &[u16], layout: &[u8],
) -> Result<Option<Interior>> {
    let mut base=resolve_before_household_variety(map,tileset,width,blocks,layout)?;
    if let Some(room)=&mut base {
        let art=drawings()?;
        super::household_variety::apply(art,map,width,room)?;
        super::field_architecture::apply(art,map,room)?;
        super::duluth_shops::apply(art,map,tileset,width,blocks,room)?;
        super::training_courts::apply(art,map,tileset,width,blocks,room)?;
        super::department_venues::apply(art,map,tileset,width,blocks,room)?;
        super::fossil_lab_craft::apply(art,map,tileset,width,blocks,room)?;
        super::capitol_archives::apply(art,map,tileset,width,blocks,room)?;
        // A borrowed illustration may use a completely different fixture.
        // Resolve it after the expansion and service sheets have supplied
        // their full classic drawing. Keep installed block identities in 3D.
        if matches!(
            (map, width, blocks.len()),
            ("MnMankatoBakery" | "MnMankatoCampusHall" | "MnStPaulEastWorkshop", 12, 72)
                | ("MnMankatoPress", 11, 44)
                | ("MnMinneapolisArtsStudio" | "MnMinneapolisCommunityKitchen" | "MnMinneapolisPatternStudio", 10, 40)
                | ("MnMinneapolisFieldClub", 10, 50)
                | ("MnMinneapolisMusicRoom", 10, 70)
                | ("MnMinneapolisToolWorkshop", 12, 48)
                | ("MnMinneapolisPrintShop", 8, 32)
        ) {
            for cell in room.cells.iter_mut().flatten() {
                *cell = cell.into_classic();
            }
        }
    }
    Ok(base)
}

/// The exact renderer preimage immediately before household and architecture
/// finishes. This shares the production resolver stages; native integration
/// receipts use it to distinguish a flat finish from the existing model
/// owner rather than assuming their names have to be identical.
#[doc(hidden)]
pub fn resolve_before_household_variety(
    map: &str, tileset: &str, width: usize, blocks: &[u16], layout: &[u8],
) -> Result<Option<Interior>> {
    if matches!(map,"MnBemidjiGym"|"MnBrainerdGym") {
        if let Some(room)=super::northern_gyms::project(drawings()?,map,tileset,width,blocks)? {return Ok(Some(room));}
    }
    if crate::service_interiors::plan(map).is_some() {
        let art = drawings()?;
        if let Some(interior) = super::service::project(art, map, tileset, width, blocks, layout)? {
            return Ok(Some(interior));
        }
    }
    let mut base = resolve_prior(map, tileset, width, blocks, layout)?;
    let art=drawings()?;
    super::dungeon_quality::project(art, map, tileset, width, blocks, &mut base)?;
    super::cup_courts::project(art,map,tileset,width,blocks,layout,&mut base)?;
    if let Some(room)=&mut base {
        super::river_archive::apply(art, map, tileset, width, blocks, room)?;
        super::foundry_craft::apply(art, map, tileset, width, blocks, room)?;
        super::campus_library::apply(art, map, tileset, width, blocks, room)?;
    }
    Ok(base)
}

pub(super) fn resolve_prior(
    map: &str,
    tileset: &str,
    width: usize,
    blocks: &[u16],
    layout: &[u8],
) -> Result<Option<Interior>> {
    if let Some(plan) = crate::residential_quality::plan(map)
        && plan.bank == tileset
        && usize::from(plan.width) == width
        && plan.blocks == blocks
    {
        let old_width = usize::from(plan.old_width);
        let base = resolve_base(map, tileset, old_width, &plan.old, layout)?;
        let old_cols = old_width * 2;
        let cols = width * 2;
        let art = drawings()?;
        let mut cells = vec![None; plan.draw.len()];
        let mut sheet = None;
        if let Some(base) = base {
            ensure!(base.cells.len() == plan.old.len() * 4, "residential base extent {map}");
            if width == old_width {
                sheet = base.sheet;
            }
            for (y, row) in base.cells.chunks_exact(old_cols).enumerate() {
                for (x, &cell) in row.iter().enumerate() {
                    let mut cell = cell;
                    if let Some(cell) = &mut cell {
                        cell.block = blocks[y / 2 * width + x / 2];
                    }
                    cells[y * cols + x] = cell;
                }
            }
        }
        for (i, finish) in plan.draw.iter().enumerate() {
            if let Some(finish) = finish {
                let (name, palette) = finish.split_once('|').context("residential art pair")?;
                let (x, y) = (i % cols, i / cols);
                let block = blocks[y / 2 * width + x / 2];
                cells[i] = Some(art.classic_cell(name, block, palette)
                    .with_context(|| format!("residential illustration {map}/{name}/{palette}"))?);
            }
        }
        return Ok(Some(Interior { sheet, cells }));
    }
    resolve_base(map, tileset, width, blocks, layout)
}

fn resolve_base(
    map: &str,
    tileset: &str,
    width: usize,
    blocks: &[u16],
    layout: &[u8],
) -> Result<Option<Interior>> {
    if (!map.starts_with("Mn") && !crate::link_club::is_link_club_map(map))
        || width == 0
        || blocks.is_empty()
        || !blocks.len().is_multiple_of(width)
    {
        return Ok(None);
    }
    let art = drawings()?;
    if let Some(room) = workshops::project(art, map, tileset, width, blocks)? {
        return Ok(Some(room));
    }
    if let Some(room) = super::quality::project(art, map, tileset, width, blocks, layout)? {
        return Ok(Some(room));
    }
    if let Some(room) = super::landmark_rooms::project(art, map, tileset, width, blocks)? {
        return Ok(Some(room));
    }
    if let Some(plan) = super::district_landmarks::plan(map)
        && let Some(interior) = plan.project(art, tileset, width, blocks)?
    {
        return Ok(Some(interior));
    }
    if let Some(plan) = super::st_cloud::plan(map)
        .or_else(|| super::duluth::plan(map))
        .or_else(|| super::ore_ship::plan(map))
        .or_else(|| super::manor::plan(map))
    {
        return plan.project(map, art, tileset, width, blocks);
    }
    let mut interior = if let Some(room) = super::northern_towns::plan(map) {
        room.project(art, tileset, width, blocks)?
    } else if let Some(home) = super::brainerd::home(map) {
        home.project(art, tileset, width, blocks)?
    } else if let Some(plan) = art.minneapolis.get(map)
        && plan.fits(tileset, width, blocks)
    {
        let foyer = art.foyer(map)
            .and_then(|room| room.project(art, tileset, width, blocks, layout));
        plan.project(art, map, foyer)
    } else if map == "MnBrainerdRangerStation" {
        station::project(art, tileset, width, blocks)?
    } else if map == "MnBoundaryVisitorCenter" {
        visitor::project(art, tileset, width, blocks)?
    } else if super::headquarters(map) {
        super::hq::project(art, map, tileset, width, blocks)
    } else if let Some(template) = interiors::template(map, blocks) {
        mankato::project(art, map, template, tileset, width, blocks)?
    } else if let Some(template) = neighborhood::template(map, width, blocks) {
        neighborhood_homes::project(art, map, template, tileset, width, blocks)?
    } else if let Some(room) = art.rooms.get(map) {
        super::homes::project(art, room, map, tileset, width, blocks)?.map(|(room, _)| room)
    } else if let Some(room) = art.foyer(map) {
        let mut interior = room.project(art, tileset, width, blocks, layout);
        if map == "MnR01Farmhouse" && let Some(farm) = &mut interior {
            super::homes::furnish(art, farm, map, width, blocks)?;
        }
        interior
    } else {
        None
    };
    super::saint_paul::furnish(art, map, tileset, width, blocks, &mut interior)?;
    super::duluth_rooms::furnish(art, map, tileset, width, blocks, &mut interior)?;
    super::mill_rooms::furnish(art, map, tileset, width, blocks, &mut interior)?;
    super::field_rooms::furnish(art, map, tileset, width, blocks, &mut interior)?;
    if let Some(room) = &mut interior
        && (room.sheet.is_some() || map == "MnWinonaHome1F")
    {
        let chair = art.tiles.get("chairBack").context("missing chair back")?;
        room.seat_tables(width * 2, chair);
    }
    Ok(interior)
}

#[cfg(test)]
mod tests {
    use super::{drawings, resolve};
    use anyhow::{Context, Result, ensure};

    #[test]
    fn clinic_floor_stops_at_fixtures_and_the_exit_mat() -> Result<()> {
        let mut blocks = [
            1, 2, 3, 0x40, 0x41, 5, 6, 7, 4, 12, 4, 0x42, 0x43, 0x44, 0x2f, 0x12, 0x11, 0x27, 0x2e,
            0x2f,
        ];
        let lobby = |blocks: &[u16]| {
            resolve(
                "MnRochesterPokecenter1F",
                "mn_clinic_rochesterpokecenter1f",
                5,
                blocks,
                &[],
            )
        };
        let room = lobby(&blocks)?.context("clinic")?;
        let tile = |x: usize, y: usize| room.cells[y * 10 + x].map(|c| c.name);
        assert_eq!(tile(3, 6), Some("porcelain"));
        assert_eq!(tile(4, 6), Some("porcelain"));
        assert_eq!(tile(7, 5), Some("chairTowel"));
        assert_eq!(tile(3, 2), Some("deskFront"));
        assert_eq!(tile(5, 1), Some("deskPlanter"));
        assert_eq!(tile(9, 1), Some("clinicKeyboard"));
        for cell in &room.cells[13..15] {
            let floor = cell.context("nurse aisle")?;
            assert_eq!(floor.name, "porcelainWall");
            assert!(floor.overhang().is_none());
        }
        for (x, y) in [(3, 7), (4, 7), (0, 7), (3, 4), (7, 0)] {
            assert_eq!(tile(x, y), None, "installed art at {x},{y}");
        }
        blocks[16] = 4;
        assert!(lobby(&blocks)?.context("different entrance")?.cells[63].is_none());
        Ok(())
    }

    #[test]
    fn clinic_cabinet_requires_the_repainted_sheet_and_machine_block() -> Result<()> {
        const NAME: &str = "MnRochesterPokecenter1F";
        const SHEET: &str = "mn_clinic_rochesterpokecenter1f";
        let mut blocks = [0x0c; 20];
        blocks[0] = 1;
        // This clinic has two pairs of waiting-room seats.
        blocks[13..15].copy_from_slice(&[0x44, 0x2f]);
        blocks[18..20].copy_from_slice(&[0x2e, 0x2f]);
        let machine = |bank, blocks: &[u16]| -> Result<_> {
            let room = resolve(NAME, bank, 5, blocks, &[])?.context("clinic plan")?;
            Ok([0, 1, 10, 11].map(|i| room.cells[i].map(|c| c.name)))
        };
        assert_eq!(
            machine(SHEET, &blocks)?,
            [
                "clinicMachineNW",
                "clinicMachineNE",
                "clinicMachineSW",
                "clinicMachineSE"
            ]
            .map(Some)
        );
        assert_eq!(machine("pokecenter", &blocks)?, [None; 4]);
        blocks[0] = 0x0c;
        assert_eq!(machine(SHEET, &blocks)?, [None; 4]);
        Ok(())
    }

    #[test]
    fn displayed_inks_match_the_native_two_bit_planes() -> Result<()> {
        let art = drawings()?;

        for (name, tile) in &art.tiles {
            let cell = art.cell(name, 0, "baptism").context("missing cabin ink")?;
            for (q, display) in cell.glyphs().iter().enumerate() {
                let (ink, bytes) = tile.glyph(q % 2, q / 2)?;
                assert_eq!(display.colors, cell.palette[usize::from(ink)]);
                for (p, &index) in display.indices.iter().enumerate() {
                    let bit = 7 - p % 8;
                    let byte = p / 8 * 2;
                    let expected =
                        ((bytes[byte] >> bit) & 1) | (((bytes[byte + 1] >> bit) & 1) << 1);
                    assert_eq!(index, expected, "{name} quadrant {q} pixel {p}");
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "needs CRYSTAL_RENDER_TEST_PACK pointing at Gyms v01 or Mothlight"]
    fn timber_rooms_fit_the_installed_collision_and_scenery() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").context("Minnesota test pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let data = pack.data();
        let art = drawings()?;

        let halls = pack
            .identity()?
            .runtime_modpack_id
            .split('+')
            .any(|id| id == "northstar-halls-v1");
        for name in art.rooms.keys().chain(art.public.keys()) {
            let map = &data.maps[name];
            let tileset = &map.attributes.tileset_name;
            let width = usize::from(map.attributes.width);
            let path = format!("data/tilesets/{tileset}_metatiles.bin");
            let layout = pack
                .runtime_files()
                .get(&path)
                .map_or(&[][..], Vec::as_slice);
            let plan = resolve(name, tileset, width, &map.blocks, layout)?;
            if name == "MnLeagueLobby" && width == 5 {
                // The expanded hall is installed by the runtime after pack verification.
                assert!(plan.is_none(), "reception furniture over the old gatehouse");
                continue;
            }
            if halls && name == "MnStPaulGym" {
                // The new hall retains the sheet name but replaces the
                // chandelier and desk blocks with its own puzzle layout.
                assert!(plan.is_none(), "old furniture over the new St. Paul course");
                continue;
            }
            let room = plan.with_context(|| format!("unmatched plan for {name} on {tileset}"))?;
            assert_eq!(room.cells.len(), map.blocks.len() * 4);
            // Every sales floor has one 2×2 enamel inlay. Count all remaining
            // floor, including the narrow strips beside shelves and stairs.
            if art.public.get(name).is_some_and(|r| !r.stock.is_empty()) {
                let floor = map
                    .blocks
                    .iter()
                    .flat_map(|id| &data.tilesets[tileset].collision[&format!("{id:02x}")])
                    .filter(|token| token.as_str() == "FLOOR")
                    .count();
                let oak = room
                    .cells
                    .iter()
                    .flatten()
                    .filter(|cell| cell.name.starts_with("storeOak"))
                    .count();
                assert_eq!(oak + 4, floor, "incomplete floor in {name}");
            }
            let mut count = 0;
            for (index, cell) in room.cells.iter().enumerate() {
                let Some(cell) = cell else { continue };
                count += 1;
                let x = index % (width * 2);
                let y = index / (width * 2);
                let id = map.blocks[y / 2 * width + x / 2];
                if cell.chair_back.is_some() {
                    let collision = &data.tilesets[tileset].collision[&format!("{id:02x}")];
                    assert_eq!(collision[y % 2 * 2 + x % 2], "FLOOR", "{name} seat");
                    for mask in cell.overhang().context("chair glyphs")? {
                        assert_eq!(mask.indices[..24], [0; 24], "{name} above chair");
                        assert!(mask.indices[24..].contains(&3), "{name} chair rail");
                    }
                }
                if let Some(home) = art.rooms.get(name) {
                    assert_eq!(
                        data.tilesets[tileset].collision[&format!("{id:02x}")],
                        data.tilesets[&home.source].collision[&format!("{:02x}", cell.block)],
                        "moved home fixture in {name} at {x},{y}"
                    );
                } else if cell.name.starts_with("porcelain")
                    || cell.name.starts_with("storeOak")
                {
                    // Floor can run under actors and passive arrival markers.
                    assert_eq!(
                        data.tilesets[tileset].collision[&format!("{id:02x}")][y % 2 * 2 + x % 2],
                        "FLOOR",
                        "floor covered a fixture at {name} {x},{y}"
                    );
                } else if !matches!(
                    name.as_str(),
                    "MnWinonaHome1F" | "MnWinonaHome2F" | "MnR01Farmhouse"
                        | "MnMinneapolisRiverInn" | "MnMinneapolisFoundryMuseum" | "MnLeagueLobby"
                ) {
                    if tileset.starts_with("mn_shop_") {
                        let collision = &data.tilesets[tileset].collision[&format!("{id:02x}")];
                        assert!(
                            matches!(collision[y % 2 * 2 + x % 2].as_str(), "COUNTER" | "WALL"),
                            "shop fitting on open floor at {name} {x},{y}"
                        );
                    }
                    assert!(
                        !map.events
                            .warps
                            .iter()
                            .any(|w| usize::from(w.x) == x && usize::from(w.y) == y)
                    );
                    assert!(
                        !map.objects
                            .iter()
                            .any(|o| usize::from(o.x) == x && usize::from(o.y) == y)
                    );
                }
            }
            assert!(count > 0, "empty plan for {name}");
        }
        Ok(())
    }

    #[test]
    fn winona_home_repaints_every_cell_on_both_floor_plans() -> Result<()> {
        for (name, width, source, blocks, legacy, old) in [
            (
                "MnWinonaHome1F",
                5,
                "mn_echo_kitchen",
                &[
                    0x4e, 0x4f, 0x11, 0x50, 0x51, 0x52, 0x5e, 0x5f, 0x60, 0x52, 0x56, 0x57, 0x61,
                    0x62, 0x52, 0x5a, 0x5b, 0x5c, 0x5d, 0x52,
                ][..],
                "players_house",
                &[
                    7, 15, 17, 5, 10, 3, 22, 8, 9, 3, 3, 3, 12, 13, 3, 3, 3, 3, 6, 3,
                ][..],
            ),
            (
                "MnWinonaHome2F",
                4,
                "mn_echo_loft",
                &[
                    0x40, 0x50, 3, 0x41, 0x51, 0x52, 0x4b, 0x4b, 0x53, 0x54, 0x55, 0x4f,
                ],
                "players_room",
                &[4, 1, 3, 2, 5, 6, 5, 5, 5, 5, 7, 5],
            ),
        ] {
            let room = resolve(name, source, width, blocks, &[])?.context(name)?;
            let original = resolve(name, legacy, width, old, &[])?.context(legacy)?;
            assert_eq!(room.cells.len(), blocks.len() * 4);
            assert_eq!(room.cells.len(), original.cells.len());
            for (i, (a, b)) in room.cells.iter().zip(original.cells).enumerate() {
                let a = a.context("unpainted room cell")?;
                let b = b.context("unpainted legacy cell")?;
                assert!(a.glyphs() == b.glyphs(), "{name} cell {i}");
            }
        }
        Ok(())
    }

    #[test]
    fn same_cabin_on_native_and_both_private_sheets() -> Result<()> {
        const NAME: &str = "MnRyansHouse";
        const NATIVE: [u16; 20] = [
            2, 8, 20, 8, 26, 27, 28, 32, 32, 26, 24, 25, 32, 32, 32, 32, 32, 33, 34, 32,
        ];
        let base = resolve(NAME, "traditional_house", 5, &NATIVE, &[])?.context("native room")?;
        let sheet = base.sheet.as_deref().context("private sheet")?;
        let mut split = [
            2, 8, 20, 64, 26, 27, 28, 32, 65, 66, 24, 25, 67, 68, 69, 70, 71, 33, 34, 72,
        ];
        for id in [sheet, sheet.trim_end_matches("_timber")] {
            let room = resolve(NAME, id, 5, &split, &[])?.context("repainted room")?;
            assert_eq!(room.cells.len(), 80);
            for (legacy, live) in base.cells.iter().zip(room.cells) {
                let a = legacy.context("native illustration")?;
                let b = live.context("private illustration")?;
                assert_eq!((a.block, a.name), (b.block, b.name));
                assert!(a.glyphs() == b.glyphs());
            }
        }
        assert_eq!(base.cells[6].context("stone hearth")?.name, "hearthNW");
        assert_eq!(base.cells[38].context("bar stool")?.block, 0x1a);
        let preview = [
            2, 8, 20, 64, 26, 27, 28, 32, 65, 26, 24, 25, 66, 67, 68, 69, 70, 33, 34, 71,
        ];
        let early =
            resolve(NAME, "mn_home_ryanshouse", 5, &preview, &[])?.context("preview room")?;
        assert_eq!(early.cells[38].context("preview stool")?.name, "barSW");
        split.swap(3, 9);
        assert!(resolve(NAME, sheet, 5, &split, &[])?.is_none());
        assert!(resolve(NAME, "house", 5, &NATIVE, &[])?.is_none());
        assert!(resolve("OtherHouse", "traditional_house", 5, &NATIVE, &[])?.is_none());
        Ok(())
    }
}
