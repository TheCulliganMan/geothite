//! Keep player-specific images separate from the pack art used by other actors.

mod idle;
pub(super) use idle::Idle;

use std::collections::HashMap;

use bevy::prelude::{Assets, Handle, Image};
use crystal_assets::AssetRoot;
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::map::Direction;
use crystal_render_api::{
    PlayerBag, PlayerBottoms, PlayerBuild, PlayerEmblem, PlayerExpression, PlayerEyes,
    PlayerGlasses, PlayerHair, PlayerHeadwear, PlayerJacket, PlayerMarks, PlayerStyle,
};
use image::RgbaImage;

use super::{
    OverworldDirectionArt, PlayerSpriteFrames, RenderedTilesetArt, SOURCE_TILE_SIZE, SpriteArt,
    TILE_SIZE, northstar_cast,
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
            6 => PlayerHair::Bald,
            7 => PlayerHair::HighPony,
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

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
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

pub(super) enum Player<'a> {
    Design(PlayerAppearance),
    Peer(PlayerAppearance),
    DefaultOn(&'a str),
    RegionalDefault,
}

pub(super) fn local(snapshot: &super::RuntimeShellSnapshot) -> Player<'_> {
    match snapshot.trainer.player_appearance {
        Some(design) => Player::Design(design),
        None => default_on(snapshot, &snapshot.overworld.map_name),
    }
}

/// The cable club maps deliberately share their original Johto map IDs in
/// Northstar. The active content pack, not a shared map name, selects their
/// default player art. Other default maps preserve their existing behavior.
pub(super) fn default_on<'a>(snapshot: &super::RuntimeShellSnapshot, map: &'a str) -> Player<'a> {
    if !matches!(map, "Pokecenter2F" | "TradeCenter" | "Colosseum" | "TimeCapsule") {
        return Player::DefaultOn(map);
    }
    let minnesota = snapshot.boot.modpack_id.split('+').any(|id| id.starts_with("minnesota"))
        || snapshot.maps.iter().any(|m| m.map_name.starts_with("Mn"));
    if minnesota {
        Player::RegionalDefault
    } else {
        Player::DefaultOn(map)
    }
}

impl Player<'_> {
    fn regional_default(&self) -> bool {
        matches!(self, Self::RegionalDefault) || matches!(self, Self::DefaultOn(map) if map.starts_with("Mn"))
    }
}
// Remote presences only include a base trainer. Cache the two leads and
// their mounts separately so a crowd cannot evict the local player's art.
#[derive(Default)]
pub(super) struct Cache {
    personal: Option<Frames>,
    peer: Option<Frames>,
    leads: HashMap<(bool, Pose), Frames>,
}

struct Frames {
    design: PlayerAppearance,
    pose: Pose,
    art: SpriteArt,
    strides: Option<VerticalStrides>,
}

#[derive(Clone)]
pub(super) struct VerticalStrides {
    pub(super) down: Handle<Image>,
    pub(super) up: Handle<Image>,
}

impl VerticalStrides {
    pub(super) fn contains(&self, image: &Handle<Image>) -> bool {
        image == &self.up || image == &self.down
    }
}

pub(super) struct Art<'a> {
    pub(super) views: &'a SpriteArt,
    pub(super) strides: Option<&'a VerticalStrides>,
}

// Stock characters mirror the contact frame. Custom characters have a second
// footfall so their hair, face and equipment stay on the same side.
pub(super) fn stride<'a>(
    frame: &'a Handle<Image>,
    mirror: bool,
    strides: Option<&'a VerticalStrides>,
    facing: Direction,
) -> (&'a Handle<Image>, bool) {
    match (mirror, strides, facing) {
        (true, Some(steps), Direction::Down) => (&steps.down, false),
        (true, Some(steps), Direction::Up) => (&steps.up, false),
        _ => (frame, mirror),
    }
}

impl PlayerSpriteFrames {
    pub(super) fn is_action_frame(&self, image: &Handle<Image>) -> bool {
        self.walking.as_ref() == Some(image)
            || self
                .strides
                .as_ref()
                .is_some_and(|steps| steps.contains(image))
    }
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
    pub(super) fn player_directions(&self) -> Vec<(Handle<Image>, Handle<Image>)> {
        [&self.down, &self.left, &self.up, &self.right]
            .map(|view| (view.standing.handle.clone(), view.frame(true).handle))
            .into()
    }
}

fn build(design: PlayerAppearance, pose: Pose, images: &mut Assets<Image>) -> Frames {
    let mut upload = |rgba: [u8; 1024]| {
        let pixels = RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16×16 player pose");
        northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images)
    };
    let strides = (pose != Pose::Paddling).then(|| VerticalStrides {
        down: upload(design.alternate_stride(Direction::Down, pose == Pose::Cycling)).handle,
        up: upload(design.alternate_stride(Direction::Up, pose == Pose::Cycling)).handle,
    });
    let mut frame = |direction, walking| {
        upload(match pose {
            Pose::Walking => design.sprite(direction, walking),
            Pose::Cycling => design.bike_sprite(direction, walking),
            Pose::Paddling => design.canoe_sprite(direction, walking),
        })
    };
    let mut facing = |direction| OverworldDirectionArt {
        standing: frame(direction, false),
        walking: Some(frame(direction, true)),
        alternate_walking: None,
    };
    Frames {
        design,
        pose,
        strides,
        art: SpriteArt {
            down: facing(Direction::Down),
            up: facing(Direction::Up),
            left: facing(Direction::Left),
            right: facing(Direction::Right),
        },
    }
}

pub(super) fn art<'a>(
    tileset: &'a mut RenderedTilesetArt,
    root: &AssetRoot,
    sprite_id: &str,
    palette: u8,
    time: &str,
    player: Player<'_>,
    images: &mut Assets<Image>,
) -> Option<Art<'a>> {
    let cached = match (player, Pose::for_sprite(sprite_id)) {
        (Player::Peer(design), Some(pose)) => {
            let cache=&mut tileset.player_art.peer;
            if cache.as_ref().is_some_and(|c|c.design!=design || c.pose!=pose){*cache=None;}
            cache.get_or_insert_with(||build(design,pose,images))
        }
        (Player::Design(design), Some(pose)) => {
            let cache = &mut tileset.player_art.personal;
            if cache
                .as_ref()
                .is_some_and(|c| c.design != design || c.pose != pose)
            {
                *cache = None;
            }
            cache.get_or_insert_with(|| build(design, pose, images))
        }
        (player, Some(pose))
            if player.regional_default() && tileset.northstar_field.original(root, sprite_id) =>
        {
            let female = matches!(sprite_id, "kris" | "kris_bike" | "mn_canoe_kris");
            tileset
                .player_art
                .leads
                .entry((female, pose))
                .or_insert_with(|| build(PlayerAppearance::field_lead(female), pose, images))
        }
        _ => {
            let views = super::cached_sprite_art(tileset, root, sprite_id, palette, time, images)?;
            return Some(Art {
                views,
                strides: None,
            });
        }
    };
    Some(Art {
        views: &cached.art,
        strides: cached.strides.as_ref(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaved_styles_preserve_the_selected_dye_and_headwear() {
        for (hair_style, haircut) in [(6, PlayerHair::Bald), (7, PlayerHair::HighPony)] {
            for (headwear, hat) in [
                (0, PlayerHeadwear::None),
                (1, PlayerHeadwear::Cap),
                (2, PlayerHeadwear::Beanie),
                (3, PlayerHeadwear::Band),
            ] {
                let mut design = PlayerAppearance {
                    hair_style,
                    headwear,
                    ..PlayerAppearance::default()
                };
                for _ in PlayerAppearance::CHOICES[2] {
                    let look = style(design);
                    assert_eq!(look.haircut, haircut);
                    assert_eq!(look.hair, design.swatch(2));
                    assert_eq!(look.headwear, hat);
                    design.cycle(2, 1);
                }
            }
        }
    }

    #[test]
    fn player_design_alternates_vertical_steps_without_mirroring_the_face() {
        let mut images = Assets::default();
        let design = PlayerAppearance {
            hair_style: 4,
            eyes: 3,
            marks: 4,
            bag: 1,
            ..PlayerAppearance::default()
        };
        for pose in [Pose::Walking, Pose::Cycling] {
            let cache = build(design, pose, &mut images);
            let strides = cache.strides.as_ref();
            for facing in [Direction::Down, Direction::Up] {
                let step = cache.art.direction(facing).frame(true);
                assert_eq!(
                    stride(&step.handle, false, strides, facing),
                    (&step.handle, false)
                );
                let (alternate, flipped) = stride(&step.handle, true, strides, facing);
                assert!(!flipped);
                assert_ne!(alternate, &step.handle);
                let pixels = |handle: &Handle<Image>| {
                    images
                        .get(handle)
                        .and_then(|image| image.data.as_deref())
                        .expect("uploaded step pixels")
                };
                let expected = design.alternate_stride(facing, pose == Pose::Cycling);
                assert_eq!(pixels(alternate), expected.as_slice());
                let collar = 10 * 16 * 4;
                assert_eq!(
                    &pixels(&step.handle)[..collar],
                    &pixels(alternate)[..collar]
                );
                assert_ne!(
                    &pixels(&step.handle)[collar..],
                    &pixels(alternate)[collar..]
                );
                assert_eq!(
                    stride(&step.handle, true, None, facing),
                    (&step.handle, true)
                );
            }
        }
        assert!(build(design, Pose::Paddling, &mut images).strides.is_none());
    }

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
            let frames = art(
                &mut tileset,
                &root,
                id,
                1,
                "day",
                Player::Design(design),
                &mut images,
            )
            .expect("custom field art");
            let first = frames.views.down.standing.handle.clone();
            for facing in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                for step in [false, true] {
                    let frame = frames.views.direction(facing).frame(step);
                    let expected = match id {
                        "chris_bike" => design.bike_sprite(facing, step),
                        "mn_canoe_kris" => design.canoe_sprite(facing, step),
                        _ => design.sprite(facing, step),
                    };
                    let image = images.get(&frame.handle).expect("uploaded character image");
                    assert_eq!(image.data.as_deref(), Some(expected.as_slice()));
                }
            }
            let cached = art(
                &mut tileset,
                &root,
                id,
                1,
                "day",
                Player::Design(design),
                &mut images,
            )
            .expect("cached art");
            assert_eq!(first, cached.views.down.standing.handle);
            design.cycle(4, 1);
            let changed = art(
                &mut tileset,
                &root,
                id,
                1,
                "day",
                Player::Design(design),
                &mut images,
            )
            .expect("refreshed art");
            assert_ne!(first, changed.views.down.standing.handle);
            assert!(tileset.sprite_cache.is_empty());
        }
        assert!(Pose::for_sprite("surf").is_none());
    }

    #[test]
    #[ignore = "requires CRYSTAL_CAST_PACK pointing to a Minnesota pack"]
    fn field_leads_and_multiplayer_keep_personal_and_classic_poses_separate() -> anyhow::Result<()>
    {
        use std::path::PathBuf;

        use anyhow::Context;
        use crystal_runtime::CrystalRuntime;

        let path = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("cast pack")?);
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &AssetRoot::new(path.parent().context("pack directory")?),
            crystal_assets::read_loaded_verified_compiled_game_pack(&path)?,
        )?;
        let root = runtime.materialize_runtime_files()?;
        let mut tileset = RenderedTilesetArt::default();
        let mut images = Assets::default();
        let personal = Player::Design(PlayerAppearance::default());
        let custom = art(
            &mut tileset,
            &root,
            "chris",
            0,
            "day",
            personal,
            &mut images,
        )
        .expect("personal art")
        .views
        .down
        .frame(false);
        for (female, ids) in [
            (false, ["chris", "chris_bike", "mn_canoe_chris"]),
            (true, ["kris", "kris_bike", "mn_canoe_kris"]),
        ] {
            let lead = PlayerAppearance::field_lead(female);
            for (id, expected) in ids.into_iter().zip([
                lead.sprite(Direction::Down, true),
                lead.bike_sprite(Direction::Down, true),
                lead.canoe_sprite(Direction::Down, true),
            ]) {
                let frames = art(
                    &mut tileset,
                    &root,
                    id,
                    0,
                    "day",
                    Player::DefaultOn("MnWinona"),
                    &mut images,
                )
                .expect("regional lead");
                let frame = frames.views.down.frame(true);
                let pixels = images.get(&frame.handle).expect("step").data.as_deref();
                assert_eq!(pixels, Some(expected.as_slice()), "{id}");
            }
        }
        assert_eq!(tileset.player_art.leads.len(), 6);
        assert!(tileset.sprite_cache.is_empty());
        let original = tileset
            .player_art
            .personal
            .as_ref()
            .expect("retained player");
        assert_eq!(custom.handle, original.art.down.standing.handle);
        let classic = art(
            &mut tileset,
            &root,
            "chris",
            0,
            "day",
            Player::DefaultOn("NewBarkTown"),
            &mut images,
        )
        .expect("stock sheet");
        assert!(classic.strides.is_none());
        assert_eq!(tileset.sprite_cache.len(), 1);
        Ok(())
    }
}
