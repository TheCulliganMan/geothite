//! Contact shadows, reflections and tracks below the ordinary 2D actors.
//! The camera, feet and ground all come from the retained field this frame.
mod tracks;

use bevy::asset::AssetId;
use bevy::prelude::{
    Assets, Commands, Component, Entity, Has, Image, Local, Or, Query, Res, ResMut, Sprite, Time,
    Transform, Vec2, Visibility, With, Without,
};
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldSession;
use image::{Rgba, RgbaImage};

use super::super::{
    BevyRuntimeShell, PLAYFIELD_LEFT, PLAYFIELD_TOP, PlayerMarker, PlayfieldBridgeTile,
    PlayfieldPriorityTile, PlayfieldTile, RenderedTilesetArt, RenderedViewport, SOURCE_TILE_SIZE,
    TILE_SIZE, VisibleObjectSprite, northstar_cast, northstar_opening, party_follower::Companion,
    scripted_actor_has_active_jump,
};

const SCALE: f32 = TILE_SIZE / SOURCE_TILE_SIZE as f32;
const WIDTH: u32 = 20;
const HEIGHT: u32 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::bevy_shell) enum Track {
    Sand,
    Mud,
    Snow,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Reflection {
    image: AssetId<Image>,
    flip: bool,
    wet: [u32; 13],
    phase: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Drawing {
    Contact { narrow: bool, reflection: Option<Reflection> },
    Print(Track, Direction, u8),
}

#[derive(Component)]
pub(in crate::bevy_shell) struct Piece(Drawing);

#[derive(Default)]
pub(in crate::bevy_shell) struct Cache {
    trail: tracks::Trail,
    sample: Option<u64>,
    still: bool,
}

impl Reflection {
    fn at(world: &OverworldSession, foot: [i16; 2], sprite: &Sprite, tick: usize) -> Option<Self> {
        // One reflection intersects at most six walking squares. Clip each
        // ripple at its destination, even half-way through a shoreline step.
        let [x, top] = foot;
        let left = x - 10;
        let mut wet = [0; 13];
        for row in top.div_euclid(16)..=(top + 12).div_euclid(16) {
            for col in left.div_euclid(16)..=(left + 19).div_euclid(16) {
                let point = TilePosition::new(col, row);
                if !sample_collision(&world.map, &world.tileset, point)
                    .is_some_and(|cell| cell.permission == permissions::WATER)
                {
                    continue;
                }
                let dx = col * 16 - left;
                let dy = row * 16 - top;
                let bits = 0xffff_u32 << dx.max(0) >> (-dx).max(0);
                for y in dy.max(0)..(dy + 16).min(13) {
                    wet[y as usize] |= bits & 0xfffff;
                }
            }
        }
        wet.iter().any(|&bits| bits != 0).then_some(Self {
            image: sprite.image.id(),
            flip: sprite.flip_x,
            wet,
            phase: tick % 8,
        })
    }

    fn paint(self, art: &mut RgbaImage, images: &Assets<Image>) {
        let Some(image) = images.get(self.image)
            .filter(|i| matches!(i.width(), 16 | 32) && i.height() == i.width())
        else { return };
        let size = image.width() as usize;
        let Some(source) = image.data.as_deref().filter(|data| data.len() == size * size * 4)
        else { return };
        let pixels = source.as_chunks::<4>().0;
        // Compress the inverted pose toward the water, keeping the head
        // recognisable under the broken, progressively fainter scanlines.
        for (y, mask) in self.wet.into_iter().enumerate() {
            let wave = (y + self.phase) % 8;
            let ripple = [0, 0, 1, 1, 0, -1, -1, 0][wave];
            for x in 0..16 {
                let dst = (x as i32 + 2 + ripple) as u32;
                if mask & (1 << dst) == 0 || (wave == 3 && (x + y) % 5 < 2) {
                    continue;
                }
                // The ripples are confined to the walking square even for
                // a tall encounter sprite. Sample the entire silhouette.
                let col = x * (size - 1) / 15;
                let row = size - 1 - y * (size - 1) / 12;
                let index = row * size + if self.flip { size - 1 - col } else { col };
                let [r, g, b, a] = pixels[index];
                if a == 0 {
                    continue;
                }
                let alpha = if wave == 3 { 45 } else { 142 - y as u8 * 7 };
                art.put_pixel(dst, y as u32 + 3, Rgba([
                    r.midpoint(18), g.midpoint(71), b.midpoint(113), alpha,
                ]));
            }
        }
    }
}

impl Drawing {
    fn pixels(self, images: &Assets<Image>) -> RgbaImage {
        let mut art = RgbaImage::new(WIDTH, HEIGHT);
        match self {
            Self::Print(track, facing, strength) => tracks::paint(&mut art, track, facing, strength),
            Self::Contact { narrow, reflection } => {
                if let Some(r) = reflection {
                    r.paint(&mut art, images);
                }
                for (row, (width, alpha)) in [(4, 33), (6, 72), (7, 103), (5, 61), (3, 25)]
                    .into_iter().enumerate()
                {
                    let half = width - u32::from(narrow);
                    for x in 10 - half..10 + half {
                        let edge = x == 10 - half || x + 1 == 10 + half;
                        art.put_pixel(x, row as u32, Rgba([30, 26, 59, if edge { alpha / 2 } else { alpha }]));
                    }
                }
            }
        }
        art
    }
}

type Ground = (
    With<PlayfieldTile>,
    Without<PlayfieldPriorityTile>,
    Without<PlayfieldBridgeTile>,
    Without<Piece>,
);

type Actors = (Or<(With<PlayerMarker>, With<VisibleObjectSprite>, With<Companion>)>, Without<Piece>);

pub(in crate::bevy_shell) fn draw(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    view: Res<RenderedViewport>,
    sheets: Res<RenderedTilesetArt>,
    ground: Query<&Transform, Ground>,
    actors: Query<(&Transform, &Sprite, &Visibility, Option<&VisibleObjectSprite>, Has<Companion>), Actors>,
    neighbors: Query<(&Transform, &Sprite), (
        With<super::NeighborPose>, With<super::super::classic_seam_actors::Projected>, Without<Piece>,
    )>,
    mut pieces: Query<(Entity, &mut Piece, &mut Transform, &Sprite)>,
    mut images: ResMut<Assets<Image>>,
    time: Res<Time>,
    mut cache: Local<Cache>,
    #[cfg(feature = "voxel-view")] settings: Option<Res<crystal_voxel_view::VoxelViewSettings>>,
) {
    let world = shell.shell.session().overworld();
    let classic = true;
    #[cfg(feature = "voxel-view")]
    let classic = classic && !settings.is_some_and(|s| s.enabled);
    let mut retained = pieces.iter_mut();
    if classic
        && world.map.name.starts_with("Mn")
        && view.map_name.as_deref() == Some(world.map.name.as_str())
        && !view.title_active
        && shell.visible_battle_transition.is_none()
        && let Some((_, snapshot)) = &shell.cached_snapshot
        && snapshot.battle.is_none()
        && let Some((left, top)) = view.viewport_origin
        && let Ok(terrain) = ground.single()
    {
        let now = time.elapsed().as_millis() as u64;
        if cache.sample != Some(now / 1000) {
            cache.sample = Some(now / 1000);
            cache.still = northstar_opening::prefers_reduced_motion();
        }
        let still = cache.still;
        let tick = if still { 0 } else { (now / 160) as usize };
        let origin = terrain.translation.truncate() + Vec2::new(
            PLAYFIELD_LEFT - f32::from(left) * TILE_SIZE,
            PLAYFIELD_TOP + f32::from(top) * TILE_SIZE,
        );
        // Each retained piece has a private image. A moving actor only
        // changes its transform unless the reflection or footprint changed.
        let mut show = |drawing: Drawing, center: Vec2, depth: f32| {
            let location = center.extend(depth);
            if let Some((_, mut piece, mut transform, sprite)) = retained.next() {
                if piece.0 != drawing {
                    let pixels = drawing.pixels(&images);
                    if let Some(mut image) = images.get_mut(&sprite.image) {
                        image.data = Some(pixels.into_raw());
                        piece.0 = drawing;
                    }
                }
                if transform.translation != location {
                    transform.translation = location;
                }
            } else {
                let frame = northstar_cast::upload(drawing.pixels(&images), SCALE, &mut images);
                // Ripples and fading prints change pixels on the same piece.
                // Keep its WebGL texture resident across those changes.
                if cfg!(all(target_arch = "wasm32", not(feature = "voxel-view")))
                    && let Some(mut image) = images.get_mut(&frame.handle)
                {
                    crystal_render_api::stream_composed_image(&mut image);
                }
                commands.spawn((
                    Piece(drawing),
                    Sprite { image: frame.handle, custom_size: Some(frame.size), ..Default::default() },
                    Transform::from_translation(location),
                ));
            }
        };
        for (transform, sprite, visibility, object, companion) in &actors {
            if *visibility == Visibility::Hidden {
                continue;
            }
            let (id, frames, narrow) = if companion {
                (None, 0, true)
            } else if let Some(actor) = object {
                let creature = super::creature(&actor.source_id).is_some();
                if !creature && actor.strides.is_none() {
                    continue;
                }
                (actor.object_identifier.as_deref(), shell.object_walk_frame_ticks, creature)
            } else {
                if shell.visible_ledge_jump.is_some() || shell.visible_fly_animation.is_some() {
                    continue;
                }
                (Some("PLAYER"), shell.player_walk_frame_ticks, false)
            };
            if id.is_some_and(|id| {
                scripted_actor_has_active_jump(shell.visible_script_movement.as_ref(), id, frames)
            }) {
                continue;
            }
            let Some(size) = sprite.custom_size else { continue };
            let narrow = narrow && size.x <= 2. * TILE_SIZE;
            let foot = transform.translation.truncate() - Vec2::Y * (size.y * 0.5);
            let p = (foot - origin) / SCALE;
            let coords = [p.x.round() as i16, (-p.y).round() as i16];
            let reflection = Reflection::at(world, coords, sprite, tick);
            let depth = if transform.translation.z < 0.8 { 0.32 } else { 0.88 };
            show(Drawing::Contact { narrow, reflection }, foot - Vec2::Y * (5. * SCALE), depth);
        }
        // Neighbor transforms are relative to the scrolling terrain. Their
        // water collision belongs to another map, so only draw ground contact.
        for (transform, sprite) in &neighbors {
            let Some(size) = sprite.custom_size else { continue };
            let center = terrain.translation.truncate() + transform.translation.truncate();
            let shadow = center - Vec2::Y * (size.y * 0.5 + 5. * SCALE);
            show(Drawing::Contact { narrow: false, reflection: None }, shadow, 0.88);
        }
        cache.trail.step(&shell, &sheets, now, still);
        cache.trail.draw(origin, now, &mut show);
    } else {
        cache.trail = tracks::Trail::default();
    }
    for (entity, ..) in retained {
        commands.entity(entity).despawn();
    }
}
