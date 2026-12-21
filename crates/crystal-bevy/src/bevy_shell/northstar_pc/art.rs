//! The PC's terminal, paper lists and screen furniture.
use anyhow::Result;
use bevy::prelude::{Assets, Commands, Image};

use crate::bevy_shell::battle_panel::{GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    self as ui, PresentedFullscreenFrameSource, RenderedTilesetArt, SceneDialogMarker,
    northstar_portrait, northstar_window,
};

pub(super) const TEAL: Ink = [28, 100, 104];
pub(super) const STRIPE: Ink = [239, 234, 211];

pub(super) fn heading(title: &str, status: &str) -> Panel {
    let mut p = Panel::new(160, 144);
    p.rect(0, 0, 160, 144, NIGHT);
    let shore = northstar_portrait::backdrop().as_raw();
    p.pixels[16 * 640..112 * 640].copy_from_slice(&shore[..96 * 640]);
    northstar_window::star(&mut p, 8, 7, GOLD);
    let status = name(status, 14);
    let right = 155 - status.chars().count() * 6;
    // A full eight-character box name and 20/20 leave room for WITHDRAW
    // in the ordinary font. Use it before shortening any action name.
    if title.chars().count() * 7 <= right - 20 {
        p.title(16, 4, title, PAPER);
    } else {
        p.label(16, 4, &name(title, (right - 20) / 6), PAPER);
    }
    p.label(right, 4, &status, MINT);
    p.rect(0, 14, 160, 1, GOLD);
    p
}

pub(super) fn footer(p: &mut Panel, leading: &str, back: &str) {
    p.rect(0, 129, 160, 15, NIGHT);
    p.label(5, 133, leading, MINT);
    p.label(155 - back.chars().count() * 6, 133, back, GOLD);
}

pub(super) fn card(p: &mut Panel, x: usize, y: usize, w: usize, h: usize, face: Ink) {
    p.rect(x + 2, y, w - 4, h, NIGHT);
    p.rect(x, y + 2, w, h - 4, NIGHT);
    p.rect(x + 2, y + 1, w - 4, h - 2, GOLD);
    p.rect(x + 1, y + 2, w - 2, h - 4, GOLD);
    p.rect(x + 2, y + 2, w - 4, h - 4, face);
}

pub(super) fn row(
    p: &mut Panel,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    label: &str,
    selected: bool,
) -> Ink {
    let top = y + (height - 7) / 2;
    let ink = if selected {
        p.rect(x, y, width, height, LAKE);
        p.rect(x, y, 3, height, MINT);
        p.label(x + 5, top, ">", GOLD);
        PAPER
    } else {
        p.rect(x, y + height - 1, width, 1, STRIPE);
        NIGHT
    };
    p.label(x + 13, top, &name(label, (width - 14) / 6), ink);
    ink
}

pub(super) fn name(s: &str, limit: usize) -> String {
    let s = s
        .replace('_', " ")
        .replace("<PK><MN>", "POKÉMON")
        .to_uppercase();
    if s.chars().count() <= limit {
        return s;
    }
    let mut text: String = s.chars().take(limit - 1).collect();
    text.push('…');
    text
}

/// The scrollbar includes the final CANCEL entry, like the controller.
pub(super) fn scroll(
    p: &mut Panel,
    top: usize,
    height: usize,
    start: usize,
    rows: usize,
    total: usize,
) {
    if total <= rows {
        return;
    }
    let thumb = (height * rows / total).max(4);
    let y = (height - thumb) * start.min(total - rows) / (total - rows);
    p.rect(153, top, 2, height, STRIPE);
    p.rect(153, top + y, 2, thumb, TEAL);
}

// A small CRT sitting in front of the same lake as the partner portraits.
// The lit phosphor glyph changes as the player chooses a service.
pub(super) fn terminal(p: &mut Panel, glyph: [u8; 7]) {
    p.rect(14, 58, 25, 8, NIGHT);
    p.rect(16, 58, 21, 6, TEAL);
    p.rect(9, 63, 35, 5, NIGHT);
    p.rect(11, 64, 31, 2, PAPER);
    card(p, 5, 25, 43, 36, PAPER);
    p.rect(9, 29, 35, 25, NIGHT);
    p.rect(11, 31, 31, 21, LAKE);
    for y in (32..52).step_by(2) {
        p.rect(11, y, 31, 1, [27, 54, 78]);
    }
    p.rect(11, 31, 9, 1, TEAL);
    p.rect(10, 56, 13, 1, LAKE);
    p.rect(37, 55, 6, 3, NIGHT);
    p.rect(38, 56, 4, 1, MINT);
    for (row, bits) in glyph.into_iter().enumerate() {
        for col in 0..7 {
            if bits & (64 >> col) != 0 {
                p.rect(20 + col * 2, 34 + row * 2, 2, 2, MINT);
            }
        }
    }
    for row in 0..3 {
        let x = 7 - row;
        let y = 69 + 2 * row;
        p.rect(x - 1, y, 41 + 2 * row, 3, NIGHT);
        for key in 0..10 {
            p.rect(x + key * 4 + 1, y + 1, 3, 1, PAPER);
        }
    }
    p.rect(15, 74, 22, 1, GOLD);
}

/// Lists attached to the field use the same transform and lifetime as other
/// scene dialogue. They never replace the retained world or its camera.
pub(in crate::bevy_shell) fn overlay(
    panel: Panel,
    commands: &mut Commands,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    commands.spawn((
        panel.sprite(images, &mut art.battle_panels.pc, 0., 0., 4.),
        SceneDialogMarker,
    ));
}

pub(in crate::bevy_shell) fn fullscreen(
    panel: Panel,
    commands: &mut Commands,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    z: f32,
) -> Result<()> {
    let frame = ui::trainer_card_sprite_frame(panel.pixels, images);
    ui::commit_presented_fullscreen_frame(
        commands,
        art,
        &frame,
        PresentedFullscreenFrameSource::Transient,
        z,
        images,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{MINT, NIGHT, PAPER, Panel, heading};

    #[test]
    fn northstar_pc_longest_titles_keep_a_gutter() {
        for (title, status) in [
            ("PROF. TAMARACK", "POKÉDEX"),
            ("WITHDRAW", "LONGBOX1 20/20"),
            ("WITHDRAW ITEM", "50/50"),
            ("DEPOSIT", "< KEY ITEMS >"),
            ("PATRICK'S PC", "50/50"),
        ] {
            let p = heading(title, status);
            let right = 155 - status.chars().count() * 6;
            let mut reference = Panel::new(160, 14);
            reference.rect(0, 0, 160, 14, NIGHT);
            if matches!(title, "WITHDRAW" | "PROF. TAMARACK") {
                reference.label(16, 4, title, PAPER);
            } else {
                reference.title(16, 4, title, PAPER);
            }
            reference.label(right, 4, status, MINT);
            for y in 4..11 {
                let row = (y * 160 + 16) * 4..(y + 1) * 640;
                assert_eq!(p.pixels[row.clone()], reference.pixels[row], "{title}");
            }
        }
    }
}
