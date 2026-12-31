//! Minnesota walking art. Several different trainers can share a pack sheet,
//! so the selected regional design and the source bitmap have separate caches.

mod berry_tree;
mod camp_stone;
mod civilian_wardrobe;
mod legends;
mod link_staff;
mod north_bell;
mod neighbors;
mod posts;

use std::collections::HashMap;

use bevy::prelude::{Assets, Image, Vec2};
use crystal_assets::AssetRoot;
use crystal_core::map::ObjectEvent;
use crystal_core::northstar::berries::{Berry, BerryTree};
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::systems::field_items::fruit_tree_collected_flag;
use crystal_render_api::northstar_cast::Design;
use crystal_runtime::{RuntimeShellSnapshot, RuntimeTrainerSnapshot};
use image::{RgbaImage, imageops};
use sha2::{Digest, Sha256};

pub(super) use self::neighbors::ADENA;
use super::player_field::{Art, VerticalStrides};
use super::{RenderedTilesetArt, SOURCE_TILE_SIZE, SpriteArt, TILE_SIZE, field_pickups, northstar_cast};

pub(super) type Skin = [u32; 3];

pub(super) fn family_skin(trainer: &RuntimeTrainerSnapshot) -> Skin {
    trainer
        .player_appearance
        .unwrap_or_else(|| {
            PlayerAppearance::field_lead(trainer.player_gender == super::PLAYER_GENDER_FEMALE)
        })
        .skin_colors()
}

#[derive(Clone, Copy)]
pub(super) enum Look<'a> {
    Berry(BerryTree),
    CampStone(camp_stone::Stone),
    LinkStaff(&'static Design),
    Person { design: &'a Design, skin: Option<Skin> },
    Pickup,
    Legend(legends::Sheet),
}

impl<'a> Look<'a> {
    pub(super) fn in_world(
        design: Option<&'a Design>,
        object: &ObjectEvent,
        map: &str,
        snapshot: &RuntimeShellSnapshot,
        snow: bool,
    ) -> Option<Self> {
        if let Some(tree) = route_tree(snapshot, object, snow) {
            return Some(Self::Berry(tree));
        }
        Self::for_actor(design, object, map, &snapshot.trainer)
    }

    /// Volumetric cache identity of the exact generated field appearance.
    pub(super) fn model_source(self) -> Option<&'a str> {
        match self {
            Self::Person {design, skin: Some(skin)} if design.source == "mn_resident_mom" =>
                Some(crystal_render_api::northstar_cast::FAMILY_MOM_LOOKS.iter().find(|d|d.skin==skin[1]).map_or(design.source, |d|d.source)),
            Self::Person{design,..} | Self::LinkStaff(design) => Some(design.source),
            _=>None,
        }
    }
    pub(super) fn for_actor(
        design: Option<&'a Design>,
        object: &ObjectEvent,
        map: &str,
        trainer: &RuntimeTrainerSnapshot,
    ) -> Option<Self> {
        if let Some(design) = link_staff::design(map, &object.script) {
            return Some(Self::LinkStaff(design));
        }
        if let Some(sheet) = legends::Sheet::for_actor(map, object) {
            return Some(Self::Legend(sheet));
        }
        if let Some(stone) = camp_stone::Stone::for_actor(map, object) {
            return Some(Self::CampStone(stone));
        }
        // Scripted choices and decorations also use the ball sheet.
        if map.starts_with("Mn")
            && object.object_type == "OBJECTTYPE_ITEMBALL"
            && object.sprite == "SPRITE_POKE_BALL"
        {
            return Some(Self::Pickup);
        }
        if let Some(design) = north_bell::uniform(map, &object.script) {
            return Some(Self::Person { design, skin: None });
        }
        let design = design?;
        if map.starts_with("Mn") && crystal_render_api::northstar_cast::team_ice_source(design.source).is_some() {
            return Some(Self::Person { design, skin: None });
        }
        let design = if map.starts_with("Mn") {
            posts::look(map, object)
                .or_else(|| neighbors::look(design, map, object))
                .unwrap_or(design)
        } else {
            design
        };
        let design = if map.starts_with("Mn") && object.object_type == "OBJECTTYPE_SCRIPT" {
            civilian_wardrobe::select(
                design,
                object.object_identifier.as_deref().unwrap_or(&object.script),
                &object.script,
            )
            .unwrap_or(design)
        } else {
            design
        };
        let skin = (map == "MnWinonaHome1F" && design.source == "mn_resident_mom")
            .then(|| family_skin(trainer));
        Some(Self::Person { design, skin })
    }
}

pub(super) fn route_tree(
    snapshot: &RuntimeShellSnapshot,
    object: &ObjectEvent,
    snow: bool,
) -> Option<BerryTree> {
    if object.sprite != "SPRITE_FRUIT_TREE" {
        return None;
    }
    let id = object.object_identifier.as_ref()?;
    let item = snapshot.world_rules.fruit_trees.0.get(id)?;
    let fruit = Berry::from_item(item)?;
    let flag = fruit_tree_collected_flag(id);
    let ripe = !snapshot.progression.active_event_flags.contains(&flag);
    Some(BerryTree { fruit, ripe, snow })
}

// The extra pixels extend above and to both sides of a single walking
// square. Other large OAM sheets still use their original top-left origin.
pub(super) fn footprint(map: &str, object: &ObjectEvent, size: Vec2) -> Vec2 {
    if (object.sprite == "SPRITE_FRUIT_TREE" && object.script.starts_with("MnPick_"))
        || (size == Vec2::splat(4. * TILE_SIZE) && legends::Sheet::for_actor(map, object).is_some())
    {
        Vec2::splat(2. * TILE_SIZE)
    } else {
        size
    }
}

struct Character {
    views: SpriteArt,
    strides: VerticalStrides,
}

#[derive(Default)]
pub(super) struct Cache {
    original: HashMap<String, bool>,
    portraits: HashMap<(bool, Portrait), bool>,
    characters: HashMap<(&'static str, Option<Skin>), Character>,
    pickups: HashMap<String, SpriteArt>,
    trees: HashMap<(BerryTree, String), SpriteArt>,
    stones: HashMap<(camp_stone::Stone, String), SpriteArt>,
    legends: HashMap<legends::Sheet, SpriteArt>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) enum Portrait {
    Front,
    Back,
    Card,
}

impl Portrait {
    // Each original portrait shares its trainer palette with the other two
    // slots. Match the palette followed by the PNG so a recolor or redraw
    // takes precedence in just the affected slots.
    fn original(self, root: &AssetRoot, female: bool) -> bool {
        let palette = if female { "falkner" } else { "cal" };
        let (file, expected): (_, u64) = match (self, female) {
            (Self::Front, false) => ("player/chris.png", 0x19cbcbcb24663d13),
            (Self::Front, true) => ("player/kris.png", 0xe7e0b4804d22e16f),
            (Self::Back, false) => ("player/chris_back.png", 0xfb5eaf90a64ec7ec),
            (Self::Back, true) => ("player/kris_back.png", 0x9636a47655681b13),
            (Self::Card, false) => ("trainer_card/chris_card.png", 0x0b1a84ca082d086f),
            (Self::Card, true) => ("trainer_card/kris_card.png", 0xc38a966409b2b110),
        };
        let gfx = root.runtime_assets().join("gfx");
        let Ok(colors) = crate::read_runtime_asset(gfx.join(format!("trainers/{palette}.gbcpal")))
        else {
            return false;
        };
        let Ok(pixels) = crate::read_runtime_asset(gfx.join(file)) else {
            return false;
        };
        let hash = Sha256::new()
            .chain_update(colors)
            .chain_update(pixels)
            .finalize();
        hash[..8] == expected.to_be_bytes()
    }
}

impl Cache {
    pub(super) fn snapshot_portrait(
        &mut self,
        root: &AssetRoot,
        snapshot: &super::RuntimeShellSnapshot,
        slot: Portrait,
    ) -> Option<PlayerAppearance> {
        self.portrait(
            root,
            &snapshot.overworld.map_name,
            snapshot.trainer.player_appearance,
            snapshot.trainer.player_gender == super::PLAYER_GENDER_FEMALE,
            slot,
        )
    }

    // Resolve a legacy lead for display only. Retained Johto and Kanto maps
    // in a Minnesota pack still use the pack's own player portraits.
    pub(super) fn portrait(
        &mut self,
        root: &AssetRoot,
        map: &str,
        design: Option<PlayerAppearance>,
        female: bool,
        slot: Portrait,
    ) -> Option<PlayerAppearance> {
        if design.is_some() || !map.starts_with("Mn") {
            return design;
        }
        let bitmap = if female { "kris" } else { "chris" };
        if !self.original(root, bitmap) {
            return None;
        }
        let original = self
            .portraits
            .entry((female, slot))
            .or_insert_with(|| slot.original(root, female));
        original.then(|| PlayerAppearance::field_lead(female))
    }

    // Match the source once per installed sheet, including private palettes
    // and transparent pixels. A same-name redraw keeps the pack's own art.
    pub(super) fn original(&mut self, root: &AssetRoot, bitmap: &str) -> bool {
        if let Some(&original) = self.original.get(bitmap) {
            return original;
        }
        let original = matches_original(root, bitmap).unwrap_or(false);
        self.original.insert(bitmap.into(), original);
        original
    }

    fn character(
        &mut self,
        design: &Design,
        skin: Option<Skin>,
        images: &mut Assets<Image>,
    ) -> &Character {
        self.characters
            .entry((design.source, skin))
            .or_insert_with(|| {
                let mut upload = |rgba: &[u8], mirror| {
                    let mut pixels =
                        RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16×16 regional pose");
                    if mirror {
                        imageops::flip_horizontal_in_place(&mut pixels);
                    }
                    northstar_cast::upload(pixels, TILE_SIZE / SOURCE_TILE_SIZE as f32, images)
                };
                let sheet = design.walking_sheet(skin);
                let views = super::moving_sprite_art(|frame, mirror| upload(&sheet[frame], mirror));
                let [down, up] = design
                    .alternate_strides(skin)
                    .map(|step| upload(&step, false).handle);
                Character {
                    views,
                    strides: VerticalStrides { down, up },
                }
            })
    }
}

pub(super) fn art<'a>(
    tileset: &'a mut RenderedTilesetArt,
    root: &AssetRoot,
    bitmap: &str,
    look: Option<Look<'_>>,
    palette: u8,
    time: &str,
    images: &mut Assets<Image>,
) -> Option<Art<'a>> {
    if let Some(Look::Berry(tree)) = look {
        let views = tileset.northstar_field.trees
            .entry((tree, time.to_owned()))
            .or_insert_with(|| berry_tree::art(tree, time, images));
        return Some(Art { views, strides: None });
    }
    if let Some(Look::CampStone(stone)) = look
        && bitmap == "rock"
        && tileset.northstar_field.original(root, bitmap)
    {
        let clock = super::normalize_tileset_time_of_day(time);
        let views = match tileset.northstar_field.stones.entry((stone, clock)) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let art = stone.art(root, &entry.key().1, images)?;
                entry.insert(art)
            }
        };
        return Some(Art { views, strides: None });
    }
    if let Some(Look::Legend(sheet)) = look
        && sheet.matches(bitmap)
        && *tileset
            .northstar_field
            .original
            .entry(bitmap.to_owned())
            .or_insert_with(|| sheet.original(root))
    {
        let views = tileset
            .northstar_field
            .legends
            .entry(sheet)
            .or_insert_with(|| sheet.upload(images));
        return Some(Art { views, strides: None });
    }
    // Custom sheets and Tamarack's new hand-drawn poses at both field
    // stations go through the pack loader with their own palettes.
    if let Some(Look::Pickup) = look
        && bitmap == "poke_ball"
        && tileset.northstar_field.original(root, bitmap)
    {
        let views = tileset
            .northstar_field
            .pickups
            .entry(time.to_owned())
            .or_insert_with(|| field_pickups::loose(time, images));
        return Some(Art { views, strides: None });
    }
    if let Some(Look::LinkStaff(design)) = look {
        let character = tileset.northstar_field.character(design, None, images);
        return Some(Art {views: &character.views, strides: Some(&character.strides)});
    }
    if let Some(Look::Person { design, skin }) = look
        && (tileset.northstar_field.original(root, bitmap)
            || (crystal_render_api::northstar_cast::team_ice_source(design.source).is_some()
                && (matches!(bitmap, "rocket" | "officer") || crystal_render_api::northstar_cast::team_ice_source(bitmap).is_some())))
    {
        let character = tileset.northstar_field.character(design, skin, images);
        return Some(Art {
            views: &character.views,
            strides: Some(&character.strides),
        });
    }
    let views = super::cached_sprite_art(tileset, root, bitmap, palette, time, images)?;
    Some(Art {
        views,
        strides: None,
    })
}

// The regional originals are authored in the repository. The builder emits
// just their fingerprints, including both indexed and full-color editions.
const SHEETS: &[(&str, &[[u8; 32]])] = include!(concat!(env!("OUT_DIR"), "/walking_sheets.rs"));

fn matches_original(root: &AssetRoot, bitmap: &str) -> Option<bool> {
    let path = super::sprite_asset_path(root, bitmap);
    if let Some(expected) = shared_sheet(bitmap) {
        // A custom full-color canoe overrides the standard indexed rider.
        if bitmap.starts_with("mn_")
            && crate::runtime_asset_exists(path.with_extension("color.png"))
        {
            return Some(false);
        }
        let bytes = crate::read_runtime_asset(path).ok()?;
        return Some(Sha256::digest(bytes)[..8] == expected.to_be_bytes());
    }
    let index = SHEETS
        .binary_search_by_key(&bitmap, |&(name, _)| name)
        .ok()?;
    let color = path.with_extension("color.png");
    let mut hash = Sha256::new();
    let source = if crate::runtime_asset_exists(&color) {
        color
    } else {
        hash.update(
            super::load_gbcpal_palette(&path.with_extension("gbcpal"))
                .ok()?
                .as_flattened(),
        );
        path
    };
    let sheet = crate::open_runtime_image(source).ok()?.into_rgba8();
    let digest = hash.chain_update(sheet.as_raw()).finalize().into();
    Some(
        sheet.dimensions() == (16, 96)
            && (SHEETS[index].1.contains(&digest) || earlier_edition(bitmap, &digest)),
    )
}

// The Northstar Trainers and Cast packs shipped earlier drawings than those
// in the current source tree. Match each ID independently so replacing one
// trainer leaves the others intact. The SHA-256 prefixes use the same
// decoded pixels and palette rules as the current indexed and color sheets.
fn earlier_edition(bitmap: &str, digest: &[u8; 32]) -> bool {
    let editions: &[u64] = match bitmap {
        "mn_casey" => &[0xf6ceac143f824a2b, 0xf248a454d1113541],
        "mn_city_cyclist_f" => &[0xc6ac6e0266d752f6, 0x4d8a4d27eab0efda],
        "mn_city_cyclist_m" => &[0x3008e93d05f91f8e, 0x620652132626577c],
        "mn_elite_fern" => &[0x087f555f8198da55, 0x3fb673865ed956e5],
        "mn_elite_flint" => &[0xaee2779ead96bcd7, 0x4f91c599c1c3dd08],
        "mn_elite_halden" => &[0xc4fa365f683c0c32, 0x5a20f0f0228d434e],
        "mn_elite_veil" => &[0x9f6e50b9197dca4d, 0x9af184cf2bff96ac],
        "mn_leader_avrin" => &[0x920ad2529d1ea84e, 0x53d3e6a8cc66795b],
        "mn_leader_brannic" => &[0x2c7101aa5583da1c, 0x49056069f0c3f625],
        "mn_leader_norek" => &[0xf16dee82139e374c, 0xdbb8ebb8626e874d],
        "mn_leader_orlis" => &[0x89e736a8b01e0627, 0x17d64dbc82373c85],
        "mn_leader_saven" => &[0x7480d8c76b1e5484, 0x757c6ffe0efc9950],
        "mn_leader_sivren" => &[0x83fd475d1a5db307, 0xdfdb5f6d75843f26],
        "mn_leader_torven" => &[0xf18967a6d9488db8, 0x5ad936580f06f44c],
        "mn_leader_varel" => &[0x3053e56c5c1fbdac, 0x237df8b55b41a15e],
        "mn_portrait_beauty" => &[0xc38e3778e0029478, 0xd70cf0df9140577f],
        "mn_portrait_bird_keeper" => &[0x2af27a2697520365, 0x89e1549997cb9c0d],
        "mn_portrait_blackbelt_t" => &[0x8f9ea084b500da6e, 0xee13a6ec6ad7aff6],
        "mn_portrait_boarder" => &[0x150c3c15b8aaa8e2, 0x4fe1657f40fbcedd],
        "mn_portrait_bug_catcher" => &[0xf327d5e9afc30c21, 0xc171362a73bab32a],
        "mn_portrait_camper" => &[0x13538533930521ce, 0x6f12db8c099f060d],
        "mn_portrait_cooltrainer_f" => &[0xb83e3ce904f306e5, 0x8c1fb8709010e2e6],
        "mn_portrait_cooltrainer_m" => &[0x418c968ed709281d, 0x1bd90eab5f0c84e1],
        "mn_portrait_executive_m" => &[0xce2f81bf07effb00, 0xc599a047b11523cd],
        "mn_portrait_firebreather" => &[0x5f66ebb1e78089fa, 0xd3f218ce5f996264],
        "mn_portrait_fisher" => &[0xe801f614cf1af413, 0x527605741e46e05d],
        "mn_portrait_gentleman" => &[0xe83aa9736112c65f, 0xe8625c335a5edd87],
        "mn_portrait_guitarist" => &[0x3bce44d7794a04fb, 0xb2c3425f2beaf6dd],
        "mn_portrait_hiker" => &[0x48700b5744db5460, 0xea359ff9cd666ed5],
        "mn_portrait_ice_agent" => &[0x3d1f47e2ec3f144c, 0x05c16abc20f8b444],
        "mn_portrait_ice_enforcer" => &[0xe7f59111c01cd854, 0xb6db3bf99fe1c402],
        "mn_portrait_ice_operative" => &[0x61162922843a3e24, 0xe46e264b9893f458],
        "mn_portrait_juggler" => &[0x1f5e0c343adc7024, 0x2221c302fe93734b],
        "mn_portrait_lass" => &[0x3ffc6096e080551c, 0xa9758aaf8e15d2b8],
        "mn_portrait_lode" => &[0x4feeede3448faa44, 0xf27e6ffa2deb144c],
        "mn_portrait_officer" => &[0xf163bf29e1ad7095, 0xb6aea6119122a7f5],
        "mn_portrait_picnicker" => &[0x56e840610a6e106d, 0x7e80d0db41eeb87b],
        "mn_portrait_pokefan_f" => &[0x7ec4dd033661d87e, 0x90773a304f0b2eae],
        "mn_portrait_pokefan_m" => &[0x9af1e0af578901e4, 0xd46b74876d6e668b],
        "mn_portrait_pokemaniac" => &[0xb0a8d1e90c786af4, 0x727bd6d824a6e53e],
        "mn_portrait_sailor" => &[0xcd2fba56c649dd74, 0xdb7215bfe96891ac],
        "mn_portrait_schoolboy" => &[0x726091ce17fb7a4e, 0xcfba429ebffd3de6],
        "mn_portrait_scientist" => &[0x94158b93ab9f49f9, 0x45c56a7ee6c756c8],
        "mn_portrait_skier" => &[0x651b37fe4d8e7114, 0x997f6677a0d69c7b],
        "mn_portrait_super_nerd" => &[0xccd8f6a245bfc0c4, 0x978cc0180ecfad22],
        "mn_portrait_swimmer_f" => &[0xeaf8934703d5a844, 0x22d90fea9c8236ff],
        "mn_portrait_teacher" => &[0x4d2203f6154670d3, 0x68583b388e66000b],
        "mn_portrait_youngster" => &[0xf139e2d078751fab, 0xcd84ca028a89a68f],
        "mn_rival_reed" => &[0xb67ab83b91c7d987, 0x2d2ede36798720ac],
        "mn_timekeeper" => &[0x5fcd880b36b88892, 0x22508e7f7e7c702a],
        _ => return false,
    };
    editions
        .iter()
        .any(|hash| digest[..8] == hash.to_be_bytes())
}

// These shared PNGs only exist in the external pack. Match the first eight
// bytes of SHA-256 before replacing any of them on a Minnesota map.
fn shared_sheet(bitmap: &str) -> Option<u64> {
    Some(match bitmap {
        "beauty" => 0x5cd59088aec62a76,
        "black_belt" => 0x7a466390aa44a8d7,
        "bug_catcher" => 0xe1e558b61d2f5b31,
        "chris" => 0x6dc9c88d2dc9d530,
        "chris_bike" => 0x47c36a47d0902773,
        "clerk" => 0xcc66aca39e2a7be6,
        "cooltrainer_f" => 0x7b537b4dbc3a3555,
        "cooltrainer_m" => 0x644ac9568f8523af,
        "falkner" => 0xe9e32be76e04f4cf,
        "fisher" => 0xe884a2b4da41666a,
        "fishing_guru" => 0xc882b75a38269d90,
        "gameboy_kid" => 0xb1689b91965fc5b2,
        "gentleman" => 0x269e74b51a4708f6,
        "gramps" => 0xd68df5765761ebdf,
        "granny" => 0xe275ed599c0719f2,
        "gym_guide" => 0xe7fd20e156241873,
        "kimono_girl" => 0x6eb6958be374f727,
        "kris" => 0x7cbe24f4a6734bd6,
        "kris_bike" => 0x42f2eff661bf8c2b,
        "lance" => 0xcac97d3bac644d98,
        "lass" => 0x90f03a004c572cf3,
        "mn_canoe_chris" => 0xa030a811656246ea,
        "mn_canoe_kris" => 0x0c7e46b4f4ef1750,
        "mom" => 0x0799a8388a7fc91e,
        "nurse" => 0x0924a8b724f5f80e,
        "officer" => 0xca8b2a8fbdabc82a,
        "poke_ball" => 0xa1abdf936eefd9df,
        "pokefan_f" => 0x8060106346b28566,
        "pokefan_m" => 0x352c435d724b0805,
        "receptionist" => 0xa0a4711b626fa316,
        "rock" => 0x784242b4671cc53e,
        "rocker" => 0xe7424d813ff50a71,
        "rocket" => 0x0eb80d0ff103c132,
        "sailor" => 0x104647940d96c7ea,
        "scientist" => 0x43f37a0ecad4a7b5,
        "super_nerd" => 0x646520be5a923710,
        "teacher" => 0xe0815f62403536af,
        "twin" => 0x797daee08526f70c,
        "youngster" => 0x76bf594a43cd3b28,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use bevy::prelude::Assets;
    use crystal_assets::AssetRoot;
    use crystal_core::player_appearance::PlayerAppearance;
    use crystal_render_api::northstar_cast;
    use image::{Rgba, RgbaImage, imageops};

    use super::{Cache, Portrait, RenderedTilesetArt};

    #[test]
    fn legacy_portraits_respect_pack_redraws_and_personal_designs() -> Result<()> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let gfx = root.runtime_assets().join("gfx");
        std::fs::create_dir_all(gfx.join("player"))?;
        std::fs::create_dir_all(gfx.join("trainers"))?;
        std::fs::write(gfx.join("trainers/cal.gbcpal"), [0; 8])?;
        RgbaImage::new(48, 48).save(gfx.join("player/chris_back.png"))?;

        let mut cache = Cache::default();
        cache.original.insert("chris".into(), true);
        let map = "MnWinona";
        let slot = Portrait::Back;
        assert_eq!(cache.portrait(&root, map, None, false, slot), None);
        let personal = Some(PlayerAppearance::default());
        assert_eq!(cache.portrait(&root, map, personal, false, slot), personal);
        assert_eq!(
            cache.portrait(&root, "NewBarkTown", personal, false, slot),
            personal
        );
        Ok(())
    }

    #[test]
    fn every_regional_design_uploads_both_strides_and_all_directions() {
        let mut cache = Cache::default();
        let mut images = Assets::default();
        for design in northstar_cast::CAST {
            if design.source.starts_with("mn_player_") || design.source == "mn_prof_tamarack" {
                continue;
            }
            if design.source == "mn_story_jo" {
                // Jo is intentionally generated from her own authored look but
                // the installed street/home actors share the stock teacher
                // bitmap. The actual named-witness test exercises this native
                // preimage through field::art; do not demand a nonexistent
                // image named after Jo's procedural design.
                assert_eq!(super::shared_sheet("teacher"), Some(0xe0815f62403536af));
                let teacher = northstar_cast::find("mn_resident_teacher").expect("shared resident teacher design");
                assert_ne!(design.walking_sheet(None), teacher.walking_sheet(None));
            } else if let Some(shared) = design.source.strip_prefix("mn_resident_") {
                assert!(super::shared_sheet(shared).is_some(), "{shared}");
            } else {
                assert!(
                    super::SHEETS.iter().any(|&(id, _)| id == design.source),
                    "{}",
                    design.source
                );
            }
            let expected = design.walking_sheet(None);
            let character = cache.character(design, None, &mut images);
            let frames = &character.views;
            for (handle, pixels) in [&character.strides.down, &character.strides.up]
                .into_iter()
                .zip(design.alternate_strides(None))
            {
                let image = images.get(handle).expect("alternate pose");
                assert_eq!(
                    image.data.as_deref(),
                    Some(pixels.as_slice()),
                    "{}",
                    design.source
                );
            }
            let directions = [&frames.down, &frames.up, &frames.left, &frames.right];
            for (i, direction) in directions.into_iter().enumerate() {
                for step in [false, true] {
                    let index = i.min(2) + usize::from(step) * 3;
                    let mut pose =
                        RgbaImage::from_raw(16, 16, expected[index].to_vec()).expect("native pose");
                    if i == 3 {
                        imageops::flip_horizontal_in_place(&mut pose);
                    }
                    let image = images.get(&direction.frame(step).handle).expect("frame");
                    assert_eq!(
                        image.data.as_ref(),
                        Some(pose.as_raw()),
                        "{}",
                        design.source
                    );
                }
            }
        }
        assert_eq!(cache.characters.len(), 79);
        assert_eq!(images.len(), 790);
    }

    #[test]
    fn same_name_replacement_uses_custom_sheet() -> Result<()> {
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let dir = root.runtime_assets().join("gfx/sprites");
        std::fs::create_dir_all(&dir)?;
        let sheet = RgbaImage::from_pixel(16, 96, Rgba([20_u8, 40, 60, 255]));
        sheet.save(dir.join("mn_rival_reed.color.png"))?;
        let mut tileset = RenderedTilesetArt::default();
        let mut images = Assets::default();
        let frames = super::art(
            &mut tileset,
            &root,
            "mn_rival_reed",
            northstar_cast::find("mn_rival_reed")
                .map(|design| super::Look::Person { design, skin: None }),
            0,
            "day",
            &mut images,
        )
        .expect("replacement art");
        assert!(frames.strides.is_none());
        let down = images
            .get(&frames.views.down.standing.handle)
            .expect("standing art");
        assert_eq!(down.data.as_deref(), Some(&sheet.as_raw()[..1024]));
        assert!(tileset.northstar_field.characters.is_empty());
        assert_eq!(tileset.sprite_cache.len(), 1);
        Ok(())
    }
}
