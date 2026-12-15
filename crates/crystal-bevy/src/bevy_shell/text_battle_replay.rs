// Presentation-only projection of the existing authored timeline/object VM.
// No controller ticks, audio device, generic guessed projectile paths or exports.
fn render_text_battle_replay(
    asset_root: &AssetRoot,
    snapshot: &RuntimeShellSnapshot,
    mut animation: VisibleMoveAnimation,
) -> Result<VisibleBattleReplay> {
    let mut objects = TextBattleObjects::new(&snapshot.presentation.battle_anim_bundle, &animation)?;
    let mut frames = Vec::new();
    // 20 visual frames/sec, <=4 seconds. Long source scripts are sampled, not
    // run by a UI timer. Completion already happened in the game controller.
    let stride = animation.total_frames.div_ceil(80).max(3);
    for tick in (0..animation.total_frames.min(600)).step_by(usize::from(stride)) {
        animation.frame = tick;
        let (player, enemy) = visible_move_battler_offsets(Some(&animation));
        let screen = visible_move_screen_offset(Some(&animation));
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let offset = |v: Vec3| [((v.x + screen.x) / scale) as i16, (-(v.y + screen.y) / scale) as i16];
        frames.push(VisibleBattleReplayFrame {
            player_offset: offset(player),
            enemy_offset: offset(enemy),
            pieces: objects.sample(asset_root, snapshot, &animation, None)?,
            doubles: None,
        });
    }
    Ok(VisibleBattleReplay { animation_label: animation.animation_label, frames })
}

fn render_double_battle_replay(
    shell: &BevyRuntimeShell,
    clip: &double_motion::DoubleClip,
) -> Result<VisibleBattleReplay> {
    use crystal_tui_view::{DoubleReplayFrame, DoubleReplayParticle, DoubleReplayPose};

    let mut clip = clip.clone();
    let animation_label = clip.animation.as_ref().map_or_else(
        || clip.move_id.clone().unwrap_or_else(|| "DoubleBattle".to_owned()),
        |animation| animation.animation_label.clone(),
    );
    let mut objects = clip.program().and_then(|animation| {
        TextBattleObjects::new(&clip.before.presentation.battle_anim_bundle, animation).ok()
    });
    // Include the endpoint so the last HP value and outgoing pose are both seen.
    let total = clip.total.max(1);
    let count = (total.div_ceil(3) + 1).min(80);
    let mut frames = Vec::with_capacity(count as usize);
    let hide_allies = clip.opening && clip.send_out[0];
    for index in 0..count {
        clip.seek(index * total / (count - 1));
        let mut board = DoubleReplayFrame::capture(clip.scene(), double_motion::CENTERS, hide_allies)
            .context("double battle replay scene")?;
        board.actor = clip.actor;
        board.targets = clip.targets;
        board.poses = std::array::from_fn(|position| {
            let pose = clip.pose(position);
            DoubleReplayPose {
                offset: pose.offset,
                scale: pose.scale,
                flash: pose.flash,
                hp: clip.hp(position),
                fainting: clip.fainted[position],
            }
        });
        board.particles = clip.particles().into_iter().map(|particle| DoubleReplayParticle {
            center: particle.center,
            color: particle.color,
            radius: particle.radius,
        }).collect();

        // Missing object art must not discard movement, HP or release effects.
        let mut pieces = Vec::new();
        if let (Some(renderer), Some(animation)) = (&mut objects, clip.program())
            && animation.frame < 600
        {
            match renderer.sample(&shell.asset_root, clip.scene(), animation, Some(&clip)) {
                Ok(rendered) => pieces = rendered,
                Err(_) => objects = None,
            }
        }
        for piece in &mut pieces {
            piece.projected_centers = clip.project([
                f32::from(piece.x) + f32::from(piece.width) * 0.5,
                f32::from(piece.y) + f32::from(piece.height) * 0.5,
            ]);
        }
        frames.push(VisibleBattleReplayFrame {
            pieces,
            doubles: Some(board),
            ..Default::default()
        });
    }
    Ok(VisibleBattleReplay { animation_label, frames })
}

struct TextBattleObjects {
    bundle: serde_json::Value,
    playback: VisibleBattleObjects,
    art: RenderedTilesetArt,
    images: Assets<Image>,
}

impl TextBattleObjects {
    fn new(json: &str, animation: &VisibleMoveAnimation) -> Result<Self> {
        let bundle = serde_json::from_str(json)?;
        let playback = new_visible_battle_objects(&bundle, animation)?;
        Ok(Self {
            bundle,
            playback,
            art: RenderedTilesetArt::default(),
            images: Assets::default(),
        })
    }

    fn sample(
        &mut self,
        asset_root: &AssetRoot,
        snapshot: &RuntimeShellSnapshot,
        animation: &VisibleMoveAnimation,
        clip: Option<&double_motion::DoubleClip>,
    ) -> Result<Vec<VisibleBattleReplayPiece>> {
        let Self { bundle, playback, art, images } = self;
        advance_visible_battle_objects(playback, bundle, animation)?;
        let battler_palettes = visible_battle_object_battler_palettes(
            snapshot, asset_root, animation, &playback.slots, clip)?;
        let mut pieces = Vec::new();
        let mut palettes = visible_battle_dmg_palette_registers(Some(animation));
        if let Some((tick, value)) = playback.obp0_write
            && palettes.obp0_write_frame.is_none_or(|frame| tick >= u32::from(frame))
        { palettes.obp0 = value; }
        for (slot, live) in playback.slots.iter().enumerate() {
            let Some(live) = live else { continue; };
            if live.oam.entries.is_empty() { continue; }
            let VisibleMoveObjectCommand::Spawn { object_id, .. } = &animation.object_events[live.event_index].command else { continue; };
            let object = &bundle["objects"][object_id];
            let source_frame = bundle["framesets"][live.frameset].as_array()
                .and_then(|frames| frames.get(live.frame)).context("replay source frameset")?;
            let palette = battle_object_palette_name(live.bytes[5] & 7)?;
            let rendered = battle_anim_rendered_frame_with_battler_palettes(art, bundle, asset_root,
                object_id, object, live.frameset, live.frame, source_frame,
                !animation.player_move, false, false, Some(palette),
                palettes.obp0, palettes.obp1, Some(&live.oam), &battler_palettes, None, images)?;
            let image = images.get(&rendered.sprite.handle).context("replay source image")?;
            pieces.push(VisibleBattleReplayPiece {
                x: (live.oam.origin.0 - 8 + i32::from(rendered.offset_x)) as i16,
                y: (live.oam.origin.1 - 16 + i32::from(rendered.offset_y)
                    + visible_rollout_object_y_offset(animation, slot)) as i16,
                width: image.texture_descriptor.size.width as u16,
                height: image.texture_descriptor.size.height as u16,
                rgba: image.data.clone().unwrap_or_default(),
                projected_centers: Vec::new(),
            });
        }
        Ok(pieces)
    }
}
