//! The new-game welcome uses its own supplied Tamarack, partner and player
//! portraits. Only the current model and a still lake backdrop are retained.

use bevy::prelude::{AssetId, Image};
use image::RgbaImage;

use super::northstar_volume::Model;
use super::{VisibleOakIntroPhase, VisibleOakIntroSequence};
use super::{northstar_opening, northstar_shore};

pub(super) struct Portrait {
    pub(super) id: AssetId<Image>,
    backdrop: RgbaImage,
    model: Model,
    left: i32,
    top: i32,
    pub(super) still: bool,
}

impl Portrait {
    pub(super) fn new(id: AssetId<Image>, image: &Image) -> Self {
        let width = image.texture_descriptor.size.width as usize;
        let height = image.texture_descriptor.size.height as usize;
        let mut pixels = image.data.clone().expect("CPU introduction portrait");
        if pixels[3] != 0 {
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
        Self {
            id,
            backdrop: northstar_shore::welcome(),
            model: Model::new(width, &pixels),
            left: 80 - width as i32 / 2,
            top: 88 - bottom as i32,
            still: northstar_opening::prefers_reduced_motion(),
        }
    }

    pub(super) fn draw(&self, target: &mut [u8], intro: &VisibleOakIntroSequence) {
        let turn = if self.still {
            0.0
        } else if intro.wipe_active {
            f32::from(intro.wipe_window_x.saturating_sub(7)) / 112.0
        } else {
            f32::from(intro.fade_alpha) / 255.0
        };
        target.copy_from_slice(&self.backdrop.as_raw()[..target.len()]);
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
