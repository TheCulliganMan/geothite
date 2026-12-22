use super::super::*;
use super::move_learning_exit::named_wild_move_reward;

fn battle_frame(
    c: VisibleShellController,
    label: &str,
    species: &str,
) -> Result<VisibleShellController> {
    let mut app = super::menu_render_test_app(c.shell);
    app.update();
    for _ in 0..200 {
        app.update();
        let shell = app.world().resource::<BevyRuntimeShell>();
        if shell
            .battle_messages
            .front()
            .is_some_and(|line| visible_battle_message_is_complete(shell, line))
        {
            break;
        }
    }
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert_eq!(shell.last_error, None);
    let line = shell.battle_messages.front().expect("evolution narration");
    assert!(visible_battle_message_is_complete(shell, line));
    let mon = &shell
        .battle_message_scene
        .as_ref()
        .expect("retained battle")
        .party
        .slots[0]
        .pokemon;
    assert_eq!(mon.species.id, species);
    assert_eq!(mon.nickname, "Pierre");
    super::save_live_battle_canvas_for_test(app.world_mut(), label);
    if label == "announcement.png" {
        super::press_key_for_runtime_hotkey_app(&mut app, KeyCode::KeyZ);
    }
    let shell = app
        .world_mut()
        .remove_resource::<BevyRuntimeShell>()
        .expect("shell");
    Ok(VisibleShellController { shell })
}

fn at_evolution() -> Result<VisibleShellController> {
    let mut c = named_wild_move_reward("BIRCHIT", 16, false, Some("Pierre"))?;
    for _ in 0..100 {
        if let Some(record) = c.shell.battle_evolution_cancellations.front()
            && c.shell.battle_messages.front() == Some(&record.trigger_message)
            && !c
                .shell
                .battle_level_stats
                .front()
                .is_some_and(|stats| stats.active)
        {
            // Model the live trainer refresh following a move decision.
            let party = c.shell.shell.snapshot()?.party;
            assert_eq!(party.slots[0].pokemon.species.id, "PORTABEAU");
            let scene = c.shell.battle_message_scene.as_mut().expect("victory");
            Arc::make_mut(scene).party = party;
            for queued in &mut c.shell.battle_message_scenes {
                *queued = Arc::clone(scene);
            }
            mark_runtime_snapshot_dirty(&mut c.shell);
            c = battle_frame(c, "announcement.png", "BIRCHIT")?;
            assert!(c.shell.visible_evolution.is_some());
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
        if c.shell.visible_evolution.is_none() {
            c.wait_frames(1)?;
        }
    }
    anyhow::bail!("missing level-16 BIRCHIT evolution");
}

#[test]
#[ignore = "requires isolated Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
fn northstar_evolution_portabeau_can_finish_or_cancel_without_a_real_save() -> Result<()> {
    let mut c = at_evolution()?;
    assert!(c.shell.active_music.is_none());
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
    assert_eq!(source.nickname, "Pierre");
    let reveal = c.shell.visible_evolution.as_ref().unwrap().reveal;
    c.wait_frames(usize::from(reveal - 1))?;
    assert_eq!(c.shell.active_music.as_deref(), Some("MUSIC_EVOLUTION"));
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
    assert_ne!(c.shell.active_music.as_deref(), Some("MUSIC_EVOLUTION"));
    assert!(c.shell.battle_messages[0].contains("stopped evolving"));

    let _ = battle_frame(c, "cancelled.png", "BIRCHIT")?;

    let mut c = at_evolution()?;
    let scene = c.shell.visible_evolution.as_ref().unwrap();
    let (music, reveal, success, end) = (scene.music, scene.reveal, scene.success, scene.end);
    eprintln!(
        "music {music} reveal {reveal} cry {} fanfare {success} end {end}",
        scene.cry
    );
    let theme = c
        .shell
        .shell
        .runtime()
        .audio()
        .require_program(AudioKind::Music, "MUSIC_EVOLUTION")?;
    eprintln!("pack theme {}", theme.cache_key);
    assert_eq!(
        c.shell.visible_evolution.as_ref().unwrap().picture(),
        ("BIRCHIT", false)
    );
    let mut art = RenderedTilesetArt::default();
    let mut images = Assets::<Image>::default();
    let snapshot = c.snapshot()?;
    art.northstar_windows.active = minnesota_map_active(&snapshot);
    art.selected_window_frame_id = textbox_frame_id(snapshot.trainer.options.frame);
    let mut previous = None;
    let mut manifest = String::from("tick,file,species,silhouette\n");
    let dir = std::env::var_os("CRYSTAL_EVOLUTION_RECEIPTS").map(std::path::PathBuf::from);
    if let Some(dir) = &dir {
        std::fs::create_dir_all(dir)?;
    }
    for tick in 0..end {
        let scene = c
            .shell
            .visible_evolution
            .as_ref()
            .context("scene ended early")?;
        if dir.is_some() || previous != Some(scene.visual_phase()) {
            previous = Some(scene.visual_phase());
            if [0, music, reveal - 1, reveal, reveal + 24, success].contains(&tick) {
                let (species, silhouette) = scene.picture();
                let file = format!("frame-{tick:04}.png");
                manifest.push_str(&format!("{tick},{file},{species},{silhouette}\n"));
                let path = dir.as_ref().map(|d| d.join(&file));
                capture(&c.shell, &mut art, &mut images, path)?;
            }
        }
        if tick == reveal {
            assert_eq!(scene.picture(), ("PORTABEAU", false));
            c.press(GameButton::B)?;
            assert!(c.shell.battle_evolution_cancellations[0].accepted);
        } else {
            c.wait_frames(1)?;
        }
    }
    if let Some(dir) = &dir {
        manifest.push_str(&format!("{end},,return,false\n"));
        std::fs::write(dir.join("frames.csv"), manifest)?;
    }
    assert!(c.shell.visible_evolution.is_none());
    assert!(
        c.shell.battle_messages[0]
            .to_uppercase()
            .contains("EVOLVED INTO PORTABEAU")
    );
    c = battle_frame(c, "completed.png", "PORTABEAU")?;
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
    let party = c.snapshot()?.party;
    let evolved = &party.slots[0].pokemon;
    assert_eq!(evolved.species.id, "PORTABEAU");
    assert_eq!(evolved.nickname, "Pierre");
    assert_eq!(evolved.moves, source.moves);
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
fn capture(
    shell: &BevyRuntimeShell,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    path: Option<std::path::PathBuf>,
) -> Result<()> {
    use bevy::ecs::world::CommandQueue;

    let mut world = World::new();
    let mut queue = CommandQueue::default();
    northstar_evolution::render(&mut Commands::new(&mut queue, &world), shell, art, images)?;
    queue.apply(&mut world);
    let mut query = world.query::<(&Sprite, &Transform)>();
    assert!(
        query.iter(&world).any(|(sprite, t)| t.translation.z == 7.1
            && t.translation.x == 0.
            && images.get(&sprite.image).is_some()),
        "evolution uses centered species artwork"
    );
    if let Some(path) = path {
        super::render_pc_audit_canvas_at_scale(&mut world, images, "evolution", 0.25).save(path)?;
    }
    Ok(())
}
