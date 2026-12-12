/// Presentation-only trail in map pixels. Camera scrolling cannot move it,
/// and it never registers a gameplay object or participates in collision.
#[derive(Default)]
struct PartyFollowerTrail {
    map: Arc<str>,
    source_regions: Arc<[crystal_render_api::VisualSourceRegion]>,
    tile_size: Vec2,
    grid_size: UVec2,
    points: std::collections::VecDeque<Vec2>,
    facing: Vec2,
    stationary_seconds: Option<f32>,
}

impl PartyFollowerTrail {
    /// Keep the recorded bends across a connected map boundary. A warp or
    /// change of scale still needs a collision-checked seed in the new map.
    fn rebase(&mut self, frame: &crystal_render_api::VisualWorldFrame) {
        if self.tile_size != frame.tile_size {
            self.points.clear();
        } else if self.map != frame.map_id && !self.points.is_empty() {
            // Match the renderer's connected actor handoff. Scroll has already
            // been removed from these points, so only the source origin moves.
            let previous = crystal_render_api::VisualWorldFrame {
                map_id: Arc::clone(&self.map),
                source_regions: Arc::clone(&self.source_regions),
                ..Default::default()
            };
            if self.grid_size == frame.grid_size
                && self.tile_size.is_finite()
                && self.tile_size.cmpgt(Vec2::ZERO).all()
                && let Some(offset) = previous.connected_source_shift(frame)
            {
                let shift = offset.as_vec2() * self.tile_size * Vec2::new(1.0, -1.0);
                for point in &mut self.points {
                    *point += shift;
                }
            } else {
                self.points.clear();
            }
        }
        self.map = Arc::clone(&frame.map_id);
        self.source_regions = Arc::clone(&frame.source_regions);
        self.tile_size = frame.tile_size;
        self.grid_size = frame.grid_size;
    }

    /// After a genuine pause, look toward the trainer without changing the
    /// path tangent needed when walking resumes. The renderer eases the turn.
    fn attend(&mut self, leader: Vec2, elapsed_seconds: f32) -> Vec2 {
        const DWELL: f32 = 0.4;
        // A fresh step starts the clock at zero. Count multiple stationary
        // samples even at low update rates or after a suspended window resumes.
        let stationary = match self.stationary_seconds {
            Some(previous) if elapsed_seconds.is_finite() => {
                (previous + elapsed_seconds.clamp(0.0, 0.125)).min(DWELL)
            }
            Some(previous) => previous,
            None => 0.0,
        };
        self.stationary_seconds = Some(stationary);
        if stationary >= DWELL
            && let Some(&foot) = self.points.front()
            && let Some(direction) = (leader - foot).try_normalize()
        {
            return direction;
        }
        self.facing
    }

    fn needs_reset(&self, map: &str, leader: Vec2, step: f32) -> bool {
        self.map.as_ref() != map
            || self
                .points
                .back()
                .is_none_or(|last| last.distance(leader) > step * 2.5)
    }

    fn follow(
        &mut self,
        map: &str,
        leader: Vec2,
        facing: Vec2,
        gap: f32,
        step: f32,
        seed_clear: bool,
    ) -> Option<Vec2> {
        if self.needs_reset(map, leader, step) {
            if self.map.as_ref() != map {
                self.map = Arc::from(map);
            }
            self.points.clear();
            self.facing = facing;
            self.stationary_seconds = None;
            if seed_clear {
                self.points.push_back(leader - facing * gap);
            }
            self.points.push_back(leader);
        } else if self
            .points
            .back()
            .is_some_and(|last| last.distance(leader) > 0.001)
        {
            self.stationary_seconds = None;
            self.points.push_back(leader);
        }
        // Walk backward along the actual path, retaining the full body gap.
        let mut remaining = gap;
        let mut target = self.points[0];
        let mut segment = 0;
        let mut has_gap = gap <= 0.001;
        for index in (1..self.points.len()).rev() {
            let from = self.points[index - 1];
            let to = self.points[index];
            let length = from.distance(to);
            // Trimming to a fractional body gap rounds map-pixel coordinates.
            // A stationary trail may then be a fraction of a pixel shorter
            // than the requested distance. Stay on its endpoint, never extend
            // beyond the recorded path or hide an otherwise settled follower.
            if length > 0.001 && remaining <= length + 0.001 {
                target = to.lerp(from, (remaining / length).clamp(0., 1.));
                self.facing = (to - from) / length;
                segment = index - 1;
                has_gap = true;
                break;
            }
            remaining -= length;
        }
        // A blocked spawn has no invented path through furniture. Keep the
        // real history until a complete trailing gap has been walked.
        if !has_gap {
            return None;
        }
        for _ in 0..segment {
            self.points.pop_front();
        }
        self.points[0] = target;
        Some(target)
    }
}

fn party_follower_seed_is_clear(
    overworld: &crystal_core::world::session::OverworldSession,
    steps: u32,
) -> bool {
    use crystal_core::world::movement::{
        StepOptions, StepOutcome, attempt_step_with_occupied_tiles,
    };
    let behind = match overworld.player.facing {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    };
    let Ok(occupied) = overworld.occupied_tiles_checked() else {
        return false;
    };
    // Probe a copy with the production movement predicate. No session state,
    // object position, script, or input is advanced by this placement check.
    let mut probe = overworld.player;
    (0..steps).all(|_| {
        matches!(attempt_step_with_occupied_tiles(
        &mut probe, behind, &overworld.map, &overworld.tileset,
        StepOptions { force_step_after_turn: true, ..Default::default() }, &occupied,
    ), StepOutcome::Moved { to, .. } if crystal_core::world::collision::sample_collision(
        &overworld.map, &overworld.tileset, to).is_some())
    })
}

#[derive(Default)]
struct PartyFollowerPresentation {
    trail: PartyFollowerTrail,
    contact: Option<companion::Contact>,
    trace_reason: Option<String>,
    #[cfg(feature = "voxel-view")]
    art: Option<(
        String,
        bool,
        SpriteFrame,
        Option<crystal_render_api::VisualPokemonModelPalette>,
    )>,
}

impl PartyFollowerPresentation {
    fn trace(&mut self, reason: impl FnOnce() -> String) {
        if std::env::var_os("CRYSTAL_POKEMON_FOLLOW_TRACE").is_none() {
            return;
        }
        let reason = reason();
        if self.trace_reason.as_ref() != Some(&reason) {
            eprintln!("pokemon follower: {reason}");
            self.trace_reason = Some(reason);
        }
    }
}

fn readonly_companion_snapshot(shell: &BevyRuntimeShell) -> Result<Arc<RuntimeShellSnapshot>> {
    if let Some((revision, snapshot)) = shell.cached_snapshot.as_ref()
        && *revision == shell.snapshot_revision
    {
        return Ok(Arc::clone(snapshot));
    }
    Ok(Arc::new(shell.shell.presentation_snapshot()?))
}

/// Older saves can still contain retired or imported species. Never use a
/// different party slot as a stand-in or reveal the contents of an egg.
fn follower_allowed_on_map(
    _shell: &BevyRuntimeShell,
    map: &str,
    pokemon: &crate::core::models::Pokemon,
) -> bool {
    if !map.starts_with("Mn") || pokemon.is_egg {
        return true;
    }
    #[cfg(feature = "voxel-view")]
    {
        crystal_voxel_view::is_regional_species(&pokemon.species.id)
    }
    #[cfg(not(feature = "voxel-view"))]
    {
        _shell
            .runtime
            .data()
            .minnesota_dex_members()
            .any(|id| id == pokemon.species.id)
    }
}

fn publish_party_follower(
    #[cfg(feature = "voxel-view")] settings: Res<crystal_voxel_view::VoxelViewSettings>,
    rendered: Res<RenderedViewport>,
    mut shell: ResMut<BevyRuntimeShell>,
    #[cfg(feature = "voxel-view")] dimensions: Option<
        Res<crystal_render_api::VisualPokemonDimensions>,
    >,
    #[cfg(feature = "voxel-view")] mut frame: ResMut<crystal_render_api::VisualWorldFrame>,
    mut images: ResMut<Assets<Image>>,
    mut follower: Local<PartyFollowerPresentation>,
    mut classic: classic_follower::Scene,
    time: Res<Time>,
) {
    follower.contact = None;
    #[cfg(feature = "voxel-view")]
    if settings.enabled {
        classic.clear();
        if frame.active {
            publish_modeled_follower(
                &shell,
                &rendered,
                dimensions.as_deref(),
                &mut frame,
                &mut images,
                &mut follower,
                time.delta_secs(),
            );
        }
        shell.bypass_change_detection().companion.contact = follower.contact.take();
        return;
    }
    classic.present(
        &shell,
        &rendered,
        &mut images,
        &mut follower,
        time.delta_secs(),
    );
    shell.bypass_change_detection().companion.contact = follower.contact.take();
}

#[cfg(feature = "voxel-view")]
fn publish_modeled_follower(
    shell: &BevyRuntimeShell,
    rendered: &RenderedViewport,
    dimensions: Option<&crystal_render_api::VisualPokemonDimensions>,
    frame: &mut ResMut<crystal_render_api::VisualWorldFrame>,
    images: &mut Assets<Image>,
    follower: &mut PartyFollowerPresentation,
    delta: f32,
) {
    use crystal_render_api::{VisualActor, VisualActorId};
    // Extraction keeps the previous actor to avoid invalidating an idle frame.
    // Failure to resolve the new lead must never leave the old one on screen.
    let clear = |frame: &mut ResMut<crystal_render_api::VisualWorldFrame>| {
        if frame
            .actors
            .iter()
            .any(|a| a.id == VisualActorId::PartyFollower)
        {
            frame
                .actors
                .retain(|a| a.id != VisualActorId::PartyFollower);
        }
    };
    let Ok(snapshot) = readonly_companion_snapshot(shell) else {
        clear(frame);
        return;
    };
    let Some(lead) = snapshot
        .party
        .slots
        .first()
        .filter(|slot| follower_allowed_on_map(shell, &frame.map_id, &slot.pokemon))
    else {
        follower.trail = PartyFollowerTrail::default();
        clear(frame);
        return;
    };
    let Some(player) = frame.actors.iter().find(|a| a.id == VisualActorId::Player) else {
        clear(frame);
        return;
    };
    let facing = player.facing.unwrap_or(Vec2::NEG_Y);
    // Both views store the trail relative to the northwest map corner.
    let scroll = frame.center
        - (frame.grid_origin.as_vec2() + frame.grid_size.as_vec2() * 0.5)
            * frame.tile_size
            * Vec2::new(1., -1.);
    let leader = crystal_voxel_view::actor_foot(player) - scroll;
    let sprite_size = frame.tile_size.y * 2.0;
    let species = if lead.pokemon.is_egg {
        "EGG"
    } else {
        &lead.pokemon.species.id
    };
    let asset_id = pokemon_asset_id_for_dvs(species, lead.pokemon.dvs);
    let form = (species == "UNOWN").then(|| asset_id.to_ascii_uppercase());
    let species = form.as_deref().unwrap_or(species);
    prepare_regional_species(&shell.asset_root, species);
    let gap = dimensions
        .and_then(|dimensions| {
            crystal_voxel_view::pokemon_following_distance(frame, species, dimensions)
        })
        .unwrap_or(sprite_size);
    // Keep recording while the lead is the mount. A newly selected lead
    // inherits the actual water trail instead of cutting from the old shore.
    follower.trail.rebase(frame);
    let overworld = shell.shell.session().overworld();
    let seed_clear = !follower
        .trail
        .needs_reset(&frame.map_id, leader, sprite_size)
        || (overworld.map.name == frame.map_id.as_ref()
            && facing.abs_diff_eq(visual_facing(overworld.player.facing), 0.001)
            && party_follower_seed_is_clear(overworld, (gap / sprite_size).ceil() as u32));
    let Some(foot) =
        follower
            .trail
            .follow(&frame.map_id, leader, facing, gap, sprite_size, seed_clear)
    else {
        follower.trace(|| {
            format!("{species}: waiting for {gap:.3}px of clear trail (seed_clear={seed_clear})")
        });
        clear(frame);
        return;
    };
    let heading = follower.trail.attend(leader, delta);
    let foot = foot + scroll;
    if matches!(
        rendered.player_sprite_mode,
        Some(MovementMode::Surf | MovementMode::SurfPika)
    ) && visible_lead_is_surf_actor(&snapshot)
    {
        clear(frame);
        return;
    }
    let shiny = !lead.pokemon.is_egg && visible_pokemon_is_shiny(&lead.pokemon);
    if follower
        .art
        .as_ref()
        .is_none_or(|(id, appearance, _, _)| id != &asset_id || *appearance != shiny)
    {
        let texture = match load_pokemon_frame(
            &shell.asset_root,
            &asset_id,
            PokemonSpriteSide::Front,
            shiny,
            images,
        ) {
            Ok(texture) => texture,
            Err(error) => {
                follower.trace(|| format!("{species}: cannot load {asset_id}: {error:#}"));
                clear(frame);
                return;
            }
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
                clear(frame);
                return;
            };
            Some(crystal_render_api::VisualPokemonModelPalette { normal, appearance })
        } else {
            None
        };
        follower.art = Some((asset_id, shiny, texture, palette));
    }
    follower.trace(|| format!("{species}: published with {gap:.3}px trail gap"));
    let (_, _, texture, palette) = follower.art.as_ref().expect("follower art loaded above");
    // Exact models use the existing species resolver; every other species
    // keeps its own pack front sprite as the ordinary card fallback.
    let actor = VisualActor {
        id: VisualActorId::PartyFollower,
        source_id: Arc::from(format!("species:{species}:icon_monster")),
        model_palette: *palette,
        texture: texture.handle.clone(),
        center: foot + Vec2::Y * sprite_size * 0.5,
        size: Vec2::splat(sprite_size),
        flip_x: false,
        above_priority: false,
        facing: Some(heading),
    };
    follower.contact = companion::Contact::visible(
        &follower.trail.map,
        &snapshot,
        foot - scroll - leader,
        sprite_size,
    );
    if let Some(index) = frame.actors.iter().position(|a| a.id == actor.id) {
        if frame.actors[index] != actor {
            frame.actors[index] = actor;
        }
    } else {
        frame.actors.push(actor);
    }
}

#[cfg(test)]
mod party_follower_tests {
    use super::*;
    use crystal_render_api::{VisualSourceRegion, VisualWorldFrame};

    fn connected_frame(map: &str, neighbor: &str, origin: IVec2) -> VisualWorldFrame {
        VisualWorldFrame {
            map_id: map.into(),
            tile_size: Vec2::splat(8.0),
            grid_size: UVec2::splat(64),
            source_regions: Arc::from([
                VisualSourceRegion {
                    map_id: map.into(),
                    origin: IVec2::ZERO,
                    size: UVec2::splat(40),
                },
                VisualSourceRegion {
                    map_id: neighbor.into(),
                    origin,
                    size: UVec2::splat(40),
                },
            ]),
            ..Default::default()
        }
    }

    #[test]
    fn party_follower_preserves_bends_on_all_four_connected_crossings() {
        for axis in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let before = connected_frame("A", "B", axis * 40);
            let mut after = connected_frame("B", "A", -axis * 40);
            after.grid_origin = IVec2::new(4, 8);
            after.center = Vec2::new(12.0, -56.0);
            let travel = axis.as_vec2() * Vec2::new(1.0, -1.0);
            let tangent = travel.perp();
            let corner = Vec2::new(160.0, -160.0) + travel * 152.0;
            let mut trail = PartyFollowerTrail::default();
            trail.rebase(&before);
            assert_eq!(
                trail.follow("A", corner, tangent, 28.0, 16.0, true),
                Some(corner - tangent * 28.0)
            );
            // The trainer crossed the seam, but the companion still has
            // twelve pixels left on the original leg of the path.
            trail.rebase(&after);
            let corner = corner - travel * 320.0;
            let leader = corner + travel * 16.0;
            assert!(!trail.needs_reset("B", leader, 16.0));
            assert_eq!(
                trail.follow("B", leader, travel, 28.0, 16.0, false),
                Some(corner - tangent * 12.0)
            );
            assert_eq!(trail.facing, tangent);
            trail.rebase(&after);
            assert_eq!(
                trail.follow("B", leader + travel * 16.0, travel, 28.0, 16.0, false),
                Some(corner + travel * 4.0)
            );
            assert_eq!(trail.facing, travel);
        }
    }

    #[test]
    fn party_follower_requires_reciprocal_placement_matching_scale_and_a_nearby_step() {
        let before = connected_frame("A", "B", IVec2::X * 40);
        let after = connected_frame("B", "A", IVec2::NEG_X * 40);
        let mut resized = connected_frame("B", "A", IVec2::NEG_X * 40);
        resized.tile_size *= 2.0;
        let inconsistent = connected_frame("B", "A", IVec2::NEG_X * 39);
        for (frame, x) in [(&inconsistent, 8.0), (&resized, 8.0), (&after, 200.0)] {
            let mut trail = PartyFollowerTrail::default();
            trail.rebase(&before);
            let start = Vec2::X * 312.0;
            assert!(
                trail
                    .follow("A", start, Vec2::X, 16.0, 16.0, true)
                    .is_some()
            );
            trail.rebase(frame);
            let leader = Vec2::X * x;
            assert!(trail.needs_reset("B", leader, 16.0));
            assert_eq!(trail.follow("B", leader, Vec2::X, 16.0, 16.0, false), None);
        }
    }

    #[test]
    fn party_follower_looks_at_the_trainer_only_after_settling_at_a_bend() {
        let mut trail = PartyFollowerTrail::default();
        assert!(
            trail
                .follow("A", Vec2::ZERO, Vec2::X, 16.0, 16.0, true)
                .is_some()
        );
        for distance in [4.0, 8.0, 12.0] {
            let leader = Vec2::Y * distance;
            let foot = Vec2::X * (distance - 16.0);
            assert_eq!(
                trail.follow("A", leader, Vec2::Y, 16.0, 16.0, true),
                Some(foot)
            );
            assert_eq!(trail.attend(leader, 0.1), Vec2::X);
            // A slow host frame and a brief gap in published steps are
            // insufficient to trigger a turn. A real pause works each time.
            for delta in [1.0, 0.1, 0.1] {
                assert_eq!(
                    trail.follow("A", leader, Vec2::X, 16.0, 16.0, true),
                    Some(foot)
                );
                assert_eq!(trail.attend(leader, delta), Vec2::X);
            }
            let gaze = (leader - foot).normalize();
            for _ in 0..3 {
                assert_eq!(
                    trail.follow("A", leader, Vec2::X, 16.0, 16.0, true),
                    Some(foot)
                );
                assert!(trail.attend(leader, 0.1).abs_diff_eq(gaze, 0.001));
                assert_eq!(trail.facing, Vec2::X);
            }
        }
    }

    #[test]
    fn party_follower_keeps_valid_facing_when_the_trainer_doubles_back() {
        let mut trail = PartyFollowerTrail::default();
        let leader = Vec2::NEG_X * 8.0;
        assert!(
            trail
                .follow("A", Vec2::ZERO, Vec2::X, 16.0, 16.0, true)
                .is_some()
        );
        for _ in 0..8 {
            assert_eq!(
                trail.follow("A", leader, Vec2::NEG_X, 16.0, 16.0, true),
                Some(leader)
            );
            assert_eq!(trail.attend(leader, 0.1), Vec2::X);
        }
    }

    #[test]
    fn party_follower_tracks_corners_stops_and_resets_on_warps() {
        let mut trail = PartyFollowerTrail::default();
        assert_eq!(
            trail
                .follow("Route", Vec2::ZERO, Vec2::X, 16., 16., true)
                .unwrap(),
            Vec2::new(-16., 0.)
        );
        assert_eq!(
            trail
                .follow("Route", Vec2::new(16., 0.), Vec2::X, 16., 16., true)
                .unwrap(),
            Vec2::ZERO
        );
        assert_eq!(
            trail
                .follow("Route", Vec2::new(16., 8.), Vec2::Y, 16., 16., true)
                .unwrap(),
            Vec2::new(8., 0.)
        );
        assert_eq!(trail.facing, Vec2::X);
        assert_eq!(
            trail
                .follow("Route", Vec2::new(16., 16.), Vec2::Y, 16., 16., true)
                .unwrap(),
            Vec2::new(16., 0.)
        );
        assert_eq!(
            trail
                .follow("Route", Vec2::new(16., 16.), Vec2::NEG_X, 16., 16., true)
                .unwrap(),
            Vec2::new(16., 0.)
        );
        assert_eq!(
            trail
                .follow("House", Vec2::new(32., 32.), Vec2::NEG_Y, 16., 16., true)
                .unwrap(),
            Vec2::new(32., 48.)
        );
        assert_eq!(
            trail
                .follow("House", Vec2::new(320., 32.), Vec2::X, 16., 16., true)
                .unwrap(),
            Vec2::new(304., 32.)
        );
    }

    #[test]
    fn party_follower_history_stays_bounded_over_long_walks() {
        let mut trail = PartyFollowerTrail::default();
        for x in 0..10000 {
            let leader = Vec2::new(x as f32, 0.);
            assert_eq!(
                trail
                    .follow("Route", leader, Vec2::X, 16., 16., true)
                    .unwrap(),
                leader - Vec2::X * 16.
            );
            assert!(trail.points.len() <= 18);
        }
    }

    #[test]
    fn party_follower_larger_body_waits_for_history_and_does_not_mask_teleports() {
        let mut trail = PartyFollowerTrail::default();
        assert_eq!(
            trail.follow("Route", Vec2::ZERO, Vec2::X, 16., 16., true),
            Some(-Vec2::X * 16.)
        );
        // Switching to a larger animal must not invent an older path.
        assert_eq!(
            trail.follow("Route", Vec2::X * 8., Vec2::X, 48., 16., true),
            None
        );
        assert_eq!(
            trail.follow("Route", Vec2::X * 24., Vec2::X, 48., 16., true),
            None
        );
        assert_eq!(
            trail.follow("Route", Vec2::X * 32., Vec2::X, 48., 16., true),
            Some(-Vec2::X * 16.)
        );
        // Reset uses gameplay step distance, not this animal's longer gap.
        assert_eq!(
            trail.follow("Route", Vec2::X * 80., Vec2::X, 48., 16., false),
            None
        );
        assert_eq!(
            trail.follow("Route", Vec2::X * 96., Vec2::X, 48., 16., true),
            None
        );
    }

    #[test]
    fn party_follower_fractional_body_gap_stays_visible_when_the_trainer_stops() {
        for gap in [19.37, 78.12345, 156.27] {
            let mut trail = PartyFollowerTrail::default();
            let start = Vec2::new(1280.123, -1024.321);
            assert!(
                trail
                    .follow("Route", start, Vec2::Y, gap, 64., true)
                    .is_some()
            );
            for tick in 1..100 {
                let leader = start + Vec2::Y * (tick as f32 * 0.73);
                let foot = trail
                    .follow("Route", leader, Vec2::Y, gap, 64., true)
                    .expect("recorded fractional trail remains complete");
                for _ in 0..4 {
                    let stopped = trail
                        .follow("Route", leader, Vec2::Y, gap, 64., true)
                        .expect("stopping must not hide the companion");
                    assert!(stopped.distance(foot) < 0.001);
                }
            }
        }
    }
}
