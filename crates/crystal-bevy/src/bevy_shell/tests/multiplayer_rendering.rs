fn disconnected_render_multiplayer_fixture() -> MultiplayerRuntime {
    let config = BevyHostedMultiplayerConfig {
        server_url: "ws://unused.invalid".into(),
        server_token: None,
        world_id: "render-test".into(),
        player_id: 1,
        display_name: "TEST".into(),
        rating: 1000,
        rating_range: 100,
    };
    MultiplayerRuntime {
        connection: None,
        session: None,
        config: config.clone(),
        #[cfg(feature = "meshtastic")]
        meshtastic_config: None,
        #[cfg(feature = "meshtastic")]
        meshtastic_lobby: None,
        #[cfg(feature = "meshtastic")]
        pending_meshtastic_invite: None,
        #[cfg(feature = "meshtastic")]
        selected_meshtastic_peer: None,
        queued_mode: None,
        match_mode: None,
        result_reported: false,
        session_settled: false,
        direct_mode: None,
        direct_session: false,
        pending_interaction: None,
        last_profile: None,
        last_presence: None,
        presence_frames_since_send: 0,
        remote_presences: HashMap::new(),
        player_id: config.player_id,
        peer_player_id: None,
        peer_player_name: None,
        trade_id_prefix: "pending".into(),
        trade_sequence: 1,
        owns_internal_clock: false,
        last_sent_link_room: None,
        remote_link_room: None,
        game_link_ready: false,
        party_sent: false,
        remote_party: None,
        active_trade: None,
        peer_trade_offers: VecDeque::new(),
        peer_trade_confirmations: VecDeque::new(),
        link_battle_random: None,
        link_battle_random_sent: false,
        link_battle_started: false,
        failed: false,
        reconnect_frames: 0,
        reconnect_attempt: 0,
        social_notice: None,
        sent_input_count: 0,
        sent_battle_action_count: 0,
        sent_menu_result_count: 0,
        peer_inputs: VecDeque::new(),
        peer_battle_actions: VecDeque::new(),
        peer_menu_results: VecDeque::new(),
    }
}

fn multiplayer_render_test_app() -> App {
    let asset_root = AssetRoot::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap(),
    );
    let runtime = workspace_desktop_runtime(&asset_root);
    let spawn_identifier = runtime.title_new_game_spawn_identifier().unwrap();
    let shell = initialize_bevy_runtime_shell(
        asset_root,
        runtime,
        BevyShellStart::NewGameAtRuntimeTile {
            spawn_identifier,
            map_name: "NewBarkTown".into(),
            tile_x: 13,
            tile_y: 6,
        },
        BevyShellConfig::default(),
    )
    .unwrap();
    let mut app = App::new();
    app.insert_resource(shell)
        .insert_resource(Time::<()>::default())
        .insert_resource(RenderedViewport {
            viewport_origin: Some((0, 0)),
            ..default()
        })
        .init_resource::<RenderedTilesetArt>()
        .init_resource::<Assets<Image>>()
        .insert_non_send(disconnected_render_multiplayer_fixture())
        .add_systems(Update, sync_multiplayer_ghosts);
    app.world_mut().spawn((
        PlayerMarker,
        Sprite {
            custom_size: Some(Vec2::splat(32.0)),
            ..default()
        },
    ));
    app
}

// Both real native controllers use the same verified pack identity but
// separate game state, custom appearance, renderer and authenticated
// endpoints. The TCP loopback transports the genuine binary protocol; it
// does not emulate a hosted matchmaker or execute a Pokemon exchange.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires current CRYSTAL_INTERIOR_PACK; local loopback only"]
fn paired_native_trade_room_receives_other_players_art_and_clears_on_disconnect() -> Result<()> {
    use crystal_net::{LinkEndpoint, TcpLinkListener, TcpLinkTransport};
    use std::time::{Duration, Instant};

    fn prepare(
        root: &AssetRoot, runtime: &CrystalRuntime, look: LinkLook, gender: u8,
        preferred: (i16, i16),
    ) -> App {
        let room = &runtime.data().maps["TradeCenter"];
        // Use an actual nearby floor, never alter a proxy, callback or map.
        let at = [preferred, (4, 5), (5, 5), (4, 6), (5, 6)]
            .into_iter()
            .find(|point| interior_life::collision(runtime, room, *point) == Some("FLOOR")
                && !room.objects.iter().any(|o| (o.x as i16,o.y as i16)==*point))
            .expect("authored trade room approach floor");
        let mut controller = interior_life::fixture(root, runtime, "TradeCenter", at);
        let state = controller.shell.shell.session_mut().state_mut();
        state.player_appearance = Some(look);
        state.player_gender = gender;
        mark_runtime_snapshot_dirty(&mut controller.shell);
        let mut app = battle_render_regression_app(controller.shell);
        app.insert_resource(Time::<()>::default())
            .add_systems(Update, sync_visible_object_sprites.after(render_playfield));
        app
    }
    fn proxy_pixels(app: &mut App) -> Vec<(String, Direction, Vec<u8>)> {
        for _ in 0..3 { app.update(); }
        let world = app.world_mut();
        let mut query = world.query::<(&VisibleObjectSprite, &Sprite)>();
        let handles = query.iter(world).filter_map(|(actor, sprite)| {
            let id = actor.object_identifier.as_deref()?;
            if !matches!(id, "TRADECENTER_CHRIS1" | "TRADECENTER_CHRIS2") {
                return None;
            }
            assert_eq!(sprite.image, actor.standing, "native counterpart standing frame");
            Some((id.to_owned(), actor.world_facing, sprite.image.clone()))
        }).collect::<Vec<_>>();
        let images = world.resource::<Assets<Image>>();
        handles.into_iter().map(|(id, direction, image)| {
            let image = images.get(&image).expect("real counterpart entity image");
            assert_eq!((image.width(), image.height()), (16,16));
            (id, direction, image.data.clone().expect("CPU native RGBA"))
        }).collect()
    }

    let (root, runtime, _) = interior_life::load();
    assert!(runtime.data().player_customization, "current Northstar creator enabled");
    let mut a_look = LinkLook::field_lead(false);
    let mut b_look = LinkLook::field_lead(true);
    a_look.cycle(0, 3);
    b_look.cycle(2, 2);
    assert!(a_look.is_valid() && b_look.is_valid() && a_look != b_look);
    let mut a = prepare(&root, &runtime, a_look, PLAYER_GENDER_MALE, (4, 5));
    let mut b = prepare(&root, &runtime, b_look, PLAYER_GENDER_FEMALE, (5, 5));
    let mut a_mp = disconnected_render_multiplayer_fixture();
    let mut b_mp = disconnected_render_multiplayer_fixture();
    b_mp.player_id = 2;
    b_mp.config.player_id = 2;
    a_mp.owns_internal_clock = true;
    assert!(proxy_pixels(&mut a).is_empty() && proxy_pixels(&mut b).is_empty(),
        "empty Cable Club must not show the stock red player placeholder");

    let da = a.world().resource::<BevyRuntimeShell>().shell
        .link_session_descriptor("local-peer-appearance", 1, "ALPHA")?;
    let db = b.world().resource::<BevyRuntimeShell>().shell
        .link_session_descriptor("local-peer-appearance", 2, "BETA")?;
    assert_eq!(da.session, db.session);
    let listener = TcpLinkListener::bind("127.0.0.1:0")?;
    let client = TcpLinkTransport::connect(listener.local_addr()?, da.session.clone())?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let server = loop {
        if let Some(transport) = listener.poll_accept(da.session.clone())? { break transport; }
        assert!(Instant::now() < deadline, "loopback accept");
        std::thread::yield_now();
    };
    let mut ea = LinkEndpoint::new(server, da.hello)?;
    let mut eb = LinkEndpoint::new(client, db.hello)?;
    ea.send_hello()?;
    eb.send_hello()?;
    let pump = |ea: &mut LinkEndpoint<TcpLinkTransport>,
                    eb: &mut LinkEndpoint<TcpLinkTransport>,
                    a: &mut App, b: &mut App,
                    a_mp: &mut MultiplayerRuntime, b_mp: &mut MultiplayerRuntime| -> Result<()> {
        for event in ea.poll()? {
            a_mp.handle_endpoint_event(&mut a.world_mut().resource_mut::<BevyRuntimeShell>(), event)?;
        }
        for event in eb.poll()? {
            b_mp.handle_endpoint_event(&mut b.world_mut().resource_mut::<BevyRuntimeShell>(), event)?;
        }
        Ok(())
    };
    while !ea.is_ready() || !eb.is_ready() {
        pump(&mut ea, &mut eb, &mut a, &mut b, &mut a_mp, &mut b_mp)?;
        assert!(Instant::now() < deadline, "authenticated peer hello");
        std::thread::yield_now();
    }
    ea.send(LinkMessage::SessionSaveCheckpoint(da.save_checkpoint))?;
    eb.send(LinkMessage::SessionSaveCheckpoint(db.save_checkpoint))?;
    while !ea.is_ready_for_gameplay() || !eb.is_ready_for_gameplay() {
        pump(&mut ea, &mut eb, &mut a, &mut b, &mut a_mp, &mut b_mp)?;
        assert!(Instant::now() < deadline, "authenticated save checkpoints");
        std::thread::yield_now();
    }
    assert_eq!(a_mp.peer_player_id, Some(2));
    assert_eq!(b_mp.peer_player_id, Some(1));
    // Send the exact profile constructor used by send_local_party, plus the
    // existing room choice protocol. No fake PeerMenuChoice injection.
    for (app, ep, mp) in [
        (&a, &mut ea, &mut a_mp),
        (&b, &mut eb, &mut b_mp),
    ] {
        let shell = app.world().resource::<BevyRuntimeShell>();
        ep.send(LinkMessage::MenuChoice(local_link_look_frame(shell, mp.player_id)?
            .expect("native cosmetic frame")))?;
        let frame = shell.shell.session().state().frame_counter.max(1);
        ep.send(LinkMessage::MenuChoice(MenuChoiceFrame::new(
            mp.player_id, Frame(frame), "cable_club_room", 1, 0,
        )?))?;
        mp.last_sent_link_room = Some(1);
    }
    while a.world().resource::<BevyRuntimeShell>().link_peer_look.is_none()
        || b.world().resource::<BevyRuntimeShell>().link_peer_look.is_none()
        || a_mp.remote_link_room != Some(1) || b_mp.remote_link_room != Some(1)
    {
        pump(&mut ea, &mut eb, &mut a, &mut b, &mut a_mp, &mut b_mp)?;
        assert!(Instant::now() < deadline, "actual framed cosmetic and room choices");
        std::thread::yield_now();
    }
    a_mp.synchronize_game_link_state(&mut a.world_mut().resource_mut::<BevyRuntimeShell>())?;
    b_mp.synchronize_game_link_state(&mut b.world_mut().resource_mut::<BevyRuntimeShell>())?;
    for (app, own, remote) in [(&mut a, a_look, b_look), (&mut b, b_look, a_look)] {
        assert_eq!(link_peer_look(app.world().resource::<BevyRuntimeShell>()), Some(remote));
        let pixels = proxy_pixels(app);
        assert_eq!(pixels.len(), 1, "one genuine native counterpart object");
        let (_, direction, rgba) = &pixels[0];
        assert_eq!(rgba.as_slice(), remote.sprite(*direction, false).as_slice());
        assert_ne!(rgba.as_slice(), own.sprite(*direction, false).as_slice(),
            "the other trainer must not inherit the local look");
    }
    // The authenticated endpoint accepts an identical retransmitted Hello.
    // Applying that actual framed event must not erase an already received
    // appearance or require the remote to resend its party/profile.
    eb.send_hello()?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let mut duplicate = false;
        for event in ea.poll()? {
            duplicate |= matches!(&event, crystal_net::LinkEndpointEvent::PeerHello(hello)
                if hello.player().id() == 2);
            a_mp.handle_endpoint_event(&mut a.world_mut().resource_mut::<BevyRuntimeShell>(), event)?;
        }
        if duplicate { break; }
        assert!(Instant::now() < deadline, "actual duplicate authenticated Hello");
        std::thread::yield_now();
    }
    assert_eq!(link_peer_look(a.world().resource::<BevyRuntimeShell>()), Some(b_look));
    assert_eq!(proxy_pixels(&mut a).len(), 1, "duplicate Hello retains real peer");
    // Disconnect arrives as an actual framed peer message. The recipient
    // clears its presentation immediately, while the sender is still live.
    eb.send(LinkMessage::Disconnect { player_id: 2, reason: "left room".into() })?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while a.world().resource::<BevyRuntimeShell>().link_peer_look.is_some() {
        for event in ea.poll()? {
            a_mp.handle_endpoint_event(&mut a.world_mut().resource_mut::<BevyRuntimeShell>(), event)?;
        }
        assert!(Instant::now() < deadline, "actual disconnect receipt");
        std::thread::yield_now();
    }
    assert!(proxy_pixels(&mut a).is_empty(), "departed peer entity removed");
    assert_eq!(link_peer_look(b.world().resource::<BevyRuntimeShell>()), Some(a_look),
        "one runtime's leave must not erase the other runtime's appearance");
    b_mp.mark_disconnected(&mut b.world_mut().resource_mut::<BevyRuntimeShell>())?;
    assert!(b.world().resource::<BevyRuntimeShell>().link_peer_look.is_none());
    assert!(proxy_pixels(&mut b).is_empty(), "local leave removes other trainer");
    Ok(())
}

#[test]
fn direct_time_capsule_checks_moves_and_mail_without_changing_the_save() {
    let mut app = multiplayer_render_test_app();
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    shell
        .shell
        .add_party_pokemon(
            "SQUIRTLE",
            5,
            None,
            None,
            "TEST",
            1,
            crate::core::models::pokemon::Dv::from_non_hp(10, 10, 10, 10),
        )
        .unwrap();
    let mode = crystal_net::hosted::MatchMode::TimeCapsule;
    assert_eq!(
        direct_interaction_mode_unavailable(&mut shell, mode).unwrap(),
        None
    );
    {
        let pokemon = shell.shell.session_mut().state_mut().storage.party.pokemon[0]
            .as_mut()
            .unwrap();
        pokemon.moves[0].name = "PROTECT".into();
        pokemon.moves[0].current_pp = 10;
    }
    let before = shell.shell.snapshot().unwrap().state_checksum;
    assert_eq!(
        direct_interaction_mode_unavailable(&mut shell, mode).unwrap(),
        Some("Time Capsule cannot transfer Gen II moves")
    );
    assert_eq!(shell.shell.snapshot().unwrap().state_checksum, before);
    shell.shell.session_mut().state_mut().storage.party.pokemon[0]
        .as_mut()
        .unwrap()
        .item = Some("FLOWER_MAIL".into());
    assert_eq!(
        direct_interaction_mode_unavailable(&mut shell, mode).unwrap(),
        Some("remove held Mail before using Time Capsule")
    );
}

#[test]
fn new_hosted_match_does_not_replay_earlier_overworld_inputs() {
    let mut app = multiplayer_render_test_app();
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    for frame in 1..=150 {
        shell
            .deterministic_input_frames
            .push_back(PlayerInputFrame::new(1, Frame(frame), 0).unwrap());
    }
    let mut multiplayer = disconnected_render_multiplayer_fixture();
    multiplayer.begin_matched_input_stream(&shell);
    // No transport exists: attempting to resend any old frame would fail here.
    multiplayer.send_pending_inputs(&shell).unwrap();
    shell
        .deterministic_input_frames
        .push_back(PlayerInputFrame::new(1, Frame(151), 0).unwrap());
    assert!(
        multiplayer.send_pending_inputs(&shell).is_err(),
        "new session inputs must still reach the transport"
    );
}

#[test]
fn direct_link_exit_closes_only_the_trade_owned_surfaces() {
    let mut app = multiplayer_render_test_app();
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    shell.party_menu_open = true;
    shell.pending_script_party_selection = Some(PendingScriptPartySelection::LinkTrade);
    shell.shell.session_mut().state_mut().link_session.link_mode = 2;
    close_direct_link_presentation(&mut shell);
    assert!(!shell.party_menu_open);
    assert!(shell.pending_script_party_selection.is_none());
    assert_eq!(shell.shell.session().state().link_session.link_mode, 0);
    shell.party_menu_open = true;
    shell.pending_script_party_selection = Some(PendingScriptPartySelection::NameRater);
    close_direct_link_presentation(&mut shell);
    assert!(shell.party_menu_open);
    assert_eq!(
        shell.pending_script_party_selection,
        Some(PendingScriptPartySelection::NameRater)
    );
}

#[test]
fn overworld_interactions_preserve_modal_input_and_allow_walking() {
    let mut app = multiplayer_render_test_app();
    let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
    shell
        .shell
        .add_party_pokemon(
            "CYNDAQUIL",
            5,
            None,
            None,
            "TEST",
            1,
            crate::core::models::pokemon::Dv::from_non_hp(10, 10, 10, 10),
        )
        .unwrap();
    mark_runtime_snapshot_dirty(&mut shell);
    assert_eq!(direct_interaction_unavailable(&mut shell).unwrap(), None);
    let before = shell.shell.snapshot().unwrap().state_checksum;
    assert_eq!(
        direct_interaction_mode_unavailable(
            &mut shell,
            crystal_net::hosted::MatchMode::TimeCapsule
        )
        .unwrap(),
        Some("Time Capsule requires a party containing only Gen I Pokemon")
    );
    assert_eq!(
        shell.shell.snapshot().unwrap().state_checksum,
        before,
        "compatibility checks must not mutate script buffers or gameplay"
    );
    assert_eq!(
        direct_interaction_mode_unavailable(&mut shell, crystal_net::hosted::MatchMode::Trade)
            .unwrap(),
        None
    );
    shell.player_walk_frame_ticks = 4;
    assert_eq!(
        direct_interaction_unavailable(&mut shell).unwrap(),
        None,
        "walking alone does not prohibit a nearby invitation"
    );
    shell.player_walk_frame_ticks = 0;
    shell.start_menu_cursor = Some(MenuCursor {
        surface_id: "ui:start".into(),
        option_index: 0,
    });
    assert_eq!(
        direct_interaction_unavailable(&mut shell).unwrap(),
        Some("close the current dialogue or menu first")
    );
    assert!(
        shell.start_menu_cursor.is_some(),
        "readiness checks must preserve the player's menu"
    );
}

#[test]
fn multiplayer_render_reuses_presentation_snapshot_and_refreshes_after_runtime_tick() {
    let mut app = multiplayer_render_test_app();
    app.world_mut()
        .non_send_mut::<MultiplayerRuntime>()
        .remote_presences
        .insert(
            "player-2".into(),
            RemotePresence {
                player_gender: 0,
                display_name: "REMOTE".into(),
                map: "NewBarkTown".into(),
                tile_x: 1,
                tile_y: 1,
                direction: "down".into(),
            },
        );
    let initial_state = app
        .world()
        .resource::<BevyRuntimeShell>()
        .shell
        .snapshot()
        .unwrap()
        .state_checksum;
    app.update();
    let ghost_count = app
        .world_mut()
        .query::<&MultiplayerGhost>()
        .iter(app.world())
        .count();
    assert_eq!(ghost_count, 1, "the remote trainer must be rendered");
    let first = app.world().resource::<BevyRuntimeShell>().cached_snapshot.as_ref()
        .expect("remote rendering must share the presentation cache instead of validating and hashing the entire save each frame").1.clone();
    app.update();
    let shell = app.world().resource::<BevyRuntimeShell>();
    assert!(Arc::ptr_eq(
        &first,
        &shell.cached_snapshot.as_ref().unwrap().1
    ));
    assert_eq!(
        shell.shell.snapshot().unwrap().state_checksum,
        initial_state,
        "rendering must not mutate deterministic game state"
    );
    {
        let mut shell = app.world_mut().resource_mut::<BevyRuntimeShell>();
        shell.shell.tick([]).unwrap();
        mark_runtime_snapshot_dirty(&mut shell);
    }
    app.update();
    let shell = app.world().resource::<BevyRuntimeShell>();
    let refreshed = &shell.cached_snapshot.as_ref().unwrap().1;
    assert!(!Arc::ptr_eq(&first, refreshed));
    assert_eq!(
        refreshed.overworld,
        shell.shell.snapshot().unwrap().overworld
    );
}

#[test]
#[ignore = "performance probe; run explicitly with --ignored --nocapture"]
fn multiplayer_render_performance_benchmark() {
    let mut app = multiplayer_render_test_app();
    app.update();
    let mut samples = Vec::new();
    for _ in 0..120 {
        let started = std::time::Instant::now();
        app.update();
        samples.push(started.elapsed().as_secs_f64() * 1_000_000.0);
    }
    samples.sort_by(f64::total_cmp);
    eprintln!(
        "multiplayer_render_perf samples={} median_us={:.2} p95_us={:.2} max_us={:.2}",
        samples.len(),
        (samples[59] + samples[60]) * 0.5,
        samples[113],
        samples[119]
    );
}

#[test]
fn native_audio_device_open_does_not_block_a_presented_frame() {
    // Device enumeration / CoreAudio stream creation can block for hundreds
    // of milliseconds. It must happen before app.run(), never in play().
    let source = include_str!("../../bevy_shell.rs");
    let backend = source.split("impl NativeAudioBackend {").nth(1).unwrap();
    let play = backend
        .split("    fn play(\n")
        .nth(1)
        .unwrap()
        .split("\n#[cfg")
        .next()
        .unwrap();
    assert!(
        !play.contains("OutputStream::try_default()"),
        "native device opening must happen during startup, outside presented frames"
    );
}
