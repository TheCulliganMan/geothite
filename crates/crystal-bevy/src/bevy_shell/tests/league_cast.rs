//! Read the League cast through the native field and battle renderers without gameplay.
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack, trainer_portraits};
use crystal_runtime::CrystalRuntime;

#[path = "dispatch_portrait.rs"]
mod dispatch_portrait;

use super::super::{
    PokemonSpriteSide, RenderedTilesetArt, SpriteFrame, battle_sliding_intro_art,
    load_gbcpal_palette, load_named_predef_palette, load_oak_intro_frame,
    load_pokemon_animation_frame, load_sprite_art, normalize_battle_trainer_sprite_id,
    upload_palette_portrait,
};

fn pixels(images: &Assets<Image>, frame: &SpriteFrame) -> image::RgbaImage {
    let image = images.get(&frame.handle).expect("native image");
    image::RgbaImage::from_raw(
        image.width(),
        image.height(),
        image.data.clone().expect("native pixels"),
    )
    .expect("native frame dimensions")
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK and prior before.png in MN_LEAGUE_RENDER_DIR"]
fn club_coach_native_head() -> Result<()> {
    use super::super::{minnesota_battle_backdrop, northstar_cast};

    let dir = PathBuf::from(std::env::var("MN_LEAGUE_RENDER_DIR")?);
    let before = image::open(dir.join("before.png"))?.into_rgba8();
    let (_, game) = super::winona::load();
    let root = game.materialize_runtime_files()?;
    let mut images = Assets::default();
    let frame = northstar_cast::battle_frame(
        &mut RenderedTilesetArt::default(),
        &root,
        "battle-trainer:mn_portrait_cooltrainer_f",
        &mut images,
    )?;
    let after = pixels(&images, &frame);
    let mut expected = before.clone();
    ensure!(trainer_portraits::refresh("mn_portrait_cooltrainer_f", &mut expected, None));
    assert_eq!(expected, after);
    let player = load_oak_intro_frame(&root, "battle-player:chris_back", &mut images)?;
    let back = pixels(&images, &player);
    for (name, front) in [("prior", before), ("current", after)] {
        let scene = minnesota_battle_backdrop::with_portraits(
            "MnMinneapolisBattleClub", 73, &back, &front,
        );
        scene.save(dir.join(format!("club-{name}.png")))?;
    }
    Ok(())
}

#[test]
#[ignore = "requires the Minnesota CRYSTAL_RENDER_TEST_PACK"]
fn battle_back_tail_ink_survives_the_crop_in_both_palettes() -> Result<()> {
    let root = super::battle_portrait_test_assets();
    let mut images = Assets::<Image>::default();
    for shiny in [false, true] {
        for (species, x, y, bottom, count) in [
            ("birchit", 8, 34, 8, 1486),
            ("hareskift", 9, 36, 2, 1437),
            ("velvawn", 5, 39, 2, 1254),
            ("shedstag", 21, 38, 21, 957),
        ] {
            let frame = load_pokemon_animation_frame(
                &root,
                species,
                PokemonSpriteSide::Back,
                shiny,
                0,
                &mut images,
            )?;
            let back = pixels(&images, &frame);
            assert_eq!(back.get_pixel(x, y).0, [255; 4], "{species} tail");
            assert_eq!(back.get_pixel(bottom, 47).0, [255; 4], "{species} crop");
            assert_eq!(back.get_pixel(0, 0)[3], 0, "{species} background");
            match species {
                "hareskift" => assert_eq!(back.get_pixel(9, 20)[3], 0, "between the ears"),
                "shedstag" => {
                    assert_eq!(back.get_pixel(37, 22)[3], 0, "inside the antler");
                    assert_eq!(back.get_pixel(41, 24).0, [255; 4], "white antler");
                }
                _ => {}
            }
            assert_eq!(
                back.pixels().filter(|p| p[3] == 255).count(),
                count,
                "{species}"
            );
        }
        let frame = load_pokemon_animation_frame(
            &root,
            "sparkveil",
            PokemonSpriteSide::Back,
            shiny,
            0,
            &mut images,
        )?;
        assert_eq!(
            pixels(&images, &frame).get_pixel(11, 47)[3],
            0,
            "ribbon gap"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota CRYSTAL_RENDER_TEST_PACK"]
fn regional_portraits_keep_the_same_silhouette_in_both_palettes() -> Result<()> {
    use crystal_assets::sprite_mask;
    use image::{Rgba, RgbaImage, imageops};

    let assets = AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let game = super::workspace_desktop_runtime(&assets);
    let root = game.materialize_runtime_files()?;
    let mut images = Assets::default();
    let mut views = 0;
    let mut openings = 0;
    let mut markings = 0;
    let mut board = RgbaImage::from_pixel(15 * 112, 15 * 56, Rgba([68, 122, 149, 255]));
    for species in game.data().minnesota_dex_members() {
        let name = species.to_ascii_lowercase();
        for side in [PokemonSpriteSide::Front, PokemonSpriteSide::Back] {
            let path = super::super::pokemon_asset_path(&root, &name, side, "png");
            let source = crate::open_runtime_image(path)?.into_rgba8();
            let width = source.width() as usize;
            let raw = source.as_raw().as_chunks::<4>().0;
            let exterior = sprite_mask::background(width, width, None, |i| raw[i] == [255; 4]);
            let frame = load_pokemon_animation_frame(&root, &name, side, false, 0, &mut images)?;
            let normal = pixels(&images, &frame);
            let frame = load_pokemon_animation_frame(&root, &name, side, true, 0, &mut images)?;
            let shiny = pixels(&images, &frame);
            assert_eq!(normal.dimensions(), source.dimensions());
            assert_eq!(normal.dimensions(), shiny.dimensions());
            for (i, (pixel, alt)) in normal.pixels().zip(shiny.pixels()).enumerate() {
                assert_eq!(pixel[3], alt[3], "{species} {side:?} pixel {i}");
                if pixel[3] == 0 {
                    assert_eq!(raw[i], [255; 4], "{species} {side:?} lost ink at {i}");
                    openings += usize::from(!exterior[i]);
                } else {
                    assert_eq!(pixel.0, raw[i], "{species} {side:?} changed ink at {i}");
                    markings += usize::from(exterior[i]);
                }
            }
            if side == PokemonSpriteSide::Front {
                let check = |x, y, alpha| {
                    assert_eq!(normal.get_pixel(x, y)[3], alpha, "{species} ({x}, {y})");
                };
                match name.as_str() {
                    "dewdant" => {
                        check(16, 28, 0);
                        check(22, 49, 0);
                        check(18, 36, 255);
                        check(37, 34, 255);
                    }
                    "midgebit" => {
                        check(22, 43, 0);
                        check(43, 25, 255);
                    }
                    "skeeterex" => {
                        check(24, 39, 0);
                        check(19, 19, 255);
                    }
                    "mosquitan" => {
                        check(22, 43, 0);
                        check(19, 47, 0);
                        check(45, 21, 255);
                    }
                    _ => {}
                }
            }
            let x = views % 30 * 56;
            let y = views / 30 * 56 + 56 - i64::from(normal.height());
            imageops::overlay(&mut board, &normal, x, y);
            views += 1;
        }
    }
    assert_eq!(views, 450);
    assert_eq!(openings, 4022, "enclosed paper must show the scene");
    assert_eq!(markings, 4402, "edge-connected white ink must stay visible");
    if let Some(path) = std::env::var_os("CRYSTAL_PORTRAIT_REVIEW_PNG") {
        board.save(path)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota CRYSTAL_RENDER_TEST_PACK"]
fn every_battle_trainer_preserves_the_portrait_outline_during_entry() -> Result<()> {
    use image::{Rgba, RgbaImage, imageops};

    let path = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").context("trainer pack")?);
    let loaded = read_loaded_verified_compiled_game_pack(&path)?;
    let mut names: Vec<_> = loaded
        .pack()
        .runtime_files()
        .keys()
        .filter_map(|path| path.strip_prefix("gfx/trainers/")?.strip_suffix(".gbcpal"))
        .map(str::to_owned)
        .collect();
    names.sort_unstable();
    let game = CrystalRuntime::from_loaded_compiled_pack(
        &AssetRoot::new(path.parent().context("pack directory")?),
        loaded,
    )?;
    let root = game.materialize_runtime_files()?;
    let mut images = Assets::default();
    let mut cache = RenderedTilesetArt::default();
    let rows = names.len().div_ceil(12) as u32;
    let mut board = RgbaImage::from_pixel(12 * 56, rows * 56, Rgba([68, 122, 149, 255]));
    let mut regional = 0;
    for (index, name) in names.iter().enumerate() {
        let id = format!("battle-trainer:{name}");
        let entry = battle_sliding_intro_art(&mut cache, &root, &mut images, &id)?;
        let frame =
            super::super::northstar_cast::battle_frame(&mut cache, &root, &id, &mut images)?;
        let normal = pixels(&images, &frame);
        let slide = pixels(&images, &entry);
        assert_eq!(normal.dimensions(), (56, 56), "{name}");
        assert_eq!(slide.dimensions(), normal.dimensions(), "{name}");
        assert_eq!(normal.get_pixel(0, 0)[3], 0, "{name} background");
        assert!(normal.pixels().any(|pixel| pixel[3] == 255), "{name}");
        for (pixel, shadow) in normal.pixels().zip(slide.pixels()) {
            assert_eq!(pixel[3], shadow[3], "{name} entry silhouette");
        }
        if name.starts_with("mn_") {
            assert!(
                cache.cast_portraits.contains(&id),
                "unresolved cast member {name}"
            );
            regional += 1;
        }
        let x = index as i64 % 12 * 56;
        let y = index as i64 / 12 * 56;
        imageops::overlay(&mut board, &normal, x, y);
    }
    assert_eq!(names.len() - regional, 67);
    assert!(regional >= 51);
    if let Some(path) = std::env::var_os("CRYSTAL_TRAINER_REVIEW_PNG") {
        board.save(path)?;
    }
    Ok(())
}

#[test]
fn battle_trainer_preserves_authored_alpha_even_at_white_edges() {
    let mut images = Assets::<Image>::default();
    let palette = [[255; 3], [170; 3], [85; 3], [0; 3]];
    let mut source = image::RgbaImage::from_pixel(3, 3, image::Rgba([255; 4]));
    source.get_pixel_mut(1, 1)[3] = 0;
    let frame = upload_palette_portrait(
        "battle-trainer:custom",
        source.clone(),
        &palette,
        &mut images,
    );
    assert_eq!(pixels(&images, &frame), source);
}

#[test]
#[ignore = "requires a four-ink CRYSTAL_RENDER_TEST_PACK and the full-color CRYSTAL_CAST_PACK"]
fn legacy_battle_portraits_match_the_color_cast_through_the_slide() -> Result<()> {
    let root = super::battle_portrait_test_assets();
    let pack = read_loaded_verified_compiled_game_pack(PathBuf::from(
        std::env::var_os("CRYSTAL_CAST_PACK").context("color pack")?,
    ))?;
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    let blackout = load_named_predef_palette(&root, "PREDEFPAL_BLACKOUT")?;
    let mut count = 0;
    for (path, bytes) in pack.pack().runtime_files() {
        let Some(name) = path
            .strip_prefix("gfx/trainers/mn_")
            .and_then(|path| path.strip_suffix(".color.png"))
        else {
            continue;
        };
        if name == "prof_tamarack" {
            continue;
        }
        let stem = name.replace("portrait_city_cyclist_", "city_cyclist_");
        let id = format!("battle-trainer:mn_{stem}");
        ensure!(
            !crate::runtime_asset_exists(root.runtime_assets().join(path)),
            "expected legacy art"
        );
        let mut expected = image::load_from_memory(bytes)?.into_rgba8();
        trainer_portraits::refresh(&format!("mn_{name}"), &mut expected, None);
        let slide = battle_sliding_intro_art(&mut cache, &root, &mut images, &id)?;
        let frame =
            super::super::northstar_cast::battle_frame(&mut cache, &root, &id, &mut images)?;
        ensure!(
            pixels(&images, &frame) == expected,
            "wrong battle art for {id}"
        );
        assert!(cache.cast_portraits.contains(&id));
        for (shadow, actual) in pixels(&images, &slide).pixels().zip(expected.pixels()) {
            assert_eq!(shadow[3], actual[3], "{id}");
            if actual[3] != 0 {
                assert_eq!(shadow.0[..3], blackout[3], "{id}");
            }
        }
        count += 1;
    }
    assert_eq!(count, 50);
    Ok(())
}

#[test]
#[ignore = "requires an external MN_LEAGUE_FAIR_PACK"]
fn elite_four_portraits_and_walking_frames_resolve_from_installed_classes() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("MN_LEAGUE_FAIR_PACK").context("League pack")?);
    let game = CrystalRuntime::from_loaded_compiled_pack(
        &AssetRoot::new(path.parent().context("pack directory")?),
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let root = game.materialize_runtime_files()?;
    let mut images = Assets::<Image>::default();
    for (index, name) in ["FERN", "FLINT", "VEIL", "HALDEN"].iter().enumerate() {
        let number = index + 1;
        let trainer = &game.data().trainers.trainers[&format!("MN_LEAGUE_{number}")];
        ensure!(
            trainer.trainer_class == format!("MN_ELITE_{name}"),
            "League identity"
        );
        let stem = normalize_battle_trainer_sprite_id(&trainer.trainer_class);
        let portrait = load_oak_intro_frame(&root, &format!("battle-trainer:{stem}"), &mut images)?;
        let picture = pixels(&images, &portrait);
        ensure!(picture.dimensions() == (56, 56), "battle portrait size");
        let portrait_path = root
            .runtime_assets()
            .join(format!("gfx/trainers/{stem}.color.png"));
        if crate::runtime_asset_exists(&portrait_path) {
            assert_eq!(
                picture,
                crate::open_runtime_image(&portrait_path)?.into_rgba8()
            );
        } else {
            let palette = load_gbcpal_palette(
                &root
                    .runtime_assets()
                    .join(format!("gfx/trainers/{stem}.gbcpal")),
            )?;
            for rgb in &palette[1..] {
                ensure!(
                    picture
                        .pixels()
                        .any(|p| p.0 == [rgb[0], rgb[1], rgb[2], 255]),
                    "missing visible {name} ink"
                );
            }
        }
        let room_name = format!("MnLeagueRoom{number}");
        let actor = game.data().maps[&room_name]
            .objects
            .iter()
            .find(|actor| actor.script == format!("{room_name}Challenge"))
            .context("League challenger")?;
        let field_id = actor
            .sprite
            .strip_prefix("SPRITE_")
            .context("field sprite")?
            .to_ascii_lowercase();
        ensure!(field_id == stem, "field and battle identity");
        let art = load_sprite_art(&root, &field_id, 0, "day", &mut images)?;
        let mut sheet = image::RgbaImage::new(64, 88);
        image::imageops::replace(&mut sheet, &picture, 4, 0);
        for (x, dir) in [&art.down, &art.up, &art.left, &art.right]
            .iter()
            .enumerate()
        {
            let idle = pixels(&images, &dir.standing);
            let step = pixels(&images, dir.walking.as_ref().context("walking frame")?);
            ensure!(
                idle.dimensions() == (16, 16) && step.dimensions() == (16, 16) && idle != step,
                "distinct {name} walking frames"
            );
            image::imageops::replace(&mut sheet, &idle, 16 * x as i64, 56);
            image::imageops::replace(&mut sheet, &step, 16 * x as i64, 72);
        }
        if let Some(dir) = std::env::var_os("MN_LEAGUE_RENDER_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            sheet.save(dir.join(format!("{stem}.png")))?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CAST_PACK"]
fn northstar_cast_native_portraits_slides_and_all_field_directions() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("color pack")?);
    let loaded = read_loaded_verified_compiled_game_pack(&path)?;
    let names = loaded
        .pack()
        .runtime_files()
        .keys()
        .filter(|k| k.ends_with(".color.png"))
        .cloned()
        .collect::<Vec<_>>();
    let game = CrystalRuntime::from_loaded_compiled_pack(
        &AssetRoot::new(path.parent().context("pack directory")?),
        loaded,
    )?;
    let root = game.materialize_runtime_files()?;
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    let mut counts = (0, 0);
    let blackout = load_named_predef_palette(&root, "PREDEFPAL_BLACKOUT")?;
    for key in names {
        let out = PathBuf::from(env!("OUT_DIR"));
        let mut expected = match key.as_str() {
            "gfx/trainers/mn_prof_tamarack.color.png" => {
                image::open(out.join("trainer-mn_prof_tamarack.png"))?.into_rgba8()
            }
            "gfx/sprites/mn_prof_tamarack.color.png" => {
                image::open(out.join("field-mn_prof_tamarack.png"))?.into_rgba8()
            }
            _ => crate::open_runtime_image(root.runtime_assets().join(&key))?.into_rgba8(),
        };
        let Some(id) = key.strip_suffix(".color.png") else {
            continue;
        };
        if let Some(stem) = id
            .strip_prefix("gfx/trainers/")
            .filter(|s| s.starts_with("mn_"))
        {
            let name = format!("battle-trainer:{stem}");
            trainer_portraits::refresh(stem, &mut expected, None);
            let frame = load_oak_intro_frame(&root, &name, &mut images)?;
            assert_eq!(pixels(&images, &frame), expected, "{name}");
            let slide = battle_sliding_intro_art(&mut cache, &root, &mut images, &name)?;
            let mask = pixels(&images, &slide);
            assert_eq!(mask.dimensions(), (56, 56));
            for (actual, source) in mask.pixels().zip(expected.pixels()) {
                assert_eq!(actual[3], source[3], "{name}");
                if actual[3] != 0 {
                    assert_eq!(&actual.0[..3], &blackout[3], "{name}");
                }
            }
            counts.0 += 1;
        } else if let Some(stem) = id
            .strip_prefix("gfx/sprites/")
            .filter(|s| s.starts_with("mn_"))
        {
            let art = load_sprite_art(&root, stem, 6, "night", &mut images)?;
            for (side, dir) in [&art.down, &art.up, &art.left, &art.right]
                .iter()
                .enumerate()
            {
                for (pose, frame) in [&dir.standing, dir.walking.as_ref().context("walk")?]
                    .iter()
                    .enumerate()
                {
                    let offset = (side.min(2) + pose * 3) as u32 * 16;
                    let mut crop =
                        image::imageops::crop_imm(&expected, 0, offset, 16, 16).to_image();
                    if side == 3 {
                        image::imageops::flip_horizontal_in_place(&mut crop);
                    }
                    assert_eq!(pixels(&images, frame), crop, "{stem} {side} {pose}");
                }
            }
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (51, 51));
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the Winona family home"]
fn mother_matches_the_saved_trainer_across_portraits_and_steps() -> Result<()> {
    use crate::bevy_shell::{
        self as shell, VisibleShellController, northstar_cast::Illustration, northstar_field,
    };
    use bevy::ecs::world::CommandQueue;
    use bevy::prelude::{Commands, Sprite, World};
    use crystal_core::player_appearance::PlayerAppearance;

    let (root, runtime) = super::winona::load();
    let map = "MnWinonaHome1F";
    let mom = runtime.data().maps[map]
        .objects
        .iter()
        .find(|actor| actor.sprite == "SPRITE_MOM")
        .context("Mom at home")?;
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    cache.northstar_windows.active = true;
    let output = std::env::var_os("MN_LEAGUE_RENDER_DIR").map(PathBuf::from);
    let path = super::authored_route_fixture::reached_save_path(&format!(
        "family-{}.crystalsave",
        uuid::Uuid::new_v4()
    ));
    let mut trainer = super::interior_life::fixture(&root, &runtime, map, (8, 4));
    let mut legacy = trainer.shell.shell.presentation_snapshot()?.trainer;
    legacy.player_appearance = None;
    for female in [false, true] {
        legacy.player_gender = if female {
            shell::PLAYER_GENDER_FEMALE
        } else {
            0
        };
        assert_eq!(
            northstar_field::family_skin(&legacy),
            PlayerAppearance::field_lead(female).skin_colors()
        );
    }
    // Reopen the first tone after the last without clearing either art cache.
    for skin in (0..PlayerAppearance::CHOICES[0].len() as u8).chain([0]) {
        let look = PlayerAppearance {
            skin,
            ..Default::default()
        };
        trainer.shell.shell.set_player_appearance(Some(look))?;
        trainer.save(&path)?;
        let mut game =
            VisibleShellController::load_save(root.clone(), runtime.clone(), path.clone(), None)?
                .shell;
        let mut snapshot = game.shell.presentation_snapshot()?;
        assert_eq!(snapshot.trainer.player_appearance, Some(look));
        let bitmap = shell::resolve_visible_object_sprite_asset_id(
            &game.asset_root,
            &mom.sprite,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        let field = shell::northstar_models::field(
            &runtime,
            map,
            mom,
            &mom.sprite,
            &bitmap,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        let design = field.design.context("Mom's regional design")?;
        let art = northstar_field::art(
            &mut cache,
            &game.asset_root,
            &bitmap,
            northstar_field::Look::for_actor(
                Some(design),
                mom,
                map,
                &snapshot.trainer,
            ),
            0,
            "day",
            &mut images,
        )
        .context("Mom's field art")?;
        let front = pixels(&images, &art.views.down.standing);
        let walk = pixels(
            &images,
            art.views.down.walking.as_ref().context("first step")?,
        );
        let step = images
            .get(&art.strides.context("alternate step")?.down)
            .and_then(|img| img.data.as_deref())
            .context("second step")?;
        for pose in [front.as_raw().as_slice(), walk.as_raw().as_slice(), step] {
            assert!(
                pose.as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[..3] == look.swatch(0)),
                "skin {skin}"
            );
        }
        snapshot.ui.text_window_open = true;
        snapshot.ui.text = Some(game.shell.text_snapshot("MnWHomeIntroText")?);
        let pages =
            shell::visible_field_dialog_pages(&snapshot, &game).context("intro dialogue")?;
        game.field_text_reveal = Some(shell::VisibleFieldTextReveal {
            text: pages.join("\u{1e}"),
            page_index: 0,
            visible_chars: pages[0].chars().count(),
            frames_until_next_char: 0,
        });
        cache.selected_window_frame_id = 1;
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        shell::spawn_scene_dialog(
            &mut Commands::new(&mut queue, &world),
            &snapshot,
            &game,
            &mut cache,
            &game.asset_root,
            &mut images,
        )?;
        queue.apply(&mut world);
        let (subject, sprite) = world
            .query::<(&Illustration, &Sprite)>()
            .single(&world)
            .context("single portrait")?;
        assert_eq!(*subject, Illustration::Mom(look.skin_colors()));
        let panel = images
            .get(&sprite.image)
            .and_then(|img| img.data.as_deref())
            .context("Mom's portrait")?;
        let face = 4 * (42 * 160 + 78);
        assert_eq!(
            &panel[face..face + 3],
            &look.skin_colors()[2].to_be_bytes()[1..]
        );
        if let Some(dir) = &output {
            let canvas = super::render_pc_audit_canvas(&mut world, &images, "Mom");
            canvas.save(dir.join(format!("mom-{skin}.png")))?;
            front.save(dir.join(format!("mom-{skin}-field.png")))?;
            let player = image::RgbaImage::from_raw(48, 56, look.portrait().to_vec())
                .context("trainer portrait")?;
            player.save(dir.join(format!("trainer-{skin}.png")))?;
        }
    }
    super::authored_route_fixture::cleanup_reached_save(&path);
    super::authored_route_fixture::cleanup_reached_save(&path.with_extension("crystalsave.bak"));
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_WINONA_TEST_PACK with the native opening dialogue"]
fn opening_dialogue_holds_the_subject_until_the_story_cue() -> Result<()> {
    use crate::bevy_shell::{self as shell, VisibleFieldTextReveal, northstar_cast::Illustration};
    use bevy::ecs::world::CommandQueue;
    use bevy::prelude::{Commands, World};

    let (root, runtime) = super::winona::load();
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt {
        selected_window_frame_id: 1,
        ..Default::default()
    };
    cache.northstar_windows.active = true;
    let lab = "MnWinonaFieldStation";
    for (map, tile, label, before, after) in [
        (
            "MnWinonaHome1F",
            (8, 4),
            "MnWHomeIntroText",
            Illustration::Mom(
                crystal_core::player_appearance::PlayerAppearance::field_lead(false).skin_colors(),
            ),
            Illustration::Memory(0),
        ),
        (
            lab,
            (4, 2),
            "MnOverhaulTamarackIntroText",
            Illustration::Tamarack,
            Illustration::Memory(1),
        ),
        (
            lab,
            (4, 2),
            "MN_W_CHIKORITAText",
            Illustration::Partner("POUCHID"),
            Illustration::Partner("POUCHID"),
        ),
        (
            lab,
            (4, 2),
            "MN_W_CYNDAQUILText",
            Illustration::Partner("KINDLIT"),
            Illustration::Partner("KINDLIT"),
        ),
        (
            lab,
            (4, 2),
            "MN_W_TOTODILEText",
            Illustration::Partner("BIRCHIT"),
            Illustration::Partner("BIRCHIT"),
        ),
    ] {
        let mut shell = super::interior_life::fixture(&root, &runtime, map, tile).shell;
        let mut snapshot = shell.shell.presentation_snapshot()?;
        snapshot.ui.text_window_open = true;
        snapshot.ui.text = Some(shell.shell.text_snapshot(label)?);
        let pages = shell::visible_field_dialog_pages(&snapshot, &shell).context("native text")?;
        let mut changed = false;
        for (page_index, page) in pages.iter().enumerate() {
            changed |= page.contains("boot") || page.contains("Choose") || page.contains("partner");
            let expected = if changed { after } else { before };
            for visible_chars in [0, page.chars().count()] {
                shell.field_text_reveal = Some(VisibleFieldTextReveal {
                    text: pages.join("\u{1e}"),
                    page_index,
                    visible_chars,
                    frames_until_next_char: 0,
                });
                assert_eq!(
                    Illustration::visible(&snapshot, &shell),
                    Some(expected),
                    "{label} {page_index}: {page}"
                );
            }
            let mut world = World::new();
            let mut queue = CommandQueue::default();
            shell::spawn_scene_dialog(
                &mut Commands::new(&mut queue, &world),
                &snapshot,
                &shell,
                &mut cache,
                &shell.asset_root,
                &mut images,
            )?;
            queue.apply(&mut world);
            assert_eq!(
                *world
                    .query::<&Illustration>()
                    .single(&world)
                    .context("one subject")?,
                expected
            );
            let canvas = super::render_pc_audit_canvas(&mut world, &images, label);
            if let Some(dir) = std::env::var_os("MN_LEAGUE_RENDER_DIR") {
                canvas.save(PathBuf::from(dir).join(format!("{label}-{page_index}.png")))?;
            }
        }
        assert!(before == after || changed);
    }
    Ok(())
}

#[cfg(feature = "voxel-view")]
fn check_professor_welcome(
    shell: &super::super::BevyRuntimeShell,
    expected: &image::RgbaImage,
) -> Result<()> {
    use super::super::{
        OAK_INTRO_SPRITE_X, OAK_INTRO_SPRITE_Y, VisibleOakIntroMode,
        empty_visible_oak_intro_sequence, load_oak_intro_screen_frame, oak_intro_sprite_frame,
    };

    let trainer = shell.shell.snapshot()?.trainer;
    let mut intro = empty_visible_oak_intro_sequence(VisibleOakIntroMode::Intro);
    intro.current_sprite = Some("battle-trainer:mn_prof_tamarack".into());
    let root = &shell.asset_root;
    let mut images = Assets::<Image>::default();
    for modeled in [false, true] {
        let mut art = RenderedTilesetArt::default();
        art.portraits.enabled = modeled;
        let screen = load_oak_intro_screen_frame(root, &intro, &trainer, &mut art, &mut images)?;
        let source = oak_intro_sprite_frame(&mut art, root, &intro, &trainer, &mut images)
            .context("Tamarack portrait")?;
        assert_eq!(&pixels(&images, &source), expected);
        let picture = pixels(&images, &screen);
        if modeled {
            let portrait = art.northstar_portrait.context("Tamarack model")?;
            assert_eq!(portrait.id, source.handle.id());
        } else {
            for (x, y, color) in expected.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
                assert_eq!(
                    picture.get_pixel(x + OAK_INTRO_SPRITE_X as u32, y + OAK_INTRO_SPRITE_Y as u32),
                    color
                );
            }
        }
        if let Some(dir) = std::env::var_os("MN_LEAGUE_RENDER_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            let view = if modeled { "3d" } else { "classic" };
            picture.save(dir.join(format!("mn_prof_tamarack_{view}.png")))?;
        }
    }
    Ok(())
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires a Minnesota CRYSTAL_WINONA_TEST_PACK with the river assignment"]
fn tamarack_welcome_station_and_field_match_the_color_cast() -> Result<()> {
    use bevy::ecs::world::CommandQueue;
    use bevy::prelude::{Commands, Sprite, World};

    use crate::bevy_shell::{self as shell, VisibleFieldTextReveal, northstar_cast};

    // Require the exact same authored pixels from the direct loader and the
    // map compositor. A second, generated set of poses would hide this sheet.
    let out = PathBuf::from(env!("OUT_DIR"));
    let portrait = image::open(out.join("trainer-mn_prof_tamarack.png"))?.into_rgba8();
    let poses = image::open(out.join("field-mn_prof_tamarack.png"))?.into_rgba8();
    let stem = "mn_prof_tamarack";
    let (root, runtime) = super::winona::load();
    let mut shell =
        super::interior_life::fixture(&root, &runtime, "MnWinonaFieldStation", (4, 2)).shell;
    check_professor_welcome(&shell, &portrait)?;
    let mut images = Assets::<Image>::default();
    let pack = load_sprite_art(&shell.asset_root, stem, 0, "day", &mut images)?;
    let mut field_cache = RenderedTilesetArt::default();
    let trainer = shell.shell.presentation_snapshot()?.trainer;
    for map in ["MnWinonaFieldStation", "MnGrandMaraisFieldStation"] {
        let professor = runtime.data().maps[map]
            .objects
            .iter()
            .find(|actor| actor.sprite == "SPRITE_MN_PROF_TAMARACK")
            .with_context(|| format!("Tamarack at {map}"))?;
        let field = shell::northstar_models::field(
            &runtime,
            map,
            professor,
            &professor.sprite,
            stem,
            &Default::default(),
            &Default::default(),
        );
        assert_eq!(field.model, stem);
        let art = shell::northstar_field::art(
            &mut field_cache,
            &shell.asset_root,
            stem,
            shell::northstar_field::Look::for_actor(field.design, professor, map, &trainer),
            0,
            "day",
            &mut images,
        )
        .context("Tamarack field art")?;
        for views in [&pack, art.views] {
            for (index, direction) in [&views.down, &views.up, &views.left, &views.right]
                .into_iter()
                .enumerate()
            {
                let walk = direction.walking.as_ref().context("Tamarack walking")?;
                let pose = index.min(2);
                for (row, frame) in [(pose, &direction.standing), (pose + 3, walk)] {
                    let mut crop =
                        image::imageops::crop_imm(&poses, 0, row as u32 * 16, 16, 16).to_image();
                    if index == 3 {
                        image::imageops::flip_horizontal_in_place(&mut crop);
                    }
                    assert_eq!(
                        pixels(&images, frame),
                        crop,
                        "{map} direction {index} pose {row}"
                    );
                }
            }
        }
    }

    // Feed the authored assignment directly to the field compositor without
    // advancing any scripts, issuing inputs, or using a save.
    let mut snapshot = shell.shell.presentation_snapshot()?;
    snapshot.ui.text_window_open = true;
    snapshot.ui.text = Some(shell.shell.text_snapshot("MnOverhaulTamarackIntroText")?);
    let pages = shell::visible_field_dialog_pages(&snapshot, &shell).context("river assignment")?;
    ensure!(pages.len() >= 2, "missing Tamarack follow-up");
    let mut cache = RenderedTilesetArt {
        selected_window_frame_id: 1,
        ..Default::default()
    };
    cache.northstar_windows.active = true;
    for (page_index, page) in pages.iter().enumerate() {
        shell.field_text_reveal = Some(VisibleFieldTextReveal {
            text: pages.join("\u{1e}"),
            page_index,
            visible_chars: page.chars().count(),
            frames_until_next_char: 0,
        });
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        shell::spawn_scene_dialog(
            &mut Commands::new(&mut queue, &world),
            &snapshot,
            &shell,
            &mut cache,
            &shell.asset_root,
            &mut images,
        )?;
        queue.apply(&mut world);
        let (illustration, sprite) = world
            .query::<(&northstar_cast::Illustration, &Sprite)>()
            .single(&world)
            .context("one dialog illustration")?;
        if pages[..=page_index]
            .iter()
            .any(|s| s.contains("Choose") || s.contains("partner"))
            && shell::keepsakes_enabled(&snapshot)
        {
            assert_eq!(*illustration, northstar_cast::Illustration::Memory(1));
        } else {
            assert_eq!(*illustration, northstar_cast::Illustration::Tamarack);
            let image = images
                .get(&sprite.image)
                .context("station portrait pixels")?;
            assert_eq!(image.data.as_ref(), Some(portrait.as_raw()));
        }
        if let Some(dir) = std::env::var_os("MN_LEAGUE_RENDER_DIR") {
            let canvas = super::render_pc_audit_canvas(&mut world, &images, "assignment");
            canvas.save(PathBuf::from(dir).join(format!("tamarack-station-{page_index}.png")))?;
        }
    }
    Ok(())
}

#[cfg(feature = "voxel-view")]
#[test]
#[ignore = "requires CRYSTAL_CAST_PACK"]
fn northstar_cast_native_welcome_and_battle_use_color_in_3d_and_classic() -> Result<()> {
    use bevy::camera::visibility::RenderLayers;
    use bevy::ecs::world::CommandQueue;
    use bevy::prelude::{App, Commands, Rect, Sprite, Transform, Update, Vec3, With};
    use crystal_render_api::{VisualBattleFrame, VisualBattleTrainer};
    use crystal_voxel_view::{BattleViewStatus, VoxelViewSettings, VoxelViewStatus};

    use super::super::{
        BevyShellConfig, BevyShellStart, RenderedViewport, initialize_bevy_runtime_shell,
        northstar_cast, spawn_battle_trainer_marker_columns, sync_immersive_battle_layers,
        sync_immersive_battle_portrait_layout,
    };

    let path = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("color pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let game = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let start = BevyShellStart::Title {
        spawn_identifier: game.title_new_game_spawn_identifier()?,
        save_path: None,
    };
    // Supply the compositor with a read-only shell. Only the two rendering
    // systems below run, with no input, simulation, or save systems.
    let shell = initialize_bevy_runtime_shell(root, game, start, BevyShellConfig::default())?;
    let professor =
        image::open(PathBuf::from(env!("OUT_DIR")).join("trainer-mn_prof_tamarack.png"))?
            .into_rgba8();
    check_professor_welcome(&shell, &professor)?;
    let mut app = App::new();
    let mut queue = CommandQueue::default();
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    let mut frame = VisualBattleFrame::default();
    frame.trainers[1] = Some(VisualBattleTrainer {
        source_id: "mn_elite_fern".into(),
        release_progress: None,
        visible: true,
    });
    spawn_battle_trainer_marker_columns(
        &mut Commands::new(&mut queue, app.world()),
        &mut cache,
        &shell.asset_root,
        &mut images,
        "battle-trainer:mn_elite_fern",
        Vec3::new(64., 288., 3.),
        Some(3),
    )?;
    queue.apply(app.world_mut());
    let mut expected = crate::open_runtime_image(
        shell
            .asset_root
            .runtime_assets()
            .join("gfx/trainers/mn_elite_fern.color.png"),
    )?
    .into_rgba8();
    // The first Cast pack left paper between Fern's plaits and cloak.
    // Check the corrected outline independently of the revision matcher.
    for (x, y) in [
        (23, 9),
        (24, 10),
        (35, 14),
        (36, 14),
        (23, 15),
        (24, 15),
        (20, 16),
    ] {
        expected.put_pixel(x, y, image::Rgba([0; 4]));
    }
    app.insert_resource(shell)
        .insert_resource(frame)
        .init_resource::<BattleViewStatus>()
        .init_resource::<VoxelViewSettings>()
        .init_resource::<VoxelViewStatus>()
        .init_resource::<RenderedViewport>()
        .add_systems(
            Update,
            (
                sync_immersive_battle_layers,
                sync_immersive_battle_portrait_layout,
            ),
        );
    for (active, reverse, modeled) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
        (false, true, false),
    ] {
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = active;
        let mut status = app.world_mut().resource_mut::<BattleViewStatus>();
        status.active = active;
        status.player_on_right = reverse;
        if modeled {
            status.modeled_trainers.push("mn_elite_fern".into());
        }
        app.update();
        let world = app.world_mut();
        let mut query = world.query_filtered::<
            (&Sprite, &Transform, Option<&RenderLayers>),
            With<northstar_cast::Opponent>,
        >();
        let (sprite, transform, layers) = query.single(world)?;
        assert_eq!(layers.is_some(), modeled);
        let direction = if active && reverse { -1. } else { 1. };
        assert_eq!(transform.translation, Vec3::new(112. * direction, 176., 3.));
        assert_eq!(transform.scale.x, direction);
        assert_eq!(sprite.rect, Some(Rect::new(0., 0., 24., 56.)));
        let image = images.get(&sprite.image).context("Fern portrait")?;
        assert_eq!(image.data.as_ref(), Some(expected.as_raw()));
    }
    Ok(())
}
