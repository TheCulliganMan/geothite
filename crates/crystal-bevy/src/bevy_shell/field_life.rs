//! Cosmetic variation on the selected Minnesota field drawing. The original
//! image and the controller's actor, facing and movement phase stay intact.

mod creatures;
pub(super) mod ground;
pub(super) mod street;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use bevy::asset::AssetId;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Assets, Handle, Image, Local, Res, ResMut, Time};
use crystal_core::map::ObjectEvent;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldSession;
use crystal_render_api::northstar_cast::{Facing, Gesture, Outerwear, IceSlip, team_ice_slip};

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
    objects: &'a [ObjectEvent],
    world: Option<&'a OverworldSession>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Layer {
    Person(Outerwear, Gesture, street::Prop, bool, bool),
    Creature(creatures::Accent),
    IceSlip(IceSlip),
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
            let facing = match direction {
                Direction::Left | Direction::Right => Facing::Profile,
                Direction::Up => Facing::Back,
                Direction::Down => Facing::Front,
            };
            let i = actor.object_index;
            // A static representative pose still marks shift changes when
            // ambient animation is disabled. Avoid changing species poses.
            let pose_time = tick.or_else(|| street.map(|_| 9 + (i as u64 % 5)));
            let gesture = pose_time.map_or(Gesture::Rest, |t| {
                let t = street.map_or(t, |s| s.work_time(t));
                let local = design.gesture(facing, t);
                let Some(object) = scene.objects.get(actor.object_index) else {
                    return local;
                };
                if matches!(local, Gesture::Reel(_))
                    && !scene.world.is_some_and(|world| {
                        facing_water(world, actor.object_index, object, direction)
                    })
                {
                    return Gesture::Rest;
                }
                // A porter rests between lifts. Falling through to the generic
                // station script would hand them a broom between parcels.
                if design.source.starts_with("mn_duty_") || design.source.starts_with("mn_local_") {
                    return job(design.semantic_source(), t).unwrap_or(local);
                }
                job(&object.script, t)
                    .or_else(|| job(object.object_identifier.as_deref()?, t))
                    .unwrap_or(local)
            });
            let (gesture, prop) = if let (Some(street), Some(t)) = (street, pose_time) {
                street.routine(design.semantic_source(), i, t, gesture, scene.outerwear)
            } else {
                (gesture, street::Prop::None)
            };
            let settle = prop == street::Prop::None && matches!(gesture, Gesture::Rest | Gesture::Blink)
                && tick.is_some_and(|t| t % (34 + actor.object_index as u64 % 9) < 9);
            if scene.outerwear == Outerwear::Fair && gesture == Gesture::Rest && !settle && prop == street::Prop::None {
                return source;
            }
            let skin = if design.source == "mn_resident_mom" { scene.family } else { None };
            let mirror = direction == Direction::Right;
            return self.detail(source, Layer::Person(scene.outerwear, gesture, prop, settle, mirror), |pixels| {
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

    /// A brief, in-place loss of balance, only on the exact native seasonal
    /// slip surface. Never touch collision, authored walk timing or dialogue.
    pub(super) fn ice_grunt_image<'a>(&'a mut self,scene:&Scene<'_>,actor:&'a VisibleObjectSprite,source:&'a Handle<Image>,moving:bool)->&'a Handle<Image> {
        if moving { return source; }
        let Some(design)=actor.field_design else{return source;};
        let Some(tick)=scene.idle_tick else{return source;};
        let Some(slip)=team_ice_slip(design.source,tick,actor.object_index as u64) else{return source;};
        if !scene.world.zip(scene.objects.get(actor.object_index)).is_some_and(|(world,object)| {
            actor_on_natural_ice(world,actor.object_index,object)
        }) {return source;}
        let ink=|v:u32| {let [_,r,g,b]=v.to_be_bytes();[r,g,b,255]};
        self.detail(source,Layer::IceSlip(slip),|pixels| {
            paint_ice_slip(pixels,slip,ink(design.top),ink(design.trim));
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

// Match the player's native natural-ice permission without invoking player
// controls: no summer, fishing opening, locked lake, or dungeon slide.
fn actor_on_natural_ice(world:&OverworldSession,index:usize,object:&ObjectEvent)->bool {
    use crystal_core::northstar::winter_water as winter;
    let Ok(tile)=world.object_runtime_tile_checked(index,object) else{return false;};
    world.map.seasonal_water.frozen()
        && crystal_core::world::collision::sample_raw_collision(&world.map,&world.tileset,tile)
            .is_some_and(|s|winter::seasonal_raw_at(&world.map.name,tile,s.permission))
        && sample_collision(&world.map,&world.tileset,tile).is_some_and(|s|s.permission==permissions::FLOOR)
}

// Repaint only this real 16x16 sprite: tilt head and shoulder one pixel,
// flail arms to the sides, and lift the opposite shoe; the other foot is
// still visibly planted at the native bottom edge. No new location is used.
fn paint_ice_slip(p:&mut [[u8;4]],pose:IceSlip,coat:[u8;4],trim:[u8;4]) {
    if p.len()!=256{return;}
    let lean=if pose==IceSlip::FlailRight{1isize}else{-1};
    let old=p.to_vec();
    for y in 0..12 {
        let dx=if y<8{lean}else if y<10{lean}else{0};
        for x in 0..16 {
            p[y*16+x]=x.checked_add_signed(-dx).filter(|&a|a<16).map_or([0;4],|a|old[y*16+a]);
        }
    }
    let ink=[0x20,0x1c,0x24,255];
    let glove=[0x30,0x2d,0x32,255];
    let arms=if pose==IceSlip::Recover {[(2,9),(13,9)]}
        else if lean<0 {[(1,7),(14,9)]}
        else {[(1,9),(14,7)]};
    // Interpolate the full sleeve from the body, not isolated hand stamps.
    // Pick the shoulder from a guaranteed occupied core row of this sprite.
    for (side,(ex,ey)) in arms.into_iter().enumerate() {
        let sx=if side==0{6usize}else{9usize};
        let sy=11usize;
        let dx=ex as isize-sx as isize;
        let dy=ey as isize-sy as isize;
        let steps=dx.unsigned_abs().max(dy.unsigned_abs()).max(1);
        for k in 0..=steps {
            let x=(sx as isize+(dx*k as isize)/steps as isize) as usize;
            let y=(sy as isize+(dy*k as isize)/steps as isize) as usize;
            let hand=k+1>=steps;
            for v in y..=(y+1).min(15) {p[v*16+x]=ink;}
            if x+1<16 {
                p[y*16+x+1]=if hand{glove}else{coat};
                p[(y+1)*16+x+1]=if hand{glove}else{trim};
            }
        }
    }
    if pose!=IceSlip::Recover {
        let (start,end)=if lean<0{(9,15)}else{(1,8)};
        // A side view can have just one visible sole. Keep it in place; only
        // raise the distant shoe when a second contact really exists.
        if (0..16).any(|x|!(start..end).contains(&x)&&old[15*16+x][3]!=0) {
            for x in start..end {
                p[13*16+x]=old[14*16+x];
                p[14*16+x]=old[15*16+x];
                p[15*16+x]=[0;4];
            }
        }
    }

}

#[cfg(test)]
#[test]
fn ice_grunt_flail_keeps_one_contact_and_stays_in_sprite() {
    use std::collections::HashSet;
    use crystal_render_api::northstar_cast::find;
    for name in ["mn_portrait_ice_agent","mn_portrait_ice_operative","mn_portrait_ice_enforcer",
        "mn_ice_dax","mn_ice_tova","mn_ice_bell"] {
        let d=find(name).unwrap();
        let ink=|v:u32| {let [_,r,g,b]=v.to_be_bytes();[r,g,b,255]};
        for frame in &d.walking_sheet(None)[..3] {
            let base:[[u8;4];256]=frame.as_chunks::<4>().0.try_into().unwrap();
            for stage in [IceSlip::FlailLeft,IceSlip::FlailRight,IceSlip::Recover] {
                let mut p=base;
                paint_ice_slip(&mut p,stage,ink(d.top),ink(d.trim));
                assert_ne!(p,base);
                assert!(p[15*16..].iter().zip(&base[15*16..]).any(|(a,b)|a[3]!=0&&a==b),
                    "{name}: genuine foot must stay on its original baseline");
                let occupied:HashSet<_>=(0usize..256).filter(|&k|p[k][3]!=0).collect();
                let mut pending=vec![*occupied.iter().next().unwrap()];
                let mut visited=HashSet::new();
                while let Some(k)=pending.pop() {
                    if !visited.insert(k){continue;}
                    for dy in -1isize..=1 {for dx in -1isize..=1 {
                        let Some(x)=(k%16).checked_add_signed(dx).filter(|&x|x<16) else{continue;};
                        let Some(y)=(k/16).checked_add_signed(dy).filter(|&y|y<16) else{continue;};
                        let n=y*16+x;
                        if occupied.contains(&n)&&!visited.contains(&n){pending.push(n);}
                    }}
                }
                assert_eq!(visited,occupied,"{name}: sleeve detached during flail");
            }
        }
    }
}

// Only cast out over water. An angler can turn to face the player, walk away
// from the pier, or appear indoors. Use the live tile for moving residents.
fn facing_water(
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
