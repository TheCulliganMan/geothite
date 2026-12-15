//! Native 8-pixel mosaics. The artwork changes the surfaces of existing rooms
//! without moving a warp, occupying a walkable square or replacing a script.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, MapModule, TilesetDefinition};
use crate::{authored_town_publication, native_tile_png, northstar_cave_overhaul};

#[path = "northstar_boundary_shore.rs"]
pub(crate) mod boundary_shore;

#[path = "northstar_natural_edges.rs"]
mod natural_edges;

#[path = "northstar_rescue_shore.rs"]
mod rescue_shore;

#[path = "northstar_winona_riverfront.rs"]
pub(crate) mod winona_riverfront;

const ART: &str = include_str!("../../../planning/minnesota/revisions/echoes-v01/landmarks.json");
const SCENERY: &str =
    include_str!("../../../planning/minnesota/revisions/scenery-v01/landscapes.json");
const LANDMARKS: &str =
    include_str!("../../../planning/minnesota/revisions/scenery-v01/landmarks.json");
const RESCUE: &str = include_str!("../../../planning/minnesota/revisions/rescue-v01/scenes.json");

type Shades = [[u8; 3]; 3];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Atlas {
    inks: BTreeMap<char, Shades>,
    motifs: BTreeMap<String, Motif>,
    rooms: BTreeMap<String, Scene>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Motif {
    colors: Vec<String>,
    pixels: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    source: String,
    private: Option<String>,
    // Repeats are weights for groves and mineral seams, strips for architecture.
    #[serde(default)]
    surfaces: BTreeMap<u16, Vec<String>>,
    // Origin in 8x8 glyphs, motif name. Later stamps sit on top of earlier ones.
    layers: Vec<(usize, usize, String)>,
}

// Pack output must be reproducible on every host. Fold the map name once, then
// mix the block coordinates so that adjacent chunks get different stands.
fn landscape_seed(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5, |seed, byte| {
        (seed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

fn grain(seed: u32, x: usize, y: usize) -> usize {
    // Map coordinates are bounded by u16 dimensions.
    let n = seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
    let n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
    (n ^ (n >> 16)) as usize
}

// Sample both sides of each stand together. Exposed edges get more of the
// secondary tree (birch, maple, spruce or cedar). In caves keep the lightest
// seams at the rim and leave broad patches of dark bedrock in the interior.
fn surface_index(
    pattern: &[String],
    seed: u32,
    blocks: &[u16],
    width: usize,
    index: usize,
) -> usize {
    let (x, y) = (index % width, index / width);
    let stone = match pattern[0].as_str() {
        "limestone" | "basalt" | "rime" => true,
        "white-pines" | "cedars" | "orchard" | "frost" => false,
        _ => return (x + 3 * y) % pattern.len(),
    };
    let id = blocks[index];
    let edge = (x > 0 && blocks[index - 1] != id)
        || (x + 1 < width && blocks[index + 1] != id)
        || (y > 0 && blocks[index - width] != id)
        || (index + width < blocks.len() && blocks[index + width] != id);
    let local = grain(seed, x, y);
    if stone {
        if !edge && !local.is_multiple_of(5) {
            return 0;
        }
        return local % pattern.len();
    }
    let stand = grain(!seed, (x + (local & 1)) / 3, (y + (local >> 1 & 1)) / 2);
    let choice = stand % pattern.len();
    if edge && pattern[choice] == pattern[0] {
        local % pattern.len()
    } else {
        choice
    }
}

impl Motif {
    fn check(&self, inks: &BTreeMap<char, Shades>) -> Result<()> {
        let width = self.colors.first().context("missing ink")?.len();
        ensure!(
            width > 0
                && self.colors.iter().all(|row| row.len() == width
                    && row.is_ascii()
                    && row
                        .chars()
                        .all(|ink| ink.is_digit(8) || inks.contains_key(&ink))),
            "inconsistent palette rows"
        );
        ensure!(
            self.pixels.len() == self.colors.len() * 8
                && self.pixels.iter().all(|row| row.len() == width * 8
                    && row.bytes().all(|pixel| matches!(pixel, b'0'..=b'3'))),
            "art must use complete 8x8 tiles of two-bit pixels"
        );
        Ok(())
    }

    fn glyph(&self, x: usize, y: usize) -> [u8; 16] {
        let mut bytes = [0; 16];
        for row in 0..8 {
            for col in 0..8 {
                let value = self.pixels[y * 8 + row].as_bytes()[x * 8 + col] - b'0';
                bytes[row * 2] |= (value & 1) << (7 - col);
                bytes[row * 2 + 1] |= (value >> 1) << (7 - col);
            }
        }
        bytes
    }
}

pub(super) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let atlas: Atlas = serde_json::from_str(ART)?;
    for (name, motif) in &atlas.motifs {
        motif
            .check(&atlas.inks)
            .with_context(|| format!("Echoes art: {name}"))?;
    }
    for (name, scene) in &atlas.rooms {
        install(pack, name, scene, &atlas).with_context(|| format!("Echoes art in {name}"))?;
    }
    Ok(())
}

pub(super) struct Sheet {
    definition: TilesetDefinition,
    layout: Vec<u8>,
    graphics: Vec<u8>,
    shades: BTreeMap<u8, Shades>,
    available: Vec<u8>,
    added: BTreeMap<([u8; 16], char), u8>,
    recipes: BTreeMap<(u16, [u8; 16]), u8>,
}

impl Sheet {
    /// Open an existing private atlas, reserving its animated and inherited glyphs.
    pub(super) fn private_room(pack: &CompiledGamePack, room: &MapModule) -> Result<Self> {
        let source = &room.attributes.tileset_name;
        ensure!(
            pack.data
                .maps
                .values()
                .filter(|map| map.attributes.tileset_name == *source)
                .count()
                == 1,
            "shared {source} atlas"
        );
        Self::for_additions(pack, room)
    }

    /// Append variants without disturbing drawings shared with other maps.
    pub(super) fn for_additions(pack: &CompiledGamePack, room: &MapModule) -> Result<Self> {
        Self::open(
            pack,
            room,
            &Scene {
                source: room.attributes.tileset_name.clone(),
                private: None,
                surfaces: BTreeMap::new(),
                layers: Vec::new(),
            },
        )
    }

    /// Reclaim retired drawings on a dedicated, unanimated sheet. Call after
    /// assigning the new block addresses, before drawing the replacements.
    pub(super) fn retain_drawings(&mut self, pack: &CompiledGamePack, bank: &str) -> Result<()> {
        for suffix in ["animations", "native_backgrounds"] {
            ensure!(
                !pack
                    .runtime_files
                    .contains_key(&format!("data/tilesets/{bank}_{suffix}.json")),
                "reserved glyphs in {bank}"
            );
        }
        let mut keep = BTreeSet::new();
        for room in pack
            .data
            .maps
            .values()
            .filter(|m| m.attributes.tileset_name == bank)
        {
            keep.extend(room.blocks.iter().copied().map(usize::from));
            keep.insert(usize::from(room.attributes.border_block));
            keep.extend(
                room.script_block_changes
                    .iter()
                    .map(|e| usize::from(e.block_id)),
            );
        }
        ensure!(!keep.is_empty(), "empty {bank}");
        let path = format!("data/tilesets/{bank}_repaint.json");
        if let Some(bytes) = pack.runtime_files.get(&path) {
            let (source, shapes): (String, BTreeMap<u16, u16>) = serde_json::from_slice(bytes)?;
            ensure!(source == bank, "external shape bank {source}");
            for (variant, base) in shapes {
                if keep.contains(&usize::from(variant)) {
                    keep.insert(usize::from(base));
                }
            }
        }
        for (i, cells) in self.layout.as_chunks_mut::<16>().0.iter_mut().enumerate() {
            if !keep.contains(&i) {
                cells.fill(0);
            }
        }
        let used: BTreeSet<_> = self.layout.iter().copied().collect();
        self.shades.retain(|id, _| used.contains(id));
        self.available = available_glyphs(&used);
        Ok(())
    }

    /// Return the 4×4 array of native glyphs for a metatile.
    pub(super) fn drawing(&self, block: u16) -> Result<[u8; 16]> {
        self.layout
            .as_chunks::<16>()
            .0
            .get(usize::from(block))
            .copied()
            .context("missing drawing")
    }

    /// Assign an opaque native glyph with its own three foreground shades.
    pub(super) fn colored_glyph(&mut self, pixels: [u8; 16], shades: Shades) -> Result<u8> {
        let id = self
            .available
            .pop()
            .context("private room glyph capacity")?;
        let i = usize::from(id);
        self.graphics[i * 16..i * 16 + 16].copy_from_slice(&pixels);
        self.definition.palette_map[i] = if id >= 128 { 8 } else { 0 };
        self.shades.insert(id, shades);
        Ok(id)
    }

    /// Replace a drawing in place or append the next variant of a source block.
    pub(super) fn set_variant(&mut self, id: u16, source: u16, glyphs: [u8; 16]) -> Result<()> {
        let start = usize::from(id) * 16;
        if start == self.layout.len() {
            let permission = self
                .definition
                .collision
                .get(&format!("{source:02x}"))
                .context("missing source permissions")?
                .clone();
            ensure!(
                self.definition
                    .collision
                    .insert(format!("{id:02x}"), permission)
                    .is_none(),
                "occupied block {id}"
            );
            self.layout.extend(glyphs);
        } else {
            ensure!(
                source == id && start < self.layout.len(),
                "invalid replacement {id}"
            );
            self.layout[start..start + 16].copy_from_slice(&glyphs);
        }
        Ok(())
    }

    fn open(pack: &CompiledGamePack, room: &MapModule, scene: &Scene) -> Result<Self> {
        let source = &scene.source;
        let mut definition = pack
            .data
            .tilesets
            .get(source)
            .context("source tileset")?
            .clone();
        let mut layout = pack
            .runtime_files
            .get(&format!("data/tilesets/{source}_metatiles.bin"))
            .context("source metatiles")?
            .clone();
        let old = pack
            .runtime_files
            .get(&format!("gfx/tilesets/{source}.2bpp"))
            .context("source tiles")?;
        ensure!(
            layout.len() == definition.collision.len() * 16 && old.len().is_multiple_of(32),
            "incomplete source bank"
        );
        // Private room sheets keep their border, visible furniture and every
        // script-selected variant. Discard the unrelated rooms' unused recipes.
        let harbor = room.id == "MnGrandMarais" && source == "mn_marais_shore";
        if scene.private.is_some() || harbor {
            let mut retain: BTreeSet<usize> =
                room.blocks.iter().copied().map(usize::from).collect();
            if harbor {
                ensure!(
                    pack.data
                        .maps
                        .values()
                        .filter(|m| m.attributes.tileset_name == *source)
                        .count()
                        == 1,
                    "Grand Marais needs its own shore sheet"
                );
                // Keep the native silhouettes behind the shop and tower drawings
                // for the 3D projection, even after the facades have been painted.
                retain.extend([
                    0x08, 0x09, 0x0f, 0x11, 0x13, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1e,
                    0x1f, 0x22, 0x23, 0x28, 0x29, 0x77, 0x7e, 0x7f,
                ]);
            }
            retain.insert(usize::from(room.attributes.border_block));
            retain.extend(
                room.script_block_changes
                    .iter()
                    .map(|e| usize::from(e.block_id)),
            );
            for (id, cells) in layout.as_chunks_mut::<16>().0.iter_mut().enumerate() {
                if !retain.contains(&id) {
                    cells.fill(0);
                }
            }
        }
        // Enlarge both 2bpp banks to 128 slots, retaining the logical addresses
        // used by animations. Every inherited outdoor recipe keeps its pixels.
        let mut graphics = vec![0; 4096];
        let mut used: BTreeSet<_> = layout.iter().copied().collect();
        let mut shades = BTreeMap::new();
        if let Some(bytes) = pack
            .runtime_files
            .get(&format!("data/tilesets/{source}_foregrounds.json"))
        {
            shades = serde_json::from_slice(bytes)?;
            used.extend(shades.keys().copied());
        }
        for suffix in ["native_backgrounds", "animations"] {
            if let Some(bytes) = pack
                .runtime_files
                .get(&format!("data/tilesets/{source}_{suffix}.json"))
            {
                ensure!(scene.private.is_none(), "cannot move {source} {suffix}");
                let overrides: BTreeMap<u8, serde::de::IgnoredAny> = serde_json::from_slice(bytes)?;
                used.extend(overrides.keys().copied());
            }
        }
        for &glyph in &used {
            let i = usize::from(glyph);
            let attr = *definition
                .palette_map
                .get(i)
                .context("source palette slot")?;
            let slot = if attr & 8 == 0 {
                i
            } else {
                ensure!(i >= 128, "incompatible source bank alias");
                (i & 127) + old.len() / 32
            };
            graphics[i * 16..i * 16 + 16].copy_from_slice(
                old.get(slot * 16..slot * 16 + 16)
                    .context("missing source tile")?,
            );
        }
        definition.palette_map.resize(256, 0);
        // Native lava, cave and ice scroll destinations remain reserved even
        // on sheets that do not refer to them in the current map layout.
        if !scene.surfaces.is_empty() {
            used.extend([0x20, 0x38, 0x40, 0x5b, 0xb1, 0xb5]);
        }
        let available = available_glyphs(&used);
        Ok(Self {
            definition,
            layout,
            graphics,
            shades,
            available,
            added: BTreeMap::new(),
            recipes: BTreeMap::new(),
        })
    }

    fn paint(&mut self, room: &mut MapModule, scene: &Scene, atlas: &Atlas) -> Result<()> {
        let w = usize::from(room.attributes.width);
        let h = usize::from(room.attributes.height);
        let mut edits = BTreeMap::<usize, [u8; 16]>::new();
        let mut layers = Vec::new();
        let seed = landscape_seed(&room.id);
        for (index, id) in room.blocks.iter().enumerate() {
            let Some(pattern) = scene.surfaces.get(id) else {
                continue;
            };
            ensure!(!pattern.is_empty(), "empty repeat");
            let (x, y) = (index % w, index / w);
            let name = &pattern[surface_index(pattern, seed, &room.blocks, w, index)];
            if room
                .script_block_changes
                .iter()
                .any(|edit| usize::from(edit.x / 2) == x && usize::from(edit.y / 2) == y)
            {
                continue;
            }
            let motif = atlas
                .motifs
                .get(name)
                .with_context(|| format!("unknown surface {name}"))?;
            ensure!(
                motif.colors.len() == 4 && motif.colors[0].len() == 4,
                "invalid surface {name}"
            );
            // Exchange whole 16px crowns, including their palette choices.
            // Keep the same native 8px glyphs even in completely full banks.
            let swap = name == "white-pines" && grain(seed, x, y) & 1 != 0;
            layers.push((x * 4, y * 4, name, swap));
        }
        for &(mut x, mut y, ref name) in &scene.layers {
            if matches!(name.as_str(), "glint" | "sun-on-water") {
                // The artist marked candidate crests in open water. Leave calm
                // stretches to the animated water, staggering the remaining
                // marks only within a block of sixteen native water glyphs.
                let (bx, by) = (x / 4, y / 4);
                ensure!(bx < w && by < h, "off-map wave");
                let start = usize::from(room.blocks[by * w + bx]) * 16;
                let water = self.layout.get(start..start + 16).context("wave surface")?;
                if water == [0x14; 16] {
                    let wind = grain(seed, bx / 4, by / 3);
                    let wave = grain(!seed, bx, by);
                    if wind.is_multiple_of(3) || wave.is_multiple_of(3) {
                        continue;
                    }
                    x = bx * 4 + (wave >> 3) % 3;
                    y = by * 4 + (wave >> 5) % 4;
                }
            }
            layers.push((x, y, name, false));
        }
        ensure!(!layers.is_empty(), "empty scene");
        for (x, y, name, swap) in layers {
            let motif = atlas
                .motifs
                .get(name)
                .with_context(|| format!("unknown motif {name}"))?;
            for (dy, row) in motif.colors.iter().enumerate() {
                for (dx, ink) in row.chars().enumerate() {
                    let gx = x + if swap { dx ^ 2 } else { dx };
                    let gy = y + dy;
                    ensure!(gx < w * 4 && gy < h * 4, "off-map motif {name}");
                    let block = gy / 4 * w + gx / 4;
                    let offset = usize::from(room.blocks[block]) * 16;
                    let original = self
                        .layout
                        .get(offset..offset + 16)
                        .context("source block")?;
                    if name.starts_with("superior-") {
                        // These partial crests sit offshore. Keep three full
                        // rows of animated lake in each marked block.
                        ensure!(
                            original == [0x14; 16]
                                && motif.colors.len() == 1
                                && x % 4 + row.len() <= 4,
                            "wave crosses shore or block at {x},{y}"
                        );
                    }
                    let cells = edits.entry(block).or_insert(original.try_into()?);
                    let pixels = motif.glyph(dx, dy);
                    let key = (pixels, ink);
                    let id = if let Some(&id) = self.added.get(&key) {
                        id
                    } else {
                        let id = self
                            .available
                            .pop()
                            .with_context(|| format!("no room for {name}"))?;
                        let i = usize::from(id);
                        self.graphics[i * 16..i * 16 + 16].copy_from_slice(&pixels);
                        let bank = if id >= 128 { 8 } else { 0 };
                        // Numeric inks keep the native morning, day and night colors.
                        if let Some(index) = ink.to_digit(8) {
                            self.definition.palette_map[i] = bank | u8::try_from(index)?;
                        } else {
                            self.definition.palette_map[i] = bank;
                            self.shades.insert(id, atlas.inks[&ink]);
                        }
                        self.added.insert(key, id);
                        id
                    };
                    cells[gy % 4 * 4 + gx % 4] = id;
                }
            }
        }
        // The rescue atlas has its own dock alignment. Four Calls installs
        // directly on Gyms, where the basecamp road still reaches this tile.
        if atlas.motifs.contains_key("breakwater-light") {
            rescue_shore::trim(room, &self.layout, &mut edits)?;
        }
        for (index, glyphs) in edits {
            // The renderer continues thaw forests off-map using the climate
            // of the outermost block. Keep those source IDs on the perimeter.
            if scene.source.ends_with("_thaw")
                && (index < w
                    || index >= w * (h - 1)
                    || index.is_multiple_of(w)
                    || index % w == w - 1)
            {
                continue;
            }
            ensure!(
                !room
                    .script_block_changes
                    .iter()
                    .any(
                        |change| usize::from(change.y / 2) * w + usize::from(change.x / 2) == index
                    ),
                "decoration overlaps a scripted replacement"
            );
            let from = room.blocks[index];
            let id = if let Some(&id) = self.recipes.get(&(from, glyphs)) {
                id
            } else {
                let id = u8::try_from(self.layout.len() / 16).context("metatile capacity")?;
                let collision = self
                    .definition
                    .collision
                    .get(&format!("{from:02x}"))
                    .context("source collision")?
                    .clone();
                ensure!(
                    self.definition
                        .collision
                        .insert(format!("{id:02x}"), collision)
                        .is_none(),
                    "occupied block"
                );
                self.layout.extend(glyphs);
                self.recipes.insert((from, glyphs), id);
                id
            };
            room.blocks[index] = u16::from(id);
        }
        Ok(())
    }
}

fn available_glyphs(used: &BTreeSet<u8>) -> Vec<u8> {
    (32..=254)
        .filter(|i| !used.contains(i) && !matches!(i, 0x71 | 0x72))
        .collect()
}

fn install(pack: &mut CompiledGamePack, name: &str, scene: &Scene, atlas: &Atlas) -> Result<()> {
    let before = pack.data.maps.get(name).context("missing landmark")?;
    ensure!(
        name.starts_with("Mn") && before.attributes.tileset_name == scene.source,
        "wrong landmark tileset"
    );
    let mut room = before.clone();
    let mut sheet = Sheet::open(pack, &room, scene)?;
    sheet.paint(&mut room, scene, atlas)?;
    for (old, new) in before.blocks.iter().zip(&room.blocks) {
        ensure!(
            pack.data.tilesets[&scene.source]
                .collision
                .get(&format!("{old:02x}"))
                == sheet.definition.collision.get(&format!("{new:02x}")),
            "changed landmark collision"
        );
    }
    if let Some(private) = &scene.private {
        ensure!(
            private.starts_with("mn_echo_") && !pack.data.tilesets.contains_key(private),
            "occupied private room tileset"
        );
        room.attributes.tileset_name.clone_from(private);
        if let Some(palette) = pack
            .runtime_files
            .get(&format!("gfx/tilesets/{}.pal", scene.source))
        {
            pack.runtime_files
                .insert(format!("gfx/tilesets/{private}.pal"), palette.clone());
        }
    }
    write_sheet(pack, &room.attributes.tileset_name, sheet)?;
    northstar_cave_overhaul::validate_native_art(pack, &room)?;
    authored_town_publication::replace(pack, room)
}

pub(super) fn write_sheet(pack: &mut CompiledGamePack, tileset: &str, sheet: Sheet) -> Result<()> {
    for (path, bytes) in [
        (
            format!("data/tilesets/{tileset}.json"),
            serde_json::to_vec(&sheet.definition.collision)?,
        ),
        (
            format!("data/tilesets/{tileset}_palette_map.json"),
            serde_json::to_vec(&sheet.definition.palette_map)?,
        ),
        (
            format!("data/tilesets/{tileset}_foregrounds.json"),
            serde_json::to_vec(&sheet.shades)?,
        ),
        (
            format!("data/tilesets/{tileset}_metatiles.bin"),
            sheet.layout,
        ),
        (
            format!("gfx/tilesets/{tileset}.png"),
            native_tile_png::from_2bpp(&sheet.graphics)?,
        ),
        (format!("gfx/tilesets/{tileset}.2bpp"), sheet.graphics),
    ] {
        pack.runtime_files.insert(path, bytes);
    }
    pack.data
        .tilesets
        .insert(tileset.to_owned(), sheet.definition);
    Ok(())
}

// Finish each room before allocating glyphs. Some display panels reuse
// individual tiles from the landscape pass in an otherwise full bank.
fn scenery_atlas() -> Result<Atlas> {
    let mut atlas: Atlas = serde_json::from_str(SCENERY)?;
    let rescue: Atlas = serde_json::from_str(RESCUE)?;
    for (ink, shades) in rescue.inks {
        ensure!(
            atlas.inks.insert(ink, shades).is_none(),
            "duplicate rescue ink {ink}"
        );
    }
    for (key, motif) in rescue.motifs {
        ensure!(
            atlas.motifs.insert(key, motif).is_none(),
            "duplicate rescue art"
        );
    }
    for (name, scene) in rescue.rooms {
        if let Some(room) = atlas.rooms.get_mut(&name) {
            ensure!(
                room.source == scene.source && scene.private.is_none(),
                "rescue layers need the existing sheet in {name}"
            );
            for (id, surfaces) in scene.surfaces {
                ensure!(
                    room.surfaces.insert(id, surfaces).is_some(),
                    "missing floor {id} in {name}"
                );
            }
            room.layers.extend(scene.layers);
        } else {
            atlas.rooms.insert(name, scene);
        }
    }
    let details: Atlas = serde_json::from_str(LANDMARKS)?;
    for (ink, shades) in details.inks {
        ensure!(
            atlas.inks.insert(ink, shades).is_none(),
            "duplicate ink {ink}"
        );
    }
    for (name, motif) in details.motifs {
        ensure!(!atlas.motifs.contains_key(&name), "duplicate motif {name}");
        atlas.motifs.insert(name, motif);
    }
    for (name, details) in details.rooms {
        let room = atlas
            .rooms
            .get_mut(&name)
            .with_context(|| format!("missing scenery for {name}"))?;
        ensure!(
            room.source == details.source
                && details.private.is_none()
                && details.surfaces.is_empty(),
            "landmark layers must use the existing sheet in {name}"
        );
        room.layers.extend(details.layers);
    }
    Ok(atlas)
}

/// Append each new recipe once across all the maps that share a bank.
/// Original block numbers still select their original art in every other map.
pub(super) fn apply_scenery(pack: &mut CompiledGamePack) -> Result<()> {
    let atlas = scenery_atlas()?;
    for (name, motif) in &atlas.motifs {
        motif
            .check(&atlas.inks)
            .with_context(|| format!("invalid motif {name}"))?;
    }
    let mut sheets = BTreeMap::new();
    let mut painted = BTreeMap::<_, Vec<MapModule>>::new();
    for (name, scene) in &atlas.rooms {
        let mut room = pack
            .data
            .maps
            .get(name)
            .context("missing landscape")?
            .clone();
        ensure!(
            name.starts_with("Mn")
                && room.attributes.tileset_name == scene.source
                && scene.private.is_none(),
            "wrong landscape source for {name}"
        );
        let sheet = match sheets.entry(&scene.source) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(Sheet::open(pack, &room, scene).with_context(|| name.clone())?)
            }
        };
        sheet
            .paint(&mut room, scene, &atlas)
            .with_context(|| name.clone())?;
        painted.entry(&scene.source).or_default().push(room);
    }
    for (name, mut sheet) in sheets {
        let mut rooms = painted.remove(name).context("missing painted maps")?;
        natural_edges::finish(pack, &atlas, &mut sheet, &mut rooms)
            .with_context(|| format!("natural surfaces on {name}"))?;
        rescue_shore::fixtures(pack, name, &atlas, &mut sheet)?;
        for room in rooms {
            authored_town_publication::replace(pack, room)?;
        }
        write_sheet(pack, name, sheet)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ART, Atlas, landscape_seed, scenery_atlas, surface_index};
    use std::collections::BTreeSet;

    #[test]
    fn mixed_stands_follow_the_edge_and_break_diagonal_repeats() -> anyhow::Result<()> {
        let atlas = scenery_atlas()?;
        let map = "MnR02C00R00";
        let pattern = &atlas.rooms[map].surfaces[&15];
        let choose = |blocks: &[u16], i| {
            &pattern[surface_index(pattern, landscape_seed(map), blocks, 32, i)]
        };
        let solid = [15; 32 * 16];
        let mut edge = solid;
        for row in edge.as_chunks_mut::<64>().0 {
            row[..32].fill(1);
        }
        let trees = (0..edge.len()).filter(|&i| edge[i] == 15);
        let maples = |blocks: &[u16]| {
            trees
                .clone()
                .filter(|&i| choose(blocks, i) == "maple")
                .count()
        };
        assert!(maples(&edge) > maples(&solid));
        // The old strip repeated exactly three blocks east and one row up.
        assert!(
            (32..solid.len())
                .any(|i| { i % 32 < 29 && choose(&solid, i) != choose(&solid, i - 29) })
        );
        Ok(())
    }

    #[test]
    fn mothlight_landscapes_use_complete_native_motifs() -> anyhow::Result<()> {
        let atlas = scenery_atlas()?;
        let mut used = BTreeSet::new();
        for (name, scene) in &atlas.rooms {
            assert!(name.starts_with("Mn") && scene.private.is_none());
            for pattern in scene.surfaces.values() {
                assert!(!pattern.is_empty());
                for key in pattern {
                    let motif = &atlas.motifs[key];
                    assert_eq!(motif.colors.len(), 4, "{name}: {key}");
                    assert_eq!(motif.colors[0].len(), 4, "{name}: {key}");
                    used.insert(key);
                }
            }
            for (_, _, key) in &scene.layers {
                assert!(atlas.motifs.contains_key(key), "{name}: {key}");
                used.insert(key);
            }
        }
        for (key, motif) in &atlas.motifs {
            motif.check(&atlas.inks)?;
            assert!(used.contains(key), "unused scenery motif {key}");
        }
        Ok(())
    }

    #[test]
    fn landmark_tiles_are_complete_and_referenced() {
        let atlas: Atlas = serde_json::from_str(ART).expect("Echoes landmarks");
        let mut used = BTreeSet::new();
        for scene in atlas.rooms.values() {
            for (_, _, motif) in &scene.layers {
                let art = &atlas.motifs[motif];
                art.check(&atlas.inks).expect("native tile art");
                used.insert(motif);
            }
        }
        assert_eq!(used.len(), atlas.motifs.len());
    }
}
