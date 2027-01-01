//! Cosmetic variation on the selected Minnesota field drawing. The original
//! image and the controller's actor, facing and movement phase stay intact.

mod creatures;
pub(super) mod ground;
pub(super) mod street;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use bevy::asset::AssetId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Assets, Component, Handle, Image, Local, Res, ResMut, Time};
use crystal_core::map::ObjectEvent;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldSession;
use crystal_render_api::northstar_cast::{Design, Facing, Gesture, Outerwear};

use super::{
    BevyRuntimeShell, RenderedViewport, VisibleObjectSprite, northstar_field, northstar_opening,
    outdoor_precipitation,
};

#[derive(Default)]
pub(super) struct Scene<'a> {
    outerwear: Outerwear,
    idle_tick: Option<u64>,
    street: Option<street::Street>,
    family: Option<northstar_field::Skin>,
    idle: bool,
    slots: &'a [usize],
    objects: &'a [ObjectEvent],
    world: Option<&'a OverworldSession>,
}

/// Costume inputs for a neighboring resident. Use their home street and map
/// slot, never the similarly numbered object on the player's current map.
#[derive(Component, Clone)]
pub(super) struct NeighborPose {
    pub standing: Handle<Image>,
    pub person: Person<String>,
    pub by_water: bool,
}

#[derive(Clone)]
pub(super) struct Person<S> {
    pub design: &'static Design,
    pub direction: Direction,
    pub slot: usize,
    pub street: Option<street::Street>,
    pub script: S,
    pub identifier: Option<S>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Layer {
    Person(Outerwear, Gesture, street::Prop, bool, bool),
    Creature(creatures::Accent),
}

#[derive(Default)]
pub(super) struct Cache {
    map: String,
    variants: HashMap<(AssetId<Image>, Layer), Handle<Image>>,
    motion_sample: Option<u64>,
    still: bool,
}

#[derive(SystemParam)]
pub(super) struct Presentation<'w, 's> {
    time: Option<Res<'w, Time>>,
    images: Option<ResMut<'w, Assets<Image>>>,
    cache: Local<'s, Cache>,
    #[cfg(feature = "voxel-view")]
    settings: Option<Res<'w, crystal_voxel_view::VoxelViewSettings>>,
}

/// Only the actually selected directional bank can supply a second pose.
/// Ignore named props, generic icons and unrelated replacement art.
pub(super) fn creature(source: &str) -> Option<&str> {
    let (species, art) = source.strip_prefix("species:")?.split_once(':')?;
    let (bank, _) = art.strip_prefix("pokemon_overworld:")?.split_once(':')?;
    species.eq_ignore_ascii_case(bank).then_some(species)
}

impl Presentation<'_, '_> {
    pub(super) fn scene<'a>(
        &mut self,
        shell: &'a BevyRuntimeShell,
        rendered: &RenderedViewport,
    ) -> Scene<'a> {
        let map = rendered.map_name.as_deref().unwrap_or_default();
        if self.cache.map != map {
            self.cache.variants.clear();
            self.cache.map = map.to_owned();
        }
        #[cfg(feature = "voxel-view")]
        if self.settings.as_ref().is_some_and(|s| s.enabled) {
            return Scene::default();
        }
        let (Some(time), Some((revision, snapshot))) = (&self.time, &shell.cached_snapshot) else {
            return Scene::default();
        };
        if !map.starts_with("Mn")
            || map != snapshot.overworld.map_name
            || *revision != shell.snapshot_revision
            || rendered.title_active
            || snapshot.battle.is_some()
            || shell.visible_battle_transition.is_some()
        {
            return Scene::default();
        }
        let now = time.elapsed();
        if self.cache.motion_sample != Some(now.as_secs()) {
            self.cache.motion_sample = Some(now.as_secs());
            self.cache.still = northstar_opening::prefers_reduced_motion();
        }
        let idle = !snapshot.ui.text_window_open
            && snapshot.ui.menu.is_none()
            && shell.start_menu_cursor.is_none()
            && shell.visible_script_movement.is_none()
            && shell.screen_fade.is_none()
            && !super::retained_field_fullscreen_active(shell);
        let weather = outdoor_precipitation::scene_weather(snapshot, shell.shell.session().state());
        Scene {
            outerwear: if weather.snow >= 0.5 {
                Outerwear::Snow
            } else if weather.rain >= 0.35 {
                Outerwear::Rain
            } else {
                Outerwear::Fair
            },
            idle_tick: (idle && !self.cache.still).then_some((now.as_millis() / 100) as u64),
            street: idle.then(|| street::Street::at(map, shell.shell.session().state())).flatten(),
            family: (map == "MnWinonaHome1F").then(|| northstar_field::family_skin(&snapshot.trainer)),
            idle,
            slots: &snapshot.visible_object_slots,
            objects: &snapshot.visible_objects,
            world: Some(shell.shell.session().overworld()),
        }
    }

    pub(super) fn image<'a>(
        &'a mut self,
        scene: &Scene<'_>,
        actor: &'a VisibleObjectSprite,
        source: &'a Handle<Image>,
        moving: bool,
    ) -> &'a Handle<Image> {
        let tick = scene
            .idle_tick
            .filter(|_| !moving)
            .map(|t| t + actor.object_index as u64 * 17);
        let street = scene.street.filter(|_| !moving);
        if tick.is_none() && street.is_none() && scene.outerwear == Outerwear::Fair {
            return source;
        }
        let direction = actor.world_facing;
        // Only the fingerprint-matched regional cast has alternate strides.
        // A same-name private field sheet must keep its own costume.
        if let Some(design) = actor.field_design {
            // Expanded-field actors are appended to the drawing snapshot
            // only. Resolve those residents against their home map, too.
            let i = actor.object_index;
            let resident = scene.slots.get(i).copied().zip(scene.objects.get(i))
                .or_else(|| {
                    let id = actor.object_identifier.as_deref()?;
                    scene.world?.objects.iter().enumerate().find(|(_, object)| {
                        object.object_identifier.as_deref() == Some(id)
                    })
                });
            let slot = resident.map_or(i, |(slot, _)| slot);
            let person = Person {
                design, direction, slot, street,
                script: resident.map_or("", |(_, object)| object.script.as_str()),
                identifier: actor.object_identifier.as_deref(),
            };
            return self.person(scene, source, &person, moving, || {
                scene.world.zip(resident).is_some_and(|(world, (slot, object))| {
                    facing_water(world, slot, object, direction)
                })
            });
        }
        if let Some(tick) = tick
            && let Some(species) = creature(&actor.source_id)
        {
            // The large encounter poses include their own motion details.
            // Let the creature shift its weight without overlaying 16px ink.
            if self
                .images
                .as_ref()
                .and_then(|images| images.get(source))
                .is_some_and(|image| image.width() == 32 && image.height() == 32)
            {
                let (period, hold) = match species {
                    "KETTLURK" => (15, 3),
                    "VERDIGRIM" => (32, 4),
                    "BUNJANT" => (43, 5),
                    "BABEHEMOTH" => (58, 6),
                    "VERGLOOM" => (72, 4),
                    _ => return source,
                };
                return if tick % period < hold {
                    actor.walking.as_ref().unwrap_or(source)
                } else {
                    source
                };
            }
            let Some(pose) = creatures::pose(species, tick) else {
                return source;
            };
            let base = if pose.alternate {
                actor.walking.as_ref().unwrap_or(source)
            } else {
                source
            };
            return self.detail(base, Layer::Creature(pose.accent), |pixels| {
                pose.accent.draw(pixels, direction);
            });
        }
        source
    }

    pub(super) fn neighbor<'a>(
        &'a mut self,
        scene: &Scene<'_>,
        actor: &'a NeighborPose,
    ) -> &'a Handle<Image> {
        self.person(scene, &actor.standing, &actor.person, false, || actor.by_water)
    }

    fn person<'a>(
        &'a mut self,
        scene: &Scene<'_>,
        source: &'a Handle<Image>,
        person: &Person<impl AsRef<str>>,
        moving: bool,
        by_water: impl FnOnce() -> bool,
    ) -> &'a Handle<Image> {
        let design = person.design;
        let direction = person.direction;
        let i = person.slot;
        let street = person.street.filter(|_| scene.idle && !moving);
        let tick = scene.idle_tick.filter(|_| !moving).map(|t| t + i as u64 * 17);
        let facing = match direction {
            Direction::Left | Direction::Right => Facing::Profile,
            Direction::Up => Facing::Back,
            Direction::Down => Facing::Front,
        };
        // A static representative pose still marks shift changes when
        // ambient animation is disabled. Avoid changing species poses.
        let pose_time = tick.or_else(|| street.map(|_| 9 + (i as u64 % 5)));
        let gesture = pose_time.map_or(Gesture::Rest, |t| {
            let t = street.map_or(t, |s| s.work_time(t));
            let local = design.gesture(facing, t);
            if matches!(local, Gesture::Reel(_)) && !by_water() {
                return Gesture::Rest;
            }
            // A porter rests between lifts. Falling through to the generic
            // station script would hand them a broom between parcels.
            if design.source.starts_with("mn_duty_") || design.source.starts_with("mn_local_") {
                return job(design.semantic_source(), t).unwrap_or(local);
            }
            job(person.script.as_ref(), t)
                .or_else(|| job(person.identifier.as_ref()?.as_ref(), t))
                .unwrap_or(local)
        });
        let (gesture, prop) = if let (Some(street), Some(t)) = (street, pose_time) {
            street.routine(design.semantic_source(), i, t, gesture, scene.outerwear)
        } else {
            (gesture, street::Prop::None)
        };
        let settle = prop == street::Prop::None && matches!(gesture, Gesture::Rest | Gesture::Blink)
            && tick.is_some_and(|t| t % (34 + i as u64 % 9) < 9);
        if scene.outerwear == Outerwear::Fair && gesture == Gesture::Rest && !settle && prop == street::Prop::None {
            return source;
        }
        let skin = if design.source == "mn_resident_mom" { scene.family } else { None };
        let mirror = direction == Direction::Right;
        self.detail(source, Layer::Person(scene.outerwear, gesture, prop, settle, mirror), |pixels| {
            let ink = design.field_details(facing, scene.outerwear, gesture, skin);
            for (i, color) in ink.as_chunks::<4>().0.iter().enumerate() {
                if color[3] != 0 {
                    let at = if mirror { i ^ 15 } else { i };
                    pixels[at] = *color;
                }
            }
            prop.paint(pixels, facing, mirror, design.skin);
            if settle {
                // Let the exhale compress one row of the waist. Hair,
                // eyes, scarf and shoulders stay registered to each other.
                pixels.copy_within(..16 * 12, 16);
                pixels[..16].fill([0; 4]);
            }
        })
    }

    // The current map owns a few small immutable variants. Reuse them for
    // all actors wearing the same outfit and for both passes of a gesture.
    fn detail<'a>(
        &'a mut self,
        source: &'a Handle<Image>,
        layer: Layer,
        paint: impl FnOnce(&mut [[u8; 4]]),
    ) -> &'a Handle<Image> {
        let Some(images) = self.images.as_mut() else {
            return source;
        };
        match self.cache.variants.entry((source.id(), layer)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let Some(mut image) = images.get(source).cloned() else {
                    return source;
                };
                let Some(bytes) = image.data.as_deref_mut().filter(|b| b.len() == 16 * 16 * 4)
                else {
                    return source;
                };
                paint(bytes.as_chunks_mut::<4>().0);
                entry.insert(images.add(image))
            }
        }
    }
}

// Only cast out over water. An angler can turn to face the player, walk away
// from the pier, or appear indoors. Use the live tile for moving residents.
pub(super) fn facing_water(
    world: &OverworldSession,
    index: usize,
    object: &ObjectEvent,
    direction: Direction,
) -> bool {
    let Ok(tile) = world.object_runtime_tile_checked(index, object) else {
        return false;
    };
    let (dx, dy) = direction.delta();
    for distance in 1..=2 {
        let target = TilePosition::new(tile.x + dx * distance, tile.y + dy * distance);
        match sample_collision(&world.map, &world.tileset, target).map(|s| s.permission) {
            Some(permissions::WATER) => return true,
            Some(permissions::FLOOR) => {}
            _ => return false,
        }
    }
    false
}

// The same resident can play several roles. Follow the authored job, including
// anonymous actors whose script is their only identity.
fn job(name: &str, tick: u64) -> Option<Gesture> {
    if matches!(name, "mn_local_gardener" | "mn_local_grower")
        || ["GARDENER", "GARDEN_GROWER", "NURSERY_HAND", "GARDEN_HOST"]
        .iter()
        .any(|role| name.contains(role))
    {
        let pose = match tick % 54 {
            0..=3 | 20..=22 => 0,
            4..=6 | 17..=19 => 1,
            7..=16 => 2 + ((tick / 2) % 2) as u8,
            _ => return None,
        };
        return Some(Gesture::Water(pose));
    }
    if matches!(name, "mn_local_deckhand" | "mn_local_millwright")
        || ["DRAIN_KEEPER", "WAREHOUSE_WORKER", "HARBOR_WORKER", "WORKSHOP_KEEPER",
            "WARMING_KEEPER", "DOCKHAND"]
            .iter()
            .any(|role| name.contains(role))
    {
        let pose = match tick % 48 {
            0..=2 | 10..=13 | 21..=23 => 0,
            3..=4 | 8..=9 | 14..=15 | 19..=20 => 1,
            5..=7 | 16..=18 => 2,
            _ => return None,
        };
        return Some(Gesture::Sweep(pose));
    }
    None
}
