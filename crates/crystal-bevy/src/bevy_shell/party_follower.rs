//! The walking partner retraces the trainer's last square of travel. All
//! history belongs to the renderer, outside map objects and scripted escorts.

use std::collections::VecDeque;
#[cfg(feature = "voxel-view")]
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::{
    Assets, Commands, Component, Entity, Image, Local, Query, Res, ResMut, Sprite, Transform, Vec2,
    Visibility, With, Without,
};
use crystal_core::models::pokemon::Pokemon;
use crystal_core::world::collision::{is_permission_passable, is_warp_permission, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
#[cfg(feature = "voxel-view")]
use crystal_render_api::{VisualActor, VisualActorId, VisualPokemonModelPalette};

use super::{
    BevyRuntimeShell, PLAYFIELD_LEFT, PLAYFIELD_TOP, PlayerMarker, PlayfieldBridgeTile,
    PlayfieldPriorityTile, PlayfieldTile, RENDER_TILES_PER_RUNTIME_TILE, RenderedViewport,
    SpriteFrame, TILE_SIZE, VisibleObjectSprite, bridge_source_overlay, overworld_entity_depth,
    pokemon_overworld_art, retained_field_fullscreen_active, visible_non_overworld_screen_active,
    visible_pokemon_is_shiny,
};

const STEP: f32 = TILE_SIZE * RENDER_TILES_PER_RUNTIME_TILE as f32;

#[derive(Component)]
pub(super) struct Companion {
    #[cfg(feature = "voxel-view")]
    pub(super) actor: VisualActor,
}

#[derive(Default)]
pub(super) struct State {
    trail: Trail,
    lead: Option<Lead>,
}

struct Lead {
    species: String,
    shiny: bool,
    frames: Option<[[SpriteFrame; 3]; 4]>,
    #[cfg(feature = "voxel-view")]
    source: Arc<str>,
    #[cfg(feature = "voxel-view")]
    palette: Option<VisualPokemonModelPalette>,
}

impl Lead {
    fn load(shell: &BevyRuntimeShell, mon: &Pokemon, images: &mut Assets<Image>) -> Self {
        let species = &mon.species.id;
        let shiny = visible_pokemon_is_shiny(mon);
        let regional = shell
            .runtime
            .data()
            .minnesota_dex_members()
            .any(|id| id == species.as_str());
        let frames = if regional {
            pokemon_overworld_art::follower_frames(&shell.asset_root, mon, images)
                .ok()
                .flatten()
        } else {
            None
        };
        #[cfg(feature = "voxel-view")]
        let token = species.to_ascii_lowercase();
        #[cfg(feature = "voxel-view")]
        if frames.is_some() {
            super::prepare_regional_species(&shell.asset_root, species);
        }
        Self {
            species: species.clone(),
            shiny,
            frames,
            #[cfg(feature = "voxel-view")]
            source: format!(
                "species:{species}:pokemon_overworld:{token}:{}",
                if shiny { "shiny" } else { "normal" },
            )
            .into(),
            #[cfg(feature = "voxel-view")]
            palette: shiny.then(|| shiny_palette(shell, &token)).flatten(),
        }
    }
}

#[cfg(feature = "voxel-view")]
fn shiny_palette(shell: &BevyRuntimeShell, token: &str) -> Option<VisualPokemonModelPalette> {
    use super::{PokemonSpriteSide, load_pokemon_palette};

    let palette = |shiny| {
        load_pokemon_palette(&shell.asset_root, token, PokemonSpriteSide::Front, shiny).ok()
    };
    Some(VisualPokemonModelPalette {
        normal: palette(false)?,
        appearance: palette(true)?,
    })
}

#[derive(Default)]
struct Trail {
    map: String,
    // Positions in walking squares with +Y north, independent of scrolling.
    points: VecDeque<Vec2>,
    last_origin: Option<TilePosition>,
    stride: f32,
}

struct Pose {
    point: Vec2,
    facing: Direction,
    frame: usize,
}

impl Pose {
    fn picture<'a>(&self, lead: &'a Lead, orbit: usize) -> Option<&'a SpriteFrame> {
        // The camera turns in Down, Left, Up, Right order. The six-pose
        // field banks store Down, Up, Left, Right.
        let facing = match self.facing {
            Direction::Down => 0,
            Direction::Left => 1,
            Direction::Up => 2,
            Direction::Right => 3,
        };
        let side = [0, 2, 1, 3][(facing + orbit) % 4];
        Some(&lead.frames.as_ref()?[side][self.frame])
    }
}

fn position(tile: TilePosition) -> Vec2 {
    Vec2::new(f32::from(tile.x), -f32::from(tile.y))
}

fn direction(delta: Vec2) -> Direction {
    if delta.x.abs() > delta.y.abs() {
        if delta.x > 0. {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if delta.y > 0. {
        Direction::Up
    } else {
        Direction::Down
    }
}

impl Trail {
    fn reset(&mut self) {
        self.points.clear();
        self.last_origin = None;
        self.stride = 0.;
    }

    fn record(&mut self, point: Vec2) -> bool {
        let Some(&last) = self.points.back() else {
            self.points.push_back(point);
            return false;
        };
        let delta = point - last;
        let distance = delta.length();
        if distance > 1.01 {
            // A discontinuity is a warp, never a route across intervening walls.
            self.reset();
            self.points.push_back(point);
            return false;
        }
        if distance < 0.0001 {
            return false;
        }
        // Keep only the endpoints of a straight run. Reversals keep both
        // segments so the trainer can walk straight through the partner.
        if self.points.len() >= 2 {
            let previous = last - self.points[self.points.len() - 2];
            if delta.dot(previous) > 0. && delta.perp_dot(previous) == 0. {
                self.points.pop_back();
            }
        }
        self.points.push_back(point);
        self.stride = (self.stride + distance) % 2.;
        true
    }

    fn follow(&mut self, map: &str, point: Vec2, from: Option<TilePosition>) -> Option<Pose> {
        if self.map != map {
            self.reset();
            map.clone_into(&mut self.map);
        }
        // Include the exact committed corner when the display skipped the
        // landing frame between two consecutive grid steps.
        if from != self.last_origin
            && let Some(start) = from.map(position)
            && point.distance(start) <= 1.01
        {
            self.record(start);
        }
        self.last_origin = from;
        let moving = self.record(point) || from.is_some();

        // Walk the polyline backwards. A right-angle turn therefore happens
        // at the square the trainer turned on, even at fractional 3D speeds.
        let mut behind = 1.;
        for end in (1..self.points.len()).rev() {
            let delta = self.points[end] - self.points[end - 1];
            let length = delta.length();
            if behind > length + 0.0001 {
                behind -= length;
                continue;
            }
            let point = self.points[end] - delta * (behind / length).min(1.);
            self.points.drain(..end - 1);
            let frame = if moving && (0.16..0.78).contains(&self.stride.fract()) {
                1 + self.stride as usize
            } else {
                0
            };
            return Some(Pose {
                point,
                facing: direction(delta),
                frame,
            });
        }
        None
    }
}

type Ground = (
    With<PlayfieldTile>,
    Without<PlayfieldPriorityTile>,
    Without<PlayfieldBridgeTile>,
    Without<Companion>,
);

// A stationary partner can look around, turn toward a nearby resident or
// hop. The path point, travel direction and blocked tiles remain authoritative.
fn idle(pose:&mut Pose,mon:&Pokemon,shell:&BevyRuntimeShell,map:&str,ms:u64)->f32 {
    use crystal_core::northstar::{day,partner_id,weather::Sky};
    use super::outings::camp::habits::{Habit,signature,temperament};
    let state=shell.shell.session().state();
    let habit=signature(&mon.species.id).0;
    let sky=Sky::at(&state.time,map);
    let temperament=temperament(mon);
    let m=state.northstar.partners.get(&partner_id(mon));
    let favorite=m.is_some_and(|m|m.last_game==day(&state.time) || m.last_walk==day(&state.time));
    let interval=if favorite{42}else{53+temperament as u64*4};
    let tick=(ms/110+mon.species.int_id as u64*7)%interval;
    let nearby=shell.shell.session().overworld().player.tile;
    if tick>=17{return 0.0;}
    let partner=position(nearby)-pose.point;
    let happy=mon.happiness>175 || favorite;
    let lively=matches!(habit,Habit::Dance|Habit::Play) || happy
        || sky.weather.wet() && habit==Habit::Swim || sky.night() && habit==Habit::Glow;
    if tick<6 && happy {
        pose.facing=direction(partner);
    }else if matches!(habit,Habit::Sing|Habit::Glow) && sky.night() {
        pose.facing=Direction::Up;
    }else if tick<12 {
        pose.facing=if temperament%2==0 {Direction::Left}else{Direction::Right};
    }
    if matches!(tick,3|4|9|10|13|14){pose.frame=1+usize::from(tick>=9);}
    let hop=if lively {0.11}else if habit==Habit::Dig{-0.04}else{0.0};
    match tick {3|6|9|12=>hop*0.5,4|5|10|11=>hop,_=>0.0}
}

fn interrupted(shell: &BevyRuntimeShell, view: &RenderedViewport) -> bool {
    let world = shell.shell.session().overworld();
    !world.map.name.starts_with("Mn")
        || view.map_name.as_deref() != Some(world.map.name.as_str())
        || view.title_active
        || world.player.mode != MovementMode::Normal
        || world.following.is_some()
        || shell.visible_script_movement.is_some()
        || shell.visible_script_movement_scene.is_some()
        || shell.visible_player_sprite_y_offset != 0
        || shell.pending_overworld_warp_scene.is_some()
        || shell.player_canoe_shore_step.is_some()
        || shell.visible_ledge_jump.is_some()
        || shell.visible_fly_animation.is_some()
        || shell.visible_blackout_phase.is_some()
        || shell.visible_continue_screen.is_some()
        || shell.new_game_pre_overworld
}

#[derive(SystemParam)]
pub(super) struct Scene<'w, 's> {
    shell: Res<'w, BevyRuntimeShell>,
    time: Res<'w, bevy::prelude::Time>,
    view: Res<'w, RenderedViewport>,
    ground: Query<'w, 's, (&'static Transform, &'static Visibility), Ground>,
    players: Query<
        'w,
        's,
        (&'static Transform, &'static Sprite, &'static Visibility),
        (With<PlayerMarker>, Without<Companion>),
    >,
    objects: Query<
        'w,
        's,
        (&'static Transform, &'static Visibility),
        (With<VisibleObjectSprite>, Without<Companion>),
    >,
    #[cfg(feature = "voxel-view")]
    settings: Option<Res<'w, crystal_voxel_view::VoxelViewSettings>>,
}

struct Drawing {
    companion: Companion,
    transform: Transform,
    sprite: Sprite,
}

impl Scene<'_, '_> {
    fn drawing(&self, state: &mut State, images: &mut Assets<Image>) -> Option<Drawing> {
        let shell = &*self.shell;
        let view = &*self.view;
        if interrupted(shell, view) {
            state.trail.reset();
            return None;
        }
        // Preserve the trail through party reordering and ordinary dialogue.
        // Scripted rescues can stage their own volunteer while the text is up.
        if visible_non_overworld_screen_active(shell)
            || retained_field_fullscreen_active(shell)
            || shell.shell.has_active_battle()
            || shell.visible_battle_transition.is_some()
            || shell.screen_fade.is_some()
            || shell.field_text_reveal.is_some()
            || shell.active_script_cursor.is_some()
            || shell.pending_scene_script.is_some()
            || shell.pending_trainer_sight.is_some()
            || shell.pending_trainer_intro.is_some()
            || shell.visible_fishing_animation.is_some()
            || shell.cached_snapshot.as_ref().is_some_and(|(_, snapshot)| {
                snapshot.overworld_player_hidden || snapshot.ui.text_window_open
            })
        {
            return None;
        }
        let (left, top) = view.viewport_origin?;
        let (ground, ground_visibility) = self.ground.single().ok()?;
        let (trainer, sprite, visibility) = self.players.single().ok()?;
        if *visibility == Visibility::Hidden || *ground_visibility == Visibility::Hidden {
            return None;
        }
        let world = shell.shell.session().overworld();
        let map = &world.map.name;
        let origin = ground.translation.truncate()
            + Vec2::new(
                PLAYFIELD_LEFT + (1. - f32::from(left)) * TILE_SIZE,
                PLAYFIELD_TOP - (1. - f32::from(top)) * TILE_SIZE,
            );
        let offset = shell.natural_movement.displacement(map, world.player.tile);
        let here = (trainer.translation.truncate() + offset - origin) / STEP;
        let from = shell.player_walk_from.filter(|_| {
            !shell.natural_movement.enabled && shell.player_walk_frame_ticks > 0
        });
        let mut pose = state.trail.follow(map, here, from)?;
        let tile = TilePosition::new(pose.point.x.round() as i16, -pose.point.y.round() as i16);
        let traversal = MovementMode::Normal.traversal_state();
        let permission = sample_collision(&world.map, &world.tileset, tile)?.permission;
        let center = origin + pose.point * STEP;
        if is_warp_permission(permission)
            || !is_permission_passable(permission, pose.facing, traversal)
            || self.objects.iter().any(|(actor, visibility)| {
                *visibility != Visibility::Hidden
                    && actor.translation.truncate().distance(center) < STEP * 0.65
            })
        {
            return None;
        }
        let party = &shell.shell.session().state().storage.party;
        let mon = party
            .pokemon
            .iter()
            .flatten()
            .find(|mon| mon.hp > 0 && !mon.is_egg && mon.species.id != "EGG")?;
        if state.lead.as_ref().is_none_or(|lead| {
            lead.species != mon.species.id || lead.shiny != visible_pokemon_is_shiny(mon)
        }) {
            state.lead = Some(Lead::load(shell, mon, images));
        }
        let lead = state.lead.as_ref()?;
        let lift=if from.is_none() && offset.length_squared()<0.001 && pose.frame==0
            && !super::northstar_opening::prefers_reduced_motion() {
            idle(&mut pose,mon,shell,map,self.time.elapsed().as_millis() as u64)
        }else{0.0};
        let center=center+Vec2::Y*(lift*STEP);
        #[cfg(feature = "voxel-view")]
        let orbit = self.settings.as_ref().filter(|s| s.enabled).map_or(0, |s| {
            (s.camera.rotation_step / 2.).round().rem_euclid(4.) as usize
        });
        #[cfg(not(feature = "voxel-view"))]
        let orbit = 0;
        let picture = pose.picture(lead, orbit)?;
        let size = sprite.custom_size.unwrap_or(picture.size);
        let depth = bridge_source_overlay::actor_depth(
            overworld_entity_depth(tile, None, (left, top)),
            view.bridge_scene,
            traversal,
        );
        let follower = Companion {
            #[cfg(feature = "voxel-view")]
            actor: VisualActor {
                // Current objects use u16 slots and neighbors set bit 31.
                id: VisualActorId::Object(1 << 16),
                source_id: Arc::clone(&lead.source),
                model_palette: lead.palette,
                texture: picture.handle.clone(),
                center,
                size,
                flip_x: false,
                above_priority: false,
                facing: Some(super::visual_facing(pose.facing)),
            },
        };
        Some(Drawing {
            companion: follower,
            transform: Transform::from_translation(center.extend(depth)),
            sprite: Sprite {
                image: picture.handle.clone(),
                custom_size: Some(size),
                ..Default::default()
            },
        })
    }
}

pub(super) fn draw(
    mut commands: Commands,
    scene: Scene,
    mut followers: Query<(Entity, &mut Companion, &mut Transform, &mut Sprite)>,
    mut images: ResMut<Assets<Image>>,
    mut state: Local<State>,
) {
    let Some(next) = scene.drawing(&mut state, &mut images) else {
        for (entity, ..) in &mut followers {
            commands.entity(entity).despawn();
        }
        return;
    };
    if let Ok((_, mut follower, mut transform, mut sprite)) = followers.single_mut() {
        *follower = next.companion;
        if transform.translation != next.transform.translation {
            *transform = next.transform;
        }
        if sprite.image != next.sprite.image || sprite.custom_size != next.sprite.custom_size {
            *sprite = next.sprite;
        }
    } else {
        commands.spawn((next.companion, next.transform, next.sprite));
    }
}
