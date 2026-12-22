#[test]
fn elms_lab_heal_script_retains_its_authored_machine_animation() {
    assert_heal_machine_placement("ElmsLab", 4, 6, 1, (40.0, 62.0), [42.0, 46.0], 56.0);
}

#[test]
fn pokecenter_heal_animation_follows_the_clamped_room_camera() {
    assert_heal_machine_placement("CherrygrovePokecenter1F", 3, 3, 0, (8.0, 6.0), [10.0, 14.0], 0.0);
}

fn assert_heal_machine_placement(
    map_name: &str, tile_x: i16, tile_y: i16, kind: u8,
    ball: (f32, f32), lamp_x: [f32; 2], lamp_y: f32,
) {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let asset_root = AssetRoot::new(repo_root);
    let runtime = workspace_desktop_runtime(&asset_root);
    let spawn_identifier = runtime
        .title_new_game_spawn_identifier()
        .expect("title new-game spawn");
    let mut runtime_shell = initialize_bevy_runtime_shell(
        asset_root,
        runtime,
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name: map_name.to_string(),
            tile_x,
            tile_y,
        },
        BevyShellConfig::default(),
    )
    .expect("initialize Elm's Lab shell");
    runtime_shell
        .shell
        .add_party_pokemon(
            "CYNDAQUIL",
            5,
            None,
            None,
            "CHRIS",
            1,
            Dv::from_non_hp(10, 10, 10, 10),
        )
        .expect("add starter");
    if runtime_shell.shell.script_events_snapshot().script_ended.is_some() {
        runtime_shell
            .shell
            .take_script_end_state()
            .expect("clear map initialization script end");
    }
    if kind == 1 {
        arm_visible_active_script_cursor(&mut runtime_shell, "ElmsLabHealingMachine_HealParty", 0);

        continue_visible_script_after_prompt(&mut runtime_shell).expect("start Elm heal script");

        let animation = runtime_shell
            .visible_heal_machine
            .as_ref()
            .expect("Elm heal script must retain HealMachineAnim for rendering");
        assert_eq!(animation.kind, 1, "Elm's Lab must use HEALMACHINE_ELMS_LAB");
        assert_eq!(animation.party_count, 1);
        assert_eq!(animation.frame, 0);
        assert_eq!(
            runtime_shell
                .active_script_cursor
                .as_ref()
                .map(|cursor| (cursor.source_script.as_str(), cursor.next_command_index)),
            Some(("ElmsLabHealingMachine_HealParty", 5)),
            "the script must stop at HealMachineAnim until its retained animation completes"
        );
    } else {
        runtime_shell.visible_heal_machine = Some(VisibleHealMachine { kind, party_count: 1, frame: 0 });
    }
    let mut app = integrated_shell_test_app(runtime_shell);
    #[cfg(feature = "fullscreen-scaling")]
    {
        app.world_mut().spawn((Window { resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.0), ..default() }, bevy::window::PrimaryWindow));
        app.add_systems(Startup, setup_fullscreen_scene).add_systems(PostUpdate,
            (sync_fullscreen_scaling, sync_fullscreen_scene_layout, sync_fullscreen_world_layout).chain());
    }
    app.update();
    app.update();
    let (ball_handle, lamp_handle) = {
        let rendered = app.world().resource::<RenderedTilesetArt>();
        (
            rendered
                .heal_machine_ball_cache
                .as_ref()
                .expect("heal-machine ball art must load")[0]
                .handle
                .clone(),
            rendered
                .heal_machine_lamp_cache
                .as_ref()
                .expect("heal-machine lamp art must load")[0]
                .handle
                .clone(),
        )
    };
    let world = app.world_mut();
    let mut sprites = world.query_filtered::<&Sprite, With<FieldCommandMarker>>();
    let rendered_heal_sprites = sprites
        .iter(world)
        .filter(|handle| handle.image == ball_handle || handle.image == lamp_handle)
        .count();
    assert_eq!(
        rendered_heal_sprites, 3,
        "Elm's one-Pokemon heal must render one ball and both machine lamps"
    );
    let mut positioned = world.query_filtered::<(&Sprite, &Transform), With<FieldCommandMarker>>();
    for (handle, transform) in positioned.iter(world) {
        let position = transform.translation.truncate();
        if handle.image == ball_handle {
            let (x, y) = battle_hud_tile_origin(ball.0 / 8.0, ball.1 / 8.0);
            assert_eq!(position, Vec2::new(x, y), "dbsprite x/y and pixel offsets must match the source macro");
        } else if handle.image == lamp_handle {
            let expected = lamp_x.map(|x| { let (x, y) = battle_hud_tile_origin(x / 8.0, lamp_y / 8.0); Vec2::new(x, y) });
            assert!(expected.contains(&position), "lamp offsets must match the source macro");
        }
    }
    #[cfg(feature = "fullscreen-scaling")]
    {
        let world_root = world.query_filtered::<Entity, With<FullscreenWorldRoot>>().single(world).unwrap();
        let mut sprites = world.query_filtered::<(&Sprite, Option<&ChildOf>), With<FieldCommandMarker>>();
        for (handle, parent) in sprites.iter(world) {
            if handle.image == ball_handle || handle.image == lamp_handle {
                assert_eq!(parent.map(ChildOf::parent), Some(world_root),
                    "healing balls and lamps must follow the machine's world scale and position");
            }
        }
    }

}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK with Northstar clinic art"]
fn northstar_clinic_healing_tray() {
    let path = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("clinic pack"));
    let root = AssetRoot::new(path.parent().expect("pack directory"));
    let runtime = workspace_desktop_runtime(&root);
    let clinics = runtime
        .data()
        .maps
        .iter()
        .filter(|(_, room)| room.attributes.tileset_name.starts_with("mn_clinic_"));
    let mut checked = 0;
    for (map, _) in clinics {
        let controller = interior_life::fixture(&root, &runtime, map, (3, 3));
        let mut app = tile_animation_app(controller.shell);
        let mut render = |frame: Option<u16>| {
            let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
            shell.visible_heal_machine = frame.map(|frame| VisibleHealMachine {
                kind: 0,
                party_count: 6,
                frame,
            });
            mark_runtime_presentation_dirty(&mut shell);
            app.update();
            assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
            #[cfg(feature = "voxel-view")]
            {
                use crystal_render_api::{VisualActorId, VisualEffectId, VisualWorldFrame};
                let world = app.world().resource::<VisualWorldFrame>();
                assert!(
                    crystal_voxel_view::native_clinic_healing_supported(world),
                    "{map}"
                );
                let balls = world.actors.iter().filter(|actor| {
                    matches!(
                        actor.id,
                        VisualActorId::Effect(VisualEffectId::HealMachineBall(_))
                    )
                });
                assert_eq!(
                    balls.count(),
                    frame.map_or(0, |n| usize::from(n / 30 + 1).min(6))
                );
            }
            let canvas = app
                .world_mut()
                .resource_scope(|world, images: Mut<Assets<Image>>| {
                    pokemon_overworld_context_canvas_scaled(world, &images, 4)
                });
            if frame.is_none() {
                // The nurse stands on floor behind the desk. Check the final
                // sprite stack as well as the mask used by battle transitions.
                assert!(
                    (48..64).any(|x| canvas.get_pixel(x, 28) != canvas.get_pixel(68, 28)),
                    "{map} nurse must remain visible above the worktop"
                );
                for y in 29..32 {
                    for x in 48..64 {
                        assert_eq!(
                            canvas.get_pixel(x, y),
                            canvas.get_pixel(68, y),
                            "{map} nurse shows through the desk at {x},{y}"
                        );
                    }
                }
                let view = app.world().resource::<RenderedViewport>();
                let (left, top) = view.viewport_origin.expect("clinic viewport");
                let row = (3 - top + CLASSIC_SCROLL_HALO_TILES) as usize;
                for x in 6..10 {
                    let col = (x - left + CLASSIC_SCROLL_HALO_TILES) as usize;
                    let tile = &view.transition_tiles[row * CLASSIC_SCROLL_TILES_X as usize + col];
                    assert_eq!(tile.priority_from_row, Some(0), "{map} counter mask");
                    assert_eq!(tile.indices[..40], [0; 40], "{map} clear above desk");
                    assert!(!tile.indices[40..].contains(&0), "{map} solid worktop");
                }
            }
            if (map == "MnRochesterPokecenter1F"
                || (frame.is_none()
                    && matches!(map.as_str(), "MnElyPokecenter1F" | "MnStCloudPokecenter1F")))
                && let Some(dir) = std::env::var_os("CRYSTAL_HEAL_REVIEW")
            {
                let label = frame.map_or_else(|| "idle".to_string(), |n| n.to_string());
                image::imageops::resize(&canvas, 960, 864, image::imageops::FilterType::Nearest)
                    .save(PathBuf::from(dir).join(format!("{map}-{label}.png")))
                    .expect("review");
            }
            image::imageops::crop_imm(&canvas, 0, 0, 32, 32).to_image()
        };
        let idle = render(None);
        let mut phases = std::collections::HashSet::new();
        for frame in [0, 30, 60, 90, 120, 150, 180, 190, 200] {
            let active = render(Some(frame));
            for (x, y, pixel) in active.enumerate_pixels() {
                let lamp = (11..21).contains(&x) && (3..5).contains(&y);
                let tray = (8..24).contains(&x) && (8..24).contains(&y);
                if !lamp && !tray {
                    assert_eq!(pixel, idle.get_pixel(x, y), "{map} spill at ({x},{y})");
                }
            }
            for slot in 0..6 {
                // At the widest row each ball extends one pixel past both
                // sides of its four-pixel socket. Include the gaps as well.
                let left = 11 + (slot % 2) * 7;
                let y = 10 + (slot / 2) * 5;
                let tray = idle.get_pixel(8, y);
                for x in left - 2..=left + 5 {
                    let pixel = idle.get_pixel(x, y);
                    assert_eq!(
                        pixel != tray,
                        (left..left + 4).contains(&x),
                        "{map} empty socket {slot} at x={x}"
                    );
                    assert_eq!(
                        pixel != active.get_pixel(x, y),
                        slot * 30 <= u32::from(frame) && (left - 1..=left + 4).contains(&x),
                        "{map} ball {slot} at frame {frame}, x={x}"
                    );
                }
            }
            phases.insert(*active.get_pixel(15, 3));
        }
        assert_eq!(phases.len(), 4, "{map} lamp flashes");
        assert_eq!(render(None), idle, "{map} lingering healing effects");
        checked += 1;
    }
    assert_eq!(checked, 19);
}
