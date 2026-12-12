//! Draw one companion on the classic field without giving it an object slot.
//! Only the recorded map-space path survives a change of view.

use bevy::ecs::system::SystemParam;
use bevy::prelude::{
    Assets, Commands, Component, Entity, Image, Local, Query, Sprite, Transform, Vec2, With,
    Without,
};

use crate::core::models::Pokemon;
use crate::core::world::map::{Direction, TilePosition};
use crate::core::world::movement::MovementMode;

use super::follower_art::FollowerArt;
use super::{
    BevyRuntimeShell, PartyFollowerPresentation, PlayerMarker, PlayfieldBridgeTile,
    PlayfieldPriorityTile, PlayfieldTile, RenderedViewport, TILE_SIZE, VIEWPORT_TILES_X,
    VIEWPORT_TILES_Y, bridge_source_overlay, northstar_opening,
};

const STEP: f32 = TILE_SIZE * 2.0;
const PIXEL: f32 = STEP / 16.0;

#[derive(Component)]
pub(super) struct Companion;

#[derive(SystemParam)]
pub(super) struct Scene<'w, 's> {
    commands: Commands<'w, 's>,
    terrain: Query<
        'w,
        's,
        (&'static Sprite, &'static Transform),
        (
            With<PlayfieldTile>,
            Without<PlayfieldPriorityTile>,
            Without<PlayfieldBridgeTile>,
        ),
    >,
    player: Query<'w, 's, (&'static Sprite, &'static Transform), With<PlayerMarker>>,
    companion: Query<'w, 's, (Entity, &'static Sprite, &'static Transform), With<Companion>>,
    animation: Local<'s, Animation>,
    art: Local<'s, Option<(String, bool, Option<FollowerArt>)>>,
}

#[derive(Default)]
struct Animation {
    previous: Option<Vec2>,
    distance: f32,
    looking: bool,
    greeting: Option<(f32, Energy)>,
}

impl Animation {
    /// Measure stride in map pixels, so scrolling, frame rate and cycling speed
    /// never change which paw is down. A deliberate look back earns one reply.
    fn pose(&mut self, foot: Vec2, looking: bool, delta: f32, energy: Energy) -> (u8, f32) {
        let distance = self.previous.replace(foot).map(|last| last.distance(foot));
        let moving = distance.is_some_and(|length| length > 0.001);
        if !looking || moving {
            self.greeting = None;
        } else if distance.is_some() && !self.looking && energy != Energy::Rest {
            self.greeting = Some((0., energy));
        }
        self.looking = looking;
        if moving {
            self.distance = (self.distance + distance.unwrap_or_default()) % (STEP * 2.);
            let stride = ((self.distance / (STEP * 0.5)).floor() as u8 + 1) % 4;
            return (stride, 0.);
        }

        let Some((elapsed, response)) = &mut self.greeting else {
            return (0, 0.);
        };
        *elapsed += delta.clamp(0., 0.1);
        // A brief crouch, a hop and, for a close friend, a smaller second hop.
        // Round the arc to whole LCD pixels to keep the original inks crisp.
        let arc = |start: f32, duration: f32| {
            let t = ((*elapsed - start) / duration).clamp(0., 1.);
            4. * t * (1. - t)
        };
        let first = arc(0.10, 0.32);
        let second = if *response == Energy::Eager {
            arc(0.46, 0.24)
        } else {
            0.
        };
        let lift = (first * 4. + second * 2.).round();
        if *elapsed > 0.7 {
            self.greeting = None;
        }
        (u8::from(lift > 0.), lift * PIXEL)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Energy {
    Rest,
    Alert,
    Eager,
}

fn energy(pokemon: &Pokemon) -> Energy {
    if pokemon.is_egg || pokemon.status.is_some() || pokemon.hp <= pokemon.max_hp / 4 {
        Energy::Rest
    } else if pokemon.happiness >= 200 {
        Energy::Eager
    } else {
        Energy::Alert
    }
}

fn direction(heading: Vec2) -> Direction {
    if heading.x.abs() > heading.y.abs() {
        if heading.x > 0. {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if heading.y > 0. {
        Direction::Up
    } else {
        Direction::Down
    }
}

impl Scene<'_, '_> {
    pub(super) fn clear(&mut self) {
        for (entity, _, _) in &self.companion {
            self.commands.entity(entity).despawn();
        }
        if self.animation.previous.is_some() {
            *self.animation = Animation::default();
        }
    }

    pub(super) fn present(
        &mut self,
        shell: &BevyRuntimeShell,
        rendered: &RenderedViewport,
        images: &mut Assets<Image>,
        follower: &mut PartyFollowerPresentation,
        delta: f32,
    ) {
        let Some((sprite, transform)) = self.sample(shell, rendered, images, follower, delta)
        else {
            self.clear();
            return;
        };
        if let Ok((entity, old, position)) = self.companion.single() {
            if old.image != sprite.image || old.flip_x != sprite.flip_x || *position != transform {
                self.commands.entity(entity).insert((sprite, transform));
            }
        } else {
            self.commands.spawn((Companion, sprite, transform));
        }
    }

    fn sample(
        &mut self,
        shell: &BevyRuntimeShell,
        rendered: &RenderedViewport,
        images: &mut Assets<Image>,
        follower: &mut PartyFollowerPresentation,
        delta: f32,
    ) -> Option<(Sprite, Transform)> {
        if rendered.title_active
            || shell.battle_lcd_animation_active
            || shell.visible_fly_animation.is_some()
        {
            return None;
        }
        let map = rendered.map_name.as_deref()?;
        let viewport = rendered.viewport_origin?;
        let (player, position) = self.player.single().ok()?;
        let (terrain, camera) = self.terrain.single().ok()?;
        if rendered.map_texture.as_ref()? != &terrain.image {
            return None;
        }
        let snapshot = super::readonly_companion_snapshot(shell).ok()?;
        let Some(lead) = snapshot
            .party
            .slots
            .first()
            .filter(|slot| super::follower_allowed_on_map(shell, map, &slot.pokemon))
        else {
            follower.trail = Default::default();
            return None;
        };
        let pokemon = &lead.pokemon;
        let mode = rendered.player_sprite_mode?;
        let (dx, dy) = rendered.player_sprite_facing?.delta();
        let facing = Vec2::new(f32::from(dx), -f32::from(dy));
        let center = Vec2::new(
            f32::from(viewport.0) + f32::from(VIEWPORT_TILES_X) * 0.5,
            f32::from(viewport.1) + f32::from(VIEWPORT_TILES_Y) * 0.5,
        );
        let origin = camera.translation.truncate() - center * Vec2::new(TILE_SIZE, -TILE_SIZE);
        let lift = super::visible_ledge_jump_y_offset(shell.visible_ledge_jump);
        let leader = position.translation.truncate()
            - origin
            - Vec2::Y * (player.custom_size?.y * 0.5 + lift);
        let trail = &mut follower.trail;
        if trail.needs_reset(map, leader, STEP) {
            *trail = Default::default();
            trail.tile_size = Vec2::splat(TILE_SIZE);
            *self.animation = Animation::default();
        }
        let world = shell.shell.session().overworld();
        let seed = trail.points.is_empty()
            && world.map.name == map
            && rendered.player_sprite_facing == Some(world.player.facing)
            && super::party_follower_seed_is_clear(world, 1);
        let foot = trail.follow(map, leader, facing, STEP, STEP, seed)?;
        let heading = trail.attend(leader, delta);
        if matches!(mode, MovementMode::Surf | MovementMode::SurfPika)
            && super::visible_lead_is_surf_actor(&snapshot)
        {
            return None;
        }

        let species = if pokemon.is_egg {
            "EGG"
        } else {
            &pokemon.species.id
        };
        let id = super::pokemon_asset_id_for_dvs(species, pokemon.dvs);
        let shiny = !pokemon.is_egg && super::visible_pokemon_is_shiny(pokemon);
        if self
            .art
            .as_ref()
            .is_none_or(|(old, variant, _)| old != &id || *variant != shiny)
        {
            *self.animation = Animation::default();
            let art = FollowerArt::load(&shell.asset_root, pokemon, images)
                .map_err(|error| follower.trace(|| format!("{species}: {error:#}")))
                .ok();
            *self.art = Some((id, shiny, art));
        }
        let art = self.art.as_ref()?.2.as_ref()?;
        let looking = facing.dot(foot - leader) > STEP * 0.9;
        let greeting =
            if looking && !self.animation.looking && !northstar_opening::prefers_reduced_motion() {
                energy(pokemon)
            } else {
                Energy::Rest
            };
        let (stride, lift) = self.animation.pose(foot, looking, delta, greeting);
        let (pose, flip_x) = art.frame(direction(heading), stride);
        let sprite = Sprite {
            image: pose.handle.clone(),
            custom_size: Some(pose.size),
            flip_x,
            ..Default::default()
        };
        let tile = TilePosition::new(
            (foot.x / STEP - 0.5).round() as i16,
            (-foot.y / STEP - 1.).round() as i16,
        );
        let depth = bridge_source_overlay::actor_depth(
            super::overworld_entity_depth(tile, None, viewport) - 0.000_001,
            rendered.bridge_scene,
            mode.traversal_state(),
        );
        let screen = origin + foot + Vec2::Y * (STEP * 0.5 + lift);
        follower.contact =
            super::companion::Contact::visible(&follower.trail.map, &snapshot, foot - leader, STEP);
        Some((sprite, Transform::from_xyz(screen.x, screen.y, depth)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Animation, Energy, PIXEL, STEP};
    use bevy::prelude::Vec2;

    #[test]
    fn classic_follower_greets_once_per_look_and_lands_on_whole_pixels() {
        for (energy, hops) in [(Energy::Rest, 0), (Energy::Alert, 1), (Energy::Eager, 2)] {
            let mut gait = Animation::default();
            let step = 1. / 60.;
            assert_eq!(gait.pose(Vec2::ZERO, true, step, energy), (0, 0.));
            gait.pose(Vec2::ZERO, false, step, energy);
            for _ in 0..2 {
                let mut count = 0;
                let mut landed = true;
                for tick in 0..150 {
                    let reply = if tick == 0 { energy } else { Energy::Rest };
                    let (stride, lift) = gait.pose(Vec2::ZERO, true, step, reply);
                    assert_eq!(lift % PIXEL, 0.);
                    assert_eq!(stride == 1, lift > 0.);
                    count += usize::from(landed && lift > 0.);
                    landed = lift == 0.;
                }
                assert_eq!(count, hops);
                assert!(landed);
                gait.pose(Vec2::ZERO, false, step, energy);
            }
        }
    }

    #[test]
    fn classic_follower_strides_depend_on_travel_and_interrupt_a_greeting() {
        let mut gait = Animation::default();
        gait.pose(Vec2::ZERO, false, 0., Energy::Alert);
        for _ in 0..3 {
            gait.pose(Vec2::ZERO, true, 0.08, Energy::Alert);
        }
        assert!(gait.greeting.is_some());
        for (i, expected) in [1, 2, 3, 0, 1].into_iter().enumerate() {
            let foot = Vec2::X * STEP * (0.25 + i as f32 * 0.5);
            assert_eq!(gait.pose(foot, true, 0.001, Energy::Alert), (expected, 0.));
            assert_eq!(gait.pose(foot, true, 1., Energy::Alert), (0, 0.));
        }
        assert!(gait.greeting.is_none());
    }
}
