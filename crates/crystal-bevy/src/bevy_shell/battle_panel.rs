//! Nearest-sampled pixel panels shared by the Minnesota battle views.
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{Assets, Handle, Image, Sprite, Transform, Vec2, default};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::northstar_journal::glyph;
use super::{PLAYFIELD_LEFT, PLAYFIELD_TOP, SOURCE_TILE_SIZE, TILE_SIZE};

pub(super) type Ink = [u8; 3];
pub(super) const NIGHT: Ink = [18, 30, 54];
pub(super) const LAKE: Ink = [34, 65, 88];
pub(super) const PAPER: Ink = [255, 247, 222];
pub(super) const GOLD: Ink = [255, 201, 91];
pub(super) const MINT: Ink = [112, 235, 195];
pub(super) const CORAL: Ink = [255, 129, 111];

/// Panel images are replaced in place on cursor, text and HP updates.
#[derive(Default)]
pub(super) struct BattlePanels {
    pub(super) canvas: Option<Handle<Image>>,
    pub(super) sides: [Option<Handle<Image>>; 2],
    pub(super) command: Option<Handle<Image>>,
    pub(super) party: Option<Handle<Image>>,
    pub(super) pack: Option<Handle<Image>>,
    pub(super) restore: Option<Handle<Image>>,
    pub(super) level_up: Option<Handle<Image>>,
    pub(super) move_learning: Option<Handle<Image>>,
    pub(super) pc: Option<Handle<Image>>,
    pub(super) pc_prompt: Option<Handle<Image>>,
    pub(super) shop: Option<Handle<Image>>,
    #[cfg(feature = "voxel-view")]
    pub(super) wide_sides: [Option<Handle<Image>>; 2],
    #[cfg(feature = "voxel-view")]
    pub(super) wide_command: Option<Handle<Image>>,
}

pub(super) struct Panel {
    pub(super) width: usize,
    pub(super) pixels: Vec<u8>,
}

impl Panel {
    pub(super) fn battlefield(mut pixels: Vec<u8>) -> Self {
        // Keep the bottom six rows opaque even before the first command appears.
        pixels.resize(160 * 144 * 4, 0);
        let mut panel = Self { width: 160, pixels };
        panel.rect(0, 96, 160, 48, NIGHT);
        panel
    }

    pub(super) fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            pixels: vec![0; width * height * 4],
        }
    }

    pub(super) fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, ink: Ink) {
        debug_assert!(x + w <= self.width && (y + h) * self.width * 4 <= self.pixels.len());
        for row in y..y + h {
            let start = (row * self.width + x) * 4;
            for pixel in self.pixels[start..start + w * 4].as_chunks_mut::<4>().0 {
                pixel.copy_from_slice(&[ink[0], ink[1], ink[2], 255]);
            }
        }
    }

    pub(super) fn label(&mut self, x: usize, y: usize, text: &str, color: Ink) {
        for (i, c) in text.chars().enumerate() {
            let left = x + i * 6;
            if left + 5 > self.width {
                break;
            }
            let bitmap = match c {
                '%' => [17, 25, 2, 4, 8, 19, 17],
                'é' | 'É' => [2, 4, 31, 16, 30, 16, 31],
                '♂' => [7, 3, 5, 28, 20, 20, 28],
                '♀' => [14, 17, 17, 14, 4, 14, 4],
                '×' => [0, 17, 10, 4, 10, 17, 0],
                '¥' => [17, 17, 10, 31, 4, 31, 4],
                '…' => [0, 0, 0, 0, 0, 0, 21],
                '(' => [2, 4, 8, 8, 8, 4, 2],
                ')' => [8, 4, 2, 2, 2, 4, 8],
                '&' => [12, 18, 20, 8, 21, 18, 13],
                '→' => [0, 4, 2, 31, 2, 4, 0],
                '’' => glyph(b'\''),
                c if c.is_ascii() => glyph(c as u8),
                _ => glyph(b'?'),
            };
            for (row, bits) in bitmap.into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        self.rect(left + col, y + row, 1, 1, color);
                    }
                }
            }
        }
    }

    /// A second strike thickens verticals. Reserve a seventh pixel per letter
    /// so adjacent strokes never merge at the smallest integer display scale.
    pub(super) fn title(&mut self, x: usize, y: usize, text: &str, color: Ink) {
        for (i, c) in text.chars().enumerate() {
            let mut buffer = [0; 4];
            let letter = c.encode_utf8(&mut buffer);
            self.label(x + i * 7, y, letter, color);
            self.label(x + i * 7 + 1, y, letter, color);
        }
    }

    pub(super) fn texture(
        self,
        images: &mut Assets<Image>,
        slot: &mut Option<Handle<Image>>,
    ) -> Handle<Image> {
        let size = Extent3d {
            width: self.width as u32,
            height: (self.pixels.len() / self.width / 4) as u32,
            depth_or_array_layers: 1,
        };
        if let Some(handle) = slot.as_ref()
            && let Some(old) = images.get(handle)
            && old.texture_descriptor.size == size
            && old.data.as_ref() == Some(&self.pixels)
        {
            return handle.clone();
        }
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            self.pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        if let Some(handle) = slot.as_ref()
            && let Some(mut old) = images.get_mut(handle)
        {
            *old = image;
            return handle.clone();
        }
        let handle = images.add(image);
        *slot = Some(handle.clone());
        handle
    }

    pub(super) fn sprite(
        self,
        images: &mut Assets<Image>,
        slot: &mut Option<Handle<Image>>,
        x: f32,
        y: f32,
        z: f32,
    ) -> (Sprite, Transform) {
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let size = Vec2::new(
            self.width as f32,
            (self.pixels.len() / self.width / 4) as f32,
        ) * scale;
        let image = self.texture(images, slot);
        (
            Sprite {
                image,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(
                PLAYFIELD_LEFT + x * scale + size.x * 0.5,
                PLAYFIELD_TOP - y * scale - size.y * 0.5,
                z,
            ),
        )
    }
}
