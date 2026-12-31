//! Nearby terrain from the same source cells and player footing as the 3D field.

use bevy::prelude::{UVec2, Vec2};
use crystal_render_api::{VisualActorId, VisualTile, VisualWorldFrame};

use crate::profile::{self, CellShape, SolidKind};
use crate::{TerrainCacheKey, cave_water, footing, interior, interior_cutaway, minnesota, sky};

// Two visual cells span one movement square.
const RADIUS: u32 = 14;

/// Local scenery with proximity values from zero at seven squares to one at the listener.
#[derive(Clone, Copy, Debug, Default)]
pub struct FieldSurroundings {
    pub outdoors: bool,
    pub cave: bool,
    /// Open water, including falls and cave pools. Ice has a separate dry profile.
    pub water: f32,
    /// Weighted direction toward water in grid coordinates (+X east, +Y south).
    /// Opposing shores cancel, and a listener surrounded by water hears it centered.
    pub water_direction: Vec2,
    /// The subset of water drawn as a cascade or rapids.
    pub rapids: f32,
    /// Direction toward whitewater alone, in the same grid coordinates.
    pub rapids_direction: Vec2,
    /// Nearest outdoor tree canopy.
    pub trees: f32,
}

/// Retains the last neighborhood across actor poses and water animation phases.
#[derive(Default)]
pub struct SurroundingsCache {
    key: Option<(TerrainCacheKey, UVec2)>,
    surroundings: FieldSurroundings,
}

impl SurroundingsCache {
    /// Samples around the player, using the camera center when the player is hidden.
    /// Inactive fields and enclosed rooms without natural scenery return the default.
    #[must_use]
    pub fn sample(&mut self, frame: &VisualWorldFrame) -> FieldSurroundings {
        if !frame.active {
            self.key = None;
            return FieldSurroundings::default();
        }
        let listener = frame
            .actors
            .iter()
            .find(|actor| actor.id == VisualActorId::Player)
            .map(|actor| footing::actor_ground_point(frame, actor))
            .and_then(|point| footing::tile_at_visual_point(frame, point))
            .or_else(|| footing::tile_at_visual_point(frame, frame.view_center));
        let Some(cell) = listener else {
            return FieldSurroundings::default();
        };
        let key = (TerrainCacheKey::from_frame(frame), cell);
        if self.key.as_ref() != Some(&key) {
            self.surroundings = FieldSurroundings::near(frame, cell);
            self.key = Some(key);
        }
        self.surroundings
    }
}

impl FieldSurroundings {
    fn near(frame: &VisualWorldFrame, listener: UVec2) -> Self {
        // Some enclosed rooms reuse an outdoor or ice atlas.
        let outdoors = sky::outdoors(frame)
            && frame.tiles.first().is_some_and(|tile| {
                !interior::has_room_perimeter(&frame.map_id, &tile.source.tileset_id)
            });
        let surroundings = Self {
            outdoors,
            cave: interior_cutaway::is_cave(frame),
            ..Self::default()
        };
        if !surroundings.outdoors && !surroundings.cave {
            return surroundings;
        }

        // Published atlases normally use row order. A valid unordered frame
        // can still be sampled by its explicit coordinates in a single pass.
        let range = |center: u32, limit| {
            center.saturating_sub(RADIUS)..center.saturating_add(RADIUS).min(limit)
        };
        let mut sample = Neighborhood::new(surroundings);
        'rows: for y in range(listener.y, frame.grid_size.y) {
            for x in range(listener.x, frame.grid_size.x) {
                let index = y as usize * frame.grid_size.x as usize + x as usize;
                let Some(tile) = frame
                    .tiles
                    .get(index)
                    .filter(|t| t.column == x && t.row == y)
                else {
                    sample = Neighborhood::new(surroundings);
                    for tile in &frame.tiles {
                        sample.include(frame, tile, listener);
                    }
                    break 'rows;
                };
                sample.include(frame, tile, listener);
            }
        }
        sample.finish()
    }
}

struct Neighborhood {
    field: FieldSurroundings,
    water_weight: f32,
    rapids_weight: f32,
}

impl Neighborhood {
    fn new(field: FieldSurroundings) -> Self {
        Self {
            field,
            water_weight: 0.0,
            rapids_weight: 0.0,
        }
    }

    fn include(&mut self, frame: &VisualWorldFrame, tile: &VisualTile, listener: UVec2) {
        let offset = UVec2::new(tile.column, tile.row).as_vec2() - listener.as_vec2();
        let distance = offset.length();
        if distance >= RADIUS as f32 {
            return;
        }
        let proximity = 1.0 - distance / RADIUS as f32;
        let map = frame.source_map_at(tile.column, tile.row);
        let shape = profile::shape_for_source_on_map(map, &tile.source);
        // Only the cave sheets use flat pool art. Other atlases can reuse a
        // water drawing for a dry floor, which the map profile resolves above.
        let pool = self.field.cave
            && shape == CellShape::Flat
            && matches!(tile.source.tileset_id.as_ref(), "cave" | "dark_cave")
            && cave_water::standing_water_source(&tile.source);
        if matches!(shape, CellShape::Water | CellShape::Waterfall) || pool {
            // Weight nearby cells more than the far bank. A cell underfoot
            // contributes to the total with no directional bias.
            let weight = proximity * proximity;
            let direction = offset.normalize_or_zero() * weight;
            self.field.water = self.field.water.max(proximity);
            self.field.water_direction += direction;
            self.water_weight += weight;
            if shape == CellShape::Waterfall || minnesota::rapids(&tile.source) {
                self.field.rapids = self.field.rapids.max(proximity);
                self.field.rapids_direction += direction;
                self.rapids_weight += weight;
            }
        } else if self.field.outdoors && shape.solid_kind() == SolidKind::Tree {
            self.field.trees = self.field.trees.max(proximity);
        }
    }

    fn finish(mut self) -> FieldSurroundings {
        if self.water_weight > 0.0 {
            self.field.water_direction /= self.water_weight;
        }
        if self.rapids_weight > 0.0 {
            self.field.rapids_direction /= self.rapids_weight;
        }
        self.field
    }
}
