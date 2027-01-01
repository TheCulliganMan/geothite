//! Sliding source-space coverage, independent of authored map boundaries.
use std::sync::Arc;

use bevy::prelude::{IVec2, Res, ResMut, Resource, Vec2};
use crystal_render_api::{VisualActorId, VisualWorldFrame};

use crate::{TerrainRevisionCache, VoxelViewSettings, footing, loading_trace, sky};

const WINDOW_STRIDE: f32 = 16.0;
// One gameplay tile of slack on a lateral drift or a small reversal.
// Never postpone a request in the direction of travel.
const TURN_MARGIN: f32 = 2.0;

#[cfg(test)]
#[path = "world_stream_fixture.rs"]
pub(crate) mod test_frames;

/// The next terrain window to prepare from the read-only content catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldStreamTarget {
    /// Coordinate basis for `tile`; this does not select a gameplay map.
    pub map_id: Arc<str>,
    /// Resident window center in gameplay cells, including connected-map acreage.
    pub tile: IVec2,
}

/// Progressive world-rendering demand and completed window promotions.
#[derive(Resource, Default)]
pub struct WorldStreamStatus {
    /// Read-only coverage requested around the player in every direction.
    pub target: Option<WorldStreamTarget>,
    /// Completed coverage windows adopted without a gameplay loading phase.
    pub promotions: u64,
    basis: Option<VisualWorldFrame>,
    origin: IVec2,
    // Until movement establishes a heading, only predict an adjacent owner
    // inside the compact coverage guard. Larger views already have a halo.
    initial_anchor: Option<Vec2>,
    // In source coordinates so a connected map change preserves direction.
    travel_anchor: Option<Vec2>,
    lead: Vec2,
    motion_sample: Option<(Vec2, bevy::platform::time::Instant)>,
    speed: f32,
    running: bool,
    pub(super) preparation_seconds: Option<f32>,
    pub(super) lookahead: f32,
}

fn snapped_center(predicted: Vec2, previous: Option<Vec2>, lead: Vec2) -> Vec2 {
    let mut center =
        (predicted / WINDOW_STRIDE).floor() * WINDOW_STRIDE + Vec2::splat(WINDOW_STRIDE * 0.5);
    if let Some(old) = previous && lead != Vec2::ZERO {
        for axis in 0..2 {
            if (center[axis] - old[axis]) * lead[axis] <= 0.
                && (predicted[axis] - old[axis]).abs() < WINDOW_STRIDE * 0.5 + TURN_MARGIN
            {
                center[axis] = old[axis];
            }
        }
    }
    center
}

// The first step can skip ahead only if the existing request actually
// covers that heading. A nearby connection behind the player doesn't help.
fn ahead(previous: Option<Vec2>, global: Vec2, lead: Vec2) -> bool {
    previous.is_some_and(|center| {
        let offset = center - global;
        offset.dot(lead) >= WINDOW_STRIDE * 0.5
            && offset.perp_dot(lead).abs() <= WINDOW_STRIDE * 0.5 * lead.abs().element_sum()
    })
}

pub(super) fn compact_field(frame: &VisualWorldFrame) -> bool {
    cfg!(not(target_arch = "wasm32"))
        && frame.grid_size == bevy::prelude::UVec2::splat(80)
        && frame.map_id.starts_with("Mn")
}

// Only consider a cardinal approach to an authored neighbor. A region
// beyond a bend in the graph cannot claim a diagonal shortcut. Facing
// breaks ties without allowing a turn to invalidate a moving prediction.
fn initial_connection(frame: &VisualWorldFrame, point: Vec2, facing: Option<Vec2>) -> Option<Vec2> {
    let heading = facing.unwrap_or_default() * Vec2::new(1., -1.);
    frame.source_regions.iter().filter_map(|region| {
        if region.map_id == frame.map_id || region.size.min_element() == 0 {
            return None;
        }
        let min = region.origin.as_vec2();
        let max = min + region.size.as_vec2();
        let delta = point.clamp(min, max) - point;
        let distance = delta.abs().max_element();
        if distance <= 0. || distance > 20. || delta.abs().min_element() != 0. {
            return None;
        }
        let direction = delta / distance;
        let sample = (point + direction * 20.).floor().as_ivec2() - frame.grid_origin;
        if sample.min_element() < 0
            || !frame.source_region_at(sample.x as u32, sample.y as u32)
                .is_some_and(|owner| owner == region)
        {
            return None;
        }
        Some((distance - heading.dot(direction), direction))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, direction)| direction)
}

impl WorldStreamStatus {
    fn reset_motion(&mut self) {
        self.target = None;
        self.initial_anchor = None;
        self.travel_anchor = None;
        self.lead = Vec2::ZERO;
        self.motion_sample = None;
        self.speed = 0.;
        self.running = false;
        self.lookahead = 0.;
    }

    fn update(&mut self, frame: &VisualWorldFrame) {
        if !frame.active
            || !sky::outdoors(frame)
            || !frame.tile_size.is_finite()
            || frame.tile_size.cmple(Vec2::ZERO).any()
        {
            self.reset_motion();
            return;
        }
        // Translate the old target before changing basis at a real seam.
        let mut previous = self.target.as_ref()
            .map(|target| target.tile.as_vec2() * 2. + self.origin.as_vec2());
        let mut first_window = self.basis.is_none();
        if self
            .basis
            .as_ref()
            .is_none_or(|old| old.map_id != frame.map_id)
        {
            self.initial_anchor = None;
            let connected = self
                .basis
                .as_ref()
                .and_then(|old| old.connected_source_shift(frame))
                .and_then(|shift| {
                    Some(IVec2::new(
                        self.origin.x.checked_sub(shift.x)?,
                        self.origin.y.checked_sub(shift.y)?,
                    ))
                });
            if connected.is_none() {
                self.reset_motion();
                first_window = true;
                previous = None;
            }
            self.origin = connected.unwrap_or(IVec2::ZERO);
            // Only placement metadata participates in the coordinate proof.
            self.basis = Some(VisualWorldFrame {
                map_id: Arc::clone(&frame.map_id),
                source_regions: Arc::clone(&frame.source_regions),
                ..Default::default()
            });
        }
        let Some(player) = frame
            .actors
            .iter()
            .find(|actor| actor.id == VisualActorId::Player)
        else {
            self.target = None;
            return;
        };
        let offset = (footing::actor_ground_point(frame, player) - frame.center) / frame.tile_size;
        let source = frame.grid_origin.as_vec2()
            + frame.grid_size.as_vec2() * 0.5
            + offset * Vec2::new(1.0, -1.0);
        if !source.is_finite() {
            self.target = None;
            return;
        }
        let global = source + self.origin.as_vec2();
        let compact = compact_field(frame);
        if compact {
            let now = bevy::platform::time::Instant::now();
            let (last, time) = *self.motion_sample.get_or_insert((global, now));
            let elapsed = now.duration_since(time).as_secs_f32();
            if elapsed >= 0.2 {
                let distance = (global - last).length();
                if elapsed < 1. && distance > 0. && distance < 32. {
                    let speed = distance / elapsed;
                    self.speed = if self.speed == 0. { speed } else { self.speed * 0.75 + speed * 0.25 };
                } else {
                    // Preserve the current request at rest. The next sampled
                    // move must earn a running lead again after a pause.
                    self.speed = 0.;
                }
                // Keep the same lattice through short corners.
                self.running = self.speed > if self.running { 16. } else { 20. };
                self.motion_sample = Some((global, now));
            }
            let anchor = self.travel_anchor.get_or_insert(global);
            let travel = global - *anchor;
            // Establish initial direction quickly, then follow displacement
            // over four steps. A short detour around an actor should not send
            // the worker a whole window sideways.
            let threshold = if self.lead == Vec2::ZERO {
                2.
            } else if travel.dot(self.lead) <= 0. {
                4.
            } else {
                8.
            };
            if travel.abs().max_element() > 64. {
                self.lead = Vec2::ZERO;
                self.lookahead = 0.;
                self.motion_sample = Some((global, now));
                self.speed = 0.;
                self.running = false;
                *anchor = global;
            } else if travel.abs().max_element() >= threshold
                || travel.dot(self.lead) < -4.
            {
                let continuing = travel.dot(self.lead) > 0.;
                let first = self.lead == Vec2::ZERO;
                self.lead = (travel / travel.abs().max_element()).round();
                // Change the deadline only on a movement sample. Per-frame
                // jitter must not keep cancelling an in-flight preparation.
                // A turn needs a nearby bridge first. Once speed confirms
                // sustained running, request the next two strides early.
                // Keep the perpendicular axis centered on the same grid.
                let latency = self.preparation_seconds.unwrap_or(1.25);
                self.lookahead = if first && ahead(previous, global, self.lead) {
                    // The nearest connected strip is already in flight.
                    // Use the first step to start its successor.
                    WINDOW_STRIDE * 2.
                } else if continuing && self.running {
                    // Avoid snapping a brief sideways detour two strips
                    // off course. Divide the lead across both axes.
                    (self.speed * latency + 8.).clamp(26., 36.) / self.lead.abs().element_sum()
                } else {
                    (self.speed * latency + 6.).clamp(WINDOW_STRIDE, 20.)
                };
                *anchor = global;
            }
        } else {
            self.travel_anchor = None;
            self.lead = Vec2::ZERO;
            self.lookahead = 0.;
        }
        // On a fresh outdoor load the snapped window can differ by just a
        // few cells. Building both competes with the first visible frame.
        // Never delay a late off-center window or browser worker recovery.
        if cfg!(not(target_arch = "wasm32"))
            && first_window
            && frame.map_id.starts_with("Mn")
            && (compact || frame.grid_size.min_element() >= 152)
            && offset.abs().max_element() <= WINDOW_STRIDE * 0.5
        {
            self.initial_anchor = Some(global);
        }
        let mut predicted = global + self.lead * self.lookahead;
        if self.initial_anchor.is_some_and(|anchor| {
            (global - anchor).abs().max_element() < (if compact { 2. } else { 4. })
                && offset.abs().max_element() < WINDOW_STRIDE * 0.5
        }) {
            if compact && let Some(direction) = initial_connection(frame, source, player.facing) {
                predicted = global + direction * 20.;
            } else {
                self.target = None;
                return;
            }
        } else {
            self.initial_anchor = None;
        }
        let center = snapped_center(predicted, previous, self.lead);
        let tile = ((center - self.origin.as_vec2()) * 0.5).round().as_ivec2();
        if self.target.as_ref().is_none_or(|old| old.map_id != frame.map_id || old.tile != tile) {
            self.target = Some(WorldStreamTarget { map_id: Arc::clone(&frame.map_id), tile });
        }
    }
}

pub(super) fn update_interest(
    frame: Res<VisualWorldFrame>,
    settings: Res<VoxelViewSettings>,
    resident: Res<TerrainRevisionCache>,
    mut stream: ResMut<WorldStreamStatus>,
) {
    if settings.enabled {
        if frame.active
            && sky::outdoors(&frame)
            && stream
                .basis
                .as_ref()
                .is_none_or(|old| old.map_id != frame.map_id)
        {
            let _trace = loading_trace::span("world.coverage_basis", || {
                serde_json::json!({
                    "map": frame.map_id.as_ref(),
                    "resident_map": resident.built_frame.as_ref().map(|built| built.map_id.as_ref()),
                    "resident_origin": resident.built_frame.as_ref().map(|built| built.grid_origin.to_array()),
                    "roots": ([resident.instances_root, resident.textured_entity, resident.solid_entity,
                        resident.animated_textured_entity, resident.animated_solid_entity]
                        .into_iter().flatten().map(|entity| entity.to_bits()).collect::<Vec<_>>()),
                    "window_promotions": stream.promotions,
                })
            });
        }
        if compact_field(&frame) {
            stream.preparation_seconds = resident.uploads.pool.preparation_seconds();
        }
        stream.update(&frame);
    } else {
        stream.reset_motion();
    }
}

pub(super) fn needs_refresh(built: &VisualWorldFrame, live: &VisualWorldFrame) -> bool {
    let Some(shift) = built.connected_source_shift(live) else {
        return true;
    };
    let delta = live.grid_origin - built.grid_origin - shift;
    let allowance = crate::terrain_tracking::retention_allowance(live);
    // Promote inside the retained overlap, leaving room for pitched scenery
    // and worker variation before the old window's coverage is exhausted.
    delta.abs().cmpge((allowance / 2).max(IVec2::ONE)).any()
}

/// A replacement must move coverage toward the live camera. An overlapping
/// window left behind after promotion must never be promoted back again.
pub(super) fn advances_coverage(
    resident: &VisualWorldFrame,
    candidate: &VisualWorldFrame,
    live: &VisualWorldFrame,
) -> bool {
    let distance = |built: &VisualWorldFrame| {
        built.connected_source_shift(live).map(|shift| {
            (live.grid_origin - built.grid_origin - shift)
                .abs()
                .max_element()
        })
    };
    match (distance(resident), distance(candidate)) {
        (Some(old), Some(next)) => next < old,
        (None, Some(_)) => true,
        _ => false,
    }
}

pub(super) fn same_window(a: &VisualWorldFrame, b: &VisualWorldFrame) -> bool {
    a.snow_ground == b.snow_ground
        && a.grid_size == b.grid_size
        && a.tile_size == b.tile_size
        && a.viewport_size == b.viewport_size
        && a.connected_source_shift(b)
            .is_some_and(|shift| b.grid_origin - a.grid_origin == shift)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{Handle, UVec2};
    use crystal_render_api::{VisualActor, VisualSourceRegion, VisualTile, VisualTileSource};

    fn outdoor() -> VisualWorldFrame {
        VisualWorldFrame {
            active: true,
            map_id: "RouteA".into(),
            tile_size: Vec2::splat(8.0),
            grid_size: UVec2::splat(84),
            tiles: vec![VisualTile {
                column: 0,
                row: 0,
                texture: Handle::default(),
                priority: false,
                animation_frames: None,
                source: VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 1,
                    tile_index: 1,
                    subtile_column: 0,
                    subtile_row: 0,
                },
            }],
            actors: vec![VisualActor {
                id: VisualActorId::Player,
                source_id: "chris".into(),
                model_palette: None,
                texture: Handle::default(),
                center: Vec2::ZERO,
                size: Vec2::splat(16.0),
                flip_x: false,
                above_priority: false,
                facing: Some(Vec2::X),
            }],
            source_regions: vec![
                VisualSourceRegion {
                    map_id: "RouteA".into(),
                    origin: IVec2::ZERO,
                    size: UVec2::splat(80),
                },
                VisualSourceRegion {
                    map_id: "RouteB".into(),
                    origin: IVec2::new(80, 0),
                    size: UVec2::splat(80),
                },
            ]
            .into(),
            ..Default::default()
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn minnesota_initial_coverage_ignores_local_one_step_but_preloads_real_travel() {
        let mut frame = outdoor();
        frame.map_id = "MnBoundaryWaters".into();
        frame.grid_size = UVec2::splat(216);
        let mut stream = WorldStreamStatus::default();
        stream.update(&frame);
        frame.actors[0].facing = Some(Vec2::Y);
        stream.update(&frame);
        assert!(stream.target.is_none());
        frame.actors[0].center.x += 1.; // first subpixel of step
        stream.update(&frame);
        assert!(stream.target.is_none());
        frame.actors[0].center.x += 2. * frame.tile_size.x - 1.;
        stream.update(&frame);
        assert!(
            stream.target.is_none(),
            "one complete gameplay step still uses the current halo"
        );
        frame.actors[0].center.x -= 2. * frame.tile_size.x;
        stream.update(&frame);
        assert!(
            stream.target.is_none(),
            "local loop does not create a redundant worker"
        );
        frame.actors[0].center.x += 4. * frame.tile_size.x;
        stream.update(&frame);
        assert!(
            stream.target.is_some(),
            "two gameplay steps prewarm before the 16-cell rebase"
        );
        frame.actors[0].center.x -= 4. * frame.tile_size.x;
        stream.update(&frame);
        assert!(
            stream.target.is_some(),
            "once released, normal streaming stays active"
        );
        frame.actors[0].center.x += 12. * frame.tile_size.x;
        let mut late = WorldStreamStatus::default();
        late.update(&frame);
        assert!(late.target.is_some());
    }

    #[test]
    fn lateral_wobble_keeps_the_window_and_forward_motion_is_never_deferred() {
        let previous = Some(Vec2::splat(24.));
        assert_eq!(snapped_center(Vec2::new(32., 32.5), previous, Vec2::X), Vec2::new(40., 24.));
        assert_eq!(snapped_center(Vec2::new(24., 34.), previous, Vec2::X), Vec2::new(24., 40.));
        assert_eq!(snapped_center(Vec2::new(15., 24.), previous, Vec2::NEG_X), Vec2::new(8., 24.));
        assert!(ahead(previous, Vec2::new(8., 24.), Vec2::X));
        assert!(!ahead(previous, Vec2::new(8., 24.), Vec2::NEG_X));
        assert!(!ahead(previous, Vec2::new(8., 24.), Vec2::Y));
    }

    #[test]
    fn coverage_stays_centered_when_the_trainer_turns() {
        let frame = outdoor();
        let mut stream = WorldStreamStatus::default();
        stream.update(&frame);
        let target = stream.target.clone().expect("outdoor coverage");
        let source = frame.grid_size.as_vec2() * 0.5;
        assert!(
            (target.tile.as_vec2() * 2.0 - source)
                .abs()
                .cmple(Vec2::splat(WINDOW_STRIDE * 0.5))
                .all()
        );
        for facing in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let mut turned = frame.clone();
            turned.actors[0].facing = Some(facing);
            stream.update(&turned);
            assert_eq!(stream.target.as_ref(), Some(&target));
        }
    }

    #[test]
    fn expanded_coverage_starts_replacement_before_its_outer_buffer_is_used() {
        let mut resident = outdoor();
        resident.viewport_size = Vec2::new(160., 144.);
        resident.grid_size = UVec2::new(216, 212);
        let allowance = crate::terrain_tracking::retention_allowance(&resident);
        assert_eq!(allowance, IVec2::splat(16));
        for direction in [IVec2::X, IVec2::Y, -IVec2::X, -IVec2::Y] {
            let mut live = resident.clone();
            live.grid_origin += direction * 7;
            assert!(!needs_refresh(&resident, &live));
            live.grid_origin += direction;
            assert!(needs_refresh(&resident, &live));
        }
        let halo = (resident.grid_size.as_ivec2() - IVec2::new(20, 18)) / 2;
        assert!(
            (halo - allowance - IVec2::splat(16))
                .cmpge(IVec2::splat(64))
                .all()
        );
    }

    #[test]
    fn a_logical_map_rebase_does_not_move_the_requested_world_window() {
        let before = outdoor();
        let mut after = before.clone();
        after.map_id = "RouteB".into();
        after.grid_origin.x -= 80;
        after.source_regions = vec![
            VisualSourceRegion {
                map_id: "RouteB".into(),
                origin: IVec2::ZERO,
                size: UVec2::splat(80),
            },
            VisualSourceRegion {
                map_id: "RouteA".into(),
                origin: IVec2::new(-80, 0),
                size: UVec2::splat(80),
            },
        ]
        .into();
        let mut stream = WorldStreamStatus::default();
        stream.update(&before);
        let old = stream.target.clone().expect("first window");
        stream.update(&after);
        let new = stream.target.expect("connected window");
        assert_eq!(new.tile + IVec2::new(40, 0), old.tile);
    }

    #[test]
    fn a_retained_old_window_cannot_reverse_a_coverage_promotion() {
        let (resident, _) = test_frames::connected_frames(IVec2::new(40, 0));
        let mut live = resident.clone();
        live.grid_origin.x += 4;
        let mut behind = resident.clone();
        behind.grid_origin.x -= 4;
        assert!(!advances_coverage(&resident, &behind, &live));
        assert!(advances_coverage(&resident, &live, &live));
        // Reversing travel makes the retained window useful again.
        assert!(advances_coverage(&live, &resident, &behind));
    }

    #[test]
    fn coverage_progress_and_window_identity_survive_coordinate_rebasing() {
        let (resident, mut live) = test_frames::connected_frames(IVec2::new(40, 0));
        assert!(same_window(&resident, &live));
        assert!(!advances_coverage(&resident, &live, &live));
        live.grid_origin.y += 4;
        assert!(!same_window(&resident, &live));
        assert!(advances_coverage(&resident, &live, &live));
    }
}
