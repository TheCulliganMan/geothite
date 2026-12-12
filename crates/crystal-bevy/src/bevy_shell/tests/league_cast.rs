//! Read the League cast through the native field and battle renderers without gameplay.
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, Image};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_runtime::CrystalRuntime;

use super::super::{
    RenderedTilesetArt, SpriteFrame, battle_sliding_intro_art, load_gbcpal_palette,
    load_named_predef_palette, load_oak_intro_frame, load_sprite_art,
    normalize_battle_trainer_sprite_id,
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
        let expected = crate::open_runtime_image(root.runtime_assets().join(&key))?.into_rgba8();
        let Some(id) = key.strip_suffix(".color.png") else {
            continue;
        };
        if let Some(stem) = id
            .strip_prefix("gfx/trainers/")
            .filter(|s| s.starts_with("mn_"))
        {
            let name = format!("battle-trainer:{stem}");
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

#[cfg(feature = "voxel-view")]
fn check_professor_welcome(shell: &super::super::BevyRuntimeShell) -> Result<()> {
    use super::super::{
        OAK_INTRO_SPRITE_X, OAK_INTRO_SPRITE_Y, VisibleOakIntroMode,
        empty_visible_oak_intro_sequence, load_oak_intro_screen_frame, oak_intro_sprite_frame,
    };

    let trainer = shell.shell.snapshot()?.trainer;
    let mut intro = empty_visible_oak_intro_sequence(VisibleOakIntroMode::Intro);
    intro.current_sprite = Some("battle-trainer:mn_prof_tamarack".into());
    let root = &shell.asset_root;
    let expected = crate::open_runtime_image(
        root.runtime_assets()
            .join("gfx/trainers/mn_prof_tamarack.color.png"),
    )?
    .into_rgba8();
    let mut images = Assets::<Image>::default();
    for modeled in [false, true] {
        let mut art = RenderedTilesetArt::default();
        art.portraits.enabled = modeled;
        let screen = load_oak_intro_screen_frame(root, &intro, &trainer, &mut art, &mut images)?;
        let source = oak_intro_sprite_frame(&mut art, root, &intro, &trainer, &mut images)
            .context("Tamarack portrait")?;
        assert_eq!(pixels(&images, &source), expected);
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
    check_professor_welcome(&shell)?;
    let mut app = App::new();
    let mut queue = CommandQueue::default();
    let mut images = Assets::<Image>::default();
    let mut cache = RenderedTilesetArt::default();
    let mut frame = VisualBattleFrame::default();
    frame.trainers[1] = Some(VisualBattleTrainer {
        source_id: "mn_elite_fern".into(),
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
    let expected = crate::open_runtime_image(
        shell
            .asset_root
            .runtime_assets()
            .join("gfx/trainers/mn_elite_fern.color.png"),
    )?
    .into_rgba8();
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
