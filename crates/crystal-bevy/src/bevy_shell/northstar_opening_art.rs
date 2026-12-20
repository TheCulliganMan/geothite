//! A staged reveal and native pixel animation of Northstar's installed artwork.
use anyhow::Result;
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Image, Vec2};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_assets::AssetRoot;

use super::northstar_opening::Opening;
use super::northstar_title_scene::Scene;
use super::northstar_volume::View;
use super::{RenderedTilesetArt, SpriteFrame};

const WIDTH: u32 = 160;
const HEIGHT: u32 = 144;

pub(super) struct Art {
    scene: Scene,
    surface: Option<SpriteFrame>,
    previous_frame: Option<u32>,
    menu: Option<Menu>,
}

/// The menu owns the lettering and cursor. Only the scene underneath ticks.
struct Menu {
    overlay: Vec<u8>,
    frame: u32,
}

impl Art {
    pub(super) fn get<'a>(
        art: &'a mut RenderedTilesetArt,
        root: &AssetRoot,
    ) -> Result<&'a mut Self> {
        match &mut art.northstar_opening_art {
            Some(loaded) => Ok(loaded),
            slot @ None => {
                // The illuminated title is composed into the same 160×144 LCD
                // in both clients, independently of the overworld renderer.
                Ok(slot.insert(Self::load(root, View::Modeled)?))
            }
        }
    }

    pub(super) fn load(root: &AssetRoot, view: View) -> Result<Self> {
        let title =
            crate::open_runtime_image(root.runtime_assets().join("gfx/title/northstar.png"))?
                .to_rgba8();
        Ok(Self {
            scene: Scene::new(title, view)?,
            surface: None,
            previous_frame: None,
            menu: None,
        })
    }

    pub(super) fn render(&mut self, opening: &Opening, images: &mut Assets<Image>) -> SpriteFrame {
        self.menu = None;
        let frame = self.frame(opening);
        if self.previous_frame == Some(frame)
            && let Some(surface) = &self.surface
        {
            return surface.clone();
        }
        let pixels = self.scene.compose(frame).into_raw();
        if let Some(surface) = &self.surface {
            images
                .get_mut(&surface.handle)
                .expect("owned Northstar LCD")
                .data = Some(pixels);
        } else {
            let mut image = Image::new(
                Extent3d {
                    width: WIDTH,
                    height: HEIGHT,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8UnormSrgb,
                // Only the retained presenter draws this scene. The animated
                // staging surface supplies CPU pixels for each LCD commit.
                super::composition_source_usage(),
            );
            image.sampler = ImageSampler::nearest();
            self.surface = Some(SpriteFrame {
                handle: images.add(image),
                size: Vec2::new(WIDTH as f32, HEIGHT as f32),
            });
        }
        self.previous_frame = Some(frame);
        self.surface
            .as_ref()
            .expect("composed Northstar LCD")
            .clone()
    }

    /// The moving camera and material highlights sample every presentation
    /// tick. Classic cels remain at 15 Hz and a still title never advances.
    fn frame(&self, opening: &Opening) -> u32 {
        if self.scene.view == View::Modeled && !opening.reduced_motion {
            opening.frame
        } else {
            opening.image_frame()
        }
    }

    pub(super) fn needs_frame(&self, opening: &Opening) -> bool {
        self.previous_frame != Some(self.frame(opening))
    }

    pub(super) fn menu_pixels(&mut self, opening: &Opening, overlay: Vec<u8>) -> Vec<u8> {
        let frame = self.frame(opening);
        let menu = self.menu.insert(Menu { overlay, frame });
        menu.compose(&self.scene)
    }

    /// Reuse the presented LCD and the previous menu ink. A cosmetic tick
    /// must not load the save, decode fonts or rerun the menu interpreter.
    pub(super) fn refresh_menu(
        &mut self,
        opening: &Opening,
        lcd: &SpriteFrame,
        images: &mut Assets<Image>,
    ) {
        let frame = self.frame(opening);
        if let Some(menu) = &mut self.menu
            && menu.frame != frame
            && let Some(mut image) = images.get_mut(&lcd.handle)
        {
            menu.frame = frame;
            image.data = Some(menu.compose(&self.scene));
        }
    }
}

impl Menu {
    fn compose(&self, scene: &Scene) -> Vec<u8> {
        let mut pixels = scene.compose(self.frame).into_raw();
        for (dst, src) in pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(self.overlay.as_chunks::<4>().0)
        {
            if src[3] != 0 {
                *dst = *src;
            }
        }
        pixels
    }
}
