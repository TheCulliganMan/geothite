//! Local drawings keyed to the real action, or the pause between steps.
use std::collections::HashMap;

use bevy::asset::AssetId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Assets, Handle, Image, Local, Res, ResMut, Time};
use crystal_core::player_appearance::{FieldGesture, PlayerAppearance};
use crystal_core::world::map::TilePosition;
use image::RgbaImage;

use super::super::{
    BevyRuntimeShell, PlayerSpriteFrames, RenderedViewport, SOURCE_TILE_SIZE, TILE_SIZE,
    VisibleStationaryMovementEffect, northstar_cast, northstar_opening,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Drawing {
    Rest { blink: bool, collar: bool, exhale: bool },
    Action(FieldGesture),
}

#[derive(Default)]
struct Hold {
    source: Option<AssetId<Image>>,
    since: u64,
    poses: HashMap<Drawing, Handle<Image>>,
    sample: Option<u64>,
    still: bool,
    pickup: Pickup,
}

#[derive(Default)]
struct Pickup {
    map: String,
    revision: Option<u64>,
    collected: usize,
    started: Option<(TilePosition, u64)>,
}

impl Pickup {
    // A bag change could be a gift, shopping or item use. Only a new field
    // receipt can trigger the reach. Seed on arrival so loading an existing
    // save, changing maps and declining a pickup never replay the gesture.
    fn observe(&mut self, shell: &BevyRuntimeShell, now: u64) {
        let Some((revision, snapshot)) = &shell.cached_snapshot else { return };
        if self.revision == Some(*revision) {
            return;
        }
        let name = &snapshot.overworld.map_name;
        let Some(room) = shell.shell.runtime().data().maps.get(name) else { return };
        let collected = room.script_field_pickups.iter()
            .filter(|p| matches!(p.command.as_str(), "itemball" | "hiddenitem"))
            .filter_map(|p| p.event_flag.as_deref())
            .filter(|flag| snapshot.progression.active_event_flags.contains(*flag))
            .count();
        if self.map != *name {
            self.map.clone_from(name);
            self.started = None;
        } else if collected > self.collected {
            self.started = Some((snapshot.overworld.tile, now));
        }
        self.revision = Some(*revision);
        self.collected = collected;
    }
}

fn action(shell: &BevyRuntimeShell, pickup: &Pickup, now: u64, still: bool) -> Option<FieldGesture> {
    use FieldGesture::*;

    if let Some(cut) = shell.visible_cut_animation.as_ref().filter(|_| shell.field_notice.is_none()) {
        return match cut.frame {
            _ if still => Some(CutSweep),
            0..=4 => Some(CutWindup),
            5..=10 => Some(CutSweep),
            11..=19 => Some(CutFollow),
            _ => None,
        };
    }
    // The target rock, rather than the lead, can own the movement program.
    if let Some(movement) = &shell.visible_script_movement
        && movement.active_stationary_effect == Some(VisibleStationaryMovementEffect::RockSmash)
    {
        let total = movement.active_stationary_duration.max(1);
        let elapsed = total.saturating_sub(movement.hold_frames_remaining);
        return Some(match u32::from(elapsed) * 10 / u32::from(total) {
            _ if still => SmashBrace,
            0..=2 => SmashLift,
            3..=6 => SmashDrop,
            _ => SmashBrace,
        });
    }
    let (tile, start) = pickup.started?;
    if still || tile != shell.shell.session().overworld().player.tile {
        return None;
    }
    match now.saturating_sub(start) {
        0..=149 => Some(CollectReach),
        150..=419 => Some(CollectLift),
        420..=599 => Some(CollectStow),
        _ => None,
    }
}

#[derive(SystemParam)]
pub(in crate::bevy_shell) struct Idle<'w, 's> {
    hold: Local<'s, Hold>,
    time: Res<'w, Time>,
    images: ResMut<'w, Assets<Image>>,
    #[cfg(feature = "voxel-view")]
    settings: Option<Res<'w, crystal_voxel_view::VoxelViewSettings>>,
}

impl Idle<'_, '_> {
    pub(in crate::bevy_shell) fn pose(
        &mut self,
        shell: &BevyRuntimeShell,
        view: &RenderedViewport,
        frames: &PlayerSpriteFrames,
    ) -> Option<&Handle<Image>> {
        #[cfg(feature = "voxel-view")]
        if self.settings.as_ref().is_some_and(|s| s.enabled) {
            return None;
        }
        if frames.strides.is_none()
            || !matches!(frames.source_id.as_ref(), "chris" | "kris")
            || view.title_active
            || !view
                .map_name
                .as_deref()
                .is_some_and(|m| m.starts_with("Mn"))
            || shell.visible_battle_transition.is_some()
            || shell.player_canoe_shore_step.is_some()
        {
            if self.hold.source.is_some() {
                *self.hold = Hold::default();
            }
            return None;
        }
        let now = self.time.elapsed().as_millis() as u64;
        let source = Some(frames.standing.id());
        if self.hold.source != source {
            self.hold.source = source;
            self.hold.since = now;
            self.hold.poses.clear();
        }
        let (revision, snapshot) = shell.cached_snapshot.as_ref()?;
        if *revision != shell.snapshot_revision
            || view.map_name.as_deref() != Some(snapshot.overworld.map_name.as_str())
            || snapshot.battle.is_some()
        {
            return None;
        }
        if self.hold.sample != Some(now / 1000) {
            self.hold.still = northstar_opening::prefers_reduced_motion();
            self.hold.sample = Some(now / 1000);
        }
        self.hold.pickup.observe(shell, now);
        let drawing = if let Some(gesture) = action(shell, &self.hold.pickup, now, self.hold.still) {
            self.hold.since = now;
            Drawing::Action(gesture)
        } else {
            if view.player_sprite_walking != Some(false)
                || shell.visible_script_movement.is_some()
                || shell.visible_cut_animation.is_some()
                || shell.start_menu_cursor.is_some()
                || snapshot.ui.menu.is_some()
                || snapshot.ui.text_window_open
                || shell.screen_fade.is_some()
                || self.hold.still
            {
                self.hold.since = now;
                return None;
            }
            let age = now.saturating_sub(self.hold.since);
            let ms = age % 13700;
            let blink = matches!(ms, 1980..=2100 | 5420..=5540 | 5670..=5770 | 10120..=10250);
            let collar = (9860..=10480).contains(&ms);
            let exhale = (1280..2150).contains(&(age % 3800)) && !collar;
            if !(blink || collar || exhale) {
                return None;
            }
            Drawing::Rest { blink, collar, exhale }
        };
        let facing = view.player_sprite_facing?;
        let entry = self.hold.poses.entry(drawing).or_insert_with(|| {
            let look = snapshot.trainer.player_appearance.unwrap_or_else(|| {
                PlayerAppearance::field_lead(frames.source_id.as_ref() == "kris")
            });
            let rgba = match drawing {
                Drawing::Action(gesture) => look.gesture_sprite(facing, gesture),
                Drawing::Rest { blink, collar, exhale } => {
                    let mut rgba = look.resting_sprite(facing, blink, collar);
                    if exhale {
                        rgba.copy_within(..12 * 64, 64);
                        rgba[..64].fill(0);
                    }
                    rgba
                }
            };
            let image = RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16×16 field player");
            northstar_cast::upload(image, TILE_SIZE / SOURCE_TILE_SIZE as f32, &mut self.images)
                .handle
        });
        Some(entry)
    }
}
