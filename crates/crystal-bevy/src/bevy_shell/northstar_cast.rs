//! Full-color Minnesota artwork shares the original portrait and walking slots.

mod battle;
mod dialogue;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Component, Image, Vec2};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_assets::AssetRoot;
use crystal_assets::tamarack_art::Sheet;
use image::{RgbaImage, imageops};

use super::{Palette, SOURCE_TILE_SIZE, SpriteArt, SpriteFrame, TILE_SIZE};

pub(super) const TAMARACK: &str = "battle-trainer:mn_prof_tamarack";
const CABIN_RYAN: &str = "battle-trainer:mn_cabin_ryan";
const CABIN_ADENA: &str = "battle-trainer:mn_cabin_adena";

pub(super) use dialogue::Illustration;

/// Minnesota opponents without a modeled counterpart retain their own
/// portrait above the battle scene, including the slide and final narration.
#[derive(Component)]
pub(super) struct Opponent;

#[cfg(feature = "voxel-view")]
pub(super) fn show_portrait(
    frame: &crystal_render_api::VisualBattleFrame,
    status: &crystal_voxel_view::BattleViewStatus,
) -> bool {
    frame.trainers[1].as_ref().is_some_and(|enemy| {
        enemy.visible
            && !status
                .modeled_trainers
                .iter()
                .any(|id| id == enemy.source_id.as_ref())
    })
}

pub(super) use battle::battle_frame;

/// Full-color portraits use their alpha silhouette during slides and in 3D.
pub(super) type Portraits = HashSet<String>;

fn portrait_path(root: &AssetRoot, asset_id: &str) -> Option<PathBuf> {
    let name = asset_id.strip_prefix("battle-trainer:mn_")?;
    let path = root
        .runtime_assets()
        .join(format!("gfx/trainers/mn_{name}.color.png"));
    crate::runtime_asset_exists(&path).then_some(path)
}

fn read(path: &Path, size: (u32, u32)) -> Result<RgbaImage> {
    let pixels = crate::open_runtime_image(path)
        .with_context(|| format!("decode character art {}", path.display()))?
        .into_rgba8();
    ensure!(
        pixels.dimensions() == size,
        "expected a {}×{} character sheet at {}",
        size.0,
        size.1,
        path.display()
    );
    Ok(pixels)
}

pub(super) fn upload(pixels: RgbaImage, scale: f32, images: &mut Assets<Image>) -> SpriteFrame {
    let (width, height) = pixels.dimensions();
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.into_raw(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    SpriteFrame {
        handle: images.add(image),
        size: Vec2::new(width as f32, height as f32) * scale,
    }
}

pub(super) fn portrait(
    root: &AssetRoot,
    asset_id: &str,
    images: &mut Assets<Image>,
) -> Result<Option<SpriteFrame>> {
    let cabin = match asset_id {
        CABIN_RYAN => Some(crystal_assets::TrainerPortraitOverrides::cabin_ryan_portrait()?),
        CABIN_ADENA => Some(crystal_assets::TrainerPortraitOverrides::cabin_adena_portrait()?),
        _ => None,
    };
    if let Some(pixels) = cabin {
        let rgba = RgbaImage::from_raw(56, 56, pixels.into_flattened())
            .context("invalid cabin portrait dimensions")?;
        return Ok(Some(upload(rgba, 1., images)));
    }
    if let Some(path) = portrait_path(root, asset_id) {
        let mut pixels = read(&path, (56, 56))?;
        if asset_id == TAMARACK {
            Sheet::Portrait.refresh(&mut pixels, None);
        } else if let Some(stem) = asset_id.strip_prefix("battle-trainer:") {
            crystal_assets::trainer_portraits::refresh(stem, &mut pixels, None);
        }
        return Ok(Some(upload(pixels, 1., images)));
    }
    // The professor never battles. Her introduction and field conversations
    // must also resolve the matched color revision on older four-ink packs.
    if asset_id == TAMARACK {
        let (mut source, palette) = super::load_portrait_source(root, asset_id)?;
        if source.dimensions() == (56, 56) && Sheet::Portrait.refresh(&mut source, Some(&palette)) {
            return Ok(Some(upload(source, 1., images)));
        }
    }
    Ok(None)
}

pub(super) fn field(
    root: &AssetRoot,
    sprite_id: &str,
    images: &mut Assets<Image>,
) -> Result<Option<SpriteArt>> {
    if !sprite_id.starts_with("mn_") {
        return Ok(None);
    }
    let path = root
        .runtime_assets()
        .join(format!("gfx/sprites/{sprite_id}.color.png"));
    if !crate::runtime_asset_exists(&path) {
        return Ok(None);
    }
    let mut sheet = read(&path, (16, 96))?;
    if sprite_id == "mn_prof_tamarack" {
        Sheet::Field.refresh(&mut sheet, None);
    }
    Ok(Some(field_frames(&sheet, images)))
}

pub(super) fn revised_field(
    sprite_id: &str,
    source: &mut RgbaImage,
    palette: &Palette,
    images: &mut Assets<Image>,
) -> Option<SpriteArt> {
    if sprite_id != "mn_prof_tamarack"
        || source.dimensions() != (16, 96)
        || !Sheet::Field.refresh(source, Some(palette))
    {
        return None;
    }
    Some(field_frames(source, images))
}

fn field_frames(sheet: &RgbaImage, images: &mut Assets<Image>) -> SpriteArt {
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    super::moving_sprite_art(|frame, mirror| {
        let mut pixels = imageops::crop_imm(sheet, 0, frame as u32 * 16, 16, 16).to_image();
        if mirror {
            imageops::flip_horizontal_in_place(&mut pixels);
        }
        upload(pixels, scale, images)
    })
}

#[cfg(all(test, feature = "voxel-view"))]
mod tests {
    use crystal_render_api::{VisualBattleFrame, VisualBattleTrainer};
    use crystal_voxel_view::BattleViewStatus;

    #[test]
    fn northstar_cast_retains_only_unmodeled_visible_opponents() {
        let mut frame = VisualBattleFrame::default();
        let mut status = BattleViewStatus::default();
        assert!(!super::show_portrait(&frame, &status));
        frame.trainers[1] = Some(VisualBattleTrainer {
            source_id: "mn_elite_fern".into(),
            release_progress: None,
            visible: true,
        });
        status.modeled_trainers.push("chris".into());
        assert!(super::show_portrait(&frame, &status));
        status.modeled_trainers.push("mn_elite_fern".into());
        assert!(!super::show_portrait(&frame, &status));
        status.modeled_trainers.clear();
        frame.trainers[1].as_mut().expect("Fern").visible = false;
        assert!(!super::show_portrait(&frame, &status));
    }
}
