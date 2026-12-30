use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::tamarack_art::Sheet;
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack, trainer_portraits};
use crystal_bevy::VisibleShellController;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;
use image::{ImageFormat, Rgba, RgbaImage};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

use super::PaintedRenderer;
use crate::{RuntimeTextRenderer, ViewportSize};

fn encoded(image: &RgbaImage) -> Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, ImageFormat::Png)?;
    Ok(png.into_inner())
}

// Two terminal columns per pixel let the checks below inspect each ink
// before it is averaged with any neighboring pixels.
fn paint_portrait(path: &str, image: &RgbaImage) -> Result<Buffer> {
    let files = BTreeMap::from([(path.to_owned(), encoded(image)?)]);
    let mut painter = PaintedRenderer::from_pack_assets(&files);
    let side = image.width() as u16;
    let area = Rect::new(0, 0, 2 * side, side);
    let mut buffer = Buffer::empty(area);
    painter.portrait_asset(&mut buffer, path, path.ends_with("/back.png"), area);
    Ok(buffer)
}

#[test]
fn custom_trainer_pixels_and_color_companions_take_priority() -> Result<()> {
    let path = "gfx/trainers/mn_portrait_youngster.png";
    let mut original = RgbaImage::from_pixel(56, 56, Rgba([255; 4]));
    original.put_pixel(10, 10, Rgba([0, 0, 0, 255]));
    let palette = [0x7fff, 0x03e0, 0x001f, 0]
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut files = BTreeMap::from([
        (path.to_owned(), encoded(&original)?),
        ("gfx/trainers/mn_portrait_youngster.gbcpal".into(), palette),
    ]);
    let painter = PaintedRenderer::from_pack_assets(&files);
    let (custom, color) = painter.character_art(path).context("custom trainer")?;
    assert!(!color);
    assert_eq!(custom, original);
    let mut companion = RgbaImage::new(56, 56);
    companion.put_pixel(0, 0, Rgba([255; 4]));
    files.insert(
        "gfx/trainers/mn_portrait_youngster.color.png".into(),
        encoded(&companion)?,
    );
    let painter = PaintedRenderer::from_pack_assets(&files);
    let (custom, color) = painter
        .character_art(path)
        .context("custom color trainer")?;
    assert!(color);
    assert_eq!(custom, companion);
    Ok(())
}

#[test]
fn painted_portraits_preserve_white_details_and_respect_frame_alpha() -> Result<()> {
    for path in [
        "gfx/pokemon/dewdant/front.png",
        "gfx/pokemon/dewdant/back.png",
        "gfx/trainers/mn_portrait_hiker.png",
    ] {
        // A transparent second frame must not disable the first frame's mask.
        let height = if path.ends_with("/front.png") { 10 } else { 5 };
        let mut image = RgbaImage::new(5, height);
        for y in 0..5 {
            for x in 0..5 {
                let white = x == 0 || y == 0 || x == 4 || y == 4 || (x, y) == (2, 2);
                image.put_pixel(x, y, Rgba(if white { [255; 4] } else { [0, 0, 0, 255] }));
            }
        }
        image.put_pixel(2, 0, Rgba([255, 249, 248, 255]));
        let buffer = paint_portrait(path, &image)?;
        assert_eq!(buffer[(0, 0)].symbol(), " ", "{path} exterior");
        assert_eq!(buffer[(4, 0)].fg, Color::Rgb(255, 249, 248), "{path} edge");
        assert_eq!(buffer[(4, 2)].fg, Color::Rgb(255, 255, 255), "{path} eye");

        image.put_pixel(2, 2, Rgba([0; 4]));
        let masked = paint_portrait(path, &image)?;
        assert_eq!(
            masked[(0, 0)].fg,
            Color::Rgb(255, 255, 255),
            "{path} border"
        );
        assert_eq!(masked[(4, 2)].symbol(), " ", "{path} explicit opening");
    }
    Ok(())
}

#[test]
fn painted_portrait_uses_the_side_palette_then_normal_ink_zero() {
    let path = "gfx/pokemon/dewdant/front.png";
    let mut image = RgbaImage::from_pixel(2, 2, Rgba([255, 0, 0, 255]));
    image.put_pixel(0, 0, Rgba([0, 255, 0, 255]));
    let mut mask = |files: &BTreeMap<String, Vec<u8>>| {
        PaintedRenderer::from_pack_assets(files)
            .portrait_background(path, &mut image, false)
            .expect("opaque portrait")
    };
    let mut files = BTreeMap::new();
    files.insert(
        "gfx/pokemon/dewdant/normal.gbcpal".into(),
        vec![31, 0, 0, 0, 0, 0, 0, 0],
    );
    assert_eq!(mask(&files), [false, true, true, true]);
    files.insert(
        "gfx/pokemon/dewdant/front.gbcpal".into(),
        vec![224, 3, 0, 0, 0, 0, 0, 0],
    );
    assert_eq!(mask(&files), [true, false, false, false]);
}

#[test]
fn painted_back_portrait_keeps_cropped_tail_and_open_gaps() -> Result<()> {
    let image = RgbaImage::from_fn(48, 48, |x, y| {
        let tail = (8..18).contains(&x) && y >= 37;
        let gap = x == 25 && y >= 43;
        Rgba(if tail || gap || x == 0 {
            [255; 4]
        } else {
            [0, 0, 0, 255]
        })
    });
    let buffer = paint_portrait("gfx/pokemon/birchit/back.png", &image)?;
    assert_eq!(buffer[(16, 47)].fg, Color::Rgb(255, 255, 255), "tail");
    assert_eq!(buffer[(50, 47)].symbol(), " ", "gap");
    assert_eq!(buffer[(0, 47)].symbol(), " ", "exterior");
    Ok(())
}

#[test]
#[ignore = "requires a Minnesota CRYSTAL_WINONA_TEST_PACK"]
fn painted_tamarack_uses_the_same_field_and_portrait_as_the_graphical_client() -> Result<()> {
    let pack = std::env::var_os("CRYSTAL_WINONA_TEST_PACK").context("Minnesota pack")?;
    let loaded = read_loaded_verified_compiled_game_pack(pack)?;
    let painter = PaintedRenderer::from_pack_assets(loaded.pack().runtime_files());
    for (folder, sheet) in [("sprites", Sheet::Field), ("trainers", Sheet::Portrait)] {
        let path = format!("gfx/{folder}/mn_prof_tamarack.png");
        let (image, color) = painter.character_art(&path).context("Tamarack art")?;
        assert!(color, "{path} must keep its own colors");
        assert_eq!(image.as_raw(), &sheet.pixels(), "{path}");
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_TRAINERS_PACK"]
fn painted_minnesota_field_cast_uses_native_inks_and_mirrors_profiles() -> Result<()> {
    let path = std::env::var_os("CRYSTAL_TRAINERS_PACK").context("trainer pack")?;
    let loaded = read_loaded_verified_compiled_game_pack(path)?;
    let files = loaded.pack().runtime_files();
    let mut painter = PaintedRenderer::from_pack_assets(files);
    let mut checked = 0;
    for (path, palette) in files {
        let Some(stem) = path
            .strip_prefix("gfx/sprites/")
            .and_then(|p| p.strip_suffix(".gbcpal"))
        else {
            continue;
        };
        if !stem.starts_with("mn_") || stem == "mn_canoe_rack" {
            continue;
        }
        let token = format!("SPRITE_{}", stem.to_ascii_uppercase());
        let color = files.get(&format!("gfx/sprites/{stem}.color.png"));
        let bytes = color.unwrap_or_else(|| &files[&format!("gfx/sprites/{stem}.png")]);
        let professor = stem == "mn_prof_tamarack";
        let sheet = if professor {
            image::RgbaImage::from_raw(16, 96, Sheet::Field.pixels()).context("field sheet")?
        } else {
            image::load_from_memory(bytes)?.to_rgba8()
        };
        assert_eq!(sheet.dimensions(), (16, 96));
        for (direction, offset) in [
            (Direction::Down, 0),
            (Direction::Up, 16),
            (Direction::Left, 32),
            (Direction::Right, 32),
        ] {
            let frame = painter
                .actor(&token, direction, true, &[], 0)
                .context("field art")?;
            for (i, actual) in frame.iter().enumerate() {
                let x = i as u32 % 16;
                let x = if direction == Direction::Right {
                    15 - x
                } else {
                    x
                };
                let pixel = sheet.get_pixel(x, offset + i as u32 / 16);
                let expected = (pixel[3] != 0).then(|| {
                    if professor || color.is_some() {
                        return [pixel[0], pixel[1], pixel[2]];
                    }
                    let ink = usize::from(3 - pixel[0] / 85) * 2;
                    let color = u16::from_le_bytes([palette[ink], palette[ink + 1]]);
                    [0, 5, 10].map(|shift| {
                        let v = ((color >> shift) & 31) as u8;
                        (v << 3) | (v >> 2)
                    })
                });
                assert_eq!(*actual, expected, "{stem} {direction:?} pixel {i}");
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 51);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_CAST_PACK"]
fn painted_cast_portraits_preserve_explicit_alpha_and_costume_highlights() -> Result<()> {
    let path = std::env::var_os("CRYSTAL_CAST_PACK").context("color pack")?;
    let loaded = read_loaded_verified_compiled_game_pack(path)?;
    let files = loaded.pack().runtime_files();
    let mut painter = PaintedRenderer::from_pack_assets(files);
    let mut checked = 0;
    for (path, bytes) in files {
        let Some(stem) = path
            .strip_prefix("gfx/trainers/mn_")
            .and_then(|p| p.strip_suffix(".color.png"))
        else {
            continue;
        };
        let pixels = if stem == "prof_tamarack" {
            image::RgbaImage::from_raw(56, 56, Sheet::Portrait.pixels()).context("portrait")?
        } else {
            let mut rgba = image::load_from_memory(bytes)?.into_rgba8();
            trainer_portraits::refresh(&format!("mn_{stem}"), &mut rgba, None);
            rgba
        };
        assert_eq!(pixels.dimensions(), (56, 56));
        let area = Rect::new(0, 0, 112, 56);
        let mut buffer = Buffer::empty(area);
        let base = format!("gfx/trainers/mn_{stem}.png");
        painter.portrait_asset(&mut buffer, &base, false, area);
        // The Cast pack keeps the four-ink bank under every color companion.
        // Decode the original independently of the cached color sprite.
        painter.fixture_files.as_mut().context("local cache")?.remove(path);
        let (revised, color) = painter.character_art(&base).context("indexed cast")?;
        assert!(color, "expected color revision for {stem}");
        assert_eq!(revised, pixels, "indexed portrait for {stem}");
        let sprite = painter.sprites[&(base, false)]
            .as_ref()
            .context("portrait")?;
        assert_eq!(&sprite.pixels, pixels.as_raw(), "{stem}");
        for (x, y, pixel) in pixels.enumerate_pixels() {
            let cell = &buffer[(2 * x as u16, y as u16)];
            assert_eq!(cell.symbol() == " ", pixel[3] == 0, "{stem} ({x}, {y})");
            if pixel[3] != 0 && pixel.0[..3].iter().all(|v| *v >= 65) {
                assert_eq!(cell.fg, Color::Rgb(pixel[0], pixel[1], pixel[2]), "{stem}");
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 51);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_PORTRAIT_TEST_PACK, CRYSTAL_PORTRAIT_TEST_SAVE and CRYSTAL_PORTRAIT_TEST_ID"]
fn painted_trainer_portrait_uses_resolved_pack_pixels_in_desktop_and_mobile_layouts() -> Result<()>
{
    let pack =
        PathBuf::from(std::env::var_os("CRYSTAL_PORTRAIT_TEST_PACK").context("portrait pack")?);
    let save =
        PathBuf::from(std::env::var_os("CRYSTAL_PORTRAIT_TEST_SAVE").context("battle save")?);
    let expected = std::env::var("CRYSTAL_PORTRAIT_TEST_ID")?;
    let loaded = read_loaded_verified_compiled_game_pack(&pack)?;
    let files = loaded.pack().runtime_files().clone();
    let root = AssetRoot::new(pack.parent().context("pack parent")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    let mut controller = VisibleShellController::load_save(root, runtime, save, None)?;
    let mut snapshot = controller.snapshot()?;
    let battle = snapshot.battle.as_mut().context("saved active battle")?;
    assert_eq!(battle.trainer_portrait.as_deref(), Some(expected.as_str()));
    // The save contains authoritative battle state, not an in-flight printer.
    // Stage only the presentation flag; production controller phase ownership
    // is exercised separately by original_npc_controller_talk_battle_turn_and_save.
    battle.trainer_portrait_visible = true;
    let path = format!("gfx/trainers/{expected}.png");
    let companion = files.get(&format!("gfx/trainers/{expected}.color.png"));
    let bytes = companion
        .or_else(|| files.get(&path))
        .context("installed portrait")?;
    let mut expected_pixels = image::load_from_memory(bytes)?.into_rgba8();
    let mut painter = PaintedRenderer::from_pack_assets(&files);
    if companion.is_some() {
        trainer_portraits::refresh(&expected, &mut expected_pixels, None);
    } else if let Some(palette) = painter.character_palette(&path) {
        trainer_portraits::refresh(&expected, &mut expected_pixels, Some(&palette));
    }
    let text = RuntimeTextRenderer::new(ViewportSize {
        width: 20,
        height: 18,
    })
    .render(&snapshot);
    for (columns, rows, touchscreen) in [(80, 40, false), (40, 60, true), (96, 30, true)] {
        let buffer = painter.draw(&snapshot, &text, columns, rows, None, false, touchscreen);
        let sprite = painter
            .sprites
            .get(&(path.clone(), false))
            .and_then(Option::as_ref)
            .context("TUI loaded the exact trainer override")?;
        assert_eq!(sprite.pixels, expected_pixels.as_raw().as_slice());
        assert_eq!((sprite.width, sprite.size), (56, 56));
        assert!(
            !painter
                .sprites
                .keys()
                .any(|(path, _)| path.starts_with("gfx/pokemon/")),
            "trainer introduction must not substitute the enemy Pokemon"
        );
        assert!(
            buffer.content.iter().any(|cell| cell.symbol() != " "
                && matches!(cell.fg, ratatui::style::Color::Rgb(_, _, _)))
        );
        if columns == 40 {
            assert!(
                (5_u16..40).any(|y| (2_u16..20)
                    .any(|x| matches!(buffer[(x, y)].symbol(), "." | ":" | "+" | "#" | "@"))),
                "narrow single-trainer art uses the available left half"
            );
        }
    }
    Ok(())
}
