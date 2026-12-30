//! The four unlit fire rings in the Boundary Waters Preserve.
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::map::ObjectEvent;
use image::{Rgba, RgbaImage, imageops};

use super::super::{
    OverworldDirectionArt, SOURCE_TILE_SIZE, SpriteArt, TILE_SIZE, copy_source_sprite_rgba,
    northstar_cast, place_pixels, sprite_asset_path,
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell) enum Stone {
    Silver,
    Rose,
    Slate,
    Ash,
}

impl Stone {
    pub(super) fn for_actor(map: &str, object: &ObjectEvent) -> Option<Self> {
        if object.sprite != "SPRITE_ROCK"
            || object.spritemovedata != "SPRITEMOVEDATA_STANDING_DOWN"
            || object.object_type != "OBJECTTYPE_SCRIPT"
            || object.pal != 0
            || object.object_identifier.as_deref() != Some(object.script.as_str())
        {
            return None;
        }
        let (camp, corner) = object.script.split_once("_CAMP_STONE_")?;
        match (map, camp) {
            ("MnBoundarySafariC00R00", "BWS_PINE")
            | ("MnBoundarySafariC01R00", "BWS_GRANITE")
            | ("MnBoundarySafariC00R02", "BWS_REED")
            | ("MnBoundarySafariC01R01" | "MnBoundarySafariC01R02", "BWS_QUIET") => {}
            _ => return None,
        }
        match corner {
            "1" => Some(Self::Silver),
            "2" => Some(Self::Rose),
            "3" => Some(Self::Slate),
            "4" => Some(Self::Ash),
            _ => None,
        }
    }

    pub(super) fn art(
        self,
        root: &AssetRoot,
        time: &str,
        images: &mut Assets<Image>,
    ) -> Option<SpriteArt> {
        let source = crate::open_runtime_image(sprite_asset_path(root, "rock")).ok()?.into_rgba8();
        let (lit, shade, [cx, cy]) = match self {
            Self::Silver => ([186, 187, 183], [114, 123, 135], [5, 5]),
            Self::Rose => ([191, 171, 160], [128, 112, 119], [10, 8]),
            Self::Slate => ([151, 165, 179], [87, 103, 121], [7, 3]),
            Self::Ash => ([181, 181, 166], [105, 116, 114], [4, 9]),
        };
        let outline = [49, 57, 72];
        let palette = [[227, 224, 211], lit, shade, outline];
        let mut pixels = RgbaImage::new(16, 16);
        copy_source_sprite_rgba(&source, 16, 0, &palette, false, pixels.as_mut());
        for (x, y, pixel) in pixels.enumerate_pixels_mut() {
            let [r, g, b, alpha] = pixel.0;
            if alpha == 0 {
                continue;
            }
            // A broken rosette on one face. Keep every dark fracture and
            // every pixel of the original silhouette and contact shadow.
            let mut ink = [r, g, b];
            if ink != outline {
                ink = match (x as i32 - cx, y as i32 - cy) {
                    (-1..=1, 0) | (1..=2, -1) | (-2, 1) => [154, 170, 101],
                    (-1, -1) | (0, 1) => [201, 205, 138],
                    _ => ink,
                };
            }
            let [r, g, b] = place_pixels::pigment(ink, time);
            *pixel = Rgba([r, g, b, alpha]);
        }
        let mut pose = |image| OverworldDirectionArt {
            standing: northstar_cast::upload(image, TILE_SIZE / SOURCE_TILE_SIZE as f32, images),
            walking: None,
            alternate_walking: None,
        };
        let right = pose(imageops::flip_horizontal(&pixels));
        let down = pose(pixels);
        Some(SpriteArt { up: down.clone(), left: down.clone(), down, right })
    }
}
