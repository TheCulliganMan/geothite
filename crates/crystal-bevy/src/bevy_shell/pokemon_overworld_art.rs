//! One source of player-scale artwork for map actors, walking partners and menus.
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_assets::minnesota_small_sprite::{FieldPose, FRONT_STEPS, SHEET_HEIGHT, walking_rgba};
use image::{Rgba, RgbaImage, imageops};
use sha2::{Digest, Sha256};

use crate::core::models::pokemon::Pokemon;

use super::{SOURCE_TILE_SIZE, SpriteArt, SpriteFrame, TILE_SIZE, northstar_cast};
#[cfg(test)]
use super::Palette;

include!(concat!(env!("OUT_DIR"), "/party_walkers.rs"));

const PREFIX: &str = "pokemon_overworld:";
const PARTY_PREFIX: &str = "pokemon_party:";
const FRAME_SIZE: u32 = 16;
const FRAME_COUNT: usize = 6;
#[cfg(test)]
const BANK_BYTES: usize = FRAME_COUNT * 64;

fn valid_token(token: &str) -> bool {
    !token.is_empty()
        && token
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn root_for(assets: &AssetRoot, token: &str) -> PathBuf {
    assets.runtime_assets().join("gfx/pokemon").join(token)
}

/// Older releases omit some walks. Only match their regional replacement
/// when the pack actually contains the species.
pub(super) fn sprite_id_if_present(assets: &AssetRoot, species: &str) -> Option<String> {
    let token = species.to_ascii_lowercase();
    if !valid_token(&token) {
        return None;
    }
    let root = root_for(assets, &token);
    let available = crate::runtime_asset_exists(root.join("overworld.2bpp"))
        || (extra_bank(&token).is_some() && crate::runtime_asset_exists(root.join("front.png")));
    available.then(|| format!("{PREFIX}{token}:normal"))
}

/// Select shiny art only for a species bank, leaving ordinary NPC IDs untouched.
pub(super) fn shiny_variant(sprite_id: &str) -> Option<String> {
    if !sprite_id.starts_with(PREFIX) && !sprite_id.starts_with(PARTY_PREFIX) {
        return None;
    }
    sprite_id
        .strip_suffix(":normal")
        .map(|key| format!("{key}:shiny"))
}

/// Use each party member's own species and appearance; eggs retain the egg icon.
pub(super) fn party_icon_id_if_present(assets: &AssetRoot, pokemon: &Pokemon) -> Option<String> {
    if pokemon.is_egg {
        return None;
    }
    let normal = sprite_id_if_present(assets, &pokemon.species.id).or_else(|| {
        let token = pokemon.species.id.to_ascii_lowercase();
        (valid_token(&token)
            && crate::runtime_asset_exists(root_for(assets, &token).join("party.2bpp")))
        .then(|| format!("{PARTY_PREFIX}{token}:normal"))
    })?;
    if super::visible_pokemon_is_shiny(pokemon) {
        shiny_variant(&normal)
    } else {
        Some(normal)
    }
}

/// Load a namespaced species bank through the existing directional sprite pipeline.
/// Returns `None` for legacy NPC IDs. Malformed custom banks are errors, never
/// permission to substitute a shared icon or a battle picture.
pub(super) fn load(
    assets: &AssetRoot,
    sprite_id: &str,
    images: &mut Assets<Image>,
) -> Result<Option<SpriteArt>> {
    if sprite_id.starts_with(PARTY_PREFIX) {
        return Ok(None);
    }
    let Some(source) = read_source(assets, sprite_id)? else {
        return Ok(None);
    };
    let mut direction = |index, mirror| super::OverworldDirectionArt {
        standing: native_pose(&source, FieldPose::Rest.frame(index), mirror, images),
        walking: Some(native_pose(&source, FieldPose::First.frame(index), mirror, images)),
        alternate_walking: Some(native_pose(&source, FieldPose::Second.frame(index), mirror, images)),
    };
    Ok(Some(SpriteArt {
        down: direction(0, false),
        up: direction(1, false),
        left: direction(2, false),
        right: direction(2, true),
    }))
}

/// Down, up, left and right, with rest and two contact poses per direction.
/// Eggs and old icon-only guests cannot supply a walking partner.
pub(super) fn follower_frames(
    assets: &AssetRoot,
    pokemon: &Pokemon,
    images: &mut Assets<Image>,
) -> Result<Option<[[SpriteFrame; 3]; 4]>> {
    let Some(id) = party_icon_id_if_present(assets, pokemon).filter(|id| id.starts_with(PREFIX))
    else {
        return Ok(None);
    };
    let Some(source) = read_source(assets, &id)? else {
        return Ok(None);
    };
    Ok(Some(std::array::from_fn(|direction| {
        let index = direction.min(2);
        [FieldPose::Rest, FieldPose::First, FieldPose::Second]
            .map(|pose| native_pose(&source, pose.frame(index), direction == 3, images))
    })))
}

fn native_pose(
    source: &RgbaImage,
    frame: usize,
    mirror: bool,
    images: &mut Assets<Image>,
) -> SpriteFrame {
    let mut pixels = imageops::crop_imm(source, 0, frame as u32 * 16, 16, 16).to_image();
    if mirror {
        imageops::flip_horizontal_in_place(&mut pixels);
    }
    northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images)
}

/// Use dedicated menu art or the walking bank's front idle/step frames.
/// Legacy IDs return `None`; malformed installed species art returns an error.
pub(super) fn load_party_frames(
    assets: &AssetRoot,
    sprite_id: &str,
    images: &mut Assets<Image>,
) -> Result<Option<[SpriteFrame; 2]>> {
    let Some(source) = read_source(assets, sprite_id)? else {
        return Ok(None);
    };
    let frames = if sprite_id.starts_with(PARTY_PREFIX) {
        [0, 1]
    } else {
        FRONT_STEPS
    };
    Ok(Some(frames.map(|frame| {
        native_pose(&source, frame, false, images)
    })))
}

pub(super) fn read_source(assets: &AssetRoot, sprite_id: &str) -> Result<Option<RgbaImage>> {
    let (key, stem, count) = if let Some(key) = sprite_id.strip_prefix(PREFIX) {
        (key, "overworld", FRAME_COUNT)
    } else if let Some(key) = sprite_id.strip_prefix(PARTY_PREFIX) {
        (key, "party", 2)
    } else {
        return Ok(None);
    };
    let (token, appearance) = key
        .split_once(':')
        .context("species overworld appearance")?;
    ensure!(valid_token(token), "invalid species overworld token");
    let palette_file = match appearance {
        "normal" => format!("{stem}.gbcpal"),
        "shiny" => format!("{stem}-shiny.gbcpal"),
        _ => anyhow::bail!("invalid species overworld appearance"),
    };
    let root = root_for(assets, token);
    let bank = root.join(format!("{stem}.2bpp"));
    let shiny = appearance == "shiny";
    if count == FRAME_COUNT
        && !crate::runtime_asset_exists(&bank)
        && let Some((bytes, normal, alternate)) = extra_bank(token)
        && crate::runtime_asset_exists(root.join("front.png"))
    {
        let words = if shiny { alternate } else { normal };
        return render_walk(token, bytes, words, shiny, true).map(Some);
    }
    let bytes = crate::read_runtime_asset(bank)
        .with_context(|| format!("read species {stem} bank {token}"))?;
    let palette_bytes = crate::read_runtime_asset(root.join(&palette_file))
        .with_context(|| format!("read species overworld palette {token}/{palette_file}"))?;
    let palette = palette_words(&palette_bytes)?;
    if count == FRAME_COUNT {
        let original = standard_bank(token)
            .is_some_and(|hash| Sha256::digest(&bytes)[..8] == hash.to_be_bytes());
        return render_walk(token, &bytes, palette, shiny, original).map(Some);
    }
    let mut source = decode_bank(&bytes, count)?;
    let palette = palette.map(super::gbc_color_to_rgb);
    // Preserve user-supplied two-pose icons and literal transparent holes.
    for pixel in source.pixels_mut().filter(|pixel| pixel[3] != 0) {
        let [r, g, b] = palette[super::palette_index_from_gray(pixel[0])];
        *pixel = Rgba([r, g, b, 255]);
    }
    Ok(Some(source))
}

/// Full walk sheet for off-map scenes. Load once when the scene opens.
pub(super) fn walker(assets: &AssetRoot, species: &str, shiny: bool) -> Option<RgbaImage> {
    let normal = sprite_id_if_present(assets, species)?;
    let id = if shiny { shiny_variant(&normal)? } else { normal };
    read_source(assets, &id).ok().flatten()
}

fn render_walk(
    token: &str,
    bank: &[u8],
    words: [u16; 4],
    shiny: bool,
    original: bool,
) -> Result<RgbaImage> {
    RgbaImage::from_raw(FRAME_SIZE, SHEET_HEIGHT, walking_rgba(token, bank, words, shiny, original)?)
        .context("native walking sheet dimensions")
}

fn palette_words(bytes: &[u8]) -> Result<[u16; 4]> {
    ensure!(bytes.len() == 8, "species overworld palette must be eight bytes");
    let words = std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
    ensure!(
        words.iter().all(|&word| word <= 0x7fff),
        "species overworld palette must use RGB555 words"
    );
    Ok(words)
}

#[cfg(test)]
fn decode_palette(bytes: &[u8]) -> Result<Palette> {
    Ok(palette_words(bytes)?.map(super::gbc_color_to_rgb))
}

fn decode_bank(bytes: &[u8], count: usize) -> Result<RgbaImage> {
    ensure!(
        bytes.len() == count * 64,
        "species bank must contain {count} complete 16x16 frames"
    );
    let mut source = RgbaImage::new(FRAME_SIZE, FRAME_SIZE * count as u32);
    for frame in 0..count {
        ensure!(
            bytes[frame * 64..(frame + 1) * 64]
                .iter()
                .any(|byte| *byte != 0),
            "species overworld frame {frame} is blank"
        );
        for y in 0..16 {
            for x in 0..16 {
                let offset = (frame * 4 + (y / 8) * 2 + x / 8) * 16 + (y % 8) * 2;
                let shift = 7 - x % 8;
                let index =
                    ((bytes[offset] >> shift) & 1) | (((bytes[offset + 1] >> shift) & 1) << 1);
                let gray = [255, 170, 85, 0][usize::from(index)];
                // Preserve literal OBJ alpha when decoding each native bank.
                // Enclosed index-zero pixels therefore never become opaque white.
                source.put_pixel(
                    x as u32,
                    (frame * 16 + y) as u32,
                    Rgba([gray, gray, gray, if index == 0 { 0 } else { 255 }]),
                );
            }
        }
    }
    Ok(source)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::prelude::{Assets, Image};
    use crystal_assets::AssetRoot;

    use super::{
        BANK_BYTES, decode_bank, decode_palette, load, load_party_frames, root_for, shiny_variant,
    };

    fn fixture() -> (AssetRoot, Vec<u8>) {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir()).expect("exclusive test mount");
        let folder = root_for(&root, "pouchid");
        std::fs::create_dir_all(&folder).expect("test art directory");
        let mut bytes = vec![0; BANK_BYTES];
        for frame in 0..6 {
            for y in 2..14 {
                for x in 2..14 {
                    let index = if (x, y) == (8, 8) {
                        0
                    } else if (x, y) == (2 + frame, 3) {
                        3
                    } else {
                        1
                    };
                    let offset = (frame * 4 + (y / 8) * 2 + x / 8) * 16 + y % 8 * 2;
                    let shift = 7 - x % 8;
                    bytes[offset] |= (index & 1) << shift;
                    bytes[offset + 1] |= ((index >> 1) & 1) << shift;
                }
            }
        }
        std::fs::write(folder.join("overworld.2bpp"), &bytes).expect("test bank");
        for (name, words) in [
            ("overworld.gbcpal", [32767u16, 31, 992, 0]),
            ("overworld-shiny.gbcpal", [32767u16, 31744, 1023, 0]),
        ] {
            let palette = words
                .into_iter()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>();
            std::fs::write(folder.join(name), palette).expect("test palette");
        }
        (root, bytes)
    }

    fn pixels<'a>(images: &'a Assets<Image>, frame: &super::super::SpriteFrame) -> &'a [u8] {
        let image = images
            .get(&frame.handle)
            .expect("production native texture");
        assert_eq!((image.width(), image.height()), (16, 16));
        image.data.as_deref().expect("readable native pixels")
    }

    #[test]
    fn species_overworld_native_raster_preserves_six_poses_alpha_mirror_and_shiny() {
        let (root, _) = fixture();
        let mut images = Assets::<Image>::default();
        let normal = load(&root, "pokemon_overworld:pouchid:normal", &mut images)
            .expect("native loader")
            .expect("custom bank");
        let shiny = load(&root, "pokemon_overworld:pouchid:shiny", &mut images)
            .expect("shiny loader")
            .expect("custom bank");
        let normal_frames = [
            &normal.down.standing,
            &normal.up.standing,
            &normal.left.standing,
            normal.down.walking.as_ref().expect("down step"),
            normal.up.walking.as_ref().expect("up step"),
            normal.left.walking.as_ref().expect("left step"),
        ];
        let fingerprints = normal_frames
            .iter()
            .map(|frame| pixels(&images, frame).to_vec())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            fingerprints.len(),
            6,
            "all authored poses reach native textures"
        );
        for frame in normal_frames {
            let rgba = pixels(&images, frame);
            assert_eq!(
                rgba[(8 * 16 + 8) * 4 + 3],
                0,
                "enclosed OBJ zero stays transparent"
            );
            assert_eq!(
                &rgba[(4 * 16 + 4) * 4..(4 * 16 + 4) * 4 + 4],
                &[255, 0, 0, 255]
            );
        }
        assert_eq!(
            &pixels(&images, &shiny.down.standing)[(4 * 16 + 4) * 4..(4 * 16 + 4) * 4 + 4],
            &[0, 0, 255, 255]
        );
        for (left, right) in [
            (&normal.left.standing, &normal.right.standing),
            (
                normal.left.walking.as_ref().expect("left step"),
                normal.right.walking.as_ref().expect("right step"),
            ),
        ] {
            let left = pixels(&images, left);
            let right = pixels(&images, right);
            for y in 0..16 {
                for x in 0..16 {
                    assert_eq!(
                        &left[(y * 16 + x) * 4..(y * 16 + x) * 4 + 4],
                        &right[(y * 16 + 15 - x) * 4..(y * 16 + 15 - x) * 4 + 4]
                    );
                }
            }
        }
    }

    #[test]
    fn party_icons_reuse_only_front_idle_and_step_with_own_palette_and_alpha() {
        let (root, _) = fixture();
        let mut images = Assets::<Image>::default();
        for appearance in ["normal", "shiny"] {
            let frames = load_party_frames(
                &root,
                &format!("pokemon_overworld:pouchid:{appearance}"),
                &mut images,
            )
            .expect("valid party bank")
            .expect("species-specific party frames");
            for (frame, pupil_x) in frames.iter().zip([2, 5]) {
                let rgba = pixels(&images, frame);
                assert_eq!(
                    frame.size,
                    super::super::Vec2::splat(super::super::TILE_SIZE * 2.0)
                );
                assert_eq!(&rgba[(3 * 16 + pupil_x) * 4..][..4], &[0, 0, 0, 255]);
                assert_eq!(rgba[(8 * 16 + 8) * 4 + 3], 0, "enclosed alpha hole");
                assert_eq!(
                    &rgba[(4 * 16 + 4) * 4..][..4],
                    if appearance == "shiny" {
                        &[0, 0, 255, 255]
                    } else {
                        &[255, 0, 0, 255]
                    }
                );
            }
        }
        assert_eq!(images.len(), 4, "only two textures per cached appearance");
        assert!(
            load_party_frames(&root, "ICON_MONSTER", &mut images)
                .expect("legacy dispatch")
                .is_none()
        );
        std::fs::write(root_for(&root, "pouchid").join("overworld.2bpp"), [0; 383])
            .expect("malformed fixture");
        assert!(load_party_frames(&root, "pokemon_overworld:pouchid:normal", &mut images).is_err());
    }

    #[test]
    fn custom_species_resolution_obeys_visible_replacements_and_rejects_invalid_banks() {
        let (root, bytes) = fixture();
        let icons = BTreeMap::from([("POUCHID".into(), "ICON_ODDISH".into())]);
        assert_eq!(
            super::super::resolve_visible_object_sprite_asset_id(
                &root,
                "SPRITE_POUCHID",
                &BTreeMap::new(),
                &icons
            ),
            "pokemon_overworld:pouchid:normal"
        );
        assert_eq!(
            super::super::resolve_visible_object_sprite_asset_id(
                &root,
                "SPRITE_POUCHID",
                &BTreeMap::from([("SPRITE_POUCHID".into(), "SPRITE_YOUNGSTER".into())]),
                &icons
            ),
            "youngster"
        );
        assert_eq!(
            shiny_variant("pokemon_overworld:pouchid:normal").as_deref(),
            Some("pokemon_overworld:pouchid:shiny")
        );
        assert!(shiny_variant("youngster").is_none());
        let mut images = Assets::<Image>::default();
        assert!(
            load(&root, "youngster", &mut images)
                .expect("legacy dispatch")
                .is_none()
        );
        assert!(load(&root, "pokemon_overworld:../pouchid:normal", &mut images).is_err());
        assert!(load(&root, "pokemon_overworld:pouchid:day", &mut images).is_err());
        assert!(decode_bank(&bytes[..383], 6).is_err());
        assert!(decode_bank(&[0; 384], 6).is_err());
        assert!(decode_palette(&[0; 7]).is_err());
        assert!(decode_palette(&[255; 8]).is_err());
    }
}
