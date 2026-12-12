//! Resolve the same illustrated floor plan on native, Mothlight and timber
//! sheets. A different footprint or split order keeps the pack's own artwork.

use anyhow::Result;

use super::{Collection, Palette, PublicRoom, Room, Tile, drawings};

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
    tile: &'static Tile,
    palette: &'static Palette,
}

/// A native 8-pixel tile with its four RGB555 colors.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Glyph {
    /// Row-major two-bit pixel indices.
    pub indices: [u8; 64],
    /// Four RGB triples in 5-bit component space.
    pub colors: [u8; 12],
}

impl Cell {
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
}

impl Collection {
    fn cell(&'static self, name: &str, block: u16, palette: &str) -> Option<Cell> {
        let (name, tile) = self.tiles.get_key_value(name)?;
        Some(Cell {
            name,
            block,
            tile,
            palette: self.palettes.get(palette)?,
        })
    }
}

impl Room {
    fn project(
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
    ) -> Option<Interior> {
        if self.source != tileset && self.legacy.as_deref() != Some(tileset) {
            return None;
        }
        let mut cells = vec![None; blocks.len() * 4];
        for (x, y, address, name) in &self.details {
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
            *slot = Some(art.cell(name, block, &self.palette)?);
        }
        Some(Interior { sheet: None, cells })
    }
}

/// Match an immutable room to the current pack's metatiles, without changing
/// map data, player positions, collision or the pack's save identity.
/// Returns `None` when a different edition uses another layout.
///
/// # Errors
/// Returns an error if the built-in drawing collection is malformed.
pub fn resolve(map: &str, tileset: &str, width: usize, blocks: &[u16]) -> Result<Option<Interior>> {
    if !map.starts_with("Mn")
        || width == 0
        || blocks.is_empty()
        || !blocks.len().is_multiple_of(width)
    {
        return Ok(None);
    }
    let art = drawings()?;
    Ok(if let Some(room) = art.rooms.get(map) {
        room.project(art, map, tileset, width, blocks)
    } else if let Some(room) = art.public.get(map) {
        room.project(art, tileset, width, blocks)
    } else {
        None
    })
}

#[cfg(test)]
mod tests {
    use super::{drawings, resolve};
    use anyhow::{Context, Result};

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
        for name in art.rooms.keys().chain(art.public.keys()) {
            let map = &data.maps[name];
            let tileset = &map.attributes.tileset_name;
            let width = usize::from(map.attributes.width);
            let room = resolve(name, tileset, width, &map.blocks)?
                .with_context(|| format!("unmatched plan for {name} on {tileset}"))?;
            assert_eq!(room.cells.len(), map.blocks.len() * 4);
            let mut count = 0;
            for (index, cell) in room.cells.iter().enumerate() {
                let Some(cell) = cell else { continue };
                count += 1;
                let x = index % (width * 2);
                let y = index / (width * 2);
                let id = map.blocks[y / 2 * width + x / 2];
                if let Some(home) = art.rooms.get(name) {
                    assert_eq!(
                        data.tilesets[tileset].collision[&format!("{id:02x}")],
                        data.tilesets[&home.source].collision[&format!("{:02x}", cell.block)],
                        "moved home fixture in {name} at {x},{y}"
                    );
                } else if !matches!(name.as_str(), "MnWinonaHome1F" | "MnWinonaHome2F") {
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
            let room = resolve(name, source, width, blocks)?.context(name)?;
            let original = resolve(name, legacy, width, old)?.context(legacy)?;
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
        let base = resolve(NAME, "traditional_house", 5, &NATIVE)?.context("native room")?;
        let sheet = base.sheet.as_deref().context("private sheet")?;
        let mut split = [
            2, 8, 20, 64, 26, 27, 28, 32, 65, 66, 24, 25, 67, 68, 69, 70, 71, 33, 34, 72,
        ];
        for id in [sheet, sheet.trim_end_matches("_timber")] {
            let room = resolve(NAME, id, 5, &split)?.context("repainted room")?;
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
        let early = resolve(NAME, "mn_home_ryanshouse", 5, &preview)?.context("preview room")?;
        assert_eq!(early.cells[38].context("preview stool")?.name, "barSW");
        split.swap(3, 9);
        assert!(resolve(NAME, sheet, 5, &split)?.is_none());
        assert!(resolve(NAME, "house", 5, &NATIVE)?.is_none());
        assert!(resolve("OtherHouse", "traditional_house", 5, &NATIVE)?.is_none());
        Ok(())
    }
}
