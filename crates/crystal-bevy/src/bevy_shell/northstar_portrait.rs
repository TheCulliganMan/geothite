//! The new-game welcome uses its own supplied Tamarack, partner and player
//! portraits. Only the current model and a still lake backdrop are retained.

use std::sync::OnceLock;

use anyhow::{Context, Result};
use bevy::prelude::{AssetId, Assets, Commands, Image, Sprite, Transform, default};
use crystal_assets::AssetRoot;
use image::RgbaImage;

use super::boot_font::BootFont;
use super::northstar_lcd::{CREAM, GOLD, MINT, NIGHT, Screen};
use super::northstar_volume::Model;
use super::{
    IntroArtKey, PLAYFIELD_TOP, PokemonPictureMarker, PokemonSpriteSide, RenderedTilesetArt,
    SOURCE_TILE_SIZE, TILE_SIZE, VisibleOakIntroPhase, VisibleOakIntroSequence,
    field_window_center, menu_pokemon, northstar_opening, northstar_shore, pokemon_frame_for_art,
    trainer_card_sprite_frame,
};

pub(super) struct Portrait {
    pub(super) id: AssetId<Image>,
    sprite: RgbaImage,
    model: Model,
    left: i32,
    top: i32,
    pub(super) still: bool,
}

/// The studio preview and both welcome views share the same still shoreline.
pub(super) fn backdrop() -> &'static RgbaImage {
    static LAKE: OnceLock<RgbaImage> = OnceLock::new();
    LAKE.get_or_init(northstar_shore::welcome)
}

/// A snapshot from the same dock for the three Field Station choices. The
/// sprite above it is live, so switching views keeps the same photograph.
fn partner_photo(species: &str) -> Result<Vec<u8>> {
    let mut lcd = Screen::new(true);
    lcd.rect(39, 7, 82, 86, NIGHT);
    lcd.rect(40, 8, 80, 70, CREAM);
    for y in 0..66 {
        let row = 160 * (10 + y) + 42;
        let source = 160 * (28 + y) + 42;
        lcd.pixels[row * 4..(row + 76) * 4]
            .copy_from_slice(&backdrop().as_raw()[source * 4..(source + 76) * 4]);
    }
    lcd.rect(40, 78, 80, 1, GOLD);
    lcd.text(80 - species.len() * 3, 82, species, CREAM)?;
    Ok(lcd.pixels())
}

pub(super) fn spawn_partner(
    commands: &mut Commands,
    species: &str,
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<()> {
    let front = pokemon_frame_for_art(art, root, species, PokemonSpriteSide::Front, false, images)
        .with_context(|| format!("missing partner portrait for {species}"))?;
    let portrait = art.portraits.present(front, images);
    let key = IntroArtKey {
        asset_id: format!("partner-photo:{species}"),
    };
    if !art.intro_cache.contains_key(&key) {
        let photo = trainer_card_sprite_frame(partner_photo(species)?, images);
        art.intro_cache.insert(key.clone(), photo);
    }
    let photo = &art.intro_cache[&key];
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let (x, y) = field_window_center(0., 0., 20., 18.);
    commands.spawn((
        Sprite {
            image: photo.handle.clone(),
            custom_size: Some(photo.size * scale),
            ..default()
        },
        Transform::from_xyz(x, y, 4.0),
        PokemonPictureMarker,
    ));
    // Bottom-align the front picture on the dock, above the nameplate.
    let size = portrait.size * scale;
    commands.spawn((
        Sprite {
            image: portrait.handle,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_xyz(x, PLAYFIELD_TOP - 71. * scale + size.y * 0.5, 4.1),
        menu_pokemon::Portrait,
        PokemonPictureMarker,
    ));
    Ok(())
}

impl Portrait {
    pub(super) fn new(id: AssetId<Image>, image: &Image, player: bool) -> Self {
        let width = image.texture_descriptor.size.width as usize;
        let height = image.texture_descriptor.size.height as usize;
        let mut pixels = image.data.clone().expect("CPU introduction portrait");
        if pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 255) {
            // The player's palette-zero matte was opaque on the white LCD.
            let mask = crystal_assets::sprite_mask::background(width, height, None, |index| {
                pixels[index * 4..index * 4 + 4] == pixels[..4]
            });
            for (pixel, clear) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(mask) {
                if clear {
                    pixel[3] = 0;
                }
            }
        }
        let bottom = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .rposition(|pixel| pixel[3] != 0)
            .unwrap_or(0)
            / width;
        let model = Model::new(width, &pixels);
        let sprite = RgbaImage::from_raw(width as u32, height as u32, pixels)
            .expect("introduction portrait dimensions");
        Self {
            id,
            sprite,
            model: if player {
                model.with_ink([0x13, 0x0e, 0x2b])
            } else {
                model
            },
            left: 80 - width as i32 / 2,
            top: 88 - bottom as i32,
            still: northstar_opening::prefers_reduced_motion(),
        }
    }

    pub(super) fn draw(&self, target: &mut [u8], intro: &VisibleOakIntroSequence, modeled: bool) {
        target.copy_from_slice(&backdrop().as_raw()[..target.len()]);
        if !modeled {
            let mut canvas = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(160, 144, target)
                .expect("native welcome screen");
            image::imageops::overlay(&mut canvas, &self.sprite, self.left.into(), self.top.into());
            return;
        }
        let turn = if self.still {
            0.0
        } else if intro.wipe_active {
            f32::from(intro.wipe_window_x.saturating_sub(7)) / 112.0
        } else {
            f32::from(intro.fade_alpha) / 255.0
        };
        let phase = if self.still {
            0.0
        } else {
            f32::from(intro.blink_timer) * std::f32::consts::TAU / 60.0
        };
        let yaw = -0.14 + 0.56 * turn;
        if intro.current_sprite.as_deref() == Some("JIGLET") {
            let calling = intro.scene_phase == VisibleOakIntroPhase::Cry;
            let amplitude = if calling { 4.5 } else { 1.8 };
            let height = 3.0 + amplitude * (1.0 - phase.cos());
            let flit = if calling {
                0.24 * (phase * 2.0).sin()
            } else {
                0.14 * phase.sin()
            };
            self.model.draw_rgba(
                target,
                160,
                self.left,
                self.top - height.round() as i32,
                yaw + flit,
            );
        } else {
            self.model
                .draw_pose(target, 160, [self.left, self.top], yaw, 0.055 * phase.sin());
        }
    }
}

/// Keep the lake still during the portrait transitions. The original wipe
/// position and fade clock now reveal the dock beneath the speaker.
pub(super) fn welcome(
    pixels: Vec<u8>,
    intro: &VisibleOakIntroSequence,
    font: &BootFont,
    dialog: &str,
) -> Result<Vec<u8>> {
    let mut lcd = Screen {
        pixels,
        labels: Vec::new(),
    };
    if intro.wipe_active || intro.fade_alpha != 0 {
        let concealed = usize::from(intro.wipe_window_x.saturating_sub(7));
        let alpha = u16::from(intro.fade_alpha);
        for (i, (pixel, lake)) in lcd
            .pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(backdrop().pixels())
            .enumerate()
        {
            if intro.wipe_active && i % 160 < concealed {
                pixel.copy_from_slice(&lake.0);
            } else if alpha != 0 {
                for (channel, &bg) in pixel.iter_mut().zip(&lake.0) {
                    *channel =
                        ((u16::from(*channel) * (255 - alpha) + u16::from(bg) * alpha) / 255) as u8;
                }
            }
        }
    }
    lcd.rect(0, 96, 160, 48, NIGHT);
    lcd.rect(0, 96, 160, 1, GOLD);
    lcd.text(7, 100, "PROF. TAMARACK", CREAM)?;
    lcd.text(117, 100, "WINONA", MINT)?;
    lcd.rect(2, 109, 156, 33, [255, 248, 225]);
    for (row, line) in super::wrap_boot_text_for_box(dialog, 18, 2)
        .iter()
        .enumerate()
    {
        super::draw_time_set_text(font, line, 8, 114 + row * 14, &mut lcd.pixels)?;
    }
    if intro.waiting_for_input {
        let y = 136
            + usize::from(intro.blink_timer >= 30 && !northstar_opening::prefers_reduced_motion());
        for i in 0..4 {
            lcd.rect(149 + i, y + i, 7 - i * 2, 1, NIGHT);
        }
    }
    Ok(lcd.pixels())
}
