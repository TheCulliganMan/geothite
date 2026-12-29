//! Northstar's party, storage, Pokédex, selection and ceremony portraits.
//! Keep the original image intact for battle animation and classic mode.
//! Panels share an image for each source frame, including shiny variants.
//! Only the portrait currently on display needs a live model.

use std::collections::HashMap;

use anyhow::{Context, Result};
use bevy::asset::{AssetId, Assets};
use bevy::prelude::{
    Commands, Component, Handle, Image, Local, Query, Res, ResMut, Sprite, Time, Transform, With,
};
use crystal_assets::AssetRoot;
use crystal_core::models::Pokemon;
use image::RgbaImage;

use super::northstar_volume::Model;
#[cfg(feature = "voxel-view")]
mod model;
#[cfg(feature = "voxel-view")]
pub(super) use model::show_model;
use super::{
    BevyRuntimeShell, FieldCommandMarker, PLAYFIELD_LEFT, PLAYFIELD_TOP, PokemonSpriteSide,
    RenderedTilesetArt, SOURCE_TILE_SIZE, SpriteFrame, TILE_SIZE, VisiblePcPokemonInfo,
    northstar_opening, stats_mon_uses_menu_animation,
};

/// LCD frame duration and selected-row lift for a party member.
pub(super) fn cadence(mon: &Pokemon) -> (u64, f32) {
    let max_hp = u32::from(mon.max_hp.max(1));
    let hp = u32::from(mon.hp);
    if hp * 2 >= max_hp {
        (8, 2.)
    } else if hp * 100 >= max_hp * 21 {
        (72, 1.)
    } else {
        (136, 0.)
    }
}

/// A small, independently animated sprite over a retained menu page.
#[derive(Component)]
pub(super) struct Walker {
    poses: [Handle<Image>; 2],
    duration: u64,
}

impl Walker {
    pub(super) fn new(mon: &Pokemon, frames: &[SpriteFrame; 2]) -> Option<Self> {
        if !stats_mon_uses_menu_animation(mon) {
            return None;
        }
        let hp = u32::from(mon.hp);
        let max = u32::from(mon.max_hp.max(1));
        // Slow tired partners down without making the list look frozen.
        let duration = if hp * 2 >= max {
            8
        } else if hp * 100 >= max * 21 {
            12
        } else {
            16
        };
        Some(Self {
            poses: frames.each_ref().map(|frame| frame.handle.clone()),
            duration,
        })
    }

    pub(super) fn phase(&self, tick: u64) -> usize {
        ((tick / self.duration) & 1) as usize
    }
}

pub(super) fn spawn_walker(
    commands: &mut Commands,
    mon: &Pokemon,
    frames: &[SpriteFrame; 2],
    [left, top]: [usize; 2],
    z: f32,
) {
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let mut entity = commands.spawn((
        Sprite {
            image: frames[0].handle.clone(),
            custom_size: Some(frames[0].size),
            ..Default::default()
        },
        Transform::from_xyz(
            PLAYFIELD_LEFT + (left + 8) as f32 * scale,
            PLAYFIELD_TOP - (top + 8) as f32 * scale,
            z,
        ),
        FieldCommandMarker,
    ));
    if let Some(walker) = Walker::new(mon, frames) {
        entity.insert(walker);
    }
}

pub(super) fn walk(shell: Res<BevyRuntimeShell>, mut walkers: Query<(&Walker, &mut Sprite)>) {
    if walkers.is_empty() {
        return;
    }
    let tick = if northstar_opening::prefers_reduced_motion() {
        0
    } else {
        shell.lcd_animation_frame
    };
    for (walker, mut sprite) in &mut walkers {
        let pose = &walker.poses[walker.phase(tick)];
        if sprite.image != *pose {
            sprite.image.clone_from(pose);
        }
    }
}

/// A full-size portrait that is independent of a scripted animation.
#[derive(Component)]
pub(super) struct Portrait;

pub(super) struct Pose {
    id: AssetId<Image>,
    model: Model,
    elapsed: f32,
    tick: u32,
}

impl Pose {
    fn advance(&mut self, dt: f32, images: &mut Assets<Image>) {
        self.elapsed = (self.elapsed + dt.min(0.1)) % 6.;
        let tick = (self.elapsed * 30.) as u32;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        let Some(mut image) = images.get_mut(self.id) else {
            return;
        };
        let width = image.width() as usize;
        let Some(pixels) = &mut image.data else {
            return;
        };
        let phase = self.elapsed * std::f32::consts::TAU / 6.;
        let yaw = -0.26 + 0.13 * phase.sin();
        let twist = 0.17 * (phase * 2.).sin().powi(3);
        pixels.fill(0);
        self.model.draw_pose(pixels, width, [0, 0], yaw, twist);
    }
}

pub(super) fn animate(
    art: Res<RenderedTilesetArt>,
    visible: Query<&Sprite, With<Portrait>>,
    time: Res<Time>,
    mut pose: Local<Option<Pose>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(sprite) = visible.iter().next().filter(|_| art.portraits.enabled) else {
        *pose = None;
        return;
    };
    let id = sprite.image.id();
    if pose.as_ref().is_none_or(|p| p.id != id) {
        let Some(source) = art
            .portraits
            .sources
            .get(&id)
            .and_then(|id| images.get(*id))
        else {
            *pose = None;
            return;
        };
        let Some(pixels) = &source.data else { return };
        *pose = Some(Pose {
            id,
            model: Model::new(source.width() as usize, pixels),
            elapsed: 0.,
            tick: u32::MAX,
        });
    }
    if let Some(pose) = pose.as_mut() {
        pose.advance(time.delta_secs(), &mut images);
    }
}

#[derive(Default)]
pub(super) struct Portraits {
    pub(super) enabled: bool,
    #[cfg(feature = "voxel-view")]
    models: HashMap<AssetId<Image>, model::Identity>,
    #[cfg(feature = "voxel-view")]
    pub(super) dock: Option<Handle<Image>>,
    frames: HashMap<AssetId<Image>, SpriteFrame>,
    sources: HashMap<AssetId<Image>, AssetId<Image>>,
}

impl Portraits {
    /// Keep the eight-bit entrance scroll, including the wrap from the left.
    /// Crop to the original LCD so a wide desktop never exposes the rest of
    /// a sliding model. The studio maps this crop to its render texture.
    pub(super) fn ceremony(
        &self,
        commands: Option<&mut Commands>,
        picture: &SpriteFrame,
        position: [u8; 2],
        scroll: (u8, u8),
    ) -> bool {
        use bevy::prelude::{Rect, Vec2};
        use super::{PRESENTED_FULLSCREEN_BASE_Z, TitleScreenMarker};

        let Some(commands) = commands.filter(|_| self.enabled) else { return false };
        #[cfg(feature = "voxel-view")]
        if !self.models.contains_key(&picture.handle.id()) {
            return false;
        }
        let coordinate = |p: u8, s: u8, limit: u8| {
            let n = p.wrapping_sub(s);
            f32::from(n) - if n >= limit { 256. } else { 0. }
        };
        let start = Vec2::new(
            coordinate(position[0], scroll.0, 160),
            coordinate(position[1], scroll.1, 144),
        );
        let end = (start + picture.size).min(Vec2::new(160., 144.));
        let visible = start.max(Vec2::ZERO);
        if end.x > visible.x && end.y > visible.y {
            let center = (visible + end) * 0.5;
            let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
            commands.spawn((
                Sprite {
                    image: picture.handle.clone(),
                    rect: Some(Rect::from_corners(visible - start, end - start)),
                    custom_size: Some((end - visible) * scale),
                    ..Default::default()
                },
                Transform::from_xyz(
                    PLAYFIELD_LEFT + center.x * scale,
                    PLAYFIELD_TOP - center.y * scale,
                    PRESENTED_FULLSCREEN_BASE_Z + 0.01,
                ),
                Portrait,
                TitleScreenMarker,
            ));
        }
        true
    }

    pub(super) fn present(
        &mut self,
        frame: SpriteFrame,
        images: &mut Assets<Image>,
    ) -> SpriteFrame {
        if !self.enabled {
            return frame;
        }
        let id = frame.handle.id();
        #[cfg(feature = "voxel-view")]
        if self.models.contains_key(&id) {
            // Keep the actual picture until the studio can draw the rig.
            return frame;
        }
        if let Some(portrait) = self.frames.get(&id) {
            return portrait.clone();
        }
        let Some(source) = images.get(id) else {
            return frame;
        };
        let Some(pixels) = &source.data else {
            return frame;
        };
        let (width, height) = (source.width(), source.height());
        if width == 0 || height == 0 || pixels.len() != (width * height * 4) as usize {
            return frame;
        }
        let model = Model::new(width as usize, pixels);
        let mut target = RgbaImage::new(width, height);
        model.draw(&mut target, 0, 0, -0.26);
        let mut image = source.clone();
        image.data = Some(target.into_raw());
        let portrait = SpriteFrame {
            handle: images.add(image),
            size: frame.size,
        };
        self.sources.insert(portrait.handle.id(), id);
        self.frames.insert(id, portrait.clone());
        portrait
    }
}

pub(super) fn storage_picture(
    art: &mut RenderedTilesetArt,
    root: &AssetRoot,
    info: Option<&VisiblePcPokemonInfo>,
    use_species_palette: bool,
    images: &mut Assets<Image>,
) -> Result<SpriteFrame> {
    if art.portraits.enabled
        && let Some(info) = info
    {
        let frame = super::pokemon_frame_for_art(
            art,
            root,
            &info.frontpic_asset_id,
            PokemonSpriteSide::Front,
            info.is_shiny,
            images,
        )
        .with_context(|| format!("missing party portrait for {}", info.species_id))?;
        let padded = super::battle_padded_frontpic(art, images, &frame)?;
        return Ok(art.portraits.present(padded, images));
    }
    super::load_pc_pokemon_picture(root, info, use_species_palette, images)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Vec2;

    #[test]
    fn modeled_portraits_preserve_the_original_and_reuse_the_render() {
        let mut images = Assets::default();
        let mut input = RgbaImage::new(40, 40);
        for y in 7..32 {
            for x in 4..29 {
                input.put_pixel(x, y, image::Rgba([80, 192, 90, 255]));
            }
        }
        let source = Image::from_dynamic(input.clone().into(), true, Default::default());
        let frame = SpriteFrame {
            handle: images.add(source),
            size: Vec2::splat(40.),
        };
        let mut portraits = Portraits::default();
        assert_eq!(
            portraits.present(frame.clone(), &mut images).handle,
            frame.handle
        );
        portraits.enabled = true;
        let first = portraits.present(frame.clone(), &mut images);
        assert_eq!(first.size, frame.size);
        assert_ne!(first.handle, frame.handle);
        assert_eq!(
            portraits.present(frame.clone(), &mut images).handle,
            first.handle
        );
        assert_eq!(images.len(), 2);
        assert_eq!(
            images.get(&frame.handle).expect("original").data.as_ref(),
            Some(input.as_raw())
        );
        let output = images
            .get(&first.handle)
            .expect("modeled portrait")
            .data
            .as_ref()
            .expect("pixels");
        assert_ne!(output, input.as_raw());
        assert!(
            output
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] == 255)
                .count()
                > 500
        );
        let before = output.clone();
        let mut pose = Pose {
            id: first.handle.id(),
            model: Model::new(40, input.as_raw()),
            elapsed: 0.,
            tick: 0,
        };
        for _ in 0..45 {
            pose.advance(1. / 60., &mut images);
        }
        let after = images.get(&first.handle).expect("animated portrait");
        assert_ne!(after.data.as_ref(), Some(&before));
        assert_eq!(images.len(), 2);
        assert_eq!(
            images.get(&frame.handle).expect("original").data.as_ref(),
            Some(input.as_raw())
        );
    }
}
