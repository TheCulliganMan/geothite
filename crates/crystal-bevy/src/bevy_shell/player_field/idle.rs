//! Short pauses between steps. A direction change, new outfit, or new
//! sprite source starts a fresh hold and discards the previous drawings.
use bevy::asset::AssetId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Assets, Handle, Image, Local, Res, ResMut, Time};
use crystal_core::player_appearance::PlayerAppearance;
use image::RgbaImage;

use super::super::{
    BevyRuntimeShell, PlayerSpriteFrames, RenderedViewport, SOURCE_TILE_SIZE, TILE_SIZE,
    northstar_cast, northstar_opening,
};

#[derive(Default)]
struct Hold {
    source: Option<AssetId<Image>>,
    since: u64,
    poses: [Option<Handle<Image>>; 3],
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
            || view.player_sprite_walking != Some(false)
            || !view
                .map_name
                .as_deref()
                .is_some_and(|m| m.starts_with("Mn"))
            || shell.visible_script_movement.is_some()
            || shell.visible_battle_transition.is_some()
            || shell.player_canoe_shore_step.is_some()
        {
            self.hold.source = None;
            return None;
        }
        let now = self.time.elapsed().as_millis() as u64;
        let source = Some(frames.standing.id());
        if self.hold.source != source {
            *self.hold = Hold {
                source,
                since: now,
                ..Hold::default()
            };
        }
        let ms = now.saturating_sub(self.hold.since) % 13700;
        let blink = matches!(ms, 1980..=2100 | 5420..=5540 | 5670..=5770 | 10120..=10250);
        let collar = (9860..=10480).contains(&ms);
        if !(blink || collar) || northstar_opening::prefers_reduced_motion() {
            return None;
        }
        let facing = view.player_sprite_facing?;
        let index = usize::from(blink) + 2 * usize::from(collar) - 1;
        let slot = &mut self.hold.poses[index];
        if slot.is_none() {
            let (_, snapshot) = shell.cached_snapshot.as_ref()?;
            let look = snapshot.trainer.player_appearance.unwrap_or_else(|| {
                PlayerAppearance::field_lead(frames.source_id.as_ref() == "kris")
            });
            let rgba = look.resting_sprite(facing, blink, collar);
            let image = RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16×16 idle player");
            *slot = Some(
                northstar_cast::upload(
                    image,
                    TILE_SIZE / SOURCE_TILE_SIZE as f32,
                    &mut self.images,
                )
                .handle,
            );
        }
        slot.as_ref()
    }
}
