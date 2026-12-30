//! Stream shared forest instances ahead of the visible camera/shadow region.
use crate::{TerrainRevisionCache, VoxelMaterial, mesh::StreamedGroves, occluder_fade};
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{AsyncComputeTaskPool, Task, futures_lite::future};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

mod stands;

const VIEW_MARGIN: f32 = 1.15;

pub(super) struct Stream {
    source: Arc<StreamedGroves>,
    library: Arc<crate::forest_instances::Library>,
    bounds: Vec<(Vec3, Vec3)>,
    active: HashMap<usize, Entity>,
    visible: Vec<bool>,
    stable: Option<CameraKey>,
    minimum_footing: Option<f32>,
    stands: Option<stands::Stands>,
    battle_area: Option<Rect>,
    #[cfg(not(target_arch = "wasm32"))]
    jobs: HashMap<usize, Task<Vec<occluder_fade::PreparedGroup>>>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct CameraKey {
    matrix: Mat4,
    offset: Vec3,
    sun: Option<Vec3>,
    ground: f32,
}

impl CameraKey {
    fn draws(self, (low, high): (Vec3, Vec3)) -> bool {
        needed_margin(
            low + self.offset,
            high + self.offset,
            self.matrix,
            self.sun,
            self.ground,
            VIEW_MARGIN,
        )
    }
}
impl Stream {
    pub(super) fn new(
        source: Arc<StreamedGroves>,
        library: Arc<crate::forest_instances::Library>,
    ) -> Self {
        let bounds = (0..source.len()).map(|i| source.bounds(i)).collect();
        Self {
            visible: vec![false; source.len()],
            source,
            library,
            bounds,
            active: HashMap::new(),
            stable: None,
            minimum_footing: None,
            stands: None,
            battle_area: None,
            #[cfg(not(target_arch = "wasm32"))]
            jobs: HashMap::new(),
        }
    }
    pub(super) fn leaf_sites(
        &self,
    ) -> impl Iterator<Item = (Vec3, f32, crate::foliage::calendar::Leaf, [i32; 2])> + '_ {
        self.source.leaf_sites()
    }

    pub(super) fn missing_bounds(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.bounds
            .iter()
            .enumerate()
            .filter_map(|(index, bounds)| (!self.active.contains_key(&index)).then_some(*bounds))
    }

    // Terrain publication replaces the stream together with its immutable
    // built footing grid. Scrolling only changes the separate live grid.
    fn ground(&mut self, heights: &[f32], tile: f32) -> f32 {
        *self.minimum_footing.get_or_insert_with(|| {
            heights
                .iter()
                .copied()
                .filter(|h| h.is_finite())
                .fold(0., f32::min)
        }) - tile
    }

    fn apply_visibility(&mut self, key: CameraKey, commands: &mut Commands) {
        let mut update = |index: usize, draw| {
            if self.visible[index] != draw {
                commands.entity(self.active[&index]).insert(if draw {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                self.visible[index] = draw;
            }
        };
        // Prepared bounds can tighten while loading. Index only a settled
        // window, and use the exact per-tree path on partial frames.
        if self.active.len() == self.bounds.len() && self.bounds.len() > stands::CAPACITY {
            self.stands
                .get_or_insert_with(|| stands::Stands::new(&self.bounds))
                .visit(&self.bounds, key, update);
        } else {
            for &index in self.active.keys() {
                update(index, key.draws(self.bounds[index]));
            }
        }
    }
}

pub(super) fn all_resident(cache: &TerrainRevisionCache) -> bool {
    cache
        .groves
        .as_ref()
        .is_none_or(|s| s.active.len() == s.source.len())
}

/// A stationary fully published grove does not need to re-enter the scene
/// synchronizer solely because it owns a stream. Sun changes can alter the
/// shadow-caster footprint even when the player stands still, so compare the
/// exact light direction and never bypass pending/battle interest.
pub(super) fn idle_selection_complete(cache: &TerrainRevisionCache, sun: Option<Vec3>) -> bool {
    cache.groves.as_ref().is_none_or(|stream| {
        stream.active.len() == stream.source.len()
            && stream.battle_area.is_none()
            && stream.stable.is_some_and(|key| key.sun == sun)
    })
}

pub(super) fn clear_battle_interest(cache: &mut TerrainRevisionCache) {
    if let Some(stream) = cache.groves.as_mut()
        && stream.battle_area.take().is_some()
    {
        stream.stable = None;
    }
}
fn corners(low: Vec3, high: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    })
}
fn visible(low: Vec3, high: Vec3, matrix: Mat4) -> bool {
    visible_points(corners(low, high), matrix)
}
fn visible_points<const N: usize>(corners: [Vec3; N], matrix: Mat4) -> bool {
    visible_points_margin(corners, matrix, VIEW_MARGIN)
}

// Only a common separating plane can reject a complete stand. The finer
// per-tree test below also checks diagonal edges of the projected hull.
fn outside_clip(points: &[Vec4], margin: f32, slack: f32) -> bool {
    points.iter().all(|p| p.x < -p.w * margin - slack)
        || points.iter().all(|p| p.x > p.w * margin + slack)
        || points.iter().all(|p| p.y < -p.w * margin - slack)
        || points.iter().all(|p| p.y > p.w * margin + slack)
        || points.iter().all(|p| p.z < -slack)
        || points.iter().all(|p| p.z > p.w + slack)
}

fn visible_points_margin<const N: usize>(corners: [Vec3; N], matrix: Mat4, margin: f32) -> bool {
    clip_visible(corners.map(|p| matrix * p.extend(1.)), margin)
}

fn clip_visible<const N: usize>(points: [Vec4; N], margin: f32) -> bool {
    if points.iter().any(|p| !p.is_finite()) {
        return true;
    }
    // A small view margin avoids edge churn during tile/camera interpolation.
    if outside_clip(&points, margin, 0.) {
        return false;
    }
    // Plane tests alone admit diagonal boxes/sweeps whose projected bounding
    // rectangle overlaps the viewport while their convex footprint misses it.
    // Perspective projection preserves convexity when every point has w > 0.
    // Keep near-plane crossings conservative rather than dividing through them.
    if N > 16 || points.iter().any(|p| p.w <= 0.) {
        return true;
    }
    projected_overlap_margin(points.map(|p| p.truncate().truncate() / p.w), margin)
}

#[cfg(test)]
fn projected_overlap<const N: usize>(points: [Vec2; N]) -> bool {
    projected_overlap_margin(points, 1.15)
}

fn projected_overlap_margin<const N: usize>(mut points: [Vec2; N], margin: f32) -> bool {
    if points.iter().any(|p| !p.is_finite()) {
        return true;
    }
    if points
        .iter()
        .any(|p| p.x.abs() <= margin && p.y.abs() <= margin)
    {
        return true;
    }
    if N < 2 {
        return false;
    }
    points.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut hull = [Vec2::ZERO; 32];
    let mut len = 0;
    for p in points {
        while len >= 2 && (hull[len - 1] - hull[len - 2]).perp_dot(p - hull[len - 1]) <= 0. {
            len -= 1;
        }
        hull[len] = p;
        len += 1;
    }
    let lower = len;
    for &p in points[..N - 1].iter().rev() {
        while len > lower && (hull[len - 1] - hull[len - 2]).perp_dot(p - hull[len - 1]) <= 0. {
            len -= 1;
        }
        hull[len] = p;
        len += 1;
    }
    len -= 1;
    for i in 0..len {
        let edge = hull[(i + 1) % len] - hull[i];
        let axis = Vec2::new(-edge.y, edge.x);
        let radius = margin * (axis.x.abs() + axis.y.abs());
        let (low, high) = hull[..len]
            .iter()
            .map(|p| p.dot(axis))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        let tolerance = 1e-5 * radius.max(low.abs()).max(high.abs()).max(1.);
        if low > radius + tolerance || high < -radius - tolerance {
            return false;
        }
    }
    true
}
#[cfg(test)]
fn needed(low: Vec3, high: Vec3, matrix: Mat4, sun: Option<Vec3>, ground: f32) -> bool {
    needed_margin(low, high, matrix, sun, ground, 1.15)
}
fn needed_margin(
    low: Vec3,
    high: Vec3,
    matrix: Mat4,
    sun: Option<Vec3>,
    ground: f32,
    margin: f32,
) -> bool {
    let source = corners(low, high);
    let clip = source.map(|p| matrix * p.extend(1.));
    if clip_visible(clip, margin) {
        return true;
    }
    let Some(sun) = sun else {
        return false;
    };
    if sun.y <= 0.001 {
        return true;
    }
    // Include off-camera casters whose full shadow can reach visible ground.
    // Project the complete conservative tree box toward the lowest support
    // plane; this never substitutes lower-detail geometry or proxy shadows.
    let swept = std::array::from_fn::<_, 16, _>(|i| {
        if i < 8 {
            clip[i]
        } else {
            let p = source[i - 8];
            matrix * (p - sun * ((p.y - ground) / sun.y)).extend(1.)
        }
    });
    // Test the swept box's actual support points. Enclosing that sweep in
    // another axis-aligned box invents high, distant corners and selects
    // offscreen trees whose shadow volume never enters the camera frustum.
    clip_visible(swept, margin)
}
pub(super) fn sync(
    frame: &crystal_render_api::VisualWorldFrame,
    matrix: Mat4,
    sun: Option<Vec3>,
    cache: &mut TerrainRevisionCache,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut ResMut<Assets<VoxelMaterial>>,
) -> bool {
    let (Some(built), Some(_), Some(_)) = (
        &cache.built_frame,
        cache.instances_root,
        cache.solid_material.as_ref(),
    ) else {
        return false;
    };
    let Some(stream) = &mut cache.groves else {
        return false;
    };
    let offset = crate::terrain_tracking::offset(built, frame);
    let offset = crate::terrain_transform(frame).translation + Vec3::new(offset.x, 0., offset.y);
    let ground = stream.ground(&cache.built_footing_heights, frame.tile_size.y);
    let _trace = crate::loading_trace::span("region.stream_visible_groves", || {
        serde_json::json!({
        "map":frame.map_id.as_ref(),"available":stream.source.len(),"resident":stream.active.len()})
    });
    let key = CameraKey {
        matrix,
        offset,
        sun,
        ground,
    };
    // Stable selections exist only after every requested placement has
    // settled and draw visibility has been applied. No geometry, visibility
    // or shadow input changed, so even cloning/sorting the resident set and
    // retesting every tree is redundant. Battle warming invalidates this key.
    if stream.stable == Some(key) {
        return false;
    }
    // The complete bounded window was warmed before publication. Retain it
    // through camera turns; draw visibility below still culls off-camera trees.
    // Releasing trees behind the camera discarded that preload on every turn.
    let fully_resident = stream.active.len() == stream.source.len();
    let interest = if fully_resident {
        HashSet::new()
    } else {
        (0..stream.source.len()).collect::<HashSet<_>>()
    };
    let mut camera_count = None;
    let _interest_trace = crate::loading_trace::span("region.grove_interest", || {
        let camera = *camera_count.get_or_insert_with(|| {
            stream
                .bounds
                .iter()
                .filter(|(low, high)| visible(*low + offset, *high + offset, matrix))
                .count()
        });
        serde_json::json!({
        "map":frame.map_id.as_ref(),"available":stream.source.len(),"requested":stream.source.len(),"camera":camera,"sun":sun.map(|v| v.to_array()),"ground":ground,"resident":stream.active.len(),"selection_cache_hit":false,
        "view_projection":matrix.to_cols_array(),"source_offset":offset.to_array()})
    });
    let pending = if fully_resident {
        false
    } else {
        sync_interest(
            cache,
            interest,
            commands,
            meshes,
            materials,
            |_, _| true,
            |low, high| camera_priority(low + offset, high + offset, matrix),
        )
    };
    let stream = cache.groves.as_mut().unwrap();
    // Preloading retains assets, not extra draw/shadow work. Only the original
    // camera/shadow footprint is visible; ready outer-band trees stay hidden.
    stream.apply_visibility(key, commands);
    stream.stable = (!pending).then_some(key);
    // Readiness includes every direction, not just the current camera view.
    pending
}

/// Prepare every placement in a bounded hidden terrain window. The live view
/// applies its own draw/shadow selection when the window is promoted, so a
/// different camera position cannot reveal missing trees at publication.
pub(super) fn warm_window(
    cache: &mut TerrainRevisionCache,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<VoxelMaterial>,
) -> bool {
    let Some(stream) = cache.groves.as_mut() else {
        return false;
    };
    stream.stable = None;
    if stream.active.len() == stream.source.len() {
        return false;
    }
    let interest = (0..stream.source.len()).collect();
    sync_interest(
        cache,
        interest,
        commands,
        meshes,
        materials,
        |_, _| true,
        |low, high| ((low + high) * 0.5).length_squared(),
    )
}

/// Warm the existing source grove recipes for the authentic battle neighborhood,
/// including trees outside the old overhead camera. Uses the same bounded jobs
/// and exact models as normal play; no alternate scenery is assembled.
pub(super) fn warm_battle(
    cache: &mut TerrainRevisionCache,
    area: Rect,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<VoxelMaterial>,
) -> bool {
    if let Some(stream) = &mut cache.groves {
        stream.stable = None;
        stream.battle_area = Some(area);
    }
    let Some(stream) = &cache.groves else {
        return false;
    };
    if cache.instances_root.is_none() || cache.solid_material.is_none() {
        return true;
    }
    let pending = if stream.active.len() == stream.source.len() {
        false
    } else {
        let mut interest = battle_interest(&stream.bounds, area);
        // The retained field still renders the entry wipe. Its trees and the
        // battle neighborhood must coexist until the handoff, rather than each
        // streamer cancelling the other's placements and cold jobs every frame.
        interest.extend(stream.active.keys().copied());
        sync_interest(
            cache,
            interest,
            commands,
            meshes,
            materials,
            |low, high| {
                high.x >= area.min.x
                    && low.x <= area.max.x
                    && high.z >= area.min.y
                    && low.z <= area.max.y
            },
            |low, high| ((low + high).xz() * 0.5 - area.center()).length_squared(),
        )
    };
    // The battle camera needs the entire selected neighborhood, including
    // preloaded trees hidden from the normal overhead camera.
    let stream = cache.groves.as_mut().unwrap();
    for (&index, &entity) in &stream.active {
        if !stream.visible[index] {
            stream.visible[index] = true;
            commands.entity(entity).insert(Visibility::Inherited);
        }
    }
    pending
}

fn battle_interest(bounds: &[(Vec3, Vec3)], area: Rect) -> HashSet<usize> {
    bounds
        .iter()
        .enumerate()
        .filter_map(|(index, (low, high))| intersects_area(*low, *high, area).then_some(index))
        .collect()
}

fn intersects_area(low: Vec3, high: Vec3, area: Rect) -> bool {
    high.x >= area.min.x && low.x <= area.max.x && high.z >= area.min.y && low.z <= area.max.y
}

// Rank by the camera's projected footprint, independently of map coordinates.
// Viewport trees precede the preload band even when their box centers lie outside.
fn camera_priority(low: Vec3, high: Vec3, matrix: Mat4) -> f32 {
    let center = matrix * ((low + high) * 0.5).extend(1.);
    let distance = if center.is_finite() && center.w > 0. {
        (center.truncate().truncate() / center.w)
            .length_squared()
            .min(1e6)
    } else {
        1e6
    };
    let band = if visible(low, high, matrix) { 0. } else { 2e6 };
    band + distance
}

// Camera priority projects a complete bounding box. Compute it once per
// placement, preserving the same total order when distances tie.
fn ranked(
    indices: impl Iterator<Item = usize>,
    bounds: &[(Vec3, Vec3)],
    priority: &impl Fn(Vec3, Vec3) -> f32,
) -> Vec<(f32, usize)> {
    let mut order: Vec<_> = indices
        .map(|i| (priority(bounds[i].0, bounds[i].1), i))
        .collect();
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order
}

#[cfg(not(target_arch = "wasm32"))]
const CACHED_PUBLICATION_BUDGET: std::time::Duration = std::time::Duration::from_millis(4);
#[cfg(not(target_arch = "wasm32"))]
const MAX_CACHED_PUBLICATIONS: usize = 64;

#[cfg(not(target_arch = "wasm32"))]
fn cached_publication_allowed(elapsed: std::time::Duration, published: usize) -> bool {
    elapsed < CACHED_PUBLICATION_BUDGET && published < MAX_CACHED_PUBLICATIONS
}

#[cfg(not(target_arch = "wasm32"))]
fn publish_native_instance(
    stream: &mut Stream,
    index: usize,
    groups: Vec<occluder_fade::PreparedGroup>,
    root: Entity,
    opaque: &Handle<VoxelMaterial>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<VoxelMaterial>,
    needed_now: &impl Fn(Vec3, Vec3) -> bool,
) -> bool {
    if let Some(bounds) = occluder_fade::prepared_bounds(&groups) {
        stream.bounds[index] = bounds;
        if !needed_now(bounds.0, bounds.1) {
            return false;
        }
    }
    let tree = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    commands.entity(root).add_child(tree);
    // Each resident tree is a bounded fade region. Off-camera preloads
    // must not join the per-frame exact ray checks for ordinary loose groups.
    occluder_fade::spawn_region_groups(commands, meshes, materials, tree, groups, opaque.clone());
    stream.active.insert(index, tree);
    stream.visible[index] = true;
    true
}

fn sync_interest(
    cache: &mut TerrainRevisionCache,
    mut interest: HashSet<usize>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<VoxelMaterial>,
    needed_now: impl Fn(Vec3, Vec3) -> bool,
    priority: impl Fn(Vec3, Vec3) -> f32,
) -> bool {
    let (Some(root), Some(opaque)) = (cache.instances_root, cache.solid_material.clone()) else {
        return false;
    };
    let Some(stream) = &mut cache.groves else {
        return false;
    };
    if stream.active.len() != stream.bounds.len() {
        stream.stands = None;
    }
    let retire: Vec<_> = stream
        .active
        .keys()
        .copied()
        .filter(|i| !interest.contains(i))
        .collect();
    for index in retire {
        stream.visible[index] = false;
        stream.stands = None;
        commands
            .entity(stream.active.remove(&index).unwrap())
            .despawn();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let publication_started = bevy::platform::time::Instant::now();
        let pool = AsyncComputeTaskPool::get();
        // Match the pool that actually executes these jobs. Four queued trees
        // underutilized larger native pools while oversubscribing tiny ones.
        let cold_job_limit = pool.thread_num().clamp(1, 64);
        stream.jobs.retain(|index, _| interest.contains(index));
        let mut ready = Vec::new();
        let queued = ranked(stream.jobs.keys().copied(), &stream.bounds, &priority);
        for (_, index) in queued {
            let task = stream.jobs.get_mut(&index).unwrap();
            if let Some(groups) = future::block_on(future::poll_once(task)) {
                ready.push((index, groups));
                if ready.len() == 2 {
                    break;
                }
            }
        }
        for (index, groups) in ready {
            stream.jobs.remove(&index);
            if !publish_native_instance(
                stream,
                index,
                groups,
                root,
                &opaque,
                commands,
                meshes,
                materials,
                &needed_now,
            ) {
                interest.remove(&index);
            }
        }
        // Completed shared prototypes need no worker or geometry build. The
        // old two-tree cap made a newly exposed 285-tree view take 143 frames,
        // even when all its buffers were already shared and ready. Publish
        // cached placements in camera order under a measured CPU budget.
        let candidates = ranked(
            interest
                .iter()
                .copied()
                .filter(|i| !stream.active.contains_key(i)),
            &stream.bounds,
            &priority,
        );
        let mut cached_published = 0;
        for &(_, index) in &candidates {
            if !cached_publication_allowed(publication_started.elapsed(), cached_published) {
                break;
            }
            let Some(groups) = stream.source.prepare_if_cached(index, &stream.library) else {
                continue;
            };
            stream.jobs.remove(&index);
            if publish_native_instance(
                stream,
                index,
                groups,
                root,
                &opaque,
                commands,
                meshes,
                materials,
                &needed_now,
            ) {
                cached_published += 1;
            } else {
                interest.remove(&index);
            }
        }
        drop(crate::loading_trace::span(
            "region.grove_cached_publication",
            || {
                serde_json::json!({
            "published":cached_published,"elapsed_ms":publication_started.elapsed().as_secs_f64()*1000.,
            "budget_ms":CACHED_PUBLICATION_BUDGET.as_secs_f64()*1000.,
            "cold_workers":pool.thread_num(),"cold_job_limit":cold_job_limit})
            },
        ));
        // The only candidates whose bounds changed were just published
        // or removed above. The remaining cold jobs are still in order.
        for (_, index) in candidates {
            if stream.jobs.len() >= cold_job_limit {
                break;
            }
            if !interest.contains(&index)
                || stream.active.contains_key(&index)
                || stream.jobs.contains_key(&index)
            {
                continue;
            }
            let source = stream.source.clone();
            let library = stream.library.clone();
            stream.jobs.insert(
                index,
                pool.spawn(async move { source.prepare(index, &library) }),
            );
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let start = bevy::platform::time::Instant::now();
        let missing = ranked(
            interest
                .iter()
                .copied()
                .filter(|i| !stream.active.contains_key(i)),
            &stream.bounds,
            &priority,
        );
        for (_, index) in missing {
            let groups = stream.source.prepare(index, &stream.library);
            if let Some(bounds) = occluder_fade::prepared_bounds(&groups) {
                stream.bounds[index] = bounds;
            }
            let bounds = stream.bounds[index];
            if needed_now(bounds.0, bounds.1) {
                let tree = commands
                    .spawn((Transform::default(), Visibility::default()))
                    .id();
                commands.entity(root).add_child(tree);
                occluder_fade::spawn_region_groups(
                    commands,
                    meshes,
                    materials,
                    tree,
                    groups,
                    opaque.clone(),
                );
                stream.active.insert(index, tree);
                stream.visible[index] = true;
            } else {
                interest.remove(&index);
            }
            if start.elapsed().as_secs_f64() >= 0.004 {
                break;
            }
        }
    }
    interest.iter().any(|i| !stream.active.contains_key(i))
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn idle_grove_fast_path_requires_full_publication_and_unchanged_sun() {
        let (_, source) = crate::world_stream::test_frames::grove_window();
        let library = Arc::new(crate::forest_instances::Library::default());
        let mut cache = TerrainRevisionCache {
            groves: Some(Stream::new(source, library)),
            ..default()
        };
        assert!(!idle_selection_complete(&cache, None));
        let stream = cache.groves.as_mut().unwrap();
        for i in 0..stream.source.len() {
            stream.active.insert(i, Entity::PLACEHOLDER);
        }
        stream.stable = Some(CameraKey {
            matrix: Mat4::IDENTITY,
            offset: Vec3::ZERO,
            sun: None,
            ground: 0.,
        });
        assert!(idle_selection_complete(&cache, None));
        assert!(!idle_selection_complete(&cache, Some(Vec3::Y)));
        cache.groves.as_mut().unwrap().battle_area =
            Some(Rect::from_corners(Vec2::ZERO, Vec2::ONE));
        assert!(!idle_selection_complete(&cache, None));
        cache.groves = None;
        assert!(idle_selection_complete(&cache, None));
    }

    #[test]
    fn field_updates_keep_the_battle_neighborhood_resident_during_entry() {
        use bevy::math::proj;
        let (frame, source) = crate::world_stream::test_frames::grove_window();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<VoxelMaterial>>();
        let root = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Visible))
            .id();
        let material = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(crate::solid_terrain_material());
        let library = Arc::new(crate::forest_instances::Library::default());
        // Complete the source recipes once, then exercise actual cached ECS
        // publication while the field camera looks away from the encounter.
        for index in 0..source.len() {
            source.prepare(index, &library);
        }
        app.insert_resource(TerrainRevisionCache {
            built_frame: Some(frame.clone()),
            instances_root: Some(root),
            solid_material: Some(material),
            groves: Some(Stream::new(source, library)),
            ..default()
        })
        .insert_resource(frame)
        .add_systems(
            Update,
            |frame: Res<crystal_render_api::VisualWorldFrame>,
             mut cache: ResMut<TerrainRevisionCache>,
             mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<VoxelMaterial>>| {
                let area = Rect::from_corners(Vec2::splat(-1000.), Vec2::splat(1000.));
                warm_battle(&mut cache, area, &mut commands, &mut meshes, &mut materials);
                let matrix = proj::orthographic(-1., 1., -1., 1., 0.1, 100.)
                    * Mat4::from_translation(Vec3::new(-2000., 0., -20.));
                sync(
                    &frame,
                    matrix,
                    None,
                    &mut cache,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                );
            },
        );
        for _ in 0..16 {
            app.update();
        }
        let stream = app
            .world()
            .resource::<TerrainRevisionCache>()
            .groves
            .as_ref()
            .expect("stream");
        assert_eq!(
            stream.active.len(),
            stream.source.len(),
            "field sync must not cancel or discard off-camera battle trees"
        );
        assert!(stream.jobs.is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn off_camera_trees_stay_preloaded_across_camera_reversals() {
        use bevy::math::proj;
        let (frame, source) = crate::world_stream::test_frames::grove_window();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<VoxelMaterial>>();
        let root = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Visible))
            .id();
        let material = app
            .world_mut()
            .resource_mut::<Assets<VoxelMaterial>>()
            .add(crate::solid_terrain_material());
        let library = Arc::new(crate::forest_instances::Library::default());
        for index in 0..source.len() {
            source.prepare(index, &library);
        }
        app.insert_resource(TerrainRevisionCache {
            built_frame: Some(frame.clone()),
            instances_root: Some(root),
            solid_material: Some(material),
            groves: Some(Stream::new(source, library)),
            ..default()
        })
        .insert_resource(frame)
        .insert_resource(CameraTurn::default())
        .add_systems(
            Update,
            |frame: Res<crystal_render_api::VisualWorldFrame>,
             turn: Res<CameraTurn>,
             mut cache: ResMut<TerrainRevisionCache>,
             mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<VoxelMaterial>>| {
                let matrix = proj::orthographic(-100., 100., -100., 100., 0.1, 500.)
                    * Mat4::from_translation(Vec3::new(turn.0, 0., -150.));
                let pending = sync(
                    &frame,
                    matrix,
                    None,
                    &mut cache,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                );
                if cache
                    .groves
                    .as_ref()
                    .is_some_and(|stream| stream.active.len() == stream.source.len())
                {
                    assert!(!pending);
                }
            },
        );
        #[derive(Resource, Default)]
        struct CameraTurn(f32);
        app.world_mut().resource_mut::<CameraTurn>().0 = -2000.;
        for _ in 0..16 {
            app.update();
        }
        let residents = app
            .world()
            .resource::<TerrainRevisionCache>()
            .groves
            .as_ref()
            .expect("resident grove")
            .active
            .clone();
        assert!(!residents.is_empty());
        let ticks = |app: &App| {
            residents
                .values()
                .map(|&entity| {
                    app.world()
                        .entity(entity)
                        .get_ref::<Visibility>()
                        .expect("tree visibility")
                        .last_changed()
                })
                .collect::<Vec<_>>()
        };
        let idle = ticks(&app);
        app.update();
        assert_eq!(
            ticks(&app),
            idle,
            "an idle camera must not touch resident visibility"
        );
        for position in [2000., 0., -2000., 2000.] {
            app.world_mut().resource_mut::<CameraTurn>().0 = position;
            app.update();
            let stream = app
                .world()
                .resource::<TerrainRevisionCache>()
                .groves
                .as_ref()
                .expect("resident grove");
            assert_eq!(
                stream.active, residents,
                "turning must reuse every resident tree entity"
            );
            assert_eq!(stream.active.len(), stream.source.len());
            assert!(stream.jobs.is_empty());
            for (&i, &entity) in &stream.active {
                let visible = position == 0.;
                assert_eq!(stream.visible[i], visible);
                let expected = if visible {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                assert_eq!(app.world().get::<Visibility>(entity), Some(&expected));
            }
            let settled = ticks(&app);
            app.update();
            assert_eq!(ticks(&app), settled);
        }
    }

    #[test]
    fn ground_minimum_belongs_to_one_built_grove_window() {
        let (_, source) = crate::world_stream::test_frames::grove_window();
        let library = Arc::new(crate::forest_instances::Library::default());
        let mut first = Stream::new(Arc::clone(&source), Arc::clone(&library));
        let heights = [f32::NAN, 4., -19., f32::NEG_INFINITY, -3.];
        assert_eq!(first.ground(&heights, 8.), -27.);
        assert_eq!(first.minimum_footing, Some(-19.));
        assert_eq!(first.ground(&heights, 16.), -35.);
        let mut next = Stream::new(source, library);
        assert_eq!(next.minimum_footing, None);
        assert_eq!(next.ground(&[7., 5.], 8.), -8.);
    }

    #[test]
    fn queue_priorities_are_computed_once_and_ties_use_source_order() {
        let calls = std::cell::Cell::new(0);
        let bounds = [1., 0., 3., 0., 2.].map(|x| (Vec3::X * x, Vec3::ONE));
        let order = ranked((0..bounds.len()).rev(), &bounds, &|p, _| {
            calls.set(calls.get() + 1);
            p.x
        });
        assert_eq!(calls.get(), bounds.len());
        let order = order.into_iter().map(|(_, i)| i).collect::<Vec<_>>();
        assert_eq!(order, [1, 3, 0, 4, 2]);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn cached_publication_stops_at_cpu_deadline_and_has_a_finite_fast_path_cap() {
        assert!(cached_publication_allowed(std::time::Duration::ZERO, 0));
        assert!(cached_publication_allowed(
            CACHED_PUBLICATION_BUDGET - std::time::Duration::from_nanos(1),
            MAX_CACHED_PUBLICATIONS - 1
        ));
        assert!(!cached_publication_allowed(CACHED_PUBLICATION_BUDGET, 0));
        assert!(!cached_publication_allowed(
            std::time::Duration::ZERO,
            MAX_CACHED_PUBLICATIONS
        ));
        assert!(!cached_publication_allowed(
            CACHED_PUBLICATION_BUDGET * 2,
            0
        ));
    }

    #[test]
    fn preload_and_retention_bands_surround_the_visible_camera() {
        let matrix = Mat4::orthographic_rh(-10., 10., -10., 10., 0.1, 100.)
            * Mat4::look_at_rh(Vec3::new(0., 0., 20.), Vec3::ZERO, Vec3::Y);
        let bounds = |x| (Vec3::new(x, -0.1, -0.1), Vec3::new(x + 0.1, 0.1, 0.1));
        let (lo, hi) = bounds(12.);
        assert!(!visible(lo, hi, matrix));
        assert!(needed_margin(lo, hi, matrix, None, 0., 1.30));
        let (lo, hi) = bounds(14.);
        assert!(!needed_margin(lo, hi, matrix, None, 0., 1.30));
        assert!(needed_margin(lo, hi, matrix, None, 0., 1.45));
        let (lo, hi) = bounds(16.);
        assert!(!needed_margin(lo, hi, matrix, None, 0., 1.45));
    }

    #[test]
    fn queue_priority_follows_camera_instead_of_map_origin() {
        let matrix = Mat4::orthographic_rh(-10., 10., -10., 10., 0.1, 100.)
            * Mat4::look_at_rh(Vec3::new(100., 0., 20.), Vec3::new(100., 0., 0.), Vec3::Y);
        let priority =
            |x| camera_priority(Vec3::new(x, -1., -1.), Vec3::new(x + 1., 1., 1.), matrix);
        assert!(priority(100.) < priority(90.));
        assert!(priority(90.) < priority(86.));
        assert!(priority(100.) < priority(0.));
    }

    #[test]
    fn completed_selection_reuses_visibility_and_invalidates_every_camera_dependency() {
        let matrix = Mat4::orthographic_rh(-10., 10., -10., 10., 0.1, 100.)
            * Mat4::look_at_rh(Vec3::new(0., 20., 20.), Vec3::ZERO, Vec3::Y);
        let key = CameraKey {
            matrix,
            offset: Vec3::ZERO,
            sun: Some(Vec3::new(1., 1., 0.).normalize()),
            ground: 0.,
        };
        let bounds = [
            (Vec3::splat(-1.), Vec3::splat(1.)),
            (Vec3::new(14., 0., -1.), Vec3::new(16., 8., 1.)),
        ];
        let interest: HashSet<_> = bounds
            .iter()
            .enumerate()
            .filter_map(|(i, (lo, hi))| {
                needed(*lo, *hi, key.matrix, key.sun, key.ground).then_some(i)
            })
            .collect();
        assert_eq!(
            interest,
            HashSet::from([0, 1]),
            "retain the off-camera shadow caster"
        );
        let selection = Some(key);
        for changed in [
            CameraKey {
                matrix: Mat4::IDENTITY,
                ..key
            },
            CameraKey {
                offset: Vec3::X,
                ..key
            },
            CameraKey { sun: None, ..key },
            CameraKey {
                ground: -32.,
                ..key
            },
        ] {
            assert!(
                selection != Some(changed),
                "changed visibility inputs must recompute"
            );
        }
    }
    #[test]
    fn projected_diagonal_sweep_outside_view_is_not_resident() {
        let points = [
            Vec2::new(1.1, 3.),
            Vec2::new(3., 1.1),
            Vec2::new(4., 2.1),
            Vec2::new(2.1, 4.),
        ];
        // Its axis-aligned projection overlaps the upper-right viewport corner,
        // but every support point lies beyond the diagonal x+y=4.1.
        assert!(!projected_overlap(points));
    }
    #[test]
    fn projected_coverage_without_inside_corners_is_retained() {
        assert!(projected_overlap([
            Vec2::new(-3., -3.),
            Vec2::new(3., -3.),
            Vec2::new(3., 3.),
            Vec2::new(-3., 3.)
        ]));
        assert!(projected_overlap([Vec2::new(-2., 0.), Vec2::new(2., 0.)]));
        assert!(projected_overlap([
            Vec2::new(1.15, 0.),
            Vec2::new(2., 1.),
            Vec2::new(2., -1.)
        ]));
    }
    #[test]
    fn near_plane_crossing_keeps_conservative_residency() {
        let projection = Mat4::perspective_rh(1.0, 1.0, 0.1, 100.);
        assert!(visible(
            Vec3::new(-1., -1., -1.),
            Vec3::new(1., 1., 1.),
            projection
        ));
    }
    use super::*;
    #[test]
    fn battle_neighborhood_includes_real_trees_hidden_from_the_overhead_camera() {
        let matrix = Mat4::orthographic_rh(-10., 10., -10., 10., 0.1, 100.)
            * Mat4::look_at_rh(Vec3::new(0., 20., 20.), Vec3::ZERO, Vec3::Y);
        let bounds = [
            (Vec3::splat(-1.), Vec3::splat(1.)),
            (Vec3::new(14., 0., -1.), Vec3::new(16., 8., 1.)),
            (Vec3::new(200., 0., 200.), Vec3::new(204., 8., 204.)),
        ];
        assert!(!visible(bounds[1].0, bounds[1].1, matrix));
        assert_eq!(
            battle_interest(
                &bounds,
                Rect::from_corners(Vec2::new(-20., -10.), Vec2::new(20., 10.))
            ),
            HashSet::from([0, 1])
        );
    }
    #[test]
    fn camera_interest_excludes_remote_trees_and_keeps_shadow_casters() {
        let matrix = Mat4::orthographic_rh(-10., 10., -10., 10., 0.1, 100.)
            * Mat4::look_at_rh(Vec3::new(0., 20., 20.), Vec3::ZERO, Vec3::Y);
        assert!(needed(Vec3::splat(-1.), Vec3::splat(1.), matrix, None, 1.));
        assert!(!needed(
            Vec3::new(100., 0., 100.),
            Vec3::new(101., 5., 101.),
            matrix,
            None,
            1.
        ));
        assert!(needed(
            Vec3::new(20., 0., 0.),
            Vec3::new(22., 30., 2.),
            matrix,
            Some(Vec3::new(1., 1., 0.)),
            1.
        ));
    }
}
