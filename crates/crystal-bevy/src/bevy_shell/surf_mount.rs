fn publish_pokemon_dimensions(
    shell: Res<BevyRuntimeShell>,
    mut dimensions: ResMut<crystal_render_api::VisualPokemonDimensions>,
) {
    if !dimensions.meters.is_empty() {
        return;
    }
    dimensions.meters = shell
        .shell
        .runtime()
        .data()
        .pokedex_entries
        .iter()
        .filter_map(|(species, entry)| {
            (entry.species == *species)
                .then(|| pokedex_dimension_meters(entry.height_digits))
                .flatten()
                .map(|meters| (species.clone(), meters))
        })
        .collect();
}

fn visible_surf_actor(snapshot: &RuntimeShellSnapshot) -> Option<(String, Dv)> {
    use crate::core::systems::field_moves::{SURF_ACTOR_DVS_MEMORY, SURF_ACTOR_SPECIES_MEMORY};
    let saved_dvs = snapshot
        .script_events
        .memory
        .get(SURF_ACTOR_DVS_MEMORY)
        .and_then(|value| serde_json::from_str::<Dv>(value).ok());
    if let Some(slot) = snapshot
        .script_events
        .memory
        .get(crate::core::systems::field_moves::SURF_ACTOR_PARTY_MEMORY)
        .and_then(|value| value.parse::<usize>().ok())
        .and_then(|index| snapshot.party.slots.iter().find(|slot| slot.index == index))
        .filter(|slot| Some(slot.pokemon.dvs) == saved_dvs)
    {
        return Some((slot.pokemon.species.id.clone(), slot.pokemon.dvs));
    }
    // Only the retained field-move identity may substitute for the original slot.
    let species = snapshot
        .script_events
        .memory
        .get(SURF_ACTOR_SPECIES_MEMORY)?;
    Some((species.clone(), saved_dvs?))
}

struct SurfMountArt {
    asset_id: String,
    shiny: bool,
    texture: SpriteFrame,
    palette: Option<crystal_render_api::VisualPokemonModelPalette>,
}

fn surf_snapshot(shell: &BevyRuntimeShell) -> Result<Arc<RuntimeShellSnapshot>> {
    if let Some((revision, snapshot)) = shell.cached_snapshot.as_ref()
        && *revision == shell.snapshot_revision
    {
        return Ok(Arc::clone(snapshot));
    }
    Ok(Arc::new(shell.shell.presentation_snapshot()?))
}

fn clear_visible_surf_mount(frame: &mut ResMut<crystal_render_api::VisualWorldFrame>) {
    use crystal_render_api::VisualActorId;
    // Dereferencing ResMut for a write invalidates the renderer's idle
    // frame. On foot, only the first update after dismounting needs one.
    if frame
        .actors
        .iter()
        .any(|actor| actor.id == VisualActorId::SurfMount)
    {
        frame
            .actors
            .retain(|actor| actor.id != VisualActorId::SurfMount);
    }
}

fn publish_surf_mount(
    settings: Res<crystal_voxel_view::VoxelViewSettings>,
    rendered: Res<RenderedViewport>,
    shell: Res<BevyRuntimeShell>,
    mut frame: ResMut<crystal_render_api::VisualWorldFrame>,
    mut images: ResMut<Assets<Image>>,
    mut rider: ResMut<crystal_render_api::VisualSurfRider>,
    mut art: Local<Option<SurfMountArt>>,
) {
    use crystal_render_api::{VisualActor, VisualActorId};
    if !settings.enabled || !frame.active {
        return;
    }
    if !matches!(
        rendered.player_sprite_mode,
        Some(MovementMode::Surf | MovementMode::SurfPika)
    ) {
        clear_visible_surf_mount(&mut frame);
        return;
    }
    let Ok(snapshot) = surf_snapshot(&shell) else {
        clear_visible_surf_mount(&mut frame);
        return;
    };
    let Some((species, dvs)) = visible_surf_actor(&snapshot) else {
        clear_visible_surf_mount(&mut frame);
        return;
    };
    let Some(index) = frame
        .actors
        .iter()
        .position(|a| a.id == VisualActorId::Player)
    else {
        clear_visible_surf_mount(&mut frame);
        return;
    };
    let player = &frame.actors[index];
    let foot = crystal_voxel_view::actor_foot(player);
    let facing = player.facing;
    let asset_id = pokemon_asset_id_for_dvs(&species, dvs);
    prepare_regional_species(&shell.asset_root, &species);
    let shiny = visible_dvs_are_shiny(dvs);
    if art
        .as_ref()
        .is_none_or(|cached| cached.asset_id != asset_id || cached.shiny != shiny)
    {
        let Ok(texture) = load_pokemon_frame(
            &shell.asset_root,
            &asset_id,
            PokemonSpriteSide::Front,
            shiny,
            &mut images,
        ) else {
            clear_visible_surf_mount(&mut frame);
            return;
        };
        let palette = if shiny {
            let (Ok(normal), Ok(appearance)) = (
                load_pokemon_palette(
                    &shell.asset_root,
                    &asset_id,
                    PokemonSpriteSide::Front,
                    false,
                ),
                load_pokemon_palette(&shell.asset_root, &asset_id, PokemonSpriteSide::Front, true),
            ) else {
                clear_visible_surf_mount(&mut frame);
                return;
            };
            Some(crystal_render_api::VisualPokemonModelPalette { normal, appearance })
        } else {
            None
        };
        *art = Some(SurfMountArt {
            asset_id,
            shiny,
            texture,
            palette,
        });
    }
    let art = art.as_ref().expect("loaded the current Surf mount above");
    let size = Vec2::splat(frame.tile_size.y * 2.0);
    let mount = VisualActor {
        id: VisualActorId::SurfMount,
        source_id: Arc::from(format!("species:{species}:icon_monster")),
        model_palette: art.palette,
        texture: art.texture.handle.clone(),
        center: foot + Vec2::Y * size.y * 0.5,
        size,
        flip_x: false,
        above_priority: false,
        facing,
    };
    let female = snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE;
    if rider.female != female {
        rider.female = female;
    }
    if let Some(index) = frame
        .actors
        .iter()
        .position(|a| a.id == VisualActorId::SurfMount)
    {
        if frame.actors[index] != mount {
            frame.actors[index] = mount;
        }
    } else {
        frame.actors.push(mount);
    }
}
