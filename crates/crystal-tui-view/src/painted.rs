//! Responsive terminal illustration. Reads real pack art and controller
//! collision, but never dispatches input or replaces authoritative state.
use crate::{SnapshotLine, TextSnapshot, snapshot::terrain_glyph};
use crystal_assets::tamarack_art::Sheet;
use crystal_assets::{sprite_mask, trainer_portraits};
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::{
    encounters::TimeOfDay,
    map::{Direction, TilePosition},
    movement::MovementMode,
};
use crystal_runtime::{RuntimeAssets, RuntimeShellSnapshot};
use image::RgbaImage;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};
use std::borrow::Cow;
use std::collections::BTreeMap;

pub(crate) mod doubles;

const INK: Color = Color::Rgb(232, 230, 218);
const MUTED: Color = Color::Rgb(159, 177, 179);
const GOLD: Color = Color::Rgb(246, 194, 113);
const GREEN: Color = Color::Rgb(129, 202, 161);
const PAPER: Color = Color::Rgb(3, 3, 18);
struct Art {
    width: usize,
    pixels: Vec<u8>,
    metatiles: Vec<u8>,
    palette: Vec<u8>,
}
type Palette = [[u8; 3]; 4];
#[cfg(test)]
#[path = "painted_trainer_portrait_tests.rs"]
mod trainer_portrait_tests;
#[derive(Default)]
pub struct PaintedRenderer {
    assets: Option<RuntimeAssets>,
    #[cfg(test)]
    fixture_files: Option<BTreeMap<String, Vec<u8>>>,
    art: BTreeMap<String, Option<Art>>,
    sprites: BTreeMap<(String, bool), Option<Sprite>>,
    actors: BTreeMap<String, Option<Actor>>,
    palettes: BTreeMap<(String, String), Vec<Palette>>,
    pub viewport: Option<crate::ViewportSize>,
    replay: std::collections::VecDeque<crate::VisibleBattleReplayFrame>,
    replay_frame: Option<crate::VisibleBattleReplayFrame>,
    scene: Option<SceneGeometry>,
    dense: bool,
    dot_sizes: Vec<u8>,
    dot_width: u16,
    dot_height: u16,
    ink_phase: f64,
    native_detail: Option<Buffer>,
}
#[derive(Clone, Copy)]
struct SceneGeometry {
    area: Rect,
    left: i16,
    top: i16,
    nx: u16,
    ny: u16,
    cw: u16,
    ch: u16,
}
struct Actor {
    width: usize,
    pixels: Vec<u8>,
    frames: usize,
    full_color: bool,
}
struct Sprite {
    size: u32,
    width: u32,
    pixels: Vec<u8>,
    background: Option<Vec<bool>>,
}
fn put(b: &mut Buffer, x: u16, y: u16, text: &str, color: Color) {
    if x < b.area.width && y < b.area.height {
        b.set_stringn(
            x,
            y,
            text,
            usize::from(b.area.width - x),
            Style::default().fg(color).bg(PAPER),
        );
    }
}
fn rule(b: &mut Buffer, y: u16, title: &str) {
    put(
        b,
        1,
        y,
        &"─".repeat(usize::from(b.area.width - 2)),
        Color::Rgb(63, 93, 98),
    );
    put(b, 2, y, &format!(" {title} "), GOLD);
}
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![];
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if line.chars().count() + usize::from(!line.is_empty()) + word.chars().count() > width
                && !line.is_empty()
            {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}
// The elevator's current-floor notice stays visible beside its destination list.
fn menu_context<'a>(
    s: &RuntimeShellSnapshot,
    t: &'a TextSnapshot,
) -> impl Iterator<Item = &'a SnapshotLine> {
    let elevator =
        s.ui.menu
            .as_ref()
            .is_some_and(|menu| menu.menu_id == "visible-shell:elevator");
    t.dialogue
        .iter()
        .filter(move |_| elevator)
        .chain(&t.menu)
        .chain(&t.prompt)
}

impl PaintedRenderer {
    /// Same layout, camera, source art and controller snapshot; denser glyphs
    /// only for real terminals. Browser circles/ASCII battle art stay unchanged.
    pub fn draw_native(
        &mut self,
        s: &RuntimeShellSnapshot,
        t: &TextSnapshot,
        cols: u16,
        rows: u16,
        notice: Option<&str>,
        help: bool,
    ) -> Buffer {
        self.draw_native_surface(s, t, cols, rows, notice, help, false)
    }
    /// The graphics adapter must not animate invisible Braille underneath its
    /// image. Build the same fine scene once per state/layout change instead.
    pub fn draw_native_surface(
        &mut self,
        s: &RuntimeShellSnapshot,
        t: &TextSnapshot,
        cols: u16,
        rows: u16,
        notice: Option<&str>,
        help: bool,
        graphics: bool,
    ) -> Buffer {
        let mut buffer = self.draw(s, t, cols, rows, notice, help, false);
        self.native_detail = None;
        if let Some(fine) = self.detailed_world(s) {
            self.native_detail = Some(fine);
            if graphics {
                let area = self.scene.expect("fine scene geometry").area;
                for y in area.y..area.bottom() {
                    for x in area.x..area.right() {
                        buffer[(x, y)].set_char(' ').set_fg(INK).set_bg(PAPER);
                    }
                }
            } else {
                self.refresh_native_dots(&mut buffer);
            }
        }
        buffer
    }
    /// Cosmetic updates use cached pack samples, never another snapshot, tile
    /// composition, controller call or menu redraw.
    pub fn refresh_native_dots(&self, buffer: &mut Buffer) {
        if let (Some(scene), Some(fine)) = (self.scene, self.native_detail.as_ref()) {
            crate::ink::pack_terminal_dots(
                buffer,
                scene.area,
                fine,
                &self.animated_dot_sizes(),
                scene.left,
                scene.top,
            );
        }
    }
    /// Exact circle sizes/colors from the shared detailed dot field. Native
    /// terminal graphics is only another output transport, not another scene.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn circle_image(&self, width: u32, height: u32) -> Option<image::RgbImage> {
        let fine = self.native_detail.as_ref()?;
        Some(crate::ink::rasterize_dots(
            fine,
            &self.animated_dot_sizes(),
            width,
            height,
        ))
    }
    pub fn advance_ink(&mut self) {
        self.advance_ink_by(0.1);
    }
    /// Shared seconds-based cosmetic clock. Never advances the controller.
    /// Bound discontinuities after hidden tabs, suspension or slow transports.
    pub fn advance_ink_by(&mut self, seconds: f64) {
        if seconds.is_finite() && seconds > 0. {
            self.ink_phase =
                (self.ink_phase + seconds.min(0.25) * 0.8) % (std::f64::consts::TAU * 100.);
        }
    }
    pub fn animated_dot_sizes(&self) -> Vec<f64> {
        let Some(scene) = self.scene else {
            return Vec::new();
        };
        self.dot_sizes
            .iter()
            .enumerate()
            .map(|(i, size)| {
                if *size == 0 {
                    return 0.;
                }
                let x = f64::from(scene.left)
                    + (i % usize::from(self.dot_width)) as f64 / f64::from(scene.cw * 2);
                let y = f64::from(scene.top)
                    + (i / usize::from(self.dot_width)) as f64 / f64::from(scene.ch * 4);
                // A constant-speed travelling wave, not sine easing with long
                // holds at the peaks. Keep fractional radii through both
                // transports and stay below the cap: no byte rounding or
                // clipped plateaus before the final pixel/glyph adapter.
                let position = (x * 0.43 + y * 0.31 + self.ink_phase)
                    .rem_euclid(std::f64::consts::TAU)
                    / std::f64::consts::PI;
                let triangle = 1. - 2. * (position - 1.).abs();
                f64::from(*size) * (0.86 + 0.12 * triangle)
            })
            .collect()
    }
    pub fn scene_bounds(&self) -> Vec<u16> {
        self.scene
            .map(|s| vec![s.area.x, s.area.y, s.area.width, s.area.height])
            .unwrap_or_default()
    }
    pub fn detailed_world(&mut self, source: &RuntimeShellSnapshot) -> Option<Buffer> {
        if source.battle.is_some() {
            return None;
        }
        let scene = self.scene?;
        let mut b = Buffer::empty(Rect::new(0, 0, scene.area.width * 2, scene.area.height * 4));
        b.set_style(b.area, Style::default().fg(INK).bg(PAPER));
        self.dot_width = b.area.width;
        self.dot_height = b.area.height;
        self.dot_sizes = vec![0; b.content.len()];
        self.dense = true;
        let height = b.area.height;
        self.world(&mut b, source, height);
        self.dense = false;
        Some(b)
    }
    pub fn replay(&mut self, replays: Vec<crate::VisibleBattleReplay>) {
        self.cancel_replay();
        self.replay = replays
            .into_iter()
            .flat_map(|r| r.frames)
            .take(160)
            .collect();
        self.advance_replay();
    }
    pub fn cancel_replay(&mut self) {
        self.replay.clear();
        self.replay_frame = None;
    }
    pub fn advance_replay(&mut self) -> bool {
        self.replay_frame = self.replay.pop_front();
        self.replay_frame.is_some()
    }
    pub fn replay_active(&self) -> bool {
        self.replay_frame.is_some()
    }
    fn double_replay_active(&self) -> bool {
        self.replay_frame.as_ref().is_some_and(|frame| frame.doubles.is_some())
    }
    /// Paint from the same verified asset store as the game controller.
    pub fn from_runtime_assets(assets: RuntimeAssets) -> Self {
        Self {
            assets: Some(assets),
            ..Self::default()
        }
    }

    #[cfg(test)]
    fn from_pack_assets(files: &BTreeMap<String, Vec<u8>>) -> Self {
        Self {
            fixture_files: Some(
                files
                    .iter()
                    .filter(|(path, _)| {
                        path.starts_with("gfx/") || path.starts_with("data/tilesets/")
                    })
                    .map(|(path, bytes)| (path.clone(), bytes.clone()))
                    .collect(),
            ),
            ..Self::default()
        }
    }
    fn bytes(&self, path: &str) -> Option<Cow<'_, [u8]>> {
        #[cfg(test)]
        if let Some(files) = &self.fixture_files {
            return files.get(path).map(|bytes| Cow::Borrowed(bytes.as_slice()));
        }
        match &self.assets {
            Some(files) if path.ends_with(".png") || path.ends_with("_metatiles.bin") => {
                files.read_once(path).ok()?
            }
            Some(files) => files.get(path).ok()?.map(Cow::Borrowed),
            None => crystal_runtime::read_runtime_asset(format!("apps/web/assets/{path}"))
                .ok()
                .map(Cow::Owned),
        }
    }
    fn image(&self, path: &str) -> Option<RgbaImage> {
        image::load_from_memory(&self.bytes(path)?)
            .ok()
            .map(|image| image.into_rgba8())
    }
    // The color companion has explicit alpha, including on bright highlights.
    // Only probe for it when first decoding a Minnesota character.
    fn character_art(&self, path: &str) -> Option<(RgbaImage, bool)> {
        let professor = match path {
            "gfx/sprites/mn_prof_tamarack.png" => Some(Sheet::Field),
            "gfx/trainers/mn_prof_tamarack.png" => Some(Sheet::Portrait),
            _ => None,
        };
        let size = if path.starts_with("gfx/sprites/mn_") {
            Some((16, 96))
        } else if path.starts_with("gfx/trainers/mn_") {
            Some((56, 56))
        } else {
            None
        };
        if let Some(size) = size
            && let Some(stem) = path.strip_suffix(".png")
            && let Some(mut image) = self.image(&format!("{stem}.color.png"))
            && image.dimensions() == size
        {
            if let Some(sheet) = professor {
                sheet.refresh(&mut image, None);
            } else if let Some(name) = stem.strip_prefix("gfx/trainers/") {
                trainer_portraits::refresh(name, &mut image, None);
            }
            return Some((image, true));
        }
        let mut image = self.image(path)?;
        let revised = if Some(image.dimensions()) != size {
            false
        } else if let Some(sheet) = professor {
            self.character_palette(path)
                .is_some_and(|palette| sheet.refresh(&mut image, Some(&palette)))
        } else if let Some(stem) = path
            .strip_prefix("gfx/trainers/")
            .and_then(|p| p.strip_suffix(".png"))
        {
            self.character_palette(path)
                .is_some_and(|palette| trainer_portraits::refresh(stem, &mut image, Some(&palette)))
        } else {
            false
        };
        Some((image, revised))
    }
    fn character_palette(&self, path: &str) -> Option<Palette> {
        let stem = path.strip_suffix(".png")?;
        self.read_palette(&format!("{stem}.gbcpal"))
    }
    fn read_palette(&self, path: &str) -> Option<Palette> {
        let bytes: [u8; 8] = self.bytes(path)?.as_ref().try_into().ok()?;
        Some(std::array::from_fn(|index| {
            let color = u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
            std::array::from_fn(|channel| {
                let value = ((color >> (channel * 5)) & 31) as u8;
                (value << 3) | (value >> 2)
            })
        }))
    }
    fn palette_bank(&mut self, path: &str, group: &str) -> Vec<Palette> {
        let key = (path.to_owned(), group.to_owned());
        if !self.palettes.contains_key(&key) {
            let bank = self
                .bytes(path)
                .and_then(|bytes| {
                    let text = std::str::from_utf8(&bytes).ok()?;
                    Some(parse_palettes(text, group))
                })
                .unwrap_or_default();
            self.palettes.insert(key.clone(), bank);
        }
        self.palettes[&key].clone()
    }
    fn load(&mut self, s: &RuntimeShellSnapshot, name: &str) {
        if self.art.contains_key(name) {
            return;
        }
        // Crossing the region must not keep every visited tileset in RAM.
        // Keep several recent rooms hot for frequent doorway transitions.
        if self.art.len() >= 4 {
            self.art.clear();
        }
        let art = (|| {
            let mut image = self.image(&format!("gfx/tilesets/{name}.png"))?;
            crystal_assets::northstar_scenery::refresh(name, image.width() as usize, image.as_mut());
            if name == "battle_tower_outside" {
                // Same authored roof substitution as the graphical frontend.
                let roof = self.image("gfx/tilesets/roofs/olivine.png")?;
                if roof.width() * roof.height() != 9 * 64 || roof.width() % 8 != 0 {
                    return None;
                }
                for tile in 0..9 {
                    let dst = tile + 10;
                    for y in 0..8 {
                        for x in 0..8 {
                            image.put_pixel(
                                dst % (image.width() / 8) * 8 + x,
                                dst / (image.width() / 8) * 8 + y,
                                *roof.get_pixel(
                                    tile % (roof.width() / 8) * 8 + x,
                                    tile / (roof.width() / 8) * 8 + y,
                                ),
                            );
                        }
                    }
                }
            }
            let metatiles = self.bytes(&format!("data/tilesets/{name}_metatiles.bin"))?;
            let palette = s
                .tilesets
                .iter()
                .find(|t| t.tileset_id == name)?
                .palette_map
                .clone();
            Some(Art {
                width: image.width() as usize,
                pixels: image.into_raw(),
                metatiles: metatiles.into_owned(),
                palette,
            })
        })();
        self.art.insert(name.to_owned(), art);
    }
    pub fn draw(
        &mut self,
        s: &RuntimeShellSnapshot,
        t: &TextSnapshot,
        cols: u16,
        rows: u16,
        notice: Option<&str>,
        help: bool,
        touchscreen: bool,
    ) -> Buffer {
        self.scene = None;
        let mut b = Buffer::empty(Rect::new(0, 0, cols, rows));
        b.set_style(b.area, Style::default().fg(INK).bg(PAPER));
        put(&mut b, 2, 0, "G E O T H I T E", GOLD);
        put(
            &mut b,
            2,
            1,
            &format!("{} · {:?}", s.overworld.map_name, s.phase),
            INK,
        );
        let location = format!("{},{}", s.overworld.tile.x, s.overworld.tile.y);
        put(&mut b, 20, 0, &location, MUTED);
        if touchscreen && cols >= 68 && rows <= 32 {
            return self.landscape(s, t, b, notice, help);
        }
        let context: Vec<String> = if help && touchscreen {
            vec![
                "Swipe: move / choose. Tap: A.".into(),
                "Hold: START. Two fingers: B.".into(),
                "Buttons below are touch targets.".into(),
                "Arrows on terrain are ledges.".into(),
                "# wall  T tree  | barrier  ? unknown".into(),
            ]
        } else if help {
            vec![
                "Arrows / WASD / HKL move or choose.".into(),
                "X/J/Space A confirm · Z/Esc B back".into(),
                "Enter START · Backspace / Tab SELECT".into(),
                "A confirms in dialogue and battles.".into(),
                "V: text/paint. F5: save. :wq: save+quit.".into(),
                "# wall  T tree  arrows: ledges  | barrier  ? unknown".into(),
            ]
        } else if !t.menu.is_empty() || !t.prompt.is_empty() {
            menu_context(s, t)
                .flat_map(|l| wrap(&l.text, usize::from(cols - 4)))
                .collect()
        } else if !t.dialogue.is_empty() {
            t.dialogue
                .iter()
                .flat_map(|l| wrap(&l.text, usize::from(cols - 4)))
                .collect()
        } else {
            vec![
                format!("{}  ${}", s.trainer.player_name, s.trainer.money),
                "# wall  T tree  v ledge  | barrier".into(),
            ]
        };
        let controls = rows - if touchscreen { 9 } else { 2 };
        let max_context = if s.battle.as_ref().is_some_and(|battle| battle.is_double) {
            controls.saturating_sub(9)
        } else {
            rows.saturating_sub(if touchscreen { 14 } else { 10 })
        };
        let height = (context.len() as u16 + 2).min(max_context);
        let cy = controls.saturating_sub(height + 1);
        if s.battle.is_some() {
            self.battle(&mut b, s, Rect::new(2, 3, cols - 4, cy.saturating_sub(4)));
        } else if let Some(species) = s.ui.active_pokemon_picture.as_deref() {
            self.portrait(
                &mut b,
                species,
                false,
                Rect::new(2, 3, cols - 4, cy.saturating_sub(4)),
            );
        } else {
            self.world(&mut b, s, cy.saturating_sub(3));
        }
        rule(
            &mut b,
            cy,
            if help {
                "FIELD GUIDE"
            } else if !t.menu.is_empty() {
                "CHOOSE"
            } else if !t.dialogue.is_empty() {
                "DIALOGUE"
            } else {
                "TRAINER"
            },
        );
        let capacity = usize::from(height.saturating_sub(1));
        let selected = context
            .iter()
            .position(|line| {
                line.trim_start().starts_with('>') || line.trim_start().starts_with('▶')
            })
            .unwrap_or(0);
        let start = selected.saturating_sub(capacity.saturating_sub(1));
        for (i, line) in context.iter().skip(start).take(capacity).enumerate() {
            put(
                &mut b,
                2,
                cy + 1 + i as u16,
                line,
                if line.trim_start().starts_with('>') || line.trim_start().starts_with('▶') {
                    GOLD
                } else {
                    INK
                },
            );
        }
        if let Some(notice) = notice {
            put(&mut b, 2, controls - 1, notice, GREEN);
        }
        rule(
            &mut b,
            controls,
            if touchscreen {
                "TOUCH"
            } else {
                t.input_hints
                    .first()
                    .map_or("ARROWS move · X confirm · Z back", |line| {
                        line.text.as_str()
                    })
            },
        );
        b
    }
    fn world(&mut self, b: &mut Buffer, s: &RuntimeShellSnapshot, height: u16) {
        let Some(map) = s.maps.iter().find(|m| m.map_name == s.overworld.map_name) else {
            return;
        };
        self.load(s, &map.attributes.tileset_name);
        let declared = map.attributes.time_of_day.as_deref();
        let indoor =
            map.attributes.environment.as_deref().is_some_and(|v| {
                v.eq_ignore_ascii_case("indoor") || v.eq_ignore_ascii_case("gate")
            });
        let group = match if indoor && !matches!(declared, Some("dark" | "darkness")) {
            Some("indoor")
        } else {
            declared
        } {
            Some("indoor" | "indoors") => "indoor",
            Some("dark" | "darkness")
                if s.progression
                    .active_engine_flags
                    .contains("STATUSFLAGS_FLASH") =>
            {
                "nite"
            }
            Some("dark" | "darkness") => "dark",
            Some("morn" | "morning") => "morn",
            Some("nite" | "night") => "nite",
            Some("day") => "day",
            _ => match s.progression.time.time_of_day {
                TimeOfDay::Morning => "morn",
                TimeOfDay::Day => "day",
                TimeOfDay::Night => "nite",
            },
        };
        let mut bank = self.palette_bank(
            &format!("gfx/tilesets/{}.pal", map.attributes.tileset_name),
            "",
        );
        if bank.is_empty() {
            bank = self.palette_bank("gfx/tilesets/bg_tiles.pal", group);
        }
        if bank.is_empty() {
            bank = self.palette_bank("gfx/tilesets/bg_tiles.pal", "day");
        }
        let actors_bank = self.palette_bank(
            "gfx/overworld/npc_sprites.pal",
            if group == "indoor" { "day" } else { group },
        );
        let mut actors = BTreeMap::new();
        for object in &s.visible_objects {
            let Some(id) = object.object_identifier.as_ref() else {
                continue;
            };
            let Some(tile) = s.visible_object_runtime_tiles.get(id) else {
                continue;
            };
            let sprite = s
                .script_events
                .variable_sprites
                .get(&object.sprite)
                .unwrap_or(&object.sprite);
            if let Some(prop) = crystal_core::northstar::field_props::FieldProp::for_object(
                &s.overworld.map_name, sprite, &object.script,
            ) {
                actors.insert((tile.x, tile.y), prop.pixels().to_vec());
                continue;
            }
            let facing = s
                .visible_object_facings
                .get(id)
                .copied()
                .unwrap_or(Direction::Down);
            let palette = actor_palette(s, sprite, object.pal);
            if let Some(pixels) = self.actor(
                sprite,
                facing,
                object.sprite_has_facings,
                &actors_bank,
                palette,
            ) {
                actors.insert((tile.x, tile.y), pixels);
            }
        }
        if !s.overworld_player_hidden {
            let female = s.trainer.player_gender == 1;
            let (sprite, override_id) = match s.overworld.mode {
                MovementMode::Normal | MovementMode::Skate => (
                    if female {
                        "SPRITE_KRIS"
                    } else {
                        "SPRITE_CHRIS"
                    },
                    s.trainer.player_palette_id,
                ),
                MovementMode::Bike => (
                    if female {
                        "SPRITE_KRIS_BIKE"
                    } else {
                        "SPRITE_CHRIS_BIKE"
                    },
                    s.trainer.player_palette_id,
                ),
                MovementMode::Surf
                    if s.script_events
                        .memory
                        .contains_key(crystal_core::systems::field_moves::CANOE_ACTIVE_MEMORY) =>
                {
                    (
                        if female {
                            "SPRITE_MN_CANOE_KRIS"
                        } else {
                            "SPRITE_MN_CANOE_CHRIS"
                        },
                        s.trainer.player_palette_id,
                    )
                }
                MovementMode::Surf => ("SPRITE_SURF", 1),
                MovementMode::SurfPika => ("SPRITE_SURFING_PIKACHU", 0),
            };
            let pixels =
                custom_player_pixels(s.trainer.player_appearance, sprite, s.overworld.facing)
                    .or_else(|| {
                        let palette_source = match sprite {
                            "SPRITE_MN_CANOE_KRIS" => "SPRITE_KRIS_BIKE",
                            "SPRITE_MN_CANOE_CHRIS" => "SPRITE_CHRIS_BIKE",
                            _ => sprite,
                        };
                        self.actor(
                            sprite,
                            s.overworld.facing,
                            true,
                            &actors_bank,
                            actor_palette(s, palette_source, override_id),
                        )
                    });
            if let Some(pixels) = pixels {
                actors.insert((s.overworld.tile.x, s.overworld.tile.y), pixels);
            }
        }
        let art = self
            .art
            .get(&map.attributes.tileset_name)
            .and_then(Option::as_ref);
        let mw = map.attributes.width.saturating_mul(2) as i16;
        let mh = map.attributes.height.saturating_mul(2) as i16;
        // The real pack tiles and actor pixels, with world-anchored dithering.
        let old = self.scene.filter(|_| self.dense);
        let cw = old.map_or(if b.area.width >= 96 { 8 } else { 6 }, |s| s.cw * 2);
        let ch = old.map_or(cw / 2, |s| s.ch * 4);
        let nx = old.map_or(
            ((b.area.width.saturating_sub(4)) / cw)
                .max(1)
                .min(21)
                .min(mw as u16),
            |s| s.nx,
        );
        let ny = old.map_or((height / ch).max(1).min(15).min(mh as u16), |s| s.ny);
        self.viewport = Some(crate::ViewportSize {
            width: nx,
            height: ny,
        });
        let left = old.map_or(
            (s.overworld.tile.x - nx as i16 / 2).clamp(0, mw - nx as i16),
            |s| s.left,
        );
        let top = old.map_or(
            (s.overworld.tile.y - ny as i16 / 2).clamp(0, mh - ny as i16),
            |s| s.top,
        );
        let ox = if self.dense {
            0
        } else {
            (b.area.width - nx * cw) / 2
        };
        let oy = if self.dense {
            0
        } else {
            3 + height.saturating_sub(ny * ch) / 2
        };
        if !self.dense {
            self.scene = Some(SceneGeometry {
                area: Rect::new(ox, oy, nx * cw, ny * ch),
                left,
                top,
                nx,
                ny,
                cw,
                ch,
            });
        }
        for y in 0..ny {
            for x in 0..nx {
                let tile = TilePosition::new(left + x as i16, top + y as i16);
                let (glyph, _) = terrain_glyph(s, map, tile);
                let bx = ox + x * cw;
                let by = oy + y * ch;
                let actor = actors.get(&(tile.x, tile.y));
                let mut pixels = [[0u8; 3]; 256];
                for py in 0..16 {
                    for px in 0..16 {
                        let index = py * 16 + px;
                        pixels[index] = art
                            .and_then(|a| {
                                a.sample(
                                    &map.blocks,
                                    usize::from(map.attributes.width),
                                    tile,
                                    px,
                                    py,
                                )
                            })
                            .map(|(gray, id)| {
                                bank.get(usize::from(id))
                                    .or_else(|| bank.first())
                                    .map_or([gray; 3], |p| p[shade(gray)])
                            })
                            .unwrap_or([36, 42, 54]);
                        if let Some(color) = actor.and_then(|a| a[index]) {
                            pixels[index] = color;
                        }
                    }
                }
                let area = Rect::new(bx, by, cw, ch);
                let mut sizes = crate::ink::tile(
                    b,
                    area,
                    &pixels,
                    tile.x,
                    tile.y,
                    if self.dense { 0. } else { self.ink_phase },
                );
                // A terrain hint belongs underneath a trainer or rider.
                if actor.is_none() {
                    crate::ink::collision(b, area, &mut sizes, glyph);
                }
                if self.dense {
                    for row in 0..ch {
                        for col in 0..cw {
                            let dst = usize::from(by + row) * usize::from(self.dot_width)
                                + usize::from(bx + col);
                            let local = usize::from(row) * usize::from(cw) + usize::from(col);
                            self.dot_sizes[dst] = sizes[local];
                        }
                    }
                }
            }
        }
    }
    fn actor(
        &mut self,
        token: &str,
        facing: Direction,
        has_facings: bool,
        bank: &[Palette],
        palette: u8,
    ) -> Option<Vec<Option<[u8; 3]>>> {
        let name = token.trim_start_matches("SPRITE_").to_ascii_lowercase();
        if !self.actors.contains_key(&name) {
            if self.actors.len() >= 48 {
                self.actors.clear();
            }
            let path = if let Some(icon) = name.strip_prefix("icon_") {
                format!("gfx/icons/{icon}.png")
            } else {
                format!("gfx/sprites/{name}.png")
            };
            let actor = self.character_art(&path).map(|(image, full_color)| {
                let width = image.width() as usize;
                let pixels = image.into_raw();
                let frames = pixels.len() / (width * width * 4);
                let uniform = |frame| {
                    let data = &pixels[frame * width * width * 4..(frame + 1) * width * width * 4];
                    data.chunks_exact(4).all(|p| p == &data[..4])
                };
                let padded = frames > 1 && !uniform(0) && (1..frames).all(|frame| uniform(frame));
                Actor {
                    width,
                    pixels,
                    frames: if padded { 1 } else { frames },
                    full_color,
                }
            });
            self.actors.insert(name.clone(), actor);
        }
        let canoe_rider = matches!(name.as_str(), "mn_canoe_chris" | "mn_canoe_kris");
        let actor = self.actors.get(&name)?.as_ref()?;
        let authored_palette = if name.starts_with("mn_") && !canoe_rider && !actor.full_color {
            self.character_palette(&format!("gfx/sprites/{name}.png"))
        } else {
            None
        };
        let frame = if has_facings {
            match facing {
                Direction::Up if actor.frames >= 2 => 1,
                Direction::Left | Direction::Right if actor.frames >= 3 => 2,
                _ => 0,
            }
        } else {
            0
        };
        let mut pixels = vec![None; 256];
        for y in 0..16 {
            for x in 0..16 {
                let sx = if facing == Direction::Right && has_facings {
                    15 - x
                } else {
                    x
                } * actor.width
                    / 16;
                let sy = y * actor.width / 16 + frame * actor.width;
                let p = actor
                    .pixels
                    .get((sy * actor.width + sx) * 4..(sy * actor.width + sx) * 4 + 4)?;
                let index = shade(p[0]);
                if p[3] != 0 && (actor.full_color || (canoe_rider && p[0] != p[1])) {
                    pixels[y * 16 + x] = Some([p[0], p[1], p[2]]);
                } else if p[3] != 0 && index != 0 {
                    pixels[y * 16 + x] = Some(
                        authored_palette
                            .as_ref()
                            .or_else(|| bank.get(usize::from(palette)))
                            .map_or([p[0]; 3], |palette| palette[index]),
                    );
                }
            }
        }
        Some(pixels)
    }
    fn landscape(
        &mut self,
        s: &RuntimeShellSnapshot,
        t: &TextSnapshot,
        mut b: Buffer,
        notice: Option<&str>,
        help: bool,
    ) -> Buffer {
        let split = b.area.width / 2;
        let controls = b.area.height - 9;
        let mut scene = Buffer::empty(Rect::new(0, 0, split - 2, b.area.height));
        scene.set_style(scene.area, Style::default().fg(INK).bg(PAPER));
        if let Some(battle) = s.battle.as_ref() {
            if battle.trainer_portrait_visible && !self.double_replay_active() {
                let label = match &battle.kind {
                    crystal_runtime::RuntimeBattleKind::Trainer { trainer_name, .. } => {
                        trainer_name.as_str()
                    }
                    _ => "TRAINER",
                };
                put(&mut b, split, 3, label, GOLD);
                let area = Rect::new(2, 3, split - 6, controls.saturating_sub(3));
                self.enemy_portrait(&mut scene, battle, area);
            } else if battle.is_double {
                let area = Rect::new(0, 3, scene.area.width, controls.saturating_sub(3));
                self.double_battle(&mut scene, s, battle, area);
            } else {
                let half = controls.saturating_sub(4) / 2;
                let bounds = Rect::new(0, 3, scene.area.width, controls.saturating_sub(3));
                let enemy_offset = self
                    .replay_frame
                    .as_ref()
                    .map_or([0; 2], |f| f.enemy_offset);
                let player_offset = self
                    .replay_frame
                    .as_ref()
                    .map_or([0; 2], |f| f.player_offset);
                self.enemy_portrait(
                    &mut scene,
                    battle,
                    portrait_motion_rect(bounds, Rect::new(2, 3, split - 6, half), enemy_offset),
                );
                put(
                    &mut b,
                    split,
                    3,
                    &format!(
                        "{} Lv{}",
                        battle.enemy_pokemon.nickname, battle.enemy_pokemon.level
                    ),
                    GOLD,
                );
                health(
                    &mut b,
                    Rect::new(split, 4, split - 2, 2),
                    battle.enemy_pokemon.hp,
                    battle.enemy_pokemon.max_hp,
                );
                if let Some(index) = battle.active_player_party_index
                    && let Some(slot) = s.party.slots.iter().find(|slot| slot.index == index)
                {
                    put(
                        &mut b,
                        split,
                        7,
                        &format!("{} Lv{}", slot.pokemon.nickname, slot.pokemon.level),
                        GREEN,
                    );
                    health(
                        &mut b,
                        Rect::new(split, 8, split - 2, 2),
                        slot.pokemon.hp,
                        slot.pokemon.max_hp,
                    );
                    self.portrait(
                        &mut scene,
                        &slot.pokemon.species.id,
                        true,
                        portrait_motion_rect(
                            bounds,
                            Rect::new(2, 3 + half, split - 6, half),
                            player_offset,
                        ),
                    );
                }
                if let Some(frame) = &self.replay_frame {
                    for piece in &frame.pieces {
                        paint_effect(&mut scene, bounds, piece);
                    }
                }
            }
        } else if let Some(species) = s.ui.active_pokemon_picture.as_deref() {
            let area = Rect::new(0, 3, scene.area.width, controls.saturating_sub(3));
            self.portrait(&mut scene, species, false, area);
        } else {
            self.world(&mut scene, s, controls.saturating_sub(4));
        }
        for y in 3..controls {
            for x in 0..scene.area.width {
                b[(x, y)] = scene[(x, y)].clone();
            }
        }
        let lines = if help {
            vec![
                "Swipe to move. Tap A.".to_owned(),
                "Two fingers B. Hold START.".to_owned(),
            ]
        } else if !t.menu.is_empty() || !t.prompt.is_empty() {
            menu_context(s, t).map(|line| line.text.clone()).collect()
        } else if !t.dialogue.is_empty() {
            t.dialogue.iter().map(|line| line.text.clone()).collect()
        } else {
            vec![
                format!("{} ${}", s.trainer.player_name, s.trainer.money),
                "# wall  T tree  v ledge".to_owned(),
            ]
        };
        let start = if s.battle.as_ref().is_some_and(|battle| !battle.is_double) {
            11
        } else {
            3
        };
        let lines: Vec<_> = lines
            .iter()
            .flat_map(|line| wrap(line, usize::from(b.area.width - split - 2)))
            .collect();
        let capacity = usize::from(controls.saturating_sub(start + 1));
        let selected = lines
            .iter()
            .position(|line| line.trim_start().starts_with('>'))
            .unwrap_or(0);
        for (i, line) in lines
            .iter()
            .skip(selected.saturating_sub(capacity.saturating_sub(1)))
            .take(capacity)
            .enumerate()
        {
            put(
                &mut b,
                split,
                start + i as u16,
                line,
                if line.trim_start().starts_with('>') {
                    GOLD
                } else {
                    INK
                },
            );
        }
        if let Some(notice) = notice {
            put(&mut b, split, controls - 1, notice, GREEN);
        }
        rule(&mut b, controls, "TOUCH");
        b
    }
    fn battle(&mut self, b: &mut Buffer, s: &RuntimeShellSnapshot, area: Rect) {
        let Some(battle) = &s.battle else { return };
        let half = area.width / 2;
        let height = area.height / 2;
        if battle.trainer_portrait_visible && !self.double_replay_active() {
            let label = match &battle.kind {
                crystal_runtime::RuntimeBattleKind::Trainer { trainer_name, .. } => {
                    trainer_name.as_str()
                }
                _ => "TRAINER",
            };
            put(b, area.x, area.y, label, GOLD);
            let portrait = if b.area.width < 68 {
                let available_height = area.height.saturating_sub(2);
                let height = available_height.min(area.width.div_ceil(2));
                Rect::new(
                    area.x,
                    area.y + 2 + (available_height - height) / 2,
                    area.width,
                    height,
                )
            } else {
                Rect::new(area.x + half, area.y, half, area.height)
            };
            self.enemy_portrait(b, battle, portrait);
            return;
        }
        if battle.is_double {
            self.double_battle(b, s, battle, area);
            return;
        }
        let enemy = &battle.enemy_pokemon;
        put(
            b,
            area.x,
            area.y,
            &format!("{} Lv{}", enemy.nickname, enemy.level),
            GOLD,
        );
        health(
            b,
            Rect::new(area.x, area.y + 1, half.saturating_sub(1), 2),
            enemy.hp,
            enemy.max_hp,
        );
        let shift = |r, offset| portrait_motion_rect(area, r, offset);
        let enemy_offset = self
            .replay_frame
            .as_ref()
            .map_or([0; 2], |f| f.enemy_offset);
        let player_offset = self
            .replay_frame
            .as_ref()
            .map_or([0; 2], |f| f.player_offset);
        self.enemy_portrait(
            b,
            battle,
            shift(Rect::new(area.x + half, area.y, half, height), enemy_offset),
        );
        if let Some(index) = battle.active_player_party_index
            && let Some(slot) = s.party.slots.iter().find(|slot| slot.index == index)
        {
            let player = &slot.pokemon;
            self.portrait(
                b,
                &player.species.id,
                true,
                shift(
                    Rect::new(area.x, area.y + height, half, height),
                    player_offset,
                ),
            );
            let hud_y = area.y + area.height.saturating_sub(4);
            put(
                b,
                area.x + half,
                hud_y,
                &format!("{} Lv{}", player.nickname, player.level),
                GREEN,
            );
            health(
                b,
                Rect::new(area.x + half, hud_y + 1, half, 2),
                player.hp,
                player.max_hp,
            );
        }
        if let Some(frame) = &self.replay_frame {
            for piece in &frame.pieces {
                paint_effect(b, area, piece);
            }
        }
        // Effects must not obscure the live, readable health HUD.
        put(
            b,
            area.x,
            area.y,
            &format!("{} Lv{}", enemy.nickname, enemy.level),
            GOLD,
        );
        health(
            b,
            Rect::new(area.x, area.y + 1, half.saturating_sub(1), 2),
            enemy.hp,
            enemy.max_hp,
        );
        if let Some(index) = battle.active_player_party_index
            && let Some(slot) = s.party.slots.iter().find(|slot| slot.index == index)
        {
            let y = area.y + area.height.saturating_sub(4);
            put(
                b,
                area.x + half,
                y,
                &format!("{} Lv{}", slot.pokemon.nickname, slot.pokemon.level),
                GREEN,
            );
            health(
                b,
                Rect::new(area.x + half, y + 1, half, 2),
                slot.pokemon.hp,
                slot.pokemon.max_hp,
            );
        }
    }
    fn enemy_portrait(
        &mut self,
        b: &mut Buffer,
        battle: &crystal_runtime::RuntimeBattleSnapshot,
        area: Rect,
    ) {
        if battle.trainer_portrait_visible
            && let Some(portrait) = &battle.trainer_portrait
        {
            self.portrait_asset(b, &format!("gfx/trainers/{portrait}.png"), false, area);
        } else {
            self.portrait(b, &battle.enemy_pokemon.species.id, false, area);
        }
    }
    fn portrait(&mut self, b: &mut Buffer, species: &str, back: bool, area: Rect) {
        if area.height == 0 || area.width == 0 {
            return;
        }
        self.portrait_asset(b, &Self::portrait_path(species, back), back, area);
    }
    fn portrait_path(species: &str, back: bool) -> String {
        let species = species.to_ascii_lowercase().replace('-', "_");
        let species = if species == "unown" {
            "unown_a".to_owned()
        } else {
            species
        };
        format!(
            "gfx/pokemon/{species}/{}.png",
            if back { "back" } else { "front" }
        )
    }
    // Match the graphical renderer on the single displayed frame. Later
    // animation frames can have different masks, even within the same PNG.
    fn portrait_background(
        &self,
        path: &str,
        image: &mut RgbaImage,
        back: bool,
    ) -> Option<Vec<bool>> {
        let width = image.width() as usize;
        let height = width.min(image.height() as usize);
        let pixels = &mut image.as_mut().as_chunks_mut::<4>().0[..width * height];
        if pixels.iter().any(|pixel| pixel[3] != 255) {
            return None;
        }
        let species = path
            .strip_prefix("gfx/pokemon/")
            .and_then(|p| p.split_once('/'))
            .map(|(id, _)| id);
        let palette = self
            .character_palette(path)
            .or_else(|| self.read_palette(&format!("gfx/pokemon/{}/normal.gbcpal", species?)));
        let rgba = palette.map(|inks| inks.map(|[r, g, b]| [r, g, b, 255]));
        let paper = rgba.map_or([255; 4], |inks| inks[0]);
        let matches = |i: usize| pixels[i] == paper;
        Some(if let Some(id) = species {
            if back {
                let outline = [0, 0, 0, 255];
                let inks = rgba.unwrap_or([paper, paper, outline, outline]);
                sprite_mask::back_portrait(width, height, id, pixels, inks)
            } else {
                let mut mask = sprite_mask::background(width, height, Some(id), matches);
                if let Some(inks) = rgba {
                    sprite_mask::finish_portrait(id, pixels, inks, Some(&mut mask));
                }
                mask
            }
        } else {
            let stem = path.strip_prefix("gfx/trainers/")?.strip_suffix(".png")?;
            sprite_mask::trainer_background(width, height, stem, matches)
        })
    }
    fn portrait_asset(&mut self, b: &mut Buffer, path: &str, back: bool, area: Rect) {
        self.portrait_asset_clipped(b, path, back, area, area.bottom());
    }
    fn portrait_asset_clipped(
        &mut self,
        b: &mut Buffer,
        path: &str,
        back: bool,
        area: Rect,
        bottom: u16,
    ) {
        if area.height == 0 || area.width == 0 || area.y >= bottom {
            return;
        }
        let key = (path.to_owned(), back);
        if !self.sprites.contains_key(&key) {
            if self.sprites.len() >= 16 {
                self.sprites.clear();
            }
            let sprite = self
                .character_art(path)
                .map(|(mut image, full_color)| {
                    if path == "gfx/sprites/monster.png" && image.width() == 16 && image.height() >= 32 {
                        let row = if back { 16 } else { 0 };
                        image = image::imageops::crop_imm(&image, 0, row, 16, 16).to_image();
                        for p in image.pixels_mut() {
                            if p[0] >= 240 && p[1] >= 240 && p[2] >= 240 {
                                p[3] = 0;
                            }
                        }
                        return (image, true);
                    }
                    (image, full_color)
                })
                .map(|(mut image, full_color)| Sprite {
                    size: image.width().min(image.height()),
                    width: image.width(),
                    background: if full_color {
                        None
                    } else {
                        self.portrait_background(path, &mut image, back)
                    },
                    pixels: image.into_raw(),
                });
            self.sprites.insert(key.clone(), sprite);
        }
        let sprite = &self.sprites[&key];
        let Some(sprite) = sprite else {
            put(
                b,
                area.x,
                area.y,
                if back {
                    "(backsprite unavailable)"
                } else {
                    "(frontsprite unavailable)"
                },
                MUTED,
            );
            return;
        };
        let width = area.width.min(area.height * 2);
        let height = area.height.min(width.div_ceil(2));
        let start = area.x + (area.width - width) / 2;
        for row in 0..height.min(bottom - area.y) {
            for col in 0..width {
                let x0 = u32::from(col) * sprite.size / u32::from(width);
                let x1 = (u32::from(col + 1) * sprite.size / u32::from(width))
                    .max(x0 + 1)
                    .min(sprite.size);
                let y0 = u32::from(row) * sprite.size / u32::from(height);
                let y1 = (u32::from(row + 1) * sprite.size / u32::from(height))
                    .max(y0 + 1)
                    .min(sprite.size);
                let mut colored = [0_u32; 3];
                let mut count = 0_u32;
                let mut edge = 0_u32;
                for yy in y0..y1 {
                    for xx in x0..x1 {
                        let i = (yy * sprite.width + xx) as usize;
                        let p = &sprite.pixels[i * 4..i * 4 + 4];
                        if p[3] == 0 || sprite.background.as_ref().is_some_and(|mask| mask[i]) {
                            continue;
                        }
                        count += 1;
                        if p[..3].iter().all(|v| *v < 48) {
                            edge += 1;
                        } else {
                            for c in 0..3 {
                                colored[c] += u32::from(p[c]);
                            }
                        }
                    }
                }
                if count == 0 {
                    continue;
                }
                let coverage = count * 255 / ((x1 - x0) * (y1 - y0));
                let ch = match coverage {
                    0..=40 => '.',
                    41..=90 => ':',
                    91..=150 => '+',
                    151..=210 => '#',
                    _ => '@',
                };
                let color = if edge * 2 >= count {
                    INK
                } else {
                    let n = (count - edge).max(1);
                    Color::Rgb(
                        (colored[0] / n).max(65) as u8,
                        (colored[1] / n).max(65) as u8,
                        (colored[2] / n).max(65) as u8,
                    )
                };
                put(b, start + col, area.y + row, &ch.to_string(), color);
            }
        }
    }
}
fn health(b: &mut Buffer, area: Rect, hp: u16, max_hp: u16) {
    if area.width < 4 {
        return;
    }
    let width = area.width.min(32).saturating_sub(2);
    let hp = hp.min(max_hp);
    let filled = if max_hp == 0 {
        0
    } else {
        (u32::from(hp) * u32::from(width)).div_ceil(u32::from(max_hp)) as u16
    };
    let color = if u32::from(hp) * 5 <= u32::from(max_hp) {
        Color::Rgb(239, 108, 112)
    } else if u32::from(hp) * 2 <= u32::from(max_hp) {
        GOLD
    } else {
        GREEN
    };
    put(b, area.x, area.y, "[", MUTED);
    for x in 0..width {
        put(
            b,
            area.x + 1 + x,
            area.y,
            if x < filled { "█" } else { "░" },
            if x < filled {
                color
            } else {
                Color::Rgb(63, 93, 98)
            },
        );
    }
    put(b, area.x + width + 1, area.y, "]", MUTED);
    put(b, area.x, area.y + 1, &format!("HP {hp}/{max_hp}"), INK);
}
impl Art {
    fn sample(
        &self,
        blocks: &[u16],
        map_width: usize,
        tile: TilePosition,
        x: usize,
        y: usize,
    ) -> Option<(u8, u8)> {
        let block = *blocks.get(tile.y as usize / 2 * map_width + tile.x as usize / 2)? as usize;
        let px = x + tile.x as usize % 2 * 16;
        let py = y + tile.y as usize % 2 * 16;
        let tile_id = *self.metatiles.get(block * 16 + py / 8 * 4 + px / 8)? as usize;
        let count = self.pixels.len() / 4 / 64;
        let palette = self.palette.get(tile_id).copied().unwrap_or(0);
        let id = if palette & 8 != 0 && count % 2 == 0 {
            (tile_id & 127) + count / 2
        } else if palette & 8 != 0 && (tile_id & 127) + 128 < count {
            (tile_id & 127) + 128
        } else if tile_id < count {
            tile_id
        } else {
            tile_id.saturating_sub(128)
        };
        let columns = self.width / 8;
        if columns == 0 {
            return None;
        }
        let index = ((id / columns * 8 + py % 8) * self.width + id % columns * 8 + px % 8) * 4;
        Some((
            if *self.pixels.get(index + 3)? == 0 {
                255
            } else {
                *self.pixels.get(index)?
            },
            palette & 7,
        ))
    }
}
fn shade(gray: u8) -> usize {
    match gray {
        213..=255 => 0,
        128..=212 => 1,
        43..=127 => 2,
        _ => 3,
    }
}
fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::Rgb(r, g, b)
}
fn portrait_motion_rect(area: Rect, r: Rect, offset: [i16; 2]) -> Rect {
    let width = r.width.min(r.height * 2);
    let height = r.height.min(width.div_ceil(2));
    let r = Rect::new(r.x + (r.width - width) / 2, r.y, width, height);
    Rect::new(
        (i32::from(r.x) + i32::from(offset[0]) * i32::from(area.width) / 160).clamp(
            i32::from(area.x),
            i32::from(area.right().saturating_sub(r.width)),
        ) as u16,
        (i32::from(r.y) + i32::from(offset[1]) * i32::from(area.height) / 112).clamp(
            i32::from(area.y),
            i32::from(area.bottom().saturating_sub(r.height)),
        ) as u16,
        r.width,
        r.height,
    )
}
// Use the same north-up RGBA frame as the graphical client before dithering.
// Only the player reaches this path. Identical NPC tokens keep their pack art.
fn custom_player_pixels(
    appearance: Option<PlayerAppearance>,
    sprite: &str,
    facing: Direction,
) -> Option<Vec<Option<[u8; 3]>>> {
    let design = appearance?;
    let frame = match sprite {
        "SPRITE_CHRIS" | "SPRITE_KRIS" => design.sprite(facing, false),
        "SPRITE_CHRIS_BIKE" | "SPRITE_KRIS_BIKE" => design.bike_sprite(facing, false),
        "SPRITE_MN_CANOE_CHRIS" | "SPRITE_MN_CANOE_KRIS" => design.canoe_sprite(facing, false),
        _ => return None,
    };
    Some(
        frame
            .chunks_exact(4)
            .map(|p| (p[3] != 0).then_some([p[0], p[1], p[2]]))
            .collect(),
    )
}

fn actor_palette(s: &RuntimeShellSnapshot, sprite: &str, override_id: u8) -> u8 {
    if override_id != 0 {
        override_id & 7
    } else {
        s.presentation
            .sprite_palette_defaults
            .get(sprite)
            .copied()
            .unwrap_or(0) as u8
            & 7
    }
}
fn paint_effect(b: &mut Buffer, area: Rect, piece: &crate::VisibleBattleReplayPiece) {
    paint_effect_at(b, area, piece, |sx, sy| {
        let x = i32::from(area.x)
            + (i32::from(piece.x) + i32::from(sx)) * i32::from(area.width) / 160;
        let y = i32::from(area.y)
            + (i32::from(piece.y) + i32::from(sy)) * i32::from(area.height) / 112;
        (x, y)
    });
}

fn paint_effect_at(
    b: &mut Buffer,
    area: Rect,
    piece: &crate::VisibleBattleReplayPiece,
    project: impl Fn(u16, u16) -> (i32, i32),
) {
    // The actual production OAM raster is reinterpreted as colored ASCII.
    // Anchor sampling to source coordinates, never screen-space random noise.
    for sy in (0..piece.height).step_by(4) {
        for sx in (0..piece.width).step_by(2) {
            let i = (usize::from(sy) * usize::from(piece.width) + usize::from(sx)) * 4;
            let Some(p) = piece.rgba.get(i..i + 4) else {
                continue;
            };
            if p[3] == 0 {
                continue;
            }
            let (x, y) = project(sx, sy);
            if x < i32::from(area.x)
                || y < i32::from(area.y)
                || x >= i32::from(area.x + area.width)
                || y >= i32::from(area.y + area.height)
            {
                continue;
            }
            let density = (u16::from(p[0]) + u16::from(p[1]) + u16::from(p[2])) / 3;
            b[(x as u16, y as u16)]
                .set_symbol(match density {
                    0..=60 => "@",
                    61..=120 => "#",
                    121..=190 => "+",
                    _ => "*",
                })
                .set_fg(rgb([p[0].max(65), p[1].max(65), p[2].max(65)]))
                .set_bg(PAPER);
        }
    }
}
#[cfg(test)]
fn sample_square(pixels: &[[u8; 3]; 256], x: u16, y: u16, size: u16) -> [u8; 3] {
    let x0 = usize::from(x) * 16 / usize::from(size);
    let x1 = usize::from(x + 1) * 16 / usize::from(size);
    let y0 = usize::from(y) * 16 / usize::from(size);
    let y1 = usize::from(y + 1) * 16 / usize::from(size);
    let mut total = [0u32; 3];
    for py in y0..y1 {
        for px in x0..x1 {
            for (channel, sum) in total.iter_mut().enumerate() {
                *sum += u32::from(pixels[py * 16 + px][channel]);
            }
        }
    }
    total.map(|value| (value / ((x1 - x0) * (y1 - y0)) as u32) as u8)
}
/// The same RGB5 palette file format used by the graphical client. No extracted
/// palette catalog: read the supplied pack and honor its authored time groups.
fn parse_palettes(text: &str, group: &str) -> Vec<Palette> {
    let mut active = String::new();
    let mut pending = Vec::new();
    let mut result = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with(';') && !trimmed.to_ascii_uppercase().contains("RGB") {
            active = trimmed
                .trim_start_matches(';')
                .trim()
                .to_ascii_lowercase()
                .replace(' ', "_");
            pending.clear();
            continue;
        }
        let line = raw.split(';').next().unwrap_or("").trim();
        if !line.to_ascii_uppercase().starts_with("RGB") || (!group.is_empty() && active != group) {
            continue;
        }
        let values: Option<Vec<u8>> = line[3..]
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse().ok())
            .collect();
        let Some(values) = values else {
            return Vec::new();
        };
        if values.len() % 3 != 0 {
            return Vec::new();
        }
        for chunk in values.chunks_exact(3) {
            pending.push(
                [chunk[0], chunk[1], chunk[2]]
                    .map(|v| if v <= 31 { (v << 3) | (v >> 2) } else { v }),
            );
            if pending.len() == 4 {
                result.push([pending[0], pending[1], pending[2], pending[3]]);
                pending.clear();
            }
        }
    }
    result.into_iter().take(8).collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn painted_player_appearance_respects_facing_mount_and_transparency() {
        let design = PlayerAppearance {
            hair_style: 3,
            outfit: 5,
            ..PlayerAppearance::default()
        };
        for facing in [
            Direction::Down,
            Direction::Right,
            Direction::Up,
            Direction::Left,
        ] {
            for (token, frame) in [
                ("SPRITE_CHRIS", design.sprite(facing, false)),
                ("SPRITE_KRIS_BIKE", design.bike_sprite(facing, false)),
                ("SPRITE_MN_CANOE_CHRIS", design.canoe_sprite(facing, false)),
            ] {
                assert!(custom_player_pixels(None, token, facing).is_none());
                let pixels = custom_player_pixels(Some(design), token, facing).expect("design");
                assert_eq!(pixels.len(), 256);
                assert!(pixels.iter().any(Option::is_none));
                assert!(pixels.iter().any(Option::is_some));
                for (pixel, rgba) in pixels.iter().zip(frame.chunks_exact(4)) {
                    assert_eq!(
                        pixel.as_ref().map(|p| &p[..]),
                        (rgba[3] != 0).then_some(&rgba[..3])
                    );
                }
            }
        }
        assert!(custom_player_pixels(Some(design), "SPRITE_SURF", Direction::Down).is_none());
    }

    #[test]
    #[ignore = "requires CRYSTAL_CANOE_TEST_PACK"]
    fn painted_canoe_hull_stays_red_across_trainer_palettes() {
        let path = std::env::var_os("CRYSTAL_CANOE_TEST_PACK").expect("red canoe pack");
        let pack = crystal_assets::read_loaded_verified_compiled_game_pack(path)
            .expect("verified red canoe pack");
        let files = pack.pack().runtime_files();
        let bank = parse_palettes(
            std::str::from_utf8(&files["gfx/overworld/npc_sprites.pal"]).expect("palette text"),
            "day",
        );
        let mut painter = PaintedRenderer::from_pack_assets(files);
        for token in ["SPRITE_MN_CANOE_CHRIS", "SPRITE_MN_CANOE_KRIS"] {
            let draw = |painter: &mut PaintedRenderer, palette| {
                painter
                    .actor(token, Direction::Down, true, &bank, palette)
                    .expect("mounted actor")
            };
            let red = draw(&mut painter, 0);
            let blue = draw(&mut painter, 1);
            assert_eq!(red[13 * 16 + 6], Some([206, 49, 33]));
            assert_eq!(red[13 * 16 + 6], blue[13 * 16 + 6]);
            assert!(
                red.iter()
                    .zip(blue)
                    .any(|(a, b)| { *a == Some(bank[0][2]) && b == Some(bank[1][2]) }),
                "{token} must keep the selected clothing palette"
            );
        }
    }

    #[test]
    fn northstar_starter_pictures_use_pack_front_art_in_painted_views() {
        let Some(path) = std::env::var_os("CRYSTAL_RENDER_TEST_PACK") else {
            return;
        };
        let path = std::path::PathBuf::from(path)
            .canonicalize()
            .expect("pack path");
        let root = crystal_assets::AssetRoot::new(path.parent().expect("pack parent"));
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)
            .expect("verified Northstar pack");
        let mut painter = PaintedRenderer::from_pack_assets(loaded.pack().runtime_files());
        let runtime = crystal_runtime::CrystalRuntime::from_loaded_compiled_pack(&root, loaded)
            .expect("pack runtime");
        let mut controller =
            crystal_bevy::VisibleShellController::new_game(root, runtime, "CHRIS", None)
                .expect("new game");
        let mut source = controller.presentation_snapshot().expect("snapshot");
        for species in ["POUCHID", "KINDLIT", "BIRCHIT"] {
            source.ui.active_pokemon_picture = Some(species.to_owned());
            let text = crate::RuntimeTextRenderer::default().render(&source);
            for (cols, rows, touch) in [(80, 26, false), (45, 49, true), (80, 30, true)] {
                let buffer = painter.draw(&source, &text, cols, rows, None, false, touch);
                let visible: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
                assert!(visible.contains(species));
                assert!(!visible.contains("frontsprite unavailable"));
                let path = format!("gfx/pokemon/{}/front.png", species.to_ascii_lowercase());
                assert!(painter.sprites[&(path, false)].is_some());
                assert!(
                    buffer
                        .content
                        .iter()
                        .any(|cell| matches!(cell.symbol(), "@" | "#" | "+"))
                );
                assert!(
                    painter.scene.is_none(),
                    "world canvas must not cover the picture"
                );
            }
            let native = painter.draw_native_surface(&source, &text, 80, 26, None, false, true);
            assert!(
                native
                    .content
                    .iter()
                    .any(|cell| matches!(cell.symbol(), "@" | "#" | "+"))
            );
            #[cfg(not(target_arch = "wasm32"))]
            assert!(painter.circle_image(320, 200).is_none());
        }
    }
    #[test]
    fn portrait_motion_uses_actual_art_bounds_not_empty_slot_margins() {
        let area = Rect::new(2, 3, 124, 28);
        let enemy = Rect::new(64, 3, 62, 14);
        let resting = portrait_motion_rect(area, enemy, [0, 0]);
        assert!(portrait_motion_rect(area, enemy, [8, 0]).x > resting.x);
        let player = Rect::new(2, 17, 62, 14);
        assert!(
            portrait_motion_rect(area, player, [-8, 0]).x
                < portrait_motion_rect(area, player, [0, 0]).x
        );
    }
    #[test]
    fn painted_health_tracks_live_hp_and_thresholds() {
        for (hp, count, color) in [
            (100, 10, GREEN),
            (50, 5, GOLD),
            (10, 1, Color::Rgb(239, 108, 112)),
            (0, 0, Color::Rgb(239, 108, 112)),
        ] {
            let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 3));
            health(&mut buffer, Rect::new(0, 0, 12, 2), hp, 100);
            assert_eq!(
                buffer.content.iter().filter(|c| c.symbol() == "█").count(),
                count
            );
            if hp > 0 {
                assert_eq!(buffer[(1, 0)].fg, color);
            }
            let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
            assert!(text.contains(&format!("HP {hp}/100")));
        }
    }
    #[test]
    fn cosmetic_clock_is_elapsed_time_not_frontend_frame_count() {
        let mut terminal = PaintedRenderer::default();
        let mut browser = PaintedRenderer::default();
        for _ in 0..8 {
            terminal.advance_ink_by(0.1);
        }
        for _ in 0..5 {
            browser.advance_ink_by(0.16);
        }
        assert!((terminal.ink_phase - browser.ink_phase).abs() < 1e-10);
        assert!(
            (terminal.ink_phase - 0.64).abs() < 1e-10,
            "Keep the slower eight-second breath"
        );
        let phase = terminal.ink_phase;
        for seconds in [f64::NAN, f64::INFINITY, -1., 0.] {
            terminal.advance_ink_by(seconds);
        }
        assert_eq!(terminal.ink_phase, phase);
        terminal.advance_ink_by(1000.);
        assert!(
            (terminal.ink_phase - phase - 0.2).abs() < 1e-10,
            "No resume catch-up burst"
        );
    }
    #[test]
    fn ambient_ink_is_gentle_but_not_static() {
        let mut painter = PaintedRenderer::default();
        painter.scene = Some(SceneGeometry {
            area: Rect::new(0, 0, 1, 1),
            left: 0,
            top: 0,
            nx: 1,
            ny: 1,
            cw: 1,
            ch: 1,
        });
        painter.dot_width = 2;
        painter.dot_height = 2;
        painter.dot_sizes = vec![0, 50, 125, 250];
        let first = painter.animated_dot_sizes();
        let mut previous = first.clone();
        let mut changed = false;
        for _ in 0..80 {
            painter.advance_ink();
            let next = painter.animated_dot_sizes();
            assert_eq!(next[0], 0., "Empty paper never flickers into ink");
            for ((base, now), last) in painter.dot_sizes.iter().zip(&next).zip(&previous) {
                assert!(*now >= f64::from(*base) * 0.74 - 1e-10);
                assert!(*now <= f64::from(*base) * 0.98 + 1e-10);
                assert!(
                    (now - last).abs() <= 1.53,
                    "No aggressive radius jump per 100ms"
                );
            }
            changed |= (next[3] - first[3]).abs() >= 25.;
            previous = next;
        }
        assert!(changed, "A slow full breath must remain visible");
    }
    #[test]
    fn fractional_ink_moves_on_every_frame_without_peak_plateaus() {
        let mut painter = PaintedRenderer::default();
        painter.scene = Some(SceneGeometry {
            area: Rect::new(0, 0, 32, 8),
            left: 0,
            top: 0,
            nx: 16,
            ny: 4,
            cw: 2,
            ch: 2,
        });
        painter.dot_width = 64;
        painter.dot_height = 32;
        painter.dot_sizes = (0..2048).map(|i| [0, 50, 125, 250][i % 4]).collect();
        let mut previous = painter.animated_dot_sizes();
        let populated = painter.dot_sizes.iter().filter(|s| **s > 0).count();
        for _ in 0..240 {
            painter.advance_ink_by(1. / 30.);
            let next = painter.animated_dot_sizes();
            let moving = next
                .iter()
                .zip(&previous)
                .filter(|(a, b)| (*a - *b).abs() > 0.001)
                .count();
            assert!(
                moving > populated * 99 / 100,
                "Slow drift cannot hold for several frames at a peak"
            );
            assert!(
                next.iter()
                    .zip(&previous)
                    .all(|(a, b)| (a - b).abs() <= 0.51),
                "Every frame is a small step, not a catch-up jump"
            );
            previous = next;
        }
    }
    #[test]
    fn palettes_and_square_sampling_keep_real_colors() {
        let palettes = parse_palettes(
            "; day\nRGB 31, 31, 31, 20, 10, 0, 5, 5, 5, 0, 0, 0\n; nite\nRGB 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3",
            "day",
        );
        assert_eq!(palettes.len(), 1);
        assert_eq!(palettes[0][1], [165, 82, 0]);
        assert_eq!([shade(255), shade(170), shade(85), shade(0)], [0, 1, 2, 3]);
        assert_eq!(
            sample_square(&[[81, 145, 210]; 256], 2, 3, 8),
            [81, 145, 210]
        );
        assert_eq!(
            wrap("Oh, CHRIS! Our neighbor, PROF.", 20),
            vec!["Oh, CHRIS! Our", "neighbor, PROF."]
        );
    }
    #[test]
    fn phone_context_and_controls_fit_without_touching_game_state() {
        let root = crystal_assets::AssetRoot::new(".");
        let pack = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../content-packs/realtime-clock.browser.crystalpack");
        if !pack.is_file() {
            return;
        }
        let loaded =
            crystal_assets::read_loaded_verified_compiled_game_pack(pack.canonicalize().unwrap())
                .unwrap();
        let mut painter = PaintedRenderer::from_pack_assets(loaded.pack().runtime_files());
        let runtime =
            crystal_runtime::CrystalRuntime::from_loaded_compiled_pack(&root, loaded).unwrap();
        let mut controller =
            crystal_bevy::VisibleShellController::new_game(root, runtime, "CHRIS", None).unwrap();
        controller
            .press(crystal_core::input::GameButton::Start)
            .unwrap();
        let source = controller.presentation_snapshot().unwrap();
        let checksum = source.state_checksum.clone();
        let text = crate::RuntimeTextRenderer::default().render(&source);
        // All supplied maps share this renderer, not just the starting room.
        // Require every tileset/metatile to resolve directly from pack bytes.
        for map in &source.maps {
            painter.load(&source, &map.attributes.tileset_name);
            let art = painter.art[&map.attributes.tileset_name]
                .as_ref()
                .expect("pack tileset art");
            for y in 0..map.attributes.height * 2 {
                for x in 0..map.attributes.width * 2 {
                    for (px, py) in [(0, 0), (15, 15)] {
                        assert!(
                            art.sample(
                                &map.blocks,
                                usize::from(map.attributes.width),
                                TilePosition::new(x as i16, y as i16),
                                px,
                                py
                            )
                            .is_some(),
                            "{} ({x},{y})",
                            map.map_name
                        );
                    }
                }
            }
        }
        for (cols, rows) in [(40, 26), (45, 49), (80, 26)] {
            let buffer = painter.draw(&source, &text, cols, rows, None, false, true);
            let visible: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
            assert!(visible.contains("PACK"));
            assert!(visible.contains("SAVE"));
            assert!(visible.contains("TOUCH"));
            assert_eq!(buffer.content.len(), usize::from(cols * rows));
            assert!(
                buffer
                    .content
                    .iter()
                    .any(|cell| matches!(cell.symbol(), "·" | "•" | "●") && cell.fg != cell.bg)
            );
            assert!(
                !visible.contains('▀'),
                "overworld is ASCII illustration, not raster pixels"
            );
            let viewport = painter.viewport;
            let scene = painter.scene.unwrap();
            let fine = painter.detailed_world(&source).unwrap();
            assert_eq!(fine.area.width, scene.area.width * 2);
            assert_eq!(fine.area.height, scene.area.height * 4);
            assert_eq!(
                painter.viewport, viewport,
                "fine art has the same semantic map bounds"
            );
            assert!(
                fine.content
                    .iter()
                    .filter(|c| matches!(c.symbol(), "·" | "•" | "●"))
                    .count()
                    > 100
            );
            assert!(
                fine.content
                    .iter()
                    .all(|c| matches!(c.symbol(), " " | "·" | "•" | "●")),
                "No stray labels in the painted map"
            );
            assert!(
                fine.content.iter().all(|c| c.bg == PAPER),
                "Halftone is dots on flat paper, not pixel rectangles"
            );
            let mut hidden = source.clone();
            hidden.overworld_player_hidden = true;
            let without_player = painter.detailed_world(&hidden).unwrap();
            assert!(
                fine.content
                    .iter()
                    .zip(&without_player.content)
                    .filter(|(a, b)| a != b)
                    .count()
                    > 2,
                "The actual player sprite changes the painted scene at its authoritative tile"
            );
            painter.detailed_world(&source).unwrap();
            let sizes = painter.animated_dot_sizes();
            for _ in 0..20 {
                painter.advance_ink();
            }
            let after = painter.animated_dot_sizes();
            let visible_changes = sizes
                .iter()
                .zip(&after)
                .filter(|(a, b)| **a > 0. && (*a - *b).abs() >= 24.)
                .count();
            assert!(
                visible_changes > sizes.len() / 10,
                "Two seconds of gentle motion must change dot diameters, not just frame hashes"
            );
        }
        for (cols, rows) in [(80, 24), (93, 34), (128, 43)] {
            let buffer = painter.draw(&source, &text, cols, rows, None, false, false);
            let viewport = painter.viewport;
            let area = painter.scene.unwrap().area;
            let terminal = painter.draw_native(&source, &text, cols, rows, None, false);
            let portable_image = painter
                .circle_image(u32::from(area.width) * 12, u32::from(area.height) * 24)
                .unwrap();
            let graphics =
                painter.draw_native_surface(&source, &text, cols, rows, None, false, true);
            assert_eq!(
                painter
                    .circle_image(portable_image.width(), portable_image.height())
                    .unwrap(),
                portable_image,
                "Graphics and portable clients share the exact cached pack dot field"
            );
            assert!(
                (area.y..area.bottom())
                    .all(|y| (area.x..area.right()).all(|x| graphics[(x, y)].symbol() == " ")),
                "No hidden Braille churn under the image"
            );
            for y in 0..rows {
                for x in 0..cols {
                    if !area.contains(ratatui::layout::Position::new(x, y)) {
                        assert_eq!(
                            graphics[(x, y)],
                            terminal[(x, y)],
                            "Live captions and menus remain intact"
                        );
                    }
                }
            }
            let cached = painter.native_detail.as_ref().unwrap().clone();
            let cached_phase = painter.ink_phase;
            painter.advance_ink_by(1. / 30.);
            assert_eq!(
                painter.native_detail.as_ref().unwrap(),
                &cached,
                "Cosmetic frames do not rebuild source tiles or actors"
            );
            painter.ink_phase = cached_phase;
            let phase = painter.ink_phase;
            let image = painter
                .circle_image(u32::from(area.width) * 12, u32::from(area.height) * 24)
                .unwrap();
            for _ in 0..20 {
                painter.advance_ink();
            }
            let animated = painter.circle_image(image.width(), image.height()).unwrap();
            let pixel_change = image
                .pixels()
                .zip(animated.pixels())
                .map(|(a, b)| (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap() as f64)
                .sum::<f64>()
                / f64::from(image.width() * image.height());
            assert!(
                pixel_change > 6.,
                "Native circle motion must be visibly substantial: {pixel_change}"
            );
            // Restore the phase for the existing unchanged-adapter comparison.
            painter.ink_phase = phase;
            assert_eq!(painter.viewport, viewport);
            assert!(
                terminal.content.iter().any(|cell| cell
                    .symbol()
                    .chars()
                    .any(|c| ('\u{2801}'..='\u{28ff}').contains(&c))),
                "Native terminal uses the shared high-resolution dot field"
            );
            for y in 0..rows {
                for x in 0..cols {
                    if x < area.x || x >= area.right() || y < area.y || y >= area.bottom() {
                        assert_eq!(
                            buffer[(x, y)],
                            terminal[(x, y)],
                            "Menus/dialogue are not compressed into dots"
                        );
                    }
                }
            }
            let browser_again = painter.draw(&source, &text, cols, rows, None, false, false);
            assert_eq!(
                buffer, browser_again,
                "Terminal encoding must not change approved browser artwork"
            );
            let visible: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
            assert!(visible.contains("PACK") && visible.contains("SAVE"));
            assert!(!visible.contains("TOUCH"));
            assert!(
                buffer
                    .content
                    .iter()
                    .any(|cell| matches!(cell.symbol(), "·" | "•" | "●") && cell.fg != cell.bg)
            );
        }
        assert_eq!(
            controller.presentation_snapshot().unwrap().state_checksum,
            checksum
        );
    }
}
