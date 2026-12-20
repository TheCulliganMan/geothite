//! One throw on the existing withdrawal clock. The flight is independent
//! of the retreating trainer once the fingers open.

use std::collections::HashMap;

use bevy::asset::AssetId;
use bevy::prelude::{Assets, Commands, Component, Handle, Image, Vec2};
use crystal_core::battle::turn::BattleSide;
use crystal_core::player_appearance::{BackPose, PlayerAppearance};
use crystal_runtime::RuntimeShellSnapshot;

use crate::bevy_shell::{
    BevyRuntimeShell, IntroArtKey, RenderedTilesetArt, VisibleTrainerExitAnimation, ball_art,
    capture_art, classic_send_out_center, northstar_cast, spawn_battle_portrait,
};

const RELEASE: u8 = 12;

// Keep the hand in frame until the throw. The shoulder continues
// forward as the trainer leaves the field under the descending ball.
pub(in crate::bevy_shell) fn throw_offset(tick: u8) -> i8 {
    const STEPS: [i8; 27] = [
        0, 0, 1, 2, 3, 5, 6, 6, 6, 6, 5, 4, 3, 3, 4, 6, 10, 15, 21, 27, 33, 38, 43, 48, 54,
        59, 64,
    ];
    STEPS.get(usize::from(tick)).copied().unwrap_or(64)
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Trainer {
    pub look: PlayerAppearance,
    pub source: Handle<Image>,
}

impl Trainer {
    fn pose(shell: &BevyRuntimeShell, millis: u64) -> BackPose {
        if let Some(exit) = &shell.visible_trainer_exit_animation
            && exit.side == BattleSide::Player
            && exit.send_out_after
        {
            return match exit.frame {
                0..=1 => BackPose::Set,
                2 => BackPose::Fold,
                3..=4 => BackPose::Cross,
                5 => BackPose::Windup,
                6..=8 => BackPose::Load,
                9 => BackPose::Lift,
                10 => BackPose::Drive,
                11 => BackPose::Whip,
                RELEASE => BackPose::Release,
                13 => BackPose::Reach,
                14..=15 => BackPose::Sweep,
                16..=18 => BackPose::Follow,
                _ => BackPose::Drop,
            };
        }
        match millis % 3_860 {
            650..=1_320 | 2_590..=3_330 => BackPose::Breathe,
            1_850..=1_949 => BackPose::Blink,
            _ => BackPose::Ready,
        }
    }
}

#[derive(Default)]
pub(super) struct Frames {
    source: Option<AssetId<Image>>,
    ball: String,
    poses: HashMap<BackPose, Handle<Image>>,
}

impl Frames {
    pub(super) fn frame(
        &mut self,
        trainer: &Trainer,
        shell: &BevyRuntimeShell,
        millis: u64,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        let ball = super::battler::scene(shell)
            .map(|snapshot| capture_art::send_out_ball(snapshot, BattleSide::Player))
            .unwrap_or("POKE_BALL");
        if self.source != Some(trainer.source.id()) || self.ball != ball {
            self.source = Some(trainer.source.id());
            ball.clone_into(&mut self.ball);
            self.poses.clear();
        }
        let pose = Trainer::pose(shell, millis);
        if pose == BackPose::Ready && ball == "POKE_BALL" {
            return trainer.source.clone();
        }
        self.poses
            .entry(pose)
            .or_insert_with(|| {
                let data = trainer.look.back_pose(pose, |x, y| {
                    (ball != "POKE_BALL").then(|| ball_art::shell_pixel(ball, x, y))
                });
                let pixels = image::RgbaImage::from_raw(48, 48, data.to_vec())
                    .expect("48 by 48 trainer pose");
                northstar_cast::upload(pixels, 1., images).handle
            })
            .clone()
    }
}

pub(in crate::bevy_shell) fn pitch(
    commands: &mut Commands,
    snapshot: &RuntimeShellSnapshot,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    exit: &VisibleTrainerExitAnimation,
) {
    // The doubles board already flies a separate shell for each partner.
    if !exit.send_out_after
        || exit.frame < RELEASE
        || snapshot.battle.as_ref().is_some_and(|b| b.is_double)
    {
        return;
    }
    let age = exit.frame - RELEASE;
    let t = f32::from(age) / f32::from(exit.total_frames() - RELEASE - 1);
    let arc = 4. * t * (1. - t);
    let end = classic_send_out_center(BattleSide::Player);
    // The bottom rim meets the open fingers at (40, 10) in the 48px portrait.
    // Freeze that origin on release so the retreat cannot pull the ball back.
    let left = 16. - f32::from(throw_offset(RELEASE));
    let start = Vec2::new(left + 42., 55.);
    let center = start.lerp(end, t) + Vec2::new(26., -24.) * arc;
    let ball = capture_art::send_out_ball(snapshot, BattleSide::Player);
    let turn = (age / 2) % 4;
    let size = if age < 6 { 8 } else { 6 };
    let key = IntroArtKey {
        asset_id: format!("northstar-throw:{ball}:{size}:{turn}"),
    };
    let frame = art.intro_cache.entry(key).or_insert_with(|| {
        let shell = match turn {
            0 => capture_art::Shell::Tilted { right: true },
            2 => capture_art::Shell::Tilted { right: false },
            _ => capture_art::Shell::Closed,
        };
        let pixels = image::RgbaImage::from_fn(size, size, |x, y| {
            // Keep a continuous one-pixel rim as the enamel rotates. Sampling
            // the 16px outline directly loses alternate edges at this scale.
            let dx = x.min(size - 1 - x);
            let dy = y.min(size - 1 - y);
            let bevel = size / 2 - 2;
            if dx + dy < bevel {
                return image::Rgba([0; 4]);
            }
            if dx.min(dy) == 0 || dx + dy == bevel {
                return image::Rgba(ball_art::shell_pixel(ball, 5, 0));
            }
            let sample = |v: u32| ((v * 16 + 8) / size) as i32 - 8;
            image::Rgba(shell.pixel(ball, sample(x), sample(y)))
        });
        northstar_cast::upload(pixels, 1., images)
    });
    let origin = center.round() - frame.size * 0.5;
    let _ = spawn_battle_portrait(commands, frame, origin, 3.2, None);
}
