//! The keel follows the real player transform. The stroke belongs to the
//! current movement interval, so sprinting doubles its rate and portaging
//! drops the wake on the same frame as the boat.
use bevy::asset::AssetId;
use bevy::prelude::{
    Assets, ChildOf, Commands, Component, Entity, Handle, Image, Local, Query, Res, ResMut, Sprite,
    Time, Transform, Vec2, With, Without,
};
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::map::Direction;
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

use super::{
    BevyRuntimeShell, PLAYER_GENDER_FEMALE, PlayerMarker, PlayerSpriteFrames, RenderedViewport,
    RuntimeTickTimer, SOURCE_TILE_SIZE, TILE_SIZE, northstar_cast, northstar_opening,
    visible_movement_progress_with_subframe,
};

const SCALE: f32 = TILE_SIZE / SOURCE_TILE_SIZE as f32;
const MIST: [u8; 4] = [138, 222, 247, 196];
const FOAM: [u8; 4] = [236, 255, 247, 235];
const TROUGH: [u8; 4] = [25, 82, 132, 152];

#[derive(Component)]
pub(super) struct Wake;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Phase {
    opposite: bool,
    stroke: usize,
}

#[derive(Default)]
pub(super) struct Cache {
    original: Option<AssetId<Image>>,
    rider: Option<Rider>,
    frames: HashMap<Phase, (Handle<Image>, Handle<Image>)>,
    motion_check: Option<u64>,
    still: bool,
}

struct Rider {
    seated: RgbaImage,
    wood: [[u8; 4]; 5],
}

impl Rider {
    fn new(
        look: PlayerAppearance,
        facing: Direction,
        frames: &PlayerSpriteFrames,
        images: &Assets<Image>,
    ) -> Option<Self> {
        let rest = images.get(&frames.standing)?.data.as_deref()?;
        let drive = images.get(frames.walking.as_ref()?)?.data.as_deref()?;
        // Only these paired drawings have complementary, disjoint paddle
        // positions. An external hull keeps its original art and animation.
        if rest != look.canoe_sprite(facing, false) || drive != look.canoe_sprite(facing, true) {
            return None;
        }
        let mirrored = facing == Direction::Right;
        let px = |x: usize, y: usize| {
            let offset = (y * 16 + if mirrored { 15 - x } else { x }) * 4;
            [
                rest[offset],
                rest[offset + 1],
                rest[offset + 2],
                rest[offset + 3],
            ]
        };
        let mut seated = RgbaImage::new(16, 16);
        for (x, y, pixel) in seated.enumerate_pixels_mut() {
            let src = if (x < 8) != mirrored { drive } else { rest };
            let at = ((y * 16 + x) * 4) as usize;
            pixel.0.copy_from_slice(&src[at..at + 4]);
        }
        Some(Self {
            seated,
            wood: [px(5, 10), px(6, 10), px(5, 11), px(4, 12), px(1, 14)],
        })
    }

    fn draw(&self, side: bool, step: usize) -> RgbaImage {
        let mut image = self.seated.clone();
        // The catch lifts the gunwale; the head stays registered to the
        // portrait, with a pixel of compression through the torso.
        if matches!(step, 1 | 2) {
            for row in 9..15 {
                image
                    .as_mut()
                    .copy_within((row + 1) * 64..(row + 2) * 64, row * 64);
            }
            image.as_mut()[15 * 64..].fill(0);
        }
        let paddle = match step {
            0 => [
                "....#l#.", "...#g#..", ".##s#...", "#kb#....", ".##.....", "........",
            ],
            1 => [
                ".....#l#", "....#g#.", "..##s#..", ".#gg#...", "#bk#....", ".##.....",
            ],
            2 => [
                ".....#l#", "....#g#.", "...#s#..", "..#g#...", "#bk#....", ".##.....",
            ],
            3 => [
                ".....#l#", ".....#g#", "....#s#.", "....#g#.", "...#bk#.", "....##..",
            ],
            4 => [
                "....#l#.", "....#g#.", "....#s#.", "...#g#..", "..#bk#..", "...##...",
            ],
            _ => [
                "...#l#..", "...#g#..", "..#s#...", ".#bk#...", "..##....", "........",
            ],
        };
        for (row, line) in paddle.iter().enumerate() {
            for (col, mark) in line.bytes().enumerate() {
                let ink = match mark {
                    b'#' => self.wood[0],
                    b'l' => self.wood[1],
                    b'g' => self.wood[2],
                    b's' => self.wood[3],
                    b'b' => self.wood[4],
                    b'k' => [147, 72, 35, 255],
                    _ => continue,
                };
                let x = if side { 15 - col } else { col };
                image.put_pixel(x as u32, row as u32 + 10, Rgba(ink));
            }
        }
        image
    }
}

fn wake(direction: Direction, side: bool, step: usize, phase: usize) -> RgbaImage {
    let mut image = RgbaImage::new(32, 32);
    let (dx, dy) = match direction {
        Direction::Down => (0, 1),
        Direction::Up => (0, -1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    };
    // Bow foam spreads toward the stern. Break up both arms as they
    // widen, leaving a narrow line of darker disturbed water inside.
    let plot = |img: &mut RgbaImage, x: i32, y: i32, ink| {
        if (0..32).contains(&x) && (0..32).contains(&y) {
            img.put_pixel(x as u32, y as u32, Rgba(ink));
        }
    };
    for sign in [-1, 1] {
        for distance in -4..=13 {
            let age = distance + 4;
            let along = 15 - dx * distance;
            let down = 19 - dy * distance;
            let width = if dx == 0 { 4 } else { 3 };
            let reach = width + age / 5;
            let x = along + dy * sign * reach;
            let y = down - dx * sign * reach;
            let wave = (age + 12 - phase as i32 + sign).rem_euclid(6);
            if wave < 4 {
                plot(&mut image, x - dy * sign, y + dx * sign, TROUGH);
                plot(&mut image, x, y, if wave == 0 { FOAM } else { MIST });
            }
        }
    }
    if (1..=4).contains(&step) {
        let blade = [0, 1, 1, 4, 3, 0][step];
        let x = 8 + if side { 15 - blade } else { blade };
        let s = if side { 1 } else { -1 };
        for k in -1..=2 {
            plot(&mut image, x + k, 23, FOAM);
        }
        plot(&mut image, x + s * 2, 22, MIST);
        if step < 4 {
            plot(&mut image, x + s * 3, 20 + step as i32 / 2, FOAM);
            plot(&mut image, x + s * 4, 22, MIST);
        }
    }
    image
}

pub(super) fn animate(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    view: Res<RenderedViewport>,
    time: Res<Time>,
    timer: Res<RuntimeTickTimer>,
    mut cache: Local<Cache>,
    mut images: ResMut<Assets<Image>>,
    mut players: Query<(Entity, &PlayerSpriteFrames, &mut Sprite), With<PlayerMarker>>,
    mut foam: Query<(Entity, &ChildOf, &mut Sprite), (With<Wake>, Without<PlayerMarker>)>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    #[cfg(feature = "voxel-view")]
    let classic = settings.is_none_or(|s| !s.enabled);
    #[cfg(not(feature = "voxel-view"))]
    let classic = true;
    let active = players.single_mut().ok().filter(|(_, frames, _)| {
        classic
            && matches!(
                frames.source_id.as_ref(),
                "mn_canoe_chris" | "mn_canoe_kris"
            )
            && !view.title_active
            && view
                .map_name
                .as_deref()
                .is_some_and(|m| m.starts_with("Mn"))
            && shell.visible_fishing_animation.is_none()
            && shell.visible_battle_transition.is_none()
            && shell.player_canoe_shore_step.is_none()
    });
    let wake_owner = active.as_ref().map(|(e, _, _)| *e);
    let moving = shell.player_walk_frame_ticks > 0;
    if active.is_some() && cache.motion_check != Some(time.elapsed().as_secs()) {
        cache.motion_check = Some(time.elapsed().as_secs());
        cache.still = northstar_opening::prefers_reduced_motion();
    }
    let mut retained = None;
    for (entity, parent, sprite) in &mut foam {
        if Some(parent.parent()) != wake_owner || !moving || cache.still {
            commands.entity(entity).despawn();
        } else {
            retained = Some(sprite);
        }
    }
    let Some((player, frames, mut sprite)) = active else {
        return;
    };
    if cache.still {
        sprite.image = frames.standing.clone();
        return;
    }
    if !moving {
        return;
    }
    let Some(facing) = view.player_sprite_facing else {
        return;
    };
    if cache.original != Some(frames.standing.id()) {
        let Some((_, snapshot)) = &shell.cached_snapshot else {
            return;
        };
        let look = snapshot.trainer.player_appearance.unwrap_or_else(|| {
            PlayerAppearance::field_lead(snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE)
        });
        cache.original = Some(frames.standing.id());
        cache.rider = Rider::new(look, facing, frames, &images);
        cache.frames.clear();
    }
    let t = visible_movement_progress_with_subframe(
        shell.player_walk_frame_ticks,
        shell.player_walk_total_ticks,
        timer.presentation_subframe(),
    );
    let phase = Phase {
        opposite: shell.player_walk_stride,
        stroke: ((t * 6.0) as usize).min(5),
    };
    if !cache.frames.contains_key(&phase) {
        let side = phase.opposite != (facing == Direction::Right);
        let step = if facing == Direction::Up {
            5 - phase.stroke
        } else {
            phase.stroke
        };
        let image = match &cache.rider {
            Some(rider) => {
                northstar_cast::upload(rider.draw(side, step), SCALE, &mut images).handle
            }
            None => sprite.image.clone(),
        };
        let foam =
            northstar_cast::upload(wake(facing, side, step, phase.stroke), SCALE, &mut images);
        cache.frames.insert(phase, (image, foam.handle));
    }
    let (hull, spray) = &cache.frames[&phase];
    if cache.rider.is_some() {
        sprite.image = hull.clone();
    }
    if let Some(mut child) = retained {
        if child.image != *spray {
            child.image = spray.clone();
        }
    } else {
        commands.spawn((
            Wake,
            ChildOf(player),
            Sprite {
                image: spray.clone(),
                custom_size: Some(Vec2::splat(32.0 * SCALE)),
                ..Default::default()
            },
            Transform::from_xyz(0.0, 0.0, -0.01),
        ));
    }
}
