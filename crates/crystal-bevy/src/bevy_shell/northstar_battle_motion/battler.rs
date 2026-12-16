//! Display-only poses for intact pictures. Move scripts still own the anchor,
//! visibility, clips, palette effects, and every row of a split picture.

use std::collections::HashMap;

use bevy::asset::AssetId;
use bevy::prelude::{Assets, Component, Handle, Image, Local, Query, Res, ResMut, Sprite, Time};

use super::eyes::{self, Eye};
use super::poses::{Motion, Pose};
use super::{gesture, hit_age};
use crate::bevy_shell::{BevyRuntimeShell, PokemonSpriteSide, northstar_opening};

#[derive(Component)]
pub(in crate::bevy_shell) struct Battler {
    source: Handle<Image>,
    back: bool,
    motion: Motion,
    phase: u64,
    eyes: &'static [Eye],
}

impl Battler {
    pub(in crate::bevy_shell) fn new(
        species: &str,
        side: PokemonSpriteSide,
        source: &Handle<Image>,
    ) -> Self {
        let back = side == PokemonSpriteSide::Back;
        // Two members of the same species should not breathe in unison.
        let phase = species
            .bytes()
            .fold(if back { 19 } else { 0 }, |seed, byte| {
                (seed * 31 + u64::from(byte)) % 89
            });
        Self {
            source: source.clone(),
            back,
            motion: Motion::for_species(species),
            phase: phase * 43,
            eyes: eyes::placement(species, back),
        }
    }

    fn pose(&self, shell: &BevyRuntimeShell, millis: u64) -> Pose {
        if let Some(animation) = shell.visible_move_animations.front().filter(|a| a.started) {
            // A far-side hit is on the front picture during a player's move.
            // Contact closes the eyes and compresses the stance, including on
            // repeated strikes. The authored displacement runs independently.
            if animation.player_move != self.back
                && animation.frame.saturating_add(1) < animation.total_frames
            {
                let start = gesture(animation).map_or(0, |(cue, _)| cue.frame);
                if let Some(age) = hit_age(animation, start) {
                    return self.motion.flinch(age, self.back);
                }
            }
            return Pose::default();
        }
        self.motion
            .idle(millis + self.phase, self.back, !self.eyes.is_empty())
    }
}

#[derive(Default)]
struct Pictures {
    source: Option<AssetId<Image>>,
    poses: HashMap<Pose, Handle<Image>>,
}

impl Pictures {
    fn frame(
        &mut self,
        actor: &Battler,
        pose: Pose,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        if self.source != Some(actor.source.id()) {
            self.source = Some(actor.source.id());
            self.poses.clear();
        }
        if let Some(handle) = self.poses.get(&pose) {
            return Some(handle.clone());
        }
        let width = if actor.back { 48 } else { 56 };
        let mut image = images.get(&actor.source)?.clone();
        if image.width() as usize != width || image.height() as usize != width {
            return None;
        }
        let pixels = image.data.as_deref_mut()?.as_chunks_mut::<4>().0;
        if pixels.len() != width * width {
            return None;
        }
        pose.draw(pixels, width, actor.eyes);
        let handle = images.add(image);
        self.poses.insert(pose, handle.clone());
        Some(handle)
    }
}

#[derive(Default)]
pub(in crate::bevy_shell) struct Cache {
    sides: [Pictures; 2],
    motion_sample: Option<u64>,
    still: bool,
}

pub(in crate::bevy_shell) fn animate(
    time: Res<Time>,
    shell: Res<BevyRuntimeShell>,
    mut sprites: Query<(&Battler, &mut Sprite)>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<Cache>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    let battle = shell.cached_snapshot.as_ref().is_some_and(|(_, snapshot)| {
        snapshot.overworld.map_name.starts_with("Mn")
            && snapshot
                .battle
                .as_ref()
                .is_some_and(|battle| !battle.is_double)
    });
    if !battle && cache.motion_sample.is_some() {
        *cache = Cache::default();
    }
    if sprites.is_empty() {
        return;
    }
    let now = time.elapsed();
    if battle && cache.motion_sample != Some(now.as_secs()) {
        cache.motion_sample = Some(now.as_secs());
        cache.still = northstar_opening::prefers_reduced_motion();
    }
    #[cfg(feature = "voxel-view")]
    let battle = battle && !settings.is_some_and(|s| s.enabled);
    let moving = battle
        && !cache.still
        && shell.visible_battle_transition.is_none()
        && shell.visible_battle_sliding_intro.is_none()
        && shell.visible_capture_animation.is_none()
        && shell.visible_send_out_animation.is_none()
        && shell.visible_trainer_exit_animation.is_none()
        && shell.visible_frontpic_animation.is_none();
    for (actor, mut sprite) in &mut sprites {
        let handle = if moving {
            let pose = actor.pose(&shell, now.as_millis() as u64);
            if pose != Pose::default() {
                cache.sides[usize::from(actor.back)].frame(actor, pose, &mut images)
            } else {
                None
            }
        } else {
            None
        };
        let picture = handle.as_ref().unwrap_or(&actor.source);
        if &sprite.image != picture {
            sprite.image = picture.clone();
        }
    }
}
