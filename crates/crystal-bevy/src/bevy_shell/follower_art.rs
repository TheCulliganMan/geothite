//! Pack-backed classic follower poses, resolved once when the lead changes.

use anyhow::{Context, Result, ensure};
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Image, Vec2};
use crystal_assets::AssetRoot;
use image::{RgbaImage, imageops};

use crate::core::models::Pokemon;
use crate::core::world::map::Direction;

use super::{
    OverworldDirectionArt, PokemonSpriteSide, SpriteArt, SpriteFrame, pokemon_overworld_art,
};

pub(super) struct FollowerArt {
    poses: SpriteArt,
    layout: Layout,
}

enum Layout {
    Detailed([Option<SpriteFrame>; 2]),
    Directional,
    Portrait,
    Fixed,
}

impl FollowerArt {
    /// Prefer the exact walking bank, then species party poses. An installed
    /// but malformed bank is an error. Eggs never reveal the occupant's art.
    pub(super) fn load(
        root: &AssetRoot,
        pokemon: &Pokemon,
        images: &mut Assets<Image>,
    ) -> Result<Self> {
        if pokemon.is_egg {
            return Ok(Self::pair(
                super::load_party_icon_frame(root, "ICON_EGG", images)?,
                None,
                Layout::Fixed,
            ));
        }
        let id = super::pokemon_asset_id_for_dvs(&pokemon.species.id, pokemon.dvs);
        let shiny = super::visible_pokemon_is_shiny(pokemon);
        // A generic Unown icon would discard the DV-selected letter.
        let letter = pokemon.species.id.eq_ignore_ascii_case("UNOWN");
        let bank = if letter {
            pokemon_overworld_art::sprite_id_if_present(root, &id).and_then(|normal| {
                if shiny {
                    pokemon_overworld_art::shiny_variant(&normal)
                } else {
                    Some(normal)
                }
            })
        } else {
            pokemon_overworld_art::party_icon_id_if_present(root, pokemon)
        };
        if let Some(bank) = bank {
            if let Some(poses) =
                super::follower_ink::load(root, &pokemon.species.id, &bank, images)?
            {
                return Ok(Self {
                    poses: poses.regular,
                    layout: Layout::Detailed(poses.opposite),
                });
            }
            if let Some(poses) = pokemon_overworld_art::load(root, &bank, images)? {
                let frames = [&poses.down, &poses.left, &poses.right, &poses.up];
                plant_feet(
                    frames
                        .into_iter()
                        .flat_map(|dir| std::iter::once(&dir.standing).chain(dir.walking.iter())),
                    images,
                )?;
                return Ok(Self {
                    poses,
                    layout: Layout::Directional,
                });
            }
            let pair = pokemon_overworld_art::load_party_frames(root, &bank, images)?
                .context("missing species party poses")?;
            plant_feet(pair.iter(), images)?;
            return Ok(Self::pair(pair, None, Layout::Portrait));
        }
        let front = portrait(root, &id, PokemonSpriteSide::Front, shiny, images)?;
        let back_path = super::pokemon_asset_path(root, &id, PokemonSpriteSide::Back, "png");
        let back = crate::runtime_asset_exists(back_path)
            .then(|| portrait(root, &id, PokemonSpriteSide::Back, shiny, images))
            .transpose()?;
        let layout = if letter {
            Layout::Fixed
        } else {
            Layout::Portrait
        };
        Ok(Self::pair(front, back, layout))
    }

    fn pair(front: [SpriteFrame; 2], back: Option<[SpriteFrame; 2]>, layout: Layout) -> Self {
        let direction = |[standing, step]: [SpriteFrame; 2]| OverworldDirectionArt {
            standing,
            walking: Some(step),
        };
        let down = direction(front);
        Self {
            poses: SpriteArt {
                up: back.map(direction).unwrap_or_else(|| down.clone()),
                left: down.clone(),
                right: down.clone(),
                down,
            },
            layout,
        }
    }

    /// Select idle / step / idle / opposite step. Native east poses are
    /// already mirrored by the directional loader. Never reverse a portrait
    /// mid-stride, which would also flip asymmetric markings and letters.
    pub(super) fn frame(&self, facing: Direction, stride: u8) -> (&SpriteFrame, bool) {
        let direction = self.poses.direction(facing);
        let frame = if super::object_walk_uses_action_frame(stride) {
            direction.walking.as_ref().unwrap_or(&direction.standing)
        } else {
            &direction.standing
        };
        let flip = match &self.layout {
            Layout::Detailed([down, up]) => {
                let opposite = match facing {
                    Direction::Down => down.as_ref(),
                    Direction::Up => up.as_ref(),
                    _ => None,
                };
                if super::object_walk_uses_mirrored_action_frame(stride)
                    && let Some(other) = opposite
                {
                    return (other, false);
                }
                false
            }
            Layout::Directional => {
                matches!(facing, Direction::Up | Direction::Down)
                    && super::object_walk_uses_mirrored_action_frame(stride)
            }
            Layout::Portrait => facing == Direction::Right,
            Layout::Fixed => false,
        };
        (frame, flip)
    }
}

/// A bank can have different amounts of transparent padding under each pose.
/// Shift only the follower's private copies, by whole rows. Use the lowest
/// original contact so even a tall crest or wing still fits in the cell.
fn plant_feet<'a>(
    frames: impl Iterator<Item = &'a SpriteFrame>,
    images: &mut Assets<Image>,
) -> Result<()> {
    const ROW: usize = 16 * 4;
    let mut contacts = Vec::with_capacity(8);
    let mut ground = 0;
    for frame in frames {
        let pixels = images
            .get(&frame.handle)
            .and_then(|image| image.data.as_deref())
            .context("missing walking pose")?;
        let bottom = pixels
            .as_chunks::<ROW>()
            .0
            .iter()
            .rposition(|row| row.as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0))
            .context("empty walking pose")?;
        ground = ground.max(bottom);
        contacts.push((frame.handle.id(), bottom));
    }
    for (id, bottom) in contacts {
        if bottom != ground {
            let pixels = images
                .get_mut(id)
                .and_then(|image| image.into_inner().data.as_mut())
                .context("missing walking pose")?;
            pixels.rotate_right((ground - bottom) * ROW);
        }
    }
    Ok(())
}

/// Older packs may only have full-size pictures. Keep their own colors and
/// silhouette, trim empty margins and lift by one native pixel on each step.
fn portrait(
    root: &AssetRoot,
    id: &str,
    side: PokemonSpriteSide,
    shiny: bool,
    images: &mut Assets<Image>,
) -> Result<[SpriteFrame; 2]> {
    let mut source = Assets::default();
    let frame = super::load_pokemon_frame(root, id, side, shiny, &mut source)?;
    let image = source
        .remove(frame.handle.id())
        .context("missing follower portrait")?;
    let (width, height) = (image.width(), image.height());
    let pixels = image.data.context("missing follower portrait pixels")?;
    let source = RgbaImage::from_raw(width, height, pixels).context("invalid follower portrait")?;
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (x, y, pixel) in source.enumerate_pixels() {
        if pixel[3] != 0 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    ensure!(right > left && bottom > top, "blank {id} {side:?} portrait");
    let (width, height) = (right - left, bottom - top);
    let body = imageops::crop_imm(&source, left, top, width, height);
    let span = width.max(height);
    let fit = |n: u32| ((14 * n + span / 2) / span).max(1);
    let body = imageops::resize(
        &*body,
        fit(width),
        fit(height),
        imageops::FilterType::Nearest,
    );
    let x = i64::from((16 - body.width()) / 2);
    let y = i64::from(15 - body.height());
    Ok([0, 1].map(|lift| {
        let mut cell = RgbaImage::new(16, 16);
        imageops::replace(&mut cell, &body, x, y - lift);
        let mut image = Image::from_dynamic(cell.into(), true, Default::default());
        image.sampler = ImageSampler::nearest();
        SpriteFrame {
            handle: images.add(image),
            size: Vec2::splat(super::TILE_SIZE * 2.),
        }
    }))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use image::Rgba;

    use super::*;
    use crate::core::models::{BaseStats, Dv, PokemonSpecies};

    fn check_roster(variable: &str, minnesota: bool) -> Result<()> {
        let pack = std::path::PathBuf::from(std::env::var(variable)?);
        let root = AssetRoot::new(pack.parent().context("pack folder")?);
        let runtime = crystal_runtime::CrystalRuntime::from_loaded_compiled_pack(
            &root,
            crystal_assets::read_loaded_verified_compiled_game_pack(pack)?,
        )?;
        let root = runtime.materialize_runtime_files()?;
        let data = runtime.data();
        let ids: Vec<_> = if minnesota {
            data.minnesota_dex_members().collect()
        } else {
            data.pokemon
                .iter()
                .filter_map(|(id, species)| {
                    (1..=251).contains(&species.int_id).then_some(id.as_str())
                })
                .collect()
        };
        assert_eq!(ids.len(), if minnesota { 225 } else { 251 });
        for id in ids {
            let mut normal = None;
            for attack in [9, 2] {
                let lead = data.create_pokemon(id, 25, Dv::from_non_hp(attack, 10, 10, 10))?;
                let mut images = Assets::default();
                let art = FollowerArt::load(&root, &lead, &mut images)
                    .with_context(|| format!("load {id} attack DV {attack}"))?;
                let mut ground = None;
                for facing in [
                    Direction::Down,
                    Direction::Left,
                    Direction::Up,
                    Direction::Right,
                ] {
                    let idle = raster(&images, &art, facing, 0);
                    let step = raster(&images, &art, facing, 1);
                    let opposite = raster(&images, &art, facing, 3);
                    assert_eq!(raster(&images, &art, facing, 2), idle);
                    for pose in [&idle, &step, &opposite] {
                        let span = if minnesota { 48 } else { 16 };
                        assert_eq!(pose.dimensions(), (span, span), "{id} {facing:?}");
                        assert!(pose.pixels().any(|p| p[3] != 0), "{id} {facing:?} is blank");
                        assert!(pose.pixels().any(|p| p[3] == 0), "{id} lost transparency");
                        if minnesota {
                            assert!(!art.frame(facing, 3).1, "keep {id} lighting fixed");
                            let y = pose
                                .enumerate_pixels()
                                .filter_map(|(_, y, pixel)| (pixel[3] != 0).then_some(y))
                                .max()
                                .expect("nonempty");
                            assert_eq!(*ground.get_or_insert(y), y, "{id} {facing:?} jumps");
                        }
                    }
                    assert_ne!(idle, step, "missing {id} step toward {facing:?}");
                    assert_ne!(idle, opposite, "missing {id} return step toward {facing:?}");
                    if facing == Direction::Down {
                        if let Some(first) = &normal {
                            assert_ne!(first, &idle, "shiny {id} matches normal art");
                        } else {
                            normal = Some(idle);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_BATTLES_PACK pointing to the Minnesota battles pack"]
    fn every_minnesota_follower_has_visible_steps_and_shiny_art() -> Result<()> {
        check_roster("CRYSTAL_BATTLES_PACK", true)
    }

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK pointing to a Johto and Kanto pack"]
    fn every_johto_and_kanto_follower_has_visible_steps_and_shiny_art() -> Result<()> {
        check_roster("CRYSTAL_RENDER_TEST_PACK", false)
    }

    fn lead(id: &str, dvs: Dv) -> Pokemon {
        let species = PokemonSpecies::new_for_tests(id, BaseStats::new(40, 40, 40, 40, 40, 40));
        Pokemon::new_for_tests(species, 5, dvs)
    }

    fn raster(
        images: &Assets<Image>,
        art: &FollowerArt,
        facing: Direction,
        phase: u8,
    ) -> RgbaImage {
        let (frame, _) = art.frame(facing, phase);
        assert_eq!(frame.size, Vec2::splat(super::super::TILE_SIZE * 2.));
        let image = images.get(&frame.handle).expect("selected pose");
        RgbaImage::from_raw(
            image.width(),
            image.height(),
            image.data.clone().expect("readable pose"),
        )
        .expect("RGBA")
    }

    #[test]
    fn custom_bank_keeps_its_art_and_mirrors_only_the_alternate_vertical_pose() -> Result<()> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let folder = root.runtime_assets().join("gfx/pokemon/pouchid");
        fs::create_dir_all(&folder)?;
        let mut bank = vec![0; 384];
        for frame in 0..6 {
            bank[frame * 64 + 8] = 0x80 >> frame;
        }
        fs::write(folder.join("overworld.2bpp"), bank)?;
        fs::write(
            folder.join("overworld-shiny.gbcpal"),
            [0, 0, 0, 124, 31, 0, 0, 0],
        )?;
        let mut images = Assets::default();
        let pokemon = lead("POUCHID", Dv::from_non_hp(10, 10, 10, 10));
        let art = FollowerArt::load(&root, &pokemon, &mut images)?;
        for (direction, column) in [
            (Direction::Down, 0),
            (Direction::Up, 1),
            (Direction::Left, 2),
            (Direction::Right, 2),
        ] {
            for phase in 0..4 {
                let x = column + 3 * u32::from(phase & 1);
                let x = if direction == Direction::Right {
                    15 - x
                } else {
                    x
                };
                let pixels = raster(&images, &art, direction, phase);
                assert_eq!(pixels[(x, 4)], Rgba([0, 0, 255, 255]));
                assert_eq!(art.frame(direction, phase).1, phase == 3 && column < 2);
            }
        }
        Ok(())
    }

    #[test]
    fn party_bank_preserves_both_poses_and_eggs_hide_the_species() -> Result<()> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let gfx = root.runtime_assets().join("gfx");
        let folder = gfx.join("pokemon/pouchid");
        fs::create_dir_all(&folder)?;
        let mut bank = [0; 128];
        bank[0] = 0x80;
        bank[64] = 0x40;
        fs::write(folder.join("party.2bpp"), bank)?;
        fs::write(folder.join("party.gbcpal"), [0, 0, 31, 0, 0, 0, 0, 0])?;
        let mut pokemon = lead("POUCHID", Dv::default());
        let mut images = Assets::default();
        let art = FollowerArt::load(&root, &pokemon, &mut images)?;
        for phase in 0..4 {
            let pixels = raster(&images, &art, Direction::Down, phase);
            assert_eq!(pixels[(u32::from(phase & 1), 0)], Rgba([255, 0, 0, 255]));
        }
        fs::write(folder.join("overworld.2bpp"), [0])?;
        assert!(FollowerArt::load(&root, &pokemon, &mut images).is_err());
        pokemon.is_egg = true;
        fs::create_dir_all(gfx.join("icons"))?;
        fs::create_dir_all(gfx.join("stats"))?;
        fs::write(gfx.join("icons/egg.2bpp"), bank)?;
        fs::write(
            gfx.join("stats/party_menu_ob.pal"),
            "RGB 31,31,31, 0,31,0, 31,0,0, 0,0,0",
        )?;
        let egg = FollowerArt::load(&root, &pokemon, &mut images)?;
        assert_eq!(
            raster(&images, &egg, Direction::Down, 0)[(0, 0)],
            Rgba([0, 255, 0, 255])
        );
        Ok(())
    }

    #[test]
    fn portrait_fallback_fits_the_selected_form_and_preserves_shiny_front_and_back() -> Result<()> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let folder = root.runtime_assets().join("gfx/pokemon");
        let form = folder.join("unown_i");
        fs::create_dir_all(&form)?;
        fs::create_dir_all(folder.join("unown"))?;
        fs::write(folder.join("unown/shiny.pal"), "RGB 0,0,31\nRGB 0,31,31")?;
        fs::write(form.join("normal.gbcpal"), [255, 127, 31, 0, 224, 3, 0, 0])?;
        for (name, color) in [("front", [255, 0, 0, 255]), ("back", [0, 255, 0, 255])] {
            let mut picture = RgbaImage::from_pixel(40, 40, Rgba([255; 4]));
            for y in 5..33 {
                for x in 5..19 {
                    picture.put_pixel(x, y, Rgba(color));
                }
            }
            picture.save(form.join(format!("{name}.png")))?;
        }
        let pokemon = lead("UNOWN", Dv::from_non_hp(10, 10, 10, 10));
        let mut images = Assets::default();
        let art = FollowerArt::load(&root, &pokemon, &mut images)?;
        let front = raster(&images, &art, Direction::Down, 0);
        let step = raster(&images, &art, Direction::Down, 1);
        assert!(
            !art.frame(Direction::Right, 1).1,
            "keep the letter readable"
        );
        assert_eq!(front[(4, 14)], Rgba([0, 0, 255, 255]));
        assert_eq!(front[(3, 14)][3], 0);
        assert_eq!(step[(4, 14)][3], 0);
        assert_eq!(step[(4, 13)], front[(4, 14)]);
        assert_eq!(
            raster(&images, &art, Direction::Up, 0)[(4, 14)],
            Rgba([0, 255, 255, 255])
        );
        assert_eq!(images.len(), 4, "only miniatures reach the scene");
        Ok(())
    }
}
