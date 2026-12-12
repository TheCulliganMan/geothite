#[test]
fn surf_rider_mount_uses_the_real_field_move_with_a_non_lead_user() -> Result<()> {
    assert_surf_rider_with_non_lead_user("LAPRAS", "CRYSTAL_SURF_RIDER_QA_SAVE")
}

#[test]
fn surf_rider_mount_supports_goldeen_as_the_actual_surf_user() -> Result<()> {
    assert_surf_rider_with_non_lead_user("GOLDEEN", "CRYSTAL_GOLDEEN_QA_SAVE")
}

fn assert_surf_rider_with_non_lead_user(surf_species: &str, save_env: &str) -> Result<()> {
    use crystal_render_api::{VisualActorId, VisualSurfRider, VisualWorldFrame};
    let root = AssetRoot::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?,
    );
    let runtime = workspace_desktop_runtime(&root);
    let spawn_identifier = runtime.title_new_game_spawn_identifier()?;
    let mut shell = initialize_bevy_runtime_shell(
        root,
        runtime,
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name: "Route44".into(),
            tile_x: 38,
            tile_y: 3,
        },
        BevyShellConfig {
            quick_save_path: None,
            ..default()
        },
    )?;
    let trainer = shell.shell.snapshot()?.trainer;
    for species in ["EEVEE", surf_species] {
        shell.shell.add_party_pokemon(
            species,
            20,
            None,
            None,
            "TEST",
            trainer.player_id,
            Dv::from_non_hp(9, 9, 9, 9),
        )?;
    }
    shell.shell.add_bag_item("HM_SURF", 1)?;
    shell
        .shell
        .use_bag_tmhm_on_party_pokemon("HM_SURF", 1, Some(0))?;
    shell.shell.award_badge(RuntimeBadgeRegion::Johto, 3)?;
    shell
        .shell
        .session_mut()
        .overworld_mut()
        .set_player_facing(Direction::Down);
    mark_runtime_snapshot_dirty(&mut shell);
    settle_visible_shell_smoke_until_idle(&mut shell)?;
    let mut app = menu_render_test_app(shell);
    app.init_resource::<VisualWorldFrame>()
        .init_resource::<VisualSurfRider>()
        .init_resource::<crystal_render_api::VisualPokemonDimensions>()
        .init_resource::<crystal_render_api::BattleLocationFrame>()
        .insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: true,
            ..default()
        });
    install_world_actor_publication(&mut app);
    app.update();
    app.update();
    let frame = app.world().resource::<VisualWorldFrame>();
    assert!(frame.active);
    assert!(
        frame
            .actors
            .iter()
            .any(|actor| actor.id == VisualActorId::Player)
    );
    assert!(
        !frame
            .actors
            .iter()
            .any(|actor| actor.source_id.starts_with("species:EEVEE:")),
        "the party lead stays off the map on foot"
    );
    surf_anchor_mount_through_keyboard(&mut app);
    app.update();
    assert_eq!(
        app.world()
            .resource::<BevyRuntimeShell>()
            .shell
            .session()
            .snapshot()
            .mode,
        if surf_species == "PIKACHU" {
            MovementMode::SurfPika
        } else {
            MovementMode::Surf
        }
    );
    let frame = app.world().resource::<VisualWorldFrame>();
    let mount = frame
        .actors
        .iter()
        .find(|a| a.id == VisualActorId::SurfMount)
        .expect("the field move must publish a mount");
    let mount_source = format!("species:{surf_species}:icon_monster");
    assert_eq!(mount.source_id.as_ref(), mount_source);
    let snapshot = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()?;
    let dex = &snapshot.presentation.pokedex_entries[surf_species];
    assert_eq!(
        app.world()
            .resource::<crystal_render_api::VisualPokemonDimensions>()
            .meters[surf_species],
        pokedex_dimension_meters(dex.height_digits).expect("valid Surf user height")
    );
    assert!(
        !frame
            .actors
            .iter()
            .any(|actor| actor.source_id.starts_with("species:EEVEE:")),
        "only the Surf user joins the rider"
    );
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        if let Some(path) = std::env::var_os(save_env) {
            shell.shell.save(PathBuf::from(path))?;
        }
        shell.shell.swap_party_pokemon(0, 1)?;
        mark_runtime_snapshot_dirty(&mut shell);
    }
    app.update();
    let frame = app.world().resource::<VisualWorldFrame>();
    assert_eq!(
        frame
            .actors
            .iter()
            .find(|a| a.id == VisualActorId::SurfMount)
            .expect("the field move must publish a mount")
            .source_id
            .as_ref(),
        mount_source
    );
    assert_eq!(
        frame
            .actors
            .iter()
            .filter(|a| a.source_id.as_ref() == mount_source)
            .count(),
        1
    );
    // A later party selection or a missing identity cannot select a different
    // mount, retain yesterday's body, or guess the first Pokémon with Surf.
    {
        use crate::core::systems::field_moves::{
            SURF_ACTOR_DVS_MEMORY, SURF_ACTOR_PARTY_MEMORY, SURF_ACTOR_SPECIES_MEMORY,
        };
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        let memory = &mut shell.shell.session_mut().state_mut().script_runtime.memory;
        for key in [
            SURF_ACTOR_DVS_MEMORY,
            SURF_ACTOR_PARTY_MEMORY,
            SURF_ACTOR_SPECIES_MEMORY,
        ] {
            memory.remove(key);
        }
        memory.insert("wCurPartyMon".into(), "0".into());
        mark_runtime_snapshot_dirty(&mut shell);
        let snapshot = shell.shell.snapshot()?;
        assert_eq!(visible_surf_actor(&snapshot), None);
    }
    app.update();
    assert!(
        !app.world()
            .resource::<VisualWorldFrame>()
            .actors
            .iter()
            .any(|actor| actor.id == VisualActorId::SurfMount),
        "stale mounts must be removed"
    );
    Ok(())
}

#[test]
fn surf_mount_keeps_actual_surf_user_after_party_reorder_and_save() -> Result<()> {
    use crystal_render_api::{VisualActorId, VisualSurfRider, VisualWorldFrame};
    let mut app = surf_anchor_app_at_shore();
    app.init_resource::<VisualSurfRider>()
        .insert_resource(crystal_voxel_view::VoxelViewSettings {
            enabled: true,
            ..default()
        })
        .add_systems(Update, publish_surf_mount.after(publish_visual_world_frame));
    surf_anchor_mount_through_keyboard(&mut app);
    app.update();
    let snapshot = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()?;
    let (species, dvs) = visible_surf_actor(&snapshot).expect("retained Surf user");
    let frame = app.world().resource::<VisualWorldFrame>();
    let mount = frame
        .actors
        .iter()
        .find(|a| a.id == VisualActorId::SurfMount)
        .expect("the field move must publish a mount");
    assert_eq!(&*mount.source_id, format!("species:{species}:icon_monster"));
    assert_eq!(
        frame
            .actors
            .iter()
            .filter(|actor| actor.source_id == mount.source_id)
            .count(),
        1
    );
    let player = frame
        .actors
        .iter()
        .find(|a| a.id == VisualActorId::Player)
        .expect("the rider stays visible");
    assert_eq!(
        player.source_id.as_ref(),
        "surf",
        "source battle witness must be preserved"
    );
    assert_eq!(
        crystal_voxel_view::actor_foot(player),
        crystal_voxel_view::actor_foot(mount)
    );
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        let trainer = shell.shell.snapshot()?.trainer;
        shell.shell.add_party_pokemon(
            "PIKACHU",
            10,
            None,
            None,
            "TEST",
            trainer.player_id,
            Dv::from_non_hp(10, 10, 10, 10),
        )?;
        shell.shell.swap_party_pokemon(0, 1)?;
        mark_runtime_snapshot_dirty(&mut shell);
        assert_eq!(
            visible_surf_actor(&shell.shell.snapshot()?),
            Some((species.clone(), dvs))
        );
        let mut evolved = shell.shell.snapshot()?;
        evolved.party.slots[1].pokemon.species.id = "FERALIGATR".into();
        assert_eq!(
            visible_surf_actor(&evolved),
            Some(("FERALIGATR".into(), dvs)),
            "the same Surf user must show its evolved appearance"
        );
        let path = std::env::temp_dir().join(format!(
            "geothite-surf-mount-{}.crystalsave",
            std::process::id()
        ));
        shell.shell.save(&path)?;
        let saved = shell.shell.runtime().load_save(&path)?;
        assert_eq!(
            saved
                .script_runtime
                .memory
                .get(crate::core::systems::field_moves::SURF_ACTOR_SPECIES_MEMORY),
            Some(&species)
        );
        std::fs::remove_file(path)?;
    }
    app.update();
    let frame = app.world().resource::<VisualWorldFrame>();
    assert!(
        !frame
            .actors
            .iter()
            .any(|actor| actor.source_id.starts_with("species:PIKACHU:"))
    );
    assert_eq!(
        frame
            .actors
            .iter()
            .find(|a| a.id == VisualActorId::SurfMount)
            .expect("the field move must publish a mount")
            .source_id
            .as_ref(),
        format!("species:{species}:icon_monster")
    );
    Ok(())
}
