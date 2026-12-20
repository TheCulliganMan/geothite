use super::super::*;
use super::move_learning_exit::wild_move_reward;

fn at_evolution() -> Result<VisibleShellController> {
    let mut c = wild_move_reward("BIRCHIT", 16, false)?;
    for _ in 0..100 {
        if c.shell.visible_evolution.is_some() {
            return Ok(c);
        }
        let button = if c.shell.move_learn_decision_cursor.is_some()
            || c.shell.move_learn_forget_menu_open
        {
            GameButton::B
        } else {
            GameButton::A
        };
        c.press(button)?;
        c.wait_frames(1)?;
    }
    anyhow::bail!("missing level-16 BIRCHIT evolution");
}

#[test]
#[ignore = "requires isolated Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_evolution_portabeau_can_finish_or_cancel_without_a_real_save() -> Result<()> {
    let mut c = at_evolution()?;
    assert_eq!(
        c.shell.active_music.as_deref(),
        Some(northstar_evolution_cue::ID)
    );
    assert!(
        !c.shell
            .shell
            .session()
            .state()
            .pokedex
            .has_caught("PORTABEAU")
    );
    assert!(northstar_evolution::blocks_save(&c.shell));
    let source = c.shell.battle_evolution_cancellations[0]
        .report
        .cancel_snapshot
        .clone()
        .unwrap();
    capture(&c.shell, "01-birchit")?;
    c.wait_frames(60)?;
    capture(&c.shell, "02-building")?;
    assert!(c.shell.visible_evolution.is_some());
    c.press(GameButton::B)?;
    assert!(c.shell.visible_evolution.is_none());
    assert_eq!(c.snapshot()?.party.slots[0].pokemon, *source);
    assert!(
        !c.shell
            .shell
            .session()
            .state()
            .pokedex
            .has_caught("PORTABEAU")
    );
    assert_ne!(
        c.shell.active_music.as_deref(),
        Some(northstar_evolution_cue::ID)
    );
    assert!(c.shell.battle_messages[0].contains("stopped evolving"));

    let mut c = at_evolution()?;
    assert_eq!(
        c.shell.visible_evolution.as_ref().unwrap().picture(),
        ("BIRCHIT", false)
    );
    c.wait_frames(138)?;
    capture(&c.shell, "03-portabeau")?;
    assert_eq!(
        c.shell.visible_evolution.as_ref().unwrap().picture(),
        ("PORTABEAU", false)
    );
    c.press(GameButton::B)?; // Too late to cancel: the new form has been revealed.
    assert!(c.shell.battle_evolution_cancellations[0].accepted);
    c.wait_frames(44)?;
    assert!(c.shell.visible_evolution.is_none());
    assert!(
        c.shell.battle_messages[0]
            .to_uppercase()
            .contains("EVOLVED INTO PORTABEAU")
    );
    for _ in 0..40 {
        if c.shell.battle_evolution_cancellations.is_empty() {
            break;
        }
        let button = if c.shell.move_learn_decision_cursor.is_some()
            || c.shell.move_learn_forget_menu_open
        {
            GameButton::B
        } else {
            GameButton::A
        };
        c.press(button)?;
    }
    assert_eq!(c.snapshot()?.party.slots[0].pokemon.species.id, "PORTABEAU");
    assert!(
        c.shell
            .shell
            .session()
            .state()
            .pokedex
            .has_caught("PORTABEAU")
    );
    assert!(!northstar_evolution::blocks_save(&c.shell));
    Ok(())
}

// Composite the actual Bevy drawing commands in a sandboxed ECS world; this
// captures the 2D LCD without opening a native window or using anyone's save.
fn capture(shell: &BevyRuntimeShell, name: &str) -> Result<()> {
    use bevy::ecs::world::CommandQueue;
    let mut world = World::new();
    let mut queue = CommandQueue::default();
    let mut images = Assets::<Image>::default();
    northstar_evolution::render(
        &mut Commands::new(&mut queue, &world),
        shell,
        &mut RenderedTilesetArt::default(),
        &mut images,
    )?;
    queue.apply(&mut world);
    let mut query = world.query::<(&Sprite, &Transform)>();
    let mut sprites = query.iter(&world).collect::<Vec<_>>();
    sprites.sort_by(|a, b| a.1.translation.z.total_cmp(&b.1.translation.z));
    assert!(
        sprites.iter().any(
            |(sprite, xform)| xform.translation.z == 7.1 && images.get(&sprite.image).is_some()
        ),
        "evolution uses actual species artwork"
    );
    let Some(dir) = std::env::var_os("CRYSTAL_EVOLUTION_RECEIPTS") else {
        return Ok(());
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir)?;
    let mut frame = image::RgbaImage::new(PLAYFIELD_WIDTH as u32, PLAYFIELD_HEIGHT as u32);
    for (sprite, transform) in sprites {
        let tint = sprite.color.to_srgba();
        let texture = images.get(&sprite.image);
        let size = sprite
            .custom_size
            .or_else(|| texture.map(|i| i.size().as_vec2()))
            .unwrap_or_default();
        let w = size.x.round() as u32;
        let h = size.y.round() as u32;
        if w == 0 || h == 0 {
            continue;
        }
        let pixels = texture.and_then(|image| {
            let size = image.size();
            image::RgbaImage::from_raw(size.x, size.y, image.data.as_ref()?.clone())
        });
        let mut rect = pixels.as_ref().map_or_else(
            || image::RgbaImage::from_pixel(w, h, image::Rgba([255; 4])),
            |pixels| image::imageops::resize(pixels, w, h, image::imageops::FilterType::Nearest),
        );
        for pixel in rect.pixels_mut() {
            for (channel, gain) in pixel
                .0
                .iter_mut()
                .zip([tint.red, tint.green, tint.blue, tint.alpha])
            {
                *channel = (*channel as f32 * gain).round() as u8;
            }
        }
        image::imageops::overlay(
            &mut frame,
            &rect,
            (PLAYFIELD_WIDTH * 0.5 + transform.translation.x - size.x * 0.5).round() as i64,
            (PLAYFIELD_HEIGHT * 0.5 - transform.translation.y - size.y * 0.5).round() as i64,
        );
    }
    frame.save(dir.join(format!("{name}.png")))?;
    Ok(())
}
