#[cfg(feature = "voxel-view")]
type ConnectedActorParams<'world, 'state> = (
    Option<ResMut<'world, RenderedTilesetArt>>,
    Option<ResMut<'world, Assets<Image>>>,
    Local<'state, connected_actors::History>,
    Query<'world, 'state, &'static party_follower::Companion>,
);

#[cfg(feature = "voxel-view")]
#[path = "battle_field_source.rs"]
mod battle_field_source;

#[cfg(feature = "voxel-view")]
fn install_world_actor_publication(app: &mut App) {
    app.init_resource::<crystal_render_api::VisualBattleFrame>()
        .init_resource::<crystal_render_api::VisualBattleField>()
        .add_systems(
            Update,
            battle_field_source::publish
                .after(publish_visual_world_frame)
                .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
        );
    app.init_resource::<crystal_voxel_view::FieldSightings>().add_systems(
        Update,
        minnesota_field_ink::wildlife::sightings::publish
            .after(publish_visual_world_frame)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    );
    app.init_resource::<crystal_render_api::VisualFieldSpeech>().add_systems(
        Update,
        publish_visual_world_frame
            .after(render_playfield)
            .after(party_follower::draw)
            .after(sync_visible_player_sprite)
            .after(sync_multiplayer_ghosts)
            .after(sync_visible_object_sprites)
            .after(sync_visible_ledge_jump)
            .after(sync_visible_script_jump)
            .after(sync_visible_script_tree_shake)
            .after(sync_visible_stationary_movement_effect)
            .after(apply_visible_battle_screen_offset)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    )
    .add_systems(Update, publish_field_speech.after(publish_visual_world_frame)
        .in_set(crystal_render_api::WorldRenderSet::PresentationExtract))
    .add_systems(
        Update,
        publish_pokemon_dimensions
            .after(publish_visual_world_frame)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    )
    .add_systems(
        Update,
        publish_surf_mount
            .after(publish_pokemon_dimensions)
            .in_set(crystal_render_api::WorldRenderSet::PresentationExtract),
    );
}

// Deliberately omit ambiguous multi-speaker cutscenes and system messages.
#[cfg(feature = "voxel-view")]
fn direct_speech_label(commands: &[crystal_core::systems::script_text::ScriptTextCommand], script: &str, label: &str) -> bool {
    !label.is_empty() && commands.iter().any(|c| c.source_script == script
        && c.command == "jumptextfaceplayer" && c.text_label.as_deref() == Some(label))
}

#[cfg(feature = "voxel-view")]
fn publish_field_speech(
    shell: Res<BevyRuntimeShell>,
    frame: Res<crystal_render_api::VisualWorldFrame>,
    objects: Query<&VisibleObjectSprite, With<ObjectMarker>>,
    mut speech: ResMut<crystal_render_api::VisualFieldSpeech>,
) {
    use crystal_render_api::{VisualActorId, VisualFieldSpeech};
    let next = (|| {
        let (_, snapshot) = shell.cached_snapshot.as_ref()?;
        let map = snapshot.overworld.map_name.as_str();
        if !frame.active || frame.map_id.as_ref() != map || !map.starts_with("Mn")
            || snapshot.battle.is_some() || snapshot.pending_shop.is_some()
            || snapshot.ui.active_pokemon_picture.is_some() || shell.pc_notice.is_some()
            || shell.pokegear_menu_open || shell.pc_hub_session_open
            || visible_pokecenter_pc_text_boundary(&shell).is_some() || snapshot.ui.menu.is_some()
            || snapshot.ui.pending_yes_no.is_some() || shell.pending_name_input.is_some()
            || shell.pending_name_choice.is_some()
        { return None; }
        let room = shell.runtime.data().maps.get(map)?;
        let reveal = shell.field_text_reveal.as_ref()?;
        let pages = visible_field_dialog_pages(snapshot, &shell)?;
        if reveal.text != pages.join("\u{1e}") { return None; }
        let page = pages.get(reveal.page_index)?;
        // A text-only object may have arbitrary scripted pages, but never
        // attribute an explicit different speaker, narration, or item notice.
        let upper = page.trim_start().to_ascii_uppercase();
        if page.trim().is_empty() || page.lines().any(|l| l.contains(':'))
            || ["RECEIVED ", "OBTAINED ", "GOT ", "YOU RECEIVED ", "YOU OBTAINED ",
                "PUT THE ", "YOUR POK", "THE BAG IS", "DOUBLE BATTLE"].iter().any(|p| upper.starts_with(p))
        { return None; }
        let identifier = if let (Some(intro), Some(_)) = (&shell.pending_trainer_intro, &shell.field_notice) {
            if intro.origin_map_name != map || !room.trainer_scripts.contains_key(&intro.source_script) { return None; }
            let mut bound = room.objects.iter().filter(|o| o.script == intro.source_script);
            let object = bound.next()?;
            if bound.next().is_some() { return None; }
            object.object_identifier.as_deref()?
        } else {
            if shell.field_notice.is_some() || !snapshot.ui.text_window_open { return None; }
            let label = &snapshot.ui.text.as_ref()?.label;
            let id = shell.shell.session().state().script_runtime.last_talked_object.as_deref()?;
            let mut bound = room.objects.iter().filter(|o| o.object_identifier.as_deref() == Some(id));
            let object = bound.next()?;
            if bound.next().is_some() || !direct_speech_label(&room.script_text_commands, &object.script, label) { return None; }
            id
        };
        // Resolve the actual published local actor, never a nearby lookalike
        // or a connected-map slot sharing the same numeric index.
        let mut bound = objects.iter().filter(|o| o.object_identifier.as_deref() == Some(identifier));
        let object = bound.next()?;
        if bound.next().is_some() { return None; }
        let id = VisualActorId::Object(u32::try_from(object.object_index).ok()?);
        if !frame.actors.iter().any(|a| a.id == id && a.source_id == object.source_id) { return None; }
        Some(VisualFieldSpeech { map_id: frame.map_id.clone(), speaker: Some(id),
            printing: reveal.visible_chars < page.chars().count() })
    })().unwrap_or_default();
    if *speech != next { *speech = next; }
}

#[cfg(all(test, feature = "voxel-view"))]
#[test]
fn only_direct_faceplayer_text_binds_to_a_dialogue_object() {
    use crystal_core::systems::script_text::ScriptTextCommand;
    let commands = [
        ScriptTextCommand { source_script:"NPC".into(), command:"jumptextfaceplayer".into(), text_label:Some("Greet".into()), command_index:0 },
        ScriptTextCommand { source_script:"NPC".into(), command:"writetext".into(), text_label:Some("Reward".into()), command_index:1 },
        ScriptTextCommand { source_script:"Other".into(), command:"jumptextfaceplayer".into(), text_label:Some("Else".into()), command_index:0 },
    ];
    assert!(direct_speech_label(&commands, "NPC", "Greet"));
    assert!(!direct_speech_label(&commands, "NPC", "Reward"));
    assert!(!direct_speech_label(&commands, "NPC", "Else"));
    assert!(!direct_speech_label(&commands, "NPC", ""));
}

// Stage the result across all extraction exits. An incomplete scene clears
// traversal, while publishing an identical gait keeps Bevy's change tick
// intact so the idle field can skip terrain, camera and actor synchronization.
struct TraversalPublication<'w> {
    live: ResMut<'w, crystal_render_api::VisualPlayerTraversal>,
    next: crystal_render_api::VisualPlayerTraversal,
}

impl Drop for TraversalPublication<'_> {
    fn drop(&mut self) {
        if *self.live != self.next {
            *self.live = self.next.clone();
        }
    }
}

/// Publish the rendered overworld and controller-owned continuous pose as a
/// read-only frame for optional presentation plugins. Extraction runs after
/// `render_playfield`; gameplay movement, collisions, scripts and input ownership
/// remain in the production controller.
fn publish_visual_world_frame(
    mut rendered: ResMut<RenderedViewport>,
    runtime_shell: Res<BevyRuntimeShell>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
    #[cfg(feature = "location-tester")] capture_hold: Option<Res<render_capture::PairedCaptureHold>>,
    map_sprites: Query<
        (&Sprite, &Transform),
        (With<PlayfieldTile>, Without<PlayfieldPriorityTile>),
    >,
    players: Query<
        (

            &Sprite,
            &Transform,
            Option<&PlayerSpriteFrames>,
        ),
        With<PlayerMarker>,
    >,
    multiplayer_ghosts: Query<
        (&MultiplayerGhost,  &Sprite, &Transform),
        Without<PlayerMarker>,
    >,
    grass_rustles: Query<
        ( &Sprite, &Transform),
        (With<GrassRustleMarker>, Without<PlayerMarker>),
    >,
    healing: Query<(&HealMachineWorldSprite,&Sprite,&Transform)>,
    objects: Query<(&VisibleObjectSprite,  &Sprite, &Transform), With<ObjectMarker>>,
    battle_entities: Query<
        (),
        Or<(
            With<BattleBattlerMarker>,
            With<BattleHudMarker>,
            With<BattleCommandMarker>,
            With<FixedBattleCanvasMarker>,
            With<BattleWindowFrameMarker>,
        )>,
    >,
    fullscreen_entities: Query<(), Or<(With<TitleScreenMarker>, With<VisibleIntroSurface>)>>,
    mut published: ResMut<crystal_render_api::VisualWorldFrame>,
    presentation: (
        Option<ResMut<crystal_render_api::VisualWorldLighting>>,
        Option<Res<RuntimeTickTimer>>,
        Option<ResMut<crystal_render_api::VisualPlayerTraversal>>,
        Option<ResMut<crystal_render_api::VisualPlayerAppearance>>,
    ),
    timing: (
        Option<ResMut<crystal_render_api::VisualTileAnimationFrame>>,
        Option<ResMut<crystal_render_api::VisualWorldClock>>,
        Option<ResMut<crystal_render_api::timber::RoomInstruments>>,
        Option<ResMut<crystal_render_api::VisualOutdoorWeather>>,
        Local<Option<u64>>,
        Local<Vec<crystal_render_api::VisualActor>>,
    ),
    #[cfg(feature = "voxel-view")] connected_assets: ConnectedActorParams<'_, '_>,
) {
    // Keep the previously published terrain through the leading edge of the wind.
    if runtime_shell.bell_cut.is_some_and(bell_gust::Cut::covering) {
        return;
    }
    if let Some(result) = rendered.pending_terrace.as_ref().and_then(|job| job.get()).cloned() {
        rendered.visual_terrace_datum = result;
        rendered.pending_terrace = None;
    }
    let (lighting, tick_timer, traversal, appearance) = presentation;
    let design = runtime_shell.shell.session().state().player_appearance;
    if let Some(mut appearance) = appearance {
        let style = design.map(player_field::style);
        if appearance.0 != style {
            appearance.0 = style;
        }
    }
    let (phases, clock, instruments, weather, mut last_animation, mut spare_actors) = timing;
    let state = runtime_shell.shell.session().state();
    let registers = &state.time.registers;
    let minute = u16::from(registers.hours) * 60 + u16::from(registers.minutes);
    if let Some(mut instruments) = instruments {
        let map = rendered.map_name.as_deref().unwrap_or_default();
        let regional = map.starts_with("Mn");
        let has = |flag: &str| regional && state.flags.event_flags.get(flag) == Some(&true);
        let next = crystal_render_api::timber::RoomInstruments {
            minute: regional.then_some(minute),
            harbor_power: has("EVENT_MN_GRAND_MARAIS_SIGNAL"),
            damp_rope: has("EVENT_MN_SURVEY_RESTORED") || has("EVENT_MN_LEAGUE_CHAMPION"),
            mill_repaired: has("EVENT_MN_QT_MILL_TUNED"),
            has_cut: regional
                && runtime_shell
                    .runtime
                    .data()
                    .item("HM_CUT")
                    .is_ok_and(|item| state.bag.has_item(item)),
        };
        if *instruments != next {
            *instruments = next;
        }
    }
    let snow_ground = rendered.map_name.as_deref()
        .filter(|map| map.starts_with("Mn"))
        .map(|_| outdoor_weather_policy::snow_cover(&state.time));
    let canopy = snow_ground.map_or_else(Default::default, |_| {
        let date = state.time.landscape_date();
        crystal_render_api::CanopySeason::at(date.month, date.day)
    });
    if let Some(mut weather) = weather {
        let next = runtime_shell.cached_snapshot.as_ref().filter(|(_, snapshot)| {
            rendered.map_name.as_deref() == Some(snapshot.overworld.map_name.as_str())
        }).map(|(_, snapshot)| {
            let state = runtime_shell.shell.session().state();
            let live = outdoor_precipitation::scene_weather(snapshot, state);
            let front = if snapshot.overworld.map_name.starts_with("Mn")
                && outdoor_precipitation::battle_weather(snapshot, state).is_none()
                && snapshot.maps.iter().find(|m|m.map_name==snapshot.overworld.map_name)
                    .is_some_and(|m|matches!(m.attributes.environment.as_deref()
                        .or_else(||m.metadata.as_ref().map(|v|v.environment.as_str())),
                        Some("TOWN"|"ROUTE"|"FOREST"))) {
                use crystal_core::northstar::weather::Weather as Front;
                use crystal_render_api::VisualSkyFront;
                Some(match outdoor_weather_policy::sky(&snapshot.overworld.map_name,&state.time).weather {
                    Front::Fair => VisualSkyFront::Clear, Front::Rain => VisualSkyFront::Rain,
                    Front::Storm => VisualSkyFront::Storm, Front::Snow => VisualSkyFront::Snow,
                    Front::Mist => VisualSkyFront::Mist, Front::Aurora => VisualSkyFront::Aurora,
                    Front::Wind => VisualSkyFront::Wind, Front::Flurries => VisualSkyFront::Flurries,
                })
            } else {None};
            crystal_render_api::VisualOutdoorWeather {
                canopy,
                intensity: Some(Vec2::new(live.rain, live.snow)),
                front,
                snow_ground,
            }
        });
        if let Some(next) = next {
            if *weather != next { *weather = next; }
        }
    }
    #[cfg(feature = "voxel-view")]
    let _trace = crystal_voxel_view::loading_trace::span("frame.publish_world", || serde_json::json!({"map": rendered.map_name.as_deref()}));
    if let Some(mut lighting) = lighting {
        if *lighting != rendered.visual_lighting {
            *lighting = rendered.visual_lighting;
        }
    }
    if let Some(mut clock) = clock {
        let next_clock = if rendered.visual_clock_enabled {
            runtime_shell.cached_snapshot.as_ref()
                .filter(|(_, snapshot)| {
                    rendered.map_name.as_deref() == Some(snapshot.overworld.map_name.as_str())
                })
                .map(|_| {
                    // RTC ticks can leave the retained presentation snapshot
                    // unchanged. Read the live authoritative clock so idle
                    // lighting still progresses without a terrain rebuild.
                    crystal_render_api::VisualWorldClock {
                        minute_of_day: Some(minute),
                        second_of_minute: registers.seconds,
                    }
                })
                // A warp can commit before its destination is rendered.
                // Keep the retained field's light until that render succeeds.
                .unwrap_or(*clock)
        } else {
            Default::default()
        };
        if *clock != next_clock {
            *clock = next_clock;
        }
    }
    let mut traversal = traversal.map(|live| TraversalPublication {
        next: crystal_render_api::VisualPlayerTraversal {
            map_id: Arc::clone(&live.map_id),
            gait: None,
            step: None,
        },
        live,
    });

    // When a player chooses classic 2D mode, do not
    // enumerate, sort, and clone every visible actor for an optional renderer
    // the player has not selected. Tests that exercise extraction in
    // isolation intentionally omit the settings resource.
    #[cfg(feature = "voxel-view")]
    {
        // A frozen passive pair still compares the same source actors while
        // showing 2D. Rendering remains disabled; only this read-only extraction
        // stays live so the normal disabled-frame clear cannot fake state drift.
        #[cfg(feature = "location-tester")]
        let paired_hold = capture_hold.as_ref().is_some_and(|hold| hold.frozen);
        #[cfg(not(feature = "location-tester"))]
        let paired_hold = false;
        if settings.as_ref().is_some_and(|settings| !settings.enabled) && !paired_hold {
            clear_published_visual_world(&mut published);
            return;
        }
    }

    // These short effects are still authored in classic screen coordinates.
    // Keep the last complete optional-renderer frame underneath them instead
    // of clearing it. Ledge traversal publishes its endpoints and lift
    // separately. In Minnesota the posed rod and float read the cast beat
    // from the transient sprite, with this retained field under the line.
    // Pack hides the world before USE. If fishing starts from that inactive
    // publication, there is no complete frame to retain yet. Extract the actual
    // restored field once, subject to every ordinary entity/texture/grid check
    // below. This is display recovery only; it never supplies battle anchors.
    let restore_fishing_field = !published.active
        && runtime_shell.visible_fishing_animation.is_some()
        && runtime_shell.field_notice_scene.as_ref().is_some_and(|scene| {
            scene.battle.is_none()
                && rendered.map_name.as_deref() == Some(scene.overworld.map_name.as_str())
                && rendered.tile == Some(scene.overworld.tile)
                && rendered.player_sprite_facing == Some(scene.overworld.facing)
                && rendered.player_sprite_mode == Some(scene.overworld.mode)
        });
    // The North Star bicycle and its rider share the published ledge
    // trajectory. Continue publishing the camera and other actors too.
    let hold_bike = runtime_shell.visible_ledge_jump.is_some()
        && rendered.player_sprite_mode == Some(MovementMode::Bike)
        && !rendered.map_name.as_deref().is_some_and(|map| map.starts_with("Mn"));
    if (!voxel_spatial_effects_supported(&runtime_shell) || hold_bike) && !restore_fishing_field {
        return;
    }

    // A walking or Surf encounter commits core battle state before its original walk
    // lands. Keep extracting that genuinely rendered field so a moving
    // pre-step witness can observe the committed walk on the next update.
    // This exception belongs only to the current bound encounter and ends
    // when the existing transition replaces the map; all scene guards below
    // still apply.
    let step_field_visible = runtime_shell.battle_origin.bound_walking.as_ref()
        .map(|bound| &bound.origin)
        .or_else(|| runtime_shell.battle_origin.bound_surf.as_ref().map(|bound| &bound.origin))
        .is_some_and(|bound_origin| {
            runtime_shell.battle_origin.published()
                .is_some_and(|origin| Arc::ptr_eq(origin, bound_origin))
        })
        && (matches!(runtime_shell.pending_overworld_step_boundary,
            Some(PendingOverworldStepBoundary::WildBattle))
            || runtime_shell.visible_battle_transition
                .is_some_and(|transition| transition.frame < 3));
    // The selected 3D field owns the source flash/wipe. Continue extracting
    // its authenticated source actors so the final movement pose settles;
    // battle canvas entities must not clear that field during the transition.
    #[cfg(feature = "voxel-view")]
    let retain_entry = settings.as_ref().is_some_and(|settings| settings.enabled) || {
        #[cfg(feature = "location-tester")]
        { capture_hold.as_ref().is_some_and(|hold| hold.frozen) }
        #[cfg(not(feature = "location-tester"))]
        { false }
    };
    #[cfg(feature = "voxel-view")]
    let entry_field = retain_entry && published.active && runtime_shell.visible_battle_transition.is_some();
    #[cfg(not(feature = "voxel-view"))]
    let entry_field = false;
    let battle_covers_field = (runtime_shell.battle_lcd_animation_active && !step_field_visible && !entry_field)
        || (!entry_field && battle_entities.iter().next().is_some());
    if rendered.title_active
        // The naming screen is committed through Commands later in the classic
        // render pass. Check its live state too: waiting for the presenter
        // entity to exist leaves one frame in which an optional world renderer
        // can draw the overworld over the naming LCD.
        || naming_screen_blocks_world_presentation(runtime_shell.pending_name_input.as_ref())
        // The show owns the full playfield in either view. Never prepare the
        // fairgrounds behind the handheld panel or the arena camera.
        || runtime_shell.show.is_some()
        || runtime_shell.pending_mail_input.is_some()
        || runtime_shell.pending_mail_read.is_some()
        || battle_covers_field
        || fullscreen_entities.iter().next().is_some()
        || rendered.map_name.is_none()
        || rendered.visual_tiles_revision.is_none()
    {
        // Keep only the grid, never actors, camera state or a visible frame.
        // A later source rebuild discards it before the next publication.
        #[cfg(all(feature = "voxel-view", not(target_arch = "wasm32")))]
        if battle_covers_field
            && published.active
            && !published.is_changed()
            && published.map_id.starts_with("Mn")
            && rendered.map_name.as_deref() == Some(published.map_id.as_ref())
            && rendered.visual_world_texture.as_ref() == Some(&published.map_texture)
            && rendered.visual_tiles_revision == Some(published.terrain_revision)
            && rendered.visual_world_grid_origin == published.grid_origin
            && rendered.visual_world_grid_size == published.grid_size
            && rendered.visual_tiles.len() == published.tiles.len()
        {
            rendered.covered_visual_tiles = std::mem::take(&mut published.tiles);
        }
        clear_published_visual_world(&mut published);
        return;
    }

    #[cfg(feature = "voxel-view")]
    let mut covered = if rendered.covered_visual_tiles.is_empty() {
        Vec::new()
    } else {
        std::mem::take(&mut rendered.covered_visual_tiles)
    };
    let (Some(map_id), Some(terrain_revision), Some(map_texture)) = (
        rendered.map_name.as_deref(),
        rendered.visual_tiles_revision,
        rendered.map_texture.as_ref(),
    ) else {
        clear_published_visual_world(&mut published);
        return;
    };
    let Some((_, map_transform)) = map_sprites
        .iter()
        .find(|(sprite, _)| sprite.image.id() == map_texture.id())
    else {
        clear_published_visual_world(&mut published);
        return;
    };
    let center = map_transform.translation.truncate();
    if !center.is_finite() {
        clear_published_visual_world(&mut published);
        return;
    }
    #[cfg(feature = "voxel-view")]
    let (published_map_texture, published_grid_size, grid_origin) = {
        let Some(texture) = rendered.visual_world_texture.as_ref() else {
            clear_published_visual_world(&mut published);
            return;
        };
        (texture.clone(), rendered.visual_world_grid_size, rendered.visual_world_grid_origin)
    };
    #[cfg(not(feature = "voxel-view"))]
    let (published_map_texture, published_grid_size, grid_origin) = (
        map_texture.clone(),
        UVec2::new(VISUAL_WORLD_TILES_X as u32, VISUAL_WORLD_TILES_Y as u32),
        {
            let (x,y)=rendered.viewport_origin.expect("validated viewport origin");
            IVec2::new(i32::from(x),i32::from(y))
                -(IVec2::new(VISUAL_WORLD_TILES_X as i32,VISUAL_WORLD_TILES_Y as i32)
                    -IVec2::new(VIEWPORT_TILES_X as i32,VIEWPORT_TILES_Y as i32))/2
        },
    );
    #[cfg(feature = "voxel-view")]
    let center = {
        let (x,y)=rendered.viewport_origin.expect("validated viewport origin");
        let source_center=grid_origin.as_vec2()+published_grid_size.as_vec2()*0.5;
        let viewport_center=Vec2::new(x as f32,y as f32)
            +Vec2::new(VIEWPORT_TILES_X as f32,VIEWPORT_TILES_Y as f32)*0.5;
        center+(source_center-viewport_center)*Vec2::new(TILE_SIZE,-TILE_SIZE)
    };

    // Keep actors and traversal endpoints in the same anchored map space.
    let anchored_center = grid_origin.as_vec2() * Vec2::new(TILE_SIZE, -TILE_SIZE);
    let view_center = anchored_center - center;
    let subframe = tick_timer.as_ref().map_or(0., |timer| timer.presentation_subframe());
    let free_motion = rendered.tile.map_or(Vec2::ZERO, |tile| {
        runtime_shell.natural_movement.presented_displacement(map_id, tile, tick_timer.as_deref())
    });
    let jump = runtime_shell.visible_ledge_jump;
    // The LCD jump uses integer ticks. Only undo its camera scroll here.
    // The atlas can be padded asymmetrically to align metatiles, and
    // view_center already applies that offset to every actor.
    let jump_scroll = if jump.is_some() {
        map_transform.translation.truncate()
            - visible_overworld_camera_offset(&rendered, &runtime_shell, 0.0)
    } else {
        Vec2::ZERO
    };
    // Reuse the previous allocation without borrowing or dirtying the live
    // roster. Incomplete scene transitions can still abort publication.
    let mut actors = std::mem::take(&mut *spare_actors);
    actors.reserve(published.actors.len());
    let mut player_iter = players.iter();
    if let Some((sprite, transform, _frames)) = player_iter.next() {
        let texture = &sprite.image;
        // A second player sprite is an incomplete deferred scene transition,
        // not a valid immutable frame to hand to a renderer mod.
        if player_iter.next().is_some() {
            clear_published_visual_world(&mut published);
            return;
        }
        #[cfg(feature = "voxel-view")]
        let (texture, flip_x) = {
            let Some(frames) = _frames else {
                clear_published_visual_world(&mut published);
                return;
            };
            let facing = match rendered.player_sprite_facing.unwrap_or(Direction::Down) {
                Direction::Down => 0,
                Direction::Left => 1,
                Direction::Up => 2,
                Direction::Right => 3,
            };
            let orbit = settings
                .as_ref()
                .map_or(0.0, |settings| settings.camera.rotation_step);
            let side = (facing + (orbit / 2.0).round().rem_euclid(4.0) as usize) % 4;
            let Some((standing, walking)) = frames.directional_frames.get(side) else {
                clear_published_visual_world(&mut published);
                return;
            };
            let action = frames.is_action_frame(texture);
            let flip_x =
                action && side.is_multiple_of(2) && runtime_shell.player_walk_mirror_stride;
            player_field::stride(
                if action { walking } else { standing },
                flip_x,
                frames.strides.as_ref(),
                [Direction::Down, Direction::Left, Direction::Up, Direction::Right][side],
            )
        };
        let Some(mut actor) = visual_actor(
            crystal_render_api::VisualActorId::Player,
            _frames
                .map(|frames| northstar_models::player_actor(&runtime_shell.runtime, &frames.source_id))
                .unwrap_or_else(|| Arc::from("player")),
            texture,
            sprite,
            transform,
            false,
        ) else {
            clear_published_visual_world(&mut published);
            return;
        };
        #[cfg(feature = "voxel-view")]
        {
            actor.flip_x = flip_x;
        }
        actor.facing = Some(visual_facing(
            rendered.player_sprite_facing.unwrap_or(Direction::Down),
        ));
        // Strip source LCD lift from the ground coordinate before pitching it
        // into 3D. Height is rendered independently from map displacement.
        actor.center.y -= visible_ledge_jump_y_offset(runtime_shell.visible_ledge_jump);
        actor.center += jump_scroll + jump.map_or(Vec2::ZERO, |step| step.ground_offset(subframe));
        if let Some(publication) = traversal.as_mut() {
            let traversal = &mut publication.next;
            if traversal.map_id.as_ref() != map_id {
                traversal.map_id = Arc::from(map_id);
            }
            let from = jump.map(|jump| jump.from).or(runtime_shell.player_walk_from);
            let to = jump.map(|jump| jump.to).or(rendered.tile);
            let (remaining, total) = jump.map_or(
                (runtime_shell.player_walk_frame_ticks, runtime_shell.player_walk_total_ticks),
                |jump| (16_u8.saturating_sub(jump.frame), 16),
            );
            if jump.is_none() {
                use crystal_render_api::VisualGroundGait;

                traversal.gait = if remaining > 0 {
                    Some(if total < WALK_FRAME_HOLD_TICKS {
                        VisualGroundGait::Running
                    } else {
                        VisualGroundGait::Walking
                    })
                } else {
                    let gait = rendered.tile.and_then(|tile| {
                        runtime_shell.natural_movement.gait(map_id, tile)
                    });
                    Some(gait.unwrap_or(VisualGroundGait::Standing))
                };
            }
            if let (Some(from), Some(to)) = (from, to) {
                if remaining > 0 {
                    let progress = jump.map_or_else(
                        || visible_movement_progress_with_subframe(remaining, total, subframe),
                        |jump| jump.progress(subframe),
                    );
                    let delta = Vec2::new(f32::from(to.x - from.x), -f32::from(to.y - from.y))
                        * (TILE_SIZE * f32::from(RENDER_TILES_PER_RUNTIME_TILE))
                        - jump.map_or(Vec2::ZERO, |step| step.departure);
                    let foot = actor.center - Vec2::Y * actor.size.y * 0.5;
                    traversal.step = Some(crystal_render_api::VisualTraversalStep {
                        from: foot - delta * progress + view_center,
                        to: foot + delta * (1.0 - progress) + view_center,
                        progress,
                        ledge_jump: jump.is_some(),
                    });
                }
            }
        }
        if let Some(tile) = rendered.tile {
            actor.center += free_motion;
            if let Some(facing) = runtime_shell.natural_movement.facing(map_id, tile) { actor.facing = Some(facing); }
        }
        actors.push(actor);
    }

    let mut visible_ghosts = multiplayer_ghosts.iter().collect::<Vec<_>>();
    visible_ghosts.sort_by(|left, right| left.0.user_id.cmp(&right.0.user_id));
    for (ghost, sprite, transform) in visible_ghosts {
        let texture = &sprite.image;
        let Some(mut actor) = visual_actor(
            crystal_render_api::VisualActorId::RemotePlayer(remote_player_visual_id(
                &ghost.user_id,
            )),
            northstar_models::player_actor(&runtime_shell.runtime, &ghost.source_id),
            texture,
            sprite,
            transform,
            false,
        ) else {
            clear_published_visual_world(&mut published);
            return;
        };
        actor.facing = Some(visual_facing(ghost.facing));
        if visual_actor_intersects_grid(&actor, center, published_grid_size) {
            actors.push(actor);
        }
    }

    // ECS query order is not a presentation contract.  Publish objects in
    // stable ASM/object-slot order so renderer caches receive deterministic
    // input even when Bevy archetypes move.
    let mut visible_objects = objects.iter().collect::<Vec<_>>();
    visible_objects.sort_by_key(|(object, _, _)| object.object_index);
    if visible_objects
        .windows(2)
        .any(|pair| pair[0].0.object_index == pair[1].0.object_index)
    {
        clear_published_visual_world(&mut published);
        return;
    }
    for (object, sprite, transform) in visible_objects {
        let texture = &sprite.image;
        let Ok(object_index) = u32::try_from(object.object_index) else {
            clear_published_visual_world(&mut published);
            return;
        };
        #[cfg(feature = "voxel-view")]
        let (texture, flip_x) = {
            let facing = match object.world_facing {
                Direction::Down => 0,
                Direction::Left => 1,
                Direction::Up => 2,
                Direction::Right => 3,
            };
            let orbit = settings
                .as_ref()
                .map_or(0.0, |settings| settings.camera.rotation_step);
            let side = (facing + (orbit / 2.0).round().rem_euclid(4.0) as usize) % 4;
            let Some((standing, walking, second)) = object.directional_frames.get(side) else {
                clear_published_visual_world(&mut published);
                return;
            };
            let action = object
                .walking
                .as_ref()
                .is_some_and(|walking| walking == texture)
                || object.strides.as_ref().is_some_and(|steps| steps.contains(texture));
            // Read the current stride, not a value retained when this entity
            // was last reconciled: animation can advance without a map redraw.
            let phase = object.object_identifier.as_ref().and_then(|id| {
                (runtime_shell.object_walk_from.contains_key(id)
                    || runtime_shell
                        .trainer_walk_from
                        .as_ref()
                        .is_some_and(|(walking, _)| walking == id))
                .then(|| {
                    runtime_shell
                        .object_walk_phases
                        .get(id)
                        .copied()
                        .unwrap_or(1)
                })
            });
            let native_gait = object.alternate_walking.is_some();
            let native_second = object.alternate_walking.as_ref().is_some_and(|frame| frame == texture);
            let flip_x = !native_gait && action
                && side.is_multiple_of(2)
                && phase.map_or(
                    !runtime_shell.object_walk_stride,
                    object_walk_uses_mirrored_action_frame,
                );
            player_field::stride(
                if native_second {
                    second.as_ref().unwrap_or(standing)
                } else if action {
                    walking.as_ref().unwrap_or(standing)
                } else {
                    standing
                },
                flip_x,
                object.strides.as_ref(),
                [Direction::Down, Direction::Left, Direction::Up, Direction::Right][side],
            )
        };
        let Some(mut actor) = visual_actor(
            crystal_render_api::VisualActorId::Object(object_index),
            object.source_id.clone(),
            texture,
            sprite,
            transform,
            object.above_priority,
        ) else {
            clear_published_visual_world(&mut published);
            return;
        };
        #[cfg(feature = "voxel-view")]
        {
            actor.flip_x = flip_x;
        }
        actor.facing = Some(visual_facing(object.world_facing));
        actor.model_palette = object.model_palette;
        if visual_actor_intersects_grid(&actor, center, published_grid_size) {
            actors.push(actor);
        }
    }

    #[cfg(feature = "voxel-view")]
    if let Ok(companion) = connected_assets.3.single() {
        let mut actor = companion.actor.clone();
        actor.center += jump_scroll;
        actors.push(actor);
    }

    let mut rustle_iter = grass_rustles.iter();
    if let Some((sprite, transform)) = rustle_iter.next() {
        let texture = &sprite.image;
        if rustle_iter.next().is_some() {
            clear_published_visual_world(&mut published);
            return;
        }
        let Some(effect) = visual_actor(
            crystal_render_api::VisualActorId::Effect(
                crystal_render_api::VisualEffectId::GrassRustle,
            ),
            Arc::from("effect_grass_rustle"),
            texture,
            sprite,
            transform,
            true,
        ) else {
            clear_published_visual_world(&mut published);
            return;
        };
        if visual_actor_intersects_grid(&effect, center, published_grid_size) {
            actors.push(effect);
        }
    }

    #[cfg(feature="voxel-view")]
    if map_id == "HallOfFame" || crystal_voxel_view::native_clinic_healing_map(map_id) {
        for (marker,sprite,transform) in &healing {
            let source=match marker.0 {
                crystal_render_api::VisualEffectId::HealMachineBall(_)=>"effect_heal_ball",
                crystal_render_api::VisualEffectId::HealMachineLamp(_)=>"effect_heal_lamp",
                _=>continue,
            };
            if let Some(effect)=visual_actor(crystal_render_api::VisualActorId::Effect(marker.0),
                Arc::from(source),&sprite.image,sprite,transform,false) {
                actors.push(effect);
            }
        }
    }

    let terrain_unchanged = published.active
        && published.canopy_stage == canopy.stage
        && published.snow_ground == snow_ground
        && published.source_regions == rendered.visual_source_regions
        && published.map_id.as_ref() == map_id
        && published.source_map_size_core_tiles == rendered.source_map_size_core_tiles
        && published.jump_ledges == rendered.visual_jump_ledges
        && published.terrain_revision == terrain_revision
        && published.map_texture == published_map_texture
        && published.viewport_size == Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT)
        && published.tile_size == Vec2::splat(TILE_SIZE)
        && published.grid_size == published_grid_size
        && published.grid_origin == grid_origin
        && published.pending_terrace.is_some() == rendered.pending_terrace.is_some()
        && same_visual_terrace(
            published.terrace_datum.as_ref(),
            rendered.visual_terrace_datum.as_ref(),
        );
    if let Some(mut phases) = phases
        && (!terrain_unchanged
            || phases.is_changed()
            || *last_animation != Some(rendered.visual_animation_revision))
    {
        #[cfg(feature = "voxel-view")]
        let _trace = crystal_voxel_view::loading_trace::span("frame.publish_phases", || serde_json::json!({}));
        let animated = || {
            rendered
                .visual_animation_indices
                .iter()
                .map(|&index| &rendered.visual_tiles[index])
        };
        // Only an uninterrupted publication on the same grid can update
        // texture handles in place. Keep external writers on the full path.
        #[cfg(feature = "voxel-view")]
        let patched = terrain_unchanged
            && !phases.is_changed()
            && phases.map_id.as_ref() == map_id
            && phases.grid_origin == grid_origin
            && last_animation.is_some_and(|old| old.wrapping_add(1) == rendered.visual_animation_revision)
            && rendered.visual_animation_groups.as_ref().is_some_and(|groups| {
                groups.patch(
                    *last_animation,
                    &rendered.visual_tiles,
                    &rendered.visual_animation_indices,
                    &mut phases.bypass_change_detection().tiles,
                )
            });
        #[cfg(not(feature = "voxel-view"))]
        let patched = false;
        if patched {
            phases.set_changed();
        } else if phases.map_id.as_ref() != map_id
            || phases.grid_origin != grid_origin
            || !phases.tiles.iter().eq(animated())
        {
            if phases.map_id.as_ref() != map_id {
                phases.map_id = Arc::from(map_id);
            }
            phases.grid_origin = grid_origin;
            phases.tiles.clear();
            phases.tiles.extend(animated().cloned());
        }
        *last_animation = Some(rendered.visual_animation_revision);
    }
    // Keep the retained terrain hierarchy fixed in source-map space. Camera,
    // actors and traversal endpoints receive the same translation; classic
    // sprite transforms and authoritative controller state remain untouched.
    let camera_movement = if let Some(step) = jump {
        // The ordinary scroll already includes the fractional tick.
        step.departure * (1. - step.progress(subframe))
    } else {
        free_motion
    };
    let center = anchored_center;
    for actor in &mut actors { actor.center += view_center; }
    // The retained Surf mount already has anchored map coordinates. Applying
    // the camera offset again would dirty an otherwise idle frame every tick.
    #[cfg(feature = "voxel-view")]
    actors.extend(
        published
            .actors
            .iter()
            .filter(|actor| actor.id == crystal_render_api::VisualActorId::SurfMount)
            .cloned(),
    );
    #[cfg(feature = "voxel-view")]
    if let (Some(mut art), Some(mut images), mut history, _) = connected_assets {
        let new_window;
        let window = if terrain_unchanged && published.center == center {
            &*published
        } else {
            new_window = crystal_render_api::VisualWorldFrame {
                map_id: Arc::from(map_id),
                source_regions: rendered.visual_source_regions.clone(),
                grid_origin,
                grid_size: published_grid_size,
                center,
                tile_size: Vec2::splat(TILE_SIZE),
                ..default()
            };
            &new_window
        };
        if let Err(error) = connected_actors::append(
            &runtime_shell,
            window,
            settings
                .as_ref()
                .map_or(0., |settings| settings.camera.rotation_step),
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        ) {
            bevy::log::warn!("connected actor presentation unavailable: {error:#}");
        }
    }
    #[cfg(feature = "location-tester")]
    if runtime_shell.render_test_guide_overview { actors.clear(); }
    let view_center = view_center + camera_movement;
    let player_facing = actors
        .iter()
        .find(|actor| actor.id == crystal_render_api::VisualActorId::Player)
        .and_then(|actor| actor.facing);
    if terrain_unchanged {
        publish_retained_pose(&mut published, center, view_center, &mut actors);
        *spare_actors = actors;
        if rendered.visual_player_displacement != camera_movement {
            rendered.visual_player_displacement = camera_movement;
        }
        if rendered.visual_player_facing != player_facing {
            rendered.visual_player_facing = player_facing;
        }
        return;
    }
    let mut full_viewport = Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT);
    #[cfg(feature = "location-tester")]
    if runtime_shell.render_test_guide_overview { full_viewport = full_viewport.min(published_grid_size.as_vec2()*TILE_SIZE); }
    #[cfg(feature = "voxel-view")]
    let tiles = {
        // Animation phases live separately. The slide includes every animated
        // slot, so only static cells carry over from the previous publication.
        let slide = rendered.visual_pending_slide.as_ref()
            .filter(|(revision, plan)| {
                published.active && !published.is_changed()
                    && published.map_id.as_ref() == map_id
                    && published.terrain_revision == *revision
                    && plan.follows(&published, grid_origin)
            })
            .map(|(_, plan)| plan);
        let resume = !published.active && !covered.is_empty()
            && covered.len() == rendered.visual_tiles.len();
        let _trace = crystal_voxel_view::loading_trace::span("world.publish_tiles", || {
            let (kind, updated) = if resume {
                ("resume", rendered.visual_animation_indices.len())
            } else if let Some(plan) = slide {
                ("slide", plan.refresh_count())
            } else {
                ("full", rendered.visual_tiles.len())
            };
            serde_json::json!({
                "map": map_id, "kind": kind,
                "cells": rendered.visual_tiles.len(),
                "updated": updated,
            })
        });
        if resume {
            for &index in &rendered.visual_animation_indices {
                covered[index].texture.clone_from(&rendered.visual_tiles[index].texture);
            }
            covered
        } else if let Some(plan) = slide {
            plan.publish(std::mem::take(&mut published.tiles), &rendered.visual_tiles)
        } else {
            rendered.visual_tiles.clone()
        }
    };
    #[cfg(not(feature = "voxel-view"))]
    let tiles = rendered.visual_tiles.clone();
    let next = crystal_render_api::VisualWorldFrame {
        canopy_stage: canopy.stage,
        snow_ground,
        active: true,
        map_id: Arc::from(map_id),
        source_regions: rendered.visual_source_regions.clone(),
        source_map_size_core_tiles: rendered.source_map_size_core_tiles,
        boundary_warps: if published.map_id.as_ref() == map_id {
            published.boundary_warps.clone()
        } else {
            runtime_shell.runtime.data().maps.get(map_id).into_iter()
                .flat_map(|map| map.events.warps.iter())
                .filter_map(warp_tile_position_checked)
                .map(|tile| IVec2::new(i32::from(tile.x), i32::from(tile.y)))
                .collect()
        },
        jump_ledges: rendered.visual_jump_ledges.clone(),
        terrace_datum: rendered.visual_terrace_datum.clone(),
        pending_terrace: rendered.pending_terrace.clone(),
        terrain_revision,
        grid_origin,
        map_texture: published_map_texture,
        center,
        view_center,
        viewport_size: full_viewport,
        tile_size: Vec2::splat(TILE_SIZE),
        grid_size: published_grid_size,
        tiles,
        actors,
    };
    #[cfg(feature = "voxel-view")]
    if rendered.visual_pending_slide.is_some() {
        rendered.visual_pending_slide = None;
    }
    if next.validate().is_ok() {
        #[cfg(feature = "voxel-view")]
        if published.map_id.starts_with("Mn") && !published.tiles.is_empty() {
            source_window::retire(std::mem::take(&mut published.tiles));
        }
        *published = next;
        rendered.visual_player_facing = player_facing;
        if rendered.visual_player_displacement != camera_movement {
            rendered.visual_player_displacement = camera_movement;
        }
    } else {
        clear_published_visual_world(&mut published);
    }
}

// Keep the validated source grid and its handles in place throughout a pan.
// Updating the camera alone also leaves the published actor storage intact.
fn publish_retained_pose(
    published: &mut ResMut<crystal_render_api::VisualWorldFrame>,
    center: Vec2,
    view_center: Vec2,
    actors: &mut Vec<crystal_render_api::VisualActor>,
) {
    if published.center != center || published.view_center != view_center {
        published.center = center;
        published.view_center = view_center;
    }
    if published.actors != *actors {
        std::mem::swap(&mut published.actors, actors);
    }
    actors.clear();
}

fn same_visual_terrace(
    published: Option<&Arc<crystal_render_api::VisualTerraceDatum>>,
    rendered: Option<&Arc<crystal_render_api::VisualTerraceDatum>>,
) -> bool {
    match (published, rendered) {
        // Active frames have already validated every corner as finite. The
        // derived PartialEq on f32 would otherwise revisit the complete
        // connected terrain even when both views hold the very same Arc.
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
        (None, None) => true,
        _ => false,
    }
}

fn remote_player_visual_id(user_id: &str) -> u64 {
    if let Some(id) = user_id
        .strip_prefix("player-")
        .and_then(|value| value.parse::<u64>().ok())
    {
        return id;
    }
    user_id.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn clear_published_visual_world(published: &mut ResMut<crystal_render_api::VisualWorldFrame>) {
    // Avoid marking an already-inactive resource as changed. Optional
    // renderers can then skip their expensive validation and profile passes.
    if published.active {
        **published = crystal_render_api::VisualWorldFrame::default();
    }
}

fn naming_screen_blocks_world_presentation(input: Option<&PendingNameInput>) -> bool {
    input.is_some()
}

/// Scripted effects in this list are still authored in classic screen coordinates.
/// Publishing a displaced actor against an undisplaced ground point would
/// turn a jump into motion across the pitched floor. Callers retain the last
/// complete world frame while these screen-space overlays run; they must not
/// change the user's manually selected presentation mode.
fn voxel_spatial_effects_supported(runtime_shell: &BevyRuntimeShell) -> bool {
    let scripted_actor_displacement = runtime_shell.visible_player_sprite_y_offset != 0
        || runtime_shell
            .visible_script_movement
            .as_ref()
            .is_some_and(|movement| {
                movement.active_jump_duration.is_some()
                    || movement.follower_active_jump_duration.is_some()
                    || movement.stationary_y_offset != 0
            });

    // Emotes have their own sprites. Retaining the previous world during an
    // alert would freeze every nearby walker until the bubble disappears.
    !scripted_actor_displacement
        && runtime_shell.visible_fishing_animation.is_none()
        && runtime_shell.visible_strength_boulder_dust.is_none()
}

fn visual_facing(direction: Direction) -> Vec2 {
    match direction {
        Direction::Down => Vec2::NEG_Y,
        Direction::Up => Vec2::Y,
        Direction::Left => Vec2::NEG_X,
        Direction::Right => Vec2::X,
    }
}

fn visual_actor(
    id: crystal_render_api::VisualActorId,
    source_id: Arc<str>,
    texture: &Handle<Image>,
    sprite: &Sprite,
    transform: &Transform,
    above_priority: bool,
) -> Option<crystal_render_api::VisualActor> {
    let size = sprite.custom_size?;
    let center = transform.translation.truncate();
    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 || !center.is_finite() {
        return None;
    }
    Some(crystal_render_api::VisualActor {
        id,
        source_id,
        texture: texture.clone(),
        center,
        size,
        flip_x: sprite.flip_x,
        above_priority,
        facing: None,
        model_palette: None,
    })
}

fn visual_actor_intersects_grid(
    actor: &crystal_render_api::VisualActor,
    center: Vec2,
    grid_size: UVec2,
) -> bool {
    let half_grid = grid_size.as_vec2() * TILE_SIZE * 0.5;
    let half_actor = actor.size * 0.5;
    let delta = actor.center - center;
    delta.x.abs() <= half_grid.x + half_actor.x && delta.y.abs() <= half_grid.y + half_actor.y
}

fn visual_tile_grid_is_complete(tiles: &[crystal_render_api::VisualTile], size: UVec2) -> bool {
    let Ok(width) = usize::try_from(size.x) else {
        return false;
    };
    let Ok(height) = usize::try_from(size.y) else {
        return false;
    };
    width > 0 && height > 0 && width.checked_mul(height) == Some(tiles.len())
        && tiles.iter().enumerate().all(|(index, tile)| {
            usize::try_from(tile.column).ok() == Some(index % width)
                && usize::try_from(tile.row).ok() == Some(index / width)
        })
}

fn visual_terrain_revision(
    map_visual_key: u64,
    viewport_origin: (i16, i16),
    tiles: &[crystal_render_api::VisualTile],
) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    map_visual_key.hash(&mut hasher);
    viewport_origin.hash(&mut hasher);
    // Geometry is selected by stable source identity, not by the current
    // animation-frame image handle. Hashing live handles here caused water
    // animation to replace the async mesh request every frame, so a cave with
    // animated water could keep the selected 2.5D renderer inactive forever.
    for tile in tiles {
        tile.column.hash(&mut hasher);
        tile.row.hash(&mut hasher);
        tile.source.hash(&mut hasher);
        tile.priority.hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod render_mod_tests {
    use super::*;

    #[test]
    fn remote_player_visual_ids_are_stable() {
        assert_eq!(remote_player_visual_id("player-42"), 42);
        assert_eq!(
            remote_player_visual_id("custom-user"),
            remote_player_visual_id("custom-user")
        );
        assert_ne!(
            remote_player_visual_id("custom-user"),
            remote_player_visual_id("other-user")
        );
    }

    fn complete_visual_grid() -> Vec<crystal_render_api::VisualTile> {
        (0..VISUAL_WORLD_TILES_Y as u32)
            .flat_map(|row| {
                (0..VISUAL_WORLD_TILES_X as u32).map(move |column| crystal_render_api::VisualTile {
                    column,
                    row,
                    source: crystal_render_api::VisualTileSource {
                        tileset_id: Arc::from("johto"),
                        metatile_id: 3,
                        subtile_column: u8::try_from(column % 4)
                            .expect("test subtile column fits u8"),
                        subtile_row: u8::try_from(row % 4).expect("test subtile row fits u8"),
                        tile_index: u16::try_from(row * VISUAL_WORLD_TILES_X as u32 + column)
                            .expect("test tile index fits u16"),
                    },
                    texture: Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(1 + u128::from(row * VISUAL_WORLD_TILES_X as u32 + column)), std::marker::PhantomData),
                    animation_frames: None,
                    priority: false,
                })
            })
            .collect()
    }

    #[test]
    fn visual_tile_grid_requires_one_row_major_cell_per_terrain_position() {
        let mut tiles = complete_visual_grid();
        let size=UVec2::new(VISUAL_WORLD_TILES_X as u32,VISUAL_WORLD_TILES_Y as u32);
        assert!(visual_tile_grid_is_complete(&tiles,size));

        tiles.pop();
        assert!(!visual_tile_grid_is_complete(&tiles,size));

        let mut tiles = complete_visual_grid();
        tiles.swap(0, 1);
        assert!(!visual_tile_grid_is_complete(&tiles,size));
    }

    #[test]
    fn fully_clipped_actor_is_not_published_to_renderer_mod() {
        let grid_size = UVec2::new(40, 36);
        let half_grid_width = grid_size.x as f32 * TILE_SIZE * 0.5;
        let actor = crystal_render_api::VisualActor { model_palette: None,
            id: crystal_render_api::VisualActorId::Object(1),
            source_id: Arc::from("edge_npc"),
            texture: Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(7), std::marker::PhantomData),
            center: Vec2::new(half_grid_width + 17.0, 0.0),
            size: Vec2::splat(16.0),
            flip_x: false,
            above_priority: false,
            facing: None,
        };
        assert!(!visual_actor_intersects_grid(&actor, Vec2::ZERO, grid_size));

        let touching = crystal_render_api::VisualActor {
            center: Vec2::new(half_grid_width + 8.0, 0.0),
            ..actor
        };
        assert!(visual_actor_intersects_grid(
            &touching,
            Vec2::ZERO,
            grid_size
        ));
    }

    #[test]
    fn naming_screen_blocks_world_presentation_before_its_lcd_entity_is_spawned() {
        let input = PendingNameInput {
            label: "YOUR NAME?".to_string(),
            value: String::new(),
            max_length: 7,
            cursor_column: 0,
            cursor_row: 0,
            case: NameInputCase::Upper,
        };

        assert!(!naming_screen_blocks_world_presentation(None));
        assert!(naming_screen_blocks_world_presentation(Some(&input)));
    }

    #[test]
    #[ignore = "manual retained-frame CPU benchmark; run with --ignored --nocapture"]
    fn benchmark_retained_terrain_revision() {
        use std::{hint::black_box, time::Instant};
        let tiles = complete_visual_grid();
        let iterations = 10_000;
        let start = Instant::now();
        for _ in 0..iterations {
            assert!(visual_tile_grid_is_complete(black_box(&tiles),
                UVec2::new(VISUAL_WORLD_TILES_X as u32,VISUAL_WORLD_TILES_Y as u32)));
            black_box(visual_terrain_revision(7, (-4, 12), black_box(&tiles)));
        }
        let uncached = start.elapsed();
        let revision = Some(visual_terrain_revision(7, (-4, 12), &tiles));
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(black_box(revision).expect("validated retained terrain"));
        }
        eprintln!(
            "{iterations} retained frames / {} tiles: rescan {uncached:?}, cached {:?}",
            tiles.len(),
            start.elapsed()
        );
    }

    #[test]
    fn visual_terrain_revision_tracks_viewport_and_source_art() {
        let tiles = complete_visual_grid();
        let baseline = visual_terrain_revision(7, (-4, 12), &tiles);

        assert_eq!(baseline, visual_terrain_revision(7, (-4, 12), &tiles));
        assert_ne!(baseline, visual_terrain_revision(8, (-4, 12), &tiles));
        assert_ne!(baseline, visual_terrain_revision(7, (-3, 12), &tiles));

        let mut changed_tiles = tiles;
        changed_tiles[0].source.tile_index += 1;
        assert_ne!(
            baseline,
            visual_terrain_revision(7, (-4, 12), &changed_tiles)
        );

        let mut changed_texture = complete_visual_grid();
        changed_texture[0].texture = Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(10_000), std::marker::PhantomData);
        assert_eq!(
            baseline,
            visual_terrain_revision(7, (-4, 12), &changed_texture)
        );
    }
}

#[cfg(feature="voxel-view")]
fn sync_native_healing_sprite_visibility(
    frame:Res<crystal_render_api::VisualWorldFrame>,
    status:Res<crystal_voxel_view::VoxelViewStatus>,
    healing:Option<Res<crystal_voxel_view::NativeHealingEffectsStatus>>,
    mut sprites:Query<&mut Visibility,With<HealMachineWorldSprite>>,
) {
    let consumed=frame.active&&status.active&&healing.is_some_and(|h|h.consumed);
    for mut visibility in &mut sprites {
        *visibility=if consumed {Visibility::Hidden}else{Visibility::Inherited};
    }
}
