//! Native 160×144 player editor and Northstar field card.
use anyhow::Result;
use crystal_assets::AssetRoot;
use crystal_core::player_appearance::PlayerAppearance;

use super::super::boot_font::BootFont;
use super::super::northstar_lcd::{CREAM, GOLD, LAKE, MINT, NIGHT, Screen};
use super::super::northstar_name::shortcut;
use super::super::northstar_portrait;
use super::super::{
    Assets, Direction, ENGINE_POKEDEX_FLAG, Image, RuntimeShellSnapshot, SpriteFrame,
    boot_text_tile_len, draw_time_set_text, visible_pokedex_counts,
};
use super::{
    Designer, code,
    studio::{Panel, SECTIONS, SETS, TOOLS},
};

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

// Crop the same dock the trainer will stand on when Tamarack calls. Soften
// only the landscape so that even dark hair and clothing stay readable.
pub(super) fn preview(screen: &mut Screen, look: PlayerAppearance, section: usize) {
    screen.rect(3, 18, 57, 108, NIGHT);
    let lake = northstar_portrait::backdrop();
    for y in 0..56 {
        for x in 0..55 {
            let pixel = lake.get_pixel(x + 53, y + 33);
            let ink = std::array::from_fn(|i| u8::midpoint(pixel[i], PAPER[i]));
            screen.rect(4 + x as usize, 19 + y as usize, 1, 1, ink);
        }
    }
    screen.rect(4, 76, 55, 49, [225, 241, 229]);
    if section == 1 {
        let face = look.portrait();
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
        stamp(screen, 8, 19, 48, &look.portrait());
    }
    if section == 3 {
        stamp(screen, 7, 77, 48, &look.back_portrait());
    } else {
        for (x, direction) in [
            (6, Direction::Down),
            (24, Direction::Right),
            (41, Direction::Up),
        ] {
            stamp(screen, x, 81, 16, &look.sprite(direction, false));
        }
        screen.rect(5, 101, 53, 1, [162, 195, 181]);
        stamp(
            screen,
            11,
            105,
            16,
            &look.bike_sprite(Direction::Right, true),
        );
        stamp(
            screen,
            35,
            105,
            16,
            &look.canoe_sprite(Direction::Left, false),
        );
    }
}

pub(super) fn paper(title: &str, status: &str) -> Result<Screen> {
    let mut screen = Screen::new(true);
    screen.rect(0, 0, 160, 144, PAPER);
    screen.header(title, status, true)?;
    Ok(screen)
}

fn highlight(screen: &mut Screen, y: usize, height: usize) {
    screen.rect(63, y, 94, height, GOLD);
    screen.rect(63, y, 2, height, NIGHT);
}

impl Designer {
    pub(in crate::bevy_shell) fn render(self, base: Option<&str>) -> Result<Vec<u8>> {
        match self.panel {
            Panel::Tools => return self.tool_screen(),
            Panel::Code => return self.keyboard(),
            Panel::Look => (),
        }
        let (section, range) = self.page(base);
        let status = format!("{} {}/4", SECTIONS[section], section + 1);
        let mut screen = paper(Self::title(base), &status)?;
        preview(&mut screen, self.appearance, section);
        let step = 96 / range.len();
        for (i, (name, value)) in self
            .fields(base)
            .enumerate()
            .skip(range.start)
            .take(range.len())
        {
            let y = 18 + (i - range.start) * step;
            let selected = self.row == i;
            if selected {
                highlight(&mut screen, y, step - 1);
            } else if (i - range.start) % 2 == 1 {
                screen.rect(63, y, 94, step, LINE);
            }
            let top = y + (step - 7) / 2;
            screen.text(67, top, name, if selected { NIGHT } else { LAKE })?;
            if let Some(index) = i.checked_sub(usize::from(base.is_some())) {
                let row = self.field(index);
                if matches!(row, 0 | 2 | 4 | 5 | 7 | 14 | 15) {
                    screen.rect(99, top, 7, 7, NIGHT);
                    screen.rect(100, top + 1, 5, 5, self.appearance.swatch(row));
                }
            }
            if selected {
                screen.text(107, top, "<", NIGHT)?;
                screen.text(150, top, ">", NIGHT)?;
            }
            screen.text(131 - value.len() * 3, top, value, NIGHT)?;
        }
        for i in 0..4 {
            screen.rect(
                66 + 23 * i,
                118,
                20,
                4,
                if section == i { LAKE } else { LINE },
            );
        }
        let (apply, back) = if base.is_some() {
            ("NAME", "RESET")
        } else {
            ("OK", "BACK")
        };
        screen.rect(0, 129, 160, 15, NIGHT);
        shortcut(&mut screen, 3, "A", apply, MINT)?;
        shortcut(&mut screen, 44, "B", back, GOLD)?;
        shortcut(&mut screen, 91, "START", "TOOLS", CREAM)?;
        Ok(screen.pixels())
    }

    fn tool_screen(self) -> Result<Vec<u8>> {
        let mut screen = paper("CODE", &self.display_code())?;
        preview(&mut screen, self.preview(), 0);
        screen.text(68, 19, "PLAYER TOOLS", LAKE)?;
        for (i, &name) in TOOLS.iter().enumerate() {
            let y = 30 + i * 16;
            let selected = i == self.tool;
            if selected {
                highlight(&mut screen, y, 15);
            }
            let fg = NIGHT;
            if i == 1 {
                let name = SETS[self.outfit].0;
                screen.text(67, y + 4, "SET", if selected { NIGHT } else { LAKE })?;
                screen.text(94, y + 4, "<", fg)?;
                screen.text(124 - name.len() * 3, y + 4, name, fg)?;
                screen.text(148, y + 4, ">", fg)?;
            } else {
                screen.text(67, y + 4, name, fg)?;
                if i == 3 && self.previous.is_none() {
                    screen.text(118, y + 4, "NONE", fg)?;
                }
            }
        }
        screen.footer("A CHOOSE", "B BACK")?;
        Ok(screen.pixels())
    }

    fn keyboard(self) -> Result<Vec<u8>> {
        let mut screen = paper("ENTER CODE", "START BACK")?;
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
        screen.footer("A TYPE", "B ERASE")?;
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
    preview(&mut screen, appearance, 0);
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
