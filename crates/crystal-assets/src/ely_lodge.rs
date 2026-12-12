//! Compose the lodge and trial rooms in core-tile units. The four chambers
//! get separate sheets so their new drawings cannot leak into other regions.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{
    CompiledGamePack, MapModule, authored_town_publication, ely_lodge_checks, native_tile_png,
};

const DRAWINGS: &str =
    include_str!("../../../planning/minnesota/revisions/ely-lodge-v01/drawings.txt");
const PLANS: &str = include_str!("../../../planning/minnesota/revisions/ely-lodge-v01/plans.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    palette: [String; 8],
    tiles: BTreeMap<char, Piece>,
    rows: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Piece {
    start: u8,
    drawing: String,
    ink: u8,
    footing: String,
}

// Each horizontal strip has a heading naming its 16-pixel squares. Each
// square is stored as four successive 8x8 glyphs, left to right, top to bottom.
fn drawings(source: &str) -> Result<BTreeMap<&str, [u8; 64]>> {
    let mut atlas = BTreeMap::new();
    let mut lines = source.lines().filter(|line| !line.trim().is_empty());
    while let Some(header) = lines.next() {
        let names = header.split_ascii_whitespace().collect::<Vec<_>>();
        let mut art = vec![[0_u8; 64]; names.len()];
        for y in 0..16 {
            let line = lines.next().context("incomplete lodge strip")?;
            let mut pieces = line.split_ascii_whitespace();
            for (name, pixels) in names.iter().zip(&mut art) {
                let row = pieces.next().context("incomplete lodge row")?;
                ensure!(row.len() == 16, "invalid width in {name} row {y}");
                for (x, mark) in row.bytes().enumerate() {
                    let shade = match mark {
                        b'.' => 0,
                        b'o' => 1,
                        b'x' => 2,
                        b'#' => 3,
                        _ => anyhow::bail!("invalid pixel in {name}"),
                    };
                    let i = (y / 8 * 2 + x / 8) * 16 + y % 8 * 2;
                    pixels[i] |= (shade & 1) << (7 - x % 8);
                    pixels[i + 1] |= (shade >> 1) << (7 - x % 8);
                }
            }
            ensure!(pieces.next().is_none(), "extra drawing after {header}");
        }
        for (name, pixels) in names.into_iter().zip(art) {
            ensure!(atlas.insert(name, pixels).is_none(), "duplicate {name}");
        }
    }
    Ok(atlas)
}

fn palette(colors: &[String; 8]) -> Result<Vec<u8>> {
    let mut output = String::new();
    for line in colors {
        let mut channels = Vec::new();
        for color in line.split_ascii_whitespace() {
            ensure!(color.len() == 6 && color.is_ascii(), "expected RRGGBB");
            for i in [0, 2, 4] {
                channels.push((u8::from_str_radix(&color[i..i + 2], 16)? >> 3).to_string());
            }
        }
        ensure!(channels.len() == 12, "expected four colors");
        writeln!(output, "RGB {}", channels.join(","))?;
    }
    Ok(output.into_bytes())
}

impl Plan {
    fn compose(
        &self,
        room: &mut MapModule,
        blocks: &mut Vec<u8>,
        collision: &mut BTreeMap<String, Vec<String>>,
    ) -> Result<()> {
        let w = usize::from(room.attributes.width);
        ensure!(
            self.rows.len() == usize::from(room.attributes.height) * 2
                && self.rows.iter().all(|r| r.is_ascii() && r.len() == w * 2),
            "wrong plan dimensions for {}",
            room.id
        );
        let mut variants = BTreeMap::new();
        for (i, id) in room.blocks.iter_mut().enumerate() {
            let x = i % w * 2;
            let y = i / w * 2;
            let symbols = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(dx, dy)| char::from(self.rows[y + dy].as_bytes()[x + dx]));
            if symbols == ['-'; 4] {
                continue;
            }
            ensure!(
                !room
                    .script_block_changes
                    .iter()
                    .any(|change| usize::from(change.x) == x && usize::from(change.y) == y),
                "redrawing a scripted gate in {}",
                room.id
            );
            let start = usize::from(*id) * 16;
            let mut recipe: [u8; 16] = blocks[start..start + 16].try_into()?;
            let mut roles = collision
                .get(&format!("{id:02x}"))
                .context("original footing")?
                .clone();
            for (q, symbol) in symbols.into_iter().enumerate() {
                if symbol == '-' {
                    continue;
                }
                let tile = self
                    .tiles
                    .get(&symbol)
                    .with_context(|| format!("unknown symbol {symbol}"))?;
                roles[q].clone_from(&tile.footing);
                let offset = q / 2 * 8 + q % 2 * 2;
                for (part, step) in [0, 1, 4, 5].into_iter().enumerate() {
                    recipe[offset + step] = tile.start + u8::try_from(part)?;
                }
            }
            if let Some(&existing) = variants.get(&recipe) {
                ensure!(
                    collision.get(&format!("{existing:02x}")) == Some(&roles),
                    "ambiguous footing"
                );
                *id = existing;
            } else {
                let next = u8::try_from(blocks.len() / 16).context("lodge block budget")?;
                ensure!(
                    collision.insert(format!("{next:02x}"), roles).is_none(),
                    "occupied block"
                );
                *id = u16::from(next);
                variants.insert(recipe, *id);
                blocks.extend(recipe);
            }
        }
        Ok(())
    }

    fn apply(
        &self,
        pack: &mut CompiledGamePack,
        original: &MapModule,
        bank: &str,
        atlas: &BTreeMap<&str, [u8; 64]>,
    ) -> Result<MapModule> {
        let source = &original.attributes.tileset_name;
        if source == "elite_four_room" {
            ensure!(
                !pack.data.tilesets.contains_key(bank),
                "occupied bank {bank}"
            );
        } else {
            ensure!(
                source == bank
                    && pack
                        .data
                        .maps
                        .values()
                        .filter(|m| m.attributes.tileset_name == bank)
                        .count()
                        == 1,
                "expected private {bank}"
            );
        }
        let mut room = original.clone();
        room.attributes.tileset_name = bank.to_owned();
        let mut definition = pack
            .data
            .tilesets
            .get(source)
            .context("source tileset")?
            .clone();
        let files = &mut pack.runtime_files;
        let mut blocks = files
            .get(&format!("data/tilesets/{source}_metatiles.bin"))
            .context("native lodge blocks")?
            .clone();
        let mut sheet = files
            .get(&format!("gfx/tilesets/{source}.2bpp"))
            .context("native lodge art")?
            .clone();
        ensure!(matches!(sheet.len(), 1536 | 4096), "unexpected source bank");
        sheet.resize(4096, 0);
        definition.palette_map.resize(256, 0);
        let mut used: BTreeSet<_> = blocks.iter().copied().collect();
        for (symbol, tile) in &self.tiles {
            ensure!(
                tile.start <= 252
                    && tile.ink < 8
                    && *symbol != '-'
                    && self.rows.iter().any(|r| r.contains(*symbol)),
                "invalid or unused tile {symbol}"
            );
            let art = atlas
                .get(tile.drawing.as_str())
                .with_context(|| format!("unknown drawing {}", tile.drawing))?;
            for glyph in tile.start..=tile.start + 3 {
                ensure!(used.insert(glyph), "overlapping glyph {bank}/{glyph}");
                definition.palette_map[usize::from(glyph)] =
                    tile.ink | if glyph >= 128 { 8 } else { 0 };
            }
            let offset = usize::from(tile.start) * 16;
            sheet[offset..offset + 64].copy_from_slice(art);
        }
        self.compose(&mut room, &mut blocks, &mut definition.collision)?;
        let data = format!("data/tilesets/{bank}");
        let gfx = format!("gfx/tilesets/{bank}");
        files.insert(format!("{data}_metatiles.bin"), blocks);
        files.insert(
            format!("{data}.json"),
            serde_json::to_vec(&definition.collision)?,
        );
        files.insert(
            format!("{data}_palette_map.json"),
            serde_json::to_vec(&definition.palette_map)?,
        );
        files.insert(format!("{gfx}.pal"), palette(&self.palette)?);
        files.insert(format!("{gfx}.png"), native_tile_png::from_2bpp(&sheet)?);
        files.insert(format!("{gfx}.2bpp"), sheet);
        pack.data.tilesets.insert(bank.to_owned(), definition);
        Ok(room)
    }
}

pub(crate) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let atlas = drawings(DRAWINGS)?;
    let plans: BTreeMap<String, Plan> = serde_json::from_str(PLANS)?;
    let sites = [
        ("MnEly", "mn_ely_snow"),
        ("MnLeagueLobby", "mn_echo_league"),
        ("MnLeagueRoom1", "mn_ely_prairie"),
        ("MnLeagueRoom2", "mn_ely_timber"),
        ("MnLeagueRoom3", "mn_ely_search"),
        ("MnLeagueRoom4", "mn_ely_portage"),
        ("MnLeagueChampion", "mn_echo_champion"),
        ("MnLeagueHallOfFame", "mn_ely_register"),
    ];
    ensure!(
        plans.len() == sites.len(),
        "expected exactly eight Ely plans"
    );
    for (name, bank) in sites {
        let previous = pack.data.maps.get(name).context(name)?.clone();
        let plan = plans.get(name).context(name)?;
        let room = plan.apply(pack, &previous, bank, &atlas).context(name)?;
        ely_lodge_checks::validate(pack, &previous, &room)?;
        authored_town_publication::replace(pack, room)?;
    }
    Ok(())
}
