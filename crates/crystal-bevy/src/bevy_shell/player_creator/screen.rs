//! Native 160×144 player editor and Northstar field card.
use anyhow::Result;
use crystal_assets::AssetRoot;
use crystal_core::player_appearance::PlayerAppearance;

use super::super::boot_font::BootFont;
use super::super::northstar_lcd::{CREAM, GOLD, Ink, LAKE, MINT, NIGHT, Screen};
use super::super::northstar_name::shortcut;
use super::super::northstar_portrait;
use super::super::{
    Assets, Direction, ENGINE_POKEDEX_FLAG, Image, RuntimeShellSnapshot, SpriteFrame,
    boot_text_tile_len, draw_time_set_text, visible_pokedex_counts,
};
use super::studio::{LOOK, Panel, SECTIONS, TOOLS};
use super::{Designer, code};

const PAPER: [u8; 3] = [255, 248, 225];
const LINE: [u8; 3] = [238, 232, 209];

pub(in crate::bevy_shell) fn portrait_frame(
    appearance: PlayerAppearance,
    back: bool,
    images: &mut Assets<Image>,
) -> SpriteFrame {
    let (height, data) = if back {
        (48, appearance.back_portrait().to_vec())
    } else {
        (56, appearance.portrait().to_vec())
    };
    let pixels = image::RgbaImage::from_raw(48, height, data).expect("player portrait dimensions");
    super::super::northstar_cast::upload(pixels, 1.0, images)
}

fn stamp(screen: &mut Screen, left: usize, top: usize, width: usize, rgba: &[u8]) {
    for (i, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            screen.rect(
                left + i % width,
                top + i / width,
                1,
                1,
                [pixel[0], pixel[1], pixel[2]],
            );
        }
    }
}

// Keep the bright keyline outside the actual portrait, even along the brim
// and fine strands of hair. The last row rests directly on the frame.
fn portrait(screen: &mut Screen, top: usize, rgba: &[u8]) {
    for (i, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let x = 8 + i % 48;
            let y = top + i / 48;
            screen.rect(x - 1, y, 3, 1, PAPER);
            if i >= 48 {
                screen.rect(x, y - 1, 1, 1, PAPER);
            }
            if i + 48 < rgba.len() / 4 {
                screen.rect(x, y + 1, 1, 1, PAPER);
            }
        }
    }
    stamp(screen, 8, top, 48, rgba);
}

// Crop the same dock the trainer will stand on when Tamarack calls.
pub(super) fn dock_backdrop(mut pixel_at: impl FnMut(usize, usize, Ink)) {
    let lake = northstar_portrait::backdrop();
    for y in 0..56 {
        for x in 0..55 {
            let pixel = lake.get_pixel(x + 53, y + 35);
            let ink =
                std::array::from_fn(|i| u8::midpoint(pixel[i], u8::midpoint(pixel[i], PAPER[i])));
            pixel_at(x as usize, y as usize, ink);
        }
    }
}

fn dock(screen: &mut Screen, look: PlayerAppearance, zoom_face: bool) {
    screen.rect(3, 18, 57, 108, NIGHT);
    dock_backdrop(|x, y, ink| screen.rect(4 + x, 19 + y, 1, 1, ink));
    let face = look.portrait();
    if zoom_face {
        let left = look.portrait_face_x().saturating_sub(13).min(48 - 27);
        for y in 0..27 {
            for x in 0..27 {
                let i = (y * 48 + x + left) * 4;
                let pixel = &face[i..i + 4];
                if pixel[3] != 0 {
                    screen.rect(5 + 2 * x, 21 + 2 * y, 2, 2, [pixel[0], pixel[1], pixel[2]]);
                }
            }
        }
    } else {
        portrait(screen, 19, &face);
    }
}

// The name and card screens reserve the right side for text. Keep the field
// lineup below the trainer on those screens.
pub(super) fn profile(screen: &mut Screen, look: PlayerAppearance) {
    dock(screen, look, false);
    screen.rect(4, 76, 55, 49, [225, 241, 229]);
    screen.rect(5, 101, 53, 1, [162, 195, 181]);
    field(
        screen,
        look,
        [(6, 81), (24, 81), (41, 81), (11, 105), (35, 105)],
    );
}

fn field(screen: &mut Screen, look: PlayerAppearance, positions: [(usize, usize); 5]) {
    let poses = [
        look.sprite(Direction::Down, false),
        look.sprite(Direction::Right, true),
        look.sprite(Direction::Up, false),
        look.bike_sprite(Direction::Right, true),
        look.canoe_sprite(Direction::Left, false),
    ];
    for ((x, y), pose) in positions.into_iter().zip(&poses) {
        stamp(screen, x, y, 16, pose);
    }
}

fn preview(screen: &mut Screen, look: PlayerAppearance, zoom_face: bool) {
    dock(screen, look, zoom_face);
    // Diagonal streaks behind the throwing pose, running toward the opponent.
    for y in 0..49 {
        for x in 0..55 {
            let ink = match x + 2 * y {
                0..=19 | 22..=25 | 62..=63 => [95, 163, 193],
                20..=21 | 48..=51 | 56..=61 | 87..=88 => [225, 255, 233],
                26..=47 | 52..=55 | 64..=70 => MINT,
                71..=86 | 89..=94 => [82, 194, 193],
                _ => [58, 123, 161],
            };
            screen.rect(4 + x, 76 + y, 1, 1, ink);
        }
    }
    portrait(screen, 77, &look.back_portrait());

    screen.rect(63, 103, 94, 23, NIGHT);
    screen.rect(64, 104, 92, 21, [208, 243, 237]);
    screen.rect(64, 119, 92, 6, [144, 210, 222]);
    screen.rect(64, 119, 72, 6, [170, 215, 156]);
    for x in [69, 87, 105, 123] {
        screen.rect(x, 122, 10, 2, [98, 167, 136]);
    }
    field(
        screen,
        look,
        [(66, 107), (84, 107), (102, 107), (120, 107), (138, 107)],
    );
}

pub(super) fn paper(title: &str, status: &str) -> Result<Screen> {
    let mut screen = Screen::new(true);
    screen.rect(0, 0, 160, 144, PAPER);
    screen.header(title, status, true)?;
    Ok(screen)
}

fn highlight(screen: &mut Screen, y: usize, height: usize, arrow: usize) {
    screen.rect(63, y, 94, height, GOLD);
    let width = (arrow - 63).max(28);
    for dy in 0..height {
        screen.rect(63, y + dy, width - dy * 3 / height, 1, NIGHT);
    }
}

fn choice(screen: &mut Screen, y: usize, left: usize, value: &str, arrows: bool) -> Result<()> {
    if arrows {
        screen.text(left, y, "<", NIGHT)?;
        screen.text(150, y, ">", NIGHT)?;
    }
    let center = (left + 156) / 2;
    screen.text(center - value.len() * 3, y, value, NIGHT)
}

fn is_color(row: usize) -> bool {
    matches!(row, 0 | 2 | 4 | 5 | 7 | 14 | 15)
}

fn chip(screen: &mut Screen, x: usize, y: usize, ink: Ink, edge: Ink) {
    screen.rect(x, y, 7, 7, edge);
    screen.rect(x + 1, y + 1, 5, 5, ink);
}

impl Designer {
    pub(in crate::bevy_shell) fn render(self, base: Option<&str>) -> Result<Vec<u8>> {
        match self.panel {
            Panel::Tools => return self.tool_screen(),
            Panel::Code => return self.keyboard(),
            Panel::Reset => {
                let mut screen = paper("RESET LOOK", "")?;
                profile(&mut screen, self.appearance);
                screen.text(67, 36, "RESET LOOK?", NIGHT)?;
                screen.text(67, 57, "ALL EDITS WILL", LAKE)?;
                screen.text(67, 68, "BE LOST.", LAKE)?;
                if cfg!(feature = "standalone") {
                    screen.footer("X RESET", "Z KEEP LOOK")?;
                } else {
                    screen.footer("A RESET", "B KEEP LOOK")?;
                }
                return Ok(screen.pixels());
            }
            Panel::Look => (),
        }
        let (section, range) = self.page(base);
        let status = format!("{} {}/4", SECTIONS[section], section + 1);
        let mut screen = paper(Self::title(base), &status)?;
        preview(&mut screen, self.appearance, section == 1);
        let step = 60 / range.len();
        for (i, (name, value)) in self
            .fields(base)
            .enumerate()
            .skip(range.start)
            .take(range.len())
        {
            let y = 18 + (i - range.start) * step;
            let selected = self.row == i;
            // Long hairstyles can borrow the space normally used for a color chip.
            let (label, left) = if value.len() > 6 { (65, 90) } else { (66, 107) };
            if selected {
                highlight(&mut screen, y, step - 1, left);
            } else if (i - range.start) % 2 == 1 {
                screen.rect(63, y, 94, step, LINE);
            }
            let top = y + (step - 7) / 2;
            screen.text(label, top, name, if selected { CREAM } else { LAKE })?;
            if let Some(index) = i.checked_sub(usize::from(base.is_some())) {
                let row = self.field(index);
                if is_color(row) {
                    let edge = if selected { PAPER } else { NIGHT };
                    chip(&mut screen, 98, top, self.appearance.swatch(row), edge);
                }
            }
            choice(&mut screen, top, left, value, selected)?;
        }
        // Row movement crosses section boundaries. Show both axes even
        // when the color palette takes up the entire next line.
        screen.rect(63, 78, 94, 12, LAKE);
        for i in 0..3 {
            screen.rect(67 - i, 80 + i, 1 + 2 * i, 1, MINT);
            screen.rect(67 - i, 87 - i, 1 + 2 * i, 1, MINT);
        }
        screen.text(73, 81, "ROW", CREAM)?;
        screen.text(99, 81, "<>", MINT)?;
        screen.text(115, 81, "CHANGE", CREAM)?;
        self.options(&mut screen, base.is_some())?;
        let (apply, back) = if base.is_some() {
            ("NEXT", "RESET")
        } else {
            ("OK", "BACK")
        };
        screen.rect(0, 129, 160, 15, NIGHT);
        shortcut(&mut screen, 3, "A", apply, MINT)?;
        shortcut(&mut screen, 44, "B", back, GOLD)?;
        shortcut(&mut screen, 91, "START", "TOOLS", CREAM)?;
        Ok(screen.pixels())
    }

    fn options(self, screen: &mut Screen, creating: bool) -> Result<()> {
        let row = self
            .row
            .checked_sub(usize::from(creating))
            .map(|i| self.field(i));
        if let Some(row) = row {
            let count = PlayerAppearance::CHOICES[row].len();
            let selected = usize::from(self.appearance.value(row));
            screen.text(138, 93, &format!("{}/{count}", selected + 1), LAKE)?;
            if is_color(row) {
                let mut sample = self.appearance;
                sample.cycle(row, -(selected as i8));
                for i in 0..count {
                    let x = 65 + 9 * i;
                    if i == selected {
                        screen.rect(x - 1, 91, 9, 11, GOLD);
                    }
                    chip(screen, x, 93, sample.swatch(row), NIGHT);
                    sample.cycle(row, 1);
                }
                return Ok(());
            }
        }
        if row.is_none() {
            return screen.text(66, 93, "CHOOSE A BASE", LAKE);
        }
        screen.text(66, 93, "OPTION", LAKE)
    }

    fn tool_screen(self) -> Result<Vec<u8>> {
        let mut screen = paper("CODE", &self.display_code())?;
        preview(&mut screen, self.preview(), false);
        let step = 84 / TOOLS.len();
        for (i, &name) in TOOLS.iter().enumerate() {
            let y = 18 + i * step;
            let selected = i == self.tool;
            if selected {
                screen.rect(63, y, 94, step - 1, GOLD);
                screen.rect(63, y, 2, step - 1, NIGHT);
            } else if i % 2 == 1 {
                screen.rect(63, y, 94, step, LINE);
            }
            let top = y + (step - 7) / 2;
            if let Some(value) = self.tool_value(i) {
                let (label, left) = if i == LOOK {
                    (name, 94)
                } else {
                    ("OUTFIT", 107)
                };
                screen.text(67, top, label, if selected { NIGHT } else { LAKE })?;
                choice(&mut screen, top, left, value, true)?;
            } else {
                screen.text(67, top, name, NIGHT)?;
                if i == 3 && self.previous.is_none() {
                    screen.text(118, top, "NONE", NIGHT)?;
                }
            }
        }
        if self.tool == LOOK && cfg!(feature = "standalone") {
            screen.footer("X USE LOOK", "Z CANCEL")?;
        } else if self.tool == LOOK {
            screen.footer("A USE LOOK", "B CANCEL")?;
        } else if cfg!(feature = "standalone") {
            screen.footer("X CHOOSE", "Z BACK")?;
        } else {
            screen.footer("A CHOOSE", "B BACK")?;
        }
        Ok(screen.pixels())
    }

    fn keyboard(self) -> Result<Vec<u8>> {
        let mut screen = paper(
            "ENTER CODE",
            if cfg!(feature = "standalone") {
                "ENTER BACK"
            } else {
                "START BACK"
            },
        )?;
        screen.rect(6, 18, 148, 18, LAKE);
        screen.text(39, 24, &self.display_code(), CREAM)?;
        for (i, &symbol) in code::SYMBOLS.iter().enumerate() {
            let x = 9 + 18 * (i % 8);
            let y = 40 + 18 * (i / 8);
            let selected = i == self.cursor;
            screen.rect(x, y, 16, 16, if selected { LAKE } else { LINE });
            screen.text(
                x + 5,
                y + 5,
                &char::from(symbol).to_string(),
                if selected { GOLD } else { NIGHT },
            )?;
        }
        let status = if self.length == self.typed.len() {
            "INVALID CODE"
        } else {
            "12 SYMBOLS TO PREVIEW"
        };
        screen.text(80 - 3 * status.len(), 116, status, LAKE)?;
        if cfg!(feature = "standalone") {
            screen.footer("X TYPE", "Z ERASE")?;
        } else {
            screen.footer("A TYPE", "B ERASE")?;
        }
        Ok(screen.pixels())
    }
}

pub(in crate::bevy_shell) fn card(
    root: &AssetRoot,
    snapshot: &RuntimeShellSnapshot,
    appearance: PlayerAppearance,
    colon: bool,
) -> Result<Vec<u8>> {
    let trainer = &snapshot.trainer;
    let mut screen = paper("TRAINER CARD", &format!("{:05}", trainer.player_id))?;
    profile(&mut screen, appearance);
    let name = &trainer.player_name;
    screen.rect(64, 18, 92, 16, LAKE);
    screen.rect(65, 19, 90, 14, MINT);
    draw_time_set_text(
        &BootFont::load(root)?,
        name,
        110 - 4 * boot_text_tile_len(name),
        22,
        &mut screen.pixels,
    )?;
    let time = &snapshot.progression.time;
    let owned = snapshot
        .progression
        .active_engine_flags
        .contains(ENGINE_POKEDEX_FLAG);
    let dex = if owned {
        visible_pokedex_counts(snapshot).1.to_string()
    } else {
        "-".into()
    };
    let badges = snapshot
        .progression
        .badges
        .johto
        .iter()
        .filter(|&&b| b)
        .count();
    for (i, (label, value)) in [
        ("MONEY", trainer.money.to_string()),
        ("DEX", dex),
        (
            "TIME",
            format!(
                "{}{}{:02}",
                time.game_time_hours,
                if colon { ":" } else { " " },
                time.game_time_minutes
            ),
        ),
        ("BADGES", badges.to_string()),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 40 + i * 17;
        screen.text(67, y, label, LAKE)?;
        screen.text(153 - 6 * value.len(), y, &value, NIGHT)?;
        screen.rect(67, y + 11, 86, 1, LINE);
    }
    screen.text(71, 113, "SELECT  EDIT", LAKE)?;
    screen.footer("A BADGES", "B BACK")?;
    Ok(screen.pixels())
}
