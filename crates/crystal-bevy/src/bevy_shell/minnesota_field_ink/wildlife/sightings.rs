//! A short excursion and a quiet stretch between sightings. Patches are
//! walking squares on the authored map. No encounter roll is performed.

use std::collections::BTreeSet;

use bevy::prelude::{Local, Res, ResMut, Time, Vec2};
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::map::TilePosition;
use crystal_render_api::{VisualOutdoorWeather, VisualWorldFrame};
use crystal_voxel_view::{
    FieldSightings, GuideOverviewCapture, ReducedMotion, VoxelViewSettings,
    is_regional_species, regional_species_prepared,
};

use super::{Field, Range};
use crate::bevy_shell::{BevyRuntimeShell, prepare_regional_species};

const LIMIT: usize = 3;
const DISTANCE: f32 = 10.5;

#[derive(Default)]
pub(in crate::bevy_shell) struct Watch {
    map: String,
    around: [i32; 2],
    patches: Vec<Range>,
    loading: Option<Task<bool>>,
    requested: BTreeSet<&'static str>,
    active: Vec<Visit>,
}

struct Visit {
    origin: [i32; 2],
    species: &'static str,
    reveal: f32,
    last: Vec2,
    water: bool,
    facing: Vec2,
    cover: f32,
    present: bool,
}

impl Watch {
    fn locate(&mut self, field: &Field<'_>, point: [i32; 2]) {
        if self.map != field.map.map_name {
            self.map.clone_from(&field.map.map_name);
            self.active.clear();
        } else if self.around == point {
            return;
        }
        self.around = point;
        self.patches.clear();
        let [x, y] = point;
        // Only reevaluate these ranges on entry to a new square. An excluded
        // cell in the middle of a run terminates it on both views.
        for row in (y - 11).max(0)..=y + 11 {
            for col in (x - 16).max(0)..=x + 11 {
                if let Some(cell @ ("TALL_GRASS" | "WATER")) = field.cell(col, row)
                    && let Some(range) = Range::at(field, col, row, cell)
                {
                    self.patches.push(range);
                }
            }
        }
        self.patches.sort_by_key(|r| {
            (r.x + r.length / 32 - x).pow(2) + (r.y - y).pow(2)
        });
    }

    fn request(&mut self, shell: &BevyRuntimeShell, species: &'static str) {
        if self.loading.is_some() || !is_regional_species(species)
            || !self.requested.insert(species)
        {
            return;
        }
        let root = shell.asset_root.clone();
        self.loading = Some(AsyncComputeTaskPool::get().spawn(async move {
            prepare_regional_species(&root, species)
        }));
    }
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Range {
    fn excursion(&self, seconds: f64) -> Option<(usize, Vec2, Vec2, f32)> {
        let travel = self.length as f32 / if self.water { 11. } else { 16. };
        let cycle = f64::from(travel * 2. + 9.) + (self.seed % 61) as f64 * 0.14;
        let local = seconds + (self.seed % 1013) as f64 * 0.17;
        let age = (local % cycle) as f32;
        let end = 2. * travel + 3.9;
        if age >= end {
            return None;
        }
        let outbound = smooth((age - 0.6) / travel);
        let inward = smooth((age - travel - 2.6) / travel);
        let x = self.x as f32 + self.length as f32 * (outbound - inward) / 16.;
        let arc = (age * 1.62).sin() * if self.water { 0.17 } else { 0.085 };
        let position = Vec2::new(x, self.y as f32 + arc);
        // Pause to look up, then turn back in one continuous motion.
        let turn = smooth((age - travel - 1.) * 0.85) * std::f32::consts::PI;
        let facing = Vec2::new(turn.cos(), -turn.sin());
        let cover = 1. - smooth(age / 0.78) * smooth((end - age) / 0.84);
        Some(((local / cycle) as usize, position, facing, cover))
    }
}

pub(in crate::bevy_shell) fn publish(
    shell: Res<BevyRuntimeShell>,
    frame: Res<VisualWorldFrame>,
    settings: Option<Res<VoxelViewSettings>>,
    reduced: Option<Res<ReducedMotion>>,
    overview: Option<Res<GuideOverviewCapture>>,
    weather: Option<Res<VisualOutdoorWeather>>,
    time: Option<Res<Time>>,
    mut watch: Local<Watch>,
    mut output: ResMut<FieldSightings>,
) {
    output.clear();
    if !frame.active || !frame.map_id.starts_with("Mn")
        || settings.is_none_or(|s| !s.enabled) || reduced.is_some_and(|r| r.0)
        || overview.is_some()
    {
        watch.active.clear();
        return;
    }
    let Some(time) = time else { return };
    let Some((revision, snapshot)) = &shell.cached_snapshot else { return };
    if *revision != shell.snapshot_revision || snapshot.battle.is_some()
        || frame.map_id.as_ref() != snapshot.overworld.map_name
    {
        return;
    }
    let Some(map) = snapshot.maps.iter().find(|map| map.map_name == frame.map_id.as_ref()) else {
        return;
    };
    let Some(tileset) = snapshot.tilesets.iter()
        .find(|set| set.tileset_id == map.attributes.tileset_name) else { return };
    let player = snapshot.overworld.tile;
    let point = [i32::from(player.x), i32::from(player.y)];
    let field = Field { map, tileset };
    watch.locate(&field, point);
    if let Some(job) = &mut watch.loading
        && future::block_on(future::poll_once(job)).is_some()
    {
        watch.loading = None;
    }
    let center = Vec2::new(point[0] as f32, point[1] as f32);
    let rain = weather.and_then(|w| w.intensity).unwrap_or_default().max_element();
    let period = snapshot.progression.time.time_of_day;
    let snow = frame.snow_ground == Some(true);
    let delta = time.delta_secs().min(0.1);
    for visit in &mut watch.active {
        visit.present = false;
    }
    for i in 0..watch.patches.len() {
        let range = &watch.patches[i];
        let Some((number, position, facing, mut cover)) = range.excursion(time.elapsed_secs_f64())
            else { continue };
        let distance = position.distance(center);
        if !(1.2..DISTANCE).contains(&distance) || rain > 0.68 {
            continue;
        }
        let origin = [range.x, range.y];
        let water = range.water;
        if water && snow && crystal_core::northstar::winter_water::seasonal_basin(
            &map.map_name, TilePosition::new(position.x.round() as i16, range.y as i16),
        ) {
            continue;
        }
        let Some(species) = range.species(
            &shell, snapshot, period == TimeOfDay::Morning, period == TimeOfDay::Night, number,
        ) else { continue };
        let index = watch.active.iter().position(|v| v.origin == origin && v.species == species);
        if index.is_none() && (watch.active.len() >= LIMIT
            || watch.active.iter().any(|other| other.last.distance_squared(position) < 9.))
        {
            continue;
        }
        if !regional_species_prepared(species) {
            watch.request(&shell, species);
            continue;
        }
        let idx = index.unwrap_or_else(|| {
            watch.active.push(Visit {
                origin, species, reveal: 0., last: position, water, facing, cover, present: true,
            });
            watch.active.len() - 1
        });
        cover = cover.max(smooth((2.75 - distance) / 1.55))
            .max(smooth((distance - DISTANCE + 1.8) / 1.8));
        let visit = &mut watch.active[idx];
        visit.present = true;
        visit.last = position;
        visit.facing = facing;
        visit.cover = cover;
    }
    watch.active.retain_mut(|visit| {
        visit.reveal = (visit.reveal + delta * if visit.present { 2.1 } else { -4. }).clamp(0., 1.);
        if visit.reveal <= 0. {
            return false;
        }
        let cover = visit.cover.max(1. - smooth(visit.reveal));
        output.place(&frame, visit.species, visit.origin.map(|c| c as u16), visit.last,
            visit.facing, cover, visit.water);
        true
    });
}
