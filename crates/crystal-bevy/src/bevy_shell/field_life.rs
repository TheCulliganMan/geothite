//! Cosmetic variation on the selected Minnesota field drawing. The original
//! image and the controller's actor, facing and movement phase stay intact.

mod creatures;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use bevy::asset::AssetId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Assets, Handle, Image, Local, Res, ResMut, Time};
use crystal_core::world::map::Direction;
use crystal_render_api::northstar_cast::{self, Facing, Gesture, Outerwear};

use super::{
    BevyRuntimeShell, RenderedViewport, VisibleObjectSprite, northstar_field, northstar_opening,
    outdoor_precipitation,
};

#[derive(Default)]
pub(super) struct Scene {
    outerwear: Outerwear,
    idle_tick: Option<u64>,
    family: Option<northstar_field::Skin>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Layer {
    Person(Outerwear, Gesture),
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
    pub(super) fn scene(&mut self, shell: &BevyRuntimeShell, rendered: &RenderedViewport) -> Scene {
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
        let idle = !self.cache.still
            && !snapshot.ui.text_window_open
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
            idle_tick: idle.then_some((now.as_millis() / 100) as u64),
            family: (map == "MnWinonaHome1F").then(|| northstar_field::family_skin(&snapshot.trainer)),
        }
    }

    pub(super) fn image<'a>(
        &'a mut self,
        scene: &Scene,
        actor: &'a VisibleObjectSprite,
        source: &'a Handle<Image>,
        moving: bool,
    ) -> &'a Handle<Image> {
        let tick = scene
            .idle_tick
            .filter(|_| !moving)
            .map(|t| t + actor.object_index as u64 * 17);
        if tick.is_none() && scene.outerwear == Outerwear::Fair {
            return source;
        }
        let direction = actor.world_facing;
        // Only the fingerprint-matched regional cast has alternate strides.
        // A same-name private field sheet must keep its own costume.
        if actor.strides.is_some() {
            let Some(design) = northstar_cast::find(&actor.source_id) else {
                return source;
            };
            let facing = match direction {
                Direction::Left | Direction::Right => Facing::Profile,
                Direction::Up => Facing::Back,
                Direction::Down => Facing::Front,
            };
            let gesture = tick.map_or(Gesture::Rest, |t| design.gesture(facing, t));
            if scene.outerwear == Outerwear::Fair && gesture == Gesture::Rest {
                return source;
            }
            let skin = if design.source == "mn_resident_mom" { scene.family } else { None };
            return self.detail(source, Layer::Person(scene.outerwear, gesture), |pixels| {
                let ink = design.field_details(facing, scene.outerwear, gesture, skin);
                for (i, color) in ink.as_chunks::<4>().0.iter().enumerate() {
                    if color[3] != 0 {
                        let at = if direction == Direction::Right { i ^ 15 } else { i };
                        pixels[at] = *color;
                    }
                }
            });
        }
        if let Some(tick) = tick
            && let Some(species) = creature(&actor.source_id)
            && let Some(pose) = creatures::pose(species, tick)
        {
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
