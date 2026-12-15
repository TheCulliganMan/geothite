//! Finite doubles presentation. Clips belong to specific narration pages;
//! neither the renderer nor the replay timer can run a battle action.

mod geometry;

use std::collections::VecDeque;
use std::sync::Arc;

use anyhow::Result;
use crystal_core::battle::doubles::DoubleScene;
use crystal_core::battle::turn::BattleSide;
use crystal_core::state::BattleScene;
use crystal_runtime::RuntimeShellSnapshot;

use super::{
    BevyRuntimeShell, SOURCE_TILE_SIZE, TILE_SIZE, VisibleMoveAnimation,
    mark_runtime_presentation_dirty, queue_visible_battle_sound_effect,
    queue_visible_pokemon_animation_cry, queue_visible_pokemon_cry,
    queue_visible_shell_sound_effect, queue_visible_slow_cry, render_double_battle_replay,
    visible_move_animation_definition_with_substitute, visible_move_battler_offsets,
    visible_move_battler_visibility, visible_move_screen_offset,
};
use geometry::Motion;
pub(super) use geometry::{CENTERS, Particle, Pose};

#[derive(Default)]
pub(super) struct Timeline {
    playing: Option<Box<DoubleClip>>,
    pending: VecDeque<DoubleClip>,
}

#[derive(Clone)]
pub(super) struct DoubleClip {
    pub before: Arc<RuntimeShellSnapshot>,
    pub after: Arc<RuntimeShellSnapshot>,
    pub actor: Option<usize>,
    pub targets: [bool; 4],
    pub send_out: [bool; 4],
    pub recall: [bool; 4],
    pub fainted: [bool; 4],
    pub move_id: Option<String>,
    pub move_type: Option<String>,
    pub animation: Option<VisibleMoveAnimation>,
    pub frame: u32,
    pub total: u32,
    pub opening: bool,
    initial_hp: [u16; 4],
    final_hp: [u16; 4],
}

// Core orders the player side first. All three painters use screen order.
fn mask(slots: &[usize]) -> [bool; 4] {
    std::array::from_fn(|index| slots.contains(&(index ^ 2)))
}

fn source_animation(
    scene: &DoubleScene,
    snapshot: &RuntimeShellSnapshot,
) -> Option<VisibleMoveAnimation> {
    let id = scene.move_id.as_deref()?;
    let actor = scene.actor? ^ 2;
    let battle = snapshot.battle.as_ref()?;
    let mon = battle.double_formation(&snapshot.party)[actor]?;
    let substitute = matches!(
        battle.double_picture(actor, mon),
        crystal_runtime::RuntimeDoublePicture::Substitute
    );
    let preparing = scene.targets.as_slice() == [actor ^ 2]
        && matches!(
            id,
            "FLY"
                | "DIG"
                | "SOLARBEAM"
                | "SKY_ATTACK"
                | "SKULL_BASH"
                | "RAZOR_WIND"
                | "BIDE"
                | "CURSE"
        );
    let param =
        i32::from(preparing || matches!(id, "SELFDESTRUCT" | "SELF_DESTRUCT" | "EXPLOSION"));
    let (animation_label, total_frames, sound_events, cry_events, object_events, bg_events) =
        visible_move_animation_definition_with_substitute(
            snapshot, id, param, substitute, substitute,
        )?;
    Some(VisibleMoveAnimation {
        trigger_message: String::new(),
        move_id: id.to_owned(),
        animation_label,
        player_move: actor >= 2,
        started: true,
        waiting_for_hp: false,
        frame: 0,
        total_frames,
        sound_events,
        next_sound_event: 0,
        cry_events,
        next_cry_event: 0,
        object_events,
        bg_events,
        actor_species_override: Some(mon.species.id.clone()),
        actor_shiny_override: Some(super::visible_pokemon_is_shiny(mon)),
    })
}

impl DoubleClip {
    fn new(
        scene: &DoubleScene,
        mut before: Arc<RuntimeShellSnapshot>,
        after: Arc<RuntimeShellSnapshot>,
    ) -> Self {
        // On the return strike the move program controls when its user
        // reappears. Leave the earlier page and the other three slots alone.
        if matches!(scene.move_id.as_deref(), Some("FLY" | "DIG"))
            && let Some(actor) = scene.actor
            && scene.targets.as_slice() != [actor]
            && let Some(battle) = Arc::make_mut(&mut before).battle.as_mut()
        {
            match actor {
                0 => battle.player_semi_invulnerable = false,
                2 => battle.enemy_semi_invulnerable = false,
                _ => {
                    let partner = if actor == 1 {
                        &mut battle.player_partner_appearance
                    } else {
                        &mut battle.enemy_partner_appearance
                    };
                    if let Some(form) = partner {
                        form.semi_invulnerable = false;
                    }
                }
            }
        }
        let animation = source_animation(scene, &before);
        let recall = std::array::from_fn(|position| {
            let i = position ^ 2;
            scene.send_out.contains(&i)
                && scene.before_hp[i] > 0
                && scene.before_indices[i] != scene.indices[i]
        });
        let total = if recall.contains(&true) {
            58
        } else if !scene.send_out.is_empty() {
            36
        } else if !scene.fainted.is_empty() {
            26
        } else if let Some(program) = &animation {
            u32::from(program.total_frames).max(20) + 15
        } else if scene.move_id.is_some() {
            44
        } else {
            22
        };
        Self {
            before,
            after,
            animation,
            total,
            recall,
            actor: scene.actor.map(|i| i ^ 2),
            targets: mask(&scene.targets),
            send_out: mask(&scene.send_out),
            fainted: mask(&scene.fainted),
            move_id: scene.move_id.clone(),
            move_type: scene.move_type.clone(),
            frame: 0,
            opening: false,
            initial_hp: std::array::from_fn(|i| scene.before_hp[i ^ 2]),
            final_hp: std::array::from_fn(|i| scene.hp[i ^ 2]),
        }
    }

    pub fn progress(&self) -> f32 {
        self.frame as f32 / self.total.max(1) as f32
    }

    pub fn seek(&mut self, tick: u32) {
        self.frame = tick.min(self.total);
        if let Some(program) = self.animation.as_mut() {
            program.frame = self.frame.min(u32::from(program.total_frames)) as u16;
        }
    }

    fn after_cut(&self) -> bool {
        if self.recall.contains(&true) {
            self.frame * 2 >= self.total
        } else if self.send_out.contains(&true) {
            true
        } else {
            self.frame >= self.total
        }
    }

    fn scene_arc(&self) -> &Arc<RuntimeShellSnapshot> {
        if self.after_cut() {
            &self.after
        } else {
            &self.before
        }
    }

    pub fn scene(&self) -> &RuntimeShellSnapshot {
        self.scene_arc()
    }

    fn impact(&self) -> f32 {
        if self.move_id.is_none() {
            0.15
        } else {
            (1. - 22. / self.total as f32).clamp(0.46, 0.72)
        }
    }

    pub fn hp(&self, position: usize) -> u16 {
        let old = self.initial_hp[position];
        let new = self.final_hp[position];
        if self.send_out[position] {
            return if self.after_cut() { new } else { old };
        }
        let fraction = ((self.progress() - self.impact()) / (0.98 - self.impact())).clamp(0., 1.);
        (f32::from(old) + (f32::from(new) - f32::from(old)) * fraction).round() as u16
    }

    fn motion(&self) -> Motion<'_> {
        Motion {
            actor: self.actor,
            targets: self.targets,
            send_out: self.send_out,
            recall: self.recall,
            fainted: self.fainted,
            element: self.move_type.as_deref(),
            progress: self.progress(),
            damage: std::array::from_fn(|i| self.final_hp[i] < self.initial_hp[i]),
            impact: self.impact(),
            has_objects: self
                .animation
                .as_ref()
                .is_some_and(|a| !a.object_events.is_empty()),
        }
    }

    pub fn pose(&self, slot: usize) -> Pose {
        let mut pose = self.motion().pose(slot);
        let Some(animation) = self.program() else {
            return pose;
        };
        let user = self.actor == Some(slot);
        if user || self.targets[slot] {
            let player = user == animation.player_move;
            let (a, b) = visible_move_battler_offsets(Some(animation));
            let offset = if player { a } else { b };
            let (show_player, show_enemy) = visible_move_battler_visibility(Some(animation));
            if !(if player { show_player } else { show_enemy }) {
                pose.scale = 0.;
            }
            let drift = offset + visible_move_screen_offset(Some(animation));
            let scale = SOURCE_TILE_SIZE as f32 / TILE_SIZE;
            pose.offset[0] += (drift.x * scale).clamp(-16., 16.);
            pose.offset[1] -= (drift.y * scale).clamp(-18., 18.);
        }
        pose
    }

    pub fn program(&self) -> Option<&VisibleMoveAnimation> {
        self.animation.as_ref().filter(|a| a.frame < a.total_frames)
    }

    pub fn project(&self, center: [f32; 2]) -> Vec<[f32; 2]> {
        self.motion().project(center)
    }

    pub fn particles(&self) -> Vec<Particle> {
        self.motion().particles()
    }

    fn species(&self, slot: usize) -> Option<&str> {
        let snapshot = self.scene();
        let mon = snapshot.battle.as_ref()?.double_formation(&snapshot.party)[slot]?;
        Some(&mon.species.id)
    }

    fn sounds(&mut self, shell: &mut BevyRuntimeShell) -> Result<()> {
        if let Some(program) = self.animation.as_mut() {
            while let Some((tick, sound)) = program.sound_events.get(program.next_sound_event) {
                if *tick > program.frame {
                    break;
                }
                program.next_sound_event += 1;
                queue_visible_battle_sound_effect(shell, sound, program.player_move)?;
            }
            while let Some((tick, selector)) = program.cry_events.get(program.next_cry_event) {
                if *tick > program.frame {
                    break;
                }
                program.next_cry_event += 1;
                if let Some(species) = &program.actor_species_override {
                    queue_visible_pokemon_animation_cry(shell, species, *selector)?;
                }
            }
        }
        for slot in 0..4 {
            if self.frame == 1
                && self.fainted[slot]
                && let Some(species) = self.species(slot)
            {
                queue_visible_slow_cry(shell, species)?;
            }
            if !self.send_out[slot] {
                continue;
            }
            let start = if self.recall[slot] {
                self.total / 2
            } else if self.opening && slot % 2 == 1 {
                self.total / 4
            } else {
                0
            };
            if self.frame == start + 7 {
                queue_visible_shell_sound_effect(shell, "SFX_BALL_POOF")?;
            }
            if self.frame == start + 16
                && let Some(species) = self.species(slot)
            {
                queue_visible_pokemon_cry(shell, species, "double_send_out")?;
            }
        }
        Ok(())
    }
}

pub(super) fn active(shell: &BevyRuntimeShell) -> Option<&DoubleClip> {
    shell.double_motion.playing.as_deref()
}

pub(super) fn queue(
    shell: &mut BevyRuntimeShell,
    scene: &DoubleScene,
    before: Arc<RuntimeShellSnapshot>,
    after: Arc<RuntimeShellSnapshot>,
) {
    if after.trainer.options.battle_scene != BattleScene::On {
        return;
    }
    if scene.move_id.is_none()
        && scene.fainted.is_empty()
        && scene.send_out.is_empty()
        && scene.before_hp == scene.hp
    {
        return;
    }
    shell
        .double_motion
        .pending
        .push_back(DoubleClip::new(scene, before, after));
}

// Trigger by the identity of the staged frame, never by matching nicknames
// or strings. Two partners may call the same attack in the same turn.
pub(super) fn start_page(shell: &mut BevyRuntimeShell) {
    let Some(next) = shell.double_motion.pending.front() else {
        return;
    };
    if !shell
        .battle_message_scenes
        .front()
        .is_some_and(|scene| Arc::ptr_eq(scene, &next.after))
    {
        return;
    }
    let Some(clip) = shell.double_motion.pending.pop_front() else {
        return;
    };
    shell.battle_message_scene = Some(Arc::clone(clip.scene_arc()));
    shell.double_motion.playing = Some(Box::new(clip));
    mark_runtime_presentation_dirty(shell);
}

/// Opening narration belongs to a side, so stagger the partners on one clock.
pub(super) fn start_opening(shell: &mut BevyRuntimeShell, side: BattleSide) -> Result<bool> {
    if !shell.shell.session().state().is_double_battle() {
        return Ok(false);
    }
    let snapshot = Arc::new(shell.shell.presentation_snapshot()?);
    if snapshot.trainer.options.battle_scene != BattleScene::On {
        return Ok(true);
    }
    let Some(battle) = &snapshot.battle else {
        return Ok(false);
    };
    let mut event = DoubleScene::default();
    let pair = if side == BattleSide::Player { 0 } else { 2 };
    event.send_out = vec![pair, pair + 1];
    for (position, mon) in battle
        .double_formation(&snapshot.party)
        .into_iter()
        .enumerate()
    {
        event.hp[position ^ 2] = mon.map_or(0, |p| p.hp);
    }
    event.before_hp = event.hp;
    let mut clip = DoubleClip::new(&event, Arc::clone(&snapshot), snapshot);
    clip.opening = true;
    clip.total = 58;
    shell.double_motion.playing = Some(Box::new(clip));
    mark_runtime_presentation_dirty(shell);
    Ok(true)
}

pub(super) fn fast_forward(shell: &mut BevyRuntimeShell) {
    let Some(clip) = active(shell) else {
        return;
    };
    if clip.frame == 0
        && shell
            .text_battle_replays
            .as_ref()
            .is_some_and(|r| r.len() < 4)
        && let Ok(replay) = render_double_battle_replay(shell, clip)
        && let Some(replays) = shell.text_battle_replays.as_mut()
    {
        replays.push(replay);
    }
    if let Some(clip) = shell.double_motion.playing.as_mut() {
        clip.seek(clip.total.saturating_sub(1));
    }
}

pub(super) fn advance(shell: &mut BevyRuntimeShell) {
    let Some(mut clip) = shell.double_motion.playing.take() else {
        return;
    };
    let previous = clip.after_cut();
    clip.seek(clip.frame + 1);
    if !clip.opening {
        super::advance_visible_battle_text_frames(shell, clip.scene(), false, 1);
    }
    // Cosmetic audio cannot retain ownership of the input queue.
    if clip.frame < clip.total
        && let Err(error) = clip.sounds(shell)
    {
        shell
            .last_audio_events
            .push(format!("double battle sound: {error}"));
        super::trim_event_log(&mut shell.last_audio_events);
    }
    if !clip.opening && (clip.after_cut() != previous || clip.frame == clip.total) {
        shell.battle_message_scene = Some(Arc::clone(clip.scene_arc()));
    }
    if clip.frame < clip.total {
        shell.double_motion.playing = Some(clip);
    }
    mark_runtime_presentation_dirty(shell);
}
