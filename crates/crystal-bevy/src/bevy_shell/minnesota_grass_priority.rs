//! Keep the trainer's face in front of tall grass and the feet among the blades.
use bevy::prelude::{
    Commands, Component, Entity, Query, Rect, Res, Sprite, Transform, Vec2, Visibility, With,
    Without,
};
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::TilePosition;
use crystal_core::world::session::OverworldSession;

use super::{
    BevyRuntimeShell, PLAYFIELD_LEFT, PLAYFIELD_TOP, PlayerMarker, PlayerSpriteFrames,
    PlayfieldBridgeTile, PlayfieldPriorityTile, PlayfieldTile, RenderedViewport,
    ResolvedRenderSource, SOURCE_TILE_SIZE, TILE_SIZE, TilesetArt, VisibleObjectSprite,
};

// Match the ground to a blade in the same 16px square. A seasonal sheet
// can contain ordinary green grass as well as a second style of blades.
fn adjacent_blade(bank: &str, ground: u8) -> Option<u8> {
    match (bank, ground) {
        ("mn_prairie_headwaters", 0x35) => Some(0x5b),
        ("mn_prairie_kanto", 0x80 | 0x81) => Some(0x82),
        ("mn_shiner_narrows", 0x2c) => Some(0x52),
        ("mn_winter_border_pines_south", 0xe0..=0xe2) => Some(0xfb),
        ("mn_river_park", 0x01) => Some(0x04),
        ("johto", 0x74..=0x77) => Some(0x04),
        (_, 0xe0..=0xe2) => Some(0xe3),
        (_, 0x05 | 0x2c | 0x2d | 0x3b | 0x3d | 0x4b | 0x4c | 0x4d | 0x5c | 0x5d) => Some(0x04),
        _ => None,
    }
}

/// Preserve the two map families whose source priority already excludes
/// ordinary grass. The 3D mesh reads these flags for its geometry.
pub(super) fn grass_edge_ground(
    source: &ResolvedRenderSource<'_>,
    art: &TilesetArt,
    block: u16,
    sub_x: usize,
    sub_y: usize,
    glyph: u8,
) -> bool {
    let bank = source.tileset.tileset_id.as_str();
    (bank == "johto"
        || (bank == "mn_prairie_headwaters" && source.map.map_name == "MnFormerShores"))
        && adjacent_blade(bank, glyph) == Some(0x04)
        && classic_ground(source, art, block, sub_x, sub_y, glyph)
}

/// At a mixed grass square only the blades belong in front of the boots.
/// The same brown glyph used by a cliff or facade keeps its own priority.
pub(super) fn classic_ground(
    source: &ResolvedRenderSource<'_>,
    art: &TilesetArt,
    block: u16,
    sub_x: usize,
    sub_y: usize,
    glyph: u8,
) -> bool {
    if !source.map.map_name.starts_with("Mn") {
        return false;
    }
    let Some(blade) = adjacent_blade(&source.tileset.tileset_id, glyph) else {
        return false;
    };
    let quadrant = sub_y / 2 * 2 + sub_x / 2;
    if super::tileset_collision_tokens(source.tileset, block)
        .and_then(|roles| roles.get(quadrant))
        .is_none_or(|role| role != "TALL_GRASS")
    {
        return false;
    }
    let start = usize::from(block) * 16 + (sub_y & 2) * 4 + (sub_x & 2);
    [0, 1, 4, 5]
        .into_iter()
        .any(|offset| art.metatile_layout.get(start + offset) == Some(&blade))
}

#[derive(Component)]
pub(super) struct ForegroundPiece;

type Ground = (
    With<PlayfieldTile>,
    Without<PlayfieldPriorityTile>,
    Without<PlayfieldBridgeTile>,
);

// Ten rows for the head and three for the jacket. The last three rows
// keep the blades in front of the legs and boots on both contact poses.
pub(super) const HUMAN_ROWS: i16 = 13;

// Original drawn trainer variants are baked directional sprite sheets, not procedural
// field designs. Both are humans with the same 16px body/feet proportions.
pub(super) fn regional_person(actor: &VisibleObjectSprite, sprite: &Sprite) -> bool {
    !actor.above_priority
        && (actor.field_design.is_some() || actor.source_id.starts_with("mn_var_"))
        && sprite.custom_size == Some(Vec2::splat(2.0 * TILE_SIZE))
        && sprite.rect.is_none()
}

pub(super) fn tall_grass(world: &OverworldSession, gx: i16, gy: i16) -> bool {
    sample_collision(&world.map, &world.tileset, TilePosition::new(gx, gy))
        .is_some_and(|sample| sample.permission == permissions::TALL_GRASS)
}

fn protected_rows(sprite: &str, custom: bool) -> i16 {
    match sprite {
        "chris" | "kris" | "chris_bike" | "kris_bike" => {
            if custom {
                HUMAN_ROWS
            } else {
                8
            }
        }
        "mn_canoe_chris" | "mn_canoe_kris" => 16,
        _ => 0,
    }
}

/// Clip against movement squares so different sheets can use different blades.
/// Each piece is a rectangle of the currently displayed actor texture. This
/// keeps the real stride, flip and palette, and needs no second sprite atlas.
pub(super) fn draw(
    mut commands: Commands,
    shell: Res<BevyRuntimeShell>,
    viewport: Res<RenderedViewport>,
    ground: Query<&Transform, Ground>,
    players: Query<(&Transform, &Sprite, &PlayerSpriteFrames, &Visibility), With<PlayerMarker>>,
    people: Query<(&Transform, &Sprite, &VisibleObjectSprite, &Visibility)>,
    pieces: Query<Entity, With<ForegroundPiece>>,
) {
    let world = shell.shell.session().overworld();
    let mut retained = pieces.iter();
    if world.map.name.starts_with("Mn")
        && viewport.map_name.as_deref() == Some(world.map.name.as_str())
        && let Some((left, top)) = viewport.viewport_origin
        && let Ok(ground) = ground.single()
    {
        let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
        let mut paint = |actor: &Transform, sprite: &Sprite, visibility: Visibility, rows: i16, depth: f32| {
            let center = actor.translation - ground.translation;
            let x0 = (f32::from(left) * 8.0 + (center.x - PLAYFIELD_LEFT) / scale - 8.0).round() as i16;
            let y0 = (f32::from(top) * 8.0 + (PLAYFIELD_TOP - center.y) / scale - 8.0).round() as i16;
            for gy in y0.div_euclid(16)..=(y0 + rows - 1).div_euclid(16) {
                let y = (gy * 16 - y0).max(0);
                let bottom = ((gy + 1) * 16 - y0).min(rows);
                for gx in x0.div_euclid(16)..=(x0 + 15).div_euclid(16) {
                    if !tall_grass(world, gx, gy) {
                        continue;
                    }
                    let x = (gx * 16 - x0).max(0);
                    let right = ((gx + 1) * 16 - x0).min(16);
                    let (src_left, src_right) = if sprite.flip_x {
                        (16 - right, 16 - x)
                    } else {
                        (x, right)
                    };
                    let mut piece = sprite.clone();
                    piece.rect = Some(Rect::new(
                        src_left.into(),
                        y.into(),
                        src_right.into(),
                        bottom.into(),
                    ));
                    piece.custom_size =
                        Some(Vec2::new((right - x).into(), (bottom - y).into()) * scale);
                    let transform = Transform::from_xyz(
                        actor.translation.x + (f32::from(x + right) * 0.5 - 8.0) * scale,
                        actor.translation.y - (f32::from(y + bottom) * 0.5 - 8.0) * scale,
                        depth,
                    );
                    if let Some(entity) = retained.next() {
                        commands
                            .entity(entity)
                            .insert((piece, transform, visibility));
                    } else {
                        commands.spawn((ForegroundPiece, piece, transform, visibility));
                    }
                }
            }
        };
        // Test each actor independently. A patrol can cross a patch even
        // when the player stays on the path throughout the encounter.
        for (actor, sprite, person, visibility) in &people {
            if *visibility != Visibility::Hidden && regional_person(person, sprite) {
                paint(actor, sprite, *visibility, HUMAN_ROWS, 2.59);
            }
        }
        if let Ok((player, sprite, frames, visibility)) = players.single()
            && *visibility != Visibility::Hidden
            && [Some(world.player.tile), shell.player_walk_from]
                .into_iter()
                .flatten()
                .any(|tile| tall_grass(world, tile.x, tile.y))
        {
            let custom = frames.strides.is_some();
            let rows = protected_rows(&frames.source_id, custom);
            if rows > 0 {
                // Above the moving grass, below the rain shade at 2.60.
                paint(player, sprite, *visibility, rows, if custom { 2.59 } else { 2.41 });
            }
        }
    }
    for unused in retained {
        commands.entity(unused).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::{adjacent_blade, protected_rows};

    #[test]
    fn custom_head_clears_the_blades_on_both_strides_and_bikes() {
        for sprite in ["chris", "kris", "chris_bike", "kris_bike"] {
            assert_eq!(protected_rows(sprite, true), 13);
            assert_eq!(protected_rows(sprite, false), 8);
        }
        assert_eq!(protected_rows("mn_canoe_chris", true), 16);
        assert_eq!(protected_rows("mom", true), 0);
    }

    #[test]
    fn route_one_and_seasonal_low_grass_leave_the_boot_mask_to_the_blades() {
        assert_eq!(adjacent_blade("mn_outdoor_johto_stairs", 5), Some(4));
        assert_eq!(adjacent_blade("mn_outdoor_johto_stairs", 4), None);
        assert_eq!(adjacent_blade("mn_prairie_headwaters", 5), Some(4));
        assert_eq!(adjacent_blade("mn_prairie_headwaters", 0x35), Some(0x5b));
        assert_eq!(
            adjacent_blade("mn_winter_border_pines_south", 0xe1),
            Some(0xfb)
        );
    }
}
