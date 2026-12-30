//! Full-color field poses for the Minnesota story encounters.

use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::map::ObjectEvent;
use image::imageops;
use sha2::{Digest, Sha256};

use super::super::{SOURCE_TILE_SIZE, SpriteArt, TILE_SIZE, moving_sprite_art, northstar_cast};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(in crate::bevy_shell) enum Sheet {
    Babehemoth,
    Bunjant,
    Kettlurk,
    KettlurkIntake,
    Vergloom,
    Verdigrim,
}

impl Sheet {
    pub(super) fn for_actor(map: &str, object: &ObjectEvent) -> Option<Self> {
        let id = object.object_identifier.as_deref()?;
        match (map, id, object.sprite.as_str()) {
            ("MnBlueClayHollow" | "MnTallTaleTrail", "MN_TALE_BABEHEMOTH", "SPRITE_BABEHEMOTH") => Some(Self::Babehemoth),
            ("MnCedarHollow" | "MnTallTaleTrail", "MN_TALE_BUNJANT", "SPRITE_BUNJANT") => Some(Self::Bunjant),
            ("MnDevilsKettle", "MN_DEVILS_KETTLURK", "SPRITE_KETTLURK") => Some(Self::Kettlurk),
            ("MnBoundaryIntake", "MN_ARC_KETTLURK", "SPRITE_KETTLURK") => {
                Some(Self::KettlurkIntake)
            }
            ("MnStillrootGrove", "MN_ANCIENT_MIRE_VERGLOOM", "SPRITE_VERGLOOM") => {
                Some(Self::Vergloom)
            }
            ("MnBoundaryIntake", "MN_VERDIGRIM_INTAKE", "SPRITE_VERDIGRIM") => Some(Self::Verdigrim),
            _ => None,
        }
    }

    // One native bank, two field designs. The injured fin stays folded for
    // the entire escape, including the steps after the intake gate opens.
    fn bank(self) -> (&'static str, u64) {
        match self {
            Self::Babehemoth => ("babehemoth", 0x24363a38e7ba9a1b),
            Self::Bunjant => ("bunjant", 0xf26ab1c79b97d3ed),
            Self::Kettlurk | Self::KettlurkIntake => ("kettlurk", 0xb45bfba2c9630a70),
            Self::Vergloom => ("vergloom", 0x0f4f3630d797c362),
            Self::Verdigrim => ("verdigrim", 0x138f60de42755cec),
        }
    }

    fn png(self) -> &'static [u8] {
        match self {
            Self::Babehemoth => include_bytes!("legends/babehemoth.png"),
            Self::Bunjant => include_bytes!("legends/bunjant.png"),
            Self::Kettlurk => include_bytes!("legends/kettlurk.png"),
            Self::KettlurkIntake => include_bytes!("legends/kettlurk-intake.png"),
            Self::Vergloom => include_bytes!("legends/vergloom.png"),
            Self::Verdigrim => include_bytes!("legends/verdigrim.png"),
        }
    }

    pub(super) fn matches(self, bitmap: &str) -> bool {
        bitmap
            .strip_prefix("pokemon_overworld:")
            .and_then(|key| key.strip_suffix(":normal"))
            == Some(self.bank().0)
    }

    // Match all six native poses. Regional editions can use different
    // palettes for the same bank, and replacement drawings keep their art.
    pub(super) fn original(self, root: &AssetRoot) -> bool {
        let (species, fingerprint) = self.bank();
        let dir = root.runtime_assets().join("gfx/pokemon").join(species);
        let Ok(pixels) = crate::read_runtime_asset(dir.join("overworld.2bpp")) else {
            return false;
        };
        Sha256::digest(pixels)[..8] == fingerprint.to_be_bytes()
    }

    pub(super) fn upload(self, images: &mut Assets<Image>) -> SpriteArt {
        let strip = image::load_from_memory(self.png())
            .expect("embedded Minnesota encounter strip must be a PNG")
            .into_rgba8();
        moving_sprite_art(|frame, mirror| {
            let mut pixels = imageops::crop_imm(&strip, 0, frame as u32 * 32, 32, 32).to_image();
            if mirror {
                imageops::flip_horizontal_in_place(&mut pixels);
            }
            northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images)
        })
    }
}
