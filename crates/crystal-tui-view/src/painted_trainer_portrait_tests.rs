use std::path::PathBuf;

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_bevy::VisibleShellController;
use crystal_core::world::map::Direction;
use crystal_runtime::CrystalRuntime;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

use super::PaintedRenderer;
use crate::{RuntimeTextRenderer, ViewportSize};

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
        let sheet = image::load_from_memory(bytes)?.to_rgba8();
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
                    if color.is_some() {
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
        let pixels = image::load_from_memory(bytes)?.to_rgba8();
        assert_eq!(pixels.dimensions(), (56, 56));
        let area = Rect::new(0, 0, 112, 56);
        let mut buffer = Buffer::empty(area);
        let base = format!("gfx/trainers/mn_{stem}.png");
        painter.portrait_asset(&mut buffer, &base, false, area);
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
    let bytes = files
        .get(&format!("gfx/trainers/{expected}.color.png"))
        .or_else(|| files.get(&path))
        .context("installed portrait")?;
    let expected_pixels = image::load_from_memory(bytes)?.to_rgba8();
    let text = RuntimeTextRenderer::new(ViewportSize {
        width: 20,
        height: 18,
    })
    .render(&snapshot);
    for (columns, rows, touchscreen) in [(80, 40, false), (40, 60, true), (96, 30, true)] {
        let mut painter = PaintedRenderer::from_pack_assets(&files);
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
