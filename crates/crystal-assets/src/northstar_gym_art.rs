//! Native gym tiles. A motif describes one 16px footing. Every placement
//! inherits its collision from the installed room, including switched states.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, native_tile_png, northstar_cave_overhaul};

const SOURCE: &str = include_str!("../../../planning/minnesota/gyms/spotlight.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gallery {
    motifs: BTreeMap<String, Motif>,
    rooms: BTreeMap<String, Design>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Motif {
    footing: String,
    rows: [String; 16],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Design {
    palette: Option<[String; 8]>,
    blocks: BTreeMap<String, String>,
    placements: Vec<Placement>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    at: [u16; 2],
    tiles: String,
    signal: Option<Signal>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Signal {
    event: String,
    lit: String,
}

type Frames = [[u8; 16]; 4];

impl Motif {
    fn frames(&self, part: usize) -> Result<Frames> {
        encode_glyph(&self.rows.each_ref().map(String::as_str), part)
    }
}

// A through D mark successive glints. The still body of the drawing
// always carries the information, even without a presentation clock.
fn encode_glyph(rows: &[&str; 16], part: usize) -> Result<Frames> {
    let mut frames = [[0; 16]; 4];
    for y in 0..8 {
        let line = rows[part / 2 * 8 + y].as_bytes();
        ensure!(line.len() == 16, "expected sixteen native pixels");
        for x in 0..8 {
            let pixel = line[part % 2 * 8 + x];
            for (i, frame) in frames.iter_mut().enumerate() {
                let shade = match pixel {
                    b'.' => 0,
                    b'o' => 1,
                    b'x' => 2,
                    b'#' => 3,
                    b'A'..=b'D' => [0, 1, 2, 1][(i + 4 - usize::from(pixel - b'A')) % 4],
                    _ => anyhow::bail!("unknown gym pixel {pixel}"),
                };
                frame[y * 2] |= (shade & 1) << (7 - x);
                frame[y * 2 + 1] |= (shade >> 1) << (7 - x);
            }
        }
    }
    Ok(frames)
}

pub(super) fn palette_source(colors: &[String; 8]) -> Result<Vec<u8>> {
    let mut text = String::new();
    for row in colors {
        let mut channels = Vec::new();
        for color in row.split_ascii_whitespace() {
            ensure!(color.is_ascii() && color.len() == 6, "expected RRGGBB");
            for start in [0, 2, 4] {
                let value = u8::from_str_radix(&color[start..start + 2], 16)?;
                channels.push(format!("{:02}", value >> 3));
            }
        }
        ensure!(channels.len() == 12, "four colors per palette");
        writeln!(text, "RGB {}", channels.join(","))?;
    }
    Ok(text.into_bytes())
}

#[derive(Default)]
pub(super) struct Sheet {
    ids: BTreeMap<(u8, Frames), u8>,
    pixels: Vec<u8>,
    inks: Vec<u8>,
    animations: BTreeMap<String, Value>,
}

impl Sheet {
    pub(super) fn resume(pack: &CompiledGamePack, bank: &str, layout: &[u8]) -> Result<Self> {
        let used = usize::from(*layout.iter().max().context("gym glyphs")?) + 1;
        let graphics = pack
            .runtime_files
            .get(&format!("gfx/tilesets/{bank}.2bpp"))
            .context("gym native art")?;
        let inks = &pack
            .data
            .tilesets
            .get(bank)
            .context("gym tileset")?
            .palette_map;
        let animations = pack
            .runtime_files
            .get(&format!("data/tilesets/{bank}_animations.json"))
            .context("gym glints")?;
        Ok(Self {
            ids: BTreeMap::new(),
            pixels: graphics
                .get(..used * 16)
                .context("gym glyph bank")?
                .to_vec(),
            inks: inks.get(..used).context("gym palette map")?.to_vec(),
            animations: serde_json::from_slice(animations)?,
        })
    }

    // Each panel quadrant owns four consecutive addresses, including any
    // repeated drawing. The 3D client matches this signature before raising it.
    pub(super) fn panel_quadrant(&mut self, ink: u8, rows: [&str; 16]) -> Result<[u8; 4]> {
        ensure!(ink < 8, "gym panel palette");
        let mut ids = [0; 4];
        for (part, id) in ids.iter_mut().enumerate() {
            *id = self.append(ink, encode_glyph(&rows, part)?)?;
        }
        Ok(ids)
    }

    fn glyph(&mut self, ink: u8, frames: Frames) -> Result<u8> {
        if let Some(&id) = self.ids.get(&(ink, frames)) {
            return Ok(id);
        }
        let id = self.append(ink, frames)?;
        self.ids.insert((ink, frames), id);
        Ok(id)
    }

    fn append(&mut self, ink: u8, frames: Frames) -> Result<u8> {
        let id = u8::try_from(self.pixels.len() / 16).context("gym exceeds native glyph budget")?;
        self.pixels.extend_from_slice(&frames[0]);
        self.inks.push(ink | if id >= 128 { 8 } else { 0 });
        if frames.iter().any(|f| f != &frames[0]) {
            self.animations
                .insert(id.to_string(), json!({"frame_ticks":16,"frames":frames}));
        }
        Ok(id)
    }
}

impl Gallery {
    pub(super) fn load() -> Result<Self> {
        Ok(serde_json::from_str(SOURCE)?)
    }

    fn paint(
        &self,
        sheet: &mut Sheet,
        tiles: &str,
        permissions: &[String],
        block: &mut [u8],
    ) -> Result<()> {
        ensure!(
            tiles.split_ascii_whitespace().count() == 4
                && permissions.len() == 4
                && block.len() == 16,
            "invalid metatile {tiles}"
        );
        for (q, token) in tiles.split_ascii_whitespace().enumerate() {
            if token == "-" {
                continue;
            }
            let (name, ink) = token.split_once(':').context("missing palette number")?;
            let motif = self
                .motifs
                .get(name)
                .with_context(|| format!("unknown motif {name}"))?;
            ensure!(
                permissions[q] == motif.footing,
                "{name} needs {} at quadrant {q}, got {}",
                motif.footing,
                permissions[q]
            );
            let ink = ink.parse::<u8>()?;
            ensure!(ink < 8, "palette index");
            for part in 0..4 {
                let i = q / 2 * 8 + q % 2 * 2 + part / 2 * 4 + part % 2;
                block[i] = sheet.glyph(ink, motif.frames(part)?)?;
            }
        }
        Ok(())
    }

    pub(super) fn install(
        &self,
        pack: &mut CompiledGamePack,
        room: &mut MapModule,
        slot: usize,
    ) -> Result<()> {
        let design = self.rooms.get(&room.id).context("gym artwork")?;
        let old = &room.attributes.tileset_name;
        ensure!(
            old == &format!("mn_gym_{slot}")
                && pack
                    .data
                    .maps
                    .values()
                    .filter(|m| m.attributes.tileset_name == *old)
                    .count()
                    == 1,
            "expected private gym tileset"
        );
        let beach = slot == 6;
        // Version the new artwork so the 3D client can recognize its profiles
        // without applying them to earlier gyms that used these block numbers.
        if !beach {
            let new = format!("{old}_spotlight");
            let original = pack.data.tilesets.remove(old).context("original bank")?;
            ensure!(
                pack.data.tilesets.insert(new.clone(), original).is_none(),
                "occupied gym bank"
            );
            if let Some(cut) = pack.data.field_moves.cut.replacements.remove(old) {
                pack.data
                    .field_moves
                    .cut
                    .replacements
                    .insert(new.clone(), cut);
            }
            for path in [
                format!("data/tilesets/{old}.json"),
                format!("data/tilesets/{old}_metatiles.bin"),
                format!("data/tilesets/{old}_palette_map.json"),
                format!("gfx/tilesets/{old}.2bpp"),
                format!("gfx/tilesets/{old}.png"),
            ] {
                pack.runtime_files
                    .remove(&path)
                    .context("old gym artwork")?;
            }
            room.attributes.tileset_name = new;
        }
        let bank = &room.attributes.tileset_name;
        let data = format!("data/tilesets/{bank}");
        let gfx = format!("gfx/tilesets/{bank}");
        let def = pack.data.tilesets.get_mut(bank).context("gym tileset")?;
        let files = &mut pack.runtime_files;
        // Retain the lake's indexed wading mask, shoreline and ripple glyphs.
        let mut sheet = Sheet::default();
        let mut layout = vec![0; def.collision.len() * 16];
        if beach {
            ensure!(
                design.palette.is_none() && design.blocks.is_empty(),
                "retain lake palette"
            );
            layout.clone_from(&files[&format!("{data}_metatiles.bin")]);
            sheet.pixels.clone_from(&files[&format!("{gfx}.2bpp")]);
            sheet
                .inks
                .extend_from_slice(&def.palette_map[..sheet.pixels.len() / 16]);
            sheet.animations = serde_json::from_slice(&files[&format!("{data}_animations.json")])?;
        } else {
            files.insert(
                format!("{gfx}.pal"),
                palette_source(design.palette.as_ref().context("room colors")?)?,
            );
            ensure!(
                design.blocks.len() == def.collision.len(),
                "incomplete gym artwork"
            );
            for (key, permissions) in &def.collision {
                let start = usize::from_str_radix(key, 16)? * 16;
                let tiles = design
                    .blocks
                    .get(key)
                    .with_context(|| format!("missing block {key}"))?;
                ensure!(!tiles.contains('-'), "undefined base glyph in {key}");
                self.paint(
                    &mut sheet,
                    tiles,
                    permissions,
                    &mut layout[start..start + 16],
                )
                .with_context(|| format!("base art {key}"))?;
            }
        }
        let mut occupied = BTreeSet::new();
        let mut victory = false;
        for placement in &design.placements {
            let [x, y] = placement.at;
            ensure!(
                x < room.attributes.width
                    && y < room.attributes.height
                    && occupied.insert([x, y])
                    && !room
                        .script_block_changes
                        .iter()
                        .any(|b| b.x / 2 == x && b.y / 2 == y),
                "art overlaps gate or room edge at {x},{y}"
            );
            let index = usize::from(y * room.attributes.width + x);
            let old = usize::from(room.blocks[index]);
            let permissions = def.collision[&format!("{old:02x}")].clone();
            let mut variant = |recipe: &str| -> Result<u16> {
                let id = u8::try_from(layout.len() / 16)?;
                let mut block = layout[old * 16..old * 16 + 16].to_vec();
                self.paint(&mut sheet, recipe, &permissions, &mut block)
                    .with_context(|| format!("placement {x},{y}"))?;
                layout.extend(block);
                ensure!(
                    def.collision
                        .insert(format!("{id:02x}"), permissions.clone())
                        .is_none(),
                    "duplicate block"
                );
                Ok(u16::from(id))
            };
            let normal = variant(&placement.tiles)?;
            room.blocks[index] = normal;
            if let Some(signal) = &placement.signal {
                let lit = variant(&signal.lit)?;
                victory |= signal.event == format!("EVENT_MN_GYM_{slot}_DEFEATED");
                install_signal(room, &signal.event, [2 * x, 2 * y], normal, lit)?;
            }
        }
        ensure!(victory, "no victory crest");
        sheet.write(pack, room, layout)
    }

    /// Embed a dark and a lit face in each fixed wall. Leave the other three
    /// quadrants, all collision entries and the original animated tiles intact.
    pub(super) fn install_trials(
        &self,
        pack: &mut CompiledGamePack,
        room: &mut MapModule,
        slot: usize,
        stations: [[u16; 2]; 3],
        order: [usize; 3],
    ) -> Result<()> {
        let bank = &room.attributes.tileset_name;
        let data = format!("data/tilesets/{bank}");
        let mut layout = pack.runtime_files[&format!("{data}_metatiles.bin")].clone();
        let mut sheet = Sheet::resume(pack, bank, &layout)?;
        let def = pack.data.tilesets.get_mut(bank).context("gym tileset")?;
        let highlight = if slot == 6 { 4 } else { 6 };
        for (i, [x, y]) in stations.into_iter().enumerate() {
            let name = ["sun", "moon", "star"][i];
            let at = [x / 2, y / 2];
            ensure!(
                at[0] < room.attributes.width
                    && at[1] < room.attributes.height
                    && !room
                        .script_block_changes
                        .iter()
                        .any(|b| [b.x / 2, b.y / 2] == at),
                "occupied trial wall {x},{y}"
            );
            let index = usize::from(at[1] * room.attributes.width + at[0]);
            let old = usize::from(room.blocks[index]);
            let permissions = def.collision[&format!("{old:02x}")].clone();
            let mut variant = |ink: u8| -> Result<u16> {
                let id = u8::try_from(layout.len() / 16)?;
                let mut block = layout[old * 16..old * 16 + 16].to_vec();
                let tile = format!("{name}:{ink}");
                let mut recipe = ["-"; 4];
                recipe[usize::from(y % 2 * 2 + x % 2)] = &tile;
                self.paint(&mut sheet, &recipe.join(" "), &permissions, &mut block)?;
                layout.extend(block);
                ensure!(
                    def.collision
                        .insert(format!("{id:02x}"), permissions.clone())
                        .is_none()
                );
                Ok(u16::from(id))
            };
            let dark = variant(7)?;
            let lit = variant(highlight)?;
            room.blocks[index] = dark;
            let step = order
                .iter()
                .position(|&n| n == i + 1)
                .context("missing trial station")?
                + 1;
            let event = format!("EVENT_MN_GYM_{slot}_TRIAL_{step}");
            install_signal(room, &event, [at[0] * 2, at[1] * 2], dark, lit)?;
        }
        sheet.write(pack, room, layout)
    }
}

impl Sheet {
    pub(super) fn write(
        self,
        pack: &mut CompiledGamePack,
        room: &MapModule,
        layout: Vec<u8>,
    ) -> Result<()> {
        let mut sheet = self;
        let bank = &room.attributes.tileset_name;
        let data = format!("data/tilesets/{bank}");
        let gfx = format!("gfx/tilesets/{bank}");
        let def = pack.data.tilesets.get_mut(bank).context("gym tileset")?;
        let files = &mut pack.runtime_files;
        sheet.pixels.resize(4096, 0);
        sheet.inks.resize(256, 0);
        def.palette_map = sheet.inks;
        for (path, bytes) in [
            (format!("{data}.json"), serde_json::to_vec(&def.collision)?),
            (format!("{data}_metatiles.bin"), layout),
            (
                format!("{data}_palette_map.json"),
                serde_json::to_vec(&def.palette_map)?,
            ),
            (
                format!("{data}_animations.json"),
                serde_json::to_vec(&sheet.animations)?,
            ),
            (
                format!("{gfx}.png"),
                native_tile_png::from_2bpp(&sheet.pixels)?,
            ),
            (format!("{gfx}.2bpp"), sheet.pixels),
        ] {
            files.insert(path, bytes);
        }
        northstar_cave_overhaul::validate_native_art(pack, room)
    }
}

fn install_signal(
    room: &mut MapModule,
    event: &str,
    [x, y]: [u16; 2],
    normal: u16,
    lit: u16,
) -> Result<()> {
    ensure!(
        room.script_flag_commands.iter().any(|f| f.flag_id == event)
            || room
                .trainer_scripts
                .values()
                .any(|trainer| trainer.event_flag == event),
        "unknown gym event {event}"
    );
    let name = format!("{}Signal{x}At{y}", room.id);
    let on = format!("{name}Lit");
    let refresh = room
        .scripts
        .get_mut(&format!("{}RefreshGates", room.id))
        .and_then(Value::as_array_mut)
        .context("gate refresh")?;
    ensure!(
        refresh.last() == Some(&command("end", &[])),
        "unexpected refresh ending"
    );
    refresh.insert(refresh.len() - 1, command("scall", &[&name]));
    let draw = |id: u16| {
        command(
            "changeblock",
            &[&x.to_string(), &y.to_string(), &id.to_string()],
        )
    };
    room.scripts.insert(
        name,
        json!([
            command("checkevent", &[event]),
            command("iftrue", &[&on]),
            draw(normal),
            command("end", &[]),
        ]),
    );
    room.scripts
        .insert(on, json!([draw(lit), command("end", &[])]));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Gallery, palette_source};

    #[test]
    fn gym_spotlight_motifs_and_colors_fit_the_native_grid() -> anyhow::Result<()> {
        let gallery = Gallery::load()?;
        assert_eq!(gallery.rooms.len(), 8);
        for motif in gallery.motifs.values() {
            for i in 0..4 {
                motif.frames(i)?;
            }
        }
        for room in gallery.rooms.values() {
            if let Some(colors) = &room.palette {
                palette_source(colors)?;
            }
        }
        Ok(())
    }
}
