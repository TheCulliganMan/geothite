//! Keep player-specific images separate from the pack art used by other actors.

use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::map::Direction;
use crystal_render_api::{
    PlayerBag, PlayerBottoms, PlayerBuild, PlayerEmblem, PlayerExpression, PlayerEyes,
    PlayerGlasses, PlayerHair, PlayerHeadwear, PlayerJacket, PlayerMarks, PlayerStyle,
};
use image::RgbaImage;

use super::{
    OverworldDirectionArt, RenderedTilesetArt, SOURCE_TILE_SIZE, SpriteArt, TILE_SIZE,
    northstar_cast,
};

pub(super) fn style(design: PlayerAppearance) -> PlayerStyle {
    PlayerStyle {
        skin: design.swatch(0),
        hair: design.swatch(2),
        coat: design.swatch(4),
        trim: design.swatch(5),
        haircut: match design.hair_style {
            1 => PlayerHair::Curls,
            2 => PlayerHair::Bob,
            3 => PlayerHair::Crop,
            4 => PlayerHair::Ponytail,
            5 => PlayerHair::Braids,
            _ => PlayerHair::Sweep,
        },
        headwear: match design.headwear {
            1 => PlayerHeadwear::Cap,
            2 => PlayerHeadwear::Beanie,
            3 => PlayerHeadwear::Band,
            _ => PlayerHeadwear::None,
        },
        eyes: match design.eyes {
            1 => PlayerEyes::Soft,
            2 => PlayerEyes::Bold,
            3 => PlayerEyes::Wink,
            4 => PlayerEyes::Happy,
            _ => PlayerEyes::Open,
        },
        iris: design.swatch(7),
        marks: match design.marks {
            1 => PlayerMarks::Specks,
            2 => PlayerMarks::Blush,
            3 => PlayerMarks::Stripe,
            4 => PlayerMarks::Star,
            _ => PlayerMarks::None,
        },
        glasses: match design.glasses {
            1 => PlayerGlasses::Round,
            2 => PlayerGlasses::Square,
            3 => PlayerGlasses::Shades,
            4 => PlayerGlasses::Visor,
            _ => PlayerGlasses::None,
        },
        expression: match design.expression {
            1 => PlayerExpression::Grin,
            2 => PlayerExpression::Calm,
            3 => PlayerExpression::Focus,
            4 => PlayerExpression::Wow,
            _ => PlayerExpression::Smile,
        },
        build: match design.build {
            1 => PlayerBuild::Slim,
            2 => PlayerBuild::Broad,
            _ => PlayerBuild::Medium,
        },
        jacket: match design.jacket {
            1 => PlayerJacket::Hoodie,
            2 => PlayerJacket::Vest,
            3 => PlayerJacket::Fleece,
            4 => PlayerJacket::Cape,
            5 => PlayerJacket::Shell,
            _ => PlayerJacket::Parka,
        },
        bottoms: match design.bottoms {
            1 => PlayerBottoms::Shorts,
            2 => PlayerBottoms::Skirt,
            3 => PlayerBottoms::Cargo,
            _ => PlayerBottoms::Pants,
        },
        pants: design.swatch(14),
        boots: design.swatch(15),
        bag: match design.bag {
            1 => PlayerBag::Sling,
            2 => PlayerBag::Pouch,
            3 => PlayerBag::None,
            _ => PlayerBag::Pack,
        },
        emblem: match design.emblem {
            1 => PlayerEmblem::Heart,
            2 => PlayerEmblem::Pine,
            3 => PlayerEmblem::Moon,
            4 => PlayerEmblem::Bolt,
            5 => PlayerEmblem::None,
            _ => PlayerEmblem::Star,
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pose {
    Walking,
    Cycling,
    Paddling,
}

impl Pose {
    fn for_sprite(id: &str) -> Option<Self> {
        // The visible shore pose can differ from the logical traversal mode.
        match id {
            "chris" | "kris" => Some(Self::Walking),
            "chris_bike" | "kris_bike" => Some(Self::Cycling),
            "mn_canoe_chris" | "mn_canoe_kris" => Some(Self::Paddling),
            _ => None,
        }
    }
}

pub(super) struct Cache {
    design: PlayerAppearance,
    pose: Pose,
    art: SpriteArt,
}

impl SpriteArt {
    pub(super) fn direction(&self, direction: Direction) -> &OverworldDirectionArt {
        match direction {
            Direction::Down => &self.down,
            Direction::Left => &self.left,
            Direction::Up => &self.up,
            Direction::Right => &self.right,
        }
    }

    #[cfg(feature = "voxel-view")]
    pub(super) fn player_directions(
        &self,
    ) -> Vec<(bevy::prelude::Handle<Image>, bevy::prelude::Handle<Image>)> {
        [&self.down, &self.left, &self.up, &self.right]
            .map(|view| (view.standing.handle.clone(), view.frame(true).handle))
            .into()
    }
}

fn build(design: PlayerAppearance, pose: Pose, images: &mut Assets<Image>) -> SpriteArt {
    let mut frame = |direction, walking| {
        let rgba = match pose {
            Pose::Walking => design.sprite(direction, walking),
            Pose::Cycling => design.bike_sprite(direction, walking),
            Pose::Paddling => design.canoe_sprite(direction, walking),
        };
        let pixels = RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16×16 player pose");
        northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images)
    };
    let mut facing = |direction| OverworldDirectionArt {
        standing: frame(direction, false),
        walking: Some(frame(direction, true)),
    };
    SpriteArt {
        down: facing(Direction::Down),
        up: facing(Direction::Up),
        left: facing(Direction::Left),
        right: facing(Direction::Right),
    }
}

pub(super) fn art<'a>(
    tileset: &'a mut RenderedTilesetArt,
    root: &AssetRoot,
    sprite_id: &str,
    palette: u8,
    time: &str,
    design: Option<PlayerAppearance>,
    images: &mut Assets<Image>,
) -> Option<&'a SpriteArt> {
    let Some((design, pose)) = design.zip(Pose::for_sprite(sprite_id)) else {
        return super::cached_sprite_art(tileset, root, sprite_id, palette, time, images);
    };
    let cache = &mut tileset.player_art;
    if cache
        .as_ref()
        .is_some_and(|c| c.design != design || c.pose != pose)
    {
        *cache = None;
    }
    let cached = cache.get_or_insert_with(|| Cache {
        design,
        pose,
        art: build(design, pose, images),
    });
    Some(&cached.art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_design_publishes_every_choice_to_the_3d_renderer() {
        for (row, options) in PlayerAppearance::CHOICES.iter().enumerate() {
            let mut design = PlayerAppearance::default();
            let mut styles = Vec::new();
            for option in *options {
                let next = style(design);
                assert!(
                    !styles.contains(&next),
                    "unmapped player option {row} {option}"
                );
                styles.push(next);
                design.cycle(row, 1);
            }
        }
    }

    #[test]
    fn player_design_uses_all_facings_and_preserves_shared_sprite_art() {
        let mut images = Assets::default();
        let mut tileset = RenderedTilesetArt::default();
        let root = AssetRoot::new(".");
        let mut design = PlayerAppearance::default();
        for id in ["chris", "kris", "chris_bike", "mn_canoe_kris"] {
            let frames = art(&mut tileset, &root, id, 1, "day", Some(design), &mut images)
                .expect("custom field art");
            let first = frames.down.standing.handle.clone();
            for facing in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                for step in [false, true] {
                    let frame = frames.direction(facing).frame(step);
                    let expected = match id {
                        "chris_bike" => design.bike_sprite(facing, step),
                        "mn_canoe_kris" => design.canoe_sprite(facing, step),
                        _ => design.sprite(facing, step),
                    };
                    let image = images.get(&frame.handle).expect("uploaded character image");
                    assert_eq!(image.data.as_deref(), Some(expected.as_slice()));
                }
            }
            let cached = art(&mut tileset, &root, id, 1, "day", Some(design), &mut images)
                .expect("cached art");
            assert_eq!(first, cached.down.standing.handle);
            design.cycle(4, 1);
            let changed = art(&mut tileset, &root, id, 1, "day", Some(design), &mut images)
                .expect("refreshed art");
            assert_ne!(first, changed.down.standing.handle);
            assert!(tileset.sprite_cache.is_empty());
        }
        assert!(Pose::for_sprite("surf").is_none());
    }
}
