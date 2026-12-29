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
#[cfg(feature = "voxel-view")]
mod subject;
#[cfg(feature = "voxel-view")]
pub(super) use subject::Subject;
use super::{
    PLAYFIELD_TOP, PokemonPictureMarker, PokemonSpriteSide, RenderedTilesetArt, SOURCE_TILE_SIZE,
    TILE_SIZE, VisibleOakIntroPhase, VisibleOakIntroSequence, menu_pokemon, northstar_cast,
    northstar_opening, northstar_shore, pokemon_frame_for_art,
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

/// Keep the individual partner on the same bench through the picture,
/// conversation and choice. The script still owns the cry and wait.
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
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    commands.spawn((
        art.northstar_windows
            .scene(super::northstar_window::Starter::scene(species), images),
        PokemonPictureMarker,
    ));
    let name = match species {
        "POUCHID" => "POUCHID",
        "KINDLIT" => "KINDLIT",
        "BIRCHIT" => "BIRCHIT",
        _ => anyhow::bail!("unknown field station partner {species}"),
    };
    commands.spawn((
        art.northstar_windows.speaker(name, images),
        PokemonPictureMarker,
    ));
    let size = portrait.size * scale;
    commands.spawn((
        Sprite {
            image: portrait.handle,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_xyz(0., PLAYFIELD_TOP - 77. * scale + size.y * 0.5, 4.1),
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
            let mut twist = 0.055 * phase.sin();
            if intro.current_sprite.as_deref() == Some(northstar_cast::TAMARACK) {
                // Center her gaze on the viewer while her shoulders turn. At
                // the body's angle the far lens loses a column of the iris.
                twist -= yaw;
            }
            self.model
                .draw_pose(target, 160, [self.left, self.top], yaw, twist);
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

#[test]
fn tamarack_keeps_matching_eyes_through_the_welcome_turn() {
    use crystal_assets::tamarack_art::Sheet;

    use super::{VisibleOakIntroMode, empty_visible_oak_intro_sequence};

    let sprite = RgbaImage::from_raw(56, 56, Sheet::Portrait.pixels()).expect("trainer portrait");
    let mut images = Assets::default();
    let frame = northstar_cast::upload(sprite, 1.0, &mut images);
    let image = images.get(&frame.handle).expect("uploaded portrait");
    let mut portrait = Portrait::new(frame.handle.id(), image, false);
    portrait.still = false;
    let mut intro = empty_visible_oak_intro_sequence(VisibleOakIntroMode::Intro);
    intro.current_sprite = Some(northstar_cast::TAMARACK.into());
    let mut lcd = RgbaImage::new(160, 96);
    for tick in 0..60 {
        intro.blink_timer = tick;
        portrait.draw(&mut lcd, &intro, true);
        // Each three-pixel iris has a single catchlight and clear space on both sides.
        for center in [13, 21] {
            for row in 11..=13 {
                let y = portrait.top as u32 + row;
                let x = portrait.left as u32 + center;
                let white = [x - 2, x - 1, x, x + 1, x + 2].map(|x| lcd.get_pixel(x, y)[2] > 160);
                assert_eq!(
                    white,
                    [true, false, row == 12, false, true],
                    "eye at {center}, row {row}, tick {tick}"
                );
            }
        }
    }
}
